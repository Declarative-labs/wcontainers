//! Block-compressed textures sampled natively and, on a device made without
//! `texture-compression-bc`, decoded (`BlockDecoded`): every BC format's seeded blocks, each level
//! loaded texel by texel on both devices and compared, and both read back as the blocks written,
//! also after copies between two BC textures, from a buffer, into a buffer, and from an
//! uncompressed texture whose texels are the blocks.
//!
//! Needs a GPU with BC (the RTX 3080 has it); `WEBGPU_API` as in unit_tests/scenes.rs;
//! `WEBGPU_SEED` picks the blocks and `WEBGPU_CASES` how many textures of seeded blocks each test
//! makes per format (default 1).

use vstd::prelude::Ghost;
use wcontainers_gpu::HeldBytes;
use wcontainers_graphics_test::scene;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;
use wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice;

#[allow(dead_code)]
#[path = "scenes/draw.rs"]
mod draw;

use wcontainers_gpu::{
    Gpu, caps::Features, caps::FormatUse, draw::ColorAttachment, draw::DrawCall, draw::DrawRange,
    draw::LoadOp, draw::PassDesc, draw::StoreOp, error::DeviceStatus, format::FORMAT_FACTS,
    format::Format, resource::BindingEntry, resource::BindingResource, resource::BufferDesc,
    resource::BufferUsage, resource::CopyBufferTexture, resource::Extent, resource::MapIntent,
    resource::Origin, resource::ReadSource, resource::TextureDesc, resource::TextureDimension,
    resource::TextureRegion, resource::TextureUsage, resource::TextureViewDesc,
    resource::ViewDimension, resource::WriteMode, shader::StageSet, slow::SlowPath,
    state::Topology,
};
use wcontainers_gpu_webgpu::WebGpu;

type B = WebGpu;

/// Level 0 of every texture: 3 by 2 blocks; level 1 is 2 by 1 blocks (6 by 4 texels), level 2 one
/// block holding 3 by 2 texels.
const SIZE: (u32, u32) = (12, 8);
const LEVELS: u32 = 3;

const LOAD_WGSL: &str = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 2.0 - 1.0, 0.0, 1.0);
}
@group(1) @binding(32) var t: texture_2d<f32>;
@fragment fn ps(@builtin(position) p: vec4f) -> @location(0) vec4f {
    return textureLoad(t, vec2i(p.xy), 0);
}
";

fn device_without(features: wgpu::Features) -> B {
    let backends = match std::env::var("WEBGPU_API").as_deref() {
        Ok("dx12") => wgpu::Backends::DX12,
        Ok("vulkan") => wgpu::Backends::VULKAN,
        Ok("metal") => wgpu::Backends::METAL,
        _ => wgpu::Backends::PRIMARY,
    };
    pollster::block_on(draw::device_without(&draw::instance(backends), features))
        .expect("a GPU adapter")
        .0
}

fn size(n: u32, mip: u32) -> u32 {
    (n >> mip).max(1)
}

/// A level's extent rounded up to whole blocks, as copies of BC textures cover it.
fn blocks_extent(mip: u32) -> Extent {
    Extent {
        width: size(SIZE.0, mip).next_multiple_of(4),
        height: size(SIZE.1, mip).next_multiple_of(4),
        depth_or_layers: 1,
    }
}

fn level_bytes(format: Format, mip: u32) -> usize {
    let e = blocks_extent(mip);
    (e.width / 4 * e.height / 4 * FORMAT_FACTS[format as usize].block.2) as usize
}

fn region(texture: &<B as Gpu>::Texture, mip: u32) -> TextureRegion<'_, B> {
    TextureRegion {
        texture,
        mip,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    }
}

fn bc_texture(b: &mut B, format: Format, levels: u32) -> <B as Gpu>::Texture {
    b.create_texture(&TextureDesc {
        dimension: TextureDimension::D2,
        format,
        width: SIZE.0,
        height: SIZE.1,
        depth_or_layers: 1,
        mip_levels: levels,
        samples: 1,
        usage: TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
        cube: false,
        reinterpret: false,
    })
    .expect("create_texture")
}

fn read(b: &mut B, src: &ReadSource<'_, B>, len: usize) -> Vec<u8> {
    let rb = b.read_back(src).expect("read_back");
    b.submit();
    b.wait_read(&rb);
    let mut out = vec![0; len];
    b.finish_read(rb, &mut out);
    out
}

fn read_level(b: &mut B, texture: &<B as Gpu>::Texture, format: Format, mip: u32) -> Vec<u8> {
    let src = ReadSource::Texture {
        region: region(texture, mip),
        extent: blocks_extent(mip),
    };
    read(b, &src, level_bytes(format, mip))
}

/// Every texel of one level, loaded by a program into an `rgba32float` target.
fn load_level(b: &mut B, texture: &<B as Gpu>::Texture, format: Format, mip: u32) -> Vec<f32> {
    let (w, h) = (size(SIZE.0, mip), size(SIZE.1, mip));
    load_layer(b, texture, format, (mip, 0), (w, h))
}

/// Every texel of one layer of a level `w` by `h` texels, loaded as [`load_level`] does.
fn load_layer(
    b: &mut B,
    texture: &<B as Gpu>::Texture,
    format: Format,
    (mip, layer): (u32, u32),
    (w, h): (u32, u32),
) -> Vec<f32> {
    let view = b
        .create_view(
            texture,
            &TextureViewDesc {
                format,
                dimension: ViewDimension::D2,
                base_mip: mip,
                mip_count: 1,
                base_layer: layer,
                layer_count: 1,
                stencil: false,
            },
        )
        .expect("create_view");
    load_through(b, &view, LOAD_WGSL, (w, h))
}

/// Every texel of slice `slice` of level `mip` of a 3D texture, `w` by `h` texels, loaded as
/// [`load_level`] does.
fn load_slice(
    b: &mut B,
    texture: &<B as Gpu>::Texture,
    format: Format,
    (mip, slice): (u32, u32),
    (w, h): (u32, u32),
) -> Vec<f32> {
    let view = b
        .create_view(
            texture,
            &TextureViewDesc {
                format,
                dimension: ViewDimension::D3,
                base_mip: mip,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            },
        )
        .expect("create_view");
    let source = LOAD_WGSL
        .replace("texture_2d<f32>", "texture_3d<f32>")
        .replace("vec2i(p.xy)", &format!("vec3i(vec2i(p.xy), {slice})"));
    load_through(b, &view, &source, (w, h))
}

