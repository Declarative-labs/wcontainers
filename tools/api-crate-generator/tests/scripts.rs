//! The harness scripts' own guards, each tripped: run-harness.sh, check-output.sh and check-khronos.sh are run over
//! stand-in tools (a
//! `cargo`, the programs it would build, and what else the scripts call that is not the system's), which pass unless the
//! variable FAKE_BREAK names the one step to break. Every run with nothing broken ends with status 0; every run with one
//! step broken ends with status 1 and names that step, whatever the other steps did.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The folder of the generator (this package), where the scripts are.
fn generator() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

/// A new empty folder of this test's own.
fn work(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("scripts").join(name);
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("a work folder");
    folder
}

/// Writes `text` to `path`, a program when `program`.
fn write(path: &Path, text: &str, program: bool) {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("the file's folder");
    }
    std::fs::write(path, text).expect("the file written");
    if program {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o755)).expect("the file made a program");
    }
}

/// Runs `script` of the generator's folder with `arguments` in `folder`, the stand-in tools in `tools` first on the path
/// and FAKE_BREAK set to `broken`: its status and what it printed.
fn run(script: &str, arguments: &[&str], folder: &Path, tools: &Path, broken: &str, extra: &[(&str, &str)]) -> (i32, String) {
    let path = format!("{}:{}", tools.display(), std::env::var("PATH").unwrap_or_default());
    let output = Command::new("bash")
        .arg(generator().join(script))
        .args(arguments)
        .current_dir(folder)
        .env("PATH", path)
        .env("FAKE_BREAK", broken)
        .env("FAKE_TOOLS", tools)
        .envs(extra.iter().copied())
        .env_remove("LINTER")
        .env_remove("FUZZ_RUNS")
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .expect("bash runs the script");
    let text = String::from_utf8_lossy(&output.stdout).to_string() + &String::from_utf8_lossy(&output.stderr);
    (output.status.code().unwrap_or(-1), text)
}

/// The stand-in `cargo` of run-harness.sh: each test binary lists one test, which passes; the fuzz build names the
/// stand-in fuzz program.
const HARNESS_CARGO: &str = r#"#!/usr/bin/env bash
all=" $* "
case $all in
    *" --list "*) [ "$FAKE_BREAK" = none-listed ] || echo "the_test: test"; exit 0 ;;
    *" --message-format=json "*) [ "$FAKE_BREAK" = no-fuzz-binary ] || echo "{\"executable\":\"$FAKE_TOOLS/fuzz-0\"}"; exit 0 ;;
    *" --no-run "*" --target "*|*" --target "*" --no-run "*) [ "$FAKE_BREAK" = asan-build ] && { echo "error: the build"; exit 101; }; echo "Finished"; exit 0 ;;
    *" --no-run "*) echo "Finished"; exit 0 ;;
    *" --test measure "*) [ "$FAKE_BREAK" = measure ] && { echo "test measure ... FAILED"; echo "test result: FAILED. 0 passed; 1 failed"; exit 101; }; echo "test result: ok"; exit 0 ;;
    *" --exact "*) [ "$FAKE_BREAK" = test ] && { echo "test the_test ... FAILED"; exit 101; }; echo "test the_test ... ok"; exit 0 ;;
esac
echo "the stand-in cargo was not given these arguments: $*"; exit 2
"#;

/// The stand-in fuzz program of run-harness.sh.
const FUZZ: &str = "#!/usr/bin/env bash\n[ \"$FAKE_BREAK\" = fuzz ] && exit 1\necho \"FUZZ calls done\"\n";

/// The stand-in `taskset`: runs the program it is given.
const TASKSET: &str = "#!/usr/bin/env bash\nshift 2\nexec \"$@\"\n";

/// The stand-in `nm`: no symbols.
const NM: &str = "#!/usr/bin/env bash\nexit 0\n";

/// The steps of run-harness.sh, every one.
const HARNESS_STEPS: [&str; 5] = ["tests", "attacks", "asan", "fuzz", "measure"];

/// What run-harness.sh runs with every step over the stand-ins: the five test binaries' one test each, in the default
/// and the small-table build and under AddressSanitizer (5 x 3), the one fuzz run FUZZ_RUNS names by default, and the
/// measure.
const HARNESS_RUNS: usize = 5 * 3 + 1 + 1;

