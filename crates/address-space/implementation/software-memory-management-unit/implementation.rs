//! A software memory management unit: an address space with a row per core, and logical cores whose copies hit without a lock.
#![no_std]
// VERUS: plain builds erase the code only proofs read, so imports, variables and fields used by proofs alone are allowed to look unused.
#![allow(unused_imports, unused_variables, dead_code)]

extern crate alloc;
extern crate std;

pub mod entries;
pub mod execution;
pub mod machine;
pub mod numbers;
pub mod scenario;
pub mod shared;
pub mod table;
pub mod window;
