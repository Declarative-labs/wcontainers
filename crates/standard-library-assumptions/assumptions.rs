#![no_std]
#![allow(
    reviewable::code_not_verified,
    reason = "every item of this file is a statement about the standard library that is assumed"
)]
// TODO: remove this feature once vstd describes `<[T]>::get_disjoint_mut` itself, which ends the need to name the
// unstable trait `core::slice::GetDisjointMutIndex` here.
#![feature(get_disjoint_mut_helpers)]
// TODO: remove this feature once the standard library makes `Box::try_new_uninit` and `Arc::try_new` stable (`AllocError`
// is stable since 1.100.0), which ends the need for the unstable allocator extension here; until then the pinned stable
// compiler accepts it only through `RUSTC_BOOTSTRAP` in .cargo/config.toml.
#![feature(allocator_ext)]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

use alloc::boxed::Box;
use alloc::collections::TryReserveError;
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::alloc::AllocError;

use vstd::atomic_ghost::{AtomicBool, AtomicInvariantPredicate, AtomicU64};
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
#[verifier::assume_external_impl]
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
// It returns every failure: https://github.com/rust-lang/rust/blob/1.100.1/library/core/src/slice/mod.rs#L5229-L5240 and
// https://github.com/rust-lang/rust/blob/1.100.1/library/core/src/slice/mod.rs#L5705-L5722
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
    no_unwind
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

// VERUS: no description of `core::alloc::AllocError` in vstd yet, so the type is named to Verus here.
#[verifier::external_type_specification]
#[allow(dead_code, reason = "only Verus reads the type, and no code reads its field")]
pub struct ExAllocError(AllocError);

// VERUS: no description of `serde::Serialize` in vstd, so the trait is named to Verus here.
#[verifier::external_trait_specification]
pub trait ExSerialize {
    type ExternalTraitSpecificationFor: serde_core::Serialize;
}

// VERUS: no description of `serde::Deserialize` in vstd, so the trait is named to Verus here.
#[verifier::external_trait_specification]
pub trait ExDeserialize<'de>: Sized {
    type ExternalTraitSpecificationFor: serde_core::Deserialize<'de>;
}

// VERUS: no description of `serde::de::DeserializeOwned` in vstd, so the trait is named to Verus here.
#[verifier::external_trait_specification]
pub trait ExDeserializeOwned: for <'de>serde_core::Deserialize<'de> {
    type ExternalTraitSpecificationFor: serde_core::de::DeserializeOwned;
}

// TODO: remove once vstd describes `Vec::new` as never unwinding.
// It allocates nothing: https://github.com/rust-lang/rust/blob/1.100.1/library/alloc/src/vec/mod.rs#L470-L472
#[verifier::external_body]
pub fn new_vector<T>() -> (made: Vec<T>)
    ensures
        made@ == Seq::<T>::empty(),
    no_unwind
{
    Vec::new()
}

// TODO: remove once vstd describes the capacity of a `Vec`.
/// How many elements the vector holds before it must allocate again.
pub uninterp spec fn vector_capacity<T>(vector: Vec<T>) -> nat;

// TODO: remove once vstd describes `Vec::pop` as never unwinding.
// It only reads the last element: https://github.com/rust-lang/rust/blob/1.100.1/library/alloc/src/vec/mod.rs#L2816-L2827
#[verifier::external_body]
pub fn pop_vector<T>(vector: &mut Vec<T>) -> (value: Option<T>)
    ensures
        old(vector)@.len() > 0 ==> value == Some(old(vector)@[old(vector)@.len() - 1])
            && final(vector)@ == old(vector)@[..old(vector)@.len() - 1],
        old(vector)@.len() == 0 ==> value == None::<T> && final(vector)@ == old(vector)@,
    no_unwind
{
    vector.pop()
}

