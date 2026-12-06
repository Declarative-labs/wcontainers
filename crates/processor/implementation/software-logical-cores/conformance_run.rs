//! Runs the owner's processor suite, and two checks of lending, on the software processor (scaffolding, not verified).
use std::sync::Barrier;
use std::sync::atomic::{AtomicU8, Ordering};
use std::thread;

use wcontainers_address_space::AddressSpace;
use wcontainers_address_space_software_memory_management_unit::machine::SoftwareAddressSpace;
use wcontainers_address_space_software_memory_management_unit::shared::SPACE_LENGTH;
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
use wcontainers_capability_table::CapabilityTable;
use wcontainers_logical_core::LogicalCore;
use wcontainers_processor::Processor;
use wcontainers_processor_software_logical_cores::{NotHeld, SoftwareProcessor};
use wcontainers_volatile_bytes::{SharedVolatileBytes, VolatileBytes, VolatileBytesMut};

const MEMORY_SIZE: usize = 0x1000;

static MEMORY: [AtomicU8; MEMORY_SIZE] = [const { AtomicU8::new(0) }; MEMORY_SIZE];

/// A view of a range of one static array of atomic bytes.
#[derive(Clone, Copy)]
struct StaticBytes {
    start: usize,
    length: usize,
}

impl VolatileBytes for StaticBytes {
    fn len(&self) -> u64 {
        self.length as u64
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> Option<[u8; LENGTH]> {
        let offset = usize::try_from(offset).ok()?;
        if offset.checked_add(LENGTH)? > self.length {
            return None;
        }
        Some(std::array::from_fn(|index| {
            MEMORY[self.start + offset + index].load(Ordering::SeqCst)
        }))
    }
}

impl VolatileBytesMut for StaticBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) -> bool {
        let Ok(offset) = usize::try_from(offset) else {
            return false;
        };
        if offset
            .checked_add(LENGTH)
            .is_none_or(|end| end > self.length)
        {
            return false;
        }
        for (index, byte) in bytes.into_iter().enumerate() {
            MEMORY[self.start + offset + index].store(byte, Ordering::SeqCst);
        }
        true
    }

    fn copy_from(
        &mut self,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    ) -> usize {
        let mut count = 0;
        while count < length {
            match source.read_array_at::<1>(source_offset + count as u64) {
                Some(byte) if self.write_array_at(offset + count as u64, byte) => count += 1,
                _ => break,
            }
        }
        count
    }
}

impl SharedVolatileBytes for StaticBytes {
    fn narrow(&mut self, offset: u64, length: u64) -> Self {
        StaticBytes {
            start: self.start + offset as usize,
            length: length as usize,
        }
    }
}

fn processor() -> SoftwareProcessor<StaticBytes> {
    let Ok(table) = SoftwareMemoryCapabilityTable::<StaticBytes>::new() else {
        panic!("no table")
    };
    SoftwareProcessor::new(&table).0
}

wcontainers_processor_conformance::tests!(processor());

#[test]
fn a_second_work_on_a_lent_core_is_refused() {
    let processor = processor();
    let inner = processor.run_on_core(1, |outer| {
        let again = processor.run_on_core(1, |_| ());
        let other = processor.run_on_core(2, |core| core.core_index());
        (
            outer.core_index(),
            matches!(again, Err(NotHeld::Busy)),
            other.ok(),
        )
    });
    let Ok((outer, refused, other)) = inner else {
        panic!("core 1 was not lent")
    };
    println!(
        "nested: outer core {outer}, second work on core 1 refused: {refused}, core 2 lent at once with number {other:?}"
    );
    assert!(outer == 1 && refused && other == Some(2));
    assert!(processor.run_on_core(1, |core| core.core_index()).ok() == Some(1));
}

#[test]
fn two_threads_never_hold_one_core() {
    let processor = processor();
    let mut both_held = 0;
    let mut refused = 0;
    for _ in 0..1000 {
        let barrier = Barrier::new(2);
        let results: Vec<_> = thread::scope(|scope| {
            let runs: Vec<_> = (0..2)
                .map(|_| {
                    scope.spawn(|| {
                        barrier.wait();
                        processor.run_on_core(0, |core| {
                            thread::yield_now();
                            core.core_index()
                        })
                    })
                })
                .collect();
            runs.into_iter().map(|run| run.join().unwrap()).collect()
        });
        let held = results.iter().filter(|result| result.is_ok()).count();
        refused += results
            .iter()
            .filter(|result| matches!(result, Err(NotHeld::Busy)))
            .count();
        if held == 2 {
            both_held += 1;
        }
        assert!(
            results
                .iter()
                .all(|result| matches!(result, Ok(0) | Err(NotHeld::Busy)))
        );
    }
    println!(
        "1000 rounds of two threads asking for core 0 at once: {refused} refused as busy, {both_held} rounds where both ran one after the other"
    );
}

#[test]
fn a_later_work_finds_what_an_earlier_one_joined_on_the_core() {
    let Ok(mut table) = SoftwareMemoryCapabilityTable::<StaticBytes>::new() else {
        panic!("no table")
    };
    let (processor, mut numbers) = SoftwareProcessor::new(&table);
    let Some(mut space) = SoftwareAddressSpace::new_on(&mut numbers, SPACE_LENGTH) else {
        panic!("the machine numbers no address space")
    };
    assert!(table.create(SPACE_LENGTH, space.make_capability()).is_ok());
    let joined = processor.run_on_core(1, |core| {
        core.set_memory_capabilities(&table, &mut [&mut space])
    });
    assert!(joined.is_ok_and(|missing| missing.is_empty()));
    let later = processor.run_on_core(1, |core| core.set_memory_capabilities(&table, &mut []));
    assert!(
        later.is_ok_and(|missing| missing.is_empty()),
        "the core forgot the address space it joined"
    );
}
