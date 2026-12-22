//! The random choices the hostile crates' fuzz makes, as the implementation behind both glues sees them.
//!
//! Every method the calling glue calls through lists what each of its arguments may be (`CHOICES`): an optional value
//! given or none, a list of each length, a reference naming each kind, a union holding each member, a text of each form,
//! a Boolean of each value. The lists are made of the trait's types alone and share no code with the fuzz
//! (src/glue_hostile.rs `argument_random`), so that a fuzz that never makes one of its choices is seen.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use super::Writer;
use crate::emit::alias;
use crate::rust_types;

/// One part of a method's arguments the fuzz chooses at random, with every choice it has.
///
/// The part is its path from the argument's name down.
pub(super) type Choice = (String, Vec<String>);

/// The choices of an optional value.
const GIVEN: &str = "given";
const NONE: &str = "none";
/// The variables a generated note binds: an optional value's own, a list's element and a union's member.
const ELEMENT: &str = "element";
const MEMBER: &str = "member";
/// The end of a C text's type, whichever path it is written by.
const TEXT_TYPE: &str = "CString";
/// The end of the name of a reference of several kinds, and the one of every kind of an API.
const REFERENCE_SUFFIX: &str = "Ref";
const REFERENCE_OF_EVERY_KIND: &str = "::UnknownRef";
/// The starts of a borrowed list's type, by a named lifetime or by none, and the mark of a fixed array's.
const SLICE_STARTS: [&str; 2] = ["&[", "&'_ ["];
const ARRAY_LENGTH: char = ';';
/// The kind of an object that is neither side's own.
const FOREIGN: &str = "#foreign";
/// The texts told apart: an empty one and any other.
const TEXTS: [&str; 2] = ["empty", "text"];
/// The lengths of a list told apart: none, one element, and more (whose elements a glue may mix up).
const LENGTHS: [&str; 3] = ["0", "1", "more"];
/// The two Booleans, as Rust writes them.
const TRUTHS: [&str; 2] = ["false", "true"];

/// The hostile crate's notes of the choices that reached it, the same in every hostile crate.
pub(super) const HOSTILE_CHOICES: &str = r#"
/// Whether the choices of the calls that reach the implementation are noted (`note_choices`).
static NOTING: AtomicBool = AtomicBool::new(false);
/// Each choice noted: the method's place, the part of its arguments chosen, and the choice.
static CHOSEN: Mutex<std::collections::BTreeSet<(String, String, String)>> = Mutex::new(std::collections::BTreeSet::new());

/// Notes the choices of every call that reaches the implementation from now on, or stops; forgets those noted before.
pub fn note_choices(noting: bool) {
    CHOSEN.lock().unwrap_or_else(PoisonError::into_inner).clear();
    NOTING.store(noting, Ordering::SeqCst);
}

/// Returns whether choices are noted now.
fn noting() -> bool {
    NOTING.load(Ordering::SeqCst)
}

/// Notes that a call of `place` reached the implementation with `choice` at `part` of its arguments.
fn chose(place: &str, part: &str, choice: &str) {
    CHOSEN.lock().unwrap_or_else(PoisonError::into_inner).insert((place.to_string(), part.to_string(), choice.to_string()));
}

/// Returns every choice noted, in order.
pub fn choices_reached() -> Vec<(String, String, String)> {
    CHOSEN.lock().unwrap_or_else(PoisonError::into_inner).iter().cloned().collect()
}

/// How a list's length is noted: `0`, `1` or `more`.
fn length(elements: usize) -> &'static str {
    match elements {
        0 => "0",
        1 => "1",
        _ => "more",
    }
}

/// Returns every choice `CHOICES` lists, in order, but those naming a kind (`#`) of which no object is `held`: the fuzz
/// cannot pass one.
pub fn choices_listed(held: &[&str]) -> Vec<(String, String, String)> {
    let mut listed: Vec<(String, String, String)> = CHOICES
        .iter()
        .flat_map(|(place, part, choices)| choices.iter().map(|choice| (place.to_string(), part.to_string(), choice.to_string())))
        .filter(|(_, _, choice)| !choice.starts_with('#') || held.contains(&choice.as_str()))
        .collect();
    listed.sort();
    listed
}
"#;

