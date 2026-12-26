//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! What the hostile C caller's sweeps must reach, held to the interfaces' own text.
//!
//! The C caller lists each limit it draws a count or a text against, each entry that takes an interface's id and each whose
//! outs it compares; what each method takes and answers says which must be there.

use std::collections::BTreeMap;

use super::arguments::LEFT_OUT;
use super::exceptions::is_long_elsewhere;
use super::interfaces::{BOOL, IN_PART, Interfaces, Method, NUMBERS, Shape, TEXTS, Type, key_of};
use super::said::{Finding, Said, told};
use super::whole::{holds_bytes, lists_of, methods_of};

/// The APIs the C caller calls, each by the name its code gives the interface.
const APIS: &[&str] = &[
    "directx_graphics_infrastructure",
    "direct3d_11",
    "direct3d_12",
];

/// The unit of a text of two-byte characters, which an interface passes as a list of them.
const WIDE: &str = "u16";

/// The words the C caller tells a limit by: of a count, of a field of a description, and of a text.
const COUNT: &str = "count ";
const FIELD: &str = " field ";
const TEXT: &str = "text ";

/// The end of the name of the reference of several kinds an interface's id is answered as.
const ANY_OBJECT: &str = "::UnknownObject";

/// Returns every method a call of which reaches an implementation, by its key.
fn swept(interfaces: &Interfaces) -> BTreeMap<String, &Method> {
    let left_out: Vec<String> = LEFT_OUT.iter().map(|(place, _)| key_of(place)).collect();
    let every = APIS.iter().flat_map(|alias| methods_of(interfaces, alias));
    every
        .filter(|(place, _)| !left_out.contains(place))
        .map(|(place, (method, _))| (place, method))
        .collect()
}

fn is_a_text(ty: &Type) -> bool {
    match ty {
        Type::Named(name, given) => {
            TEXTS.contains(&name.as_str()) || given.first().is_some_and(is_a_text)
        }
        Type::List(element) => **element == Type::Named(WIDE.to_string(), Vec::new()),
        _ => false,
    }
}

/// How many limits a method's counts, its descriptions' fields and its texts draw: whether any count does, then how many.
type Limited = (bool, usize, usize);

/// Returns the limits a call of `method`, at `place`, must be drawn against.
fn limited(interfaces: &Interfaces, place: &str, method: &Method) -> Limited {
    let mut lists = Vec::new();
    for (name, ty) in method.parameters.iter().filter(|(_, ty)| !is_a_text(ty)) {
        lists_of(interfaces, name, ty, &mut lists);
    }
    lists.retain(|part| !is_long_elsewhere(place, part));
    let fields = lists.iter().filter(|part| part.contains(IN_PART)).count();
    let mut answered = Vec::new();
    lists_of(interfaces, "", &method.answer, &mut answered);
    (
        lists.len() > fields || !answered.is_empty(),
        fields,
        method
            .parameters
            .iter()
            .filter(|(_, ty)| is_a_text(ty))
            .count(),
    )
}

/// Returns each method the C caller's `limits` (its place, and what is limited) draw otherwise than its types say.
pub fn limits_differing(limits: &[(&str, &str)]) -> Vec<String> {
    told(limits_differing_in(limits))
}

fn limits_differing_in(limits: &[(&str, &str)]) -> Vec<Finding> {
    let interfaces = Interfaces::of_every_api();
    let of = |place: &str| -> Limited {
        let mut drawn = Limited::default();
        for (_, what) in limits.iter().filter(|(of, _)| key_of(of) == place) {
            drawn.0 |= what.starts_with(COUNT);
            drawn.1 += usize::from(what.contains(FIELD));
            drawn.2 += usize::from(what.starts_with(TEXT));
        }
        drawn
    };
    let methods = swept(&interfaces);
    let differing = methods
        .iter()
        .map(|(place, method)| (place, limited(&interfaces, place, method), of(place)))
        .filter(|(_, wanted, drawn)| wanted != drawn);
    differing
        .map(|(place, wanted, drawn)| {
            Said::LimitsDrawnOtherwise.of(
                place,
                format!("a count, fields and texts {drawn:?}, of {wanted:?},"),
            )
        })
        .collect()
}

