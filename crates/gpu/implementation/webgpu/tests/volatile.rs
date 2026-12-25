//! What writing from and reading into bytes another party holds costs, against copying them out first
//! (the interface's defaults): run with `--ignored --nocapture`; it prints nanoseconds per MiB.
#![cfg(not(target_arch = "wasm32"))]

use std::time::Instant;
use vstd::prelude::Ghost;
use wcontainers_gpu::{HeldBytes, HeldBytesMut};
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;
use wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice;

use wcontainers_gpu::{
    Gpu, StandaloneGpu,
    error::{DeviceStatus, LossReason},
    format::Format,
    resource::{
        BufferDesc, BufferUsage, Extent, MapIntent, Origin, ReadSource, TextureDesc,
        TextureDimension, TextureRegion, TextureUsage, WriteMode,
    },
};
use wcontainers_gpu_webgpu::{WebGpu, WebGpuConfig};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

/// Bytes of one write or read back.
const PART: usize = 4 << 20;
/// Writes or read backs timed for each route.
const ROUNDS: usize = 64;
/// Bytes in a MiB.
const MIB: f64 = (1u64 << 20) as f64;

fn device() -> WebGpu {
    <WebGpu as StandaloneGpu>::new(WebGpuConfig {
        backends: wgpu::Backends::PRIMARY,
        lavapipe: true,
        software: false,
        required: wgpu::Features::empty(),
        without: wgpu::Features::empty(),
    })
    .expect("a WebGPU adapter")
}

/// A 4 by 4 texture of `Rgba8Unorm` the tests write and read back.
fn small_texture(b: &mut WebGpu) -> <WebGpu as Gpu>::Texture {
    b.create_texture(&TextureDesc {
        dimension: TextureDimension::D2,
        format: Format::Rgba8Unorm,
        width: SIDE,
        height: SIDE,
        depth_or_layers: 1,
        mip_levels: 1,
        samples: 1,
        usage: TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
        cube: false,
        reinterpret: false,
    })
    .expect("create_texture")
}

/// The side of [`small_texture`].
const SIDE: u32 = 4;

/// The whole of level 0 and layer 0.
fn whole(texture: &<WebGpu as Gpu>::Texture) -> TextureRegion<'_, WebGpu> {
    TextureRegion {
        texture,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    }
}

/// All of [`small_texture`].
const ALL: Extent = Extent {
    width: SIDE,
    height: SIDE,
    depth_or_layers: 1,
};

/// Reads the whole of `t` back, tightly packed.
fn texels(b: &mut WebGpu, t: &<WebGpu as Gpu>::Texture) -> Vec<u8> {
    let rb = b
        .read_back(&ReadSource::Texture {
            region: whole(t),
            extent: ALL,
        })
        .expect("read_back");
    b.submit();
    b.wait_read(&rb);
    let mut out = vec![0; (SIDE * SIDE * 4) as usize];
    b.finish_read(rb, &mut out);
    out
}

fn per_mib(start: Instant) -> f64 {
    start.elapsed().as_nanos() as f64 / ((PART * ROUNDS) as f64 / MIB)
}

#[test]
#[ignore = "a measurement: run with --ignored --nocapture"]
fn guest_bytes_copied_once_cost_less_than_copied_out_first() {
    let mut b = device();
    let dst = b
        .create_buffer(&BufferDesc {
            size: PART as u64,
            usage: BufferUsage::COPY_DST | BufferUsage::COPY_SRC,
            intent: MapIntent::Rarely,
        })
        .expect("create_buffer");
    let mut held: Vec<u8> = (0..PART).map(|i| i as u8).collect();
    let mut memory_writer = MemoryWriter::new();
    let mut guest =
        ExclusiveSlice::new(held.as_mut_slice(), Ghost::assume_new(), &mut memory_writer);
    // Warm both routes up once.
    b.write_buffer_from(
        &dst,
        0,
        HeldBytes {
            bytes: &guest,
            memory_writer: &mut memory_writer,
        },
        WriteMode::Ordered,
    );
    let fence = b.submit();
    b.wait_fence(&fence);

    let start = Instant::now();
    for _ in 0..ROUNDS {
        let mut copy = vec![0; PART];
        guest.read(&mut memory_writer, &mut copy);
        b.write_buffer(&dst, 0, &copy, WriteMode::Ordered);
        let fence = b.submit();
        b.wait_fence(&fence);
    }
    let copied_out = per_mib(start);
    let start = Instant::now();
    for _ in 0..ROUNDS {
        b.write_buffer_from(
            &dst,
            0,
            HeldBytes {
                bytes: &guest,
                memory_writer: &mut memory_writer,
            },
            WriteMode::Ordered,
        );
        let fence = b.submit();
        b.wait_fence(&fence);
    }
    let once = per_mib(start);
    println!(
        "write: copied out first {copied_out:.0} ns/MiB, copied once {once:.0} ns/MiB, saved {:.0} ns/MiB",
        copied_out - once
    );

    let read_back = |b: &mut WebGpu| {
        let rb = b
            .read_back(&ReadSource::Buffer {
                buffer: &dst,
                offset: 0,
                size: PART as u64,
            })
            .expect("read_back");
        b.submit();
        b.wait_read(&rb);
        rb
    };
    let mut copy_time = 0u128;
    for _ in 0..ROUNDS {
        let rb = read_back(&mut b);
        let start = Instant::now();
        let mut copy = vec![0; PART];
        b.finish_read(rb, &mut copy);
        guest.write(&mut memory_writer, &copy);
        copy_time += start.elapsed().as_nanos();
    }
    let mut once_time = 0u128;
    for _ in 0..ROUNDS {
        let rb = read_back(&mut b);
        let start = Instant::now();
        b.finish_read_into(
            rb,
            HeldBytesMut {
                bytes: &mut guest,
                memory_writer: &mut memory_writer,
            },
        );
        once_time += start.elapsed().as_nanos();
    }
    let mibs = (PART * ROUNDS) as f64 / MIB;
    let (copied_out, once) = (copy_time as f64 / mibs, once_time as f64 / mibs);
    println!(
        "finish read: copied out first {copied_out:.0} ns/MiB, copied once {once:.0} ns/MiB, saved {:.0} ns/MiB",
        copied_out - once
    );
    assert_eq!(
        held[PART - 1],
        (PART - 1) as u8,
        "the bytes read back are the ones written"
    );
}

