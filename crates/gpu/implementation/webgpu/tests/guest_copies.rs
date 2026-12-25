//! Guest bytes reach staging memory with no host copy of the whole.
//!
//! The interface's `write_buffer_from`, `write_texture_from` and `finish_read_into` let a back end
//! move bytes another party holds once: the peak of resident memory during such a call rises no
//! more than during `write_buffer`, `write_texture` or `finish_read` of bytes the caller owns. Linux reports that peak (`VmHWM`) and
//! lets a process reset it.
#![cfg(target_os = "linux")]

use vstd::prelude::Ghost;
use wcontainers_gpu::{HeldBytes, HeldBytesMut};
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;
use wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice;

use wcontainers_gpu::{
    Gpu, StandaloneGpu,
    format::Format,
    resource::{
        BufferDesc, BufferUsage, Extent, MapIntent, Origin, ReadSource, TextureDesc,
        TextureDimension, TextureRegion, TextureUsage, WriteMode,
    },
};
use wcontainers_gpu_webgpu::{WebGpu, WebGpuConfig};

/// Bytes of each write and read back: above glibc's largest threshold for mapping an allocation of
/// its own (32 MiB), so every host copy of the whole is fresh memory and shows in the peak.
const SIZE: usize = 64 << 20;
/// What a route may rise above its reference by, far under one copy.
///
/// A quarter of [`SIZE`] in the kibibytes `/proc/self/status` counts in: a kibibyte is 2^10 bytes,
/// so a quarter of SIZE is SIZE >> 12 of them.
const SLACK_KIB: u64 = (SIZE >> 12) as u64;
/// Writing this to `/proc/self/clear_refs` sets the process's peak resident memory to its current.
const RESET_PEAK: &str = "5";

/// The peak is the process's: the tests take turns, so one's copies never show in another's peak.
static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());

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

/// A field of `/proc/self/status`, in the kibibytes it counts in.
fn status_kib(field: &str) -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").expect("/proc/self/status");
    let line = status
        .lines()
        .find_map(|l| l.strip_prefix(field)?.strip_prefix(':'))
        .unwrap_or_else(|| panic!("no {field} in /proc/self/status"));
    line.trim()
        .trim_end_matches("kB")
        .trim()
        .parse()
        .expect("a count of kB")
}

/// How far resident memory peaked above where it stood when `call` started, in kibibytes.
fn peak_rise(call: impl FnOnce()) -> u64 {
    std::fs::write("/proc/self/clear_refs", RESET_PEAK).expect("reset the resident peak");
    let before = status_kib("VmRSS");
    call();
    status_kib("VmHWM").saturating_sub(before)
}

fn pattern() -> Vec<u8> {
    (0..SIZE).map(|i| (i % 251) as u8).collect()
}

