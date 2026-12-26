//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Whether an implementation for tests notes everything its methods are given, held to the interfaces' own text.
//!
//! The recorder logs each argument, and the hostile implementation uses all bytes it is lent. Both are read from the
//! implementation's own text, whose every method the generator wrote.

use std::collections::BTreeMap;

use super::arguments::LEFT_OUT;
use super::interfaces::{
    BOOL, FOREIGN, GROUPS, HELD_BYTES, IN_PART, Interfaces, Method, NUMBERS, OPTION, PATH, Shape,
    Type, alias_of, ends_a_word, export_key, interface_of, key, key_of, letters,
};
use super::said::{Finding, Said, told};

/// The logs an implementation writes to, each by the function that writes it.
const LOG_OF_ARGUMENTS: &str = "record_arguments(";
const LOG_OF_CALLS: &str = "record(";
const FORMAT: &str = "format!(";
/// How a log line shows a parameter after its name.
const SHOWN: &str = "={:?}";
/// The start of a method and of an implementation's block, as the generator sets them and rustfmt leaves them.
const METHOD: &str = "\n    fn ";
const BLOCK: &str = "\nimpl";
const FOR: &str = " for ";
/// How many words tell what a block is of: the trait, `for` and the type.
const BLOCK_HEAD: usize = 3;
const BLOCK_START: &str = "{";
/// An object's identity, by which the log names it, and the function that does.
const IDENTITY: &str = ".identity()";
const NAMED: &str = "named(";
/// How the log of arguments shows the object a method is called on, after them: a text of its kind's constant and its identity.
const CALLED_ON: &str = "\"on{}\"";
const ITS_IDENTITY: &str = "self.identity()";
/// What the name of a kind's type starts with in an implementation for tests, and its constant ends with.
const IMPLEMENTED: &str = "Recorded";
const KIND: &str = "_KIND";
/// The marks of a structure shown field by field: around its fields in a format's text, and after a field's name.
const FIELDS_SHOWN: &[&str] = &["{{", "}}"];
const PLACEHOLDERS: &[&str] = &[":{:?}", ":{}"];
const FIELD: &str = ":";
/// What an expression may start with before the value it shows.
const BEFORE_A_VALUE: &[&str] = &["match&", "&"];
/// The marks of a text, and those before a parameter's name in a log line's text and between two values.
const QUOTE: char = '"';
const ESCAPE: char = '\\';
const BETWEEN: char = ',';
const BEFORE_A_NAME: &[char] = &['(', BETWEEN];
/// How bytes a call lends are logged and used, those always given first, then those that may be none; `@` is the parameter.
const LENT: &[&str] = &["byte_count(&@)", "@.as_ref().map(|held|byte_count(held))"];
const TOUCHED: &[&str] = &["touch(@);", "ifletSome(bytes)=@{touch(bytes);}"];
const PARAMETER: &str = "@";

/// Each method an implementation's text writes: its trait's name, its own, and its body with no white space in it.
struct Written<'a> {
    of: &'a str,
    /// The kind of object the block is of, by its type's name.
    kind: &'a str,
    name: &'a str,
    body: String,
}

fn word(text: &str) -> &str {
    &text[..text.find(ends_a_word).unwrap_or(text.len())]
}

fn written(text: &str) -> Vec<Written<'_>> {
    let mut methods = Vec::new();
    for block in text.split(BLOCK) {
        let Some((head, _)) = block.split_once(BLOCK_START) else {
            continue;
        };
        // The trait's path is the last word before `for`: `<A: Recorded> alias::Trait for ..`.
        // (rustfmt puts `for` on a line of its own where the two are long.)
        let words: Vec<&str> = head.split_whitespace().collect();
        let Some([of, _, on]) = words
            .windows(BLOCK_HEAD)
            .find(|words| words[1] == FOR.trim())
            .and_then(|words| <[&str; BLOCK_HEAD]>::try_from(words).ok())
        else {
            continue;
        };
        let kind = word(on).trim_start_matches(IMPLEMENTED);
        let body = inside(block, BLOCK_START).unwrap_or_default();
        methods.extend(body.split(METHOD).skip(1).map(|method| Written {
            of,
            kind,
            name: word(method),
            body: method.split_whitespace().collect(),
        }));
    }
    methods
}

