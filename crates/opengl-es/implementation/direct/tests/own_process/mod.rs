// Written by tools/api-crate-generator from Khronos's gl.xml (and ANGLE's gl_angle_ext.xml for ANGLE's extensions), pinned in src/khronos/write.rs. Do not edit.
//! One test of this test binary run alone in a process of its own: the test binary run again, told to run that test
//! alone, with a variable that tells the test what to do there.

use std::io::Read as _;
use std::os::unix::process::CommandExt as _;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How often a running process is looked at.
const POLL: Duration = Duration::from_millis(10);

/// The variable every process `held_alone` starts is given, naming its test: such a process starts no other, so that
/// no process starts processes without end.
const STARTED: &str = "WCONTAINERS_OWN_PROCESS";

/// Runs the test `test` of this test binary alone in a process of its own, with each variable of `variables` set to
/// its value.
///
/// The process leads a process group of its own; one still running at `limit` is ended with every process of that
/// group (what went wrong then names the milliseconds after the start at which the end was decided). What the process
/// printed, where it ended successfully and printed `mark` (which the test prints once what
/// it ran held: a name no test has runs nothing and prints no mark); otherwise what went wrong, with what it printed.
/// In a process `held_alone` started, nothing is started.
pub fn held_alone(test: &str, variables: &[(&str, &str)], mark: &str, limit: Duration) -> Result<String, String> {
    if std::env::var_os(STARTED).is_some() {
        return Err(format!("{test}: a test's own process starts no other"));
    }
    let binary = std::env::current_exe().map_err(|error| format!("{test}: the test binary: {error}"))?;
    let mut child = Command::new(&binary)
        .args(["--exact", test, "--nocapture", "--test-threads=1"])
        .envs(variables.iter().copied())
        .env(STARTED, test)
        .process_group(0)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("{test}: its process does not start: {error}"))?;
    let drain = |pipe: Option<Box<dyn std::io::Read + Send>>| {
        std::thread::spawn(move || {
            let mut text = Vec::new();
            if let Some(mut pipe) = pipe {
                let _ = pipe.read_to_end(&mut text);
            }
            String::from_utf8_lossy(&text).to_string()
        })
    };
    let out = drain(child.stdout.take().map(|pipe| Box::new(pipe) as Box<dyn std::io::Read + Send>));
    let err = drain(child.stderr.take().map(|pipe| Box::new(pipe) as Box<dyn std::io::Read + Send>));
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|error| format!("{test}: its process is not waited for: {error}"))? {
            break Ok(status);
        }
        let elapsed = start.elapsed();
        if elapsed > limit {
            // The group the process leads (its id is the group's): the process and every process it started.
            let _ = Command::new("kill").args(["-KILL", "--", &format!("-{}", child.id())]).status();
            let _ = child.wait();
            break Err(elapsed);
        }
        std::thread::sleep(POLL);
    };
    let text = out.join().unwrap_or_default() + &err.join().unwrap_or_default();
    match status {
        Err(ended) => Err(format!("{test}: no end within {limit:?}, its process group ended at {} ms: {text}", ended.as_millis())),
        Ok(status) if !status.success() => Err(format!("{test}: its process failed ({status}): {text}")),
        Ok(_) if !text.contains(mark) => Err(format!("{test}: its process did not print {mark:?}: {text}")),
        Ok(_) => Ok(text),
    }
}

/// `held_alone`, whose failure fails the test that asks: what the process printed.
///
/// # Panics
///
/// With what went wrong, where the process did not hold.
pub fn held(test: &str, variables: &[(&str, &str)], mark: &str, limit: Duration) -> String {
    held_alone(test, variables, mark, limit).unwrap_or_else(|problem| panic!("{problem}"))
}

/// Whether this process is the one `held_alone` started for the test `test`.
pub fn started_for(test: &str) -> bool {
    std::env::var_os(STARTED).is_some_and(|started| started == test)
}

#[cfg(test)]
mod tests {
    use super::{Command, Duration, Instant, held, held_alone, started_for};

    /// The variable naming what `a_child` does in the process the tests below make.
    const WAY: &str = "WCONTAINERS_OWN_PROCESS_WAY";

    /// What `a_child` prints once its run held.
    const MARK: &str = "OWN PROCESS HELD";

    /// The name the test harness gives the test `name` of this module: the module's path without the crate's name.
    fn named(name: &str) -> String {
        let path = module_path!();
        format!("{}::{name}", path.split_once("::").map_or(path, |(_, inner)| inner))
    }

    /// A limit none of the runs below comes near but the hang.
    const LONG: Duration = Duration::from_secs(60);

    /// The hang's limit.
    const SHORT: Duration = Duration::from_secs(2);

    /// How long after its limit a hang's test may end: the group ended, the process waited for and its output read.
    const ENDING: Duration = Duration::from_secs(1);

    /// How long after its limit the end of a hang may be decided: the time between two looks at the process (POLL)
    /// and the time the looking thread waits to run on a busy machine.
    const DECIDED: Duration = Duration::from_millis(200);

    /// How long the process the hang's process starts sleeps (the hang's process waits for it): longer than any end of the
    /// hang's test where both are ended at its limit.
    const ASLEEP: Duration = Duration::from_secs(40);

