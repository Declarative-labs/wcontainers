//! Capabilities under their identifiers in the standard library's `BTreeMap`, for any identifier with a total order.
#![no_std]

extern crate alloc;

use alloc::collections::BTreeMap;
use core::convert::Infallible;

use vstd::prelude::*;
use wcontainers_capability_table::{
    CapabilityConfig, CapabilityTable, CreateError, DuplicateFromError, DuplicateWithinError,
};

verus! {

/// Capabilities under their identifiers, held in the standard library's ordered map.
#[derive(Debug)]
pub struct BTreeMapTable<Identifier: Ord, Capability: CapabilityConfig<Capability> + Clone> {
    ordered: OrderedCapabilities<Identifier, Capability>,
}

/// The map, with the laws its identifiers and capabilities obey.
#[derive(Debug)]
struct OrderedCapabilities<Identifier: Ord, Capability: CapabilityConfig<Capability> + Clone> {
    capabilities: BTreeMap<Identifier, Capability>,
}

impl<Identifier: Ord, Capability: CapabilityConfig<Capability> + Clone> OrderedCapabilities<
    Identifier,
    Capability,
> {
    #[verifier::type_invariant]
    spec fn is_ordered(self) -> bool {
        &&& vstd::laws_cmp::obeys_cmp::<Identifier>()
        &&& vstd::laws_cmp::obeys_cmp_concrete_eq::<Identifier>()
        &&& vstd::pervasive::obeys_clone_eq::<Capability>()
        &&& forall|capability: Capability| #[trigger] capability.describes(capability)
        &&& vstd::std_specs::btree::btree_map_inv(&self.capabilities)
    }

    // VERUS: no mutable borrow of a field of a type with a type invariant, so the map is taken out and put back.
    fn take(&mut self) -> (capabilities: BTreeMap<Identifier, Capability>)
        ensures
            capabilities@ == old(self).capabilities@,
            vstd::std_specs::btree::btree_map_inv(&capabilities),
            vstd::laws_cmp::obeys_cmp::<Identifier>(),
            vstd::laws_cmp::obeys_cmp_concrete_eq::<Identifier>(),
            vstd::pervasive::obeys_clone_eq::<Capability>(),
            forall|capability: Capability| #[trigger] capability.describes(capability),
    {
        proof {
            use_type_invariant(&*self);
        }
        let mut taken = OrderedCapabilities { capabilities: BTreeMap::new() };
        core::mem::swap(self, &mut taken);
        proof {
            use_type_invariant(&taken);
        }
        taken.capabilities
    }

    fn get(&self, identifier: &Identifier) -> (capability: Option<&Capability>)
        ensures
            match capability {
                Some(capability) => self.capabilities@.contains_key(*identifier) && *capability
                    == self.capabilities@[*identifier],
                None => !self.capabilities@.contains_key(*identifier),
            },
    {
        proof {
            use_type_invariant(self);
        }
        self.capabilities.get(identifier)
    }

    fn duplicate(&self, identifier: &Identifier) -> (duplicate: Option<Capability>)
        ensures
            match duplicate {
                Some(duplicate) => self.capabilities@.contains_key(*identifier) && duplicate
                    == self.capabilities@[*identifier],
                None => !self.capabilities@.contains_key(*identifier),
            },
    {
        proof {
            use_type_invariant(self);
        }
        let held = match self.capabilities.get(identifier) {
            Some(capability) => capability,
            None => return None,
        };
        let duplicate = held.clone();
        assert(cloned(*held, duplicate));
        Some(duplicate)
    }

    /// Inserts the capability under a free identifier, or gives it back when the identifier is taken.
    fn insert_new(&mut self, identifier: Identifier, capability: Capability) -> (refused: Option<
        Capability,
    >)
        ensures
            capability.describes(capability),
            refused is None == !old(self).capabilities@.contains_key(identifier),
            refused matches Some(returned) ==> returned == capability,
            final(self).capabilities@ == if refused is None {
                old(self).capabilities@.insert(identifier, capability)
            } else {
                old(self).capabilities@
            },
    {
        proof {
            use_type_invariant(&*self);
        }
        if self.capabilities.contains_key(&identifier) {
            return Some(capability);
        }
        let mut capabilities = self.take();
        capabilities.insert(identifier, capability);
        *self = OrderedCapabilities { capabilities };
        None
    }

    fn remove(&mut self, identifier: &Identifier)
        ensures
            final(self).capabilities@ == old(self).capabilities@.remove(*identifier),
    {
        let mut capabilities = self.take();
        capabilities.remove(identifier);
        *self = OrderedCapabilities { capabilities };
    }
}

impl<Identifier: Ord, Capability: CapabilityConfig<Capability> + Clone> CapabilityTable<
    Identifier,
    Capability,
    Capability,
    Infallible,
    Infallible,
    Infallible,
    Infallible,
> for BTreeMapTable<Identifier, Capability> {
    /// A lawful order on identifiers, a clone that gives an equal capability, and capabilities that describe themselves.
    open spec fn type_requirements() -> bool {
        &&& vstd::laws_cmp::obeys_cmp::<Identifier>()
        &&& vstd::laws_cmp::obeys_cmp_concrete_eq::<Identifier>()
        &&& vstd::pervasive::obeys_clone_eq::<Capability>()
        &&& forall|capability: Capability| #[trigger] capability.describes(capability)
    }

    open spec fn create_requirements(&self, identifier: Identifier, config: Capability) -> bool {
        true
    }

    open spec fn duplicate_from_requirements(&self, other: &Self) -> bool {
        true
    }

    /// No failure can happen, so none needs a state of its own.
    open spec fn new_failure_is_applicable(failure: Infallible) -> bool {
        true
    }

    open spec fn create_failure_is_applicable(
        &self,
        identifier: Identifier,
        config: Capability,
        failure: Infallible,
    ) -> bool {
        true
    }

    open spec fn duplicate_within_failure_is_applicable(
        &self,
        new_identifier: Identifier,
        capability: Capability,
        failure: Infallible,
    ) -> bool {
        true
    }

    open spec fn duplicate_from_failure_is_applicable(
        &self,
        new_identifier: Identifier,
        capability: Capability,
        failure: Infallible,
    ) -> bool {
        true
    }

    type Config = ();

    /// A table made from nothing has nothing more to ensure.
    open spec fn ensures_on_new(&self, config: &()) -> bool {
        true
    }

    fn new(_config: &()) -> (made: Result<Self, Infallible>) {
        Ok(BTreeMapTable { ordered: OrderedCapabilities { capabilities: BTreeMap::new() } })
    }

    /// Nothing runs on this table, so a change has nothing more to ensure.
    open spec fn ensures_on_change(&self, after: &Self) -> bool {
        true
    }

    /// A duplicate is an equal clone, and the original stays as it was.
    open spec fn ensures_on_duplicate(
        capability: Capability,
        kept: Capability,
        copy: Capability,
    ) -> bool {
        kept == capability && copy == capability
    }

    closed spec fn state(&self) -> Map<Identifier, Capability> {
        self.ordered.capabilities@
    }

    fn create(&mut self, identifier: Identifier, config: Capability) -> (created: Result<
        (),
        (CreateError<Infallible>, Capability),
    >) {
        match self.ordered.insert_new(identifier, config) {
            None => Ok(()),
            Some(returned) => Err((CreateError::IdentifierTaken, returned)),
        }
    }

    fn get(&self, identifier: &Identifier) -> (capability: Option<&Capability>) {
        self.ordered.get(identifier)
    }

    fn drop(&mut self, identifier: &Identifier) {
        self.ordered.remove(identifier);
    }

    fn duplicate_within(
        &mut self,
        identifier: &Identifier,
        new_identifier: Identifier,
    ) -> (duplicated: Result<(), DuplicateWithinError<Infallible>>) {
        match self.ordered.duplicate(identifier) {
            None => Err(DuplicateWithinError::NothingHeld),
            Some(duplicate) => {
                let ghost before = self.ordered.capabilities@;
                match self.ordered.insert_new(new_identifier, duplicate) {
                    None => {
                        proof {
                            assert(self.ordered.capabilities@ =~= before.insert(
                                *identifier,
                                before[*identifier],
                            ).insert(new_identifier, duplicate));
                        }
                        Ok(())
                    },
                    Some(_) => Err(DuplicateWithinError::IdentifierTaken),
                }
            },
        }
    }

    fn duplicate_from(
        &mut self,
        other: &mut Self,
        identifier: &Identifier,
        new_identifier: Identifier,
    ) -> (duplicated: Result<(), DuplicateFromError<Infallible>>) {
        match other.ordered.duplicate(identifier) {
            None => Err(DuplicateFromError::NothingHeld),
            Some(duplicate) => {
                proof {
                    assert(other.ordered.capabilities@ =~= other.ordered.capabilities@.insert(
                        *identifier,
                        other.ordered.capabilities@[*identifier],
                    ));
                }
                match self.ordered.insert_new(new_identifier, duplicate) {
                    None => Ok(()),
                    Some(_) => Err(DuplicateFromError::IdentifierTaken),
                }
            },
        }
    }
}

} // verus!
