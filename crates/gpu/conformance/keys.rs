//! For the tests of what a back end keeps: each key a thing is found by is told from another by the names of the parts they are unlike
//! in, down to the last field, and each part is held to a test that has two things made for keys unlike in that part alone.
//!
//! Every field is named where a key's parts are ([`crate::apart_by_field!`]): one added to a key or taken from it does not compile until it is
//! named there, and then has no test or one too many ([`each_part_has_its_test`]).

use std::any::Any;
use std::cell::RefCell;
use std::collections::BTreeSet;

/// A key, or a part of one, as the names of the parts it has. `Of` is a type of the crate that names the parts, which lets it name those
/// of another crate's type.
pub trait Apart<Of = ()> {
    /// The name of every part; a value compared whole is the empty name alone.
    fn parts() -> Vec<String>;

    /// The names of the parts `other` is unlike this in.
    fn apart(&self, other: &Self) -> BTreeSet<String>;
}

/// The name of the part `inner` of the field `field`.
pub fn part_of(field: &str, inner: &str) -> String {
    match inner {
        "" => field.into(),
        inner => format!("{field}.{inner}"),
    }
}

/// The names of the parts of what `field` gives of a key.
pub fn parts_of<Of, K, T: Apart<Of>>(_: fn(&K) -> &T) -> Vec<String> {
    T::parts()
}

/// Every element's parts are one another's.
impl<Of, T: Apart<Of>, const N: usize> Apart<Of> for [T; N] {
    fn parts() -> Vec<String> {
        T::parts()
    }

    fn apart(&self, other: &Self) -> BTreeSet<String> {
        self.iter()
            .zip(other)
            .flat_map(|(a, b)| a.apart(b))
            .collect()
    }
}

/// How many elements there are is the empty name.
impl<Of, T: Apart<Of>> Apart<Of> for Vec<T> {
    fn parts() -> Vec<String> {
        [vec![String::new()], T::parts()].concat()
    }

    fn apart(&self, other: &Self) -> BTreeSet<String> {
        match self.len() == other.len() {
            true => self
                .iter()
                .zip(other)
                .flat_map(|(a, b)| a.apart(b))
                .collect(),
            false => BTreeSet::from([String::new()]),
        }
    }
}

/// Whether there is one is the empty name.
impl<Of, T: Apart<Of>> Apart<Of> for Option<T> {
    fn parts() -> Vec<String> {
        [vec![String::new()], T::parts()].concat()
    }

    fn apart(&self, other: &Self) -> BTreeSet<String> {
        match (self, other) {
            (Some(a), Some(b)) => a.apart(b),
            (None, None) => BTreeSet::new(),
            _ => BTreeSet::from([String::new()]),
        }
    }
}

/// Of a pair each half is named.
impl<Of, A: Apart<Of>, B: Apart<Of>> Apart<Of> for (A, B) {
    fn parts() -> Vec<String> {
        let half = |name, parts: Vec<String>| parts.into_iter().map(move |p| part_of(name, &p));
        half("first", A::parts())
            .chain(half("second", B::parts()))
            .collect()
    }

    fn apart(&self, other: &Self) -> BTreeSet<String> {
        let half =
            |name, parts: BTreeSet<String>| parts.into_iter().map(move |p| part_of(name, &p));
        let first = half("first", self.0.apart(&other.0));
        first
            .chain(half("second", self.1.apart(&other.1)))
            .collect()
    }
}

/// Names the parts of a key: of the fields before the semicolon each is one part, and of those after it each has parts of its own. A key of
/// another crate is named with a type of this one in brackets, and so are those it is a part of.
#[macro_export]
macro_rules! apart_by_field {
    ([$of:ty] $key:ty: $($whole:ident)*; $($within:ident)*) => {
        impl $crate::keys::Apart<$of> for $key {
            $crate::apart_by_field!(@named [$of] $key: $($whole)*; $($within)*);
        }
    };
    ($key:ty: $($whole:ident)*; $($within:ident)*) => {
        impl<Of> $crate::keys::Apart<Of> for $key {
            $crate::apart_by_field!(@named [Of] $key: $($whole)*; $($within)*);
        }
    };
    (@named [$of:ty] $key:ty: $($whole:ident)*; $($within:ident)*) => {
        fn parts() -> Vec<String> {
            #[allow(unused_mut)]
            let mut parts: Vec<String> = vec![$(stringify!($whole).into()),*];
            $(
                let inner = $crate::keys::parts_of::<$of, $key, _>(|key| &key.$within);
                parts.extend(inner.iter().map(|p| $crate::keys::part_of(stringify!($within), p)));
            )*
            parts
        }

        fn apart(&self, other: &Self) -> std::collections::BTreeSet<String> {
            // Every field is named here, or this does not compile.
            let Self { $($whole: _,)* $($within: _,)* } = self;
            #[allow(unused_mut)]
            let mut apart = std::collections::BTreeSet::new();
            $(
                if self.$whole != other.$whole {
                    apart.insert(stringify!($whole).to_string());
                }
            )*
            $(
                let inner = $crate::keys::Apart::<$of>::apart(&self.$within, &other.$within);
                apart.extend(inner.iter().map(|p| $crate::keys::part_of(stringify!($within), p)));
            )*
            apart
        }
    };
}

