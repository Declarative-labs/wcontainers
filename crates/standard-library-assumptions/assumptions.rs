//! What the standard library documents for functions that vstd does not describe yet, each assumed and never checked.
#![no_std]
// TODO: remove this feature once vstd describes `<[T]>::get_disjoint_mut` itself, which ends the need to name the
// unstable trait `core::slice::GetDisjointMutIndex` here.
#![feature(get_disjoint_mut_helpers)]

use vstd::prelude::*;
#[allow(
    unused_imports,
    reason = "only specifications use it, which a build without Verus drops"
)]
use vstd::slice::SliceIndexSpec;

verus! {

// VERUS: no description of `core::slice::GetDisjointMutError` in vstd yet, so the type is named to Verus here.
#[verifier::external_type_specification]
#[allow(dead_code, reason = "only Verus reads the type, and no code reads its field")]
pub struct ExGetDisjointMutError(core::slice::GetDisjointMutError);

// VERUS: no description of `core::slice::GetDisjointMutIndex` in vstd yet, so its documented meaning is assumed here.
#[verifier::external_trait_specification]
#[verifier::external_trait_extension(GetDisjointMutIndexSpec via GetDisjointMutIndexSpecImpl)]
pub trait ExGetDisjointMutIndex: Clone {
    type ExternalTraitSpecificationFor: core::slice::GetDisjointMutIndex;

    /// Whether the index is in bounds for `len` slice elements.
    spec fn spec_is_in_bounds(&self, len: usize) -> bool;

    /// Whether the index overlaps `other`.
    spec fn spec_is_overlapping(&self, other: &Self) -> bool;

    /// Whether the index reaches the element at `position`.
    spec fn spec_contains(&self, position: int) -> bool;
}

// VERUS: no description of `core::slice::GetDisjointMutIndex` in vstd yet, so its documented meaning for `usize` is assumed here.
impl GetDisjointMutIndexSpecImpl for usize {
    open spec fn spec_is_in_bounds(&self, len: usize) -> bool {
        *self < len
    }

    open spec fn spec_is_overlapping(&self, other: &Self) -> bool {
        *self == *other
    }

    open spec fn spec_contains(&self, position: int) -> bool {
        *self == position
    }
}

// VERUS: no description of `<[T]>::get_disjoint_mut` in vstd yet, so its documented behavior is assumed here.
#[allow(unsafe_code, reason = "the standard library's own promise for `get_disjoint_mut`")]
pub assume_specification<
    T,
    I: core::slice::GetDisjointMutIndex + core::slice::SliceIndex<[T]>,
    const N: usize,
>[ <[T]>::get_disjoint_mut::<I, N> ](slice: &mut [T], indices: [I; N]) -> (found: Result<
    [&mut <I as core::slice::SliceIndex<[T]>>::Output; N],
    core::slice::GetDisjointMutError,
>)
    ensures
        final(slice)@.len() == old(slice)@.len(),
        match found {
            Ok(found) => {
                &&& forall|i: int|
                    #![trigger indices@[i]]
                    0 <= i < N ==> indices@[i].spec_is_in_bounds(old(slice).len())
                &&& forall|i: int, j: int|
                    #![trigger indices@[i], indices@[j]]
                    0 <= i < j < N ==> !indices@[j].spec_is_overlapping(&indices@[i])
                &&& forall|i: int|
                    #![trigger found@[i]]
                    0 <= i < N ==> {
                        &&& indices@[i].index_postcondition(&*old(slice), &*found@[i])
                        &&& indices@[i].index_postcondition(&*final(slice), &*final(found@[i]))
                    }
                &&& forall|position: int|
                    #![trigger final(slice)@[position]]
                    0 <= position < old(slice)@.len() && (forall|i: int|
                        #![trigger indices@[i]]
                        0 <= i < N ==> !indices@[i].spec_contains(position))
                        ==> final(slice)@[position] == old(slice)@[position]
            },
            Err(error) => {
                &&& final(slice)@ == old(slice)@
                &&& error == core::slice::GetDisjointMutError::IndexOutOfBounds ==> exists|i: int|
                    #![trigger indices@[i]]
                    0 <= i < N && !indices@[i].spec_is_in_bounds(old(slice).len())
                &&& error == core::slice::GetDisjointMutError::OverlappingIndices ==> exists|
                    i: int,
                    j: int,
                |
                    #![trigger indices@[i], indices@[j]]
                    0 <= i < j < N && indices@[j].spec_is_overlapping(&indices@[i])
            },
        },
;

// VERUS: no description of `<[T; N]>::map` in vstd yet, so its documented behavior is assumed here.
#[allow(unsafe_code, reason = "the standard library's own promise for `map`")]
pub assume_specification<T, const N: usize, F: FnMut(T) -> U, U>[ <[T; N]>::map::<F, U> ](
    array: [T; N],
    f: F,
) -> (mapped: [U; N])
    requires
        forall|i: int| #![trigger array@[i]] 0 <= i < N ==> call_requires(f, (array@[i],)),
    ensures
        forall|i: int|
            #![trigger array@[i]]
            0 <= i < N ==> call_ensures(f, (array@[i],), mapped@[i]),
;

// VERUS: no description of `core::task::Waker` in vstd yet, so the type is named to Verus here.
#[verifier::external_type_specification]
#[verifier::external_body]
#[allow(dead_code, reason = "only Verus reads the type, and no code reads its field")]
pub struct ExWaker(core::task::Waker);

// VERUS: no description of `core::task::Context::waker` in vstd yet, so it is assumed here with no clause.
#[allow(unsafe_code, reason = "the standard library's own promise for `waker`")]
pub assume_specification<'a>[ core::task::Context::<'a>::waker ](
    context: &core::task::Context<'a>,
) -> &'a core::task::Waker
;

// VERUS: no description of `core::task::Waker::will_wake` in vstd yet, so it is assumed here with no clause.
#[allow(unsafe_code, reason = "the standard library's own promise for `will_wake`")]
pub assume_specification[ core::task::Waker::will_wake ](
    waker: &core::task::Waker,
    other: &core::task::Waker,
) -> bool
;

// VERUS: no description of `core::task::Waker::wake` in vstd yet, so it is assumed here with no clause.
#[allow(unsafe_code, reason = "the standard library's own promise for `wake`")]
pub assume_specification[ core::task::Waker::wake ](waker: core::task::Waker)
;

} // verus!
