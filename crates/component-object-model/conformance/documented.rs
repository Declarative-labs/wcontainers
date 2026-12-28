//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! What C reads of each call by the header's own names, and what the headers say of each name, held to what the glues have.
//!
//! C stands between the glues (tests/documented of each direct crate). A note is `C`, what it is of, the name of that, the path of the value in it, `=`
//! and the value (between.h). Each is compared here, or told.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::exceptions::{
    ANSWER, LENGTHS_OF_PARAMETERS, OTHER_THAN_THE_HEADERS, READ_BY_C_ALONE, READY_OR_NOT, named_of,
};
use super::interfaces::{
    Constant, HELD_BYTES, IN_PART, INTERFACE_ID, Interfaces, LIST, Method, NUMBERS, Number, RESULT,
    Type, constants_of, exports_of, key_of, letters, part_of,
};
use super::otherwise::code;
use super::said::{Said, told};
use super::whole::{
    ANSWERED, Call, FAILED, Found, Leaf, Listed, Shown, bare, calls, differences_from, holds_bytes,
    methods_of, read_answer, read_arguments,
};
use super::{OF_C, is_of_c, logged_lines, place_of};

/// A word of C's notes: what a note is of, or how a value starts that is no number.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Word {
    /// Of a call: what it was given, and what it handed out.
    Given,
    HandedOut,
    /// Of what the headers declare: where an entry of a table lies, and whether a function is of the type given for it.
    Entry,
    Type,
    /// A constant's value, and how many elements an array has.
    Constant,
    Length,
    /// A structure's size and alignment, and where a field lies.
    Size,
    Alignment,
    Field,
    /// Of a word a note may hold.
    Itself,
    /// A pointer to nothing, and one to memory the header says no more of.
    Nothing,
    Memory,
    Object,
    Text,
    Id,
    /// A list of as many elements, and one there is room for.
    List,
    Room,
    /// A float and a double, by their bits.
    Float,
    Double,
}

/// Each word as C writes it.
const WORDS: &[(Word, &str)] = &[
    (Word::Given, "in"),
    (Word::HandedOut, "out"),
    (Word::Entry, "entry"),
    (Word::Type, "type"),
    (Word::Constant, "constant"),
    (Word::Length, "length"),
    (Word::Size, "size"),
    (Word::Alignment, "alignment"),
    (Word::Field, "field"),
    (Word::Itself, "word"),
    (Word::Nothing, "null"),
    (Word::Memory, "memory"),
    (Word::Object, "object"),
    (Word::Text, "text"),
    (Word::Id, "id"),
    (Word::List, "list"),
    (Word::Room, "room"),
    (Word::Float, "float"),
    (Word::Double, "double"),
];

impl Word {
    /// Returns the word C writes as `text`.
    fn of(text: &str) -> Option<Word> {
        WORDS
            .iter()
            .find(|(_, written)| *written == text)
            .map(|(word, _)| *word)
    }

    /// Returns the word as C writes it.
    fn text(self) -> &'static str {
        WORDS
            .iter()
            .find(|(word, _)| *word == self)
            .map_or("", |(_, written)| written)
    }

    /// Returns whether `value` is this word alone.
    fn is(self, value: &str) -> bool {
        value == self.text()
    }

    /// Returns the word followed by `value`, as C writes a value of two parts.
    fn with(self, value: impl std::fmt::Display) -> String {
        format!("{} {value}", self.text())
    }
}

/// The marks between the parts of a note, and before its value.
const BETWEEN: char = ' ';
const BEFORE_A_VALUE: char = '=';