/// Every texel `view` gives `source`'s program, `w` by `h`, drawn into an `rgba32float` target.
fn load_through(
    b: &mut B,
    view: &<B as Gpu>::TextureView,
    source: &str,
    (w, h): (u32, u32),
) -> Vec<f32> {
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(view),
        }])
        .expect("create_binding_set");
    let (target, target_view) = draw::texture_2d(
        b,
        Format::Rgba32Float,
        w,
        h,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    )
    .unwrap();
    let program = draw::program(b, source).unwrap();
    let blend = b.create_blend(&draw::opaque()).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let layout = b.create_vertex_layout(&draw::layout(&[], &[])).unwrap();
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &target_view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear([0; 4]),
        store: StoreOp::Store,
    });
    b.begin_pass(&pass);
    b.draw(&DrawCall {
        program: &program,
        blend: &blend,
        depth_stencil: &depth_stencil,
        raster: &raster,
        vertex_layout: &layout,
        bindings: [None, Some(&set), None, None],
        vertex_buffers: &[],
        index: None,
        topology: Topology::TriangleList,
        restart: false,
        viewports: &[],
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: DrawRange::Vertices {
            first: 0,
            count: 3,
            first_instance: 0,
            instances: 1,
        },
    });
    b.end_pass();
    let src = ReadSource::Texture {
        region: region(&target, 0),
        extent: Extent {
            width: w,
            height: h,
            depth_or_layers: 1,
        },
    };
    let bytes = read(b, &src, (w * h * 16) as usize);
    bytemuck::cast_slice(&bytes).to_vec()
}

/// What each format may differ by between the GPU's decoder and the back end's, per channel.
/// BC6H and BC7 are specified to the bit; BC1 to BC3 interpolate their endpoints with a tolerance,
/// and are stored decoded at 8 bits (one step; in linear light for sRGB, where a step at the top
/// is about 2.2 / 255); BC4 and BC5 are stored as 16-bit floats.
fn tolerance(format: Format) -> f32 {
    use Format::*;
    match format {
        Bc6hRgbUfloat | Bc6hRgbFloat | Bc7RgbaUnorm => 0.0,
        Bc7RgbaUnormSrgb => 0.0,
        Bc1RgbaUnormSrgb | Bc2RgbaUnormSrgb | Bc3RgbaUnormSrgb => 2.4 / 255.0,
        Bc4RUnorm | Bc4RSnorm | Bc5RgUnorm | Bc5RgSnorm => 1.0 / 2048.0,
        _ => 1.0 / 255.0,
    }
}

const FORMATS: [Format; 14] = [
    Format::Bc1RgbaUnorm,
    Format::Bc1RgbaUnormSrgb,
    Format::Bc2RgbaUnorm,
    Format::Bc2RgbaUnormSrgb,
    Format::Bc3RgbaUnorm,
    Format::Bc3RgbaUnormSrgb,
    Format::Bc4RUnorm,
    Format::Bc4RSnorm,
    Format::Bc5RgUnorm,
    Format::Bc5RgSnorm,
    Format::Bc6hRgbUfloat,
    Format::Bc6hRgbFloat,
    Format::Bc7RgbaUnorm,
    Format::Bc7RgbaUnormSrgb,
];

/// BC6H and BC7, whose decoding is specified to the bit.
fn exact(format: Format) -> bool {
    matches!(
        format,
        Format::Bc6hRgbUfloat
            | Format::Bc6hRgbFloat
            | Format::Bc7RgbaUnorm
            | Format::Bc7RgbaUnormSrgb
    )
}

fn seed_and_cases(seed: u64) -> (u64, usize) {
    let seed = std::env::var("WEBGPU_SEED").map_or(seed, |s| s.parse().expect("a seed"));
    let cases = std::env::var("WEBGPU_CASES").map_or(1, |s| s.parse().expect("a count"));
    eprintln!("seed {seed}, {cases} textures per format");
    (seed, cases)
}

#[test]
fn bc_textures_read_back_as_written_and_bc6h_and_bc7_sample_exactly() {
    sample_and_read_back(exact);
}

/// Known failure: on the RTX 3080 (wgpu on Direct3D 12 and Vulkan), the GPU's own BC1 to BC5
/// decoder differs from bcdec's exact interpolation by up to 5 / 255 (BC3, BC4) and 5 / 127 (BC4
/// and BC5 signed), beyond these one-step tolerances. Direct3D's WARP differs from the same GPU by
/// more (up to 13 / 255), so no decoder meets them; tests/direct3d.rs holds the decoded texels to
/// WARP's distance from the GPU instead, and they meet it.
#[test]
#[ignore = "known failure: BC1 to BC5 decoded differ from the RTX 3080's decoder beyond one step, as WARP's do"]
fn bc1_to_bc5_sample_alike_natively_and_decoded() {
    sample_and_read_back(|f| !exact(f));
}

/// Writes seeded blocks of every BC format to a texture on a device with BC and on one without,
/// checks each level reads back as written on both, and that the texels loaded on both agree within
/// [`tolerance`] for the formats `checked` names (the others' differences are printed).
fn sample_and_read_back(checked: fn(Format) -> bool) {
    let (seed, cases) = seed_and_cases(0xbc);
    let mut native = device_without(wgpu::Features::empty());
    let mut decoded = device_without(wgpu::Features::TEXTURE_COMPRESSION_BC);
    assert!(native.caps().features.contains(Features::BLOCK_COMPRESSION));
    assert!(
        !decoded
            .caps()
            .features
            .contains(Features::BLOCK_COMPRESSION)
    );
    let mut rng = fastrand::Rng::with_seed(seed);
    let mut beyond = Vec::new();
    for format in FORMATS {
        let uses = decoded.caps().formats.uses[format as usize];
        assert_eq!(
            uses,
            FormatUse::SAMPLE | FormatUse::FILTER | FormatUse::COPY_OUT,
            "{format:?}"
        );
        for case in 0..cases {
            let levels: Vec<Vec<u8>> = (0..LEVELS)
                .map(|mip| (0..level_bytes(format, mip)).map(|_| rng.u8(..)).collect())
                .collect();
            let mut loaded = Vec::new();
            for b in [&mut native, &mut decoded] {
                let t = bc_texture(b, format, LEVELS);
                for (mip, blocks) in levels.iter().enumerate() {
                    let pitch =
                        blocks_extent(mip as u32).width / 4 * FORMAT_FACTS[format as usize].block.2;
                    b.write_texture(
                        &region(&t, mip as u32),
                        blocks_extent(mip as u32),
                        blocks,
                        pitch,
                        blocks_extent(mip as u32).height / 4,
                        WriteMode::Ordered,
                    );
                }
                let mut texels = Vec::new();
                for (mip, blocks) in levels.iter().enumerate() {
                    assert_eq!(
                        &read_level(b, &t, format, mip as u32),
                        blocks,
                        "{format:?} level {mip} read back"
                    );
                    texels.push(load_level(b, &t, format, mip as u32));
                }
                assert_eq!(b.status(), DeviceStatus::Ok, "{format:?}");
                loaded.push(texels);
            }
            let (mut worst, mut at) = (0f32, (0, 0, 0.0, 0.0));
            for (mip, (n, d)) in loaded[0].iter().zip(&loaded[1]).enumerate() {
                for (i, (x, y)) in n.iter().zip(d).enumerate() {
                    let diff = if x.is_nan() && y.is_nan() {
                        0.0
                    } else {
                        (x - y).abs() / x.abs().max(1.0)
                    };
                    if diff > worst {
                        (worst, at) = (diff, (mip, i, *x, *y));
                    }
                }
            }
            eprintln!(
                "{format:?} texture {case}: decoded differs from the GPU's decoder by up to {worst:e} (level {}, value {} of the level: {} natively, {} decoded)",
                at.0, at.1, at.2, at.3
            );
            if checked(format) && worst > tolerance(format) {
                beyond.push(format!("{format:?} texture {case}: {worst:e}"));
            }
        }
    }
    assert!(beyond.is_empty(), "beyond the tolerance: {beyond:?}");
    assert!(decoded.slow_paths().counts[SlowPath::BlockDecoded as usize] > 0);
    assert_eq!(
        native.slow_paths().counts[SlowPath::BlockDecoded as usize],
        0
    );
}

