//! Narrows what each API's direct crate exports to what another crate of the set names.
//!
//! An implementation exports only what implements its interface (the linter's `public_outside_interface`); the glue
//! writes many items `pub` because the files of one crate name each other. After every crate of a set is written, an
//! item of a direct crate that no other crate names through the crate's path (`wcontainers_<api>_direct::Name`, its
//! alias, or a `use` of it), and that no item kept public names in its signature, becomes `pub(crate)`; a field, when
//! its structure does. One its own crate does not use stays as it is (it would be dead code), unless its file allows
//! dead code (data.rs, which another crate may include as a module of its own) or it is an associated item of an impl
//! block that allows dead code (the tables of every interface, of which a kind uses some).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::cheader::{LINE_COMMENT_START, STRUCT_PREFIX};
use crate::names::{self, LINE_BREAK, LINE_END};
use crate::rust_types::{BLOCK_CLOSE, BLOCK_OPEN, GENERIC_CLOSE, GENERIC_OPEN, PUBLIC_STRUCT, REFERENCE, STATEMENT_END};
use crate::tree::{CRATES_FOLDER, DIRECT_FOLDER, IMPLEMENTATIONS_FOLDER, RUST_EXTENSION};

/// The mark of a public item.
const PUBLIC: &str = "pub ";

/// Counts every identifier of `text` into `into`, comments included (a doc naming an item keeps it public).
fn identifiers(text: &str, into: &mut BTreeMap<String, usize>) {
    let mut word = String::new();
    for ch in text.chars().chain(std::iter::once(' ')) {
        if names::in_a_word(ch) {
            word.push(ch);
        } else if !word.is_empty() {
            if !word.starts_with(|c: char| c.is_ascii_digit()) {
                *into.entry(std::mem::take(&mut word)).or_default() += 1;
            }
            word.clear();
        }
    }
}

fn rust_files(folder: &Path, files: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    let mut paths: Vec<PathBuf> = entries.filter_map(Result::ok).map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            rust_files(&path, files);
        } else if path.extension().is_some_and(|extension| extension == RUST_EXTENSION) {
            files.push(path);
        }
    }
}

/// The keywords an item's line has after `pub `, and the name after them.
const ITEMS: [&str; 10] = ["unsafe extern \"system\" fn ", "extern \"system\" fn ", "unsafe fn ", "const fn ", "fn ", crate::cheader::STRUCT_PREFIX, crate::cheader::ENUM_PREFIX, crate::cheader::CONST_PREFIX, "static ", "type "];

/// Returns the item a line declares `pub`: its name, or a field's.
fn declared(line: &str) -> Option<String> {
    let rest = line.trim_start().strip_prefix(PUBLIC)?;
    let after = ITEMS.iter().find_map(|keyword| rest.strip_prefix(keyword)).or_else(|| {
        // A field: `pub name: Type,`.
        let name: String = rest.chars().take_while(|c| names::in_a_word(*c)).collect();
        (!name.is_empty() && rest[name.len()..].starts_with(':')).then_some(rest)
    })?;
    let name: String = after.chars().take_while(|c| names::in_a_word(*c)).collect();
    (!name.is_empty()).then_some(name)
}

/// Returns the declaration starting at line `at`: to its first `{` or `;` at no depth, or a struct's whole body.
fn signature(lines: &[&str], at: usize) -> String {
    let mut text = String::new();
    let whole_body = lines[at].contains(STRUCT_PREFIX);
    let mut depth = 0_i32;
    for (index, line) in lines[at..].iter().enumerate() {
        // Of a structure's body only its public fields' lines: a private field may hold a type of the crate's own.
        if !whole_body || index == 0 || line.trim_start().starts_with(PUBLIC) || line.trim_start().starts_with(BLOCK_CLOSE) {
            text.push_str(line);
            text.push(LINE_END);
        }
        for ch in line.chars() {
            match ch {
                BLOCK_OPEN => depth += 1,
                BLOCK_CLOSE => depth -= 1,
                _ => {}
            }
        }
        let opened = line.contains(BLOCK_OPEN);
        if (!whole_body && (opened || line.trim_end().ends_with(STATEMENT_END))) || (whole_body && depth <= 0 && (opened || line.contains(BLOCK_CLOSE) || line.trim_end().ends_with(STATEMENT_END))) {
            break;
        }
    }
    text
}

