//! The check that every table entry is a function and that no written implementation body panics.
//!
//! It runs on every set written, from the files written. A method the glue does not carry is refused (src/glue.rs
//! `refusal`), never left null for C to jump to address 0, and never answered by `unimplemented!` for safe code to
//! reach.

use std::path::{Path, PathBuf};

use crate::cheader::LINE_COMMENT_START;
use crate::rust_types::NONE_TEXT;
use crate::tree::{CRATES_FOLDER, DIRECT_FOLDER, IMPLEMENTATIONS_FOLDER, RECORDER_FOLDER, TESTS_FOLDER};

/// What a generated implementation's body may not hold: each panics when reached.
const PANICS: [&str; 4] = ["unimplemented!(", "todo!(", "panic!(", "unreachable!("];

/// A Rust file's extension.
const RUST_FILE: &str = ".rs";

/// The end of the name of a file of tests only.
const TESTS_FILE: &str = "_tests.rs";

/// What a written table field the glue left null holds.
const ABSENT_VALUE: &str = "Absent";
/// What separates a written field's name from its value.
pub(crate) const FIELD_SEPARATOR: &str = ": ";
/// What ends a written field.
const FIELD_END: char = ',';
/// What starts a written constant.
const CONSTANT_START: &str = "pub const ";
/// What a constant that is a function table holds after its name.
const TABLE_TYPE: &str = "Table = &";
/// What separates the findings of a failed check, and the failures of a failed generation: one to a line.
pub(crate) const FINDING_SEPARATOR: &str = "\n";
/// What ends a written constant's value.
const VALUE_END: &str = "};";

/// The implementations whose bodies are checked: the glue and the recorder.
///
/// The hostile implementation panics on purpose (its lies), and tests assert.
const CHECKED: [&str; 2] = [DIRECT_FOLDER, RECORDER_FOLDER];

/// Returns the value of a line that is one written field, or of its last field; none for any other line.
fn field_value(line: &str) -> Option<&str> {
    line.strip_suffix(FIELD_END)?.rsplit_once(FIELD_SEPARATOR).map(|(_, value)| value)
}

/// Returns the findings in a file's text: each a null entry or a panicking body.
fn findings_in(name: &str, text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut in_table = false;
    for (number, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with(LINE_COMMENT_START) {
            continue;
        }
        for panic in PANICS {
            if trimmed.contains(panic) {
                found.push(format!("PANIC BODY {name}:{}: {trimmed}", number + 1));
            }
        }
        let value = field_value(trimmed);
        if value == Some(ABSENT_VALUE) {
            found.push(format!("NULL ENTRY {name}:{}: {trimmed}", number + 1));
        }
        // A table's constant: every field a function, none `None`.
        if trimmed.starts_with(CONSTANT_START) && trimmed.contains(TABLE_TYPE) {
            in_table = true;
        } else if in_table && trimmed.starts_with(VALUE_END) {
            in_table = false;
        } else if in_table && value == Some(NONE_TEXT) {
            found.push(format!("NULL ENTRY {name}:{}: {trimmed}", number + 1));
        }
    }
    found
}

fn rust_files(folder: &Path, into: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = path.file_name().and_then(|n| n.to_str());
        if path.is_dir() {
            if name != Some(TESTS_FOLDER) {
                rust_files(&path, into);
            }
        } else if name.is_some_and(|name| name.ends_with(RUST_FILE) && !name.ends_with(TESTS_FILE)) {
            into.push(path);
        }
    }
}

/// Checks every direct and recorder crate written under `out`, and the generator's own failures.
///
/// The failures are what it could not write without a null entry or a panic. It returns the report's lines, or the
/// findings as the failure.
pub fn check(out: &Path, failures: &[String]) -> Result<String, String> {
    let mut files = Vec::new();
    let crates = out.join(CRATES_FOLDER);
    for entry in std::fs::read_dir(&crates).map_err(|error| format!("{}: {error}", crates.display()))?.flatten() {
        for implementation in CHECKED {
            rust_files(&entry.path().join(IMPLEMENTATIONS_FOLDER).join(implementation), &mut files);
        }
    }
    files.sort();
    let mut found: Vec<String> = failures.to_vec();
    for file in &files {
        let text = std::fs::read_to_string(file).map_err(|error| format!("{}: {error}", file.display()))?;
        let name = file.strip_prefix(out).unwrap_or(file).display().to_string();
        found.extend(findings_in(&name, &text));
    }
    if found.is_empty() {
        Ok(format!("COMPLETE: {} files of the direct and recorder crates; null entries 0, panicking bodies 0\n", files.len()))
    } else {
        Err(format!("COMPLETE FAILED: {} findings\n{}\n", found.len(), found.join(FINDING_SEPARATOR)))
    }
}

#[cfg(test)]
mod tests {
    use super::{check, findings_in};

