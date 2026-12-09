//! A software memory management unit: an address space with a row per core, and logical cores whose copies hit without a lock.
#![no_std]
// VERUS: plain builds erase the code only proofs read, so imports and arguments used by proofs alone are allowed to look unused.
#![allow(unused_imports, unused_variables)]
// VERUS: in plain builds verus! writes some shorthand field patterns out in full, so plain builds allow the long form.
#![allow(non_shorthand_field_patterns)]

extern crate alloc;
extern crate std;

pub mod counted;
pub mod entries;
pub mod machine;
pub mod memory;
pub mod numbers;
pub mod order;
pub mod shared;
pub mod slots;
pub mod table;
pub mod view;
pub mod window;
