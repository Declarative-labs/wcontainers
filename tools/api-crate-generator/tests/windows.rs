//! The generator's commands over Microsoft's Win32 metadata, each run on the pinned metadata: the census of the
//! graphics namespaces is compared with reports/census.txt (its counts are the census the brief records: Direct3D11 92
//! interfaces and 521 methods, Dxgi 47 and 191, Direct3D12 101 and 389, Direct3D10 55 and 341), `generate` and
//! `once-check` each run to their end on the spike's slice of Direct3D 11 (both glues written), and `layout-check` on
//! Direct3D 11. The Direct3D 11 sets (the slice and the whole glue) are written as held: every file they write, by its
//! path and bytes, hashes to the line of reports/direct3d-11-written.txt, which holds the output whose crates' suites
//! were run (the slice's harness, the whole set's hostile tests and probes, the hostile set, every conformance run);
//! those crates are not in the repository yet, so their hash stands for them. The input comes from the environment, and
//! the test fails without it:
//!   WCONTAINERS_GENERATOR_METADATA  Windows.Win32.winmd, as fetch-metadata.sh fetches and checks it

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn metadata() -> PathBuf {
    PathBuf::from(std::env::var_os("WCONTAINERS_GENERATOR_METADATA").unwrap_or_else(|| panic!("WCONTAINERS_GENERATOR_METADATA names an input of this test (tests/windows.rs); it fails without it")))
}

fn run(arguments: &[&std::ffi::OsStr]) -> Output {
    let run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator")).args(arguments).output().expect("the generator runs");
    assert!(run.status.success(), "{arguments:?}: the generator failed: {}{}", String::from_utf8_lossy(&run.stdout), String::from_utf8_lossy(&run.stderr));
    run
}

fn work(name: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let _ = std::fs::remove_dir_all(&folder);
    folder
}

/// The census of the six graphics namespaces, as reviewed in reports/census.txt.
#[test]
fn census_as_reported() {
    let winmd = metadata();
    let namespaces = ["Windows.Win32.Graphics.Direct3D11", "Windows.Win32.Graphics.Dxgi", "Windows.Win32.Graphics.Dxgi.Common", "Windows.Win32.Graphics.Direct3D", "Windows.Win32.Graphics.Direct3D12", "Windows.Win32.Graphics.Direct3D10"];
    let mut arguments = vec![std::ffi::OsStr::new("census"), winmd.as_os_str()];
    arguments.extend(namespaces.iter().map(std::ffi::OsStr::new));
    let printed = String::from_utf8_lossy(&run(&arguments).stdout).to_string();
    let expected = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("reports").join("census.txt")).unwrap_or_default();
    assert!(printed == expected, "the census differs from reports/census.txt; it printed:\n{printed}");
}

/// `generate` on the slice, then `once-check` on what it wrote, and `layout-check` on Direct3D 11, each to its end.
#[test]
fn the_windows_commands_run() {
    let winmd = metadata();
    let written = work("windows-generated");
    let generated = run(&[std::ffi::OsStr::new("generate"), winmd.as_os_str(), std::ffi::OsStr::new("direct3d-11-slice"), written.as_os_str()]);
    assert!(written.join("crates").join("direct3d-11").join("interface.rs").is_file(), "generate wrote no interface.rs: {}", String::from_utf8_lossy(&generated.stdout));
    run(&[std::ffi::OsStr::new("once-check"), winmd.as_os_str(), written.as_os_str()]);
    let check = work("windows-layout").join("layout.c");
    std::fs::create_dir_all(check.parent().expect("a folder")).expect("the folder made");
    let laid = run(&[std::ffi::OsStr::new("layout-check"), winmd.as_os_str(), std::ffi::OsStr::new("direct3d-11"), check.as_os_str()]);
    assert!(String::from_utf8_lossy(&laid.stdout).starts_with("LAYOUT CHECK: "), "{}", String::from_utf8_lossy(&laid.stdout));
    assert!(check.is_file(), "layout-check wrote no C file");
}

/// The FNV-1a hash of every file under `folder`, each as its path relative to it, a zero byte, its bytes and a zero
/// byte, in the order of their paths; and how many files.
fn hashed(folder: &Path) -> (usize, u64) {
    let mut files = Vec::new();
    let mut pending = vec![folder.to_path_buf()];
    while let Some(at) = pending.pop() {
        for entry in std::fs::read_dir(&at).unwrap_or_else(|error| panic!("{}: {error}", at.display())) {
            let path = entry.expect("a folder entry").path();
            if path.is_dir() {
                pending.push(path);
            } else {
                files.push(path);
            }
        }
    }
    files.sort();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for file in &files {
        let relative = file.strip_prefix(folder).expect("under the folder").to_string_lossy().into_owned();
        let bytes = std::fs::read(file).expect("a written file");
        for byte in relative.bytes().chain([0]).chain(bytes).chain([0]) {
            hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
        }
    }
    (files.len(), hash)
}