    #[test]
    fn a_null_entry_fails() {
        let table = "impl<V: Device> Tables<V> {\n    pub const DEVICE: &'static DeviceTable = &DeviceTable {\n        unknown: unknown_table::<V>(),\n        device_get_private_data: None,\n    };\n}\n";
        assert_eq!(findings_in(crate::gallium_glue::SERVE_RUST_FILE, table), ["NULL ENTRY serve.rs:4: device_get_private_data: None,"]);
        assert_eq!(findings_in("abi.rs", "pub struct DeviceTable {\n    pub device_get_private_data: Absent,\n}\n"), ["NULL ENTRY abi.rs:2: pub device_get_private_data: Absent,"]);
    }

    /// Checks that only a field's own value decides, and that of a line of several fields only the last one's does.
    #[test]
    fn a_fields_own_value_decides() {
        let table = "    pub const DEVICE: &'static DeviceTable = &DeviceTable {\n        a: Some(a_refused), b: None,\n        c: None, d: Some(d_refused),\n        e: NoneLeft,\n        j: IsNone,\n        f: Option::None,\n        g: None ,\n        h:None,\n        i: None\n    };\n";
        assert_eq!(findings_in(crate::gallium_glue::SERVE_RUST_FILE, table), ["NULL ENTRY serve.rs:2: a: Some(a_refused), b: None,"]);
        let absent = "pub struct T {\n    pub a: AbsentLike,\n    pub z: NotAbsent,\n    pub b: u8, c: Absent,\n    pub d: Absent\n    pub e: Absent;\n}\n";
        assert_eq!(findings_in("abi.rs", absent), ["NULL ENTRY abi.rs:4: pub b: u8, c: Absent,"]);
        // An absent field inside a table is a null entry too, found once.
        let absent_in_table = "    pub const DEVICE: &'static DeviceTable = &DeviceTable {\n        x: Absent,\n    };\n";
        assert_eq!(findings_in(crate::gallium_glue::SERVE_RUST_FILE, absent_in_table), ["NULL ENTRY serve.rs:2: x: Absent,"]);
    }

    #[test]
    fn a_panicking_body_fails() {
        let body = "    fn get_crypto_type(&self) -> Guid {\n        unimplemented!(\"not glued\")\n    }\n";
        assert_eq!(findings_in("call.rs", body), ["PANIC BODY call.rs:2: unimplemented!(\"not glued\")"]);
        assert_eq!(
            findings_in("call.rs", "        todo!()\n        panic!(\"x\")\n        unreachable!()\n"),
            ["PANIC BODY call.rs:1: todo!()", "PANIC BODY call.rs:2: panic!(\"x\")", "PANIC BODY call.rs:3: unreachable!()"]
        );
    }

    /// Checks that a `None` is a null entry only inside a table's public constant.
    ///
    /// A public constant of another type, or a table that is no public constant, holds none.
    #[test]
    fn refused_entries_and_none_outside_a_table_pass() {
        let text = "    pub const DEVICE: &'static DeviceTable = &DeviceTable {\n        device_get_private_data: device_get_private_data_refused,\n    };\n    let x = Foo { a: None, };\n    // unimplemented!( in a comment\n    Foo {\n        b: None,\n    }\n";
        assert_eq!(findings_in(crate::gallium_glue::SERVE_RUST_FILE, text), Vec::<String>::new());
        let other_constant = "    pub const COUNT: usize = 1;\n    let y = Foo {\n        c: None,\n    };\n";
        assert_eq!(findings_in(crate::gallium_glue::SERVE_RUST_FILE, other_constant), Vec::<String>::new());
        let no_constant = "    let table: &'static DeviceTable = &DeviceTable {\n        d: None,\n    };\n";
        assert_eq!(findings_in(crate::gallium_glue::SERVE_RUST_FILE, no_constant), Vec::<String>::new());
    }

    /// Checks that the check names each finding of a written file by its path, after the generator's own failures.
    ///
    /// It reads each direct and recorder crate's file, in its folders too, but never a test file or a test folder, and
    /// never another implementation (the hostile one panics on purpose).
    #[test]
    fn a_written_files_finding_fails_named_by_its_path() {
        let out = std::env::temp_dir().join(format!("gac-complete-{}-{:?}", std::process::id(), std::thread::current().id()));
        let implementations = out.join("crates/made/implementation");
        for folder in ["direct/inner", "direct/tests", crate::tree::RECORDER_FOLDER, crate::tree::HOSTILE_FOLDER] {
            std::fs::create_dir_all(implementations.join(folder)).expect("a made-up crate");
        }
        let panics = "fn f() {\n    todo!()\n}\n";
        for file in ["direct/serve.rs", "direct/serve_tests.rs", "direct/inner/deep.rs", "direct/tests/run.rs", "recorder/lib.rs", "hostile/lib.rs"] {
            std::fs::write(implementations.join(file), panics).expect("written");
        }
        let answer = check(&out, &["MADE UP".to_string()]);
        let _ = std::fs::remove_dir_all(&out);
        let found = |file: &str| format!("PANIC BODY crates/made/implementation/{file}:2: todo!()");
        assert_eq!(
            answer,
            Err(format!("COMPLETE FAILED: 4 findings\nMADE UP\n{}\n{}\n{}\n", found("direct/inner/deep.rs"), found("direct/serve.rs"), found("recorder/lib.rs")))
        );
    }
}
