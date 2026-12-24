//! The random choices the hostile crates' fuzz makes, as the implementation behind both glues sees them.
//!
//! `CHOICES` lists what each argument may be, made of the trait's types alone: it shares no code with the fuzz
//! (src/glue_hostile.rs `argument_random`). A type of no form fails generation, and what is left out is `LEFT_OUT`.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use super::Writer;
use crate::api::Hold;
use crate::emit::alias;
use crate::names::{self, PATH_SEPARATOR, REFERENCE_OF_EVERY_KIND, REFERENCE_SUFFIX};
use crate::rust_types::{self, SLICE_START};

/// One part of a method's arguments the fuzz chooses at random, with every choice it has.
///
/// The part is its path from the argument's name down.
pub(super) type Choice = (String, Vec<String>);

/// The part of a call that is no argument's: what is told of it is that a fuzz calls the method at all.
const WHOLE_CALL: &str = "";
/// The variables a generated note binds: a list's element and a union's member.
const ITEM: &str = "item";
const MEMBER: &str = "member";
/// The ends of a C text's type, owned and borrowed, whichever path it is written by.
const TEXT_TYPES: [&str; 2] = ["CString", "CStr"];
/// The end of the path of the bytes a caller lends.
const LENT_BYTES: &str = "::HeldBytesMut";
/// The ends of the paths of a GPU address and of a descriptor, and the fields of each told apart.
const GPU_ADDRESS: &str = "::GpuAddress";
const RESOURCE_FIELD: &str = "resource";
const OFFSET_FIELD: &str = "offset";
const DESCRIPTOR: &str = "::Descriptor";
const INDEX_FIELD: &str = "index";
/// The starts of the type of an object of one kind: an argument's, and a structure's field's.
const OBJECT_STARTS: [&str; 2] = ["&<", "&'a <"];
/// The type parameter of a structure generic over its GPU addresses.
const ADDRESS_PARAMETER: &str = "Address";
/// What is told of a part of an argument, by one word: in the lists, and by a constant of the hostile crates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Word {
    Called,
    Given,
    NotGiven,
    False,
    True,
    Empty,
    Text,
    Zero,
    AnotherNumber,
    One,
    More,
    UnlikeTheFirst,
    UnlikeTheLast,
    Foreign,
}

/// Each word, with its text, the constant of the hostile crates that holds it, and what it says.
const WORDS: [(Word, &str, &str, &str); 14] = [
    (Word::Called, "called", "CALLED", "That a call reached the implementation at all."),
    (Word::Given, "given", "GIVEN", "An optional value that is given."),
    (Word::NotGiven, "none", "NONE", "An optional value that is not given."),
    (Word::False, "false", "FALSE", "A Boolean that is false."),
    (Word::True, "true", "TRUE", "A Boolean that is true."),
    (Word::Empty, "empty", "EMPTY", "A text of no character."),
    (Word::Text, "text", "TEXT", "A text of one character or more."),
    (Word::Zero, "0", "ZERO", "The number zero, or a list of no element."),
    (Word::AnotherNumber, "other", "ANOTHER_NUMBER", "A number other than zero."),
    (Word::One, "1", "ONE", "A list of one element."),
    (Word::More, "more", "MORE", "A list of two elements or more."),
    (Word::UnlikeTheFirst, "unlike the first", "UNLIKE_THE_FIRST", "An element of a list unlike the first."),
    (Word::UnlikeTheLast, "unlike the last", "UNLIKE_THE_LAST", "A resource other than the last one named at the same place."),
    (Word::Foreign, "foreign", "FOREIGN", "An object of no kind of these APIs."),
];

impl Word {
    /// Returns the word's text, as the lists hold it.
    fn text(self) -> &'static str {
        WORDS.iter().find(|(word, ..)| *word == self).map_or("", |(_, text, ..)| text)
    }

    /// Returns the constant of the hostile crates that holds the word.
    fn constant(self) -> String {
        named(self.text())
    }
}

/// The choices of an optional value: given, or none.
const PRESENCES: [Word; 2] = [Word::Given, Word::NotGiven];
/// The texts told apart: an empty one and any other.
const TEXTS: [Word; 2] = [Word::Empty, Word::Text];
/// The lengths of a list told apart: none, one element, and more (whose elements a glue may mix up).
const LENGTHS: [Word; 3] = [Word::Zero, Word::One, Word::More];
/// What is told of a list's or an array's elements together, which no fuzz repeating the first passes.
const ELEMENTS: [Word; 1] = [Word::UnlikeTheFirst];
/// What is told of the resource a GPU address names, which no fuzz of one buffer passes.
const RESOURCES: [Word; 1] = [Word::UnlikeTheLast];
/// The numbers told apart, an enumeration's and a handle's too: zero, which a glue that drops one passes, and any other.
const NUMBERS: [Word; 2] = [Word::Zero, Word::AnotherNumber];
const TRUTHS: [Word; 2] = [Word::False, Word::True];