/// Both Direct3D 11 sets written, each hashed to its held line.
#[test]
fn direct3d_11_written_as_held() {
    let winmd = metadata();
    let mut printed = String::new();
    for set in ["direct3d-11-slice", "direct3d-11-glue"] {
        let written = work(&format!("written-{set}"));
        run(&[std::ffi::OsStr::new("generate"), winmd.as_os_str(), std::ffi::OsStr::new(set), written.as_os_str()]);
        let (count, hash) = hashed(&written.join("crates"));
        printed.push_str(&format!("{set}: {count} files, FNV-1a {hash:016x}\n"));
        // The mapping rule it wrote is MAPPING.md as the repository holds it.
        let mapping = std::fs::read_to_string(written.join("MAPPING.md")).unwrap_or_default();
        let held = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("MAPPING.md")).unwrap_or_default();
        assert!(mapping == held, "{set}: the mapping rule written differs from MAPPING.md; it wrote:\n{mapping}");
    }
    let expected = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("reports").join("direct3d-11-written.txt")).unwrap_or_default();
    assert!(printed == expected, "the Direct3D 11 sets differ from reports/direct3d-11-written.txt; they hash to:\n{printed}");
}

/// The sets reports/direct3d-11-written.txt holds, in its order (each line's name before its colon): the sets the C
/// caller's tests below must check, each once.
fn held_sets() -> Vec<String> {
    let held = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("reports").join("direct3d-11-written.txt")).unwrap_or_default();
    held.lines().filter_map(|line| line.split(':').next()).map(str::to_string).collect()
}

/// The namespaces whose interfaces the Direct3D 11 sets serve (Direct3D 11, DXGI, d3dcommon).
const SERVED_NAMESPACES: [&str; 3] = ["Windows.Win32.Graphics.Direct3D11", "Windows.Win32.Graphics.Dxgi", "Windows.Win32.Graphics.Direct3D"];

/// The cases of each set's C caller, as its `CASES` names them: 192 for the slice and 635 for the whole glue.
const CASES_WRITTEN: [(&str, usize); 2] = [("direct3d-11-slice", 192), ("direct3d-11-glue", 635)];

/// The C caller's cases (the generator's `CASES` list, one a table entry) held to a reference that shares no code with
/// the generator: the metadata read here by windows-metadata's reader alone, and the interfaces the set's own trait
/// files name (each trait's "The header's `I...`" line). Every case is `Interface::Method` of a method the metadata
/// declares on that interface (its own, not its base's); every interface with a case has each of its methods a case,
/// once; and every interface a trait names that declares methods has cases.
#[test]
fn direct3d_11_c_caller_cases_are_the_metadata_methods() {
    let winmd = metadata();
    let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().expect("the metadata's path is text")).expect("the metadata reads");
    let mut declared: std::collections::BTreeMap<String, Vec<String>> = std::collections::BTreeMap::new();
    for def in index.types() {
        if def.category() == windows_metadata::reader::TypeCategory::Interface && SERVED_NAMESPACES.contains(&def.namespace()) {
            declared.insert(def.name().to_string(), def.methods().map(|method| method.name().to_string()).collect());
        }
    }
    assert_eq!(CASES_WRITTEN.iter().map(|(set, _)| (*set).to_string()).collect::<Vec<_>>(), held_sets(), "the sets checked are the sets held");
    for (set, count) in CASES_WRITTEN {
        let written = work(&format!("cases-{set}"));
        run(&[std::ffi::OsStr::new("generate"), winmd.as_os_str(), std::ffi::OsStr::new(set), written.as_os_str()]);
        let crates = written.join("crates");
        let mut served = std::collections::BTreeSet::new();
        for folder in std::fs::read_dir(&crates).expect("the crates written") {
            let text = std::fs::read_to_string(folder.expect("a crate's folder").path().join("interface.rs")).unwrap_or_default();
            let lines: Vec<&str> = text.lines().collect();
            for pair in lines.windows(2) {
                if pair[1].starts_with("pub trait ")
                    && let Some(name) = pair[0].strip_prefix("/// The header's `").and_then(|rest| rest.split('`').next())
                {
                    served.insert(name.to_string());
                }
            }
        }
        let lib = std::fs::read_to_string(crates.join("direct3d-11/implementation/direct/c-caller/lib.rs")).expect("the C caller's list");
        let listed = lib.split("pub const CASES").nth(1).and_then(|rest| rest.split("];").next()).expect("CASES");
        let mut cases: Vec<String> = listed.lines().filter_map(|line| line.trim().strip_prefix('"')?.strip_suffix("\",").map(str::to_string)).collect();
        assert_eq!(cases.len(), count, "{set}: the C caller's cases");
        let interfaces: std::collections::BTreeSet<String> = cases.iter().filter_map(|case| case.split("::").next()).map(str::to_string).collect();
        // (An interface declaring no method of its own, as ID3D11VertexShader, has no entry of its own to call.)
        let without_cases: Vec<&String> = served.iter().filter(|interface| declared.get(*interface).is_some_and(|methods| !methods.is_empty()) && !interfaces.contains(*interface)).collect();
        assert!(without_cases.is_empty(), "{set}: interfaces a trait names, declaring methods, with no case: {without_cases:?}");
        let mut expected: Vec<String> = interfaces
            .iter()
            .filter_map(|interface| declared.get(interface).map(|methods| methods.iter().map(move |method| format!("{interface}::{method}"))))
            .flatten()
            .collect();
        cases.sort();
        expected.sort();
        let missing: Vec<&String> = expected.iter().filter(|case| !cases.contains(case)).collect();
        let made_up: Vec<&String> = cases.iter().filter(|case| !expected.contains(case)).collect();
        assert!(missing.is_empty() && made_up.is_empty() && cases == expected, "{set}: cases the metadata declares and the C caller lacks {missing:?}; cases it has the metadata does not declare {made_up:?}");
    }
}

