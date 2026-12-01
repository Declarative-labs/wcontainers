//! Bytes another party holds go between it and the device's staging memory with no copy of the whole
//! made on the host first, as the interface's `write_buffer_from` and `finish_read_into` let a back end
//! do: the peak of resident memory during such a call rises no more than during `write_buffer` or
//! `finish_read` of bytes the caller owns. Linux reports that peak (`VmHWM`) and lets a process reset it.
#![cfg(target_os = "linux")]

use std::cell::RefCell;

use wcontainers_gpu::{
    Gpu, StandaloneGpu,
    resource::{BufferDesc, BufferUsage, MapIntent, ReadSource, WriteMode},
};
use wcontainers_gpu_webgpu::{WebGpu, WebGpuConfig};

/// Bytes of each write and read back: above glibc's largest threshold for mapping an allocation of
/// its own (32 MiB), so every host copy of the whole is fresh memory and shows in the peak.
const SIZE: usize = 64 << 20;
/// What a route may rise above its reference by: far under one copy of [`SIZE`] bytes.
const SLACK: u64 = (SIZE / 4) as u64;
/// Writing this to `/proc/self/clear_refs` sets the process's peak resident memory to its current.
const RESET_PEAK: &str = "5";
/// Bytes in the kibibytes `/proc/self/status` counts in.
const KIB: u64 = 1024;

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

/// A field of `/proc/self/status`, in bytes.
fn status_bytes(field: &str) -> u64 {
    let status = std::fs::read_to_string("/proc/self/status").expect("/proc/self/status");
    let line = status
        .lines()
        .find_map(|l| l.strip_prefix(field)?.strip_prefix(':'))
        .unwrap_or_else(|| panic!("no {field} in /proc/self/status"));
    let kib: u64 = line
        .trim()
        .trim_end_matches("kB")
        .trim()
        .parse()
        .expect("a count of kB");
    kib * KIB
}

/// How far resident memory peaked above where it stood when `call` started.
fn peak_rise(call: impl FnOnce()) -> u64 {
    std::fs::write("/proc/self/clear_refs", RESET_PEAK).expect("reset the resident peak");
    let before = status_bytes("VmRSS");
    call();
    status_bytes("VmHWM").saturating_sub(before)
}

fn pattern() -> Vec<u8> {
    (0..SIZE).map(|i| (i % 251) as u8).collect()
}

#[test]
fn guest_bytes_reach_staging_memory_with_no_host_copy_of_the_whole() {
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
    let mut guest = RefCell::new(held.as_mut_slice());
    let settle = |b: &mut WebGpu| {
        let fence = b.submit();
        b.wait_fence(&fence);
    };
    // Each route once first, so what it keeps from call to call is not counted.
    b.write_buffer(&target, 0, &owned, WriteMode::Ordered);
    settle(&mut b);
    b.write_buffer_from(&target, 0, &guest, WriteMode::Ordered);
    settle(&mut b);
    let reference = peak_rise(|| b.write_buffer(&target, 0, &owned, WriteMode::Ordered));
    settle(&mut b);
    let from = peak_rise(|| b.write_buffer_from(&target, 0, &guest, WriteMode::Ordered));
    settle(&mut b);
    assert!(
        from <= reference + SLACK,
        "write_buffer_from raised the peak by {from} bytes, write_buffer by {reference}"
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
    b.finish_read_into(rb, &mut guest);
    let rb = read_back(&mut b);
    let reference = peak_rise(|| b.finish_read(rb, &mut plain));
    let rb = read_back(&mut b);
    let into = peak_rise(|| b.finish_read_into(rb, &mut guest));
    assert!(
        into <= reference + SLACK,
        "finish_read_into raised the peak by {into} bytes, finish_read by {reference}"
    );
    assert_eq!(plain, owned, "finish_read gives back what was written");
    assert_eq!(
        &**guest.get_mut(),
        owned.as_slice(),
        "finish_read_into gives back what was written"
    );
}
