//! Runs the address space, memory capability table and logical core suites on the software memory management unit.

#[path = "tests/support/mod.rs"]
mod support;

use support::*;

mod address_space_of_a_machine {
    use super::*;

    wcontainers_address_space_conformance::tests!(
        SoftwareAddressSpace<View>,
        new_machine(MANY_CORES).0
    );
}

mod memory_capability_table {
    use super::*;

    wcontainers_memory_capability_table_conformance::tests!(
        SoftwareMemoryCapabilityTable<View>,
        wcontainers_memory_capability_table_conformance::TableMakers {
            memory: new_machine(MANY_CORES).0,
            new_space: space_on,
        }
    );
}

mod logical_core_of_one_core {
    use super::*;

    wcontainers_logical_core_conformance::tests!(machine(1));
}

mod logical_core_of_many_cores {
    use super::*;

    wcontainers_logical_core_conformance::tests!(machine(MANY_CORES));
}
