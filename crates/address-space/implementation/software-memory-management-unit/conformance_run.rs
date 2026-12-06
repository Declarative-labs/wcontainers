//! Runs the address space, memory capability table and logical core suites on the software memory management unit.

#[path = "tests/support/mod.rs"]
mod support;

use support::*;

mod address_space_of_a_machine {
    use super::*;

    wcontainers_address_space_conformance::tests!({
        let (_, mut numbers) = last_core(MANY_CORES);
        wcontainers_address_space_conformance::SpaceMakers {
            new_space: move || space_on(&mut numbers, SPACE_LENGTH),
            make_view: leaked,
        }
    });
}

mod memory_capability_table {
    use super::*;

    wcontainers_memory_capability_table_conformance::tests!({
        let (_, mut numbers) = last_core(MANY_CORES);
        wcontainers_memory_capability_table_conformance::TableMakers {
            new_table,
            new_space: move |length| space_on(&mut numbers, length),
            make_view: leaked,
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
