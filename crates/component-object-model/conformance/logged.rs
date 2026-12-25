//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Whether an implementation for tests notes everything its methods are given, held to the interfaces' own text.
//!
//! The recorder logs each argument, and the hostile implementation uses all bytes it is lent. Both are read from the
//! implementation's own text, whose every method the generator wrote.

use std::collections::BTreeMap;

use super::arguments::LEFT_OUT;
use super::interfaces::{
    BOOL, FOREIGN, GROUPS, HELD_BYTES, Interfaces, Method, NUMBERS, OPTION, PATH, Shape, Type,
    alias_of, ends_a_word, export_key, interface_of, key, key_of,
};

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
const BLOCK_START: &str = "{";
/// An object's identity, by which the log names it, and the function that does.
const IDENTITY: &str = ".identity()";
const NAMED: &str = "named(";
/// The marks of a text, and those before a parameter's name in a log line's text and between two values.
const QUOTE: char = '"';
const ESCAPE: char = '\\';
const BETWEEN: char = ',';
const BEFORE_A_NAME: [char; 2] = ['(', BETWEEN];
/// How bytes a call lends are logged and used, those always given first, then those that may be none; `@` is the parameter.
const LENT: [&str; 2] = ["byte_count(&@)", "@.as_ref().map(|held|byte_count(held))"];
const TOUCHED: [&str; 2] = ["touch(@);", "ifletSome(bytes)=@{touch(bytes);}"];
const PARAMETER: &str = "@";

/// Each method an implementation's text writes: its trait's name, its own, and its body with no white space in it.
struct Written<'a> {
    of: &'a str,
    name: &'a str,
    body: String,
}

/// Returns the word `text` starts with.
fn word(text: &str) -> &str {
    &text[..text.find(ends_a_word).unwrap_or(text.len())]
}

/// Returns each method the implementation's `text` writes.
fn written(text: &str) -> Vec<Written<'_>> {
    let mut methods = Vec::new();
    for block in text.split(BLOCK) {
        let Some((head, _)) = block.split_once(BLOCK_START) else {
            continue;
        };
        // The trait's path is the last word before `for`: `<A: Recorded> alias::Trait for ..`.
        let Some(of) = head
            .split_once(FOR)
            .and_then(|(of, _)| of.split_whitespace().last())
        else {
            continue;
        };
        let body = inside(block, BLOCK_START).unwrap_or_default();
        methods.extend(body.split(METHOD).skip(1).map(|method| Written {
            of,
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
fn inside<'a>(text: &'a str, opened: &str) -> Option<&'a str> {
    let (_, rest) = text.split_once(opened)?;
    bracketed(rest)
        .find(|(.., open)| *open < 0)
        .map(|(at, ..)| &rest[..at])
}

/// Splits `text` at each comma outside every bracket and text.
fn split(text: &str) -> Vec<&str> {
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
fn holds_an_object(interfaces: &Interfaces, ty: &Type) -> bool {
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
    matches!(ty, Type::Named(name, _) if name == BOOL || NUMBERS.contains(&name.as_str()) || interfaces.shapes.get(name) == Some(&Shape::Number))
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

/// Returns each method of the API `alias` that a call reaches and `text` writes, and each it does not write.
fn reached<'a>(
    interfaces: &'a Interfaces,
    alias: &str,
    text: &'a str,
) -> (Vec<(String, &'a Method, String)>, Vec<String>) {
    let mut methods = Vec::new();
    let mut found = Vec::new();
    for Written { of, name, body } in written(text) {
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
            methods.push((place, method, body));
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
            .map(|method| format!("{method} is not written"))
            .collect(),
    )
}

/// Returns each parameter of a method of the API `alias` that the recorder `text` writes leaves out of a log.
///
/// The log of arguments shows every one: a value whole, the caller's bytes by their length, an object by its identity. The
/// log of calls shows each that is one number.
pub fn unlogged(alias: &str, text: &str) -> Vec<String> {
    let interfaces = Interfaces::of_every_api();
    let (methods, mut found) = reached(&interfaces, alias, text);
    for (place, method, body) in &methods {
        let (arguments, calls) = (logged(body, LOG_OF_ARGUMENTS), logged(body, LOG_OF_CALLS));
        for (name, ty) in &method.parameters {
            let argument = arguments.get(name.as_str()).copied().unwrap_or_default();
            let held = shown_whole(&interfaces, name, ty).map_or_else(
                || names_its_objects(argument, name),
                |whole| argument == whole,
            );
            if !held {
                found.push(format!("{place} {name} is logged as {argument:?}"));
            }
            if is_a_number(&interfaces, ty) && calls.get(name.as_str()) != Some(&name.as_str()) {
                found.push(format!("{place} {name} is not in the log of calls"));
            }
        }
    }
    found
}

/// Returns each parameter of bytes of the API `alias` that the hostile implementation `text` writes leaves unused.
///
/// It uses each it is given (`touch`), and tells the log of calls each argument that is one number.
pub fn unused(alias: &str, text: &str) -> Vec<String> {
    let interfaces = Interfaces::of_every_api();
    let (methods, mut found) = reached(&interfaces, alias, text);
    for (place, method, body) in &methods {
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
                found.push(format!("{place} {name} is not used"));
            }
        }
    }
    found
}

#[cfg(test)]
#[path = "logged_tests.rs"]
mod logged_tests;
