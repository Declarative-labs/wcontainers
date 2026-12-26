//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! What C reads of each call by the header's own names, held to what the implementation received and answered.
//!
//! C stands between the two glues, compiled against the headers themselves, and notes each argument and each field by its documented name
//! (tests/documented of each direct crate). A note is `C`, the method, `in` or `out`, the documented path, `=`, and what C read there.
//!
//! Each value the implementation received is one C read by the same name, less what a Rust name leaves out of a header's; each value C read
//! and the implementation did not is how many a list holds, or of a member of a union that is not the one chosen; and each part of an answer
//! is one of the values C read of what the call handed out, in their documented order.

use std::collections::{BTreeMap, BTreeSet};

use super::exceptions::{ANSWER, READ_BY_C_ALONE, named_of};
use super::interfaces::{
    HELD_BYTES, IN_PART, Interfaces, Method, RESULT, Type, key_of, letters, part_of,
};
use super::said::{Said, told};
use super::whole::{
    Call, Found, Leaf, Listed, Shown, bare, calls, differences_from, methods_of, own_line,
    read_answer, read_arguments,
};
use super::{is_of_c, logged_lines, of_c};

/// What a value read after the serving glue was called is noted as.
const HANDED_OUT: &str = "out";
/// The object a method is called on, which each call's notes start with.
const THIS: &str = "This";
/// What a function returns, noted before what it hands out through its pointers.
const RETURNED: &str = "return";
/// The one field of a descriptor's handle.
const HANDLE: &str = ".ptr";
/// How C notes a pointer to nothing, one to memory the header says no more of, and how many elements a list holds.
const NULL: &str = "null";
const MEMORY: &str = "memory";
const LIST: &str = "list ";
/// How C notes how many elements there is room for, where a list is written.
const ROOM: &str = "room ";
/// How many elements a list that is none holds.
const NO_ELEMENTS: &str = "0";
const FLOAT: &str = "float ";
const TEXT: &str = "text ";
const ID: &str = "id ";
/// What the documented name of a member of a union is noted after, and the mark before an element's place in a list.
const OF_A_UNION: char = '|';
const OPENING: char = '[';
/// What a pointer's name starts with in the headers' own notation, and no Rust name does.
const POINTERS: [&str; 2] = ["pp", "p"];
/// What the Rust name of a member the header leaves unnamed starts with.
const UNNAMED: &str = "anonymous";

/// What a line that tells where the header puts an entry of a table starts with, and what stands between the method and the place.
const ENTRY: &str = "C entry ";
const AT: &str = " at ";

/// Returns each entry of a table that lies elsewhere than where the header puts the method of its name, and each of the header's that no table has.
///
/// `laid_out` are the tables' entries as each API's glues lay them out: the table's interface, the method's documented path, and how many bytes
/// into the table it is. `noted` is what C notes of the header's own (between.h's `HEADER_TABLES`).
pub fn entries_misplaced(laid_out: &[&[(&str, &str, usize)]], noted: &[String]) -> Vec<String> {
    let places = noted
        .iter()
        .filter_map(|line| line.strip_prefix(ENTRY)?.split_once(AT));
    let mut of_none: BTreeMap<&str, &str> = places.collect();
    let header = of_none.clone();
    let mut found = Vec::new();
    for (table, method, at) in laid_out.iter().copied().flatten() {
        of_none.remove(method);
        if header.get(method) != Some(&at.to_string().as_str()) {
            found.push(Said::LiesElsewhere.of(table, format!("{method} at {at}")));
        }
    }
    found.extend(
        of_none
            .into_keys()
            .map(|method| Said::InNoTable.of(method, "")),
    );
    told(found)
}

/// Returns C's notes, a line each.
pub fn lines_of(notes: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(notes)
        .lines()
        .map(str::to_string)
        .collect()
}

/// One value C read: the key of its documented path, whether it is of a member of a union, and what C read.
#[derive(Clone, Debug, PartialEq)]
struct Note<'a> {
    key: String,
    in_a_union: bool,
    value: &'a str,
}

/// Returns the key of the path `path`, documented or ours, which both share: each name in letters alone, less a pointer's prefix, and none of a
/// member the header leaves unnamed.
fn path_key(path: &str) -> String {
    let named = |part: &str| {
        let part = part.trim_start_matches(OF_A_UNION);
        let capital = |rest: &&str| rest.starts_with(|first: char| first.is_ascii_uppercase());
        letters(
            POINTERS
                .iter()
                .find_map(|prefix| part.strip_prefix(prefix).filter(capital))
                .unwrap_or(part),
        )
    };
    path.split(IN_PART)
        .filter(|part| !part.starts_with(UNNAMED))
        .map(named)
        .collect::<Vec<_>>()
        .join(&IN_PART.to_string())
}

/// Returns the key of what the value at `key` is in: a structure, or a call.
fn owner(key: &str) -> &str {
    key.rsplit_once(IN_PART).map_or("", |(owner, _)| owner)
}

