#![cfg(all(target_os = "windows", target_arch = "aarch64"))]
wcontainers_win32_thread_group_affinity_conformance::tests!(
    wcontainers_win32_thread_group_affinity_direct::DirectThreadGroupAffinity
);
