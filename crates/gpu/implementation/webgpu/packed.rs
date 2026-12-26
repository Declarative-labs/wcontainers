//! Formats WebGPU lacks, held in an 8-bit RGBA format (`FormatConverted`). Drawn into
//! with only their own channels written: 8-bit alpha as (0, 0, 0, a), and BGRX as BGRA with alpha
//! one. The 16-bit packed formats (`B5G6R5`, `B5G5R5A1`, `B4G4R4A4`) hold each channel widened to 8
//! bits; the two 5-bit ones are drawn, blended and resolved at 8 bits, and each channel rounded to
//! its own bits when the pass or resolve ends (`PackedTargetQuantised`) and before a blend reads
//! it (`PackedTargetReadByBlend`). Sampled and filtered only:
//! `B4G4R4A4`, and the two-pixel formats (`R8G8_B8G8`, `G8R8_G8B8`), each pixel its own texel
//! (`BlockDecoded`'s formats, converted the same way). The three-channel 32-bit formats (`R32G32B32_*`) are held in their
//! four-channel twins with alpha one, sampled (filtered where the twin is) and copied. Writes are
//! widened on the host and read backs packed again on the host, exactly, since 8 bits keep every
//! narrower value apart; copies between a buffer and such a texture widen and pack the same way on
//! the GPU, by a draw.

use crate::fill::convert_by_draw;
use crate::memory::{WriteSource, copy_rows, copy_texture_impl, own_texture, write_texels};
use crate::{forget_texture, texture_of};
use wcontainers_gpu::{
    Gpu, format::FORMAT_FACTS, format::Format, resource::CopyBufferTexture, resource::Extent,
    resource::Origin, resource::TextureDimension, resource::TextureRegion, resource::TextureUsage,
    resource::WriteMode, slow::SlowPath,
};

use crate::memory::DX12_PLACEMENT_ALIGNMENT;
use crate::{Texture, WebGpu};
use wcontainers_gpu::error::GpuError;

/// The format a texture of `format` is held in, where the back end converts it.
pub(crate) fn held(format: Format) -> Option<Format> {
    use Format::*;
    Some(match format {
        A8Unorm | B5g6r5Unorm | Bgr5a1Unorm | Bgra4Unorm | Rgbg8Unorm | Grgb8Unorm => Rgba8Unorm,
        Bgrx8Unorm => Bgra8Unorm,
        Bgrx8UnormSrgb => Bgra8UnormSrgb,
        Rgb32Float => Rgba32Float,
        Rgb32Uint => Rgba32Uint,
        Rgb32Sint => Rgba32Sint,
        _ => return None,
    })
}

/// The channels a draw into a converted format writes, where it can be drawn into: the others hold
/// what the format reads as (zero colour for 8-bit alpha, alpha one for BGRX).
pub(crate) fn drawn(format: Format) -> Option<wgpu::ColorWrites> {
    match format {
        Format::A8Unorm => Some(wgpu::ColorWrites::ALPHA),
        Format::Bgrx8Unorm | Format::Bgrx8UnormSrgb | Format::B5g6r5Unorm => {
            Some(wgpu::ColorWrites::COLOR)
        }
        Format::Bgr5a1Unorm => Some(wgpu::ColorWrites::ALL),
        _ => None,
    }
}

/// Whether what a pass or resolve leaves in a target of `format` is rounded to the format's own
/// bits when it ends: the 16-bit packed formats drawn into (`PackedTargetQuantised`).
pub(crate) fn quantised(format: Format) -> bool {
    matches!(format, Format::B5g6r5Unorm | Format::Bgr5a1Unorm)
}

/// Whether programs store into a converted format through its held format: 8-bit alpha, whose
/// stores the shaders crate makes write `(0, 0, 0, a)` (its `storage_formats`).
pub(crate) fn stored(format: Format) -> bool {
    format == Format::A8Unorm
}

/// A clear colour as a converted target keeps it.
pub(crate) fn clear(format: Format, c: wgpu::Color) -> wgpu::Color {
    match format {
        Format::A8Unorm => wgpu::Color {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            ..c
        },
        Format::Bgrx8Unorm | Format::Bgrx8UnormSrgb | Format::B5g6r5Unorm => {
            wgpu::Color { a: 1.0, ..c }
        }
        _ => c,
    }
}

/// The integer format holding a converted format's raw bytes on the GPU: one texel a block, or a
/// 32-bit texel a channel of a three-channel 32-bit format.
pub(crate) fn raw(format: Format) -> Format {
    [Format::R8Uint, Format::R16Uint]
        .into_iter()
        .find(|r| FORMAT_FACTS[*r as usize].block.2 == FORMAT_FACTS[format as usize].block.2)
        .unwrap_or(Format::R32Uint)
}

/// Texels of [`raw`] a row of `width` texels of `format` takes.
pub(crate) fn raw_width(format: Format, width: u32) -> u32 {
    let (bw, _, bytes) = FORMAT_FACTS[format as usize].block;
    width.div_ceil(bw) * bytes.div_ceil(FORMAT_FACTS[Format::R32Uint as usize].block.2)
}

/// Bytes of one texel of the format a converted `format` is held in.
pub(crate) fn held_bytes(format: Format) -> u32 {
    FORMAT_FACTS[held(format).unwrap_or(Format::Rgba8Unorm) as usize]
        .block
        .2
}

/// Whether `format` is a three-channel 32-bit format, held with a fourth channel.
fn three_channel(format: Format) -> bool {
    matches!(
        format,
        Format::Rgb32Float | Format::Rgb32Uint | Format::Rgb32Sint
    )
}

