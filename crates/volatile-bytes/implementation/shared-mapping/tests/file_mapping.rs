//! The suite again, on a mapping of a sealed memory file, which conformance_run.rs does not map.
#![cfg(all(target_os = "linux", not(miri)))]

use std::os::fd::AsFd;

use rustix::fs::{MemfdFlags, SealFlags, fcntl_add_seals, ftruncate, memfd_create};
use wcontainers_volatile_bytes_shared_mapping::{Mapped, SharedMapping};

fn mapped() -> SharedMapping {
    let file = memfd_create("conformance", MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING).expect("a file");
    ftruncate(&file, u16::MAX as u64).expect("the file grows");
    fcntl_add_seals(&file, SealFlags::SHRINK).expect("the file takes the seal");
    SharedMapping::new(Mapped::file(file.as_fd(), 8, u16::MAX as usize - 9).expect("the host maps the file"))
}

wcontainers_volatile_bytes_conformance::tests!(crate::mapped(); VolatileBytesMut: yes; SharedVolatileBytesMut: yes);
