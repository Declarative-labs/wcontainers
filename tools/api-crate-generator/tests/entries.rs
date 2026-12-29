//! What the written crates say because of a documented fact: each line entries.txt names stands in the text it names, and none it rules out.
//!
//! It needs `GAC_WINMD` (the pinned metadata), `GAC_KHRONOS` (the pinned registries, one per line) and `GAC_TREE` (the
//! repository's root, whose bridge to Mesa's compiler is read), so it is ignored unless asked for (`--include-ignored`).

use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Stdio};

const FACTS: &str = include_str!("entries.txt");
/// The set of every Direct3D API with both glues.
const DIRECT3D: &str = "direct3d-glue";
/// The command that writes the assertions C's compiler checks the structures' layout by.
const LAYOUT_CHECK: &str = "layout-check";
/// The start of the line that names the text the lines after it are of.
const PLACE: &str = "in ";

/// Returns every text file the generator writes for `command` of `inputs`, each by its path from `crates/`.
fn written(command: &str, inputs: &[String]) -> BTreeMap<String, String> {
    let out = std::env::temp_dir().join(format!("gac-entries-{command}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator")).arg(command).args(inputs).arg(&out).stdout(Stdio::null()).stderr(Stdio::null()).status().expect("the generator runs");
    let root = out.join("crates");
    let mut texts = BTreeMap::new();
    let mut folders = vec![root.clone()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).expect("a folder") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                folders.push(path);
            } else {
                texts.insert(path.strip_prefix(&root).expect("under it").to_string_lossy().into_owned(), std::fs::read_to_string(&path).expect("a text"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&out);
    assert!(run.success(), "the generator fails: {run}");
    texts
}

/// Returns `text` with each run of spaces and line ends one space, as rustfmt may break a line anywhere.
fn joined(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Returns the part of `text` from `start` to the first `end` after it.
fn between<'t>(text: &'t str, start: &str, end: &str) -> Option<&'t str> {
    let from = &text[text.find(start)?..];
    Some(&from[..from.find(end).unwrap_or(from.len())])
}

/// Returns the function `name` of `text`, to the brace that closes it.
fn function<'t>(text: &'t str, name: &str) -> Option<&'t str> {
    let start = text.match_indices(&format!("fn {name}")).map(|(at, _)| at).find(|&at| text[..at].ends_with([' ', '\n']) && text[at + 3 + name.len()..].starts_with(['(', '<']))?;
    let line = &text[text[..start].rfind('\n').map_or(0, |end| end + 1)..];
    let indent = &line[..line.len() - line.trim_start().len()];
    between(&text[start..], "", &format!("\n{indent}}}\n"))
}

/// Returns the text `place` names: a file below crates/, then the block of an implementation, a function, a case of the caller in C or a call of a suite.
fn named<'t>(texts: &'t BTreeMap<String, String>, place: &str) -> Option<&'t str> {
    let (file, rest) = place.split_once(' ').unwrap_or((place, ""));
    let mut text = texts.get(file)?.as_str();
    let mut rest = rest;
    if let Some(block) = rest.strip_prefix("impl ") {
        let (header, function) = block.rsplit_once(" fn ")?;
        text = text.split("\nimpl").skip(1).find(|block| block.lines().next().is_some_and(|line| line.ends_with(&format!(" {header} {{")))).and_then(|block| between(block, "", "\n}\n"))?;
        return self::function(text, function);
    }
    if let Some(name) = rest.strip_prefix("fn ") {
        return function(text, name);
    }
    if let Some(entry) = rest.strip_prefix("case ") {
        rest = "";
        text = between(text, &format!("/* {entry} */"), "\n    }\n")?;
    }
    if let Some(call) = rest.strip_prefix("call ") {
        rest = "";
        text = between(text, &format!("    // {call}\n"), "\n    );\n")?;
    }
    rest.is_empty().then_some(text)
}

/// Returns what of `facts` does not hold of `texts`, each with its place, and how many lines are held.
fn untrue(facts: &str, texts: &BTreeMap<String, String>) -> (Vec<String>, usize) {
    let (mut wrong, mut held) = (Vec::new(), 0);
    let mut at = (String::new(), None);
    let mut has_a_fact = false;
    for line in facts.lines() {
        has_a_fact = match line {
            "" => false,
            line if line.starts_with('#') => true,
            _ => has_a_fact,
        };
        if let Some(place) = line.strip_prefix(PLACE) {
            at = (place.to_string(), named(texts, place).map(joined));
            if at.1.is_none() {
                wrong.push(format!("{place}: there is none"));
            }
        }
        let Some((is_there, said)) = [("+ ", true), ("- ", false)].into_iter().find_map(|(sign, is_there)| Some((is_there, line.strip_prefix(sign)?))) else { continue };
        held += 1;
        let (place, text) = &at;
        if !has_a_fact {
            wrong.push(format!("{place}: no fact is said of {said}"));
        }
        if text.as_ref().is_some_and(|text| text.contains(&joined(said)) != is_there) {
            wrong.push(format!("{place}: {} {said}", if is_there { "lacks" } else { "has" }));
        }
    }
    (wrong, held)
}

