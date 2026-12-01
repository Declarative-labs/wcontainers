//! What a library that sets things before main meets in a run's handlers and on a prepared thread.
//!
//! The actions this process had before a run's that are not handlers of three arguments, the room a handler has on a
//! prepared thread's signal stack, and the rounding the thread runs with. A default action is given back, so that the signal then does what it did before, and a handler of one argument is
//! called; an ignored one stays ignored, also for a fault an instruction raises; each in a child process of this test,
//! which a variable tells which it is, preloading preloaded.c.
#![cfg(all(target_os = "linux", target_arch = "aarch64"))]

use std::os::unix::process::ExitStatusExt;
use std::process::{Command, ExitStatus, Output, Stdio};
use std::time::{Duration, Instant};

use rustix::process::{Resource, Rlimit, setrlimit};
use wcontainers_linux_process::{LinuxProcess, RUN_STOP_SIGNAL, Signal};
use wcontainers_linux_process_direct::DirectLinuxProcess;

/// The variable that makes this test's binary a child, and its values.
const CHILD: &str = "WCONTAINERS_EARLIER_ACTION";
const DEFAULT_ACTION: &str = "default";
const IGNORED_ACTION: &str = "ignored";
const IGNORED_FAULT: &str = "ignored-fault";
const NO_STOP_HANDLER: &str = "no-stop-handler";
const FAULT_IN_A_HANDLER: &str = "fault-in-a-handler";
const ONE_ARGUMENT: &str = "one-argument";
const THREE_ARGUMENTS: &str = "three-arguments";
const DEEP_HANDLER: &str = "deep-handler";
const ROUNDING: &str = "rounding";
/// The variable that loads a library before the child, and the library.
const PRELOAD: &str = "LD_PRELOAD";
const PRELOADED: &str = env!("PRELOADED_LIBRARY");
/// The test a child runs.
const CHILD_TEST: &str = "a_child_s_signals";
/// The statuses the handlers of preloaded.c end their process with.
const ONE_ARGUMENT_EXIT: i32 = 71;
const INFORMED_EXIT: i32 = 75;
const FAULTED_TWICE_EXIT: i32 = 72;
/// How many times a child signals itself: the first reaches a run's handler, the second whatever that gave back.
const SIGNALS: usize = 2;
/// The words preloaded.c's handler of SIGBUS writes before its signal stack's size and AT_MINSIGSTKSZ.
const STACK_LINE: &str = "signal stack ";
/// The frames a prepared thread's signal stack holds, as [`LinuxProcess::prepare_run_thread`] states.
///
/// Each of [AT_MINSIGSTKSZ](https://docs.kernel.org/arch/arm64/elf_hwcaps.html) bytes.
const RUN_SIGNAL_FRAMES: usize = 8;
/// The variable that makes preloaded.c set rounding toward zero, and FPCR's rounding field.
///
/// Toward zero sets the whole field
/// ([RMode](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/FPCR--Floating-point-Control-Register)).
const ROUND_TOWARD_ZERO_VARIABLE: &str = "WCONTAINERS_ROUND_TOWARD_ZERO";
const ROUNDING_MODE: u64 = 0b11 << 22;
/// The variable that makes preloaded.c ignore SIGILL, and run an undefined instruction in its handler of SIGWINCH.
const IGNORE_ILLEGAL_VARIABLE: &str = "WCONTAINERS_IGNORE_ILLEGAL";
/// The variable that makes preloaded.c set a handler of three arguments for SIGILL.
const INFORMED_ILLEGAL_VARIABLE: &str = "WCONTAINERS_INFORMED_ILLEGAL";
/// How long a child that ends at once may take before it is taken for one that runs a faulting instruction for ever,
/// and how often it is looked at until then.
const CHILD_LIMIT: Duration = Duration::from_secs(60);
const CHILD_POLL: Duration = Duration::from_millis(50);

