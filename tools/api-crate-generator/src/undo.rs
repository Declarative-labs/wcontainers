//! What each marked `unsafe` of the direct crates relies on.
//!
//! Every mark's reason is matched to the facts it relies on (`REASONS`); a reason no line matches fails the
//! generator. What could undo a fact is no longer searched for by name: src/kinds.rs classifies every parameter and
//! return of every method by its type (default deny), and judges every interface's effects and every enumeration's
//! values; the rows of src/api.rs name, for an exact method, the fact they hold.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use crate::tree::{CRATES_FOLDER, RUST_EXTENSION};

/// The report's statement of [`Reliance::Layout`].
const LAYOUT_STATEMENT: &str = "a table's or record's layout is the one the metadata declares";
/// The report's statement of [`Reliance::LiveObject`].
const LIVE_OBJECT_STATEMENT: &str = "an object we hold a counted reference to stays live; Release gives back exactly ours";
/// The report's statement of [`Reliance::FreeThreaded`].
const FREE_THREADED_STATEMENT: &str = "the system's objects may be called and released from any thread (Send and Sync)";
/// The report's statement of [`Reliance::ReturnsNormally`].
const RETURNS_NORMALLY_STATEMENT: &str = "a call into the system returns: no exception is raised through our frames";
/// The report's statement of [`Reliance::LentUntilEnd`].
const LENT_UNTIL_END_STATEMENT: &str = "memory the system lends stays valid until the glue's own call of its end";
/// The report's statement of [`Reliance::NoCallback`].
const NO_CALLBACK_STATEMENT: &str = "the system runs no code of ours except through the COM objects we handed it";
/// The report's statement of [`Reliance::CallerPromise`].
const CALLER_PROMISE_STATEMENT: &str = "the C caller's pointers, as the header declares them";
/// The report's statement of [`Reliance::LibraryExport`].
const LIBRARY_EXPORT_STATEMENT: &str = "the calling glue's functions are the library's exports, loaded while it lives";
/// The report's statement of [`Reliance::GlueKey`].
const GLUE_KEY_STATEMENT: &str = "the glue's key is held only by the glue";
/// The report's statement of [`Reliance::StandIn`].
const STAND_IN_STATEMENT: &str = "the harness's own C stand-ins, which are no API";

/// A fact a marked `unsafe` relies on.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Reliance {
    /// A table's or a record's layout is the one the metadata declares.
    Layout,
    /// An object the glue holds a counted reference to stays live, and `Release` gives back exactly that reference.
    LiveObject,
    /// The system's objects may be called and released from any thread (`ForeignObject`'s `Send` and `Sync`).
    FreeThreaded,
    /// A call into the system returns to its caller: it raises no exception through our frames.
    ReturnsNormally,
    /// Memory the system lends (Map) stays valid until the glue's own call of its end (Unmap).
    LentUntilEnd,
    /// The system runs no code of ours except through the COM objects we handed it.
    NoCallback,
    /// The C caller's pointers (the serving glue's promise, made by whoever calls our exports).
    CallerPromise,
    /// The functions the calling glue was built with are the library's exports, loaded while it lives.
    LibraryExport,
    /// The glue's key is held only by the glue.
    GlueKey,
    /// The harness's own C stand-ins and programs, which are no API.
    StandIn,
}

impl Reliance {
    pub const ALL: [Reliance; 10] = [
        Reliance::Layout,
        Reliance::LiveObject,
        Reliance::FreeThreaded,
        Reliance::ReturnsNormally,
        Reliance::LentUntilEnd,
        Reliance::NoCallback,
        Reliance::CallerPromise,
        Reliance::LibraryExport,
        Reliance::GlueKey,
        Reliance::StandIn,
    ];

    /// Returns what is relied on.
    pub fn statement(self) -> &'static str {
        match self {
            Reliance::Layout => LAYOUT_STATEMENT,
            Reliance::LiveObject => LIVE_OBJECT_STATEMENT,
            Reliance::FreeThreaded => FREE_THREADED_STATEMENT,
            Reliance::ReturnsNormally => RETURNS_NORMALLY_STATEMENT,
            Reliance::LentUntilEnd => LENT_UNTIL_END_STATEMENT,
            Reliance::NoCallback => NO_CALLBACK_STATEMENT,
            Reliance::CallerPromise => CALLER_PROMISE_STATEMENT,
            Reliance::LibraryExport => LIBRARY_EXPORT_STATEMENT,
            Reliance::GlueKey => GLUE_KEY_STATEMENT,
            Reliance::StandIn => STAND_IN_STATEMENT,
        }
    }
}

