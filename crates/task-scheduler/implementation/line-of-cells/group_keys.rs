// What keeps every task of a group of waiting ones from running, so that a logical core which can run none of them passes them all at once.
use alloc::sync::Arc;
use vstd::prelude::*;
use wcontainers_address_space::AddressSpaceCapability;
use wcontainers_machine_owned::{MachineIdentifier, MachineOwned as _};

use crate::refused_cores::RefusedCores;
use crate::waiting::ChangeEnd;

verus! {

/// An address space that tasks own fractionally, and that another task was changing.
pub(crate) struct ChangingAddressSpace<Capability> {
    pub(crate) capability: Capability,
    /// The end of the change, as the last task of the group awaits it.
    pub(crate) end: Arc<ChangeEnd>,
    /// The logical cores that have to join the address space.
    pub(crate) refused_cores: RefusedCores,
}

impl<Capability> ChangingAddressSpace<Capability> {
    /// Returns whether the logical core may still have to join the address space.
    pub(crate) fn refuses_core(&self, core_index: u64) -> bool
        no_unwind
    {
        self.refused_cores.contains(core_index) && self.end.is_awaited()
    }
}

/// The access turn and the address space, common to all tasks of a group, for which the tasks wait.
pub(crate) struct GroupKey<Capability> {
    /// The index of an access turn that each task of the group needs.
    pub(crate) turn: Option<u64>,
    /// An address space that each task of the group owns fractionally.
    pub(crate) address_space: Option<ChangingAddressSpace<Capability>>,
}

impl<Capability: AddressSpaceCapability> GroupKey<Capability> {
    pub(crate) open spec fn is_of_machine(self, machine: MachineIdentifier) -> bool {
        self.address_space matches Some(address_space) ==> address_space.capability.machine()
            == machine
    }

    /// Whether what all tasks of a group with this key have in common includes the other key.
    pub(crate) open spec fn includes(self, other: Self) -> bool {
        &&& other.turn is Some ==> self.turn == other.turn
        &&& other.address_space matches Some(address_space) ==> (self.address_space matches Some(
            own,
        ) && own.capability == address_space.capability)
    }

    /// Checks whether each group with this key has what the other key says too.
    #[allow(reviewable::proof_only_argument, reason = "the identity of a machine exists only in proofs")]
    pub(crate) fn check_includes(
        &self,
        other: &Self,
        machine: Ghost<MachineIdentifier>,
    ) -> (included: bool)
        requires
            self.is_of_machine(machine@),
            other.is_of_machine(machine@),
        ensures
            included ==> self.includes(*other),
        no_unwind
    {
        let has_turn = match (&self.turn, &other.turn) {
            (_, None) => true,
            (Some(own), Some(turn)) => *own == *turn,
            (None, Some(_)) => false,
        };
        let has_address_space = match (&self.address_space, &other.address_space) {
            (_, None) => true,
            (Some(own), Some(address_space)) => {
                proof {
                    own.capability.lemma_eq_on_one_machine(&address_space.capability);
                }
                own.capability.eq(&address_space.capability)
            },
            (None, Some(_)) => false,
        };
        has_turn && has_address_space
    }
}

/// Returns whether the logical core may still have to join the address space of the key.
pub(crate) fn has_key_that_refuses_core<Capability>(
    key: &Option<GroupKey<Capability>>,
    core_index: u64,
) -> bool
    no_unwind
{
    match key {
        Some(GroupKey { address_space: Some(address_space), .. }) => address_space.refuses_core(
            core_index,
        ),
        _ => false,
    }
}

} // verus!