/// This test's binary as the child `part`, with preloaded.c loaded before it when `preloaded`, and the variables.
fn child_command(part: &str, preloaded: bool, variables: &[(&str, &str)]) -> Command {
    let mut command = Command::new(std::env::current_exe().expect("this test's binary"));
    command
        .args(["--exact", CHILD_TEST, "--test-threads=1"])
        .env(CHILD, part)
        .envs(variables.iter().copied());
    if preloaded {
        command.env(PRELOAD, PRELOADED);
    }
    command
}

/// Runs the child `part` as [`child_command`] makes it, to its end.
fn child(part: &str, preloaded: bool, variables: &[(&str, &str)]) -> Output {
    child_command(part, preloaded, variables)
        .output()
        .expect("the child runs")
}

/// Runs the child `part` as [`child_command`] makes it, and gives how it ended; panics, having killed it, when it has
/// not ended within [`CHILD_LIMIT`].
fn child_status_within_limit(part: &str, variables: &[(&str, &str)]) -> ExitStatus {
    let mut running = child_command(part, true, variables)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("the child runs");
    let deadline = Instant::now() + CHILD_LIMIT;
    loop {
        if let Some(status) = running.try_wait().expect("the child is waited for") {
            return status;
        }
        if Instant::now() > deadline {
            running.kill().expect("the child is killed");
            running.wait().expect("the child is waited for");
            panic!("the child {part} did not end within {CHILD_LIMIT:?}");
        }
        std::thread::sleep(CHILD_POLL);
    }
}

/// In a child only: the signals, the deep handler or the rounding its variable names.
///
/// A run's handlers are installed by a thread prepared and dropped, which leaves them installed; then this thread,
/// never prepared, signals itself twice. A deep handler's child instead signals itself once while this thread is
/// prepared; a rounding child reads FPCR.
#[test]
fn a_child_s_signals() {
    let Ok(part) = std::env::var(CHILD) else {
        return;
    };
    let linux = DirectLinuxProcess;
    let myself = || (rustix::process::getpid(), rustix::thread::gettid());
    match part.as_str() {
        DEEP_HANDLER => {
            let thread = linux.prepare_run_thread().expect("this thread is prepared");
            let (process, thread_id) = myself();
            linux
                .tgkill(process, thread_id, Signal::BUS)
                .expect("this thread is signalled");
            drop(thread);
            return;
        }
        ROUNDING => {
            assert_eq!(linux.read_fpcr() & ROUNDING_MODE, ROUNDING_MODE);
            return;
        }
        _ => {}
    }
    let signal = match part.as_str() {
        DEFAULT_ACTION | IGNORED_ACTION | THREE_ARGUMENTS => Signal::ILL,
        IGNORED_FAULT => Signal::WINCH,
        NO_STOP_HANDLER => RUN_STOP_SIGNAL,
        FAULT_IN_A_HANDLER => Signal::SEGV,
        _ => Signal::TRAP,
    };
    let no_core = Rlimit {
        current: Some(0),
        maximum: Some(0),
    };
    setrlimit(Resource::Core, no_core).expect("no core file");
    std::thread::scope(|scope| {
        scope
            .spawn(|| linux.prepare_run_thread().map(drop))
            .join()
            .expect("the thread ends")
            .expect("the thread is prepared");
    });
    for _ in 0..SIGNALS {
        let (process, thread_id) = myself();
        linux
            .tgkill(process, thread_id, signal)
            .expect("this thread is signalled");
    }
}

/// A process whose undefined-instruction signal did the default before a run's handler ends at it, as the default does.
///
/// [signal(7)](https://man7.org/linux/man-pages/man7/signal.7.html): SIGILL, Core.
#[test]
fn an_earlier_default_action_is_given_back() {
    assert_eq!(
        child(DEFAULT_ACTION, false, &[]).status.signal(),
        Some(Signal::ILL.as_raw())
    );
}

/// A process that ignored the undefined-instruction signal before a run's handler goes on ignoring it, each time,
/// and holds it ignored at its end, which preloaded.c reads.
#[test]
fn an_earlier_ignored_signal_stays_ignored() {
    let output = child(IGNORED_ACTION, true, &[(IGNORE_ILLEGAL_VARIABLE, "1")]);
    assert!(output.status.success(), "{output:?}");
}