#[test]
fn bc_copies_keep_the_blocks_natively_and_decoded() {
    let format = Format::Bc3RgbaUnorm;
    let (seed, cases) = seed_and_cases(0xc0b1);
    let mut rng = fastrand::Rng::with_seed(seed);
    let pitch = blocks_extent(0).width / 4 * 16;
    let rows = blocks_extent(0).height / 4;
    for case in 0..cases {
        let blocks: Vec<u8> = (0..level_bytes(format, 0)).map(|_| rng.u8(..)).collect();
        for (route, features) in [
            ("natively", wgpu::Features::empty()),
            ("decoded", wgpu::Features::TEXTURE_COMPRESSION_BC),
        ] {
            let mut b = device_without(features);
            let b = &mut b;
            let a = bc_texture(b, format, 1);
            b.write_texture(
                &region(&a, 0),
                blocks_extent(0),
                &blocks,
                pitch,
                rows,
                WriteMode::Ordered,
            );
            // Texture to texture.
            let copy = bc_texture(b, format, 1);
            b.copy_texture(&region(&a, 0), &region(&copy, 0), blocks_extent(0));
            assert_eq!(read_level(b, &copy, format, 0), blocks, "{route}: copy");
            // Into a buffer at a pitch of 256, and back from it into a third texture.
            let buffer = b
                .create_buffer(&BufferDesc {
                    size: 256 * u64::from(rows),
                    usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
                    intent: MapIntent::Rarely,
                })
                .unwrap();
            let at = CopyBufferTexture {
                buffer: &buffer,
                offset: 0,
                row_pitch: 256,
                rows_per_layer: rows,
            };
            b.copy_texture_to_buffer(&region(&copy, 0), &at, blocks_extent(0));
            let from_buffer = bc_texture(b, format, 1);
            b.copy_buffer_to_texture(&at, &region(&from_buffer, 0), blocks_extent(0));
            assert_eq!(
                read_level(b, &from_buffer, format, 0),
                blocks,
                "{route}: through a buffer"
            );
            let row = pitch as usize;
            let in_buffer = read(
                b,
                &ReadSource::Buffer {
                    buffer: &buffer,
                    offset: 0,
                    size: 256 * u64::from(rows),
                },
                256 * rows as usize,
            );
            for r in 0..rows as usize {
                assert_eq!(
                    &in_buffer[r * 256..r * 256 + row],
                    &blocks[r * row..(r + 1) * row],
                    "{route}: buffer row {r}"
                );
            }
            // From an uncompressed texture whose texels are the blocks, and back into one.
            let (texels, _) = draw::texture_2d(
                b,
                Format::Rgba32Uint,
                SIZE.0 / 4,
                SIZE.1 / 4,
                TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            )
            .unwrap();
            b.write_texture(
                &region(&texels, 0),
                Extent {
                    width: SIZE.0 / 4,
                    height: SIZE.1 / 4,
                    depth_or_layers: 1,
                },
                &blocks,
                pitch,
                rows,
                WriteMode::Ordered,
            );
            let from_texels = bc_texture(b, format, 1);
            let texel_extent = Extent {
                width: SIZE.0 / 4,
                height: SIZE.1 / 4,
                depth_or_layers: 1,
            };
            b.copy_texture(&region(&texels, 0), &region(&from_texels, 0), texel_extent);
            assert_eq!(
                read_level(b, &from_texels, format, 0),
                blocks,
                "{route}: from uncompressed texels"
            );
            let (back, _) = draw::texture_2d(
                b,
                Format::Rgba32Uint,
                SIZE.0 / 4,
                SIZE.1 / 4,
                TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            )
            .unwrap();
            b.copy_texture(
                &region(&from_texels, 0),
                &region(&back, 0),
                blocks_extent(0),
            );
            let src = ReadSource::Texture {
                region: region(&back, 0),
                extent: texel_extent,
            };
            assert_eq!(
                read(b, &src, blocks.len()),
                blocks,
                "{route}: into uncompressed texels"
            );
            // The decoded copies sample as the source does.
            assert_eq!(
                load_level(b, &from_texels, format, 0),
                load_level(b, &a, format, 0),
                "{route}: sampled"
            );
            assert_eq!(b.status(), DeviceStatus::Ok, "{route}");
            let host = b.slow_paths().counts[SlowPath::HostCopyReadBack as usize];
            eprintln!("{route} texture {case}: HostCopyReadBack {host}");
            assert_eq!(host > 0, route == "decoded");
        }
    }
}

