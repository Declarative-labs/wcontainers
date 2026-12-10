//! Runs the owner's volatile bytes suite on views over blocks of atomic bytes, as the cores of the software memory management
//! unit make them. The bytes' own behavior is searched by Kani's harnesses (proofs.rs), Loom's thread-order models (threads.rs)
//! and, for the release build, proptest (wrapping.rs).
use wcontainers_address_space_software_memory_management_unit::counted::Counted;
use wcontainers_address_space_software_memory_management_unit::machine::SoftwareLogicalCore;
use wcontainers_address_space_software_memory_management_unit::memory::SoftwareMemory;
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
use wcontainers_capability_table::CapabilityTable;
use wcontainers_logical_core::LogicalCore;
use wcontainers_volatile_bytes_atomic_byte_blocks::{StaticBytes, StaticCoreMemory};

/// The views the suite runs on.
type View = Counted<StaticBytes>;

/// How many bytes each view the suite runs on holds.
const SUITE_LENGTH: u64 = u16::MAX as u64;

/// Makes a view of `SUITE_LENGTH` bytes from the one core of a new machine over fresh blocks, pointed at an empty table.
fn suite_view() -> View {
    let (memory, registry) = SoftwareMemory::new(1);
    let table = SoftwareMemoryCapabilityTable::new(&memory).expect("an empty table");
    let mut core =
        SoftwareLogicalCore::new_machine(registry, &[0], StaticCoreMemory::for_cores(1), &table)
            .pop()
            .expect("the machine has a core");
    core.allocate(SUITE_LENGTH)
        .expect("the core allocates the bytes")
}

mod volatile_bytes_suite {
    use super::*;

    wcontainers_volatile_bytes_conformance::tests!(suite_view());

    wcontainers_volatile_bytes_conformance::shared_tests!(suite_view());
}
