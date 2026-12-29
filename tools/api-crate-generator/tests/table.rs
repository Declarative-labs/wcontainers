//! Whether each field of the table both glues are written from is held to something outside it: table.txt names each with what holds it.
//!
//! The table is src/api.rs, written by hand, and what src/metadata.rs reads of Microsoft's metadata. What both glues have from it is one and the
//! same, so that a wrong value of a field is right between them: a field that table.txt does not name, or names no test of, fails here.

use std::collections::BTreeSet;
use std::path::Path;

/// Each field, and each list, of the table, with what a wrong value of it fails: the file says how it is read.
const HELD: &str = include_str!("table.txt");
const TABLE: [&str; 2] = [include_str!("../src/metadata.rs"), include_str!("../src/api.rs")];

/// Returns each field of a structure of `text`, each case of an enumeration, or each of its fields, and each list: `Owner.field`, `Owner.Case.field`, `LIST`.
fn fields(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut within: Vec<String> = Vec::new();
    for line in text.lines().filter(|line| !line.trim_start().starts_with("//")) {
        let item = line.trim_start();
        let depth = (line.len() - item.len()) / 4;
        if depth == 0 {
            within = item.strip_prefix("pub struct ").or_else(|| item.strip_prefix("pub enum ")).and_then(|name| name.strip_suffix(" {")).into_iter().map(str::to_string).collect();
            found.extend(item.strip_prefix("pub const ").and_then(|list| list.split_once(": ")).filter(|(_, ty)| ty.starts_with(['&', '[']) && ty.contains('[')).map(|(name, _)| name.to_string()));
            continue;
        }
        if within.is_empty() || !item.starts_with(|first: char| first.is_alphabetic()) {
            continue;
        }
        within.truncate(depth);
        // (`name: type`, or a case: alone, of a value `Case(..)`, or of named fields on its line or below it.)
        let of = |name: &str| [within.join("."), name.trim_start_matches("pub ").to_string()].join(".");
        if let Some((case, fields)) = item.split_once(" { ") {
            found.extend(fields.trim_end_matches(" },").split(", ").filter_map(|field| field.split_once(": ")).map(|(name, _)| of(&[case, name].join("."))));
        } else if let Some(case) = item.strip_suffix(" {") {
            within.push(case.to_string());
        } else {
            found.push(of(item.split([':', '(', ',']).next().unwrap_or(item)));
        }
    }
    found
}

/// Returns the text of every file below `folder` of the generator.
fn texts(folder: &str) -> String {
    let mut folders = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join(folder)];
    let mut text = String::new();
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).expect("a folder").flatten() {
            if entry.path().is_dir() {
                folders.push(entry.path());
            } else {
                text += &std::fs::read_to_string(entry.path()).unwrap_or_default();
            }
        }
    }
    text
}

/// Returns what is wrong of `held`, which names `fields`: `tests` is the text of every test there is, and `source` the generator's own.
fn wrong(held: &str, fields: &[String], tests: &str, source: &str) -> Vec<String> {
    let lines: Vec<(&str, &str)> = held.lines().filter(|line| !line.starts_with('#') && !line.is_empty()).filter_map(|line| line.split_once(' ')).collect();
    let named: BTreeSet<&str> = lines.iter().map(|(field, _)| *field).collect();
    let there: BTreeSet<&str> = fields.iter().map(String::as_str).collect();
    let mut wrong: Vec<String> = there.difference(&named).map(|field| format!("{field} is held by nothing")).chain(named.difference(&there).map(|field| format!("{field} is no field"))).collect();
    for (field, by) in lines {
        let is_so = match by.split_once(' ') {
            Some(("by", test)) => tests.contains(&format!("fn {test}(")),
            Some(("refused", words)) => source.contains(words),
            Some(("compiled", _)) => true,
            // (Why a line is there, and what a crate is of, are said to who reads them, and reach no program.)
            _ => by == "read" && ["why", "summary"].iter().any(|name| field.ends_with(name)),
        };
        if !is_so {
            wrong.push(format!("{field}: {by} is not so"));
        }
    }
    wrong
}

#[test]
fn each_field_of_the_table_is_held_to_something_outside_it() {
    let fields: Vec<String> = TABLE.iter().flat_map(|text| fields(text)).collect();
    assert_eq!(wrong(HELD, &fields, &["src", "templates", "harness", "tests"].map(texts).concat(), &texts("src")), Vec::<String>::new());
}

/// Checks that each form of field is found, and that one of which nothing is said, one that is none, and one of which what is said is not so are told.
#[test]
fn a_field_held_by_nothing_is_told() {
    let text = "/// It.\npub struct A {\n    /// One: it.\n    pub one: u32,\n    pub why: u8,\n}\n\nimpl A {\n    pub two: u32,\n}\n\npub enum B {\n    Alone,\n    Of(u32),\n    Here { first: u8, second: Option<(u8, u8)> },\n    Below {\n        /// It.\n        third: u8,\n    },\n    Last,\n}\npub const LIST: &[u8] = &[];\npub const ARRAY: [u8; 1] = [1];\npub const TEXT: &str = \"\";\nconst OWN: &[u8] = &[];\npub const ONE: u8 = 1;\n";
    let fields = fields(text);
    assert_eq!(fields, ["A.one", "A.why", "B.Alone", "B.Of", "B.Here.first", "B.Here.second", "B.Below.third", "B.Last", "LIST", "ARRAY"]);
    let held = "# F.\nA.one by a_test\nA.why read\nB.Alone refused \"no such\"\nB.Of compiled no other is of it\nB.Here.first by a_test\nB.Here.second by a_test\nB.Below.third by a_test\nB.Last by a_test\nLIST by a_test\nARRAY by a_test\n";
    let told = |from: &str, to: &str| wrong(&held.replacen(from, to, 1), &fields, "fn a_test() {}", "\"no such\"");
    assert_eq!(told("", ""), Vec::<String>::new());
    assert_eq!(told("B.Last by a_test\n", ""), ["B.Last is held by nothing"]);
    assert_eq!(told("B.Last by", "B.Lost by"), ["B.Last is held by nothing", "B.Lost is no field"]);
    assert_eq!(told("LIST by a_test", "LIST by another"), ["LIST: by another is not so"]);
    assert_eq!(told("\"no such\"", "\"none\""), ["B.Alone: refused \"none\" is not so"]);
    assert_eq!(told("A.one by a_test", "A.one read"), ["A.one: read is not so"]);
}
