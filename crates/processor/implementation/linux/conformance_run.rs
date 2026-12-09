//! Runs the processor suite on the Linux processor of the machine the tests run on.
#![cfg(all(target_os = "linux", target_arch = "aarch64"))]
use wcontainers_address_space_software_memory_management_unit::counted::Counted;
use wcontainers_address_space_software_memory_management_unit::memory::SoftwareMemory;
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
use wcontainers_capability_table::CapabilityTable;
use wcontainers_linux_cpu_affinity::LinuxCpuAffinity;
use wcontainers_linux_cpu_affinity_direct::DirectCpuAffinity;
use wcontainers_processor_linux::LinuxProcessor;
use wcontainers_volatile_bytes_atomic_byte_blocks::{StaticBytes, StaticCoreMemory};

/// Makes the processor of the machine the tests run on, over fresh blocks of atomic bytes.
fn processor() -> LinuxProcessor<Counted<StaticBytes>, DirectCpuAffinity> {
    let Ok(cpus) = DirectCpuAffinity.online_cpus() else {
        panic!("the online CPUs could not be listed");
    };
    let (memory, registry) = SoftwareMemory::new(cpus.len() as u64);
    let hosts = StaticCoreMemory::for_cores(cpus.len() as u64);
    let Ok(table) = SoftwareMemoryCapabilityTable::new(&memory) else {
        panic!("an empty table could not be made");
    };
    LinuxProcessor::new(DirectCpuAffinity, &cpus, registry, hosts, &table)
}

wcontainers_processor_conformance::tests!(processor());