/// A level smaller than a block (here 3 by 2, of a 12 by 8 texture) written and read back with
/// its size in texels, as Direct3D and WebGL 2 give it, on a device with BC and one without: the
/// back end covers the whole block WebGPU asks for.
#[test]
fn levels_smaller_than_a_block_take_their_texel_size() {
    for features in [
        wgpu::Features::empty(),
        wgpu::Features::TEXTURE_COMPRESSION_BC,
    ] {
        let mut b = device_without(features);
        let b = &mut b;
        for format in [Format::Bc1RgbaUnorm, Format::Bc3RgbaUnorm] {
            let t = bc_texture(b, format, LEVELS);
            let texels = |mip| Extent {
                width: size(SIZE.0, mip),
                height: size(SIZE.1, mip),
                depth_or_layers: 1,
            };
            let levels: Vec<Vec<u8>> = (0..LEVELS)
                .map(|mip| {
                    (0..level_bytes(format, mip))
                        .map(|i| (i as u32 * 7 + mip * 31) as u8)
                        .collect()
                })
                .collect();
            for (mip, blocks) in levels.iter().enumerate() {
                let mip = mip as u32;
                b.write_texture(
                    &region(&t, mip),
                    texels(mip),
                    blocks,
                    blocks_extent(mip).width / 4 * FORMAT_FACTS[format as usize].block.2,
                    blocks_extent(mip).height / 4,
                    WriteMode::Ordered,
                );
            }
            for (mip, blocks) in levels.iter().enumerate() {
                let mip = mip as u32;
                let src = ReadSource::Texture {
                    region: region(&t, mip),
                    extent: texels(mip),
                };
                assert_eq!(
                    &read(b, &src, blocks.len()),
                    blocks,
                    "{format:?} level {mip} ({features:?} left out)"
                );
            }
            assert_eq!(b.status(), DeviceStatus::Ok, "{format:?}");
        }
    }
}

/// Blocks another party holds, written with `write_texture_from`, read back as written on a device
/// with BC and one without (decoded, `BlockDecoded`), as the caller's own blocks do.
#[test]
fn held_blocks_read_back_as_written() {
    for features in [
        wgpu::Features::empty(),
        wgpu::Features::TEXTURE_COMPRESSION_BC,
    ] {
        let mut b = device_without(features);
        let b = &mut b;
        let format = Format::Bc1RgbaUnorm;
        let t = bc_texture(b, format, 1);
        let mut blocks: Vec<u8> = (0..level_bytes(format, 0))
            .map(|i| (i as u32 * 13 + 5) as u8)
            .collect();
        let want = blocks.clone();
        let mut memory_writer = MemoryWriter::new();
        let guest = ExclusiveSlice::new(
            blocks.as_mut_slice(),
            Ghost::assume_new(),
            &mut memory_writer,
        );
        b.write_texture_from(
            &region(&t, 0),
            blocks_extent(0),
            HeldBytes {
                bytes: &guest,
                memory_writer: &mut memory_writer,
            },
            blocks_extent(0).width / 4 * FORMAT_FACTS[format as usize].block.2,
            blocks_extent(0).height / 4,
            WriteMode::Ordered,
        );
        assert_eq!(read_level(b, &t, format, 0), want, "{features:?} left out");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// Every BC format's blocks read back as written, natively and decoded.
///
/// The decoded device holds each only to sample, filter and copy out. The texels are compared, not
/// judged: unit_tests/bc_blocks.rs states the decoded texels.
#[test]
fn bc_textures_read_back_as_written_natively_and_decoded() {
    sample_and_read_back(|_| false);
}

/// A model of the BC1 blocks a texture holds, by place.
///
/// BC1 blocks by (level, layer or 3D slice, block row, block column), all zero until written:
/// the blocks a texture holds as WebGPU's copy rules place them, kept with no code of the back
/// end's.
#[derive(Default, Clone)]
struct Held(std::collections::BTreeMap<(u32, u32, u32, u32), [u8; 8]>);

/// A region of a texture in blocks.
///
/// A region in blocks: level, first layer (or slice), first block column and row, then layers,
/// columns and rows.
#[derive(Clone, Copy, Debug)]
struct Blocks {
    mip: u32,
    layer: u32,
    at: (u32, u32),
    layers: u32,
    cols: u32,
    rows: u32,
}

impl Blocks {
    /// The region's place in `texture`: its level, first layer (or slice) and first texel.
    fn region<'a>(&self, texture: &'a <B as Gpu>::Texture, three_d: bool) -> TextureRegion<'a, B> {
        TextureRegion {
            texture,
            mip: self.mip,
            layer: if three_d { 0 } else { self.layer },
            origin: Origin {
                x: self.at.0 * 4,
                y: self.at.1 * 4,
                z: if three_d { self.layer } else { 0 },
            },
            stencil: false,
        }
    }

    /// Every block of the region: (layer, row, column) from its first, layers then rows outermost.
    fn each(&self) -> impl Iterator<Item = (u32, u32, u32)> + '_ {
        (0..self.layers).flat_map(move |l| {
            (0..self.rows).flat_map(move |r| (0..self.cols).map(move |c| (l, r, c)))
        })
    }

    fn key(&self, (l, r, c): (u32, u32, u32)) -> (u32, u32, u32, u32) {
        (self.mip, self.layer + l, self.at.1 + r, self.at.0 + c)
    }
}

impl Held {
    fn get(&self, key: (u32, u32, u32, u32)) -> [u8; 8] {
        self.0.get(&key).copied().unwrap_or_default()
    }

    /// Stores `data`'s blocks, rows `pitch` bytes apart and layers `per_layer` rows apart.
    fn put(&mut self, area: &Blocks, data: &[u8], pitch: u32, per_layer: u32) {
        for (l, r, c) in area.each() {
            let at = ((l * per_layer + r) * pitch + c * 8) as usize;
            self.0
                .insert(area.key((l, r, c)), data[at..at + 8].try_into().unwrap());
        }
    }

    /// The region's blocks, rows packed.
    fn take(&self, area: &Blocks) -> Vec<u8> {
        area.each().flat_map(|k| self.get(area.key(k))).collect()
    }
}

/// A BC1 block of one colour: both endpoints the colour, every index 0.
fn solid(colour: u16) -> [u8; 8] {
    let [lo, hi] = colour.to_le_bytes();
    [lo, hi, lo, hi, 0, 0, 0, 0]
}

/// Solid blocks of fresh colours laid out for a region.
///
/// Solid blocks of fresh colours for `area`, rows `pitch` bytes apart and layers `per_layer`
/// rows apart, the bytes between them 0xee.
fn solid_data(rng: &mut fastrand::Rng, area: &Blocks, pitch: u32, per_layer: u32) -> Vec<u8> {
    let len = ((area.layers - 1) * per_layer + area.rows - 1) * pitch + area.cols * 8;
    let mut data = vec![0xee; len as usize];
    for (l, r, c) in area.each() {
        let at = ((l * per_layer + r) * pitch + c * 8) as usize;
        data[at..at + 8].copy_from_slice(&solid(rng.u16(1..)));
    }
    data
}

