//! The views, clones, equalities and accessors of the interface's types: `MemoryDelta`, `ExecutionState`,
//! `ExecutionStateExpectation` and `MemorySnapshot`.

use alloc::borrow::Cow;
use alloc::vec::Vec;

use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::cmp::PartialEqSpec;

use crate::{
    Assignment, ExecutionState, ExecutionStateExpectation, MemoryDelta, MemorySnapshot,
    ProcessorArchitecture, memory_diff,
};
#[cfg(verus_keep_ghost)]
use crate::{MemorySink, apply_all, assignments, memory_of, receives};

verus! {

impl<Architecture: ProcessorArchitecture> View for MemoryDelta<'_, Architecture> {
    type V = Assignment<Architecture::PagePermission>;

    /// The change as the specification reads it.
    open spec fn view(&self) -> Assignment<Architecture::PagePermission> {
        match self {
            MemoryDelta::PermissionAssignment { addresses, permission } =>
                Assignment::PermissionAssignment { addresses: *addresses, permission: *permission },
            MemoryDelta::ValueAssignment { start, bytes } => Assignment::ValueAssignment { start: *start, bytes: bytes@ },
        }
    }
}

// VERUS: no specification of a derived `Clone`, so it is written out as derived.
impl<Architecture: ProcessorArchitecture> Clone for ExecutionState<'_, Architecture> {
    fn clone(&self) -> (cloned: Self)
        ensures
            cloned.processor == self.processor,
            memory_of(cloned.memory_mutations@) == memory_of(self.memory_mutations@),
    {
        let cloned = ExecutionState {
            processor: self.processor.clone(),
            memory_mutations: self.memory_mutations.clone(),
        };
        proof {
            Architecture::clone_is_identity();
            assert(vstd::pervasive::cloned(self.processor, cloned.processor));
            assert(assignments(cloned.memory_mutations@) =~= assignments(self.memory_mutations@));
        }
        cloned
    }
}

// VERUS: no specification of a derived `Clone`, so it is written out as derived.
impl<Architecture: ProcessorArchitecture> Clone for MemoryDelta<'_, Architecture> {
    fn clone(&self) -> (cloned: Self)
        ensures
            cloned@ == self@,
    {
        match self {
            Self::PermissionAssignment {
                addresses,
                permission,
            } => Self::PermissionAssignment {
                addresses: addresses.start..addresses.end,
                permission: *permission,
            },
            Self::ValueAssignment { start, bytes } => Self::ValueAssignment {
                start: *start,
                // VERUS: no `Cow::clone`, so its two cases are written out.
                bytes: match bytes {
                    Cow::Borrowed(borrowed) => Cow::Borrowed(*borrowed),
                    Cow::Owned(owned) => Cow::Owned(owned.clone()),
                },
            },
        }
    }
}

impl<Architecture: ProcessorArchitecture> MemoryDelta<'_, Architecture> {
    pub fn into_owned(self) -> (owned: MemoryDelta<'static, Architecture>)
        ensures
            owned@ == self@,
    {
        match self {
            Self::PermissionAssignment {
                addresses,
                permission,
            } => MemoryDelta::PermissionAssignment {
                addresses,
                permission,
            },
            Self::ValueAssignment { start, bytes } => MemoryDelta::ValueAssignment {
                start,
                // VERUS: no `Cow::into_owned`, so its two cases are written out.
                bytes: Cow::Owned(match bytes {
                    Cow::Borrowed(borrowed) => memory_diff::bytes_to_vec(borrowed),
                    Cow::Owned(owned) => owned,
                }),
            },
        }
    }
}

#[cfg(verus_keep_ghost)]
impl<Architecture: ProcessorArchitecture> vstd::std_specs::cmp::PartialEqSpecImpl for MemorySnapshot<'_, '_, Architecture> {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    /// The same byte and permission at every address.
    open spec fn eq_spec(&self, other: &Self) -> bool {
        memory_of(self.mutations@) == memory_of(other.mutations@)
    }
}

