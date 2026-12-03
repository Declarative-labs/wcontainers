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

    fn insert_new(&mut self, identifier: Identifier, capability: Capability) -> (inserted: bool)
        ensures
            capability.describes(capability),
            inserted == !old(self).capabilities@.contains_key(identifier),
            final(self).capabilities@ == if inserted {
                old(self).capabilities@.insert(identifier, capability)
            } else {
                old(self).capabilities@
            },
    {
        proof {
            use_type_invariant(&*self);
        }
        if self.capabilities.contains_key(&identifier) {
            return false;
        }
        let mut capabilities = self.take();
        capabilities.insert(identifier, capability);
        *self = OrderedCapabilities { capabilities };
        true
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

    fn new() -> (made: Result<Self, Infallible>) {
        Ok(BTreeMapTable { ordered: OrderedCapabilities { capabilities: BTreeMap::new() } })
    }

    /// Nothing runs on this table, so a change has nothing more to ensure.
    open spec fn ensures_on_change(&self, after: &Self) -> bool {
        true
    }

    closed spec fn state(&self) -> Map<Identifier, Capability> {
        self.ordered.capabilities@
    }

    fn create(&mut self, identifier: Identifier, config: Capability) -> (created: Result<
        (),
        CreateError<Infallible>,
    >) {
        if self.ordered.insert_new(identifier, config) {
            Ok(())
        } else {
            Err(CreateError::IdentifierTaken)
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
            Some(duplicate) => if self.ordered.insert_new(new_identifier, duplicate) {
                Ok(())
            } else {
                Err(DuplicateWithinError::IdentifierTaken)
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
            Some(duplicate) => if self.ordered.insert_new(new_identifier, duplicate) {
                Ok(())
            } else {
                Err(DuplicateFromError::IdentifierTaken)
            },
        }
    }
}

} // verus!
