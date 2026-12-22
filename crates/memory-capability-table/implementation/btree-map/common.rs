//! The storage of an address space that several tables have, with the proof-only count of those tables.
//!
//! With the address space is kept one number: twice the count of the tables that have it, plus one while a change is in
//! progress. Each operation here is one step on that number. The last table that drops it gets the address space out.
use alloc::sync::Arc;
use core::marker::PhantomData;
use thiserror::Error;
use vstd::atomic_ghost::{atomic_with_ghost, AtomicInvariantPredicate, AtomicU64};
use vstd::cell::pcell::{PCell, PointsTo};
use vstd::cell::CellId;
use vstd::invariant::OpenInvariantCredit;
use vstd::prelude::*;
use vstd::resource::map::{GhostMapAuth, GhostPersistentPointsTo, GhostPointsTo};
use vstd::resource::Loc;
use wcontainers_address_space::{AddressSpace, OutOfMemory};
use wcontainers_capability_table::AnotherTableChangesConfig;
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_core_account::AddressSpaceAccount;
use wcontainers_core_account::AllocationAccountingLoc;
use wcontainers_machine_owned::MachineIdentifier;
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_machine_owned::MachineOwned;
use wcontainers_memory_write_logs::allocation_ownership::AddressSpaceLoc;
use wcontainers_memory_write_logs::memory_allocation::MemoryAllocationLoc;
use wcontainers_standard_library_assumptions::{new_ghost_atomic_u64, try_new_arc};

verus! {

/// What a change in progress adds to the number kept with a common address space: the value of its least significant bit, bit 0.
// https://en.wikipedia.org/wiki/Bit_numbering#Least_significant_bit
const CHANGE_IN_PROGRESS: u64 = 1;

/// What one table adds to the number kept with a common address space: the value of bit 1, the next above the one for a change in progress.
// https://en.wikipedia.org/wiki/Bit_numbering
const ONE_TABLE: u64 = 2;

/// The number kept with a common address space that two tables have, with no change in progress.
const TWO_TABLES: u64 = 2 * ONE_TABLE;

/// The most tables that can have one common address space, which leaves the number space for every table to be adding one more.
const MOST_TABLES: u64 = u64::MAX / (2 * TWO_TABLES);

/// What a table that has a common address space, or dropped it, is doing with it.
// VERUS: the plain build keeps a proof-only type but erases the proof code that reads it, so the unread type is allowed.
#[allow(dead_code, reason = "only proof code reads it, and the plain build has none")]
pub(crate) ghost enum MemberPhase {
    /// The table has the address space and no change of it in progress.
    AtRest,
    /// The table's change of the address space is in progress.
    InChange,
    /// The table found the count of tables full while giving the address space, and has yet to lower the number again.
    Adding,
    /// The table is one of the first two, and the address space is not in the common storage yet.
    Making,
    /// The table dropped the address space while another table had it.
    Dropped,
    /// The table dropped the address space as the last one, and was given the address space.
    GotAddressSpace,
}

/// One table's entry of the count of tables of a common address space: its fraction of the address space, and what it is doing.
// VERUS: the plain build keeps a proof-only type but erases the proof code that reads it, so the unread type is allowed.
#[allow(dead_code, reason = "only proof code reads it, and the plain build has none")]
pub(crate) ghost struct Member {
    pub(crate) fraction: real,
    pub(crate) phase: MemberPhase,
    /// What the Serial allocations of the address space are among while the table counts, which its own value of it has.
    pub(crate) serial: Set<(AddressSpaceLoc, MemoryAllocationLoc)>,
}

/// An entry with the fraction, the phase and the bound of Serial allocations given.
spec fn member(
    fraction: real,
    phase: MemberPhase,
    serial: Set<(AddressSpaceLoc, MemoryAllocationLoc)>,
) -> Member {
    Member { fraction, phase, serial }
}

/// What an entry is counted as.
// VERUS: the plain build keeps a proof-only type but erases the proof code that reads it, so the unread type is allowed.
#[allow(dead_code, reason = "only proof code reads it, and the plain build has none")]
ghost enum Counted {
    /// A table that has the address space.
    Tables,
    /// A table that has yet to lower the number again.
    Adding,
}

spec fn counts_as(member: Member, counted: Counted) -> bool {
    match counted {
        Counted::Tables => !(member.phase is Dropped) && !(member.phase is GotAddressSpace),
        Counted::Adding => member.phase is Adding,
    }
}

/// How many entries numbered below `below` are counted as `counted`.
spec fn count_below(members: Map<nat, Member>, below: nat, counted: Counted) -> nat
    decreases below,
{
    if below == 0 {
        0
    } else {
        let key = (below - 1) as nat;
        count_below(members, key, counted) + own_count(members, key, counted)
    }
}

spec fn own_count(members: Map<nat, Member>, key: nat, counted: Counted) -> nat {
    if members.contains_key(key) && counts_as(members.index(key), counted) {
        1
    } else {
        0
    }
}

/// The fraction of the address space that the entries numbered below `below` have together.
spec fn fraction_below(members: Map<nat, Member>, below: nat) -> real
    decreases below,
{
    if below == 0 {
        0real
    } else {
        let key = (below - 1) as nat;
        fraction_below(members, key) + own_fraction(members, key)
    }
}

spec fn own_fraction(members: Map<nat, Member>, key: nat) -> real {
    if members.contains_key(key) {
        members.index(key).fraction
    } else {
        0real
    }
}

/// Shows that two maps with the same entries below `below` count the same and have the same fraction there.
proof fn lemma_same_below(members: Map<nat, Member>, others: Map<nat, Member>, below: nat)
    requires
        forall|key: nat|
            #![trigger others.contains_key(key)]
            #![trigger members.contains_key(key)]
            key < below ==> others.contains_key(key) == members.contains_key(key) && (
            members.contains_key(key) ==> others.index(key) == members.index(key)),
    ensures
        count_below(others, below, Counted::Tables) == count_below(members, below, Counted::Tables),
        count_below(others, below, Counted::Adding) == count_below(members, below, Counted::Adding),
        fraction_below(others, below) == fraction_below(members, below),
    decreases below,
{
    if below > 0 {
        let key = (below - 1) as nat;
        assert(others.contains_key(key) == members.contains_key(key));
        lemma_same_below(members, others, key);
    }
}

/// Shows that two maps that differ in one entry below `below` differ in their counts and fraction by that entry.
proof fn lemma_one_member_changed(
    members: Map<nat, Member>,
    others: Map<nat, Member>,
    below: nat,
    changed: nat,
)
    requires
        changed < below,
        forall|key: nat|
            #![trigger others.contains_key(key)]
            #![trigger members.contains_key(key)]
            key < below && key != changed ==> others.contains_key(key) == members.contains_key(key)
                && (members.contains_key(key) ==> others.index(key) == members.index(key)),
    ensures
        count_below(others, below, Counted::Tables) + own_count(members, changed, Counted::Tables)
            == count_below(members, below, Counted::Tables) + own_count(
            others,
            changed,
            Counted::Tables,
        ),
        count_below(others, below, Counted::Adding) + own_count(members, changed, Counted::Adding)
            == count_below(members, below, Counted::Adding) + own_count(
            others,
            changed,
            Counted::Adding,
        ),
        fraction_below(others, below) + own_fraction(members, changed) == fraction_below(
            members,
            below,
        ) + own_fraction(others, changed),
    decreases below,
{
    let key = (below - 1) as nat;
    if changed == key {
        lemma_same_below(members, others, key);
    } else {
        assert(others.contains_key(key) == members.contains_key(key));
        lemma_one_member_changed(members, others, key, changed);
    }
}

/// Shows that a count is zero exactly when no entry below `below` is counted.
proof fn lemma_count_is_exact(members: Map<nat, Member>, below: nat, counted: Counted)
    ensures
        count_below(members, below, counted) == 0 <==> forall|key: nat|
            key < below ==> !(#[trigger] members.contains_key(key) && counts_as(
                members.index(key),
                counted,
            )),
    decreases below,
{
    if below > 0 {
        let key = (below - 1) as nat;
        lemma_count_is_exact(members, key, counted);
        if count_below(members, below, counted) == 0 {
            assert forall|other: nat| other < below implies !(#[trigger] members.contains_key(other)
                && counts_as(members.index(other), counted)) by {
                if other < key {
                }
            }
        } else if count_below(members, key, counted) == 0 {
            assert(members.contains_key(key) && counts_as(members.index(key), counted));
        }
    }
}

/// Shows that no more tables are lowering the number again than have the address space.
proof fn lemma_adding_within_tables(members: Map<nat, Member>, below: nat)
    ensures
        count_below(members, below, Counted::Adding) <= count_below(
            members,
            below,
            Counted::Tables,
        ),
    decreases below,
{
    if below > 0 {
        lemma_adding_within_tables(members, (below - 1) as nat);
    }
}