/// run-harness.sh over the stand-ins with `broken` broken: its status and what it printed.
fn harness(broken: &str) -> (i32, String) {
    let folder = work(&format!("harness-{broken}"));
    let tools = folder.join("tools");
    write(&tools.join("cargo"), HARNESS_CARGO, true);
    write(&tools.join("fuzz-0"), FUZZ, true);
    write(&tools.join("taskset"), TASKSET, true);
    write(&tools.join("nm"), NM, true);
    let build = folder.join("build");
    std::fs::create_dir_all(&build).expect("the build folder");
    // (The target folder, which cargo's first build would make.)
    let target = folder.join("target");
    std::fs::create_dir_all(&target).expect("the target folder");
    let mut arguments = vec![build.to_str().expect("a path of UTF-8"), target.to_str().expect("a path of UTF-8")];
    arguments.extend(HARNESS_STEPS);
    run("run-harness.sh", &arguments, &build, &tools, broken, &[])
}

/// With nothing broken, every run is made and the script ends with status 0.
#[test]
fn run_harness_holds_with_nothing_broken() {
    let (status, text) = harness("nothing");
    assert!(text.contains(&format!("run-harness: {HARNESS_RUNS} runs, 0 failed")), "{text}");
    assert_eq!(status, 0, "{text}");
}

/// Each step broken alone fails the script, naming that step.
#[test]
fn run_harness_fails_on_each_step_broken() {
    for (broken, named) in [
        ("none-listed", "FAILED: no test of the harness ran"),
        ("test", "FAILED: attack_c the_test"),
        ("asan-build", "FAILED: the asan build"),
        ("no-fuzz-binary", "FAILED: the fuzz build made no binary"),
        ("fuzz", "FAILED: fuzz liar-correct:1:100000"),
        ("measure", "FAILED: measure"),
    ] {
        let (status, text) = harness(broken);
        assert!(text.contains(named), "{broken}: {text}");
        assert_eq!(status, 1, "{broken}: {text}");
    }
}

/// The stand-in `cargo` of check-output.sh. The generator's build writes the stand-in generator first, so that a broken
/// build leaves a program the later steps can run (as an earlier build would).
const OUTPUT_CARGO: &str = r#"#!/usr/bin/env bash
all=" $* "
case $all in
    *" build "*)
        mkdir -p "$CARGO_TARGET_DIR/release"; cp "$FAKE_TOOLS/generator" "$CARGO_TARGET_DIR/release/api-crate-generator"
        [ "$FAKE_BREAK" = generator-build ] && { echo "error: the build"; exit 101; }; exit 0 ;;
    *" --test windows "*) [ "$FAKE_BREAK" = generator-tests ] && { echo "test census ... FAILED"; exit 101; }; echo "test result: ok"; exit 0 ;;
    *" check "*) [ "$FAKE_BREAK" = check ] && { echo "error: the check"; exit 101; }; exit 0 ;;
    *" clippy "*) [ "$FAKE_BREAK" = clippy ] && { echo "error: clippy"; exit 101; }; exit 0 ;;
    *" test "*) [ "$FAKE_BREAK" = direct-tests ] && { echo "test the_test ... FAILED"; exit 101; }; echo "test result: ok"; exit 0 ;;
esac
echo "the stand-in cargo was not given these arguments: $*"; exit 2
"#;

/// The stand-in generator: `generate <metadata> <set> <folder>` writes one direct crate into the folder, then fails where
/// FAKE_BREAK names that run (first or second), or writes a file naming its folder where FAKE_BREAK is `differ`.
const GENERATOR: &str = r#"#!/usr/bin/env bash
out=$4
mkdir -p "$out/crates/fake-api/implementation/direct"
echo 'name = "wcontainers-fake-api-direct"' > "$out/crates/fake-api/implementation/direct/Cargo.toml"
echo '// the trait' > "$out/crates/fake-api/interface.rs"
[ "$FAKE_BREAK" = differ ] && echo "// $out" > "$out/crates/fake-api/written.rs"
echo "CRATE fake-api"
case $out in
    */first) [ "$FAKE_BREAK" = first-generate ] && exit 1 ;;
    */second) [ "$FAKE_BREAK" = second-generate ] && exit 1 ;;
