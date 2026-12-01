//! What the translator and the kernel must agree on.
//!
//! Two sides meet here. The **CPU side** runs the guest's instructions (the translator's output, or a
//! stand-in emulator in tests). The **kernel** answers the guest's system calls. Neither depends on the
//! other; both depend on this crate.

#![no_std]

mod exit;
mod host;
mod machine;
mod memory;
mod registers;

pub use exit::{Access, Exit, SYSTEM_CALL_ARGUMENT_COUNT, SystemCallNumber, SystemCallRequest};
pub use host::{CounterReading, HostError, NANOSECONDS_PER_SECOND, Warning};
pub use machine::{HWCAP, HWCAP2, hwcap};
pub use memory::{KIB, PAGE_MASK, PAGE_SHIFT, PAGE_SIZE, Permissions, WORD};
pub use registers::{RegisterBlock, STACK_ALIGNMENT, STOP_FLAG_OFFSET, THREAD_BLOCK_SIZE, pstate};