/// Returns how a choice names the kind `name` of the API of alias `api`: `#api::Kind`.
pub(super) fn kind_text(api: &str, name: &str) -> String {
    format!("#{api}::{name}")
}

/// Returns the element type of a list by reference or owned; none for a fixed array or any other type.
fn element_of(ty: &str) -> Option<&str> {
    let borrowed = || SLICE_STARTS.iter().find_map(|start| ty.strip_prefix(start)).and_then(|rest| rest.strip_suffix(']'));
    ty.strip_prefix(rust_types::LIST_START).and_then(|rest| rest.strip_suffix('>')).or_else(borrowed).map(str::trim).filter(|_| !ty.contains(ARRAY_LENGTH))
}

/// Returns `choices` as owned texts.
fn owned(choices: &[&str]) -> Vec<String> {
    choices.iter().map(|choice| (*choice).to_string()).collect()
}

/// Returns the expression of which of `TEXTS` the C text `value` is.
fn text_choice(value: &str) -> String {
    let [empty, text] = TEXTS;
    format!("if {value}.is_empty() {{ {empty:?} }} else {{ {text:?} }}")
}

/// Returns the line noting the choice the expression `choice` names, a text, at `part`.
fn chose(place: &str, part: &str, choice: &str) -> String {
    format!("chose({place}, {part:?}, {choice});\n")
}

impl Writer<'_, '_> {
    /// Returns the lines noting each choice the arguments `inputs` of a method carry, and adds each to `choices`.
    ///
    /// `named_place` is the constant holding the method's place.
    pub(super) fn noted_choices(&self, named_place: &str, inputs: &[(String, String)], choices: &mut Vec<Choice>) -> String {
        inputs.iter().map(|(name, ty)| self.noted_choice(named_place, name, name, ty, choices)).collect()
    }

    /// Returns the lines noting each choice `value`, of type `ty`, carries at `part` and below it, and adds each to
    /// `choices`.
    fn noted_choice(&self, place: &str, part: &str, value: &str, ty: &str, choices: &mut Vec<Choice>) -> String {
        let ty = ty.trim();
        if let Some(inner) = ty.strip_prefix(rust_types::OPTION_START).and_then(|rest| rest.strip_suffix('>')).map(str::trim) {
            if inner.ends_with(TEXT_TYPE) {
                choices.push((part.to_string(), std::iter::once(NONE).chain(TEXTS).map(str::to_string).collect()));
                return chose(place, part, &format!("{value}.as_ref().map_or({NONE:?}, |given| {})", text_choice(GIVEN)));
            }
            choices.push((part.to_string(), owned(&[GIVEN, NONE])));
            let mut lines = chose(place, part, &format!("if {value}.is_some() {{ {GIVEN:?} }} else {{ {NONE:?} }}"));
            let below = self.noted_choice(place, part, GIVEN, inner, choices);
            if !below.is_empty() {
                let _ = write!(lines, "if let Some(given) = &{value} {{\n{below}}}\n");
            }
            return lines;
        }
        if let Some(element) = element_of(ty) {
            let length = format!("{part}.len()");
            let mut lines = chose(place, &length, &format!("length({value}.len())"));
            choices.push((length, owned(&LENGTHS)));
            let below = self.noted_choice(place, &format!("{part}[]"), ELEMENT, element, choices);
            if !below.is_empty() {
                let _ = write!(lines, "for element in {value}.iter() {{\n{below}}}\n");
            }
            return lines;
        }
        if ty.ends_with(TEXT_TYPE) {
            choices.push((part.to_string(), owned(&TEXTS)));
            return chose(place, part, &text_choice(value));
        }
        if ty == rust_types::BOOL {
            choices.push((part.to_string(), owned(&TRUTHS)));
            return chose(place, part, &format!("&{value}.to_string()"));
        }
        let bare = ty.trim_start_matches('&').trim();
        let path = bare.split_once('<').map_or(bare, |(path, _)| path);
        if bare != path && path.ends_with(REFERENCE_SUFFIX) {
            return self.noted_reference(place, part, value, path, choices);
        }
        let shapes = self.shapes.borrow();
        if let Some(variants) = shapes.variants_of(bare) {
            choices.push((part.to_string(), variants.iter().map(|(name, _)| name.clone()).collect()));
            let mut arms = String::new();
            for (name, member) in &variants {
                let below = self.noted_choice(place, &format!("{part}.{name}"), MEMBER, member, choices);
                let _ = write!(arms, "{path}::{name}(member) => {{\n{}{below}}}\n", chose(place, part, &format!("{name:?}")));
            }
            return format!("match &{value} {{\n{arms}}}\n");
        }
        shapes.fields_of(bare).unwrap_or_default().iter().map(|(field, field_type)| self.noted_choice(place, &format!("{part}.{field}"), &format!("{value}.{field}"), field_type, choices)).collect()
    }

