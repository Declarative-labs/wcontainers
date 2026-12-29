//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Which lists a suite's limit drive must drive to a glue's limit, and what a glue's refusal must answer, held to the interfaces' own text.
//!
//! Each row of a suite's `LIMITS` is told by its method alone: how many of the header's parameters count a list of it, which
//! fields of its descriptions point at one, and the type of its answer.

use std::collections::BTreeMap;

use super::Limit;
use super::arguments::LEFT_OUT;
use super::documented::NAMES_BETWEEN;
use super::exceptions::{ANSWER, counted_together, is_long_elsewhere, is_made};
use super::interfaces::{
    IN_PART, Interfaces, LIST, Method, NUMBERS, OPTION, RESULT, Type, key_of, letters,
};
use super::logged::holds_an_object;
use super::said::{Finding, Said, told};
use super::whole::{NOTHING, lists_of, methods_of};

/// How a row says what it limits: a count of the header's, one its page bounds, or a field of a description.
const COUNTS: &[&str] = &["count ", "range "];
const FIELD: &str = "field ";

/// How an answer's line shows a refusal of a call's arguments (E_INVALIDARG): where the answer holds an object, and where not.
const REFUSED: &str = "Err(0x80070057)";
const REFUSED_OF_PLAIN_DATA: &str = "Err(HResult(-2147024809))";
const EMPTY_LIST: &str = "[]";
const NONE: &str = "None";
const ZERO: &str = "0";

/// Returns what a line shows of the answer of a call a glue refuses for its arguments, of a method that answers `ty`; none of a type of no such answer.
fn refused(interfaces: &Interfaces, ty: &Type) -> Option<String> {
    match ty {
        Type::Tuple(parts) if parts.is_empty() => Some(NOTHING.to_string()),
        Type::Tuple(parts) => parts
            .iter()
            .map(|part| refused(interfaces, part))
            .collect::<Option<Vec<String>>>()
            .map(|parts| format!("({})", parts.join(NAMES_BETWEEN))),
        Type::Named(name, _) if name == RESULT => Some(
            if holds_an_object(interfaces, ty) {
                REFUSED
            } else {
                REFUSED_OF_PLAIN_DATA
            }
            .to_string(),
        ),
        Type::Named(name, _) if name == LIST => Some(EMPTY_LIST.to_string()),
        Type::Named(name, _) if name == OPTION => Some(NONE.to_string()),
        Type::Named(name, _) if NUMBERS.contains(&name.as_str()) => Some(ZERO.to_string()),
        _ => None,
    }
}

/// The rows a method must have, each once for each kind called: how many counts, and which fields.
#[derive(Debug, Default, PartialEq)]
struct Rows {
    counts: usize,
    fields: Vec<String>,
}

/// Returns the rows a call of `method`, at the key `place`, must have.
fn rows(interfaces: &Interfaces, place: &str, method: &Method) -> Rows {
    let of = |ty_of: &[(&str, &Type)]| -> Vec<String> {
        let mut lists = Vec::new();
        ty_of
            .iter()
            .for_each(|(part, ty)| lists_of(interfaces, part, ty, &mut lists));
        lists.retain(|part| !is_long_elsewhere(place, part));
        lists
    };
    let given: Vec<(&str, &Type)> = method
        .parameters
        .iter()
        .map(|(name, ty)| (name.as_str(), ty))
        .collect();
    let (fields, mut lists): (Vec<String>, Vec<String>) = of(&given)
        .into_iter()
        .partition(|part| part.contains(IN_PART));
    lists.extend(of(&[(ANSWER, &method.answer)]));
    let counts = lists
        .iter()
        .enumerate()
        .filter(|(at, list)| {
            !lists[..*at]
                .iter()
                .any(|before| counted_together(place, before, list))
        })
        .count();
    Rows { counts, fields }
}

/// Returns how the rows `limits` of the API `alias`'s suite differ from those its methods must have.
///
/// A row names a count or a field of its method, answers what a refusal of the method's type does, and is asked how many first
/// exactly where no parameter of the method, and no list it takes, carries the count.
pub fn differences(alias: &str, limits: &[Limit<'_>]) -> Vec<String> {
    told(differences_in(alias, limits))
}

fn differences_in(alias: &str, limits: &[Limit<'_>]) -> Vec<Finding> {
    let interfaces = Interfaces::of_every_api();
    let left_out: Vec<String> = LEFT_OUT.iter().map(|(place, _)| key_of(place)).collect();
    let mut given: BTreeMap<String, Vec<&Limit<'_>>> = BTreeMap::new();
    for limit in limits {
        given.entry(key_of(limit.0)).or_default().push(limit);
    }
    let mut found = Vec::new();
    for (place, (method, kinds)) in methods_of(&interfaces, alias)
        .into_iter()
        .filter(|(place, _)| !left_out.contains(place))
    {
        let given = given.remove(&place).unwrap_or_default();
        let kinds = kinds
            .iter()
            .filter(|kind| kind.as_deref().is_none_or(|kind| is_made(alias, kind)))
            .count();
        let wanted = rows(&interfaces, &place, method);
        let (counts, fields): (Vec<&Limit<'_>>, Vec<&Limit<'_>>) = given
            .iter()
            .copied()
            .partition(|(_, what, ..)| COUNTS.iter().any(|count| what.starts_with(count)));
        if counts.len() != wanted.counts * kinds {
            found.push(Said::CountsAtALimit.of(
                &place,
                format!(
                    "{}, of {} on each of {kinds} kinds,",
                    counts.len(),
                    wanted.counts
                ),
            ));
        }
        let named: Vec<String> = fields
            .iter()
            .map(|(_, what, ..)| what.trim_start_matches(FIELD).to_string())
            .collect();
        if named != wanted.fields {
            found.push(
                Said::FieldsAtALimit.of(&place, format!("{named:?}, of {:?},", wanted.fields)),
            );
        }
        let mut lists = Vec::new();
        method
            .parameters
            .iter()
            .for_each(|(name, ty)| lists_of(&interfaces, name, ty, &mut lists));
        for (_, what, answer, asked_first) in given {
            let refusal = refused(&interfaces, &method.answer);
            if refusal
                .as_deref()
                .is_none_or(|refusal| *answer != Some(refusal))
            {
                found.push(
                    Said::RefusedOtherwise
                        .of(&place, format!("{what}: {answer:?}, for {refusal:?},")),
                );
            }
            let count = COUNTS.iter().find_map(|count| what.strip_prefix(count));
            let asked = count.is_some_and(|count| {
                lists.is_empty()
                    && !method
                        .parameters
                        .iter()
                        .any(|(name, _)| letters(name) == letters(count))
            });
            if *asked_first != asked {
                found.push(Said::AskedOtherwise.of(&place, format!("{what}: {asked_first}")));
            }
        }
    }
    found.extend(
        given
            .keys()
            .map(|place| Said::LimitOfNoMethod.of(place, "")),
    );
    found
}

#[cfg(test)]
#[path = "limits_tests.rs"]
mod limits_tests;