/// Shows that fractions that are all positive add up to zero only when there is no entry.
proof fn lemma_fractions_are_positive(members: Map<nat, Member>, below: nat)
    requires
        forall|key: nat|
            key < below && #[trigger] members.contains_key(key) ==> members.index(key).fraction
                > 0real,
    ensures
        fraction_below(members, below) >= 0real,
        fraction_below(members, below) == 0real ==> forall|key: nat|
            key < below ==> !#[trigger] members.contains_key(key),
    decreases below,
{
    if below > 0 {
        let key = (below - 1) as nat;
        lemma_fractions_are_positive(members, key);
        if fraction_below(members, below) == 0real {
            assert(!members.contains_key(key));
            assert forall|other: nat| other < below implies !#[trigger] members.contains_key(
                other,
            ) by {
                if other < key {
                }
            }
        }
    }
}

/// Shows that when one entry is counted and the count is one, no other entry is counted.
proof fn lemma_only_member_that_counts(
    members: Map<nat, Member>,
    below: nat,
    member: nat,
    counted: Counted,
)
    requires
        member < below,
        members.contains_key(member),
        counts_as(members.index(member), counted),
    ensures
        count_below(members, below, counted) >= 1,
        count_below(members, below, counted) == 1 <==> forall|other: nat|
            other < below && other != member ==> !(#[trigger] members.contains_key(other)
                && counts_as(members.index(other), counted)),
{
    let others = members.remove(member);
    lemma_one_member_changed(members, others, below, member);
    lemma_count_is_exact(others, below, counted);
    if count_below(others, below, counted) == 0 {
        assert forall|other: nat| other < below && other != member implies !(
        #[trigger] members.contains_key(other) && counts_as(members.index(other), counted)) by {
            assert(!(others.contains_key(other) && counts_as(others.index(other), counted)));
        }
    } else {
        let other = choose|other: nat|
            other < below && #[trigger] others.contains_key(other) && counts_as(
                others.index(other),
                counted,
            );
        assert(members.contains_key(other) && other != member);
    }
}

/// Shows that an entry with the whole fraction is the only entry.
proof fn lemma_member_with_whole_fraction(members: Map<nat, Member>, below: nat, member: nat)
    requires
        member < below,
        members.contains_key(member),
        forall|key: nat|
            key < below && #[trigger] members.contains_key(key) ==> members.index(key).fraction
                > 0real,
        fraction_below(members, below) == members.index(member).fraction,
    ensures
        forall|other: nat|
            other < below && other != member ==> !#[trigger] members.contains_key(other),
{
    let others = members.remove(member);
    lemma_one_member_changed(members, others, below, member);
    lemma_fractions_are_positive(others, below);
    assert forall|other: nat|
        other < below && other != member implies !#[trigger] members.contains_key(other) by {
        assert(!others.contains_key(other));
    }
}

/// Shows that one entry has no more than the whole, and less while there is another entry.
proof fn lemma_one_member_within_whole(members: Map<nat, Member>, below: nat, member: nat)
    requires
        members.contains_key(member),
        forall|key: nat| #[trigger]
            members.contains_key(key) ==> key < below && members.index(key).fraction > 0real,
        fraction_below(members, below) == 1real,
    ensures
        members.index(member).fraction <= 1real,
        forall|other: nat|
            other != member && #[trigger] members.contains_key(other) ==> members.index(
                member,
            ).fraction < 1real,
{
    let others = members.remove(member);
    lemma_one_member_changed(members, others, below, member);
    lemma_fractions_are_positive(others, below);
    assert forall|other: nat|
        other != member && #[trigger] members.contains_key(other) implies members.index(
        member,
    ).fraction < 1real by {
        assert(others.contains_key(other));
    }
}

/// Shows that two entries have together no more than the whole, and less while there is a third entry.
proof fn lemma_two_members_within_whole(
    members: Map<nat, Member>,
    below: nat,
    first: nat,
    second: nat,
)
    requires
        first != second,
        members.contains_key(first),
        members.contains_key(second),
        forall|key: nat| #[trigger]
            members.contains_key(key) ==> key < below && members.index(key).fraction > 0real,
        fraction_below(members, below) == 1real,
    ensures
        members.index(first).fraction + members.index(second).fraction <= 1real,
        forall|other: nat|
            other != first && other != second && #[trigger] members.contains_key(other)
                ==> members.index(first).fraction + members.index(second).fraction < 1real,
{
    let without = members.remove(first);
    lemma_one_member_changed(members, without, below, first);
    let others = without.remove(second);
    lemma_one_member_changed(without, others, below, second);
    lemma_fractions_are_positive(others, below);
    assert forall|other: nat|
        other != first && other != second && #[trigger] members.contains_key(
            other,
        ) implies members.index(first).fraction + members.index(second).fraction < 1real by {
        assert(others.contains_key(other));
    }
}

/// What tells one common address space and its count of tables from every other.
// VERUS: the plain build keeps a proof-only type but erases the proof code that reads it, so the unread type is allowed.
#[allow(dead_code, reason = "only proof code reads it, and the plain build has none")]
pub(crate) ghost struct CommonIdentifier<Capability> {
    pub(crate) members: Loc,
    pub(crate) cell: CellId,
    pub(crate) capability: Capability,
    pub(crate) machine: MachineIdentifier,
    pub(crate) accounting: AllocationAccountingLoc,
}

/// The proof-only count of the tables of one common address space, with the right to the address space while no change has it.
// VERUS: the plain build keeps the fields of a proof-only struct but erases the proof code that reads them, so the unread fields are allowed.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct CommonCount<Space> {
    /// Each table's entry, under the number it got when it was given the address space.
    tracked members: GhostMapAuth<nat, Member>,
    /// The right to the storage of the address space, unless a change or the last table has it.
    tracked permission: Option<PointsTo<Option<Space>>>,
    /// The number the next table gets.
    ghost next_member: nat,
    /// The table whose change is in progress.
    ghost change: Option<nat>,
    /// The Serial allocations of the address space at rest, or as the change in progress found it.
    ghost serial: Set<(AddressSpaceLoc, MemoryAllocationLoc)>,
}

/// Whether an address space is the one a common storage was made for, and is accounted for.
pub(crate) open spec fn is_at_rest<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    identifier: CommonIdentifier<Space::AddressSpaceCapability>,
    address_space: Space,
) -> bool {
    &&& address_space.capability() == identifier.capability
    &&& address_space.machine() == identifier.machine
    &&& address_space.account().accounting() == identifier.accounting
    &&& address_space.is_accounted_for()
}

/// Whether the right to a common storage is the one of this address space, with an address space that is accounted for in the storage.
pub(crate) open spec fn is_permission_at_rest<
    Memory: wcontainers_memory::Memory,
    Space: AddressSpace<Memory>,
>(
    identifier: CommonIdentifier<Space::AddressSpaceCapability>,
    permission: PointsTo<Option<Space>>,
) -> bool {
    &&& permission.id() == identifier.cell
    &&& match *permission.value() {
        Some(address_space) => is_at_rest::<Memory, Space>(identifier, address_space),
        None => false,
    }
}

/// The statement that is true of the number kept with a common address space and of its count whenever no step is in progress.
spec fn tables_are_counted<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    identifier: CommonIdentifier<Space::AddressSpaceCapability>,
    value: int,
    count: CommonCount<Space>,
) -> bool {
    let members = count.members@;
    let tables = count_below(members, count.next_member, Counted::Tables);
    let adding = count_below(members, count.next_member, Counted::Adding);

    &&& count.members.id() == identifier.members
    &&& forall|key: nat| #[trigger]
        members.contains_key(key) ==> key < count.next_member && members.index(key).fraction > 0real
    &&& fraction_below(members, count.next_member) == 1real
    &&& tables <= MOST_TABLES
    &&& value == ONE_TABLE * (tables + adding) + (if count.change is Some {
        CHANGE_IN_PROGRESS as int
    } else {
        0int
    })
    &&& match count.change {
        Some(key) => members.contains_key(key) && members.index(key).phase is InChange
            && count.permission is None,
        None => true,
    }
    &&& forall|key: nat| #[trigger]
        members.contains_key(key) && members.index(key).phase is InChange ==> count.change == Some(
            key,
        )
    // Once a table was given the address space, no table has it.
    &&& forall|key: nat| #[trigger]
        members.contains_key(key) && members.index(key).phase is GotAddressSpace ==> tables == 0
    &&& match count.permission {
        Some(permission) => is_permission_at_rest::<Memory, Space>(identifier, permission)
            && serial_of::<Memory, Space>(permission) == count.serial,
        None => count.change is Some || forall|key: nat| #[trigger]
            members.contains_key(key) ==> members.index(key).phase is Making || members.index(
                key,
            ).phase is Dropped || members.index(key).phase is GotAddressSpace,
    }
    // Each table's own value has every Serial allocation of the address space, and the table changing it knows them.
    &&& forall|key: nat| #[trigger]
        members.contains_key(key) && counts_as(members.index(key), Counted::Tables)
            ==> count.serial.subset_of(members.index(key).serial)
    &&& count.change matches Some(key) ==> members.index(key).serial == count.serial
}

