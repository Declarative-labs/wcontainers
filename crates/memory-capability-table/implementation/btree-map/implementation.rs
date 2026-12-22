//! A task's memory capabilities in a B-tree map: any number of address spaces, which the tables of other tasks can have too.
//!
//! An address space that no other task has is kept inside the table, and nothing that another core reaches is touched.
//! Once a second task has it, it is kept in storage that every table that has it reaches (`common.rs`).
#![no_std]

extern crate alloc;

mod common;
mod map;

use alloc::sync::Arc;
use core::task::{Context, Poll};
use vstd::cell::pcell::{PCell, PointsTo};
use vstd::invariant::OpenInvariantCredit;
use vstd::prelude::*;
use vstd::resource::map::{GhostMapAuth, GhostPersistentPointsTo};
use vstd::resource::Loc;
use wcontainers_address_space::{AddressSpace, AddressSpaceCapability, OutOfMemory};
use wcontainers_capability_table::{
    AnotherTableChangesConfig, CapabilityConfig, CapabilityConfigFraction, CapabilityConfigLoc,
    CapabilityTable, CreateError, DuplicateFromError, DuplicateWithinError,
};
use wcontainers_core_account::{AddressSpaceAccount, AllocationAccountingLoc, CoreAccount};
use wcontainers_infallible_clone::InfallibleClone;
use wcontainers_infallible_closure::InfallibleClosure;
use wcontainers_machine_owned::{MachineIdentifier, MachineOwned};
use wcontainers_memory_capability_table::{MemoryCapabilityTable, PlacementError};

use crate::common::{
    add_table, begin_change, drop_address_space, end_change, fill_storage, make_storage,
    CommonAddressSpace, Making, Membership,
};
use crate::map::BTreeMap;