/// Adds to `into` the names `text` reaches through one of `paths`, a crate's package name or alias.
///
/// They are `path::Name`, and each name of a `use path::{..}` list.
fn named_through(text: &str, paths: &[String], into: &mut BTreeSet<String>) {
    for path in paths {
        let prefix = format!("{path}::");
        for (at, _) in text.match_indices(&prefix) {
            let before = text[..at].chars().next_back();
            let rest = &text[at + prefix.len()..];
            if before.is_some_and(names::in_a_word) {
                continue;
            }
            if let Some(list) = rest.strip_prefix(BLOCK_OPEN) {
                let end = list.find(BLOCK_CLOSE).unwrap_or(list.len());
                let mut names = BTreeMap::new();
                identifiers(&list[..end], &mut names);
                into.extend(names.into_keys());
            } else {
                // The whole path from here (`Name::<V>::MEMBER`): every name in it, so an associated item stays too.
                let mut depth = 0_usize;
                let span: String = rest
                    .chars()
                    .take_while(|c| match *c {
                        GENERIC_OPEN => {
                            depth += 1;
                            true
                        }
                        GENERIC_CLOSE => {
                            depth = depth.saturating_sub(1);
                            true
                        }
                        _ => names::in_a_word(*c) || *c == ':' || depth > 0 && matches!(*c, ' ' | ',' | REFERENCE | '\''),
                    })
                    .collect();
                let mut names = BTreeMap::new();
                identifiers(&span, &mut names);
                into.extend(names.into_keys());
            }
        }
    }
}

/// Returns whether line `at` is inside an impl block whose attribute allows dead code (`#[allow(dead_code, ..)]`).
///
/// The attribute stands just above the block's header, the nearest line above at no indent. The block's associated
/// items may be narrowed though the crate does not use them, as a file's may (the tables of every interface, of which a
/// kind uses some).
fn in_dead_code_impl(lines: &[&str], at: usize) -> bool {
    lines[..at]
        .iter()
        .rposition(|line| !line.starts_with(' ') && !line.is_empty())
        .filter(|header| lines[*header].starts_with("impl"))
        .and_then(|header| header.checked_sub(1))
        .is_some_and(|above| lines[above].starts_with("#[allow(dead_code"))
}

