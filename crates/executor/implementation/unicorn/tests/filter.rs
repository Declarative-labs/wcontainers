//! A program's own seccomp filters, compared with real ARM64 Linux in a default container.

use std::path::Path;

use wcontainers_executor_unicorn::{guest, run_both};

#[test]
fn filters_match_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    let program = guest::build("filter", &[], &out);
    // The last calls of each ending kill the program (SIGSYS, which Docker reports as 159) or run it
    // again.
    for (ending, exit_code) in [
        ("", 0),
        ("trap", 159),
        ("trapignored", 159),
        ("killprocess", 159),
        ("killthread", 159),
        ("unknownaction", 159),
        ("divzero", 159),
        ("execve", 0),
        ("limit", 0),
    ] {
        let arguments: &[&str] = if ending.is_empty() { &[] } else { &[ending] };
        let (ours, theirs) = run_both(&program, arguments);
        let ours_text = String::from_utf8_lossy(&ours.outcome.stdout).into_owned();
        let theirs_text = String::from_utf8_lossy(&theirs.stdout).into_owned();
        let differences: Vec<String> = ours_text
            .lines()
            .zip(theirs_text.lines())
            .filter(|(our, their)| our != their)
            .map(|(our, their)| format!("ours {our:?} theirs {their:?}"))
            .collect();
        assert!(
            differences.is_empty(),
            "{ending}: {}",
            differences.join("\n")
        );
        assert_eq!(ours.outcome, theirs, "{ending}");
        assert_eq!(theirs.exit_code, exit_code, "{ending}");
        assert!(!theirs_text.is_empty(), "{ending}");
    }
}

/// Each classic BPF code a filter may hold, and the programs Linux refuses, match the reference.
///
/// Each program shows the value it works out as the errno of the call it stops.
#[test]
fn each_filter_code_matches_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    wcontainers_executor_unicorn::assert_same_output(&out, "filtercodes", &[]);
}

/// A filter's SECCOMP_RET_ERRNO leaves how a later call a signal interrupts ends as Linux has it.
///
/// signal(7): a read on a pipe interrupted by a handler is restarted with SA_RESTART, and takes the
/// byte written after; without SA_RESTART it fails with EINTR. That holds after a call the filter
/// answered with errno 5 as it does with no filter.
#[test]
fn a_filters_errno_leaves_a_later_restart_as_it_is() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    let run = wcontainers_executor_unicorn::assert_same_output(&out, "filterrestart", &[]);
    let text = String::from_utf8_lossy(&run.outcome.stdout).into_owned();
    let expected = [
        "restart, no filter: getppid errno 0; read 1 errno 0 byte x",
        "restart, no filter: child exited 0",
        "restart, after a filter's errno: getppid errno 5; read 1 errno 0 byte x",
        "restart, after a filter's errno: child exited 0",
        "no restart, no filter: getppid errno 0; read -1 errno 4 byte -",
        "no restart, no filter: child exited 0",
        "no restart, after a filter's errno: getppid errno 5; read -1 errno 4 byte -",
        "no restart, after a filter's errno: child exited 0",
    ];
    assert_eq!(text.lines().collect::<Vec<_>>(), expected);
}
