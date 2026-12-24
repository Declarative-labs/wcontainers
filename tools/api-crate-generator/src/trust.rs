//! What the marked code of the direct crates assumes of the safe traits the other party implements.
//!
//! A safe trait promises nothing its signature does not hold: a caller's `VolatileBytes` may answer a different `len`
//! on each call, and an implementation's `Clone` may panic. `OTHER_PARTY` lists every safe trait whose implementation
//! comes from the caller of the calling glue or from the implementation behind the serving glue, each method the glue
//! calls, how often one function may ask one value it (`Limit`), and what the glue's marks assume of its answers
//! (nothing but what the type holds).
//!
//! The check follows the VALUE, not the text: every call of such a method that the generator emits is made through a
//! `Model` of the function being emitted (`Model::ask`), which names the value by where it came from (the method's
//! parameter by its place in the metadata, the `Mapped` a Map returned, the implementation's object of the entry), never
//! by the name the emitted text gives it, so a second ask through another name is the same value asked twice. A model
//! records into the generator's `Ledger` when it ends; an ask past its limit, or of a method the list does not name,
//! fails the generator. `check` then reads the written files as a cross-check: the calls of `VolatileBytes` it finds
//! in the generated files must be exactly the ones the models recorded, so an emission that went around the model is
//! found by its count.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

use crate::names::{self, LINE_BREAK, LINE_END};
use crate::rust_types::{BLOCK_CLOSE, BLOCK_OPEN, GENERIC_CLOSE, GENERIC_OPEN, GROUP_CLOSE, GROUP_OPEN, LIST_CLOSE, LIST_OPEN, REFERENCE, STATEMENT_END, TYPE_SEPARATOR, VOLATILE_BYTES};
use crate::tree::{CRATES_FOLDER, DIRECT_FOLDER, RECORDER_FOLDER, RUST_EXTENSION, TESTS_FOLDER};

/// Who writes a trait's implementation that the glue meets.
#[derive(Clone, Copy, Debug)]
pub enum Party {
    /// Safe code calling the calling glue.
    Caller,
    /// The implementation the serving glue serves.
    Implementation,
    /// Neither: only generated glue can implement it, or the glue implements it on its own types.
    ///
    /// Only generated glue can implement a trait holding an `unsafe fn`, which `forbid` refuses elsewhere.
    GlueOnly,
}

/// One safe trait the glue meets, the methods it calls, and how the marked code is kept from relying on its answers.
pub struct Trusted {
    pub name: &'static str,
    pub party: Party,
    /// The methods of it the glue calls, as one string.
    pub called: &'static str,
    /// What the glue holds, whatever the answers.
    ///
    /// Each value is asked once per operation, consistency with another method is never assumed, and a panic, a
    /// re-entrant call or a call that never returns leaves no table or lent buffer in a state a mark relies on.
    pub held: &'static str,
    /// The key a `Model::ask` names this entry by.
    pub key: &'static str,
    /// Each method by name (`*` for every method of the trait) and how often one function may ask one value it.
    pub asks: &'static [(&'static str, Limit)],
}

/// How often one emitted function may ask one value of the other party one method.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Limit {
    /// At most once: the answer is carried, never asked again.
    Once,
    /// Never: the glue does not call it.
    Never,
    /// Any number of times: the glue's own types or the language's, not the other party's code.
    Free,
}

/// Every safe trait of the other party the glue meets.
pub const OTHER_PARTY: &[Trusted] = &[
    Trusted {
        name: "VolatileBytes (the caller's bytes, out)",
        party: Party::Caller,
        called: "len once, write once",
        held: "len asked once before any step of the call; that answer sizes our buffer and is the count the system is told, so write is given no more bytes than len answered; the system writes only our buffer; write runs last, after every object is adopted; no lock or reservation is held while either runs",
        key: "caller-bytes",
        asks: &[("len", Limit::Once), ("write", Limit::Once), ("read", Limit::Never), ("read_at", Limit::Never), ("write_at", Limit::Never), ("read_array_at", Limit::Never), ("write_array_at", Limit::Never)],
    },
    Trusted {
        name: "VolatileBytes (an implementation's Mapped, serving Map and Unmap)",
        party: Party::Implementation,
        called: "len once at Map, read once at Map, write once at Unmap (before the implementation's Unmap)",
        held: "the shadow lent to C is ours, sized by the recorded description and pitches and no longer than the one len; read fills and write takes only buffers of ours no longer than the shadow's length and the one len, so neither asks past the Mapped's end; the Mapped is shielded (its drop caught) from Map's answer to the end of Unmap; the subresource is reserved, not locked, while they run, and a reservation dropped by a panic frees it",
        key: "mapped",
        asks: &[("len", Limit::Once), ("read", Limit::Once), ("write", Limit::Once), ("read_at", Limit::Never), ("write_at", Limit::Never), ("read_array_at", Limit::Never), ("write_array_at", Limit::Never)],
    },
    Trusted {
        name: "every generated API trait (the implementation's methods)",
        party: Party::Implementation,
        called: "each method once per call from C",
        held: "descriptions, kinds and sizes answered from what the glue recorded, never asked again; a method runs under no lock of the glue, with the object held by an Arc; a panic is caught (guarded) and answered E_FAIL; a re-entrant call finds the table as any other call does",
        key: "api-trait",
        asks: &[("*", Limit::Once)],
    },
    Trusted {
        name: "Clone, PartialEq, Eq, Hash of an implementation's objects",
        party: Party::Implementation,
        called: "Hash once per value served; PartialEq of it against each object entered under the same type, kind and hash; never Clone",
        held: "both are asked under no lock and caught (a panicking Hash serves a new object, never entered; a panicking PartialEq is not equal); whatever they answer, the object handed out is one of ours of the value's own type and of the kind asked for, holding a reference; the glue keys its tables by the address of its own words and by role; an object a fixed getter hands out again comes from the record",
        key: "identity",
        asks: &[("clone", Limit::Never), ("eq", Limit::Once), ("ne", Limit::Never), ("hash", Limit::Once)],
    },
    Trusted {
        name: "Drop of an implementation's objects and Mapped",
        party: Party::Implementation,
        called: "when the last reference goes",
        held: "dropped after every lock, inside guarded: a panic is caught and its payload kept, a re-entrant call finds no lock held",
        key: "drop",
        asks: &[("drop", Limit::Once)],
    },
    Trusted {
        name: "slices and Options of plain data and of the calling glue's objects",
        party: Party::GlueOnly,
        called: "len, iter, to_vec",
        held: "a slice's length is the language's; the elements are the generated plain types and the glue's own System types, whose Clone and Hash the glue writes",
        key: "slices",
        asks: &[("*", Limit::Free)],
    },
    Trusted {
        name: "Adopt",
        party: Party::GlueOnly,
        called: "adopt, INTERFACE",
        held: "adopt is an unsafe fn, which no crate under forbid(unsafe_code) can write; the glue calls it only on its own System types",
        key: "adopt",
        asks: &[("adopt", Limit::Free), ("INTERFACE", Limit::Free)],
    },
    Trusted {
        name: "Deref, AsRef, Borrow, Ord of the caller's types",
        party: Party::Caller,
        called: "never",
        held: "no trait signature takes a type bound by them; Found's Deref is the glue's own",
        key: "caller-conversions",
        asks: &[("*", Limit::Never)],
    },
    Trusted {
        name: "Iterator of the caller's types",
        party: Party::Caller,
        called: "never",
        held: "no trait signature takes an iterator",
        key: "caller-iterator",
        asks: &[("*", Limit::Never)],
    },
];

