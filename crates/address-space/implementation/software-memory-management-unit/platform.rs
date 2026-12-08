//! Plain builds only: the memory each logical core allocates from on the host the tests run on, and the one public way to make a
//! machine's memory and its cores' memories over it. Its bytes and its memories have private fields, so no code outside this crate
//! can make either, and each core's memory is the only holder of its blocks: it takes fresh blocks of its own and never hands a byte
//! out twice.
// VERUS: no code outside the interface files can prove that a read byte was held or make an allocation log, so the platform's bytes
// and memories cannot be verified; they are left out of Verus builds, and a verified kernel is handed its cores and never makes one.
use crate::counted::Counted;
use crate::machine::SoftwareLogicalCore;
use crate::memory::SoftwareMemory;
use crate::numbers::Registry;
use alloc::boxed::Box;
use alloc::vec::Vec;
use core::sync::atomic::{AtomicU8, Ordering};
use vstd::prelude::{Ghost, Tracked};
use vstd::resource::frac::FracGhost;
use wcontainers_volatile_bytes::memory_allocation::MemoryAllocationIdentifier;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};
use wcontainers_volatile_bytes_counted::{BareBytes, HostCoreMemory};

/// A range of one block of atomic bytes that a core's memory took for itself.
#[derive(Clone, Copy)]
pub struct StaticBytes {
    memory: &'static [AtomicU8],
    start: usize,
    length: usize,
}

impl StaticBytes {
    /// Returns the bytes from `offset` for `length` bytes; a range past the end of these bytes stops the program, so plain code
    /// that breaks the bounds an interface requires never reaches the bytes of another allocation in the same block.
    fn range(&self, offset: u64, length: usize) -> &'static [AtomicU8] {
        let start = usize::try_from(offset)
            .ok()
            .filter(|start| {
                start
                    .checked_add(length)
                    .is_some_and(|end| end <= self.length)
            })
            .expect("the bytes lie inside the view");
        &self.memory[self.start + start..self.start + start + length]
    }

    /// Returns these bytes from `offset` for `length` bytes, which the range check keeps inside these.
    fn within(&self, offset: u64, length: usize) -> StaticBytes {
        self.range(offset, length);
        StaticBytes {
            memory: self.memory,
            start: self.start + offset as usize,
            length,
        }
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
        for (byte, copied) in into.iter().zip(from) {
            byte.store(copied.load(Ordering::SeqCst), Ordering::SeqCst);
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
            memory: self.memory,
            start: self.start + kept,
            length: self.length - kept,
        };
        *self = front;
        rest
    }

    fn unsplit_bare(&mut self, rest: Self) {
        // The rest is taken back only when it is these bytes' own neighbour in the same block, or the program stops here.
        assert!(
            core::ptr::eq(self.memory, rest.memory) && rest.start == self.start + self.length,
            "the rest lies right after these bytes"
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
    /// Reads back the byte at the position in all the memory this core has made, in the order it made it; none past its end.
    /// Scaffolding for the tests: it reads and never writes.
    pub fn read_made_byte(&self, position: usize) -> Option<u8> {
        let mut position = position;
        for chunk in &self.chunks {
            if position < chunk.len() {
                return Some(chunk[position].load(Ordering::SeqCst));
            }
            position -= chunk.len();
        }
        None
    }
}

impl HostCoreMemory<StaticBytes> for StaticCoreMemory {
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

    /// The bytes of an ended allocation are never handed out again, so ending one changes nothing at run time.
    fn end(
        &mut self,
        _bytes: StaticBytes,
        _allocation: Tracked<FracGhost<MemoryAllocationIdentifier>>,
    ) {
    }
}

/// A machine's memory over the platform memory.
pub type StaticMemoryOfMachine = SoftwareMemory<Counted<StaticBytes>>;

impl SoftwareMemory<Counted<StaticBytes>> {
    /// A machine's memory, the registry of its `cores` core numbers and a fresh memory for each of its cores that only that core
    /// holds.
    pub fn over_static_memory(cores: u64) -> (Self, Tracked<Registry>, Vec<StaticCoreMemory>) {
        let (memory, registry) = SoftwareMemory::new(cores);
        let hosts = (u64::MIN..cores)
            .map(|_| StaticCoreMemory {
                chunks: Vec::new(),
                next: 0,
            })
            .collect();
        (memory, registry, hosts)
    }
}

impl SoftwareLogicalCore<Counted<StaticBytes>> {
    /// Reads back the byte at the position in all the memory this core has made, in the order it made it; none past its end.
    /// Scaffolding for the tests: it reads and never writes.
    pub fn read_made_byte(&self, position: usize) -> Option<u8> {
        self.host().read_made_byte(position)
    }
}
