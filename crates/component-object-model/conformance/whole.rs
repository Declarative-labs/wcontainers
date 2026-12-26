//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Whether every call of a suite's drive is whole: compared, each argument given and logged, each answer more than nothing.
//!
//! What a whole call holds is read from the interfaces' own text (interfaces.rs), never from the generator's lists, and
//! what a call leaves out is named here with its reason.

use std::collections::{BTreeMap, BTreeSet};

use super::arguments::{KEPT, LEFT_OUT};
use super::exceptions::{ANSWER, SHORT, Shortage, answered_by_a_glue, counted_together, named_of};
use super::interfaces::{
    BOOL, DESCRIPTOR, GPU_ADDRESS, HELD_BYTES, IN_PART, INTERFACE_ID, Interfaces, LIST, Method,
    NUMBERS, OPTION, PATH, RESULT, Shape, TEXTS, Type, alias_of, export_key, export_of,
    interface_of, key, key_of, part_of,
};
use super::said::{Finding, Said};
use super::{NEW, RECEIVED, logged_lines, of_place, place_of};

/// The part of a call that is all its arguments, and the one that is the object it is called on.
const ARGUMENTS: &str = "the arguments";
const RECEIVER: &str = "the object called on";

/// The marks of a line the drive notes.
pub const ANSWERED: &str = " -> ";
pub(crate) const WROTE: &str = " wrote ";
/// What the label of a call of the null-element drive ends with.
const NULLED: &str = " with every object element and optional list none";
/// The marks a text is shown in, left out before a line is read: no known text holds one.
const QUOTES: &[char] = &['"', '\\'];

/// How the log and the answers show a value.
const NOTHING: &str = "nothing";
const AN_OBJECT: &str = "an object";
const NO_VALUES: &[&str] = &["None", "none"];
const SOME: &str = "Some(";
pub(crate) const SUCCESS: &str = "Ok(";
pub(crate) const FAILED: &str = "Err(";
const TRUE_TEXT: &str = "true";
const FALSE_TEXT: &str = "false";
/// The numbers C passes for false and for true.
const TRUTHS: [&str; 2] = ["0", "1"];
const IDENTITY: char = '#';
/// What stands before the object a logged call was made on, after its arguments.
pub(crate) const ON: &str = " on ";
const AT_BYTE: &str = " at byte ";
const AT_INDEX: &str = " at ";
const BYTES: &str = " bytes";
const SEPARATOR: &str = ", ";
/// What a parameter's name ends with before its value, and an object's kind before its number.
const GIVEN: &str = "=";
const AFTER_A_KIND: char = '@';
/// The characters after a value, and those of a number that are no letter and no digit.
const AFTER_A_VALUE: &[char] = &[',', ')', ']', ' '];
const IN_A_NUMBER: &[char] = &['.', '-', '+'];
/// What the name of a list's elements ends with.
pub(crate) const ELEMENTS_OF: &str = "[]";
const FIELD: &str = ": ";
const FIELDS: &[&str] = &[" { ", " }"];
const VALUES: &[&str] = &["(", ")"];
const ELEMENTS: &[&str] = &["[", "]"];
/// The fewest a list holds that tells its elements' order.
pub const FEWEST: usize = 2;

/// One call the drive noted: the method's place, the kind it was called on, and its lines.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Call<'a> {
    pub(crate) place: &'a str,
    /// The kind, none of an export.
    pub(crate) kind: Option<&'a str>,
    /// Whether every object element and optional list was passed none.
    nulled: bool,
    pub(crate) answer: Option<&'a str>,
    wrote: Vec<&'a str>,
    pub(crate) received: &'a str,
}

/// Returns the calls the lines tell, each ending with the line of what the implementation received.
pub(crate) fn calls(lines: &[String]) -> Vec<Call<'_>> {
    let mut calls = Vec::new();
    let mut call = Call::default();
    for line in lines {
        if let Some((label, received)) = line.split_once(RECEIVED) {
            let (label, nulled) = label
                .strip_suffix(NULLED)
                .map_or((label, false), |label| (label, true));
            let place = place_of(label);
            let kind = label
                .strip_prefix(place)
                .and_then(|rest| rest.split_whitespace().last());
            calls.push(Call {
                place,
                kind,
                nulled,
                received,
                ..std::mem::take(&mut call)
            });
        } else if let Some((_, wrote)) = line.split_once(WROTE) {
            call.wrote.push(wrote);
        } else if let Some((_, answer)) = line.split_once(ANSWERED) {
            call.answer = Some(answer);
        }
    }
    calls
}

/// One value that is a number, a Boolean, a text or an interface's id, as a line shows it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Leaf {
    /// The part it is, each element of a list by its place in it.
    pub(crate) path: String,
    /// What C passes for it (`Interfaces::passed_as`), and its text, a Boolean's the number C passes.
    pub(crate) ty: String,
    pub(crate) text: String,
    is_truth: bool,
    /// Each C union it is read from, by its path, with the member it is of.
    members: Vec<(String, String)>,
}

impl Leaf {
    /// Returns whether both are read from the same bytes of a C union, as different members of it.
    fn shares_bytes_with(&self, other: &Leaf) -> bool {
        self.members.iter().any(|(union, member)| {
            other
                .members
                .iter()
                .any(|(of, another)| of == union && another != member)
        })
    }
}

/// One list a line shows: the part it is, its path, and how many elements it holds.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Listed {
    pub(crate) part: String,
    pub(crate) path: String,
    pub(crate) count: usize,
}

