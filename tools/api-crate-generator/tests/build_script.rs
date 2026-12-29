//! What the script that builds a direct crate's C tests (harness/documented/build.rs) tells cargo and the C compiler, on a machine with zig's Windows
//! headers and on one without.
//!
//! The script is compiled with a stand-in for the `cc` crate, which writes down what each build is told, and is run in a crate's folder made up here.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The stand-in for `cc`, of the functions the script calls.
const CC: &str = r#"
use std::{ffi::OsStr, path::Path};
pub struct Build(Vec<String>);
impl Build {
    pub fn new() -> Build { Build(Vec::new()) }
    fn told(&mut self, what: &str, with: &OsStr) -> &mut Build { self.0.push(format!("{what}={}", with.display())); self }
    pub fn flag(&mut self, flag: impl AsRef<OsStr>) -> &mut Build { self.told("flag", flag.as_ref()) }
    pub fn flags<Flag: AsRef<OsStr>>(&mut self, flags: impl IntoIterator<Item = Flag>) -> &mut Build { flags.into_iter().for_each(|flag| drop(self.flag(flag))); self }
    pub fn include(&mut self, folder: impl AsRef<Path>) -> &mut Build { self.told("include", folder.as_ref().as_os_str()) }
    pub fn file(&mut self, file: impl AsRef<Path>) -> &mut Build { self.told("file", file.as_ref().as_os_str()) }
    pub fn files<File: AsRef<Path>>(&mut self, files: impl IntoIterator<Item = File>) -> &mut Build { files.into_iter().for_each(|file| drop(self.file(file))); self }
    pub fn opt_level(&mut self, level: u32) -> &mut Build { self.told("level", OsStr::new(&level.to_string())) }
    pub fn cargo_metadata(&mut self, is_told: bool) -> &mut Build { self.told("metadata", OsStr::new(&is_told.to_string())) }
    pub fn compile(&self, archive: &str) { println!("cc {archive}: {}", self.0.join(" ")); }
    pub fn try_expand(&self) -> Result<Vec<u8>, String> {
        println!("cc expands: {}", self.0.join(" "));
        if std::env::var_os("REFUSED").is_some() { Err("no such header".to_string()) } else { Ok(b"typedef int INT;".to_vec()) }
    }
}
"#;

/// A crate's folder made up here, with the script compiled for it.
struct MadeUp {
    folder: PathBuf,
}

