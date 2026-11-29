//! Process descriptors compared with real ARM64 Linux.

use std::path::Path;

use wcontainers_executor_unicorn::assert_same_output;

#[test]
fn process_descriptors_match_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "pidfd", &[]);
}

/// `process_mrelease` on a child living, just killed, ended and reaped, as on Linux.
#[test]
fn releasing_a_dying_processs_memory_matches_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "mrelease", &[]);
}
