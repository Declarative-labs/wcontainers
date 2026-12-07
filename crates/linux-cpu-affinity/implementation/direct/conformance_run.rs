#![cfg(all(target_os = "linux", target_arch = "aarch64"))]
wcontainers_linux_cpu_affinity_conformance::tests!(
    wcontainers_linux_cpu_affinity_direct::DirectCpuAffinity
);
