//! What the tests of the software memory management unit share: machines over blocks of atomic bytes, and makers.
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
pub use wcontainers_address_space_software_memory_management_unit::memory::SoftwareMemory;
pub use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
pub use wcontainers_capability_table::CapabilityTable;
pub use wcontainers_logical_core::LogicalCore;
pub use wcontainers_memory::Memory;
pub use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};
pub use wcontainers_volatile_bytes_atomic_byte_blocks::{StaticBytes, StaticCoreMemory};

/// The views the tests' machines make.
pub type View = Counted<StaticBytes>;

/// The memory of the tests' machines.
pub type StaticMemoryOfMachine = SoftwareMemory<View>;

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

/// Makes a machine of `cores` cores over fresh blocks of atomic bytes: its memory, and its cores in order, each pointed at an empty
/// table.
pub fn new_machine(cores: u64) -> (StaticMemoryOfMachine, Vec<SoftwareLogicalCore<View>>) {
    let (memory, registry) = SoftwareMemory::new(cores);
    let hosts = StaticCoreMemory::for_cores(cores);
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