/// Returns `text`'s characters outside every text in it, each with its place and how many brackets are open after it.
fn bracketed(text: &str) -> impl Iterator<Item = (usize, char, i32)> {
    let (mut open, mut quoted, mut escaped) = (i32::default(), false, false);
    text.char_indices().filter_map(move |(at, character)| {
        let quote = character == QUOTE && !escaped;
        escaped = quoted && character == ESCAPE && !escaped;
        quoted ^= quote;
        if quoted || quote {
            return None;
        }
        open += i32::from(
            GROUPS
                .iter()
                .any(|[opening, _]| opening.contains(character)),
        ) - i32::from(
            GROUPS
                .iter()
                .any(|[_, closing]| closing.contains(character)),
        );
        Some((at, character, open))
    })
}

/// Returns the text after the first `opened`, which ends with a bracket, up to the bracket that closes it.
pub fn inside<'a>(text: &'a str, opened: &str) -> Option<&'a str> {
    let (_, rest) = text.split_once(opened)?;
    bracketed(rest)
        .find(|(.., open)| *open < 0)
        .map(|(at, ..)| &rest[..at])
}

/// Splits `text` at each comma outside every bracket and text.
pub fn split(text: &str) -> Vec<&str> {
    let ends = bracketed(text)
        .filter(|(_, character, open)| *character == BETWEEN && *open == 0)
        .map(|(at, ..)| at)
        .chain([text.len()]);
    let mut start = usize::default();
    ends.map(|end| std::mem::replace(&mut start, end + 1)..end)
        .map(|part| &text[part])
        .collect()
}

/// Returns the expression a method's `body` gives the log `log` of each parameter it shows, by the parameter's name.
///
/// The line is `format!("{}(a={:?},b={:?})",place,a,b)`: its text, the place, then each value in the text's order.
fn logged<'a>(body: &'a str, log: &str) -> BTreeMap<&'a str, &'a str> {
    let given = inside(body, log)
        .and_then(|given| inside(given, FORMAT))
        .map(split)
        .unwrap_or_default();
    let mut given = given.into_iter();
    let names = given
        .next()
        .unwrap_or_default()
        .split(SHOWN)
        .map(|before| before.rsplit(BEFORE_A_NAME).next().unwrap_or_default());
    names.zip(given.skip(1)).collect()
}

/// Returns whether a value of type `ty` holds an object, which a log shows by its identity and never whole.
pub(crate) fn holds_an_object(interfaces: &Interfaces, ty: &Type) -> bool {
    let holds = |ty: &Type| holds_an_object(interfaces, ty);
    match ty {
        Type::Object(_) => true,
        Type::List(element) | Type::Array(element) => holds(element),
        Type::Tuple(parts) => parts.iter().any(holds),
        Type::Named(name, given) => {
            given.iter().any(holds)
                || match interfaces.shapes.get(name).filter(|_| name != FOREIGN) {
                    Some(Shape::Fields(parts) | Shape::Members(parts)) => {
                        parts.iter().any(|(_, ty)| holds(ty))
                    }
                    _ => false,
                }
        }
    }
}

/// Returns whether a value of type `ty` is one number: a number, a Boolean, an enumeration's or a handle.
fn is_a_number(interfaces: &Interfaces, ty: &Type) -> bool {
    matches!(ty, Type::Named(name, _) if name == BOOL || NUMBERS.contains(&name.as_str()) || matches!(interfaces.shapes.get(name), Some(Shape::Number(_))))
}

/// Returns whether a value of type `ty` is bytes the caller lends, and whether they may be none.
fn lent(ty: &Type) -> Option<bool> {
    let Type::Named(name, given) = ty else {
        return None;
    };
    if name == HELD_BYTES {
        Some(false)
    } else {
        given
            .first()
            .filter(|_| name == OPTION)
            .and_then(lent)
            .map(|_| true)
    }
}

/// Returns how a log shows the parameter `name` of type `ty`, or none where it names each object the parameter holds.
fn shown_whole(interfaces: &Interfaces, name: &str, ty: &Type) -> Option<String> {
    match lent(ty) {
        Some(false) => Some(LENT[0].replace(PARAMETER, name)),
        Some(true) => Some(LENT[1].replace(PARAMETER, name)),
        None if holds_an_object(interfaces, ty) => None,
        None => Some(name.to_string()),
    }
}

/// Returns whether `expression` names `parameter`, and by its identity every object it names.
fn names_its_objects(expression: &str, parameter: &str) -> bool {
    let words = expression.split(ends_a_word);
    words.into_iter().any(|word| word == parameter)
        && expression.contains(IDENTITY)
        && expression.matches(NAMED).count() == expression.matches(IDENTITY).count()
}

