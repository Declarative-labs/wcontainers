//! Runs the processor suite on the Linux processor of the machine the tests run on.
#![cfg(all(target_os = "linux", target_arch = "aarch64"))]
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
use wcontainers_capability_table::CapabilityTable;
use wcontainers_linux_cpu_affinity::LinuxCpuAffinity;
use wcontainers_linux_cpu_affinity_direct::DirectCpuAffinity;
use wcontainers_processor_linux::LinuxProcessor;

#[path = "tests/views/mod.rs"]
mod views;

use views::LeakedBytes;

/// Makes the processor of the machine the tests run on.
fn processor() -> LinuxProcessor<LeakedBytes, DirectCpuAffinity> {
    let Ok(cpus) = DirectCpuAffinity.online_cpus() else {
        panic!("the online CPUs could not be listed");
    };
    let Ok(table) = SoftwareMemoryCapabilityTable::<LeakedBytes>::new() else {
        panic!("an empty table could not be made");
    };
    LinuxProcessor::new(DirectCpuAffinity, &cpus, &table).0
}

wcontainers_processor_conformance::tests!(processor());