/// The Serial allocations of the address space in the storage that a right is to.
pub(crate) open spec fn serial_of<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    permission: PointsTo<Option<Space>>,
) -> Set<(AddressSpaceLoc, MemoryAllocationLoc)> {
    wcontainers_address_space::serial_allocations::<Memory, Space>((*permission.value())->Some_0)
}

/// The predicate of the number kept with a common address space.
pub(crate) struct TablesAreCounted<Memory> {
    memory: PhantomData<Memory>,
}

impl<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>> AtomicInvariantPredicate<
    CommonIdentifier<Space::AddressSpaceCapability>,
    u64,
    CommonCount<Space>,
> for TablesAreCounted<Memory> {
    closed spec fn atomic_inv(
        identifier: CommonIdentifier<Space::AddressSpaceCapability>,
        value: u64,
        count: CommonCount<Space>,
    ) -> bool {
        tables_are_counted::<Memory, Space>(identifier, value as int, count)
    }
}

/// Whether a table's own entry is of the count, with the fraction and in the phase given.
spec fn is_member(
    membership: GhostPointsTo<nat, Member>,
    members: Loc,
    key: nat,
    member: Member,
) -> bool {
    &&& membership.id() == members
    &&& membership.key() == key
    &&& membership.value() == member
}

/// Shows that the most tables, each adding one more, with a change in progress, fit in the number, and that two tables are not too many.
proof fn lemma_most_tables_fit()
    ensures
        TWO_TABLES <= MOST_TABLES,
        (MOST_TABLES as int) * (2 * TWO_TABLES) <= u64::MAX,
        u64::MAX < (MOST_TABLES as int + 1) * (2 * TWO_TABLES),
{
    assert(TWO_TABLES <= MOST_TABLES) by (compute_only);
    assert((MOST_TABLES as int) * (2 * TWO_TABLES) <= u64::MAX) by (compute_only);
    assert(u64::MAX < (MOST_TABLES as int + 1) * (2 * TWO_TABLES)) by (compute_only);
}

/// Makes the count of a new common address space that two tables have, before the address space is in the storage.
proof fn make_count<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    cell: CellId,
    address_space: Space,
) -> (tracked made: (CommonCount<Space>, GhostPointsTo<nat, Member>, GhostPointsTo<nat, Member>))
    ensures
        ({
            let (count, first, second) = made;
            let identifier = CommonIdentifier {
                members: count.members.id(),
                cell,
                capability: address_space.capability(),
                machine: address_space.machine(),
                accounting: address_space.account().accounting(),
            };

            &&& tables_are_counted::<Memory, Space>(identifier, TWO_TABLES as int, count)
            &&& first.id() == identifier.members
            &&& second.id() == identifier.members
            &&& first.value() == member(1real / 2real, MemberPhase::Making, Set::empty())
            &&& second.value() == member(1real / 2real, MemberPhase::Making, Set::empty())
        }),
{
    lemma_most_tables_fit();
    let tracked (mut members, _) = GhostMapAuth::<nat, Member>::new(Map::empty());
    let half = Member { fraction: 1real / 2real, phase: MemberPhase::Making, serial: Set::empty() };
    let tracked first = members.insert(0, half);
    let tracked second = members.insert(1, half);
    let tracked count = CommonCount {
        members,
        permission: None,
        next_member: 2,
        change: None,
        serial: Set::empty(),
    };
    assert(count_below(count.members@, 2, Counted::Tables) == 2) by {
        reveal_with_fuel(count_below, 3);
    }
    assert(count_below(count.members@, 2, Counted::Adding) == 0) by {
        reveal_with_fuel(count_below, 3);
    }
    assert(fraction_below(count.members@, 2) == 1real) by {
        reveal_with_fuel(fraction_below, 3);
    }
    (count, first, second)
}

/// Puts the address space of two new tables into the count: both tables now have it at rest.
proof fn step_finish_making<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    tracked count: &mut CommonCount<Space>,
    tracked first: &mut GhostPointsTo<nat, Member>,
    tracked second: &mut GhostPointsTo<nat, Member>,
    tracked permission: PointsTo<Option<Space>>,
    identifier: CommonIdentifier<Space::AddressSpaceCapability>,
    value: int,
)
    requires
        tables_are_counted::<Memory, Space>(identifier, value, *old(count)),
        old(first).id() == identifier.members,
        old(second).id() == identifier.members,
        old(first).value() == member(1real / 2real, MemberPhase::Making, Set::empty()),
        old(second).value() == member(1real / 2real, MemberPhase::Making, Set::empty()),
        is_permission_at_rest::<Memory, Space>(identifier, permission),
    ensures
        tables_are_counted::<Memory, Space>(identifier, value, *final(count)),
        is_member(
            *final(first),
            identifier.members,
            old(first).key(),
            member(1real / 2real, MemberPhase::AtRest, serial_of::<Memory, Space>(permission)),
        ),
        is_member(
            *final(second),
            identifier.members,
            old(second).key(),
            member(1real / 2real, MemberPhase::AtRest, serial_of::<Memory, Space>(permission)),
        ),
{
    let before = count.members@;
    let below = count.next_member;
    first.agree(&count.members);
    second.agree(&count.members);
    first.disjoint(&*second);
    let first_key = first.key();
    let second_key = second.key();
    // The two tables have the whole address space, so there is no other entry and no change.
    let without_first = before.remove(first_key);
    lemma_one_member_changed(before, without_first, below, first_key);
    lemma_member_with_whole_fraction(without_first, below, second_key);
    assert forall|key: nat| #[trigger] before.contains_key(key) implies key == first_key || key
        == second_key by {
        if key != first_key && key != second_key {
            assert(without_first.contains_key(key));
        }
    }
    assert(count.change is None);
    let serial = serial_of::<Memory, Space>(permission);
    let at_rest = Member { fraction: 1real / 2real, phase: MemberPhase::AtRest, serial };
    first.update(&mut count.members, at_rest);
    let between = count.members@;
    assert(between =~= before.insert(first_key, at_rest));
    lemma_one_member_changed(before, between, below, first_key);
    second.update(&mut count.members, at_rest);
    assert(count.members@ =~= between.insert(second_key, at_rest));
    lemma_one_member_changed(between, count.members@, below, second_key);
    count.permission = Some(permission);
    count.serial = serial;
}

/// Begins a table's change: the number has no change in progress, so the count has the right to the storage and gives it.
proof fn step_begin_change<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    tracked count: &mut CommonCount<Space>,
    tracked membership: &mut GhostPointsTo<nat, Member>,
    identifier: CommonIdentifier<Space::AddressSpaceCapability>,
    value: int,
) -> (tracked permission: PointsTo<Option<Space>>)
    requires
        tables_are_counted::<Memory, Space>(identifier, value, *old(count)),
        value % (ONE_TABLE as int) == 0,
        old(membership).id() == identifier.members,
        old(membership).value().phase is AtRest,
    ensures
        tables_are_counted::<Memory, Space>(identifier, value + CHANGE_IN_PROGRESS, *final(count)),
        is_member(
            *final(membership),
            identifier.members,
            old(membership).key(),
            member(
                old(membership).value().fraction,
                MemberPhase::InChange,
                serial_of::<Memory, Space>(permission),
            ),
        ),
        is_permission_at_rest::<Memory, Space>(identifier, permission),
        serial_of::<Memory, Space>(permission).subset_of(old(membership).value().serial),
{
    let before = count.members@;
    let below = count.next_member;
    membership.agree(&count.members);
    let key = membership.key();
    assert(count.change is None);
    assert(count.permission is Some);
    let tracked permission = count.permission.tracked_take();
    let in_change = Member {
        fraction: membership.value().fraction,
        phase: MemberPhase::InChange,
        serial: count.serial,
    };
    membership.update(&mut count.members, in_change);
    assert(count.members@ =~= before.insert(key, in_change));
    lemma_one_member_changed(before, count.members@, below, key);
    count.change = Some(key);
    permission
}