mod of_the_interface {
    use super::Apart;
    use std::collections::BTreeSet;
    use wcontainers_gpu::{
        draw::EmptyPass, helpers::Builtin, passes::PooledKey, resource::BindingLayoutKey, state::*,
    };

    crate::apart_by_field! { BlendComponent: src dst op; }
    crate::apart_by_field! { RenderTargetBlend: writes; blend }
    crate::apart_by_field! { BlendDesc: same_for_all alpha_to_coverage logic_op; targets }
    crate::apart_by_field! { StencilFace: compare fail depth_fail pass; }
    crate::apart_by_field! {
        DepthStencilDesc: depth_compare depth_write stencil_read_mask stencil_write_mask depth_bounds; stencil
    }
    crate::apart_by_field! {
        RasterDesc: fill cull front depth_bias depth_bias_slope depth_bias_clamp depth_clip scissor line_width provoking
            depth_minus_one sample_mask;
    }
    crate::apart_by_field! { VertexStream: stride step; }
    crate::apart_by_field! { VertexAttribute: location stream offset format; }
    crate::apart_by_field! { VertexLayoutDesc: ; streams attributes }
    crate::apart_by_field! { TargetLayout: colors depth_stencil samples; }
    crate::apart_by_field! { BindingLayoutKey: unfilterable_textures; }
    crate::apart_by_field! { EmptyPass: width height samples; }
    crate::apart_by_field! { PooledKey: width height format samples; }

    /// A built-in program is told by its use, and one of a use by what it is made for there.
    impl<Of> Apart<Of> for Builtin {
        fn parts() -> Vec<String> {
            ["use", "dimension", "read", "kind", "per_sample"]
                .map(String::from)
                .into()
        }

        fn apart(&self, other: &Self) -> BTreeSet<String> {
            let unlike = match (*self, *other) {
                (Builtin::Mip(dimension, read), Builtin::Mip(to, as_read)) => {
                    vec![("dimension", dimension != to), ("read", read != as_read)]
                }
                (Builtin::SampleCopy(kind, per_sample), Builtin::SampleCopy(of, each)) => {
                    vec![("kind", kind != of), ("per_sample", per_sample != each)]
                }
                (
                    Builtin::Mip(..)
                    | Builtin::ClearFloat
                    | Builtin::ClearUint
                    | Builtin::ClearSint
                    | Builtin::ClearDepth
                    | Builtin::ClearStencil
                    | Builtin::SampleCopy(..),
                    other,
                ) => vec![("use", *self != other)],
            };
            let unlike = unlike.into_iter().filter(|(_, apart)| *apart);
            unlike.map(|(part, _)| part.to_string()).collect()
        }
    }
}

thread_local! {
    /// The keys things were made for in this thread, which is one test's.
    static MADE: RefCell<Vec<Box<dyn Any>>> = const { RefCell::new(Vec::new()) };
}

/// Notes that something was made for `key`, which nothing kept was found by.
pub fn made<K: Clone + 'static>(key: &K) {
    MADE.with_borrow_mut(|made| made.push(Box::new(key.clone())));
}

/// The keys of one type noted since the last were taken.
fn taken<K: 'static>() -> Vec<K> {
    let made = MADE.take();
    made.into_iter()
        .filter_map(|key| key.downcast().ok())
        .map(|key| *key)
        .collect()
}

/// What each two of `keys` are unlike in.
fn unlike<K: Apart<Of>, Of>(keys: &[K]) -> BTreeSet<BTreeSet<String>> {
    let pairs = (0..keys.len()).flat_map(|n| (0..n).map(move |k| (n, k)));
    pairs.map(|(n, k)| keys[n].apart(&keys[k])).collect()
}

/// The parts two of `keys` are unlike in, one alone each time.
pub fn told_alone<K: Apart<Of>, Of>(keys: &[K]) -> BTreeSet<String> {
    let alone = unlike(keys).into_iter().filter(|parts| parts.len() == 1);
    alone.flatten().collect()
}

/// A test, and the parts it has two keys unlike in alone.
pub struct Told<'a> {
    pub name: &'static str,
    pub run: &'a dyn Fn(),
    pub parts: &'a [&'static str],
}

/// Holds every part of the keys `K` to a test of `told`, which is run, or to a reason in `never` why no two keys are unlike in it alone:
/// a part of neither is without a test, and one that is no part has a test too many.
pub fn each_part_has_its_test<K: Apart<Of> + 'static, Of>(
    told: &[Told<'_>],
    never: &[(&str, &str)],
) {
    let named = |names: Vec<&str>| names.into_iter().map(String::from).collect::<BTreeSet<_>>();
    let tested = named(told.iter().flat_map(|t| t.parts).copied().collect());
    let reasoned = named(never.iter().map(|(part, _)| *part).collect());
    let both: Vec<_> = tested.intersection(&reasoned).collect();
    assert_eq!(both, [""; 0], "told apart and said not to be");
    let all: BTreeSet<_> = K::parts().into_iter().collect();
    assert_eq!(&tested | &reasoned, all);
    for Told { name, run, parts } in told {
        MADE.take();
        run();
        let keys = taken::<K>();
        let alone = told_alone::<K, Of>(&keys);
        for part in *parts {
            assert!(
                alone.contains(*part),
                "{name}: {part} is never unlike alone, but {:?}",
                unlike::<K, Of>(&keys)
            );
        }
    }
}