/// The WGSL scalar type of a three-channel 32-bit format's channels.
fn scalar(format: Format) -> &'static str {
    match format {
        Format::Rgb32Uint => "u32",
        Format::Rgb32Sint => "i32",
        _ => "f32",
    }
}

/// The copy programs of a three-channel 32-bit format: each channel's bits moved as they are, the
/// fourth channel one.
fn three_channel_program(format: Format, into: bool, three_d: bool) -> String {
    let t = scalar(format);
    // A bitcast to its own type is the value itself (WGSL allows it), so `u32` takes one too.
    let (to_t, to_u) = (format!("bitcast<{t}>"), "bitcast<vec4u>");
    if into {
        format!(
            "@group(0) @binding(0) var<uniform> at: vec4<u32>;\n\
             @group(0) @binding(1) var src: texture_2d<u32>;\n\
             fn bits(i: u32, j: u32) -> {t} {{ return {to_t}(textureLoad(src, vec2u(i, j), 0).x); }}\n\
             @fragment fn convert(@builtin(position) p: vec4f) -> @location(0) vec4<{t}> {{\n\
                 let i = 3u * (u32(p.x) - at.x);\n\
                 let j = u32(p.y) - at.y;\n\
                 return vec4<{t}>(bits(i, j), bits(i + 1u, j), bits(i + 2u, j), {t}(1));\n\
             }}\n"
        )
    } else {
        let (texture, at) = if three_d {
            (
                format!("texture_3d<{t}>"),
                "vec3u(at.x + i / 3u, at.y + j, at.z)",
            )
        } else {
            (format!("texture_2d<{t}>"), "vec2u(at.x + i / 3u, at.y + j)")
        };
        format!(
            "@group(0) @binding(0) var<uniform> at: vec4<u32>;\n\
             @group(0) @binding(1) var src: {texture};\n\
             @fragment fn convert(@builtin(position) p: vec4f) -> @location(0) u32 {{\n\
                 let i = u32(p.x);\n\
                 let j = u32(p.y);\n\
                 let t = {to_u}(textureLoad(src, {at}, 0));\n\
                 let k = i % 3u;\n\
                 return select(select(t.x, t.y, k == 1u), t.z, k == 2u);\n\
             }}\n"
        )
    }
}

/// The sample type of the held texels a copy program of `format` reads.
pub(crate) fn held_sample_type(format: Format) -> wgpu::TextureSampleType {
    match format {
        Format::Rgb32Uint => wgpu::TextureSampleType::Uint,
        Format::Rgb32Sint => wgpu::TextureSampleType::Sint,
        _ => wgpu::TextureSampleType::Float { filterable: false },
    }
}

/// WGSL making `c`, the held texel's bytes in RGBA order, from `w`, the raw block, and `i`, the
/// texel's column from the region's start; as [`widen`] does.
fn widen_wgsl(format: Format) -> String {
    let bytes = "let b = vec4u(w & 255u, (w >> 8u) & 255u, (w >> 16u) & 255u, w >> 24u);";
    let odd = "(i & 1u) == 1u";
    match format {
        Format::A8Unorm => "let c = vec4u(0u, 0u, 0u, w);".into(),
        Format::Bgrx8Unorm | Format::Bgrx8UnormSrgb => {
            format!("{bytes} let c = vec4u(b.z, b.y, b.x, 255u);")
        }
        Format::Rgbg8Unorm => {
            format!("{bytes} let c = vec4u(b.x, select(b.y, b.w, {odd}), b.z, 255u);")
        }
        Format::Grgb8Unorm => {
            format!("{bytes} let c = vec4u(b.y, select(b.x, b.z, {odd}), b.w, 255u);")
        }
        _ => {
            // Every 16-bit packed format has red, green and blue bits; alpha is one where it has none.
            let (mut at, mut c) = (
                0,
                [String::new(), String::new(), String::new(), "255u".into()],
            );
            for (slot, bits) in [2, 1, 0, 3]
                .into_iter()
                .zip(fields(format))
                .filter(|(_, b)| *b > 0)
            {
                c[slot] = format!("repeat((w >> {at}u) & {}u, {bits}u)", (1u32 << bits) - 1);
                at += bits;
            }
            format!("let c = vec4u({});", c.join(", "))
        }
    }
}

/// WGSL making `w`, the raw block, from `texel(x, y)`, the held texels' bytes in RGBA order, at
/// column `i` and row `j` of the raw texture; the region is `at.w` texels wide. As [`pack`] does.
fn pack_wgsl(format: Format) -> String {
    let pair = "let p0 = texel(2u * i, j); let p1 = texel(min(2u * i + 1u, at.w - 1u), j);";
    match format {
        Format::A8Unorm => "let w = texel(i, j).w;".into(),
        Format::Bgrx8Unorm | Format::Bgrx8UnormSrgb => {
            "let t = texel(i, j); let w = t.z | (t.y << 8u) | (t.x << 16u) | (255u << 24u);".into()
        }
        Format::Rgbg8Unorm => {
            format!("{pair} let w = p0.x | (p0.y << 8u) | (p0.z << 16u) | (p1.y << 24u);")
        }
        Format::Grgb8Unorm => {
            format!("{pair} let w = p0.y | (p0.x << 8u) | (p1.y << 16u) | (p0.z << 24u);")
        }
        _ => {
            let (mut at, mut parts) = (0, Vec::new());
            for (c, bits) in ["t.z", "t.y", "t.x", "t.w"].into_iter().zip(fields(format)) {
                let max = (1u32 << bits) - 1;
                parts.push(format!("((({c} * {max}u + 127u) / 255u) << {at}u)"));
                at += bits;
            }
            format!("let t = texel(i, j); let w = {};", parts.join(" | "))
        }
    }
}