/// How a mark's reason is matched.
#[derive(Clone, Copy)]
enum Match {
    Ends(&'static str),
    Is(&'static str),
    Contains(&'static str),
}

/// Every mark reason the generator and its templates write, each with what it relies on.
///
/// The first line that matches decides.
const REASONS: &[(Match, &[Reliance])] = &[
    (Match::Ends(", the library's export, called out"), &[Reliance::LibraryExport, Reliance::Layout, Reliance::ReturnsNormally, Reliance::NoCallback, Reliance::FreeThreaded]),
    (Match::Ends(", called out"), &[Reliance::Layout, Reliance::LiveObject, Reliance::FreeThreaded, Reliance::ReturnsNormally, Reliance::NoCallback]),
    (Match::Contains("the system's Unmap of memory no view holds"), &[Reliance::Layout, Reliance::LiveObject, Reliance::LentUntilEnd, Reliance::ReturnsNormally]),
    (Match::Contains("memory the system lends"), &[Reliance::LentUntilEnd, Reliance::LiveObject]),
    (Match::Contains(", which the C side calls"), &[Reliance::CallerPromise, Reliance::Layout]),
    (Match::Contains("as the header declares it for the C side"), &[Reliance::CallerPromise, Reliance::Layout]),
    (Match::Contains("as the header declares them for the C side"), &[Reliance::CallerPromise, Reliance::Layout]),
    (Match::Contains("Out and ComOutPtr"), &[Reliance::Layout, Reliance::LiveObject]),
    (Match::Contains("an object the metadata's Out hands over"), &[Reliance::Layout, Reliance::LiveObject]),
    (Match::Contains("QueryInterface for"), &[Reliance::Layout, Reliance::LiveObject, Reliance::ReturnsNormally]),
    (Match::Contains("a live object of"), &[Reliance::Layout, Reliance::LiveObject]),
    (Match::Contains("a live COM object"), &[Reliance::Layout, Reliance::LiveObject]),
    (Match::Contains("the promise that a pointer is a live"), &[Reliance::Layout, Reliance::LiveObject]),
    (Match::Contains("the promise a table's layout and its objects' threads make"), &[Reliance::Layout, Reliance::FreeThreaded]),
    (Match::Contains("free threaded by its interface's promise"), &[Reliance::FreeThreaded, Reliance::LiveObject]),
    (Match::Contains("the layout and threads of the table of"), &[Reliance::Layout, Reliance::FreeThreaded]),
    (Match::Is("IUnknown's table"), &[Reliance::Layout, Reliance::FreeThreaded]),
    (Match::Contains("the answer of QueryInterface"), &[Reliance::Layout, Reliance::LiveObject]),
    (Match::Contains("an interface id and the table it names"), &[Reliance::Layout]),
    (Match::Contains("the first word of a live COM object"), &[Reliance::Layout, Reliance::LiveObject]),
    (Match::Contains("a table of entry points the C side calls"), &[Reliance::CallerPromise, Reliance::Layout]),
    (Match::Contains("a table the C side calls through"), &[Reliance::CallerPromise, Reliance::Layout]),
    (Match::Contains("the C side passes in"), &[Reliance::CallerPromise]),
    (Match::Contains("from the C side"), &[Reliance::CallerPromise]),
    (Match::Contains("C's read-only bytes"), &[Reliance::CallerPromise]),
    (Match::Contains("the C library's memcpy"), &[Reliance::LibraryExport]),
    (Match::Contains("IUnknown::QueryInterface's"), &[Reliance::CallerPromise, Reliance::Layout]),
    (Match::Contains("the promise that each entry is the library's export"), &[Reliance::LibraryExport]),
    (Match::Contains("exports that take what the metadata gives"), &[Reliance::LibraryExport, Reliance::Layout]),
    (Match::Contains("own exports, declared with the parameters the metadata gives"), &[Reliance::LibraryExport, Reliance::Layout]),
    (Match::Contains("own exports, linked by name above"), &[Reliance::LibraryExport]),
    (Match::Contains("looked up by name in the loaded library"), &[Reliance::LibraryExport, Reliance::Layout]),
    (Match::Contains("the glue's key"), &[Reliance::GlueKey]),
    (Match::Contains("the key to the glue's bookkeeping"), &[Reliance::GlueKey]),
    (Match::Contains("a block of ours whose Box was given up"), &[Reliance::LentUntilEnd]),
    (Match::Contains("the test's own block"), &[Reliance::StandIn]),
    (Match::Contains("standing for"), &[Reliance::StandIn]),
    (Match::Contains("the fake's"), &[Reliance::StandIn]),
    (Match::Contains("the stand-ins'"), &[Reliance::StandIn]),
    (Match::Contains("the game's C"), &[Reliance::StandIn]),
    (Match::Contains("the fuzzing drivers'"), &[Reliance::StandIn]),
    (Match::Contains("the C attack"), &[Reliance::StandIn]),
    (Match::Contains("check-2's C games"), &[Reliance::StandIn]),
    (Match::Contains("the hostile C caller's"), &[Reliance::StandIn, Reliance::Layout]),
    (Match::Contains("the calling glue over exact.c's stand-in"), &[Reliance::StandIn, Reliance::LibraryExport, Reliance::Layout]),
    (Match::Contains("exact.c"), &[Reliance::StandIn, Reliance::Layout]),
    (Match::Contains("the calling glue over descriptors.c's stand-in"), &[Reliance::StandIn, Reliance::LibraryExport, Reliance::Layout]),
    (Match::Contains("descriptors.c's stand-in D3D12CreateDevice"), &[Reliance::StandIn, Reliance::LibraryExport, Reliance::Layout]),
    (Match::Contains("descriptors.c"), &[Reliance::StandIn, Reliance::Layout]),
    (Match::Contains("the C between the glues"), &[Reliance::StandIn, Reliance::LibraryExport, Reliance::Layout]),
    (Match::Contains("our own serving glue's exports"), &[Reliance::LibraryExport, Reliance::Layout]),
    (Match::Contains("an older interface of the kind"), &[Reliance::Layout, Reliance::LiveObject]),
];

fn reliances_of(reason: &str) -> Option<&'static [Reliance]> {
    REASONS.iter().find_map(|(matching, reliances)| {
        let matched = match matching {
            Match::Ends(end) => reason.ends_with(end),
            Match::Is(whole) => reason == *whole,
            Match::Contains(part) => reason.contains(part),
        };
        matched.then_some(*reliances)
    })
}

/// The lint a mark names before its reason (`#[expect(unsafe_code, reason = "...")]`).
const MARK_LINT: &str = "unsafe_code,";
/// The start of a mark in the text written, before it is formatted.
pub(crate) const MARK: &str = "expect(unsafe_code";
/// The text that opens a mark's reason.
const REASON_START: &str = "reason = \"";
/// The quote that closes a mark's reason.
const REASON_END: char = '"';
/// The text between two failures of the check.
pub(crate) const FAILURE_SEPARATOR: &str = "\n  ";

/// Adds to `marks` every mark reason in the Rust files under `folder`, with the file it is in.
fn marks_under(folder: &Path, marks: &mut Vec<(String, String)>) -> Result<(), String> {
    let Ok(entries) = std::fs::read_dir(folder) else { return Ok(()) };
    let mut paths: Vec<_> = entries.filter_map(Result::ok).map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            marks_under(&path, marks)?;
        } else if path.extension().is_some_and(|extension| extension == RUST_EXTENSION) {
            let text = std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
            // The text after each `unsafe_code,`: a mark when its reason follows.
            for after_lint in text.split(MARK_LINT).skip(1) {
                let Some(after) = after_lint.trim_start().strip_prefix(REASON_START) else { continue };
                let Some(end) = after.find(REASON_END) else { continue };
                marks.push((after[..end].to_string(), path.display().to_string()));
            }
        }
    }
    Ok(())
}