/// Returns what C read of the call of `place` among the lines `received`: what it was given, and what it handed out.
///
/// It is the last of the calls of it made one after another: a list is asked how many it holds first. (The calling glue may call another
/// method before, and an object answered is asked which it is after.)
fn notes_of<'a>(received: &[&'a str], place: &str) -> [Vec<Note<'a>>; 2] {
    let mut notes = [Vec::new(), Vec::new()];
    let read = received
        .iter()
        .filter(|line| is_of_c(line))
        .map(|line| of_c(line, place))
        .skip_while(Option::is_none);
    for (way, path, value) in read.map_while(|note| note) {
        let at = usize::from(way == HANDED_OUT);
        if at == 0 && !notes[1].is_empty() {
            notes = [Vec::new(), Vec::new()];
        }
        notes[at].push(Note {
            key: path_key(path),
            in_a_union: path.contains(OF_A_UNION),
            value,
        });
    }
    notes
}

/// Returns whether what C read is the value `leaf`, as the implementation wrote it down.
fn is_read(note: &str, leaf: &Leaf) -> bool {
    let numbers = |text: &str| {
        text.split(|character: char| !character.is_ascii_alphanumeric())
            .filter_map(|word| word.parse::<u64>().ok())
            .collect::<Vec<_>>()
    };
    if leaf.ty == HELD_BYTES {
        return [LIST, ROOM]
            .iter()
            .any(|kind| note.strip_prefix(kind) == Some(&leaf.text));
    }
    if let Some(bits) = note.strip_prefix(FLOAT) {
        return bits.parse().ok() == leaf.text.parse::<f32>().ok().map(f32::to_bits);
    }
    if let Some(id) = note.strip_prefix(ID) {
        return numbers(id) == numbers(&leaf.text);
    }
    note.strip_prefix(TEXT).unwrap_or(note) == leaf.text
}

/// What C read for each name the implementation gives an object, a descriptor or an address it received, by what C read.
type Named = BTreeMap<String, BTreeSet<String>>;

/// Holds the values `shown`, whose paths start with `root`, to the notes `read`, and returns the places of those read that a value shown is; the
/// part of each that is not is told by `say`.
fn hold(
    shown: &Shown<'_>,
    root: &str,
    read: &[Note<'_>],
    named: &mut Named,
    mut say: impl FnMut(&str),
) -> BTreeSet<usize> {
    let mut held = BTreeSet::new();
    let key = |path: &str| {
        path_key(
            path.strip_prefix(root)
                .unwrap_or(path)
                .trim_start_matches(IN_PART),
        )
    };
    let find = |key: &str, is_it: &dyn Fn(&str) -> bool| {
        read.iter()
            .position(|note| note.key == key && is_it(note.value))
    };
    let mut told = |path: &str, found: Option<usize>| match found {
        Some(at) => drop(held.insert(at).then_some(())),
        None => say(path),
    };
    for (path, name) in &shown.named_at {
        let key = key(path);
        let is_given = |value: &str| value != NULL;
        let found = find(&key, &is_given).or_else(|| find(&format!("{key}{HANDLE}"), &is_given));
        if let Some(at) = found {
            named
                .entry(read[at].value.to_string())
                .or_default()
                .insert(name.clone());
        }
        told(path, found);
    }
    // (An index in a heap is part of the name of a descriptor, and an id's bytes of the id.)
    let is_within = |path: &str, of: &str| {
        path.strip_prefix(of)
            .is_some_and(|rest| rest.starts_with(IN_PART))
    };
    for leaf in shown.leaves.iter().filter(|leaf| {
        !shown
            .named_at
            .iter()
            .any(|(path, _)| is_within(&leaf.path, path))
    }) {
        let key = key(&leaf.path);
        // The elements of memory the header says no more of: C reads that there is some.
        let is_in_memory = key
            .rsplit_once(OPENING)
            .is_some_and(|(list, _)| find(list, &|value| value == MEMORY).is_some());
        if !is_in_memory {
            told(&leaf.path, find(&key, &|value| is_read(value, leaf)));
        }
    }
    for path in &shown.nones {
        told(path, find(&key(path), &|value| value == NULL));
    }
    for Listed { path, count, .. } in shown.lists.iter().filter(|list| {
        !shown
            .leaves
            .iter()
            .any(|leaf| is_within(&list.path, &leaf.path))
    }) {
        let holds = |value: &str| {
            value == MEMORY
                || value
                    .strip_prefix(LIST)
                    .map_or(*count == 0 && value == NULL, |number| {
                        number.parse() == Ok(*count)
                    })
        };
        told(path, find(&key(path), &holds));
    }
    held
}

/// Returns the parts an answer of type `ty` holds, each a value handed out: those of a tuple, or itself.
fn parts_of(ty: &Type) -> usize {
    match ty {
        Type::Named(name, given) if name == RESULT => given.first().map_or(1, parts_of),
        Type::Tuple(parts) => parts.len(),
        _ => 1,
    }
}

/// Returns whether the note `note`, of a value the implementation was not given, is one of those `arguments` and `given` tell of themselves: how
/// many elements a list beside it holds or has room for, the bytes lent as they were, or a member of a union that is not the one chosen.
fn is_told(note: &Note<'_>, given: &[Note<'_>], arguments: &Shown<'_>) -> bool {
    let counts = |key: &str, count: &str| owner(key) == owner(&note.key) && count == note.value;
    let lent = || arguments.leaves.iter().filter(|leaf| leaf.ty == HELD_BYTES);
    let is_a_count = arguments
        .lists
        .iter()
        .any(|list| counts(&path_key(&list.path), &list.count.to_string()))
        || arguments
            .nones
            .iter()
            .any(|none| counts(&path_key(none), NO_ELEMENTS))
        || given.iter().any(|list| {
            list.value
                .strip_prefix(ROOM)
                .is_some_and(|count| counts(&list.key, count))
        })
        || lent().any(|leaf| counts(&path_key(&leaf.path), &leaf.text));
    let is_lent = lent().any(|leaf| {
        note.key
            .strip_prefix(&path_key(&leaf.path))
            .is_some_and(|rest| rest.starts_with(OPENING))
    });
    note.in_a_union || note.value.starts_with(ROOM) || is_a_count || is_lent
}

