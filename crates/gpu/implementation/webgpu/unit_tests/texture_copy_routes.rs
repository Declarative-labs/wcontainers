//! The rules that pick a route for a copy between textures and for a read back of depth.
//!
//! Each is stated where its answer shows: the texels, and the slow paths taken.
//!
//! WebGPU copies between two subresources itself, depth and stencil only whole and between
//! equal formats; regions of one subresource go through a buffer (`CopyWithinTexture`); a
//! 3D texture's slices are one subresource. Depth it cannot copy is drawn
//! (`DepthWrittenByDraw`, `StencilWrittenByDraw`), and depth it cannot copy out (part of a level)
//! is drawn into a colour texture first (`DepthReadByDraw`). Copies the interface does not name
//! (a combined format and another, a format outside the destination's typeless group), copies
//! breaking the usage rules, and the multisampled copies by a draw this back end has not built
//! are refused before any work is recorded.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;

use wcontainers_gpu::{
    Gpu, caps::FormatUse, error::DeviceStatus, error::LossReason, format::Format, resource::Extent,
    resource::Origin, resource::ReadSource, resource::TextureDesc, resource::TextureDimension,
    resource::TextureRegion, resource::TextureUsage, resource::WriteMode, slow::SlowPath,
};
use wcontainers_gpu_webgpu::WebGpu;

type Tex = <WebGpu as Gpu>::Texture;

const REFUSED: DeviceStatus = DeviceStatus::Lost(LossReason::Error);

const ALL: TextureUsage = TextureUsage::RENDER
    .union(TextureUsage::SAMPLE)
    .union(TextureUsage::COPY_SRC)
    .union(TextureUsage::COPY_DST);

fn device() -> WebGpu {
    let backends = match std::env::var("WEBGPU_API").as_deref() {
        Ok("dx12") => wgpu::Backends::DX12,
        Ok("vulkan") => wgpu::Backends::VULKAN,
        Ok("metal") => wgpu::Backends::METAL,
        _ => wgpu::Backends::PRIMARY,
    };
    pollster::block_on(draw::device(backends))
        .expect("a GPU adapter")
        .0
}

struct Made {
    dimension: TextureDimension,
    format: Format,
    size: [u32; 3],
    mips: u32,
    samples: u32,
    usage: TextureUsage,
}

const fn d2(format: Format, size: [u32; 3]) -> Made {
    Made {
        dimension: TextureDimension::D2,
        format,
        size,
        mips: 1,
        samples: 1,
        usage: ALL,
    }
}

fn texture(b: &mut WebGpu, m: Made) -> Tex {
    b.create_texture(&TextureDesc {
        dimension: m.dimension,
        format: m.format,
        width: m.size[0],
        height: m.size[1],
        depth_or_layers: m.size[2],
        mip_levels: m.mips,
        samples: m.samples,
        usage: m.usage,
        cube: false,
        reinterpret: false,
    })
    .unwrap()
}

fn at(texture: &Tex, mip: u32, layer: u32, origin: [u32; 3]) -> TextureRegion<'_, WebGpu> {
    TextureRegion {
        texture,
        mip,
        layer,
        origin: Origin {
            x: origin[0],
            y: origin[1],
            z: origin[2],
        },
        stencil: false,
    }
}

fn extent(width: u32, height: u32, layers: u32) -> Extent {
    Extent {
        width,
        height,
        depth_or_layers: layers,
    }
}

/// Writes 4-byte texels of a region, rows packed.
fn write(b: &mut WebGpu, region: &TextureRegion<'_, WebGpu>, e: Extent, bytes: &[u8]) {
    b.write_texture(region, e, bytes, e.width * 4, e.height, WriteMode::Ordered);
}

/// Reads 4-byte texels of a region, rows packed.
fn read(b: &mut WebGpu, region: TextureRegion<'_, WebGpu>, e: Extent) -> Vec<u8> {
    let mut got = vec![0; (e.width * e.height * e.depth_or_layers * 4) as usize];
    b.read_back_now(&ReadSource::Texture { region, extent: e }, &mut got)
        .unwrap();
    got
}

fn slow(b: &mut WebGpu, path: SlowPath) -> u64 {
    b.slow_paths().counts[path as usize]
}