esac
exit 0
"#;

/// The stand-in fetch-metadata.sh: the path of the metadata, which nothing reads.
const FETCH_METADATA: &str = "#!/usr/bin/env bash\necho \"$1/Windows.Win32.winmd\"\n";

/// check-output.sh over the stand-ins, run from a stand-in repository, with `broken` broken: its status and what it
/// printed.
fn output(broken: &str) -> (i32, String) {
    let folder = work(&format!("output-{broken}"));
    let tools = folder.join("tools");
    write(&tools.join("cargo"), OUTPUT_CARGO, true);
    write(&tools.join("generator"), GENERATOR, true);
    let repository = folder.join("repository");
    write(&repository.join("tools").join("api-crate-generator").join("fetch-metadata.sh"), FETCH_METADATA, true);
    write(&repository.join("Cargo.toml"), "[workspace.package]\nedition = \"2024\"\n\n[workspace.lints.rust]\nunsafe_code = \"forbid\"\n\n", false);
    write(&repository.join("Cargo.lock"), "version = 4\n", false);
    write(&repository.join(".cargo").join("config.toml"), "", false);
    write(&repository.join("rust-toolchain.toml"), "", false);
    for crate_folder in ["volatile-bytes", "volatile-bytes/implementation/pointer", "byte-sink", "byte-source"] {
        write(&repository.join("crates").join(crate_folder).join("Cargo.toml"), "[package]\n", false);
    }
    let out = folder.join("work");
    run("check-output.sh", &["direct3d-11-slice", out.to_str().expect("a path of UTF-8")], &repository, &tools, broken, &[])
}

/// With nothing broken, the script ends with status 0.
#[test]
fn check_output_holds_with_nothing_broken() {
    let (status, text) = output("nothing");
    assert!(text.contains("IDENTICAL: the two runs wrote the same files"), "{text}");
    assert!(text.contains("check-output status 0"), "{text}");
    assert_eq!(status, 0, "{text}");
}

/// Each step broken alone fails the script at its end, naming that step.
#[test]
fn check_output_fails_on_each_step_broken() {
    for (broken, named) in [
        ("generator-build", "build status 101"),
        ("generator-tests", "test status 101"),
        ("first-generate", "first status 1"),
        ("second-generate", "second status 1"),
        ("differ", "DIFFERENT: the two runs differ"),
        ("check", "check status 101"),
        ("clippy", "clippy status 101"),
        ("direct-tests", "test status 101"),
    ] {
        let (status, text) = output(broken);
        assert!(text.contains(named), "{broken}: {text}");
        assert!(text.contains("check-output status 1"), "{broken}: {text}");
        assert_eq!(status, 1, "{broken}: {text}");
    }
}

/// The stand-in `cargo` of check-khronos.sh. The generator's build writes the stand-in generator first (as in
/// OUTPUT_CARGO). Each step broken prints what cargo prints for it, which the script's filter of that step shows.
const KHRONOS_CARGO: &str = r#"#!/usr/bin/env bash
all=" $* "
case $all in
    *" build "*)
        mkdir -p "$CARGO_TARGET_DIR/release"; cp "$FAKE_TOOLS/generator" "$CARGO_TARGET_DIR/release/api-crate-generator"
        [ "$FAKE_BREAK" = generator-build ] && { echo "error: the build"; exit 101; }; exit 0 ;;
    *" test "*" --bins "*) [ "$FAKE_BREAK" = generator-tests ] && { echo "test registry ... FAILED"; exit 101; }; echo "test result: ok"; exit 0 ;;
    *" check "*" wasm32-unknown-unknown "*) [ "$FAKE_BREAK" = wasm32-check ] && { echo "error: the check"; exit 101; }; exit 0 ;;
    *" check "*) [ "$FAKE_BREAK" = check ] && { echo "error: the check"; exit 101; }; exit 0 ;;
    *" clippy "*" wasm32-unknown-unknown "*) [ "$FAKE_BREAK" = wasm32-clippy ] && { echo "error: clippy"; exit 101; }; exit 0 ;;
    *" clippy "*) [ "$FAKE_BREAK" = clippy ] && { echo "error: clippy"; exit 101; }; exit 0 ;;
    *" test "*" --target "*) [ "$FAKE_BREAK" = asan ] && { echo "test the_test ... FAILED"; exit 101; }; echo "test result: ok"; exit 0 ;;
    *" test "*) [ "$FAKE_BREAK" = test ] && { echo "test the_test ... FAILED"; exit 101; }; echo "test result: ok"; exit 0 ;;