/// Returns the field each value of the text of a structure `shown` stands after, with the value: `{f: {:?}, g: {}}` and its values.
fn fields_of_a_text<'a>(shown: &'a str, values: &[&'a str]) -> Vec<(&'a str, &'a str)> {
    let Some((_, fields)) = shown.split_once(FIELDS_SHOWN[0]) else {
        return Vec::new();
    };
    let named = split(
        fields
            .rsplit_once(FIELDS_SHOWN[1])
            .map_or(fields, |(fields, _)| fields),
    )
    .into_iter()
    .filter_map(|field| {
        PLACEHOLDERS
            .iter()
            .find_map(|mark| field.strip_suffix(mark))
    });
    named.zip(values.iter().copied()).collect()
}

/// Returns each field a structure's value in `expression` is shown or made by, with what stands for it.
fn fields_shown(expression: &str) -> Vec<(&str, &str)> {
    let mut fields = Vec::new();
    for (at, _) in expression.match_indices(FORMAT) {
        let given = inside(&expression[at..], FORMAT)
            .map(split)
            .unwrap_or_default();
        let Some((text, values)) = given.split_first() else {
            continue;
        };
        // (The text's own braces are no brackets here: it is a text.)
        fields.extend(fields_of_a_text(text, values));
        // A structure made of the texts of its fields: `Name{f:value.f,g:..}`.
        for made in values.iter().filter(|value| {
            value.ends_with('}') && !BEFORE_A_VALUE.iter().any(|mark| value.starts_with(mark))
        }) {
            fields.extend(
                inside(made, BLOCK_START)
                    .map(split)
                    .unwrap_or_default()
                    .into_iter()
                    .filter_map(|field| field.split_once(FIELD)),
            );
        }
    }
    fields
}

/// How an address and a descriptor are shown: a format's text, and the object and the number of the value it is of.
const PLACES: &[(&str, &str, &str)] = &[
    ("\"{}atbyte{}\"", ".resource.identity()", ".offset"),
    ("\"{}at{}\"", ".heap.identity()", ".index"),
];

/// Returns what is shown for each address and descriptor in `expression` that is not its own object and its own number.
fn places_misnamed(expression: &str) -> Vec<String> {
    let mut misnamed = Vec::new();
    for (at, _) in expression.match_indices(FORMAT) {
        let given = inside(&expression[at..], FORMAT)
            .map(arguments)
            .unwrap_or_default();
        let Some((_, object, number)) =
            PLACES.iter().find(|(text, ..)| given.first() == Some(text))
        else {
            continue;
        };
        let of = given
            .get(1)
            .and_then(|named| inside(named, NAMED))
            .map(arguments)
            .and_then(|named| named.get(1)?.strip_suffix(object))
            .unwrap_or_default();
        if of.is_empty()
            || given.get(2) != Some(&format!("{of}{number}").as_str())
            || given.len() != 3
        {
            misnamed.push(given[1..].join(","));
        }
    }
    misnamed
}

/// Returns each field `expression` shows by another's value, with that: what stands for a field reads that field of the value, and no other.
fn fields_misnamed(expression: &str) -> Vec<String> {
    let read = |value: &str| -> Option<String> {
        let value = BEFORE_A_VALUE.iter().fold(value, |value, mark| {
            value.strip_prefix(mark).unwrap_or(value)
        });
        // (An address is a text of two parts of one field: `format!("{}atbyte{}",named(K,value.f.resource.identity()),value.f.offset)`.)
        let value = inside(value, NAMED)
            .filter(|_| value.starts_with(FORMAT))
            .and_then(|named| split(named).get(1).copied())
            .unwrap_or(value);
        value
            .split(IN_PART)
            .nth(1)
            .map(|field| word(field).to_string())
    };
    let misnamed = fields_shown(expression)
        .into_iter()
        .filter(|(field, value)| read(value).as_deref() != Some(*field));
    misnamed
        .map(|(field, value)| format!("{field}: {value}"))
        .collect()
}

/// Returns the parts of `text` between its commas, a last one that ends it left out.
fn arguments(text: &str) -> Vec<&str> {
    split(text.trim_end_matches(BETWEEN))
}

/// Returns whether a method's `body` logs, after its arguments, the object it is called on: of the kind `kind`, and by its own identity.
fn names_its_receiver(body: &str, kind: &str) -> bool {
    let given = inside(body, LOG_OF_ARGUMENTS)
        .map(arguments)
        .unwrap_or_default();
    let on = given
        .get(1)
        .and_then(|on| inside(on, FORMAT))
        .map(arguments)
        .unwrap_or_default();
    let [CALLED_ON, named] = on.as_slice() else {
        return false;
    };
    let named = inside(named, NAMED).map(arguments).unwrap_or_default();
    let [constant, ITS_IDENTITY] = named.as_slice() else {
        return false;
    };
    letters(
        constant
            .rsplit(PATH)
            .next()
            .unwrap_or_default()
            .trim_end_matches(KIND),
    ) == letters(kind)
}