/// The fragment program of a copy by a draw between a converted format's raw blocks and its held
/// texels (`into` the held texture, or out of a 3D or 2D one), its entry point `convert`. A held
/// 8-bit value k is sampled as the float nearest k / 255, or as k times the float nearest 1 / 255;
/// either times 255, rounded once, is k or above it and below k + 1 (every k checked), so its whole
/// part is k.
pub(crate) fn program(format: Format, into: bool, three_d: bool) -> String {
    if three_channel(format) {
        return three_channel_program(format, into, three_d);
    }
    if into {
        format!(
            "@group(0) @binding(0) var<uniform> at: vec4<u32>;\n\
             @group(0) @binding(1) var src: texture_2d<u32>;\n\
             {REPEAT_WGSL}\
             @fragment fn convert(@builtin(position) p: vec4f) -> @location(0) vec4f {{\n\
                 let i = u32(p.x) - at.x;\n\
                 let j = u32(p.y) - at.y;\n\
                 let w = textureLoad(src, vec2u(i / {per}u, j), 0).x;\n\
                 {body}\n\
                 return vec4f(c) / 255.0;\n\
             }}\n",
            per = FORMAT_FACTS[format as usize].block.0,
            body = widen_wgsl(format),
        )
    } else {
        let (texture, at) = if three_d {
            ("texture_3d<f32>", "vec3u(at.x + x, at.y + y, at.z)")
        } else {
            ("texture_2d<f32>", "vec2u(at.x + x, at.y + y)")
        };
        format!(
            "@group(0) @binding(0) var<uniform> at: vec4<u32>;\n\
             @group(0) @binding(1) var src: {texture};\n\
             fn texel(x: u32, y: u32) -> vec4u {{\n\
                 return vec4u(textureLoad(src, {at}, 0) * 255.0);\n\
             }}\n\
             @fragment fn convert(@builtin(position) p: vec4f) -> @location(0) u32 {{\n\
                 let i = u32(p.x);\n\
                 let j = u32(p.y);\n\
                 {body}\n\
                 return w;\n\
             }}\n",
            body = pack_wgsl(format),
        )
    }
}

/// WGSL widening `x`, a code of `n` bits, to 8 by repeating its bits, as [`widen`] does: of 4 to 8
/// bits two copies fill the 8 (the second's top `8 - n` bits after the first); one bit is all eight.
/// The packed formats' codes are of 1, 4, 5 and 6 bits.
const REPEAT_WGSL: &str = "
fn repeat(x: u32, n: u32) -> u32 {
    if n == 1u { return x * 255u; }
    return (x << (8u - n)) | (x >> (2u * n - 8u));
}
";

/// The fragment program, entry point `quantise`, rounding each channel of a target of the packed
/// `format`, read from a copy of it bound at binding 0 (multisampled: per sample), to its own bits
/// and widening it back to 8 as [`widen`] does: `round(v * (2^n - 1))`, its bits repeated. The
/// 8-bit value it starts from adds at most `(2^n - 1) / 510` of a step to the half step of exact
/// rounding: 0.56 of a step for 5 bits, inside the specification's 0.6, and 0.62 for 6 bits.
pub(crate) fn quantise_program(format: Format, multisampled: bool) -> String {
    let (texture, sample, index) = QUANTISE_READS[usize::from(multisampled)];
    let [b, g, r, a] = fields(format);
    format!(
        "@group(0) @binding(0) var src: {texture};\n\
         {REPEAT_WGSL}\
         fn q(x: f32, n: u32) -> f32 {{\n\
             if n == 0u {{ return 1.0; }}\n\
             let top = (1u << n) - 1u;\n\
             return f32(repeat(u32(round(x * f32(top))), n)) / 255.0;\n\
         }}\n\
         @fragment fn quantise(@builtin(position) p: vec4f{sample}) -> @location(0) vec4f {{\n\
             let v = textureLoad(src, vec2u(p.xy), {index});\n\
             return vec4f(q(v.x, {r}u), q(v.y, {g}u), q(v.z, {b}u), q(v.w, {a}u));\n\
         }}\n"
    )
}

/// What a rounding program binds, the inputs its entry point adds and the sample it loads:
/// single-sampled, then multisampled (one invocation a sample).
const QUANTISE_READS: [(&str, &str, &str); 2] = [
    ("texture_2d<f32>", "", "0"),
    (
        "texture_multisampled_2d<f32>",
        ", @builtin(sample_index) s: u32",
        "s",
    ),
];

/// Bits of blue, green, red and alpha, from the lowest up, of a 16-bit packed format.
fn fields(format: Format) -> [u32; 4] {
    match format {
        Format::B5g6r5Unorm => [5, 6, 5, 0],
        Format::Bgr5a1Unorm => [5, 5, 5, 1],
        _ => [4, 4, 4, 4],
    }
}