    /// What WAY names, in the process the tests below make; where it names nothing, nothing.
    #[test]
    fn a_child() {
        let Ok(way) = std::env::var(WAY) else { return };
        match way.as_str() {
            "holds" => println!("{MARK}"),
            "fails after its mark" => {
                println!("{MARK}");
                panic!("failed after printing its mark");
            }
            // (Ended at once, so that what it printed holds no summary of a test run.)
            "fails" => std::process::exit(3),
            // Asked for its own test and for another (a name no test has, so that a runner that started it would end at
            // once): neither is started.
            "starts another" => {
                for asked in [named("a_child"), named("no_test_has_this_name")] {
                    match held_alone(&asked, &[(WAY, "holds")], MARK, LONG) {
                        Err(problem) if problem.contains("starts no other") => {}
                        other => panic!("a test's own process started {asked}: {other:?}"),
                    }
                }
                println!("{MARK}");
            }
            "is started for" => {
                assert!(started_for(&named("a_child")) && !started_for(&named("a_run_that_prints_its_mark_holds")), "started for a_child alone");
                println!("{MARK}");
            }
            // (A process of the group that ends only when killed: it ignores the request to end, SIGTERM.)
            "hangs" => {
                let mut started = Command::new("sh").args(["-c", &format!("trap '' TERM; sleep {}", ASLEEP.as_secs())]).spawn().expect("a process of the group starts");
                println!("STARTED {}", started.id());
                let _ = started.wait();
            }
            other => panic!("no way {other}"),
        }
    }

    /// A test whose name holds `a_child`'s: where WAY is set, it says it ran.
    #[test]
    fn a_child_named_alike() {
        if std::env::var_os(WAY).is_some() {
            println!("ALIKE RAN");
        }
    }

    /// A run that ends successfully and prints its mark holds, with what it printed; it runs its test alone, not the
    /// test whose name holds its name.
    #[test]
    fn a_run_that_prints_its_mark_holds() {
        let held = held_alone(&named("a_child"), &[(WAY, "holds")], MARK, LONG);
        assert!(held.as_ref().is_ok_and(|text| text.contains(MARK) && !text.contains("ALIKE RAN")), "{held:?}");
    }

    /// A name no test has (as a typo would give): its process runs no test and ends successfully, printing no mark; that
    /// does not hold.
    #[test]
    fn a_name_no_test_has_does_not_hold() {
        let held = held_alone(&named("no_test_has_this_name"), &[(WAY, "holds")], MARK, LONG);
        assert!(held.as_ref().is_err_and(|problem| problem.contains("did not print")), "{held:?}");
    }

    /// A test's own process starts no other: there, `held_alone` starts nothing, for its own test or another, and says so.
    #[test]
    fn a_process_of_its_own_starts_no_other() {
        let held = held_alone(&named("a_child"), &[(WAY, "starts another")], MARK, LONG);
        assert!(held.is_ok(), "{held:?}");
    }

    /// The process `held_alone` starts is started for its test, and for no other; this one, for none.
    #[test]
    fn a_process_is_started_for_its_test_alone() {
        assert!(!started_for(&named("a_child")), "the test binary's own process is started for no test");
        let held = held_alone(&named("a_child"), &[(WAY, "is started for")], MARK, LONG);
        assert!(held.is_ok(), "{held:?}");
    }

    /// A run that prints its mark and then fails does not hold.
    #[test]
    fn a_failure_after_the_mark_does_not_hold() {
        let held = held_alone(&named("a_child"), &[(WAY, "fails after its mark")], MARK, LONG);
        assert!(held.as_ref().is_err_and(|problem| problem.contains("its process failed")), "{held:?}");
    }

    /// A run still going at its limit is ended with the process it started: the end is decided at its limit, within
    /// DECIDED of it, and the test ends within ENDING of it, well before either process would have ended by itself (the
    /// process it started holds the output open while it lives).
    #[test]
    fn a_hang_is_ended_at_its_limit_with_every_process_it_started() {
        let start = Instant::now();
        let held = held_alone(&named("a_child"), &[(WAY, "hangs")], MARK, SHORT);
        let took = start.elapsed();
        let problem = held.err().unwrap_or_default();
        let decided: u128 = problem.split(" ended at ").nth(1).and_then(|rest| rest.split(' ').next()).and_then(|ms| ms.parse().ok()).unwrap_or(u128::MAX);
        assert!(problem.contains("no end within"), "{problem}");
        assert!(decided >= SHORT.as_millis() && decided < (SHORT + DECIDED).as_millis(), "the end decided at {decided} ms, not at the limit {SHORT:?}: {problem}");
        assert!(took >= SHORT && took < SHORT + ENDING, "the hang ended after {took:?}, not at its limit {SHORT:?}");
    }

    /// `held` gives what a process that held printed, and fails the test that asks where the process failed.
    #[test]
    fn held_fails_where_the_process_failed() {
        assert!(held(&named("a_child"), &[(WAY, "holds")], MARK, LONG).contains(MARK), "what the process printed");
        let failed = std::panic::catch_unwind(|| held(&named("a_child"), &[(WAY, "fails")], MARK, LONG));
        let message = failed.err().and_then(|payload| payload.downcast_ref::<String>().cloned()).unwrap_or_default();
        assert!(message.contains("its process failed (exit status: 3)"), "{message:?}");
    }
}
