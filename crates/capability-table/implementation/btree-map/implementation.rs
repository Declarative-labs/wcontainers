//! Address space capabilities under `u64` identifiers in a B-tree map, which grows only when memory allows.
#![no_std]

extern crate alloc;

mod map;

use core::convert::Infallible;
use core::marker::PhantomData;

use thiserror::Error;
use vstd::prelude::*;
use wcontainers_address_space::AddressSpaceCapability;
use wcontainers_capability_table::{
    CapabilityTable, CreateError, DuplicateFromError, DuplicateWithinError,
};

use crate::map::BTreeMap;

verus! {

/// Address space capabilities under their identifiers, in a B-tree map.
pub struct BTreeMapTable<Capability: AddressSpaceCapability> {
    capabilities: BTreeMap<Capability>,
    #[allow(dead_code, reason = "only Verus reads the laws")]
    laws: CapabilityLaws<Capability>,
}

// VERUS: no mutable borrow of a field of a type with a type invariant, so the laws are held in a field of their own.
struct CapabilityLaws<Capability: AddressSpaceCapability> {
    capability: PhantomData<Capability>,
}

impl<Capability: AddressSpaceCapability> CapabilityLaws<Capability> {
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

impl<Capability: AddressSpaceCapability> CapabilityTable<
    u64,
    Capability,
    Capability,
    Infallible,
    CreateFailure,
    DuplicateWithinFailure,
    DuplicateFromFailure,
> for BTreeMapTable<Capability> {
    /// Capabilities that describe themselves.
    open spec fn type_requirements() -> bool {
        forall|capability: Capability| #[trigger] capability.describes(capability)
    }

    open spec fn create_requirements(&self, identifier: u64, config: Capability) -> bool {
        true
    }

    open spec fn duplicate_from_requirements(&self, other: &Self) -> bool {
        true
    }

    /// No failure can happen, so none needs a state of its own.
    open spec fn new_failure_is_applicable(failure: Infallible) -> bool {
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

    type Config = ();

    /// A table made from nothing has nothing more to ensure.
    open spec fn ensures_on_new(&self, config: &()) -> bool {
        true
    }

    fn new(_config: &()) -> (made: Result<Self, Infallible>) {
        Ok(
            BTreeMapTable {
                capabilities: BTreeMap::new(),
                laws: CapabilityLaws { capability: PhantomData },
            },
        )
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

    fn drop(&mut self, identifier: &u64) {
        let _ = self.capabilities.remove(identifier);
        proof {
            assert(self.capabilities@ =~= old(self).capabilities@.remove(*identifier));
        }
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
