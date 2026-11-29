//! Many processes: fork, vfork, exec, exit statuses and waits, orphans, process groups, pipes
//! between processes, and signals with handlers, compared with real ARM64 Linux.

use std::path::Path;

use wcontainers_executor_unicorn::reference::docker;
use wcontainers_executor_unicorn::{assert_same_output, assert_same_output_with};

#[test]
fn processes_match_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    let ours = assert_same_output(&out, "processes", &[]);
    assert!(ours.warnings.is_empty(), "{:?}", ours.warnings);
}

/// SIGTERM to the first process, blocked by its first thread only, ends it as on Linux.
///
/// It has no handler for the signal, and its second thread does not block it.
#[test]
fn a_signal_the_first_process_blocks_in_one_thread_matches_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "firstblocked", &[]);
}

/// A SIGTERM the first process blocked is dropped when it unblocks it; its own fault ends it.
#[test]
fn the_first_process_drops_a_signal_it_unblocks_and_dies_of_a_fault_as_on_linux() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "firstunblocked", &[]);
}

/// A wait in sigwaitinfo for a blocked signal ends when that signal comes, not another.
#[test]
fn a_wait_for_a_blocked_signal_wakes_for_it_as_on_linux() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "sigwaitwake", &[]);
}

/// A fault whose frame cannot be written ends its process and resets the shared SIGSEGV action.
#[test]
fn a_frame_that_cannot_be_written_matches_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "framefails", &[]);
}

/// `clone`'s refusals of flag combinations and what a child process gets, as on Linux.
///
/// Both sides run without the seccomp filter, which refuses the namespace flags before Linux does.
#[test]
fn clone_refusals_and_what_a_child_gets_match_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    let options = wcontainers_kernel_linux::StartOptions {
        seccomp: wcontainers_kernel_linux::Seccomp::Unconfined,
        ..Default::default()
    };
    let docker_options = [docker::SECURITY_OPTION, docker::SECCOMP_UNCONFINED];
    assert_same_output_with(&out, "cloneedges", options, &docker_options, &[]);
}

/// A SIGKILL to the sender's own group reaches every member before the sender ends.
#[test]
fn killing_own_group_matches_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "groupkill", &[]);
}

/// A fatal signal ends its target when the target next runs, so the sender's wait at once finds
/// it still alive on one CPU.
#[test]
fn killed_children_end_when_they_next_run_as_on_linux() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    let program = wcontainers_executor_unicorn::guest::build("killorder", &[], &out);
    let theirs = wcontainers_executor_unicorn::reference::run_one_cpu(&program, &[]);
    let path = "/wc/killorder";
    for seed in wcontainers_executor_unicorn::schedule_seeds() {
        let ours = wcontainers_executor_unicorn::run_ours_saving(&out, path, &[path], seed, 0);
        assert_eq!(ours.outcome, theirs, "seed {seed}");
    }
}

/// A spinning child sent SIGSTOP stops before it runs more of its code, on one CPU as on Linux.
#[test]
fn a_spinning_child_stops_before_it_runs_on_as_on_linux() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    let program = wcontainers_executor_unicorn::guest::build("spinstop", &[], &out);
    let theirs = wcontainers_executor_unicorn::reference::run_one_cpu(&program, &[]);
    let path = "/wc/spinstop";
    for seed in wcontainers_executor_unicorn::schedule_seeds() {
        let ours = wcontainers_executor_unicorn::run_ours_saving(&out, path, &[path], seed, 0);
        assert_eq!(ours.outcome, theirs, "seed {seed}");
    }
}

/// `sigsuspend` stopped and continued puts the earlier mask back before it runs again, as on Linux.
#[test]
fn a_stopped_sigsuspend_keeps_the_mask_it_restores_as_on_linux() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "suspendstop", &[]);
}

/// Writers that find a pipe full wait together until its reader comes.
#[test]
fn writers_waiting_on_a_full_pipe_match_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "pipewriters", &[]);
}

#[test]
fn a_child_started_as_go_starts_one_matches_reference() {
    let out = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    wcontainers_executor_unicorn::assert_same_output(&out, "spawnpipe", &[]);
}

/// get_robust_list's checks, another process's list among them.
#[test]
fn robust_lists_match_reference() {
    let out = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    wcontainers_executor_unicorn::assert_same_output(&out, "robustlist", &[]);
}

/// ETXTBSY: a running program is not written, and a file being written is not run.
#[test]
fn busy_programs_match_reference() {
    let out = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    wcontainers_executor_unicorn::assert_same_output(&out, "textbusy", &[]);
}

/// kill and rt_sigqueueinfo given another thread's number signal its process.
#[test]
fn signals_to_a_threads_number_match_reference() {
    let out = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    wcontainers_executor_unicorn::assert_same_output(&out, "killthread", &[]);
}
