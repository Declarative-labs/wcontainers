//! Runs the address space, memory capability table and logical core suites on the software memory management unit.

#[path = "tests/support/mod.rs"]
mod support;

use support::*;

mod address_space_of_a_machine {
    use super::*;

    wcontainers_address_space_conformance::tests!(
        SoftwareAddressSpace<View>,
        memory_and_core(MANY_CORES)
    );
}

mod memory_capability_table {
    use super::*;

    wcontainers_memory_capability_table_conformance::tests!(SoftwareMemoryCapabilityTable<View>, {
        let (memory, core) = last_core(MANY_CORES);
        wcontainers_memory_capability_table_conformance::TableMakers {
            memory,
            new_space: space_on,
            core,
        }
    });
}

mod logical_core_of_one_core {
    use super::*;

    wcontainers_logical_core_conformance::tests!(machine(1));
}

mod logical_core_of_many_cores {
    use super::*;

    wcontainers_logical_core_conformance::tests!(machine(MANY_CORES));
}