/// What the models of every emitted function recorded: asks per entry and method, and the failures.
#[derive(Default)]
pub struct Ledger {
    /// Per entry key and method, how many asks were emitted in all.
    pub counts: BTreeMap<(String, String), usize>,
    /// How many functions were modeled.
    pub functions: usize,
    /// One line per ask past its limit or of a method the list does not name.
    pub failures: Vec<String>,
}

impl Ledger {
    /// Returns how many asks of `VolatileBytes` methods the models recorded, which the written text must hold exactly.
    ///
    /// They are asks of the caller's bytes and of an implementation's `Mapped`.
    pub fn volatile_bytes_asks(&self) -> usize {
        self.counts.iter().filter(|((key, _), _)| key == "caller-bytes" || key == "mapped").map(|(_, count)| count).sum()
    }
}

/// The generator's model of one function it emits: every ask of the other party, by value.
///
/// It records into the ledger when it is dropped, so that no early return of the emitting code loses its asks.
pub struct Model<'l> {
    ledger: &'l std::cell::RefCell<Ledger>,
    function: String,
    asked: std::cell::RefCell<BTreeMap<(String, &'static str, String), usize>>,
}

/// Returns the limit of `method` in the entry named `key`, or none when the list names neither.
pub fn limit_of(key: &str, method: &str) -> Option<(&'static str, Limit)> {
    let trusted = OTHER_PARTY.iter().find(|trusted| trusted.key == key)?;
    trusted.asks.iter().find(|(name, _)| *name == method).or_else(|| trusted.asks.iter().find(|(name, _)| *name == "*")).map(|(_, limit)| (trusted.key, *limit))
}

impl<'l> Model<'l> {
    /// Returns a model of the function `function` (its place and side), recording into `ledger`.
    pub fn new(ledger: &'l std::cell::RefCell<Ledger>, function: impl Into<String>) -> Model<'l> {
        Model { ledger, function: function.into(), asked: std::cell::RefCell::new(BTreeMap::new()) }
    }

    /// Records one ask of `method` of the entry `key` on the value `value`, and returns `text`, the asking expression.
    ///
    /// The value is named by where it came from, never by the emitted name.
    pub fn ask(&self, value: &str, key: &str, method: &str, text: impl Into<String>) -> String {
        match limit_of(key, method) {
            Some((key, _)) => *self.asked.borrow_mut().entry((value.to_string(), key, method.to_string())).or_default() += 1,
            None => self.ledger.borrow_mut().failures.push(format!("UNLISTED: {}: asks {value}'s {method} of `{key}`, which OTHER_PARTY does not name", self.function)),
        }
        text.into()
    }
}

impl Drop for Model<'_> {
    fn drop(&mut self) {
        let mut ledger = self.ledger.borrow_mut();
        ledger.functions += 1;
        for ((value, key, method), count) in self.asked.borrow().iter() {
            *ledger.counts.entry(((*key).to_string(), method.clone())).or_default() += count;
            match limit_of(key, method).map(|(_, limit)| limit) {
                Some(Limit::Once) if *count > 1 => {
                    let line = format!("ASKED TWICE: {}: asks {value}'s {method} {count} times: the other party's answer may change between calls", self.function);
                    ledger.failures.push(line);
                }
                Some(Limit::Never) => {
                    let line = format!("NEVER ASKED: {}: asks {value}'s {method} {count} times, which the glue never calls", self.function);
                    ledger.failures.push(line);
                }
                _ => {}
            }
        }
    }
}

/// The asks of the hand-written templates: file, function, entry, method, how many.
///
/// The templates are fixed text, read by `template_asks_hold`.
pub const TEMPLATE_ASKS: &[(&str, &str, &str, &str, usize)] = &[
    ("lent.rs", "fill_from", "mapped", "read", 1),
    ("lent.rs", "empty_into", "mapped", "write", 1),
];

/// The asks of an implementation's `Hash` and `PartialEq` in COM's hand-written serving, objects.rs.
///
/// Each row is the file, function, entry, method, the text that asks it, and how many times the function's text holds
/// it; the text is fixed, read by `identity_asks_hold`. `serve` hashes the value once; `equal_of` asks `PartialEq` once
/// per candidate it is given (each candidate is given once: the race loop gives only the objects entered after the last
/// look).
pub const IDENTITY_ASKS: &[(&str, &str, &str, &str, &str, usize)] = &[
    ("objects.rs", "serve", "identity", "hash", ".hash(&mut hasher)", 1),
    ("objects.rs", "equal_of", "identity", "eq", "found.value() == value", 1),
];

