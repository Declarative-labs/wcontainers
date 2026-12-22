//! C's names of its number types, `char` and `void`, and the one each of Rust's number types is.

use crate::rust_types;

/// The 8-bit unsigned integer.
pub(crate) const U8: &str = "uint8_t";
/// The 16-bit unsigned integer.
pub(crate) const U16: &str = "uint16_t";
/// The 32-bit unsigned integer.
pub(crate) const U32: &str = "uint32_t";
/// The 64-bit unsigned integer.
pub(crate) const U64: &str = "uint64_t";
/// The 8-bit signed integer.
pub(crate) const I8: &str = "int8_t";
/// The 16-bit signed integer.
pub(crate) const I16: &str = "int16_t";
/// The 32-bit signed integer.
pub(crate) const I32: &str = "int32_t";
/// The 64-bit signed integer.
pub(crate) const I64: &str = "int64_t";
/// The pointer-sized unsigned integer.
pub(crate) const USIZE: &str = "uintptr_t";
/// The pointer-sized signed integer.
pub(crate) const ISIZE: &str = "intptr_t";
/// The 32-bit floating-point number.
pub(crate) const F32: &str = "float";
/// The 64-bit floating-point number.
pub(crate) const F64: &str = "double";
/// The type of a size.
pub(crate) const SIZE: &str = "size_t";
/// The signed integer of no stated width.
pub(crate) const INT: &str = "int";
/// The short signed integer of no stated width.
pub(crate) const SHORT: &str = "short";
/// The word a type starts with whose integer is unsigned, and alone the unsigned integer of no stated width.
pub(crate) const UNSIGNED: &str = "unsigned";
/// The unsigned integer of no stated width, by the name Linux's `<sys/types.h>` gives it.
pub(crate) const UINT: &str = "uint";
/// The spellings of an unsigned integer by its size's name.
pub(crate) const UNSIGNED_INT: &str = "unsigned int";
pub(crate) const UNSIGNED_CHAR: &str = "unsigned char";
pub(crate) const UNSIGNED_SHORT: &str = "unsigned short";
/// The Boolean, spelled as Rust's is.
pub(crate) const BOOL: &str = rust_types::BOOL;
/// The character.
pub(crate) const CHAR: &str = "char";
/// No value.
pub(crate) const VOID: &str = "void";

/// C's floating-point number types.
pub(crate) const FLOATS: [&str; 2] = [F32, F64];

/// Returns C's name of Rust's number type `name`, of the same width and signedness; none for any other type.
pub(crate) fn of_rust(name: &str) -> Option<&'static str> {
    Some(match name {
        rust_types::U8 => U8,
        rust_types::U16 => U16,
        rust_types::U32 => U32,
        rust_types::U64 => U64,
        rust_types::USIZE => USIZE,
        rust_types::I8 => I8,
        rust_types::I16 => I16,
        rust_types::I32 => I32,
        rust_types::I64 => I64,
        rust_types::ISIZE => ISIZE,
        rust_types::F32 => F32,
        rust_types::F64 => F64,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::of_rust;
    use crate::rust_types;

    /// Checks each name against `<stdint.h>`'s form (C11 7.20.1): `int`, its width, `_t`, a `u` before an unsigned one.
    ///
    /// The pointer-sized ones are 7.20.1.4's, and a floating-point number is C's own type of that width (C11 F.2).
    #[test]
    fn each_number_type_has_c_s_name_of_its_width() {
        for width in [8, 16, 32, 64] {
            assert_eq!(of_rust(&format!("u{width}")), Some(format!("uint{width}_t").as_str()));
            assert_eq!(of_rust(&format!("i{width}")), Some(format!("int{width}_t").as_str()));
        }
        let pointer_sized = [rust_types::USIZE, rust_types::ISIZE].map(|name| of_rust(name).unwrap_or_default());
        assert_eq!(pointer_sized, ["u", ""].map(|sign| format!("{sign}intptr_t")));
        assert_eq!([rust_types::F32, rust_types::F64].map(of_rust).map(Option::unwrap_or_default).concat(), "floatdouble");
        assert_eq!(super::FLOATS.concat(), "floatdouble");
        assert_eq!([rust_types::BOOL, "u128", ""].map(of_rust), [None; 3]);
    }

    /// Checks each unsigned integer's spelling by its size's name: `unsigned`, then the size (C11 6.7.2).
    #[test]
    fn an_unsigned_integer_is_spelled_by_its_size() {
        assert_eq!([super::UNSIGNED_INT, super::UNSIGNED_CHAR, super::UNSIGNED_SHORT], ["int", "char", "short"].map(|size| format!("unsigned {size}")));
    }
}
