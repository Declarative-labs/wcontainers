//! The capability a task's table holds, and the task's table of capabilities under the addresses they start at.
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::marker::PhantomData;
use vstd::prelude::*;
// VERUS: the spec side of `==` exists only when Verus checks the crate, so its import is left out of plain builds.
#[cfg(verus_keep_ghost)]
use vstd::std_specs::cmp::PartialEqSpec;
use wcontainers_address_space::*;
use wcontainers_capability_table::*;
use wcontainers_memory_capability_table::*;
use wcontainers_volatile_bytes::{SharedVolatileBytes, VolatileBytes};

use crate::entries::*;
use crate::machine::SoftwareAddressSpace;
use crate::shared::*;

verus! {

/// What a task's table holds: the address space's number in its machine, and how many addresses the address space covers.
pub struct SoftwareAddressSpaceCapability {
    pub number: u64,
    pub length: u64,
}

impl CapabilityConfig<SoftwareAddressSpaceCapability> for SoftwareAddressSpaceCapability {
    open spec fn describes(self, capability: SoftwareAddressSpaceCapability) -> bool {
        capability == self
    }
}

// VERUS: the spec side of `==` exists only when Verus checks the crate, so its impl is left out of plain builds.
#[cfg(verus_keep_ghost)]
impl vstd::std_specs::cmp::PartialEqSpecImpl for SoftwareAddressSpaceCapability {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    closed spec fn eq_spec(&self, other: &SoftwareAddressSpaceCapability) -> bool {
        self.number == other.number && self.length == other.length
    }
}

impl PartialEq for SoftwareAddressSpaceCapability {
    /// Two capabilities are one when they have the same number and length: two integer comparisons.
    fn eq(&self, other: &SoftwareAddressSpaceCapability) -> (same: bool) {
        self.number == other.number && self.length == other.length
    }
}

/// The standard library's equality law holds for the capability: `==` answers whether two capabilities are one value.
pub proof fn lemma_capability_obeys_concrete_eq()
    ensures
        vstd::laws_eq::obeys_concrete_eq::<SoftwareAddressSpaceCapability>(),
{
    reveal(vstd::laws_eq::obeys_concrete_eq);
}

/// What the law says to a caller that compares two capabilities.
pub proof fn lemma_eq_is_same()
    ensures
        forall|first: SoftwareAddressSpaceCapability, second: SoftwareAddressSpaceCapability|
         #[trigger]
            first.eq_spec(&second) <==> first == second,
{
    lemma_capability_obeys_concrete_eq();
    reveal(vstd::laws_eq::obeys_concrete_eq);
}

pub fn clone_capability(capability: &SoftwareAddressSpaceCapability) -> (cloned:
    SoftwareAddressSpaceCapability)
    ensures
        cloned == *capability,
{
    SoftwareAddressSpaceCapability { number: capability.number, length: capability.length }
}

#[verifier::reject_recursive_types(V)]
pub struct SoftwareMemoryCapabilityTable<V: SharedVolatileBytes + Copy> {
    capabilities: Vec<(u64, SoftwareAddressSpaceCapability)>,
    // The kind of memory view the table's address spaces hold; the capabilities themselves are plain numbers.
    view: PhantomData<V>,
}

/// Whether each capability's address space fits below the end of the addresses and no two span one address.
pub open spec fn placed(capabilities: Map<u64, SoftwareAddressSpaceCapability>) -> bool {
    &&& forall|start: u64| #[trigger]
        capabilities.contains_key(start) ==> start + capabilities[start].length <= u64::MAX
    &&& forall|first: u64, second: u64|
        #![trigger capabilities.contains_key(first), capabilities.contains_key(second)]
        capabilities.contains_key(first) && capabilities.contains_key(second) && first != second
            ==> first + capabilities[first].length <= second || second + capabilities[second].length
            <= first
}

pub open spec fn capabilities_are_placed(
    capabilities: Seq<(u64, SoftwareAddressSpaceCapability)>,
) -> bool {
    &&& keys_unique(capabilities)
    &&& placed(view_of(capabilities))
}

fn copy_capabilities(capabilities: &Vec<(u64, SoftwareAddressSpaceCapability)>) -> (copied: Vec<
    (u64, SoftwareAddressSpaceCapability),
>)
    ensures
        copied@ == capabilities@,
{
    let mut copied: Vec<(u64, SoftwareAddressSpaceCapability)> = Vec::new();
    let mut index = 0;
    while index < capabilities.len()
        invariant
            index <= capabilities@.len(),
            copied@ == capabilities@.subrange(0, index as int),
        decreases capabilities@.len() - index,
    {
        let entry = &capabilities[index];
        copied.push((entry.0, clone_capability(&entry.1)));
        index = index + 1;
        proof {
            assert(copied@ =~= capabilities@.subrange(0, index as int));
        }
    }
    proof {
        assert(copied@ =~= capabilities@);
    }
    copied
}

impl<V: SharedVolatileBytes + Copy> SoftwareMemoryCapabilityTable<V> {
    /// Copies the table, as a core keeps the task's table it reads through.
    pub fn copy(&self) -> (copied: Self)
        ensures
            copied.state() == self.state(),
    {
        proof {
            use_type_invariant(self);
        }
        SoftwareMemoryCapabilityTable {
            capabilities: copy_capabilities(&self.capabilities),
            view: PhantomData,
        }
    }

    #[verifier::type_invariant]
    spec fn is_placed(self) -> bool {
        capabilities_are_placed(self.capabilities@)
    }

    /// Finds the capability that starts at `start`, if any.
    fn find(&self, start: u64) -> (found: Option<usize>)
        ensures
            match found {
                Some(index) => index < self.capabilities@.len()
                    && self.capabilities@[index as int].0 == start && view_of(
                    self.capabilities@,
                ).contains_key(start),
                None => !view_of(self.capabilities@).contains_key(start),
            },
    {
        let found = find_key(&self.capabilities, start);
        proof {
            lemma_view_contains(self.capabilities@, start);
        }
        found
    }
}

impl<V: SharedVolatileBytes + Copy> SoftwareMemoryCapabilityTable<V> {
    /// Says whether the table holds the capability under some start.
    pub fn holds(&self, capability: &SoftwareAddressSpaceCapability) -> (held: bool)
        ensures
            held == self.state().values().contains(*capability),
    {
        proof {
            use_type_invariant(self);
            lemma_eq_is_same();
        }
        let mut index = 0;
        while index < self.capabilities.len()
            invariant
                index <= self.capabilities@.len(),
                capabilities_are_placed(self.capabilities@),
                forall|earlier: int|
                    0 <= earlier < index ==> #[trigger] self.capabilities@[earlier].1
                        != *capability,
            decreases self.capabilities@.len() - index,
        {
            if self.capabilities[index].1 == *capability {
                proof {
                    lemma_view_index(self.capabilities@, index as int);
                    assert(self.state().contains_key(self.capabilities@[index as int].0));
                }
                return true;
            }
            index = index + 1;
        }
        proof {
            if self.state().values().contains(*capability) {
                let start = choose|start: u64| #[trigger]
                    self.state().contains_key(start) && self.state()[start] == *capability;
                lemma_view_contains(self.capabilities@, start);
                let position = choose|position: int|
                    0 <= position < self.capabilities@.len()
                        && #[trigger] self.capabilities@[position].0 == start;
                lemma_view_index(self.capabilities@, position);
            }
        }
        false
    }

    /// Lists the starts whose capabilities are not among the known ones.
    pub fn starts_not_in(&self, known: &Vec<SoftwareAddressSpaceCapability>) -> (missing: Vec<u64>)
        ensures
            forall|start: u64|
                #![trigger missing@.contains(start)]
                #![trigger self.state().contains_key(start)]
                missing@.contains(start) <==> self.state().contains_key(start) && !known@.contains(
                    self.state()[start],
                ),
    {
        proof {
            use_type_invariant(self);
            lemma_eq_is_same();
        }
        let mut missing: Vec<u64> = Vec::new();
        let mut index = 0;
        while index < self.capabilities.len()
            invariant
                index <= self.capabilities@.len(),
                capabilities_are_placed(self.capabilities@),
                forall|start: u64| #[trigger]
                    missing@.contains(start) <==> exists|earlier: int|
                        0 <= earlier < index && #[trigger] self.capabilities@[earlier].0 == start
                            && !known@.contains(self.capabilities@[earlier].1),
            decreases self.capabilities@.len() - index,
        {
            let mut found = false;
            let mut position = 0;
            while position < known.len()
                invariant
                    index < self.capabilities@.len(),
                    position <= known@.len(),
                    found <==> exists|earlier: int|
                        0 <= earlier < position && #[trigger] known@[earlier]
                            == self.capabilities@[index as int].1,
                decreases known@.len() - position,
            {
                if known[position] == self.capabilities[index].1 {
                    found = true;
                }
                position = position + 1;
            }
            let ghost before = missing@;
            if !found {
                missing.push(self.capabilities[index].0);
            }
            proof {
                if known@.contains(self.capabilities@[index as int].1) {
                    let at = choose|at: int|
                        0 <= at < known@.len() && known@[at] == self.capabilities@[index as int].1;
                    assert(known@[at] == self.capabilities@[index as int].1);
                    assert(found);
                }
                if found {
                    let at = choose|at: int|
                        0 <= at < known@.len() && #[trigger] known@[at]
                            == self.capabilities@[index as int].1;
                    assert(known@[at] == self.capabilities@[index as int].1);
                    assert(known@.contains(self.capabilities@[index as int].1));
                }
                assert(found <==> known@.contains(self.capabilities@[index as int].1));
                assert forall|start: u64| #[trigger]
                    missing@.contains(start) <==> exists|earlier: int|
                        0 <= earlier < index + 1 && #[trigger] self.capabilities@[earlier].0
                            == start && !known@.contains(self.capabilities@[earlier].1) by {
                    if !found {
                        assert(missing@ == before.push(self.capabilities@[index as int].0));
                    } else {
                        assert(missing@ == before);
                    }
                    if missing@.contains(start) && !before.contains(start) {
                        let at = choose|at: int| 0 <= at < missing@.len() && missing@[at] == start;
                        if at < before.len() {
                            assert(before[at] == start);
                        }
                        assert(!found && at == before.len());
                        assert(self.capabilities@[index as int].0 == start);
                    }
                    if exists|earlier: int|
                        0 <= earlier < index + 1 && #[trigger] self.capabilities@[earlier].0
                            == start && !known@.contains(self.capabilities@[earlier].1) {
                        let earlier = choose|earlier: int|
                            0 <= earlier < index + 1 && #[trigger] self.capabilities@[earlier].0
                                == start && !known@.contains(self.capabilities@[earlier].1);
                        if earlier < index {
                            assert(before.contains(start));
                            let at = choose|at: int| 0 <= at < before.len() && before[at] == start;
                            assert(missing@[at] == start);
                        } else {
                            assert(!found);
                            assert(missing@[missing@.len() - 1] == start);
                        }
                    }
                }
            }
            index = index + 1;
        }
        proof {
            assert forall|start: u64| #[trigger]
                missing@.contains(start) <==> self.state().contains_key(start) && !known@.contains(
                    self.state()[start],
                ) by {
                lemma_view_contains(self.capabilities@, start);
                if self.state().contains_key(start) {
                    let position = choose|position: int|
                        0 <= position < self.capabilities@.len()
                            && #[trigger] self.capabilities@[position].0 == start;
                    lemma_view_index(self.capabilities@, position);
                    if missing@.contains(start) {
                        let earlier = choose|earlier: int|
                            0 <= earlier < self.capabilities@.len()
                                && #[trigger] self.capabilities@[earlier].0 == start
                                && !known@.contains(self.capabilities@[earlier].1);
                        lemma_view_index(self.capabilities@, earlier);
                    }
                }
            }
        }
        missing
    }
}

impl<V: SharedVolatileBytes + Copy> CapabilityTable<
    u64,
    SoftwareAddressSpaceCapability,
    SoftwareAddressSpaceCapability,
    PlacementError,
    PlacementError,
    PlacementError,
    PlacementError,
> for SoftwareMemoryCapabilityTable<V> {
    // VERUS: a lemma on `&self` cannot use the type invariant, so the state is the entries only while they are placed, which they always are.
    closed spec fn state(&self) -> Map<u64, SoftwareAddressSpaceCapability> {
        if capabilities_are_placed(self.capabilities@) {
            view_of(self.capabilities@)
        } else {
            Map::empty()
        }
    }

    open spec fn type_requirements() -> bool {
        true
    }

    open spec fn ensures_on_change(&self, after: &Self) -> bool {
        true
    }

    fn new() -> (made: Result<Self, PlacementError>) {
        Ok(SoftwareMemoryCapabilityTable { capabilities: Vec::new(), view: PhantomData })
    }

    #[verifier::loop_isolation(false)]
    fn create(&mut self, identifier: u64, config: SoftwareAddressSpaceCapability) -> (created:
        Result<(), CreateError<PlacementError>>) {
        proof {
            use_type_invariant(&*self);
        }
        if self.find(identifier).is_some() {
            return Err(CreateError::IdentifierTaken);
        }
        let length = config.length;
        if identifier > u64::MAX - length {
            return Err(CreateError::Failed(PlacementError::Overlap));
        }
        // attack3: the table checks only that the new address space does not start inside another one, ignoring its own range,
        // so a long address space can be placed just before a short one and overlap it.

        let mut index = 0;
        while index < self.capabilities.len()
            invariant
                index <= self.capabilities@.len(),
                capabilities_are_placed(self.capabilities@),
                length == config.length,
                forall|earlier: int|
                    0 <= earlier < index ==> {
                        let other = #[trigger] self.capabilities@[earlier];
                        identifier + length <= other.0 || other.0 + other.1.length <= identifier
                    },
            decreases self.capabilities@.len() - index,
        {
            let start = self.capabilities[index].0;
            let other_length = self.capabilities[index].1.length;
            if !(identifier as u128 + length as u128 <= start as u128 || start as u128
                + other_length as u128 <= identifier as u128) {
                return Err(CreateError::Failed(PlacementError::Overlap));
            }
            index = index + 1;
        }
        let ghost before = self.capabilities@;
        proof {
            lemma_view_contains(before, identifier);
            lemma_push_keeps_unique(before, (identifier, config));
            lemma_view_push(before, (identifier, config));
            let after = view_of(before.push((identifier, config)));
            assert forall|first: u64, second: u64|
                after.contains_key(first) && after.contains_key(second) && first
                    != second implies first + after[first].length <= second || second
                + after[second].length <= first by {
                if first == identifier || second == identifier {
                    let other = if first == identifier {
                        second
                    } else {
                        first
                    };
                    lemma_view_contains(before, other);
                    let position = choose|position: int|
                        0 <= position < before.len() && #[trigger] before[position].0 == other;
                    lemma_view_index(before, position);
                    assert(self.capabilities@[position] == before[position]);
                } else {
                    assert(view_of(before).contains_key(first));
                    assert(view_of(before).contains_key(second));
                }
            }
            assert forall|start: u64| #[trigger] after.contains_key(start) implies start
                + after[start].length <= u64::MAX by {
                if start != identifier {
                    assert(view_of(before).contains_key(start));
                }
            }
        }
        let mut capabilities = copy_capabilities(&self.capabilities);
        capabilities.push((identifier, config));
        core::mem::swap(&mut self.capabilities, &mut capabilities);
        proof {
            assert(self.state().remove(identifier) =~= view_of(before));
        }
        Ok(())
    }

    fn get(&self, identifier: &u64) -> (capability: Option<&SoftwareAddressSpaceCapability>) {
        proof {
            use_type_invariant(self);
        }
        match self.find(*identifier) {
            Some(index) => {
                proof {
                    lemma_view_index(self.capabilities@, index as int);
                }
                Some(&self.capabilities[index].1)
            },
            None => None,
        }
    }

    fn drop(&mut self, identifier: &u64) {
        proof {
            use_type_invariant(&*self);
        }
        match self.find(*identifier) {
            Some(index) => {
                let ghost before = self.capabilities@;
                let mut capabilities = copy_capabilities(&self.capabilities);
                let _dropped = capabilities.remove(index);
                proof {
                    lemma_view_remove(before, index as int);
                    assert(capabilities@ == before.remove(index as int));
                    let previous = view_of(before);
                    let after = view_of(capabilities@);
                    assert(after == previous.remove(*identifier));
                    assert forall|start: u64| #[trigger] after.contains_key(start) implies start
                        + after[start].length <= u64::MAX by {
                        assert(previous.contains_key(start));
                    }
                    assert forall|first: u64, second: u64|
                        after.contains_key(first) && after.contains_key(second) && first
                            != second implies first + after[first].length <= second || second
                        + after[second].length <= first by {
                        assert(previous.contains_key(first));
                        assert(previous.contains_key(second));
                    }
                }
                core::mem::swap(&mut self.capabilities, &mut capabilities);
                proof {
                    let after = view_of(self.capabilities@);
                    assert forall|start: u64| #[trigger] after.contains_key(start) implies view_of(
                        before,
                    ).contains_key(start) && after.index(start) == view_of(before).index(
                        start,
                    ) by {}
                    assert(self.state() =~= view_of(before).remove(*identifier));
                }
            },
            None => {
                proof {
                    assert(self.state().remove(*identifier) =~= self.state());
                }
            },
        }
    }

    fn duplicate_within(&mut self, identifier: &u64, new_identifier: u64) -> (duplicated: Result<
        (),
        DuplicateWithinError<PlacementError>,
    >) {
        proof {
            use_type_invariant(&*self);
        }
        let index = match self.find(*identifier) {
            Some(index) => index,
            None => {
                return Err(DuplicateWithinError::NothingHeld);
            },
        };
        if self.find(new_identifier).is_some() {
            return Err(DuplicateWithinError::IdentifierTaken);
        }
        proof {
            lemma_view_index(self.capabilities@, index as int);
        }
        let copy = clone_capability(&self.capabilities[index].1);
        let ghost before = self.state();
        match self.create(new_identifier, copy) {
            Ok(()) => {
                proof {
                    assert(self.state() =~= before.insert(
                        new_identifier,
                        before.index(*identifier),
                    ));
                }
                Ok(())
            },
            Err(CreateError::IdentifierTaken) => Err(DuplicateWithinError::IdentifierTaken),
            Err(CreateError::Failed(failure)) => Err(DuplicateWithinError::Failed(failure)),
        }
    }

    fn duplicate_from(
        &mut self,
        other: &mut Self,
        identifier: &u64,
        new_identifier: u64,
    ) -> (duplicated: Result<(), DuplicateFromError<PlacementError>>) {
        proof {
            use_type_invariant(&*self);
            use_type_invariant(&*other);
        }
        let index = match other.find(*identifier) {
            Some(index) => index,
            None => {
                return Err(DuplicateFromError::NothingHeld);
            },
        };
        if self.find(new_identifier).is_some() {
            return Err(DuplicateFromError::IdentifierTaken);
        }
        proof {
            lemma_view_index(other.capabilities@, index as int);
        }
        let copy = clone_capability(&other.capabilities[index].1);
        let ghost before = self.state();
        let ghost source = other.state().index(*identifier);
        match self.create(new_identifier, copy) {
            Ok(()) => {
                proof {
                    assert(self.state() =~= before.insert(new_identifier, source));
                }
                Ok(())
            },
            Err(CreateError::IdentifierTaken) => Err(DuplicateFromError::IdentifierTaken),
            Err(CreateError::Failed(failure)) => Err(DuplicateFromError::Failed(failure)),
        }
    }
}

