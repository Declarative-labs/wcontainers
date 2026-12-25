//! The rules that pick a route for a copy, a clear or a write, each stated where its answer shows.
//!
//! A clear takes only the pattern lengths the interface names and whole patterns. A buffer copy
//! into 16-bit depth goes only whole, which counts from the copy's level; one into part of
//! stencil is drawn. Every write into a buffer counts for the shadows converted vertex streams
//! keep. A depth write ordered after recorded work lands after it. Writes staged through a
//! buffer are counted. On Direct3D 12, whose copies out of a texture write the padding between
//! rows, a copy with gaps between its rows goes through a buffer unless its offset is a
//! placement's; here that host's rule is turned on in the device to state which copies take it.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::{draw, scene};

use vstd::prelude::Ghost;
use wcontainers_gpu::HeldBytes;
use wcontainers_gpu::{
    Gpu, MAX_BINDING_SETS, draw::ColorAttachment, draw::DispatchCall, draw::DispatchGroups,
    draw::LoadOp, draw::PassDesc, draw::StoreOp, error::DeviceStatus, error::GpuError,
    error::LossReason, format::Format, resource::BindingEntry, resource::BindingResource,
    resource::BufferDesc, resource::BufferRange, resource::BufferUsage,
    resource::CopyBufferTexture, resource::Extent, resource::MapIntent, resource::Origin,
    resource::QueryKind, resource::ReadSource, resource::TextureDesc, resource::TextureDimension,
    resource::TextureRegion, resource::TextureUsage, resource::WriteMode, shader::Program,
    shader::ShaderStage, shader::StageSet, slow::SlowPath,
};
use wcontainers_gpu_webgpu::WebGpu;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;
use wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice;

type Buf = <WebGpu as Gpu>::Buffer;
type Tex = <WebGpu as Gpu>::Texture;

const REFUSED: DeviceStatus = DeviceStatus::Lost(LossReason::Error);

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