impl MadeUp {
    /// Makes the folder `name` with the script, compiled with the feature of the C tests or without.
    fn new(name: &str, has_the_feature: bool) -> MadeUp {
        let folder = std::env::temp_dir().join(format!("gac-build-script-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(folder.join("bin")).expect("a folder");
        std::fs::create_dir_all(folder.join("out")).expect("a folder");
        let made = MadeUp { folder };
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("harness/documented/build.rs");
        made.write("cc.rs", CC);
        made.compile(&["--crate-type", "rlib", "--crate-name", "cc", "cc.rs"]);
        let feature: &[&str] = if has_the_feature { &["--cfg", "feature=\"c-caller\""] } else { &[] };
        made.compile(&[&["--crate-name", "script", "--extern", "cc=libcc.rlib", script.to_str().expect("a path")], feature].concat());
        made
    }

    fn compile(&self, arguments: &[&str]) {
        let status = Command::new("rustc").current_dir(&self.folder).args(["--edition", "2024", "--cap-lints", "allow"]).args(arguments).status();
        assert!(status.is_ok_and(|status| status.success()), "{arguments:?}");
    }

    fn write(&self, file: &str, text: &str) {
        let path = self.folder.join(file);
        std::fs::create_dir_all(path.parent().expect("a folder")).and_then(|()| std::fs::write(&path, text)).expect("a file");
    }

    /// Puts a `zig` on the path that tells its library is this folder's.
    fn with_zig(self) -> MadeUp {
        self.write("bin/zig", &format!("#!/bin/sh\n[ \"$1\" = env ] && printf '.{{\\n    .zig_exe = \"no\",\\n    .lib_dir = \"%s\",\\n}}\\n' '{}'\n", self.folder.display()));
        let runs = std::os::unix::fs::PermissionsExt::from_mode(0o755);
        std::fs::set_permissions(self.folder.join("bin/zig"), runs).expect("a file that runs");
        self
    }

    /// Returns what the script says, a line each, this folder's path left out.
    fn says(&self, variables: &[(&str, &str)]) -> Vec<String> {
        let ran = Command::new(self.folder.join("script")).current_dir(&self.folder).env_clear().env("PATH", self.folder.join("bin")).env("OUT_DIR", self.folder.join("out")).envs(variables.iter().copied()).output().expect("the script runs");
        assert!(ran.status.success(), "{ran:?}");
        String::from_utf8(ran.stdout).expect("a text").replace(self.folder.to_str().expect("a path"), "HERE").lines().map(str::to_string).collect()
    }
}

impl Drop for MadeUp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

const SCRIPT_CHANGED: &str = "cargo:rerun-if-changed=build.rs";
/// The C of the COM crate that every API's is compiled with.
const SHARED: &str = "../../../component-object-model/implementation/direct/tests/documented";
const HEADERS: &str = "libc/include/any-windows-any/d3d11.h";
/// How the C against the headers is compiled: they are looked in last, after the empty ones.
const AGAINST_THE_HEADERS: &str = "flag=-std=gnu11 include=../../../component-object-model/implementation/direct/tests/documented include=HERE/out/left_empty flag=-idirafter flag=HERE/libc/include/any-windows-any";
const DOCUMENTED: &str = "file=tests/documented/documented.c file=tests/documented/signatures.c";
/// How any C is compiled: a warning of the headers' is none of ours, and cargo is told where the archives are by the script itself.
const PLAIN: &str = "flag=-w level=1 metadata=false";
const SANITIZED: &str = "flag=-fsanitize=address flag=-fno-data-sections flag=-fno-function-sections flag=-fno-sanitize-address-globals-dead-stripping flag=-fno-omit-frame-pointer flag=-fno-sanitize=undefined";
const NO_HEADERS: &str = "cargo::error=the Windows headers of zig are needed: run inside `nix develop`";

/// Returns what the script says last where it built the archives `archives`: how they are linked, and what it is to run again for.
fn linked(archives: &[&str]) -> Vec<String> {
    let archives = archives.iter().map(|archive| format!("cargo:rustc-link-arg-tests=HERE/out/lib{archive}.a"));
    let libraries = ["-lpthread", "-lgcc", "-lc"].map(|library| format!("cargo:rustc-link-arg-tests={library}"));
    let files = ["tests/c_caller/caller.c", "tests/exact/exact.c", "tests/descriptors/descriptors.c"];
    let of_callers = files.iter().filter(|_| archives.len() > 1).map(|file| format!("cargo:rerun-if-changed={file}")).collect::<Vec<_>>();
    let changed = ["tests/documented/documented.c", "tests/documented/signatures.c", SHARED].map(|file| format!("cargo:rerun-if-changed={file}"));
    let variables = ["STAND_INS_ASAN", "CC", "CFLAGS"].map(|variable| format!("cargo:rerun-if-env-changed={variable}"));
    archives.chain(libraries).chain(of_callers).chain(changed).chain(variables).collect()
}

#[test]
fn without_the_feature_no_c_is_built() {
    assert_eq!(MadeUp::new("plain", false).with_zig().says(&[]), [SCRIPT_CHANGED]);
}

#[test]
fn the_c_is_built_against_the_headers_and_their_text_kept() {
    let made = MadeUp::new("built", true).with_zig();
    made.write(HEADERS, "");
    let expected = [
        SCRIPT_CHANGED.to_string(),
        format!("cc expands: {PLAIN} {AGAINST_THE_HEADERS} flag=-dD flag=-P file={SHARED}/declared.c"),
        format!("cc direct_documented_tests: {PLAIN} {AGAINST_THE_HEADERS} {DOCUMENTED}"),
    ];
    assert_eq!(made.says(&[]), [&expected[..], &linked(&["direct_documented_tests"])].concat());
    assert_eq!(std::fs::read_to_string(made.folder.join("out/headers.txt")).ok().as_deref(), Some("typedef int INT;"));
    // The headers no name used here is in are there, and empty.
    let mut empty: Vec<String> = std::fs::read_dir(made.folder.join("out/left_empty")).expect("a folder").map(|file| file.expect("a file")).filter(|file| file.metadata().is_ok_and(|of| of.len() == 0)).map(|file| file.file_name().display().to_string()).collect();
    empty.sort();
    assert_eq!(empty, ["d3d10_1.h", "d3d10_1shader.h", "d3d10effect.h", "d3d10misc.h", "d3d10shader.h", "oaidl.h", "ocidl.h"]);
}

#[test]
fn the_c_callers_a_crate_has_are_one_archive() {
    let made = MadeUp::new("callers", true).with_zig();
    for file in [HEADERS, "tests/c_caller/caller.c", "tests/exact/exact.c", "tests/descriptors/descriptors.c"] {
        made.write(file, "");
    }
    let said = made.says(&[("STAND_INS_ASAN", "1")]);
    let callers = format!("cc direct_c_tests: {PLAIN} {SANITIZED} file=tests/c_caller/caller.c file=tests/exact/exact.c file=tests/descriptors/descriptors.c flag=-std=c11 flag=-D_POSIX_C_SOURCE=200809L");
    assert_eq!(said[..2], [SCRIPT_CHANGED.to_string(), callers]);
    assert_eq!(said[3], format!("cc direct_documented_tests: {PLAIN} {SANITIZED} {AGAINST_THE_HEADERS} {DOCUMENTED}"));
    assert_eq!(said[4..], linked(&["direct_c_tests", "direct_documented_tests"]));
}

#[test]
fn a_machine_without_the_headers_is_told_what_is_needed() {
    let without_zig = MadeUp::new("no-zig", true);
    without_zig.write(HEADERS, "");
    assert_eq!(without_zig.says(&[]), [SCRIPT_CHANGED, NO_HEADERS]);
    assert_eq!(MadeUp::new("no-headers", true).with_zig().says(&[]), [SCRIPT_CHANGED, NO_HEADERS]);
}

#[test]
fn a_text_not_read_or_kept_ends_the_build() {
    let made = MadeUp::new("refused", true).with_zig();
    made.write(HEADERS, "");
    let ends = |variables: &[(&str, &str)]| made.says(variables).split_off(1);
    let error = ends(&[("REFUSED", "1")]);
    assert_eq!(error[1..], [format!("cargo::error={SHARED}/declared.c: no such header")]);
    // A folder in the place of the text, then a file in the place of the folder.
    let _ = std::fs::remove_file(made.folder.join("out/headers.txt"));
    std::fs::create_dir_all(made.folder.join("out/headers.txt")).expect("a folder");
    let error = ends(&[]);
    assert!(error.len() == 2 && error[1].starts_with(&format!("cargo::error={SHARED}/declared.c: ")), "{error:?}");
    std::fs::remove_dir_all(made.folder.join("out/left_empty")).expect("the folder there was");
    made.write("out/left_empty", "");
    let error = ends(&[]);
    assert!(error.len() == 1 && error[0].starts_with("cargo::error=HERE/out/left_empty: "), "{error:?}");
}