/// A reader of the text a value is shown as, by the value's type.
pub(crate) struct Shown<'a> {
    interfaces: &'a Interfaces,
    rest: &'a str,
    /// Whether each object is named, as the log of arguments names it; an answer says only that it is one.
    named: bool,
    /// Whether the lists and the objects alone are noted, as of a line at a limit, which may hold millions of values.
    counting: bool,
    /// Each part that is short of a value, with what is said of it; and the path of each that holds nothing (`Said::is_of_nothing`).
    pub(crate) short: Vec<(String, Said)>,
    empty: Vec<(String, String, Said)>,
    /// Each part that holds more than nothing: a number, true, a text, or an optional value given.
    pub(crate) given: Vec<String>,
    /// Each object, as it is named, with the part it is; and the kinds each object only said to be one may be of.
    objects: Vec<(String, &'a str)>,
    unnamed: Vec<Vec<String>>,
    /// Every list and every array, and each of them that is a list.
    pub(crate) lists: Vec<Listed>,
    counted: Vec<Listed>,
    pub(crate) leaves: Vec<Leaf>,
    /// The path of each optional value that is none.
    pub(crate) nones: Vec<String>,
    /// Each object, descriptor and address, as it is named, by its path.
    pub(crate) named_at: Vec<(String, String)>,
    /// The places in the lists, and the members of the C unions, of the value read now.
    places: Vec<usize>,
    members: Vec<(String, String)>,
}