/// Returns each method that `with_id` names (an entry the C caller passes an interface's id) otherwise than its answer says.
pub fn ids_differing(with_id: &[&str]) -> Vec<String> {
    told(ids_differing_in(with_id))
}

fn ids_differing_in(with_id: &[&str]) -> Vec<Finding> {
    let interfaces = Interfaces::of_every_api();
    let named: Vec<String> = with_id.iter().map(|place| key_of(place)).collect();
    let any_object = |ty: &Type| matches!(ty, Type::Named(name, _) if name.ends_with(ANY_OBJECT));
    let takes = |method: &Method| match &method.answer {
        Type::Named(_, given) => given.first().is_some_and(|ty| {
            any_object(ty) || matches!(ty, Type::Tuple(parts) if parts.iter().any(any_object))
        }),
        _ => false,
    };
    let otherwise = |place: &String| OTHERWISE.iter().any(|(of, _)| key_of(of) == *place);
    swept(&interfaces)
        .into_iter()
        .filter(|(place, method)| (takes(method) != otherwise(place)) != named.contains(place))
        .map(|(place, _)| Said::IdOtherwise.of(place, ""))
        .collect()
}

/// The methods a sweep holds otherwise than its types say, each with why.
const OTHERWISE: &[(&str, &str)] = &[(
    "IDXGISwapChain::GetBuffer",
    "it takes an interface's id, and answers the one kind an API binds: the glue passes that kind's id",
)];

/// Returns whether a value of type `ty` has one size, so that one written can be compared whole with another.
fn is_of_one_size(interfaces: &Interfaces, ty: &Type) -> bool {
    match ty {
        Type::Named(name, _) => {
            NUMBERS.contains(&name.as_str())
                || interfaces
                    .shapes
                    .get(name)
                    .is_some_and(|shape| !matches!(shape, Shape::Members(_)))
                || name == BOOL
        }
        Type::Array(_) => true,
        _ => false,
    }
}

/// Returns each method of `optional` (an entry with an out the header lets be null) `compared` otherwise than its answer says.
///
/// Its other outs are compared where it writes several, bytes the caller lends among them, and one it answers is of one size. (A
/// Boolean answered alone is the method's status.)
pub fn compared_differing(optional: &[&str], compared: &[&str]) -> Vec<String> {
    told(compared_differing_in(optional, compared))
}

fn compared_differing_in(optional: &[&str], compared: &[&str]) -> Vec<Finding> {
    let interfaces = Interfaces::of_every_api();
    let keys =
        |places: &[&str]| -> Vec<String> { places.iter().map(|place| key_of(place)).collect() };
    let (optional, compared) = (keys(optional), keys(compared));
    let several = |method: &Method| {
        let answer = match &method.answer {
            Type::Named(_, given) if !given.is_empty() => &given[0],
            answer => answer,
        };
        let answered = match answer {
            Type::Tuple(parts) => parts.as_slice(),
            Type::Named(name, _) if name == BOOL => &[],
            one => std::slice::from_ref(one),
        };
        let lent = method
            .parameters
            .iter()
            .filter(|(_, ty)| holds_bytes(ty))
            .count();
        answered.len() + lent > 1 && answered.iter().any(|ty| is_of_one_size(&interfaces, ty))
    };
    let wanted = |place: &String, method: &Method| optional.contains(place) && several(method);
    swept(&interfaces)
        .into_iter()
        .filter(|(place, method)| wanted(place, method) != compared.contains(place))
        .map(|(place, _)| Said::OutsOtherwise.of(place, ""))
        .collect()
}

#[cfg(test)]
#[path = "swept_tests.rs"]
mod swept_tests;
