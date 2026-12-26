//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Whether a suite shows each part of an answer as itself, held to the interfaces' own text.
//!
//! What stands for an answer in the suite's lines is worked out here from the answer's type alone, and compared with the suite's own
//! text: a part shown in place of another is seen, whatever values an implementation answers.

use std::collections::BTreeMap;

use super::interfaces::{Interfaces, LIST, OPTION, PATH, RESULT, Type, letters};
use super::logged::{holds_an_object, inside, split};
use super::said::{Finding, Said, told};
use super::whole::methods_of;

/// The start of what notes a compared call's answer, and the text of the line.
const NOTED: &str = "answers.push(format!(";
const LINE: &str = "\"{}->{}\"";
/// The answer the suite holds, and what its variables are named after.
const ANSWER: &str = "&answer";
const VARIABLE: &str = "v";
/// The memory a Map lends, of which only the pitches are shown.
const LENT: &str = "MappedSubresource";

/// A comma rustfmt leaves before each mark, and the mark alone: an arm set in braces has a comma of its own after them.
const SET_BY_RUSTFMT: &[(&str, &str)] = &[(",,", ","), (",]", "]"), (",)", ")")];

/// Returns the expression that shows the answer `value` of type `ty`, a reference, whose variables are named after `name`.
fn shown(interfaces: &Interfaces, ty: &Type, value: &str, name: &str) -> String {
    if !holds_an_object(interfaces, ty)
        && !matches!(ty, Type::Named(name, _) if name.ends_with(LENT))
    {
        return format!("format!(\"{{:?}}\",{value})");
    }
    let inner = format!("{name}0");
    let owner = value.trim_start_matches('&');
    match ty {
        Type::Named(of, given) if of == RESULT => format!(
            "match{value}{{Ok({inner})=>ok({}),Err({inner})=>err({inner}.0)}}",
            shown(interfaces, &given[0], &inner, &inner)
        ),
        Type::Named(of, given) if of == OPTION => format!(
            "match{value}{{Some({inner})=>some({}),None=>NONE.to_string()}}",
            shown(interfaces, &given[0], &inner, &inner)
        ),
        Type::Named(of, given) if of == LIST => format!(
            "list({owner}.iter().map(|{inner}|{}).collect())",
            shown(interfaces, &given[0], &inner, &inner)
        ),
        Type::Tuple(parts) => {
            let names: Vec<String> = (0..parts.len()).map(|at| format!("{name}t{at}")).collect();
            let each: Vec<String> = parts
                .iter()
                .zip(&names)
                .map(|(part, name)| shown(interfaces, part, name, name))
                .collect();
            format!(
                "{{let({})={value};tuple(vec![{}])}}",
                names.join(","),
                each.join(",")
            )
        }
        Type::Named(of, _) if of.ends_with(LENT) => {
            format!("mapped({owner}.row_pitch,{owner}.depth_pitch)")
        }
        _ => "AN_OBJECT.to_string()".to_string(),
    }
}

/// Returns `expression` without what rustfmt adds or leaves out by a line's length: white space, braces around a value, and a last comma.
fn bare(expression: &str) -> String {
    let marks: String = expression
        .chars()
        .filter(|character| !character.is_whitespace() && !['{', '}'].contains(character))
        .collect();
    SET_BY_RUSTFMT
        .iter()
        .fold(marks, |marks, (set, plain)| marks.replace(set, plain))
        .trim_end_matches(',')
        .to_string()
}

/// Returns each answer the `suite` of the API `alias` shows otherwise than its type says, and each method it shows none of whose answer holds an object.
pub fn misshown(alias: &str, suite: &str) -> Vec<String> {
    told(misshown_in(alias, suite))
}

fn misshown_in(alias: &str, suite: &str) -> Vec<Finding> {
    let interfaces = Interfaces::of_every_api();
    // (A place's constant holds its letters and digits, and not the mark between its interface and its method.)
    let methods: BTreeMap<String, _> = methods_of(&interfaces, alias)
        .into_iter()
        .map(|(place, (method, _))| (place.replace(PATH, ""), method))
        .collect();
    let text: String = suite.split_whitespace().collect();
    let mut found = Vec::new();
    let mut shows = false;
    for (at, _) in text.match_indices(NOTED) {
        let noted = inside(&text[at..], NOTED).map(split).unwrap_or_default();
        let [LINE, place, ..] = noted.as_slice() else {
            continue;
        };
        shows = true;
        let of = letters(place.rsplit(PATH).next().unwrap_or_default());
        let Some(method) = methods.get(&of) else {
            found.push(Said::ShownOfNoMethod.of(place, ""));
            continue;
        };
        let given = noted.get(2).copied().unwrap_or_default();
        if bare(given) != bare(&shown(&interfaces, &method.answer, ANSWER, VARIABLE)) {
            found.push(Said::ShownOtherwise.of(of, given));
        }
    }
    if !shows {
        found.push(Said::ShowsNoAnswer.of(alias, ""));
    }
    found
}

#[cfg(test)]
#[path = "shown_tests.rs"]
pub(crate) mod shown_tests;