/// Holds the call `call` of `method` to what C read of it.
fn hold_call(
    interfaces: &Interfaces,
    call: &Call<'_>,
    method: &Method,
    named: &mut Named,
    found: &mut Found,
) {
    let place = call.place;
    // (A call a glue answers itself reaches no implementation: the drives through both glues hold which.)
    let Some((own, _)) = own_line(call.received, place) else {
        return;
    };
    let [given, handed_out] = notes_of(&logged_lines(call.received), place);
    if given.is_empty() && handed_out.is_empty() {
        return found.say(place, "", Said::NotReadByC);
    }
    let mut arguments = read_arguments(Shown::new(interfaces, &own), method, call.kind);
    // The object it is called on is C's `This`.
    if let Some((path, _)) = arguments
        .named_at
        .last_mut()
        .filter(|_| call.kind.is_some())
    {
        *path = THIS.to_string();
    }
    let held = hold(&arguments, "", &given, named, |part| {
        found.say(place, part, Said::NotWhatCReads)
    });
    for (_, note) in given
        .iter()
        .enumerate()
        .filter(|(at, note)| !held.contains(at) && !is_told(note, &given, &arguments))
    {
        found.say(
            place,
            &format!("{}={}", note.key, note.value),
            Said::ReadByCAlone,
        );
    }
    // Each part of the answer is one of the values handed out, after the part before it.
    let Some(answer) = call.answer.map(bare) else {
        return;
    };
    let answer = read_answer(interfaces, &answer, &method.answer);
    let mut outs: Vec<(String, Vec<Note<'_>>)> = Vec::new();
    let is_a_status = matches!(&method.answer, Type::Named(name, _) if name == RESULT);
    for note in handed_out
        .iter()
        .filter(|note| !(is_a_status && note.key == RETURNED))
    {
        let (out, within) = note
            .key
            .split_at(note.key.find([IN_PART, OPENING]).unwrap_or(note.key.len()));
        if outs.last().is_none_or(|(last, _)| last != out) {
            outs.push((out.to_string(), Vec::new()));
        }
        if let Some((_, values)) = outs.last_mut() {
            values.push(Note {
                key: within.trim_start_matches(IN_PART).to_string(),
                ..note.clone()
            });
        }
    }
    let parts = parts_of(&method.answer);
    let mut outs = outs.iter();
    for at in 0..parts {
        let root = if parts > 1 {
            part_of(ANSWER, at)
        } else {
            ANSWER.to_string()
        };
        let part = answer.within(&root);
        let is_it = |(_, values): &(String, Vec<Note<'_>>)| {
            let mut whole = true;
            hold(&part, &root, values, &mut Named::default(), |_| {
                whole = false
            });
            whole
        };
        if !part.is_empty() && !outs.any(is_it) {
            found.say(place, &root, Said::NotHandedOut);
        }
    }
}

/// Returns each value of the drive `lines` of the API `alias`'s suite that C reads otherwise, but those `READ_BY_C_ALONE` names, and each it names
/// that C reads as it is.
pub(crate) fn differences(alias: &str, lines: &[String]) -> Vec<String> {
    differences_from(misread(alias, lines), &named_of(READ_BY_C_ALONE, alias))
}

/// Returns each value of the drive `lines` of the API `alias`'s suite that C reads otherwise (`differences`).
pub(crate) fn misread(alias: &str, lines: &[String]) -> Found {
    let interfaces = Interfaces::of_every_api();
    let methods = methods_of(&interfaces, alias);
    let mut found = Found::default();
    let mut named = Named::default();
    for call in calls(lines) {
        if let Some((method, _)) = methods.get(&key_of(call.place)) {
            hold_call(&interfaces, &call, method, &mut named, &mut found);
        }
    }
    // One address is one object all drive long, though an object has one for each table it answers.
    for (address, names) in named.into_iter().filter(|(_, names)| names.len() > 1) {
        found.say(
            &address,
            &names.into_iter().collect::<Vec<_>>().join(", "),
            Said::OneAddressForTwo,
        );
    }
    found
}

#[cfg(test)]
#[path = "documented_tests.rs"]
mod documented_tests;