#[test]
fn guest_bytes_reach_staging_memory_with_no_host_copy_of_the_whole() {
    let _alone = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let mut b = device();
    let target = b
        .create_buffer(&BufferDesc {
            size: SIZE as u64,
            usage: BufferUsage::COPY_DST | BufferUsage::COPY_SRC,
            intent: MapIntent::Rarely,
        })
        .expect("create_buffer");
    let owned = pattern();
    let mut held = pattern();
    let mut memory_writer = MemoryWriter::new();
    let mut guest =
        ExclusiveSlice::new(held.as_mut_slice(), Ghost::assume_new(), &mut memory_writer);
    let settle = |b: &mut WebGpu| {
        let fence = b.submit();
        b.wait_fence(&fence);
    };
    // Each route once first, so what it keeps from call to call is not counted.
    b.write_buffer(&target, 0, &owned, WriteMode::Ordered);
    settle(&mut b);
    b.write_buffer_from(
        &target,
        0,
        HeldBytes {
            bytes: &guest,
            memory_writer: &mut memory_writer,
        },
        WriteMode::Ordered,
    );
    settle(&mut b);
    let reference = peak_rise(|| b.write_buffer(&target, 0, &owned, WriteMode::Ordered));
    settle(&mut b);
    let from = peak_rise(|| {
        b.write_buffer_from(
            &target,
            0,
            HeldBytes {
                bytes: &guest,
                memory_writer: &mut memory_writer,
            },
            WriteMode::Ordered,
        )
    });
    settle(&mut b);
    assert!(
        from <= reference + SLACK_KIB,
        "write_buffer_from raised the peak by {from} KiB, write_buffer by {reference}"
    );

    let read_back = |b: &mut WebGpu| {
        let rb = b
            .read_back(&ReadSource::Buffer {
                buffer: &target,
                offset: 0,
                size: SIZE as u64,
            })
            .expect("read_back");
        b.submit();
        b.wait_read(&rb);
        rb
    };
    let mut plain = vec![0; SIZE];
    let rb = read_back(&mut b);
    b.finish_read(rb, &mut plain);
    let rb = read_back(&mut b);
    b.finish_read_into(
        rb,
        HeldBytesMut {
            bytes: &mut guest,
            memory_writer: &mut memory_writer,
        },
    );
    let rb = read_back(&mut b);
    let reference = peak_rise(|| b.finish_read(rb, &mut plain));
    let rb = read_back(&mut b);
    let into = peak_rise(|| {
        b.finish_read_into(
            rb,
            HeldBytesMut {
                bytes: &mut guest,
                memory_writer: &mut memory_writer,
            },
        )
    });
    assert!(
        into <= reference + SLACK_KIB,
        "finish_read_into raised the peak by {into} KiB, finish_read by {reference}"
    );
    assert_eq!(plain, owned, "finish_read gives back what was written");
    assert_eq!(
        held.as_slice(),
        owned.as_slice(),
        "finish_read_into gives back what was written"
    );
}

/// Texels of four bytes in a square of [`SIZE`] bytes.
const SIDE: u32 = 4096;

#[test]
fn guest_texels_reach_staging_memory_with_no_host_copy_of_the_whole() {
    let _alone = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    assert_eq!((SIDE * SIDE * 4) as usize, SIZE);
    let mut b = device();
    let texture = b
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: SIDE,
            height: SIDE,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::COPY_DST | TextureUsage::COPY_SRC,
            cube: false,
            reinterpret: false,
        })
        .expect("create_texture");
    let region = TextureRegion {
        texture: &texture,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    };
    let extent = Extent {
        width: SIDE,
        height: SIDE,
        depth_or_layers: 1,
    };
    let owned = pattern();
    let mut held: Vec<u8> = pattern().into_iter().map(|v| v ^ 0xff).collect();
    let mut memory_writer = MemoryWriter::new();
    let guest = ExclusiveSlice::new(held.as_mut_slice(), Ghost::assume_new(), &mut memory_writer);
    let settle = |b: &mut WebGpu| {
        let fence = b.submit();
        b.wait_fence(&fence);
    };
    let read = |b: &mut WebGpu| {
        let rb = b
            .read_back(&ReadSource::Texture {
                region: TextureRegion { ..region },
                extent,
            })
            .expect("read_back");
        b.submit();
        b.wait_read(&rb);
        let mut got = vec![0; SIZE];
        b.finish_read(rb, &mut got);
        got
    };
    let (pitch, rows) = (SIDE * 4, SIDE);
    // Each route once first, so what it keeps from call to call is not counted.
    b.write_texture(&region, extent, &owned, pitch, rows, WriteMode::Ordered);
    settle(&mut b);
    b.write_texture_from(
        &region,
        extent,
        HeldBytes {
            bytes: &guest,
            memory_writer: &mut memory_writer,
        },
        pitch,
        rows,
        WriteMode::Ordered,
    );
    settle(&mut b);
    let reference =
        peak_rise(|| b.write_texture(&region, extent, &owned, pitch, rows, WriteMode::Ordered));
    settle(&mut b);
    assert!(
        read(&mut b) == owned,
        "write_texture lands what it was given"
    );
    let from = peak_rise(|| {
        b.write_texture_from(
            &region,
            extent,
            HeldBytes {
                bytes: &guest,
                memory_writer: &mut memory_writer,
            },
            pitch,
            rows,
            WriteMode::Ordered,
        )
    });
    settle(&mut b);
    assert!(
        from <= reference + SLACK_KIB,
        "write_texture_from raised the peak by {from} KiB, write_texture by {reference}"
    );
    assert!(
        read(&mut b) == held,
        "write_texture_from lands what the guest held"
    );
}