/// Appends the blocks `packed` of `format` widened to texels of its held format: 16-bit channels'
/// bits repeated down to 8 bits, as the RTX 3080's Direct3D 11 loads them (up to 0.72 of an 8-bit
/// step from `v / (2^n - 1)`), a missing alpha one; two texels for each two-pixel block.
pub(crate) fn widen(format: Format, packed: &[u8], out: &mut Vec<u8>) {
    if three_channel(format) {
        let one = match format {
            Format::Rgb32Float => 1f32.to_bits(),
            _ => 1,
        };
        for t in packed.as_chunks::<12>().0 {
            out.extend_from_slice(t);
            out.extend(one.to_le_bytes());
        }
        return;
    }
    match format {
        Format::A8Unorm => out.extend(packed.iter().flat_map(|&a| [0, 0, 0, a])),
        Format::Bgrx8Unorm | Format::Bgrx8UnormSrgb => {
            out.extend(
                packed
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .flat_map(|t| [t[0], t[1], t[2], u8::MAX]),
            );
        }
        Format::Rgbg8Unorm | Format::Grgb8Unorm => {
            for p in packed.as_chunks::<4>().0 {
                let [r, g0, b, g1] = match format {
                    Format::Rgbg8Unorm => *p,
                    _ => [p[1], p[0], p[3], p[2]],
                };
                out.extend([r, g0, b, u8::MAX, r, g1, b, u8::MAX]);
            }
        }
        _ => {
            let f = fields(format);
            for t in packed.as_chunks::<2>().0 {
                let v = u32::from(u16::from_le_bytes(*t));
                let (mut bgra, mut at) = ([u8::MAX; 4], 0);
                for (c, bits) in bgra.iter_mut().zip(f).filter(|(_, bits)| *bits > 0) {
                    *c = repeated((v >> at) & ((1 << bits) - 1), bits);
                    at += bits;
                }
                out.extend([bgra[2], bgra[1], bgra[0], bgra[3]]);
            }
        }
    }
}

/// `x`, a code of `bits` bits (1, 4, 5 or 6), widened to 8 by repeating its bits, as
/// [`REPEAT_WGSL`] does: one bit is all eight; of more, the code then its top `8 - bits` bits.
/// The two parts share no bit, so they are added.
fn repeated(x: u32, bits: u32) -> u8 {
    if bits == 1 {
        return (x * 255) as u8;
    }
    ((x << (8 - bits)) + (x >> (2 * bits - 8))) as u8
}

/// Appends texels of the held format packed into `format`: each channel the nearest value of its
/// bits, BGRX's alpha one, a two-pixel block from two texels (a lone last texel taken for both).
pub(crate) fn pack(format: Format, texels: &[u8], out: &mut Vec<u8>) {
    if three_channel(format) {
        for t in texels.as_chunks::<16>().0 {
            out.extend_from_slice(&t[..12]);
        }
        return;
    }
    let texels = texels.as_chunks::<4>().0;
    match format {
        Format::A8Unorm => out.extend(texels.iter().map(|t| t[3])),
        Format::Bgrx8Unorm | Format::Bgrx8UnormSrgb => {
            out.extend(texels.iter().flat_map(|t| [t[0], t[1], t[2], u8::MAX]));
        }
        Format::Rgbg8Unorm | Format::Grgb8Unorm => {
            for pair in texels.chunks(2) {
                let (p0, p1) = (pair[0], pair[pair.len() - 1]);
                out.extend(match format {
                    Format::Rgbg8Unorm => [p0[0], p0[1], p0[2], p1[1]],
                    _ => [p0[1], p0[0], p1[1], p0[2]],
                });
            }
        }
        _ => {
            let f = fields(format);
            for t in texels {
                let (mut v, mut at) = (0u32, 0);
                for (c, bits) in [t[2], t[1], t[0], t[3]].into_iter().zip(f) {
                    let max = (1 << bits) - 1;
                    let full = u32::from(u8::MAX);
                    v |= ((u32::from(c) * max + full / 2) / full) << at;
                    at += bits;
                }
                out.extend((v as u16).to_le_bytes());
            }
        }
    }
}

/// Bytes of `texels` texels of `format` packed: whole blocks.
pub(crate) fn packed_bytes(format: Format, texels: u64) -> u64 {
    let (bw, _, bytes) = FORMAT_FACTS[format as usize].block;
    texels.div_ceil(u64::from(bw)) * u64::from(bytes)
}

/// A write into a converted texture: its texels widened on the host.
pub(crate) fn write_packed(
    gpu: &mut WebGpu,
    region: &TextureRegion<'_, WebGpu>,
    extent: Extent,
    data: &[u8],
    row_pitch: u32,
    rows_per_layer: u32,
    mode: WriteMode,
) {
    let Some(t) = texture_of(gpu, region.texture) else {
        return gpu.fail(GpuError::GONE);
    };
    let format = t.desc.format;
    if !region
        .origin
        .x
        .is_multiple_of(FORMAT_FACTS[format as usize].block.0)
    {
        return gpu.fail("a region of a two-pixel format starting inside a pair");
    }
    let row = packed_bytes(format, u64::from(extent.width)) as usize;
    let texel = held_bytes(format);
    let wide = (extent.width * texel) as usize;
    let mut texels =
        Vec::with_capacity(wide * extent.height as usize * extent.depth_or_layers as usize);
    for l in 0..extent.depth_or_layers as usize {
        for r in 0..extent.height as usize {
            let from = (l * rows_per_layer as usize + r) * row_pitch as usize;
            let Some(src) = data.get(from..from + row) else {
                return gpu
                    .fail("a write into a converted texture with fewer bytes than its extent");
            };
            let at = texels.len();
            widen(format, src, &mut texels);
            // A pair reaching past an odd level's edge gives one texel.
            texels.truncate(at + wide);
        }
    }
    gpu.record_slow_path(SlowPath::FormatConverted);
    write_texels(
        gpu,
        region,
        extent,
        &mut WriteSource::Owned(&texels),
        extent.width * texel,
        extent.height,
        mode,
    );
}