/// Shows that a table at rest that finds the number with a change in progress found the change of another table.
proof fn lemma_refused_by_another_change<
    Memory: wcontainers_memory::Memory,
    Space: AddressSpace<Memory>,
>(
    tracked count: &CommonCount<Space>,
    tracked membership: &GhostPointsTo<nat, Member>,
    identifier: CommonIdentifier<Space::AddressSpaceCapability>,
    value: int,
)
    requires
        tables_are_counted::<Memory, Space>(identifier, value, *count),
        value % (ONE_TABLE as int) == CHANGE_IN_PROGRESS,
        membership.id() == identifier.members,
        membership.value().phase is AtRest,
    ensures
        count.change is Some,
        count.change != Some(membership.key()),
        count.members@.contains_key(count.change->0),
        count.members@.index(count.change->0).phase is InChange,
{
    membership.agree(&count.members);
}

/// Ends a table's change: the right to the storage, with an address space in it that is accounted for, goes to the count again.
proof fn step_end_change<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    tracked count: &mut CommonCount<Space>,
    tracked membership: &mut GhostPointsTo<nat, Member>,
    tracked permission: PointsTo<Option<Space>>,
    identifier: CommonIdentifier<Space::AddressSpaceCapability>,
    value: int,
)
    requires
        tables_are_counted::<Memory, Space>(identifier, value, *old(count)),
        old(membership).id() == identifier.members,
        old(membership).value().phase is InChange,
        is_permission_at_rest::<Memory, Space>(identifier, permission),
        // The change gained no Serial allocation, or no other table has the address space.
        serial_of::<Memory, Space>(permission).subset_of(old(membership).value().serial)
            || is_last_table(old(count).members@, old(membership).key()),
    ensures
        value >= CHANGE_IN_PROGRESS,
        tables_are_counted::<Memory, Space>(identifier, value - CHANGE_IN_PROGRESS, *final(count)),
        is_member(
            *final(membership),
            identifier.members,
            old(membership).key(),
            member(
                old(membership).value().fraction,
                MemberPhase::AtRest,
                serial_of::<Memory, Space>(permission),
            ),
        ),
{
    let before = count.members@;
    let below = count.next_member;
    membership.agree(&count.members);
    let key = membership.key();
    assert(count.change == Some(key));
    let serial = serial_of::<Memory, Space>(permission);
    let at_rest = Member {
        fraction: membership.value().fraction,
        phase: MemberPhase::AtRest,
        serial,
    };
    membership.update(&mut count.members, at_rest);
    assert(count.members@ =~= before.insert(key, at_rest));
    lemma_one_member_changed(before, count.members@, below, key);
    count.change = None;
    count.permission = Some(permission);
    count.serial = serial;
}

/// Adds a table to the count, with half the fraction of the table that gives the address space, unless the count is full.
proof fn step_add_table<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    tracked count: &mut CommonCount<Space>,
    tracked membership: &mut GhostPointsTo<nat, Member>,
    identifier: CommonIdentifier<Space::AddressSpaceCapability>,
    value: int,
) -> (tracked added: Option<GhostPointsTo<nat, Member>>)
    requires
        tables_are_counted::<Memory, Space>(identifier, value, *old(count)),
        old(membership).id() == identifier.members,
        old(membership).value().phase is AtRest,
    ensures
        0 <= value,
        value + ONE_TABLE <= u64::MAX,
        tables_are_counted::<Memory, Space>(identifier, value + ONE_TABLE, *final(count)),
        final(membership).id() == identifier.members,
        final(membership).key() == old(membership).key(),
        match added {
            Some(new) => {
                &&& value / (ONE_TABLE as int) < MOST_TABLES
                &&& new.id() == identifier.members
                &&& new.value().phase is AtRest
                &&& final(membership).value().phase is AtRest
                &&& new.value().fraction > 0real
                &&& final(membership).value().fraction > 0real
                &&& new.value().fraction + final(membership).value().fraction == old(
                    membership,
                ).value().fraction
                &&& new.value().serial == old(membership).value().serial
                &&& final(membership).value().serial == old(membership).value().serial
            },
            None => {
                &&& value / (ONE_TABLE as int) >= MOST_TABLES
                &&& final(membership).value() == member(
                    old(membership).value().fraction,
                    MemberPhase::Adding,
                    old(membership).value().serial,
                )
            },
        },
{
    lemma_most_tables_fit();
    let before = count.members@;
    let below = count.next_member;
    membership.agree(&count.members);
    let key = membership.key();
    let fraction = membership.value().fraction;
    lemma_adding_within_tables(before, below);
    lemma_only_member_that_counts(before, below, key, Counted::Tables);
    // The most tables, each adding one more, with a change in progress: the number has room for one more table.
    assert(value <= 4 * (MOST_TABLES as int) + 1);
    assert((MOST_TABLES as int) * 8 <= u64::MAX);
    if value / (ONE_TABLE as int) < MOST_TABLES {
        let half = Member {
            fraction: fraction / 2real,
            phase: MemberPhase::AtRest,
            serial: membership.value().serial,
        };
        membership.update(&mut count.members, half);
        let between = count.members@;
        assert(between =~= before.insert(key, half));
        lemma_one_member_changed(before, between, below, key);
        let tracked new = count.members.insert(below, half);
        count.next_member = below + 1;
        lemma_same_below(between, count.members@, below);
        Some(new)
    } else {
        let adding = Member {
            fraction,
            phase: MemberPhase::Adding,
            serial: membership.value().serial,
        };
        membership.update(&mut count.members, adding);
        assert(count.members@ =~= before.insert(key, adding));
        lemma_one_member_changed(before, count.members@, below, key);
        None
    }
}

/// Lowers the number again for a table that found the count full.
proof fn step_stop_adding<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    tracked count: &mut CommonCount<Space>,
    tracked membership: &mut GhostPointsTo<nat, Member>,
    identifier: CommonIdentifier<Space::AddressSpaceCapability>,
    value: int,
)
    requires
        tables_are_counted::<Memory, Space>(identifier, value, *old(count)),
        old(membership).id() == identifier.members,
        old(membership).value().phase is Adding,
    ensures
        value >= ONE_TABLE,
        tables_are_counted::<Memory, Space>(identifier, value - ONE_TABLE, *final(count)),
        is_member(
            *final(membership),
            identifier.members,
            old(membership).key(),
            member(
                old(membership).value().fraction,
                MemberPhase::AtRest,
                old(membership).value().serial,
            ),
        ),
{
    let before = count.members@;
    let below = count.next_member;
    membership.agree(&count.members);
    let key = membership.key();
    lemma_only_member_that_counts(before, below, key, Counted::Adding);
    let at_rest = Member { phase: MemberPhase::AtRest, ..membership.value() };
    membership.update(&mut count.members, at_rest);
    assert(count.members@ =~= before.insert(key, at_rest));
    lemma_one_member_changed(before, count.members@, below, key);
}

/// Whether no other table than the one numbered `member` has the address space.
spec fn is_last_table(members: Map<nat, Member>, member: nat) -> bool {
    forall|other: nat|
        other != member ==> !(#[trigger] members.contains_key(other) && counts_as(
            members.index(other),
            Counted::Tables,
        ))
}

/// The fraction of an entry that a table dropped earlier, or nothing.
spec fn fraction_of(entry: Option<GhostPointsTo<nat, Member>>) -> real {
    match entry {
        Some(entry) => entry.value().fraction,
        None => 0real,
    }
}

