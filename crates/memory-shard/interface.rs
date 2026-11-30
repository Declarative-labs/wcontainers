#![no_std]

mod foreign_implementation {
    #[path = "capability_config/implementation.rs"]
    mod capability_config;
}

use vstd::prelude::*;

verus! {

pub struct MemoryShard<MemoryView> {
    /// The bytes a shard points to.
    pub backing: MemoryView,
    pub permissions: MemoryPermissions,
}

/// What the instructions of a task may do with the bytes of a shard.
// VERUS: no type made by the `bitflags` macro in a clause or in verified code, so each permission is a boolean.
#[derive(Clone, Copy)]
pub struct MemoryPermissions {
    pub read: bool,
    pub write: bool,
    pub execute: bool,
}

pub enum Access {
    Read,
    Write,
    Execute,
}

} // verus!