/// Narrows the direct crates of `folders` under `out` (a folder holding `crates/`); returns the report's line.
pub fn narrow(out: &Path, folders: &[&str]) -> Result<String, String> {
    let crates = out.join(CRATES_FOLDER);
    let mut all = Vec::new();
    rust_files(&crates, &mut all);
    let mut texts: BTreeMap<PathBuf, String> = BTreeMap::new();
    for path in &all {
        texts.insert(path.clone(), std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?);
    }
    let mut narrowed = 0;
    let mut kept = 0;
    for folder in folders {
        let direct = crates.join(folder).join(IMPLEMENTATIONS_FOLDER).join(DIRECT_FOLDER);
        // The crate's own files: the top of its folder only (tests, the harness and the C caller are crates of their own).
        let own: Vec<PathBuf> = texts.keys().filter(|path| path.parent() == Some(direct.as_path())).cloned().collect();
        if own.is_empty() {
            continue;
        }
        let package = format!("wcontainers_{}_direct", names::crate_name(folder));
        let paths = [package.clone(), format!("{}_direct", names::crate_name(folder))];
        let mut others: BTreeSet<String> = BTreeSet::new();
        // Any name another crate's text holds: an associated item or method is reached through a value, not a path.
        let mut others_loose: BTreeMap<String, usize> = BTreeMap::new();
        let mut inside: BTreeMap<String, usize> = BTreeMap::new();
        for (path, text) in &texts {
            if own.contains(path) {
                // In its own crate, a use is code: a comment naming an item uses nothing.
                let code: String = text.lines().filter(|line| !line.trim_start().starts_with(LINE_COMMENT_START)).collect::<Vec<_>>().join(LINE_BREAK);
                identifiers(&code, &mut inside);
            } else {
                named_through(text, &paths, &mut others);
                identifiers(text, &mut others_loose);
            }
        }
        // What stays public: what another crate names, and what a public item's declaration names, to a fixed point.
        let mut public: BTreeSet<String> = BTreeSet::new();
        let mut declarations: Vec<(String, String)> = Vec::new();
        // Items of a file that allows dead code may be narrowed though their crate does not use them.
        let mut dead_allowed: BTreeSet<String> = BTreeSet::new();
        // Items declared inside an impl block (indented): methods and associated items.
        let mut associated: BTreeSet<String> = BTreeSet::new();
        for path in &own {
            let lines: Vec<&str> = texts[path].lines().collect();
            let allows_dead = texts[path].contains("#![allow(dead_code") || texts[path].contains("#![allow(\n    dead_code");
            for (at, line) in lines.iter().enumerate() {
                if line.contains('$') {
                    continue;
                }
                // A field follows its structure (below); only items are declarations of their own.
                let is_item = line.trim_start().strip_prefix(PUBLIC).is_some_and(|rest| ITEMS.iter().any(|keyword| rest.starts_with(keyword)));
                if let Some(name) = declared(line).filter(|_| is_item) {
                    if allows_dead || in_dead_code_impl(&lines, at) {
                        dead_allowed.insert(name.clone());
                    }
                    // A method is called through a value, so any crate's mention keeps it; an associated constant is named
                    // through its type's path (`Tables::<V>::BUFFER`), which `named_through` reads.
                    if line.starts_with("    pub ") && line.contains("fn ") {
                        associated.insert(name.clone());
                    }
                    declarations.push((name, signature(&lines, at)));
                }
            }
        }
        for (name, text) in &declarations {
            // Used in its own crate only where it is declared (its doc, its impl blocks' headers aside): narrowed, it
            // would be dead code. An implementation's own types (`System…`) are what the crate exports.
            let mut own_text = BTreeMap::new();
            identifiers(text, &mut own_text);
            let elsewhere = inside.get(name).copied().unwrap_or(0).saturating_sub(own_text.get(name).copied().unwrap_or(0));
            let elsewhere = if dead_allowed.contains(name) { elsewhere.max(1) } else { elsewhere };
            // An implementation's own types (`System…`) are what the crate exports; a kind's table of interfaces is
            // what another API's glue binds.
            let implementation_type = name.starts_with("System") && text.contains(STRUCT_PREFIX) || name.ends_with("_interfaces");
            let reached = others.contains(name) || associated.contains(name) && others_loose.contains_key(name);
            if reached || elsewhere == 0 || implementation_type {
                public.insert(name.clone());
            }
        }
        loop {
            let before = public.len();
            for (name, text) in &declarations {
                if public.contains(name) {
                    // Every word it names: only an item's name is ever looked up, so a word that names none changes nothing.
                    let mut named = BTreeMap::new();
                    identifiers(text, &mut named);
                    public.extend(named.into_keys());
                }
            }
            if public.len() == before {
                break;
            }
        }
        for path in &own {
            let text = &texts[path];
            let mut written = String::with_capacity(text.len());
            // The last structure with a body, and whether it stays public: a field line (`    pub name: Type,`) is found
            // only inside a structure's body, so it is a field of that structure.
            let mut structure: Option<bool> = None;
            for line in text.lines() {
                let trimmed = line.trim_start();
                if let Some(rest) = trimmed.strip_prefix(PUBLIC_STRUCT).or_else(|| trimmed.strip_prefix("pub(crate) struct ")) {
                    let name: String = rest.chars().take_while(|c| names::in_a_word(*c)).collect();
                    if rest.trim_end().ends_with(BLOCK_OPEN) {
                        structure = Some(public.contains(&name) && trimmed.starts_with(PUBLIC_STRUCT));
                    }
                }
                let is_field = structure.is_some() && line.starts_with("    pub ") && !ITEMS.iter().any(|keyword| line.trim_start()[PUBLIC.len()..].starts_with(keyword));
                if is_field && !line.contains('$') {
                    if structure == Some(true) {
                        written.push_str(line);
                        kept += 1;
                    } else {
                        written.push_str(&line.replacen(PUBLIC, "pub(crate) ", 1));
                        narrowed += 1;
                    }
                    written.push(LINE_END);
                    continue;
                }
                match declared(line).filter(|_| !line.contains('$')) {
                    Some(name) if !public.contains(&name) => {
                        written.push_str(&line.replacen(PUBLIC, "pub(crate) ", 1));
                        narrowed += 1;
                    }
                    Some(_) => {
                        written.push_str(line);
                        kept += 1;
                    }
                    None => written.push_str(line),
                }
                written.push(LINE_END);
            }
            std::fs::write(path, written).map_err(|error| format!("{}: {error}", path.display()))?;
        }
    }
    Ok(format!("VISIBILITY: {narrowed} items and fields of the direct crates narrowed to the crate, {kept} kept public (named by another crate or by a public item's declaration)\n"))
}