/// A buffer of its own holding `bytes`, which copies and clears may read and write.
fn own(b: &mut WebGpu, bytes: &[u8]) -> Buf {
    let buffer = b
        .create_buffer(&BufferDesc {
            size: bytes.len() as u64,
            usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST | BufferUsage::READ_BACK,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    b.write_buffer(&buffer, 0, bytes, WriteMode::Ordered);
    buffer
}

fn read(b: &mut WebGpu, buffer: &Buf, size: u64) -> Vec<u8> {
    let mut got = vec![0; size as usize];
    b.read_back_now(
        &ReadSource::Buffer {
            buffer,
            offset: 0,
            size,
        },
        &mut got,
    )
    .unwrap();
    got
}

fn texture(b: &mut WebGpu, format: Format, size: [u32; 3], mips: u32) -> Tex {
    b.create_texture(&TextureDesc {
        dimension: TextureDimension::D2,
        format,
        width: size[0],
        height: size[1],
        depth_or_layers: size[2],
        mip_levels: mips,
        samples: 1,
        usage: TextureUsage::RENDER
            | TextureUsage::SAMPLE
            | TextureUsage::COPY_SRC
            | TextureUsage::COPY_DST,
        cube: false,
        reinterpret: false,
    })
    .unwrap()
}

fn region(texture: &Tex, mip: u32, x: u32, y: u32) -> TextureRegion<'_, WebGpu> {
    TextureRegion {
        texture,
        mip,
        layer: 0,
        origin: Origin { x, y, z: 0 },
        stencil: false,
    }
}

fn read_texture(b: &mut WebGpu, t: &Tex, mip: u32, extent: Extent, texel: u32) -> Vec<u8> {
    let texels = extent.width * extent.height * extent.depth_or_layers;
    let mut got = vec![0; (texels * texel) as usize];
    b.read_back_now(
        &ReadSource::Texture {
            region: region(t, mip, 0, 0),
            extent,
        },
        &mut got,
    )
    .unwrap();
    got
}

fn extent(width: u32, height: u32, layers: u32) -> Extent {
    Extent {
        width,
        height,
        depth_or_layers: layers,
    }
}

fn used_in(b: &WebGpu, buffer: &Buf) -> u64 {
    crate::buffer_of(b, buffer).unwrap().used_in.get()
}

/// A device marked lost by a refusal is marked whole again, so the next case can run on it.
fn unlose(b: &mut WebGpu) {
    *b.lost.lock().unwrap() = None;
}

#[test]
fn clears_take_the_interfaces_patterns_whole() {
    let mut b = device();
    let held: Vec<u8> = (0..64).collect();
    // Lengths the interface does not name, and ranges ending inside a pattern.
    for (pattern, size) in [(0, 4), (3, 6), (5, 10), (32, 32), (2, 3), (4, 6), (16, 8)] {
        let buffer = own(&mut b, &held);
        b.clear_buffer(&buffer, 0, size, &vec![0xab; pattern]);
        let what = format!("a {pattern}-byte pattern over {size} bytes");
        assert_eq!(b.status(), REFUSED, "{what}");
        assert_eq!(used_in(&b, &buffer), 0, "{what} recorded work");
        // A read back on a lost device does not wait for the GPU.
        unlose(&mut b);
        assert_eq!(read(&mut b, &buffer, 64), held, "{what} changed the buffer");
    }
    for pattern in [1, 2, 4, 8, 16] {
        let buffer = own(&mut b, &held);
        let bytes: Vec<u8> = (0..pattern as u8).map(|i| 0xf0 | i).collect();
        b.clear_buffer(&buffer, 2 * pattern as u64, 2 * pattern as u64, &bytes);
        let mut want = held.clone();
        want[2 * pattern..4 * pattern].copy_from_slice(&bytes.repeat(2));
        assert_eq!(read(&mut b, &buffer, 64), want, "a {pattern}-byte pattern");
        assert_eq!(b.status(), DeviceStatus::Ok, "a {pattern}-byte pattern");
    }
}

/// The 16-bit depth words of `n` texels, each its place over `n`.
fn depth16(n: u32) -> Vec<u8> {
    (0..n)
        .flat_map(|i| ((i * 0xffff / n) as u16).to_le_bytes())
        .collect()
}

#[test]
fn sixteen_bit_depth_from_a_buffer_goes_only_whole_counted_at_its_level() {
    let mut b = device();
    // Level 1 of a 4 by 4 texture is 2 by 2: a copy of all of it is whole.
    let t = texture(&mut b, Format::Depth16Unorm, [4, 4, 1], 2);
    let bytes = depth16(4);
    let src = own(&mut b, &bytes);
    let side = |buffer| CopyBufferTexture {
        buffer,
        offset: 0,
        row_pitch: 4,
        rows_per_layer: 2,
    };
    b.copy_buffer_to_texture(&side(&src), &region(&t, 1, 0, 0), extent(2, 2, 1));
    assert_eq!(b.status(), DeviceStatus::Ok, "level 1 whole");
    assert_eq!(read_texture(&mut b, &t, 1, extent(2, 2, 1), 2), bytes);
    // Part of level 0: from row 1, from the corner two wide and two high, and two wide all down.
    for (x, y, w, h) in [(0, 1, 4, 3), (0, 0, 2, 2), (0, 0, 2, 4)] {
        let src = own(&mut b, &depth16(w * h));
        let side = CopyBufferTexture {
            buffer: &src,
            offset: 0,
            row_pitch: 2 * w,
            rows_per_layer: h,
        };
        b.copy_buffer_to_texture(&side, &region(&t, 0, x, y), extent(w, h, 1));
        assert_eq!(b.status(), REFUSED, "{w} by {h} at ({x}, {y})");
        assert_eq!(
            used_in(&b, &src),
            0,
            "{w} by {h} at ({x}, {y}) recorded work"
        );
        unlose(&mut b);
    }
}

#[test]
fn part_of_stencil_from_a_buffer_lands_on_its_texels_alone() {
    let mut b = device();
    let t = texture(&mut b, Format::Stencil8, [4, 4, 1], 1);
    let src = own(&mut b, &[7, 8, 9, 10]);
    let side = CopyBufferTexture {
        buffer: &src,
        offset: 0,
        row_pitch: 2,
        rows_per_layer: 2,
    };
    b.copy_buffer_to_texture(&side, &region(&t, 0, 1, 2), extent(2, 2, 1));
    let mut want = vec![0; 16];
    want[9..11].copy_from_slice(&[7, 8]);
    want[13..15].copy_from_slice(&[9, 10]);
    assert_eq!(read_texture(&mut b, &t, 0, extent(4, 4, 1), 1), want);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// What the vertex shadows of a buffer are keyed on: how many times it has been written.
fn written(b: &WebGpu, buffer: &Buf) -> u64 {
    crate::buffer_of(b, buffer).unwrap().written.get()
}

/// Every route that writes a buffer counts for its converted vertex streams' shadows.
///
/// The shadows (vertex.rs `Shadow`) are made again after such a write; no route that only reads
/// the buffer counts.
#[test]
fn every_write_into_a_buffer_counts_for_its_shadows() {
    let mut b = device();
    let x = own(&mut b, &[1; 64]);
    let other = own(&mut b, &[2; 64]);
    let t = texture(&mut b, Format::R32Uint, [4, 1, 1], 1);
    let side = |buffer| CopyBufferTexture {
        buffer,
        offset: 0,
        row_pitch: 16,
        rows_per_layer: 1,
    };
    // An occlusion query begun and ended in a pass that draws nothing.
    let set = b.create_query_set(QueryKind::OcclusionAny, 1).unwrap();
    let target = draw::targets(&mut b, None).unwrap();
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: Some(&set),
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &target.color_view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear(scene::CLEAR.map(f32::to_bits)),
        store: StoreOp::Store,
    });
    b.begin_pass(&pass);
    b.begin_query(0);
    b.end_query();
    b.end_pass();
    let step = |b: &mut WebGpu, what: &str, wrote: u64, call: &dyn Fn(&mut WebGpu)| {
        let before = written(b, &x);
        call(b);
        assert_eq!(written(b, &x) - before, wrote, "{what}");
        assert_eq!(b.status(), DeviceStatus::Ok, "{what}");
    };
    step(&mut b, "a write", 1, &|b| {
        b.write_buffer(&x, 4, &[3; 4], WriteMode::Ordered)
    });
    step(&mut b, "a write from held bytes", 1, &|b| {
        let mut bytes = [4u8; 4];
        let mut memory_writer = MemoryWriter::new();
        let guest = ExclusiveSlice::new(&mut bytes[..], Ghost::assume_new(), &mut memory_writer);
        b.write_buffer_from(
            &x,
            8,
            HeldBytes {
                bytes: &guest,
                memory_writer: &mut memory_writer,
            },
            WriteMode::Ordered,
        )
    });
    step(&mut b, "a copy into it", 1, &|b| {
        b.copy_buffer(&other, 0, &x, 0, 8)
    });
    step(&mut b, "a copy out of it", 0, &|b| {
        b.copy_buffer(&x, 0, &other, 0, 8)
    });
    step(&mut b, "a clear", 1, &|b| b.clear_buffer(&x, 0, 8, &[5]));
    step(&mut b, "a copy of texels into it", 1, &|b| {
        b.copy_texture_to_buffer(&region(&t, 0, 0, 0), &side(&x), extent(4, 1, 1))
    });
    step(&mut b, "a copy of texels out of it", 0, &|b| {
        b.copy_buffer_to_texture(&side(&x), &region(&t, 0, 0, 0), extent(4, 1, 1))
    });
    step(&mut b, "a read back", 0, &|b| {
        read(b, &x, 64);
    });
    step(&mut b, "query results", 1, &|b| {
        b.resolve_queries(&set, 0, 1, &x, 16).unwrap()
    });
}