/// Drops the address space for a table, with what it dropped of it earlier: the last table gets the right to the storage.
proof fn step_drop<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    tracked count: &mut CommonCount<Space>,
    tracked membership: &mut GhostPointsTo<nat, Member>,
    tracked earlier: Option<GhostPointsTo<nat, Member>>,
    identifier: CommonIdentifier<Space::AddressSpaceCapability>,
    value: int,
) -> (tracked permission: Option<PointsTo<Option<Space>>>)
    requires
        tables_are_counted::<Memory, Space>(identifier, value, *old(count)),
        old(membership).id() == identifier.members,
        old(membership).value().phase is AtRest,
        earlier matches Some(earlier) ==> earlier.id() == identifier.members && (
        earlier.value().phase is Dropped || earlier.value().phase is GotAddressSpace),
    ensures
        value >= ONE_TABLE,
        tables_are_counted::<Memory, Space>(identifier, value - ONE_TABLE, *final(count)),
        final(membership).id() == identifier.members,
        earlier matches Some(earlier) ==> earlier.value().phase is Dropped,
        final(membership).value().fraction == old(membership).value().fraction + fraction_of(
            earlier,
        ),
        0real < old(membership).value().fraction,
        final(membership).value().fraction <= 1real,
        // The number says "one table, no change" exactly when the table is the last that has the address space.
        final(membership).value().phase == (if value == ONE_TABLE {
            MemberPhase::GotAddressSpace
        } else {
            MemberPhase::Dropped
        }),
        (value == ONE_TABLE) == permission is Some,
        value != ONE_TABLE ==> final(membership).value().fraction < 1real,
        permission matches Some(permission) ==> is_permission_at_rest::<Memory, Space>(
            identifier,
            permission,
        ) && serial_of::<Memory, Space>(permission).subset_of(old(membership).value().serial),
{
    let before = count.members@;
    let below = count.next_member;
    membership.agree(&count.members);
    let key = membership.key();
    let fraction = membership.value().fraction;
    let serial = membership.value().serial;
    assert(count.serial.subset_of(serial));
    lemma_only_member_that_counts(before, below, key, Counted::Tables);
    lemma_adding_within_tables(before, below);
    lemma_count_is_exact(before, below, Counted::Adding);
    if is_last_table(before, key) {
        // No other table has it: none is adding, and none has a change in progress.
        assert forall|other: nat| other < below implies !(#[trigger] before.contains_key(other)
            && counts_as(before.index(other), Counted::Adding)) by {
            if other != key {
                assert(!(before.contains_key(other) && counts_as(
                    before.index(other),
                    Counted::Tables,
                )));
            }
        }
        if count.change is Some {
            let change = count.change->0;
            assert(before.contains_key(change) && counts_as(before.index(change), Counted::Tables));
        }
        assert(value == ONE_TABLE);
    }
    if value == ONE_TABLE {
        assert(count_below(before, below, Counted::Tables) == 1);
        assert forall|other: nat| other != key implies !(#[trigger] before.contains_key(other)
            && counts_as(before.index(other), Counted::Tables)) by {
            if before.contains_key(other) {
                assert(other < below);
            }
        }
    }
    let another = choose|other: nat|
        other != key && #[trigger] before.contains_key(other) && counts_as(
            before.index(other),
            Counted::Tables,
        );
    // What the table dropped earlier is joined with what it drops now.
    match earlier {
        Some(earlier) => {
            earlier.agree(&count.members);
            let gone = earlier.key();
            assert(before.index(gone).phase is Dropped);
            count.members.delete_points_to(earlier);
            lemma_one_member_changed(before, count.members@, below, gone);
        },
        None => {},
    }
    let between = count.members@;
    let phase = if value == ONE_TABLE {
        MemberPhase::GotAddressSpace
    } else {
        MemberPhase::Dropped
    };
    let dropped = Member { fraction: fraction + fraction_of(earlier), phase, serial };
    membership.update(&mut count.members, dropped);
    assert(count.members@ =~= between.insert(key, dropped));
    lemma_one_member_changed(between, count.members@, below, key);
    lemma_one_member_within_whole(count.members@, below, key);
    if value == ONE_TABLE {
        assert(count.change is None);
        assert(count.permission is Some);
        let tracked permission = count.permission.tracked_take();
        assert forall|other: nat| #[trigger]
            count.members@.contains_key(other) implies count.members@.index(other).phase is Making
            || count.members@.index(other).phase is Dropped || count.members@.index(
            other,
        ).phase is GotAddressSpace by {
            if other != key {
                assert(!(before.contains_key(other) && counts_as(
                    before.index(other),
                    Counted::Tables,
                )));
            }
        }
        Some(permission)
    } else {
        assert(count.members@.contains_key(another));
        None
    }
}

/// Accounts for a table that has the address space for what another table dropped of it, with what the table accounted for earlier.
proof fn step_account_for_dropped<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    tracked count: &mut CommonCount<Space>,
    tracked membership: &GhostPointsTo<nat, Member>,
    tracked earlier: Option<GhostPointsTo<nat, Member>>,
    tracked other: GhostPointsTo<nat, Member>,
    identifier: CommonIdentifier<Space::AddressSpaceCapability>,
    value: int,
) -> (tracked accounted: GhostPointsTo<nat, Member>)
    requires
        tables_are_counted::<Memory, Space>(identifier, value, *old(count)),
        membership.id() == identifier.members,
        membership.value().phase is AtRest || membership.value().phase is InChange,
        earlier matches Some(earlier) ==> earlier.id() == identifier.members && (
        earlier.value().phase is Dropped || earlier.value().phase is GotAddressSpace),
        other.id() == identifier.members,
        other.value().phase is Dropped || other.value().phase is GotAddressSpace,
    ensures
        tables_are_counted::<Memory, Space>(identifier, value, *final(count)),
        accounted.id() == identifier.members,
        accounted.value().phase is Dropped,
        other.value().phase is Dropped,
        earlier matches Some(earlier) ==> earlier.value().phase is Dropped,
        accounted.value().fraction == fraction_of(earlier) + other.value().fraction,
        0real < accounted.value().fraction,
        0real < membership.value().fraction,
        membership.value().fraction + accounted.value().fraction <= 1real,
{
    let before = count.members@;
    let below = count.next_member;
    membership.agree(&count.members);
    other.agree(&count.members);
    let key = membership.key();
    lemma_only_member_that_counts(before, below, key, Counted::Tables);
    let tracked mut accounted = other;
    match earlier {
        Some(earlier) => {
            let tracked mut earlier = earlier;
            earlier.agree(&count.members);
            earlier.disjoint(&accounted);
            let gone = accounted.key();
            let kept = earlier.key();
            let whole = Member {
                fraction: earlier.value().fraction + accounted.value().fraction,
                phase: MemberPhase::Dropped,
                serial: earlier.value().serial,
            };
            count.members.delete_points_to(accounted);
            let between = count.members@;
            lemma_one_member_changed(before, between, below, gone);
            earlier.update(&mut count.members, whole);
            assert(count.members@ =~= between.insert(kept, whole));
            lemma_one_member_changed(between, count.members@, below, kept);
            accounted = earlier;
        },
        None => {},
    }
    membership.agree(&count.members);
    accounted.agree(&count.members);
    lemma_two_members_within_whole(count.members@, below, key, accounted.key());
    accounted
}

/// A table's entry of the count of tables of one common address space, with what names the address space.
// VERUS: the plain build keeps the fields of a proof-only struct but erases the proof code that reads them, so the unread fields are allowed.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct Membership {
    /// What tells the address space from every other, with what tells its count of tables from every other.
    pub(crate) tracked name: GhostPersistentPointsTo<(), Loc>,
    /// The table's entry of that count.
    pub(crate) tracked member: GhostPointsTo<nat, Member>,
}

impl Membership {
    /// What tells the address space from every other, the same in each table that has it.
    pub(crate) open spec fn identity(self) -> Loc {
        self.name.id()
    }

    /// What tells the count of tables of the address space from every other.
    pub(crate) open spec fn count(self) -> Loc {
        self.name.value()
    }

    /// Whether the entry is of the count that the name gives.
    pub(crate) open spec fn is_consistent(self) -> bool {
        self.member.id() == self.name.value()
    }

    pub(crate) open spec fn fraction(self) -> real {
        self.member.value().fraction
    }

    pub(crate) open spec fn phase(self) -> MemberPhase {
        self.member.value().phase
    }

    /// What the Serial allocations of the address space are among while the table counts.
    pub(crate) open spec fn serial(self) -> Set<(AddressSpaceLoc, MemoryAllocationLoc)> {
        self.member.value().serial
    }

    /// Whether the table dropped the address space.
    pub(crate) open spec fn is_dropped(self) -> bool {
        self.phase() is Dropped || self.phase() is GotAddressSpace
    }

    /// The fraction that the entry stands for once its table dropped the address space: all of it for the table that was given it.
    pub(crate) open spec fn unowned_fraction(self) -> real {
        if self.phase() is GotAddressSpace {
            1real
        } else {
            self.fraction()
        }
    }

    /// Whether this is the same entry of the same count as `before`, whatever its fraction and phase.
    pub(crate) open spec fn is_same_entry(self, before: Membership) -> bool {
        &&& self.name.id() == before.name.id()
        &&& self.name.value() == before.name.value()
        &&& self.member.id() == before.member.id()
        &&& self.member.key() == before.member.key()
    }
}

/// Whether each entry that a table dropped is under its address space, and no more than the whole.
pub(crate) open spec fn dropped_is_consistent(dropped: Map<Loc, Membership>) -> bool {
    forall|identity: Loc| #[trigger]
        dropped.contains_key(identity) ==> {
            let entry = dropped.index(identity);

            &&& entry.is_consistent()
            &&& entry.identity() == identity
            &&& entry.is_dropped()
            &&& 0real < entry.fraction() <= 1real
        }
}