/// The mark between a part and a part of it, what a list's length is named, and the field of a number.
const FIELD_MARK: char = '.';
const LENGTH_PART: &str = "len()";
const NUMBER_FIELD: &str = "0";
const LENT_LENGTH: &str = "bytes.len()";
/// The choice each condition of a pin (src/api.rs `Hold::Refuses`) refuses, where it refuses one whole.
const REFUSED_CHOICES: [(&str, Word); 2] = [("{}", Word::True), ("{} != 0", Word::AnotherNumber)];

/// What `CHOICES` does not tell of an argument, and why, in the doc comment of every one written.
const LEFT_OUT: &str = "/// It leaves out, each for its reason:
/// - which object of one kind an argument names: the driver holds one of each kind;
/// - an object of no kind of these APIs: the driver holds none, and the tests of the serving glue pass one from C;
/// - which heap a descriptor is of: the glue passes one of the type its method takes, and the driver holds one of each type;
/// - which number other than zero a number, an enumeration or a handle is: the glue passes each the same way, or refuses it
///   by a rule with a test of its own;
/// - which text other than the empty one: the glue copies each the same way, up to a length with a test of its own;
/// - what the bytes a caller lends hold: the glue passes a view of them, whose reads and writes have tests of their own;
/// - how many elements more than one a list has, and which of them are unlike the first;
/// - which choices of two parts are made in one call;
/// - an export of another API, which this crate implements too: that API's own crate lists it;
/// - a method no call of which hands the implementation its arguments: component-object-model's conformance crate names each
///   with its reason (`arguments::LEFT_OUT`), and a test compares.
";

/// What shows that the choices listed reach the implementation, in the crate of an API with a driver and in one without.
const FUZZED: &str = "a fuzz shows exactly these reach the implementation\n/// (`choices_reached`).";
const NOT_FUZZED: &str = "this API has no library to load, so no fuzz of this\n/// crate's shows that they reach an implementation.";

/// Returns the hostile crate's notes of the choices that reached it, the same in every hostile crate.
pub(super) fn hostile_choices() -> String {
    let constants: String = WORDS.iter().map(|(_, text, name, summary)| format!("/// {summary}\nconst {name}: &str = {text:?};\n")).collect();
    HOSTILE_CHOICES.replace("@NAMED_CHOICES@", &constants)
}

/// The notes, `@NAMED_CHOICES@` standing for the constants of `WORDS`.
const HOSTILE_CHOICES: &str = r#"
/// Whether the choices of the calls that reach the implementation are noted (`note_choices`).
static NOTING: AtomicBool = AtomicBool::new(false);
/// One choice: the method's place, the part of its arguments chosen, and what it was.
pub type Choice = (&'static str, &'static str, &'static str);
@NAMED_CHOICES@/// Each choice noted.
static CHOSEN: Mutex<std::collections::BTreeSet<Choice>> = Mutex::new(std::collections::BTreeSet::new());

/// Notes the choices of every call that reaches the implementation from now on.
pub fn note_choices() {
    NOTING.store(true, Ordering::SeqCst);
}

/// Returns whether choices are noted now.
fn noting() -> bool {
    NOTING.load(Ordering::SeqCst)
}

/// Notes that a call of `place` reached the implementation with `choice` at `part` of its arguments.
fn chose(place: &'static str, part: &'static str, choice: &'static str) {
    CHOSEN.lock().unwrap_or_else(PoisonError::into_inner).insert((place, part, choice));
}

/// Returns every choice noted, in order.
pub fn choices_reached() -> Vec<Choice> {
    CHOSEN.lock().unwrap_or_else(PoisonError::into_inner).iter().copied().collect()
}

/// The resource the last GPU address named, by the method's place and the part of its arguments: its identity.
static ADDRESSED: Mutex<BTreeMap<(&'static str, &'static str), u64>> = Mutex::new(BTreeMap::new());

/// Notes that a GPU address names the resource `identity`, and whether the last one at the same part named another.
fn addressed(place: &'static str, part: &'static str, identity: u64) {
    let last = ADDRESSED.lock().unwrap_or_else(PoisonError::into_inner).insert((place, part), identity);
    if last.is_some_and(|last| last != identity) {
        chose(place, part, UNLIKE_THE_LAST);
    }
}

/// How a number, written `shown`, is noted: `ZERO` or `ANOTHER_NUMBER`.
fn number(shown: &str) -> &'static str {
    if shown == ZERO { ZERO } else { ANOTHER_NUMBER }
}