impl<'a> Shown<'a> {
    pub(crate) fn new(interfaces: &'a Interfaces, rest: &'a str) -> Shown<'a> {
        Shown {
            interfaces,
            rest,
            named: false,
            counting: false,
            short: Vec::new(),
            empty: Vec::new(),
            given: Vec::new(),
            objects: Vec::new(),
            unnamed: Vec::new(),
            lists: Vec::new(),
            counted: Vec::new(),
            leaves: Vec::new(),
            nones: Vec::new(),
            named_at: Vec::new(),
            places: Vec::new(),
            members: Vec::new(),
        }
    }

    /// Returns `new`'s, whose lists and objects alone are noted.
    fn counting(interfaces: &'a Interfaces, rest: &'a str) -> Shown<'a> {
        Shown {
            counting: true,
            ..Shown::new(interfaces, rest)
        }
    }

    /// Returns what is shown of the part `root` alone.
    pub(crate) fn within(&self, root: &str) -> Shown<'a> {
        let is_of = |path: &str| {
            path.strip_prefix(root)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with([IN_PART, '[']))
        };
        let mut part = Shown::new(self.interfaces, self.rest);
        part.leaves = self
            .leaves
            .iter()
            .filter(|leaf| is_of(&leaf.path))
            .cloned()
            .collect();
        part.nones = self
            .nones
            .iter()
            .filter(|path| is_of(path))
            .cloned()
            .collect();
        part.named_at = self
            .named_at
            .iter()
            .filter(|(path, _)| is_of(path))
            .cloned()
            .collect();
        part.lists = self
            .lists
            .iter()
            .filter(|list| is_of(&list.path))
            .cloned()
            .collect();
        part
    }

    /// Returns whether it shows no value.
    pub(crate) fn is_empty(&self) -> bool {
        self.leaves.is_empty()
            && self.nones.is_empty()
            && self.named_at.is_empty()
            && self.lists.is_empty()
    }

    /// Returns the path of the value read now, whose part is `part`: each `[]` by the place it stands for.
    fn path_of(&self, part: &str) -> String {
        let mut places = self.places.iter();
        let mut parts = part.split(ELEMENTS_OF);
        let first = parts.next().unwrap_or_default().to_string();
        parts.fold(first, |path, rest| {
            format!(
                "{path}[{}]{rest}",
                places.next().copied().unwrap_or_default()
            )
        })
    }

    /// Notes the value of type `ty` at `part`, whose text is what was read since `before` was the rest.
    fn note_leaf(&mut self, part: &str, ty: &str, before: &str) {
        if self.counting {
            return;
        }
        let is_truth = ty == BOOL;
        let shown = &before[..before.len() - self.rest.len()];
        let text = if is_truth {
            TRUTHS[usize::from(shown == TRUE_TEXT)]
        } else {
            shown
        }
        .to_string();
        self.leaves.push(Leaf {
            path: self.path_of(part),
            ty: self.interfaces.passed_as(ty).to_string(),
            text,
            is_truth,
            members: self.members.clone(),
        });
    }

    fn say(&mut self, part: &str, said: Said) {
        if self.counting {
            return;
        }
        self.empty
            .push((self.path_of(part), part.to_string(), said));
        self.short.push((part.to_string(), said));
    }

    /// Notes the value at `part`: one that is nothing is short of a value, as `said` says.
    fn told(&mut self, part: &str, nothing: bool, said: Said) {
        if nothing {
            self.say(part, said);
        } else if !self.counting {
            self.given.push(part.to_string());
        }
    }

    /// Passes `mark` where it comes next; none where it does not.
    fn pass(&mut self, mark: &str) -> Option<()> {
        self.rest = self.rest.strip_prefix(mark)?;
        Some(())
    }

    /// Passes the text up to the first character `ends` names, and returns it.
    fn pass_until(&mut self, ends: impl Fn(char) -> bool) -> &'a str {
        let (before, rest) = self
            .rest
            .split_at(self.rest.find(ends).unwrap_or(self.rest.len()));
        self.rest = rest;
        before
    }

    /// Reads a number of type `ty`; none where none comes next.
    fn read_number(&mut self, part: &str, ty: &str) -> Option<()> {
        let before = self.rest;
        let number: f64 = self
            .pass_until(|character| {
                !(character.is_ascii_alphanumeric() || IN_A_NUMBER.contains(&character))
            })
            .parse()
            .ok()?;
        self.told(part, number == 0.0, Said::IsZero);
        self.note_leaf(part, ty, before);
        Some(())
    }

    /// Reads an object of one of `kinds`: its name in the log, or that it is one in an answer.
    fn read_object(&mut self, part: &str, kinds: &[&str]) -> Option<()> {
        if !self.named && self.pass(AN_OBJECT).is_some() {
            self.named_at
                .push((self.path_of(part), AN_OBJECT.to_string()));
            self.unnamed
                .push(kinds.iter().map(|kind| (*kind).to_string()).collect());
            return Some(());
        }
        if !self.rest.starts_with(IDENTITY) {
            return None;
        }
        let name = self.pass_until(|character| AFTER_A_VALUE.contains(&character));
        let kind = name
            .trim_start_matches(IDENTITY)
            .split(AFTER_A_KIND)
            .next()
            .unwrap_or_default();
        if !kinds.contains(&kind) {
            self.say(part, Said::IsOfAnotherKind);
        }
        self.objects.push((part.to_string(), name));
        self.named_at.push((self.path_of(part), name.to_string()));
        Some(())
    }

    /// Reads the elements of a list at `part`, or of an array, to its end; none where one is not shown whole.
    fn read_elements(
        &mut self,
        part: &str,
        element: &Type,
        address: Option<&Type>,
        is_list: bool,
    ) -> Option<()> {
        self.pass(ELEMENTS[0])?;
        let each = format!("{part}{ELEMENTS_OF}");
        let mut count = usize::default();
        let read = loop {
            if self.pass(ELEMENTS[1]).is_some() {
                break Some(());
            }
            self.places.push(count);
            let element_read = if count > 0 && self.pass(SEPARATOR).is_none() {
                None
            } else {
                self.read(&each, element, address)
            };
            self.places.pop();
            if element_read.is_none() {
                break None;
            }
            count += 1;
        };
        let listed = Listed {
            part: part.to_string(),
            path: self.path_of(part),
            count,
        };
        self.lists.push(listed.clone());
        if is_list {
            self.counted.push(listed);
        }
        if count == 0 {
            self.say(part, Said::IsAnEmptyList);
        }
        read
    }

    /// Reads the fields of a structure at `part`, each not there told apart from those that are.
    ///
    /// `union`: they are the members of a C union.
    fn read_fields(
        &mut self,
        part: &str,
        fields: &[(String, Type)],
        address: Option<&Type>,
        union: bool,
    ) -> Option<()> {
        self.pass_until(|character| !character.is_alphanumeric());
        self.pass(FIELDS[0])?;
        for (field, ty) in fields {
            let whole = self.path_of(part);
            let part = part_of(part, field);
            if self.pass(&format!("{field}{FIELD}")).is_none() {
                self.say(&part, Said::FieldNotShown);
                continue;
            }
            if union {
                self.members.push((whole, field.clone()));
            }
            self.read(&part, ty, address)?;
            if union {
                self.members.pop();
            }
            let _ = self.pass(SEPARATOR);
        }
        self.pass(FIELDS[1])
    }

    /// Reads the member shown of the several `members` at `part`: an object by its kind, any other by its name.
    fn read_members(&mut self, part: &str, members: &[(String, Type)]) -> Option<()> {
        let kinds: Vec<&str> = members
            .iter()
            .filter_map(|(_, ty)| {
                if let Type::Object(kind) = ty {
                    Some(kind.as_str())
                } else {
                    None
                }
            })
            .collect();
        if !kinds.is_empty() {
            return self.read_object(part, &kinds);
        }
        let name = self.pass_until(|character| !character.is_alphanumeric());
        let (member, ty) = members.iter().find(|(member, _)| member == name)?;
        self.pass(VALUES[0])?;
        self.read(&part_of(part, member), ty, None)?;
        self.pass(VALUES[1])
    }

    /// Reads the value at `part` of type `ty`; none where the text shows no value of the type.
    ///
    /// `address` is what a structure's `Address` stands for.
    pub(crate) fn read(&mut self, part: &str, ty: &Type, address: Option<&Type>) -> Option<()> {
        let (name, arguments) = match ty {
            Type::Object(kind) => return self.read_object(part, &[kind]),
            Type::List(element) => return self.read_elements(part, element, address, true),
            Type::Array(element) => return self.read_elements(part, element, address, false),
            Type::Tuple(parts) => {
                self.pass(VALUES[0])?;
                for (at, ty) in parts.iter().enumerate() {
                    self.read(&part_of(part, at), ty, address)?;
                    let _ = self.pass(SEPARATOR);
                }
                return self.pass(VALUES[1]);
            }
            Type::Named(name, arguments) => (name.as_str(), arguments),
        };
        let given = arguments.first();
        let before = self.rest;
        match (name, given) {
            (OPTION, Some(ty)) => {
                if NO_VALUES.iter().any(|none| self.pass(none).is_some()) {
                    self.nones.push(self.path_of(part));
                    self.say(part, Said::IsNone);
                    return Some(());
                }
                self.given.push(part.to_string());
                // (An object or a structure holding one is shown as itself, any other value given as one given.)
                let marked = self.pass(SOME).is_some();
                self.read(part, ty, address)?;
                if marked {
                    self.pass(VALUES[1])
                } else {
                    Some(())
                }
            }
            (RESULT, Some(ty)) => {
                if self.rest.starts_with(FAILED) {
                    self.say(part, Said::IsAFailure);
                    self.rest = "";
                    return Some(());
                }
                self.pass(SUCCESS)?;
                self.read(part, ty, address)?;
                self.pass(VALUES[1])
            }
            (LIST, Some(element)) => self.read_elements(part, element, address, true),
            (BOOL, _) => {
                let is_false = self.pass(FALSE_TEXT).is_some();
                self.told(part, is_false, Said::IsFalse);
                if !is_false {
                    self.pass(TRUE_TEXT)?;
                }
                self.note_leaf(part, BOOL, before);
                Some(())
            }
            (HELD_BYTES, _) => {
                self.read_number(part, HELD_BYTES)?;
                self.pass(BYTES)
            }
            (GPU_ADDRESS | DESCRIPTOR, _) => {
                let fields = self.interfaces.shapes.get(name);
                let Some(Shape::Fields(fields)) = fields else {
                    return None;
                };
                let [(_, Type::Object(kind)), (of, _)] = fields.as_slice() else {
                    return None;
                };
                self.read_object(part, &[kind])?;
                self.pass(if name == GPU_ADDRESS {
                    AT_BYTE
                } else {
                    AT_INDEX
                })?;
                self.read_number(&part_of(part, of), name)?;
                // (The object's name with the place in it.)
                if let Some((_, name)) = self.named_at.last_mut() {
                    *name = before[..before.len() - self.rest.len()].to_string();
                }
                Some(())
            }
            _ if TEXTS.contains(&name) => {
                let text = self.pass_until(|character| AFTER_A_VALUE.contains(&character));
                self.told(part, text.is_empty(), Said::IsAnEmptyText);
                self.note_leaf(part, name, before);
                Some(())
            }
            _ if NUMBERS.contains(&name) => self.read_number(part, name),
            _ => match (self.interfaces.shapes.get(name), address) {
                (Some(Shape::Number(_)), _) => {
                    self.pass_until(|character| !character.is_alphanumeric());
                    self.pass(VALUES[0])?;
                    self.read_number(part, name)?;
                    self.pass(VALUES[1])
                }
                (Some(Shape::Fields(fields)), _) => {
                    let leaves = self.leaves.len();
                    self.read_fields(
                        part,
                        fields,
                        given.or(address),
                        self.interfaces.unions.contains(name),
                    )?;
                    // (An id is one value: its numbers are the headers' own, whichever they are.)
                    if name == INTERFACE_ID {
                        self.leaves.truncate(leaves);
                        self.note_leaf(part, name, before);
                    }
                    Some(())
                }
                (Some(Shape::Members(members)), _) => self.read_members(part, members),
                // (The one name no API declares is the structure's own: what its addresses are.)
                (None, Some(address)) => self.read(part, address, None),
                (None, _) => None,
            },
        }
    }
}

