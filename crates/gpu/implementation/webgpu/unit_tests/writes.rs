//! Writes in their three modes keep the order the interface promises: exact answers through
//! copies and read backs, and an ordered write inside a pass splits it without losing what it drew.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::{allowance, clears, draw, scene};
use vstd::prelude::Ghost;
use wcontainers_gpu::HeldBytes;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;
use wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice;

use wcontainers_gpu::{
    Gpu, Object, draw::ColorAttachment, draw::LoadOp, draw::PassDesc, draw::StoreOp,
    error::DeviceStatus, format::FORMAT_FACTS, format::Format, resource::BufferDesc,
    resource::BufferUsage, resource::Extent, resource::MapIntent, resource::Origin,
    resource::QueryKind, resource::ReadSource, resource::TextureRegion, resource::TextureUsage,
    resource::WriteMode, slow::SlowPath,
};
use wcontainers_gpu_webgpu::WebGpu;

pub(super) fn device() -> WebGpu {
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

pub(super) fn words(v: u32) -> Vec<u8> {
    (0..4u32).flat_map(|i| (v + i).to_le_bytes()).collect()
}

/// A buffer copied out between writes of each mode: every copy sees the bytes written just before it.
#[test]
fn writes_take_effect_in_command_order() {
    let mut b = device();
    let buffer = |b: &mut WebGpu| {
        b.create_buffer(&BufferDesc {
            size: 16,
            usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST | BufferUsage::READ_BACK,
            intent: MapIntent::Often,
        })
        .unwrap()
    };
    let src = buffer(&mut b);
    let dst: Vec<_> = (0..3).map(|_| buffer(&mut b)).collect();
    b.write_buffer(&src, 0, &words(100), WriteMode::Ordered);
    b.copy_buffer(&src, 0, &dst[0], 0, 16);
    b.write_buffer(&src, 0, &words(200), WriteMode::Ordered);
    b.copy_buffer(&src, 0, &dst[1], 0, 16);
    b.write_buffer(&src, 0, &words(300), WriteMode::Discard);
    b.copy_buffer(&src, 0, &dst[2], 0, 16);
    let reads: Vec<_> = dst
        .iter()
        .map(|d| {
            b.read_back(&ReadSource::Buffer {
                buffer: d,
                offset: 0,
                size: 16,
            })
            .unwrap()
        })
        .collect();
    b.submit();
    for (rb, want) in reads.into_iter().zip([100, 200, 300]) {
        b.wait_read(&rb);
        let mut got = vec![0; 16];
        b.finish_read(rb, &mut got);
        assert_eq!(got, words(want));
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
    let c = b.counters();
    assert_eq!((c.staged_writes, c.renames), (1, 1), "{c:?}");
}

/// An ordered write of a vertex buffer the open pass already drew with ends the pass, copies, and
/// opens it again loading what was drawn: the picture is still Direct3D's triangle.
#[test]
fn ordered_write_in_a_pass_splits_it() {
    let mut b = device();
    let p = draw::prepare(&mut b, scene::Scene::Triangle, draw::Twist::None).unwrap();
    let t = draw::targets(&mut b, None).unwrap();
    draw::begin(&mut b, &t, true);
    draw::draw(&mut b, &p);
    let vertices: Vec<u8> = bytemuck::cast_slice(&scene::TRIANGLE).to_vec();
    b.write_buffer(&p.vertices, 0, &vertices, WriteMode::Ordered);
    draw::draw(&mut b, &p);
    b.end_pass();
    let rb = draw::read(&mut b, &t).unwrap();
    b.submit();
    b.wait_read(&rb);
    let mut rgba = vec![0; (scene::WIDTH * scene::HEIGHT * 4) as usize];
    b.finish_read(rb, &mut rgba);
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert_eq!(b.slow_paths().counts[SlowPath::WriteSplitPass as usize], 1);
    assert!(
        allowance::within(&rgba, &reference("triangle.png"), "triangle.png"),
        "the split pass lost or changed what it drew"
    );
}

pub(super) fn read_buffer_back(
    b: &mut WebGpu,
    buffer: &<WebGpu as Gpu>::Buffer,
    size: u64,
) -> <WebGpu as Gpu>::Readback {
    b.read_back(&ReadSource::Buffer {
        buffer,
        offset: 0,
        size,
    })
    .unwrap()
}

pub(super) fn finish(b: &mut WebGpu, rb: <WebGpu as Gpu>::Readback, len: usize) -> Vec<u8> {
    b.wait_read(&rb);
    let mut got = vec![0; len];
    b.finish_read(rb, &mut got);
    got
}

pub(super) fn buffer(
    b: &mut WebGpu,
    size: u64,
    usage: BufferUsage,
    intent: MapIntent,
) -> <WebGpu as Gpu>::Buffer {
    b.create_buffer(&BufferDesc {
        size,
        usage: usage | BufferUsage::COPY_SRC | BufferUsage::COPY_DST | BufferUsage::READ_BACK,
        intent,
    })
    .unwrap()
}

/// A read back recorded before a write sees the bytes from before it, in every mode that may meet
/// recorded work, for buffers and textures.
#[test]
fn read_backs_see_the_bytes_before_a_later_write() {
    let mut b = device();
    for mode in [WriteMode::Ordered, WriteMode::Discard] {
        let buf = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
        b.write_buffer(&buf, 0, &words(1), WriteMode::Ordered);
        let f = b.submit();
        b.wait_fence(&f);
        let rb = read_buffer_back(&mut b, &buf, 16);
        b.write_buffer(&buf, 0, &words(2), mode);
        let after = read_buffer_back(&mut b, &buf, 16);
        b.submit();
        assert_eq!(finish(&mut b, rb, 16), words(1), "{mode:?}");
        assert_eq!(finish(&mut b, after, 16), words(2), "{mode:?}");
    }
    let (texture, _) = draw::texture_2d(
        &mut b,
        Format::Rgba8Unorm,
        4,
        4,
        TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
    )
    .unwrap();
    let region = TextureRegion {
        texture: &texture,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    };
    let extent = Extent {
        width: 4,
        height: 4,
        depth_or_layers: 1,
    };
    b.write_texture(&region, extent, &[11; 64], 16, 4, WriteMode::Ordered);
    let f = b.submit();
    b.wait_fence(&f);
    let rb = b
        .read_back(&ReadSource::Texture {
            region: TextureRegion { ..region },
            extent,
        })
        .unwrap();
    b.write_texture(&region, extent, &[22; 64], 16, 4, WriteMode::Ordered);
    let after = b
        .read_back(&ReadSource::Texture { region, extent })
        .unwrap();
    b.submit();
    assert_eq!(finish(&mut b, rb, 64), [11; 64]);
    assert_eq!(finish(&mut b, after, 64), [22; 64]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Destroying a buffer and a texture after recording a read back of them, before the submit, leaves
/// the recorded read back its bytes.
#[test]
fn destroy_after_a_recorded_read_back_waits_for_it() {
    let mut b = device();
    let buf = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    b.write_buffer(&buf, 0, &words(5), WriteMode::Ordered);
    let (texture, _) = draw::texture_2d(
        &mut b,
        Format::Rgba8Unorm,
        4,
        4,
        TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
    )
    .unwrap();
    let region = TextureRegion {
        texture: &texture,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    };
    let extent = Extent {
        width: 4,
        height: 4,
        depth_or_layers: 1,
    };
    b.write_texture(&region, extent, &[33; 64], 16, 4, WriteMode::Ordered);
    let f = b.submit();
    b.wait_fence(&f);
    let from_buffer = read_buffer_back(&mut b, &buf, 16);
    let from_texture = b
        .read_back(&ReadSource::Texture { region, extent })
        .unwrap();
    b.destroy(Object::Buffer(buf));
    b.destroy(Object::Texture(texture));
    b.submit();
    assert_eq!(finish(&mut b, from_buffer, 16), words(5));
    assert_eq!(finish(&mut b, from_texture, 64), [33; 64]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A clear to a non-zero pattern over more than one pattern block, at an offset, leaves the bytes
/// around it alone; the slow path is counted once.
#[test]
fn clears_to_a_pattern_fill_exactly() {
    const SIZE: u64 = 200_000;
    let mut b = device();
    let buf = buffer(&mut b, SIZE + 32, BufferUsage::empty(), MapIntent::Rarely);
    b.write_buffer(
        &buf,
        0,
        &vec![0xee; (SIZE + 32) as usize],
        WriteMode::Ordered,
    );
    let pattern = [1, 2, 3, 4, 5, 6, 7, 8];
    b.clear_buffer(&buf, 16, SIZE, &pattern);
    let rb = read_buffer_back(&mut b, &buf, SIZE + 32);
    b.submit();
    let got = finish(&mut b, rb, (SIZE + 32) as usize);
    let mut want = vec![0xee; 16];
    want.extend(pattern.iter().cycle().take(SIZE as usize));
    want.extend([0xee; 16]);
    assert!(got == want, "the pattern clear wrote the wrong bytes");
    assert_eq!(
        b.slow_paths().counts[SlowPath::PatternClearCopied as usize],
        1
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Uniform buffers written often live in the arena: discards between copies move them and each copy
/// sees its own bytes; copies between two of them, read backs and destroying them keep exact bytes.
#[test]
fn arena_buffers_keep_command_order() {
    let mut b = device();
    let arena = |b: &mut WebGpu| {
        b.create_buffer(&BufferDesc {
            size: 16,
            usage: BufferUsage::UNIFORM,
            intent: MapIntent::Often,
        })
        .unwrap()
    };
    let (a, c) = (arena(&mut b), arena(&mut b));
    let out: Vec<_> = (0..3)
        .map(|_| buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely))
        .collect();
    b.write_buffer(&a, 0, &words(10), WriteMode::Discard);
    b.copy_buffer(&a, 0, &out[0], 0, 16);
    b.write_buffer(&a, 0, &words(20), WriteMode::Discard);
    b.copy_buffer(&a, 0, &out[1], 0, 16);
    b.copy_buffer(&a, 0, &c, 0, 16);
    b.write_buffer(&a, 0, &words(30), WriteMode::Ordered);
    b.copy_buffer(&c, 0, &out[2], 0, 16);
    let reads: Vec<_> = out
        .iter()
        .map(|o| read_buffer_back(&mut b, o, 16))
        .collect();
    let direct = read_buffer_back(&mut b, &a, 16);
    b.destroy(Object::Buffer(a));
    b.submit();
    for (rb, want) in reads.into_iter().zip([10, 20, 20]) {
        assert_eq!(finish(&mut b, rb, 16), words(want));
    }
    assert_eq!(finish(&mut b, direct, 16), words(30));
    assert_eq!(b.status(), DeviceStatus::Ok);
    let k = b.counters();
    assert_eq!((k.renames, k.slices, k.staged_writes), (0, 1, 1), "{k:?}");
    assert_eq!(
        b.slow_paths().counts[SlowPath::CopyWithinBuffer as usize],
        1
    );
}

/// A write from bytes another party holds into the second uniform buffer of the arena lands at its
/// own offset there, leaves the first as it was, and counts its bytes as a buffer write.
#[test]
fn arena_buffers_take_writes_from_held_bytes_in_place() {
    let mut b = device();
    let arena = |b: &mut WebGpu| {
        b.create_buffer(&BufferDesc {
            size: 16,
            usage: BufferUsage::UNIFORM,
            intent: MapIntent::Often,
        })
        .unwrap()
    };
    let (first, second) = (arena(&mut b), arena(&mut b));
    b.write_buffer(&first, 0, &words(10), WriteMode::Ordered);
    b.write_buffer(&second, 0, &words(20), WriteMode::Ordered);
    let mut held = words(30)[..8].to_vec();
    let mut memory_writer = MemoryWriter::new();
    let guest = ExclusiveSlice::new(held.as_mut_slice(), Ghost::assume_new(), &mut memory_writer);
    // A shorter write first: each counts for its own length.
    let mut few = words(70)[..4].to_vec();
    let mut few_writer = MemoryWriter::new();
    let few_guest = ExclusiveSlice::new(few.as_mut_slice(), Ghost::assume_new(), &mut few_writer);
    let before = b.counters().buffer_bytes;
    b.write_buffer_from(
        &second,
        4,
        HeldBytes {
            bytes: &few_guest,
            memory_writer: &mut few_writer,
        },
        WriteMode::Ordered,
    );
    assert_eq!(b.counters().buffer_bytes - before, 4);
    b.write_buffer_from(
        &second,
        4,
        HeldBytes {
            bytes: &guest,
            memory_writer: &mut memory_writer,
        },
        WriteMode::Ordered,
    );
    assert_eq!(b.counters().buffer_bytes - before, 12);
    let reads = [first, second].map(|buffer| read_buffer_back(&mut b, &buffer, 16));
    b.submit();
    let [got_first, got_second] = reads.map(|rb| finish(&mut b, rb, 16));
    assert_eq!(got_first, words(10), "the first buffer");
    let mut want = words(20);
    want[4..12].copy_from_slice(&words(30)[..8]);
    assert_eq!(got_second, want, "the second buffer");
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Seeded random buffer writes in every mode, copies between buffers and within one, and clears to
/// patterns, at any byte offset and length, checked against a model of the bytes after each batch.
/// A `NoOverwrite` write is made only where it keeps its promise: over bytes no command and no
/// `Ordered` write since the last wait touches; elsewhere the write is `Ordered`.
/// `WEBGPU_SEED` replays a run; `WEBGPU_CASES` is how many operations it runs (default 400).
#[test]
pub(super) fn byte_granular_buffer_operations_match_a_model() {
    const SIZE: usize = 1024;
    let seed = std::env::var("WEBGPU_SEED").map_or(0x5eed, |s| s.parse().unwrap());
    let cases: usize = std::env::var("WEBGPU_CASES").map_or(400, |s| s.parse().unwrap());
    eprintln!("seed {seed}, {cases} operations");
    let mut rng = fastrand::Rng::with_seed(seed);
    let mut b = device();
    let bufs = [
        buffer(&mut b, SIZE as u64, BufferUsage::VERTEX, MapIntent::Rarely),
        buffer(&mut b, SIZE as u64, BufferUsage::empty(), MapIntent::Rarely),
    ];
    let mut model = [vec![0u8; SIZE], vec![0u8; SIZE]];
    // Bytes a command or an ordered write touched since the last wait.
    let mut busy = [vec![true; SIZE], vec![true; SIZE]];
    let mark = |busy: &mut [Vec<bool>; 2], i: usize, at: usize, len: usize| {
        busy[i][at..at + len].fill(true);
    };
    for (buf, m) in bufs.iter().zip(&mut model) {
        rng.fill(m);
        b.write_buffer(buf, 0, m, WriteMode::Ordered);
    }
    let (mut no_overwrites, mut demoted, mut within) = (0, 0, 0);
    for case in 0..cases {
        let i = rng.usize(0..2);
        let len = rng.usize(1..=64);
        let at = rng.usize(0..=SIZE - len);
        match rng.u8(0..3) {
            0 => {
                let data: Vec<u8> = (0..len).map(|_| rng.u8(..)).collect();
                let mut mode = [
                    WriteMode::Ordered,
                    WriteMode::NoOverwrite,
                    WriteMode::Discard,
                ][rng.usize(0..3)];
                if mode == WriteMode::NoOverwrite {
                    if busy[i][at..at + len].contains(&true) {
                        mode = WriteMode::Ordered;
                        demoted += 1;
                    } else {
                        no_overwrites += 1;
                    }
                }
                if mode == WriteMode::Discard {
                    // Discard drops the old contents: write the whole buffer.
                    rng.fill(&mut model[i]);
                    model[i][at..at + len].copy_from_slice(&data);
                    let whole = model[i].clone();
                    b.write_buffer(&bufs[i], 0, &whole, mode);
                    busy[i].fill(false);
                } else {
                    b.write_buffer(&bufs[i], at as u64, &data, mode);
                    model[i][at..at + len].copy_from_slice(&data);
                    if mode == WriteMode::Ordered {
                        mark(&mut busy, i, at, len);
                    }
                }
            }
            1 => {
                let j = rng.usize(0..2);
                let mut from = rng.usize(0..=SIZE - len);
                if i == j {
                    within += 1;
                    // Within one buffer the ranges do not overlap.
                    while from < at + len && at < from + len {
                        from = rng.usize(0..=SIZE - len);
                    }
                }
                b.copy_buffer(&bufs[j], from as u64, &bufs[i], at as u64, len as u64);
                let bytes = model[j][from..from + len].to_vec();
                model[i][at..at + len].copy_from_slice(&bytes);
                mark(&mut busy, j, from, len);
                mark(&mut busy, i, at, len);
            }
            _ => {
                let pattern: Vec<u8> = (0..[1, 2, 4, 8, 16][rng.usize(0..5)])
                    .map(|_| rng.u8(..))
                    .collect();
                let len = (len / pattern.len()).max(1) * pattern.len();
                let at = at.min(SIZE - len);
                b.clear_buffer(&bufs[i], at as u64, len as u64, &pattern);
                for (k, v) in model[i][at..at + len].iter_mut().enumerate() {
                    *v = pattern[k % pattern.len()];
                }
                mark(&mut busy, i, at, len);
            }
        }
        if case % 50 == 49 || case == cases - 1 {
            for (buf, m) in bufs.iter().zip(&model) {
                let rb = read_buffer_back(&mut b, buf, SIZE as u64);
                b.submit();
                assert!(
                    finish(&mut b, rb, SIZE) == *m,
                    "bytes differ from the model after operation {case} (seed {seed})"
                );
            }
            for x in &mut busy {
                x.fill(false);
            }
        }
    }
    eprintln!(
        "{no_overwrites} no-overwrite writes, {demoted} made ordered, {within} copies within one buffer"
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert_eq!(
        b.slow_paths().counts[SlowPath::CopyWithinBuffer as usize],
        within
    );
}

/// Writes of any length after a submit, so that none meets a recorded command, take effect in the
/// order they were made in every pair of modes, also when the first is not whole words.
#[test]
fn writes_of_any_length_keep_their_order() {
    let mut b = device();
    let modes = [
        WriteMode::Ordered,
        WriteMode::NoOverwrite,
        WriteMode::Discard,
    ];
    for first in modes {
        for second in modes {
            for (one, two) in [(&[1u8, 1, 1][..], &[2u8, 2, 2, 2][..]), (&[1; 4], &[2; 3])] {
                let x = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
                b.write_buffer(&x, 0, &[0; 16], WriteMode::Ordered);
                let f = b.submit();
                b.wait_fence(&f);
                b.write_buffer(&x, 0, one, first);
                b.write_buffer(&x, 0, two, second);
                let rb = read_buffer_back(&mut b, &x, 4);
                b.submit();
                // A `Discard` leaves the bytes outside what it writes undefined.
                let defined = if second == WriteMode::Discard {
                    two.len()
                } else {
                    one.len().max(two.len())
                };
                let mut want = vec![1; defined];
                want[..two.len()].copy_from_slice(two);
                let got = finish(&mut b, rb, 4);
                assert_eq!(
                    got[..want.len()],
                    want[..],
                    "{first:?} {} bytes, then {second:?} {} bytes",
                    one.len(),
                    two.len()
                );
            }
        }
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A write of bytes not in whole words into a buffer the open pass does not use, and one after a
/// `Discard` renamed a buffer it does use, go ahead of the pass without splitting it, also while an
/// occlusion query runs; the picture is still Direct3D's triangle.
#[test]
fn writes_ahead_of_a_pass_do_not_split_it() {
    let mut b = device();
    let p = draw::prepare(&mut b, scene::Scene::Triangle, draw::Twist::None).unwrap();
    let t = draw::targets(&mut b, None).unwrap();
    let other = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    let queries = b.create_query_set(QueryKind::OcclusionAny, 1).unwrap();
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: Some(&queries),
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &t.color_view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear(scene::CLEAR.map(f32::to_bits)),
        store: StoreOp::Store,
    });
    b.begin_pass(&pass);
    b.begin_query(0);
    draw::draw(&mut b, &p);
    b.write_buffer(&other, 1, &[7, 7, 7], WriteMode::Ordered);
    let mut vertices: Vec<u8> = bytemuck::cast_slice(&scene::TRIANGLE).to_vec();
    b.write_buffer(&p.vertices, 0, &vertices, WriteMode::Discard);
    // The last byte again alone, with the same value: not whole words.
    let last = vertices.pop().unwrap();
    b.write_buffer(
        &p.vertices,
        vertices.len() as u64,
        &[last],
        WriteMode::NoOverwrite,
    );
    draw::draw(&mut b, &p);
    b.end_query();
    b.end_pass();
    let rb = draw::read(&mut b, &t).unwrap();
    let small = read_buffer_back(&mut b, &other, 4);
    b.submit();
    assert_eq!(finish(&mut b, small, 4)[1..], [7, 7, 7]);
    let rgba = finish(&mut b, rb, (scene::WIDTH * scene::HEIGHT * 4) as usize);
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert_eq!(b.slow_paths().counts[SlowPath::WriteSplitPass as usize], 0);
    assert!(
        allowance::within(&rgba, &reference("triangle.png"), "triangle.png"),
        "the picture changed"
    );
}

fn reference(name: &str) -> Vec<u8> {
    let path = format!(
        "{}/../../../graphics-test/references/d3d11/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let mut reader = png::Decoder::new(std::io::Cursor::new(std::fs::read(path).unwrap()))
        .read_info()
        .unwrap();
    let mut want = vec![0; reader.output_buffer_size().unwrap()];
    reader.next_frame(&mut want).unwrap();
    want
}

/// A copy whose source and destination sit at different places within a word, larger than one
/// dispatch of the edge program may merge, is exact.
#[test]
fn large_copies_between_places_in_a_word_are_exact() {
    const SIZE: u64 = 16 << 20;
    let mut b = device();
    let total = SIZE + 16;
    let (s, d) = (
        buffer(&mut b, total, BufferUsage::empty(), MapIntent::Rarely),
        buffer(&mut b, total, BufferUsage::empty(), MapIntent::Rarely),
    );
    let src: Vec<u8> = (0..total).map(|i| (i * 7 + i / 251) as u8).collect();
    b.write_buffer(&s, 0, &src, WriteMode::Ordered);
    b.write_buffer(&d, 0, &vec![0xee; total as usize], WriteMode::Ordered);
    b.copy_buffer(&s, 1, &d, 2, SIZE);
    let rb = read_buffer_back(&mut b, &d, total);
    b.submit();
    let got = finish(&mut b, rb, total as usize);
    let mut want = vec![0xee; total as usize];
    want[2..2 + SIZE as usize].copy_from_slice(&src[1..1 + SIZE as usize]);
    assert_eq!(b.status(), DeviceStatus::Ok);
    let wrong = got.iter().zip(&want).filter(|(a, b)| a != b).count();
    assert_eq!(wrong, 0, "bytes wrong");
}

/// A range of whole words cleared to ones, one byte of them, or zeros holds each byte of the pattern: only a pattern all
/// zero is a clear to zero.
#[test]
fn whole_words_clear_to_the_patterns_own_bytes() {
    let mut b = device();
    for pattern in [vec![1u8], vec![1; 4], vec![0, 0, 0, 1], vec![0; 4]] {
        let buf = buffer(&mut b, 24, BufferUsage::empty(), MapIntent::Rarely);
        b.write_buffer(&buf, 0, &[0xee; 24], WriteMode::Ordered);
        b.clear_buffer(&buf, 4, 16, &pattern);
        let rb = read_buffer_back(&mut b, &buf, 24);
        b.submit();
        let got = finish(&mut b, rb, 24);
        let filled = pattern.repeat(16 / pattern.len());
        let want = [vec![0xee; 4], filled, vec![0xee; 4]].concat();
        assert_eq!(got, want, "{pattern:?}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Only a clear to something counts as a pattern copied: one to zero does not, though a range not in whole words is copied
/// for it too, nor does one of no bytes.
#[test]
fn a_clear_to_zero_is_no_pattern_copied() {
    let mut b = device();
    let copied = |b: &mut WebGpu| b.slow_paths().counts[SlowPath::PatternClearCopied as usize];
    for (offset, size, pattern, counts) in [
        (0, 8, 0, 0),
        (1, 6, 0, 0),
        (0, 8, 1, 1),
        (1, 6, 1, 1),
        (3, 1, 1, 1),
        (4, 0, 1, 0),
    ] {
        let buf = buffer(&mut b, 8, BufferUsage::empty(), MapIntent::Rarely);
        b.write_buffer(&buf, 0, &[0xee; 8], WriteMode::Ordered);
        let before = copied(&mut b);
        b.clear_buffer(&buf, offset, size, &[pattern]);
        assert_eq!(copied(&mut b) - before, counts, "{pattern} from {offset}");
        let rb = read_buffer_back(&mut b, &buf, 8);
        b.submit();
        let mut want = [0xee; 8];
        want[offset as usize..(offset + size) as usize].fill(pattern);
        assert_eq!(finish(&mut b, rb, 8), want, "{pattern} from {offset}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Clears to every pattern length the interface names, over a range longer than the pattern block
/// at an offset not in whole words, fill exactly.
#[test]
fn clears_take_every_pattern_length() {
    const SIZE: u64 = 120_000;
    let mut b = device();
    for len in [1u8, 2, 4, 8, 16] {
        let buf = buffer(&mut b, SIZE + 2, BufferUsage::empty(), MapIntent::Rarely);
        b.write_buffer(
            &buf,
            0,
            &vec![0xee; (SIZE + 2) as usize],
            WriteMode::Ordered,
        );
        let pattern: Vec<u8> = (1..=len).collect();
        b.clear_buffer(&buf, 1, SIZE, &pattern);
        let rb = read_buffer_back(&mut b, &buf, SIZE + 2);
        b.submit();
        let got = finish(&mut b, rb, (SIZE + 2) as usize);
        let mut want = vec![0xee];
        want.extend(pattern.iter().cycle().take(SIZE as usize));
        want.push(0xee);
        let first = got.iter().zip(&want).position(|(a, b)| a != b);
        assert_eq!(first, None, "pattern of {len} bytes");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Copies between non-overlapping ranges of one buffer, at places in a word alike and different,
/// and between two buffers of the uniform arena (one GPU buffer), go through a temporary buffer,
/// each counted once as `CopyWithinBuffer`.
#[test]
fn copies_within_one_buffer_are_exact_and_counted() {
    let mut b = device();
    let buf = buffer(&mut b, 64, BufferUsage::empty(), MapIntent::Rarely);
    let mut model: Vec<u8> = (0..64).map(|i| i * 3 + 1).collect();
    b.write_buffer(&buf, 0, &model, WriteMode::Ordered);
    for (from, to, len) in [(1, 37, 20), (0, 48, 16), (40, 2, 9)] {
        b.copy_buffer(&buf, from as u64, &buf, to as u64, len as u64);
        model.copy_within(from..from + len, to);
    }
    let arena = |b: &mut WebGpu| {
        b.create_buffer(&BufferDesc {
            size: 16,
            usage: BufferUsage::UNIFORM,
            intent: MapIntent::Often,
        })
        .unwrap()
    };
    let (a, c) = (arena(&mut b), arena(&mut b));
    b.write_buffer(&a, 0, &words(7), WriteMode::Ordered);
    b.copy_buffer(&a, 0, &c, 0, 16);
    let reads = [
        read_buffer_back(&mut b, &buf, 64),
        read_buffer_back(&mut b, &c, 16),
    ];
    b.submit();
    let [whole, copied] = reads;
    assert_eq!(finish(&mut b, whole, 64), model);
    assert_eq!(finish(&mut b, copied, 16), words(7));
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert_eq!(
        b.slow_paths().counts[SlowPath::CopyWithinBuffer as usize],
        4
    );
}

/// A scripted scene of four frames, each drawing the triangle four times with a `Discard` write of
/// its vertex buffer between draws: the first frame's three renames make GPU buffers, every later
/// frame's take the storage the frame before gave up, and destroying the buffer destroys the three.
#[test]
fn renamed_buffers_reuse_the_pools_storage() {
    let mut b = device();
    let p = draw::prepare(&mut b, scene::Scene::Triangle, draw::Twist::None).unwrap();
    let t = draw::targets(&mut b, None).unwrap();
    let vertices: Vec<u8> = bytemuck::cast_slice(&scene::TRIANGLE).to_vec();
    let mut seen = Vec::new();
    for _ in 0..4 {
        let before = *b.counters();
        draw::begin(&mut b, &t, true);
        draw::draw(&mut b, &p);
        for _ in 0..3 {
            b.write_buffer(&p.vertices, 0, &vertices, WriteMode::Discard);
            draw::draw(&mut b, &p);
        }
        b.end_pass();
        let rb = draw::read(&mut b, &t).unwrap();
        let fence = b.submit();
        b.wait_fence(&fence);
        b.wait_read(&rb);
        let mut rgba = vec![0; (scene::WIDTH * scene::HEIGHT * 4) as usize];
        b.finish_read(rb, &mut rgba);
        assert!(allowance::within(
            &rgba,
            &reference("triangle.png"),
            "triangle.png"
        ));
        let c = b.counters();
        seen.push((
            c.renames - before.renames,
            c.spares_reused - before.spares_reused,
        ));
    }
    eprintln!("renames and spares reused per frame: {seen:?}");
    assert_eq!(seen, [(3, 0), (3, 3), (3, 3), (3, 3)]);
    b.destroy(Object::Buffer(p.vertices.clone()));
    let fence = b.submit();
    b.wait_fence(&fence);
    b.submit();
    assert_eq!(b.counters().spares_dropped, 3, "{:?}", b.counters());
    assert_eq!(b.status(), DeviceStatus::Ok);
    assert_eq!(b.slow_paths().counts[SlowPath::WriteSplitPass as usize], 0);
}

/// A set of WebGPU's largest size has no spare slot of its own, so queries carried across splits
/// go on in further pages: query 0 runs across three splits; query 1, begun on a further page,
/// passes; query 2, which passed last frame in its own slot, is begun on a further page and draws
/// nothing, so its own slot's old count must not reach the result.
#[test]
fn queries_carry_across_splits_in_a_set_of_the_largest_size() {
    let mut b = device();
    let p = draw::prepare(&mut b, scene::Scene::Triangle, draw::Twist::None).unwrap();
    let t = draw::targets(&mut b, None).unwrap();
    let queries = b
        .create_query_set(QueryKind::OcclusionAny, wgpu::QUERY_SET_MAX_QUERIES)
        .unwrap();
    let results = buffer(&mut b, 24, BufferUsage::empty(), MapIntent::Rarely);
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: Some(&queries),
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &t.color_view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear(scene::CLEAR.map(f32::to_bits)),
        store: StoreOp::Store,
    });
    let vertices: Vec<u8> = bytemuck::cast_slice(&scene::TRIANGLE).to_vec();
    b.begin_pass(&pass);
    b.begin_query(2);
    draw::draw(&mut b, &p);
    b.end_query();
    b.end_pass();
    b.submit();
    b.begin_pass(&pass);
    b.begin_query(0);
    for _ in 0..3 {
        draw::draw(&mut b, &p);
        b.write_buffer(&p.vertices, 0, &vertices, WriteMode::Ordered);
    }
    draw::draw(&mut b, &p);
    b.end_query();
    b.begin_query(1);
    draw::draw(&mut b, &p);
    b.end_query();
    b.begin_query(2);
    b.end_query();
    b.end_pass();
    b.resolve_queries(&queries, 0, 3, &results, 0).unwrap();
    let rb = draw::read(&mut b, &t).unwrap();
    let answers = read_buffer_back(&mut b, &results, 24);
    b.submit();
    let words: Vec<u64> = finish(&mut b, answers, 24)
        .chunks(8)
        .map(|c| u64::from_le_bytes(c.try_into().unwrap()))
        .collect();
    let rgba = finish(&mut b, rb, (scene::WIDTH * scene::HEIGHT * 4) as usize);
    assert_eq!(b.status(), DeviceStatus::Ok);
    eprintln!(
        "query results in a set of {}: {words:?}",
        wgpu::QUERY_SET_MAX_QUERIES
    );
    assert!(words[0] != 0 && words[1] != 0 && words[2] == 0, "{words:?}");
    assert_eq!(b.slow_paths().counts[SlowPath::WriteSplitPass as usize], 3);
    assert_eq!(
        b.slow_paths().counts[SlowPath::QueriesSegmented as usize],
        3
    );
    assert!(
        allowance::within(&rgba, &reference("triangle.png"), "triangle.png"),
        "the picture changed"
    );
}

/// Ordered writes of a vertex buffer the open pass drew with split it while occlusion queries run:
/// each query goes on in the next part and its result adds both parts. Query 0 passes before the
/// split, query 1 only after it, query 2 draws nothing.
#[test]
fn queries_carry_across_pass_splits() {
    let mut b = device();
    let p = draw::prepare(&mut b, scene::Scene::Triangle, draw::Twist::None).unwrap();
    let t = draw::targets(&mut b, None).unwrap();
    let queries = b.create_query_set(QueryKind::OcclusionAny, 3).unwrap();
    let results = buffer(&mut b, 24, BufferUsage::empty(), MapIntent::Rarely);
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: Some(&queries),
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &t.color_view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear(scene::CLEAR.map(f32::to_bits)),
        store: StoreOp::Store,
    });
    let vertices: Vec<u8> = bytemuck::cast_slice(&scene::TRIANGLE).to_vec();
    b.begin_pass(&pass);
    b.begin_query(0);
    draw::draw(&mut b, &p);
    b.write_buffer(&p.vertices, 0, &vertices, WriteMode::Ordered);
    b.end_query();
    b.begin_query(1);
    b.write_buffer(&p.vertices, 0, &vertices, WriteMode::Ordered);
    draw::draw(&mut b, &p);
    b.end_query();
    b.begin_query(2);
    b.write_buffer(&p.vertices, 0, &vertices, WriteMode::Ordered);
    b.end_query();
    b.end_pass();
    b.resolve_queries(&queries, 0, 3, &results, 0).unwrap();
    let rb = draw::read(&mut b, &t).unwrap();
    let answers = read_buffer_back(&mut b, &results, 24);
    b.submit();
    let words: Vec<u64> = finish(&mut b, answers, 24)
        .chunks(8)
        .map(|c| u64::from_le_bytes(c.try_into().unwrap()))
        .collect();
    let rgba = finish(&mut b, rb, (scene::WIDTH * scene::HEIGHT * 4) as usize);
    assert_eq!(b.status(), DeviceStatus::Ok);
    eprintln!("query results: {words:?}");
    assert!(words[0] != 0 && words[1] != 0 && words[2] == 0, "{words:?}");
    assert_eq!(b.slow_paths().counts[SlowPath::WriteSplitPass as usize], 3);
    assert_eq!(
        b.slow_paths().counts[SlowPath::QueriesSegmented as usize],
        3
    );
    assert!(
        allowance::within(&rgba, &reference("triangle.png"), "triangle.png"),
        "the picture changed"
    );
}

/// Ordered writes behind recorded work are staged in one ring, taken from its start again after
/// each submit: two frames of writes, some not in whole words, make one ring, and every write
/// lands in command order; a frame staging more than the ring holds makes one larger ring.
#[test]
fn ordered_writes_are_staged_in_one_ring() {
    let mut b = device();
    let size = 3 << 20;
    let buf = buffer(&mut b, size, BufferUsage::empty(), MapIntent::Rarely);
    let other = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    let mut seen = Vec::new();
    for frame in 0..2u8 {
        for k in 0..4u8 {
            // A copy reading `buf` is recorded first, so each write must be ordered behind it.
            b.copy_buffer(&buf, 0, &other, 0, 16);
            let bytes = vec![frame * 16 + k + 1; 5 + usize::from(k)];
            b.write_buffer(&buf, u64::from(k) * 64 + 1, &bytes, WriteMode::Ordered);
        }
        let rb = read_buffer_back(&mut b, &buf, 256);
        b.submit();
        seen.push(finish(&mut b, rb, 256));
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
    for (frame, got) in seen.iter().enumerate() {
        for k in 0..4usize {
            let want = frame as u8 * 16 + k as u8 + 1;
            let at = k * 64 + 1;
            assert!(
                got[at..at + 5 + k].iter().all(|&v| v == want),
                "frame {frame} write {k}: {:?}",
                &got[at - 1..at + 6 + k]
            );
        }
    }
    assert_eq!(b.counters().staged_writes, 8);
    assert_eq!(b.counters().staging_rings, 1, "{:?}", b.counters());
    // Two megabytes staged in one frame do not fit the first ring.
    b.copy_buffer(&buf, 0, &other, 0, 16);
    let big: Vec<u8> = (0..2u32 << 20).map(|i| (i % 251) as u8).collect();
    b.write_buffer(&buf, 1 << 20, &big, WriteMode::Ordered);
    let rb = b
        .read_back(&ReadSource::Buffer {
            buffer: &buf,
            offset: 1 << 20,
            size: 2 << 20,
        })
        .unwrap();
    b.submit();
    assert!(finish(&mut b, rb, 2 << 20) == big, "the large staged write");
    assert_eq!(b.counters().staging_rings, 2, "{:?}", b.counters());
}

/// The bytes written into buffers and textures are counted, and the frame report names every
/// counter as `name=count`.
#[test]
fn written_bytes_are_counted_and_reported() {
    use wcontainers_gpu::{resource::TextureDesc, resource::TextureDimension};
    const BUFFER_BYTES: usize = 64;
    const TEXTURE_SIDE: u32 = 4;
    let mut b = device();
    let buffer = b
        .create_buffer(&BufferDesc {
            size: BUFFER_BYTES as u64,
            usage: BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    let texture = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: TEXTURE_SIDE,
            height: TEXTURE_SIDE,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    let before = *b.counters();
    b.write_buffer(&buffer, 0, &[1; BUFFER_BYTES], WriteMode::Discard);
    b.write_buffer(&buffer, 0, &[2; BUFFER_BYTES / 2], WriteMode::Ordered);
    let texel = FORMAT_FACTS[Format::Rgba8Unorm as usize].block.2;
    let texels = vec![3; (TEXTURE_SIDE * TEXTURE_SIDE * texel) as usize];
    b.write_texture(
        &TextureRegion {
            texture: &texture,
            mip: 0,
            layer: 0,
            origin: Origin::default(),
            stencil: false,
        },
        Extent {
            width: TEXTURE_SIDE,
            height: TEXTURE_SIDE,
            depth_or_layers: 1,
        },
        &texels,
        TEXTURE_SIDE * texel,
        TEXTURE_SIDE,
        WriteMode::Discard,
    );
    b.submit();
    let after = *b.counters();
    assert_eq!(
        after.buffer_bytes - before.buffer_bytes,
        (BUFFER_BYTES + BUFFER_BYTES / 2) as u64
    );
    assert_eq!(
        after.texture_bytes - before.texture_bytes,
        texels.len() as u64
    );
    let report = b.frame_report();
    assert!(report.starts_with(wcontainers_gpu_webgpu::FRAME_REPORT));
    assert!(report.contains(&format!(" buffer_bytes={}", after.buffer_bytes)));
    assert!(report.contains(&format!(" texture_bytes={}", after.texture_bytes)));
    assert!(report.contains(&format!(" pipelines={}", after.pipelines)));
}

/// Clears of 32-bit float formats to denormals, negative zero and NaN payloads keep every bit
/// (tests/scenes/clears.rs; in Chrome too, through web/check).
#[test]
fn float_clears_keep_their_bits() {
    let mut b = device();
    eprintln!("{}", clears::float_clears_keep_their_bits(&mut b).unwrap());
}

/// Queries carried past a set's spare slots count each stretch.
///
/// A set of eight queries has eight spare slots, then a further page. Query 0 runs across seven
/// splits, then (on a fresh device) nine, and passes only after the last, so its result is the
/// last stretch's alone: seven stretches go on in seven of the eight spare slots, the last read
/// from the seventh place of the spare region; nine fill the eight and go on on the further page.
/// Query 1, begun after, draws the same triangle once, so both read the same count (the interface
/// adds each stretch's result into the query). Query 2 passed last frame in its own slot and draws
/// nothing now: zero, also when begun on the further page. Read back and resolved alike.
#[test]
fn queries_carried_past_the_sets_spare_slots_count_each_stretch() {
    for splits in [7, 9] {
        carried_across(splits);
    }
}

fn carried_across(splits: u32) {
    let mut b = device();
    let p = draw::prepare(&mut b, scene::Scene::Triangle, draw::Twist::None).unwrap();
    let t = draw::targets(&mut b, None).unwrap();
    let queries = b.create_query_set(QueryKind::OcclusionAny, 8).unwrap();
    let results = buffer(&mut b, 24, BufferUsage::empty(), MapIntent::Rarely);
    let scratch = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    let sink = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: Some(&queries),
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &t.color_view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear(scene::CLEAR.map(f32::to_bits)),
        store: StoreOp::Store,
    });
    b.begin_pass(&pass);
    b.begin_query(2);
    draw::draw(&mut b, &p);
    b.end_query();
    b.end_pass();
    b.submit();
    let segmented = b.slow_paths().counts[SlowPath::QueriesSegmented as usize];
    // A copy reading the scratch buffer is recorded first, so each ordered write of it splits.
    b.copy_buffer(&scratch, 0, &sink, 0, 16);
    b.begin_pass(&pass);
    b.begin_query(0);
    for k in 0..splits {
        b.write_buffer(&scratch, 0, &words(k), WriteMode::Ordered);
    }
    draw::draw(&mut b, &p);
    b.end_query();
    b.begin_query(1);
    draw::draw(&mut b, &p);
    b.end_query();
    b.begin_query(2);
    b.end_query();
    b.end_pass();
    b.resolve_queries(&queries, 0, 3, &results, 0).unwrap();
    let read = b.read_queries(&queries, 0, 3).unwrap();
    let answers = read_buffer_back(&mut b, &results, 24);
    b.submit();
    let as_words = |bytes: Vec<u8>| -> Vec<u64> {
        bytes
            .chunks(8)
            .map(|c| u64::from_le_bytes(c.try_into().unwrap()))
            .collect()
    };
    let resolved = as_words(finish(&mut b, answers, 24));
    let read = as_words(finish(&mut b, read, 24));
    assert_eq!(b.status(), DeviceStatus::Ok);
    eprintln!("{splits} splits: query results resolved {resolved:?}, read {read:?}");
    assert_eq!(resolved, read, "{splits} splits");
    assert!(resolved[1] != 0, "{splits} splits: {resolved:?}");
    assert_eq!(resolved, [resolved[1], resolved[1], 0], "{splits} splits");
    assert_eq!(
        b.slow_paths().counts[SlowPath::QueriesSegmented as usize] - segmented,
        u64::from(splits)
    );
}

/// Reads and resolves of results past the set's last query are refused.
///
/// So are ranges whose end passes 2^32; the last result itself is taken.
#[test]
fn query_results_outside_the_set_are_refused() {
    let mut b = device();
    let queries = b.create_query_set(QueryKind::OcclusionAny, 3).unwrap();
    let results = buffer(&mut b, 32, BufferUsage::empty(), MapIntent::Rarely);
    for (first, count) in [(0, 4), (2, 2), (3, 1), (u32::MAX, 2)] {
        assert!(
            b.read_queries(&queries, first, count).is_err(),
            "read {count} from {first}"
        );
        assert!(
            b.resolve_queries(&queries, first, count, &results, 0)
                .is_err(),
            "resolve {count} from {first}"
        );
    }
    assert!(b.read_queries(&queries, 2, 1).is_ok());
    assert!(b.resolve_queries(&queries, 0, 3, &results, 8).is_ok());
    b.submit();
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Texture bytes add up over one, two and three writes of either kind.
///
/// Bytes written into textures add up over one, two and three writes, from the caller's bytes and
/// from bytes another party holds alike.
#[test]
fn texture_bytes_add_up_over_each_write() {
    use wcontainers_gpu::{resource::TextureDesc, resource::TextureDimension};
    let mut b = device();
    let texture = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: 4,
            height: 4,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    let region = TextureRegion {
        texture: &texture,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    };
    // Write `k` takes `k` rows of 16 bytes.
    let extent = |k: u32| Extent {
        width: 4,
        height: k,
        depth_or_layers: 1,
    };
    let before = b.counters().texture_bytes;
    for k in 1..=3u32 {
        b.write_texture(
            &region,
            extent(k),
            &vec![k as u8; 16 * k as usize],
            16,
            k,
            WriteMode::Ordered,
        );
        assert_eq!(
            b.counters().texture_bytes - before,
            u64::from(16 * k * (k + 1) / 2),
            "after write {k}"
        );
    }
    let before = b.counters().texture_bytes;
    for k in 1..=3u32 {
        let mut held = vec![k as u8; 16 * k as usize];
        let mut memory_writer = MemoryWriter::new();
        let guest =
            ExclusiveSlice::new(held.as_mut_slice(), Ghost::assume_new(), &mut memory_writer);
        b.write_texture_from(
            &region,
            extent(k),
            HeldBytes {
                bytes: &guest,
                memory_writer: &mut memory_writer,
            },
            16,
            k,
            WriteMode::Ordered,
        );
        assert_eq!(
            b.counters().texture_bytes - before,
            u64::from(16 * k * (k + 1) / 2),
            "after held write {k}"
        );
    }
    b.submit();
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Each part-word write ahead of recorded work is staged once, and lands.
///
/// Writes not in whole words, ahead of any recorded work, each stage once: one, two and three of
/// them count one, two and three, and each lands.
#[test]
fn writes_not_in_whole_words_are_each_staged_once() {
    let mut b = device();
    let buf = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    let before = b.counters().staged_writes;
    let mut want = [0u8; 16];
    for k in 1..=3u8 {
        let at = u64::from(k) * 4 + 1;
        b.write_buffer(&buf, at, &[k; 2], WriteMode::Ordered);
        want[at as usize..at as usize + 2].copy_from_slice(&[k; 2]);
        assert_eq!(
            b.counters().staged_writes - before,
            u64::from(k),
            "after write {k}"
        );
    }
    let rb = read_buffer_back(&mut b, &buf, 16);
    b.submit();
    assert_eq!(finish(&mut b, rb, 16), want);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// The frames presented are reported at the first, second, fourth and eighth, each report naming how many there were.
#[test]
fn frames_are_reported_at_each_power_of_two() {
    let mut b = device();
    let reported: Vec<_> = (0..9)
        .filter_map(|_| b.count_frame())
        .map(|line| line.split(' ').take(2).collect::<Vec<_>>().join(" "))
        .collect();
    let want = [1, 2, 4, 8].map(|n| format!("{}{n}", crate::FRAME_REPORT));
    assert_eq!(reported, want);
}

/// The frame report names each slow path taken with its count, and no path not taken.
#[test]
fn the_frame_report_names_the_slow_paths_taken() {
    let mut b = device();
    let p = draw::prepare(&mut b, scene::Scene::Triangle, draw::Twist::None).unwrap();
    let t = draw::targets(&mut b, None).unwrap();
    let vertices: Vec<u8> = bytemuck::cast_slice(&scene::TRIANGLE).to_vec();
    draw::begin(&mut b, &t, true);
    for _ in 0..2 {
        draw::draw(&mut b, &p);
        b.write_buffer(&p.vertices, 0, &vertices, WriteMode::Ordered);
    }
    b.end_pass();
    b.submit();
    let report = b.frame_report();
    assert_eq!(b.slow_paths().counts[SlowPath::WriteSplitPass as usize], 2);
    assert!(report.contains(" WriteSplitPass=2"), "{report}");
    b.slow.counts[SlowPath::RowsRepacked as usize] = 1;
    let report = b.frame_report();
    assert!(report.contains(" RowsRepacked=1"), "{report}");
    assert_eq!(
        b.slow_paths().counts[SlowPath::PatternClearCopied as usize],
        0
    );
    assert!(!report.contains("PatternClearCopied"), "{report}");
}