/// How a list's length is noted: `ZERO`, `ONE` or `MORE`.
fn length(elements: usize) -> &'static str {
    match elements {
        0 => ZERO,
        1 => ONE,
        _ => MORE,
    }
}

/// Returns whether an element of a list, each written as `shown` gives it, is unlike the first.
fn unlike(mut shown: impl Iterator<Item = String>) -> bool {
    shown.next().is_some_and(|first| shown.any(|one| one != first))
}

/// Returns every choice `CHOICES` lists, in order.
pub fn choices_listed() -> Vec<Choice> {
    let mut listed: Vec<Choice> = CHOICES.iter().flat_map(|&(place, part, choices)| choices.iter().map(move |&choice| (place, part, choice))).collect();
    listed.sort_unstable();
    listed
}

#[cfg(test)]
mod choices_tests {
    use super::{Choice, addressed, choices_reached, length, number, unlike};

    /// A list's elements are unlike the first only where one is: not in an empty list, nor in one of one element or of the
    /// same element again.
    #[test]
    fn elements_are_unlike_the_first_only_where_one_is() {
        let lists: [&[&str]; 5] = [&[], &["a"], &["a", "a"], &["a", "b"], &["a", "a", "b"]];
        assert_eq!(lists.map(|list| unlike(list.iter().map(|one| one.to_string()))), [false, false, false, true, true]);
    }

    /// A resource is noted only where the last one named at the same part of the same method was another.
    #[test]
    fn a_resource_is_noted_only_where_the_last_one_was_another() {
        let noted = |place: &'static str, resources: &[(&'static str, u64)]| -> Vec<Choice> {
            resources.iter().for_each(|&(part, identity)| addressed(place, part, identity));
            choices_reached().into_iter().filter(|(at, ..)| *at == place).collect()
        };
        assert_eq!(noted("the same resource", &[("a", 1), ("a", 1), ("b", 2), ("b", 2)]), []);
        assert_eq!(noted("another resource", &[("a", 1), ("b", 1), ("a", 2)]), [("another resource", "a", "unlike the last")]);
    }

    /// A number is told from zero alone, a length up to one.
    #[test]
    fn numbers_and_lengths_are_told_apart_as_documented() {
        assert_eq!(["0", "1", "-1", "0.5", "NaN"].map(number), ["0", "other", "other", "other", "other"]);
        assert_eq!([0, 1, 2, 3].map(length), ["0", "1", "more", "more"]);
    }
}
"#;

/// Returns the element type of a list by reference or owned; none for any other type.
fn element_of(ty: &str) -> Option<&str> {
    let borrowed = || ty.strip_prefix(SLICE_START).and_then(|rest| rest.strip_suffix(rust_types::LIST_CLOSE));
    ty.strip_prefix(rust_types::LIST_START).and_then(|rest| rest.strip_suffix(rust_types::GENERIC_CLOSE)).or_else(borrowed)
}

/// Returns whether `ty` is a C text's type, owned or borrowed.
fn is_text(ty: &str) -> bool {
    TEXT_TYPES.iter().any(|end| ty.ends_with(end))
}

/// Returns the texts of `words`.
fn owned(words: &[Word]) -> Vec<String> {
    words.iter().map(|word| word.text().to_string()).collect()
}

/// Returns the constant of the hostile crate that names `choice` (`WORDS`); the text itself for any other.
fn named(choice: &str) -> String {
    WORDS.iter().find(|(_, text, ..)| *text == choice).map_or_else(|| format!("{choice:?}"), |(.., name, _)| (*name).to_string())
}

/// Returns the expression of which of `TEXTS` the C text `value` is.
fn text_choice(value: &str) -> String {
    let [empty, text] = TEXTS.map(Word::constant);
    format!("if {value}.is_empty() {{ {empty} }} else {{ {text} }}")
}

/// Returns the path of the part `field` of `whole`.
fn part_of(whole: &str, field: &str) -> String {
    format!("{whole}{FIELD_MARK}{field}")
}

/// Returns the expression of which of `NUMBERS` the number `value` is.
fn number_choice(value: &str) -> String {
    format!("number(&{value}.to_string())")
}

/// Returns the line noting the choice the expression `choice` names, a text, at `part`.
fn chose(place: &str, part: &str, choice: &str) -> String {
    format!("chose({place}, {part:?}, {choice});\n")
}

