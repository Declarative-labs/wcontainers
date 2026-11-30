//! Many processes: fork, vfork, exec, exit statuses and waits, orphans, process groups, pipes
//! between processes, and signals with handlers, compared with real ARM64 Linux.

use std::path::Path;

use wcontainers_executor_unicorn::reference::docker;
use wcontainers_executor_unicorn::{assert_same_output, assert_same_output_with};
use wcontainers_kernel_linux::linux::general::{CAP_SYS_ADMIN, CAP_SYS_RESOURCE};
use wcontainers_kernel_linux::{
    CapabilitySets, DOCKER_CAPABILITIES, Seccomp, StartOptions, reason,
};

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

/// The signal sets Linux fixes match the reference.
///
/// SIGKILL and SIGSTOP stay out of every mask, stop signals and SIGCONT drop each other, and a
/// fault's signals are taken first.
#[test]
fn signal_sets_match_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "signalsets", &[]);
}

/// What a handler's frame holds, field by field, matches the reference.
///
/// The context's stack, registers, mask and records, a fault's address and syndrome class, and the
/// frame record, on an alternate stack and with none. The one memory fault's syndrome, whose page
/// table status is not kept here, is counted as approximated, once.
#[test]
fn a_handlers_frame_fields_match_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    let ours = assert_same_output(&out, "frameread", &[]);
    let approximated: Vec<_> = ours
        .warnings
        .iter()
        .filter(|warned| warned.reason == reason::FAULT_SYNDROME_APPROXIMATED)
        .collect();
    assert_eq!(approximated.len(), 1, "{:?}", ours.warnings);
}

/// What rt_sigreturn takes back from a frame its handler changed matches the reference.
///
/// The records it accepts and refuses, a processor state it refuses, and the vector unit's
/// status, control and mask it puts back.
#[test]
fn a_changed_frame_on_return_matches_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "sigreturns", &[]);
}

/// The fault record of every fault signal's frame matches the reference.
///
/// A memory fault and an alignment fault leave their syndrome and address for every later frame of
/// the thread and of the tasks it makes; an undefined instruction's SIGILL clears them; a
/// breakpoint's SIGTRAP and a filter's SIGSYS keep what was there.
#[test]
fn every_fault_signals_record_matches_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "faultrecords", &[]);
}

/// A core dump's headers, notes and memory match the reference but for three written gaps.
///
/// The described machine has no SVE, so its dump has no SVE note (0x405); its auxiliary vector
/// lacks AT_RSEQ_FEATURE_SIZE, AT_RSEQ_ALIGN and AT_HWCAP3 (27 to 29); and the reference's psinfo
/// flag holds bit 0x800000, which this kernel does not set. Every other field is compared as it
/// is, under several limits, with threads, by a fault, and the file's mode and owner.
#[test]
fn dumped_cores_match_reference_but_for_the_written_gaps() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    let program = wcontainers_executor_unicorn::guest::build("coredump", &[], &out);
    let (ours, theirs) = wcontainers_executor_unicorn::run_both(&program, &[]);
    let without_gaps = |text: &[u8]| -> Vec<String> {
        String::from_utf8_lossy(text)
            .lines()
            .filter(|line| !line.starts_with(SVE_NOTE))
            .map(|line| {
                if let Some(keys) = line.strip_prefix(AUXV_NOTE) {
                    let kept: Vec<&str> = keys
                        .split_once(" keys ")
                        .map_or("", |(_, keys)| keys)
                        .split(' ')
                        .filter(|key| !AUXV_KEYS_NOT_PRESENTED.contains(key))
                        .collect();
                    format!("{AUXV_NOTE}keys {}", kept.join(" "))
                } else if let Some((head, rest)) = line.split_once(" flag ")
                    && head.starts_with(PSINFO_NOTE)
                {
                    let (flag, tail) = rest.split_once(' ').unwrap_or((rest, ""));
                    let flag = u64::from_str_radix(flag, 16).unwrap_or(u64::MAX);
                    format!("{head} flag {:x} {tail}", flag & !PSINFO_FLAG_NOT_SET)
                } else {
                    line.to_string()
                }
            })
            .collect()
    };
    assert_eq!(
        without_gaps(&ours.outcome.stdout),
        without_gaps(&theirs.stdout)
    );
    assert_eq!(ours.outcome.exit_code, theirs.exit_code);
}

/// How coredump.c prints the SVE note, which the described machine has no SVE for.
const SVE_NOTE: &str = "  note LINUX 405 ";

/// How coredump.c starts the auxiliary vector's note, whose size the missing keys change.
const AUXV_NOTE: &str = "  note CORE 6 ";

/// The auxiliary vector's keys the reference has and this kernel does not give.
///
/// AT_RSEQ_FEATURE_SIZE, AT_RSEQ_ALIGN and AT_HWCAP3
/// (<https://elixir.bootlin.com/linux/v7.0/source/include/uapi/linux/auxvec.h>).
const AUXV_KEYS_NOT_PRESENTED: [&str; 3] = ["27", "28", "29"];

/// How coredump.c starts the psinfo note.
const PSINFO_NOTE: &str = "  note CORE 3 ";