/// The exports each set's C caller calls, as its `EXPORT_NAMES` names them, by the libraries the set serves: Direct3D
/// 11's two (d3d11.dll) for the slice, whose DXGI serves no library, and d3d11.dll's two and dxgi.dll's six for the
/// whole glue (reports/census.txt).
const EXPORTS_WRITTEN: [(&str, &[&str], usize); 2] = [("direct3d-11-slice", &["d3d11.dll"], 2), ("direct3d-11-glue", &["d3d11.dll", "dxgi.dll"], 8)];

/// A name with its underscores left out, in lower case: how an export's field name (`d_3d11_create_device`) and the
/// metadata's function name (`D3D11CreateDevice`) are compared, with no rule of the generator's.
fn folded(name: &str) -> String {
    name.chars().filter(|letter| *letter != '_').flat_map(char::to_lowercase).collect()
}

/// The C caller's exports (the generator's `EXPORT_NAMES`) held to a reference that shares no code with the generator:
/// the metadata read here by windows-metadata's reader alone. The exports are, each once, exactly the functions of the
/// served namespaces that the metadata imports from a library the set serves.
#[test]
fn direct3d_11_c_caller_exports_are_the_metadata_functions() {
    let winmd = metadata();
    let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().expect("the metadata's path is text")).expect("the metadata reads");
    let mut imported: Vec<(String, String)> = Vec::new();
    for def in index.types() {
        if def.name() == "Apis" && SERVED_NAMESPACES.contains(&def.namespace()) {
            imported.extend(def.methods().filter_map(|function| Some((function.impl_map()?.import_scope().name().to_lowercase(), folded(function.name())))));
        }
    }
    assert_eq!(EXPORTS_WRITTEN.iter().map(|(set, _, _)| (*set).to_string()).collect::<Vec<_>>(), held_sets(), "the sets checked are the sets held");
    for (set, libraries, count) in EXPORTS_WRITTEN {
        let written = work(&format!("exports-{set}"));
        run(&[std::ffi::OsStr::new("generate"), winmd.as_os_str(), std::ffi::OsStr::new(set), written.as_os_str()]);
        let lib = std::fs::read_to_string(written.join("crates/direct3d-11/implementation/direct/c-caller/lib.rs")).expect("the C caller's list");
        let listed = lib.split("pub const EXPORT_NAMES").nth(1).and_then(|rest| rest.split("];").next()).expect("EXPORT_NAMES");
        let exports: Vec<String> = listed.lines().filter_map(|line| line.trim().strip_prefix('"')?.strip_suffix("\",").map(folded)).collect();
        let distinct: std::collections::BTreeSet<String> = exports.iter().cloned().collect();
        let expected: std::collections::BTreeSet<String> = imported.iter().filter(|(library, _)| libraries.contains(&library.as_str())).map(|(_, name)| name.clone()).collect();
        assert_eq!(exports.len(), count, "{set}: the C caller's exports {exports:?}");
        assert_eq!(distinct, expected, "{set}: the C caller's exports against the functions the metadata imports from {libraries:?}");
        assert_eq!(distinct.len(), exports.len(), "{set}: an export listed twice");
    }
}