/// Returns whether a parameter of type `ty` is passed none by the null-element drive: a list that may be none, or whose elements may be.
fn may_be_nulled(ty: &Type) -> bool {
    let optional = |ty: &Type| {
        if let Type::Named(name, given) = ty {
            (name == OPTION).then(|| given.first()).flatten().cloned()
        } else {
            None
        }
    };
    match ty {
        Type::List(element) => optional(element).is_some(),
        _ => matches!(optional(ty), Some(Type::List(_))),
    }
}

/// What the calls of one API's drive leave out.
#[derive(Default)]
pub(crate) struct Found(pub(crate) BTreeSet<Finding>);

impl Found {
    pub(crate) fn say(&mut self, place: &str, part: &str, said: Said) {
        self.0.insert(said.of(place, part));
    }
}

/// Reads the answer `text` of a call of `place`, which its method declares as `ty`.
pub(crate) fn read_answer<'a>(interfaces: &'a Interfaces, text: &'a str, ty: &Type) -> Shown<'a> {
    read_answer_into(Shown::new(interfaces, text), ty)
}

/// Returns `shown`, of the text of an answer, with that read into it (`read_answer`).
fn read_answer_into<'a>(mut shown: Shown<'a>, ty: &Type) -> Shown<'a> {
    if *ty == Type::Tuple(Vec::new()) {
        if shown.rest != NOTHING {
            shown.say(ANSWER, Said::NothingNotShown);
        }
        return shown;
    }
    if shown.read(ANSWER, ty, None).is_none() || !shown.rest.is_empty() {
        shown.say(ANSWER, Said::AnswerNotShown);
    }
    shown
}

/// Reads the arguments a logged line shows after its bracket into `shown`, and the object it was called on (no `kind`: an export).
pub(crate) fn read_arguments<'a>(
    mut shown: Shown<'a>,
    method: &Method,
    kind: Option<&str>,
) -> Shown<'a> {
    shown.named = true;
    for (parameter, ty) in &method.parameters {
        if shown.pass(&[parameter, GIVEN].concat()).is_none()
            || shown.read(parameter, ty, None).is_none()
        {
            shown.say(parameter, Said::ArgumentNotShown);
            // The next parameter is looked for from its name on.
            let next = method
                .parameters
                .iter()
                .skip_while(|(name, _)| name != parameter)
                .nth(1)
                .map(|(name, _)| [SEPARATOR, name, GIVEN].concat());
            shown.rest = next
                .and_then(|next| shown.rest.find(&next))
                .map_or("", |at| &shown.rest[at..]);
        }
        let _ = shown.pass(SEPARATOR);
    }
    // Nothing stands between the last one and the bracket's end (a line read to no parameter's name has no rest).
    if shown.rest.is_empty() {
        return shown;
    }
    if shown.pass(VALUES[1]).is_none() {
        shown.say(ARGUMENTS, Said::ArgumentsNotEnded);
        return shown;
    }
    let on = match kind {
        Some(kind) => shown
            .pass(ON)
            .and_then(|()| shown.read_object(RECEIVER, &[kind])),
        None => Some(()),
    };
    if on.is_none() || !shown.rest.is_empty() {
        shown.say(RECEIVER, Said::ReceiverNotShown);
    }
    shown
}

/// Returns `line` without the marks its texts are shown in.
pub(crate) fn bare(line: &str) -> String {
    line.replace(QUOTES, "")
}

/// Returns the implementation's own line of a call of `place` among all it `received`, from after its bracket, and each line after it.
pub(crate) fn own_line(received: &str, place: &str) -> Option<(String, Vec<String>)> {
    let mut lines = logged_lines(received)
        .into_iter()
        .skip_while(|line| !of_place(line, place))
        .map(bare);
    let own = lines.next()?;
    Some((
        own[place.len() + VALUES[0].len()..].to_string(),
        lines.collect(),
    ))
}