/// The psinfo flag bit the reference sets and this kernel does not (MEASURED, not named here).
const PSINFO_FLAG_NOT_SET: u64 = 0x80_0000;

/// What a core dump holds, field by field, matches the reference.
///
/// Signals and a vector register of the dumping thread, a dump by a thread not the first, the
/// times, each coredump_filter value on each kind of mapping, a limit at a page, an old core, long
/// arguments and a dump that ends in a hole (coredumped.c says which fields).
#[test]
fn core_dump_fields_match_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "coredumped", &["/tmp"]);
}

/// What a core dump holds of memory only the dump reads matches the reference.
#[test]
fn a_core_dump_holds_memory_only_it_reads_as_on_linux() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "dumpread", &[]);
}

/// A signal pending for the thread and for its process at once ends sigsuspend, as on Linux.
///
/// The handler runs for each.
#[test]
fn a_signal_pending_twice_ends_sigsuspend_as_on_linux() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "pendingtwice", &[]);
}

/// Signals sent to a stopped process whose threads spin in their own code wait for SIGCONT.
///
/// Then they are taken as Linux takes them, the lower-numbered first, so the handler of the last
/// one taken runs first.
#[test]
fn a_stopped_process_acts_on_its_signals_only_once_continued_as_on_linux() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "stoppedsignals", &[]);
}

/// A fault whose signal is blocked or ignored, and alignment faults, match the reference.
///
/// The first two end the process; the alignment faults are SIGBUS with BUS_ADRALN and their
/// syndrome's class.
#[test]
fn forced_and_alignment_faults_match_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "faultsforced", &[]);
}

/// What a fork child gets of mappings marked for fork matches the reference.
///
/// MADV_DONTFORK and MADV_WIPEONFORK mappings, guard pages in them too.
#[test]
fn mappings_marked_for_fork_match_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "forkmaps", &[]);
}

/// Waits and what they report match the reference.
///
/// Odd numbers, stopped and continued children, and the resource use wait4 reports.
#[test]
fn waits_and_their_reports_match_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "waits", &[]);
}

/// A fatal signal's end stores 0 at the child-tid word, as on Linux.
///
/// The child is on this process's memory.
#[test]
fn a_fatal_signals_end_store_matches_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "endstore", &[]);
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

/// `clone`'s namespace flags from a root without CAP_SYS_ADMIN match the reference.
///
/// Each flag alone and with CLONE_NEWUSER, from the container's root, which lacks the power.
///
/// Both sides run without the seccomp filter, which refuses the namespace flags before Linux does.
#[test]
fn clone_namespace_flags_without_the_power_match_reference() {
    clone_powers(DOCKER_CAPABILITIES, &[]);
}

/// The same calls from a root holding CAP_SYS_ADMIN, and no CAP_NET_ADMIN, as on Linux.
#[test]
fn clone_namespace_flags_with_the_power_match_reference() {
    clone_powers(
        DOCKER_CAPABILITIES | 1 << CAP_SYS_ADMIN,
        &[docker::CAP_ADD_OPTION, "SYS_ADMIN"],
    );
}

/// The same calls under Docker's seccomp profile match the reference.
///
/// The profile refuses every namespace flag first.
#[test]
fn clone_namespace_flags_under_the_seccomp_profile_match_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "clonepowers", &[]);
}

/// The same calls under the profile of a container made with CAP_SYS_ADMIN match the reference.
///
/// Docker builds that profile to let the namespace flags through, so Linux answers them.
#[test]
fn clone_namespace_flags_under_an_administrators_profile_match_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    let options = StartOptions {
        capabilities: with_capabilities(DOCKER_CAPABILITIES | 1 << CAP_SYS_ADMIN),
        ..Default::default()
    };
    assert_same_output_with(
        &out,
        "clonepowers",
        options,
        &[docker::CAP_ADD_OPTION, "SYS_ADMIN"],
        &[],
    );
}

/// Runs clonepowers with `capabilities` here and `cap_options` for Docker, both unconfined.
///
/// Neither side runs the seccomp filter.
fn clone_powers(capabilities: u64, cap_options: &[&str]) {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    let options = StartOptions {
        capabilities: with_capabilities(capabilities),
        seccomp: Seccomp::Unconfined,
        ..Default::default()
    };
    let mut docker_options = cap_options.to_vec();
    docker_options.extend([docker::SECURITY_OPTION, docker::SECCOMP_UNCONFINED]);
    assert_same_output_with(&out, "clonepowers", options, &docker_options, &[]);
}

/// Capability sets as Docker gives the container's root: `capabilities` in three of the sets.
///
/// They are effective, permitted and bounding.
fn with_capabilities(capabilities: u64) -> CapabilitySets {
    CapabilitySets {
        effective: capabilities,
        permitted: capabilities,
        inheritable: 0,
        bounding: capabilities,
        ambient: 0,
    }
}

/// The process limit spares a caller with CAP_SYS_RESOURCE in effect, as on Linux.
///
/// The user at its limit forks with the power in effect, and not once it has none.
#[test]
fn the_process_limit_spares_a_caller_with_cap_sys_resource_as_on_linux() {
    nproc_powers(CAP_SYS_RESOURCE, "SYS_RESOURCE");
}