/// A read back finished into bytes shorter than it fills them from its start and drops the rest, as
/// this back end's `finish_read` does into the caller's own bytes: rows of 16 bytes into 8, 16 and
/// 20 bytes, so a row is cut inside, a row starts at the end, and rows start past it.
#[test]
fn a_read_back_finished_into_shorter_bytes_fills_them_and_drops_the_rest() {
    let mut b = device();
    let t = small_texture(&mut b);
    let data: Vec<u8> = (1..=(SIDE * SIDE * 4) as u8).collect();
    b.write_texture(&whole(&t), ALL, &data, SIDE * 4, SIDE, WriteMode::Ordered);
    for length in [8, 16, 20] {
        let rb = b
            .read_back(&ReadSource::Texture {
                region: whole(&t),
                extent: ALL,
            })
            .expect("read_back");
        b.submit();
        b.wait_read(&rb);
        let mut held = vec![0xee; length];
        let mut memory_writer = MemoryWriter::new();
        b.finish_read_into(
            rb,
            HeldBytesMut {
                bytes: &mut ExclusiveSlice::new(
                    held.as_mut_slice(),
                    Ghost::assume_new(),
                    &mut memory_writer,
                ),
                memory_writer: &mut memory_writer,
            },
        );
        assert_eq!(held, data[..length], "into {length} bytes");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A texture written from bytes another party holds takes rows `row_pitch` apart from them; bytes
/// one short of the last row's end are refused as WebGPU refuses them (the device is lost), and
/// none past their end is read. Rows of 16 bytes 20 apart need 3 times 20 and 16 bytes.
#[test]
fn a_texture_write_from_held_bytes_short_of_its_rows_is_refused() {
    const PITCH: u32 = 20;
    let span = (PITCH * (SIDE - 1) + SIDE * 4) as usize;
    let mut whole_bytes: Vec<u8> = (0..span).map(|i| (i * 7 + 3) as u8).collect();
    let mut b = device();
    let t = small_texture(&mut b);
    let mut memory_writer = MemoryWriter::new();
    b.write_texture_from(
        &whole(&t),
        ALL,
        HeldBytes {
            bytes: &ExclusiveSlice::new(
                whole_bytes.as_mut_slice(),
                Ghost::assume_new(),
                &mut memory_writer,
            ),
            memory_writer: &mut memory_writer,
        },
        PITCH,
        SIDE,
        WriteMode::Ordered,
    );
    let expected: Vec<u8> = (0..SIDE as usize)
        .flat_map(|r| whole_bytes[r * PITCH as usize..][..(SIDE * 4) as usize].to_vec())
        .collect();
    assert_eq!(
        texels(&mut b, &t),
        expected,
        "rows taken {PITCH} bytes apart"
    );
    assert_eq!(b.status(), DeviceStatus::Ok);

    let mut short = whole_bytes[..span - 1].to_vec();
    let mut b = device();
    let t = small_texture(&mut b);
    let mut memory_writer = MemoryWriter::new();
    b.write_texture_from(
        &whole(&t),
        ALL,
        HeldBytes {
            bytes: &ExclusiveSlice::new(
                short.as_mut_slice(),
                Ghost::assume_new(),
                &mut memory_writer,
            ),
            memory_writer: &mut memory_writer,
        },
        PITCH,
        SIDE,
        WriteMode::Ordered,
    );
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
}
