//! Rust's names of its number types, `bool` and `None`.

use crate::names::NAME_LIST_SEPARATOR;

/// Clippy's most arguments of a function (`too_many_arguments`).
pub(crate) const MOST_ARGUMENTS: usize = 7;
/// The 8-bit unsigned integer.
pub(crate) const U8: &str = "u8";
/// The 16-bit unsigned integer.
pub(crate) const U16: &str = "u16";
/// The 32-bit unsigned integer.
pub(crate) const U32: &str = "u32";
/// The 64-bit unsigned integer.
pub(crate) const U64: &str = "u64";
/// The 8-bit signed integer.
pub(crate) const I8: &str = "i8";
/// The 16-bit signed integer.
pub(crate) const I16: &str = "i16";
/// The 32-bit signed integer.
pub(crate) const I32: &str = "i32";
/// The 64-bit signed integer.
pub(crate) const I64: &str = "i64";
/// The pointer-sized unsigned integer.
pub(crate) const USIZE: &str = "usize";
/// The pointer-sized signed integer.
pub(crate) const ISIZE: &str = "isize";
/// The Boolean.
pub(crate) const BOOL: &str = "bool";
/// The 32-bit floating-point number.
pub(crate) const F32: &str = "f32";
/// The 64-bit floating-point number.
pub(crate) const F64: &str = "f64";
/// No value.
pub(crate) const NONE_TEXT: &str = "None";

/// The starts of a list's, an optional value's and a fallible answer's types.
pub(crate) const LIST_START: &str = "Vec<";
pub(crate) const OPTION_START: &str = "Option<";
pub(crate) const RESULT_START: &str = "Result<";
/// The marks a type is written with.
///
/// They are around generic arguments, a tuple or a function's parameters, and a list or an array; between two types; before
/// an array's length; and before what a reference is of.
pub(crate) const GENERIC_OPEN: char = '<';
pub(crate) const GENERIC_CLOSE: char = '>';
pub(crate) const GROUP_OPEN: char = '(';
pub(crate) const GROUP_CLOSE: char = ')';
pub(crate) const LIST_OPEN: char = '[';
pub(crate) const LIST_CLOSE: char = ']';
pub(crate) const TYPE_SEPARATOR: char = ',';
pub(crate) const LENGTH_SEPARATOR: char = STATEMENT_END;
pub(crate) const REFERENCE: char = '&';
/// The marks around a block, at the end of a statement, and before what a pointer or a reference is read through.
pub(crate) const BLOCK_OPEN: char = '{';
pub(crate) const BLOCK_CLOSE: char = '}';
pub(crate) const STATEMENT_END: char = ';';
pub(crate) const DEREFERENCE: char = '*';
/// The pointers the glues pass to and from C: to anything, to bytes read, to bytes written, and null.
pub(crate) const ANY_POINTER: &str = "*mut c_void";
pub(crate) const READ_BYTES: &str = "*const u8";
pub(crate) const WRITTEN_BYTES: &str = "*mut u8";
pub(crate) const NULL_POINTER: &str = "core::ptr::null_mut()";
/// The name of the traits of bytes another party may change, whichever may be written.
pub(crate) const VOLATILE_BYTES: &str = "VolatileBytes";
/// The start of a public structure's declaration.
pub(crate) const PUBLIC_STRUCT: &str = "pub struct ";
/// The API value inside data generic over it.
pub(crate) const API_PARAMETER: &str = "A";
/// The type, and the value, of nothing.
pub(crate) const UNIT: &str = "()";
/// A list of no element, and the value a type's `Default` gives.
pub(crate) const EMPTY_LIST: &str = "Vec::new()";
pub(crate) const DEFAULT_VALUE: &str = "Default::default()";
/// The module of an interface crate's structures, in a structure's path.
pub(crate) const STRUCTURES_MODULE: &str = "::structures::";
/// A method's receiver.
pub(crate) const RECEIVER: &str = "&self";

/// Rust's integer types: the unsigned ones by width, then the signed ones.
pub(crate) const INTEGERS: [&str; 10] = [U8, U16, U32, U64, USIZE, I8, I16, I32, I64, ISIZE];
/// Rust's floating-point number types.
pub(crate) const FLOATS: [&str; 2] = [F32, F64];
/// The start of a borrowed list's type.
pub(crate) const SLICE_START: &str = "&[";
/// The API value where a top-level trait itself names it.
pub(crate) const API_ITSELF: &str = "Self";
/// The API value where a trait of an object names it.
pub(crate) const API_OF_AN_OBJECT: &str = "Self::Api";
/// The path of a trait's own kind.
pub(crate) const OWN_KIND: &str = "Self::";
/// One level of indentation in the text written.
pub(crate) const INDENT: &str = "    ";

/// Returns the size and alignment in bytes of the number type named `name` on a 64-bit target, none for any other name.
pub(crate) fn number_layout(name: &str) -> Option<(usize, usize)> {
    let size = match name {
        U8 | I8 => size_of::<u8>(),
        U16 | I16 => size_of::<u16>(),
        U32 | I32 | F32 => size_of::<u32>(),
        U64 | I64 | F64 | USIZE | ISIZE => size_of::<u64>(),
        _ => return None,
    };
    Some((size, size))
}

/// Splits a list of types at its top-level commas.
pub(crate) fn split_types(list: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let (mut depth, mut start) = (i32::default(), usize::MIN);
    for (at, ch) in list.char_indices() {
        match ch {
            GROUP_OPEN | GENERIC_OPEN | LIST_OPEN => depth += 1,
            GROUP_CLOSE | GENERIC_CLOSE | LIST_CLOSE => depth -= 1,
            TYPE_SEPARATOR if depth == 0 => {
                parts.push(list[start..at].trim().to_string());
                start = at + 1;
            }
            _ => {}
        }
    }
    if !list[start..].trim().is_empty() {
        parts.push(list[start..].trim().to_string());
    }
    parts
}