esac
echo "the stand-in cargo was not given these arguments: $*"; exit 2
"#;

/// The stand-in generator of check-khronos.sh: `khronos <registries...> <folder>` writes the two crates into the folder,
/// then fails where FAKE_BREAK names that run (first or second), or writes a file naming its folder where FAKE_BREAK is
/// `differ`.
const KHRONOS_GENERATOR: &str = r#"#!/usr/bin/env bash
out=${!#}
mkdir -p "$out/crates/egl" "$out/crates/opengl-es"
echo '// the trait' > "$out/crates/egl/interface.rs"
echo '// the trait' > "$out/crates/opengl-es/interface.rs"
[ "$FAKE_BREAK" = differ ] && echo "// $out" > "$out/crates/opengl-es/written.rs"
case $out in
    */first) [ "$FAKE_BREAK" = first-generate ] && exit 1 ;;
    */second) [ "$FAKE_BREAK" = second-generate ] && exit 1 ;;
esac
exit 0
"#;

/// The stand-in `nix`: the two store paths `nix build` prints, or none where FAKE_BREAK is `nix`.
const NIX: &str = "#!/usr/bin/env bash\n[ \"$FAKE_BREAK\" = nix ] && exit 1\necho /stand-in/mesa\necho /stand-in/libglvnd\n";

/// The stand-in fetch-registries.sh: the three registries' paths, which only the stand-in generator is given.
const FETCH_REGISTRIES: &str = "#!/usr/bin/env bash\n[ \"$FAKE_BREAK\" = registries ] && exit 1\nfor name in gl.xml egl.xml gl_angle_ext.xml; do echo \"$1/$name\"; done\n";

/// check-khronos.sh over the stand-ins, run from a stand-in repository, with `broken` broken: its status and what it
/// printed.
fn khronos(broken: &str) -> (i32, String) {
    let folder = work(&format!("khronos-{broken}"));
    let tools = folder.join("tools");
    write(&tools.join("cargo"), KHRONOS_CARGO, true);
    write(&tools.join("generator"), KHRONOS_GENERATOR, true);
    write(&tools.join("nix"), NIX, true);
    let repository = folder.join("repository");
    write(&repository.join("tools").join("api-crate-generator").join("fetch-registries.sh"), FETCH_REGISTRIES, true);
    let out = folder.join("work");
    run("check-khronos.sh", &[out.to_str().expect("a path of UTF-8")], &repository, &tools, broken, &[])
}

/// With nothing broken, the script ends with status 0.
#[test]
fn check_khronos_holds_with_nothing_broken() {
    let (status, text) = khronos("nothing");
    assert!(text.contains("IDENTICAL: the two runs wrote the same files"), "{text}");
    assert!(text.contains("check-khronos status 0"), "{text}");
    assert_eq!(status, 0, "{text}");
}

/// Each step broken alone fails the script, naming that step: at its end, or at once where nothing after it can run.
#[test]
fn check_khronos_fails_on_each_step_broken() {
    for (broken, named, at_end) in [
        ("registries", "registries: failed", false),
        ("generator-build", "generator build status 101", true),
        ("generator-tests", "generator test status 101", true),
        ("first-generate", "first status 1", true),
        ("second-generate", "second status 1", true),
        ("differ", "DIFFERENT: the two runs differ", true),
        ("check", "\ncheck status 101", true),
        ("wasm32-check", "wasm32 check status 101", true),
        ("clippy", "\nclippy status 101", true),
        ("wasm32-clippy", "wasm32 clippy status 101", true),
        ("nix", "EGL: nix built no Mesa and libglvnd", true),
        ("test", "\ntest status 101", true),
        ("asan", "asan status 101", true),
    ] {
        let (status, text) = khronos(broken);
        assert!(text.contains(named), "{broken}: {text}");
        assert_eq!(text.contains("check-khronos status 1"), at_end, "{broken}: {text}");
        assert_eq!(status, 1, "{broken}: {text}");
    }
}
