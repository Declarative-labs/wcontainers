//! The volatile bytes suite on the bytes of a host memory, across the boundary between two of its pages.
#![cfg(target_os = "linux")]

use std::os::fd::AsFd;

use rustix::fs::{MemfdFlags, SealFlags};
use wcontainers_wasmtime::Wasmtime;
use wcontainers_wasmtime_direct::{DirectBytes, DirectWasmtime};

/// Bytes of a new host memory of two pages over a sealed memory file: the second half of the first page and the
/// first half of the second.
fn bytes() -> DirectBytes {
    let page = rustix::param::page_size();
    let file = rustix::fs::memfd_create(
        "volatile bytes",
        MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING,
    )
    .expect("a memory file");
    rustix::fs::ftruncate(&file, 2 * page as u64).expect("the file's length");
    rustix::fs::fcntl_add_seals(&file, SealFlags::SHRINK).expect("the file's seal");
    let wasmtime = DirectWasmtime::default();
    let memory = wasmtime
        .new_host_memory(file.as_fd(), 2 * page, page)
        .expect("a host memory");
    let half = page as u64 / 2;
    wasmtime
        .host_memory_bytes(&memory, half..3 * half)
        .expect("offsets inside the memory")
}

wcontainers_volatile_bytes_conformance::tests!(bytes());
