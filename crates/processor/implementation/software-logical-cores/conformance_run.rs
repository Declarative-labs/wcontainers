//! Runs the processor suite on software processors of one and of many cores, and checks how this one lends its cores.
use std::sync::Barrier;
use std::sync::atomic::Ordering;
use std::thread;

use wcontainers_address_space::AddressSpace;
use wcontainers_address_space_software_memory_management_unit::counted::Counted;
use wcontainers_address_space_software_memory_management_unit::machine::SoftwareAddressSpace;
use wcontainers_address_space_software_memory_management_unit::platform::{
    StaticBytes, StaticMemoryOfMachine,
};
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
use wcontainers_capability_table::CapabilityTable;
use wcontainers_logical_core::LogicalCore;
use wcontainers_machine::Machine;
use wcontainers_processor::Processor;
use wcontainers_processor_software_logical_cores::{NotHeld, SoftwareMachine, SoftwareProcessor};

/// The views the tests' machines make.
type View = Counted<StaticBytes>;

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

/// Makes a machine of `cores` cores over fresh platform memory: its memory and its processor.
fn machine_of(cores: u64) -> (StaticMemoryOfMachine, SoftwareProcessor<View>) {
    let (memory, registry) = StaticMemoryOfMachine::over_static_memory(cores);
    let Ok(table) = SoftwareMemoryCapabilityTable::<View>::new(&memory) else {
        panic!("no table")
    };
    let processor = SoftwareProcessor::new(registry, &kinds_of(cores), &table);
    (memory, processor)
}

/// Makes the processor of a machine of `cores` cores.
fn processor(cores: u64) -> SoftwareProcessor<View> {
    machine_of(cores).1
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
            let Ok((lent, lent_kind, input)) =
                processor.run_on_core(number, number, |core, input| {
                    (core.core_index(), core.kind(), input)
                })
            else {
                panic!("the work could not be run on core {number}");
            };
            assert_eq!((lent, lent_kind, input), (number, kind, number));
        }
        for unlisted in [cores, u64::MAX] {
            assert!(matches!(
                processor.lend_core(unlisted, unlisted, |core, _| core.core_index()),
                Err((NotHeld::NoSuchCore, returned)) if returned == unlisted
            ));
        }
    }
}

#[test]
fn a_second_work_on_a_lent_core_is_refused() {
    let processor = processor(MANY_CORES);
    for (held, other) in [(MANY_CORES - 1, u64::MIN), (u64::MIN + 1, MANY_CORES - 1)] {
        let inner = processor.run_on_core(held, (), |outer, ()| {
            let again = processor.run_on_core(held, other, |_, input| input);
            let other_core = processor.run_on_core(other, (), |core, ()| core.core_index());
            (
                outer.core_index(),
                matches!(again, Err((NotHeld::Busy, returned)) if returned == other),
                other_core.ok(),
            )
        });
        let Ok((outer, refused, other_core)) = inner else {
            panic!("core {held} was not lent")
        };
        assert!(outer == held && refused && other_core == Some(other));
        assert!(
            processor
                .run_on_core(held, (), |core, ()| core.core_index())
                .ok()
                == Some(held)
        );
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
                        processor.run_on_core(number, (), |core, ()| {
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
            .filter(|result| matches!(result, Err((NotHeld::Busy, ()))))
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
                    || matches!(result, Err((NotHeld::Busy, ()))))
        );
    }
    println!("rounds of two threads asking for one core at once: {refused} refused as busy");
}

#[test]
fn a_later_work_finds_what_an_earlier_one_joined_on_the_core() {
    let (memory, processor) = machine_of(MANY_CORES);
    let Ok(mut table) = SoftwareMemoryCapabilityTable::<View>::new(&memory) else {
        panic!("no table")
    };
    let Some(mut space) = SoftwareAddressSpace::new_of_length(&memory, SPACE_LENGTH) else {
        panic!("the machine numbers no address space")
    };
    assert!(
        table
            .create(SPACE_LENGTH, space.as_capability().clone())
            .is_ok()
    );
    for number in [u64::MIN + 1, MANY_CORES - 1] {
        let joined = processor.run_on_core(number, &mut space, |core, space| {
            core.set_memory_capabilities(&table, &mut [space])
        });
        assert!(joined.is_ok_and(|missing| missing.is_empty()));
        let later = processor.run_on_core(number, (), |core, ()| {
            core.set_memory_capabilities(&table, &mut [])
        });
        assert!(
            later.is_ok_and(|missing| missing.is_empty()),
            "core {number} forgot the address space it joined"
        );
    }
    let never = processor.run_on_core(u64::MIN, (), |core, ()| {
        core.set_memory_capabilities(&table, &mut [])
    });
    assert!(
        never.is_ok_and(|missing| missing == vec![SPACE_LENGTH]),
        "core 0 has the address space another core joined"
    );
}

#[test]
fn a_machine_lends_its_processor_and_its_memory_of_one_machine() {
    for cores in [1, MANY_CORES] {
        let (memory, registry) = StaticMemoryOfMachine::over_static_memory(cores);
        let Some(machine) = SoftwareMachine::new(memory, registry, &kinds_of(cores)) else {
            panic!("the machine could not be made");
        };
        let Ok(listed) = machine.processor().list_cores() else {
            panic!("the cores could not be listed");
        };
        assert_eq!(
            listed,
            (u64::MIN..cores).zip(kinds_of(cores)).collect::<Vec<_>>()
        );
        let Ok(space) = SoftwareAddressSpace::<View>::new(machine.memory()) else {
            panic!("an address space could not be made from the machine's memory");
        };
        let Ok(mut table) = SoftwareMemoryCapabilityTable::<View>::new(machine.memory()) else {
            panic!("no table")
        };
        assert!(
            table
                .create(u64::MIN, space.as_capability().clone())
                .is_ok()
        );
        let Ok(missing) = machine.processor().run_on_core(cores - 1, (), |core, ()| {
            core.set_memory_capabilities(&table, &mut [])
        }) else {
            panic!("the work could not be run on the last core");
        };
        assert_eq!(missing, vec![u64::MIN]);
    }
}