/// The methods of `VolatileBytes` the glue may call, and the glue's helpers that call one on their argument.
const METHODS: [&str; 7] = ["len", "read", "write", "read_at", "write_at", "read_array_at", "write_array_at"];
const HELPERS: [(&str, &str); 2] = [(".fill_from(", "read"), (".empty_into(", "write")];

/// One function: its name, its parameters by name and type, and its body, whitespace collapsed.
struct Function {
    name: String,
    parameters: Vec<(String, String)>,
    body: String,
}

/// Returns the position just after the bracket closing the one at `open`.
///
/// The text's string literals are blanked by `without_comments`, so no bracket in a string counts.
fn closing(text: &[u8], open: usize) -> Option<usize> {
    let (opening, close) = match text.get(open)? {
        b'(' => (b'(', b')'),
        b'{' => (b'{', b'}'),
        _ => return None,
    };
    let mut depth = 0_usize;
    for (at, byte) in text.iter().enumerate().skip(open) {
        if *byte == opening {
            depth += 1;
        } else if *byte == close {
            depth -= 1;
            if depth == 0 {
                return Some(at + 1);
            }
        }
    }
    None
}

/// Splits a parameter list at its top-level commas into names and types.
fn parameters(list: &str) -> Vec<(String, String)> {
    let mut parts = Vec::new();
    let (mut depth, mut start) = (0_i32, 0);
    for (at, ch) in list.char_indices() {
        match ch {
            GROUP_OPEN | GENERIC_OPEN | LIST_OPEN | BLOCK_OPEN => depth += 1,
            GROUP_CLOSE | GENERIC_CLOSE | LIST_CLOSE | BLOCK_CLOSE => depth -= 1,
            TYPE_SEPARATOR if depth == 0 => {
                parts.push(&list[start..at]);
                start = at + 1;
            }
            _ => {}
        }
    }
    parts.push(&list[start..]);
    parts
        .into_iter()
        .filter_map(|part| part.split_once(':').map(|(name, ty)| (name.trim().trim_start_matches("mut ").to_string(), ty.trim().to_string())))
        .collect()
}

/// Returns every function of `text` that has a body.
fn functions(text: &str) -> Vec<Function> {
    let flat: String = without_comments(text).split_whitespace().collect::<Vec<_>>().join(" ");
    let bytes = flat.as_bytes();
    let mut found = Vec::new();
    for (at, keyword) in flat.match_indices("fn ") {
        if flat[..at].chars().next_back().is_some_and(names::in_a_word) {
            continue;
        }
        let after = &flat[at + keyword.len()..];
        let name: String = after.chars().take_while(|c| names::in_a_word(*c)).collect();
        let Some(open) = flat[at..].find(GROUP_OPEN).map(|o| o + at) else { break };
        let Some(close) = closing(bytes, open) else { continue };
        // The body opens at the first `{` after the parameters; a `;` first, or neither, means no body (`closing` closes
        // only a bracket).
        let Some((brace, end)) = flat[close..].find([BLOCK_OPEN, STATEMENT_END]).map(|b| b + close).and_then(|brace| closing(bytes, brace).map(|end| (brace, end))) else { continue };
        found.push(Function { name, parameters: parameters(&flat[open + 1..close - 1]), body: flat[brace..end].to_string() });
    }
    found
}

/// Returns whether `word` stands alone at `at` in `text`: no identifier character or `.` before it, none after it.
fn alone(text: &str, at: usize, word: &str) -> bool {
    let before = text[..at].chars().next_back();
    let after = text[at + word.len()..].chars().next();
    !before.is_some_and(|c| names::in_a_word(c) || c == '.') && !after.is_some_and(names::in_a_word)
}

/// The brackets an argument may hold commas inside, opening and closing.
const OPENING_BRACKETS: [char; 3] = [GROUP_OPEN, LIST_OPEN, BLOCK_OPEN];
const CLOSING_BRACKETS: [char; 3] = [GROUP_CLOSE, LIST_CLOSE, BLOCK_CLOSE];
/// What separates two arguments of a call.
const ARGUMENT_SEPARATOR: char = TYPE_SEPARATOR;

/// Returns the first of the comma-separated arguments `text` holds, a comma inside brackets of its own not counting.
fn first_argument(text: &str) -> &str {
    let mut depth = 0_usize;
    for (at, character) in text.char_indices() {
        if OPENING_BRACKETS.contains(&character) {
            depth += 1;
        } else if CLOSING_BRACKETS.contains(&character) {
            depth = depth.saturating_sub(1);
        } else if character == ARGUMENT_SEPARATOR && depth == 0 {
            return &text[..at];
        }
    }
    text
}

/// Returns the trait's methods called on the value named at `at`.
///
/// They are called directly (`name.len()`), on a closure's binding of it (`name.map_or(0, |bytes| bytes.len())`), or on
/// a binding of `if let Some(bytes) = name { .. }`.
fn on_value(body: &str, at: usize, name: &str) -> Vec<&'static str> {
    let bytes = body.as_bytes();
    let after = &body[at + name.len()..];
    let mut found = Vec::new();
    // Directly, or through a combinator whose closure binds it.
    if let Some(rest) = after.strip_prefix('.') {
        // Borrowed first (an optional `&mut` is borrowed so that it can be asked again): the borrow is the value.
        if rest.starts_with("as_ref()") {
            return on_value(body, at, &format!("{name}.as_ref()"));
        }
        let method: String = rest.chars().take_while(|c| names::in_a_word(*c)).collect();
        if let Some(hit) = METHODS.iter().find(|m| **m == method) {
            if rest[method.len()..].starts_with(GROUP_OPEN) {
                found.push(*hit);
            }
            return found;
        }
        let open = at + name.len() + 1 + method.len();
        if bytes.get(open) == Some(&b'(')
            && let Some(close) = closing(bytes, open)
        {
            let inside = &body[open..close];
            if let Some(bar) = inside.find('|') {
                let binding: String = inside[bar + 1..].chars().take_while(|c| *c != '|').collect();
                found.extend(calls_on(inside, binding.trim()));
            }
        }
        return found;
    }
    // A binding of `if let Some(binding) = name { .. }`.
    let before = body[..at].trim_end();
    if let Some(head) = before.strip_suffix('=').map(str::trim_end).and_then(|head| head.strip_suffix(GROUP_CLOSE))
        && let Some(open) = head.rfind("Some(")
    {
        let binding = head[open + "Some(".len()..].trim();
        let brace = at + name.len() + after.find(BLOCK_OPEN).unwrap_or(after.len());
        if after.trim_start().starts_with(BLOCK_OPEN)
            && let Some(close) = closing(bytes, brace)
        {
            found.extend(calls_on(&body[brace..close], binding));
        }
    }
    found
}