/// The object a method is called on, which each call's notes start with.
const THIS: &str = "This";
/// What a function returns, noted before what it hands out through its pointers.
const RETURNED: &str = "return";
/// The pointer C writes a structure through that a method returns: C notes that it returns that pointer.
const RETURNED_THROUGH: &str = "retval";
/// The one field of a descriptor's handle.
const HANDLE: &str = ".ptr";
/// How many elements a list that is none holds, and each byte the suite lends before a call.
const NOTHING: &str = "0";
/// The statuses S_OK and S_FALSE (<https://learn.microsoft.com/windows/win32/learnwin32/error-handling-in-com>), and what is right.
const S_OK: &str = "0";
const S_FALSE: &str = "1";
const RIGHT: &str = "1";
/// How the answer that what was asked for was not ready is shown.
const NOT_READY: &str = "Ok(false)";
/// How a negative number starts.
const NEGATIVE: char = '-';
/// How an answer shows a Boolean.
const TRUE: &str = "true";
const FALSE: &str = "false";
/// What stands between the names of one address.
const NAMES_BETWEEN: &str = ", ";
/// The mark before an element's place in a list.
const OPENING: char = '[';
/// What a pointer's name starts with in the headers' own notation, and no Rust name does.
const POINTERS: &[&str] = &["pp", "p"];
/// What the Rust name of a member the header leaves unnamed starts with.
const UNNAMED: &str = "anonymous";
/// What stands before the object a call was logged on, and after its kind.
const ON: &str = " on #";
const AFTER_A_KIND: char = '@';

/// A line of C's: what it is a note of, the name of that, the path of the value in it (none: all of it), and the value.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Note<'a> {
    of: Word,
    name: &'a str,
    path: &'a str,
    value: &'a str,
}

/// Returns the note `line` is; none of a line that is of no note's form.
fn note_of(line: &str) -> Option<Note<'_>> {
    let (of, rest) = line.strip_prefix(OF_C)?.split_once(BETWEEN)?;
    let (named, value) = rest.split_once(BEFORE_A_VALUE)?;
    let (name, path) = named.split_once(BETWEEN).unwrap_or((named, ""));
    Some(Note {
        of: Word::of(of)?,
        name,
        path,
        value,
    })
}

/// Returns C's notes, a line each.
pub fn lines_of(notes: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(notes)
        .lines()
        .map(str::to_string)
        .collect()
}

/// Returns each word C may write that none reads, and each read that C never writes: `noted` are its notes of the words (between_words).
pub fn words_differing(noted: &[String]) -> Vec<String> {
    let written: BTreeSet<&str> = noted
        .iter()
        .filter_map(|line| note_of(line))
        .filter(|note| note.of == Word::Itself)
        .map(|note| note.name)
        .collect();
    let read: BTreeSet<&str> = WORDS.iter().map(|(_, word)| *word).collect();
    let none_reads = written
        .difference(&read)
        .map(|word| Said::WordNotRead.of(word, ""));
    told(
        none_reads.chain(
            read.difference(&written)
                .map(|word| Said::WordNotWritten.of(word, "")),
        ),
    )
}

/// Where an entry of a table lies: the table's interface, the method's documented path, and the bytes before it (a direct crate's `ENTRIES`).
type Entry<'a> = (&'a str, &'a str, usize);
/// How a structure is laid out: its name, its size and alignment, and where each field lies (a direct crate's `LAYOUTS`).
type Layout<'a> = (&'a str, [usize; 2], &'a [(&'a str, usize)]);

/// Returns the number `text` is, in as many bits as C passes it in: 32 where they hold it, whatever its sign; none of what is no number.
fn bits_of(text: &str) -> Option<u64> {
    let number: i128 = text.parse().ok()?;
    let in_32_bits = i32::try_from(number)
        .ok()
        .map(i32::cast_unsigned)
        .or(u32::try_from(number).ok());
    in_32_bits
        .map(u64::from)
        .or(i64::try_from(number).ok().map(i64::cast_unsigned))
        .or(u64::try_from(number).ok())
}

impl Constant<'_> {
    /// Returns its value as C notes it; none of one that is no text, no id and no number.
    fn noted(&self) -> Option<String> {
        if let Some(text) = self.text() {
            return Some(Word::Text.with(text));
        }
        if let Some(id) = self.id() {
            return Some(
                Word::Id.with(
                    id.iter()
                        .map(i128::to_string)
                        .collect::<Vec<_>>()
                        .join(&BETWEEN.to_string()),
                ),
            );
        }
        match self.number()? {
            Number::Whole(number) => Some(number.to_string()),
            Number::Float(value) => Some(Word::Float.with(value.to_bits())),
            Number::Double(value) => Some(Word::Double.with(value.to_bits())),
        }
    }
}