#[cfg(test)]
mod made_up_lines {
    use std::collections::BTreeSet;

    use super::{declared, named_through, signature};

    /// Checks the name a `pub` line declares.
    ///
    /// An item's name follows its keywords, and a field's comes before its colon, a name with an underscore whole. A
    /// line that is no item or field declares none.
    #[test]
    fn a_public_line_declares_its_item_or_field() {
        let lines = ["    pub fn make(x: u8) {", "pub unsafe extern \"system\" fn Wc_Call(", "    pub byte_width: u32,", "    pub byte_width : u32,", "pub mod inner;", "pub(crate) fn hidden() {", "    let x = 1;"];
        let found: Vec<Option<String>> = lines.iter().map(|line| declared(line)).collect();
        let expected = [Some("make"), Some("Wc_Call"), Some("byte_width"), None, None, None, None].map(|name| name.map(str::to_string));
        assert_eq!(found, expected);
    }

    /// Checks a declaration's text.
    ///
    /// A function's is its lines to its first `{`; a structure's is its header, its public fields and its close.
    #[test]
    fn a_declarations_text_is_its_signature() {
        let function = ["pub fn f(", "    a: A,", ") -> B {", "    body", "}"];
        assert_eq!(signature(&function, 0), "pub fn f(\n    a: A,\n) -> B {\n");
        let structure = ["pub struct S {", "    pub a: A,", "    b: Own,", "}", "pub fn after() {}"];
        assert_eq!(signature(&structure, 0), "pub struct S {\n    pub a: A,\n}\n");
    }

    /// Checks the names a text reaches through a crate's path.
    ///
    /// They are each name of a path with its generic arguments and each of a `use` list, and none through a longer
    /// word that ends in the path.
    #[test]
    fn names_are_reached_only_through_the_path() {
        let mut names = BTreeSet::new();
        named_through("other_wcontainers_x::Hidden; wcontainers_x::Name::<A, B>::MEMBER, after; use wcontainers_x::{One, Two};", &["wcontainers_x".to_string()], &mut names);
        let expected: BTreeSet<String> = ["A", "B", "MEMBER", "Name", "One", "Two"].map(str::to_string).into();
        assert_eq!(names, expected);
    }
}

#[cfg(test)]
mod made_up_crates {
    use super::{in_dead_code_impl, narrow};

    /// A crate whose files or blocks allow dead code, by file, and each as it is narrowed.
    const DEAD: [(&str, &str, &str); 3] = [
        ("a.rs", "#![allow(dead_code, reason = \"made up\")]\npub fn in_a_file() {}\n", "#![allow(dead_code, reason = \"made up\")]\npub(crate) fn in_a_file() {}\n"),
        ("b.rs", "#![allow(\n    dead_code,\n    reason = \"made up\"\n)]\npub fn in_another() {}\n", "#![allow(\n    dead_code,\n    reason = \"made up\"\n)]\npub(crate) fn in_another() {}\n"),
        (
            "lib.rs",
            "pub struct Kept;

#[allow(dead_code, reason = \"made up\")]
impl Kept {
    pub const UNUSED: u8 = 1;

    pub fn called(&self) {}
    pub fn own(&self) {}
}

impl Kept {
    pub const PLAIN: u8 = 1;
}
",
            "pub struct Kept;

#[allow(dead_code, reason = \"made up\")]
impl Kept {
    pub(crate) const UNUSED: u8 = 1;

    pub fn called(&self) {}
    pub(crate) fn own(&self) {}
}

impl Kept {
    pub const PLAIN: u8 = 1;
}
",
        ),
    ];