#[test]
#[ignore = "needs GAC_WINMD, GAC_KHRONOS and GAC_TREE"]
fn each_line_that_follows_from_a_documented_fact_is_written() {
    let winmd = std::env::var("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
    let registries: Vec<String> = std::env::var("GAC_KHRONOS").expect("GAC_KHRONOS (the pinned registries, one per line) must be set").lines().map(str::to_string).collect();
    let mut texts = written("generate", &[winmd.clone(), DIRECT3D.to_string()]);
    let layout = std::env::temp_dir().join(format!("gac-entries-{}.c", std::process::id()));
    let run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator")).arg(LAYOUT_CHECK).arg(&winmd).arg(DIRECT3D).arg(&layout).stdout(Stdio::null()).stderr(Stdio::null()).status().expect("the generator runs");
    assert!(run.success(), "{LAYOUT_CHECK} fails: {run}");
    texts.extend(std::fs::read_to_string(&layout).map(|text| (format!("{LAYOUT_CHECK}.c"), text)));
    let _ = std::fs::remove_file(&layout);
    texts.extend(written("khronos", &registries));
    let tree = std::env::var("GAC_TREE").expect("GAC_TREE (the repository's root) must be set");
    texts.extend(written("mesa-compiler", &["flat.h", "bridge.h"].map(|header| format!("{tree}/crates/mesa-compiler/implementation/direct/bridge/{header}"))));
    let (wrong, held) = untrue(FACTS, &texts);
    assert_eq!(wrong, Vec::<String>::new());
    assert_eq!(held, FACTS.lines().filter(|line| line.starts_with(['+', '-'])).count(), "every line is held");
    // Each manifest names each crate it depends on once, as Cargo requires.
    let twice: Vec<String> = texts
        .iter()
        .filter(|(file, _)| Path::new(file).ends_with("Cargo.toml"))
        .flat_map(|(file, manifest)| {
            let names: Vec<&str> = manifest.lines().filter_map(|line| line.split_once(" = {")).map(|(name, _)| name).collect();
            let of_twice: Vec<String> = names.iter().enumerate().filter(|(at, name)| names[..*at].contains(name)).map(|(_, name)| format!("{file}: {name}")).collect();
            of_twice
        })
        .collect();
    assert_eq!(twice, Vec::<String>::new());
}

/// Checks that a line that is not there, one that may not be, a place that is none and a line of no fact are each told.
#[test]
fn a_fact_that_does_not_hold_is_told() {
    let text = "\nimpl<A> a::B for C<A> {\n    fn one(&self) {\n        let x =\n            1;\n    }\n    fn two(&self) {\n        2\n    }\n}\n\nfn one_more() {}\n\n    case 1: { /* I::M */\n        three;\n    }\n    // I::M on K\n    four(\n    );\n";
    let texts = BTreeMap::from([("f.rs".to_string(), text.to_string())]);
    let wrong = |facts: &str| untrue(facts, &texts).0;
    assert_eq!(wrong("# F.\nin f.rs impl a::B for C<A> fn one\n+ let x = 1;\n- 2\nin f.rs case I::M\n+ three;\n- four(\nin f.rs call I::M on K\n+ four(\n- three\nin f.rs\n+ 2\n+ four(\n"), Vec::<String>::new());
    assert_eq!(wrong("# F.\nin f.rs impl a::B for C<A> fn two\n+ 1\n- 2\n"), ["f.rs impl a::B for C<A> fn two: lacks 1", "f.rs impl a::B for C<A> fn two: has 2"]);
    assert_eq!(wrong("# F.\nin f.rs fn three\n+ 1\n"), ["f.rs fn three: there is none"]);
    assert_eq!(wrong("# F.\nin g.rs\nin f.rs what\nin f.rs impl a::B for D<A> fn one\nin f.rs impl a::B for C<A> fn one_more\n").len(), 4);
    assert_eq!(wrong("# F.\nin f.rs\n+ 2\n\nin f.rs\n+ 2\n"), ["f.rs: no fact is said of 2"]);
    assert_eq!(untrue("# F.\nin f.rs\n+ 2\n- 3\n", &texts).1, 2);
}
