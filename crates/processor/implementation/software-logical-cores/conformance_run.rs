//! Runs the processor suite on software processors of one and of many cores, and checks how this one lends its cores.
use std::sync::Barrier;
use std::sync::atomic::{AtomicU8, Ordering};
use std::thread;

use wcontainers_address_space::AddressSpace;
use wcontainers_address_space_software_memory_management_unit::machine::SoftwareAddressSpace;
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

/// How many cores the larger test machine has.
const MANY_CORES: u64 = u8::BITS as u64;

/// How many addresses the tests' address spaces cover.
const SPACE_LENGTH: u64 = u16::MAX as u64 + 1;

/// Returns a kind for each of `cores` cores, each its own: the core's number past the largest a byte holds.
fn kinds_of(cores: u64) -> Vec<u64> {
    (u64::MIN..cores)
        .map(|number| number + u64::from(u8::MAX))
        .collect()
}

/// Makes the processor of a machine of `cores` cores.
fn processor(cores: u64) -> SoftwareProcessor<StaticBytes> {
    let Ok(table) = SoftwareMemoryCapabilityTable::<StaticBytes>::new() else {
        panic!("no table")
    };
    SoftwareProcessor::new(&kinds_of(cores), &table).0
}

mod one_core {
    use super::*;

    wcontainers_processor_conformance::tests!(processor(1));
}

mod many_cores {
    use super::*;

    wcontainers_processor_conformance::tests!(processor(MANY_CORES));
}

#[test]
fn lists_each_core_once_under_its_number_with_the_kind_it_was_made_with() {
    for cores in [1, MANY_CORES] {
        let processor = processor(cores);
        let Ok(listed) = processor.list_cores() else {
            panic!("the cores could not be listed");
        };
        assert_eq!(
            listed,
            (u64::MIN..cores).zip(kinds_of(cores)).collect::<Vec<_>>()
        );
        for (number, kind) in listed {
            let Ok((lent, lent_kind)) =
                processor.run_on_core(number, |core| (core.core_index(), core.kind()))
            else {
                panic!("the work could not be run on core {number}");
            };
            assert_eq!((lent, lent_kind), (number, kind));
        }
        assert!(matches!(
            processor.run_on_core(cores, |core| core.core_index()),
            Err(NotHeld::NoSuchCore)
        ));
        assert!(matches!(
            processor.run_on_core(u64::MAX, |core| core.core_index()),
            Err(NotHeld::NoSuchCore)
        ));
    }
}

#[test]
fn a_second_work_on_a_lent_core_is_refused() {
    let processor = processor(MANY_CORES);
    for (held, other) in [(MANY_CORES - 1, u64::MIN), (u64::MIN + 1, MANY_CORES - 1)] {
        let inner = processor.run_on_core(held, |outer| {
            let again = processor.run_on_core(held, |_| ());
            let other_core = processor.run_on_core(other, |core| core.core_index());
            (
                outer.core_index(),
                matches!(again, Err(NotHeld::Busy)),
                other_core.ok(),
            )
        });
        let Ok((outer, refused, other_core)) = inner else {
            panic!("core {held} was not lent")
        };
        assert!(outer == held && refused && other_core == Some(other));
        assert!(processor.run_on_core(held, |core| core.core_index()).ok() == Some(held));
    }
}

#[test]
fn two_threads_never_hold_one_core() {
    let processor = processor(MANY_CORES);
    let mut refused = usize::MIN;
    for round in u64::MIN..u64::from(u16::MAX >> u8::BITS) {
        let number = round % MANY_CORES;
        let barrier = Barrier::new(2);
        let holding = std::sync::atomic::AtomicU8::new(u8::MIN);
        let results: Vec<_> = thread::scope(|scope| {
            let runs: Vec<_> = (0..2)
                .map(|_| {
                    scope.spawn(|| {
                        barrier.wait();
                        processor.run_on_core(number, |core| {
                            assert_eq!(
                                holding.fetch_add(1, Ordering::SeqCst),
                                u8::MIN,
                                "two works hold core {number}"
                            );
                            thread::yield_now();
                            holding.fetch_sub(1, Ordering::SeqCst);
                            core.core_index()
                        })
                    })
                })
                .collect();
            runs.into_iter().map(|run| run.join().unwrap()).collect()
        });
        refused += results
            .iter()
            .filter(|result| matches!(result, Err(NotHeld::Busy)))
            .count();
        assert!(
            results
                .iter()
                .any(|result| matches!(result, Ok(lent) if *lent == number))
        );
        assert!(
            results
                .iter()
                .all(|result| matches!(result, Ok(lent) if *lent == number)
                    || matches!(result, Err(NotHeld::Busy)))
        );
    }
    println!("rounds of two threads asking for one core at once: {refused} refused as busy");
}

#[test]
fn a_later_work_finds_what_an_earlier_one_joined_on_the_core() {
    let Ok(mut table) = SoftwareMemoryCapabilityTable::<StaticBytes>::new() else {
        panic!("no table")
    };
    let (processor, mut numbers) = SoftwareProcessor::new(&kinds_of(MANY_CORES), &table);
    let Some(mut space) = SoftwareAddressSpace::new_on(&mut numbers, SPACE_LENGTH) else {
        panic!("the machine numbers no address space")
    };
    assert!(table.create(SPACE_LENGTH, space.make_capability()).is_ok());
    for number in [u64::MIN + 1, MANY_CORES - 1] {
        let joined = processor.run_on_core(number, |core| {
            core.set_memory_capabilities(&table, &mut [&mut space])
        });
        assert!(joined.is_ok_and(|missing| missing.is_empty()));
        let later =
            processor.run_on_core(number, |core| core.set_memory_capabilities(&table, &mut []));
        assert!(
            later.is_ok_and(|missing| missing.is_empty()),
            "core {number} forgot the address space it joined"
        );
    }
    let never = processor.run_on_core(u64::MIN, |core| {
        core.set_memory_capabilities(&table, &mut [])
    });
    assert!(
        never.is_ok_and(|missing| missing == vec![SPACE_LENGTH]),
        "core 0 has the address space another core joined"
    );
}
