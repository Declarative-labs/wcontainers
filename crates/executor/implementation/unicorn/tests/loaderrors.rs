//! How execve fails on ELF programs and the loaders they name, the room for arguments and a start
//! with no arguments, compared with real ARM64 Linux.

use std::path::Path;

use wcontainers_executor_unicorn::assert_same_output;
use wcontainers_kernel_linux::reason;

#[test]
fn load_errors_match_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "loaderrors", &[]);
}

/// A failure past exec's point of no return kills with SIGSEGV, as on Linux.
///
/// With no core allowed (the container's soft limit is 0), no unwritten core is counted.
#[test]
fn failure_past_the_point_of_no_return_kills() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    let run = assert_same_output(&out, "loaderrors", &["fatal"]);
    assert_eq!(run.outcome.exit_code, 139);
    assert!(
        !run.warnings
            .iter()
            .any(|warned| warned.reason == reason::CORE_DUMP_NOT_WRITTEN),
        "{:?}",
        run.warnings
    );
}

/// The same with a core allowed counts once the core it does not write.
///
/// Linux would write a core for the SIGSEGV; it is not written here.
#[test]
fn failure_past_the_point_of_no_return_counts_the_core_it_does_not_write() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    let run = assert_same_output(&out, "loaderrors", &["fatalcore"]);
    assert_eq!(run.outcome.exit_code, 139);
    let unwritten: Vec<_> = run
        .warnings
        .iter()
        .filter(|warned| warned.reason == reason::CORE_DUMP_NOT_WRITTEN)
        .map(|warned| warned.detail)
        .collect();
    assert_eq!(unwritten, [11], "{:?}", run.warnings);
}

#[test]
fn start_with_no_arguments_gets_an_empty_one() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "loaderrors", &["empty"]);
}
