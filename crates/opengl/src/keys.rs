//! For the tests of what is kept: the keys things are found by, told apart by the names of their fields.

/// Makes a function that names the fields two keys of one type differ in, and the list of all its fields. Every field is named: one
/// added to the type or taken from it does not compile until its name is here, or no more.
macro_rules! apart_by_field {
    ($key:ident as $apart:ident, $fields:ident: $($field:ident)*) => {
        pub(crate) const $fields: &[&str] = &[$(stringify!($field)),*];

        pub(crate) fn $apart(one: &$key, other: &$key) -> Vec<&'static str> {
            let $key { $($field),* } = one;
            let fields = [$((stringify!($field), *$field != other.$field)),*];
            fields.into_iter().filter(|(_, apart)| *apart).map(|(field, _)| field).collect()
        }
    };
}
pub(crate) use apart_by_field;