impl Writer<'_, '_> {
    /// Returns the lines noting a call of a method and each choice its arguments `inputs` carry, and adds each to `choices`.
    ///
    /// `named_place` is the constant holding the method's place.
    pub(super) fn noted_choices(&self, named_place: &str, inputs: &[(String, String)], choices: &mut Vec<Choice>) -> String {
        choices.push((WHOLE_CALL.to_string(), owned(&[Word::Called])));
        let called = chose(named_place, WHOLE_CALL, &Word::Called.constant());
        inputs.iter().fold(called, |lines, (name, ty)| lines + &self.noted_choice(named_place, name, name, ty, choices))
    }

    /// Returns the lines noting each choice of `value`, of type `ty`, at `part` and below, and adds each to `choices`.
    fn noted_choice(&self, place: &str, part: &str, value: &str, ty: &str, choices: &mut Vec<Choice>) -> String {
        if let Some(inner) = ty.strip_prefix(rust_types::OPTION_START).and_then(|rest| rest.strip_suffix(rust_types::GENERIC_CLOSE)) {
            if is_text(inner) {
                choices.push((part.to_string(), owned(&[&[Word::NotGiven], TEXTS.as_slice()].concat())));
                return chose(place, part, &format!("{value}.as_ref().map_or({}, |{ITEM}| {})", Word::NotGiven.constant(), text_choice(ITEM)));
            }
            choices.push((part.to_string(), owned(&PRESENCES)));
            let [given, none] = PRESENCES.map(Word::constant);
            let mut lines = chose(place, part, &format!("if {value}.is_some() {{ {given} }} else {{ {none} }}"));
            let below = self.noted_choice(place, part, ITEM, inner, choices);
            if !below.is_empty() {
                let _ = write!(lines, "if let Some({ITEM}) = &{value} {{\n{below}}}\n");
            }
            return lines;
        }
        // (C passes a fixed array only through a pointer, so it is by reference as an argument, by value in a structure.)
        if let Some(element) = rust_types::array_element(ty.trim_start_matches(rust_types::REFERENCE)) {
            return self.noted_elements(place, part, value, element, choices);
        }
        if let Some(element) = element_of(ty) {
            let length = part_of(part, LENGTH_PART);
            let mut lines = chose(place, &length, &format!("length({})", part_of(value, LENGTH_PART)));
            choices.push((length, owned(&LENGTHS)));
            lines.push_str(&self.noted_elements(place, part, value, element, choices));
            return lines;
        }
        if is_text(ty) {
            choices.push((part.to_string(), owned(&TEXTS)));
            return chose(place, part, &text_choice(value));
        }
        if ty == rust_types::BOOL {
            choices.push((part.to_string(), owned(&TRUTHS)));
            let [no, yes] = TRUTHS.map(Word::constant);
            return chose(place, part, &format!("if {value}.to_string() == {yes} {{ {yes} }} else {{ {no} }}"));
        }
        if rust_types::INTEGERS.contains(&ty) || rust_types::FLOATS.contains(&ty) {
            choices.push((part.to_string(), owned(&NUMBERS)));
            return chose(place, part, &number_choice(value));
        }
        // (An object of one kind, by reference: `LEFT_OUT`.)
        if OBJECT_STARTS.iter().any(|start| ty.starts_with(start)) {
            return String::new();
        }
        let bare = ty.trim_start_matches(rust_types::REFERENCE);
        let path = bare.split_once(rust_types::GENERIC_OPEN).map_or(bare, |(path, _)| path);
        if path.ends_with(REFERENCE_SUFFIX) {
            return self.noted_reference(place, part, value, path, choices);
        }
        // The caller's bytes: how many there are (what they hold is the implementation's to write).
        if path.ends_with(LENT_BYTES) {
            return self.noted_choice(place, &part_of(part, LENGTH_PART), &part_of(value, LENT_LENGTH), rust_types::U64, choices);
        }
        // A GPU address and a descriptor are the interface's own structures, of an object and a number.
        if path.ends_with(GPU_ADDRESS) {
            let resource = part_of(part, RESOURCE_FIELD);
            choices.push((resource.clone(), owned(&RESOURCES)));
            let offset = self.noted_choice(place, &part_of(part, OFFSET_FIELD), &part_of(value, OFFSET_FIELD), rust_types::U64, choices);
            return format!("addressed({place}, {resource:?}, {value}.{RESOURCE_FIELD}.identity());\n{offset}");
        }
        if path.ends_with(DESCRIPTOR) {
            return self.noted_choice(place, &part_of(part, INDEX_FIELD), &part_of(value, INDEX_FIELD), rust_types::U32, choices);
        }
        let shapes = self.shapes.borrow();
        if shapes.newtypes.contains(bare) {
            choices.push((part.to_string(), owned(&NUMBERS)));
            return chose(place, part, &number_choice(&part_of(value, NUMBER_FIELD)));
        }
        if let Some(variants) = shapes.variants_of(bare) {
            choices.push((part.to_string(), variants.iter().map(|(name, _)| name.clone()).collect()));
            let mut arms = String::new();
            for (name, member) in &variants {
                let below = self.noted_choice(place, &part_of(part, name), MEMBER, member, choices);
                let _ = write!(arms, "{path}::{name}(member) => {{\n{}{below}}}\n", chose(place, part, &named(name)));
            }
            return format!("match &{value} {{\n{arms}}}\n");
        }
        // A structure generic over its GPU addresses holds what its argument is.
        let argument = bare.split_once(rust_types::GENERIC_OPEN).and_then(|(_, rest)| rest.strip_suffix(rust_types::GENERIC_CLOSE)).unwrap_or_default();
        // (A C union's Rust form is a structure of every member, each read from the same bytes.)
        let fields = shapes.members_of(bare).unwrap_or_else(|| {
            self.failures.borrow_mut().push(format!("CHOICES {place}({part}): {ty} is of no form CHOICES lists or leaves out"));
            Vec::new()
        });
        let held = |field_type: &str| if field_type == ADDRESS_PARAMETER { argument.to_string() } else { field_type.to_string() };
        fields.iter().map(|(field, field_type)| self.noted_choice(place, &part_of(part, field), &part_of(value, field), &held(field_type), choices)).collect()
    }