/// Returns the trait's methods called on `binding` in `text`.
fn calls_on(text: &str, binding: &str) -> Vec<&'static str> {
    let mut found = Vec::new();
    if binding.is_empty() {
        return found;
    }
    for method in METHODS {
        let call = format!("{binding}.{method}(");
        for (at, _) in text.match_indices(&call) {
            if alone(text, at, binding) {
                found.push(method);
            }
        }
    }
    found
}

/// Returns the text without its line comments and with every string's contents blanked.
///
/// A line comment starts at `//` outside a string literal. Neither a comment's nor a string's names and brackets count.
fn without_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for line in text.lines() {
        let mut in_string = false;
        let mut escaped = false;
        let mut cut = line.len();
        let mut blank: Vec<usize> = Vec::new();
        let chars: Vec<(usize, char)> = line.char_indices().collect();
        for (index, (at, ch)) in chars.iter().enumerate() {
            if in_string {
                if escaped {
                    escaped = false;
                } else if *ch == '\\' {
                    escaped = true;
                } else if *ch == '"' {
                    in_string = false;
                }
                // A string's contents are no code: blanked, so that neither a name nor a bracket in it counts.
                if in_string || escaped {
                    blank.push(*at);
                }
            } else if *ch == '"' {
                in_string = true;
            } else if *ch == '/' && chars.get(index + 1).is_some_and(|(_, next)| *next == '/') {
                cut = *at;
                break;
            }
        }
        let kept: String = line[..cut].char_indices().map(|(at, ch)| if blank.contains(&at) { ' ' } else { ch }).collect();
        out.push_str(&kept);
        out.push(LINE_END);
    }
    out
}

/// Counts the calls of the trait's methods per receiver in one function.
///
/// The receivers are a parameter whose type names `VolatileBytes` (as `on_value` finds them), and any expression passed
/// to `VolatileBytes::m` or to a helper of the glue that calls one.
fn calls(function: &Function) -> BTreeMap<(String, &'static str), usize> {
    let mut counted: BTreeMap<(String, &'static str), usize> = BTreeMap::new();
    let body = function.body.as_str();
    for (name, ty) in &function.parameters {
        if !ty.contains(VOLATILE_BYTES) {
            continue;
        }
        for (at, _) in body.match_indices(name.as_str()) {
            if !alone(body, at, name) {
                continue;
            }
            for method in on_value(body, at, name) {
                *counted.entry((name.clone(), method)).or_default() += 1;
            }
        }
    }
    let bytes = body.as_bytes();
    let mut forms: Vec<(String, &'static str)> = METHODS.iter().map(|method| (format!("VolatileBytes::{method}("), *method)).collect();
    forms.extend(HELPERS.iter().map(|(helper, method)| ((*helper).to_string(), *method)));
    for (form, method) in &forms {
        for (at, found) in body.match_indices(form.as_str()) {
            let open = at + found.len() - 1;
            let Some(close) = closing(bytes, open) else { continue };
            let receiver = first_argument(&body[open + 1..close - 1]).trim().trim_start_matches(REFERENCE).trim().to_string();
            *counted.entry((receiver, *method)).or_default() += 1;
        }
    }
    counted
}

/// Returns the functions of `text` that ask one value the same method twice, as failure lines, and the calls seen.
fn twice(file: &str, text: &str) -> (Vec<String>, usize) {
    let mut failures = Vec::new();
    let mut seen = 0;
    for function in functions(text) {
        for ((receiver, method), count) in calls(&function) {
            seen += count;
            if count > 1 {
                failures.push(format!("ASKED TWICE: {file}: fn {} calls `{receiver}`'s {method} {count} times: the other party's answer may change between calls", function.name));
            }
        }
    }
    (failures, seen)
}

fn direct_files(folder: &Path, files: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    let mut paths: Vec<_> = entries.filter_map(Result::ok).map(|entry| entry.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            // The harness's tests and stand-ins are no glue.
            if !path.ends_with("harness") && !path.ends_with(TESTS_FOLDER) && !path.ends_with(RECORDER_FOLDER) {
                direct_files(&path, files);
            }
        } else if path.extension().is_some_and(|extension| extension == RUST_EXTENSION) && path.components().any(|part| part.as_os_str() == DIRECT_FOLDER) {
            files.push(path);
        }
    }
}

/// Checks every direct crate written under `out`, a folder holding `crates/`.
///
/// It returns the report's section: the list, then the calls seen.
pub fn check(out: &Path, ledger: Option<&Ledger>) -> Result<String, String> {
    let mut report = String::from("OTHER PARTY (safe traits the glue meets; what the marked code holds whatever they answer):\n");
    for trusted in OTHER_PARTY {
        let _ = writeln!(report, "  {} [{:?}]: calls {}; {}", trusted.name, trusted.party, trusted.called, trusted.held);
    }
    let mut files = Vec::new();
    direct_files(&out.join(CRATES_FOLDER), &mut files);
    let mut failures = Vec::new();
    let mut seen = 0;
    let mut template = 0;
    for path in &files {
        let text = std::fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()))?;
        let (found, calls) = twice(&path.display().to_string(), &text);
        failures.extend(found);
        seen += calls;
        // COM's direct crate is the templates' text, copied.
        if path.components().any(|part| part.as_os_str() == "component-object-model") {
            template += calls;
        }
    }
    let _ = writeln!(report, "ASKED ONCE (text, cross-check): {} files of the direct crates, {seen} calls of VolatileBytes found ({template} in the templates), {} asked twice by name", files.len(), failures.len());
    if let Some(ledger) = ledger {
        let _ = writeln!(report, "ASKED ONCE (by value, the generator's model): {} functions modeled, {} failures", ledger.functions, ledger.failures.len());
        for ((key, method), count) in &ledger.counts {
            let limit = limit_of(key, method).map_or("unlisted".to_string(), |(_, limit)| format!("{limit:?}"));
            let _ = writeln!(report, "  {key}.{method}: {count} asks, limit per value and function {limit}");
        }
        for (file, function, key, method, count) in TEMPLATE_ASKS {
            let _ = writeln!(report, "  template {file} fn {function}: {key}.{method} {count}, read from the template's text");
        }
        for (file, function, key, method, _, count) in IDENTITY_ASKS {
            let _ = writeln!(report, "  template {file} fn {function}: {key}.{method} {count}, read from the template's text");
        }
        failures.extend(ledger.failures.iter().cloned());
        // Every VolatileBytes call in the generated files was made through a model: the counts are equal.
        let modeled = ledger.volatile_bytes_asks();
        if modeled + template != seen {
            let found = seen - template;
            let why = match found.cmp(&modeled) {
                std::cmp::Ordering::Greater => "an emission went around `Model::ask`",
                _ => "the models recorded asks the text holds under names the text check cannot follow",
            };
            failures.push(format!("NOT MODELED: the generated files hold {found} calls of VolatileBytes by name and the models recorded {modeled}: {why}"));
        }
    }
    if failures.is_empty() { Ok(report) } else { Err(format!("{report}{}", failures.join(LINE_BREAK))) }
}