/// The first slice of `region` of a converted texture, after checking that the region lies
/// inside its level and starts on a block.
fn first_slice(
    gpu: &mut WebGpu,
    region: &TextureRegion<'_, WebGpu>,
    extent: Extent,
) -> Option<u32> {
    let Some(t) = texture_of(gpu, region.texture) else {
        gpu.fail(GpuError::GONE);
        return None;
    };
    if !region
        .origin
        .x
        .is_multiple_of(FORMAT_FACTS[t.desc.format as usize].block.0)
    {
        gpu.fail("a region of a two-pixel format starting inside a pair");
        return None;
    }
    let level = t.desc.level(region.mip);
    let first = if t.desc.dimension == TextureDimension::D3 {
        region.origin.z
    } else {
        region.layer
    };
    if region.origin.x + extent.width > level.width
        || region.origin.y + extent.height > level.height
        || first + extent.depth_or_layers > level.depth_or_layers
    {
        gpu.fail("a copy reaching past a converted texture's level");
        return None;
    }
    Some(first)
}

/// A texture for the raw blocks of `extent` texels of `format`, one layer a slice: sampled by a
/// draw widening them and drawn into by one packing them. It is copied to and from as well,
/// which every texture of an integer format allows (`create_texture` adds both copies).
fn raw_blocks(gpu: &mut WebGpu, format: Format, extent: Extent) -> Option<Texture> {
    let blocks = Extent {
        width: raw_width(format, extent.width),
        ..extent
    };
    let usage = TextureUsage::SAMPLE.union(TextureUsage::RENDER);
    let staged = own_texture(gpu, raw(format), blocks, usage)?;
    gpu.record_slow_path(SlowPath::FormatConverted);
    Some(staged)
}

/// Widens the raw blocks in `staged` into `region` of a converted texture (`into`), or packs
/// the region's texels into them.
fn convert_region(
    gpu: &mut WebGpu,
    region: &TextureRegion<'_, WebGpu>,
    first: u32,
    staged: &Texture,
    extent: Extent,
    into: bool,
) {
    let (Some(t), Some(staged)) = (texture_of(gpu, region.texture), texture_of(gpu, staged)) else {
        return gpu.fail(GpuError::GONE);
    };
    t.used_in.set(gpu.serial);
    let held = (
        &t.raw(),
        region.mip,
        first,
        [region.origin.x, region.origin.y],
    );
    convert_by_draw(gpu, t.desc.format, into, held, &staged.raw(), extent);
}

/// Texels of `format` one copy through a texture of raw blocks spans: whole blocks whose raw
/// bytes are a whole number of Direct3D 12 placements, so every run after the first starts
/// placed as Direct3D 12 wants; and few enough that the raw texture, widened by the texels of
/// one placement (where Direct3D 12 implementations move an unplaced copy back to a placed
/// offset), stays within `widest`, the device's widest 2D texture. At least one block.
pub(crate) fn raw_run(format: Format, widest: u32) -> u32 {
    let bw = FORMAT_FACTS[format as usize].block.0;
    let placement =
        (DX12_PLACEMENT_ALIGNMENT / u64::from(FORMAT_FACTS[raw(format) as usize].block.2)) as u32;
    let blocks = widest.saturating_sub(placement) / raw_width(format, bw);
    (blocks / placement * placement).max(1) * bw
}

/// The first column and the width of each run, [`raw_run`] texels or what is left, that a copy
/// `width` texels wide is made in.
fn runs(gpu: &WebGpu, format: Format, width: u32) -> Vec<(u32, u32)> {
    let run = raw_run(format, gpu.device.limits().max_texture_dimension_2d);
    (0..width)
        .step_by(run as usize)
        .map(|x| (x, run.min(width - x)))
        .collect()
}

/// A copy between a buffer and a converted texture, on the GPU, in runs of columns as wide as
/// [`raw_run`] allows: the buffer's bytes copied into a texture of their own ([`raw`])
/// and widened into the texture by a draw, or the texture's texels packed into one by a draw
/// and copied out.
pub(crate) fn copy_buffer_packed(
    gpu: &mut WebGpu,
    buffer: &CopyBufferTexture<'_, WebGpu>,
    region: &TextureRegion<'_, WebGpu>,
    extent: Extent,
    to_texture: bool,
) {
    let Some(t) = texture_of(gpu, region.texture) else {
        return gpu.fail(GpuError::GONE);
    };
    let format = t.desc.format;
    for (x, width) in runs(gpu, format, extent.width) {
        let part = CopyBufferTexture {
            buffer: buffer.buffer,
            offset: buffer.offset + packed_bytes(format, u64::from(x)),
            row_pitch: buffer.row_pitch,
            rows_per_layer: buffer.rows_per_layer,
        };
        let at = moved(region, x);
        copy_buffer_packed_run(gpu, &part, &at, Extent { width, ..extent }, to_texture);
    }
}

fn copy_buffer_packed_run(
    gpu: &mut WebGpu,
    buffer: &CopyBufferTexture<'_, WebGpu>,
    region: &TextureRegion<'_, WebGpu>,
    extent: Extent,
    to_texture: bool,
) {
    let Some(t) = texture_of(gpu, region.texture) else {
        return gpu.fail(GpuError::GONE);
    };
    let format = t.desc.format;
    let Some(first) = first_slice(gpu, region, extent) else {
        return;
    };
    let Some(staged) = raw_blocks(gpu, format, extent) else {
        return;
    };
    let blocks = Extent {
        width: raw_width(format, extent.width),
        ..extent
    };
    let at = at_origin(&staged);
    if to_texture {
        copy_rows(gpu, buffer, &at, blocks, true);
        convert_region(gpu, region, first, &staged, extent, true);
    } else {
        convert_region(gpu, region, first, &staged, extent, false);
        copy_rows(gpu, buffer, &at, blocks, false);
    }
    forget_texture(gpu, &staged);
}