    /// Returns the lines noting each choice of the elements, of type `element`, of `value`, and adds each to `choices`.
    ///
    /// `value` is a list or an array; that one of its elements is unlike the first is a choice of its own.
    fn noted_elements(&self, place: &str, part: &str, value: &str, element: &str, choices: &mut Vec<Choice>) -> String {
        let part = format!("{part}[]");
        // An object by its identity, anything else by its `Debug`.
        let shown = self.identity_of(ITEM, element).or_else(|| self.identity_of(ITEM, &format!("{}{element}", rust_types::REFERENCE))).unwrap_or_else(|| format!("format!(\"{{{ITEM}:?}}\")"));
        choices.push((part.clone(), owned(&ELEMENTS)));
        let noted = chose(place, &part, &Word::UnlikeTheFirst.constant());
        let below = self.noted_choice(place, &part, ITEM, element, choices);
        format!("if unlike({value}.iter().map(|{ITEM}| {shown})) {{\n{noted}}}\nfor {ITEM} in {value}.iter() {{\n{below}}}\n")
    }

    /// Returns the lines noting the kind a reference of several kinds, `value` of the enum `path`, names.
    fn noted_reference(&self, place: &str, part: &str, value: &str, path: &str, choices: &mut Vec<Choice>) -> String {
        let known = |kind: &crate::emit::Kind| (kind.name.clone(), [alias(self.g.apis[kind.api]).as_str(), kind.name.as_str()].join(PATH_SEPARATOR));
        let kinds: BTreeSet<(String, String)> = match path.strip_suffix(REFERENCE_OF_EVERY_KIND) {
            Some(api) => self.g.kinds.iter().filter(|kind| alias(self.g.apis[kind.api]) == api).map(known).collect(),
            None => self.g.kinds_deriving(&self.enum_interface(path)).into_iter().map(|kind| known(&self.g.kinds[kind])).collect(),
        };
        let mut arms: String = kinds.iter().map(|(kind, text)| format!("{path}::{kind}(_) => {},\n", self.text_constant(text))).collect();
        if path.ends_with(REFERENCE_OF_EVERY_KIND) {
            // (A foreign object: the fuzz holds none, so it is no choice of its.)
            let _ = writeln!(arms, "{path}::Unknown(_) => {},", Word::Foreign.constant());
        }
        choices.push((part.to_string(), kinds.into_iter().map(|(_, text)| text).collect()));
        chose(place, part, &format!("match &{value} {{\n{arms}}}"))
    }

    /// Returns whether the calling glue lets no call of `place` with `choice` at `part` through.
    ///
    /// It is what a pin refuses (src/api.rs `Hold::Refuses`, `Hold::NullOnly`), or a line of src/api.rs `NEVER_CROSSES`.
    fn never_crosses(&self, place: &str, part: &str, choice: &str) -> bool {
        let refused = self.g.holds_of(place).iter().any(|hold| match hold {
            Hold::Refuses { param, when, .. } => names::value_name(param) == part && REFUSED_CHOICES.iter().any(|(of, word)| of == when && word.text() == choice),
            Hold::NullOnly { param, .. } => names::value_name(param) == part && choice == Word::AnotherNumber.text(),
            _ => false,
        });
        refused || crate::api::NEVER_CROSSES.contains(&(place, part, choice))
    }