#[cfg(test)]
mod tests {
    use super::{IDENTITY_ASKS, Ledger, Model, OTHER_PARTY, TEMPLATE_ASKS, alone, closing, first_argument, functions, on_value, parameters, twice, without_comments};
    use std::cell::RefCell;

    fn failures(asks: &[(&str, &str, &str, &str)]) -> Vec<String> {
        let ledger = RefCell::new(Ledger::default());
        {
            let model = Model::new(&ledger, "test fn");
            for (value, key, method, text) in asks {
                let _ = model.ask(value, key, method, *text);
            }
        }
        ledger.into_inner().failures
    }

    #[test]
    fn a_second_ask_through_another_name_is_the_same_value() {
        // The corner the check of 6f40f3c9d named: the text calls the value `data` once and `alias` once; the model
        // names it by its place in the metadata, so both asks are of one value.
        let found = failures(&[("parameter 2 (pData)", "caller-bytes", "len", "data.len()"), ("parameter 2 (pData)", "caller-bytes", "len", "alias.len()")]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("ASKED TWICE"), "{found:?}");
    }

    /// Checks that each function modeled is counted once, with each ask it makes.
    #[test]
    fn each_function_modeled_is_counted_with_its_asks() {
        let ledger = RefCell::new(Ledger::default());
        for function in ["one", "two", "three"] {
            let _ = Model::new(&ledger, function).ask("parameter 1 (pData)", "caller-bytes", "len", "data.len()");
        }
        let ledger = ledger.into_inner();
        assert_eq!((ledger.functions, ledger.volatile_bytes_asks()), (3, 3));
        assert_eq!(ledger.counts.into_iter().collect::<Vec<_>>(), [(("caller-bytes".to_string(), "len".to_string()), 3)]);
    }

    #[test]
    fn two_values_asked_once_each_pass() {
        let found = failures(&[("parameter 2 (pData)", "caller-bytes", "len", "a.len()"), ("parameter 3 (pOther)", "caller-bytes", "len", "a.len()"), ("parameter 2 (pData)", "caller-bytes", "write", "a.write(&b);")]);
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn every_entry_of_the_list_is_held_by_its_limits() {
        // Each entry asked each of its methods twice on one value: a Once or Never method fails, a Free one passes.
        for trusted in OTHER_PARTY {
            for (method, limit) in trusted.asks {
                let method = if *method == "*" { "any_method" } else { method };
                let found = failures(&[("one value", trusted.key, method, "x"), ("one value", trusted.key, method, "y")]);
                match limit {
                    super::Limit::Free => assert!(found.is_empty(), "{}.{method}: {found:?}", trusted.key),
                    super::Limit::Once => assert!(found.len() == 1 && found[0].starts_with("ASKED TWICE"), "{}.{method}: {found:?}", trusted.key),
                    super::Limit::Never => assert!(found.len() == 1 && found[0].starts_with("NEVER ASKED"), "{}.{method}: {found:?}", trusted.key),
                }
            }
        }
    }

    #[test]
    fn a_never_called_method_asked_once_fails() {
        let found = failures(&[("the implementation's object", "identity", "clone", "found.clone()")]);
        assert!(found.len() == 1 && found[0].starts_with("NEVER ASKED"), "{found:?}");
    }

    #[test]
    fn an_unlisted_trait_or_method_fails() {
        let found = failures(&[("v", "no-such-entry", "len", "v.len()"), ("v", "mapped", "truncate", "v.truncate()")]);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found.iter().all(|line| line.starts_with("UNLISTED")), "{found:?}");
    }

    #[test]
    fn an_implementation_method_asked_twice_in_one_entry_fails() {
        let found = failures(&[("the implementation's object of the entry", "api-trait", "map", "found.value().map()"), ("the implementation's object of the entry", "api-trait", "unmap", "u"), ("the implementation's object of the entry", "api-trait", "map", "again.map()")]);
        assert_eq!(found.len(), 1, "{found:?}");
    }

