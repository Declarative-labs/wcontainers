//! Runs a test's body in a process of its own.
//!
//! A walk that never ends, overflows its stack or runs out of memory then fails that test by name, instead of ending
//! the whole test binary.

use crate::names::PATH_SEPARATOR;
use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The variable naming the test whose body a process runs.
const BODY_OF: &str = "GAC_TEST_BODY_OF";

/// Seconds a body may run before it counts as never ending: far past what any takes on a machine other work shares.
const LIMIT_SECONDS: u64 = 20;

/// Milliseconds between two looks at the process.
const POLL_MILLISECONDS: u64 = 20;

/// Kibibytes of address space the process may hold, so that a walk that grows without end stops at once.
const MEMORY_KIBIBYTES: u64 = 4 * 1024 * 1024;

/// The line of the test harness when the one test it ran passed.
const ONE_PASSED: &str = "test result: ok. 1 passed;";

/// The shell that sets the memory limit, then runs the binary in its place (`$0` the binary, `$@` its arguments).
const SHELL: [&str; 2] = ["sh", "-c"];

/// The harness's arguments that run the one test named before them, ignored or not, alone.
const ONLY_THAT_TEST: [&str; 3] = ["--exact", "--include-ignored", "--test-threads=1"];

/// Runs `body` in a new process of this test binary.
///
/// That process runs only the test `name` of the module `module`, each as `module_path!()` and the function's name
/// give them, and there `body` itself runs. This fails unless that one test runs and passes within 20 s and 4 GiB of
/// address space.
pub fn run(module: &str, name: &str, body: impl FnOnce()) {
    // The harness names a test by its path without the crate's name.
    let path = module.split_once(PATH_SEPARATOR).map_or(String::new(), |(_, inside)| format!("{inside}{PATH_SEPARATOR}")) + name;
    if std::env::var(BODY_OF).is_ok_and(|of| of == path) {
        body();
        return;
    }
    let binary = std::env::current_exe().expect("the path of this test binary");
    let script = format!("ulimit -v {MEMORY_KIBIBYTES} && exec \"$0\" \"$@\"");
    let mut child = Command::new(SHELL[0])
        .args([SHELL[1], &script, &binary.to_string_lossy(), &path])
        .args(ONLY_THAT_TEST)
        .env(BODY_OF, &path)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("a process of this test binary");
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().expect("the state of the test's process") {
            break status;
        }
        if start.elapsed() > Duration::from_secs(LIMIT_SECONDS) {
            let _ = child.kill();
            let _ = child.wait();
            panic!("{path}: its process did not end within {LIMIT_SECONDS} s");
        }
        std::thread::sleep(Duration::from_millis(POLL_MILLISECONDS));
    };
    let mut said = String::new();
    if let Some(mut out) = child.stdout.take() {
        let _ = out.read_to_string(&mut said);
    }
    if let Some(mut err) = child.stderr.take() {
        let _ = err.read_to_string(&mut said);
    }
    assert!(status.success() && said.contains(ONE_PASSED), "{path} in its own process: {status}\n{said}");
}

/// Tests of `run`: a body fails its test whenever it does not end, pass and say so within the limits.
#[cfg(test)]
mod checks {
    use std::io::Write;
    use std::panic::{AssertUnwindSafe, catch_unwind};
    use std::time::{Duration, Instant};

    use super::{ONE_PASSED, POLL_MILLISECONDS, run};

    /// The time limit as `run` documents it, stated here apart from the constant it reads, which this test checks.
    const DOCUMENTED_LIMIT_SECONDS: u64 = 20;

    /// Seconds after the limit within which a never-ending body has failed: starting and stopping a process takes longer the
    /// more the machine has to do, and only a run that never fails waits them all.
    const GRACE_SECONDS: u64 = 120;

    /// Bytes a body asks for beyond the address-space limit (8 GiB, twice the limit).
    const BEYOND_THE_LIMIT_BYTES: usize = 8 << 30;

    /// Returns the message the call failed with; fails when the call does not fail.
    fn failure(call: impl FnOnce()) -> String {
        let failed = catch_unwind(AssertUnwindSafe(call)).expect_err("the call fails");
        failed.downcast_ref::<String>().cloned().unwrap_or_default()
    }

    /// Checks that a body that never ends fails at the limit, not before it and not long after it.
    ///
    /// The run is watched from another thread, so that a run that waits too long fails this test by name too; the body
    /// ends once the process that started it is gone, so that no process is left behind.
    #[test]
    fn a_body_that_never_ends_fails_at_the_limit() {
        let (sender, receiver) = std::sync::mpsc::channel();
        let start = Instant::now();
        std::thread::spawn(move || {
            let message = failure(|| {
                run(module_path!(), "a_body_that_never_ends_fails_at_the_limit", || {
                    let parent = std::os::unix::process::parent_id();
                    while std::os::unix::process::parent_id() == parent {
                        std::thread::sleep(Duration::from_millis(POLL_MILLISECONDS));
                    }
                });
            });
            let _ = sender.send(message);
        });
        let message = receiver.recv_timeout(Duration::from_secs(DOCUMENTED_LIMIT_SECONDS + GRACE_SECONDS)).expect("the run fails within the limit and the grace");
        assert!(message.ends_with(&format!("its process did not end within {DOCUMENTED_LIMIT_SECONDS} s")), "{message}");
        assert!(start.elapsed() >= Duration::from_secs(DOCUMENTED_LIMIT_SECONDS), "it failed after only {:?}", start.elapsed());
    }

    /// Checks that a name that is no test fails, though its process ends well, since no test passed.
    #[test]
    fn a_name_that_is_no_test_fails() {
        let message = failure(|| run(module_path!(), "no_test_has_this_name", || {}));
        assert!(message.contains("no_test_has_this_name in its own process: exit status: 0"), "{message}");
    }

    /// Checks that a process that ends badly fails, though it wrote the harness's line of one test passed.
    #[test]
    fn a_process_that_ends_badly_fails() {
        let message = failure(|| {
            run(module_path!(), "a_process_that_ends_badly_fails", || {
                let _ = std::io::stdout().write_all(ONE_PASSED.as_bytes());
                std::process::exit(1)
            });
        });
        assert!(message.contains("a_process_that_ends_badly_fails in its own process: exit status: 1"), "{message}");
    }

    /// Checks that a body asking for more memory than the limit fails.
    #[test]
    fn a_body_beyond_the_memory_limit_fails() {
        let message = failure(|| run(module_path!(), "a_body_beyond_the_memory_limit_fails", || drop(std::hint::black_box(vec![0_u8; BEYOND_THE_LIMIT_BYTES]))));
        assert!(message.contains(&format!("memory allocation of {BEYOND_THE_LIMIT_BYTES} bytes failed")), "{message}");
    }
}