    /// Returns the `CHOICES` of API `api`'s hostile crate, of every choice listed (`listed_choices`).
    pub(super) fn choices_table(&self, api: usize) -> String {
        let mut rows: Vec<String> = Vec::new();
        // (A kind of object by its text's constant, as the notes name it.)
        let shown = |choice: &String| if choice.contains(PATH_SEPARATOR) { self.text_constant(choice) } else { named(choice) };
        // (Another API's export is this crate's method too, but its own driver's to call.)
        let exports: Vec<&str> = self.exported(api).iter().map(|function| function.name.as_str()).collect();
        let mut never_rows = BTreeSet::new();
        for (place, (part, choices)) in self.listed_choices.borrow().iter().filter(|(place, _)| place.contains(PATH_SEPARATOR) || exports.contains(&place.as_str())) {
            let (never, choices): (Vec<&String>, Vec<&String>) = choices.iter().partition(|choice| self.never_crosses(place, part, choice));
            never_rows.extend(never.into_iter().map(|choice| format!("    ({}, {part:?}, {}),\n", self.text_constant(place), shown(choice))));
            let row = format!("    ({}, {part:?}, &[{}]),\n", self.text_constant(place), choices.into_iter().map(shown).collect::<Vec<_>>().join(", "));
            if !rows.contains(&row) {
                rows.push(row);
            }
        }
        // An API of no exports has no driver, so no fuzz of its own (src/glue_hostile.rs `driver`).
        let reached = if exports.is_empty() { NOT_FUZZED } else { FUZZED };
        format!(
            "/// Each part of the arguments of a method the calling glue calls through, by its method's place and its path from the\n/// argument's name down, with every choice it has: {reached}\n///\n{LEFT_OUT}pub const CHOICES: &[(&str, &str, &[&str])] = &[\n{}];\n\n/// Each choice of an argument no call through both glues hands the implementation (src/api.rs `NEVER_CROSSES`, a pin's\n/// refusal): a fuzz shows it never reaches the implementation.\npub const NEVER_CROSSING: &[Choice] = &[\n{}];\n",
            rows.concat(),
            never_rows.into_iter().collect::<String>()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{Choice, FUZZED, LEFT_OUT, NOT_FUZZED, Writer};
    use crate::emit::glue::hostile::Shapes;
    use crate::emit::glue::{with_writer_of, with_writer_of_no_api};
    use crate::rust_types;

    /// The method's place and the argument every test below names.
    const PLACE: &str = "PLACE";
    const PART: &str = "part";
    /// What is told of the elements of a list, and of the resource of a GPU address.
    const UNLIKE: &str = "unlike the first";
    const UNLIKE_LAST: &str = "unlike the last";

    /// Returns made-up shapes: a structure, a C union, a structure of an address, a union a field picks and an enumeration.
    fn shapes() -> Shapes {
        let mut shapes = Shapes::of_structures(&[
            ("a::structures::Pair", &[("wide", rust_types::BOOL), ("mode", "a::enumerations::Mode")], false),
            ("a::structures::Either", &[("x", rust_types::U32), ("y", rust_types::F32)], true),
            ("a::structures::View", &[("at", "Address"), ("size", rust_types::U32)], false),
        ])
        .with_variants("a::structures::Picked", &[("Whole", "a::structures::Pair"), ("Number", rust_types::U32)]);
        shapes.newtypes.insert("a::enumerations::Mode".to_string());
        shapes
    }

    /// What a form lists: each part by what follows the argument's name, with its choices.
    type Rows<'a> = &'a [(&'a str, &'a [&'a str])];

    /// Returns what a method taking `ty` lists, and what fails.
    fn listed(ty: &str) -> (Vec<Choice>, Vec<String>) {
        let mut answer = (Vec::new(), Vec::new());
        with_writer_of_no_api(|writer| answer = listed_by(writer, ty));
        answer
    }

    /// Returns `listed`, by `writer`.
    fn listed_by(writer: &Writer<'_, '_>, ty: &str) -> (Vec<Choice>, Vec<String>) {
        *writer.shapes.borrow_mut() = shapes();
        let mut choices = Vec::new();
        writer.noted_choices(PLACE, &[(PART.to_string(), ty.to_string())], &mut choices);
        assert_eq!(choices.remove(0), (String::new(), vec!["called".to_string()]), "the call itself first");
        (choices, writer.failures.borrow().clone())
    }

    /// Returns rows of (what follows the argument's name, its choices) as `noted_choices` lists them.
    fn rows(rows: Rows<'_>) -> Vec<Choice> {
        rows.iter().map(|(below, choices)| (format!("{PART}{below}"), choices.iter().map(|choice| choice.to_string()).collect())).collect()
    }

    /// Checks that each form an argument takes lists what it may be, as its type says.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn each_form_of_argument_lists_what_it_may_be() {
        let numbers: &[&str] = &["0", "other"];
        let lengths: &[&str] = &["0", "1", "more"];
        let forms: [(&str, Rows<'_>); 22] = [
            (rust_types::U32, &[("", numbers)]),
            (rust_types::I64, &[("", numbers)]),
            (rust_types::F32, &[("", numbers)]),
            (rust_types::F64, &[("", numbers)]),
            (rust_types::BOOL, &[("", &["false", "true"])]),
            ("a::enumerations::Mode", &[("", numbers)]),
            ("&a::structures::Pair", &[(".wide", &["false", "true"]), (".mode", numbers)]),
            ("a::structures::Either", &[(".x", numbers), (".y", numbers)]),
            ("&[u8]", &[(".len()", lengths), ("[]", &[UNLIKE]), ("[]", numbers)]),
            ("Vec<u16>", &[(".len()", lengths), ("[]", &[UNLIKE]), ("[]", numbers)]),
            ("&[f32; a::constants::FOUR]", &[("[]", &[UNLIKE]), ("[]", numbers)]),
            ("[a::structures::Pair; 8]", &[("[]", &[UNLIKE]), ("[].wide", &["false", "true"]), ("[].mode", numbers)]),
            ("&std::ffi::CStr", &[("", &["empty", "text"])]),
            ("std::ffi::CString", &[("", &["empty", "text"])]),
            ("Option<std::ffi::CString>", &[("", &["none", "empty", "text"])]),
            ("Option<&[f32; 4]>", &[("", &["given", "none"]), ("[]", &[UNLIKE]), ("[]", numbers)]),
            ("Option<component_object_model::structures::HeldBytesMut<'_, impl VolatileBytesMut>>", &[("", &["given", "none"]), (".len()", numbers)]),
            ("a::Descriptor<'_, Self::Api>", &[(".index", numbers)]),
            ("a::structures::Picked<'_, Self::Api>", &[("", &["Whole", "Number"]), (".Whole.wide", &["false", "true"]), (".Whole.mode", numbers), (".Number", numbers)]),
            ("&[Option<u32>]", &[(".len()", lengths), ("[]", &[UNLIKE]), ("[]", &["given", "none"]), ("[]", numbers)]),
            ("Vec<Option<std::ffi::CString>>", &[(".len()", lengths), ("[]", &[UNLIKE]), ("[]", &["none", "empty", "text"])]),
            ("a::structures::View<a::GpuAddress<'_, Self::Api>>", &[(".at.resource", &[UNLIKE_LAST]), (".at.offset", numbers), (".size", numbers)]),
        ];
        for (ty, expected) in forms {
            assert_eq!(listed(ty), (rows(expected), Vec::new()), "{ty}");
        }
    }

    /// Checks that a reference of several kinds lists each kind of object that is one, as d3d11.h derives them.
    ///
    /// A counter, a query and a predicate (a query of its own interface) are each an `ID3D11Asynchronous`, and a list of
    /// such references may hold none.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_reference_of_several_kinds_lists_each() {
        with_writer_of(crate::api::by_name("direct3d-11").expect("the set"), |writer| {
            let kinds: &[&str] = &["direct3d_11::Counter", "direct3d_11::Predicate", "direct3d_11::Query"];
            assert_eq!(listed_by(writer, "direct3d_11::AsynchronousRef<'_, Self::Api>"), (rows(&[("", kinds)]), Vec::new()));
            let list = rows(&[(".len()", &["0", "1", "more"]), ("[]", &[UNLIKE]), ("[]", &["given", "none"]), ("[]", kinds)]);
            assert_eq!(listed_by(writer, "&[Option<direct3d_11::AsynchronousRef<'_, Self::Api>>]"), (list, Vec::new()));
        });
    }

    /// Checks that a list says a fuzz shows its choices only in the crate of an API whose library the driver loads.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn only_an_api_with_a_library_says_a_fuzz_shows_its_choices() {
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        with_writer_of(apis, |writer| {
            let said: Vec<(&str, bool, bool)> = apis.iter().enumerate().map(|(at, api)| (api.folder, writer.choices_table(at))).map(|(folder, table)| (folder, table.contains(FUZZED), table.contains(NOT_FUZZED))).collect();
            assert_eq!(said, [("component-object-model", false, true), ("direct3d-common", false, true), ("directx-graphics-infrastructure", true, false), ("direct3d-11", true, false)]);
        });
    }

    /// Checks the word each choice is noted by, in the hostile crates and in the lists alike.
    #[test]
    fn each_choice_is_noted_by_its_own_word() {
        let written = super::hostile_choices();
        let words = [
            ("CALLED", "called"),
            ("GIVEN", "given"),
            ("NONE", "none"),
            ("FALSE", "false"),
            ("TRUE", "true"),
            ("EMPTY", "empty"),
            ("TEXT", "text"),
            ("ZERO", "0"),
            ("ANOTHER_NUMBER", "other"),
            ("ONE", "1"),
            ("MORE", "more"),
            ("UNLIKE_THE_FIRST", "unlike the first"),
            ("UNLIKE_THE_LAST", "unlike the last"),
            ("FOREIGN", "foreign"),
        ];
        for (name, word) in words {
            assert_eq!(written.matches(&format!("\nconst {name}: &str = \"{word}\";\n")).count(), 1, "{name}");
        }
        assert_eq!(super::WORDS.len(), words.len());
        // Each word of the enumeration has a row of its own.
        assert!(super::WORDS.iter().all(|(word, text, ..)| word.text() == *text));
    }

    /// Checks that a list says all of what it leaves out, each with a reason after it.
    #[test]
    fn each_thing_left_out_is_said_with_a_reason() {
        let said: Vec<&str> = LEFT_OUT.lines().filter_map(|line| line.strip_prefix("/// - ")).map(|item| item.split([':', ';']).next().unwrap_or_default()).collect();
        assert_eq!(
            said,
            [
                "which object of one kind an argument names",
                "an object of no kind of these APIs",
                "which heap a descriptor is of",
                "which number other than zero a number, an enumeration or a handle is",
                "which text other than the empty one",
                "what the bytes a caller lends hold",
                "how many elements more than one a list has, and which of them are unlike the first",
                "which choices of two parts are made in one call",
                "an export of another API, which this crate implements too",
                "a method no call of which hands the implementation its arguments",
            ]
        );
    }

    /// Checks that any type of no form fails generation, with the type and the part named.
    ///
    /// Only an object of one kind lists nothing, as `LEFT_OUT` says.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_type_of_no_form_fails_generation() {
        assert!(LEFT_OUT.contains("which object of one kind an argument names"));
        assert_eq!(listed("Option<&<Self::Api as a::Api>::Buffer>"), (rows(&[("", &["given", "none"])]), Vec::new()));
        assert_eq!(listed("Option<&'a <A as a::Api>::Buffer>"), (rows(&[("", &["given", "none"])]), Vec::new()));
        for ty in ["a::structures::Unknown", "(u32, u32)", "u128"] {
            assert_eq!(listed(ty), (Vec::new(), vec![format!("CHOICES {PLACE}({PART}): {ty} is of no form CHOICES lists or leaves out")]), "{ty}");
        }
    }

    /// Checks that a pin lets one argument's own refused choice through and no other argument's.
    ///
    /// SetBreakOnCategory refuses `bEnable` true, and D3D11CreateDevice passes `Software` only as null (src/api.rs); a line of
    /// `NEVER_CROSSES` is of its method, part and choice.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_choice_never_crosses_only_at_the_argument_its_pin_names() {
        with_writer_of(crate::api::by_name("direct3d-11").expect("the set"), |writer| {
            let never = [
                ("IDXGIInfoQueue::SetBreakOnCategory", "b_enable", "true"),
                ("IDXGIInfoQueue::SetBreakOnCategory", "b_enable", "false"),
                ("IDXGIInfoQueue::SetBreakOnCategory", "category", "true"),
                ("ID3D11Device::SetExceptionMode", "raise_flags", "other"),
                ("ID3D11Device::SetExceptionMode", "raise_flags", "0"),
                ("ID3D11Device::SetExceptionMode", "another", "other"),
                ("D3D11CreateDevice", "software", "other"),
                ("D3D11CreateDevice", "software", "0"),
                ("D3D11CreateDevice", "sdk_version", "other"),
                ("ID3D11Device::CreateBuffer", "desc.byte_width", "0"),
                ("ID3D11Device::CreateBuffer", "desc.byte_width", "other"),
                ("ID3D11Device::CreateBuffer", "desc.usage", "0"),
            ]
            .map(|(place, part, choice)| writer.never_crosses(place, part, choice));
            assert_eq!(never, [true, false, false, true, false, false, true, false, false, true, false, false]);
        });
    }
}