/// The fraction of an address space that a table dropped.
pub(crate) open spec fn unowned_fraction(dropped: Map<Loc, Membership>, identity: Loc) -> real {
    if dropped.contains_key(identity) {
        dropped.index(identity).unowned_fraction()
    } else {
        0real
    }
}

/// Shows that two entries with one name are of one count.
proof fn lemma_same_name(
    tracked first: &GhostPersistentPointsTo<(), Loc>,
    tracked second: &GhostPersistentPointsTo<(), Loc>,
)
    requires
        first.id() == second.id(),
    ensures
        first.value() == second.value(),
{
    let tracked mut copy = first.duplicate();
    copy.intersection_agrees(second);
}

/// Shows that a table's entry is, with what the table dropped of the same address space, no more than the whole, and less while another table has it.
proof fn lemma_entry_with_dropped_is_bounded<
    Memory: wcontainers_memory::Memory,
    Space: AddressSpace<Memory>,
>(
    tracked count: &CommonCount<Space>,
    tracked name: &GhostPersistentPointsTo<(), Loc>,
    tracked entry: &GhostPointsTo<nat, Member>,
    tracked dropped: &Map<Loc, Membership>,
    identifier: CommonIdentifier<Space::AddressSpaceCapability>,
    value: int,
    another: Option<nat>,
)
    requires
        tables_are_counted::<Memory, Space>(identifier, value, *count),
        name.value() == identifier.members,
        entry.id() == identifier.members,
        counts_as(entry.value(), Counted::Tables),
        dropped_is_consistent(*dropped),
        another matches Some(another) ==> another != entry.key() && count.members@.contains_key(
            another,
        ) && counts_as(count.members@.index(another), Counted::Tables),
    ensures
        entry.value().fraction + unowned_fraction(*dropped, name.id()) <= 1real,
        another is Some ==> entry.value().fraction + unowned_fraction(*dropped, name.id()) < 1real,
{
    let members = count.members@;
    let below = count.next_member;
    entry.agree(&count.members);
    lemma_only_member_that_counts(members, below, entry.key(), Counted::Tables);
    if dropped.dom().contains(name.id()) {
        let tracked own = dropped.tracked_borrow(name.id());
        lemma_same_name(name, &own.name);
        own.member.agree(&count.members);
        lemma_two_members_within_whole(members, below, entry.key(), own.member.key());
        if another is Some {
            assert(members.contains_key(another->0));
        }
    } else {
        lemma_one_member_within_whole(members, below, entry.key());
        if another is Some {
            assert(members.contains_key(another->0));
        }
    }
}

/// Whether an entry is one a table has of the address space under the name given, which the table did not drop.
pub(crate) open spec fn is_entry_of(entry: Membership, identity: Loc) -> bool {
    &&& entry.is_consistent()
    &&& entry.identity() == identity
    &&& (entry.phase() is AtRest || entry.phase() is InChange)
}

/// Shows that each entry a table has of an address space is, with what the table dropped of it, no more than the whole.
proof fn lemma_entries_with_dropped_are_bounded<
    Memory: wcontainers_memory::Memory,
    Space: AddressSpace<Memory>,
>(
    tracked count: &CommonCount<Space>,
    tracked name: &GhostPersistentPointsTo<(), Loc>,
    tracked dropped: &GhostPointsTo<nat, Member>,
    tracked entries: &Map<u64, Membership>,
    identifier: CommonIdentifier<Space::AddressSpaceCapability>,
    value: int,
)
    requires
        tables_are_counted::<Memory, Space>(identifier, value, *count),
        name.value() == identifier.members,
        dropped.id() == identifier.members,
        dropped.value().phase is Dropped || dropped.value().phase is GotAddressSpace,
    ensures
        forall|start: u64| #[trigger]
            entries.contains_key(start) && is_entry_of(entries.index(start), name.id())
                ==> dropped.value().phase is Dropped && entries.index(start).fraction()
                + dropped.value().fraction <= 1real,
{
    if exists|start: u64| #[trigger]
        entries.contains_key(start) && is_entry_of(entries.index(start), name.id()) && !(
        dropped.value().phase is Dropped && entries.index(start).fraction()
            + dropped.value().fraction <= 1real) {
        let start = choose|start: u64| #[trigger]
            entries.contains_key(start) && is_entry_of(entries.index(start), name.id()) && !(
            dropped.value().phase is Dropped && entries.index(start).fraction()
                + dropped.value().fraction <= 1real);
        let tracked entry = entries.tracked_borrow(start);
        lemma_same_name(name, &entry.name);
        entry.member.agree(&count.members);
        dropped.agree(&count.members);
        lemma_only_member_that_counts(
            count.members@,
            count.next_member,
            entry.member.key(),
            Counted::Tables,
        );
        lemma_two_members_within_whole(
            count.members@,
            count.next_member,
            entry.member.key(),
            dropped.key(),
        );
    }
}

/// The storage of an address space that several tasks have, which each of their tables reaches.
pub(crate) struct CommonAddressSpace<
    Memory: wcontainers_memory::Memory,
    Space: AddressSpace<Memory>,
> {
    /// Twice the count of the tables that have the address space, plus one while a change is in progress.
    pub(crate) number: AtomicU64<
        CommonIdentifier<Space::AddressSpaceCapability>,
        CommonCount<Space>,
        TablesAreCounted<Memory>,
    >,
    /// The address space, unless the last table has it out.
    pub(crate) address_space: PCell<Option<Space>>,
}

impl<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>> CommonAddressSpace<
    Memory,
    Space,
> {
    pub(crate) open spec fn identifier(&self) -> CommonIdentifier<Space::AddressSpaceCapability> {
        self.number.constant()
    }

    pub(crate) open spec fn is_well_formed(&self) -> bool {
        &&& self.number.well_formed()
        &&& self.number.constant().cell == self.address_space.id()
    }
}

/// Whether a table's entry is of the count of tables of the address space in this storage.
pub(crate) open spec fn is_membership_of<Memory: wcontainers_memory::Memory>(
    membership: Membership,
    storage: &CommonAddressSpace<Memory, impl AddressSpace<Memory>>,
) -> bool {
    &&& membership.is_consistent()
    &&& membership.count() == storage.identifier().members
}

/// What the two first tables of a new storage have before the address space is in it.
// VERUS: the plain build keeps the fields of a proof-only struct but erases the proof code that reads them, so the unread fields are allowed.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct Making<Space> {
    tracked permission: PointsTo<Option<Space>>,
    tracked first: GhostPointsTo<nat, Member>,
    tracked second: GhostPointsTo<nat, Member>,
}

impl<Space> Making<Space> {
    /// Whether this is what the two first tables of the storage with this identifier have.
    pub(crate) closed spec fn is_of<Capability>(
        self,
        identifier: CommonIdentifier<Capability>,
    ) -> bool {
        &&& self.permission.id() == identifier.cell
        &&& self.first.id() == identifier.members
        &&& self.second.id() == identifier.members
        &&& self.first.value() == member(1real / 2real, MemberPhase::Making, Set::empty())
        &&& self.second.value() == member(1real / 2real, MemberPhase::Making, Set::empty())
    }
}

/// The failure to add a table to a common address space whose count of tables is full.
#[derive(Debug, Error)]
#[verifier::external_derive]
#[error("the count of tables that have the address space is full")]
pub(crate) struct TablesFull;

/// Makes the storage for an address space that a second table is about to have, with nothing in it yet.
#[allow(
    reviewable::proof_only_argument,
    reason = "a step on the number kept with a common address space changes the proof-only entry of the table that makes it, so the entry goes with the step"
)]
pub(crate) fn make_storage<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    Ghost(address_space): Ghost<Space>,
) -> (made: Result<(Arc<CommonAddressSpace<Memory, Space>>, Tracked<Making<Space>>), OutOfMemory>)
    ensures
        made matches Ok((storage, making)) ==> {
            &&& storage.is_well_formed()
            &&& storage.identifier().capability == address_space.capability()
            &&& storage.identifier().machine == address_space.machine()
            &&& storage.identifier().accounting == address_space.account().accounting()
            &&& making@.is_of(storage.identifier())
        },
    no_unwind
{
    let (cell, Tracked(permission)) = PCell::new(None);
    let tracked (count, first, second) = make_count::<Memory, Space>(cell.id(), address_space);
    let ghost identifier = CommonIdentifier {
        members: count.members.id(),
        cell: cell.id(),
        capability: address_space.capability(),
        machine: address_space.machine(),
        accounting: address_space.account().accounting(),
    };
    let number = new_ghost_atomic_u64(Ghost(identifier), TWO_TABLES, Tracked(count));
    // The storage has no address space in it yet, so its drop runs no code if no memory is left for it.
    match try_new_arc(CommonAddressSpace { number, address_space: cell }) {
        Ok(storage) => Ok((storage, Tracked(Making { permission, first, second }))),
        Err(_) => Err(OutOfMemory),
    }
}