// TODO: remove once vstd describes `Vec::swap_remove` as never unwinding below the length.
// It panics only at or past the length: https://github.com/rust-lang/rust/blob/1.100.1/library/alloc/src/vec/mod.rs#L2184-L2187
#[verifier::external_body]
pub fn swap_remove_vector<T>(vector: &mut Vec<T>, index: usize) -> (element: T)
    requires
        index < old(vector).len(),
    ensures
        element == old(vector)[index as int],
        final(vector)@ == old(vector)@.update(index as int, old(vector)@.last()).drop_last(),
    no_unwind
{
    vector.swap_remove(index)
}

// TODO: remove once vstd describes `Vec::remove` as never unwinding below the length.
// It panics only at or past the length: https://github.com/rust-lang/rust/blob/1.100.1/library/alloc/src/vec/mod.rs#L2322-L2335 and
// https://github.com/rust-lang/rust/blob/1.100.1/library/alloc/src/vec/mod.rs#L2358-L2379
#[verifier::external_body]
pub fn remove_vector<T>(vector: &mut Vec<T>, index: usize) -> (element: T)
    requires
        index < old(vector).len(),
    ensures
        element == old(vector)[index as int],
        final(vector)@ == old(vector)@.remove(index as int),
    no_unwind
{
    vector.remove(index)
}

// TODO: remove once vstd describes `Vec::insert` below the capacity as never unwinding.
// It panics only past the length, and grows only at the capacity: https://github.com/rust-lang/rust/blob/1.100.1/library/alloc/src/vec/mod.rs#L2257-L2290
#[verifier::external_body]
pub fn insert_within_capacity_vector<T>(vector: &mut Vec<T>, index: usize, element: T)
    requires
        index <= old(vector)@.len() < vector_capacity(*old(vector)),
    ensures
        final(vector)@ == old(vector)@.insert(index as int, element),
        vector_capacity(*final(vector)) == vector_capacity(*old(vector)),
    no_unwind
{
    vector.insert(index, element)
}

// TODO: remove once vstd describes `core::array::from_fn` for a `Copy` value as never unwinding.
// It calls the closure once for each index: https://github.com/rust-lang/rust/blob/1.100.1/library/core/src/array/mod.rs#L109-L114
#[verifier::external_body]
pub fn fill_array<T: Copy, const N: usize>(value: T) -> (filled: [T; N])
    ensures
        forall|index: int| 0 <= index < N ==> #[trigger] filled@[index] == value,
    no_unwind
{
    core::array::from_fn(|_| value)
}

// TODO: remove once vstd describes `<[T]>::copy_from_slice` of equal lengths as never unwinding.
// It panics only when the lengths differ: https://github.com/rust-lang/rust/blob/1.100.1/library/core/src/slice/mod.rs#L4337-L4343 and
// https://github.com/rust-lang/rust/blob/1.100.1/library/core/src/slice/mod.rs#L5580-L5605
#[verifier::external_body]
pub fn copy_byte_slice(destination: &mut [u8], source: &[u8])
    requires
        old(destination)@.len() == source@.len(),
    ensures
        final(destination)@ == source@,
    no_unwind
{
    destination.copy_from_slice(source)
}

// TODO: remove once vstd describes `Vec::try_reserve` as never unwinding.
// It returns every failure and then holds `additional` more: https://github.com/rust-lang/rust/blob/1.100.1/library/alloc/src/raw_vec/mod.rs#L708-L725
#[verifier::external_body]
pub fn try_reserve_vector<T>(vector: &mut Vec<T>, additional: usize) -> (reserved: Result<
    (),
    TryReserveError,
>)
    ensures
        final(vector)@ == old(vector)@,
        reserved is Ok ==> vector_capacity(*final(vector)) >= final(vector)@.len() + additional,
    no_unwind
{
    vector.try_reserve(additional)
}

// https://doc.rust-lang.org/alloc/vec/struct.Vec.html#method.push
const ELEMENTS_IN_ONE_PUSH: usize = 1;