/// A 5:6:5 colour's channels as values from 0 to 1, as a UNORM of 5, 6 and 5 bits reads.
fn expanded(colour: u16) -> [f32; 3] {
    let (r, g, b) = (colour >> 11, (colour >> 5) & 63, colour & 31);
    [(r, 31u16), (g, 63), (b, 31)].map(|(v, max)| f32::from(v) / f32::from(max))
}

/// A texture of BC1 blocks: 2D with layers, or 3D with slices.
fn bc1_texture(
    b: &mut B,
    (width, height, layers, levels): (u32, u32, u32, u32),
    three_d: bool,
) -> <B as Gpu>::Texture {
    b.create_texture(&TextureDesc {
        dimension: if three_d {
            TextureDimension::D3
        } else {
            TextureDimension::D2
        },
        format: Format::Bc1RgbaUnorm,
        width,
        height,
        depth_or_layers: layers,
        mip_levels: levels,
        samples: 1,
        usage: TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
        cube: false,
        reinterpret: false,
    })
    .expect("create_texture")
}

/// A buffer of `size` bytes, all zero, that copies go into and out of.
fn copy_buffer(b: &mut B, size: u64) -> <B as Gpu>::Buffer {
    b.create_buffer(&BufferDesc {
        size,
        usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
        intent: MapIntent::Rarely,
    })
    .unwrap()
}

/// A region's texel extent: whole blocks, but cut to a level of `size` texels at its edge.
fn texels(area: &Blocks, size: (u32, u32)) -> Extent {
    Extent {
        width: (area.cols * 4).min(size.0 - area.at.0 * 4),
        height: (area.rows * 4).min(size.1 - area.at.1 * 4),
        depth_or_layers: area.layers,
    }
}