/// Puts the address space into its new storage and names it for the two first tables: nothing that another core reaches yet.
#[allow(
    reviewable::proof_only_argument,
    reason = "a step on the number kept with a common address space changes the proof-only entry of the table that makes it, so the entry goes with the step"
)]
pub(crate) fn fill_storage<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    storage: &Arc<CommonAddressSpace<Memory, Space>>,
    address_space: Space,
    Tracked(making): Tracked<Making<Space>>,
    Tracked(inside_name): Tracked<GhostMapAuth<(), Loc>>,
) -> (memberships: Tracked<(Membership, Membership)>)
    requires
        storage.is_well_formed(),
        making.is_of(storage.identifier()),
        is_at_rest::<Memory, Space>(storage.identifier(), address_space),
        inside_name@ == Map::<(), Loc>::empty(),
    ensures
        ({
            let (first, second) = memberships@;

            &&& is_membership_of(first, &**storage)
            &&& is_membership_of(second, &**storage)
            &&& first.identity() == inside_name.id()
            &&& second.identity() == inside_name.id()
            &&& first.fraction() == 1real / 2real
            &&& second.fraction() == 1real / 2real
            &&& first.phase() is AtRest
            &&& second.phase() is AtRest
            &&& first.serial() == wcontainers_address_space::serial_allocations::<Memory, Space>(
                address_space,
            )
            &&& second.serial() == first.serial()
        }),
    no_unwind
{
    let tracked Making { permission, first, second } = making;
    let tracked mut permission = permission;
    let tracked mut first = first;
    let tracked mut second = second;
    storage.address_space.write(Tracked(&mut permission), Some(address_space));
    let ghost identifier = storage.number.constant();
    // Nothing is executed here: no other table reaches the storage yet.
    atomic_with_ghost!(&storage.number => no_op(); update prev -> next; ghost count => {
        step_finish_making::<Memory, Space>(
            &mut count,
            &mut first,
            &mut second,
            permission,
            identifier,
            prev as int,
        );
    });
    let tracked mut inside_name = inside_name;
    let tracked name = inside_name.insert((), identifier.members).persist();
    let tracked copy = name.duplicate();
    Tracked((Membership { name, member: first }, Membership { name: copy, member: second }))
}

/// Adds one table to those that have the address space in the storage, unless the count of them is full.
#[allow(
    reviewable::proof_only_argument,
    reason = "a step on the number kept with a common address space changes the proof-only entry of the table that makes it, so the entry goes with the step"
)]
pub(crate) fn add_table<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    storage: &Arc<CommonAddressSpace<Memory, Space>>,
    Tracked(membership): Tracked<&mut Membership>,
    Tracked(dropped): Tracked<&Map<Loc, Membership>>,
) -> (added: Result<Tracked<Membership>, TablesFull>)
    requires
        storage.is_well_formed(),
        is_membership_of(*old(membership), &**storage),
        old(membership).phase() is AtRest,
        dropped_is_consistent(*dropped),
    ensures
        final(membership).is_same_entry(*old(membership)),
        final(membership).phase() is AtRest,
        final(membership).serial() == old(membership).serial(),
        match added {
            Ok(new) => {
                &&& is_membership_of(new@, &**storage)
                &&& new@.identity() == old(membership).identity()
                &&& new@.phase() is AtRest
                &&& new@.serial() == old(membership).serial()
                &&& 0real < new@.fraction()
                &&& 0real < final(membership).fraction()
                &&& new@.fraction() + final(membership).fraction() == old(membership).fraction()
                &&& new@.fraction() + unowned_fraction(*dropped, old(membership).identity())
                    <= 1real
            },
            Err(_) => final(membership).fraction() == old(membership).fraction(),
        },
    no_unwind
{
    let ghost identifier = storage.number.constant();
    let tracked mut added: Option<GhostPointsTo<nat, Member>> = None;
    let tracked name = membership.name.duplicate();
    let previous =
        atomic_with_ghost!(&storage.number => fetch_add(ONE_TABLE); update prev -> next; ghost count => {
        added = step_add_table::<Memory, Space>(
            &mut count,
            &mut membership.member,
            identifier,
            prev as int,
        );
        if added is Some {
            lemma_entry_with_dropped_is_bounded::<Memory, Space>(
                &count,
                &name,
                added.tracked_borrow(),
                dropped,
                identifier,
                prev + ONE_TABLE,
                None,
            );
        }
    });
    if previous / ONE_TABLE >= MOST_TABLES {
        // The count of tables is full: lower the number again.
        atomic_with_ghost!(&storage.number => fetch_sub(ONE_TABLE); update prev -> next; ghost count => {
            step_stop_adding::<Memory, Space>(
                &mut count,
                &mut membership.member,
                identifier,
                prev as int,
            );
        });
        Err(TablesFull)
    } else {
        Ok(Tracked(Membership { name, member: added.tracked_unwrap() }))
    }
}

/// Drops the address space in the storage for a table, and gives the address space to the table if it is the last that has it.
#[allow(
    reviewable::proof_only_argument,
    reason = "a step on the number kept with a common address space changes the proof-only entry of the table that makes it, so the entry goes with the step"
)]
pub(crate) fn drop_address_space<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    storage: Arc<CommonAddressSpace<Memory, Space>>,
    Tracked(membership): Tracked<Membership>,
    Tracked(dropped): Tracked<&mut Map<Loc, Membership>>,
    Tracked(entries): Tracked<&Map<u64, Membership>>,
) -> (given: Option<Space>)
    requires
        storage.is_well_formed(),
        is_membership_of(membership, &*storage),
        membership.phase() is AtRest,
        dropped_is_consistent(*old(dropped)),
    ensures
        dropped_is_consistent(*final(dropped)),
        forall|start: u64| #[trigger]
            entries.contains_key(start) && is_entry_of(entries.index(start), membership.identity())
                ==> entries.index(start).fraction() + unowned_fraction(
                *final(dropped),
                membership.identity(),
            ) <= 1real,
        final(dropped).dom() == old(dropped).dom().insert(membership.identity()),
        forall|other: Loc|
            other != membership.identity() && #[trigger] old(dropped).contains_key(other)
                ==> final(dropped).index(other) == old(dropped).index(other),
        0real < membership.fraction(),
        match given {
            Some(address_space) => {
                &&& is_at_rest::<Memory, Space>(storage.identifier(), address_space)
                &&& wcontainers_address_space::serial_allocations::<Memory, Space>(
                    address_space,
                ).subset_of(membership.serial())
                &&& unowned_fraction(*final(dropped), membership.identity()) == 1real
            },
            None => {
                &&& membership.fraction() + unowned_fraction(*old(dropped), membership.identity())
                    < 1real
                &&& unowned_fraction(*final(dropped), membership.identity()) == unowned_fraction(
                    *old(dropped),
                    membership.identity(),
                ) + membership.fraction()
            },
        },
    no_unwind
{
    let ghost identifier = storage.number.constant();
    let ghost identity = membership.identity();
    let tracked Membership { name, member } = membership;
    let tracked mut member = member;
    let tracked mut earlier: Option<GhostPointsTo<nat, Member>> = None;
    proof {
        if dropped.dom().contains(identity) {
            let tracked Membership { name: earlier_name, member: earlier_member } =
                dropped.tracked_remove(identity);
            lemma_same_name(&name, &earlier_name);
            earlier = Some(earlier_member);
        }
    }
    let tracked mut permission: Option<PointsTo<Option<Space>>> = None;
    let previous =
        atomic_with_ghost!(&storage.number => fetch_sub(ONE_TABLE); update prev -> next; ghost count => {
        permission = step_drop::<Memory, Space>(
            &mut count,
            &mut member,
            earlier,
            identifier,
            prev as int,
        );
        lemma_entries_with_dropped_are_bounded::<Memory, Space>(
            &count,
            &name,
            &member,
            entries,
            identifier,
            prev - ONE_TABLE,
        );
    });
    proof {
        dropped.tracked_insert(identity, Membership { name, member });
    }
    if previous == ONE_TABLE {
        // The number said "one table, no change": this table was the last, and the address space is its own.
        let tracked mut permission = permission.tracked_unwrap();
        match storage.address_space.replace(Tracked(&mut permission), None) {
            Some(address_space) => Some(address_space),
            None => vstd::pervasive::unreached(),
        }
    } else {
        None
    }
}