// TODO: remove once vstd describes a fallible push that never unwinds.
// After `try_reserve` succeeds, `push` does not grow: https://github.com/rust-lang/rust/blob/1.100.1/library/alloc/src/vec/mod.rs#L994-L1000
#[verifier::external_body]
pub fn try_push_vector<T>(vector: &mut Vec<T>, value: T) -> (pushed: Result<
    (),
    (TryReserveError, T),
>)
    ensures
        match pushed {
            Ok(()) => final(vector)@ == old(vector)@.push(value),
            Err((_, returned)) => returned == value && final(vector)@ == old(vector)@,
        },
    no_unwind
{
    match vector.try_reserve(ELEMENTS_IN_ONE_PUSH) {
        Ok(()) => {
            vector.push(value);
            Ok(())
        },
        Err(error) => Err((error, value)),
    }
}

// TODO: remove once vstd describes a fallible resize that never unwinds.
// After `try_reserve` succeeds, `resize` does not grow and copies a byte with no call:
// https://github.com/rust-lang/rust/blob/1.100.1/library/alloc/src/vec/mod.rs#L3674-L3675
#[verifier::external_body]
pub fn try_resize_byte_vector(vector: &mut Vec<u8>, length: usize, value: u8) -> (resized: Result<
    (),
    TryReserveError,
>)
    requires
        old(vector)@.len() <= length,
    ensures
        match resized {
            Ok(()) => final(vector)@ == old(vector)@ + Seq::new(
                (length - old(vector)@.len()) as nat,
                |index: int| value,
            ),
            Err(_) => final(vector)@ == old(vector)@,
        },
    no_unwind
{
    let additional = length - vector.len();
    vector.try_reserve(additional)?;
    vector.resize(length, value);
    Ok(())
}

// TODO: remove once vstd describes `Box::try_new_uninit` and `Box::write`.
// The allocation returns its failure: https://github.com/rust-lang/rust/blob/1.100.1/library/alloc/src/boxed.rs#L416-L418 and
// https://github.com/rust-lang/rust/blob/1.100.1/library/alloc/src/boxed.rs#L547-L556
// and `write` only moves the value in: https://github.com/rust-lang/rust/blob/1.100.1/library/alloc/src/boxed.rs#L1276-L1282
#[verifier::external_body]
pub fn try_new_box<T>(value: T) -> (made: Result<Box<T>, (AllocError, T)>)
    ensures
        match made {
            Ok(boxed) => *boxed == value,
            Err((_, returned)) => returned == value,
        },
    no_unwind
{
    match Box::try_new_uninit() {
        Ok(uninit) => Ok(Box::write(uninit, value)),
        Err(error) => Err((error, value)),
    }
}

#[allow(
    reviewable::proof_only_argument,
    reason = "it wraps `AtomicBool::new` of `vstd::atomic_ghost`, which takes these two arguments"
)]
// TODO: remove once vstd describes `AtomicBool::new` of `vstd::atomic_ghost` as never unwinding.
// It only reinterprets the value: https://github.com/rust-lang/rust/blob/1.100.1/library/core/src/sync/atomic.rs#L555-L559
// and https://github.com/verus-lang/verus/blob/8cf39addb58a5914106526213deaec0853052174/source/vstd/atomic_ghost.rs#L72-L88
#[verifier::external_body]
pub fn new_ghost_atomic_bool<K, G, Pred: AtomicInvariantPredicate<K, bool, G>>(
    Ghost(constant): Ghost<K>,
    value: bool,
    Tracked(ghost_value): Tracked<G>,
) -> (made: AtomicBool<K, G, Pred>)
    requires
        Pred::atomic_inv(constant, value, ghost_value),
    ensures
        made.well_formed() && made.constant() == constant,
    no_unwind
{
    AtomicBool::new(Ghost(constant), value, Tracked(ghost_value))
}