/// Returns each method of the API `alias` that a call reaches and `text` writes, with the kind it is written for, and each it does not write.
fn reached<'a>(
    interfaces: &'a Interfaces,
    alias: &str,
    text: &'a str,
) -> (Vec<(String, &'a Method, &'a str, String)>, Vec<Finding>) {
    let mut methods = Vec::new();
    let mut found = Vec::new();
    for Written {
        of,
        kind,
        name,
        body,
    } in written(text)
    {
        let Some((read, method)) = interfaces.traits.get(of).and_then(|read| {
            Some((
                read,
                read.methods.iter().find(|method| method.name == name)?,
            ))
        }) else {
            continue;
        };
        let place = if read.kinds.is_empty() {
            key(&interface_of(of), name)
        } else {
            export_key(alias_of(of), name)
        };
        found.push([of, name].join(PATH));
        if !LEFT_OUT
            .iter()
            .any(|(left_out, _)| key_of(left_out) == place)
        {
            methods.push((
                place,
                method,
                if read.kinds.is_empty() { kind } else { "" },
                body,
            ));
        }
    }
    let own = interfaces
        .traits
        .iter()
        .filter(|(of, _)| alias_of(of) == alias)
        .flat_map(|(of, read)| {
            read.methods
                .iter()
                .map(move |method| [of.as_str(), &method.name].join(PATH))
        });
    (
        methods,
        own.filter(|method| !found.contains(method))
            .map(|method| Said::NotWritten.of(method, ""))
            .collect(),
    )
}

/// Returns each parameter of a method of the API `alias` that the recorder `text` writes leaves out of a log.
///
/// The log of arguments shows every one: a value whole, the caller's bytes by their length, an object by its identity, a structure
/// that holds one field by field, each by its own; and then the object the method is called on. The log of calls shows each that is
/// one number.
pub fn unlogged(alias: &str, text: &str) -> Vec<String> {
    told(unlogged_in(alias, text))
}

fn unlogged_in(alias: &str, text: &str) -> Vec<Finding> {
    let interfaces = Interfaces::of_every_api();
    let (methods, mut found) = reached(&interfaces, alias, text);
    for (place, method, kind, body) in &methods {
        if !kind.is_empty() && !names_its_receiver(body, kind) {
            found.push(Said::ReceiverNotLogged.of(place, kind));
        }
        let (arguments, calls) = (logged(body, LOG_OF_ARGUMENTS), logged(body, LOG_OF_CALLS));
        for (name, ty) in &method.parameters {
            let argument = arguments.get(name.as_str()).copied().unwrap_or_default();
            let held = shown_whole(&interfaces, name, ty).map_or_else(
                || names_its_objects(argument, name),
                |whole| argument == whole,
            );
            if !held {
                found.push(Said::LoggedOtherwise.of(place, format!("{name}: {argument}")));
            }
            found.extend(
                fields_misnamed(argument)
                    .into_iter()
                    .map(|field| Said::LoggedByAnotherField.of(place, format!("{name}.{field}"))),
            );
            found.extend(
                places_misnamed(argument)
                    .into_iter()
                    .map(|shown| Said::LoggedAtAnotherPlace.of(place, format!("{name}: {shown}"))),
            );
            if is_a_number(&interfaces, ty) && calls.get(name.as_str()) != Some(&name.as_str()) {
                found.push(Said::NotInTheLogOfCalls.of(place, name));
            }
        }
    }
    found
}

/// Returns each parameter of bytes of the API `alias` that the hostile implementation `text` writes leaves unused.
///
/// It uses each it is given (`touch`), and tells the log of calls each argument that is one number.
pub fn unused(alias: &str, text: &str) -> Vec<String> {
    told(unused_in(alias, text))
}

fn unused_in(alias: &str, text: &str) -> Vec<Finding> {
    let interfaces = Interfaces::of_every_api();
    let (methods, mut found) = reached(&interfaces, alias, text);
    for (place, method, _, body) in &methods {
        let calls = logged(body, LOG_OF_CALLS);
        for (name, ty) in &method.parameters {
            let used = match lent(ty) {
                Some(false) => body.contains(&TOUCHED[0].replace(PARAMETER, name)),
                Some(true) => body.contains(&TOUCHED[1].replace(PARAMETER, name)),
                None => {
                    !is_a_number(&interfaces, ty)
                        || calls.get(name.as_str()) == Some(&name.as_str())
                }
            };
            if !used {
                found.push(Said::NotUsed.of(place, name));
            }
        }
    }
    found
}

#[cfg(test)]
#[path = "logged_tests.rs"]
pub(crate) mod logged_tests;