/// [`each_part_has_its_test`] over tests given a device each: `Key, device; test: "part" ..; .. !"part": "why"; ..`.
#[macro_export]
macro_rules! told_apart {
    ($key:ty, $device:expr; $($test:path: $($part:literal)*;)* $(!$never:literal: $why:literal;)*) => {
        $crate::keys::each_part_has_its_test::<$key, ()>(
            &[$($crate::keys::Told {
                name: stringify!($test),
                run: &|| $test($device),
                parts: &[$($part),*],
            }),*],
            &[$(($never, $why)),*],
        )
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Clone, PartialEq)]
    struct Inner {
        near: u8,
        far: u8,
    }

    #[derive(Clone, PartialEq)]
    struct Key {
        name: u32,
        inner: [Option<Inner>; 2],
        both: (Vec<Inner>, Option<Inner>),
    }

    apart_by_field! { Inner: near far; }
    apart_by_field! { Key: name; inner both }

    fn key() -> Key {
        let inner = Inner { near: 1, far: 2 };
        Key {
            name: 3,
            inner: [Some(inner.clone()), None],
            both: (vec![inner.clone()], Some(inner)),
        }
    }

    /// Each change of a key by its name, and what one of two changes at once is not told by.
    #[test]
    fn a_part_is_told_by_its_name() {
        let changes: [(&str, fn(&mut Key)); 10] = [
            ("name", |k| k.name = 4),
            ("inner", |k| k.inner[0] = None),
            ("inner.near", |k| k.inner[0].as_mut().expect("one").near = 9),
            ("inner.far", |k| k.inner[0].as_mut().expect("one").far = 9),
            ("both.first", |k| k.both.0.clear()),
            ("both.first.near", |k| k.both.0[0].near = 9),
            ("both.first.far", |k| k.both.0[0].far = 9),
            ("both.second", |k| k.both.1 = None),
            ("both.second.near", |k| {
                k.both.1.as_mut().expect("one").near = 9
            }),
            ("both.second.far", |k| {
                k.both.1.as_mut().expect("one").far = 9
            }),
        ];
        let names: Vec<_> = changes
            .iter()
            .map(|(name, _)| (*name).to_string())
            .collect();
        let mut parts = <Key as Apart>::parts();
        parts.sort();
        let mut sorted = names.clone();
        sorted.sort();
        assert_eq!(parts, sorted);
        for (name, change) in changes {
            let mut other = key();
            change(&mut other);
            assert_eq!(
                <Key as Apart>::apart(&key(), &other),
                BTreeSet::from([name.to_string()])
            );
            assert_eq!(
                told_alone::<_, ()>(&[key(), other.clone()]),
                BTreeSet::from([name.to_string()])
            );
        }
        let mut last = key();
        (last.name, last.inner[0]) = (5, None);
        assert!(
            told_alone::<_, ()>(&[key(), last]).is_empty(),
            "several at once"
        );
        assert!(told_alone::<_, ()>(&[key(), key()]).is_empty(), "none");
    }

    fn told(tests: &[(&'static [&'static str], fn())], never: &[(&str, &str)]) -> bool {
        let tests: Vec<_> = tests
            .iter()
            .map(|(parts, run)| Told {
                name: "a test",
                run,
                parts,
            })
            .collect();
        let held =
            std::panic::AssertUnwindSafe(|| each_part_has_its_test::<Inner, ()>(&tests, never));
        std::panic::catch_unwind(held).is_ok()
    }

    fn unlike(one: Inner) {
        made(&Inner { near: 1, far: 2 });
        made(&7u32);
        made(&one);
    }

    /// A part without a test, one of another key, one said never to be told and told, and a test that tells none of what it names fail.
    #[test]
    fn a_part_is_held_to_its_test() {
        let near = || unlike(Inner { near: 3, far: 2 });
        let far = || unlike(Inner { near: 1, far: 3 });
        let both = || unlike(Inner { near: 3, far: 3 });
        assert!(told(&[(&["near"], near), (&["far"], far)], &[]));
        assert!(told(&[(&["near"], near)], &[("far", "a reason")]));
        assert!(!told(&[(&["near"], near)], &[]));
        assert!(!told(&[(&["near"], near), (&["far", "wide"], far)], &[]));
        assert!(!told(
            &[(&["near"], near), (&["far"], far)],
            &[("far", "a reason")]
        ));
        assert!(!told(&[(&["near"], near), (&["far"], near)], &[]));
        assert!(!told(&[(&["near"], both), (&["far"], far)], &[]));
        // What one test made is not the next one's.
        assert!(!told(
            &[
                (&["near"], near),
                (&["far"], || unlike(Inner { near: 1, far: 2 }))
            ],
            &[]
        ));
    }
}