/// Returns each two of the values `rounds` tell, one list a round, that are of one type in C and the same in every round, by their paths.
///
/// (Two enumerations are two types in Rust and one in C: a glue that passes one for the other compiles.)
///
/// Two members of one C union are read from the same bytes, and may be. Two values that share no round are told of none.
fn twins(rounds: &[Vec<Leaf>]) -> Vec<String> {
    let mut values: BTreeMap<&str, Vec<Option<&Leaf>>> = BTreeMap::new();
    for (round, leaves) in rounds.iter().enumerate() {
        for leaf in leaves {
            values
                .entry(&leaf.path)
                .or_insert_with(|| vec![None; rounds.len()])[round] = Some(leaf);
        }
    }
    let mut twins = Vec::new();
    let mut say = |one: &Leaf, other: &Leaf| twins.push(format!("{} and {}", one.path, other.path));
    // Those there in every round by all their texts, then each other by the rounds it shares.
    let (whole, partial): (Vec<Vec<Option<&Leaf>>>, Vec<_>) = values
        .into_values()
        .partition(|leaves| leaves.iter().all(Option::is_some));
    let mut told: BTreeMap<(&str, Vec<&str>), Vec<&Leaf>> = BTreeMap::new();
    for leaves in &whole {
        let texts = leaves
            .iter()
            .flatten()
            .map(|leaf| leaf.text.as_str())
            .collect();
        let Some(leaf) = leaves.iter().flatten().next() else {
            continue;
        };
        let same = told.entry((&leaf.ty, texts)).or_default();
        same.iter()
            .find(|other| !other.shares_bytes_with(leaf))
            .into_iter()
            .for_each(|other| say(other, leaf));
        same.push(leaf);
    }
    for (at, leaves) in partial.iter().enumerate() {
        for others in whole.iter().chain(&partial[..at]) {
            let mut shared = leaves
                .iter()
                .zip(others)
                .filter_map(|(one, other)| Some(((*one)?, (*other)?)))
                .peekable();
            let Some(&(leaf, other)) = shared.peek() else {
                continue;
            };
            if leaf.ty == other.ty
                && !leaf.shares_bytes_with(other)
                && shared.all(|(one, other)| one.text == other.text)
            {
                say(other, leaf);
            }
        }
    }
    twins
}