/// What tells a structure's alignment from its size.
const ALIGNED_AT: &str = "aligned at ";

/// What the headers say of each name, by what it is said of; what nothing here was held to yet; and what is found wrong of the glues' own.
struct Facts {
    declared: BTreeMap<(Word, String), String>,
    unused: BTreeSet<(Word, String)>,
    found: Found,
}

impl Facts {
    /// Holds what is `ours` of `name`, in `within` of it, to what the headers say.
    fn hold(&mut self, of: Word, name: &str, within: &str, ours: &str) {
        let key = (of, name.to_string());
        self.unused.remove(&key);
        let is_same = |declared: &str| {
            declared == ours || bits_of(declared).is_some_and(|bits| Some(bits) == bits_of(ours))
        };
        match self.declared.get(&key) {
            Some(declared) if is_same(declared) => {}
            Some(declared) => self.found.say(
                name,
                &format!("{within}{ours} and {declared}"),
                Said::OtherThanTheHeader,
            ),
            None => self.found.say(name, of.text(), Said::NotInTheHeaders),
        }
    }
}

/// Returns each thing both glues take from the generator's table that the headers have otherwise, and each they have that is of nothing here.
///
/// It is of the APIs `aliases`, the last the one tested: their constants, their tables' `entries`, their functions' types and their structures'
/// `layouts`. `noted` is what C notes of the headers (between_facts).
pub fn facts_differing(
    aliases: &[&str],
    entries: &[&[Entry<'_>]],
    layouts: &[&[Layout<'_>]],
    noted: &[String],
) -> Vec<String> {
    let mut found = Found::default();
    let mut declared: BTreeMap<(Word, String), String> = BTreeMap::new();
    for line in noted {
        match note_of(line).filter(|note| note.path.is_empty()) {
            Some(note) => {
                drop(declared.insert((note.of, note.name.to_string()), note.value.to_string()))
            }
            None => found.say(line, "", Said::NoFact),
        }
    }
    let lengths = LENGTHS_OF_PARAMETERS
        .iter()
        .filter(|(alias, ..)| aliases.contains(alias));
    declared.extend(
        lengths
            .map(|(_, name, length)| ((Word::Length, (*name).to_string()), (*length).to_string())),
    );
    let mut facts = Facts {
        unused: declared.keys().cloned().collect(),
        declared,
        found,
    };
    for (table, method, at) in entries.iter().copied().flatten() {
        facts.hold(
            Word::Entry,
            method,
            &format!("in the table of {table} at "),
            &at.to_string(),
        );
        facts.hold(Word::Type, method, "", RIGHT);
    }
    for export in aliases.iter().flat_map(|alias| exports_of(alias)) {
        facts.hold(Word::Type, export, "", RIGHT);
    }
    for (structure, [size, alignment], fields) in layouts.iter().copied().flatten() {
        facts.hold(Word::Size, structure, "", &size.to_string());
        facts.hold(
            Word::Alignment,
            structure,
            ALIGNED_AT,
            &alignment.to_string(),
        );
        for (field, at) in *fields {
            facts.hold(Word::Field, &part_of(structure, field), "", &at.to_string());
        }
    }
    for constant in aliases.iter().flat_map(|alias| constants_of(alias)) {
        let of = if constant.is_a_length() {
            Word::Length
        } else {
            Word::Constant
        };
        facts.hold(
            of,
            constant.documented,
            "",
            &constant.noted().unwrap_or_default(),
        );
    }
    let Facts {
        unused, mut found, ..
    } = facts;
    unused
        .iter()
        .for_each(|(of, name)| found.say(name, of.text(), Said::OfNothingHere));
    differences_from(
        found,
        &named_of(OTHER_THAN_THE_HEADERS, aliases.last().unwrap_or(&"")),
    )
}

/// One value C read of a call: the key of its documented path, and what C read there.
#[derive(Clone, Debug, PartialEq)]
struct Read<'a> {
    key: String,
    value: &'a str,
}

impl Read<'_> {
    /// Returns the value as it is told.
    fn shown(&self) -> String {
        format!("{}{BEFORE_A_VALUE}{}", self.key, self.value)
    }

    /// Returns the number after `word`; none of a value of another word.
    fn after(&self, word: Word) -> Option<&str> {
        self.value.strip_prefix(word.text())?.strip_prefix(BETWEEN)
    }

    /// Returns whether it and `other` are two values of one structure, or of one call.
    fn is_beside(&self, other: &Read<'_>) -> bool {
        owner(&self.key) == owner(&other.key)
    }

    /// Returns whether it is a pointer to nothing.
    fn is_nothing(&self) -> bool {
        Word::Nothing.is(self.value)
    }
}

/// One call C was asked for: its method, what C read of what it was given, and of what it handed out.
#[derive(Debug, Default, PartialEq)]
struct Asked<'a> {
    place: &'a str,
    given: Vec<Read<'a>>,
    handed_out: Vec<Read<'a>>,
}

impl Asked<'_> {
    /// Returns whether the call failed: the status it returned is negative.
    fn has_failed(&self) -> bool {
        self.handed_out
            .iter()
            .any(|read| read.key == RETURNED && read.value.starts_with(NEGATIVE))
    }

    /// Returns whether this call is asked how many elements a list holds, which `next` then has room for.
    fn is_how_many(&self, next: &Asked<'_>) -> bool {
        let is_none = |key: &str| {
            self.given
                .iter()
                .any(|read| read.key == key && read.is_nothing())
        };
        self.place == next.place
            && next
                .given
                .iter()
                .any(|read| read.after(Word::Room).is_some() && is_none(&read.key))
    }
}