/// BC1 blocks land where WebGPU's copy rules place them.
///
/// Writes, copies and read backs of parts of BC1 levels and layers keep each block where
/// WebGPU's copy rules place it, natively and decoded.
///
/// A 2D texture of 20 by 12 texels in 3 layers and 3 levels (5 by 3, 3 by 2 and 2 by 1 blocks)
/// takes writes at block offsets in both directions, in several layers, of edge blocks cut to
/// their level and with row and layer pitches larger than the rows; copies from a buffer, from
/// one of its layers into another, into a second texture, from and into an `rg32uint` texture
/// whose texels are blocks, and into a buffer. Every block written is solid, a colour of its own.
/// Stated from a model holding each block at (level, layer, row, column): every level and layer
/// reads back as the model holds it, so do regions inside them, the buffer copied into, and the
/// uncompressed texture; and every texel of every level and layer samples as its block's colour.
#[test]
fn block_regions_land_where_the_copy_rules_place_them() {
    let size = |mip: u32| ((20u32 >> mip).max(1), (12u32 >> mip).max(1));
    let bytes_of = |area: &Blocks| (area.layers * area.rows * area.cols * 8) as usize;
    let level = |mip: u32, layer: u32, layers: u32| {
        let (w, h) = size(mip);
        Blocks {
            mip,
            layer,
            at: (0, 0),
            layers,
            cols: w.div_ceil(4),
            rows: h.div_ceil(4),
        }
    };
    let area = |mip, layer, at, layers, cols, rows| Blocks {
        mip,
        layer,
        at,
        layers,
        cols,
        rows,
    };
    for (route, features) in [
        ("natively", wgpu::Features::empty()),
        ("decoded", wgpu::Features::TEXTURE_COMPRESSION_BC),
    ] {
        let mut rng = fastrand::Rng::with_seed(0xb10c);
        let mut b = device_without(features);
        let b = &mut b;
        let (a, c) = (
            bc1_texture(b, (20, 12, 3, 3), false),
            bc1_texture(b, (20, 12, 3, 3), false),
        );
        let (mut held_a, mut held_c) = (Held::default(), Held::default());
        let mut write = |b: &mut B, held: &mut Held, part: Blocks, pitch: u32, per_layer: u32| {
            let data = solid_data(&mut rng, &part, pitch, per_layer);
            let extent = texels(&part, size(part.mip));
            b.write_texture(
                &part.region(&a, false),
                extent,
                &data,
                pitch,
                per_layer,
                WriteMode::Ordered,
            );
            held.put(&part, &data, pitch, per_layer);
        };
        // Whole levels in every layer; then parts.
        for mip in 0..3 {
            let all = level(mip, 0, 3);
            write(b, &mut held_a, all, all.cols * 8, all.rows);
        }
        write(b, &mut held_a, area(0, 1, (1, 1), 2, 2, 2), 24, 3);
        write(b, &mut held_a, area(1, 2, (2, 1), 1, 1, 1), 8, 1);
        write(b, &mut held_a, area(2, 0, (1, 0), 3, 1, 1), 16, 2);
        // From a buffer at an offset, rows 256 bytes apart.
        let into = area(0, 2, (2, 0), 1, 3, 2);
        let data = solid_data(&mut rng, &into, 256, 2);
        let source = copy_buffer(b, 256 + data.len().next_multiple_of(4) as u64);
        let mut padded = data.clone();
        padded.resize(data.len().next_multiple_of(4), 0);
        b.write_buffer(&source, 256, &padded, WriteMode::Ordered);
        let at = CopyBufferTexture {
            buffer: &source,
            offset: 256,
            row_pitch: 256,
            rows_per_layer: 2,
        };
        b.copy_buffer_to_texture(&at, &into.region(&a, false), texels(&into, size(0)));
        held_a.put(&into, &data, 256, 2);
        // From one layer into another, and into a second texture.
        for (from, to, other) in [
            (
                area(0, 1, (3, 1), 1, 2, 2),
                area(0, 0, (1, 0), 1, 2, 2),
                false,
            ),
            (
                area(0, 0, (0, 1), 2, 2, 2),
                area(0, 1, (2, 0), 2, 2, 2),
                true,
            ),
            (
                area(1, 2, (1, 0), 1, 2, 2),
                area(1, 0, (0, 0), 1, 2, 2),
                true,
            ),
        ] {
            let target = if other { &c } else { &a };
            b.copy_texture(
                &from.region(&a, false),
                &to.region(target, false),
                texels(&from, size(from.mip)),
            );
            let blocks = held_a.take(&from);
            let pitch = from.cols * 8;
            if other {
                held_c.put(&to, &blocks, pitch, from.rows);
            } else {
                held_a.put(&to, &blocks, pitch, from.rows);
            }
        }
        // From and into an uncompressed texture of 5 by 3 texels, one block each.
        let (u, _) = draw::texture_2d(
            b,
            Format::Rg32Uint,
            5,
            3,
            TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
        )
        .unwrap();
        let mut held_u = Held::default();
        let whole_u = area(0, 0, (0, 0), 1, 5, 3);
        let u_data = solid_data(&mut rng, &whole_u, 40, 3);
        b.write_texture(
            &whole_u.region(&u, false),
            Extent {
                width: 5,
                height: 3,
                depth_or_layers: 1,
            },
            &u_data,
            40,
            3,
            WriteMode::Ordered,
        );
        held_u.put(&whole_u, &u_data, 40, 3);
        let u_region = |x: u32, y: u32| TextureRegion {
            texture: &u,
            mip: 0,
            layer: 0,
            origin: Origin { x, y, z: 0 },
            stencil: false,
        };
        let from_u = Blocks {
            at: (1, 1),
            ..area(0, 0, (0, 0), 1, 2, 2)
        };
        let to_a = area(0, 2, (1, 1), 1, 2, 2);
        b.copy_texture(
            &u_region(1, 1),
            &to_a.region(&a, false),
            Extent {
                width: 2,
                height: 2,
                depth_or_layers: 1,
            },
        );
        held_a.put(&to_a, &held_u.take(&from_u), 16, 2);
        let from_a = area(1, 2, (1, 0), 1, 2, 2);
        b.copy_texture(
            &from_a.region(&a, false),
            &u_region(3, 0),
            texels(&from_a, size(1)),
        );
        let to_u = Blocks {
            at: (3, 0),
            ..area(0, 0, (0, 0), 1, 2, 2)
        };
        held_u.put(&to_u, &held_a.take(&from_a), 16, 2);
        // Into a buffer at an offset, rows 256 bytes apart and layers 3 rows apart.
        let out = area(0, 0, (1, 1), 3, 2, 2);
        let sink = copy_buffer(b, 512 + 256 * 8);
        let at = CopyBufferTexture {
            buffer: &sink,
            offset: 512,
            row_pitch: 256,
            rows_per_layer: 3,
        };
        b.copy_texture_to_buffer(&out.region(&a, false), &at, texels(&out, size(0)));
        let mut want_sink = vec![0u8; 512 + 256 * 8];
        for (k, block) in out.each().zip(held_a.take(&out).chunks(8)) {
            let (l, r, col) = k;
            let at = (512 + (l * 3 + r) * 256 + col * 8) as usize;
            want_sink[at..at + 8].copy_from_slice(block);
        }

        // Read backs: every level and layer, regions inside them, the buffer, the texels.
        for (name, t, held) in [("a", &a, &held_a), ("c", &c, &held_c)] {
            for mip in 0..3 {
                for layer in 0..3 {
                    let whole = level(mip, layer, 1);
                    let src = ReadSource::Texture {
                        region: whole.region(t, false),
                        extent: texels(&whole, size(mip)),
                    };
                    assert_eq!(
                        read(b, &src, bytes_of(&whole)),
                        held.take(&whole),
                        "{route}: {name} level {mip} layer {layer}"
                    );
                }
            }
        }
        for part in [area(0, 1, (1, 1), 2, 4, 2), area(1, 0, (1, 1), 3, 2, 1)] {
            let src = ReadSource::Texture {
                region: part.region(&a, false),
                extent: texels(&part, size(part.mip)),
            };
            assert_eq!(
                read(b, &src, bytes_of(&part)),
                held_a.take(&part),
                "{route}: {part:?}"
            );
        }
        let src = ReadSource::Buffer {
            buffer: &sink,
            offset: 0,
            size: want_sink.len() as u64,
        };
        assert_eq!(read(b, &src, want_sink.len()), want_sink, "{route}: buffer");
        let src = ReadSource::Texture {
            region: u_region(0, 0),
            extent: Extent {
                width: 5,
                height: 3,
                depth_or_layers: 1,
            },
        };
        assert_eq!(
            read(b, &src, 5 * 3 * 8),
            held_u.take(&whole_u),
            "{route}: rg32uint"
        );

        // Every texel samples as its block's colour.
        for (name, t, held) in [("a", &a, &held_a), ("c", &c, &held_c)] {
            for mip in 0..3 {
                for layer in 0..3 {
                    let (w, h) = size(mip);
                    let got = load_layer(b, t, Format::Bc1RgbaUnorm, (mip, layer), (w, h));
                    for y in 0..h {
                        for x in 0..w {
                            let block = held.get((mip, layer, y / 4, x / 4));
                            let [r, g, bl] = expanded(u16::from_le_bytes([block[0], block[1]]));
                            let i = ((y * w + x) * 4) as usize;
                            let texel = &got[i..i + 4];
                            let near = texel
                                .iter()
                                .zip([r, g, bl, 1.0])
                                .all(|(t, want)| (t - want).abs() <= 1.0 / 255.0);
                            assert!(
                                near,
                                "{route}: {name} level {mip} layer {layer} texel {x},{y}: {texel:?}, want {:?}",
                                [r, g, bl, 1.0]
                            );
                        }
                    }
                }
            }
        }
        assert_eq!(b.status(), DeviceStatus::Ok, "{route}");
    }
}

