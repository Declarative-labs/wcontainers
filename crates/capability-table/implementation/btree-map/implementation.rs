//! Address space capabilities under `u64` identifiers in a B-tree map, which grows only when memory allows.
#![no_std]

extern crate alloc;

pub mod map;

use core::marker::PhantomData;
use core::task::{Context, Poll};

use thiserror::Error;
use vstd::invariant::OpenInvariantCredit;
use vstd::prelude::*;
use wcontainers_address_space::AddressSpaceCapability;
use wcontainers_capability_table::{
    AnotherTableChangesConfig, CapabilityConfig, CapabilityConfigFraction, CapabilityConfigLoc,
    CapabilityTable, Change, CreateError, DuplicateFromError, DuplicateWithinError,
};

use crate::map::BTreeMap;

verus! {

/// Address space capabilities under their identifiers, in a B-tree map.
pub struct BTreeMapTable<Capability: AddressSpaceCapability + CapabilityConfig<Capability>> {
    capabilities: BTreeMap<Capability>,
    #[allow(dead_code, reason = "only Verus reads the laws")]
    laws: CapabilityLaws<Capability>,
}

// VERUS: no mutable borrow of a field of a type with a type invariant, so the laws are held in a field of their own.
struct CapabilityLaws<Capability: AddressSpaceCapability + CapabilityConfig<Capability>> {
    capability: PhantomData<Capability>,
}

impl<Capability: AddressSpaceCapability + CapabilityConfig<Capability>> CapabilityLaws<Capability> {
    #[verifier::type_invariant]
    spec fn describes_itself(self) -> bool {
        forall|capability: Capability| #[trigger] capability.describes(capability)
    }
}

/// Why a capability could not be placed under its identifier.
#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum CreateFailure {
    #[error("no memory is left for the table to place the capability")]
    OutOfMemory,
}

/// Why a capability could not be copied under a new identifier of the same table.
#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum DuplicateWithinFailure {
    #[error("no memory is left for the table to place the copy")]
    OutOfMemory,
}

/// Why a capability of another table could not be copied under a new identifier.
#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum DuplicateFromFailure {
    #[error("no memory is left for the table to place the copy from the other table")]
    OutOfMemory,
}

impl<Capability: AddressSpaceCapability + CapabilityConfig<Capability>> CapabilityTable<
    u64,
    Capability,
    Capability,
    CreateFailure,
    DuplicateWithinFailure,
    DuplicateFromFailure,
