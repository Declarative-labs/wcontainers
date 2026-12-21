//! The generator's commands that no kept report covers answer by their own names (tests/written.rs runs the others).
//!
//! Each runs the built program on made-up files, so a command word it does not know would print the usage and fail.

use std::path::PathBuf;
use std::process::{Command, Output};

/// Returns a made-up folder for one test, empty.
fn folder(name: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("gac-commands-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).expect("the folder is made");
    folder
}

/// Runs the generator with `arguments`.
fn run(arguments: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_api-crate-generator")).args(arguments).output().expect("the generator runs")
}

/// Checks that `c-header` prints the census of a header that declares nothing.
#[test]
fn c_header_prints_an_empty_headers_census() {
    let folder = folder("c-header");
    let header = folder.join("empty.h");
    std::fs::write(&header, "").expect("the header is written");
    let output = run(&["c-header", header.to_str().expect("a path of text")]);
    std::fs::remove_dir_all(&folder).expect("the folder is removed");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let printed = String::from_utf8(output.stdout).expect("text");
    assert!(printed.starts_with("C HEADER: functions 0, structures 0, enumerations 0, defines 0\n"), "{printed}");
}

/// Checks that `gallium-layouts` fails when the test printed no count of the fields it agreed on.
#[test]
fn gallium_layouts_fails_without_the_tests_count() {
    let folder = folder("gallium-layouts");
    let empty = folder.join("empty.txt");
    std::fs::write(&empty, "").expect("the file is written");
    let empty = empty.to_str().expect("a path of text");
    let output = run(&["gallium-layouts", empty, empty]);
    std::fs::remove_dir_all(&folder).expect("the folder is removed");
    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).expect("text"),
        "FIELD LAYOUTS: 0 structures, 0 fields carried (0 offsets equal, 0 bit-field widths equal); PROBLEMS 1\n  the test printed None fields, 0 rows read\n"
    );
}

/// Checks that `generate` with a name of no set fails, naming every set it knows.
#[test]
#[ignore = "needs GAC_WINMD"]
fn generate_names_every_set_when_the_name_is_none() {
    let winmd = std::env::var("GAC_WINMD").expect("GAC_WINMD names the pinned metadata");
    let folder = folder("generate");
    let output = run(&["generate", &winmd, "made-up", folder.to_str().expect("a path of text")]);
    let written = std::fs::read_dir(&folder).map(|entries| entries.count()).unwrap_or_default();
    std::fs::remove_dir_all(&folder).expect("the folder is removed");
    assert!(!output.status.success());
    assert_eq!(
        String::from_utf8(output.stderr).expect("text"),
        "api-crate-generator: no API named made-up; known: direct3d-11, direct3d-11-glue, direct3d-12, direct3d-glue\n"
    );
    assert_eq!(written, 0);
}