/// Shows that setting the lowest bit of the number adds a change in progress exactly when none was.
proof fn lemma_set_change_in_progress(number: u64)
    ensures
        number % ONE_TABLE != CHANGE_IN_PROGRESS ==> (number as int) % (ONE_TABLE as int) == 0 && (
        number | CHANGE_IN_PROGRESS) == number + CHANGE_IN_PROGRESS,
        number % ONE_TABLE == CHANGE_IN_PROGRESS ==> (number | CHANGE_IN_PROGRESS) == number,
{
    assert(CHANGE_IN_PROGRESS == 1 && ONE_TABLE == 2);
    assert(number % 2 != 1 ==> number % 2 == 0 && (number | 1) == number + 1) by (bit_vector);
    assert(number % 2 == 1 ==> (number | 1) == number) by (bit_vector);
}

/// Begins a table's change of the address space in the storage in one try, which fails only while another table's change is in progress.
#[allow(
    reviewable::proof_only_argument,
    reason = "a step on the number kept with a common address space changes the proof-only entry of the table that makes it, so the entry goes with the step"
)]
pub(crate) fn begin_change<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    storage: &Arc<CommonAddressSpace<Memory, Space>>,
    Tracked(membership): Tracked<&mut Membership>,
    Tracked(dropped): Tracked<&Map<Loc, Membership>>,
) -> (begun: Result<Tracked<PointsTo<Option<Space>>>, AnotherTableChangesConfig>)
    requires
        storage.is_well_formed(),
        is_membership_of(*old(membership), &**storage),
        old(membership).phase() is AtRest,
        dropped_is_consistent(*dropped),
    ensures
        final(membership).is_same_entry(*old(membership)),
        final(membership).fraction() == old(membership).fraction(),
        match begun {
            Ok(permission) => {
                &&& final(membership).phase() is InChange
                &&& is_permission_at_rest::<Memory, Space>(storage.identifier(), permission@)
                &&& serial_of::<Memory, Space>(permission@) == final(membership).serial()
                &&& final(membership).serial().subset_of(old(membership).serial())
            },
            Err(_) => {
                &&& final(membership).phase() is AtRest
                &&& final(membership).serial() == old(membership).serial()
                &&& old(membership).fraction() + unowned_fraction(
                    *dropped,
                    old(membership).identity(),
                ) < 1real
            },
        },
    no_unwind
{
    let ghost identifier = storage.number.constant();
    let tracked mut permission: Option<PointsTo<Option<Space>>> = None;
    // One try: the lowest bit of the number is set, and it was clear before exactly when no change was in progress.
    let previous =
        atomic_with_ghost!(&storage.number => fetch_or(CHANGE_IN_PROGRESS); update prev -> next; ghost count => {
        lemma_set_change_in_progress(prev);
        if prev % ONE_TABLE != CHANGE_IN_PROGRESS {
            permission = Some(step_begin_change::<Memory, Space>(
                &mut count,
                &mut membership.member,
                identifier,
                prev as int,
            ));
        } else {
            // The one reason a change is refused: this try found the change of another table in progress.
            lemma_refused_by_another_change::<Memory, Space>(
                &count,
                &membership.member,
                identifier,
                prev as int,
            );
            lemma_entry_with_dropped_is_bounded::<Memory, Space>(
                &count,
                &membership.name,
                &membership.member,
                dropped,
                identifier,
                prev as int,
                count.change,
            );
        }
    });
    if previous % ONE_TABLE == CHANGE_IN_PROGRESS {
        Err(AnotherTableChangesConfig)
    } else {
        Ok(Tracked(permission.tracked_unwrap()))
    }
}

/// Ends a table's change of the address space in the storage, which is accounted for again.
#[allow(
    reviewable::proof_only_argument,
    reason = "a step on the number kept with a common address space changes the proof-only entry of the table that makes it, so the entry goes with the step"
)]
pub(crate) fn end_change<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    storage: &Arc<CommonAddressSpace<Memory, Space>>,
    Tracked(membership): Tracked<&mut Membership>,
    Tracked(permission): Tracked<PointsTo<Option<Space>>>,
    Tracked(dropped): Tracked<&Map<Loc, Membership>>,
)
    requires
        storage.is_well_formed(),
        is_membership_of(*old(membership), &**storage),
        old(membership).phase() is InChange,
        is_permission_at_rest::<Memory, Space>(storage.identifier(), permission),
        dropped_is_consistent(*dropped),
        // The change gained no Serial allocation, or the table with what it dropped has all of the address space.
        serial_of::<Memory, Space>(permission).subset_of(old(membership).serial()) || old(
            membership,
        ).fraction() + unowned_fraction(*dropped, old(membership).identity()) == 1real,
    ensures
        final(membership).is_same_entry(*old(membership)),
        final(membership).fraction() == old(membership).fraction(),
        final(membership).phase() is AtRest,
        final(membership).serial() == serial_of::<Memory, Space>(permission),
    no_unwind
{
    let ghost identifier = storage.number.constant();
    atomic_with_ghost!(&storage.number => fetch_sub(CHANGE_IN_PROGRESS); update prev -> next; ghost count => {
        // A table whose entry makes the whole with what it dropped is the last table that has the address space.
        if !serial_of::<Memory, Space>(permission).subset_of(membership.serial()) && !is_last_table(
            count.members@,
            membership.member.key(),
        ) {
            let another = choose|other: nat|
                other != membership.member.key() && #[trigger] count.members@.contains_key(other)
                    && counts_as(count.members@.index(other), Counted::Tables);
            lemma_entry_with_dropped_is_bounded::<Memory, Space>(
                &count,
                &membership.name,
                &membership.member,
                dropped,
                identifier,
                prev as int,
                Some(another),
            );
        }
        step_end_change::<Memory, Space>(
            &mut count,
            &mut membership.member,
            permission,
            identifier,
            prev as int,
        );
    });
}

/// Accounts for a table that has the address space in the storage for what another table dropped of it.
pub(crate) proof fn account_for_dropped<
    Memory: wcontainers_memory::Memory,
    Space: AddressSpace<Memory>,
>(
    tracked storage: &Arc<CommonAddressSpace<Memory, Space>>,
    tracked membership: &Membership,
    tracked dropped: &mut Map<Loc, Membership>,
    tracked other: Membership,
    tracked entries: &Map<u64, Membership>,
    tracked credit: OpenInvariantCredit,
)
    requires
        storage.is_well_formed(),
        is_membership_of(*membership, &**storage),
        membership.phase() is AtRest || membership.phase() is InChange,
        dropped_is_consistent(*old(dropped)),
        other.is_consistent(),
        other.identity() == membership.identity(),
        other.is_dropped(),
    ensures
        dropped_is_consistent(*final(dropped)),
        final(dropped).dom() == old(dropped).dom().insert(membership.identity()),
        forall|identity: Loc|
            identity != membership.identity() && #[trigger] old(dropped).contains_key(identity)
                ==> final(dropped).index(identity) == old(dropped).index(identity),
        unowned_fraction(*final(dropped), membership.identity()) == unowned_fraction(
            *old(dropped),
            membership.identity(),
        ) + other.unowned_fraction(),
        membership.fraction() + unowned_fraction(*final(dropped), membership.identity()) <= 1real,
        forall|start: u64| #[trigger]
            entries.contains_key(start) && is_entry_of(entries.index(start), membership.identity())
                ==> entries.index(start).fraction() + unowned_fraction(
                *final(dropped),
                membership.identity(),
            ) <= 1real,
    opens_invariants [vstd::atomic_ghost::ATOMIC_NS]
{
    let identifier = storage.number.constant();
    let identity = membership.identity();
    let tracked name = membership.name.duplicate();
    let tracked Membership { name: other_name, member: other_member } = other;
    lemma_same_name(&name, &other_name);
    let tracked mut earlier: Option<GhostPointsTo<nat, Member>> = None;
    if dropped.dom().contains(identity) {
        let tracked Membership { name: earlier_name, member: earlier_member } =
            dropped.tracked_remove(identity);
        lemma_same_name(&name, &earlier_name);
        earlier = Some(earlier_member);
    }
    let tracked mut accounted: Option<GhostPointsTo<nat, Member>> = None;
    vstd::invariant::open_atomic_invariant_in_proof!(credit => storage.number.atomic_inv.borrow() => pair => {
        let tracked (permission, mut count) = pair;
        let tracked step = step_account_for_dropped::<Memory, Space>(
            &mut count,
            &membership.member,
            earlier,
            other_member,
            identifier,
            permission.view().value as int,
        );
        lemma_entries_with_dropped_are_bounded::<Memory, Space>(
            &count,
            &name,
            &step,
            entries,
            identifier,
            permission.view().value as int,
        );
        accounted = Some(step);
        pair = (permission, count);
    });
    dropped.tracked_insert(identity, Membership { name, member: accounted.tracked_unwrap() });
}

} // verus!
