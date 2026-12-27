// The address spaces of a waiting task that another task is changing, which a logical core can join only once that change has ended.
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::task::Poll;
use vstd::prelude::*;
use wcontainers_address_space::{AddressSpace, AddressSpaceCapability};
use wcontainers_capability_table::CapabilityTable;
use wcontainers_infallible_clone::InfallibleClone;
use wcontainers_infallible_waker::{InfallibleContext, InfallibleWaker};
use wcontainers_machine_owned::CoreIndex;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_standard_library_assumptions::{
    new_vector, swap_remove_vector, try_new_arc, try_push_vector,
};

use crate::kernel_task::has_address_space_at;
use crate::refused_cores::RefusedCores;
use crate::value_drop::drop_value;
use crate::waiting::{ChangeEnd, WaitingCores};

verus! {

/// The address spaces that one task's table owns fractionally, as a predicate of an address space's start and capability.
pub(crate) type PartialAddressSpaces<Capability> = spec_fn(u64, Capability) -> bool;

/// An address space that another task was changing when a logical core had to join it.
struct AwaitedChange<Capability> {
    start: u64,
    capability: Capability,
    end: Arc<ChangeEnd>,
    /// The logical cores that have to join the address space.
    refused_cores: RefusedCores,
    /// Whether the task's table said, since the task was scheduled, that the address space is fractionally owned.
    is_partial: bool,
}

/// The address spaces of one task that other tasks were changing when logical cores had to join them.
pub(crate) struct AwaitedChanges<Capability> {
    changes: Vec<AwaitedChange<Capability>>,
}

impl<Capability: AddressSpaceCapability> AwaitedChanges<Capability> {
    /// Whether the statement holds of each address space that the task's table is said to own fractionally.
    pub(crate) closed spec fn are_partial(
        self,
        is_partial_at: PartialAddressSpaces<Capability>,
    ) -> bool {
        forall|at: int|
            0 <= at < self.changes@.len() && (#[trigger] self.changes@[at]).is_partial
                ==> is_partial_at(self.changes@[at].start, self.changes@[at].capability)
    }

    /// Whether the logical core has to join one of the address spaces.
    pub(crate) closed spec fn has_refused(self, core_index: CoreIndex) -> bool {
        exists|at: int|
            0 <= at < self.changes@.len() && (#[trigger] self.changes@[at]).refused_cores@.contains(
                core_index,
            )
    }

    /// Whether the task's table is said to own the address space fractionally.
    pub(crate) closed spec fn has_partial(self, capability: Capability) -> bool {
        exists|at: int|
            0 <= at < self.changes@.len() && (#[trigger] self.changes@[at]).is_partial
                && self.changes@[at].capability == capability
    }

    /// Shows that the statement holds of an address space that the task's table is said to own fractionally.
    pub(crate) proof fn lemma_partial_is_at_a_start(
        self,
        capability: Capability,
        is_partial_at: PartialAddressSpaces<Capability>,
    )
        requires
            self.are_partial(is_partial_at),
            self.has_partial(capability),
        ensures
            exists|start: u64| #[trigger] is_partial_at(start, capability),
    {
        let at = choose|at: int|
            0 <= at < self.changes@.len() && (#[trigger] self.changes@[at]).is_partial
                && self.changes@[at].capability == capability;
        assert(is_partial_at(self.changes@[at].start, capability));
    }

    /// Returns a fractionally owned address space that the logical core may still have to join, with the end of its change.
    pub(crate) fn find_refusing_address_space(&self, core_index: u64) -> (found: Option<
        (Capability, Arc<ChangeEnd>),
    >)
        ensures
            found matches Some((capability, _)) ==> self.has_partial(capability),
        no_unwind
    {
        let mut at: usize = usize::MIN;
        while at < self.changes.len()
            decreases self.changes@.len() - at,
        {
            let change = &self.changes[at];
            if change.is_partial && change.refused_cores.contains(core_index)
                && change.end.is_awaited() {
                assert(self.changes@[at as int].is_partial);
                return Some((InfallibleClone::clone(&change.capability), change.end.clone()));
            }
            at += 1;
        }
        None
    }

    /// Returns whether the logical core may still have to join the address space.
    pub(crate) fn refuses_join(&self, core_index: u64, capability: &Capability) -> bool
        no_unwind
    {
        let mut at: usize = usize::MIN;
        while at < self.changes.len()
            decreases self.changes@.len() - at,
        {
            let change = &self.changes[at];
            if change.refused_cores.contains(core_index) && change.capability.eq(capability)
                && change.end.is_awaited() {
                return true;
            }
            at += 1;
        }
        false
    }

    /// Returns the end of the change of the address space that the task awaits, or that of one that has ended if it awaits none.
    pub(crate) fn find_change_end(&self, capability: &Capability) -> (found: Option<Arc<ChangeEnd>>)
        no_unwind
    {
        let mut ended = None;
        let mut at: usize = usize::MIN;
        while at < self.changes.len()
            decreases self.changes@.len() - at,
        {
            let change = &self.changes[at];
            if change.capability.eq(capability) {
                if change.end.is_awaited() {
                    return Some(change.end.clone());
                }
                ended = Some(change.end.clone());
            }
            at += 1;
        }
        ended
    }

    /// Checks whether the task's table owns the address space fractionally while a change of it may still be in progress.
    #[allow(
        reviewable::proof_only_argument,
        reason = "what a table says of its task's address spaces is known only to proofs"
    )]
    pub(crate) fn has_fractionally_owned(
        &self,
        capability: &Capability,
        is_partial_at: Ghost<PartialAddressSpaces<Capability>>,
    ) -> (partial: bool)
        requires
            self.are_partial(is_partial_at@),
            forall|start: u64, other: Capability| #[trigger]
                is_partial_at@(start, other) ==> other.machine() == capability.machine(),
        ensures
            partial ==> self.has_partial(*capability),
        no_unwind
    {
        let mut at: usize = usize::MIN;
        while at < self.changes.len()
            invariant
                self.are_partial(is_partial_at@),
                forall|start: u64, other: Capability| #[trigger]
                    is_partial_at@(start, other) ==> other.machine() == capability.machine(),
            decreases self.changes@.len() - at,
        {
            let change = &self.changes[at];
            proof {
                if change.is_partial {
                    assert(self.changes@[at as int].is_partial);
                    assert(is_partial_at@(change.start, change.capability));
                    change.capability.lemma_eq_on_one_machine(capability);
                }
            }
            if change.is_partial && change.capability.eq(capability) && change.end.is_awaited() {
                return true;
            }
            at += 1;
        }
        false
    }

    /// Makes the changes of a task that no logical core was refused, for which nothing is allocated.
    pub(crate) fn none() -> (made: Self)
        ensures
            forall|is_partial_at: PartialAddressSpaces<Capability>| #[trigger]
                made.are_partial(is_partial_at),
            forall|core_index: CoreIndex| !#[trigger] made.has_refused(core_index),
        no_unwind
    {
        AwaitedChanges { changes: new_vector() }
    }

    pub(crate) fn is_empty(&self) -> (empty: bool)
        ensures
            empty ==> forall|is_partial_at: PartialAddressSpaces<Capability>| #[trigger]
                self.are_partial(is_partial_at),
        no_unwind
    {
        self.changes.len() == usize::MIN
    }

    /// Returns whether the logical core may still have to join one of the address spaces.
    pub(crate) fn refuses_core(&self, core_index: u64) -> (refused: bool)
        ensures
            refused ==> self.has_refused(core_index as CoreIndex),
        no_unwind
    {
        let mut at: usize = usize::MIN;
        while at < self.changes.len()
            decreases self.changes@.len() - at,
        {
            let change = &self.changes[at];
            let has_to_join = change.refused_cores.contains(core_index);
            if has_to_join && change.end.is_awaited() {
                assert(self.changes@[at as int].refused_cores@.contains(core_index as CoreIndex));
                return true;
            }
            at += 1;
        }
        false
    }

    /// Adds the logical core to those that have to join the address space, when the task's table is said to own it fractionally.
    #[allow(
        reviewable::proof_only_argument,
        reason = "what a table says of its task's address spaces is known only to proofs"
    )]
    pub(crate) fn refuse(
        &mut self,
        core_index: u64,
        capability: &Capability,
        is_partial_at: Ghost<PartialAddressSpaces<Capability>>,
    ) -> (refused: bool)
        requires
            old(self).are_partial(is_partial_at@),
            forall|start: u64, other: Capability| #[trigger]
                is_partial_at@(start, other) ==> other.machine() == capability.machine(),
        ensures
            final(self).are_partial(is_partial_at@),
            forall|other: Capability|
                old(self).has_partial(other) ==> #[trigger] final(self).has_partial(other),
            refused ==> exists|start: u64| #[trigger] is_partial_at@(start, *capability),
        no_unwind
    {
        let mut at: usize = usize::MIN;
        while at < self.changes.len()
            invariant
                *self == *old(self),
                self.are_partial(is_partial_at@),
                forall|start: u64, other: Capability| #[trigger]
                    is_partial_at@(start, other) ==> other.machine() == capability.machine(),
            decreases self.changes@.len() - at,
        {
            let change = &self.changes[at];
            proof {
                if change.is_partial {
                    assert(is_partial_at@(change.start, change.capability));
                    change.capability.lemma_eq_on_one_machine(capability);
                }
            }
            let is_partial = change.is_partial;
            if is_partial && change.capability.eq(capability) && change.end.is_awaited() {
                let ghost before = self.changes@;
                self.changes[at].refused_cores.add(core_index);
                proof {
                    assert(is_partial_at@(before[at as int].start, *capability));
                    assert forall|other: int|
                        0 <= other < self.changes@.len() && (
                        #[trigger] self.changes@[other]).is_partial implies is_partial_at@(
                        self.changes@[other].start,
                        self.changes@[other].capability,
                    ) by {
                        assert(before[other].is_partial);
                    }
                    assert forall|other: Capability|
                        old(self).has_partial(other) implies #[trigger] self.has_partial(other) by {
                        let had = choose|had: int|
                            0 <= had < before.len() && (#[trigger] before[had]).is_partial
                                && before[had].capability == other;
                        assert(self.changes@[had].is_partial && self.changes@[had].capability
                            == other);
                    }
                }
                return true;
            }
            at += 1;
        }
        false
    }

    /// Updates the awaited change of the address space at the start, and removes the change of another address space there.
    #[allow(
        reviewable::proof_only_argument,
        reason = "what a table says of its task's address spaces is known only to proofs"
    )]
    fn renew_change(
        &mut self,
        start: u64,
        capability: &Capability,
        is_partial_at: Ghost<PartialAddressSpaces<Capability>>,
    ) -> (renewed: bool)
        requires
            old(self).are_partial(is_partial_at@),
            is_partial_at@(start, *capability),
        ensures
            final(self).are_partial(is_partial_at@),
        no_unwind
    {
        let mut at: usize = usize::MIN;
        while at < self.changes.len()
            invariant
                self.are_partial(is_partial_at@),
                is_partial_at@(start, *capability),
            decreases self.changes@.len() - at,
        {
            let ghost before = self.changes@;
            if self.changes[at].start != start {
                at += 1;
                continue;
            }
            if self.changes[at].end.is_awaited() && self.changes[at].capability.eq(capability) {
                self.changes[at].capability = InfallibleClone::clone(capability);
                self.changes[at].is_partial = true;
                proof {
                    assert forall|other: int|
                        0 <= other < self.changes@.len() && (
                        #[trigger] self.changes@[other]).is_partial implies is_partial_at@(
                        self.changes@[other].start,
                        self.changes@[other].capability,
                    ) by {
                        if other != at {
                            assert(self.changes@[other] == before[other]);
                        }
                    }
                }
                return true;
            }
            let _ = swap_remove_vector(&mut self.changes, at);
            proof {
                assert forall|other: int|
                    0 <= other < self.changes@.len() && (
                    #[trigger] self.changes@[other]).is_partial implies is_partial_at@(
                    self.changes@[other].start,
                    self.changes@[other].capability,
                ) by {
                    let was = if other == at {
                        before.len() - 1
                    } else {
                        other
                    };
                    assert(self.changes@[other] == before[was]);
                }
            }
        }
        false
    }

    /// Keeps only the changes that may still be in progress of address spaces that the scheduled task's table has.
    ///
    /// It also forgets which address spaces the table owned fractionally, because the table may have changed since.
    pub(crate) fn keep_changes_of_table<
        Memory: wcontainers_memory::Memory,
        Tables: MemoryCapabilityTable<Memory>,
    >(&mut self, table: &Tables) where
        Tables::AddressSpace: AddressSpace<Memory, AddressSpaceCapability = Capability>,

        ensures
            forall|is_partial_at: PartialAddressSpaces<Capability>| #[trigger]
                final(self).are_partial(is_partial_at),
        no_unwind
    {
        let mut at: usize = usize::MIN;
        while at < self.changes.len()
            invariant
                at <= self.changes@.len(),
                forall|earlier: int|
                    0 <= earlier < at ==> !(#[trigger] self.changes@[earlier]).is_partial,
            decreases self.changes@.len() - at,
        {
            let ghost before = self.changes@;
            let change = &self.changes[at];
            let has_address_space = has_address_space_at::<Memory, _>(
                table,
                change.start,
                &change.capability,
            );
            if has_address_space && change.end.is_awaited() {
                self.changes[at].is_partial = false;
                proof {
                    assert forall|earlier: int| 0 <= earlier < at + 1 implies !(
                    #[trigger] self.changes@[earlier]).is_partial by {
                        if earlier < at {
                            assert(self.changes@[earlier] == before[earlier]);
                        }
                    }
                }
                at += 1;
            } else {
                let _ = swap_remove_vector(&mut self.changes, at);
                proof {
                    assert forall|earlier: int| 0 <= earlier < at implies !(
                    #[trigger] self.changes@[earlier]).is_partial by {
                        assert(self.changes@[earlier] == before[earlier]);
                    }
                }
            }
        }
    }

    /// Gives the table a waker that wakes every waiting logical core once the refused change of the address space at the start has ended.
    #[allow(
        reviewable::proof_only_argument,
        reason = "what a table says of its task's address spaces is known only to proofs"
    )]
    pub(crate) fn await_end_of_change<
        Memory: wcontainers_memory::Memory,
        Tables: MemoryCapabilityTable<Memory>,
    >(
        &mut self,
        table: &Tables,
        start: u64,
        cores: &Arc<WaitingCores>,
        is_partial_at: Ghost<PartialAddressSpaces<Capability>>,
    ) where Tables::AddressSpace: AddressSpace<Memory, AddressSpaceCapability = Capability>
        requires
            table.configs().contains_key(start),
            table.state().contains_key(start) ==> is_partial_at@(start, table.state().index(start)),
            old(self).are_partial(is_partial_at@),
        ensures
            final(self).are_partial(is_partial_at@),
        no_unwind
    {
        let capability = match table.get(&start) {
            Some(capability) => capability,
            None => return,
        };
        if self.renew_change(start, capability, is_partial_at) {
            // The table still has the waker that it was given for this change.
            return;
        }
        // The change is awaited before the table has the waker, so one that ends in between is known to have ended.

        let end = match try_new_arc(ChangeEnd::new(cores.clone())) {
            Ok(end) => end,
            Err(_) => return,
        };
        let waker = InfallibleWaker::from(end.clone());
        let mut context = InfallibleContext::from_waker(&waker);
        let changeable = table.poll_changeable(&start, &mut context);
        drop_value(waker);
        if let Poll::Ready(()) = changeable {
            return;
        }
        // No clause of the interface says when a wait ends, so this is the algorithm's own statement.

        assert(changeable is Pending);
        let ghost before = self.changes@;
        let _ = try_push_vector(
            &mut self.changes,
            AwaitedChange {
                start,
                capability: InfallibleClone::clone(capability),
                end,
                refused_cores: RefusedCores::none(),
                is_partial: true,
            },
        );
        proof {
            assert forall|other: int|
                0 <= other < self.changes@.len() && (
                #[trigger] self.changes@[other]).is_partial implies is_partial_at@(
                self.changes@[other].start,
                self.changes@[other].capability,
            ) by {
                if other < before.len() {
                    assert(self.changes@[other] == before[other]);
                }
            }
        }
    }
}

} // verus!
