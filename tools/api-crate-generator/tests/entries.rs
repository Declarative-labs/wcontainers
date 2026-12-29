//! What the written crates say because of a documented fact: each line entries.txt names stands in the text it names, and none it rules out.
//!
//! It needs `GAC_WINMD` (the pinned metadata), `GAC_KHRONOS` (the pinned registries, one per line) and `GAC_TREE` (the
//! repository's root, whose bridge to Mesa's compiler is read), so it is ignored unless asked for (`--include-ignored`).

use std::collections::BTreeMap;
use std::path::Path;
use std::process::{Command, Stdio};

const FACTS: &str = include_str!("entries.txt");
/// Each name whose page is not its own by its name, with the page it has, or `none`: read in Microsoft's documentation (the file says where).
const PAGES: &str = include_str!("documented-pages.txt");
/// Where every page is.
const DOCUMENTATION: &str = "https://learn.microsoft.com/windows/win32/";

/// Every text file of the Direct3D set, written once for the tests that read it.
static DIRECT3D: std::sync::LazyLock<BTreeMap<String, String>> = std::sync::LazyLock::new(|| {
    let winmd = std::env::var("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
    written("generate", &[winmd, SET.to_string()])
});
const SET: &str = "direct3d-glue";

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
        if let Some(place) = line.strip_prefix("in ") {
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
    let layout_check = "layout-check";
    let mut texts = DIRECT3D.clone();
    let layout = std::env::temp_dir().join(format!("gac-entries-{}.c", std::process::id()));
    let run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator")).arg(layout_check).arg(&winmd).arg(SET).arg(&layout).stdout(Stdio::null()).stderr(Stdio::null()).status().expect("the generator runs");
    assert!(run.success(), "{layout_check} fails: {run}");
    texts.extend(std::fs::read_to_string(&layout).map(|text| (format!("{layout_check}.c"), text)));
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

/// Returns each name of the headers `text`, a file of an API's crate, documents whose page is not the one of that name, with the page.
///
/// A page is named by an interface and its method, by a structure, or by an enumeration, which is the page of its values too; a constant has none.
fn linked_otherwise(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    let (mut owner, mut otherwise) = (("", "none"), Vec::new());
    for (at, line) in lines.iter().enumerate() {
        let Some((name, rest)) = line.trim_start().strip_prefix("/// The header's `").and_then(|rest| rest.split_once('`')) else { continue };
        let link = rest.split_once("](").and_then(|(_, link)| link.split_once(").")).and_then(|(link, _)| link.strip_prefix(DOCUMENTATION));
        let page = link.unwrap_or("none");
        let is_a_constant = lines[at..].iter().find(|line| line.starts_with("pub ")).is_some_and(|item| item.starts_with("pub const "));
        let (place, own) = if line.starts_with(' ') && !owner.0.is_empty() {
            (format!("{}::{name}", owner.0), format!("{}-{name}", owner.0))
        } else if let Some((of, _)) = name.split_once("::") {
            // (The length of an array of a structure, or of a method's parameter.)
            (name.to_string(), name.split_once('(').map_or(of.to_string(), |(method, _)| method.replace("::", "-")))
        } else if let Some(interface) = name.strip_prefix("IID_") {
            (name.to_string(), interface.to_string())
        } else if is_a_constant {
            if page != owner.1 {
                otherwise.push(format!("{name}: {page}"));
            }
            continue;
        } else {
            (name.to_string(), name.to_string())
        };
        if !line.starts_with(' ') && !is_a_constant {
            owner = (name, page);
        }
        // (`nf-d3d11-id3d11device-createbuffer`: what it is of, its header, and its name.)
        if page.rsplit('/').next().and_then(|page| page.splitn(3, '-').nth(2)) != Some(&own.to_lowercase()) {
            otherwise.push(format!("{place}: {page}"));
        }
    }
    otherwise
}

/// Checks that each name of the headers links to its own page, but those PAGES names.
#[test]
#[ignore = "needs GAC_WINMD"]
fn each_name_links_to_its_own_page() {
    let is_of_an_interface = |file: &str| ["constants.rs", "enumerations.rs", "interface.rs", "structures.rs"].iter().any(|name| file.split_once('/').is_some_and(|(_, rest)| rest == *name));
    let mut otherwise: Vec<String> = DIRECT3D.iter().filter(|(file, _)| is_of_an_interface(file)).flat_map(|(_, text)| linked_otherwise(text)).collect();
    let mut stated: Vec<&str> = PAGES.lines().filter(|line| !line.starts_with('#')).collect();
    otherwise.sort();
    stated.sort_unstable();
    assert_eq!(otherwise, stated);
}

/// Checks that a page of another name, and one missing, are each told: of a method, a structure, an enumeration, a value of one, an id and a length.
#[test]
fn a_page_of_another_name_is_told() {
    let text = |of: &str| {
        let line = |name: &str, page: &str| format!("/// The header's `{name}`{}, [as](https://learn.microsoft.com/windows/win32/api/a/{page}).\n", if name.contains("::") { " length" } else { "" });
        [
            line("IA", &format!("nn-a-ia{of}")) + "#[allow(\n    x\n)]\npub trait A {\n    " + &line("Get", &format!("nf-a-ia{of}-get")) + "    fn get();\n    /// The header's `Put`, [as](https://made.up).\n    fn put();\n}\n",
            line("S", &format!("ns-a-s{of}")) + "pub struct S;\n",
            line("E", &format!("ne-a-e{of}")) + "pub struct E;\n" + &line("E_ONE", &format!("ne-a-e{of}")) + "pub const E_ONE: E = 1;\n" + &line("E_TWO", "ne-a-another") + "pub const E_TWO: E = 2;\n",
            line("IID_IA", &format!("nn-a-ia{of}")) + "pub const IID_IA: Guid = 1;\n" + &line("S::Of", &format!("ns-a-s{of}")) + "pub const S_OF: usize = 1;\n" + &line("IA::Get(p)", &format!("nf-a-ia{of}-get")) + "pub const GET: usize = 1;\n",
            line("LIMIT", "nn-a-limit") + "pub const LIMIT: u32 = 1;\n",
        ]
    };
    let told = |of: &str| text(of).iter().flat_map(|text| linked_otherwise(text)).collect::<Vec<_>>();
    let always = ["IA::Put: none", "E_TWO: api/a/ne-a-another", "LIMIT: api/a/nn-a-limit"];
    assert_eq!(told(""), always);
    let of_another = ["IA: api/a/nn-a-ia2", "IA::Get: api/a/nf-a-ia2-get", always[0], "S: api/a/ns-a-s2", "E: api/a/ne-a-e2", always[1], "IID_IA: api/a/nn-a-ia2", "S::Of: api/a/ns-a-s2", "IA::Get(p): api/a/nf-a-ia2-get", always[2]];
    assert_eq!(told("2"), of_another);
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