/// Returns the types a tuple's type `ty` holds, none for any other type.
pub(crate) fn tuple_parts(ty: &str) -> Option<Vec<String>> {
    ty.strip_prefix(GROUP_OPEN)?.strip_suffix(GROUP_CLOSE).map(split_types)
}

/// Returns the element type of the fixed array type `ty`, none for any other type.
pub(crate) fn array_element(ty: &str) -> Option<&str> {
    ty.strip_prefix(LIST_OPEN)?.strip_suffix(LIST_CLOSE)?.rsplit_once(LENGTH_SEPARATOR).map(|(element, _)| element)
}

/// Returns the type of an optional value of type `ty`.
pub(crate) fn optional(ty: &str) -> String {
    format!("{OPTION_START}{ty}{GENERIC_CLOSE}")
}

/// Returns an expression of a value of type `ty` that holds nothing.
///
/// It is a list of no element, no value, or a tuple or fixed array each part of which holds nothing. Any other type's is
/// `of_one`'s; none where a part has none.
pub(crate) fn holding_nothing(ty: &str, of_one: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let ty = ty.trim();
    if ty.starts_with(LIST_START) {
        return Some(EMPTY_LIST.to_string());
    }
    if ty.starts_with(OPTION_START) {
        return Some(NONE_TEXT.to_string());
    }
    if let Some(parts) = tuple_parts(ty) {
        let values: Option<Vec<String>> = parts.iter().map(|part| holding_nothing(part, of_one)).collect();
        return values.map(|values| format!("{GROUP_OPEN}{}{GROUP_CLOSE}", values.join(NAME_LIST_SEPARATOR)));
    }
    if let Some(element) = array_element(ty) {
        return holding_nothing(element, of_one).map(|value| format!("core::array::from_fn(|_| {value})"));
    }
    of_one(ty)
}

/// Bytes a value owns.
pub(crate) const OWNED_BYTES: &str = "Vec<u8>";

/// Returns the expression of the pointer to the first element of the list `name`.
pub(crate) fn pointer_of(name: &str) -> String {
    format!("{name}.as_ptr()")
}

#[cfg(test)]
mod tests {
    use std::any::type_name;

    use super::{FLOATS, INTEGERS, holding_nothing, number_layout, split_types};

    #[test]
    fn each_name_is_rust_s_own() {
        let integers = [type_name::<u8>(), type_name::<u16>(), type_name::<u32>(), type_name::<u64>(), type_name::<usize>(), type_name::<i8>(), type_name::<i16>(), type_name::<i32>(), type_name::<i64>(), type_name::<isize>()];
        assert_eq!(INTEGERS, integers);
        assert_eq!(FLOATS, [type_name::<f32>(), type_name::<f64>()]);
        assert_eq!(super::BOOL, type_name::<bool>());
        assert_eq!(super::NONE_TEXT, format!("{:?}", None::<u8>));
    }

    /// Checks that each number type's layout is the one Rust gives it on this 64-bit machine.
    ///
    /// A `bool` and any other name have none.
    #[test]
    fn each_number_type_has_rust_s_own_layout() {
        let layouts = [
            (size_of::<u8>(), align_of::<u8>()),
            (size_of::<u16>(), align_of::<u16>()),
            (size_of::<u32>(), align_of::<u32>()),
            (size_of::<u64>(), align_of::<u64>()),
            (size_of::<usize>(), align_of::<usize>()),
            (size_of::<i8>(), align_of::<i8>()),
            (size_of::<i16>(), align_of::<i16>()),
            (size_of::<i32>(), align_of::<i32>()),
            (size_of::<i64>(), align_of::<i64>()),
            (size_of::<isize>(), align_of::<isize>()),
        ];
        assert_eq!(INTEGERS.map(number_layout), layouts.map(Some));
        assert_eq!(FLOATS.map(number_layout), [Some((size_of::<f32>(), align_of::<f32>())), Some((size_of::<f64>(), align_of::<f64>()))]);
        assert_eq!([super::BOOL, "u128", "", "u3"].map(number_layout), [None; 4]);
    }

    /// Checks that a list splits at its top-level commas only: none inside parentheses, angle brackets or square brackets.
    #[test]
    fn a_list_splits_at_its_top_level_commas_only() {
        assert_eq!(split_types("A<B, C>, (D, E), [F; 2], G"), ["A<B, C>", "(D, E)", "[F; 2]", "G"]);
        assert_eq!(split_types(super::U32), [super::U32]);
        assert_eq!(split_types(" "), Vec::<String>::new());
    }

    /// Checks that a value holding nothing is empty at every level, its other parts given by the function passed.
    ///
    /// A part of no value leaves the whole without one.
    #[test]
    fn a_value_holding_nothing_is_empty_at_every_level() {
        let of_one = |ty: &str| (ty != "X").then(|| format!("no {ty}"));
        let made = ["Vec<X>", " Option<X> ", crate::rust_types::UNIT, "(A, Vec<(X, X)>)", "[[A; 2]; 3]", "A", "(A, X)", "[X; 2]", "X"].map(|ty| holding_nothing(ty, &of_one));
        let nested = "core::array::from_fn(|_| core::array::from_fn(|_| no A))";
        let expected = [Some(crate::rust_types::EMPTY_LIST), Some(crate::rust_types::NONE_TEXT), Some(crate::rust_types::UNIT), Some("(no A, Vec::new())"), Some(nested), Some("no A"), None, None, None];
        assert_eq!(made.each_ref().map(Option::as_deref), expected);
    }
}