verus! {

/// The storage of an address space that a table has, inside the table or common to several tasks' tables.
enum Kept<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>> {
    /// No other task has the address space: it is inside the table.
    Inside(Space),
    /// Other tasks have it too: it is in the storage they all reach.
    Common(Arc<CommonAddressSpace<Memory, Space>>),
}

impl<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>> Kept<Memory, Space> {
    /// Borrows the common storage of the address space.
    proof fn tracked_storage(tracked &self) -> (tracked storage: &Arc<
        CommonAddressSpace<Memory, Space>,
    >)
        requires
            self is Common,
        ensures
            *self == Kept::<Memory, Space>::Common(*storage),
    {
        match self {
            Kept::Common(storage) => storage,
            Kept::Inside(_) => proof_from_false(),
        }
    }
}

/// One address space of the table: its capability, and where it is kept.
struct Entry<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>> {
    capability: Space::AddressSpaceCapability,
    // VERUS: no mutable borrow of a value in the B-tree map, so the address space is in a cell that the table has the right to.
    address_space: PCell<Kept<Memory, Space>>,
}

/// The table's address spaces, with the proof-only rights to them.
struct Inner<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>> {
    /// The address spaces under the addresses they start at.
    entries: BTreeMap<Entry<Memory, Space>>,
    /// The start of the address space that a change of this table is in progress on.
    changing: Option<u64>,
    /// The table's fraction of each address space, which is all of one that no other table has.
    #[allow(dead_code, reason = "only Verus reads a ghost field")]
    fractions: Ghost<Map<u64, CapabilityConfigFraction<Space>>>,
    /// The right to each entry's cell, but for the one a change of an address space inside the table has out.
    #[allow(dead_code, reason = "only Verus reads a proof-only field")]
    permissions: Tracked<Map<u64, PointsTo<Kept<Memory, Space>>>>,
    /// What names each address space that no other task has.
    #[allow(dead_code, reason = "only Verus reads a proof-only field")]
    inside_names: Tracked<Map<u64, GhostMapAuth<(), Loc>>>,
    /// The table's entry of the count of tables of each common address space.
    #[allow(dead_code, reason = "only Verus reads a proof-only field")]
    memberships: Tracked<Map<u64, Membership>>,
}

impl<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>> Inner<Memory, Space> {
    spec fn capabilities(self) -> Map<u64, Space::AddressSpaceCapability> {
        Map::new(self.entries@.dom(), |start: u64| self.entries@.index(start).capability)
    }

    /// The table's fraction of each address space, which reads as none during a change of this table.
    spec fn configs(self) -> Map<u64, CapabilityConfigFraction<Space>> {
        if self.changing is Some {
            self.fractions@.map_values(
                |own: CapabilityConfigFraction<Space>|
                    CapabilityConfigFraction { fraction: 0real, ..own },
            )
        } else {
            self.fractions@
        }
    }

    /// Whether the table has every right that goes with the address space at `start`, and knows it as it is.
    spec fn entry_is_consistent(
        self,
        start: u64,
        dropped: Map<Loc, Membership>,
        machine: MachineIdentifier,
        accounting: AllocationAccountingLoc,
    ) -> bool {
        let entry = self.entries@.index(start);
        let own = self.fractions@.index(start);
        let address_space = own.config;
        let changing = self.changing == Some(start);

        &&& entry.capability.machine() == machine
        &&& address_space.capability() == entry.capability
        &&& address_space.machine() == machine
        &&& address_space.account().accounting() == accounting
        &&& if own.fraction == 1real {
            &&& self.inside_names@.contains_key(start)
            &&& self.inside_names@.index(start).id() == own.identity.0
            &&& self.inside_names@.index(start)@ == Map::<(), Loc>::empty()
            &&& !dropped.contains_key(own.identity.0)
            &&& !changing ==> {
                &&& self.permissions@.contains_key(start)
                &&& self.permissions@.index(start).id() == entry.address_space.id()
                &&& *self.permissions@.index(start).value() == Kept::<Memory, Space>::Inside(
                    address_space,
                )
                &&& address_space.is_accounted_for()
            }
        } else {
            &&& self.permissions@.contains_key(start)
            &&& self.permissions@.index(start).id() == entry.address_space.id()
            &&& *self.permissions@.index(start).value() matches Kept::Common(storage) && {
                let identifier = storage.identifier();

                &&& storage.is_well_formed()
                &&& identifier.capability == entry.capability
                &&& identifier.machine == machine
                &&& identifier.accounting == accounting
                &&& self.memberships@.contains_key(start)
                &&& crate::common::is_membership_of(self.memberships@.index(start), &*storage)
                &&& self.memberships@.index(start).serial().subset_of(
                    wcontainers_address_space::serial_allocations::<Memory, _>(address_space),
                )
                &&& self.memberships@.index(start).identity() == own.identity.0
                &&& self.memberships@.index(start).fraction() == own.fraction
                &&& (self.memberships@.index(start).phase() is AtRest || (self.memberships@.index(
                    start,
                ).phase() is InChange && changing))
                &&& 0real < own.fraction < 1real
                &&& own.fraction + crate::common::unowned_fraction(dropped, own.identity.0) <= 1real
            }
        }
    }

    spec fn is_consistent(
        self,
        dropped: Map<Loc, Membership>,
        machine: MachineIdentifier,
        accounting: AllocationAccountingLoc,
    ) -> bool {
        &&& wcontainers_memory_capability_table::address_spaces_are_disjoint(self.capabilities())
        &&& self.fractions@.dom() =~= self.entries@.dom()
        &&& forall|start: u64| #[trigger]
            self.entries@.contains_key(start) ==> self.entry_is_consistent(
                start,
                dropped,
                machine,
                accounting,
            )
    }

    /// Shows that no address space inside the table is under the name of a common one.
    proof fn lemma_inside_is_not_common(
        tracked &self,
        tracked name: &GhostPersistentPointsTo<(), Loc>,
    )
        ensures
            forall|start: u64| #[trigger]
                self.inside_names@.contains_key(start) && self.inside_names@.index(start)@ == Map::<
                    (),
                    Loc,
                >::empty() ==> self.inside_names@.index(start).id() != name.id(),
    {
        if exists|start: u64| #[trigger]
            self.inside_names@.contains_key(start) && self.inside_names@.index(start)@ == Map::<
                (),
                Loc,
            >::empty() && self.inside_names@.index(start).id() == name.id() {
            let start = choose|start: u64| #[trigger]
                self.inside_names@.contains_key(start) && self.inside_names@.index(start)@ == Map::<
                    (),
                    Loc,
                >::empty() && self.inside_names@.index(start).id() == name.id();
            name.agree(self.inside_names.borrow().tracked_borrow(start));
        }
    }

    /// Tells whether a capability at `start` would overlap any capability the table has.
    fn overlaps_any(&self, start: u64, capability: &Space::AddressSpaceCapability) -> (overlap:
        bool)
        requires
            wcontainers_memory_capability_table::address_spaces_are_disjoint(self.capabilities()),
            !self.entries@.contains_key(start),
        ensures
            overlap == !wcontainers_memory_capability_table::address_spaces_are_disjoint(
                self.capabilities().insert(start, *capability),
            ),
        no_unwind
    {
        let length = capability.len();
        // The last address that the placement reaches, or its start when it reaches none.
        let last = if length == 0 {
            start
        } else {
            let end = start as u128 + (length as u128 - 1);
            if end > u64::MAX as u128 {
                u64::MAX
            } else {
                end as u64
            }
        };
        let ghost placed = self.capabilities().insert(start, *capability);
        match self.entries.last_at_most(&last) {
            Some((other_start, other)) => {
                let overlap = overlaps(other_start, &other.capability, start, capability);
                proof {
                    assert(placed.contains_key(other_start) && placed.contains_key(start));
                    if !overlap {
                        assert forall|first: u64, second: u64|
                            #![trigger placed.contains_key(first), placed.contains_key(second)]
                            placed.contains_key(first) && placed.contains_key(second) && first
                                != second implies first + placed.index(first).length() <= second
                            || second + placed.index(second).length() <= first by {
                            let existing = if first == start {
                                second
                            } else {
                                first
                            };
                            if first != start && second != start {
                                assert(self.capabilities().contains_key(first)
                                    && self.capabilities().contains_key(second));
                            } else if existing <= last && existing != other_start {
                                assert(self.capabilities().contains_key(existing)
                                    && self.capabilities().contains_key(other_start));
                            }
                        }
                    }
                }
                overlap
            },
            None => {
                proof {
                    assert forall|first: u64, second: u64|
                        #![trigger placed.contains_key(first), placed.contains_key(second)]
                        placed.contains_key(first) && placed.contains_key(second) && first
                            != second implies first + placed.index(first).length() <= second
                        || second + placed.index(second).length() <= first by {
                        if first != start && second != start {
                            assert(self.capabilities().contains_key(first)
                                && self.capabilities().contains_key(second));
                        }
                    }
                }
                false
            },
        }
    }
}

/// A task's memory capabilities in a B-tree map: any number of address spaces, which the tables of other tasks can have too.
pub struct BTreeMapTable<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>> {
    table: Table<Memory, Space>,
}

/// The table's address spaces with what it dropped, and the machine and accounting of allocations they all belong to.
struct Table<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>> {
    // VERUS: no mutable borrow of a field of a type with a type invariant, so what the table has is moved out and put in again.
    inner: Option<Inner<Memory, Space>>,
    /// What the table dropped of each common address space, with what it accounted for of other tables' drops.
    #[allow(dead_code, reason = "only Verus reads a proof-only field")]
    dropped: Tracked<Map<Loc, Membership>>,
    #[allow(dead_code, reason = "only Verus reads a ghost field")]
    machine: Ghost<MachineIdentifier>,
    #[allow(dead_code, reason = "only Verus reads a ghost field")]
    accounting: Ghost<AllocationAccountingLoc>,
}

impl<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>> Table<Memory, Space> {
    #[verifier::type_invariant]
    spec fn is_consistent(&self) -> bool {
        &&& crate::common::dropped_is_consistent(self.dropped@)
        &&& self.inner matches Some(inner) ==> inner.is_consistent(
            self.dropped@,
            self.machine@,
            self.accounting@,
        )
    }

    /// Moves what the table has out of it, which leaves a table that reads as empty.
    fn take_inner(&mut self) -> (inner: Option<Inner<Memory, Space>>)
        ensures
            inner == old(self).inner,
            final(self).inner is None,
            final(self).dropped == old(self).dropped,
            final(self).machine == old(self).machine,
            final(self).accounting == old(self).accounting,
        no_unwind
    {
        proof {
            use_type_invariant(&*self);
        }
        let mut inner = None;
        core::mem::swap(&mut self.inner, &mut inner);
        inner
    }
}

impl<
    Memory: wcontainers_memory::Memory,
    Space: AddressSpace<Memory>,
> MachineOwned for BTreeMapTable<Memory, Space> {
    closed spec fn machine(&self) -> MachineIdentifier {
        self.table.machine@
    }
}

/// Tells whether a capability at `start` would overlap one at another start.
fn overlaps<Capability: AddressSpaceCapability>(
    other_start: u64,
    other: &Capability,
    start: u64,
    capability: &Capability,
) -> (overlap: bool)
    ensures
        overlap == !(other_start + other.length() <= start || start + capability.length()
            <= other_start),
    no_unwind
{
    !(other_start as u128 + other.len() as u128 <= start as u128 || start as u128
        + capability.len() as u128 <= other_start as u128)
}

/// Shows that a table with one capability is disjoint.
proof fn lemma_one_placement_is_disjoint<Capability: AddressSpaceCapability>(
    start: u64,
    capability: Capability,
)
    ensures
        wcontainers_memory_capability_table::address_spaces_are_disjoint(
            Map::<u64, Capability>::empty().insert(start, capability),
        ),
{
}

impl<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>> CapabilityTable<
    u64,
    Space::AddressSpaceCapability,
    Space,
    PlacementError,
    PlacementError,
    PlacementError,
> for BTreeMapTable<Memory, Space> {
    // VERUS: a statement that is always true is about any value, also one the type invariant does not hold of, so such a value reads as an empty table.
    closed spec fn state(&self) -> Map<u64, Space::AddressSpaceCapability> {
        match self.table.inner {
            Some(inner) if self.table.is_consistent() => inner.capabilities(),
            _ => Map::empty(),
        }
    }

    /// The identity of a config is what names its address space, made when a table was given it by `create`.
    closed spec fn configs(&self) -> Map<u64, CapabilityConfigFraction<Space>> {
        match self.table.inner {
            Some(inner) if self.table.is_consistent() => inner.configs(),
            _ => Map::empty(),
        }
    }

    closed spec fn unowned_fraction(&self, identity: CapabilityConfigLoc) -> real {
        crate::common::unowned_fraction(self.table.dropped@, identity.0)
    }

    closed spec fn create_requirements(&self, identifier: u64, config: Space) -> bool {
        &&& config.machine() == self.table.machine@
        &&& config.account().accounting() == self.table.accounting@
        &&& config.is_accounted_for()
        &&& self.state().contains_key(identifier) && self.configs().index(identifier).fraction
            + self.unowned_fraction(self.configs().index(identifier).identity) < 1real
            ==> wcontainers_address_space::serial_allocations::<Memory, _>(config).subset_of(
            wcontainers_address_space::serial_allocations::<Memory, _>(
                self.configs().index(identifier).config,
            ),
        )
    }

    /// A change that another table may see gains no Serial allocation, since that table's own config would lack it.
    closed spec fn shared_change_requirements(after: Space, before: Space) -> bool {
        wcontainers_address_space::serial_allocations::<Memory, _>(after).subset_of(
            wcontainers_address_space::serial_allocations::<Memory, _>(before),
        )
    }

    closed spec fn duplicate_from_requirements(&self, other: &Self) -> bool {
        other.table.machine@ == self.table.machine@ && other.table.accounting@
            == self.table.accounting@
    }

    closed spec fn ensures_on_change(&self, after: &Self) -> bool {
        after.table.machine@ == self.table.machine@ && after.table.accounting@
            == self.table.accounting@
    }

    open spec fn ensures_on_duplicate(
        capability: Space::AddressSpaceCapability,
        kept: Space::AddressSpaceCapability,
        copy: Space::AddressSpaceCapability,
    ) -> bool {
        kept == capability && copy == capability
    }

    /// Memory can run out whenever the table grows.
    open spec fn create_failure_is_applicable(
        &self,
        identifier: u64,
        config: Space,
        failure: PlacementError,
    ) -> bool {
        wcontainers_memory_capability_table::placement_failure_is_applicable(
            self.state(),
            identifier,
            config.capability(),
            failure,
        )
    }

    open spec fn duplicate_within_failure_is_applicable(
        &self,
        new_identifier: u64,
        capability: Space::AddressSpaceCapability,
        failure: PlacementError,
    ) -> bool {
        wcontainers_memory_capability_table::placement_failure_is_applicable(
            self.state(),
            new_identifier,
            capability,
            failure,
        )
    }

    /// Memory can run out whenever the table grows or a second task is given an address space, and the count of tables can be full.
    open spec fn duplicate_from_failure_is_applicable(
        &self,
        new_identifier: u64,
        capability: Space::AddressSpaceCapability,
        failure: PlacementError,
    ) -> bool {
        wcontainers_memory_capability_table::placement_failure_is_applicable(
            self.state(),
            new_identifier,
            capability,
            failure,
        )
    }

    fn create(&mut self, identifier: u64, config: Space) -> (created: Result<
        (),
        (CreateError<PlacementError>, Space),
    >) {
        proof {
            use_type_invariant(&self.table);
            config.lemma_always_true();
        }
        let mut inner = match self.table.take_inner() {
            Some(inner) => inner,
            None => {
                proof {
                    lemma_one_placement_is_disjoint(identifier, config.capability());
                }
                return Err((CreateError::Failed(PlacementError::OutOfMemory), config));
            },
        };
        if inner.entries.get(&identifier).is_some() {
            self.table.inner = Some(inner);
            return Err((CreateError::IdentifierTaken, config));
        }
        let overlap = inner.overlaps_any(identifier, config.as_capability());
        // A table is only read during its own change, so no placement finds a change in progress; nothing is placed.
        if overlap || inner.changing.is_some() {
            self.table.inner = Some(inner);
            return Err(
                (
                    CreateError::Failed(
                        if overlap {
                            PlacementError::Overlap
                        } else {
                            PlacementError::OutOfMemory
                        },
                    ),
                    config,
                ),
            );
        }
        let capability = config.as_capability().clone();
        let ghost address_space = config;
        let ghost before = inner;
        let (cell, Tracked(permission)) = PCell::new(Kept::Inside(config));
        match inner.entries.insert(identifier, Entry { capability, address_space: cell }) {
            Ok(_) => {
                // What names the address space from now on is made here, which executes nothing.
                let tracked (inside_name, _) = GhostMapAuth::<(), Loc>::new(Map::empty());
                let ghost identity = inside_name.id();
                proof {
                    // The name is new, so the table dropped nothing under it.
                    if self.table.dropped@.contains_key(identity) {
                        self.table.dropped.borrow().tracked_borrow(identity).name.agree(
                            &inside_name,
                        );
                    }
                    inner.permissions.borrow_mut().tracked_insert(identifier, permission);
                    inner.inside_names.borrow_mut().tracked_insert(identifier, inside_name);
                }
                inner.fractions = Ghost(
                    inner.fractions@.insert(
                        identifier,
                        CapabilityConfigFraction {
                            config: address_space,
                            identity: CapabilityConfigLoc(identity),
                            fraction: 1real,
                        },
                    ),
                );
                proof {
                    assert(inner.capabilities() =~= before.capabilities().insert(
                        identifier,
                        capability,
                    ));
                    assert forall|start: u64| #[trigger]
                        inner.entries@.contains_key(start) implies inner.entry_is_consistent(
                        start,
                        self.table.dropped@,
                        self.table.machine@,
                        self.table.accounting@,
                    ) by {
                        if start != identifier {
                            assert(before.entry_is_consistent(
                                start,
                                self.table.dropped@,
                                self.table.machine@,
                                self.table.accounting@,
                            ));
                        } else {
                            assert(inner.entry_is_consistent(
                                identifier,
                                self.table.dropped@,
                                self.table.machine@,
                                self.table.accounting@,
                            ));
                        }
                    }
                }
                self.table.inner = Some(inner);
                proof {
                    assert(self.state().remove(identifier) =~= old(self).state());
                    assert(self.configs().remove(identifier) =~= old(self).configs().remove(
                        identifier,
                    ));
                }
                Ok(())
            },
            Err(entry) => {
                // No memory is left for the table to grow.
                let config = match entry.address_space.into_inner(Tracked(permission)) {
                    Kept::Inside(config) => config,
                    Kept::Common(_) => vstd::pervasive::unreached(),
                };
                self.table.inner = Some(inner);
                proof {
                    assert(self.state() =~= old(self).state());
                    assert(self.configs() =~= old(self).configs());
                }
                Err((CreateError::Failed(PlacementError::OutOfMemory), config))
            },
        }
    }

    fn get(&self, identifier: &u64) -> (capability: Option<&Space::AddressSpaceCapability>) {
        proof {
            use_type_invariant(&self.table);
        }
        match &self.table.inner {
            Some(inner) => match inner.entries.get(identifier) {
                Some(entry) => Some(&entry.capability),
                None => None,
            },
            None => None,
        }
    }

    fn drop(&mut self, identifier: &u64) -> (config: Option<Space>) {
        proof {
            use_type_invariant(&self.table);
        }
        let mut inner = match self.table.take_inner() {
            Some(inner) => inner,
            None => {
                proof {
                    assert(self.state() =~= old(self).state().remove(*identifier));
                    assert(self.configs() =~= old(self).configs().remove(*identifier));
                }
                return None;
            },
        };
        if inner.changing.is_some() {
            // A table is only read during its own change, so no drop finds a change in progress; it has no address space to give.
            let _ = inner.entries.remove(identifier);
            inner.fractions = Ghost(inner.fractions@.remove(*identifier));
            self.table.inner = Some(inner);
            proof {
                assert(self.state() =~= old(self).state().remove(*identifier));
                assert(self.configs() =~= old(self).configs().remove(*identifier));
            }
            return None;
        }
        let ghost before = inner;
        match inner.entries.remove(identifier) {
            None => {
                self.table.inner = Some(inner);
                proof {
                    assert(self.state() =~= old(self).state().remove(*identifier));
                    assert(self.configs() =~= old(self).configs().remove(*identifier));
                }
                None
            },
            Some(entry) => {
                inner.fractions = Ghost(inner.fractions@.remove(*identifier));
                let tracked permission = inner.permissions.borrow_mut().tracked_remove(*identifier);
                match entry.address_space.into_inner(Tracked(permission)) {
                    Kept::Inside(address_space) => {
                        proof {
                            address_space.lemma_always_true();
                            assert forall|start: u64| #[trigger]
                                inner.entries@.contains_key(
                                    start,
                                ) implies inner.entry_is_consistent(
                                start,
                                self.table.dropped@,
                                self.table.machine@,
                                self.table.accounting@,
                            ) by {
                                assert(before.entry_is_consistent(
                                    start,
                                    self.table.dropped@,
                                    self.table.machine@,
                                    self.table.accounting@,
                                ));
                            }
                            assert(wcontainers_memory_capability_table::address_spaces_are_disjoint(
                                inner.capabilities(),
                            ));
                        }
                        self.table.inner = Some(inner);
                        proof {
                            assert(self.state() =~= old(self).state().remove(*identifier));
                            assert(self.configs() =~= old(self).configs().remove(*identifier));
                        }
                        Some(address_space)
                    },
                    Kept::Common(storage) => {
                        let tracked membership = inner.memberships.borrow_mut().tracked_remove(
                            *identifier,
                        );
                        let ghost identity = membership.identity();
                        proof {
                            inner.lemma_inside_is_not_common(&membership.name);
                        }
                        let given = drop_address_space(
                            storage,
                            Tracked(membership),
                            Tracked(self.table.dropped.borrow_mut()),
                            Tracked(inner.memberships.borrow()),
                        );
                        proof {
                            if given is Some {
                                given->0.lemma_always_true();
                            }
                            assert forall|start: u64| #[trigger]
                                inner.entries@.contains_key(
                                    start,
                                ) implies inner.entry_is_consistent(
                                start,
                                self.table.dropped@,
                                self.table.machine@,
                                self.table.accounting@,
                            ) by {
                                assert(before.entry_is_consistent(
                                    start,
                                    old(self).table.dropped@,
                                    self.table.machine@,
                                    self.table.accounting@,
                                ));
                                let own = inner.fractions@.index(start);
                                if own.fraction != 1real && own.identity.0 == identity {
                                    assert(inner.memberships@.contains_key(start)
                                        && crate::common::is_entry_of(
                                        inner.memberships@.index(start),
                                        identity,
                                    ));
                                }
                                if own.fraction == 1real {
                                    assert(inner.inside_names@.contains_key(start));
                                }
                            }
                        }
                        self.table.inner = Some(inner);
                        proof {
                            assert(self.state() =~= old(self).state().remove(*identifier));
                            assert(self.configs() =~= old(self).configs().remove(*identifier));
                        }
                        given
                    },
                }
            },
        }
    }

    #[allow(unused_variables, reason = "only the specification reads it, which a build without Verus drops")]
    fn change<
        Output,
        Work: for <'change>InfallibleClosure<(&'change Self, &'change mut Space), Output = Output>,
    >(&mut self, identifier: &u64, work: Work) -> (changed: Result<
        Output,
        (AnotherTableChangesConfig, Work),
    >) {
        proof {
            use_type_invariant(&self.table);
        }
        let mut inner = match self.table.take_inner() {
            Some(inner) => inner,
            None => {
                return Err((AnotherTableChangesConfig, work));
            },
        };
        if inner.changing.is_some() {
            // A table is only read during its own change, so no change finds one in progress; the table is as it was.
            self.table.inner = Some(inner);
            return Err((AnotherTableChangesConfig, work));
        }
        let ghost own = inner.fractions@.index(*identifier);
        let inside = match inner.entries.get(identifier) {
            Some(entry) => match entry.address_space.borrow(
                Tracked(inner.permissions.borrow().tracked_borrow(*identifier)),
            ) {
                Kept::Inside(_) => true,
                Kept::Common(_) => false,
            },
            None => vstd::pervasive::unreached(),
        };
        inner.changing = Some(*identifier);
        if inside {
            // No other task has it: the work runs on the address space in this table, and nothing that another core reaches is touched.
            let tracked mut permission = inner.permissions.borrow_mut().tracked_remove(*identifier);
            self.table.inner = Some(inner);
            let ghost table_in_change = *self;
            let ghost before = own.config;
            proof {
                before.lemma_always_true();
                assert(table_in_change.state() =~= old(self).state());
            }
            let output = match &self.table.inner {
                Some(inner) => match inner.entries.get(identifier) {
                    Some(entry) => match entry.address_space.borrow_mut(Tracked(&mut permission)) {
                        Kept::Inside(address_space) => work.call((&*self, address_space)),
                        Kept::Common(_) => vstd::pervasive::unreached(),
                    },
                    None => vstd::pervasive::unreached(),
                },
                None => vstd::pervasive::unreached(),
            };
            let ghost after: Space = (*permission.value())->Inside_0;
            proof {
                assert(exists|config: &mut Space|
                    *config == before && *final(config) == after && #[trigger] work.ensures(
                        (&table_in_change, config),
                        output,
                    ));
                after.lemma_always_true();
            }
            let mut inner = match self.table.take_inner() {
                Some(inner) => inner,
                None => vstd::pervasive::unreached(),
            };
            proof {
                inner.permissions.borrow_mut().tracked_insert(*identifier, permission);
            }
            inner.fractions = Ghost(
                inner.fractions@.insert(
                    *identifier,
                    CapabilityConfigFraction { config: after, ..own },
                ),
            );
            inner.changing = None;
            self.table.inner = Some(inner);
            proof {
                assert(self.state() =~= old(self).state());
            }
            Ok(output)
        } else {
            let begun = match inner.entries.get(identifier) {
                Some(entry) => match entry.address_space.borrow(
                    Tracked(inner.permissions.borrow().tracked_borrow(*identifier)),
                ) {
                    Kept::Common(storage) => begin_change(
                        storage,
                        Tracked(inner.memberships.borrow_mut().tracked_borrow_mut(*identifier)),
                        Tracked(self.table.dropped.borrow()),
                    ),
                    Kept::Inside(_) => vstd::pervasive::unreached(),
                },
                None => vstd::pervasive::unreached(),
            };
            match begun {
                Err(another_table_changes_config) => {
                    // Another task's change is in progress: nothing changed, and the work goes to the caller again.
                    inner.changing = None;
                    self.table.inner = Some(inner);
                    proof {
                        assert(self.state() =~= old(self).state());
                        assert(self.configs() =~= old(self).configs());
                    }
                    Err((another_table_changes_config, work))
                },
                Ok(permission) => {
                    let tracked mut permission = permission.get();
                    self.table.inner = Some(inner);
                    let ghost table_in_change = *self;
                    let ghost before: Space = (*permission.value())->0;
                    proof {
                        before.lemma_always_true();
                        assert(table_in_change.state() =~= old(self).state());
                    }
                    // The work runs on the address space where it is, in the common storage.
                    let output = match &self.table.inner {
                        Some(inner) => match inner.entries.get(identifier) {
                            Some(entry) => match entry.address_space.borrow(
                                Tracked(inner.permissions.borrow().tracked_borrow(*identifier)),
                            ) {
                                Kept::Common(storage) => match storage.address_space.borrow_mut(
                                    Tracked(&mut permission),
                                ) {
                                    Some(address_space) => work.call((&*self, address_space)),
                                    None => vstd::pervasive::unreached(),
                                },
                                Kept::Inside(_) => vstd::pervasive::unreached(),
                            },
                            None => vstd::pervasive::unreached(),
                        },
                        None => vstd::pervasive::unreached(),
                    };
                    let ghost after: Space = (*permission.value())->0;
                    proof {
                        assert(exists|config: &mut Space|
                            *config == before && *final(config) == after && #[trigger] work.ensures(
                                (&table_in_change, config),
                                output,
                            ));
                        after.lemma_always_true();
                    }
                    let mut inner = match self.table.take_inner() {
                        Some(inner) => inner,
                        None => vstd::pervasive::unreached(),
                    };
                    proof {
                        // A change that gains a Serial allocation is made only by a table that has all of the address space with what it dropped.
                        let membership = inner.memberships@.index(*identifier);
                        assert(membership.serial()
                            == wcontainers_address_space::serial_allocations::<Memory, _>(before));
                        if !wcontainers_address_space::serial_allocations::<Memory, _>(
                            after,
                        ).subset_of(membership.serial()) {
                            assert(!Self::shared_change_requirements(after, before));
                            assert(own.fraction + old(self).unowned_fraction(own.identity)
                                == 1real);
                        }
                    }
                    match inner.entries.get(identifier) {
                        Some(entry) => match entry.address_space.borrow(
                            Tracked(inner.permissions.borrow().tracked_borrow(*identifier)),
                        ) {
                            Kept::Common(storage) => end_change(
                                storage,
                                Tracked(
                                    inner.memberships.borrow_mut().tracked_borrow_mut(*identifier),
                                ),
                                Tracked(permission),
                                Tracked(self.table.dropped.borrow()),
                            ),
                            Kept::Inside(_) => vstd::pervasive::unreached(),
                        },
                        None => vstd::pervasive::unreached(),
                    }
                    inner.fractions = Ghost(
                        inner.fractions@.insert(
                            *identifier,
                            CapabilityConfigFraction { config: after, ..own },
                        ),
                    );
                    inner.changing = None;
                    self.table.inner = Some(inner);
                    proof {
                        assert(self.state() =~= old(self).state());
                    }
                    Ok(output)
                },
            }
        }
    }

    // TODO: register the context's waker in the storage and answer `Pending` while another table's change is in progress,
    // once `Context::waker`, the clone of a `Waker` and `Waker::wake` are described as never unwinding.
    /// Returns `Ready` and reads nothing, since a hint with no waker to wake would lose a wake-up.
    #[allow(unused_variables, reason = "nothing is read until a waker can be kept")]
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
        use_type_invariant(&self.table);
        use_type_invariant(&other.table);
        let identity = self.configs().index(identifier).identity.0;
        if other.table.dropped@.contains_key(identity) {
            let tracked inner = self.table.inner.tracked_borrow();
            if inner.fractions@.index(identifier).fraction == 1real {
                // The address space is inside the table, so no table dropped any of it.
                other.table.dropped.borrow().tracked_borrow(identity).name.agree(
                    inner.inside_names.borrow().tracked_borrow(identifier),
                );
            } else {
                let tracked membership = inner.memberships.borrow().tracked_borrow(identifier);
                inner.lemma_inside_is_not_common(&membership.name);
                let tracked dropped = other.table.dropped.borrow_mut().tracked_remove(identity);
                crate::common::account_for_dropped(
                    inner.permissions.borrow().tracked_borrow(
                        identifier,
                    ).borrow().tracked_storage(),
                    membership,
                    self.table.dropped.borrow_mut(),
                    dropped,
                    inner.memberships.borrow(),
                    credit,
                );
            }
            assert(self.state() =~= old(self).state());
            assert(self.configs() =~= old(self).configs());
            assert(other.state() =~= old(other).state());
            assert(other.configs() =~= old(other).configs());
        }
    }

    /// Keeps the same address space under a second start in the common storage that both starts reach, as one that another task has too.
    #[allow(unused_variables, reason = "only proof code reads it, which a build without Verus drops")]
    fn duplicate_within(&mut self, identifier: &u64, new_identifier: u64) -> (duplicated: Result<
        (),
        DuplicateWithinError<PlacementError>,
    >) {
        proof {
            use_type_invariant(&self.table);
        }
        // Every reason to place nothing is looked for first, with the table as it is.
        match &self.table.inner {
            Some(inner) => {
                let held = match inner.entries.get(identifier) {
                    Some(held) => held,
                    None => {
                        return Err(DuplicateWithinError::NothingHeld);
                    },
                };
                if inner.entries.get(&new_identifier).is_some() {
                    return Err(DuplicateWithinError::IdentifierTaken);
                }
                if inner.overlaps_any(new_identifier, &held.capability) {
                    return Err(DuplicateWithinError::Failed(PlacementError::Overlap));
                }
                // A table is only read during its own change, so no copy finds a change in progress; nothing is placed.

                if inner.changing.is_some() {
                    return Err(DuplicateWithinError::Failed(PlacementError::OutOfMemory));
                }
            },
            None => {
                return Err(DuplicateWithinError::NothingHeld);
            },
        }
        let mut inner = match self.table.take_inner() {
            Some(inner) => inner,
            None => vstd::pervasive::unreached(),
        };
        let ghost own = inner.fractions@.index(*identifier);
        let ghost before = inner;
        proof {
            own.config.lemma_always_true();
        }
        // What can fail is done before the table changes: the storage for a first copy, and the new entry.
        let prepared = match inner.entries.get(identifier) {
            Some(held) => match held.address_space.borrow(
                Tracked(inner.permissions.borrow().tracked_borrow(*identifier)),
            ) {
                Kept::Inside(_) => match make_storage::<Memory, Space>(Ghost(own.config)) {
                    Ok((storage, making)) => {
                        let for_new_start = storage.clone();
                        Some((held.capability.clone(), for_new_start, Some((storage, making))))
                    },
                    Err(_) => None,
                },
                Kept::Common(storage) => Some((held.capability.clone(), storage.clone(), None)),
            },
            None => vstd::pervasive::unreached(),
        };
        let (copy, for_new_start, first): (
            Space::AddressSpaceCapability,
            Arc<CommonAddressSpace<Memory, Space>>,
            Option<(Arc<CommonAddressSpace<Memory, Space>>, Tracked<Making<Space>>)>,
        ) = match prepared {
            Some(prepared) => prepared,
            None => {
                self.table.inner = Some(inner);
                proof {
                    assert(self.state() =~= old(self).state());
                    assert(self.configs() =~= old(self).configs());
                }
                return Err(DuplicateWithinError::Failed(PlacementError::OutOfMemory));
            },
        };
        let ghost copied = copy;
        let (cell, Tracked(new_permission)) = PCell::new(Kept::Common(for_new_start));
        if inner.entries.insert(
            new_identifier,
            Entry { capability: copy, address_space: cell },
        ).is_err() {
            // No memory is left for the table to grow: the new entry and the new storage are dropped, and the table is as it was.
            self.table.inner = Some(inner);
            proof {
                assert(self.state() =~= old(self).state());
                assert(self.configs() =~= old(self).configs());
            }
            return Err(DuplicateWithinError::Failed(PlacementError::OutOfMemory));
        }
        proof {
            inner.permissions.borrow_mut().tracked_insert(new_identifier, new_permission);
        }
        match first {
            Some((storage, making)) => {
                // The first time the address space is under a second start: it moves into the common storage.
                let tracked inside_name = inner.inside_names.borrow_mut().tracked_remove(
                    *identifier,
                );
                match inner.entries.get(identifier) {
                    Some(held) => {
                        let kept = held.address_space.replace(
                            Tracked(inner.permissions.borrow_mut().tracked_borrow_mut(*identifier)),
                            Kept::Common(storage),
                        );
                        match kept {
                            Kept::Inside(address_space) => match held.address_space.borrow(
                                Tracked(inner.permissions.borrow().tracked_borrow(*identifier)),
                            ) {
                                Kept::Common(storage) => {
                                    let Tracked(memberships) = fill_storage(
                                        storage,
                                        address_space,
                                        making,
                                        Tracked(inside_name),
                                    );
                                    let tracked (first_membership, second_membership) = memberships;
                                    proof {
                                        inner.memberships.borrow_mut().tracked_insert(
                                            *identifier,
                                            first_membership,
                                        );
                                        inner.memberships.borrow_mut().tracked_insert(
                                            new_identifier,
                                            second_membership,
                                        );
                                    }
                                },
                                Kept::Inside(_) => vstd::pervasive::unreached(),
                            },
                            Kept::Common(_) => vstd::pervasive::unreached(),
                        }
                    },
                    None => vstd::pervasive::unreached(),
                }
            },
            None => {
                let added = match inner.entries.get(identifier) {
                    Some(held) => match held.address_space.borrow(
                        Tracked(inner.permissions.borrow().tracked_borrow(*identifier)),
                    ) {
                        Kept::Common(storage) => add_table(
                            storage,
                            Tracked(inner.memberships.borrow_mut().tracked_borrow_mut(*identifier)),
                            Tracked(self.table.dropped.borrow()),
                        ),
                        Kept::Inside(_) => vstd::pervasive::unreached(),
                    },
                    None => vstd::pervasive::unreached(),
                };
                match added {
                    Ok(membership) => {
                        proof {
                            inner.memberships.borrow_mut().tracked_insert(
                                new_identifier,
                                membership.get(),
                            );
                        }
                    },
                    Err(_) => {
                        // The count of tables is full, which no memory is enough for: the new entry is removed again.
                        let _ = inner.entries.remove(&new_identifier);
                        proof {
                            assert(inner.entries@ =~= before.entries@);
                            assert forall|start: u64| #[trigger]
                                inner.entries@.contains_key(
                                    start,
                                ) implies inner.entry_is_consistent(
                                start,
                                self.table.dropped@,
                                self.table.machine@,
                                self.table.accounting@,
                            ) by {
                                assert(before.entry_is_consistent(
                                    start,
                                    self.table.dropped@,
                                    self.table.machine@,
                                    self.table.accounting@,
                                ));
                            }
                        }
                        self.table.inner = Some(inner);
                        proof {
                            assert(self.state() =~= old(self).state());
                            assert(self.configs() =~= old(self).configs());
                        }
                        return Err(DuplicateWithinError::Failed(PlacementError::OutOfMemory));
                    },
                }
            },
        }
        inner.fractions = Ghost(
            inner.fractions@.insert(
                *identifier,
                CapabilityConfigFraction {
                    fraction: inner.memberships@.index(*identifier).fraction(),
                    ..own
                },
            ).insert(
                new_identifier,
                CapabilityConfigFraction {
                    fraction: inner.memberships@.index(new_identifier).fraction(),
                    ..own
                },
            ),
        );
        proof {
            assert(inner.capabilities() =~= before.capabilities().insert(new_identifier, copied));
            assert forall|start: u64| #[trigger]
                inner.entries@.contains_key(start) implies inner.entry_is_consistent(
                start,
                self.table.dropped@,
                self.table.machine@,
                self.table.accounting@,
            ) by {
                if start != new_identifier {
                    assert(before.entry_is_consistent(
                        start,
                        self.table.dropped@,
                        self.table.machine@,
                        self.table.accounting@,
                    ));
                }
                assert(before.entry_is_consistent(
                    *identifier,
                    self.table.dropped@,
                    self.table.machine@,
                    self.table.accounting@,
                ));
                if start == *identifier || start == new_identifier {
                    assert(inner.entry_is_consistent(
                        start,
                        self.table.dropped@,
                        self.table.machine@,
                        self.table.accounting@,
                    ));
                }
            }
        }
        self.table.inner = Some(inner);
        proof {
            assert(self.state() =~= old(self).state().insert(
                *identifier,
                old(self).state().index(*identifier),
            ).insert(new_identifier, old(self).state().index(*identifier)));
            assert(self.configs().remove(new_identifier) =~= old(self).configs().remove(
                new_identifier,
            ).insert(*identifier, self.configs().index(*identifier)));
        }
        Ok(())
    }

    #[allow(unused_variables, reason = "only the specification reads it, which a build without Verus drops")]
    fn duplicate_from(
        &mut self,
        other: &mut Self,
        identifier: &u64,
        new_identifier: u64,
    ) -> (duplicated: Result<(), DuplicateFromError<PlacementError>>) {
        proof {
            use_type_invariant(&self.table);
            use_type_invariant(&other.table);
        }
        // Every reason to give nothing is looked for first, with both tables as they are.
        match &other.table.inner {
            Some(giver) => {
                let given = match giver.entries.get(identifier) {
                    Some(given) => given,
                    None => {
                        return Err(DuplicateFromError::NothingHeld);
                    },
                };
                match &self.table.inner {
                    Some(inner) => {
                        if inner.entries.get(&new_identifier).is_some() {
                            return Err(DuplicateFromError::IdentifierTaken);
                        }
                        if inner.overlaps_any(new_identifier, &given.capability) {
                            return Err(DuplicateFromError::Failed(PlacementError::Overlap));
                        }
                        // A table is only read during its own change, so no copy finds a change in progress; nothing is given.

                        if inner.changing.is_some() || giver.changing.is_some() {
                            return Err(DuplicateFromError::Failed(PlacementError::OutOfMemory));
                        }
                    },
                    None => {
                        proof {
                            lemma_one_placement_is_disjoint(new_identifier, given.capability);
                        }
                        return Err(DuplicateFromError::Failed(PlacementError::OutOfMemory));
                    },
                }
            },
            None => {
                return Err(DuplicateFromError::NothingHeld);
            },
        }
        let mut inner = match self.table.take_inner() {
            Some(inner) => inner,
            None => vstd::pervasive::unreached(),
        };
        let mut giver = match other.table.take_inner() {
            Some(giver) => giver,
            None => vstd::pervasive::unreached(),
        };
        let ghost given_before = giver.fractions@.index(*identifier);
        let ghost before = inner;
        let ghost giver_before = giver;
        proof {
            given_before.config.lemma_always_true();
        }
        // What can fail is done before either table changes: the storage for a first copy, and the new entry of this table.
        let prepared = match giver.entries.get(identifier) {
            Some(given) => match given.address_space.borrow(
                Tracked(giver.permissions.borrow().tracked_borrow(*identifier)),
            ) {
                Kept::Inside(_) => match make_storage::<Memory, Space>(Ghost(given_before.config)) {
                    Ok((storage, making)) => {
                        let for_this_table = storage.clone();
                        Some((given.capability.clone(), for_this_table, Some((storage, making))))
                    },
                    Err(_) => None,
                },
                Kept::Common(storage) => Some((given.capability.clone(), storage.clone(), None)),
            },
            None => vstd::pervasive::unreached(),
        };
        let (copy, for_this_table, first): (
            Space::AddressSpaceCapability,
            Arc<CommonAddressSpace<Memory, Space>>,
            Option<(Arc<CommonAddressSpace<Memory, Space>>, Tracked<Making<Space>>)>,
        ) = match prepared {
            Some(prepared) => prepared,
            None => {
                self.table.inner = Some(inner);
                other.table.inner = Some(giver);
                proof {
                    assert(self.state() =~= old(self).state());
                    assert(self.configs() =~= old(self).configs());
                    assert(other.state() =~= old(other).state());
                    assert(other.configs() =~= old(other).configs());
                }
                return Err(DuplicateFromError::Failed(PlacementError::OutOfMemory));
            },
        };
        let ghost copied = copy;
        let (cell, Tracked(new_permission)) = PCell::new(Kept::Common(for_this_table));
        if inner.entries.insert(
            new_identifier,
            Entry { capability: copy, address_space: cell },
        ).is_err() {
            // No memory is left for the table to grow: the new entry and the new storage are dropped, and no table changed.
            self.table.inner = Some(inner);
            other.table.inner = Some(giver);
            proof {
                assert(self.state() =~= old(self).state());
                assert(self.configs() =~= old(self).configs());
                assert(other.state() =~= old(other).state());
                assert(other.configs() =~= old(other).configs());
            }
            return Err(DuplicateFromError::Failed(PlacementError::OutOfMemory));
        }
        proof {
            inner.permissions.borrow_mut().tracked_insert(new_identifier, new_permission);
        }
        match first {
            Some((storage, making)) => {
                // The first time a second task gets it: the address space moves into the common storage.
                let tracked inside_name = giver.inside_names.borrow_mut().tracked_remove(
                    *identifier,
                );
                proof {
                    // The address space was inside the other table, so this table dropped nothing of it.
                    if self.table.dropped@.contains_key(inside_name.id()) {
                        self.table.dropped.borrow().tracked_borrow(inside_name.id()).name.agree(
                            &inside_name,
                        );
                    }
                }
                match giver.entries.get(identifier) {
                    Some(given) => {
                        let kept = given.address_space.replace(
                            Tracked(giver.permissions.borrow_mut().tracked_borrow_mut(*identifier)),
                            Kept::Common(storage),
                        );
                        match kept {
                            Kept::Inside(address_space) => match given.address_space.borrow(
                                Tracked(giver.permissions.borrow().tracked_borrow(*identifier)),
                            ) {
                                Kept::Common(storage) => {
                                    let Tracked(memberships) = fill_storage(
                                        storage,
                                        address_space,
                                        making,
                                        Tracked(inside_name),
                                    );
                                    let tracked (first_membership, second_membership) = memberships;
                                    proof {
                                        giver.memberships.borrow_mut().tracked_insert(
                                            *identifier,
                                            first_membership,
                                        );
                                        inner.memberships.borrow_mut().tracked_insert(
                                            new_identifier,
                                            second_membership,
                                        );
                                    }
                                },
                                Kept::Inside(_) => vstd::pervasive::unreached(),
                            },
                            Kept::Common(_) => vstd::pervasive::unreached(),
                        }
                    },
                    None => vstd::pervasive::unreached(),
                }
            },
            None => {
                let added = match giver.entries.get(identifier) {
                    Some(given) => match given.address_space.borrow(
                        Tracked(giver.permissions.borrow().tracked_borrow(*identifier)),
                    ) {
                        Kept::Common(storage) => add_table(
                            storage,
                            Tracked(giver.memberships.borrow_mut().tracked_borrow_mut(*identifier)),
                            Tracked(self.table.dropped.borrow()),
                        ),
                        Kept::Inside(_) => vstd::pervasive::unreached(),
                    },
                    None => vstd::pervasive::unreached(),
                };
                match added {
                    Ok(membership) => {
                        proof {
                            inner.memberships.borrow_mut().tracked_insert(
                                new_identifier,
                                membership.get(),
                            );
                        }
                    },
                    Err(_) => {
                        // The count of tables is full, which no memory is enough for: the new entry is removed again.
                        let _ = inner.entries.remove(&new_identifier);
                        self.table.inner = Some(inner);
                        other.table.inner = Some(giver);
                        proof {
                            assert(self.state() =~= old(self).state());
                            assert(self.configs() =~= old(self).configs());
                            assert(other.state() =~= old(other).state());
                            assert(other.configs() =~= old(other).configs());
                        }
                        return Err(DuplicateFromError::Failed(PlacementError::OutOfMemory));
                    },
                }
            },
        }
        giver.fractions = Ghost(
            giver.fractions@.insert(
                *identifier,
                CapabilityConfigFraction {
                    fraction: giver.memberships@.index(*identifier).fraction(),
                    ..given_before
                },
            ),
        );
        inner.fractions = Ghost(
            inner.fractions@.insert(
                new_identifier,
                CapabilityConfigFraction {
                    fraction: inner.memberships@.index(new_identifier).fraction(),
                    ..given_before
                },
            ),
        );
        proof {
            assert(inner.capabilities() =~= before.capabilities().insert(new_identifier, copied));
            assert forall|start: u64| #[trigger]
                inner.entries@.contains_key(start) implies inner.entry_is_consistent(
                start,
                self.table.dropped@,
                self.table.machine@,
                self.table.accounting@,
            ) by {
                if start != new_identifier {
                    assert(before.entry_is_consistent(
                        start,
                        self.table.dropped@,
                        self.table.machine@,
                        self.table.accounting@,
                    ));
                } else {
                    assert(inner.entry_is_consistent(
                        new_identifier,
                        self.table.dropped@,
                        self.table.machine@,
                        self.table.accounting@,
                    ));
                }
            }
            assert forall|start: u64| #[trigger]
                giver.entries@.contains_key(start) implies giver.entry_is_consistent(
                start,
                other.table.dropped@,
                other.table.machine@,
                other.table.accounting@,
            ) by {
                if start != *identifier {
                    assert(giver_before.entry_is_consistent(
                        start,
                        other.table.dropped@,
                        other.table.machine@,
                        other.table.accounting@,
                    ));
                } else {
                    assert(giver_before.entry_is_consistent(
                        *identifier,
                        other.table.dropped@,
                        other.table.machine@,
                        other.table.accounting@,
                    ));
                    assert(giver.entry_is_consistent(
                        *identifier,
                        other.table.dropped@,
                        other.table.machine@,
                        other.table.accounting@,
                    ));
                }
            }
        }
        self.table.inner = Some(inner);
        other.table.inner = Some(giver);
        proof {
            assert(other.state() =~= old(other).state());
            assert(self.state() =~= old(self).state().insert(
                new_identifier,
                old(other).state().index(*identifier),
            ));
            assert(self.configs().remove(new_identifier) =~= old(self).configs().remove(
                new_identifier,
            ));
        }
        Ok(())
    }
}