/// A process that ignored the undefined-instruction signal before a run's handler ends at an undefined instruction,
/// as it would have without a run's handler.
///
/// Linux delivers a fault an instruction raises whose signal is ignored with its action made the default
/// (`force_sig_info_to_task`, [kernel/signal.c](https://github.com/torvalds/linux/blob/master/kernel/signal.c)), and
/// SIGILL's default ends the process ([signal(7)](https://man7.org/linux/man-pages/man7/signal.7.html)).
#[test]
fn an_undefined_instruction_ends_a_process_that_ignored_it() {
    let status = child_status_within_limit(IGNORED_FAULT, &[(IGNORE_ILLEGAL_VARIABLE, "1")]);
    assert_eq!(status.signal(), Some(Signal::ILL.as_raw()), "{status:?}");
}

/// A handler of three arguments this process had for the undefined-instruction signal before a run's is called with
/// the information and context the kernel gave: the signal, sent by this process to itself with tgkill.
#[test]
fn an_earlier_handler_of_three_arguments_is_given_the_signal_s_information() {
    let output = child(THREE_ARGUMENTS, true, &[(INFORMED_ILLEGAL_VARIABLE, "1")]);
    assert_eq!(output.status.code(), Some(INFORMED_EXIT), "{output:?}");
}

/// A handler of one argument this process had for the breakpoint signal before a run's is called.
#[test]
fn an_earlier_handler_of_one_argument_is_called() {
    let status = child(ONE_ARGUMENT, true, &[]).status;
    assert_eq!(status.code(), Some(ONE_ARGUMENT_EXIT));
}

/// A stop that comes to a thread never prepared, in a process with no handler of its own for it before a run's, does
/// nothing, each time: the stop is this crate's, never given back to the default, which would end the process.
#[test]
fn a_stop_with_no_handler_before_does_nothing() {
    assert!(child(NO_STOP_HANDLER, false, &[]).status.success());
}

/// A fault inside an earlier handler of a fault is delivered to it again, never fatal for being blocked.
///
/// A run's handler of a fault defers nothing (`SA_NODEFER`, [sigaction(2)](https://man7.org/linux/man-pages/man2/sigaction.2.html)).
#[test]
fn a_fault_in_an_earlier_handler_of_a_fault_reaches_it_again() {
    let status = child(FAULT_IN_A_HANDLER, true, &[]).status;
    assert_eq!(status.code(), Some(FAULTED_TWICE_EXIT));
}

/// On a prepared thread, an earlier handler's signal stack holds eight frames, and a handler using seven returns.
///
/// Each frame of AT_MINSIGSTKSZ bytes, the whole in pages.
#[test]
fn a_prepared_thread_s_signal_stack_holds_eight_frames() {
    let output = child(DEEP_HANDLER, true, &[]);
    assert!(output.status.success(), "{output:?}");
    // The test harness writes the child test's name on the line before its result, so the handler's words follow it.
    let text = String::from_utf8_lossy(&output.stdout);
    let sizes: Vec<usize> = text
        .lines()
        .find_map(|line| line.split_once(STACK_LINE).map(|(_, sizes)| sizes))
        .expect("the handler's line")
        .split(' ')
        .map(|number| number.parse().expect("a number"))
        .collect();
    let frame = rustix::param::linux_minsigstksz();
    let stack = (RUN_SIGNAL_FRAMES * frame).next_multiple_of(rustix::param::page_size());
    assert_eq!(sizes, [stack, frame]);
}

/// FPCR reads as the thread has it: rounding toward zero where a library set it so before main.
///
/// A new thread takes the rounding from the one that made it.
#[test]
fn reads_the_rounding_a_library_set() {
    let output = child(ROUNDING, true, &[(ROUND_TOWARD_ZERO_VARIABLE, "1")]);
    assert!(output.status.success(), "{output:?}");
}
