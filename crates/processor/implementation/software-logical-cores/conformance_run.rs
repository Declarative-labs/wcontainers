//! Runs the processor suite on software processors of one and of many cores, and checks how this one hands out its cores.
use wcontainers_address_space::AddressSpace;
use wcontainers_address_space_software_memory_management_unit::counted::Counted;
use wcontainers_address_space_software_memory_management_unit::machine::{
    SoftwareAddressSpace, SoftwareLogicalCore,
};
use wcontainers_address_space_software_memory_management_unit::platform::{
    StaticBytes, StaticMemoryOfMachine,
};
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
use wcontainers_capability_table::CapabilityTable;
use wcontainers_logical_core::LogicalCore;
use wcontainers_machine::Machine;
use wcontainers_processor::Processor;
use wcontainers_processor_software_logical_cores::{SoftwareMachine, SoftwareProcessor};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

/// The views the tests' machines make.
type View = Counted<StaticBytes>;

/// How many cores the larger test machine has.
const MANY_CORES: u64 = u8::BITS as u64;

/// The index of the second core, the first past core 0.
const SECOND_CORE: u64 = 1;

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
    let (memory, registry, hosts) = StaticMemoryOfMachine::over_static_memory(cores);
    let Ok(table) = SoftwareMemoryCapabilityTable::<View>::new(&memory) else {
        panic!("no table")
    };
    let processor = SoftwareProcessor::new(registry, &kinds_of(cores), hosts, &table);
    (memory, processor)
}

/// Makes the processor of a machine of `cores` cores.
fn processor(cores: u64) -> SoftwareProcessor<View> {
    machine_of(cores).1
}

/// Hands out the cores of the processor.
fn cores_of(processor: SoftwareProcessor<View>) -> Vec<SoftwareLogicalCore<View>> {
    let Ok(cores) = processor.into_cores() else {
        panic!("the cores could not be handed out");
    };
    cores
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
fn hands_out_each_core_once_under_its_number_with_the_kind_it_was_made_with() {
    for cores in [1, MANY_CORES] {
        let handed: Vec<(u64, u64)> = cores_of(processor(cores))
            .iter()
            .map(|core| (core.core_index(), core.kind()))
            .collect();
        assert_eq!(
            handed,
            (u64::MIN..cores).zip(kinds_of(cores)).collect::<Vec<_>>()
        );
    }
}

#[test]
fn runs_the_work_on_the_core_it_is_called_on_and_returns_its_output() {
    for mut core in cores_of(processor(MANY_CORES)) {
        let number = core.core_index();
        let Ok((ran_on, input)) = core.run(number, |core, input| (core.core_index(), input)) else {
            panic!("a software core refused a run");
        };
        assert_eq!((ran_on, input), (number, number));
    }
}

#[test]
fn a_later_run_finds_what_an_earlier_one_joined_on_the_core() {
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
    let mut cores = cores_of(processor);
    for number in [SECOND_CORE, MANY_CORES - 1] {
        let core = &mut cores[number as usize];
        let joined = core.run(&mut space, |core, space| {
            core.set_memory_capabilities(&table, &mut [space])
        });
        assert!(joined.is_ok_and(|missing| missing.is_empty()));
        let later = core.run((), |core, ()| core.set_memory_capabilities(&table, &mut []));
        assert!(
            later.is_ok_and(|missing| missing.is_empty()),
            "core {number} forgot the address space it joined"
        );
    }
    let never = cores[u64::MIN as usize].set_memory_capabilities(&table, &mut []);
    assert_eq!(
        never,
        vec![SPACE_LENGTH],
        "core 0 has the address space another core joined"
    );
}

#[test]
fn each_core_allocates_zeroed_bytes_of_its_own_and_takes_them_back_whole() {
    const LENGTH: u64 = u8::BITS as u64;
    let mut cores = cores_of(processor(MANY_CORES));
    let mut views = Vec::new();
    for (written, core) in cores.iter_mut().enumerate() {
        let Ok(mut view) = core.allocate(LENGTH) else {
            panic!("core {} made no allocation", core.core_index());
        };
        assert_eq!(view.len(), LENGTH);
        assert_eq!(view.read_array_at::<{ u8::BITS as usize }>(0), [0; 8]);
        view.write_array_at(0, [written as u8 + 1; 8]);
        views.push(view);
    }
    // Each allocation still holds what was written to it alone: no two cores' allocations share a byte.
    for (written, view) in views.iter().enumerate() {
        assert_eq!(
            view.read_array_at::<{ u8::BITS as usize }>(0),
            [written as u8 + 1; 8]
        );
    }
    for (core, view) in cores.iter_mut().zip(views) {
        core.deallocate(view);
    }
}

#[test]
fn a_machine_gives_its_processor_and_its_memory_of_one_machine() {
    for cores in [1, MANY_CORES] {
        let (memory, registry, hosts) = StaticMemoryOfMachine::over_static_memory(cores);
        let Some(machine) = SoftwareMachine::new(memory, registry, &kinds_of(cores), hosts) else {
            panic!("the machine could not be made");
        };
        let (memory, processor) = machine.into_parts();
        let mut cores_handed = cores_of(processor);
        assert_eq!(
            cores_handed
                .iter()
                .map(|core| (core.core_index(), core.kind()))
                .collect::<Vec<_>>(),
            (u64::MIN..cores).zip(kinds_of(cores)).collect::<Vec<_>>()
        );
        let Ok(space) = SoftwareAddressSpace::<View>::new(&memory) else {
            panic!("an address space could not be made from the machine's memory");
        };
        let Ok(mut table) = SoftwareMemoryCapabilityTable::<View>::new(&memory) else {
            panic!("no table")
        };
        assert!(
            table
                .create(u64::MIN, space.as_capability().clone())
                .is_ok()
        );
        let Some(last) = cores_handed.last_mut() else {
            panic!("the machine has no core");
        };
        assert_eq!(
            last.set_memory_capabilities(&table, &mut []),
            vec![u64::MIN]
        );
    }
}