impl<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>> MemoryCapabilityTable<
    Memory,
> for BTreeMapTable<Memory, Space> {
    type AddressSpace = Space;

    /// Makes the table without memory.
    fn new(
        machine: Ghost<MachineIdentifier>,
        allocation_accounting: Ghost<AllocationAccountingLoc>,
    ) -> (made: Result<Self, OutOfMemory>)
        ensures
            made is Ok,
    {
        let made = BTreeMapTable {
            table: Table {
                inner: Some(
                    Inner {
                        entries: BTreeMap::new(),
                        changing: None,
                        fractions: Ghost(Map::empty()),
                        permissions: Tracked(Map::tracked_empty()),
                        inside_names: Tracked(Map::tracked_empty()),
                        memberships: Tracked(Map::tracked_empty()),
                    },
                ),
                dropped: Tracked(Map::tracked_empty()),
                machine,
                accounting: allocation_accounting,
            },
        };
        proof {
            assert(made.state() =~= Map::<u64, Space::AddressSpaceCapability>::empty());
        }
        Ok(made)
    }

    closed spec fn allocation_accounting(&self) -> AllocationAccountingLoc {
        self.table.accounting@
    }

    proof fn lemma_ensures_on_change(&self, after: &Self) {
    }

    proof fn lemma_always_true(&self) {
        assert(self.configs().dom() =~= self.state().dom());
    }

    proof fn lemma_ensures_on_duplicate(
        capability: Space::AddressSpaceCapability,
        kept: Space::AddressSpaceCapability,
        copy: Space::AddressSpaceCapability,
    ) {
    }

    fn lookup(&self, address: u64) -> (found: Option<(u64, &Space::AddressSpaceCapability)>) {
        proof {
            use_type_invariant(&self.table);
        }
        match &self.table.inner {
            Some(inner) => match inner.entries.last_at_most(&address) {
                Some((start, entry)) => {
                    if address - start < entry.capability.len() {
                        Some((start, &entry.capability))
                    } else {
                        proof {
                            // Every address space that starts earlier ends before this one starts.
                            assert forall|other: u64| #[trigger]
                                self.state().contains_key(
                                    other,
                                ) implies !wcontainers_memory_capability_table::spans_address(
                                other,
                                self.state().index(other),
                                address,
                            ) by {
                                if other < start {
                                    assert(self.state().contains_key(other)
                                        && self.state().contains_key(start));
                                }
                            }
                        }
                        None
                    }
                },
                None => None,
            },
            None => None,
        }
    }
}

} // verus!
