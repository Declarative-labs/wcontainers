//! The memory each logical core allocates from on the host: blocks of atomic bytes it takes for itself, never handing a byte out
//! twice. Its bytes and its memories have private fields, so no code outside this crate can make bytes, and a core's memory is the
//! only holder of its blocks.
//!
//! Each view holds the bytes of its own allocation and no others, so plain code that breaks a bound an interface requires stops at
//! the end of its allocation and never reaches another allocation, in the same block or in any other.
// VERUS: no code outside the interface files can prove that a read byte was held or make an allocation log, so this crate is
// plain Rust that Verus takes on trust through the traits it implements; it holds nothing else.
#![no_std]

extern crate alloc;

use alloc::boxed::Box;
use alloc::vec::Vec;
#[cfg(not(loom))]
use core::sync::atomic::{AtomicU8, Ordering};
// The thread-order models (threads.rs) run the same code on Loom's atomics, which try every order of two threads' loads and stores.
#[cfg(loom)]
use loom::sync::atomic::{AtomicU8, Ordering};
use vstd::prelude::{Ghost, Tracked};
use vstd::resource::frac::FracGhost;
use wcontainers_volatile_bytes::memory_allocation::MemoryAllocationIdentifier;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};
use wcontainers_volatile_bytes_counted::{BareBytes, HostCoreMemory};

#[cfg(kani)]
mod proofs;
#[cfg(all(test, loom))]
mod threads;
#[cfg(test)]
extern crate std;
#[cfg(all(test, not(loom)))]
mod wrapping;

/// A range of the bytes of one allocation that a core's memory made.
///
/// `allocation` is all the bytes of that allocation and nothing more: where they start and how many there are is the allocation's
/// identity at run time, the same for every view of it and different for every other allocation that holds a byte.
#[derive(Clone, Copy)]
pub struct StaticBytes {
    allocation: &'static [AtomicU8],
    start: usize,
    length: usize,
}

impl StaticBytes {
    /// Returns the bytes from `offset` for `length` bytes; a range past the end of these bytes stops the program, and indexing the
    /// allocation's own bytes stops one past its end.
    fn range(&self, offset: u64, length: usize) -> &'static [AtomicU8] {
        let start = usize::try_from(offset)
            .ok()
            .filter(|start| {
                start
                    .checked_add(length)
                    .is_some_and(|end| end <= self.length)
            })
            .expect("the bytes lie inside the view");
        &self.allocation[self.start + start..self.start + start + length]
    }

    /// Returns these bytes from `offset` for `length` bytes, which the range check keeps inside these.
    fn within(&self, offset: u64, length: usize) -> StaticBytes {
        self.range(offset, length);
        StaticBytes {
            allocation: self.allocation,
            start: self.start + offset as usize,
            length,
        }
    }

    /// Whether the other bytes are of the same allocation: the same first byte and the same length.
    fn same_allocation(&self, other: &StaticBytes) -> bool {
        self.allocation.as_ptr() == other.allocation.as_ptr()
            && self.allocation.len() == other.allocation.len()
    }
}

impl VolatileBytes for StaticBytes {
    fn len(&self) -> u64 {
        self.length as u64
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> [u8; LENGTH] {
        let range = self.range(offset, LENGTH);
        core::array::from_fn(|index| range[index].load(Ordering::SeqCst))
    }
}

impl VolatileBytesMut for StaticBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) {
        for (byte, written) in self.range(offset, LENGTH).iter().zip(bytes) {
            byte.store(written, Ordering::SeqCst);
        }
    }

    fn copy_from(&mut self, offset: u64, source: &Self, source_offset: u64, length: usize) {
        let (into, from) = (
            self.range(offset, length),
            source.range(source_offset, length),
        );
        let pairs = into.iter().zip(from);
        let store = |(byte, copied): (&AtomicU8, &AtomicU8)| {
            byte.store(copied.load(Ordering::SeqCst), Ordering::SeqCst)
        };
        // Two views of one allocation may overlap: a copy toward the end goes from the last byte, so each source byte is read
        // before the copy writes over it.
        if into.as_ptr() <= from.as_ptr() {
            pairs.for_each(store);
        } else {
            pairs.rev().for_each(store);
        }
    }
}

impl BareBytes for StaticBytes {
    type CoreMemory = StaticCoreMemory;

    fn slice_bare(&self, offset: u64, length: u64) -> Self {
        let length = usize::try_from(length).expect("the length lies inside the view");
        self.within(offset, length)
    }

    /// The write log is ghost, so there is nothing to append at run time.
    fn append_write_log(&mut self, _other: Self) {}

    fn split_off_bare(&mut self, offset: u64) -> Self {
        let kept = usize::try_from(offset).expect("the offset lies inside the view");
        // The front's range check stops an offset past these bytes' end, so the rest's length cannot wrap.
        let front = self.within(u64::MIN, kept);
        let rest = StaticBytes {
            allocation: self.allocation,
            start: self.start + kept,
            length: self.length - kept,
        };
        *self = front;
        rest
    }

    fn unsplit_bare(&mut self, rest: Self) {
        // The rest is taken back only when it is of the same allocation and starts right after these bytes, or the program stops
        // here. Both lie inside that allocation, so their lengths add up to no more than its own.
        assert!(
            self.same_allocation(&rest) && rest.start == self.start + self.length,
            "the rest lies right after these bytes in the same allocation"
        );
        self.length += rest.length;
    }
}

/// The memory one logical core allocates from: the blocks it took, each taken fresh, and how much of the last one it has handed
/// out. The allocation log is ghost, so at run time it keeps nothing more.
pub struct StaticCoreMemory {
    chunks: Vec<&'static [AtomicU8]>,
    next: usize,
}

impl StaticCoreMemory {
    /// A memory for each of `cores` cores, each holding no block yet.
    pub fn for_cores(cores: u64) -> Vec<StaticCoreMemory> {
        (u64::MIN..cores)
            .map(|_| StaticCoreMemory {
                chunks: Vec::new(),
                next: 0,
            })
            .collect()
    }
}

impl HostCoreMemory<StaticBytes> for StaticCoreMemory {
    /// Returns a view of all of a new allocation of `length` bytes, from the last block when they fit in it, else from a new one;
    /// none, with nothing taken, when the host cannot give a new block that large.
    fn make(
        &mut self,
        length: u64,
        _allocation: Ghost<FracGhost<MemoryAllocationIdentifier>>,
    ) -> Option<StaticBytes> {
        let length = usize::try_from(length).ok()?;
        let room = self
            .chunks
            .last()
            .map_or(0, |chunk| chunk.len() - self.next);
        if room < length {
            // A new block at least as large as everything taken so far, so that a long run takes few blocks.
            let taken: usize = self.chunks.iter().map(|chunk| chunk.len()).sum();
            let size = length.max(taken);
            let mut block = Vec::new();
            block.try_reserve_exact(size).ok()?;
            block.resize_with(size, || AtomicU8::new(0));
            self.chunks.push(Box::leak(block.into_boxed_slice()));
            self.next = 0;
        }
        // Before the first block, the only allocation that fits is one of no bytes, which takes them from no block.
        let block = self.chunks.last().copied().unwrap_or_default();
        let allocation = &block[self.next..self.next + length];
        self.next += length;
        Some(StaticBytes {
            allocation,
            start: 0,
            length,
        })
    }

    /// The bytes of an ended allocation are never handed out again, so ending one changes nothing at run time.
    fn end(
        &mut self,
        _bytes: StaticBytes,
        _allocation: Tracked<FracGhost<MemoryAllocationIdentifier>>,
    ) {
    }
}