    /// Checks that what a file or a block allows to be dead is narrowed though its crate does not use it.
    ///
    /// Another crate calls the method `called`, which stays; it holds a name of its own, `UNUSED`, which keeps no constant of
    /// this crate. `PLAIN`, unused where nothing allows it, stays too: narrowed, it would be dead code.
    #[test]
    fn what_may_be_dead_is_narrowed_unless_another_crate_reaches_it() {
        let out = std::env::temp_dir().join(format!("gac-narrow-dead-{}", std::process::id()));
        let direct = out.join(crate::tree::CRATES_FOLDER).join("x").join(crate::tree::IMPLEMENTATIONS_FOLDER).join(crate::tree::DIRECT_FOLDER);
        let user = out.join(crate::tree::CRATES_FOLDER).join("user");
        std::fs::create_dir_all(&direct).expect("a made-up direct crate");
        std::fs::create_dir_all(&user).expect("a made-up user crate");
        DEAD.iter().for_each(|(file, text, _)| std::fs::write(direct.join(file), text).expect("the direct crate's file"));
        std::fs::write(user.join("lib.rs"), "use wcontainers_x_direct::Kept;\nconst UNUSED: u8 = 2;\nfn call(kept: &Kept) {\n    kept.called();\n}\n").expect("the user crate's file");
        let report = narrow(&out, &["x"]);
        let written = DEAD.map(|(file, ..)| std::fs::read_to_string(direct.join(file)).expect("the narrowed file"));
        let _ = std::fs::remove_dir_all(&out);
        assert_eq!(written, DEAD.map(|(.., narrowed)| narrowed.to_string()));
        assert_eq!(report, Ok("VISIBILITY: 4 items and fields of the direct crates narrowed to the crate, 3 kept public (named by another crate or by a public item's declaration)\n".to_string()));
    }

    /// Checks that a line is in the block whose header is the nearest line above at no indent, and only one that allows dead code.
    #[test]
    fn a_line_is_of_the_block_whose_header_is_above_it() {
        let lines: Vec<&str> = DEAD[2].1.lines().collect();
        let of = |text: &str| in_dead_code_impl(&lines, lines.iter().position(|line| line.contains(text)).expect("the line"));
        assert_eq!(["UNUSED", "called", "own", "PLAIN", "struct Kept"].map(of), [true, true, true, false, false]);
    }

    /// A direct crate's file: what keeps each item public is said beside it.
    const DIRECT: &str = "pub struct Bottom {
    pub value: u8,
}
pub struct Middle {
    pub bottom: Bottom,
}
pub struct Top {
    pub middle: Middle,

    pub after_blank: u8,
}
pub struct Hidden {
    pub inner: u8,

    pub value: u8,
}
pub fn unused_here() {}
fn uses(_: Bottom, _: Middle, _: Top, _: Hidden) {}
";

    /// The same file narrowed: only `Hidden` and its field, which nothing outside names, are the crate's own.
    const NARROWED: &str = "pub struct Bottom {
    pub value: u8,
}
pub struct Middle {
    pub bottom: Bottom,
}
pub struct Top {
    pub middle: Middle,

    pub after_blank: u8,
}
pub(crate) struct Hidden {
    pub(crate) inner: u8,

    pub(crate) value: u8,
}
pub fn unused_here() {}
fn uses(_: Bottom, _: Middle, _: Top, _: Hidden) {}
";

    /// Checks what a direct crate keeps public.
    ///
    /// Another crate names `Top`; `Top`'s declaration names `Middle`, and `Middle`'s names `Bottom`, which is declared
    /// before both, so only a second pass finds it. A field after a blank line is still its structure's, though another
    /// structure's public field has its name. An item the crate never uses stays as it is; `Hidden`, which only its own
    /// crate uses, is narrowed with its fields.
    #[test]
    fn only_what_no_other_crate_reaches_is_narrowed() {
        let out = std::env::temp_dir().join(format!("gac-narrow-{}", std::process::id()));
        let direct = out.join(crate::tree::CRATES_FOLDER).join("x").join(crate::tree::IMPLEMENTATIONS_FOLDER).join(crate::tree::DIRECT_FOLDER);
        let user = out.join(crate::tree::CRATES_FOLDER).join("user");
        std::fs::create_dir_all(&direct).expect("a made-up direct crate");
        std::fs::create_dir_all(&user).expect("a made-up user crate");
        std::fs::write(direct.join("lib.rs"), DIRECT).expect("the direct crate's file");
        std::fs::write(user.join("lib.rs"), "use wcontainers_x_direct::Top;\n").expect("the user crate's file");
        let report = narrow(&out, &["x"]);
        let written = std::fs::read_to_string(direct.join("lib.rs"));
        let _ = std::fs::remove_dir_all(&out);
        assert_eq!(report, Ok("VISIBILITY: 3 items and fields of the direct crates narrowed to the crate, 8 kept public (named by another crate or by a public item's declaration)\n".to_string()));
        assert_eq!(written.expect("the narrowed file"), NARROWED);
    }
}