/// The texels of a region of `e` cut from `full`, whose rows are `width` texels of 4 bytes.
fn cut(full: &[u8], width: u32, origin: [u32; 2], e: Extent) -> Vec<u8> {
    let mut out = Vec::new();
    for y in origin[1]..origin[1] + e.height {
        let row = (y * width + origin[0]) as usize * 4;
        out.extend_from_slice(&full[row..row + e.width as usize * 4]);
    }
    out
}

/// Distinct texels for layer `layer` of a 4 by 4 region.
fn texels(layer: u8) -> Vec<u8> {
    (0..64u8)
        .map(|i| i.wrapping_mul(3).wrapping_add(layer * 64))
        .collect()
}

/// Copies between distinct layers of one level go straight, and within one through a buffer.
///
/// The layers may be next to each other either way. Regions of one layer go through a buffer, as
/// do slices of a 3D texture, which are one subresource.
#[test]
fn copies_between_layers_go_straight_and_within_one_through_a_buffer() {
    let mut b = device();
    let t = texture(&mut b, d2(Format::Rgba8Unorm, [4, 4, 4]));
    let fill = |b: &mut WebGpu, t: &Tex| {
        for layer in 0..4 {
            write(
                b,
                &at(t, 0, layer, [0; 3]),
                extent(4, 4, 1),
                &texels(layer as u8),
            );
        }
    };
    for (from, to) in [(0, 2), (2, 0)] {
        fill(&mut b, &t);
        let within = slow(&mut b, SlowPath::CopyWithinTexture);
        b.copy_texture(
            &at(&t, 0, from, [0; 3]),
            &at(&t, 0, to, [0; 3]),
            extent(4, 4, 2),
        );
        assert_eq!(
            slow(&mut b, SlowPath::CopyWithinTexture),
            within,
            "{from} to {to}"
        );
        let got = read(&mut b, at(&t, 0, to, [0; 3]), extent(4, 4, 2));
        let want = [texels(from as u8), texels(from as u8 + 1)].concat();
        assert_eq!(got, want, "layers {from} to {to}");
    }
    // Two halves of one layer.
    fill(&mut b, &t);
    let within = slow(&mut b, SlowPath::CopyWithinTexture);
    b.copy_texture(
        &at(&t, 0, 1, [0; 3]),
        &at(&t, 0, 1, [2, 0, 0]),
        extent(2, 4, 1),
    );
    assert_eq!(slow(&mut b, SlowPath::CopyWithinTexture), within + 1);
    let got = read(&mut b, at(&t, 0, 1, [0; 3]), extent(4, 4, 1));
    let old = texels(1);
    let want: Vec<u8> = (0..16)
        .flat_map(|i| {
            let (x, y) = (i % 4, i / 4);
            let from = if x < 2 { x } else { x - 2 };
            old[(y * 4 + from) * 4..(y * 4 + from) * 4 + 4].to_vec()
        })
        .collect();
    assert_eq!(got, want, "halves of one layer");
    // Slices of a 3D texture.
    let v = texture(
        &mut b,
        Made {
            dimension: TextureDimension::D3,
            usage: TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            ..d2(Format::Rgba8Unorm, [4, 4, 3])
        },
    );
    for z in 0..3 {
        write(
            &mut b,
            &at(&v, 0, 0, [0, 0, z]),
            extent(4, 4, 1),
            &texels(z as u8),
        );
    }
    let within = slow(&mut b, SlowPath::CopyWithinTexture);
    b.copy_texture(
        &at(&v, 0, 0, [0, 0, 0]),
        &at(&v, 0, 0, [0, 0, 2]),
        extent(4, 4, 1),
    );
    assert_eq!(slow(&mut b, SlowPath::CopyWithinTexture), within + 1);
    assert_eq!(
        read(&mut b, at(&v, 0, 0, [0, 0, 2]), extent(4, 4, 1)),
        texels(0)
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Two layers copied into a format of the same bits read otherwise land whole.
///
/// The copy (`rgba8uint` from `rgba8unorm`) goes through a buffer holding both layers.
#[test]
fn layers_copied_through_a_buffer_land_whole() {
    let mut b = device();
    let s = texture(&mut b, d2(Format::Rgba8Unorm, [4, 4, 2]));
    let d = texture(
        &mut b,
        Made {
            usage: TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            ..d2(Format::Rgba8Uint, [4, 4, 2])
        },
    );
    for layer in 0..2 {
        write(
            &mut b,
            &at(&s, 0, layer, [0; 3]),
            extent(4, 4, 1),
            &texels(layer as u8 + 1),
        );
    }
    let through = slow(&mut b, SlowPath::CopyThroughBuffer);
    b.copy_texture(
        &at(&s, 0, 0, [0; 3]),
        &at(&d, 0, 0, [0; 3]),
        extent(4, 4, 2),
    );
    assert_eq!(slow(&mut b, SlowPath::CopyThroughBuffer), through + 1);
    let got = read(&mut b, at(&d, 0, 0, [0; 3]), extent(4, 4, 2));
    assert_eq!(got, [texels(1), texels(2)].concat());
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// The 32-bit float texels of a 4 by 4 level of depth, k / 64 at texel k.
fn depth_texels() -> Vec<u8> {
    (0..16u32)
        .flat_map(|k| (k as f32 / 64.0).to_le_bytes())
        .collect()
}

/// A whole depth level past the first is copied and read back by WebGPU itself, not drawn.
///
/// Part of a level is read back by a draw, also when it spans the level's whole height.
#[test]
fn whole_depth_levels_past_the_first_are_copied_and_read_straight() {
    let mut b = device();
    let made = || Made {
        mips: 2,
        ..d2(Format::Depth32Float, [8, 8, 1])
    };
    let s = texture(&mut b, made());
    let d = texture(&mut b, made());
    let level = extent(4, 4, 1);
    write(&mut b, &at(&s, 1, 0, [0; 3]), level, &depth_texels());
    let (written, read_by_draw) = (
        slow(&mut b, SlowPath::DepthWrittenByDraw),
        slow(&mut b, SlowPath::DepthReadByDraw),
    );
    b.copy_texture(&at(&s, 1, 0, [0; 3]), &at(&d, 1, 0, [0; 3]), level);
    assert_eq!(
        slow(&mut b, SlowPath::DepthWrittenByDraw),
        written,
        "the copy was drawn"
    );
    assert_eq!(read(&mut b, at(&d, 1, 0, [0; 3]), level), depth_texels());
    assert_eq!(
        slow(&mut b, SlowPath::DepthReadByDraw),
        read_by_draw,
        "the read was drawn"
    );
    // Columns 1 to 3, every row.
    let part = extent(3, 4, 1);
    let got = read(&mut b, at(&d, 1, 0, [1, 0, 0]), part);
    assert_eq!(got, cut(&depth_texels(), 4, [1, 0], part));
    assert_eq!(slow(&mut b, SlowPath::DepthReadByDraw), read_by_draw + 1);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Runs `copy` on a fresh pair of textures and states it was refused with no draw recorded.
fn refused(b: &mut WebGpu, what: &str, copy: impl FnOnce(&mut WebGpu)) {
    let paths = [
        SlowPath::DepthWrittenByDraw,
        SlowPath::StencilWrittenByDraw,
        SlowPath::DepthReadByDraw,
        SlowPath::CopyThroughBuffer,
    ];
    let before = paths.map(|p| slow(b, p));
    copy(b);
    assert_eq!(b.status(), REFUSED, "{what}");
    assert_eq!(paths.map(|p| slow(b, p)), before, "{what} recorded work");
    b.submit();
    *b.lost.lock().unwrap() = None;
}

/// Copies the interface does not name are refused.
///
/// These are a combined depth-stencil format and a depth format either way (24-bit and, where the
/// device has it, 32-bit float), depth from a format outside its typeless group, and colour formats of texels of other sizes.
#[test]
fn copies_between_other_groups_are_refused() {
    let mut b = device();
    let mut pairs = vec![
        (Format::Depth24PlusStencil8, Format::Depth24Plus),
        (Format::Depth24Plus, Format::Depth24PlusStencil8),
        (Format::R16Float, Format::Depth32Float),
        (Format::R32Float, Format::Depth16Unorm),
        (Format::R8Unorm, Format::Rgba8Unorm),
        (Format::B5g6r5Unorm, Format::Rgba8Unorm),
    ];
    if b.caps().formats.uses[Format::Depth32FloatStencil8 as usize]
        .contains(FormatUse::DEPTH_STENCIL)
    {
        pairs.extend([
            (Format::Depth32FloatStencil8, Format::Depth32Float),
            (Format::Depth32Float, Format::Depth32FloatStencil8),
        ]);
    }
    for (from, to) in pairs {
        let s = texture(&mut b, d2(from, [4, 4, 1]));
        let d = texture(&mut b, d2(to, [4, 4, 1]));
        refused(&mut b, &format!("{from:?} to {to:?}"), |b| {
            b.copy_texture(
                &at(&s, 0, 0, [0; 3]),
                &at(&d, 0, 0, [0; 3]),
                extent(4, 4, 1),
            );
        });
    }
}

/// A draw writes depth or stencil only from and into textures it can use.
///
/// A draw needs a single-sampled source and destination, the source made to be copied from and
/// the destination to be copied into: each one breaking that alone is refused before anything is
/// drawn.
#[test]
fn depth_and_stencil_copies_by_a_draw_are_refused_when_they_cannot_be_drawn() {
    let mut b = device();
    for format in [Format::Depth32Float, Format::Stencil8] {
        let single = || d2(format, [4, 4, 1]);
        let sampled = || Made {
            samples: 4,
            usage: TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            ..d2(format, [4, 4, 1])
        };
        let cases = [
            ("a multisampled source", sampled(), single()),
            ("a multisampled destination", single(), sampled()),
            (
                "a source not copied from",
                Made {
                    usage: TextureUsage::RENDER | TextureUsage::COPY_DST,
                    ..single()
                },
                single(),
            ),
            (
                "a destination not copied into",
                single(),
                Made {
                    usage: TextureUsage::SAMPLE | TextureUsage::COPY_SRC,
                    ..single()
                },
            ),
        ];
        for (what, from, to) in cases {
            let s = texture(&mut b, from);
            let d = texture(&mut b, to);
            refused(&mut b, &format!("{format:?}: {what}"), |b| {
                b.copy_texture(
                    &at(&s, 0, 0, [1, 1, 0]),
                    &at(&d, 0, 0, [1, 1, 0]),
                    extent(2, 2, 1),
                );
            });
        }
    }
}

/// A draw reads part of a depth level only from a texture it can use.
///
/// Part of a depth level is read back by a draw only from a single-sampled texture made to be
/// copied from; otherwise the read back is refused before anything is drawn.
#[test]
fn depth_read_backs_by_a_draw_are_refused_when_they_cannot_be_drawn() {
    let mut b = device();
    let cases = [
        (
            "multisampled",
            Made {
                samples: 4,
                usage: TextureUsage::RENDER | TextureUsage::COPY_SRC,
                ..d2(Format::Depth32Float, [4, 4, 1])
            },
        ),
        (
            "not copied from",
            Made {
                usage: TextureUsage::RENDER | TextureUsage::COPY_DST,
                ..d2(Format::Depth32Float, [4, 4, 1])
            },
        ),
    ];
    for (what, made) in cases {
        let t = texture(&mut b, made);
        refused(&mut b, what, |b| {
            let mut got = [0; 16];
            let answer = b.read_back_now(
                &ReadSource::Texture {
                    region: at(&t, 0, 0, [1, 1, 0]),
                    extent: extent(2, 2, 1),
                },
                &mut got,
            );
            assert!(answer.is_err(), "{what}");
        });
    }
}

/// Copies from three source formats make one depth program each.
///
/// Into `depth32float`, from `r32float`, `r32uint` and `r32sint`: three ways of reading; a copy
/// made again makes none.
#[test]
fn each_depth_draw_program_is_made_once() {
    let mut b = device();
    let dst = texture(&mut b, d2(Format::Depth32Float, [4, 4, 1]));
    let before = b.counters().pipelines;
    let sources = [
        Format::R32Float,
        Format::R32Uint,
        Format::R32Sint,
        Format::R32Float,
    ];
    for (k, format) in sources.into_iter().enumerate() {
        let src = texture(&mut b, d2(format, [4, 4, 1]));
        write(&mut b, &at(&src, 0, 0, [0; 3]), extent(4, 4, 1), &[0; 64]);
        b.copy_texture(
            &at(&src, 0, 0, [0; 3]),
            &at(&dst, 0, 0, [0; 3]),
            extent(4, 4, 1),
        );
        assert_eq!(
            b.counters().pipelines - before,
            (k as u64 + 1).min(3),
            "after the copy from {format:?}"
        );
    }
    b.submit();
    assert_eq!(b.status(), DeviceStatus::Ok);
}