/// Checks every mark of the direct crates written under `out` against `REASONS`, and returns the report's section.
pub fn check(out: &Path) -> Result<String, String> {
    let mut marks = Vec::new();
    marks_under(&out.join(CRATES_FOLDER), &mut marks)?;
    let mut failures: Vec<String> = Vec::new();
    let mut by_reliance: BTreeMap<Reliance, usize> = BTreeMap::new();
    let mut reasons: BTreeSet<&str> = BTreeSet::new();
    for (reason, file) in &marks {
        reasons.insert(reason.as_str());
        match reliances_of(reason) {
            Some(reliances) => reliances.iter().for_each(|reliance| *by_reliance.entry(*reliance).or_default() += 1),
            None => failures.push(format!("UNMATCHED MARK: \"{reason}\" ({file}): no line of src/undo.rs's REASONS says what it relies on")),
        }
    }
    let mut report = String::new();
    let _ = writeln!(report, "RELIANCES (what each mark relies on):");
    let _ = writeln!(report, "  marks {} with {} distinct reasons", marks.len(), reasons.len());
    for reliance in Reliance::ALL {
        let count = by_reliance.get(&reliance).copied().unwrap_or_default();
        let _ = writeln!(report, "  {reliance:?}: {count} marks rely on it: {}", reliance.statement());
    }
    if failures.is_empty() {
        Ok(report)
    } else {
        Err(format!("{report}\nthe marks' reasons are not all matched:\n  {}", failures.join(FAILURE_SEPARATOR)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks that each fact a mark may rely on is stated, and no two alike.
    #[test]
    fn each_reliance_states_a_fact_of_its_own() {
        let stated: std::collections::BTreeSet<&str> = Reliance::ALL.iter().map(|reliance| reliance.statement()).collect();
        assert_eq!(stated.len(), Reliance::ALL.len());
        assert!(stated.iter().all(|fact| fact.contains(' ')), "{stated:?}");
    }

    /// Checks that each mark whose reason no line matches fails the check, named with its file, after the report.
    ///
    /// A mark outside a Rust file, and a lint with no reason after it, is no mark.
    #[test]
    fn an_unmatched_reason_fails_the_check_with_each_mark_named() {
        let out = std::env::temp_dir().join(format!("gac-undo-{}-{:?}", std::process::id(), std::thread::current().id()));
        let folder = out.join(CRATES_FOLDER).join("made");
        std::fs::create_dir_all(&folder).expect("a made-up tree");
        let marks = "#[expect(unsafe_code, reason = \"IUnknown's table\")]\n#[expect(unsafe_code, reason = \"no fact\")]\n\
            #[expect(unsafe_code, dead_code)]\n#[expect(unsafe_code, reason = \"nothing either\")]\n";
        std::fs::write(folder.join("a.rs"), marks).expect("written");
        std::fs::write(folder.join("a.txt"), marks).expect("written");
        let answer = check(&out);
        let _ = std::fs::remove_dir_all(&out);
        let file = folder.join("a.rs").display().to_string();
        let mut report = String::from("RELIANCES (what each mark relies on):\n  marks 3 with 3 distinct reasons\n");
        for reliance in Reliance::ALL {
            let count = usize::from(matches!(reliance, Reliance::Layout | Reliance::FreeThreaded));
            report.push_str(&format!("  {reliance:?}: {count} marks rely on it: {}\n", reliance.statement()));
        }
        assert_eq!(
            answer,
            Err(format!(
                "{report}\nthe marks' reasons are not all matched:\n  \
                UNMATCHED MARK: \"no fact\" ({file}): no line of src/undo.rs's REASONS says what it relies on\n  \
                UNMATCHED MARK: \"nothing either\" ({file}): no line of src/undo.rs's REASONS says what it relies on"
            ))
        );
    }

    /// Checks that one mark whose reason no line matches fails the check alone, named with its file.
    #[test]
    fn one_unmatched_reason_fails_the_check() {
        let out = std::env::temp_dir().join(format!("gac-undo-one-{}-{:?}", std::process::id(), std::thread::current().id()));
        let folder = out.join(CRATES_FOLDER).join("made");
        std::fs::create_dir_all(&folder).expect("a made-up tree");
        std::fs::write(folder.join("a.rs"), "#[expect(unsafe_code, reason = \"IUnknown's table\")]\n#[expect(unsafe_code, reason = \"no fact\")]\n").expect("written");
        let answer = check(&out);
        let _ = std::fs::remove_dir_all(&out);
        let file = folder.join("a.rs").display().to_string();
        let unmatched = format!("\nthe marks' reasons are not all matched:\n  UNMATCHED MARK: \"no fact\" ({file}): no line of src/undo.rs's REASONS says what it relies on");
        assert!(answer.as_ref().is_err_and(|failure| failure.ends_with(&unmatched)), "{answer:?}");
    }
}
