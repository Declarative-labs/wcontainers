// Written by tools/api-crate-generator from Khronos's gl.xml (and ANGLE's gl_angle_ext.xml for ANGLE's extensions), pinned in src/khronos/write.rs. Do not edit.
//! One test of this test binary run alone in a process of its own: the test binary run again, told to run that test
//! alone, with a variable that tells the test what to do there.

use std::io::Read as _;
use std::os::unix::process::CommandExt as _;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// How often a running process is looked at.
const POLL: Duration = Duration::from_millis(10);

/// The variable every process `held_alone` starts is given: such a process starts no other, so that no process starts
/// processes without end.
const STARTED: &str = "WCONTAINERS_OWN_PROCESS";

/// Runs the test `test` of this test binary alone in a process of its own, with each variable of `variables` set to
/// its value.
///
/// The process leads a process group of its own; one still running at `limit` is ended with every process of that
/// group. What the process printed, where it ended successfully and printed `mark` (which the test prints once what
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
            break Some(status);
        }
        if start.elapsed() > limit {
            // The group the process leads (its id is the group's): the process and every process it started.
            let _ = Command::new("kill").args(["-KILL", "--", &format!("-{}", child.id())]).status();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(POLL);
    };
    let text = out.join().unwrap_or_default() + &err.join().unwrap_or_default();
    match status {
        None => Err(format!("{test}: no end within {limit:?}, its process group ended: {text}")),
        Some(status) if !status.success() => Err(format!("{test}: its process failed ({status}): {text}")),
        Some(_) if !text.contains(mark) => Err(format!("{test}: its process did not print {mark:?}: {text}")),
        Some(_) => Ok(text),
    }
}

/// The variable naming what `a_child` does in the process the tests below make.
const WAY: &str = "WCONTAINERS_OWN_PROCESS_WAY";

/// What `a_child` prints once its run held.
const MARK: &str = "OWN PROCESS HELD";

/// The name the test harness gives `a_child`.
const CHILD: &str = "own_process::a_child";

/// A limit none of the runs below comes near but the hang.
const LONG: Duration = Duration::from_secs(60);

/// The hang's limit.
const SHORT: Duration = Duration::from_secs(2);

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
        "starts another" => match held_alone(CHILD, &[(WAY, "holds")], MARK, LONG) {
            Err(problem) if problem.contains("starts no other") => println!("{MARK}"),
            other => panic!("a test's own process started another: {other:?}"),
        },
        "hangs" => {
            let mut started = Command::new("sleep").arg(ASLEEP.as_secs().to_string()).spawn().expect("a process of the group starts");
            println!("STARTED {}", started.id());
            let _ = started.wait();
        }
        other => panic!("no way {other}"),
    }
}

/// A run that ends successfully and prints its mark holds.
#[test]
fn a_run_that_prints_its_mark_holds() {
    let held = held_alone(CHILD, &[(WAY, "holds")], MARK, LONG);
    assert!(held.is_ok(), "{held:?}");
}

/// A name no test has (as a typo would give): its process runs no test and ends successfully, printing no mark; that
/// does not hold.
#[test]
fn a_name_no_test_has_does_not_hold() {
    let held = held_alone("own_process::no_test_has_this_name", &[(WAY, "holds")], MARK, LONG);
    assert!(held.as_ref().is_err_and(|problem| problem.contains("did not print")), "{held:?}");
}

/// A test's own process starts no other: there, `held_alone` starts nothing and says so.
#[test]
fn a_process_of_its_own_starts_no_other() {
    let held = held_alone(CHILD, &[(WAY, "starts another")], MARK, LONG);
    assert!(held.is_ok(), "{held:?}");
}

/// A run that prints its mark and then fails does not hold.
#[test]
fn a_failure_after_the_mark_does_not_hold() {
    let held = held_alone(CHILD, &[(WAY, "fails after its mark")], MARK, LONG);
    assert!(held.as_ref().is_err_and(|problem| problem.contains("its process failed")), "{held:?}");
}

/// A run still going at its limit is ended with the process it started: the test ends well before either would have
/// ended by itself (the process it started holds the output open while it lives).
#[test]
fn a_hang_is_ended_with_every_process_it_started() {
    let start = Instant::now();
    let held = held_alone(CHILD, &[(WAY, "hangs")], MARK, SHORT);
    let took = start.elapsed();
    assert!(held.as_ref().is_err_and(|problem| problem.contains("no end within")), "{held:?}");
    assert!(took < ASLEEP / 2, "the hang ended after {took:?}, not near its limit {SHORT:?}");
}