/// Two snapshots are equal when they hold the same memory, regardless of the order of mutations.
impl<Architecture: ProcessorArchitecture> PartialEq for MemorySnapshot<'_, '_, Architecture> {
    fn eq(&self, other: &Self) -> bool {
        // VERUS: no closure that captures a mutable reference, so the mutations are collected and counted.
        let mut mutations = Vec::new();
        let ghost none = mutations;
        self.diff(other, &mut mutations);
        proof {
            // A diff that sends nothing leaves the memory as it was.
            if mutations@.len() == 0 {
                let changes = choose|changes: Seq<Assignment<Architecture::PagePermission>>|
                    #![trigger apply_all(memory_of(self.mutations@), changes)] receives(none, mutations, changes)
                    && apply_all(memory_of(self.mutations@), changes) == memory_of(other.mutations@);
                assert(mutations.applied_to(memory_of(self.mutations@)) == apply_all(none.applied_to(memory_of(self.mutations@)), changes));
            }
        }
        mutations.is_empty()
    }
}

impl<Architecture: ProcessorArchitecture> Eq for MemorySnapshot<'_, '_, Architecture> {}

#[cfg(verus_keep_ghost)]
impl<Architecture: ProcessorArchitecture> vstd::std_specs::cmp::PartialEqSpecImpl for ExecutionState<'_, Architecture> {
    open spec fn obeys_eq_spec() -> bool {
        <Architecture::ProcessorState as vstd::std_specs::cmp::PartialEqSpec>::obeys_eq_spec()
    }

    /// The processors are `==` and the memory is the same at every address.
    open spec fn eq_spec(&self, other: &Self) -> bool {
        self.processor.eq_spec(&other.processor) && memory_of(self.memory_mutations@) == memory_of(other.memory_mutations@)
    }
}

/// Two states are equal when they hold the same processor and the same memory.
impl<Architecture: ProcessorArchitecture> PartialEq for ExecutionState<'_, Architecture> {
    fn eq(&self, other: &Self) -> bool {
        self.processor == other.processor && self.memory() == other.memory()
    }
}

impl<Architecture: ProcessorArchitecture> Eq for ExecutionState<'_, Architecture> {}

impl<'memory, Architecture: ProcessorArchitecture> ExecutionState<'memory, Architecture> {
    /// Returns the memory of this state.
    pub fn memory(&self) -> (memory: MemorySnapshot<'_, 'memory, Architecture>)
        ensures
            memory.mutations@ == self.memory_mutations@,
    {
        MemorySnapshot {
            mutations: &self.memory_mutations,
        }
    }

    /// Returns whether this observed state has the memory and every processor value the expectation holds.
    pub fn meets_expectations(
        &self,
        expectation: &ExecutionStateExpectation<'_, Architecture>,
    ) -> (meets: bool)
        ensures
            meets == (memory_of(self.memory_mutations@) == memory_of(expectation.memory_mutations@)
                && Architecture::meets(self.processor, expectation.processor)),
    {
        self.memory() == expectation.memory()
            && Architecture::meets_expectations(&self.processor, &expectation.processor)
    }
}

#[cfg(verus_keep_ghost)]
impl<Architecture: ProcessorArchitecture> vstd::std_specs::cmp::PartialEqSpecImpl for ExecutionStateExpectation<'_, Architecture> {
    open spec fn obeys_eq_spec() -> bool {
        <Architecture::ProcessorStateExpectation as vstd::std_specs::cmp::PartialEqSpec>::obeys_eq_spec()
    }

    /// The processor expectations are `==` and the memory is the same at every address.
    open spec fn eq_spec(&self, other: &Self) -> bool {
        self.processor.eq_spec(&other.processor) && memory_of(self.memory_mutations@) == memory_of(other.memory_mutations@)
    }
}

/// Two expectations are equal when they hold the same processor expectation and the same memory.
impl<Architecture: ProcessorArchitecture> PartialEq
    for ExecutionStateExpectation<'_, Architecture>
{
    fn eq(&self, other: &Self) -> bool {
        self.processor == other.processor && self.memory() == other.memory()
    }
}

impl<Architecture: ProcessorArchitecture> Eq for ExecutionStateExpectation<'_, Architecture> {}

impl<'memory, Architecture: ProcessorArchitecture>
    ExecutionStateExpectation<'memory, Architecture>
{
    /// Returns the memory this expectation holds.
    pub fn memory(&self) -> (memory: MemorySnapshot<'_, 'memory, Architecture>)
        ensures
            memory.mutations@ == self.memory_mutations@,
    {
        MemorySnapshot {
            mutations: &self.memory_mutations,
        }
    }
}

} // verus!