/// A 3D texture's decoded blocks are kept slice by slice.
///
/// BC1 in 3D of 8 by 8 texels and 3 slices with 2 levels (2 by 2 blocks in 3 slices, then 1 by 1
/// in 1), decoded: writes into slices 1 and 2 at a block offset and into level 1, a copy out of
/// slices 1 and 2 into a buffer, and a copy back into slice 0, each kept as the model holds it.
#[test]
fn decoded_3d_blocks_are_kept_slice_by_slice() {
    let mut rng = fastrand::Rng::with_seed(0x3d);
    let mut b = device_without(wgpu::Features::TEXTURE_COMPRESSION_BC);
    let b = &mut b;
    let t = bc1_texture(b, (8, 8, 3, 2), true);
    let mut held = Held::default();
    let size = |mip: u32| ((8u32 >> mip).max(1), (8u32 >> mip).max(1));
    let parts = [
        Blocks {
            mip: 0,
            layer: 1,
            at: (1, 0),
            layers: 2,
            cols: 1,
            rows: 2,
        },
        Blocks {
            mip: 1,
            layer: 0,
            at: (0, 0),
            layers: 1,
            cols: 1,
            rows: 1,
        },
    ];
    for part in parts {
        let data = solid_data(&mut rng, &part, 16, 3);
        b.write_texture(
            &part.region(&t, true),
            texels(&part, size(part.mip)),
            &data,
            16,
            3,
            WriteMode::Ordered,
        );
        held.put(&part, &data, 16, 3);
    }
    let out = Blocks {
        mip: 0,
        layer: 1,
        at: (0, 0),
        layers: 2,
        cols: 2,
        rows: 2,
    };
    let sink = copy_buffer(b, 256 * 4);
    let at = CopyBufferTexture {
        buffer: &sink,
        offset: 0,
        row_pitch: 256,
        rows_per_layer: 2,
    };
    b.copy_texture_to_buffer(&out.region(&t, true), &at, texels(&out, size(0)));
    let back = Blocks {
        layer: 0,
        layers: 1,
        ..out
    };
    b.copy_buffer_to_texture(&at, &back.region(&t, true), texels(&back, size(0)));
    let first = held.take(&Blocks { layers: 1, ..out });
    held.put(&back, &first, 16, 2);
    for (mip, slices) in [(0, 3), (1, 1)] {
        let (w, h) = size(mip);
        let whole = Blocks {
            mip,
            layer: 0,
            at: (0, 0),
            layers: slices,
            cols: w.div_ceil(4),
            rows: h.div_ceil(4),
        };
        let src = ReadSource::Texture {
            region: whole.region(&t, true),
            extent: texels(&whole, (w, h)),
        };
        let len = (whole.layers * whole.rows * whole.cols * 8) as usize;
        assert_eq!(read(b, &src, len), held.take(&whole), "level {mip}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Off-edge or past-the-texture regions of a decoded texture fail the device.
///
/// Regions of a decoded texture off block edges or past its levels, layers or slices fail the
/// device.
///
/// On a decoded 2D texture of 8 by 8 texels, 2 layers and 2 levels, and a 3D one of 8 by 8 by 2:
/// an origin 2 texels off a block edge across or down; a region one block past the level across or
/// down, a layer or slice past the last, a level past the last. A region inside is taken. So it is with a read back of each,
/// which is refused too.
#[test]
fn decoded_regions_off_edges_or_past_the_texture_fail_the_device() {
    use wcontainers_gpu::error::LossReason;
    let cases: [(&str, bool, u32, u32, (u32, u32, u32), (u32, u32, u32)); 11] = [
        ("inside", false, 0, 1, (4, 4, 0), (4, 4, 1)),
        ("inside, 3D", true, 0, 0, (4, 4, 1), (4, 4, 1)),
        ("off an edge across", false, 0, 0, (2, 0, 0), (4, 4, 1)),
        ("off an edge down", false, 0, 0, (0, 2, 0), (4, 4, 1)),
        ("past the level across", false, 0, 0, (4, 0, 0), (8, 4, 1)),
        ("past the level down", false, 0, 0, (0, 4, 0), (4, 8, 1)),
        ("past the last layer", false, 0, 1, (0, 0, 0), (4, 4, 2)),
        ("past the last level", false, 2, 0, (0, 0, 0), (1, 1, 1)),
        ("past the last slice", true, 0, 0, (0, 0, 1), (4, 4, 2)),
        ("past a 3D level's slices", true, 1, 0, (0, 0, 1), (4, 4, 1)),
        ("past the last level, 3D", true, 2, 0, (0, 0, 0), (1, 1, 1)),
    ];
    let refused = DeviceStatus::Lost(LossReason::Error);
    for (what, three_d, mip, layer, (x, y, z), (width, height, depth_or_layers)) in cases {
        let mut b = device_without(wgpu::Features::TEXTURE_COMPRESSION_BC);
        let t = bc1_texture(&mut b, (8, 8, 2, 2), three_d);
        let region = TextureRegion {
            texture: &t,
            mip,
            layer,
            origin: Origin { x, y, z },
            stencil: false,
        };
        let data = vec![0u8; 8 * 4];
        let extent = Extent {
            width,
            height,
            depth_or_layers,
        };
        b.write_texture(&region, extent, &data, 8, 2, WriteMode::Ordered);
        b.submit();
        let want = if what.starts_with("inside") {
            DeviceStatus::Ok
        } else {
            refused
        };
        assert_eq!(b.status(), want, "{what}");
        let mut b = device_without(wgpu::Features::TEXTURE_COMPRESSION_BC);
        let texture = &bc1_texture(&mut b, (8, 8, 2, 2), three_d);
        let region = TextureRegion { texture, ..region };
        let read = b.read_back(&ReadSource::Texture { region, extent });
        assert_eq!(read.is_ok(), what.starts_with("inside"), "read {what}");
        assert_eq!(b.status(), want, "read {what}");
    }
}

/// Blocks copied from an uncompressed texture come from the level and layer named: each subresource of the source holds
/// words of its own, and level 1 of layer 2 becomes the four blocks, on a device with BC and one without.
#[test]
fn blocks_come_from_the_uncompressed_level_and_layer_named() {
    for features in [
        wgpu::Features::empty(),
        wgpu::Features::TEXTURE_COMPRESSION_BC,
    ] {
        let mut b = device_without(features);
        let src = b
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format: Format::Rg32Uint,
                width: 4,
                height: 4,
                depth_or_layers: 3,
                mip_levels: 3,
                samples: 1,
                usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
                cube: false,
                reinterpret: false,
            })
            .expect("create_texture");
        let at = |texture, mip, layer| TextureRegion {
            texture,
            mip,
            layer,
            origin: Origin { x: 0, y: 0, z: 0 },
            stencil: false,
        };
        let square = |side| Extent {
            width: side,
            height: side,
            depth_or_layers: 1,
        };
        let bytes = |mip: u32, layer: u32| -> Vec<u8> {
            let side = 4 >> mip;
            let first = 1 + 100 * (4 * mip + layer);
            (0..2 * side * side)
                .flat_map(|k| (first + k).to_le_bytes())
                .collect()
        };
        for mip in 0..3 {
            for layer in 0..3 {
                let side = 4 >> mip;
                b.write_texture(
                    &at(&src, mip, layer),
                    square(side),
                    &bytes(mip, layer),
                    8 * side,
                    side,
                    WriteMode::Ordered,
                );
            }
        }
        let dst = bc1_texture(&mut b, (8, 8, 1, 1), false);
        b.copy_texture(&at(&src, 1, 2), &at(&dst, 0, 0), square(2));
        let mut got = vec![0; 32];
        b.read_back_now(
            &ReadSource::Texture {
                region: at(&dst, 0, 0),
                extent: square(8),
            },
            &mut got,
        )
        .expect("read_back_now");
        assert_eq!(got, bytes(1, 2), "without {features:?}");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// A new decoded texture samples as its zero blocks decode.
///
/// A new decoded texture samples as its zero blocks decode, and costs a write only where they
/// decode to more than zero.
///
/// Zero blocks decode to opaque black in BC1 (both endpoints black, index 0 the first) and to
/// black with alpha one in BC6H (whose texels have no alpha); in BC2 to BC5 to zero (BC4 and BC5
/// loaded with alpha one, having none), and in BC7 to zero (mode bits all zero name no mode,
/// which decodes to zero). A texture of 3 levels whose
/// zero blocks decode to more than zero writes each level once (`BlockDecoded`), the others none.
/// A 3D BC1 texture shows every slice of each of its levels opaque black.
#[test]
fn new_decoded_textures_sample_as_their_zero_blocks() {
    let mut b = device_without(wgpu::Features::TEXTURE_COMPRESSION_BC);
    for format in FORMATS {
        let opaque = matches!(
            format,
            Format::Bc1RgbaUnorm
                | Format::Bc1RgbaUnormSrgb
                | Format::Bc6hRgbUfloat
                | Format::Bc6hRgbFloat
        );
        let before = b.slow_paths().counts[SlowPath::BlockDecoded as usize];
        let t = bc_texture(&mut b, format, LEVELS);
        let writes = b.slow_paths().counts[SlowPath::BlockDecoded as usize] - before;
        assert_eq!(
            writes,
            if opaque { u64::from(LEVELS) } else { 0 },
            "{format:?}"
        );
        // BC4 and BC5 have no alpha either: a load gives one, as for any format without it.
        let no_alpha = matches!(
            format,
            Format::Bc4RUnorm | Format::Bc4RSnorm | Format::Bc5RgUnorm | Format::Bc5RgSnorm
        );
        let texel: [f32; 4] = [0.0, 0.0, 0.0, if opaque || no_alpha { 1.0 } else { 0.0 }];
        for mip in 0..LEVELS {
            let got = load_level(&mut b, &t, format, mip);
            let texels = (size(SIZE.0, mip) * size(SIZE.1, mip)) as usize;
            assert_eq!(got, texel.repeat(texels), "{format:?} level {mip}");
        }
    }
    // A 3D BC1 texture of 8 by 8 texels, 4 slices and 2 levels: every slice of each level is
    // opaque black, level 0's 4 and level 1's 2.
    let t = bc1_texture(&mut b, (8, 8, 4, 2), true);
    for (mip, slices) in [(0, 4), (1, 2)] {
        let side = 8 >> mip;
        for slice in 0..slices {
            let got = load_slice(&mut b, &t, Format::Bc1RgbaUnorm, (mip, slice), (side, side));
            assert_eq!(
                got,
                [0.0, 0.0, 0.0, 1.0].repeat((side * side) as usize),
                "3D level {mip}, slice {slice}"
            );
        }
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Copies of several layers keep each layer; empty copies change nothing.
///
/// Copies of several layers into a BC texture, from an uncompressed texture and from a buffer,
/// keep every layer's blocks; copies of no rows or no layers change nothing.
///
/// Natively and decoded: a BC1 texture of 8 by 8 texels (2 by 2 blocks) in 3 layers takes layers
/// 1 and 2 from level 1 (2 by 2 texels, a texel a block) of layers 1 and 2 of a 4 by 4 `rg32uint`
/// texture of 2 levels and 3 layers, then layers
/// 0 and 1 from a buffer, rows 256 bytes apart and layers 3 rows apart. Then copies from the buffer
/// of no rows and of no layers. Every layer reads back as the model holds it.
#[test]
fn copies_of_several_layers_keep_each_layers_blocks() {
    for (route, features) in [
        ("natively", wgpu::Features::empty()),
        ("decoded", wgpu::Features::TEXTURE_COMPRESSION_BC),
    ] {
        let mut rng = fastrand::Rng::with_seed(0x1a7e);
        let mut b = device_without(features);
        let b = &mut b;
        let t = bc1_texture(b, (8, 8, 3, 1), false);
        let mut held = Held::default();
        // The source is level 1 (2 by 2) of layers 1 and 2 of a 4 by 4 texture of 2 levels and 3
        // layers.
        let u = b
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format: Format::Rg32Uint,
                width: 4,
                height: 4,
                depth_or_layers: 3,
                mip_levels: 2,
                samples: 1,
                usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
                cube: false,
                reinterpret: false,
            })
            .unwrap();
        let whole = |layer, layers| Blocks {
            mip: 0,
            layer,
            at: (0, 0),
            layers,
            cols: 2,
            rows: 2,
        };
        let texel_data = solid_data(&mut rng, &whole(0, 2), 16, 2);
        let two = Extent {
            width: 2,
            height: 2,
            depth_or_layers: 2,
        };
        let source = Blocks {
            mip: 1,
            ..whole(1, 2)
        };
        b.write_texture(
            &source.region(&u, false),
            two,
            &texel_data,
            16,
            2,
            WriteMode::Ordered,
        );
        b.copy_texture(
            &source.region(&u, false),
            &whole(1, 2).region(&t, false),
            two,
        );
        held.put(&whole(1, 2), &texel_data, 16, 2);
        let into = whole(0, 2);
        let data = solid_data(&mut rng, &into, 256, 3);
        let source = copy_buffer(b, data.len().next_multiple_of(4) as u64);
        let mut padded = data.clone();
        padded.resize(data.len().next_multiple_of(4), 0);
        b.write_buffer(&source, 0, &padded, WriteMode::Ordered);
        let at = CopyBufferTexture {
            buffer: &source,
            offset: 0,
            row_pitch: 256,
            rows_per_layer: 3,
        };
        let eight = Extent {
            width: 8,
            height: 8,
            depth_or_layers: 2,
        };
        b.copy_buffer_to_texture(&at, &into.region(&t, false), eight);
        held.put(&into, &data, 256, 3);
        for nothing in [
            Extent {
                width: 8,
                height: 0,
                depth_or_layers: 1,
            },
            Extent {
                width: 8,
                height: 8,
                depth_or_layers: 0,
            },
        ] {
            b.copy_buffer_to_texture(&at, &whole(2, 1).region(&t, false), nothing);
        }
        for layer in 0..3 {
            let one = whole(layer, 1);
            let src = ReadSource::Texture {
                region: one.region(&t, false),
                extent: Extent {
                    width: 8,
                    height: 8,
                    depth_or_layers: 1,
                },
            };
            assert_eq!(read(b, &src, 32), held.take(&one), "{route}: layer {layer}");
        }
        assert_eq!(b.status(), DeviceStatus::Ok, "{route}");
    }
}