/// A copy between textures of different formats of equal blocks of which one is converted, on
/// the GPU: through a texture of the raw blocks, packed into it from a converted source or
/// copied from another, and widened from it into a converted destination or copied into
/// another.
pub(crate) fn copy_packed(
    gpu: &mut WebGpu,
    src: &TextureRegion<'_, WebGpu>,
    dst: &TextureRegion<'_, WebGpu>,
    extent: Extent,
) {
    let (Some(s), Some(d)) = (texture_of(gpu, src.texture), texture_of(gpu, dst.texture)) else {
        return gpu.fail(GpuError::GONE);
    };
    let (sf, df) = (s.desc.format, d.desc.format);
    if FORMAT_FACTS[sf as usize].block != FORMAT_FACTS[df as usize].block {
        return gpu.fail("a copy between a converted format and one of another texel size");
    }
    for (x, width) in runs(gpu, sf, extent.width) {
        copy_packed_run(
            gpu,
            &moved(src, x),
            &moved(dst, x),
            Extent { width, ..extent },
        );
    }
}

fn copy_packed_run(
    gpu: &mut WebGpu,
    src: &TextureRegion<'_, WebGpu>,
    dst: &TextureRegion<'_, WebGpu>,
    extent: Extent,
) {
    let (Some(s), Some(d)) = (texture_of(gpu, src.texture), texture_of(gpu, dst.texture)) else {
        return gpu.fail(GpuError::GONE);
    };
    let (sf, df) = (s.desc.format, d.desc.format);
    let (from, to) = (held(sf).is_some(), held(df).is_some());
    let Some(src_first) = first_slice(gpu, src, extent) else {
        return;
    };
    let Some(dst_first) = first_slice(gpu, dst, extent) else {
        return;
    };
    let Some(staged) = raw_blocks(gpu, sf, extent) else {
        return;
    };
    let at = at_origin(&staged);
    if from {
        convert_region(gpu, src, src_first, &staged, extent, false);
    } else {
        copy_texture_impl(gpu, src, &at, extent);
    }
    if to {
        convert_region(gpu, dst, dst_first, &staged, extent, true);
    } else {
        copy_texture_impl(gpu, &at, dst, extent);
    }
    forget_texture(gpu, &staged);
}

/// `region` moved `x` texels to the right.
fn moved<'a>(region: &TextureRegion<'a, WebGpu>, x: u32) -> TextureRegion<'a, WebGpu> {
    TextureRegion {
        texture: region.texture,
        mip: region.mip,
        layer: region.layer,
        origin: Origin {
            x: region.origin.x + x,
            ..region.origin
        },
        stencil: region.stencil,
    }
}

/// One primitive of a draw, drawn alone where a blend reads a packed target, so that each
/// primitive's blend reads what the one before it left rounded to the format's bits
/// (`PackedTargetReadByBlend`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Piece {
    /// Its vertices, or its indices in an indexed draw.
    pub(crate) range: std::ops::Range<u32>,
    pub(crate) instance: u32,
    /// A strip's odd triangle, whose facing the strip reverses and a draw of its own does not.
    pub(crate) odd: bool,
}

/// The vertices each primitive of `topology` takes.
fn vertices_per_primitive(topology: wgpu::PrimitiveTopology) -> u32 {
    use wgpu::PrimitiveTopology as T;
    /// A triangle's corners.
    const CORNERS: u32 = 3;
    match topology {
        T::PointList => 1,
        T::LineList | T::LineStrip => 2,
        T::TriangleList | T::TriangleStrip => CORNERS,
    }
}

/// The runs of `vertices`, or of the indices there, whose neighbours make primitives of `topology`: all of them, or a strip's
/// between its restart indices, which `cuts` marks by position from the first. A run too short for a primitive is left out.
pub(crate) fn runs_of(
    topology: wgpu::PrimitiveTopology,
    vertices: std::ops::Range<u32>,
    cuts: &[bool],
) -> Vec<std::ops::Range<u32>> {
    let mut runs = Vec::new();
    let mut start = vertices.start;
    for (at, _) in vertices.clone().zip(cuts).filter(|(_, cut)| **cut) {
        runs.push(start..at);
        start = at + 1;
    }
    runs.push(start..vertices.end);
    runs.retain(|run| run.len() >= vertices_per_primitive(topology) as usize);
    runs
}

/// The primitives of `runs` ([`runs_of`]), instance by instance, in the order they are rasterised. Each is made as it is asked
/// for: a guest names any number of them, and no list holds them.
pub(crate) fn pieces(
    topology: wgpu::PrimitiveTopology,
    runs: &[std::ops::Range<u32>],
    instances: std::ops::Range<u32>,
) -> impl Iterator<Item = Piece> {
    let n = vertices_per_primitive(topology);
    // A strip's next primitive starts one vertex on, a list's past the last one's.
    let step = if topology.is_strip() { 1 } else { n };
    let turns = topology == wgpu::PrimitiveTopology::TriangleStrip;
    // No instance of a draw without a primitive is counted through.
    let instances = if runs.is_empty() { 0..0 } else { instances };
    instances.flat_map(move |instance| {
        runs.iter().flat_map(move |run| {
            (0..(run.end - run.start - n) / step + 1).map(move |i| {
                let start = run.start + i * step;
                Piece {
                    range: start..start + n,
                    instance,
                    odd: turns && !i.is_multiple_of(2),
                }
            })
        })
    })
}