/// A dispatch counts for the shadows of each buffer bound for it to write, and of none bound to be read.
#[test]
fn a_dispatch_counts_for_the_shadows_of_the_buffers_it_may_write() {
    let mut b = device();
    let source = "
@group(0) @binding(160) var<storage, read_write> into: array<u32>;
@group(0) @binding(161) var<storage, read> source: array<u32>;
@compute @workgroup_size(1) fn go() {
    into[0] = source[0];
}
";
    let shader = draw::shader(&mut b, source, "go", ShaderStage::Compute).unwrap();
    let program = b.create_program(&Program::Compute(&shader)).unwrap();
    let usage = BufferUsage::STORAGE | BufferUsage::COPY_DST;
    let [into, from] = [0u8, 7].map(|k| draw::buffer(&mut b, &[k; 16], usage).unwrap());
    let entry = |binding, buffer, writable| BindingEntry {
        binding,
        stages: StageSet::COMPUTE,
        resource: BindingResource::StorageBuffer {
            range: BufferRange {
                buffer,
                offset: 0,
                size: 16,
            },
            writable,
        },
    };
    let set = [entry(160, &into, true), entry(161, &from, false)];
    let set = b.create_binding_set(&set).unwrap();
    let mut bindings = [None; MAX_BINDING_SETS];
    bindings[0] = Some(&set);
    let before = [written(&b, &into), written(&b, &from)];
    b.dispatch(&DispatchCall {
        program: &program,
        bindings,
        immediates: &[],
        groups: DispatchGroups::Direct([1, 1, 1]),
    })
    .unwrap();
    let after = [written(&b, &into), written(&b, &from)];
    assert_eq!(after, [before[0] + 1, before[1]]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A region of a format whose texels come in pairs starts at a pair: one starting inside a pair is refused by each write
/// and read of its bytes, by the host or through a buffer, and the texels stay as they were.
#[test]
fn regions_starting_inside_a_pair_are_refused() {
    let mut b = device();
    let held: Vec<u8> = (0..8).collect();
    let rows = own(&mut b, &[0xee; 256]);
    for format in [Format::Rgbg8Unorm, Format::Grgb8Unorm] {
        let t = b.create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format,
            width: 4,
            height: 1,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        });
        let t = t.unwrap();
        let all = region(&t, 0, 0, 0);
        b.write_texture(&all, extent(4, 1, 1), &held, 8, 1, WriteMode::Ordered);
        let pair = extent(2, 1, 1);
        let side = CopyBufferTexture {
            buffer: &rows,
            offset: 0,
            row_pitch: 256,
            rows_per_layer: 1,
        };
        type Call<'a> = &'a dyn Fn(&mut WebGpu, u32);
        let calls: [(&str, Call); 3] = [
            ("a write", &|b, x| {
                b.write_texture(
                    &region(&t, 0, x, 0),
                    pair,
                    &[0xdd; 4],
                    4,
                    1,
                    WriteMode::Ordered,
                )
            }),
            ("a copy from a buffer", &|b, x| {
                b.copy_buffer_to_texture(&side, &region(&t, 0, x, 0), pair)
            }),
            ("a copy into a buffer", &|b, x| {
                b.copy_texture_to_buffer(&region(&t, 0, x, 0), &side, pair)
            }),
        ];
        for (what, call) in calls {
            call(&mut b, 1);
            assert_eq!(b.status(), REFUSED, "{format:?}: {what}");
            unlose(&mut b);
        }
        let mut got = [0; 4];
        let region = region(&t, 0, 1, 0);
        let read = b.read_back_now(
            &ReadSource::Texture {
                region,
                extent: pair,
            },
            &mut got,
        );
        let why = "a read back of a two-pixel format starting inside a pair";
        assert_eq!(read, Err(GpuError::Invalid(why)), "{format:?}");
        assert_eq!(read_texture(&mut b, &t, 0, extent(4, 1, 1), 2), held);
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

#[test]
fn an_ordered_depth_write_lands_after_the_work_recorded_before_it() {
    let mut b = device();
    let d = texture(&mut b, Format::Depth32Float, [2, 2, 1], 1);
    let e = texture(&mut b, Format::Depth32Float, [2, 2, 1], 1);
    let words = |v: f32| -> Vec<u8> { (0..4).flat_map(|_| v.to_le_bytes()).collect() };
    let all = extent(2, 2, 1);
    b.write_texture(
        &region(&d, 0, 0, 0),
        all,
        &words(0.25),
        8,
        2,
        WriteMode::Ordered,
    );
    b.copy_texture(&region(&d, 0, 0, 0), &region(&e, 0, 0, 0), all);
    b.write_texture(
        &region(&d, 0, 0, 0),
        all,
        &words(0.75),
        8,
        2,
        WriteMode::Ordered,
    );
    assert_eq!(read_texture(&mut b, &e, 0, all, 4), words(0.25), "the copy");
    assert_eq!(
        read_texture(&mut b, &d, 0, all, 4),
        words(0.75),
        "the texture"
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}

#[test]
fn writes_staged_through_a_buffer_are_counted() {
    let mut b = device();
    let x = own(&mut b, &[0; 16]);
    let before = b.counters().staged_writes;
    // Not whole words: staged and copied in the lead encoder.
    b.write_buffer(&x, 1, &[9; 3], WriteMode::Ordered);
    assert_eq!(
        b.counters().staged_writes - before,
        1,
        "a write of part of a word"
    );
    let t = texture(&mut b, Format::R8Uint, [4, 1, 1], 1);
    let before = b.counters().staged_writes;
    let mut bytes = [1u8, 2, 3, 4];
    let mut memory_writer = MemoryWriter::new();
    let guest = ExclusiveSlice::new(&mut bytes[..], Ghost::assume_new(), &mut memory_writer);
    b.write_texture_from(
        &region(&t, 0, 0, 0),
        extent(4, 1, 1),
        HeldBytes {
            bytes: &guest,
            memory_writer: &mut memory_writer,
        },
        4,
        1,
        WriteMode::Ordered,
    );
    assert_eq!(
        b.counters().staged_writes - before,
        1,
        "texels from held bytes"
    );
    assert_eq!(
        read_texture(&mut b, &t, 0, extent(4, 1, 1), 1),
        [1, 2, 3, 4]
    );
    assert_eq!(read(&mut b, &x, 16)[..4], [0, 9, 9, 9]);
}

/// Whether a copy out of an 8-bit texture went through a buffer; its rows land in place either way.
///
/// The texture is `width` by `rows` and `layers`, copied into a buffer at `offset`, rows `pitch`
/// apart and layers `rows_per_layer` rows apart.
fn padded(
    b: &mut WebGpu,
    (width, rows, layers): (u32, u32, u32),
    offset: u64,
    pitch: u32,
    rows_per_layer: u32,
) -> bool {
    let t = texture(b, Format::R8Uint, [width, rows, layers], 1);
    let texels: Vec<u8> = (0..width * rows * layers)
        .map(|i| (i % 251) as u8 + 1)
        .collect();
    let all = extent(width, rows, layers);
    b.write_texture(
        &region(&t, 0, 0, 0),
        all,
        &texels,
        width,
        rows,
        WriteMode::Ordered,
    );
    let size = offset + u64::from(pitch) * u64::from(rows_per_layer * layers);
    let x = own(b, &vec![0; size as usize]);
    let before = b.slow_paths().counts[SlowPath::RowsRepacked as usize];
    let side = CopyBufferTexture {
        buffer: &x,
        offset,
        row_pitch: pitch,
        rows_per_layer,
    };
    b.copy_texture_to_buffer(&region(&t, 0, 0, 0), &side, all);
    let repacked = b.slow_paths().counts[SlowPath::RowsRepacked as usize] - before;
    let got = read(b, &x, size);
    let mut want = vec![0; size as usize];
    for (k, row) in texels.chunks(width as usize).enumerate() {
        let (l, r) = (k as u32 / rows, k as u32 % rows);
        let at = offset as usize + ((l * rows_per_layer + r) * pitch) as usize;
        want[at..at + width as usize].copy_from_slice(row);
    }
    assert_eq!(got, want, "{width} by {rows} by {layers} at {offset}");
    assert_eq!(b.status(), DeviceStatus::Ok);
    repacked == 1
}

#[test]
fn copies_out_with_gaps_go_through_a_buffer_where_direct3d_12_writes_the_padding() {
    let mut b = device();
    b.padded_reads = true;
    // Rows apart by more than a row: through a buffer, unless the offset is a placement's.
    assert!(padded(&mut b, (4, 2, 1), 4, 256, 2), "two rows, a gap");
    assert!(
        !padded(&mut b, (4, 2, 1), 512, 256, 2),
        "two rows at a placement"
    );
    // No gap: one row, rows a row apart, layers their rows apart, or one layer.
    assert!(!padded(&mut b, (4, 1, 1), 4, 256, 1), "one row");
    assert!(!padded(&mut b, (256, 2, 1), 4, 256, 2), "rows a row apart");
    assert!(
        !padded(&mut b, (4, 1, 2), 4, 256, 1),
        "layers their rows apart"
    );
    assert!(
        !padded(&mut b, (4, 1, 1), 4, 256, 2),
        "one layer, rows to spare"
    );
    // Layers apart by more than their rows.
    assert!(padded(&mut b, (4, 1, 2), 4, 256, 2), "layers a row apart");
    // Without the rule, no copy at a pitch WebGPU takes goes through a buffer.
    b.padded_reads = false;
    assert!(
        !padded(&mut b, (4, 2, 1), 4, 256, 2),
        "two rows, a gap, the rule off"
    );
}

fn counted(b: &mut WebGpu, path: SlowPath) -> u64 {
    b.slow_paths().counts[path as usize]
}

/// Copies between whole words of the arena, and clears of whole words, stay native.
///
/// A copy within the arena goes through a temporary holding the bytes in the same place of their
/// word as the source, and a clear's staged block sits in the same place of its word as the range,
/// so neither copies a byte at a time (`UnalignedBufferEdge`).
#[test]
fn whole_word_copies_in_the_arena_and_clears_stay_native() {
    let mut b = device();
    let arena = |b: &mut WebGpu, bytes: &[u8]| {
        let buffer = b
            .create_buffer(&BufferDesc {
                size: 256,
                usage: BufferUsage::UNIFORM,
                intent: MapIntent::Often,
            })
            .unwrap();
        b.write_buffer(&buffer, 0, bytes, WriteMode::Ordered);
        buffer
    };
    let a_bytes: Vec<u8> = (0..=255).collect();
    let (a, c) = (arena(&mut b, &a_bytes), arena(&mut b, &[0; 256]));
    let before = counted(&mut b, SlowPath::UnalignedBufferEdge);
    b.copy_buffer(&a, 20, &c, 68, 8);
    assert_eq!(
        counted(&mut b, SlowPath::UnalignedBufferEdge) - before,
        0,
        "the copy"
    );
    let mut want = vec![0; 256];
    want[68..76].copy_from_slice(&a_bytes[20..28]);
    assert_eq!(read(&mut b, &c, 256), want, "the copy");
    let x = own(&mut b, &[0; 32]);
    let before = counted(&mut b, SlowPath::UnalignedBufferEdge);
    b.clear_buffer(&x, 8, 8, &[1, 2, 3, 4]);
    assert_eq!(
        counted(&mut b, SlowPath::UnalignedBufferEdge) - before,
        0,
        "the clear"
    );
    let mut want = vec![0; 32];
    want[8..16].copy_from_slice(&[1, 2, 3, 4, 1, 2, 3, 4]);
    assert_eq!(read(&mut b, &x, 32), want, "the clear");
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A depth write into a texture no recorded work uses goes ahead of the open pass.
///
/// It does not split the pass (`WriteSplitPass`).
#[test]
fn a_depth_write_nothing_recorded_uses_leaves_the_pass_whole() {
    let mut b = device();
    let d = texture(&mut b, Format::Depth32Float, [2, 2, 1], 1);
    let target = draw::targets(&mut b, None).unwrap();
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &target.color_view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear(scene::CLEAR.map(f32::to_bits)),
        store: StoreOp::Store,
    });
    let words: Vec<u8> = (0..4).flat_map(|_| 0.5f32.to_le_bytes()).collect();
    b.begin_pass(&pass);
    let before = counted(&mut b, SlowPath::WriteSplitPass);
    b.write_texture(
        &region(&d, 0, 0, 0),
        extent(2, 2, 1),
        &words,
        8,
        2,
        WriteMode::Ordered,
    );
    assert_eq!(counted(&mut b, SlowPath::WriteSplitPass) - before, 0);
    b.end_pass();
    assert_eq!(read_texture(&mut b, &d, 0, extent(2, 2, 1), 4), words);
    assert_eq!(b.status(), DeviceStatus::Ok);
}
