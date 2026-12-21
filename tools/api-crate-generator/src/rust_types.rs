//! The names of Rust's number types, `bool` and `None`, as the generator writes them in Rust code.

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
/// No value, as code writes it and as its own `Debug` shows it.
pub(crate) const NONE: &str = "None";

/// Rust's integer types: the unsigned ones by width, then the signed ones.
pub(crate) const INTEGERS: [&str; 10] = [U8, U16, U32, U64, USIZE, I8, I16, I32, I64, ISIZE];
/// Rust's floating-point number types.
pub(crate) const FLOATS: [&str; 2] = [F32, F64];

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

#[cfg(test)]
mod tests {
    use std::any::type_name;

    use super::{FLOATS, INTEGERS, number_layout};

    /// Checks that each name is the name Rust itself gives its type.
    #[test]
    fn each_name_is_rust_s_own() {
        let integers = [type_name::<u8>(), type_name::<u16>(), type_name::<u32>(), type_name::<u64>(), type_name::<usize>(), type_name::<i8>(), type_name::<i16>(), type_name::<i32>(), type_name::<i64>(), type_name::<isize>()];
        assert_eq!(INTEGERS, integers);
        assert_eq!(FLOATS, [type_name::<f32>(), type_name::<f64>()]);
        assert_eq!(super::BOOL, type_name::<bool>());
        assert_eq!(super::NONE, format!("{:?}", None::<u8>));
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
}
