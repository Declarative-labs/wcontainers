//! What the tests of the software memory management unit share: machines over the platform's memory, and makers.
#![allow(
    dead_code,
    unused_imports,
    reason = "each test target uses some of these"
)]

pub use wcontainers_address_space::{AddressSpace, AddressSpaceCapability};
pub use wcontainers_address_space_software_memory_management_unit::counted::Counted;
pub use wcontainers_address_space_software_memory_management_unit::machine::{
    SoftwareAddressSpace, SoftwareLogicalCore,
};
pub use wcontainers_address_space_software_memory_management_unit::platform::{
    StaticBytes, StaticMemoryOfMachine,
};
pub use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
pub use wcontainers_capability_table::CapabilityTable;
pub use wcontainers_logical_core::LogicalCore;
pub use wcontainers_memory::Memory;
pub use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

/// The views the tests' machines make.
pub type View = Counted<StaticBytes>;

/// How many addresses the tests' address spaces cover.
pub const SPACE_LENGTH: u64 = u16::MAX as u64 + 1;

/// How many cores the larger test machine has.
pub const MANY_CORES: u64 = u8::BITS as u64;

/// Returns a kind for each of `cores` cores, each its own: the core's number past the largest a byte holds.
pub fn kinds_of(cores: u64) -> Vec<u64> {
    (u64::MIN..cores)
        .map(|number| number + u64::from(u8::MAX))
        .collect()
}

/// Makes an empty task's table of the memory's machine.
pub fn new_table(memory: &StaticMemoryOfMachine) -> SoftwareMemoryCapabilityTable<View> {
    SoftwareMemoryCapabilityTable::new(memory).expect("an empty table")
}

/// Makes a machine of `cores` cores over fresh platform memory: its memory, and its cores in order, each pointed at an empty
/// table.
pub fn new_machine(cores: u64) -> (StaticMemoryOfMachine, Vec<SoftwareLogicalCore<View>>) {
    let (memory, registry, hosts) = StaticMemoryOfMachine::over_static_memory(cores);
    let table = new_table(&memory);
    let made = SoftwareLogicalCore::new_machine(registry, &kinds_of(cores), hosts, &table);
    assert_eq!(made.len() as u64, cores);
    (memory, made)
}

/// Makes a machine of `cores` cores and returns its memory and its last core.
pub fn last_core(cores: u64) -> (StaticMemoryOfMachine, SoftwareLogicalCore<View>) {
    let (memory, mut made) = new_machine(cores);
    let core = made.pop().expect("the machine has a core");
    (memory, core)
}

/// Makes an empty address space of `length` addresses of the memory's machine.
pub fn space_on(memory: &StaticMemoryOfMachine, length: u64) -> SoftwareAddressSpace<View> {
    SoftwareAddressSpace::new_of_length(memory, length)
        .expect("the machine numbers another address space")
}

/// Makes a view of a new allocation of `length` bytes that the core makes.
pub fn view_of(core: &mut SoftwareLogicalCore<View>, length: u64) -> View {
    core.allocate(length).expect("the core allocates the bytes")
}

/// Makes the last core of a new machine of `cores` cores with the machine's memory, for the address space suite.
pub fn memory_and_core(
    cores: u64,
) -> wcontainers_address_space_conformance::MemoryAndCore<
    StaticMemoryOfMachine,
    SoftwareLogicalCore<View>,
> {
    let (memory, core) = last_core(cores);
    wcontainers_address_space_conformance::MemoryAndCore { memory, core }
}

/// Makes the last core of a new machine of `cores` cores, with its memory and a maker of address spaces.
pub fn machine(
    cores: u64,
) -> wcontainers_logical_core_conformance::CoreUnderTest<
    SoftwareLogicalCore<View>,
    StaticMemoryOfMachine,
    impl FnMut(&StaticMemoryOfMachine, u64) -> SoftwareAddressSpace<View>,
> {
    let (memory, core) = last_core(cores);
    wcontainers_logical_core_conformance::CoreUnderTest {
        core,
        memory,
        new_space: space_on,
    }
}