> for BTreeMapTable<Capability> {
    open spec fn create_requirements(&self, identifier: u64, config: Capability) -> bool {
        true
    }

    open spec fn shared_change_requirements(after: Capability, before: Capability) -> bool {
        true
    }

    open spec fn duplicate_from_requirements(&self, other: &Self) -> bool {
        true
    }

    /// Memory can run out whenever the table grows.
    open spec fn create_failure_is_applicable(
        &self,
        identifier: u64,
        config: Capability,
        failure: CreateFailure,
    ) -> bool {
        true
    }

    open spec fn duplicate_within_failure_is_applicable(
        &self,
        new_identifier: u64,
        capability: Capability,
        failure: DuplicateWithinFailure,
    ) -> bool {
        true
    }

    open spec fn duplicate_from_failure_is_applicable(
        &self,
        new_identifier: u64,
        capability: Capability,
        failure: DuplicateFromFailure,
    ) -> bool {
        true
    }

    /// Nothing runs on this table, so a change has nothing more to ensure.
    open spec fn ensures_on_change(&self, after: &Self) -> bool {
        true
    }

    /// A duplicate is an equal copy, and the original stays as it was.
    open spec fn ensures_on_duplicate(
        capability: Capability,
        kept: Capability,
        copy: Capability,
    ) -> bool {
        kept == capability && copy == capability
    }

    closed spec fn state(&self) -> Map<u64, Capability> {
        self.capabilities@
    }

    /// A capability of this table is all there is of it, and a copy is another capability: the table has no config.
    open spec fn configs(&self) -> Map<u64, CapabilityConfigFraction<Capability>> {
        Map::empty()
    }

    open spec fn unowned_fraction(&self, identity: CapabilityConfigLoc) -> real {
        0real
    }

    fn create(&mut self, identifier: u64, config: Capability) -> (created: Result<
        (),
        (CreateError<CreateFailure>, Capability),
    >) {
        proof {
            use_type_invariant(&self.laws);
        }
        if self.capabilities.get(&identifier).is_some() {
            return Err((CreateError::IdentifierTaken, config));
        }
        match self.capabilities.insert(identifier, config) {
            Ok(_) => {
                proof {
                    assert(self.capabilities@.remove(identifier) =~= old(self).capabilities@);
                }
                Ok(())
            },
            Err(returned) => Err((CreateError::Failed(CreateFailure::OutOfMemory), returned)),
        }
    }

    fn get(&self, identifier: &u64) -> (capability: Option<&Capability>) {
        self.capabilities.get(identifier)
    }

    fn drop(&mut self, identifier: &u64) -> (config: Option<Capability>) {
        let _ = self.capabilities.remove(identifier);
        proof {
            assert(self.capabilities@ =~= old(self).capabilities@.remove(*identifier));
            assert(self.configs() =~= old(self).configs().remove(*identifier));
        }
        None
    }

    /// Returns an error at once, since the table has no config and no caller can meet what a change requires.
    #[allow(unused_variables, reason = "the table has no config to do the work on")]
    fn change<Work: Change<Self, Capability>>(&mut self, identifier: &u64, work: Work) -> (changed:
        Result<Work::Output, (AnotherTableChangesConfig, Work)>) {
        Err((AnotherTableChangesConfig, work))
    }

    /// Returns `Ready` at once, since the table has no config and no caller can meet what the hint requires.
    #[allow(unused_variables, reason = "the table has no config to wait for")]
    fn poll_changeable(&self, identifier: &u64, context: &mut Context<'_>) -> (changeable: Poll<
        (),
    >) {
        Poll::Ready(())
    }

    proof fn lemma_config_fraction_is_bounded(&self, identifier: u64) {
    }

    proof fn account_for_unowned_fraction(
        tracked &mut self,
        tracked other: &mut Self,
        identifier: u64,
        tracked credit: OpenInvariantCredit,
    ) {
    }

    fn duplicate_within(&mut self, identifier: &u64, new_identifier: u64) -> (duplicated: Result<
        (),
        DuplicateWithinError<DuplicateWithinFailure>,
    >) {
        let copy = match self.capabilities.get(identifier) {
            Some(held) => held.clone(),
            None => return Err(DuplicateWithinError::NothingHeld),
        };
        if self.capabilities.get(&new_identifier).is_some() {
            return Err(DuplicateWithinError::IdentifierTaken);
        }
        match self.capabilities.insert(new_identifier, copy) {
            Ok(_) => {
                proof {
                    assert(self.capabilities@ =~= old(self).capabilities@.insert(
                        *identifier,
                        self.capabilities@[*identifier],
                    ).insert(new_identifier, self.capabilities@[new_identifier]));
                }
                Ok(())
            },
            Err(_) => Err(DuplicateWithinError::Failed(DuplicateWithinFailure::OutOfMemory)),
        }
    }

    fn duplicate_from(
        &mut self,
        other: &mut Self,
        identifier: &u64,
        new_identifier: u64,
    ) -> (duplicated: Result<(), DuplicateFromError<DuplicateFromFailure>>) {
        let copy = match other.capabilities.get(identifier) {
            Some(held) => held.clone(),
            None => return Err(DuplicateFromError::NothingHeld),
        };
        proof {
            assert(other.capabilities@ =~= other.capabilities@.insert(
                *identifier,
                other.capabilities@[*identifier],
            ));
        }
        if self.capabilities.get(&new_identifier).is_some() {
            return Err(DuplicateFromError::IdentifierTaken);
        }
        match self.capabilities.insert(new_identifier, copy) {
            Ok(_) => Ok(()),
            Err(_) => Err(DuplicateFromError::Failed(DuplicateFromFailure::OutOfMemory)),
        }
    }
}

} // verus!
