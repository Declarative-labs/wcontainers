//! Evidence only, plain builds only: the memory below the allocator on the host the tests run on, and the one public way to make a
//! counting allocator over it. Its bytes and its memory have private fields, so no code outside this crate can make either, and an
//! allocator over it is the only holder of its memory: each allocator takes fresh memory of its own and never hands any out twice.
// VERUS: no code outside the interface file can prove that a read byte was held, so the platform's bytes cannot be verified; they are
// left out of Verus builds, as the tests' bytes were, and a verified kernel is handed an allocator and never makes one.
use crate::counted::Counted;
use crate::memory::SoftwareMemory;
use crate::numbers::Registry;
use alloc::boxed::Box;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU8, Ordering};
use vstd::prelude::Ghost;
use vstd::prelude::Tracked;
use vstd::resource::Loc;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};
use wcontainers_volatile_bytes_counted::{BareBytes, BareMemory};

/// A range of one block of atomic bytes that an allocator's memory took for itself.
#[derive(Clone, Copy)]
pub struct StaticBytes {
    memory: &'static [AtomicU8],
    start: usize,
    length: usize,
}

impl VolatileBytes for StaticBytes {
    fn len(&self) -> u64 {
        self.length as u64
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> [u8; LENGTH] {
        let offset = usize::try_from(offset).expect("the offset lies inside the bytes");
        core::array::from_fn(|index| {
            self.memory[self.start + offset + index].load(Ordering::SeqCst)
        })
    }
}

impl VolatileBytesMut for StaticBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) {
        let offset = usize::try_from(offset).expect("the offset lies inside the bytes");
        for (index, byte) in bytes.into_iter().enumerate() {
            self.memory[self.start + offset + index].store(byte, Ordering::SeqCst);
        }
    }

    fn copy_from(&mut self, offset: u64, source: &Self, source_offset: u64, length: usize) {
        for count in 0..length as u64 {
            let byte = source.read_array_at::<1>(source_offset + count);
            self.write_array_at(offset + count, byte);
        }
    }
}

impl BareBytes for StaticBytes {
    type Memory = StaticMemory;

    fn narrow_bare(&self, offset: u64, length: u64) -> Self {
        StaticBytes {
            memory: self.memory,
            start: self.start + offset as usize,
            length: length as usize,
        }
    }

    /// The write log is ghost, so there is nothing to append at run time.
    fn append_write_log(&mut self, _other: Self) {}
}

/// The memory below one allocator: the blocks it took, each taken fresh, and how much of the last one it has handed out.
pub struct StaticMemory {
    chunks: Vec<&'static [AtomicU8]>,
    next: usize,
}

impl BareMemory<StaticBytes> for StaticMemory {
    fn make(
        &mut self,
        length: u64,
        _allocation: Ghost<
            vstd::resource::frac::FracGhost<
                wcontainers_volatile_bytes::memory_allocation::MemoryAllocationIdentifier,
            >,
        >,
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
            let block: Box<[AtomicU8]> = (0..size).map(|_| AtomicU8::new(0)).collect();
            self.chunks.push(Box::leak(block));
            self.next = 0;
        }
        let memory = *self.chunks.last()?;
        let start = self.next;
        self.next += length;
        Some(StaticBytes {
            memory,
            start,
            length,
        })
    }
}

/// A machine's memory over the platform memory.
pub type StaticMemoryOfMachine = SoftwareMemory<Counted<StaticBytes>>;

impl SoftwareMemory<Counted<StaticBytes>> {
    /// A machine's memory over fresh platform memory that only it holds, with the registry of its `cores` core numbers.
    pub fn over_static_memory(cores: u64) -> (Self, Tracked<Registry>) {
        SoftwareMemory::new(
            StaticMemory {
                chunks: Vec::new(),
                next: 0,
            },
            cores,
        )
    }

    /// Reads back the byte at the position in all the memory this machine's allocator has made, in the order it made it; none
    /// past its end. Scaffolding for the tests: it reads and never writes.
    pub fn read_made_byte(&self, position: usize) -> Option<u8> {
        self.allocator().with_memory(|memory: &StaticMemory| {
            let mut position = position;
            for chunk in &memory.chunks {
                if position < chunk.len() {
                    return Some(chunk[position].load(Ordering::SeqCst));
                }
                position -= chunk.len();
            }
            None
        })
    }
}