/// Returns the calls C was asked for, in order, by its notes `lines`; each line that is no note of a call is told by `say`.
fn asked<'a>(lines: &[&'a str], mut say: impl FnMut(&str)) -> Vec<Asked<'a>> {
    let mut asked: Vec<Asked<'a>> = Vec::new();
    for line in lines {
        let Some(note) = note_of(line).filter(|note| {
            [Word::Given, Word::HandedOut].contains(&note.of) && !note.path.is_empty()
        }) else {
            say(line);
            continue;
        };
        let is_given = note.of == Word::Given;
        // (What a call is given comes before what it hands out, the object it is called on first.)
        let is_anew = |last: &Asked<'_>| {
            last.place != note.name
                || is_given && (note.path == THIS || !last.handed_out.is_empty())
        };
        if asked.last().is_none_or(is_anew) {
            asked.push(Asked {
                place: note.name,
                ..Asked::default()
            });
        }
        if let Some(last) = asked.last_mut() {
            let reads = if is_given {
                &mut last.given
            } else {
                &mut last.handed_out
            };
            reads.push(Read {
                key: path_key(note.path),
                value: note.value,
            });
        }
    }
    asked
}

/// Returns the key a documented path and ours share: each name in letters alone, less a pointer's prefix and any unnamed member.
fn path_key(path: &str) -> String {
    let named = |part: &str| {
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

/// Returns whether what C read is the value `leaf`, as the implementation wrote it down.
fn is_read(read: &str, leaf: &Leaf) -> bool {
    let numbers = |text: &str| {
        text.split(|character: char| !character.is_ascii_alphanumeric())
            .filter_map(|word| word.parse::<u64>().ok())
            .collect::<Vec<_>>()
    };
    let (word, rest) = read
        .split_once(BETWEEN)
        .map_or((None, read), |(word, rest)| (Word::of(word), rest));
    match word {
        Some(Word::List | Word::Room) => leaf.ty == HELD_BYTES && rest == leaf.text,
        Some(Word::Float) => rest.parse().ok() == leaf.text.parse::<f32>().ok().map(f32::to_bits),
        Some(Word::Id) => leaf.ty == INTERFACE_ID && numbers(rest) == numbers(&leaf.text),
        Some(Word::Text) => rest == leaf.text,
        _ => leaf.ty != HELD_BYTES && read == leaf.text,
    }
}

/// What C read for each name the implementation gives an object, a descriptor or an address it received, by what C read.
type Named = BTreeMap<String, BTreeSet<String>>;

/// Holds the values `shown` below `root` to what C `read`, tells each part not read by `say`, and returns the places of those that are.
fn hold(
    shown: &Shown<'_>,
    root: &str,
    read: &[Read<'_>],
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
            .position(|read| read.key == key && is_it(read.value))
    };
    let mut told = |path: &str, found: Option<usize>| match found {
        Some(at) => drop(held.insert(at).then_some(())),
        None => say(path),
    };
    for (path, name) in &shown.named_at {
        let key = key(path);
        let is_given = |value: &str| !Word::Nothing.is(value);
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
            .is_some_and(|(list, _)| find(list, &|value| Word::Memory.is(value)).is_some());
        if !is_in_memory {
            told(&leaf.path, find(&key, &|value| is_read(value, leaf)));
        }
    }
    for path in &shown.nones {
        told(path, find(&key(path), &|value| Word::Nothing.is(value)));
    }
    for Listed { path, count, .. } in shown.lists.iter().filter(|list| {
        !shown
            .leaves
            .iter()
            .any(|leaf| is_within(&list.path, &leaf.path))
    }) {
        let holds = |value: &str| {
            Word::Memory.is(value)
                || value == Word::List.with(count)
                || *count == 0 && Word::Nothing.is(value)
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

/// Returns whether a method that answers `ty` returns a status.
fn returns_a_status(ty: &Type) -> bool {
    matches!(ty, Type::Named(name, _) if name == RESULT)
}

/// Returns the status that says what the method at `place` answered, `answer`: its own for a failure, else S_OK, or S_FALSE where it says so.
fn status_of(place: &str, answer: &str) -> Option<String> {
    if answer.starts_with(FAILED) {
        return code(answer).map(|code| code.cast_signed().to_string());
    }
    let is_not_ready = READY_OR_NOT.contains(&place) && answer == NOT_READY;
    Some(if is_not_ready { S_FALSE } else { S_OK }.to_string())
}

/// What a check finds of the values one call handed out: each part of it, with what is said of that.
type Untold = Vec<(String, Said)>;

/// The interfaces the calls of a drive are read by, and what the drive noted.
struct Reader<'a> {
    interfaces: &'a Interfaces,
    /// Each method, by its key, with the kinds that answer it.
    methods: BTreeMap<String, (&'a Method, Vec<Option<String>>)>,
    /// Each answer the drive noted of a method, by the method's key.
    answers: BTreeMap<String, BTreeSet<String>>,
    named: Named,
    /// Each object C read of a call no implementation wrote down, by the method, its address, and the kinds it may be of (none: any).
    unlogged: Vec<(String, String, Vec<String>)>,
    found: Found,
}

impl Reader<'_> {
    /// Holds what the call `one` handed out to the answer `answer`; `next` is the call it is asked how many for.
    fn handed_out(
        &self,
        method: &Method,
        one: &Asked<'_>,
        next: Option<&Asked<'_>>,
        answer: &str,
        wrote: &[&str],
    ) -> Untold {
        let answer = bare(answer);
        let outs = &one.handed_out;
        let (mut untold, mut held) = (Untold::new(), BTreeSet::new());
        let returned = outs.iter().position(|read| read.key == RETURNED);
        if returns_a_status(&method.answer) {
            held.extend(returned);
            let status = returned.map(|at| outs[at].value);
            if status != status_of(one.place, &answer).as_deref() {
                untold.push((
                    Read {
                        key: RETURNED.to_string(),
                        value: status.unwrap_or_default(),
                    }
                    .shown(),
                    Said::StatusOtherwise,
                ));
            }
        } else if outs
            .iter()
            .any(|read| read.key.starts_with(RETURNED_THROUGH))
        {
            held.extend(returned.filter(|at| outs[*at].value == RIGHT));
        }
        if let Some(next) = next {
            // (How many there are is what there is room for next, and the list is none yet.)
            let is_next = |out: &Read<'_>| {
                next.given.iter().any(|read| {
                    read.key == out.key
                        && (read.value == out.value
                            || out.is_nothing() && read.after(Word::Room).is_some())
                })
            };
            held.extend((0..outs.len()).filter(|at| is_next(&outs[*at])));
        } else {
            let shown = read_answer(self.interfaces, &answer, &method.answer);
            // Each part of the answer is one of the values handed out, after the part before it.
            let root_of = |read: &Read<'_>| {
                read.key
                    .split([IN_PART, OPENING])
                    .next()
                    .unwrap_or_default()
                    .to_string()
            };
            let mut places: Vec<usize> = (0..outs.len()).filter(|at| !held.contains(at)).collect();
            let parts = if READY_OR_NOT.contains(&one.place) {
                0
            } else {
                parts_of(&method.answer)
            };
            for at in 0..parts {
                let root = if parts > 1 {
                    part_of(ANSWER, at)
                } else {
                    ANSWER.to_string()
                };
                let part = shown.within(&root);
                let mut is_found = part.is_empty();
                while !is_found && !places.is_empty() {
                    let of = root_of(&outs[places[0]]);
                    let end = places
                        .iter()
                        .position(|at| root_of(&outs[*at]) != of)
                        .unwrap_or(places.len());
                    let values: Vec<usize> = places.drain(..end).collect();
                    let within: Vec<Read<'_>> = values
                        .iter()
                        .map(|at| Read {
                            key: outs[*at].key[of.len()..]
                                .trim_start_matches(IN_PART)
                                .to_string(),
                            value: outs[*at].value,
                        })
                        .collect();
                    is_found = true;
                    let read = hold(&part, &root, &within, &mut Named::default(), |_| {
                        is_found = false
                    });
                    if is_found {
                        held.extend(read.iter().map(|at| values[*at]));
                    }
                }
                if !is_found {
                    untold.push((root, Said::NotHandedOut));
                }
            }
        }
        // The caller's bytes the method wrote, as the suite read them back: none of a call that failed.
        for ((parameter, _), wrote) in method
            .parameters
            .iter()
            .filter(|(_, ty)| holds_bytes(ty))
            .zip(wrote)
            .filter(|_| !one.has_failed())
        {
            let mut bytes = Shown::new(self.interfaces, wrote);
            if bytes
                .read(
                    parameter,
                    &Type::Named(
                        LIST.to_string(),
                        vec![Type::Named(NUMBERS[0].to_string(), Vec::new())],
                    ),
                    None,
                )
                .is_some()
            {
                held.extend(hold(&bytes, "", outs, &mut Named::default(), |part| {
                    untold.push((part.to_string(), Said::ByteOtherwise))
                }));
            }
        }
        // How many elements a list beside it holds.
        let is_a_count = |out: &Read<'_>| {
            outs.iter().any(|list| {
                list.after(Word::List) == Some(out.value) && owner(&list.key) == owner(&out.key)
            })
        };
        let rest = outs
            .iter()
            .enumerate()
            .filter(|(at, out)| !held.contains(at) && !is_a_count(out));
        untold.extend(rest.map(|(_, out)| (out.shown(), Said::HandedOutAlone)));
        untold
    }

    /// Returns whether `arguments` and the rest of the call `one` tell of themselves the value `read`, which the implementation was not given.
    ///
    /// It is how many elements a list beside it holds or has room for, the room itself, or bytes lent, each zero before the call.
    fn is_told(
        read: &Read<'_>,
        one: &Asked<'_>,
        next: Option<&Asked<'_>>,
        arguments: &Shown<'_>,
    ) -> bool {
        let counts = |key: &str, count: &str| owner(key) == owner(&read.key) && count == read.value;
        let lent = || arguments.leaves.iter().filter(|leaf| leaf.ty == HELD_BYTES);
        let is_a_count = arguments
            .lists
            .iter()
            .any(|list| counts(&path_key(&list.path), &list.count.to_string()))
            || arguments
                .nones
                .iter()
                .any(|none| counts(&path_key(none), NOTHING))
            || one.given.iter().any(|list| {
                list.after(Word::Room)
                    .is_some_and(|room| counts(&list.key, room))
            })
            || lent().any(|leaf| counts(&path_key(&leaf.path), &leaf.text));
        let is_lent = read.value == NOTHING
            && lent().any(|leaf| {
                read.key
                    .strip_prefix(&path_key(&leaf.path))
                    .is_some_and(|rest| rest.starts_with(OPENING))
            });
        // (A call that fails hands nothing out: its room is as many as a number beside it says.)
        let is_room = read.after(Word::Room).is_some_and(|room| {
            match one.handed_out.iter().find(|out| out.key == read.key) {
                Some(out) => out.after(Word::List) == Some(room),
                None => one
                    .given
                    .iter()
                    .any(|count| count.is_beside(read) && count.value == room),
            }
        });
        // (Asked how many there are, a call is given no list, and a count of nothing beside it: where it is asked for them next, or fails.)
        let is_with = |is_so: fn(&Read<'_>) -> bool| {
            one.given
                .iter()
                .any(|beside| is_so(beside) && beside.is_beside(read))
        };
        let is_zero = |read: &Read<'_>| read.value == NOTHING;
        let is_asked_how_many = (next.is_some() || one.has_failed())
            && (read.is_nothing() && is_with(is_zero)
                || is_zero(read) && is_with(|beside| beside.is_nothing()));
        is_a_count || is_lent || is_room || is_asked_how_many
    }

    /// Holds the call `one` of C's, made during `call`, to what the implementation wrote down of it (`logged`) and to its answer.
    fn hold_asked(
        &mut self,
        call: &Call<'_>,
        one: &Asked<'_>,
        next: Option<&Asked<'_>>,
        logged: Option<&str>,
    ) {
        let key = key_of(one.place);
        let Some((method, kinds)) = self.methods.get(&key).cloned() else {
            let reads = one.given.iter().chain(&one.handed_out);
            return reads
                .for_each(|read| self.found.say(one.place, &read.shown(), Said::OfNoMethod));
        };
        let (mut held, mut untold) = (BTreeSet::new(), Untold::new());
        let arguments = match logged {
            Some(line) => {
                let kind = line
                    .rsplit_once(ON)
                    .and_then(|(_, object)| object.split(AFTER_A_KIND).next());
                let mut arguments = read_arguments(Shown::new(self.interfaces, line), method, kind);
                // The object it is called on is C's `This`.
                if let Some((path, _)) = arguments.named_at.last_mut().filter(|_| kind.is_some()) {
                    *path = THIS.to_string();
                }
                held = hold(&arguments, "", &one.given, &mut self.named, |part| {
                    untold.push((part.to_string(), Said::NotWhatCReads))
                });
                arguments
            }
            None => {
                for (at, object) in one
                    .given
                    .iter()
                    .enumerate()
                    .filter(|(_, read)| read.after(Word::Object).is_some())
                {
                    held.insert(at);
                    let is_called = object.key == letters(THIS);
                    self.unlogged.push((
                        one.place.to_string(),
                        object.value.to_string(),
                        kinds
                            .iter()
                            .flatten()
                            .filter(|_| is_called)
                            .cloned()
                            .collect(),
                    ));
                }
                Shown::new(self.interfaces, "")
            }
        };
        let rest =
            one.given.iter().enumerate().filter(|(at, read)| {
                !held.contains(at) && !Self::is_told(read, one, next, &arguments)
            });
        untold.extend(rest.map(|(_, read)| (read.shown(), Said::ReadByCAlone)));
        let of_the_drive = self
            .answers
            .get(&key)
            .into_iter()
            .flatten()
            .map(String::as_str);
        let is_own = key == key_of(call.place);
        let answers: Vec<&str> = if is_own {
            call.answer.into_iter().collect()
        } else {
            of_the_drive.collect()
        };
        // (A call made of another is answered as the drive notes of that method somewhere.)
        let mut each = answers.iter().map(|answer| {
            self.handed_out(
                method,
                one,
                next,
                answer,
                if is_own { &call.wrote } else { &[] },
            )
        });
        let first = each.next().unwrap_or_else(|| {
            one.handed_out
                .iter()
                .map(|out| (out.shown(), Said::AnswerNotNoted))
                .collect()
        });
        if !first.is_empty() && !each.any(|untold| untold.is_empty()) {
            untold.extend(first);
        }
        untold
            .iter()
            .for_each(|(part, said)| self.found.say(one.place, part, *said));
    }

    /// Holds every call C was asked for during `call`, and tells each the implementation wrote down that C was not asked for.
    fn hold_call(&mut self, call: &Call<'_>) {
        let received = logged_lines(call.received);
        let (notes, logged): (Vec<&str>, Vec<&str>) =
            received.into_iter().partition(|line| is_of_c(line));
        let mut own: BTreeMap<String, VecDeque<String>> = BTreeMap::new();
        for line in &logged {
            let (place, arguments) = line.split_once('(').unwrap_or((line, ""));
            own.entry(key_of(place))
                .or_default()
                .push_back(bare(arguments));
        }
        let asked = asked(&notes, |line| {
            self.found.say(call.place, line, Said::NoNote)
        });
        for (at, one) in asked.iter().enumerate() {
            let next = asked.get(at + 1).filter(|next| one.is_how_many(next));
            let lines = own.entry(key_of(one.place)).or_default();
            // (Asked how many first, the implementation is asked once.)
            let logged = if next.is_some() {
                lines.front().cloned()
            } else {
                lines.pop_front()
            };
            self.hold_asked(call, one, next, logged.as_deref());
        }
        own.iter()
            .filter(|(_, lines)| !lines.is_empty())
            .for_each(|(place, _)| self.found.say(place, "", Said::NotReadByC));
    }
}

/// The lines a drive notes of its compared calls, and every call's answer.
pub(crate) type Drive = (Vec<String>, Vec<String>);

/// Returns each value of the drives of the API `alias`'s suite that C reads otherwise than `READ_BY_C_ALONE` says.
pub(crate) fn differences(alias: &str, drives: &[Drive]) -> Vec<String> {
    let mut found = Found::default();
    drives
        .iter()
        .for_each(|drive| found.0.extend(misread(alias, drive).0));
    differences_from(found, &named_of(READ_BY_C_ALONE, alias))
}

/// Returns each value of the drive of the API `alias`'s suite that C reads otherwise (`differences`).
pub(crate) fn misread(alias: &str, (lines, every): &Drive) -> Found {
    let interfaces = Interfaces::of_every_api();
    // (In a round of another call than the first, each Boolean an implementation answers is false.)
    let mut answers: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (label, answer) in lines
        .iter()
        .chain(every)
        .filter_map(|line| line.split_once(ANSWERED))
    {
        answers
            .entry(key_of(place_of(label)))
            .or_default()
            .extend([answer.to_string(), answer.replace(TRUE, FALSE)]);
    }
    let mut reader = Reader {
        interfaces: &interfaces,
        methods: methods_of(&interfaces, alias),
        answers,
        named: Named::default(),
        unlogged: Vec::new(),
        found: Found::default(),
    };
    calls(lines).iter().for_each(|call| reader.hold_call(call));
    let Reader {
        named,
        unlogged,
        mut found,
        ..
    } = reader;
    for (place, address, kinds) in unlogged {
        let is_of = |name: &String| {
            kinds.is_empty()
                || kinds
                    .iter()
                    .any(|kind| name.starts_with(&format!("#{kind}{AFTER_A_KIND}")))
        };
        if !named
            .get(&address)
            .is_some_and(|names| names.iter().any(is_of))
        {
            found.say(&place, &address, Said::NoObjectNamed);
        }
    }
    // One address is one object all drive long, though an object has one for each table it answers.
    for (address, names) in named.into_iter().filter(|(_, names)| names.len() > 1) {
        found.say(
            &address,
            &names.into_iter().collect::<Vec<_>>().join(NAMES_BETWEEN),
            Said::OneAddressForTwo,
        );
    }
    found
}

#[cfg(test)]
#[path = "documented_tests.rs"]
mod documented_tests;
