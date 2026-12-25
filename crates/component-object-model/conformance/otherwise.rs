//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! What an implementation asked to answer otherwise than known values must answer, held to the interfaces' own text.
//!
//! The suites drive every method while each that may fail fails, while each answers nothing, and while each list of objects
//! ends in none; what each method's type says it may answer says what must be seen then.

use std::collections::{BTreeMap, BTreeSet};

use super::interfaces::{Interfaces, LIST, OPTION, RESULT, Type, key_of, part_of};
use super::whole::{
    ANSWER, ANSWERED, ELEMENTS_OF, FAILED, Found, NONE, NOT_COMPARED, NOT_SHOWN, Shortage,
    differences_from, is_made, methods_of, not_compared, read_answer,
};
use super::{RECEIVED, answer_place};

/// What may be said of an answer that is not what was asked for.
const NOT_FAILED: &str = "does not fail";
const NOT_ITS_OWN: &str = "fails with another method's code";
const SOMETHING: &str = "is not nothing";
const NOT_ENDED: &str = "does not end in none";

/// The name of the list that follows, as a difference from it is told.
const LIST_OF_STEADFAST: &str = "STEADFAST";

/// How many ways of answering otherwise the suites drive.
const DRIVES: usize = 3;

/// Everything an implementation asked to answer otherwise answers all the same, each with the suites it does so in and why.
pub(crate) const STEADFAST: &[(&[&str], Shortage<'static>, &str)] = &[
    (
        DEVICES,
        ("D3D11CreateDevice", "the answer.1", SOMETHING),
        ONE_ASKED,
    ),
    (
        DEVICES,
        ("D3D11CreateDeviceAndSwapChain", "the answer.2", SOMETHING),
        ONE_ASKED,
    ),
    (
        DEVICES,
        ("ID3D11DeviceContext::Map", "the answer.data", NOT_SHOWN),
        LENT,
    ),
    (
        DEVICES,
        (
            "ID3D11DeviceContext::Map",
            "the answer.row_pitch",
            SOMETHING,
        ),
        LENT,
    ),
    (
        DEVICES,
        (
            "ID3D11DeviceContext::Map",
            "the answer.depth_pitch",
            SOMETHING,
        ),
        LENT,
    ),
];

/// The suite these answers are found in, by the name its API's code gives the interface.
const DEVICES: &[&str] = &["direct3d_11"];

const ONE_ASKED: &str =
    "the feature level made is one of those asked for: the glue refuses any other";
const LENT: &str = "the memory lent has the pitches of its texture: the serving glue refuses shorter ones (the recorder's tests/lending.rs)";

/// How a failure's code is shown: by its number, or in hexadecimal.
const BY_NUMBER: &str = "HResult(";
const HEXADECIMAL: &str = "0x";
const HEXADECIMAL_BASE: u32 = 16;
const CLOSING: char = ')';

/// Returns the code of the failure `answer` shows; none of an answer that is no failure.
fn code(answer: &str) -> Option<u32> {
    let shown = answer.strip_prefix(FAILED)?.trim_end_matches(CLOSING);
    match shown.strip_prefix(HEXADECIMAL) {
        Some(digits) => u32::from_str_radix(digits, HEXADECIMAL_BASE).ok(),
        None => shown
            .strip_prefix(BY_NUMBER)?
            .parse::<i32>()
            .ok()
            .map(i32::cast_unsigned),
    }
}

/// Returns the part of each list of a value of type `ty` at `part` whose elements are each an object or none.
fn lists_of_objects(part: &str, ty: &Type) -> Vec<String> {
    let may_be_none = |element: &Type| matches!(element, Type::Named(name, given) if name == OPTION && matches!(given.first(), Some(Type::Object(_))));
    match ty {
        Type::Named(name, given) if name == LIST && given.first().is_some_and(may_be_none) => {
            vec![[part, ELEMENTS_OF].concat()]
        }
        Type::Named(name, given) if name == RESULT => given
            .iter()
            .take(1)
            .flat_map(|ty| lists_of_objects(part, ty))
            .collect(),
        Type::Tuple(parts) => parts
            .iter()
            .enumerate()
            .flat_map(|(at, ty)| lists_of_objects(&part_of(part, at), ty))
            .collect(),
        _ => Vec::new(),
    }
}

/// Returns each answer `lines` tell: its method's place, and its text.
fn answers(lines: &[String]) -> impl Iterator<Item = (&str, &str)> {
    lines
        .iter()
        .filter(|line| !line.contains(RECEIVED))
        .filter_map(|line| line.split_once(ANSWERED))
        .map(|(place, answer)| (answer_place(place), answer))
}

/// Returns how the answers of the API `alias`'s drive differ from those asked for, where the implementation answers otherwise.
///
/// `drives` is what the drive noted while each method that may fail fails, with a code no other answers; while each answer is
/// nothing: none, zero or false in each of its parts but an object it must hold; and while each list of objects that may be
/// none ends in one, and holds no other. What is otherwise and `STEADFAST` does not name is told, and what it names that is not so.
pub fn differences(alias: &str, drives: &[Vec<String>; DRIVES]) -> Vec<String> {
    let interfaces = Interfaces::of_every_api();
    let methods = methods_of(&interfaces, alias);
    let not_compared = not_compared(alias);
    let compared = methods.iter().filter(|(place, (_, kinds))| {
        !not_compared.contains(*place)
            && kinds
                .iter()
                .any(|kind| kind.as_deref().is_none_or(|kind| is_made(alias, kind)))
    });
    let compared: BTreeSet<&str> = compared.map(|(place, _)| place.as_str()).collect();
    let mut found = Found::default();
    let mut codes: BTreeMap<u32, String> = BTreeMap::new();
    let [failing, nothing, ended] = drives;
    for lines in drives {
        let answered: BTreeSet<String> = answers(lines).map(|(place, _)| key_of(place)).collect();
        compared
            .iter()
            .filter(|place| !answered.contains(**place))
            .for_each(|place| found.say(place, "", NOT_COMPARED));
    }
    let of = |place: &str| {
        methods
            .get(&key_of(place))
            .map(|(method, _)| &method.answer)
    };
    for (place, answer) in answers(failing)
        .filter(|(place, _)| matches!(of(place), Some(Type::Named(name, _)) if name == RESULT))
    {
        match code(answer) {
            None => found.say(place, ANSWER, NOT_FAILED),
            Some(code) if codes.entry(code).or_insert_with(|| place.to_string()) != place => {
                found.say(place, ANSWER, NOT_ITS_OWN)
            }
            Some(_) => {}
        }
    }
    for (place, answer) in answers(nothing) {
        let Some(ty) = of(place) else { continue };
        let shown = read_answer(&interfaces, answer, ty);
        shown
            .given
            .iter()
            .for_each(|part| found.say(place, part, SOMETHING));
        shown
            .short
            .iter()
            .filter(|(_, what)| *what == NOT_SHOWN)
            .for_each(|(part, _)| found.say(place, part, NOT_SHOWN));
    }
    for (place, answer) in answers(ended) {
        let Some(ty) = of(place) else { continue };
        let shown = read_answer(&interfaces, answer, ty);
        for part in lists_of_objects(ANSWER, ty) {
            let (none, given) = (
                shown
                    .short
                    .iter()
                    .filter(|(of, what)| *of == part && *what == NONE)
                    .count(),
                shown.given.iter().filter(|of| **of == part).count(),
            );
            // (A list of one is that none alone.)
            let asked = shown
                .lists
                .iter()
                .find(|list| [&list.part, ELEMENTS_OF].concat() == part)
                .map(|list| list.count);
            if none != 1 || asked != Some(none + given) {
                found.say(place, &part, NOT_ENDED);
            }
        }
    }
    let named: Vec<Shortage<'_>> = STEADFAST
        .iter()
        .filter(|(suites, ..)| suites.contains(&alias))
        .map(|(_, shortage, _)| *shortage)
        .collect();
    differences_from(found, &named, LIST_OF_STEADFAST)
}

#[cfg(test)]
#[path = "otherwise_tests.rs"]
mod otherwise_tests;