/// The same with CAP_SYS_ADMIN in effect, as on Linux.
#[test]
fn the_process_limit_spares_a_caller_with_cap_sys_admin_as_on_linux() {
    nproc_powers(CAP_SYS_ADMIN, "SYS_ADMIN");
}

/// A user's pipe and timer counts without a power match the reference.
///
/// Past the soft limit on pipe pages its pipes are small and may not grow, and it makes as many
/// timers as its RLIMIT_SIGPENDING allows.
#[test]
fn a_users_counts_without_a_power_match_reference() {
    user_counts(None);
}

/// With CAP_SYS_ADMIN in effect the pipe limit does not hold, as on Linux.
#[test]
fn a_users_counts_with_cap_sys_admin_match_reference() {
    user_counts(Some((CAP_SYS_ADMIN, "SYS_ADMIN")));
}

/// With CAP_SYS_RESOURCE in effect the pipe limit does not hold, as on Linux.
#[test]
fn a_users_counts_with_cap_sys_resource_match_reference() {
    user_counts(Some((CAP_SYS_RESOURCE, "SYS_RESOURCE")));
}

/// Runs usercounts with `power` added to a default container's powers, if given.
///
/// The power is its number and its name for Docker.
fn user_counts(power: Option<(u32, &str)>) {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    let added = power.map_or(0, |(number, _)| 1 << number);
    let options = StartOptions {
        capabilities: with_capabilities(DOCKER_CAPABILITIES | added),
        ..Default::default()
    };
    let docker_options: Vec<&str> = power
        .map(|(_, name)| vec![docker::CAP_ADD_OPTION, name])
        .unwrap_or_default();
    assert_same_output_with(&out, "usercounts", options, &docker_options, &[]);
}

/// A write past RLIMIT_FSIZE matches the reference.
///
/// It sends SIGXFSZ as from the writer and is cut at the limit.
#[test]
fn a_write_past_the_file_size_limit_matches_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "filesizesignal", &[]);
}

/// A timer aimed at a thread that ended sends nothing, as on Linux.
///
/// One aimed at a live thread reaches it.
#[test]
fn a_timer_aimed_at_an_ended_thread_matches_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "endedtimer", &[]);
}

/// Runs nproccaps with power `power`, named `name` for Docker, added to a default container's.
fn nproc_powers(power: u32, name: &str) {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    let options = StartOptions {
        capabilities: with_capabilities(DOCKER_CAPABILITIES | 1 << power),
        ..Default::default()
    };
    assert_same_output_with(
        &out,
        "nproccaps",
        options,
        &[docker::CAP_ADD_OPTION, name],
        &[],
    );
}

/// The registers a core dump shows for an interrupted call match the reference.
///
/// A restartable call is set to run again; another call's answer is in x0.
#[test]
fn a_core_dump_shows_an_interrupted_call_as_linux_does() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "corepc", &[]);
}

/// A SIGKILL to the sender's own group reaches every member before the sender ends.
#[test]
fn killing_own_group_matches_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "groupkill", &[]);
}

/// A fatal signal ends its target when the target next runs, so the sender's wait at once finds
/// it still alive on one CPU.
///
/// Linux acts on a signal as its target returns to its own code (signal(7)), so on one CPU a
/// sender that does not wait in between finds the target alive: "reaped at once 0" in each case,
/// stated here. The reference's one CPU is shared with the rest of its machine, which may run the
/// target before the sender's wait, so its "reaped at once" is left out; how each target ends is
/// compared with it.
#[test]
fn killed_children_end_when_they_next_run_as_on_linux() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    let program = wcontainers_executor_unicorn::guest::build("killorder", &[], &out);
    let theirs = wcontainers_executor_unicorn::reference::run_one_cpu(&program, &[]);
    let stated = "sleeping, SIGTERM: reaped at once 0, killed by 15\n\
                  sleeping, SIGKILL: reaped at once 0, killed by 9\n\
                  stopped, SIGKILL: reaped at once 0, killed by 9\n\
                  running, SIGTERM: reaped at once 0, killed by 15\n";
    let ends = |text: &[u8]| -> Vec<String> {
        String::from_utf8_lossy(text)
            .lines()
            .map(|line| {
                let (case, rest) = line.split_once(": reaped at once ").unwrap_or((line, ""));
                let end = rest.split_once(", ").map_or("", |(_, end)| end);
                format!("{case}: {end}")
            })
            .collect()
    };
    let path = "/wc/killorder";
    for seed in wcontainers_executor_unicorn::schedule_seeds() {
        let ours = wcontainers_executor_unicorn::run_ours_saving(&out, path, &[path], seed, 0);
        assert_eq!(
            String::from_utf8_lossy(&ours.outcome.stdout),
            stated,
            "seed {seed}"
        );
        assert_eq!(
            ends(&ours.outcome.stdout),
            ends(&theirs.stdout),
            "seed {seed}"
        );
        assert_eq!(ours.outcome.exit_code, theirs.exit_code, "seed {seed}");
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
