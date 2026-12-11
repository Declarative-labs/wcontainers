//! The memory each logical core allocates from on the host: blocks of atomic bytes, none handed out twice.
//!
//! A view holds its own allocation's bytes alone, so a call that breaks a required bound stops at that allocation's end.

// VERUS: no code outside the interface files can prove that a read byte was held or make an allocation log, so this crate is
// plain Rust that Verus takes on trust through the traits it implements; it holds nothing else.
#![no_std]

extern crate alloc;

use alloc::boxed::Box;
use alloc::vec::Vec;
#[cfg(not(loom))]
use core::sync::atomic::{AtomicU8, Ordering};
// Loom's thread-order models (threads.rs) run this same code on Loom's atomics.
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
mod counts;
#[cfg(all(test, not(loom)))]
mod wrapping;

/// How many cores Kani's harness of one large count asks memories for, so that a cap on the count past its every-count harness
/// is found too; proptest draws the counts above it.
///
/// The largest step that finishes in ten minutes on the rented machine: 512 took 420 seconds, 2048 ran past 1200 (measured).
#[cfg(any(kani, test))]
const MANY_CORES: u64 = 512;

/// A range of the bytes of one allocation that a core's memory made.
///
/// `allocation` is all that allocation's bytes: their start and count are its identity at run time, unique among allocations.
#[derive(Clone, Copy)]
pub struct StaticBytes {
    allocation: &'static [AtomicU8],
    start: usize,
    length: usize,
}

impl StaticBytes {
    /// Returns the bytes from `offset` for `length` bytes, stopping the program when they pass the end of these bytes.
    ///
    /// Indexing the allocation's own bytes also stops one past its end.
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

    /// Tells whether the other bytes are of the same allocation: the same first byte and the same length.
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

    /// Does nothing: the write log is ghost, so there is nothing to append at run time.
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
        // Only a rest of the same allocation right after these bytes is taken back; their lengths then sum to at most its own.
        assert!(
            self.same_allocation(&rest) && rest.start == self.start + self.length,
            "the rest lies right after these bytes in the same allocation"
        );
        self.length += rest.length;
    }
}

/// The memory one logical core allocates from: the blocks it took fresh, and how much of the last one it handed out.
///
/// The allocation log is ghost, so at run time it keeps nothing more.
pub struct StaticCoreMemory {
    chunks: Vec<&'static [AtomicU8]>,
    next: usize,
}

impl StaticCoreMemory {
    /// Makes a memory for each of `cores` cores, each holding no block yet.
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
    /// Returns a view of all of a new allocation of `length` bytes, or none, taking nothing, when no new block can hold them.
    ///
    /// The bytes come from the last block when they fit there, else from a new one.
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

    /// Does nothing: an ended allocation's bytes are never handed out again, so ending one changes nothing at run time.
    fn end(
        &mut self,
        _bytes: StaticBytes,
        _allocation: Tracked<FracGhost<MemoryAllocationIdentifier>>,
    ) {
    }
}
