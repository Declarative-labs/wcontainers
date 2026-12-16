//! Runs a test's body in a process of its own, so that a walk that never ends, overflows its stack or runs out of
//! memory fails that test by name instead of ending the whole test binary.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// The variable naming the test whose body a process runs.
const BODY_OF: &str = "GAC_TEST_BODY_OF";

/// Seconds a body may run before it counts as never ending.
const LIMIT_SECONDS: u64 = 30;

/// Milliseconds between two looks at the process.
const POLL_MILLISECONDS: u64 = 20;

/// Kibibytes of address space the process may hold, so that a walk that grows without end stops at once.
const MEMORY_KIBIBYTES: u64 = 4 * 1024 * 1024;

/// The line of the test harness when the one test it ran passed.
const ONE_PASSED: &str = "test result: ok. 1 passed;";

/// Runs `body` in a new process of this test binary that runs only the test `name` of the module `module` (each as
/// `module_path!()` and the function's name give them); fails unless that process runs that one test and it passes
/// within the time and memory limits. In that process, `body` itself runs.
pub fn run(module: &str, name: &str, body: impl FnOnce()) {
    // The harness names a test by its path without the crate's name.
    let path = module.split_once("::").map_or(String::new(), |(_, inside)| format!("{inside}::")) + name;
    if std::env::var(BODY_OF).is_ok_and(|of| of == path) {
        body();
        return;
    }
    let binary = std::env::current_exe().expect("the path of this test binary");
    let mut child = Command::new("sh")
        .args(["-c", &format!("ulimit -v {MEMORY_KIBIBYTES} && exec \"$0\" \"$@\""), &binary.to_string_lossy(), &path, "--exact", "--include-ignored", "--test-threads=1"])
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