/// The whole of a texture's first level and layer, as a copy names it.
fn at_origin(texture: &Texture) -> TextureRegion<'_, WebGpu> {
    TextureRegion {
        texture,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lists split into whole primitives, strips into every primitive they make, restarting at each
    /// cut, with odd triangles counted from the strip's start; instances follow one another.
    #[test]
    fn draws_split_into_their_primitives_in_order() {
        use wgpu::PrimitiveTopology as T;
        let ranges = |topology, vertices, instances, cuts: &[bool]| -> Vec<(u32, u32, u32, bool)> {
            pieces(topology, &runs_of(topology, vertices, cuts), instances)
                .map(|p| (p.range.start, p.range.end, p.instance, p.odd))
                .collect()
        };
        assert_eq!(
            ranges(T::TriangleList, 2..9, 0..2, &[]),
            [
                (2, 5, 0, false),
                (5, 8, 0, false),
                (2, 5, 1, false),
                (5, 8, 1, false)
            ]
        );
        assert_eq!(
            ranges(T::TriangleStrip, 0..5, 3..4, &[]),
            [(0, 3, 3, false), (1, 4, 3, true), (2, 5, 3, false)]
        );
        // Vertices 10 to 21, cut at 13, 16, 17 and 21: runs of three, two, none and three, and none after the last.
        let cut = [3, 6, 7, 11];
        let cuts: Vec<bool> = (0..12).map(|at| cut.contains(&at)).collect();
        let made = [(10, 13, false), (18, 21, false)];
        assert_eq!(
            ranges(T::TriangleStrip, 10..22, 4..6, &cuts),
            [4, 5]
                .map(|i| made.map(|(a, b, odd)| (a, b, i, odd)))
                .concat()
        );
        // One cut: each strip counts its own odd triangles.
        let cuts: Vec<bool> = (0..9).map(|at| at == 4).collect();
        assert_eq!(
            ranges(T::TriangleStrip, 10..19, 0..1, &cuts),
            [
                (10, 13, 0, false),
                (11, 14, 0, true),
                (15, 18, 0, false),
                (16, 19, 0, true)
            ]
        );
        assert_eq!(
            ranges(T::LineStrip, 0..6, 0..1, &[false, false, false, true]),
            [(0, 2, 0, false), (1, 3, 0, false), (4, 6, 0, false)]
        );
        assert_eq!(
            ranges(T::LineList, 1..6, 7..8, &[]),
            [(1, 3, 7, false), (3, 5, 7, false)]
        );
        assert_eq!(
            ranges(T::PointList, 4..6, 0..2, &[]),
            [
                (4, 5, 0, false),
                (5, 6, 0, false),
                (4, 5, 1, false),
                (5, 6, 1, false)
            ]
        );
    }

    /// However many primitives a guest names, only those asked for are made, and none where no run makes one, whatever number of
    /// instances there are: the first two and the last of a draw up to the largest number are told at once.
    #[test]
    fn primitives_past_any_list_are_made_one_at_a_time() {
        use wgpu::PrimitiveTopology as T;
        let far = u32::MAX;
        for (topology, first, second) in [
            (T::PointList, 0..1, 1..2),
            (T::LineList, 0..2, 2..4),
            (T::TriangleList, 0..3, 3..6),
            (T::LineStrip, 0..2, 1..3),
            (T::TriangleStrip, 0..3, 1..4),
        ] {
            let runs = runs_of(topology, 0..far, &[]);
            let two: Vec<_> = pieces(topology, &runs, 0..far).take(2).collect();
            assert_eq!([&two[0].range, &two[1].range], [&first, &second]);
            let n = first.len() as u32;
            for few in [0..0, 5..5, 5..4 + n] {
                assert_eq!(runs_of(topology, few, &[]), [], "{topology:?}");
            }
            assert_eq!(pieces(topology, &[], 0..far).count(), 0, "{topology:?}");
            let end = runs_of(topology, far - n..far, &[]);
            let last: Vec<_> = pieces(topology, &end, far - 1..far).collect();
            let want = Piece {
                range: far - n..far,
                instance: far - 1,
                odd: false,
            };
            assert_eq!(last, [want], "{topology:?}");
        }
    }

    /// Every value of every converted format comes back from its widened form exactly.
    #[test]
    fn packing_the_widened_texels_gives_every_value_back() {
        let all: Vec<u8> = (0..=u16::MAX).flat_map(u16::to_le_bytes).collect();
        let bytes: Vec<u8> = (0..=u8::MAX).collect();
        let pairs: Vec<u8> = (0..=u16::MAX)
            .flat_map(|v| [v as u8, 7, (v >> 8) as u8, 200])
            .collect();
        let bgrx: Vec<u8> = bytes.iter().flat_map(|&v| [v, !v, v / 3, 255]).collect();
        let triples: Vec<u8> = (0..12 * 256).map(|i| (i * 7 % 251) as u8).collect();
        for (format, texels) in [
            (Format::A8Unorm, &bytes),
            (Format::B5g6r5Unorm, &all),
            (Format::Bgr5a1Unorm, &all),
            (Format::Bgra4Unorm, &all),
            (Format::Rgbg8Unorm, &pairs),
            (Format::Grgb8Unorm, &pairs),
            (Format::Bgrx8Unorm, &bgrx),
            (Format::Bgrx8UnormSrgb, &bgrx),
            (Format::Rgb32Float, &triples),
            (Format::Rgb32Uint, &triples),
            (Format::Rgb32Sint, &triples),
        ] {
            let mut wide = Vec::new();
            widen(format, texels, &mut wide);
            let mut back = Vec::new();
            pack(format, &wide, &mut back);
            assert_eq!(&back, texels, "{format:?}");
        }
    }

    /// Every copy program of every converted format is valid WGSL for WebGPU.
    #[test]
    fn copy_programs_are_valid() {
        use Format::*;
        for format in [
            A8Unorm,
            Bgrx8Unorm,
            Bgrx8UnormSrgb,
            B5g6r5Unorm,
            Bgr5a1Unorm,
            Bgra4Unorm,
            Rgbg8Unorm,
            Grgb8Unorm,
            Rgb32Float,
            Rgb32Uint,
            Rgb32Sint,
        ] {
            for (into, three_d) in [(true, false), (false, false), (false, true)] {
                let source = program(format, into, three_d);
                let module = naga::front::wgsl::parse_str(&source)
                    .unwrap_or_else(|e| panic!("{format:?} {into}: {}\n{source}", e.message()));
                naga::valid::Validator::new(
                    naga::valid::ValidationFlags::all(),
                    naga::valid::Capabilities::empty(),
                )
                .validate(&module)
                .unwrap_or_else(|e| panic!("{format:?} {into}: {e:?}\n{source}"));
            }
        }
    }

    /// A run of each raw texel size (1, 2 and 4 bytes, and three 4-byte words for one texel) at
    /// widths 16,384, 8,192, 300 and 100: whole Direct3D 12 placements of raw bytes (512 of
    /// them: 512, 256 and 128 raw texels) after one placement is kept free, and one block where
    /// no placement fits. `A8Unorm`: (16,384 - 512) / 512 = 31 placements, 15,872 texels.
    /// `B5g6r5Unorm`: 63 of 256, 16,128. `Rgbg8Unorm` (two texels a 4-byte block): 127 of 128
    /// blocks, 32,512 texels. `Rgb32Float` (3 raw texels each): 16,256 / 3 = 5,418 texels, 42
    /// placements, 5,376.
    #[test]
    fn copies_run_in_whole_placements_that_fit_the_widest_texture() {
        for (format, want) in [
            (Format::A8Unorm, [15_872, 7_680, 1, 1]),
            (Format::B5g6r5Unorm, [16_128, 7_936, 1, 1]),
            (Format::Rgbg8Unorm, [32_512, 16_128, 256, 2]),
            (Format::Rgb32Float, [5_376, 2_688, 1, 1]),
        ] {
            assert_eq!(
                [16_384, 8_192, 300, 100].map(|widest| raw_run(format, widest)),
                want,
                "{format:?}"
            );
        }
    }

    /// Every code of 1, 4, 5 and 6 bits widened to 8 is its bits followed by its top bits again,
    /// written out bit by bit here: 0b10110 (5 bits) is 0b10110_101, 0b101101 (6 bits)
    /// 0b101101_10, 0b1011 (4 bits) 0b1011_1011, and one bit is all eight.
    #[test]
    fn every_code_widens_to_its_bits_repeated() {
        assert_eq!(
            [
                repeated(0b10110, 5),
                repeated(0b101101, 6),
                repeated(0b1011, 4),
                repeated(1, 1),
                repeated(0, 1)
            ],
            [0b1011_0101, 0b1011_0110, 0b1011_1011, 255, 0]
        );
        for bits in [1, 4, 5, 6] {
            for x in 0..1u32 << bits {
                // Eight bits taken from the top of the code repeated.
                let wide = (0..8).fold(0, |w, k| {
                    let bit = (x >> (bits - 1 - k % bits)) & 1;
                    w << 1 | bit
                });
                assert_eq!(u32::from(repeated(x, bits)), wide, "{x} of {bits} bits");
            }
        }
    }

    /// Three-channel 32-bit texels keep their bytes and read one in the fourth channel.
    #[test]
    fn three_channels_widen_with_alpha_one() {
        let texel: Vec<u8> = (1..=12).collect();
        for (format, one) in [
            (Format::Rgb32Float, 1f32.to_bits()),
            (Format::Rgb32Uint, 1),
            (Format::Rgb32Sint, 1),
        ] {
            let mut out = Vec::new();
            widen(format, &texel, &mut out);
            assert_eq!(&out[..12], &texel[..], "{format:?}");
            assert_eq!(out[12..], one.to_le_bytes(), "{format:?}");
        }
    }

    /// Widened channels repeat their bits (3 of 31 is 24, where the nearest byte is 25); a missing
    /// alpha is one, and 8-bit alpha keeps no colour.
    #[test]
    fn widened_channels_repeat_their_bits() {
        let mut out = Vec::new();
        // B5G6R5: blue 3, green 32, red 1.
        widen(
            Format::B5g6r5Unorm,
            &(3u16 | 32 << 5 | 1 << 11).to_le_bytes(),
            &mut out,
        );
        assert_eq!(out, [8, 130, 24, 255]);
        out.clear();
        // B5G5R5A1: alpha clear; B4G4R4A4: alpha 5 of 15.
        widen(Format::Bgr5a1Unorm, &(16u16 << 10).to_le_bytes(), &mut out);
        widen(
            Format::Bgra4Unorm,
            &(5u16 << 12 | 15).to_le_bytes(),
            &mut out,
        );
        widen(Format::A8Unorm, &[7], &mut out);
        assert_eq!(out, [132, 0, 0, 0, 0, 0, 255, 85, 0, 0, 0, 7]);
        out.clear();
        // Two pixels each: R, G0, B, G1 and G0, R, G1, B; BGRX's X read as one.
        widen(Format::Rgbg8Unorm, &[1, 2, 3, 4], &mut out);
        widen(Format::Grgb8Unorm, &[1, 2, 3, 4], &mut out);
        widen(Format::Bgrx8Unorm, &[1, 2, 3, 4], &mut out);
        assert_eq!(
            out,
            [
                1, 2, 3, 255, 1, 4, 3, 255, 2, 1, 4, 255, 2, 3, 4, 255, 1, 2, 3, 255
            ]
        );
    }
}