/// Returns each list `rounds` tell that holds one element alone where it holds any, and each two of one length in every round they share.
///
/// `together`: whether two lists, by their parts, are counted by one parameter.
fn short_lists(rounds: &[Shown<'_>], together: impl Fn(&str, &str) -> bool) -> Vec<(String, Said)> {
    let mut lists: BTreeMap<&str, (&str, Vec<Option<usize>>)> = BTreeMap::new();
    for (round, shown) in rounds.iter().enumerate() {
        for list in shown.counted.iter().filter(|list| list.count > 0) {
            lists
                .entry(&list.path)
                .or_insert_with(|| (&list.part, vec![None; rounds.len()]))
                .1[round] = Some(list.count);
        }
    }
    let lists: Vec<(&str, (&str, Vec<Option<usize>>))> = lists.into_iter().collect();
    let mut short = Vec::new();
    for (at, (path, (part, counts))) in lists.iter().enumerate() {
        if counts.iter().flatten().all(|count| *count < FEWEST) {
            short.push(((*part).to_string(), Said::OneElement));
        }
        for (other, (_, others)) in lists[..at]
            .iter()
            .filter(|(_, (of, _))| !together(of, part))
        {
            let mut shared = counts
                .iter()
                .zip(others)
                .filter_map(|(one, other)| Some(((*one)?, (*other)?)))
                .peekable();
            if shared.peek().is_some() && shared.all(|(one, other)| one == other) {
                short.push((format!("{other} and {path}"), Said::OneLength));
            }
        }
    }
    short
}

/// Says in `found` what the values `rounds` tell of a call of `place`, one a round, leave out: `asked` of the arguments, not of the answer.
fn hold_values(place: &str, rounds: &[Shown<'_>], arguments: bool, found: &mut Found) {
    for shown in rounds {
        for (part, said) in shown.short.iter().filter(|(_, said)| !said.is_of_nothing()) {
            found.say(place, part, *said);
        }
    }
    for (part, said) in short_lists(rounds, |one, other| counted_together(place, one, other)) {
        found.say(place, &part, said);
    }
    let Some((first, others)) = rounds.split_first() else {
        return;
    };
    for nothing in first
        .empty
        .iter()
        .filter(|nothing| others.iter().all(|shown| shown.empty.contains(nothing)))
    {
        found.say(place, &nothing.1, nothing.2);
    }
    let leaves: Vec<Vec<Leaf>> = rounds.iter().map(|shown| shown.leaves.clone()).collect();
    twins(&leaves)
        .iter()
        .for_each(|both| found.say(place, both, Said::OneValue));
    for leaf in leaves[0]
        .iter()
        .filter(|leaf| arguments && leaf.is_truth && leaf.text == TRUTHS[1])
    {
        if !leaves
            .iter()
            .flatten()
            .any(|other| other.path == leaf.path && other.text == TRUTHS[0])
        {
            found.say(place, &leaf.path, Said::NeverFalse);
        }
    }
}

/// Holds the null-element drive's call of `method`: a list's objects all none in one round, and the first in another; an optional list none.
fn hold_nulled(place: &str, rounds: &[Shown<'_>], method: &Method, found: &mut Found) {
    for (parameter, ty) in method.parameters.iter().filter(|(_, ty)| may_be_nulled(ty)) {
        let listed = |shown: &Shown<'_>| {
            shown
                .counted
                .iter()
                .find(|list| list.part == *parameter)
                .map_or(0, |list| list.count)
        };
        let none_at =
            |shown: &Shown<'_>, at: usize| shown.nones.contains(&format!("{parameter}[{at}]"));
        let nones = |shown: &Shown<'_>| (0..listed(shown)).filter(|at| none_at(shown, *at)).count();
        if matches!(ty, Type::Named(..))
            && rounds.iter().any(|shown| shown.nones.contains(parameter))
        {
            continue;
        }
        if !rounds
            .iter()
            .any(|shown| listed(shown) >= FEWEST && nones(shown) == listed(shown))
        {
            found.say(place, parameter, Said::NeverNone);
        }
        if !rounds
            .iter()
            .any(|shown| none_at(shown, 0) && nones(shown) < listed(shown))
        {
            found.say(place, parameter, Said::NeverNoneBefore);
        }
    }
}

/// Holds the call of `method` that `rounds` tells, one a round, to what a whole call is, and says in `found` what it leaves out.
fn hold(interfaces: &Interfaces, rounds: &[Call<'_>], method: &Method, found: &mut Found) {
    let Some(Call {
        place,
        kind,
        nulled,
        ..
    }) = rounds.first()
    else {
        return;
    };
    let answers: Vec<String> = rounds
        .iter()
        .filter_map(|call| call.answer.map(bare))
        .collect();
    if answers.len() < rounds.len() {
        found.say(place, ANSWER, Said::AnswerNotCompared);
    }
    let answers: Vec<Shown<'_>> = answers
        .iter()
        .map(|answer| read_answer(interfaces, answer, &method.answer))
        .collect();
    hold_values(place, &answers, false, found);
    let mut lines = Vec::new();
    for (at, call) in rounds.iter().enumerate() {
        // The suite reads its bytes back after the call: what they are, and how many it lent.
        let mut lent = Vec::new();
        for (at, (parameter, _)) in method
            .parameters
            .iter()
            .filter(|(_, ty)| holds_bytes(ty))
            .enumerate()
        {
            let known = call.wrote.get(at).and_then(|wrote| {
                let mut shown = Shown::new(interfaces, wrote);
                shown.read(
                    parameter,
                    &Type::List(Box::new(Type::Named(NUMBERS[0].to_string(), Vec::new()))),
                    None,
                )?;
                shown.short.is_empty().then_some(shown.lists)
            });
            match known {
                Some(lists) => lent.extend(lists),
                None => found.say(place, parameter, Said::BytesNotWritten),
            }
        }
        let Some((line, after)) = own_line(call.received, place) else {
            return found.say(place, "", Said::NotLogged);
        };
        for Listed {
            part: parameter,
            count,
            ..
        } in &lent
        {
            let logged =
                |mark: &str| line.contains(&format!("{parameter}{GIVEN}{mark}{count}{BYTES}"));
            if !logged("") && !logged(SOME) {
                found.say(place, parameter, Said::BytesOfAnotherLength);
            }
        }
        // Each object the answer holds is asked which it is, in order: the line it logs names it.
        let objects = answers
            .get(at)
            .map(|answer| answer.unnamed.as_slice())
            .unwrap_or_default();
        let asked: Vec<&str> = after
            .iter()
            .map(|line| line.rsplit_once(ON).map_or("", |(_, object)| object))
            .collect();
        let is_of = |(kinds, object): (&Vec<String>, &&str)| {
            kinds
                .iter()
                .any(|kind| object.starts_with(&format!("{IDENTITY}{kind}{AFTER_A_KIND}")))
        };
        if asked.len() != objects.len() || !objects.iter().zip(&asked).all(is_of) {
            found.say(place, ANSWER, Said::NotAsked);
        }
        if asked.iter().collect::<BTreeSet<_>>().len() < asked.len() {
            found.say(place, ANSWER, Said::OneObjectAnswered);
        }
        lines.push(line);
    }
    let shown: Vec<Shown<'_>> = lines
        .iter()
        .map(|line| read_arguments(Shown::new(interfaces, line), method, *kind))
        .collect();
    if *nulled {
        return hold_nulled(place, &shown, method, found);
    }
    for shown in &shown {
        let mut seen = BTreeSet::new();
        for (part, object) in &shown.objects {
            if !seen.insert(*object) {
                found.say(place, part, Said::OneObjectPassed);
            }
            if object.contains(&[AFTER_A_KIND.to_string().as_str(), NEW].concat()) {
                found.say(place, part, Said::NotHeld);
            }
        }
    }
    hold_values(place, &shown, true, found);
}

/// Returns whether a parameter of type `ty` is bytes of the caller's, given or not.
pub(crate) fn holds_bytes(ty: &Type) -> bool {
    matches!(ty, Type::Named(name, given) if name == HELD_BYTES || name == OPTION && given.iter().any(holds_bytes))
}

/// Returns each method of the API `alias`'s library and kinds, by its key, with each kind whose objects answer it (none: an export).
pub(crate) fn methods_of<'a>(
    interfaces: &'a Interfaces,
    alias: &str,
) -> BTreeMap<String, (&'a Method, Vec<Option<String>>)> {
    let mut methods: BTreeMap<String, (&Method, Vec<Option<String>>)> = BTreeMap::new();
    let Some((library, read)) = interfaces.library(alias) else {
        return methods;
    };
    for method in &read.methods {
        methods.insert(export_key(alias, &method.name), (method, vec![None]));
    }
    for (name, library) in interfaces.extended([library]) {
        for (kind, bounds) in &library.kinds {
            for (name, answered) in interfaces
                .extended(bounds.iter().map(String::as_str))
                .into_iter()
                .map(|(of, answered)| ((alias_of(name), of), answered))
            {
                for method in &answered.methods {
                    methods
                        .entry(key(&interface_of(name.1), &method.name))
                        .or_insert((method, Vec::new()))
                        .1
                        .push(Some([name.0, kind.as_str()].join(PATH)));
                }
            }
        }
    }
    methods
}

/// Returns every kind of object of the API `alias`'s library and of those it extends.
fn kinds_of(interfaces: &Interfaces, alias: &str) -> Vec<String> {
    let library = interfaces.library(alias).map(|(name, _)| name);
    let kinds = |(name, read): (&str, &super::interfaces::Trait)| {
        read.kinds
            .iter()
            .filter(|(_, bounds)| {
                bounds
                    .iter()
                    .any(|bound| interfaces.traits.contains_key(bound))
            })
            .map(|(kind, _)| [alias_of(name), kind.as_str()].join(PATH))
            .collect::<Vec<_>>()
    };
    interfaces
        .extended(library)
        .into_iter()
        .flat_map(kinds)
        .collect()
}

/// Adds the part of each list a value of type `ty` at `part` holds.
pub(crate) fn lists_of(interfaces: &Interfaces, part: &str, ty: &Type, lists: &mut Vec<String>) {
    match ty {
        Type::List(element) => {
            lists.push(part.to_string());
            lists_of(interfaces, &format!("{part}{ELEMENTS_OF}"), element, lists);
        }
        Type::Array(element) => {
            lists_of(interfaces, &format!("{part}{ELEMENTS_OF}"), element, lists)
        }
        Type::Tuple(parts) => parts
            .iter()
            .enumerate()
            .for_each(|(at, ty)| lists_of(interfaces, &part_of(part, at), ty, lists)),
        Type::Object(_) => {}
        Type::Named(name, given) => match (name.as_str(), interfaces.shapes.get(name)) {
            (LIST, _) => given.iter().for_each(|element| {
                lists_of(
                    interfaces,
                    part,
                    &Type::List(Box::new(element.clone())),
                    lists,
                )
            }),
            (OPTION, _) => given
                .iter()
                .for_each(|ty| lists_of(interfaces, part, ty, lists)),
            (RESULT, _) => given
                .iter()
                .for_each(|ty| lists_of(interfaces, part, ty, lists)),
            (_, Some(Shape::Fields(fields))) => fields
                .iter()
                .for_each(|(field, ty)| lists_of(interfaces, &part_of(part, field), ty, lists)),
            (_, Some(Shape::Members(members))) => members
                .iter()
                .for_each(|(member, ty)| lists_of(interfaces, &part_of(part, member), ty, lists)),
            _ => {}
        },
    }
}

/// Returns each list a line of the limit drive shows: its method's key, its part, its elements' count, and whether two name one object.
fn limited_lists(
    line: &str,
    methods: &BTreeMap<String, (&Method, Vec<Option<String>>)>,
    interfaces: &Interfaces,
) -> Vec<(String, String, usize, bool)> {
    let listed = |shown: &Shown<'_>, place: &str| -> Vec<(String, String, usize, bool)> {
        let named_twice = |part: &str| {
            let of: Vec<&str> = shown
                .objects
                .iter()
                .filter(|(of, _)| {
                    of.strip_prefix(part)
                        .is_some_and(|rest| rest.starts_with(ELEMENTS_OF))
                })
                .map(|(_, object)| *object)
                .collect();
            of.iter().collect::<BTreeSet<_>>().len() < of.len()
        };
        shown
            .counted
            .iter()
            .map(|list| {
                (
                    key_of(place),
                    list.part.clone(),
                    list.count,
                    named_twice(&list.part),
                )
            })
            .collect()
    };
    if let Some((label, received)) = line.split_once(RECEIVED) {
        // (A call's label names its kind, a limit's what is limited.)
        let place = label.split_whitespace().next().unwrap_or_default();
        let (Some((method, _)), Some((own, _))) =
            (methods.get(&key_of(place)), own_line(received, place))
        else {
            return Vec::new();
        };
        // (Of a list cut short by its digest, what is there is counted, and what follows it read.)
        listed(
            &read_arguments(Shown::counting(interfaces, &own), method, None),
            place,
        )
    } else if let Some((place, answer)) = line.split_once(ANSWERED) {
        let Some((method, _)) = methods.get(&key_of(place)) else {
            return Vec::new();
        };
        let answer = bare(answer);
        listed(
            &read_answer_into(Shown::counting(interfaces, &answer), &method.answer),
            place,
        )
    } else {
        Vec::new()
    }
}

/// Returns the name of every interface and export of the API `alias`: its kinds' and its library's, and those of the APIs it extends.
///
/// An interface of no method of its own is left out.
pub fn interfaces_answered(alias: &str) -> BTreeSet<String> {
    let interfaces = Interfaces::of_every_api();
    let libraries = interfaces.extended(interfaces.library(alias).map(|(name, _)| name));
    let kinds = libraries
        .iter()
        .flat_map(|(_, library)| library.kinds.iter().flat_map(|(_, bounds)| bounds));
    let answered = interfaces
        .extended(kinds.map(String::as_str))
        .into_iter()
        .filter(|(_, read)| !read.methods.is_empty())
        .map(|(name, _)| interface_of(name));
    answered
        .chain(libraries.iter().flat_map(|(name, library)| {
            library
                .methods
                .iter()
                .filter_map(|method| export_of(alias_of(name), &method.name))
        }))
        .collect()
}

/// Returns every method of the API `alias` whose answer the suite compares with no other, by its key.
///
/// No call of it reaches an implementation through both glues, or the glue answers it: `LEFT_OUT` and `SHORT` say why. (The
/// immediate context the glue holds is compared all the same, as an object or none.)
pub(crate) fn not_compared(alias: &str) -> BTreeSet<String> {
    let interfaces = Interfaces::of_every_api();
    let methods = methods_of(&interfaces, alias);
    LEFT_OUT
        .iter()
        .filter(|(_, why)| *why != KEPT)
        .map(|(place, _)| *place)
        .chain(answered_by_a_glue(alias))
        .map(key_of)
        .filter(|place| methods.contains_key(place))
        .collect()
}

/// Returns each method of `held`, those a recorder's own test holds the answers of, that a drive compares, and each other `not_compared` names.
pub(crate) fn held_otherwise(alias: &str, held: &[&str]) -> Vec<Finding> {
    let (held, wanted): (BTreeSet<String>, _) = (
        held.iter().map(|place| key_of(place)).collect(),
        not_compared(alias),
    );
    let more = held
        .difference(&wanted)
        .map(|place| Said::HeldThoughCompared.of(place, ""));
    more.chain(
        wanted
            .difference(&held)
            .map(|place| Said::NotHeldHere.of(place, "")),
    )
    .collect()
}

/// Returns how the drive of the API `alias`'s suite differs from one whose every call is whole but for what `SHORT` names.
///
/// `lines` is what the drive noted of a recorder called directly, `limits` what the limit drive noted, and `made` how many
/// objects of each kind the suite made, with the method that made the second. A shortage `SHORT` does not name is told, and one it names that is not found.
pub(crate) fn differences(
    alias: &str,
    lines: &[String],
    limits: &[String],
    made: &[(&str, usize, &str)],
) -> Vec<String> {
    differences_from(
        shortages(alias, lines, limits, made),
        &named_of(SHORT, alias),
    )
}

/// Returns everything the calls of the drive of the API `alias`'s suite leave out (`differences`).
pub(crate) fn shortages(
    alias: &str,
    lines: &[String],
    limits: &[String],
    made: &[(&str, usize, &str)],
) -> Found {
    let interfaces = Interfaces::of_every_api();
    let methods = methods_of(&interfaces, alias);
    let left_out: BTreeSet<String> = LEFT_OUT.iter().map(|(place, _)| key_of(place)).collect();
    let mut found = Found::default();
    let calls = calls(lines);
    // The rounds of one call stand side by side.
    let rounds = calls.chunk_by(|one, next| {
        (one.place, one.kind, one.nulled) == (next.place, next.kind, next.nulled)
    });
    let mut called: BTreeSet<(String, Option<String>, bool)> = BTreeSet::new();
    let count = |kind: &str| {
        made.iter()
            .filter(|(of, ..)| *of == kind)
            .map(|(_, count, _)| count)
            .sum::<usize>()
    };
    for rounds in rounds.filter(|rounds| rounds[0].kind.is_none_or(|kind| count(kind) > 0)) {
        let place = key_of(rounds[0].place);
        called.insert((
            place.clone(),
            rounds[0].kind.map(str::to_string),
            rounds[0].nulled,
        ));
        match methods.get(&place) {
            Some((method, _)) => hold(&interfaces, rounds, method, &mut found),
            None => found.say(rounds[0].place, "", Said::CallsNoMethod),
        }
    }
    // A list is at a limit where it holds more than the drive's own calls give it.
    let mut ordinary: BTreeMap<(String, String), usize> = BTreeMap::new();
    for (place, part, count, _) in lines
        .iter()
        .flat_map(|line| limited_lists(line, &methods, &interfaces))
    {
        let most = ordinary.entry((place, part)).or_default();
        *most = count.max(*most);
    }
    let mut long: BTreeSet<(String, String)> = BTreeSet::new();
    for (place, part, count, named_twice) in limits
        .iter()
        .flat_map(|line| limited_lists(line, &methods, &interfaces))
    {
        if named_twice {
            found.say(&place, &part, Said::OneObjectAtALimit);
        }
        let list = (place, part);
        if ordinary.get(&list).is_none_or(|most| count > *most) {
            long.insert(list);
        }
    }
    for (place, (method, kinds)) in methods
        .iter()
        .filter(|(place, _)| !left_out.contains(*place))
    {
        let nulled = method.parameters.iter().any(|(_, ty)| may_be_nulled(ty));
        // (A kind never made is a shortage of its own.)
        let kinds: Vec<&Option<String>> = kinds
            .iter()
            .filter(|kind| kind.as_deref().is_none_or(|kind| count(kind) > 0))
            .collect();
        for (drive, said) in [(false, Said::NotCompared), (true, Said::NotNulled)]
            .into_iter()
            .filter(|(drive, _)| !drive || nulled)
        {
            let missing: Vec<&Option<String>> = kinds
                .iter()
                .copied()
                .filter(|kind| !called.contains(&(place.clone(), (*kind).clone(), drive)))
                .collect();
            if !missing.is_empty() && missing.len() == kinds.len() {
                found.say(place, "", said);
                continue;
            }
            missing
                .into_iter()
                .for_each(|kind| found.say(place, kind.as_deref().unwrap_or_default(), said));
        }
        if called.iter().all(|(of, ..)| of != place) {
            continue;
        }
        let mut lists = Vec::new();
        method
            .parameters
            .iter()
            .for_each(|(parameter, ty)| lists_of(&interfaces, parameter, ty, &mut lists));
        lists_of(&interfaces, ANSWER, &method.answer, &mut lists);
        lists
            .into_iter()
            .filter(|part| !long.contains(&(place.clone(), part.clone())))
            .for_each(|part| found.say(place, &part, Said::NeverLong));
    }
    for kind in kinds_of(&interfaces, alias) {
        match count(&kind) {
            0 => found.say(&kind, "", Said::NeverMade),
            1 => found.say(&kind, "", Said::MadeOnce),
            _ => {
                let by_id = made
                    .iter()
                    .any(|(of, _, method)| *of == kind && method.contains(BY_ID));
                if by_id
                    && methods.iter().any(|(place, (method, _))| {
                        !left_out.contains(place) && creates(method, &kind)
                    })
                {
                    found.say(&kind, "", Said::MadeById);
                }
            }
        }
    }
    found
}

/// The mark between the method that made an object and the kind its interface id asked for.
const BY_ID: &str = " for ";
/// What the name of a method that creates an object starts with.
const CREATIONS: &[&str] = &["create", "enum"];

/// Returns whether `method` creates an object of `kind` and hands out that alone.
fn creates(method: &Method, kind: &str) -> bool {
    let handed_out = |ty: &Type| matches!(ty, Type::Object(of) if of == kind);
    let answers = match &method.answer {
        Type::Named(_, given) => given.first().is_some_and(handed_out),
        ty => handed_out(ty),
    };
    answers && CREATIONS.iter().any(|start| method.name.starts_with(start))
}

/// Returns each shortage found that `named` does not name, and each it names that is not found.
pub(crate) fn differences_from(found: Found, named: &[Shortage<'_>]) -> Vec<String> {
    let found: BTreeSet<Finding> = found
        .0
        .into_iter()
        .map(|finding| finding.said.of(key_of(&finding.place), finding.part))
        .collect();
    let named: BTreeSet<Finding> = named
        .iter()
        .map(|(place, part, said)| said.of(key_of(place), part))
        .collect();
    let untold = found
        .difference(&named)
        .map(|shortage| format!("{shortage}{}", Said::Unexplained));
    untold
        .chain(
            named
                .difference(&found)
                .map(|shortage| format!("{shortage}{}", Said::NotSo)),
        )
        .collect()
}

#[cfg(test)]
#[path = "whole_tests.rs"]
mod whole_tests;