    #[test]
    fn the_templates_make_the_asks_they_declare() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/component-object-model-direct");
        for (file, function, key, method, count) in TEMPLATE_ASKS {
            let text = std::fs::read_to_string(folder.join(file)).expect("template");
            let bodies: Vec<_> = functions(&text).into_iter().filter(|f| f.name == *function).collect();
            assert_eq!(bodies.len(), 1, "{file} fn {function}");
            let body = &bodies[0];
            let called: usize = body.parameters.iter().filter(|(name, _)| !name.ends_with("self")).map(|(name, _)| body.body.matches(&format!("{name}.{method}(")).count()).sum();
            assert_eq!(called, *count, "{file} fn {function}: {key}.{method}");
            let all: usize = super::METHODS.iter().filter(|m| *m != method).map(|m| body.parameters.iter().map(|(name, _)| body.body.matches(&format!("{name}.{m}(")).count()).sum::<usize>()).sum();
            assert_eq!(all, 0, "{file} fn {function} asks its argument something else");
        }
    }

    #[test]
    fn identity_asks_hold() {
        // COM's serving asks the implementation's Hash and PartialEq exactly where IDENTITY_ASKS says, each within its
        // entry's limit (once per value, and per candidate), and asks Clone and `ne` nowhere.
        let text = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/component-object-model-direct/objects.rs")).expect("template");
        for (file, function, key, method, form, count) in IDENTITY_ASKS {
            assert_eq!(*file, "objects.rs");
            let bodies: Vec<_> = functions(&text).into_iter().filter(|f| f.name == *function).collect();
            assert_eq!(bodies.len(), 1, "{file} fn {function}");
            assert_eq!(bodies[0].body.matches(form).count(), *count, "{file} fn {function}: {key}.{method}");
            assert_eq!(super::limit_of(key, method), Some(("identity", super::Limit::Once)), "{key}.{method}");
        }
        let asked: usize = functions(&text).iter().map(|f| f.body.matches(".hash(").count() + f.body.matches(" == value").count()).sum();
        assert_eq!(asked, IDENTITY_ASKS.len(), "objects.rs asks Hash or PartialEq somewhere IDENTITY_ASKS does not name");
        // The implementation's value is reached only through `value()` and `get()`; neither is cloned or asked `ne`.
        let asked_else: usize = ["value().clone()", "get().clone()", ".ne(", " != value"].iter().map(|form| text.matches(form).count()).sum();
        assert_eq!(asked_else, 0, "objects.rs asks Clone or ne");
    }

    /// Checks `check` over a folder of one direct crate.
    ///
    /// Its report names the calls seen and every template ask, and it fails on a value asked twice, and on calls the
    /// models did not record.
    #[test]
    fn check_reports_what_it_saw_and_fails_on_a_second_ask() {
        let folder = std::env::temp_dir().join(format!("api-crate-generator-trust-{}", std::process::id()));
        let direct = folder.join("crates/planted/implementation/direct");
        std::fs::create_dir_all(&direct).expect("a folder");
        std::fs::write(direct.join(crate::gallium_glue::SERVE_RUST_FILE), "fn f(&self, data: &impl VolatileBytes) { let length = data.len(); }").expect("a file");
        let report = super::check(&folder, None).expect("one ask of one value");
        assert!(report.contains("ASKED ONCE (text, cross-check): 1 files of the direct crates, 1 calls of VolatileBytes found (0 in the templates), 0 asked twice by name"), "{report}");
        let failed = super::check(&folder, Some(&Ledger::default())).expect_err("the models recorded none of the call the text holds");
        assert!(failed.contains("template objects.rs fn serve: identity.hash 1, read from the template's text"), "{failed}");
        assert!(failed.contains("template objects.rs fn equal_of: identity.eq 1, read from the template's text"), "{failed}");
        assert!(failed.contains("NOT MODELED: the generated files hold 1 calls of VolatileBytes by name and the models recorded 0"), "{failed}");
        std::fs::write(direct.join(crate::gallium_glue::SERVE_RUST_FILE), "fn f(&self, data: &impl VolatileBytes) { let a = data.len(); let b = data.len(); }").expect("a file");
        let twice = super::check(&folder, None).expect_err("a value asked twice");
        assert!(twice.contains("ASKED TWICE"), "{twice}");
        std::fs::remove_dir_all(&folder).expect("removed");
    }

    #[test]
    fn a_length_asked_twice_of_the_callers_bytes_fails() {
        // The form the check of 90b14f72a found: the buffer sized by one answer, the system told the other.
        let text = "fn get_data(&self, data: Option<&impl wcontainers_volatile_bytes::VolatileBytes>) -> Result<(), HResult> {
            let Ok(data_length) = usize::try_from(data.map_or(0, |bytes| bytes.len())) else { return Err(E_INVALIDARG); };
            let mut data_buffer = Vec::new();
            let Ok(data_size) = u32::try_from(data.map_or(0, |bytes| bytes.len())) else { return Err(E_INVALIDARG); };
            if let Some(bytes) = data { bytes.write(&data_buffer); }
            Ok(())
        }";
        let (failures, _) = twice("t.rs", text);
        assert_eq!(failures.len(), 1, "{failures:?}");
        assert!(failures[0].contains("`data`'s len 2 times"), "{failures:?}");
    }

    /// Checks that the first argument ends at its first comma outside brackets, of each kind, or is the whole text.
    #[test]
    fn the_first_argument_ends_at_its_own_comma() {
        assert_eq!(first_argument("data, &mut MemoryWriter::new()"), "data");
        assert_eq!(first_argument("data.get_mut(), &mut writer"), "data.get_mut()");
        assert_eq!(first_argument("f(a, b), c"), "f(a, b)");
        assert_eq!(first_argument("[a, b], c"), "[a, b]");
        assert_eq!(first_argument("S { a, b }, c"), "S { a, b }");
        assert_eq!(first_argument("f(g(a, b), c), d"), "f(g(a, b), c)");
        assert_eq!(first_argument("f(a), g(b, c)"), "f(a)");
        assert_eq!(first_argument("&value.data"), "&value.data");
        assert_eq!(first_argument(""), "");
    }

    /// Checks that a helper's ask names its receiver by its first argument alone, whatever follows it.
    #[test]
    fn a_helpers_receiver_is_its_first_argument() {
        let text = "fn f(&self) { shadow.fill_from(&mapped.data, &mut MemoryWriter::new()); shadow.empty_into(data.get_mut(), &mut MemoryWriter::new()); shadow.fill_from(&mapped.data, &mut other); }";
        let (failures, seen) = twice("t.rs", text);
        assert_eq!(seen, 3);
        assert_eq!(failures, ["ASKED TWICE: t.rs: fn f calls `mapped.data`'s read 2 times: the other party's answer may change between calls".to_string()]);
    }

    /// Checks that a receiver is read to its own last bracket, by the trait's path and by a helper of the glue.
    ///
    /// Two receivers that differ only after a comma inside their brackets are two values, each asked once; the same one
    /// asked twice fails under its whole name.
    #[test]
    fn a_receiver_holding_a_comma_is_read_whole() {
        let two = "fn f(&self) { let a = VolatileBytes::len(pick(a, b)); let b = VolatileBytes::len(pick(a, c)); shadow.fill_from(&[d, e], &mut w); shadow.fill_from(&[d, f], &mut w); }";
        assert_eq!(twice("t.rs", two), (Vec::new(), 4));
        let one = "fn f(&self) { let a = VolatileBytes::len(pick(a, b)); let b = VolatileBytes::len(pick(a, b)); shadow.fill_from(&S { d, e }, &mut w); shadow.fill_from(&S { d, e }, &mut x); }";
        let (failures, seen) = twice("t.rs", one);
        assert_eq!(seen, 4);
        let asked = |receiver: &str, method: &str| format!("ASKED TWICE: t.rs: fn f calls `{receiver}`'s {method} 2 times: the other party's answer may change between calls");
        assert_eq!(failures, [asked("S { d, e }", "read"), asked("pick(a, b)", "len")]);
    }

    #[test]
    fn a_length_asked_once_and_carried_passes() {
        let text = "fn get_data(&self, data: Option<&impl VolatileBytes>) -> Result<(), HResult> {
            let Ok(data_length) = usize::try_from(data.map_or(0, |bytes| bytes.len())) else { return Err(E_INVALIDARG); };
            let Ok(data_size) = u32::try_from(data_length) else { return Err(E_INVALIDARG); };
            let _ = \"data.len() in a string is no call {\";
            if let Some(bytes) = data { bytes.write(&data_buffer); }
            Ok(())
        }";
        let (failures, seen) = twice("t.rs", text);
        assert!(failures.is_empty(), "{failures:?}");
        assert_eq!(seen, 2);
    }

    #[test]
    fn an_implementations_bytes_asked_twice_through_the_trait_path_fails() {
        let text = "pub fn map<V>(found: V) { let a = VolatileBytes::len(&value.data); let b = wcontainers_volatile_bytes::VolatileBytes::len(&value.data); shadow.fill_from(&value.data); }";
        let (failures, seen) = twice("t.rs", text);
        assert_eq!(failures.len(), 1, "{failures:?}");
        assert!(failures[0].contains("fn map calls `value.data`'s len 2 times"), "{failures:?}");
        assert_eq!(seen, 3);
    }

    #[test]
    fn another_arguments_length_in_the_same_statement_is_not_the_bytes() {
        let text = "fn f(&self, data: &impl VolatileBytes, views: &[u32]) { let Ok(data_length) = usize::try_from(data.len()) else { return; }; let r = call(if true { data_buffer.as_mut_ptr() } else { null() }, views.len(), data.write(&b)); }";
        let (failures, seen) = twice("t.rs", text);
        assert!(failures.is_empty(), "{failures:?}");
        assert_eq!(seen, 2);
    }

    /// Checks that the bracket closing the one asked is counted past nested pairs of its kind only.
    ///
    /// There is none for a byte that opens nothing, a position past the text, or a bracket never closed.
    #[test]
    fn the_closing_bracket_is_found_past_nested_pairs() {
        // Positions: `f` 0, `(` 1, `a` 2, `,` 3, ` ` 4, `(` 5, `b` 6, `)` 7, `)` 8, ` ` 9, `x` 10.
        assert_eq!(closing(b"f(a, (b)) x", 1), Some(9));
        assert_eq!(closing(b"f(a, (b)) x", 5), Some(8));
        // Positions: `{` 0, `(` 1, `{` 2, `}` 3, `)` 4, `}` 5: a parenthesis inside braces is not counted.
        assert_eq!(closing(b"{({})}", 0), Some(6));
        assert_eq!(closing(b"{({})}", 1), Some(5));
        assert_eq!(closing(b"x(y)", 0), None);
        assert_eq!(closing(b"x(y)", 4), None);
        assert_eq!(closing(b"(()", 0), None);
    }

    /// Checks that a parameter list splits at its top-level commas only, each part into its name and type.
    ///
    /// A name is read without `mut`; a part with no `:` (a receiver) is left out.
    #[test]
    fn a_parameter_list_splits_at_its_top_level_commas() {
        let split = parameters("&self, a: u32, mut b: Vec<(u8, u16)>, c: [u8; 2], d: Option<{ N }>");
        let expected = [("a", crate::rust_types::U32), ("b", "Vec<(u8, u16)>"), ("c", "[u8; 2]"), ("d", "Option<{ N }>")];
        assert_eq!(split, expected.map(|(name, ty)| (name.to_string(), ty.to_string())));
    }

    /// Checks that a word stands alone where no identifier character or `.` comes before it and none comes after it.
    #[test]
    fn a_word_stands_alone_between_non_identifier_characters() {
        assert!(alone("b", 0, "b"));
        assert!(alone("f(b)", 2, "b"));
        assert!(alone("(b.len", 1, "b"));
        assert!(!alone("ab", 1, "b"));
        assert!(!alone("_b", 1, "b"));
        assert!(!alone(".b", 1, "b"));
        assert!(!alone("ba", 0, "b"));
        assert!(!alone("b_", 0, "b"));
    }

    /// Checks that every function with a body is read by its name, its parameters and its body, whitespace collapsed.
    ///
    /// A declaration ending at `;`, one at the end of the text, and a `fn ` inside a longer name are none.
    #[test]
    fn every_function_with_a_body_is_found_by_name_parameters_and_body() {
        let text = "fn one(a: u32) -> u32 {\n    let b = a; b\n}\nfn two(c: u8);\nimpl X { fn three(&self, d: &dyn VolatileBytes) { d.len() } }\nlet my_fn (e) = 1; defn four(f: u8) {} my_fn five(g: u8) { g } fn six(h: u8)";
        let found = functions(text);
        let names: Vec<&str> = found.iter().map(|f| f.name.as_str()).collect();
        assert_eq!(names, ["one", "three"]);
        assert_eq!(found[0].parameters, [("a".to_string(), crate::rust_types::U32.to_string())]);
        assert_eq!(found[0].body, "{ let b = a; b }");
        assert_eq!(found[1].parameters, [("d".to_string(), "&dyn VolatileBytes".to_string())]);
        assert_eq!(found[1].body, "{ d.len() }");
    }

    /// Checks that a method asked of a value through a combinator's closure is found by the closure's binding.
    ///
    /// The closure is read past brackets closed before it, and no further than the combinator's own last one.
    #[test]
    fn a_method_asked_through_a_closures_binding_is_found() {
        let body = "{ x.map_or(0, |bytes| bytes.len()) }";
        assert_eq!(on_value(body, 2, "x"), vec!["len"]);
        assert_eq!(on_value("{ x.map_or(f(0), |bytes| bytes.len()) }", 2, "x"), vec!["len"]);
        assert_eq!(on_value("{ x.map_or(f(0), 1) + g(|bytes| bytes.len()) }", 2, "x"), Vec::<&str>::new());
    }

    /// Checks that a method asked of a value's binding is found past a block closed before it, in the binding's own block.
    #[test]
    fn a_method_asked_of_a_binding_is_found_in_its_whole_block() {
        let body = "{ if let Some(bytes) = x { if y { z() } bytes.len(); } bytes.write(w) }";
        assert_eq!(on_value(body, body.find('x').expect("the value"), "x"), vec!["len"]);
    }

    /// Checks that a parameter's type is read to its own last bracket, past a tuple's.
    #[test]
    fn a_function_of_a_tuple_parameter_is_read_whole() {
        let found = functions("fn f(a: (u8, u16), b: u32) { a.0 }");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].parameters, [("a", "(u8, u16)"), ("b", crate::rust_types::U32)].map(|(name, ty)| (name.to_string(), ty.to_string())));
        assert_eq!(found[0].body, "{ a.0 }");
    }

    /// Checks that a line comment is cut at its `//` and a string's contents are blanked, its quotes kept.
    ///
    /// A lone `/` and a `//` in a string are no comment, and an escaped quote does not end its string.
    #[test]
    fn comments_are_cut_and_string_contents_blanked() {
        assert_eq!(without_comments("a / b // c.len()\n\"//\" d"), "a / b \n\"  \" d\n");
        assert_eq!(without_comments("\"a\\\"b\" c"), "\"    \" c\n");
    }

    /// Checks that `check` names how many calls the text holds and how many the models recorded, and which holds more.
    ///
    /// The templates' calls are counted apart.
    #[test]
    fn check_says_which_side_holds_more_calls() {
        let folder = std::env::temp_dir().join(format!("api-crate-generator-trust-sides-{}", std::process::id()));
        let com = folder.join("crates/component-object-model/implementation/direct");
        let planted = folder.join("crates/planted/implementation/direct");
        std::fs::create_dir_all(&com).expect("a folder");
        std::fs::create_dir_all(&planted).expect("a folder");
        std::fs::write(com.join("lent.rs"), "fn f(&self, data: &impl VolatileBytes) { let length = data.len(); }").expect("a file");
        std::fs::write(planted.join(crate::gallium_glue::SERVE_RUST_FILE), "fn g(&self, data: &impl VolatileBytes) { let length = data.len(); }").expect("a file");
        let more_in_text = super::check(&folder, Some(&Ledger::default())).expect_err("one call the models did not record");
        assert!(more_in_text.contains("2 calls of VolatileBytes found (1 in the templates)"), "{more_in_text}");
        assert!(more_in_text.contains("NOT MODELED: the generated files hold 1 calls of VolatileBytes by name and the models recorded 0: an emission went around `Model::ask`"), "{more_in_text}");
        let ledger = RefCell::new(Ledger::default());
        {
            let model = Model::new(&ledger, "test fn");
            let _ = model.ask("parameter 2 (pData)", "caller-bytes", "len", "data.len()");
            let _ = model.ask("parameter 3 (pOther)", "caller-bytes", "len", "other.len()");
            let _ = model.ask("parameter 4 (pThird)", "caller-bytes", "len", "third.len()");
        }
        let more_in_models = super::check(&folder, Some(&ledger.into_inner())).expect_err("asks the text does not hold");
        assert!(more_in_models.contains("NOT MODELED: the generated files hold 1 calls of VolatileBytes by name and the models recorded 3: the models recorded asks the text holds under names the text check cannot follow"), "{more_in_models}");
        std::fs::remove_dir_all(&folder).expect("removed");
    }

    #[test]
    fn a_helper_that_reads_twice_fails() {
        let text = "fn fill(&self, source: &impl VolatileBytes) { let _ = source.read(&mut a); let _ = source.read(&mut b); }";
        assert_eq!(twice("t.rs", text).0.len(), 1);
    }
}