    /// Returns the lines noting the kind a reference of several kinds, `value` of the enum `path`, names.
    fn noted_reference(&self, place: &str, part: &str, value: &str, path: &str, choices: &mut Vec<Choice>) -> String {
        let named = |kind: &crate::emit::Kind| (kind.name.clone(), kind_text(&alias(self.g.apis[kind.api]), &kind.name));
        let kinds: BTreeSet<(String, String)> = match path.strip_suffix(REFERENCE_OF_EVERY_KIND) {
            Some(api) => self.g.kinds.iter().filter(|kind| alias(self.g.apis[kind.api]) == api).map(named).collect(),
            None => self.g.kinds_deriving(&self.enum_interface(path)).into_iter().map(|kind| named(&self.g.kinds[kind])).collect(),
        };
        let mut arms: String = kinds.iter().map(|(kind, text)| format!("{path}::{kind}(_) => {text:?},\n")).collect();
        if path.ends_with(REFERENCE_OF_EVERY_KIND) {
            // (A foreign object: the fuzz holds none, so it is no choice of its.)
            let _ = writeln!(arms, "{path}::Unknown(_) => {FOREIGN:?},");
        }
        choices.push((part.to_string(), kinds.into_iter().map(|(_, text)| text).collect()));
        chose(place, part, &format!("match &{value} {{\n{arms}}}"))
    }

    /// Returns whether the calling glue lets no call of `place` with `choice` at `part` through: a Boolean a pin refuses
    /// (src/api.rs `Hold::Refuses`), or a line of src/api.rs `NEVER_CROSSES`.
    fn never_crosses(&self, place: &str, part: &str, choice: &str) -> bool {
        let refused = self.g.holds_of(place).iter().any(|hold| matches!(hold, crate::api::Hold::Refuses { param, when: "{}", .. } if crate::names::value_name(param) == part && choice == TRUTHS[1]));
        refused || crate::api::NEVER_CROSSES.iter().any(|(method, argument, chosen, _)| (*method, *argument, *chosen) == (place, part, choice))
    }

    /// Returns the hostile crate's `CHOICES`, of every choice listed (`listed_choices`).
    pub(super) fn choices_table(&self) -> String {
        let mut rows: Vec<String> = Vec::new();
        for (place, (part, choices)) in self.listed_choices.borrow().iter() {
            let choices: Vec<&String> = choices.iter().filter(|choice| !self.never_crosses(place, part, choice)).collect();
            let row = format!("    ({}, {part:?}, &{choices:?}),\n", self.text_constant(place));
            if !rows.contains(&row) {
                rows.push(row);
            }
        }
        format!(
            "/// Each part of the arguments of a method the calling glue calls through that the fuzz chooses at random, by its\n/// method's place and its path from the argument's name down, with every choice it has: a fuzz shows exactly these reach\n/// the implementation (`choices_reached`).\npub const CHOICES: &[(&str, &str, &[&str])] = &[\n{}];\n",
            rows.concat()
        )
    }
}