impl<V: SharedVolatileBytes + Copy> MemoryCapabilityTable<V> for SoftwareMemoryCapabilityTable<V> {
    type AddressSpace = SoftwareAddressSpace<V>;

    proof fn lemma_always_true(&self) {
    }

    #[verifier::loop_isolation(false)]
    fn lookup(&self, address: u64) -> (found: Option<(u64, &SoftwareAddressSpaceCapability)>) {
        proof {
            use_type_invariant(self);
        }
        let mut index = 0;
        while index < self.capabilities.len()
            invariant
                index <= self.capabilities@.len(),
                capabilities_are_placed(self.capabilities@),
                forall|earlier: int|
                    0 <= earlier < index ==> !(#[trigger] self.capabilities@[earlier].0 <= address
                        < self.capabilities@[earlier].0 + self.capabilities@[earlier].1.length),
            decreases self.capabilities@.len() - index,
        {
            let start = self.capabilities[index].0;
            let length = self.capabilities[index].1.length;
            if start <= address && (address as u128) < start as u128 + length as u128 {
                proof {
                    lemma_view_index(self.capabilities@, index as int);
                }
                return Some((start, &self.capabilities[index].1));
            }
            index = index + 1;
        }
        proof {
            assert forall|start: u64| #[trigger]
                self.state().contains_key(start) implies !spans_address::<
                V,
                SoftwareAddressSpace<V>,
            >(start, self.state().index(start), address) by {
                lemma_view_contains(self.capabilities@, start);
                let position = choose|position: int|
                    0 <= position < self.capabilities@.len()
                        && #[trigger] self.capabilities@[position].0 == start;
                lemma_view_index(self.capabilities@, position);
            }
        }
        None
    }
}

} // verus!