// TODO: remove once vstd describes `Arc::try_new`.
// It returns the allocation's failure after dropping the atomic: https://github.com/rust-lang/rust/blob/1.100.1/library/alloc/src/sync.rs#L612-L622
// whose drop runs no code: https://github.com/verus-lang/verus/blob/8cf39addb58a5914106526213deaec0853052174/source/vstd/atomic_ghost.rs#L47-L54
#[verifier::external_body]
pub fn try_new_arc_ghost_atomic_bool<K, G, Pred>(atomic: AtomicBool<K, G, Pred>) -> (made: Result<
    Arc<AtomicBool<K, G, Pred>>,
    AllocError,
>)
    ensures
        made matches Ok(shared) ==> *shared == atomic,
    no_unwind
{
    Arc::try_new(atomic)
}

#[allow(
    reviewable::proof_only_argument,
    reason = "it wraps `AtomicU64::new` of `vstd::atomic_ghost`, which takes these two arguments"
)]
// TODO: remove once vstd describes `AtomicU64::new` of `vstd::atomic_ghost` as never unwinding.
// It only reinterprets the value: https://github.com/rust-lang/rust/blob/1.100.1/library/core/src/sync/atomic.rs#L2882-L2886
// and https://github.com/verus-lang/verus/blob/8cf39addb58a5914106526213deaec0853052174/source/vstd/atomic_ghost.rs#L72-L88
#[verifier::external_body]
pub fn new_ghost_atomic_u64<K, G, Pred: AtomicInvariantPredicate<K, u64, G>>(
    Ghost(constant): Ghost<K>,
    value: u64,
    Tracked(ghost_value): Tracked<G>,
) -> (made: AtomicU64<K, G, Pred>)
    requires
        Pred::atomic_inv(constant, value, ghost_value),
    ensures
        made.well_formed() && made.constant() == constant,
    no_unwind
{
    AtomicU64::new(Ghost(constant), value, Tracked(ghost_value))
}

// TODO: remove once vstd describes `Arc::try_new`; `Arc::new` is never assumed, because it hides the allocation's failure in a panic.
// It returns the allocation's failure: https://github.com/rust-lang/rust/blob/1.100.1/library/alloc/src/sync.rs#L612-L622
// It drops the value it was given when it fails, so a caller gives it only a value whose drop never unwinds.
#[verifier::external_body]
pub fn try_new_arc<T>(value: T) -> (made: Result<Arc<T>, AllocError>)
    ensures
        made matches Ok(common) ==> *common == value,
    no_unwind
{
    Arc::try_new(value)
}

// TODO: remove each statement from here on once vstd has it.
// It divides by a constant: https://github.com/rust-lang/rust/blob/1.100.1/library/core/src/time.rs#L381-L389
#[allow(unsafe_code, reason = "the standard library's own promise for `from_nanos`")]
pub assume_specification[ core::time::Duration::from_nanos ](
    nanoseconds: u64,
) -> core::time::Duration
    no_unwind
;

// VERUS: no `Thread` in vstd yet, so the type is named to Verus here.
#[cfg(all(feature = "std", any(target_os = "linux", target_vendor = "apple")))]
#[verifier::external_type_specification]
#[verifier::external_body]
#[allow(dead_code, reason = "only Verus reads the type, and no code reads its field")]
pub struct ExThread(std::thread::Thread);

// It ends the process in place of a panic: https://github.com/rust-lang/rust/blob/1.100.1/library/std/src/thread/functions.rs#L599-L607
#[cfg(all(feature = "std", any(target_os = "linux", target_vendor = "apple")))]
#[allow(unsafe_code, reason = "the standard library's own promise for `park_timeout`")]
pub assume_specification[ std::thread::park_timeout ](longest: core::time::Duration)
    no_unwind
;

// It changes one atomic and wakes the thread: https://github.com/rust-lang/rust/blob/1.100.1/library/std/src/sys/sync/thread_parking/futex.rs#L89-L99 and
// https://github.com/rust-lang/rust/blob/1.100.1/library/std/src/sys/sync/thread_parking/darwin.rs#L111-L118
#[cfg(all(feature = "std", any(target_os = "linux", target_vendor = "apple")))]
#[allow(unsafe_code, reason = "the standard library's own promise for `unpark`")]
pub assume_specification[ std::thread::Thread::unpark ](thread: &std::thread::Thread)
    no_unwind
;

} // verus!
