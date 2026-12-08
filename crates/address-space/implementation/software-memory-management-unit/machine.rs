//! An address space that keeps a change counter and a cleared-up-to number per core, and a logical core whose copies hit without a lock.
use alloc::sync::Arc;
use alloc::vec::Vec;
use vstd::prelude::*;
use vstd::resource::frac::FracGhost;
use vstd::resource::ghost_var::{GhostVar, GhostVarAuth};
use vstd::resource::map::{
    GhostMapAuth, GhostPersistentPointsTo, GhostPersistentSubmap, GhostPointsTo,
};
use vstd::resource::pcm::Resource;
use vstd::resource::Loc;
use vstd::rwlock::RwLock;
use vstd::tokens::InstanceId;
use wcontainers_address_space::*;
use wcontainers_capability_table::*;
use wcontainers_logical_core::*;
use wcontainers_machine_owned::{MachineIdentifier, MachineOwned};
use wcontainers_memory_capability_table::*;
use wcontainers_memory_shard::{Access, DataPermission, MemoryPermissions, MemoryShard};
use wcontainers_volatile_bytes::{SharedVolatileBytesMut, VolatileBytes, VolatileBytesMut};

use wcontainers_memory::allocation_log::{MemoryAllocationChange, MemoryAllocationLog};
use wcontainers_volatile_bytes_counted::{BareBytes, HostCoreMemory};
// VERUS: proof functions exist only when Verus checks the crate, so their import is left out of plain builds.
#[cfg(verus_keep_ghost)]
use wcontainers_volatile_bytes_counted::fresh_token;

use crate::entries::*;
use crate::memory::{AllocateError, SoftwareMemory};
use crate::numbers::*;
use crate::shared::*;
use crate::table::{
    clone_capability, find_sorted, SoftwareAddressSpaceCapability, SoftwareMemoryCapabilityTable,
};
// VERUS: proof functions exist only when Verus checks the crate, so their import is left out of plain builds.
#[cfg(verus_keep_ghost)]
use crate::table::{capabilities_are_sorted, capability_precedes, lemma_eq_is_same};
use crate::view::*;
use crate::window::{ReadWindow, Window};

verus! {

/// Whether some copy the core holds allows the access (the logical core's helper, moved here because no interface uses it any more).
pub open spec fn copies_allow_access<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(
    copies: TranslationLookasideBuffer<Memory, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
    address: u64,
    length: u64,
    access: Access,
) -> bool {
    exists|
        start_in_task: u64,
        start: u64,
        shard: wcontainers_memory_shard::MemoryShard<Memory::View>,
    | #[trigger]
        copy_allows_access(
            copies,
            memory_capabilities,
            start_in_task,
            start,
            shard,
            address,
            length,
            access,
        )
}

broadcast use {vstd::set_lib::range_set_properties, Seq::to_set_ensures};

/// The ghost parts an address space holds: the record of every state, its length, its shares of the floors, and which cores cache it.
#[verifier::reject_recursive_types(V)]
pub tracked struct SpaceGhost<V> {
    pub tracked history: GhostMapAuth<int, Record<V>>,
    pub tracked length: GhostVarAuth<nat>,
    pub tracked floors: Map<nat, FracGhost<Floor<V>>>,
    pub tracked unclaimed: Map<nat, FracGhost<Floor<V>>>,
    pub tracked members: GhostMapAuth<nat, ()>,
}

pub open spec fn ghost_is_well_formed<V: VolatileBytes>(
    space_ghost: SpaceGhost<V>,
    predicate: BoardPredicate,
) -> bool {
    let length = space_ghost.length@;
    let records = space_ghost.history@;

    &&& floors_are_placed(predicate)
    &&& space_ghost.history.id() == predicate.history
    &&& space_ghost.length.id() == predicate.length
    &&& space_ghost.members.id() == predicate.members
    &&& length >= 1
    &&& forall|key: int| #[trigger] records.contains_key(key) <==> board_key() <= key < length
    &&& records[board_key()].1 == predicate
    &&& forall|position: int|
        0 <= position < length ==> {
            &&& shards_are_disjoint(#[trigger] records[position].0)
            &&& memory_shards_lie_within(records[position].0, predicate.covers)
        }
    &&& space_ghost.members@.dom().subset_of(core_indexes(predicate.cores))
    &&& forall|core: nat|
        core < predicate.cores ==> {
            &&& #[trigger] space_ghost.floors.contains_key(core)
            &&& space_ghost.floors[core].id() == predicate.floors[core]
            &&& space_ghost.floors[core].frac() == space_part()
            &&& floor_is_placed(space_ghost.floors[core]@, length)
            &&& !space_ghost.members@.contains_key(core) ==> {
                &&& space_ghost.unclaimed.contains_key(core)
                &&& space_ghost.unclaimed[core].id() == predicate.floors[core]
                &&& space_ghost.unclaimed[core].frac() == core_part()
            }
        }
}

/// The newest state of the record.
pub open spec fn newest_of<V: VolatileBytes>(space_ghost: SpaceGhost<V>) -> Map<
    u64,
    MemoryShard<V>,
> {
    space_ghost.history@[space_ghost.length@ - 1].0
}

// VERUS: a spec function on `&self` cannot use the type invariant, so the state is the newest shards only while they are placed, which they always are.
pub open spec fn state_of<V: VolatileBytes>(space_ghost: SpaceGhost<V>, covers: u64) -> Map<
    u64,
    MemoryShard<V>,
> {
    if shards_are_disjoint(newest_of(space_ghost)) && memory_shards_lie_within(
        newest_of(space_ghost),
        covers,
    ) {
        newest_of(space_ghost)
    } else {
        Map::empty()
    }
}

/// The parts of an address space: its newest shards, which cores cache it, and each core's row and counters.
///
/// It also keeps the count of changes, the range the last one touched, and its ghost parts.
#[verifier::reject_recursive_types(V)]
pub struct SpaceParts<V> {
    pub shards: Vec<(u64, MemoryShard<V>)>,
    // The memory shards dropped and not yet taken back, with the addresses they started at.
    pub dropped: Vec<(u64, MemoryShard<V>)>,
    pub members: Vec<bool>,
    pub rows: Ghost<Seq<Set<(u64, MemoryShard<V>)>>>,
    pub changes: u64,
    pub last_change: AddressRange,
    pub cleared: Vec<u64>,
    pub ghost_parts: Tracked<SpaceGhost<V>>,
}

/// A core's row.
pub open spec fn row_of<V>(parts: SpaceParts<V>, core: nat) -> Set<(u64, MemoryShard<V>)> {
    parts.rows@[core as int]
}

/// Each caching core's row of the buffer.
pub open spec fn buffer_of<V>(parts: SpaceParts<V>) -> Map<CoreIndex, Set<(u64, MemoryShard<V>)>> {
    Map::new(parts.ghost_parts@.members@.dom(), |core: nat| row_of(parts, core))
}

/// Whether a shard holds no address.
pub open spec fn holds_no_address<V: VolatileBytes>(held: (u64, MemoryShard<V>)) -> bool {
    held.1.backing.spec_view_target().length == 0
}

/// Whether a shard holds no address or lies within the range.
pub open spec fn lies_in<V: VolatileBytes>(
    held: (u64, MemoryShard<V>),
    range: AddressRange,
) -> bool {
    ||| holds_no_address(held)
    ||| (range.address <= held.0 && held.0 + held.1.backing.spec_view_target().length
        <= range.address + range.length)
}

/// What the counters say of a caching core's row.
///
/// Cleared up to the last change, it holds no address; up to the one before, it lies in the last change's range.
pub open spec fn counters_hold<V: VolatileBytes>(parts: SpaceParts<V>, core: int) -> bool {
    let row = parts.rows@[core];
    let cleared = parts.cleared@[core];

    &&& cleared <= parts.changes
    &&& parts.changes < u64::MAX && cleared == parts.changes ==> forall|held: (u64, MemoryShard<V>)|
     #[trigger]
        row.contains(held) ==> holds_no_address(held)
    &&& parts.changes < u64::MAX && cleared + 1 == parts.changes ==> forall|
        held: (u64, MemoryShard<V>),
    | #[trigger]
        row.contains(held) ==> lies_in(held, parts.last_change)
}

/// Says whether one of the ranges holds all of `last`.
pub open spec fn ranges_cover(ranges: Seq<AddressRange>, last: AddressRange) -> bool {
    exists|index: int|
        0 <= index < ranges.len() && #[trigger] ranges[index].address <= last.address
            && last.address + last.length <= ranges[index].address + ranges[index].length
}

/// Whether an invalidate may clear the whole row (`full`) and set the core's cleared-up-to count to `cleared`.
pub open spec fn plan_is_sound<V>(
    parts: SpaceParts<V>,
    core: int,
    ranges: Seq<AddressRange>,
    full: bool,
    cleared: u64,
) -> bool {
    &&& cleared <= parts.changes
    &&& full ==> cleared == parts.changes
    &&& !full ==> {
        ||| cleared == parts.cleared@[core]
        ||| (cleared == parts.changes && parts.cleared@[core] + 1 == parts.changes && ranges_cover(
            ranges,
            parts.last_change,
        ))
    }
}

/// The rows after a change: every caching core's row with the taken shards added.
pub open spec fn rows_with_taken<V>(
    rows: Seq<Set<(u64, MemoryShard<V>)>>,
    members: Seq<bool>,
    taken: Set<(u64, MemoryShard<V>)>,
) -> Seq<Set<(u64, MemoryShard<V>)>> {
    Seq::new(
        rows.len(),
        |core: int|
            if members[core] {
                rows[core].union(taken)
            } else {
                rows[core]
            },
    )
}

/// A core's row after its invalidate: empty after a full one, else the shards outside the ranges.
pub open spec fn row_after_invalidate<V: VolatileBytes>(
    row: Set<(u64, MemoryShard<V>)>,
    ranges: Seq<AddressRange>,
    full: bool,
) -> Set<(u64, MemoryShard<V>)> {
    if full {
        Set::empty()
    } else {
        row.filter(|held: (u64, MemoryShard<V>)| shard_is_outside_ranges(held.0, held.1, ranges))
    }
}

/// The row a core starts caching with.
pub open spec fn fresh_row<V>(old_row: Set<(u64, MemoryShard<V>)>) -> Set<(u64, MemoryShard<V>)> {
    Set::empty()
}

pub open spec fn parts_are_well_formed<V: VolatileBytes>(
    parts: SpaceParts<V>,
    predicate: BoardPredicate,
) -> bool {
    let space_ghost = parts.ghost_parts@;

    &&& ghost_is_well_formed(space_ghost, predicate)
    &&& keys_unique(parts.shards@)
    &&& view_of(parts.shards@) == newest_of(space_ghost)
    &&& parts.members@.len() == predicate.cores
    &&& parts.rows@.len() == predicate.cores
    &&& parts.cleared@.len() == predicate.cores
    &&& forall|core: int|
        0 <= core < predicate.cores ==> (#[trigger] parts.members@[core]
            <==> space_ghost.members@.contains_key(core as nat))
    &&& forall|core: nat|
        core < predicate.cores && #[trigger] space_ghost.members@.contains_key(core) ==> row_covers(
            space_ghost.history@,
            space_ghost.length@ as int,
            space_ghost.floors[core]@,
            row_of(parts, core),
        )
    &&& forall|core: int|
        0 <= core < predicate.cores && #[trigger] parts.members@[core] ==> counters_hold(
            parts,
            core,
        )
}

#[verifier::reject_recursive_types(V)]
pub struct SoftwareAddressSpace<V: CachedView> {
    shared: Shared<V>,
    parts: SpaceParts<V>,
    // The capability that reaches this address space, which `as_capability` lends: its number in its machine, and its length.
    capability: SoftwareAddressSpaceCapability,
    // VERUS: a field that only proofs read is erased from plain builds, so its never-read warning is allowed.
    #[allow(dead_code)]
    name: Tracked<GhostPersistentPointsTo<u64, BoardPredicate>>,
    // VERUS: a field that only proofs read is erased from plain builds, so its never-read warning is allowed.
    #[allow(dead_code)]
    tie: Tracked<Resource<CoreNumbers>>,
    // for each core with a row, the entry of this address space in that core's record of what it joined.
    joined_by: Tracked<Map<nat, GhostPointsTo<u64, u64>>>,
}

/// Whether, for each core with a row, the address space holds its entry in that core number's record: its number and length.
pub open spec fn records_name_rows(
    members: Set<nat>,
    joined_by: Map<nat, GhostPointsTo<u64, u64>>,
    records: Map<nat, Loc>,
    number: u64,
    length: u64,
) -> bool {
    forall|core: nat| #[trigger]
        members.contains(core) ==> {
            &&& joined_by.contains_key(core)
            &&& joined_by[core].id() == records[core]
            &&& joined_by[core].key() == number
            &&& joined_by[core].value() == length
        }
}

impl<V: CachedView> SoftwareAddressSpace<V> {
    #[verifier::type_invariant]
    spec fn is_well_formed(self) -> bool {
        &&& parts_are_well_formed(self.parts, self.shared.pred())
        &&& self.capability.length == self.shared.pred().covers
        &&& self.capability.machine@ == MachineIdentifier(self.tie@.loc())
        &&& names_board(self.capability.number, self.name@, self.tie@, self.shared.pred())
        &&& (records_name_rows(
            self.parts.ghost_parts@.members@.dom(),
            self.joined_by@,
            memberships_of(self.tie@),
            self.capability.number,
            self.capability.length,
        ))
    }

    pub closed spec fn ghost_parts(self) -> SpaceGhost<V> {
        self.parts.ghost_parts@
    }

    pub closed spec fn predicate(self) -> BoardPredicate {
        self.shared.pred()
    }

    /// Where each core number of its machine keeps its record of the address spaces it joined.
    pub closed spec fn records(self) -> Map<nat, Loc> {
        memberships_of(self.tie@)
    }
}

/// Appends a state to the record and moves the board's newest record and length with it.
proof fn publish<V: VolatileBytes>(
    tracked space_ghost: &mut SpaceGhost<V>,
    tracked newest_record: &mut GhostPersistentPointsTo<int, Record<V>>,
    tracked board_length: &mut GhostVar<nat>,
    predicate: BoardPredicate,
    state: Map<u64, MemoryShard<V>>,
)
    requires
        ghost_is_well_formed(*old(space_ghost), predicate),
        old(board_length).id() == predicate.length,
        shards_are_disjoint(state),
        memory_shards_lie_within(state, predicate.covers),
    ensures
        ghost_is_well_formed(*final(space_ghost), predicate),
        final(space_ghost).floors == old(space_ghost).floors,
        final(space_ghost).unclaimed == old(space_ghost).unclaimed,
        final(space_ghost).members == old(space_ghost).members,
        final(space_ghost).length@ == old(space_ghost).length@ + 1,
        final(space_ghost).history.id() == old(space_ghost).history.id(),
        final(space_ghost).history@ == old(space_ghost).history@.insert(
            old(space_ghost).length@ as int,
            (state, predicate),
        ),
        final(board_length).id() == predicate.length,
        final(board_length)@ == final(space_ghost).length@,
        final(newest_record).id() == predicate.history,
        final(newest_record).key() == final(space_ghost).length@ - 1,
        final(newest_record).value().0 == state,
{
    let length = space_ghost.length@;
    space_ghost.length.agree(board_length);
    let tracked points_to = space_ghost.history.insert(length as int, (state, predicate));
    *newest_record = points_to.persist();
    space_ghost.length.update(board_length, length + 1);
    let records = space_ghost.history@;
    assert forall|key: int| #[trigger]
        records.contains_key(key) <==> board_key() <= key < length + 1 by {}
    assert forall|position: int| 0 <= position < length + 1 implies {
        &&& shards_are_disjoint(#[trigger] records[position].0)
        &&& memory_shards_lie_within(records[position].0, predicate.covers)
    } by {
        if position < length {
            assert(records[position] == old(space_ghost).history@[position]);
        }
    }
    assert forall|core: nat| core < predicate.cores implies {
        &&& #[trigger] space_ghost.floors.contains_key(core)
        &&& space_ghost.floors[core].id() == predicate.floors[core]
        &&& space_ghost.floors[core].frac() == space_part()
        &&& floor_is_placed(space_ghost.floors[core]@, space_ghost.length@)
        &&& !space_ghost.members@.contains_key(core) ==> {
            &&& space_ghost.unclaimed.contains_key(core)
            &&& space_ghost.unclaimed[core].id() == predicate.floors[core]
            &&& space_ghost.unclaimed[core].frac() == core_part()
        }
    } by {
        assert(old(space_ghost).floors.contains_key(core));
        let floor = space_ghost.floors[core]@;
        assert forall|held: (u64, MemoryShard<V>)|
            0 <= #[trigger] floor(held) <= space_ghost.length@ - 1 by {
            assert(floor_is_placed(old(space_ghost).floors[core]@, length));
        }
    }
}

/// Makes the address space's, the board's and the unclaimed core's shares of each core's floor, all at state zero.
#[verifier::spinoff_prover]
proof fn make_floors<V>(count: nat) -> (tracked floors: (
    Map<nat, FracGhost<Floor<V>>>,
    Map<nat, FracGhost<Floor<V>>>,
    Map<nat, FracGhost<Floor<V>>>,
))
    ensures
        forall|core: nat|
            core < count ==> {
                &&& #[trigger] floors.0.contains_key(core)
                &&& floors.1.contains_key(core)
                &&& floors.2.contains_key(core)
                &&& floors.0[core].id() == floors.1[core].id()
                &&& floors.2[core].id() == floors.1[core].id()
                &&& floors.0[core].frac() == space_part()
                &&& floors.1[core].frac() == board_part()
                &&& floors.2[core].frac() == core_part()
                &&& floors.0[core]@ == (|held: (u64, MemoryShard<V>)| 0int)
                &&& floors.1[core]@ == (|held: (u64, MemoryShard<V>)| 0int)
            },
    decreases count,
{
    if count == 0 {
        (Map::tracked_empty(), Map::tracked_empty(), Map::tracked_empty())
    } else {
        let tracked (mut space_floors, mut board_floors, mut unclaimed) = make_floors::<V>(
            (count - 1) as nat,
        );
        let tracked mut whole = FracGhost::<Floor<V>>::new(|held: (u64, MemoryShard<V>)| 0int);
        lemma_parts_make_whole();
        let tracked space_share = whole.split_to(space_part());
        let tracked core_share = whole.split_to(core_part());
        space_floors.tracked_insert((count - 1) as nat, space_share);
        board_floors.tracked_insert((count - 1) as nat, whole);
        unclaimed.tracked_insert((count - 1) as nat, core_share);
        (space_floors, board_floors, unclaimed)
    }
}

/// Sets a core's floor, with all three shares of it in hand.
proof fn set_floor<V: VolatileBytes>(
    tracked space_ghost: &mut SpaceGhost<V>,
    tracked board_floors: &mut Map<nat, FracGhost<Floor<V>>>,
    tracked part: &mut FracGhost<Floor<V>>,
    predicate: BoardPredicate,
    core: nat,
    floor: Floor<V>,
)
    requires
        ghost_is_well_formed(*old(space_ghost), predicate),
        core < predicate.cores,
        floor_is_placed(floor, old(space_ghost).length@),
        old(board_floors).contains_key(core),
        old(board_floors)[core].id() == predicate.floors[core],
        old(board_floors)[core].frac() == board_part(),
        old(part).id() == predicate.floors[core],
        old(part).frac() == core_part(),
    ensures
        ghost_is_well_formed(*final(space_ghost), predicate),
        final(space_ghost).history == old(space_ghost).history,
        final(space_ghost).length == old(space_ghost).length,
        final(space_ghost).members == old(space_ghost).members,
        final(space_ghost).unclaimed == old(space_ghost).unclaimed,
        final(space_ghost).floors == old(space_ghost).floors.insert(
            core,
            final(space_ghost).floors[core],
        ),
        final(space_ghost).floors[core]@ == floor,
        old(space_ghost).floors[core]@ == old(part)@,
        *final(board_floors) == old(board_floors).insert(core, final(board_floors)[core]),
        final(board_floors)[core].id() == predicate.floors[core],
        final(board_floors)[core].frac() == board_part(),
        final(board_floors)[core]@ == floor,
        final(part).id() == predicate.floors[core],
        final(part).frac() == core_part(),
        final(part)@ == floor,
{
    assert(space_ghost.floors.contains_key(core));
    let tracked mut space_share = space_ghost.floors.tracked_remove(core);
    let tracked mut board_share = board_floors.tracked_remove(core);
    let tracked core_share = part.take();
    lemma_parts_make_whole();
    board_share.combine(core_share);
    space_share.update_with(&mut board_share, floor);
    let tracked mut back = board_share.split_to(core_part());
    vstd::modes::tracked_swap(part, &mut back);
    space_ghost.floors.tracked_insert(core, space_share);
    board_floors.tracked_insert(core, board_share);
    assert forall|other: nat| other < predicate.cores implies {
        &&& #[trigger] space_ghost.floors.contains_key(other)
        &&& space_ghost.floors[other].id() == predicate.floors[other]
        &&& space_ghost.floors[other].frac() == space_part()
        &&& floor_is_placed(space_ghost.floors[other]@, space_ghost.length@)
        &&& !space_ghost.members@.contains_key(other) ==> {
            &&& space_ghost.unclaimed.contains_key(other)
            &&& space_ghost.unclaimed[other].id() == predicate.floors[other]
            &&& space_ghost.unclaimed[other].frac() == core_part()
        }
    } by {
        assert(old(space_ghost).floors.contains_key(other));
        if other != core {
            assert(space_ghost.floors[other] == old(space_ghost).floors[other]);
        }
    }
}

/// The board's and the address space's shares of each core's floor hold the same floor.
// Verified in its own prover, so that items added elsewhere in this file do not change its proof.
#[verifier::spinoff_prover]
proof fn lemma_floors_agree<V>(
    tracked board_floors: &Map<nat, FracGhost<Floor<V>>>,
    tracked space_floors: &Map<nat, FracGhost<Floor<V>>>,
    predicate: BoardPredicate,
    count: nat,
)
    requires
        count <= predicate.cores,
        forall|core: nat|
            core < predicate.cores ==> {
                &&& #[trigger] board_floors.contains_key(core)
                &&& space_floors.contains_key(core)
                &&& board_floors[core].id() == predicate.floors[core]
                &&& space_floors[core].id() == predicate.floors[core]
            },
    ensures
        forall|core: nat| core < count ==> #[trigger] board_floors[core]@ == space_floors[core]@,
    decreases count,
{
    if count > 0 {
        lemma_floors_agree(board_floors, space_floors, predicate, (count - 1) as nat);
        let core = (count - 1) as nat;
        board_floors.tracked_borrow(core).agree(space_floors.tracked_borrow(core));
    }
}

/// Builds a vector of `cores` copies of a flag.
fn per_core(cores: u64, value: bool) -> (made: Vec<bool>)
    ensures
        made@.len() == cores,
        forall|core: int| 0 <= core < cores ==> #[trigger] made@[core] == value,
{
    let mut made = Vec::new();
    let mut index = u64::MIN;
    while index < cores
        invariant
            index <= cores,
            made@.len() == index,
            forall|core: int| 0 <= core < index ==> #[trigger] made@[core] == value,
        decreases cores - index,
    {
        made.push(value);
        index = index + 1;
    }
    made
}

/// Says whether the access is one the permissions allow.
fn permits(permissions: MemoryPermissions, access: &Access) -> (allowed: bool)
    ensures
        allowed == match *access {
            Access::Read => permissions.data is Read || permissions.data is ReadWrite,
            Access::Write => permissions.data is ReadWrite,
            Access::Execute => permissions.execute,
        },
{
    match access {
        Access::Read => match permissions.data {
            DataPermission::None => false,
            _ => true,
        },
        Access::Write => match permissions.data {
            DataPermission::ReadWrite => true,
            _ => false,
        },
        Access::Execute => permissions.execute,
    }
}

/// Says whether a shard at `start` holds the `length` bytes from `offset` and allows the access.
fn allows<V: VolatileBytes>(
    start: u64,
    shard: &MemoryShard<V>,
    offset: u64,
    length: u64,
    access: &Access,
) -> (allowed: bool)
    ensures
        allowed == shard_allows_access(start, *shard, offset, length as nat, *access),
{
    let size = shard.backing.len();
    start <= offset && (offset as u128) < (start as u128) + (size as u128) && (offset as u128) + (
    length as u128) <= start as u128 + size as u128 && permits(shard.permissions, access)
}

/// Says whether no address of a shard of `length` bytes at `start` lies in one of the ranges.
#[verifier::loop_isolation(false)]
fn outside<V: VolatileBytes>(
    start: u64,
    length: u64,
    ranges: &[AddressRange],
    Ghost(shard): Ghost<MemoryShard<V>>,
) -> (outside: bool)
    requires
        shard.backing.spec_view_target().length == length,
    ensures
        outside == shard_is_outside_ranges(start, shard, ranges@),
{
    let mut index = 0;
    while index < ranges.len()
        invariant
            index <= ranges@.len(),
            forall|earlier: int, address: u64|
                #![trigger ranges@[earlier], contains_address(start, shard, address)]
                0 <= earlier < index && contains_address(start, shard, address) ==> !(
                ranges@[earlier].address <= address < ranges@[earlier].address
                    + ranges@[earlier].length),
        decreases ranges@.len() - index,
    {
        let range = ranges[index];
        let low = if start >= range.address {
            start
        } else {
            range.address
        };
        let end = start as u128 + length as u128;
        let range_end = range.address as u128 + range.length as u128;
        let high = if end <= range_end {
            end
        } else {
            range_end
        };
        if (low as u128) < high {
            proof {
                assert(contains_address(start, shard, low));
                assert(ranges@[index as int] == range);
                assert(!shard_is_outside_ranges(start, shard, ranges@));
            }
            return false;
        }
        index = index + 1;
    }
    true
}

/// A sequence with another appended holds exactly the elements of both.
proof fn lemma_to_set_append<X>(first: Seq<X>, second: Seq<X>)
    ensures
        (first + second).to_set() == first.to_set().union(second.to_set()),
{
    let both = first + second;
    assert forall|element: X| #[trigger]
        both.to_set().contains(element) <==> first.to_set().union(second.to_set()).contains(
            element,
        ) by {
        if both.contains(element) {
            let index = choose|index: int| 0 <= index < both.len() && both[index] == element;
            if index < first.len() {
                assert(first[index] == element);
            } else {
                assert(second[index - first.len()] == element);
            }
        }
        if first.contains(element) {
            let index = choose|index: int| 0 <= index < first.len() && first[index] == element;
            assert(both[index] == element);
        }
        if second.contains(element) {
            let index = choose|index: int| 0 <= index < second.len() && second[index] == element;
            assert(both[index + first.len()] == element);
        }
    }
    assert(both.to_set() =~= first.to_set().union(second.to_set()));
}

/// Copies the flags, with one core's flag set to `value`.
fn flags_with(flags: &Vec<bool>, replaced: u64, value: bool) -> (made: Vec<bool>)
    ensures
        made@ == flags@.update(replaced as int, value),
{
    let mut made = Vec::new();
    let mut index = usize::MIN;
    while index < flags.len()
        invariant
            index <= flags@.len(),
            made@.len() == index,
            forall|earlier: int|
                0 <= earlier < index ==> #[trigger] made@[earlier] == if earlier == replaced {
                    value
                } else {
                    flags@[earlier]
                },
        decreases flags@.len() - index,
    {
        if index as u64 == replaced {
            made.push(value);
        } else {
            made.push(flags[index]);
        }
        index = index + 1;
    }
    proof {
        assert(made@ =~= flags@.update(replaced as int, value));
    }
    made
}

/// Builds a vector of `cores` copies of a number.
fn per_core_number(cores: u64, value: u64) -> (made: Vec<u64>)
    ensures
        made@.len() == cores,
        forall|core: int| 0 <= core < cores ==> #[trigger] made@[core] == value,
{
    let mut made = Vec::new();
    let mut index = u64::MIN;
    while index < cores
        invariant
            index <= cores,
            made@.len() == index,
            forall|core: int| 0 <= core < index ==> #[trigger] made@[core] == value,
        decreases cores - index,
    {
        made.push(value);
        index = index + 1;
    }
    made
}

/// Copies the numbers, with one core's number set to `value`.
fn numbers_with(numbers: &Vec<u64>, replaced: u64, value: u64) -> (made: Vec<u64>)
    ensures
        made@ == numbers@.update(replaced as int, value),
{
    let mut made = Vec::new();
    let mut index = usize::MIN;
    while index < numbers.len()
        invariant
            index <= numbers@.len(),
            made@.len() == index,
            forall|earlier: int|
                0 <= earlier < index ==> #[trigger] made@[earlier] == if earlier == replaced {
                    value
                } else {
                    numbers@[earlier]
                },
        decreases numbers@.len() - index,
    {
        if index as u64 == replaced {
            made.push(value);
        } else {
            made.push(numbers[index]);
        }
        index = index + 1;
    }
    proof {
        assert(made@ =~= numbers@.update(replaced as int, value));
    }
    made
}

/// Says whether one of the ranges holds all of `last`.
#[verifier::loop_isolation(false)]
fn covers_last(ranges: &[AddressRange], last: AddressRange) -> (covered: bool)
    ensures
        covered ==> ranges_cover(ranges@, last),
{
    let mut index = 0;
    while index < ranges.len()
        invariant
            index <= ranges@.len(),
        decreases ranges@.len() - index,
    {
        let range = ranges[index];
        if range.address <= last.address && (last.address as u128) + (last.length as u128) <= (
        range.address as u128) + (range.length as u128) {
            proof {
                assert(ranges@[index as int] == range);
            }
            return true;
        }
        index = index + 1;
    }
    false
}

/// A shard that lies in a range a range of the list holds, and lies outside the list, holds no address.
proof fn lemma_outside_cover_holds_nothing<V: VolatileBytes>(
    held: (u64, MemoryShard<V>),
    ranges: Seq<AddressRange>,
    last: AddressRange,
)
    requires
        lies_in(held, last),
        ranges_cover(ranges, last),
        shard_is_outside_ranges(held.0, held.1, ranges),
    ensures
        holds_no_address(held),
{
    if !holds_no_address(held) {
        let index = choose|index: int|
            0 <= index < ranges.len() && #[trigger] ranges[index].address <= last.address
                && last.address + last.length <= ranges[index].address + ranges[index].length;
        assert(contains_address(held.0, held.1, held.0));
        assert(ranges[index].address <= held.0 < ranges[index].address + ranges[index].length);
    }
}

/// Whether the shards stay disjoint and within the address space once a shard is put at `start`.
pub open spec fn fits_beside<V: VolatileBytes>(
    before: Map<u64, MemoryShard<V>>,
    start: u64,
    length: nat,
    covers: u64,
) -> bool {
    &&& start + length <= covers
    &&& forall|other: u64| #[trigger]
        before.contains_key(other) && other != start ==> start + length <= other || other
            + before[other].backing.spec_view_target().length <= start
}

pub proof fn lemma_fits_beside<V: VolatileBytes>(
    before: Map<u64, MemoryShard<V>>,
    start: u64,
    shard: MemoryShard<V>,
    covers: u64,
)
    requires
        shards_are_disjoint(before),
        memory_shards_lie_within(before, covers),
        fits_beside(before, start, shard.backing.spec_view_target().length as nat, covers),
    ensures
        shards_are_disjoint(before.insert(start, shard)),
        memory_shards_lie_within(before.insert(start, shard), covers),
{
    let after = before.insert(start, shard);
    assert forall|first: u64, second: u64|
        after.contains_key(first) && after.contains_key(second) && first != second implies first
        + after.index(first).backing.spec_view_target().length <= second || second + after.index(
        second,
    ).backing.spec_view_target().length <= first by {
        if first == start {
            assert(before.contains_key(second));
        } else if second == start {
            assert(before.contains_key(first));
        } else {
            assert(before.contains_key(first));
            assert(before.contains_key(second));
        }
    }
    assert forall|other: u64| #[trigger] after.contains_key(other) implies other + after.index(
        other,
    ).backing.spec_view_target().length <= covers by {
        if other != start {
            assert(before.contains_key(other));
        }
    }
}

/// Replacing a shard by one with the same backing keeps the shards disjoint and within the address space.
pub proof fn lemma_same_backing_keeps_placed<V: VolatileBytes>(
    before: Map<u64, MemoryShard<V>>,
    address: u64,
    replacement: MemoryShard<V>,
    covers: u64,
)
    requires
        shards_are_disjoint(before),
        memory_shards_lie_within(before, covers),
        before.contains_key(address),
        before[address].backing == replacement.backing,
    ensures
        shards_are_disjoint(before.insert(address, replacement)),
        memory_shards_lie_within(before.insert(address, replacement), covers),
{
    let after = before.insert(address, replacement);
    assert forall|first: u64, second: u64|
        after.contains_key(first) && after.contains_key(second) && first != second implies first
        + after.index(first).backing.spec_view_target().length <= second || second + after.index(
        second,
    ).backing.spec_view_target().length <= first by {
        assert(before.contains_key(first));
        assert(before.contains_key(second));
    }
    assert forall|other: u64| #[trigger] after.contains_key(other) implies other + after.index(
        other,
    ).backing.spec_view_target().length <= covers by {
        assert(before.contains_key(other));
    }
}

/// Removing a shard keeps the shards disjoint and within the address space.
pub proof fn lemma_remove_keeps_placed<V: VolatileBytes>(
    before: Map<u64, MemoryShard<V>>,
    address: u64,
    covers: u64,
)
    requires
        shards_are_disjoint(before),
        memory_shards_lie_within(before, covers),
    ensures
        shards_are_disjoint(before.remove(address)),
        memory_shards_lie_within(before.remove(address), covers),
{
    let after = before.remove(address);
    assert forall|first: u64, second: u64|
        after.contains_key(first) && after.contains_key(second) && first != second implies first
        + after.index(first).backing.spec_view_target().length <= second || second + after.index(
        second,
    ).backing.spec_view_target().length <= first by {
        assert(before.contains_key(first));
        assert(before.contains_key(second));
    }
    assert forall|other: u64| #[trigger] after.contains_key(other) implies other + after.index(
        other,
    ).backing.spec_view_target().length <= covers by {
        assert(before.contains_key(other));
    }
}

/// Inserting a shard under a new key takes nothing out.
proof fn lemma_insert_takes_nothing<V>(
    before: Map<u64, MemoryShard<V>>,
    start: u64,
    shard: MemoryShard<V>,
)
    requires
        !before.contains_key(start),
    ensures
        before.kv_pairs().difference(before.insert(start, shard).kv_pairs()) == Set::<
            (u64, MemoryShard<V>),
        >::empty(),
{
    let after = before.insert(start, shard);
    assert forall|held: (u64, MemoryShard<V>)|
        !#[trigger] before.kv_pairs().difference(after.kv_pairs()).contains(held) by {
        lemma_kv_pairs(before, held.0, held.1);
        lemma_kv_pairs(after, held.0, held.1);
    }
    assert(before.kv_pairs().difference(after.kv_pairs()) =~= Set::<
        (u64, MemoryShard<V>),
    >::empty());
}

/// Replacing the shard at `start` takes out exactly the shard that was there, unless it is the same.
proof fn lemma_replace_takes_old<V>(
    before: Map<u64, MemoryShard<V>>,
    start: u64,
    shard: MemoryShard<V>,
)
    requires
        before.contains_key(start),
    ensures
        before.kv_pairs().difference(before.insert(start, shard).kv_pairs()) == if before[start]
            == shard {
            Set::<(u64, MemoryShard<V>)>::empty()
        } else {
            set![(start, before[start])]
        },
{
    let after = before.insert(start, shard);
    let expected = if before[start] == shard {
        Set::<(u64, MemoryShard<V>)>::empty()
    } else {
        set![(start, before[start])]
    };
    assert forall|held: (u64, MemoryShard<V>)| #[trigger]
        before.kv_pairs().difference(after.kv_pairs()).contains(held) <==> expected.contains(
            held,
        ) by {
        lemma_kv_pairs(before, held.0, held.1);
        lemma_kv_pairs(after, held.0, held.1);
    }
    assert(before.kv_pairs().difference(after.kv_pairs()) =~= expected);
}

/// Removing the shard at `start` takes out exactly that shard.
proof fn lemma_remove_takes_it<V>(before: Map<u64, MemoryShard<V>>, start: u64)
    requires
        before.contains_key(start),
    ensures
        before.kv_pairs().difference(before.remove(start).kv_pairs())
            == set![(start, before[start])],
{
    let after = before.remove(start);
    assert forall|held: (u64, MemoryShard<V>)| #[trigger]
        before.kv_pairs().difference(after.kv_pairs()).contains(held)
            <==> set![(start, before[start])].contains(held) by {
        lemma_kv_pairs(before, held.0, held.1);
        lemma_kv_pairs(after, held.0, held.1);
    }
    assert(before.kv_pairs().difference(after.kv_pairs()) =~= set![(start, before[start])]);
}

/// A sequence of one entry holds exactly that entry.
proof fn lemma_one_entry<V>(entry: (u64, MemoryShard<V>))
    ensures
        seq![entry].to_set() == set![entry],
{
    assert(seq![entry][0] == entry);
    assert(seq![entry].to_set() =~= set![entry]);
}

/// A shard that lies within the address space at a free start yet does not fit beside the others overlaps one of them.
pub proof fn lemma_unfit_overlaps<V: VolatileBytes>(
    before: Map<u64, MemoryShard<V>>,
    start: u64,
    shard: MemoryShard<V>,
    covers: u64,
)
    requires
        !before.contains_key(start),
        start + shard.backing.spec_view_target().length <= covers,
        !fits_beside(before, start, shard.backing.spec_view_target().length as nat, covers),
    ensures
        !shards_are_disjoint(before.insert(start, shard)),
{
    let other = choose|other: u64| #[trigger]
        before.contains_key(other) && other != start && !(start
            + shard.backing.spec_view_target().length <= other || other
            + before[other].backing.spec_view_target().length <= start);
    let after = before.insert(start, shard);
    assert(after.contains_key(start) && after.contains_key(other));
}

/// What one change does to an address space's list of shards, by position in it.
pub enum Edit<V> {
    /// Places a shard under a free address.
    Place(u64, MemoryShard<V>),
    /// Takes the shard out and keeps it among the dropped ones.
    Drop(usize),
    /// Gives the shard other permissions.
    Permit(usize, MemoryPermissions),
    /// Splits the shard this many bytes in.
    Split(usize, u64),
    /// Splits the shard's share and places a copy under a free address.
    Duplicate(usize, u64),
    /// Splits the shard's share and hands back a copy.
    Give(usize),
}

/// Whether a duplicate leaves `kept` and `copy`, each a view of the shard's bytes with its permissions, sharing its share.
pub open spec fn duplicates_shard<V: VolatileBytes>(
    shard: MemoryShard<V>,
    kept: MemoryShard<V>,
    copy: MemoryShard<V>,
) -> bool {
    &&& kept.permissions == shard.permissions
    &&& copy.permissions == shard.permissions
    &&& wcontainers_volatile_bytes::views_bytes_of(
        kept.backing,
        shard.backing,
        0,
        shard.backing.spec_view_target().length as int,
    )
    &&& wcontainers_volatile_bytes::views_bytes_of(
        copy.backing,
        shard.backing,
        0,
        shard.backing.spec_view_target().length as int,
    )
    &&& kept.backing.spec_view_target().ownership.frac()
        + copy.backing.spec_view_target().ownership.frac()
        == shard.backing.spec_view_target().ownership.frac()
}

/// Whether a split leaves `first` and `second`, the bytes before and from the offset, with the shard's permissions and share.
pub open spec fn splits_shard<V: VolatileBytes>(
    shard: MemoryShard<V>,
    offset: u64,
    first: MemoryShard<V>,
    second: MemoryShard<V>,
) -> bool {
    &&& wcontainers_volatile_bytes::views_bytes_of(first.backing, shard.backing, 0, offset as int)
    &&& wcontainers_volatile_bytes::views_bytes_of(
        second.backing,
        shard.backing,
        offset as int,
        shard.backing.spec_view_target().length - offset,
    )
    &&& first.permissions == shard.permissions
    &&& second.permissions == shard.permissions
    &&& first.backing.spec_view_target().ownership.frac()
        + second.backing.spec_view_target().ownership.frac()
        == shard.backing.spec_view_target().ownership.frac()
}

/// Whether the edit can be made: its position is in the list, and what it places fits.
pub open spec fn edit_applies<V: VolatileBytes>(
    shards: Seq<(u64, MemoryShard<V>)>,
    edit: Edit<V>,
    covers: u64,
) -> bool {
    let view = view_of(shards);
    match edit {
        Edit::Place(start, shard) => !view.contains_key(start) && fits_beside(
            view,
            start,
            shard.backing.spec_view_target().length as nat,
            covers,
        ),
        Edit::Drop(index) => index < shards.len(),
        Edit::Permit(index, permissions) => index < shards.len(),
        Edit::Split(index, offset) => index < shards.len() && 0 < offset
            < shards[index as int].1.backing.spec_view_target().length && shards[index as int].0
            + offset <= u64::MAX,
        Edit::Duplicate(index, start) => index < shards.len() && !view.contains_key(start)
            && fits_beside(
            view,
            start,
            shards[index as int].1.backing.spec_view_target().length as nat,
            covers,
        ),
        Edit::Give(index) => index < shards.len(),
    }
}

/// The range of the shard the edit changes; a place changes none, so it says all of them.
pub open spec fn edit_range<V: VolatileBytes>(
    shards: Seq<(u64, MemoryShard<V>)>,
    edit: Edit<V>,
    covers: u64,
) -> AddressRange {
    match edit {
        Edit::Place(start, shard) => AddressRange { address: 0, length: covers },
        Edit::Drop(index) => AddressRange {
            address: shards[index as int].0,
            length: shards[index as int].1.backing.spec_view_target().length,
        },
        Edit::Permit(index, permissions) => AddressRange {
            address: shards[index as int].0,
            length: shards[index as int].1.backing.spec_view_target().length,
        },
        Edit::Split(index, offset) => AddressRange {
            address: shards[index as int].0,
            length: shards[index as int].1.backing.spec_view_target().length,
        },
        Edit::Duplicate(index, start) => AddressRange {
            address: shards[index as int].0,
            length: shards[index as int].1.backing.spec_view_target().length,
        },
        Edit::Give(index) => AddressRange {
            address: shards[index as int].0,
            length: shards[index as int].1.backing.spec_view_target().length,
        },
    }
}

/// What the edit did to the state, the dropped shards and what it handed back.
pub open spec fn edit_result<V: VolatileBytes>(
    before: Seq<(u64, MemoryShard<V>)>,
    after: Seq<(u64, MemoryShard<V>)>,
    dropped_before: Seq<(u64, MemoryShard<V>)>,
    dropped_after: Seq<(u64, MemoryShard<V>)>,
    edit: Edit<V>,
    given: Option<MemoryShard<V>>,
) -> bool {
    let view = view_of(before);
    let changed = view_of(after);
    match edit {
        Edit::Place(start, shard) => changed == view.insert(start, shard) && dropped_after
            == dropped_before && given is None,
        Edit::Drop(index) => changed == view.remove(before[index as int].0) && dropped_after
            == dropped_before.push(before[index as int]) && given is None,
        Edit::Permit(index, permissions) => changed == view.insert(
            before[index as int].0,
            MemoryShard { backing: before[index as int].1.backing, permissions },
        ) && dropped_after == dropped_before && given is None,
        Edit::Split(index, offset) => {
            let start = before[index as int].0;
            let first = changed[start];
            let second = changed[(start + offset) as u64];
            &&& changed == view.insert(start, first).insert((start + offset) as u64, second)
            &&& splits_shard(before[index as int].1, offset, first, second)
            &&& dropped_after == dropped_before
            &&& given is None
        },
        Edit::Duplicate(index, new_start) => {
            let start = before[index as int].0;
            let kept = changed[start];
            let copy = changed[new_start];
            &&& changed == view.insert(start, kept).insert(new_start, copy)
            &&& duplicates_shard(before[index as int].1, kept, copy)
            &&& dropped_after == dropped_before
            &&& given is None
        },
        Edit::Give(index) => {
            let start = before[index as int].0;
            let kept = changed[start];
            &&& changed == view.insert(start, kept)
            &&& given matches Some(copy) && duplicates_shard(before[index as int].1, kept, copy)
            &&& dropped_after == dropped_before
        },
    }
}

/// The shards a change took out: those of the old state no longer in the new one.
pub open spec fn taken_by<V>(
    before: Map<u64, MemoryShard<V>>,
    after: Map<u64, MemoryShard<V>>,
) -> Set<(u64, MemoryShard<V>)> {
    before.kv_pairs().difference(after.kv_pairs())
}

/// The shards a change dropped: those of the old state whose address the new one holds nothing at.
pub open spec fn dropped_by<V>(
    before: Map<u64, MemoryShard<V>>,
    after: Map<u64, MemoryShard<V>>,
) -> vstd::multiset::Multiset<(u64, MemoryShard<V>)> {
    vstd::multiset::Multiset::from_set(
        before.kv_pairs().filter(|placed: (u64, MemoryShard<V>)| !after.contains_key(placed.0)),
    )
}

/// An empty list holds no dropped memory shard.
proof fn lemma_empty_list_drops_nothing<V>(dropped: Seq<(u64, MemoryShard<V>)>)
    requires
        dropped.len() == 0,
    ensures
        dropped.to_multiset() == vstd::multiset::Multiset::<(u64, MemoryShard<V>)>::empty(),
{
    broadcast use vstd::seq_lib::group_to_multiset_ensures, vstd::multiset::group_multiset_axioms;

    assert(dropped =~= Seq::<(u64, MemoryShard<V>)>::empty());
    assert(dropped.to_multiset() =~= vstd::multiset::Multiset::<(u64, MemoryShard<V>)>::empty());
}

/// A change that keeps every address drops nothing.
proof fn lemma_keeping_every_address_drops_nothing<V>(
    before: Map<u64, MemoryShard<V>>,
    after: Map<u64, MemoryShard<V>>,
)
    requires
        before.dom().subset_of(after.dom()),
    ensures
        dropped_by(before, after) == vstd::multiset::Multiset::<(u64, MemoryShard<V>)>::empty(),
{
    broadcast use vstd::multiset::group_multiset_axioms;

    let kept = before.kv_pairs().filter(
        |placed: (u64, MemoryShard<V>)| !after.contains_key(placed.0),
    );
    assert forall|placed: (u64, MemoryShard<V>)| !kept.contains(placed) by {
        lemma_kv_pairs(before, placed.0, placed.1);
    }
    assert(kept =~= Set::<(u64, MemoryShard<V>)>::empty());
    assert(dropped_by(before, after) =~= vstd::multiset::Multiset::<
        (u64, MemoryShard<V>),
    >::empty());
}

/// Removing one address drops exactly the shard there.
proof fn lemma_removing_drops_it<V>(before: Map<u64, MemoryShard<V>>, start: u64)
    requires
        before.contains_key(start),
    ensures
        dropped_by(before, before.remove(start)) == vstd::multiset::Multiset::singleton(
            (start, before[start]),
        ),
{
    broadcast use vstd::multiset::group_multiset_axioms;

    let after = before.remove(start);
    let kept = before.kv_pairs().filter(
        |placed: (u64, MemoryShard<V>)| !after.contains_key(placed.0),
    );
    assert forall|placed: (u64, MemoryShard<V>)|
        kept.contains(placed) <==> placed == (start, before[start]) by {
        lemma_kv_pairs(before, placed.0, placed.1);
    }
    assert(kept =~= set![(start, before[start])]);
    assert(dropped_by(before, after) =~= vstd::multiset::Multiset::singleton(
        (start, before[start]),
    ));
}

/// Makes the edit in place: moves views, never copies one, and keeps a dropped shard among the dropped ones.
fn edit_shards<V: CachedView>(
    shards: &mut Vec<(u64, MemoryShard<V>)>,
    dropped: &mut Vec<(u64, MemoryShard<V>)>,
    edit: Edit<V>,
    Ghost(covers): Ghost<u64>,
) -> (given: Option<MemoryShard<V>>)
    requires
        keys_unique(old(shards)@),
        shards_are_disjoint(view_of(old(shards)@)),
        memory_shards_lie_within(view_of(old(shards)@), covers),
        edit_applies(old(shards)@, edit, covers),
    ensures
        keys_unique(final(shards)@),
        shards_are_disjoint(view_of(final(shards)@)),
        memory_shards_lie_within(view_of(final(shards)@), covers),
        edit_result(old(shards)@, final(shards)@, old(dropped)@, final(dropped)@, edit, given),
        forall|held: (u64, MemoryShard<V>)| #[trigger]
            taken_by(view_of(old(shards)@), view_of(final(shards)@)).contains(held) ==> lies_in(
                held,
                edit_range(old(shards)@, edit, covers),
            ),
        final(dropped)@.to_multiset() == old(dropped)@.to_multiset().add(
            dropped_by(view_of(old(shards)@), view_of(final(shards)@)),
        ),
{
    broadcast use vstd::seq_lib::group_to_multiset_ensures, vstd::multiset::group_multiset_axioms;

    let ghost before = shards@;
    let ghost view = view_of(before);
    match edit {
        Edit::Place(start, shard) => {
            proof {
                lemma_view_contains(before, start);
                lemma_push_keeps_unique(before, (start, shard));
                lemma_view_push(before, (start, shard));
                lemma_fits_beside(view, start, shard, covers);
                lemma_insert_takes_nothing(view, start, shard);
                lemma_keeping_every_address_drops_nothing(view, view.insert(start, shard));
            }
            shards.push((start, shard));
            proof {
                assert(old(dropped)@.to_multiset().add(vstd::multiset::Multiset::empty()) =~= old(
                    dropped,
                )@.to_multiset());
            }
            None
        },
        Edit::Drop(index) => {
            proof {
                lemma_view_remove(before, index as int);
                lemma_view_index(before, index as int);
                lemma_remove_keeps_placed(view, before[index as int].0, covers);
                lemma_remove_takes_it(view, before[index as int].0);
                lemma_removing_drops_it(view, before[index as int].0);
            }
            let placed = shards.remove(index);
            dropped.push(placed);
            proof {
                assert(old(dropped)@.push(placed).to_multiset() == old(
                    dropped,
                )@.to_multiset().insert(placed));
                assert(old(dropped)@.to_multiset().insert(placed) =~= old(
                    dropped,
                )@.to_multiset().add(vstd::multiset::Multiset::singleton(placed)));
            }
            None
        },
        Edit::Permit(index, permissions) => {
            let (start, shard) = shards.remove(index);
            let changed = MemoryShard { backing: shard.backing, permissions };
            shards.insert(index, (start, changed));
            proof {
                assert(shards@ =~= before.update(index as int, (start, changed)));
                lemma_view_index(before, index as int);
                lemma_view_update(before, index as int, changed);
                lemma_same_backing_keeps_placed(view, start, changed, covers);
                lemma_replace_takes_old(view, start, changed);
                lemma_keeping_every_address_drops_nothing(view, view.insert(start, changed));
                assert(old(dropped)@.to_multiset().add(vstd::multiset::Multiset::empty()) =~= old(
                    dropped,
                )@.to_multiset());
            }
            None
        },
        Edit::Split(index, offset) => {
            let (start, shard) = shards.remove(index);
            let MemoryShard { backing: mut whole, permissions } = shard;
            let second_view = whole.split_off(offset);
            let first_view = whole;
            let second_start = start + offset;
            let first = MemoryShard { backing: first_view, permissions };
            let second = MemoryShard { backing: second_view, permissions };
            shards.insert(index, (start, first));
            let ghost middle_list = shards@;
            proof {
                assert(middle_list =~= before.update(index as int, (start, first)));
                lemma_view_index(before, index as int);
                lemma_view_update(before, index as int, first);
                let middle = view.insert(start, first);
                assert(view_of(middle_list) == middle);
                assert(!view.contains_key(second_start)) by {
                    if view.contains_key(second_start) {
                        assert(second_start != start);
                    }
                }
                lemma_view_contains(middle_list, second_start);
                assert(!middle.contains_key(second_start));
                lemma_push_keeps_unique(middle_list, (second_start, second));
                lemma_view_push(middle_list, (second_start, second));
                let after = middle.insert(second_start, second);
                assert forall|first_start: u64, other_start: u64|
                    after.contains_key(first_start) && after.contains_key(other_start)
                        && first_start != other_start implies first_start + after.index(
                    first_start,
                ).backing.spec_view_target().length <= other_start || other_start + after.index(
                    other_start,
                ).backing.spec_view_target().length <= first_start by {
                    if first_start != start && first_start != second_start {
                        assert(view.contains_key(first_start));
                    }
                    if other_start != start && other_start != second_start {
                        assert(view.contains_key(other_start));
                    }
                }
                assert forall|other: u64| #[trigger] after.contains_key(other) implies other
                    + after.index(other).backing.spec_view_target().length <= covers by {
                    if other != start && other != second_start {
                        assert(view.contains_key(other));
                    }
                }
                assert forall|held: (u64, MemoryShard<V>)| #[trigger]
                    taken_by(view, after).contains(held) implies held == (start, shard) by {
                    lemma_kv_pairs(view, held.0, held.1);
                    lemma_kv_pairs(after, held.0, held.1);
                }
                lemma_keeping_every_address_drops_nothing(view, after);
                assert(old(dropped)@.to_multiset().add(vstd::multiset::Multiset::empty()) =~= old(
                    dropped,
                )@.to_multiset());
                assert(after[start] == first);
                assert(after[second_start] == second);
            }
            shards.push((second_start, second));
            None
        },
        Edit::Duplicate(index, new_start) => {
            let (start, shard) = shards.remove(index);
            let MemoryShard { backing: mut kept_view, permissions } = shard;
            let length = kept_view.len();
            let copy_view = kept_view.slice(0, length);
            let kept = MemoryShard { backing: kept_view, permissions };
            let copy = MemoryShard { backing: copy_view, permissions };
            shards.insert(index, (start, kept));
            let ghost middle_list = shards@;
            proof {
                assert(middle_list =~= before.update(index as int, (start, kept)));
                lemma_view_index(before, index as int);
                lemma_view_update(before, index as int, kept);
                let middle = view.insert(start, kept);
                assert(view_of(middle_list) == middle);
                lemma_same_backing_length_keeps_placed(view, start, kept, covers);
                lemma_view_contains(before, new_start);
                assert(new_start != start);
                lemma_view_contains(middle_list, new_start);
                assert(!middle.contains_key(new_start));
                assert(fits_beside(
                    middle,
                    new_start,
                    copy.backing.spec_view_target().length as nat,
                    covers,
                )) by {
                    assert forall|other: u64| #[trigger]
                        middle.contains_key(other) && other != new_start implies new_start
                        + copy.backing.spec_view_target().length <= other || other
                        + middle[other].backing.spec_view_target().length <= new_start by {
                        assert(view.contains_key(other));
                    }
                }
                lemma_fits_beside(middle, new_start, copy, covers);
                lemma_push_keeps_unique(middle_list, (new_start, copy));
                lemma_view_push(middle_list, (new_start, copy));
                let after = middle.insert(new_start, copy);
                assert forall|held: (u64, MemoryShard<V>)| #[trigger]
                    taken_by(view, after).contains(held) implies held == (start, shard) by {
                    lemma_kv_pairs(view, held.0, held.1);
                    lemma_kv_pairs(after, held.0, held.1);
                }
                lemma_keeping_every_address_drops_nothing(view, after);
                assert(old(dropped)@.to_multiset().add(vstd::multiset::Multiset::empty()) =~= old(
                    dropped,
                )@.to_multiset());
                assert(after[start] == kept);
                assert(after[new_start] == copy);
            }
            shards.push((new_start, copy));
            None
        },
        Edit::Give(index) => {
            let (start, shard) = shards.remove(index);
            let MemoryShard { backing: mut kept_view, permissions } = shard;
            let length = kept_view.len();
            let copy_view = kept_view.slice(0, length);
            let kept = MemoryShard { backing: kept_view, permissions };
            let copy = MemoryShard { backing: copy_view, permissions };
            shards.insert(index, (start, kept));
            proof {
                assert(shards@ =~= before.update(index as int, (start, kept)));
                lemma_view_index(before, index as int);
                lemma_view_update(before, index as int, kept);
                lemma_same_backing_length_keeps_placed(view, start, kept, covers);
                let after = view.insert(start, kept);
                assert forall|held: (u64, MemoryShard<V>)| #[trigger]
                    taken_by(view, after).contains(held) implies held == (start, shard) by {
                    lemma_kv_pairs(view, held.0, held.1);
                    lemma_kv_pairs(after, held.0, held.1);
                }
                lemma_keeping_every_address_drops_nothing(view, after);
                assert(old(dropped)@.to_multiset().add(vstd::multiset::Multiset::empty()) =~= old(
                    dropped,
                )@.to_multiset());
            }
            Some(copy)
        },
    }
}

/// Replacing a shard by one of the same length keeps the shards disjoint and within the address space.
pub proof fn lemma_same_backing_length_keeps_placed<V: VolatileBytes>(
    before: Map<u64, MemoryShard<V>>,
    address: u64,
    replacement: MemoryShard<V>,
    covers: u64,
)
    requires
        shards_are_disjoint(before),
        memory_shards_lie_within(before, covers),
        before.contains_key(address),
        before[address].backing.spec_view_target().length
            == replacement.backing.spec_view_target().length,
    ensures
        shards_are_disjoint(before.insert(address, replacement)),
        memory_shards_lie_within(before.insert(address, replacement), covers),
{
    let after = before.insert(address, replacement);
    assert forall|first: u64, second: u64|
        after.contains_key(first) && after.contains_key(second) && first != second implies first
        + after.index(first).backing.spec_view_target().length <= second || second + after.index(
        second,
    ).backing.spec_view_target().length <= first by {
        assert(before.contains_key(first));
        assert(before.contains_key(second));
    }
    assert forall|other: u64| #[trigger] after.contains_key(other) implies other + after.index(
        other,
    ).backing.spec_view_target().length <= covers by {
        assert(before.contains_key(other));
    }
}

impl<V: CachedView> SoftwareAddressSpace<V> {
    /// Takes the board's lock and shows that its newest shards are the newest state and its floors are the address space's.
    fn open_board<'board>(&self, shared: &'board Shared<V>) -> (opened: (
        Board<V>,
        vstd::rwlock::WriteHandle<'board, Board<V>, BoardPredicate>,
    ))
        requires
            *shared == self.shared,
        ensures
            opened.1.rwlock() == *self.shared,
            board_is_well_formed(self.shared.pred(), opened.0),
            view_of(opened.0.newest@) == newest_of(self.ghost_parts()),
            opened.0.length@@ == self.ghost_parts().length@,
            forall|core: nat|
                core < self.shared.pred().cores ==> #[trigger] opened.0.floors@[core]@
                    == self.ghost_parts().floors[core]@,
    {
        proof {
            use_type_invariant(self);
        }
        let (board, handle) = shared.acquire_write();
        proof {
            self.parts.ghost_parts.borrow().length.agree(board.length.borrow());
            board.newest_record.borrow().agree(&self.parts.ghost_parts.borrow().history);
            lemma_floors_agree(
                board.floors.borrow(),
                &self.parts.ghost_parts.borrow().floors,
                self.shared.pred(),
                self.shared.pred().cores,
            );
        }
        (board, handle)
    }

    /// Makes the edit, publishes the shards as the newest state in the board, adds the taken shards to every caching core's row,
    /// and counts the change.
    fn apply_change(
        parts: &mut SpaceParts<V>,
        board: &mut Board<V>,
        edit: Edit<V>,
        last: AddressRange,
        Ghost(predicate): Ghost<BoardPredicate>,
    ) -> (given: Option<MemoryShard<V>>)
        requires
            parts_are_well_formed(*old(parts), predicate),
            edit_applies(old(parts).shards@, edit, predicate.covers),
            last == edit_range(old(parts).shards@, edit, predicate.covers),
            board_is_well_formed(predicate, *old(board)),
            old(board).length@@ == old(parts).ghost_parts@.length@,
        ensures
            parts_are_well_formed(*final(parts), predicate),
            board_is_well_formed(predicate, *final(board)),
            final(parts).ghost_parts@.members == old(parts).ghost_parts@.members,
            newest_of(final(parts).ghost_parts@) == view_of(final(parts).shards@),
            edit_result(
                old(parts).shards@,
                final(parts).shards@,
                old(parts).dropped@,
                final(parts).dropped@,
                edit,
                given,
            ),
            final(parts).dropped@.to_multiset() == old(parts).dropped@.to_multiset().add(
                dropped_by(view_of(old(parts).shards@), view_of(final(parts).shards@)),
            ),
            forall|core: nat| #[trigger]
                final(parts).ghost_parts@.members@.contains_key(core) ==> row_of(
                    *final(parts),
                    core,
                ) == row_of(*old(parts), core).union(
                    taken_by(view_of(old(parts).shards@), view_of(final(parts).shards@)),
                ),
    {
        proof {
            let length = parts.ghost_parts@.length@ as int;
            assert(shards_are_disjoint(parts.ghost_parts@.history@[length - 1].0));
            assert(memory_shards_lie_within(
                parts.ghost_parts@.history@[length - 1].0,
                predicate.covers,
            ));
        }
        let ghost old_shards = parts.shards@;
        let given = edit_shards(
            &mut parts.shards,
            &mut parts.dropped,
            edit,
            Ghost(predicate.covers),
        );
        let ghost taken = taken_by(view_of(old_shards), view_of(parts.shards@));
        let newest = bare_shards(&parts.shards);
        board.newest = Ghost(parts.shards@);
        board.bare_newest = newest;
        let ghost before = *parts;
        let ghost records = parts.ghost_parts@.history@;
        let ghost length = parts.ghost_parts@.length@ as int;
        let ghost state = view_of(parts.shards@);
        proof {
            publish(
                parts.ghost_parts.borrow_mut(),
                board.newest_record.borrow_mut(),
                board.length.borrow_mut(),
                predicate,
                state,
            );
        }
        parts.rows = Ghost(rows_with_taken(parts.rows@, parts.members@, taken));
        if parts.changes < u64::MAX {
            parts.changes = parts.changes + 1;
        }
        parts.last_change = last;
        proof {
            let space_ghost = parts.ghost_parts@;
            let after = space_ghost.history@;
            assert forall|core: nat| core < predicate.cores implies {
                &&& #[trigger] board.floors@.contains_key(core)
                &&& board.floors@[core].id() == predicate.floors[core]
                &&& board.floors@[core].frac() == board_part()
                &&& floor_is_placed(board.floors@[core]@, board.length@@)
            } by {
                assert(old(board).floors@.contains_key(core));
                let floor = board.floors@[core]@;
                assert forall|held: (u64, MemoryShard<V>)|
                    0 <= #[trigger] floor(held) <= board.length@@ - 1 by {
                    assert(floor_is_placed(old(board).floors@[core]@, old(board).length@@));
                }
            }
            assert(board_is_well_formed(predicate, *board));
            assert forall|core: int| 0 <= core < predicate.cores implies (
            #[trigger] parts.members@[core] <==> space_ghost.members@.contains_key(
                core as nat,
            )) by {
                assert(before.members@[core] <==> before.ghost_parts@.members@.contains_key(
                    core as nat,
                ));
            }
            assert forall|core: nat| #[trigger]
                space_ghost.members@.contains_key(core) implies row_of(*parts, core) == row_of(
                before,
                core,
            ).union(taken) by {
                assert(space_ghost.members@.dom().subset_of(core_indexes(predicate.cores)));
                assert(core_indexes(predicate.cores).contains(core));
                assert(before.members@[core as int]);
            }
            assert forall|core: nat|
                core < predicate.cores && #[trigger] space_ghost.members@.contains_key(
                    core,
                ) implies row_covers(
                after,
                length + 1,
                space_ghost.floors[core]@,
                row_of(*parts, core),
            ) by {
                let floor = space_ghost.floors[core]@;
                assert(row_covers(records, length, floor, row_of(before, core)));
                assert forall|position: int, held: (u64, MemoryShard<V>)|
                    floor(held) <= position < length + 1 - 1 && #[trigger] taken_out_at(
                        after,
                        position,
                        held,
                    ) implies row_of(*parts, core).contains(held) by {
                    if position < length - 1 {
                        assert(after[position] == records[position]);
                        assert(after[position + 1] == records[position + 1]);
                        assert(taken_out_at(records, position, held));
                    } else {
                        assert(after[position] == records[length - 1]);
                        assert(after[position + 1].0 == state);
                        assert(taken.contains(held));
                    }
                }
            }
            assert forall|core: int|
                0 <= core < predicate.cores
                    && #[trigger] parts.members@[core] implies counters_hold(*parts, core) by {
                assert(before.members@[core]);
                assert(counters_hold(before, core));
                let row = parts.rows@[core];
                assert(row == before.rows@[core].union(taken));
                if parts.changes < u64::MAX && parts.cleared@[core] + 1 == parts.changes {
                    assert(before.cleared@[core] == before.changes);
                    assert forall|held: (u64, MemoryShard<V>)| #[trigger]
                        row.contains(held) implies lies_in(held, parts.last_change) by {
                        if before.rows@[core].contains(held) {
                            assert(holds_no_address(held));
                        }
                    }
                }
            }
        }
        given
    }

    /// The range of the shard an edit changes, or all of the address space for a place.
    fn range_of_edit(&self, edit: &Edit<V>) -> (range: AddressRange)
        requires
            edit_applies(self.parts.shards@, *edit, self.shared.pred().covers),
        ensures
            range == edit_range(self.parts.shards@, *edit, self.shared.pred().covers),
    {
        proof {
            use_type_invariant(self);
        }
        let index = match edit {
            Edit::Place(_, _) => {
                return AddressRange { address: 0, length: self.capability.length };
            },
            Edit::Drop(index) => *index,
            Edit::Permit(index, _) => *index,
            Edit::Split(index, _) => *index,
            Edit::Duplicate(index, _) => *index,
            Edit::Give(index) => *index,
        };
        AddressRange {
            address: self.parts.shards[index].0,
            length: self.parts.shards[index].1.backing.len(),
        }
    }

    /// Makes the edit, the newest state, and adds the shards the change took out to every caching core's row.
    fn change(&mut self, edit: Edit<V>) -> (given: Option<MemoryShard<V>>)
        requires
            edit_applies(old(self).parts.shards@, edit, old(self).shared.pred().covers),
        ensures
            old(self).ensures_on_change(final(self)),
            edit_result(
                old(self).parts.shards@,
                final(self).parts.shards@,
                old(self).parts.dropped@,
                final(self).parts.dropped@,
                edit,
                given,
            ),
            final(self).state() == view_of(final(self).parts.shards@),
            old(self).state() == view_of(old(self).parts.shards@),
            final(self).shared == old(self).shared,
            final(self).capability.length == old(self).capability.length,
    {
        proof {
            use_type_invariant(&*self);
        }
        let ghost before = *self;
        let ghost covers = self.shared.pred().covers;
        proof {
            let length = before.ghost_parts().length@ as int;
            assert(shards_are_disjoint(before.ghost_parts().history@[length - 1].0));
            assert(memory_shards_lie_within(before.ghost_parts().history@[length - 1].0, covers));
            assert(before.state() == newest_of(before.ghost_parts()));
        }
        let last = self.range_of_edit(&edit);
        let shared = Arc::clone(&self.shared);
        let (mut board, handle) = self.open_board(&shared);
        let ghost predicate = self.shared.pred();
        // VERUS: no call that may unwind may hold a mutable borrow of a field under a type invariant, and moving views does, so
        // the change swaps a placeholder in, edits this address space's parts as a local, and puts it back.
        let mut moved = Self::new_covering(self.capability.length);
        core::mem::swap(self, &mut moved);
        proof {
            use_type_invariant(&moved);
        }
        let SoftwareAddressSpace { shared: kept, mut parts, capability, name, tie, joined_by } =
            moved;
        let given = Self::apply_change(&mut parts, &mut board, edit, last, Ghost(predicate));
        handle.release_write(board);
        *self = SoftwareAddressSpace { shared: kept, parts, capability, name, tie, joined_by };
        proof {
            let buffer_before = before.presumed_translation_lookaside_buffers();
            let buffer_after = self.presumed_translation_lookaside_buffers();
            assert(buffer_after.dom() =~= buffer_before.dom());
            {
                assert forall|core: CoreIndex| #[trigger]
                    buffer_before.contains_key(core) implies buffer_after[core]
                    == buffer_before[core].union(
                    before.state().kv_pairs().difference(self.state().kv_pairs()),
                ) by {}
            }
        }
        proof {
            use_type_invariant(&*self);
        }
        given
    }

    /// A call that changed nothing keeps the buffer.
    proof fn lemma_unchanged_keeps_buffer(space: Self)
        ensures
            space.ensures_on_change(&space),
    {
        broadcast use vstd::multiset::group_multiset_axioms;

        lemma_keeping_every_address_drops_nothing(
            state_of(space.parts.ghost_parts@, space.capability.length),
            state_of(space.parts.ghost_parts@, space.capability.length),
        );
        assert(space.parts.dropped@.to_multiset().add(vstd::multiset::Multiset::empty())
            =~= space.parts.dropped@.to_multiset());
        let state = space.state();
        let buffer = space.presumed_translation_lookaside_buffers();
        assert forall|core: CoreIndex| #[trigger] buffer.contains_key(core) implies buffer[core]
            == buffer[core].union(state.kv_pairs().difference(state.kv_pairs())) by {
            assert(buffer[core] =~= buffer[core].union(
                state.kv_pairs().difference(state.kv_pairs()),
            ));
        }
    }

    fn find(&self, start: u64) -> (found: Option<usize>)
        ensures
            match found {
                Some(index) => {
                    &&& index < self.parts.shards@.len()
                    &&& self.parts.shards@[index as int].0 == start
                    &&& self.state().contains_key(start)
                    &&& self.state()[start] == self.parts.shards@[index as int].1
                },
                None => !self.state().contains_key(start),
            },
    {
        proof {
            use_type_invariant(self);
            lemma_view_contains(self.parts.shards@, start);
        }
        let found = find_key(&self.parts.shards, start);
        proof {
            if let Some(index) = found {
                lemma_view_index(self.parts.shards@, index as int);
            }
        }
        found
    }

    /// Says whether a shard of `length` bytes at `start` fits beside every other shard and within the address space.
    #[verifier::loop_isolation(false)]
    fn fits(&self, start: u64, length: u64) -> (fit: bool)
        ensures
            fit == fits_beside(self.state(), start, length as nat, self.shared.pred().covers),
    {
        proof {
            use_type_invariant(self);
        }
        // The address space places shards past the addresses it covers.
        if start > self.capability.length || length > self.capability.length - start {
            return false;
        }
        let mut index = 0;
        while index < self.parts.shards.len()
            invariant
                index <= self.parts.shards@.len(),
                forall|earlier: int|
                    0 <= earlier < index ==> {
                        let other = #[trigger] self.parts.shards@[earlier];
                        other.0 == start || start + length <= other.0 || other.0
                            + other.1.backing.spec_view_target().length <= start
                    },
            decreases self.parts.shards@.len() - index,
        {
            let other = self.parts.shards[index].0;
            let size = self.parts.shards[index].1.backing.len();
            if other != start && !(start as u128 + length as u128 <= other as u128 || other as u128
                + size as u128 <= start as u128) {
                proof {
                    lemma_view_index(self.parts.shards@, index as int);
                }
                return false;
            }
            index = index + 1;
        }
        proof {
            assert forall|other: u64| #[trigger]
                self.state().contains_key(other) && other != start implies start + length <= other
                || other + self.state()[other].backing.spec_view_target().length <= start by {
                lemma_view_contains(self.parts.shards@, other);
                let position = choose|position: int|
                    0 <= position < self.parts.shards@.len()
                        && #[trigger] self.parts.shards@[position].0 == other;
                lemma_view_index(self.parts.shards@, position);
            }
        }
        true
    }

    /// Records the core as caching the address space with an empty row cleared up to the last change.
    ///
    /// It moves the core's share of its floor out and raises its floor to the newest state.
    // Verified in its own prover, so that items added elsewhere in this file do not change its proof.
    #[verifier::spinoff_prover]
    fn enroll(
        parts: &mut SpaceParts<V>,
        board: &mut Board<V>,
        core: u64,
        members: Vec<bool>,
        cleared: Vec<u64>,
        Ghost(predicate): Ghost<BoardPredicate>,
        Tracked(name): Tracked<GhostPersistentPointsTo<u64, BoardPredicate>>,
    ) -> (joined: Tracked<JoinedSpace<V>>)
        requires
            parts_are_well_formed(*old(parts), predicate),
            core < predicate.cores,
            !old(parts).members@[core as int],
            members@ == old(parts).members@.update(core as int, true),
            cleared@ == old(parts).cleared@.update(core as int, old(parts).changes),
            board_is_well_formed(predicate, *old(board)),
            old(board).length@@ == old(parts).ghost_parts@.length@,
        ensures
            parts_are_well_formed(*final(parts), predicate),
            board_is_well_formed(predicate, *final(board)),
            final(parts).shards == old(parts).shards,
            final(parts).dropped == old(parts).dropped,
            final(parts).ghost_parts@.history == old(parts).ghost_parts@.history,
            final(parts).ghost_parts@.length == old(parts).ghost_parts@.length,
            final(parts).ghost_parts@.members@ == old(parts).ghost_parts@.members@.insert(
                core as nat,
                (),
            ),
            row_of(*final(parts), core as nat) == fresh_row(row_of(*old(parts), core as nat)),
            forall|other: nat|
                other < predicate.cores && other != core as nat ==> row_of(*final(parts), other)
                    == row_of(*old(parts), other),
            joined_is_well_formed(joined@, predicate, core as nat),
            joined@.name == name,
        no_unwind
    {
        let ghost before = *parts;
        let tracked joined;
        proof {
            let space_ghost = parts.ghost_parts@;
            assert(space_ghost.floors.contains_key(core as nat));
            assert(!space_ghost.members@.contains_key(core as nat));
            let tracked member = parts.ghost_parts.borrow_mut().members.insert(core as nat, ());
            let tracked mut part = parts.ghost_parts.borrow_mut().unclaimed.tracked_remove(
                core as nat,
            );
            let fresh = parts.ghost_parts@;
            assert forall|other: nat| other < predicate.cores implies {
                &&& #[trigger] fresh.floors.contains_key(other)
                &&& fresh.floors[other].id() == predicate.floors[other]
                &&& fresh.floors[other].frac() == space_part()
                &&& floor_is_placed(fresh.floors[other]@, fresh.length@)
                &&& !fresh.members@.contains_key(other) ==> {
                    &&& fresh.unclaimed.contains_key(other)
                    &&& fresh.unclaimed[other].id() == predicate.floors[other]
                    &&& fresh.unclaimed[other].frac() == core_part()
                }
            } by {
                assert(space_ghost.floors.contains_key(other));
            }
            assert(fresh.members@.dom().subset_of(core_indexes(predicate.cores))) by {
                assert(core_indexes(predicate.cores).contains(core as nat));
            }
            assert(ghost_is_well_formed(fresh, predicate));
            assert(board.floors@.contains_key(core as nat));
            let length = fresh.length@ as int;
            let newest_floor = |held: (u64, MemoryShard<V>)| length - 1;
            set_floor(
                parts.ghost_parts.borrow_mut(),
                board.floors.borrow_mut(),
                &mut part,
                predicate,
                core as nat,
                newest_floor,
            );
            let tracked seen = parts.ghost_parts.borrow().history.empty().persist();
            joined =
            JoinedSpace {
                part,
                board_record: board.board_record.borrow().duplicate(),
                member,
                seen,
                name,
                copies: Set::empty(),
                positions: Map::empty(),
            };
        }
        parts.members = members;
        parts.cleared = cleared;
        parts.rows = Ghost(parts.rows@.update(core as int, fresh_row(parts.rows@[core as int])));
        proof {
            let space_ghost = parts.ghost_parts@;
            assert forall|other: int| 0 <= other < predicate.cores implies (
            #[trigger] parts.members@[other] <==> space_ghost.members@.contains_key(
                other as nat,
            )) by {
                assert(before.members@[other] <==> before.ghost_parts@.members@.contains_key(
                    other as nat,
                ));
            }
            assert forall|other: nat|
                other < predicate.cores && other != core as nat implies row_of(*parts, other)
                == row_of(before, other) by {}
            assert forall|other: nat|
                other < predicate.cores && #[trigger] space_ghost.members@.contains_key(
                    other,
                ) implies row_covers(
                space_ghost.history@,
                space_ghost.length@ as int,
                space_ghost.floors[other]@,
                row_of(*parts, other),
            ) by {
                if other != core as nat {
                    assert(before.ghost_parts@.members@.contains_key(other));
                    assert(space_ghost.floors[other] == before.ghost_parts@.floors[other]);
                    assert(row_of(*parts, other) == row_of(before, other));
                }
            }
            assert forall|other: int|
                0 <= other < predicate.cores
                    && #[trigger] parts.members@[other] implies counters_hold(*parts, other) by {
                if other != core as int {
                    assert(before.members@[other]);
                    assert(counters_hold(before, other));
                }
            }
            assert forall|other: nat| other < predicate.cores implies {
                &&& #[trigger] board.floors@.contains_key(other)
                &&& board.floors@[other].id() == predicate.floors[other]
                &&& board.floors@[other].frac() == board_part()
                &&& floor_is_placed(board.floors@[other]@, board.length@@)
            } by {
                assert(old(board).floors@.contains_key(other));
            }
            // One conjunct stated first; without it this assertion fails in its own prover.
            assert(board.newest_record@.value().0 == view_of(board.newest@));
            // The bare copies are opaque here, so their match with the newest shards is stated before the whole.
            assert(bares_of(board.newest@, board.bare_newest@));
            assert(floors_are_placed(predicate));
            assert(board.board_record@.id() == predicate.history);
            assert(board.board_record@.key() == board_key());
            assert(board.board_record@.value().1 == predicate);
            assert(board.newest_record@.id() == predicate.history);
            assert(board.newest_record@.key() == board.length@@ - 1);
            assert(keys_unique(board.newest@));
            assert(memory_shards_lie_within(view_of(board.newest@), predicate.covers));
            assert(board.length@.id() == predicate.length);
            assert(board.length@@ >= 1);
            assert(board_is_well_formed(predicate, *board));
        }
        Tracked(joined)
    }

    /// Takes a core's membership and share of its floor back, and drops its row.
    // Verified in its own prover, so that items added elsewhere in this file do not change its proof.
    #[verifier::spinoff_prover]
    fn unenroll(
        parts: &mut SpaceParts<V>,
        core: u64,
        members: Vec<bool>,
        Tracked(joined): Tracked<JoinedSpace<V>>,
        Ghost(predicate): Ghost<BoardPredicate>,
    )
        requires
            parts_are_well_formed(*old(parts), predicate),
            core < predicate.cores,
            members@ == old(parts).members@.update(core as int, false),
            joined_is_well_formed(joined, predicate, core as nat),
        ensures
            parts_are_well_formed(*final(parts), predicate),
            final(parts).shards == old(parts).shards,
            final(parts).dropped == old(parts).dropped,
            final(parts).ghost_parts@.history == old(parts).ghost_parts@.history,
            final(parts).ghost_parts@.length == old(parts).ghost_parts@.length,
            final(parts).ghost_parts@.members@ == old(parts).ghost_parts@.members@.remove(
                core as nat,
            ),
            forall|other: nat|
                other < predicate.cores ==> row_of(*final(parts), other) == row_of(
                    *old(parts),
                    other,
                ),
        no_unwind
    {
        let ghost before = *parts;
        proof {
            let tracked JoinedSpace { part, board_record, member, seen, .. } = joined;
            member.agree(&parts.ghost_parts.borrow().members);
            parts.ghost_parts.borrow_mut().members.delete_points_to(member);
            parts.ghost_parts.borrow_mut().unclaimed.tracked_insert(core as nat, part);
            let space_ghost = parts.ghost_parts@;
            assert forall|other: nat| other < predicate.cores implies {
                &&& #[trigger] space_ghost.floors.contains_key(other)
                &&& space_ghost.floors[other].id() == predicate.floors[other]
                &&& space_ghost.floors[other].frac() == space_part()
                &&& floor_is_placed(space_ghost.floors[other]@, space_ghost.length@)
                &&& !space_ghost.members@.contains_key(other) ==> {
                    &&& space_ghost.unclaimed.contains_key(other)
                    &&& space_ghost.unclaimed[other].id() == predicate.floors[other]
                    &&& space_ghost.unclaimed[other].frac() == core_part()
                }
            } by {
                assert(before.ghost_parts@.floors.contains_key(other));
            }
            assert(space_ghost.members@.dom().subset_of(core_indexes(predicate.cores)));
        }
        parts.members = members;
        proof {
            let space_ghost = parts.ghost_parts@;
            assert forall|other: int| 0 <= other < predicate.cores implies (
            #[trigger] parts.members@[other] <==> space_ghost.members@.contains_key(
                other as nat,
            )) by {
                assert(before.members@[other] <==> before.ghost_parts@.members@.contains_key(
                    other as nat,
                ));
            }
            assert forall|other: nat|
                other < predicate.cores && #[trigger] space_ghost.members@.contains_key(
                    other,
                ) implies row_covers(
                space_ghost.history@,
                space_ghost.length@ as int,
                space_ghost.floors[other]@,
                row_of(*parts, other),
            ) by {
                assert(before.ghost_parts@.members@.contains_key(other));
            }
            assert forall|other: int|
                0 <= other < predicate.cores
                    && #[trigger] parts.members@[other] implies counters_hold(*parts, other) by {
                assert(before.members@[other]);
                assert(counters_hold(before, other));
            }
            assert(parts.members@.len() == predicate.cores);
            assert(parts.rows@.len() == predicate.cores);
            assert(parts.cleared@.len() == predicate.cores);
            assert(keys_unique(parts.shards@));
            assert(view_of(parts.shards@) == newest_of(space_ghost));
            assert(ghost_is_well_formed(space_ghost, predicate));
        }
    }

    /// Plans a core's invalidate from the counters: a range one that may raise the core's count, or a full one when the core is further behind.
    fn invalidate_plan(&self, core: u64, ranges: &[AddressRange]) -> (plan: (bool, u64, Vec<u64>))
        requires
            (core as nat) < self.shared.pred().cores,
        ensures
            plan_is_sound(self.parts, core as int, ranges@, plan.0, plan.1),
            plan.2@ == self.parts.cleared@.update(core as int, plan.1),
    {
        proof {
            use_type_invariant(self);
        }
        let count = self.parts.cleared.len();
        proof {
            assert((core as int) < count);
        }
        let cleared = self.parts.cleared[core as usize];
        let changes = self.parts.changes;
        let (full, raised) = if cleared == changes {
            (false, cleared)
        } else if cleared < changes && cleared + 1 == changes && covers_last(
            ranges,
            self.parts.last_change,
        ) {
            (false, changes)
        } else {
            (true, changes)
        };
        (full, raised, numbers_with(&self.parts.cleared, core, raised))
    }

    /// Raises a core's floor over the ranges (or everywhere, for a full invalidate), keeps only the parts of its row outside them, and sets its count.
    fn lower_row(
        parts: &mut SpaceParts<V>,
        board: &mut Board<V>,
        core: u64,
        cleared: u64,
        cleared_list: Vec<u64>,
        Tracked(part): Tracked<&mut FracGhost<Floor<V>>>,
        Ghost(ranges): Ghost<Seq<AddressRange>>,
        Ghost(full): Ghost<bool>,
        Ghost(predicate): Ghost<BoardPredicate>,
    )
        requires
            parts_are_well_formed(*old(parts), predicate),
            core < predicate.cores,
            old(parts).ghost_parts@.members@.contains_key(core as nat),
            old(part).id() == predicate.floors[core as nat],
            old(part).frac() == core_part(),
            board_is_well_formed(predicate, *old(board)),
            old(board).length@@ == old(parts).ghost_parts@.length@,
            plan_is_sound(*old(parts), core as int, ranges, full, cleared),
            cleared_list@ == old(parts).cleared@.update(core as int, cleared),
        ensures
            parts_are_well_formed(*final(parts), predicate),
            board_is_well_formed(predicate, *final(board)),
            final(parts).shards == old(parts).shards,
            final(parts).dropped == old(parts).dropped,
            final(parts).ghost_parts@.history == old(parts).ghost_parts@.history,
            final(parts).ghost_parts@.length == old(parts).ghost_parts@.length,
            final(parts).ghost_parts@.members == old(parts).ghost_parts@.members,
            row_of(*final(parts), core as nat) == row_after_invalidate(
                row_of(*old(parts), core as nat),
                ranges,
                full,
            ),
            forall|other: nat|
                other < predicate.cores && other != core as nat ==> row_of(*final(parts), other)
                    == row_of(*old(parts), other),
            final(part).id() == old(part).id(),
            final(part).frac() == core_part(),
            forall|held: (u64, MemoryShard<V>)|
                !full && shard_is_outside_ranges(held.0, held.1, ranges)
                    ==> #[trigger] final(part)@(held) == old(part)@(held),
        no_unwind
    {
        let ghost before = *parts;
        let ghost old_floor = parts.ghost_parts@.floors[core as nat]@;
        let ghost old_row = row_of(*parts, core as nat);
        proof {
            let space_ghost = parts.ghost_parts@;
            let length = space_ghost.length@ as int;
            let floor = |held: (u64, MemoryShard<V>)|
                if !full && shard_is_outside_ranges(held.0, held.1, ranges) {
                    old_floor(held)
                } else {
                    length - 1
                };
            assert(space_ghost.floors.contains_key(core as nat));
            assert(board.floors@.contains_key(core as nat));
            assert forall|held: (u64, MemoryShard<V>)|
                0 <= #[trigger] floor(held) <= length - 1 by {
                assert(floor_is_placed(old_floor, space_ghost.length@));
            }
            set_floor(
                parts.ghost_parts.borrow_mut(),
                board.floors.borrow_mut(),
                part,
                predicate,
                core as nat,
                floor,
            );
        }
        parts.rows = Ghost(
            parts.rows@.update(core as int, row_after_invalidate(old_row, ranges, full)),
        );
        parts.cleared = cleared_list;
        proof {
            let space_ghost = parts.ghost_parts@;
            let new_row = row_of(*parts, core as nat);
            assert forall|other: nat|
                other < predicate.cores && other != core as nat implies row_of(*parts, other)
                == row_of(before, other) by {}
            assert forall|other: nat|
                other < predicate.cores && #[trigger] space_ghost.members@.contains_key(
                    other,
                ) implies row_covers(
                space_ghost.history@,
                space_ghost.length@ as int,
                space_ghost.floors[other]@,
                row_of(*parts, other),
            ) by {
                assert(before.ghost_parts@.members@.contains_key(other));
                if other != core as nat {
                    assert(space_ghost.floors[other] == before.ghost_parts@.floors[other]);
                } else {
                    let floor = space_ghost.floors[other]@;
                    assert forall|position: int, held: (u64, MemoryShard<V>)|
                        floor(held) <= position < space_ghost.length@ - 1
                            && #[trigger] taken_out_at(
                            space_ghost.history@,
                            position,
                            held,
                        ) implies new_row.contains(held) by {
                        assert(row_covers(
                            space_ghost.history@,
                            space_ghost.length@ as int,
                            old_floor,
                            old_row,
                        ));
                        assert(!full && shard_is_outside_ranges(held.0, held.1, ranges));
                        assert(old_row.contains(held));
                    }
                }
            }
            assert forall|other: int|
                0 <= other < predicate.cores
                    && #[trigger] parts.members@[other] implies counters_hold(*parts, other) by {
                assert(before.members@[other]);
                assert(counters_hold(before, other));
                if other == core as int {
                    let changes = parts.changes;
                    if !full && changes < u64::MAX && cleared == changes {
                        assert forall|kept: (u64, MemoryShard<V>)| #[trigger]
                            new_row.contains(kept) implies holds_no_address(kept) by {
                            assert(old_row.contains(kept));
                            if before.cleared@[core as int] != changes {
                                assert(lies_in(kept, before.last_change));
                                lemma_outside_cover_holds_nothing(kept, ranges, before.last_change);
                            }
                        }
                    }
                    if !full && changes < u64::MAX && cleared + 1 == changes {
                        assert forall|kept: (u64, MemoryShard<V>)| #[trigger]
                            new_row.contains(kept) implies lies_in(kept, parts.last_change) by {
                            assert(old_row.contains(kept));
                        }
                    }
                } else {
                    assert(row_of(*parts, other as nat) == row_of(before, other as nat));
                }
            }
            assert forall|other: nat| other < predicate.cores implies {
                &&& #[trigger] board.floors@.contains_key(other)
                &&& board.floors@[other].id() == predicate.floors[other]
                &&& board.floors@[other].frac() == board_part()
                &&& floor_is_placed(board.floors@[other]@, board.length@@)
            } by {
                assert(old(board).floors@.contains_key(other));
                if other != core as nat {
                    assert(board.floors@[other] == old(board).floors@[other]);
                }
            }
            assert(board_is_well_formed(predicate, *old(board)));
            assert(bares_of(board.newest@, board.bare_newest@));
            assert(floors_are_placed(predicate));
            assert(board.board_record@.id() == predicate.history);
            assert(board.board_record@.value().1 == predicate);
            assert(board.newest_record@.key() == board.length@@ - 1);
            assert(board.newest_record@.value().0 == view_of(board.newest@));
            assert(keys_unique(board.newest@));
            assert(memory_shards_lie_within(view_of(board.newest@), predicate.covers));
            assert(board.length@.id() == predicate.length);
            assert(board_is_well_formed(predicate, *board));
        }
    }
}

impl<V: CachedView> SoftwareAddressSpace<V> {
    /// Makes an empty address space of the machine `numbers` belongs to, covering `length_covered` addresses.
    ///
    /// It makes none when the machine has no number left.
    pub fn new_on(numbers: &mut SpaceNumbers, length_covered: u64) -> (made: Option<Self>)
        ensures
            final(numbers).machine() == old(numbers).machine(),
            made matches Some(made) ==> {
                &&& made.state() == Map::<u64, MemoryShard<V>>::empty()
                &&& made.presumed_translation_lookaside_buffers() == Map::<
                    CoreIndex,
                    Set<(u64, MemoryShard<V>)>,
                >::empty()
                &&& made.dropped_memory_shards() == vstd::multiset::Multiset::<
                    (u64, MemoryShard<V>),
                >::empty()
                &&& made.capability().length == length_covered
                &&& made.machine() == MachineIdentifier(old(numbers).machine())
            },
    {
        if !numbers.has_room() {
            return None;
        }
        Some(Self::make(numbers, length_covered))
    }

    /// Makes an empty address space of the memory's machine that covers `length_covered` addresses.
    ///
    /// It makes none when the machine has no number left.
    pub fn new_of_length(memory: &SoftwareMemory<V>, length_covered: u64) -> (made: Option<Self>)
        ensures
            made matches Some(made) ==> {
                &&& made.state() == Map::<u64, MemoryShard<V>>::empty()
                &&& made.presumed_translation_lookaside_buffers() == Map::<
                    CoreIndex,
                    Set<(u64, MemoryShard<V>)>,
                >::empty()
                &&& made.dropped_memory_shards() == vstd::multiset::Multiset::<
                    (u64, MemoryShard<V>),
                >::empty()
                &&& made.capability().length == length_covered
                &&& made.machine() == memory.machine()
            },
    {
        let (mut numbers, handle) = memory.numbers().acquire_write();
        let made = Self::new_on(&mut numbers, length_covered);
        handle.release_write(numbers);
        made
    }

    /// Makes an empty address space that covers `length_covered` addresses, of a machine of its own that has no core.
    pub fn new_covering(length_covered: u64) -> (made: Self)
        ensures
            made.records().dom() == Set::<nat>::empty(),
            made.state() == Map::<u64, MemoryShard<V>>::empty(),
            made.presumed_translation_lookaside_buffers() == Map::<
                CoreIndex,
                Set<(u64, MemoryShard<V>)>,
            >::empty(),
            made.capability().length == length_covered,
    {
        let (_no_cores, mut numbers) = SpaceNumbers::new_machine(u64::MIN);
        proof {
            assert(numbers_below(0) =~= Set::<nat>::empty());
        }
        Self::make(&mut numbers, length_covered)
    }

    // Verified in its own prover, so that items added elsewhere in this file do not change its proof.
    #[verifier::spinoff_prover]
    fn make(numbers: &mut SpaceNumbers, length_covered: u64) -> (made: Self)
        requires
            old(numbers).next() < u64::MAX,
        ensures
            final(numbers).machine() == old(numbers).machine(),
            made.state() == Map::<u64, MemoryShard<V>>::empty(),
            made.presumed_translation_lookaside_buffers() == Map::<
                CoreIndex,
                Set<(u64, MemoryShard<V>)>,
            >::empty(),
            made.dropped_memory_shards() == vstd::multiset::Multiset::<
                (u64, MemoryShard<V>),
            >::empty(),
            made.capability().length == length_covered,
            made.machine() == MachineIdentifier(old(numbers).machine()),
            made.records() == old(numbers).records(),
    {
        let tracked (mut history, _empty) = GhostMapAuth::<int, Record<V>>::new(Map::empty());
        let tracked (length, board_length) = GhostVarAuth::<nat>::new(1);
        let tracked (members, _no_members) = GhostMapAuth::<nat, ()>::new(Map::empty());
        let cores = numbers.cores();
        let tracked (space_floors, board_floors, unclaimed) = make_floors::<V>(cores as nat);
        let ghost predicate = BoardPredicate {
            history: history.id(),
            length: length.id(),
            floors: Map::new(core_indexes(cores as nat), |core: nat| space_floors[core].id()),
            members: members.id(),
            covers: length_covered,
            cores: cores as nat,
        };
        let tracked board_record: GhostPersistentPointsTo<int, Record<V>>;
        let tracked newest_record: GhostPersistentPointsTo<int, Record<V>>;
        proof {
            board_record = history.insert(board_key(), (Map::empty(), predicate)).persist();
            newest_record = history.insert(0, (Map::empty(), predicate)).persist();
        }
        let board = Board {
            newest: Ghost(Seq::empty()),
            bare_newest: BareCopies::from_vec(Vec::new()),
            newest_record: Tracked(newest_record),
            board_record: Tracked(board_record),
            length: Tracked(board_length),
            floors: Tracked(board_floors),
        };
        proof {
            assert(view_of(board.newest@) =~= Map::<u64, MemoryShard<V>>::empty());
            assert(floors_are_placed(predicate)) by {
                assert(predicate.floors.dom() =~= core_indexes(predicate.cores));
            }
            assert forall|core: nat| core < predicate.cores implies {
                &&& #[trigger] board.floors@.contains_key(core)
                &&& board.floors@[core].id() == predicate.floors[core]
                &&& board.floors@[core].frac() == board_part()
                &&& floor_is_placed(board.floors@[core]@, board.length@@)
            } by {
                assert(space_floors.contains_key(core));
                assert(core_indexes(predicate.cores).contains(core));
            }
            assert(board_is_well_formed(predicate, board));
        }
        let lock = RwLock::new(board, Ghost(predicate));
        let shared = Arc::new(lock);
        let tracked space_ghost = SpaceGhost {
            history,
            length,
            floors: space_floors,
            unclaimed,
            members,
        };
        let parts = SpaceParts {
            shards: Vec::new(),
            dropped: Vec::new(),
            members: per_core(cores, false),
            rows: Ghost(Seq::new(cores as nat, |core: int| Set::<(u64, MemoryShard<V>)>::empty())),
            changes: 0,
            last_change: AddressRange { address: 0, length: 0 },
            cleared: per_core_number(cores, 0),
            ghost_parts: Tracked(space_ghost),
        };
        proof {
            let records = space_ghost.history@;
            assert forall|key: int| #[trigger]
                records.contains_key(key) <==> board_key() <= key < 1 by {}
            assert(shards_are_disjoint(records[0].0));
            assert(view_of(parts.shards@) =~= Map::<u64, MemoryShard<V>>::empty());
            assert(space_ghost.members@ =~= Map::<nat, ()>::empty());
            assert forall|core: nat| core < predicate.cores implies {
                &&& #[trigger] space_ghost.floors.contains_key(core)
                &&& space_ghost.floors[core].id() == predicate.floors[core]
                &&& space_ghost.floors[core].frac() == space_part()
                &&& floor_is_placed(space_ghost.floors[core]@, space_ghost.length@)
                &&& !space_ghost.members@.contains_key(core) ==> {
                    &&& space_ghost.unclaimed.contains_key(core)
                    &&& space_ghost.unclaimed[core].id() == predicate.floors[core]
                    &&& space_ghost.unclaimed[core].frac() == core_part()
                }
            } by {
                assert(core_indexes(predicate.cores).contains(core));
            }
            assert(parts_are_well_formed(parts, predicate));
        }
        let (number, name, tie) = numbers.number(Ghost(predicate));
        let capability = SoftwareAddressSpaceCapability {
            number,
            length: length_covered,
            machine: Ghost(MachineIdentifier(tie@.loc())),
        };
        let made = SoftwareAddressSpace {
            shared,
            parts,
            capability,
            name,
            tie,
            joined_by: Tracked(Map::tracked_empty()),
        };
        proof {
            assert(made.state() =~= Map::<u64, MemoryShard<V>>::empty());
            lemma_empty_list_drops_nothing(made.parts.dropped@);
        }
        proof {
            assert(made.presumed_translation_lookaside_buffers() =~= Map::<
                CoreIndex,
                Set<(u64, MemoryShard<V>)>,
            >::empty());
        }
        made
    }
}

impl<V: CachedView> SoftwareAddressSpace<V> {
    // VERUS: a capability-table spec function that calls the address-space impl's `capability` is read as recursion, so both read this
    // inherent one; and a lemma on `&self` cannot use the type invariant, so it builds the capability from the fields, not the stored one.
    pub closed spec fn reaching_capability(&self) -> SoftwareAddressSpaceCapability {
        SoftwareAddressSpaceCapability {
            number: self.capability.number,
            length: self.capability.length,
            machine: Ghost(MachineIdentifier(self.tie@.loc())),
        }
    }
}

impl<V: CachedView> CapabilityTable<
    u64,
    MemoryShard<V>,
    MemoryShard<V>,
    MemoryError,
    MemoryError,
    MemoryError,
    MemoryError,
> for SoftwareAddressSpace<V> {
    closed spec fn state(&self) -> Map<u64, MemoryShard<V>> {
        state_of(self.parts.ghost_parts@, self.capability.length)
    }

    open spec fn type_requirements() -> bool {
        true
    }

    open spec fn create_requirements(&self, identifier: u64, config: MemoryShard<V>) -> bool {
        &&& config.backing.spec_view_target().ownership@.machine == self.machine()
        &&& identifier + config.backing.spec_view_target().length
            <= self.reaching_capability().length
    }

    open spec fn duplicate_from_requirements(&self, other: &Self) -> bool {
        other.machine() == self.machine()
    }

    closed spec fn ensures_on_change(&self, after: &Self) -> bool {
        &&& after.shared == self.shared
        &&& after.capability.length == self.capability.length
        &&& after.capability.number == self.capability.number
        &&& after.name == self.name
        &&& after.tie == self.tie
        &&& keeps_presumed_translation_lookaside_buffers(
            state_of(self.parts.ghost_parts@, self.capability.length),
            buffer_of(self.parts),
            state_of(after.parts.ghost_parts@, after.capability.length),
            buffer_of(after.parts),
        )
        &&& after.parts.dropped@.to_multiset() == self.parts.dropped@.to_multiset().add(
            dropped_by(
                state_of(self.parts.ghost_parts@, self.capability.length),
                state_of(after.parts.ghost_parts@, after.capability.length),
            ),
        )
    }

    open spec fn ensures_on_duplicate(
        shard: MemoryShard<V>,
        kept: MemoryShard<V>,
        copy: MemoryShard<V>,
    ) -> bool {
        duplicates_shard(shard, kept, copy)
    }

    // The address space's interface gives the failures of `new` no meaning, so every one is applicable.
    open spec fn new_failure_is_applicable(failure: MemoryError) -> bool {
        true
    }

    open spec fn create_failure_is_applicable(
        &self,
        identifier: u64,
        config: MemoryShard<V>,
        failure: MemoryError,
    ) -> bool {
        wcontainers_address_space::placement_failure_is_applicable(
            self.state(),
            self.reaching_capability().length,
            identifier,
            config,
            failure,
        )
    }

    open spec fn duplicate_within_failure_is_applicable(
        &self,
        new_identifier: u64,
        capability: MemoryShard<V>,
        failure: MemoryError,
    ) -> bool {
        wcontainers_address_space::placement_failure_is_applicable(
            self.state(),
            self.reaching_capability().length,
            new_identifier,
            capability,
            failure,
        )
    }

    open spec fn duplicate_from_failure_is_applicable(
        &self,
        new_identifier: u64,
        capability: MemoryShard<V>,
        failure: MemoryError,
    ) -> bool {
        wcontainers_address_space::placement_failure_is_applicable(
            self.state(),
            self.reaching_capability().length,
            new_identifier,
            capability,
            failure,
        )
    }

    type Config = SoftwareMemory<V>;

    closed spec fn ensures_on_new(&self, config: &SoftwareMemory<V>) -> bool {
        &&& self.machine() == config.machine()
        &&& buffer_of(self.parts) == Map::<CoreIndex, Set<(u64, MemoryShard<V>)>>::empty()
        &&& self.parts.dropped@.to_multiset() == vstd::multiset::Multiset::<
            (u64, MemoryShard<V>),
        >::empty()
    }

    fn new(memory: &SoftwareMemory<V>) -> (made: Result<Self, MemoryError>) {
        // An address space made from a memory covers every address a `u64` names below the last.
        match Self::new_of_length(memory, u64::MAX) {
            Some(made) => Ok(made),
            None => Err(MemoryError::OutOfMemory),
        }
    }

    fn create(&mut self, identifier: u64, config: MemoryShard<V>) -> (created: Result<
        (),
        (CreateError<MemoryError>, MemoryShard<V>),
    >) {
        proof {
            use_type_invariant(&*self);
            Self::lemma_unchanged_keeps_buffer(*self);
        }
        if self.find(identifier).is_some() {
            return Err((CreateError::IdentifierTaken, config));
        }
        let length = config.backing.len();
        if !self.fits(identifier, length) {
            proof {
                lemma_unfit_overlaps(self.state(), identifier, config, self.capability.length);
            }
            return Err((CreateError::Failed(MemoryError::Overlap), config));
        }
        let ghost before = self.state();
        proof {
            lemma_view_contains(self.parts.shards@, identifier);
        }
        self.change(Edit::Place(identifier, config));
        proof {
            assert(self.state().remove(identifier) =~= before);
        }
        Ok(())
    }

    fn get(&self, identifier: &u64) -> (capability: Option<&MemoryShard<V>>) {
        match self.find(*identifier) {
            Some(index) => Some(&self.parts.shards[index].1),
            None => None,
        }
    }

    fn drop(&mut self, identifier: &u64) {
        proof {
            use_type_invariant(&*self);
            Self::lemma_unchanged_keeps_buffer(*self);
        }
        match self.find(*identifier) {
            Some(index) => {
                self.change(Edit::Drop(index));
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
        DuplicateWithinError<MemoryError>,
    >) {
        proof {
            use_type_invariant(&*self);
            Self::lemma_unchanged_keeps_buffer(*self);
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
        let length = self.parts.shards[index].1.backing.len();
        proof {
            lemma_view_index(self.parts.shards@, index as int);
        }
        if new_identifier as u128 + length as u128 > self.capability.length as u128 {
            return Err(DuplicateWithinError::Failed(MemoryError::OutsideAddressSpace));
        }
        if !self.fits(new_identifier, length) {
            proof {
                lemma_unfit_overlaps(
                    self.state(),
                    new_identifier,
                    self.state()[*identifier],
                    self.capability.length,
                );
            }
            return Err(DuplicateWithinError::Failed(MemoryError::Overlap));
        }
        let ghost before = self.state();
        proof {
            lemma_view_contains(self.parts.shards@, new_identifier);
        }
        self.change(Edit::Duplicate(index, new_identifier));
        Ok(())
    }

    fn duplicate_from(
        &mut self,
        other: &mut Self,
        identifier: &u64,
        new_identifier: u64,
    ) -> (duplicated: Result<(), DuplicateFromError<MemoryError>>) {
        proof {
            use_type_invariant(&*self);
            use_type_invariant(&*other);
            Self::lemma_unchanged_keeps_buffer(*self);
            Self::lemma_unchanged_keeps_buffer(*other);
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
        let length = other.parts.shards[index].1.backing.len();
        proof {
            use_type_invariant(&*other);
            lemma_view_index(other.parts.shards@, index as int);
        }
        if new_identifier as u128 + length as u128 > self.capability.length as u128 {
            return Err(DuplicateFromError::Failed(MemoryError::OutsideAddressSpace));
        }
        if !self.fits(new_identifier, length) {
            proof {
                lemma_unfit_overlaps(
                    self.state(),
                    new_identifier,
                    other.state()[*identifier],
                    self.capability.length,
                );
            }
            return Err(DuplicateFromError::Failed(MemoryError::Overlap));
        }
        let ghost before = self.state();
        let ghost other_before = other.state();
        let copy = match other.change(Edit::Give(index)) {
            Some(copy) => copy,
            None => {
                proof {
                    assert(false);
                }
                return Err(DuplicateFromError::NothingHeld);
            },
        };
        proof {
            use_type_invariant(&*other);
            lemma_view_contains(self.parts.shards@, new_identifier);
        }
        self.change(Edit::Place(new_identifier, copy));
        Ok(())
    }
}

impl<V: CachedView> MachineOwned for SoftwareAddressSpace<V> {
    closed spec fn machine(&self) -> MachineIdentifier {
        MachineIdentifier(self.tie@.loc())
    }
}

impl<V: CachedView> AddressSpace<SoftwareMemory<V>> for SoftwareAddressSpace<V> {
    type AddressSpaceCapability = SoftwareAddressSpaceCapability;

    proof fn lemma_ensures_on_new(&self, memory: &SoftwareMemory<V>) {
    }

    closed spec fn capability(&self) -> SoftwareAddressSpaceCapability {
        self.reaching_capability()
    }

    closed spec fn presumed_translation_lookaside_buffers(&self) -> Map<
        CoreIndex,
        Set<(u64, MemoryShard<V>)>,
    > {
        buffer_of(self.parts)
    }

    closed spec fn dropped_memory_shards(&self) -> vstd::multiset::Multiset<(u64, MemoryShard<V>)> {
        self.parts.dropped@.to_multiset()
    }

    proof fn lemma_ensures_on_change(&self, after: &Self) {
    }

    proof fn lemma_ensures_on_duplicate(
        shard: MemoryShard<V>,
        kept: MemoryShard<V>,
        copy: MemoryShard<V>,
    ) {
    }

    proof fn lemma_always_true(&self) {
    }

    proof fn lemma_capability_describes_itself(
        config: SoftwareAddressSpaceCapability,
        capability: SoftwareAddressSpaceCapability,
    ) {
    }

    fn as_capability(&self) -> (capability: &SoftwareAddressSpaceCapability) {
        proof {
            use_type_invariant(self);
        }
        &self.capability
    }

    #[verifier::loop_isolation(false)]
    fn lookup(&self, address: u64) -> (found: Option<(u64, &MemoryShard<V>)>) {
        proof {
            use_type_invariant(self);
        }
        let mut index = 0;
        while index < self.parts.shards.len()
            invariant
                index <= self.parts.shards@.len(),
                forall|earlier: int|
                    0 <= earlier < index ==> !contains_address(
                        #[trigger] self.parts.shards@[earlier].0,
                        self.parts.shards@[earlier].1,
                        address,
                    ),
            decreases self.parts.shards@.len() - index,
        {
            let start = self.parts.shards[index].0;
            let length = self.parts.shards[index].1.backing.len();
            if start <= address && (address as u128) < start as u128 + length as u128 {
                proof {
                    lemma_view_index(self.parts.shards@, index as int);
                }
                return Some((start, &self.parts.shards[index].1));
            }
            index = index + 1;
        }
        proof {
            assert forall|start: u64| #[trigger]
                self.state().contains_key(start) implies !contains_address(
                start,
                self.state().index(start),
                address,
            ) by {
                lemma_view_contains(self.parts.shards@, start);
                let position = choose|position: int|
                    0 <= position < self.parts.shards@.len()
                        && #[trigger] self.parts.shards@[position].0 == start;
                lemma_view_index(self.parts.shards@, position);
            }
        }
        None
    }

    fn set_permissions(&mut self, address: &u64, permissions: MemoryPermissions) -> (set: Result<
        (),
        OutOfMemory,
    >) {
        proof {
            use_type_invariant(&*self);
            Self::lemma_unchanged_keeps_buffer(*self);
        }
        let found = self.find(*address);
        let index = match found {
            None => {
                proof {
                    assert(false);
                }
                return Err(OutOfMemory);
            },
            Some(index) => index,
        };
        let ghost before = self.state();
        let index = match self.find(*address) {
            Some(index) => index,
            None => {
                proof {
                    assert(false);
                }
                return Err(OutOfMemory);
            },
        };
        proof {
            use_type_invariant(&*self);
            assert(self.state().remove(*address) =~= before.remove(*address));
            assert(self.state()[*address].backing == before[*address].backing);
        }
        self.change(Edit::Permit(index, permissions));
        proof {
            assert(self.state().remove(*address) =~= before.remove(*address));
        }
        Ok(())
    }

    fn split(&mut self, address: &u64, offset: u64) -> (split: Result<(), OutOfMemory>) {
        proof {
            use_type_invariant(&*self);
            Self::lemma_unchanged_keeps_buffer(*self);
        }
        let index = match self.find(*address) {
            None => {
                proof {
                    assert(false);
                }
                return Err(OutOfMemory);
            },
            Some(index) => index,
        };
        let length = self.parts.shards[index].1.backing.len();
        let ghost before = self.state();
        proof {
            assert(before.contains_key(*address));
            assert(*address + length <= self.shared.pred().covers);
        }
        self.change(Edit::Split(index, offset));
        proof {
            let second_address = (*address + offset) as u64;
            assert(self.state().remove(*address).remove(second_address) =~= before.remove(
                *address,
            ));
        }
        Ok(())
    }

    fn take_dropped_memory_shard(&mut self) -> (taken: Option<(u64, MemoryShard<V>)>) {
        proof {
            use_type_invariant(&*self);
        }
        let ghost before = *self;
        // VERUS: no call that may unwind may hold a mutable borrow of a field under a type invariant, and a pop does, so the
        // list is swapped out, popped and swapped back; the type invariant says nothing of it.
        let mut dropped = Vec::new();
        core::mem::swap(&mut self.parts.dropped, &mut dropped);
        let taken = dropped.pop();
        core::mem::swap(&mut self.parts.dropped, &mut dropped);
        proof {
            broadcast use vstd::seq_lib::group_to_multiset_ensures;

            let list = before.parts.dropped@;
            if taken is Some {
                let placed = taken->Some_0;
                vstd::seq_lib::to_multiset_remove(list, list.len() - 1);
                assert(list.remove(list.len() - 1) =~= list.drop_last());
                assert(list.contains(placed)) by {
                    assert(list[list.len() - 1] == placed);
                }
            }
            assert(self.presumed_translation_lookaside_buffers()
                =~= before.presumed_translation_lookaside_buffers());
        }
        taken
    }

    fn presumed_translation_lookaside_buffer_may_overlap(
        &self,
        core: u64,
        ranges: &[AddressRange],
    ) -> (may_overlap: bool) {
        proof {
            use_type_invariant(self);
        }
        if core >= self.parts.members.len() as u64 {
            proof {
                let cores = self.shared.pred().cores;
                assert(self.parts.ghost_parts@.members@.dom().subset_of(core_indexes(cores)));
                assert(!core_indexes(cores).contains(core as nat));
            }
            return false;
        }
        if !self.parts.members[core as usize] {
            return false;
        }
        let clear = self.parts.changes < u64::MAX && self.parts.cleared[core as usize]
            == self.parts.changes;
        if clear {
            proof {
                let row = self.presumed_translation_lookaside_buffers()[core as nat];
                assert(counters_hold(self.parts, core as int));
                assert(row == self.parts.rows@[core as int]);
                assert forall|start: u64, shard: MemoryShard<V>| #[trigger]
                    row.contains((start, shard)) implies shard_is_outside_ranges(
                    start,
                    shard,
                    ranges@,
                ) by {
                    assert(holds_no_address((start, shard)));
                }
            }
            return false;
        }
        true
    }
}

/// What a core keeps for an address space it caches: its share of its floor, the board's places, its membership, the states it saw, and its copies.
#[verifier::reject_recursive_types(V)]
pub tracked struct JoinedSpace<V> {
    pub tracked part: FracGhost<Floor<V>>,
    pub tracked board_record: GhostPersistentPointsTo<int, Record<V>>,
    pub tracked member: GhostPointsTo<nat, ()>,
    pub tracked seen: GhostPersistentSubmap<int, Record<V>>,
    pub tracked name: GhostPersistentPointsTo<u64, BoardPredicate>,
    pub ghost copies: Set<(u64, MemoryShard<V>)>,
    pub ghost positions: Map<(u64, MemoryShard<V>), int>,
}

pub open spec fn joined_is_well_formed<V>(
    joined: JoinedSpace<V>,
    predicate: BoardPredicate,
    core: nat,
) -> bool {
    &&& floors_are_placed(predicate)
    &&& core < predicate.cores
    &&& joined.board_record.id() == predicate.history
    &&& joined.board_record.key() == board_key()
    &&& joined.board_record.value().1 == predicate
    &&& joined.part.id() == predicate.floors[core]
    &&& joined.part.frac() == core_part()
    &&& joined.member.id() == predicate.members
    &&& joined.member.key() == core
    &&& joined.seen.id() == predicate.history
}

/// Whether a copy was read from a recorded state the core saw, at or after its floor of it, and lies within the address space.
pub open spec fn copy_is_justified<V: VolatileBytes>(
    joined: JoinedSpace<V>,
    held: (u64, MemoryShard<V>),
) -> bool {
    let position = joined.positions[held];
    let read_from = joined.seen@[position].0;

    &&& joined.positions.contains_key(held)
    &&& joined.seen@.contains_key(position)
    &&& position >= joined.part@(held)
    &&& read_from.contains_key(held.0)
    &&& read_from[held.0] == held.1
    &&& held.0 + held.1.backing.spec_view_target().length <= joined.board_record.value().1.covers
}

/// The board of the address space a core keeps a row for.
pub open spec fn board_of<V>(joined: JoinedSpace<V>) -> BoardPredicate {
    joined.board_record.value().1
}

/// Whether what a core keeps for an address space is well formed and every copy in it is justified.
///
/// It is named by the capability's number among the machine's address spaces (`spaces`).
pub open spec fn joined_holds_copies<V: VolatileBytes>(
    joined: JoinedSpace<V>,
    capability: SoftwareAddressSpaceCapability,
    core: nat,
    spaces: Loc,
) -> bool {
    &&& joined_is_well_formed(joined, board_of(joined), core)
    &&& joined.name.id() == spaces
    &&& joined.name.key() == capability.number
    &&& joined.name.value() == board_of(joined)
    &&& capability.length == board_of(joined).covers
    &&& forall|held: (u64, MemoryShard<V>)| #[trigger]
        joined.copies.contains(held) ==> copy_is_justified(joined, held)
}

/// A copy of one shard that a core holds, with where its address space starts in the core's page table.
#[verifier::reject_recursive_types(V)]
pub struct CachedShard<V: CachedView> {
    pub start_in_task: u64,
    pub start: u64,
    // The bare bytes the core reads through, which hold no share of the memory.
    pub bare: MemoryShard<V::Bare>,
    pub shard: Ghost<MemoryShard<V>>,
    pub capability: Ghost<SoftwareAddressSpaceCapability>,
}

/// A core's entries, the page table it reads through (and its own copy of it), and what it keeps for each address space it caches.
#[verifier::reject_recursive_types(V)]
pub struct CoreParts<V: CachedView> {
    pub entries: Vec<CachedShard<V>>,
    pub memory_capabilities: Ghost<SoftwareMemoryCapabilityTable<V>>,
    pub table: SoftwareMemoryCapabilityTable<V>,
    pub joined: Tracked<Map<SoftwareAddressSpaceCapability, JoinedSpace<V>>>,
    // The capabilities of the address spaces the core has joined, so a load can tell which ones it lacks.
    pub known: Vec<SoftwareAddressSpaceCapability>,
    // The board of each address space in `known`, at the same position, which a miss reads through.
    pub boards: Vec<Shared<V>>,
    // The place of the numbers of the machine's address spaces.
    pub spaces: Ghost<Loc>,
    // the core's record of the address spaces it has joined, each one's number and length.
    pub memberships: Tracked<GhostMapAuth<u64, u64>>,
}

/// Whether the core's record names exactly the address spaces it has joined, each by its number and length, all of the machine.
pub open spec fn memberships_match<V: CachedView>(
    parts: CoreParts<V>,
    machine: MachineIdentifier,
) -> bool {
    &&& forall|capability: SoftwareAddressSpaceCapability| #[trigger]
        parts.known@.contains(capability) ==> parts.memberships@@.contains_key(capability.number)
            && parts.memberships@@[capability.number] == capability.length && capability.machine@
            == machine
    &&& forall|number: u64| #[trigger]
        parts.memberships@@.contains_key(number) ==> parts.known@.contains(
            SoftwareAddressSpaceCapability {
                number,
                length: parts.memberships@@[number],
                machine: Ghost(machine),
            },
        )
}

/// Whether an entry's address space starts where it says in the page table, and the entry is a copy the core holds.
pub open spec fn entry_is_placed<V: CachedView>(
    entry: CachedShard<V>,
    memory_capabilities: SoftwareMemoryCapabilityTable<V>,
    joined: Map<SoftwareAddressSpaceCapability, JoinedSpace<V>>,
) -> bool {
    &&& memory_capabilities.state().contains_key(entry.start_in_task)
    &&& memory_capabilities.state()[entry.start_in_task] == entry.capability@
    &&& joined.contains_key(entry.capability@)
    &&& joined[entry.capability@].copies.contains((entry.start, entry.shard@))
    &&& entry.bare == bare_of(entry.shard@)
}

pub open spec fn core_parts_are_well_formed<V: CachedView>(parts: CoreParts<V>, core: nat) -> bool {
    &&& parts.table.state() == parts.memory_capabilities@.state()
    &&& parts.known@.no_duplicates()
    &&& capabilities_are_sorted(parts.known@)
    &&& forall|capability: SoftwareAddressSpaceCapability|
        #![trigger parts.known@.contains(capability)]
        #![trigger parts.joined@.contains_key(capability)]
        parts.known@.contains(capability) <==> parts.joined@.contains_key(capability)
    &&& forall|capability: SoftwareAddressSpaceCapability| #[trigger]
        parts.joined@.contains_key(capability) ==> joined_holds_copies(
            parts.joined@[capability],
            capability,
            core,
            parts.spaces@,
        )
    &&& parts.boards@.len() == parts.known@.len()
    &&& forall|position: int|
        0 <= position < parts.known@.len() ==> (#[trigger] parts.boards@[position]).pred()
            == board_of(parts.joined@[parts.known@[position]])
    &&& forall|position: int|
        0 <= position < parts.entries@.len() ==> entry_is_placed(
            #[trigger] parts.entries@[position],
            parts.memory_capabilities@,
            parts.joined@,
        )
}

/// The copies a core holds, for each address space it caches.
pub open spec fn copies_of<V: VolatileBytes>(
    joined: Map<SoftwareAddressSpaceCapability, JoinedSpace<V>>,
) -> Map<SoftwareAddressSpaceCapability, Set<(u64, MemoryShard<V>)>> {
    Map::new(joined.dom(), |capability: SoftwareAddressSpaceCapability| joined[capability].copies)
}

/// The copies a core keeps of the address space after its invalidate: none after a full one, else those outside the ranges.
pub open spec fn kept_after_invalidate<V: VolatileBytes>(
    copies: Set<(u64, MemoryShard<V>)>,
    ranges: Seq<AddressRange>,
    full: bool,
) -> Set<(u64, MemoryShard<V>)> {
    if full {
        Set::empty()
    } else {
        copies.filter(|held: (u64, MemoryShard<V>)| shard_is_outside_ranges(held.0, held.1, ranges))
    }
}

/// Copies the entries, with one more at the end.
fn entries_with<V: CachedView>(entries: &Vec<CachedShard<V>>, added: CachedShard<V>) -> (made: Vec<
    CachedShard<V>,
>)
    ensures
        made@ == entries@.push(added),
{
    let mut made: Vec<CachedShard<V>> = Vec::new();
    let mut index = 0;
    while index < entries.len()
        invariant
            index <= entries@.len(),
            made@ == entries@.subrange(0, index as int),
        decreases entries@.len() - index,
    {
        let entry = &entries[index];
        made.push(
            CachedShard {
                start_in_task: entry.start_in_task,
                start: entry.start,
                bare: MemoryShard {
                    backing: entry.bare.backing,
                    permissions: entry.bare.permissions,
                },
                shard: Ghost(entry.shard@),
                capability: Ghost(entry.capability@),
            },
        );
        index = index + 1;
        proof {
            assert(made@ =~= entries@.subrange(0, index as int));
        }
    }
    made.push(added);
    proof {
        assert(made@ =~= entries@.push(added));
    }
    made
}

/// Removing one element of a sequence with no duplicates leaves none.
proof fn lemma_remove_keeps_no_duplicates<X>(items: Seq<X>, position: int)
    requires
        items.no_duplicates(),
        0 <= position < items.len(),
    ensures
        items.remove(position).no_duplicates(),
{
    let removed = items.remove(position);
    assert forall|first: int, second: int|
        0 <= first < removed.len() && 0 <= second < removed.len() && first
            != second implies removed[first] != removed[second] by {
        let first_before = if first < position {
            first
        } else {
            first + 1
        };
        let second_before = if second < position {
            second
        } else {
            second + 1
        };
        assert(removed[first] == items[first_before]);
        assert(removed[second] == items[second_before]);
    }
}

/// With no duplicates, removing the element at `position` removes exactly that value.
proof fn lemma_remove_contains<X>(items: Seq<X>, position: int, item: X)
    requires
        items.no_duplicates(),
        0 <= position < items.len(),
    ensures
        items.remove(position).contains(item) <==> items.contains(item) && item != items[position],
{
    let removed = items.remove(position);
    if removed.contains(item) {
        let found = choose|found: int| 0 <= found < removed.len() && removed[found] == item;
        let before = if found < position {
            found
        } else {
            found + 1
        };
        assert(items[before] == item);
        assert(before != position);
    }
    if items.contains(item) && item != items[position] {
        let found = choose|found: int| 0 <= found < items.len() && items[found] == item;
        if found < position {
            assert(removed[found] == item);
        } else {
            assert(removed[found - 1] == item);
        }
    }
}

/// Copies the sorted known capabilities with one more at the place that keeps them sorted.
fn known_inserted(
    known: &Vec<SoftwareAddressSpaceCapability>,
    position: usize,
    added: SoftwareAddressSpaceCapability,
) -> (made: Vec<SoftwareAddressSpaceCapability>)
    requires
        position <= known@.len(),
        capabilities_are_sorted(known@),
        forall|at: int| 0 <= at < position ==> capability_precedes(#[trigger] known@[at], added),
        forall|at: int|
            position <= at < known@.len() ==> capability_precedes(added, #[trigger] known@[at]),
    ensures
        made@ == known@.insert(position as int, added),
        capabilities_are_sorted(made@),
{
    let mut made: Vec<SoftwareAddressSpaceCapability> = Vec::new();
    let mut index = 0;
    while index < known.len()
        invariant
            index <= known@.len(),
            position <= known@.len(),
            index <= position ==> made@ == known@.subrange(0, index as int),
            index > position ==> made@ == known@.subrange(0, position as int).push(added)
                + known@.subrange(position as int, index as int),
        decreases known@.len() - index,
    {
        if index == position {
            made.push(clone_capability(&added));
            proof {
                assert(made@ =~= known@.subrange(0, position as int).push(added) + known@.subrange(
                    position as int,
                    index as int,
                ));
            }
        }
        made.push(clone_capability(&known[index]));
        index = index + 1;
        proof {
            if index <= position {
                assert(made@ =~= known@.subrange(0, index as int));
            } else {
                assert(made@ =~= known@.subrange(0, position as int).push(added) + known@.subrange(
                    position as int,
                    index as int,
                ));
            }
        }
    }
    if position == known.len() {
        made.push(added);
    }
    proof {
        assert(made@ =~= known@.insert(position as int, added));
        assert forall|first: int, second: int|
            0 <= first < second < made@.len() implies capability_precedes(
            #[trigger] made@[first],
            #[trigger] made@[second],
        ) by {
            if second < position {
            } else if second == position {
            } else if first < position {
                assert(capability_precedes(known@[first], added));
                assert(capability_precedes(added, known@[second - 1]));
            } else if first == position {
            } else {
                assert(capability_precedes(known@[first - 1], known@[second - 1]));
            }
        }
    }
    made
}

/// Copies the boards, with one more at `position`.
fn boards_inserted<V: CachedView>(
    boards: &Vec<Shared<V>>,
    position: usize,
    added: Shared<V>,
) -> (made: Vec<Shared<V>>)
    requires
        position <= boards@.len(),
    ensures
        made@ == boards@.insert(position as int, added),
{
    let mut made: Vec<Shared<V>> = Vec::new();
    let mut index = 0;
    while index < boards.len()
        invariant
            index <= boards@.len(),
            position <= boards@.len(),
            index <= position ==> made@ == boards@.subrange(0, index as int),
            index > position ==> made@ == boards@.subrange(0, position as int).push(added)
                + boards@.subrange(position as int, index as int),
        decreases boards@.len() - index,
    {
        if index == position {
            made.push(Arc::clone(&added));
            proof {
                assert(made@ =~= boards@.subrange(0, position as int).push(added)
                    + boards@.subrange(position as int, index as int));
            }
        }
        made.push(Arc::clone(&boards[index]));
        index = index + 1;
        proof {
            if index <= position {
                assert(made@ =~= boards@.subrange(0, index as int));
            } else {
                assert(made@ =~= boards@.subrange(0, position as int).push(added)
                    + boards@.subrange(position as int, index as int));
            }
        }
    }
    if position == boards.len() {
        made.push(added);
    }
    proof {
        assert(made@ =~= boards@.insert(position as int, added));
    }
    made
}

/// Copies the boards without the one at `position`.
fn boards_without<V: CachedView>(boards: &Vec<Shared<V>>, position: usize) -> (made: Vec<Shared<V>>)
    requires
        position < boards@.len(),
    ensures
        made@ == boards@.remove(position as int),
{
    let mut made: Vec<Shared<V>> = Vec::new();
    let mut index = 0;
    while index < boards.len()
        invariant
            index <= boards@.len(),
            position < boards@.len(),
            index <= position ==> made@ == boards@.subrange(0, index as int),
            index > position ==> made@ == boards@.subrange(0, position as int) + boards@.subrange(
                position + 1,
                index as int,
            ),
        decreases boards@.len() - index,
    {
        if index != position {
            made.push(Arc::clone(&boards[index]));
        }
        index = index + 1;
        proof {
            if index <= position {
                assert(made@ =~= boards@.subrange(0, index as int));
            } else {
                assert(made@ =~= boards@.subrange(0, position as int) + boards@.subrange(
                    position + 1,
                    index as int,
                ));
            }
        }
    }
    proof {
        assert(made@ =~= boards@.remove(position as int));
    }
    made
}

/// Copies the known capabilities without the one at `position`.
fn known_without(known: &Vec<SoftwareAddressSpaceCapability>, position: usize) -> (made: Vec<
    SoftwareAddressSpaceCapability,
>)
    requires
        position < known@.len(),
    ensures
        made@ == known@.remove(position as int),
{
    let mut made: Vec<SoftwareAddressSpaceCapability> = Vec::new();
    let mut index = 0;
    while index < known.len()
        invariant
            index <= known@.len(),
            position < known@.len(),
            index <= position ==> made@ == known@.subrange(0, index as int),
            index > position ==> made@ == known@.subrange(0, position as int) + known@.subrange(
                position + 1,
                index as int,
            ),
        decreases known@.len() - index,
    {
        if index != position {
            made.push(clone_capability(&known[index]));
        }
        index = index + 1;
        proof {
            if index <= position {
                assert(made@ =~= known@.subrange(0, index as int));
            } else {
                assert(made@ =~= known@.subrange(0, position as int) + known@.subrange(
                    position + 1,
                    index as int,
                ));
            }
        }
    }
    proof {
        assert(made@ =~= known@.remove(position as int));
    }
    made
}

/// How many tables a core remembers it found fully joined, besides the one it reads through.
pub const KEPT: usize = 8;

/// What a core remembers of a task's table it found fully joined: the table's number and change count then, with proof-only tokens
/// that name the table's state at that count.
pub struct Mark {
    pub number: u64,
    pub version: u64,
    pub name: Tracked<GhostPersistentPointsTo<u64, BoardPredicate>>,
    pub entry: Tracked<GhostPersistentPointsTo<u64, Map<u64, SoftwareAddressSpaceCapability>>>,
}

/// Whether a mark names a table of the machine whose address-space numbers are at `spaces`, and every capability of the state it
/// names is among `floor`.
pub open spec fn mark_is_sound(
    mark: Mark,
    spaces: Loc,
    floor: Set<SoftwareAddressSpaceCapability>,
) -> bool {
    &&& mark.name@.id() == spaces
    &&& mark.name@.key() == mark.number
    &&& mark.entry@.id() == mark.name@.value().history
    &&& mark.entry@.key() == mark.version
    &&& forall|start: u64| #[trigger]
        mark.entry@.value().contains_key(start) ==> floor.contains(mark.entry@.value()[start])
}

/// Whether a kept table copy has a sound mark that names its state.
pub open spec fn kept_is_sound<V: CachedView>(
    kept: Option<(Mark, SoftwareMemoryCapabilityTable<V>)>,
    spaces: Loc,
    floor: Set<SoftwareAddressSpaceCapability>,
) -> bool {
    kept matches Some(pair) ==> mark_is_sound(pair.0, spaces, floor) && pair.1.state()
        == pair.0.entry@.value()
}

/// Swaps an item into a place of the kept copies, without a step that can unwind.
fn swap_kept<V: CachedView>(
    kept: &mut Vec<Option<(Mark, SoftwareMemoryCapabilityTable<V>)>>,
    position: usize,
    item: &mut Option<(Mark, SoftwareMemoryCapabilityTable<V>)>,
)
    requires
        position < old(kept)@.len(),
    ensures
        final(kept)@ == old(kept)@.update(position as int, *old(item)),
        *final(item) == old(kept)@[position as int],
    no_unwind
{
    core::mem::swap(&mut kept[position], item);
}

/// Adds two counts, stopping at the largest.
fn add_saturating(first: u64, second: u64) -> (sum: u64) {
    if first <= u64::MAX - second {
        first + second
    } else {
        u64::MAX
    }
}

/// What a refused run would report; a software core runs wherever its caller's thread runs, so it never refuses one.
#[derive(Debug)]
pub struct RunError;

#[verifier::reject_recursive_types(V)]
pub struct SoftwareLogicalCore<V: CachedView> {
    index: u64,
    kind: u64,
    // VERUS: a field that only proofs read is erased from plain builds, so its never-read warning is allowed.
    #[allow(dead_code)]
    number: Tracked<Resource<CoreNumbers>>,
    hits: u64,
    // How many times this core dropped copies (a pass over its entries, or dropping them all).
    drops: u64,
    // How many times this core took an address space's lock to update its row.
    row_updates: u64,
    // How many address spaces this core joined, left, and read through its board's shared lock on a miss.
    joins: u64,
    leaves: u64,
    fills: u64,
    parts: CoreParts<V>,
    // The core's own way to the host's memory, which carries its allocation log.
    host: <V::Bare as BareBytes>::CoreMemory,
    // The mark of the table the core reads through, when the core found it fully joined.
    current: Option<Mark>,
    // The copies of other tables the core found fully joined, each with its mark; a fixed number of places.
    kept: Vec<Option<(Mark, SoftwareMemoryCapabilityTable<V>)>>,
    // The place the next kept copy goes to, round robin.
    next_kept: usize,
    // The capabilities the core has held since it last left an address space; every mark's capabilities are among them.
    floor: Ghost<Set<SoftwareAddressSpaceCapability>>,
    // Counts of capability comparisons, table entries looked at, table entries copied, and marks compared, at loads.
    compared: u64,
    looked_at: u64,
    copied: u64,
    marks_compared: u64,
}

impl<V: CachedView> CoreParts<V> {
    /// Adds a copy read from the newest recorded state, without a step that can unwind.
    fn commit_fill(
        parts: &mut CoreParts<V>,
        core: u64,
        entries: Vec<CachedShard<V>>,
        Ghost(capability): Ghost<SoftwareAddressSpaceCapability>,
        Ghost(held): Ghost<(u64, MemoryShard<V>)>,
        Tracked(justification): Tracked<GhostPersistentPointsTo<int, Record<V>>>,
    )
        requires
            core_parts_are_well_formed(*old(parts), core as nat),
            old(parts).joined@.contains_key(capability),
            justification.id() == board_of(old(parts).joined@[capability]).history,
            justification.key() >= old(parts).joined@[capability].part@(held),
            justification.value().0.contains_key(held.0),
            justification.value().0[held.0] == held.1,
            held.0 + held.1.backing.spec_view_target().length <= board_of(
                old(parts).joined@[capability],
            ).covers,
            entries@.len() == old(parts).entries@.len() + 1,
            forall|position: int|
                0 <= position < old(parts).entries@.len() ==> #[trigger] entries@[position] == old(
                    parts,
                ).entries@[position],
            ({
                let added = entries@[entries@.len() - 1];
                &&& old(parts).memory_capabilities@.state().contains_key(added.start_in_task)
                &&& old(parts).memory_capabilities@.state()[added.start_in_task] == capability
                &&& added.capability@ == capability
                &&& (added.start, added.shard@) == held
                &&& added.bare == bare_of(added.shard@)
            }),
        ensures
            core_parts_are_well_formed(*final(parts), core as nat),
            final(parts).spaces == old(parts).spaces,
            final(parts).known == old(parts).known,
            final(parts).memberships == old(parts).memberships,
            final(parts).entries@ == entries@,
            final(parts).memory_capabilities == old(parts).memory_capabilities,
            copies_of(final(parts).joined@) == copies_of(old(parts).joined@).insert(
                capability,
                old(parts).joined@[capability].copies.insert(held),
            ),
        no_unwind
    {
        let ghost before = *parts;
        parts.entries = entries;
        proof {
            let tracked mut joined = parts.joined.borrow_mut().tracked_remove(capability);
            let position = justification.key();
            joined.seen.combine_points_to(justification);
            joined.copies = joined.copies.insert(held);
            joined.positions = joined.positions.insert(held, position);
            parts.joined.borrow_mut().tracked_insert(capability, joined);
            let old_joined = before.joined@[capability];
            assert forall|copy: (u64, MemoryShard<V>)| #[trigger]
                joined.copies.contains(copy) implies copy_is_justified(joined, copy) by {
                if copy != held {
                    assert(old_joined.copies.contains(copy));
                    assert(copy_is_justified(old_joined, copy));
                    assert(joined.seen@[old_joined.positions[copy]]
                        == old_joined.seen@[old_joined.positions[copy]]);
                }
            }
            assert forall|other: SoftwareAddressSpaceCapability| #[trigger]
                parts.joined@.contains_key(other) implies joined_holds_copies(
                parts.joined@[other],
                other,
                core as nat,
                parts.spaces@,
            ) by {
                if other != capability {
                    assert(before.joined@.contains_key(other));
                }
            }
            assert forall|position: int|
                0 <= position < parts.entries@.len() implies entry_is_placed(
                #[trigger] parts.entries@[position],
                parts.memory_capabilities@,
                parts.joined@,
            ) by {
                if position < before.entries@.len() {
                    assert(entry_is_placed(
                        before.entries@[position],
                        before.memory_capabilities@,
                        before.joined@,
                    ));
                    let entry = parts.entries@[position];
                    if entry.capability@ == capability {
                        assert(old_joined.copies.contains((entry.start, entry.shard@)));
                    }
                }
            }
            assert(copies_of(parts.joined@) =~= copies_of(before.joined@).insert(
                capability,
                old_joined.copies.insert(held),
            ));
        }
    }

    /// Drops every entry, and every copy the core holds of one address space, without a step that can unwind.
    fn commit_clear(
        parts: &mut CoreParts<V>,
        core: u64,
        entries: Vec<CachedShard<V>>,
        Ghost(capability): Ghost<SoftwareAddressSpaceCapability>,
    )
        requires
            core_parts_are_well_formed(*old(parts), core as nat),
            old(parts).joined@.contains_key(capability),
            entries@.len() == 0,
        ensures
            core_parts_are_well_formed(*final(parts), core as nat),
            final(parts).spaces == old(parts).spaces,
            final(parts).known == old(parts).known,
            final(parts).memberships == old(parts).memberships,
            final(parts).memory_capabilities == old(parts).memory_capabilities,
            copies_of(final(parts).joined@) == copies_of(old(parts).joined@).insert(
                capability,
                Set::empty(),
            ),
        no_unwind
    {
        let ghost before = *parts;
        parts.entries = entries;
        proof {
            let tracked mut joined = parts.joined.borrow_mut().tracked_remove(capability);
            joined.copies = Set::empty();
            parts.joined.borrow_mut().tracked_insert(capability, joined);
            assert forall|other: SoftwareAddressSpaceCapability| #[trigger]
                parts.joined@.contains_key(other) implies joined_holds_copies(
                parts.joined@[other],
                other,
                core as nat,
                parts.spaces@,
            ) by {
                if other != capability {
                    assert(before.joined@.contains_key(other));
                }
            }
            assert(copies_of(parts.joined@) =~= copies_of(before.joined@).insert(
                capability,
                Set::empty(),
            ));
        }
    }

    /// Starts keeping what the core needs for an address space, without a step that can unwind.
    fn commit_start(
        parts: &mut CoreParts<V>,
        core: u64,
        known: Vec<SoftwareAddressSpaceCapability>,
        boards: Vec<Shared<V>>,
        Ghost(position): Ghost<int>,
        Ghost(capability): Ghost<SoftwareAddressSpaceCapability>,
        Ghost(board): Ghost<Shared<V>>,
        Tracked(joined): Tracked<JoinedSpace<V>>,
    )
        requires
            core_parts_are_well_formed(*old(parts), core as nat),
            0 <= position <= old(parts).known@.len(),
            known@ == old(parts).known@.insert(position, capability),
            boards@ == old(parts).boards@.insert(position, board),
            capabilities_are_sorted(known@),
            !old(parts).joined@.contains_key(capability),
            joined_is_well_formed(joined, board.pred(), core as nat),
            joined.name.id() == old(parts).spaces@,
            joined.name.key() == capability.number,
            joined.name.value() == board.pred(),
            capability.length == board.pred().covers,
        ensures
            core_parts_are_well_formed(*final(parts), core as nat),
            final(parts).spaces == old(parts).spaces,
            final(parts).known@ == old(parts).known@.insert(position, capability),
            final(parts).memberships == old(parts).memberships,
            final(parts).memory_capabilities == old(parts).memory_capabilities,
            copies_of(final(parts).joined@) == copies_of(old(parts).joined@).insert(
                capability,
                Set::empty(),
            ),
        no_unwind
    {
        let ghost before = *parts;
        parts.known = known;
        parts.boards = boards;
        proof {
            let tracked mut joined = joined;
            joined.copies = Set::empty();
            joined.positions = Map::empty();
            parts.joined.borrow_mut().tracked_insert(capability, joined);
            assert forall|other: SoftwareAddressSpaceCapability| #[trigger]
                parts.joined@.contains_key(other) implies joined_holds_copies(
                parts.joined@[other],
                other,
                core as nat,
                parts.spaces@,
            ) by {
                if other != capability {
                    assert(before.joined@.contains_key(other));
                }
            }
            assert forall|position: int|
                0 <= position < parts.entries@.len() implies entry_is_placed(
                #[trigger] parts.entries@[position],
                parts.memory_capabilities@,
                parts.joined@,
            ) by {
                assert(entry_is_placed(
                    before.entries@[position],
                    before.memory_capabilities@,
                    before.joined@,
                ));
            }
            assert(copies_of(parts.joined@) =~= copies_of(before.joined@).insert(
                capability,
                Set::empty(),
            ));
            assert(!before.known@.contains(capability));
            assert forall|at: int| 0 <= at < parts.known@.len() implies (
            #[trigger] parts.boards@[at]).pred() == board_of(parts.joined@[parts.known@[at]]) by {
                if at != position {
                    let from = if at < position {
                        at
                    } else {
                        at - 1
                    };
                    assert(before.boards@[from] == parts.boards@[at]);
                    assert(before.known@[from] == parts.known@[at]);
                    assert(before.known@.contains(before.known@[from]));
                }
            }
            assert forall|other: SoftwareAddressSpaceCapability|
                parts.known@.contains(other) <==> parts.joined@.contains_key(other) by {
                if parts.known@.contains(other) && other != capability {
                    let at = choose|at: int|
                        0 <= at < parts.known@.len() && parts.known@[at] == other;
                    let from = if at < position {
                        at
                    } else {
                        at - 1
                    };
                    assert(at != position);
                    assert(before.known@[from] == other);
                }
                if before.known@.contains(other) {
                    let from = choose|from: int|
                        0 <= from < before.known@.len() && before.known@[from] == other;
                    let at = if from < position {
                        from
                    } else {
                        from + 1
                    };
                    assert(parts.known@[at] == other);
                }
                if other == capability {
                    assert(parts.known@[position] == other);
                }
            }
            assert(parts.known@.no_duplicates()) by {
                assert forall|first: int, second: int|
                    0 <= first < second < parts.known@.len() implies parts.known@[first]
                    != parts.known@[second] by {
                    assert(capability_precedes(parts.known@[first], parts.known@[second]));
                }
            }
        }
    }

    /// Stops keeping what the core needs for an address space and hands it back, without a step that can unwind.
    fn commit_stop(
        parts: &mut CoreParts<V>,
        core: u64,
        entries: Vec<CachedShard<V>>,
        known: Vec<SoftwareAddressSpaceCapability>,
        boards: Vec<Shared<V>>,
        Ghost(position): Ghost<int>,
        Ghost(capability): Ghost<SoftwareAddressSpaceCapability>,
    ) -> (joined: Tracked<JoinedSpace<V>>)
        requires
            core_parts_are_well_formed(*old(parts), core as nat),
            old(parts).joined@.contains_key(capability),
            entries@.len() == 0,
            0 <= position < old(parts).known@.len(),
            old(parts).known@[position] == capability,
            known@ == old(parts).known@.remove(position),
            boards@ == old(parts).boards@.remove(position),
        ensures
            core_parts_are_well_formed(*final(parts), core as nat),
            final(parts).spaces == old(parts).spaces,
            final(parts).known@ == old(parts).known@.remove(position),
            final(parts).memberships == old(parts).memberships,
            final(parts).memory_capabilities == old(parts).memory_capabilities,
            final(parts).joined@ == old(parts).joined@.remove(capability),
            joined@ == old(parts).joined@[capability],
        no_unwind
    {
        let ghost before = *parts;
        parts.entries = entries;
        parts.known = known;
        parts.boards = boards;
        let tracked joined;
        proof {
            joined = parts.joined.borrow_mut().tracked_remove(capability);
            assert forall|other: SoftwareAddressSpaceCapability| #[trigger]
                parts.joined@.contains_key(other) implies joined_holds_copies(
                parts.joined@[other],
                other,
                core as nat,
                parts.spaces@,
            ) by {
                assert(before.joined@.contains_key(other));
            }
            lemma_remove_keeps_no_duplicates(before.known@, position);
            assert forall|first: int, second: int|
                0 <= first < second < parts.known@.len() implies capability_precedes(
                #[trigger] parts.known@[first],
                #[trigger] parts.known@[second],
            ) by {
                let from_first = if first < position {
                    first
                } else {
                    first + 1
                };
                let from_second = if second < position {
                    second
                } else {
                    second + 1
                };
                assert(parts.known@[first] == before.known@[from_first]);
                assert(parts.known@[second] == before.known@[from_second]);
            }
            assert forall|other: SoftwareAddressSpaceCapability|
                parts.known@.contains(other) <==> parts.joined@.contains_key(other) by {
                lemma_remove_contains(before.known@, position, other);
            }
            assert forall|at: int| 0 <= at < parts.known@.len() implies (
            #[trigger] parts.boards@[at]).pred() == board_of(parts.joined@[parts.known@[at]]) by {
                let from = if at < position {
                    at
                } else {
                    at + 1
                };
                assert(parts.boards@[at] == before.boards@[from]);
                assert(parts.known@[at] == before.known@[from]);
                lemma_remove_contains(before.known@, position, parts.known@[at]);
                assert(before.known@.contains(before.known@[from]));
            }
        }
        Tracked(joined)
    }

    /// Joins an address space: takes its entry, of its number and length, in the core's record, enrolls the core under `row_core`,
    /// and starts keeping what the core needs for it, without a step that can unwind.
    #[verifier::spinoff_prover]
    fn commit_join(
        parts: &mut CoreParts<V>,
        core: u64,
        space_parts: &mut SpaceParts<V>,
        board: &mut Board<V>,
        Tracked(joined_by): Tracked<&mut Map<nat, GhostPointsTo<u64, u64>>>,
        row_core: u64,
        members: Vec<bool>,
        cleared: Vec<u64>,
        known: Vec<SoftwareAddressSpaceCapability>,
        boards: Vec<Shared<V>>,
        Ghost(position): Ghost<int>,
        Ghost(capability): Ghost<SoftwareAddressSpaceCapability>,
        Ghost(added): Ghost<Shared<V>>,
        Tracked(name): Tracked<GhostPersistentPointsTo<u64, BoardPredicate>>,
        Ghost(records): Ghost<Map<nat, Loc>>,
        Ghost(machine): Ghost<MachineIdentifier>,
    )
        requires
            core_parts_are_well_formed(*old(parts), core as nat),
            memberships_match(*old(parts), machine),
            capability.machine@ == machine,
            (row_core as nat) < added.pred().cores,
            row_core == core,
            !old(parts).joined@.contains_key(capability),
            0 <= position <= old(parts).known@.len(),
            known@ == old(parts).known@.insert(position, capability),
            boards@ == old(parts).boards@.insert(position, added),
            capabilities_are_sorted(known@),
            parts_are_well_formed(*old(space_parts), added.pred()),
            !old(space_parts).members@[row_core as int],
            members@ == old(space_parts).members@.update(row_core as int, true),
            cleared@ == old(space_parts).cleared@.update(row_core as int, old(space_parts).changes),
            board_is_well_formed(added.pred(), *old(board)),
            old(board).length@@ == old(space_parts).ghost_parts@.length@,
            name.id() == old(parts).spaces@,
            name.key() == capability.number,
            name.value() == added.pred(),
            capability.length == added.pred().covers,
            old(parts).memberships@.id() == records[row_core as nat],
            !old(parts).memberships@@.contains_key(capability.number),
            records_name_rows(
                old(space_parts).ghost_parts@.members@.dom(),
                *old(joined_by),
                records,
                capability.number,
                capability.length,
            ),
        ensures
            core_parts_are_well_formed(*final(parts), core as nat),
            memberships_match(*final(parts), machine),
            final(parts).spaces == old(parts).spaces,
            final(parts).memory_capabilities == old(parts).memory_capabilities,
            final(parts).memberships@.id() == old(parts).memberships@.id(),
            copies_of(final(parts).joined@) == copies_of(old(parts).joined@).insert(
                capability,
                Set::empty(),
            ),
            parts_are_well_formed(*final(space_parts), added.pred()),
            board_is_well_formed(added.pred(), *final(board)),
            final(space_parts).shards == old(space_parts).shards,
            final(space_parts).dropped == old(space_parts).dropped,
            final(space_parts).ghost_parts@.history == old(space_parts).ghost_parts@.history,
            final(space_parts).ghost_parts@.length == old(space_parts).ghost_parts@.length,
            final(space_parts).ghost_parts@.members@ == old(
                space_parts,
            ).ghost_parts@.members@.insert(row_core as nat, ()),
            row_of(*final(space_parts), row_core as nat) == fresh_row(
                row_of(*old(space_parts), row_core as nat),
            ),
            forall|other: nat|
                other < added.pred().cores && other != row_core as nat ==> row_of(
                    *final(space_parts),
                    other,
                ) == row_of(*old(space_parts), other),
            records_name_rows(
                final(space_parts).ghost_parts@.members@.dom(),
                *final(joined_by),
                records,
                capability.number,
                capability.length,
            ),
        no_unwind
    {
        let ghost before = *parts;
        let ghost joined_by_before = *joined_by;
        let ghost members_before = space_parts.ghost_parts@.members@.dom();
        {
            proof {
                let tracked entry = parts.memberships.borrow_mut().insert(
                    capability.number,
                    capability.length,
                );
                joined_by.tracked_insert(row_core as nat, entry);
            }
        }
        let joined = SoftwareAddressSpace::<V>::enroll(
            space_parts,
            board,
            row_core,
            members,
            cleared,
            Ghost(added.pred()),
            Tracked(name),
        );
        Self::commit_start(
            parts,
            core,
            known,
            boards,
            Ghost(position),
            Ghost(capability),
            Ghost(added),
            joined,
        );
        proof {
            let records_now = parts.memberships@@;
            let number = capability.number;
            assert(records_now == before.memberships@@.insert(number, capability.length));
            assert forall|other: SoftwareAddressSpaceCapability| #[trigger]
                parts.known@.contains(other) implies records_now.contains_key(other.number)
                && records_now[other.number] == other.length && other.machine@ == machine by {
                if other != capability {
                    let at = choose|at: int|
                        0 <= at < parts.known@.len() && parts.known@[at] == other;
                    let from = if at < position {
                        at
                    } else {
                        at - 1
                    };
                    assert(at != position);
                    assert(before.known@[from] == other);
                    assert(before.known@.contains(other));
                }
            }
            assert forall|other: u64| #[trigger]
                records_now.contains_key(other) implies parts.known@.contains(
                SoftwareAddressSpaceCapability {
                    number: other,
                    length: records_now[other],
                    machine: Ghost(machine),
                },
            ) by {
                if other == number {
                    assert(parts.known@[position] == capability);
                    assert(capability == SoftwareAddressSpaceCapability {
                        number: other,
                        length: records_now[other],
                        machine: Ghost(machine),
                    });
                } else {
                    assert(before.memberships@@.contains_key(other));
                    let wanted = SoftwareAddressSpaceCapability {
                        number: other,
                        length: records_now[other],
                        machine: Ghost(machine),
                    };
                    assert(before.known@.contains(wanted));
                    let from = choose|from: int|
                        0 <= from < before.known@.len() && before.known@[from] == wanted;
                    let at = if from < position {
                        from
                    } else {
                        from + 1
                    };
                    assert(parts.known@[at] == wanted);
                }
            }
            assert forall|other: nat| #[trigger]
                space_parts.ghost_parts@.members@.dom().contains(other) implies {
                &&& joined_by.contains_key(other)
                &&& joined_by[other].id() == records[other]
                &&& joined_by[other].key() == capability.number
                &&& joined_by[other].value() == capability.length
            } by {
                if other != row_core as nat {
                    assert(members_before.contains(other));
                }
            }
        }
    }

    /// Leaves an address space: stops keeping what the core needed for it, takes the core's row and membership out of it under
    /// `row_core`, and its entry out of the core's record, without a step that can unwind; gives back the copies the core held of it.
    #[verifier::spinoff_prover]
    fn commit_leave(
        parts: &mut CoreParts<V>,
        core: u64,
        space_parts: &mut SpaceParts<V>,
        Tracked(joined_by): Tracked<&mut Map<nat, GhostPointsTo<u64, u64>>>,
        row_core: u64,
        members: Vec<bool>,
        entries: Vec<CachedShard<V>>,
        known: Vec<SoftwareAddressSpaceCapability>,
        boards: Vec<Shared<V>>,
        Ghost(position): Ghost<int>,
        Ghost(capability): Ghost<SoftwareAddressSpaceCapability>,
        Ghost(records): Ghost<Map<nat, Loc>>,
        Ghost(machine): Ghost<MachineIdentifier>,
    ) -> (left: Ghost<Set<(u64, MemoryShard<V>)>>)
        requires
            core_parts_are_well_formed(*old(parts), core as nat),
            memberships_match(*old(parts), machine),
            (row_core as nat) < board_of(old(parts).joined@[capability]).cores,
            row_core == core,
            old(parts).joined@.contains_key(capability),
            parts_are_well_formed(*old(space_parts), board_of(old(parts).joined@[capability])),
            members@ == old(space_parts).members@.update(row_core as int, false),
            old(parts).memberships@.id() == records[row_core as nat],
            records_name_rows(
                old(space_parts).ghost_parts@.members@.dom(),
                *old(joined_by),
                records,
                capability.number,
                capability.length,
            ),
            entries@.len() == 0,
            0 <= position < old(parts).known@.len(),
            old(parts).known@[position] == capability,
            known@ == old(parts).known@.remove(position),
            boards@ == old(parts).boards@.remove(position),
        ensures
            core_parts_are_well_formed(*final(parts), core as nat),
            memberships_match(*final(parts), machine),
            final(parts).spaces == old(parts).spaces,
            final(parts).memory_capabilities == old(parts).memory_capabilities,
            final(parts).memberships@.id() == old(parts).memberships@.id(),
            final(parts).joined@ == old(parts).joined@.remove(capability),
            left@ == old(parts).joined@[capability].copies,
            parts_are_well_formed(*final(space_parts), board_of(old(parts).joined@[capability])),
            final(space_parts).shards == old(space_parts).shards,
            final(space_parts).dropped == old(space_parts).dropped,
            final(space_parts).ghost_parts@.history == old(space_parts).ghost_parts@.history,
            final(space_parts).ghost_parts@.length == old(space_parts).ghost_parts@.length,
            final(space_parts).ghost_parts@.members@ == old(
                space_parts,
            ).ghost_parts@.members@.remove(row_core as nat),
            forall|other: nat|
                other < board_of(old(parts).joined@[capability]).cores ==> row_of(
                    *final(space_parts),
                    other,
                ) == row_of(*old(space_parts), other),
            records_name_rows(
                final(space_parts).ghost_parts@.members@.dom(),
                *final(joined_by),
                records,
                capability.number,
                capability.length,
            ),
        no_unwind
    {
        let ghost before = *parts;
        let ghost predicate = board_of(before.joined@[capability]);
        let joined = Self::commit_stop(
            parts,
            core,
            entries,
            known,
            boards,
            Ghost(position),
            Ghost(capability),
        );
        let ghost left = joined@.copies;
        proof {
            assert(joined_holds_copies(joined@, capability, core as nat, parts.spaces@));
            joined.borrow().member.agree(&space_parts.ghost_parts.borrow().members);
        }
        let ghost joined_by_before = *joined_by;
        let ghost members_before = space_parts.ghost_parts@.members@.dom();
        // The address space keeps the core's row after it stops caching, and the core keeps its record of it.
        {
            SoftwareAddressSpace::<V>::unenroll(
                space_parts,
                row_core,
                members,
                joined,
                Ghost(predicate),
            );
            {
                proof {
                    let tracked entry = joined_by.tracked_remove(row_core as nat);
                    parts.memberships.borrow_mut().delete_points_to(entry);
                }
            }
        }
        proof {
            let records_now = parts.memberships@@;
            let number = capability.number;
            assert(before.known@.contains(capability)) by {
                assert(before.known@[position] == capability);
            }
            lemma_remove_keeps_no_duplicates(before.known@, position);
            assert forall|other: SoftwareAddressSpaceCapability| #[trigger]
                parts.known@.contains(other) implies records_now.contains_key(other.number)
                && records_now[other.number] == other.length && other.machine@ == machine by {
                lemma_remove_contains(before.known@, position, other);
                if other.number == number {
                    assert(before.memberships@@[number] == other.length);
                    assert(other == capability);
                }
            }
            assert forall|other: u64| #[trigger]
                records_now.contains_key(other) implies parts.known@.contains(
                SoftwareAddressSpaceCapability {
                    number: other,
                    length: records_now[other],
                    machine: Ghost(machine),
                },
            ) by {
                let wanted = SoftwareAddressSpaceCapability {
                    number: other,
                    length: records_now[other],
                    machine: Ghost(machine),
                };
                lemma_remove_contains(before.known@, position, wanted);
            }
            assert forall|other: nat| #[trigger]
                space_parts.ghost_parts@.members@.dom().contains(other) implies {
                &&& joined_by.contains_key(other)
                &&& joined_by[other].id() == records[other]
                &&& joined_by[other].key() == capability.number
                &&& joined_by[other].value() == capability.length
            } by {
                assert(members_before.contains(other));
            }
        }
        Ghost(left)
    }

    /// Points the core at a task's table, keeping its own copy of it, and hands back the copy it read through before.
    fn commit_load_keeping(
        parts: &mut CoreParts<V>,
        core: u64,
        entries: Vec<CachedShard<V>>,
        table: SoftwareMemoryCapabilityTable<V>,
        Ghost(memory): Ghost<SoftwareMemoryCapabilityTable<V>>,
    ) -> (previous: SoftwareMemoryCapabilityTable<V>)
        requires
            core_parts_are_well_formed(*old(parts), core as nat),
            entries@.len() == 0,
            table.state() == memory.state(),
        ensures
            final(parts).memberships == old(parts).memberships,
            final(parts).known == old(parts).known,
            core_parts_are_well_formed(*final(parts), core as nat),
            final(parts).spaces == old(parts).spaces,
            final(parts).memory_capabilities@ == memory,
            final(parts).joined == old(parts).joined,
            previous == old(parts).table,
        no_unwind
    {
        let mut table = table;
        parts.entries = entries;
        core::mem::swap(&mut parts.table, &mut table);
        parts.memory_capabilities = Ghost(memory);
        table
    }

    /// Points the core again at the table whose copy it reads through, dropping its entries; one step.
    fn commit_back(
        parts: &mut CoreParts<V>,
        core: u64,
        entries: Vec<CachedShard<V>>,
        Ghost(memory): Ghost<SoftwareMemoryCapabilityTable<V>>,
    )
        requires
            core_parts_are_well_formed(*old(parts), core as nat),
            entries@.len() == 0,
            old(parts).table.state() == memory.state(),
        ensures
            final(parts).memberships == old(parts).memberships,
            final(parts).known == old(parts).known,
            core_parts_are_well_formed(*final(parts), core as nat),
            final(parts).spaces == old(parts).spaces,
            final(parts).memory_capabilities@ == memory,
            final(parts).joined == old(parts).joined,
            final(parts).table == old(parts).table,
        no_unwind
    {
        parts.entries = entries;
        parts.memory_capabilities = Ghost(memory);
    }

    /// Swaps a kept copy of the task's table in for the one the core reads through, dropping its entries; one step.
    fn commit_switch(
        parts: &mut CoreParts<V>,
        core: u64,
        entries: Vec<CachedShard<V>>,
        table: &mut SoftwareMemoryCapabilityTable<V>,
        Ghost(memory): Ghost<SoftwareMemoryCapabilityTable<V>>,
    )
        requires
            core_parts_are_well_formed(*old(parts), core as nat),
            entries@.len() == 0,
            old(table).state() == memory.state(),
        ensures
            final(parts).memberships == old(parts).memberships,
            final(parts).known == old(parts).known,
            core_parts_are_well_formed(*final(parts), core as nat),
            final(parts).spaces == old(parts).spaces,
            final(parts).memory_capabilities@ == memory,
            final(parts).joined == old(parts).joined,
            final(parts).table == *old(table),
            *final(table) == old(parts).table,
        no_unwind
    {
        parts.entries = entries;
        core::mem::swap(&mut parts.table, table);
        parts.memory_capabilities = Ghost(memory);
    }

    /// Keeps only the copies outside the ranges, and has the address space take them out of the core's row.
    ///
    /// A full invalidate keeps none; the address space raises its floor and sets its count, without a step that can unwind.
    fn commit_invalidate(
        parts: &mut CoreParts<V>,
        core: u64,
        entries: Vec<CachedShard<V>>,
        space_parts: &mut SpaceParts<V>,
        board: &mut Board<V>,
        row_core: u64,
        cleared: u64,
        cleared_list: Vec<u64>,
        Ghost(capability): Ghost<SoftwareAddressSpaceCapability>,
        Ghost(ranges): Ghost<Seq<AddressRange>>,
        Ghost(full): Ghost<bool>,
    )
        requires
            core_parts_are_well_formed(*old(parts), core as nat),
            (core as nat) < board_of(old(parts).joined@[capability]).cores,
            row_core == core,
            old(parts).joined@.contains_key(capability),
            parts_are_well_formed(*old(space_parts), board_of(old(parts).joined@[capability])),
            old(space_parts).ghost_parts@.members@.contains_key(row_core as nat),
            board_is_well_formed(board_of(old(parts).joined@[capability]), *old(board)),
            old(board).length@@ == old(space_parts).ghost_parts@.length@,
            plan_is_sound(*old(space_parts), row_core as int, ranges, full, cleared),
            cleared_list@ == old(space_parts).cleared@.update(row_core as int, cleared),
            full ==> entries@.len() == 0,
            forall|position: int|
                0 <= position < entries@.len() ==> {
                    &&& entry_is_placed(
                        #[trigger] entries@[position],
                        old(parts).memory_capabilities@,
                        old(parts).joined@,
                    )
                    &&& shard_is_outside_ranges(
                        entries@[position].start,
                        entries@[position].shard@,
                        ranges,
                    )
                },
        ensures
            core_parts_are_well_formed(*final(parts), core as nat),
            final(parts).spaces == old(parts).spaces,
            final(parts).known == old(parts).known,
            final(parts).memberships == old(parts).memberships,
            final(parts).memory_capabilities == old(parts).memory_capabilities,
            copies_of(final(parts).joined@) == copies_of(old(parts).joined@).insert(
                capability,
                kept_after_invalidate(old(parts).joined@[capability].copies, ranges, full),
            ),
            parts_are_well_formed(*final(space_parts), board_of(old(parts).joined@[capability])),
            board_is_well_formed(board_of(old(parts).joined@[capability]), *final(board)),
            final(space_parts).shards == old(space_parts).shards,
            final(space_parts).dropped == old(space_parts).dropped,
            final(space_parts).ghost_parts@.history == old(space_parts).ghost_parts@.history,
            final(space_parts).ghost_parts@.length == old(space_parts).ghost_parts@.length,
            final(space_parts).ghost_parts@.members == old(space_parts).ghost_parts@.members,
            row_of(*final(space_parts), row_core as nat) == row_after_invalidate(
                row_of(*old(space_parts), row_core as nat),
                ranges,
                full,
            ),
            forall|other: nat|
                other < board_of(old(parts).joined@[capability]).cores && other != row_core as nat
                    ==> row_of(*final(space_parts), other) == row_of(*old(space_parts), other),
        no_unwind
    {
        let ghost before = *parts;
        let ghost kept = kept_after_invalidate(before.joined@[capability].copies, ranges, full);
        parts.entries = entries;
        let tracked mut joined;
        proof {
            joined = parts.joined.borrow_mut().tracked_remove(capability);
            joined.copies = kept;
        }
        SoftwareAddressSpace::<V>::lower_row(
            space_parts,
            board,
            row_core,
            cleared,
            cleared_list,
            Tracked(&mut joined.part),
            Ghost(ranges),
            Ghost(full),
            Ghost(board_of(before.joined@[capability])),
        );
        proof {
            parts.joined.borrow_mut().tracked_insert(capability, joined);
            let old_joined = before.joined@[capability];
            assert forall|copy: (u64, MemoryShard<V>)| #[trigger]
                joined.copies.contains(copy) implies copy_is_justified(joined, copy) by {
                assert(old_joined.copies.contains(copy));
                assert(copy_is_justified(old_joined, copy));
            }
            assert forall|other: SoftwareAddressSpaceCapability| #[trigger]
                parts.joined@.contains_key(other) implies joined_holds_copies(
                parts.joined@[other],
                other,
                core as nat,
                parts.spaces@,
            ) by {
                if other != capability {
                    assert(before.joined@.contains_key(other));
                }
            }
            assert forall|position: int|
                0 <= position < parts.entries@.len() implies entry_is_placed(
                #[trigger] parts.entries@[position],
                parts.memory_capabilities@,
                parts.joined@,
            ) by {
                let entry = parts.entries@[position];
                assert(entry_is_placed(entry, before.memory_capabilities@, before.joined@));
            }
            assert(copies_of(parts.joined@) =~= copies_of(before.joined@).insert(capability, kept));
        }
    }
}

impl<V: CachedView + 'static> SoftwareLogicalCore<V> {
    #[verifier::type_invariant]
    spec fn is_well_formed(self) -> bool {
        &&& (self.index as nat) < cores_of(self.number@)
        &&& holds_number(self.number@, self.index as nat)
        &&& self.number@.value() is Owned
        &&& self.number@.value()->Owned_1 is Some
        &&& self.parts.spaces@ == spaces_of(self.number@)
        &&& core_parts_are_well_formed(self.parts, self.index as nat)
        &&& forall|capability: SoftwareAddressSpaceCapability| #[trigger]
            self.floor@.contains(capability) ==> self.parts.joined@.contains_key(capability)
        &&& self.current matches Some(mark) ==> mark_is_sound(mark, self.parts.spaces@, self.floor@)
            && self.parts.table.state() == mark.entry@.value()
        &&& self.kept@.len() == KEPT
        &&& self.next_kept < KEPT
        &&& forall|position: int|
            0 <= position < KEPT ==> kept_is_sound(
                #[trigger] self.kept@[position],
                self.parts.spaces@,
                self.floor@,
            )
        // the core's record is the one its number names, and names exactly the address spaces it joined.
        &&& ((memberships_of(self.number@).contains_key(self.index as nat)
            && self.parts.memberships@.id() == memberships_of(self.number@)[self.index as nat]))
        &&& memberships_match(self.parts, MachineIdentifier(self.number@.loc()))
    }

    /// Makes the core with the index and kind, pointed at a task's table; the top level makes one per core of the machine.
    pub fn new(
        index: u64,
        kind: u64,
        memory: &SoftwareMemoryCapabilityTable<V>,
        host: <V::Bare as BareBytes>::CoreMemory,
        Tracked(core_number): Tracked<CoreNumber>,
    ) -> (made: Self)
        requires
            host.allocation_log_sequence().len() == 0,
            holds_core_number(core_number, index as nat),
            core_number.token.value() is Owned,
            core_number.token.value()->Owned_1 is Some,
            core_number.memberships@ == Map::<u64, u64>::empty(),
        ensures
            made.index() == index,
            made.kind_value() == kind,
            made.machine() == MachineIdentifier(core_number.token.loc()),
            made.allocation_log_sequence().len() == 0,
            made.memory_capabilities() == *memory,
            made.translation_lookaside_buffer() == Map::<
                SoftwareAddressSpaceCapability,
                Set<(u64, MemoryShard<V>)>,
            >::empty(),
    {
        let tracked CoreNumber { token: number, memberships } = core_number;
        proof {
            lemma_number_lies_below_cores(&number, index as nat);
        }
        let mut kept: Vec<Option<(Mark, SoftwareMemoryCapabilityTable<V>)>> = Vec::new();
        while kept.len() < KEPT
            invariant
                kept@.len() <= KEPT,
                forall|position: int|
                    0 <= position < kept@.len() ==> (#[trigger] kept@[position]) is None,
            decreases KEPT - kept@.len(),
        {
            kept.push(None);
        }
        let made = SoftwareLogicalCore {
            index,
            kind,
            host,
            number: Tracked(number),
            current: None,
            kept,
            next_kept: 0,
            floor: Ghost(Set::empty()),
            compared: 0,
            looked_at: 0,
            copied: 0,
            marks_compared: 0,
            hits: 0,
            drops: 0,
            row_updates: 0,
            joins: 0,
            leaves: 0,
            fills: 0,
            parts: CoreParts {
                entries: Vec::new(),
                memory_capabilities: Ghost(*memory),
                table: memory.copy(),
                joined: Tracked(Map::tracked_empty()),
                known: Vec::new(),
                boards: Vec::new(),
                spaces: Ghost(spaces_of(number)),
                memberships: Tracked(memberships),
            },
        };
        proof {
            assert(copies_of(made.parts.joined@) =~= Map::<
                SoftwareAddressSpaceCapability,
                Set<(u64, MemoryShard<V>)>,
            >::empty());
        }
        made
    }

    /// The kind this core was made with.
    pub closed spec fn kind_value(self) -> u64 {
        self.kind
    }

    /// Makes one core of each kind given, in order, from the registry of the machine's core numbers, each with its own host
    /// memory, in order, and each pointed at a task's table.
    pub fn new_machine(
        Tracked(registry): Tracked<Registry>,
        kinds: &[u64],
        hosts: Vec<<V::Bare as BareBytes>::CoreMemory>,
        memory: &SoftwareMemoryCapabilityTable<V>,
    ) -> (made: Vec<Self>)
        requires
            registry_is_well_formed(registry),
            registry.numbers.value()->Owned_0 == numbers_below(kinds@.len() as nat),
            hosts@.len() == kinds@.len(),
            forall|position: int|
                0 <= position < hosts@.len() ==> (
                #[trigger] hosts@[position]).allocation_log_sequence().len() == 0,
        ensures
            made@.len() == kinds@.len(),
            forall|index: int|
                0 <= index < kinds@.len() ==> (#[trigger] made@[index]).index() == index as nat
                    && made@[index].kind_value() == kinds@[index] && made@[index].machine()
                    == MachineIdentifier(registry.numbers.loc())
                    && made@[index].allocation_log_sequence().len() == 0,
    {
        let cores = kinds.len() as u64;
        let ghost given = hosts@;
        let mut hosts = hosts;
        hosts.reverse();
        proof {
            assert forall|position: int| 0 <= position < hosts@.len() implies (
            #[trigger] hosts@[position]).allocation_log_sequence().len() == 0 by {
                assert(hosts@[position] == given[given.len() - 1 - position]);
            }
        }
        let tracked mut registry = registry;
        let ghost machine = registry.numbers.loc();
        proof {
            broadcast use vstd::set_lib::range_set_properties;

        }
        let mut made: Vec<Self> = Vec::new();
        let mut index = u64::MIN;
        while index < cores
            invariant
                index <= cores,
                registry_is_well_formed(registry),
                registry.numbers.loc() == machine,
                forall|number: nat|
                    index <= number < cores
                        ==> #[trigger] registry.numbers.value()->Owned_0.contains(number),
                cores == kinds@.len(),
                made@.len() == index,
                index + hosts@.len() == cores,
                forall|position: int|
                    0 <= position < hosts@.len() ==> (
                    #[trigger] hosts@[position]).allocation_log_sequence().len() == 0,
                forall|earlier: int|
                    0 <= earlier < index ==> (#[trigger] made@[earlier]).index() == earlier as nat
                        && made@[earlier].kind_value() == kinds@[earlier]
                        && made@[earlier].machine() == MachineIdentifier(machine)
                        && made@[earlier].allocation_log_sequence().len() == 0,
            decreases cores - index,
        {
            let tracked number = take_number(&mut registry, index as nat);
            let host = hosts.pop().unwrap();
            made.push(
                SoftwareLogicalCore::new(
                    index,
                    kinds[index as usize],
                    memory,
                    host,
                    Tracked(number),
                ),
            );
            index = index + 1;
        }
        made
    }

    /// The core's own way to the host's memory, for this crate's platform code.
    pub(crate) fn host(&self) -> &<V::Bare as BareBytes>::CoreMemory {
        &self.host
    }

    /// Counts the capability comparisons this core made at loads.
    pub fn compared(&self) -> u64 {
        self.compared
    }

    /// Counts the table entries and handed address spaces this core looked at, at loads.
    pub fn looked_at(&self) -> u64 {
        self.looked_at
    }

    /// Counts the table entries this core copied, at loads.
    pub fn copied(&self) -> u64 {
        self.copied
    }

    /// Counts the marks this core compared with a table's number and count, at loads.
    pub fn marks_compared(&self) -> u64 {
        self.marks_compared
    }

    /// How many tables this core remembers it found fully joined, including the one it reads through.
    pub fn marks(&self) -> usize {
        let mut count: usize = if self.current.is_some() {
            1
        } else {
            0
        };
        proof {
            use_type_invariant(self);
        }
        let mut position = 0;
        while position < self.kept.len()
            invariant
                self.kept@.len() == KEPT,
                position <= self.kept@.len(),
                count <= position + 1,
            decreases self.kept@.len() - position,
        {
            if self.kept[position].is_some() {
                count = count + 1;
            }
            position = position + 1;
        }
        count
    }

    /// Forgets every mark, as the core does when it leaves an address space.
    fn forget_marks(&mut self)
        ensures
            final(self).host == old(self).host,
            final(self).index == old(self).index,
            final(self).number == old(self).number,
            final(self).parts == old(self).parts,
            final(self).current is None,
            final(self).floor@ == Set::<SoftwareAddressSpaceCapability>::empty(),
            final(self).next_kept < KEPT,
            final(self).kept@.len() == KEPT,
            forall|position: int|
                0 <= position < KEPT ==> (#[trigger] final(self).kept@[position]) is None,
    {
        proof {
            use_type_invariant(&*self);
        }
        let mut kept: Vec<Option<(Mark, SoftwareMemoryCapabilityTable<V>)>> = Vec::new();
        while kept.len() < KEPT
            invariant
                kept@.len() <= KEPT,
                forall|position: int|
                    0 <= position < kept@.len() ==> (#[trigger] kept@[position]) is None,
            decreases KEPT - kept@.len(),
        {
            kept.push(None);
        }
        self.current = None;
        self.kept = kept;
        self.floor = Ghost(Set::empty());
    }

    /// After a load, keeps the copy the core read through before with its mark, and marks the task's table when the
    /// core found it fully joined.
    fn remember(
        &mut self,
        previous: Option<Mark>,
        old_table: SoftwareMemoryCapabilityTable<V>,
        memory: &SoftwareMemoryCapabilityTable<V>,
        complete: bool,
    )
        requires
            old(self).current is None,
            previous matches Some(mark) ==> mark_is_sound(
                mark,
                old(self).parts.spaces@,
                old(self).floor@,
            ) && old_table.state() == mark.entry@.value(),
            old(self).parts.table.state() == memory.state(),
            memory.machine() == old(self).machine(),
            complete ==> has_joined_every_address_space(
                old(self).translation_lookaside_buffer(),
                *memory,
            ),
        ensures
            final(self).host == old(self).host,
            final(self).index == old(self).index,
            final(self).number == old(self).number,
            final(self).parts == old(self).parts,
    {
        proof {
            use_type_invariant(&*self);
        }
        match previous {
            Some(previous) => {
                let position = self.next_kept;
                let mut slot = Some((previous, old_table));
                swap_kept(&mut self.kept, position, &mut slot);
                self.next_kept = if position + 1 < KEPT {
                    position + 1
                } else {
                    0
                };
            },
            None => {},
        }
        if !complete {
            return;
        }
        match memory.stamp() {
            Some((number, version)) => {
                let tracked marked = memory.tracked_mark();
                let tracked name = marked.0;
                let tracked entry = marked.1;
                proof {
                    memory.lemma_place_of_machine(self.number.borrow());
                    use_type_invariant(&*self);
                    assert(copies_of(self.parts.joined@).dom() =~= self.parts.joined@.dom());
                    assert forall|start: u64| #[trigger]
                        entry.value().contains_key(start) implies self.parts.joined@.dom().contains(
                        entry.value()[start],
                    ) by {
                        assert(memory.state().contains_key(start));
                        assert(copies_of(self.parts.joined@).contains_key(
                            memory.state().index(start),
                        ));
                    }
                }
                self.floor = Ghost(self.parts.joined@.dom());
                self.current = Some(
                    Mark { number, version, name: Tracked(name), entry: Tracked(entry) },
                );
            },
            None => {},
        }
    }

    /// Points the core at a task's table it found fully joined, when since then the table has not changed and the
    /// core has left no address space, in a constant number of steps; false, changing nothing it reads through, when it remembers no
    /// such table.
    fn switch_back(&mut self, memory: &SoftwareMemoryCapabilityTable<V>) -> (back: bool)
        requires
            memory.machine() == old(self).machine(),
        ensures
            final(self).host == old(self).host,
            final(self).index == old(self).index,
            final(self).number == old(self).number,
            final(self).parts.joined == old(self).parts.joined,
            back ==> final(self).parts.memory_capabilities@ == *memory,
            back ==> has_joined_every_address_space(
                final(self).translation_lookaside_buffer(),
                *memory,
            ),
            !back ==> final(self).parts == old(self).parts,
    {
        proof {
            use_type_invariant(&*self);
        }
        let (number, version) = match memory.stamp() {
            Some(stamp) => stamp,
            None => {
                return false;
            },
        };
        proof {
            memory.lemma_place_of_machine(self.number.borrow());
        }
        let same = match &self.current {
            Some(mark) => {
                let hit = mark.number == number && mark.version == version;
                proof {
                    if hit {
                        memory.lemma_mark_names_state(mark.name.borrow(), mark.entry.borrow());
                    }
                }
                hit
            },
            None => false,
        };
        if self.marks_compared < u64::MAX {
            self.marks_compared = self.marks_compared + 1;
        }
        if same {
            CoreParts::commit_back(&mut self.parts, self.index, Vec::new(), Ghost(*memory));
            proof {
                self.lemma_marked_is_joined(memory);
            }
            return true;
        }
        let mut position: usize = 0;
        while position < KEPT
            invariant
                position <= KEPT,
                self.index == old(self).index,
                self.number == old(self).number,
                self.parts == old(self).parts,
                memory.numbered(),
                memory.number() == number,
                memory.version() == version,
                memory.names_place() == self.parts.spaces@,
            decreases KEPT - position,
        {
            proof {
                use_type_invariant(&*self);
            }
            let hit = match &self.kept[position] {
                Some(pair) => {
                    let hit = pair.0.number == number && pair.0.version == version;
                    proof {
                        if hit {
                            memory.lemma_mark_names_state(
                                pair.0.name.borrow(),
                                pair.0.entry.borrow(),
                            );
                        }
                    }
                    hit
                },
                None => false,
            };
            if self.marks_compared < u64::MAX {
                self.marks_compared = self.marks_compared + 1;
            }
            if hit {
                let mut taken: Option<(Mark, SoftwareMemoryCapabilityTable<V>)> = None;
                swap_kept(&mut self.kept, position, &mut taken);
                match taken {
                    Some((mark, mut table)) => {
                        let previous = self.current.take();
                        CoreParts::commit_switch(
                            &mut self.parts,
                            self.index,
                            Vec::new(),
                            &mut table,
                            Ghost(*memory),
                        );
                        self.current = Some(mark);
                        match previous {
                            Some(previous) => {
                                let mut back = Some((previous, table));
                                swap_kept(&mut self.kept, position, &mut back);
                            },
                            None => {},
                        }
                        proof {
                            self.lemma_marked_is_joined(memory);
                        }
                        return true;
                    },
                    None => {
                        return false;
                    },
                }
            }
            position = position + 1;
        }
        false
    }

    /// A table whose state the core's current mark names is fully joined.
    proof fn lemma_marked_is_joined(tracked &self, memory: &SoftwareMemoryCapabilityTable<V>)
        requires
            self.current is Some,
            self.current->Some_0.entry@.value() == memory.state(),
        ensures
            has_joined_every_address_space(self.translation_lookaside_buffer(), *memory),
    {
        use_type_invariant(self);
        assert(copies_of(self.parts.joined@).dom() =~= self.parts.joined@.dom());
        assert forall|start: u64| #[trigger]
            memory.state().contains_key(
                start,
            ) implies self.translation_lookaside_buffer().contains_key(
            memory.state().index(start),
        ) by {
            assert(self.floor@.contains(memory.state().index(start)));
        }
    }

    /// How many accesses this core lent through an entry it already held, without a lock.
    pub fn hits(&self) -> u64 {
        self.hits
    }

    /// Counts the times this core dropped copies.
    pub fn drops(&self) -> u64 {
        self.drops
    }

    /// Counts the times this core took an address space's lock to update its row.
    pub fn row_updates(&self) -> u64 {
        self.row_updates
    }

    /// Counts the address spaces this core joined.
    pub fn joins(&self) -> u64 {
        self.joins
    }

    /// Counts the address spaces this core left.
    pub fn leaves(&self) -> u64 {
        self.leaves
    }

    /// Counts the misses this core served by reading an address space's board under its shared lock.
    pub fn fills(&self) -> u64 {
        self.fills
    }

    /// Counts the entries this core holds.
    pub fn copy_count(&self) -> usize {
        self.parts.entries.len()
    }

    /// Looks for an entry this core holds that allows the access, without a lock.
    #[verifier::loop_isolation(false)]
    fn hit(&self, address: u64, length: u64, access: &Access) -> (found: Option<usize>)
        ensures
            found matches Some(position) ==> {
                let entry = self.parts.entries@[position as int];
                &&& position < self.parts.entries@.len()
                &&& entry.start_in_task <= address
                &&& shard_allows_access(
                    entry.start,
                    entry.shard@,
                    (address - entry.start_in_task) as u64,
                    length as nat,
                    *access,
                )
            },
    {
        proof {
            use_type_invariant(self);
        }
        let mut position = 0;
        while position < self.parts.entries.len()
            invariant
                position <= self.parts.entries@.len(),
            decreases self.parts.entries@.len() - position,
        {
            let entry = &self.parts.entries[position];
            proof {
                assert(entry_is_placed(
                    self.parts.entries@[position as int],
                    self.parts.memory_capabilities@,
                    self.parts.joined@,
                ));
                lemma_bare_keeps_bytes(entry.shard@);
            }
            if entry.start_in_task <= address && allows(
                entry.start,
                &entry.bare,
                address - entry.start_in_task,
                length,
                access,
            ) {
                return Some(position);
            }
            position = position + 1;
        }
        None
    }

    /// Reads the newest state of the address space through its board and copies the shard that allows the access, or drops the entries.
    #[verifier::loop_isolation(false)]
    fn fill(
        &mut self,
        start_in_task: u64,
        capability: &SoftwareAddressSpaceCapability,
        address: u64,
        length: u64,
        access: &Access,
    ) -> (filled: Option<usize>)
        requires
            old(self).parts.memory_capabilities@.state().contains_key(start_in_task),
            old(self).parts.memory_capabilities@.state()[start_in_task] == *capability,
            start_in_task <= address,
            old(self).parts.joined@.contains_key(*capability),
        ensures
            final(self).host == old(self).host,
            final(self).index == old(self).index,
            final(self).number == old(self).number,
            final(self).parts.memory_capabilities == old(self).parts.memory_capabilities,
            final(self).parts.joined@.dom() == old(self).parts.joined@.dom(),
            forall|other: SoftwareAddressSpaceCapability| #[trigger]
                final(self).parts.joined@.contains_key(other) && other != *capability
                    ==> final(self).parts.joined@[other].copies == old(
                    self,
                ).parts.joined@[other].copies,
            match filled {
                Some(position) => {
                    let entry = final(self).parts.entries@[position as int];
                    &&& position < final(self).parts.entries@.len()
                    &&& entry.start_in_task <= address
                    &&& shard_allows_access(
                        entry.start,
                        entry.shard@,
                        (address - entry.start_in_task) as u64,
                        length as nat,
                        *access,
                    )
                },
                None => final(self).parts.joined@[*capability].copies == Set::<
                    (u64, MemoryShard<V>),
                >::empty(),
            },
    {
        proof {
            use_type_invariant(&*self);
        }
        let ghost before = *self;
        let offset = address - start_in_task;
        proof {
            assert(self.parts.known@.contains(*capability));
        }
        let position = match self.find_known(capability) {
            Some(position) => position,
            None => {
                proof {
                    assert(self.parts.known@.contains(*capability));
                }
                return None;
            },
        };
        let shared = &self.parts.boards[position];
        let handle = shared.acquire_read();
        let board = handle.borrow();
        proof {
            let tracked joined = self.parts.joined.borrow().tracked_borrow(*capability);
            assert(joined_holds_copies(
                *joined,
                *capability,
                self.index as nat,
                self.parts.spaces@,
            ));
            assert(board.floors@.contains_key(self.index as nat));
            joined.part.agree(board.floors.borrow().tracked_borrow(self.index as nat));
        }
        let mut index = 0;
        while index < board.bare_newest.len()
            invariant
                index <= board.bare_newest@.len(),
                bares_of(board.newest@, board.bare_newest@),
                self.parts == before.parts,
                self.index == before.index,
            decreases board.bare_newest@.len() - index,
        {
            let start = board.bare_newest.get(index).0;
            if allows(start, &board.bare_newest.get(index).1, offset, length, access) {
                let bare = MemoryShard {
                    backing: board.bare_newest.get(index).1.backing,
                    permissions: board.bare_newest.get(index).1.permissions,
                };
                let ghost shard = board.newest@[index as int].1;
                let ghost held = (start, shard);
                proof {
                    lemma_bare_keeps_bytes(shard);
                    assert(bare == bare_of(shard));
                }
                let tracked justification;
                proof {
                    lemma_view_index(board.newest@, index as int);
                    justification = board.newest_record.borrow().duplicate();
                    assert(view_of(board.newest@).contains_key(start));
                    assert(start + shard.backing.spec_view_target().length <= board_of(
                        self.parts.joined@[*capability],
                    ).covers);
                    assert(floor_is_placed(board.floors@[self.index as nat]@, board.length@@));
                    assert(0 <= board.floors@[self.index as nat]@(held) <= board.length@@ - 1);
                }
                handle.release_read();
                proof {
                    use_type_invariant(&*self);
                }
                let entries = entries_with(
                    &self.parts.entries,
                    CachedShard {
                        start_in_task,
                        start,
                        bare,
                        shard: Ghost(shard),
                        capability: Ghost(*capability),
                    },
                );
                CoreParts::commit_fill(
                    &mut self.parts,
                    self.index,
                    entries,
                    Ghost(*capability),
                    Ghost(held),
                    Tracked(justification),
                );
                proof {
                    assert(self.parts.joined@.dom() =~= copies_of(self.parts.joined@).dom());
                    assert forall|other: SoftwareAddressSpaceCapability| #[trigger]
                        self.parts.joined@.contains_key(other) && other
                            != *capability implies self.parts.joined@[other].copies
                        == before.parts.joined@[other].copies by {
                        assert(copies_of(self.parts.joined@)[other] == copies_of(
                            before.parts.joined@,
                        )[other]);
                    }
                }
                return Some(self.parts.entries.len() - 1);
            }
            index = index + 1;
        }
        handle.release_read();
        proof {
            use_type_invariant(&*self);
        }
        CoreParts::commit_clear(&mut self.parts, self.index, Vec::new(), Ghost(*capability));
        proof {
            assert(self.parts.joined@.dom() =~= copies_of(self.parts.joined@).dom());
            assert forall|other: SoftwareAddressSpaceCapability| #[trigger]
                self.parts.joined@.contains_key(other) implies self.parts.joined@[other].copies
                == if other == *capability {
                Set::<(u64, MemoryShard<V>)>::empty()
            } else {
                before.parts.joined@[other].copies
            } by {
                assert(copies_of(self.parts.joined@)[other] == copies_of(
                    before.parts.joined@,
                ).insert(*capability, Set::empty())[other]);
            }
            assert(self.parts.joined@.contains_key(*capability));
        }
        None
    }

    /// Finds an entry that allows the access, filling one from the page table on a miss.
    fn reach(&mut self, address: u64, length: u64, access: &Access) -> (reached: Option<usize>)
        requires
            has_joined_every_address_space(
                old(self).translation_lookaside_buffer(),
                old(self).memory_capabilities(),
            ),
        ensures
            final(self).host == old(self).host,
            final(self).index() == old(self).index(),
            final(self).machine() == old(self).machine(),
            final(self).memory_capabilities() == old(self).memory_capabilities(),
            copies_only_through(
                old(self).translation_lookaside_buffer(),
                final(self).translation_lookaside_buffer(),
                old(self).memory_capabilities(),
            ),
            match reached {
                Some(position) => {
                    let entry = final(self).parts.entries@[position as int];
                    &&& position < final(self).parts.entries@.len()
                    &&& entry.start_in_task <= address
                    &&& shard_allows_access(
                        entry.start,
                        entry.shard@,
                        (address - entry.start_in_task) as u64,
                        length as nat,
                        *access,
                    )
                },
                None => !copies_allow_access(
                    final(self).translation_lookaside_buffer(),
                    old(self).memory_capabilities(),
                    address,
                    length,
                    *access,
                ),
            },
    {
        proof {
            use_type_invariant(&*self);
        }
        let ghost before = *self;
        let ghost memory = self.parts.memory_capabilities@;
        if let Some(position) = self.hit(address, length, access) {
            if self.hits < u64::MAX {
                self.hits = self.hits + 1;
            }
            return Some(position);
        }
        let found = self.parts.table.lookup(address);
        match found {
            None => {
                proof {
                    assert forall|start_in_task: u64, start: u64, shard: MemoryShard<V>|
                        !#[trigger] copy_allows_access(
                            self.translation_lookaside_buffer(),
                            memory,
                            start_in_task,
                            start,
                            shard,
                            address,
                            length,
                            *access,
                        ) by {
                        if copy_allows_access(
                            self.translation_lookaside_buffer(),
                            memory,
                            start_in_task,
                            start,
                            shard,
                            address,
                            length,
                            *access,
                        ) {
                            assert(memory.state().contains_key(start_in_task));
                        }
                    }
                }
                None
            },
            Some((start_in_task, found_capability)) => {
                let capability = clone_capability(found_capability);
                proof {
                    assert(memory.state().contains_key(start_in_task));
                    assert(copies_of(self.parts.joined@).contains_key(
                        memory.state()[start_in_task],
                    ));
                }
                if self.fills < u64::MAX {
                    self.fills = self.fills + 1;
                }
                let filled = self.fill(start_in_task, &capability, address, length, access);
                proof {
                    memory.lemma_always_true();
                    assert(memory.state().dom().contains(start_in_task));
                    assert(memory.state().values().contains(capability));
                    assert(copies_of(self.parts.joined@).dom() =~= copies_of(
                        before.parts.joined@,
                    ).dom());
                    if filled is None {
                        assert forall|other: u64, start: u64, shard: MemoryShard<V>|
                            !#[trigger] copy_allows_access(
                                self.translation_lookaside_buffer(),
                                memory,
                                other,
                                start,
                                shard,
                                address,
                                length,
                                *access,
                            ) by {
                            if copy_allows_access(
                                self.translation_lookaside_buffer(),
                                memory,
                                other,
                                start,
                                shard,
                                address,
                                length,
                                *access,
                            ) {
                                assert(memory.state().contains_key(other));
                                assert(memory.state().contains_key(start_in_task));
                                if other != start_in_task {
                                    assert(memory.state().dom().contains(other));
                                    assert(memory.state().dom().contains(start_in_task));
                                }
                            }
                        }
                    }
                }
                filled
            },
        }
    }

    /// Finds a capability among those of the address spaces this core has joined, without a lock.
    fn find_known(&self, capability: &SoftwareAddressSpaceCapability) -> (found: Option<usize>)
        requires
            capability.machine@ == MachineIdentifier(self.number@.loc()),
        ensures
            match found {
                Some(position) => position < self.parts.known@.len()
                    && self.parts.known@[position as int] == *capability,
                None => !self.parts.known@.contains(*capability),
            },
    {
        proof {
            self.lemma_known_of_machine();
        }
        let mut position = 0;
        while position < self.parts.known.len()
            invariant
                position <= self.parts.known@.len(),
                forall|at: int|
                    0 <= at < self.parts.known@.len() ==> (
                    #[trigger] self.parts.known@[at]).machine@ == capability.machine@,
                forall|earlier: int|
                    0 <= earlier < position ==> #[trigger] self.parts.known@[earlier]
                        != *capability,
            decreases self.parts.known@.len() - position,
        {
            proof {
                crate::table::lemma_eq_is_same();
            }
            if self.parts.known[position] == *capability {
                return Some(position);
            }
            position = position + 1;
        }
        None
    }

    /// Every capability of an address space this core joined is of its machine.
    proof fn lemma_known_of_machine(tracked &self)
        ensures
            forall|at: int|
                0 <= at < self.parts.known@.len() ==> (#[trigger] self.parts.known@[at]).machine@
                    == MachineIdentifier(self.number@.loc()),
    {
        use_type_invariant(self);
        assert forall|at: int| 0 <= at < self.parts.known@.len() implies (
        #[trigger] self.parts.known@[at]).machine@ == MachineIdentifier(self.number@.loc()) by {
            assert(self.parts.known@.contains(self.parts.known@[at]));
        }
    }

    /// The row this core keeps under an address space's capability is that address space's, when both belong to one machine.
    proof fn lemma_row_is_of(tracked &self, tracked address_space: &SoftwareAddressSpace<V>)
        requires
            address_space.machine() == self.machine(),
            self.parts.joined@.contains_key(address_space.capability()),
        ensures
            board_of(self.parts.joined@[address_space.capability()]) == address_space.predicate(),
    {
        use_type_invariant(self);
        use_type_invariant(address_space);
        lemma_places_agree(self.number.borrow(), address_space.tie.borrow());
        let capability = address_space.capability();
        let tracked row = self.parts.joined.borrow().tracked_borrow(capability);
        assert(joined_holds_copies(*row, capability, self.index as nat, self.parts.spaces@));
        let tracked mut name = row.name.duplicate();
        name.intersection_agrees(address_space.name.borrow());
    }

    /// Joins a handed address space the task holds and the core lacks, or leaves one the core holds and the task does not.
    fn reconcile_one(
        &mut self,
        address_space: &mut SoftwareAddressSpace<V>,
        memory: &SoftwareMemoryCapabilityTable<V>,
    )
        requires
            old(address_space).machine() == old(self).machine(),
            memory.machine() == old(self).machine(),
        ensures
            final(self).host == old(self).host,
            final(self).index == old(self).index,
            final(self).number == old(self).number,
            final(self).parts.memory_capabilities == old(self).parts.memory_capabilities,
            keeps_memory_shards_and_capability(*old(address_space), *final(address_space)),
            ({
                let capability = old(address_space).capability();
                let held = memory.state().values().contains(capability);
                let rows = old(address_space).presumed_translation_lookaside_buffers();
                let copies = old(self).translation_lookaside_buffer();
                let joins = held && !copies.contains_key(capability) && !rows.contains_key(
                    old(self).index(),
                );
                let leaves = !held && copies.contains_key(capability);
                &&& joins ==> final(address_space).presumed_translation_lookaside_buffers()
                    == rows.insert(old(self).index(), Set::empty())
                    && final(self).translation_lookaside_buffer() == copies.insert(
                    capability,
                    Set::empty(),
                )
                &&& leaves ==> rows.contains_key(old(self).index())
                    && final(address_space).presumed_translation_lookaside_buffers() == rows.remove(
                    old(self).index(),
                ) && final(self).translation_lookaside_buffer() == copies.remove(capability)
                &&& !joins && !leaves
                    ==> final(address_space).presumed_translation_lookaside_buffers() == rows
                    && final(self).translation_lookaside_buffer() == copies
            }),
    {
        proof {
            use_type_invariant(&*self);
            use_type_invariant(&*address_space);
            lemma_places_agree(self.number.borrow(), address_space.tie.borrow());
        }
        let ghost before = *self;
        let ghost capability = address_space.capability();
        let found_capability = clone_capability(address_space.as_capability());
        let held = memory.holds(&found_capability);
        let joins_any = held;
        let known = self.find_known(&found_capability);
        proof {
            assert(self.parts.known@.contains(capability) <==> self.parts.joined@.contains_key(
                capability,
            ));
            assert(copies_of(self.parts.joined@).dom() =~= self.parts.joined@.dom());
        }
        match known {
            Some(position) => {
                if !held {
                    self.forget_marks();
                    proof {
                        self.lemma_presumed_translation_lookaside_buffer_covers_this_core(
                            &*address_space,
                        );
                        self.lemma_row_is_of(&*address_space);
                    }
                    let known = known_without(&self.parts.known, position);
                    let boards = boards_without(&self.parts.boards, position);
                    proof {
                        assert(self.parts.known@[position as int] == capability);
                    }
                    let entries: Vec<CachedShard<V>> = Vec::new();
                    let row_core = self.index;
                    let ghost space_before = *address_space;
                    let members = flags_with(&address_space.parts.members, row_core, false);
                    let left = CoreParts::commit_leave(
                        &mut self.parts,
                        self.index,
                        &mut address_space.parts,
                        Tracked(address_space.joined_by.borrow_mut()),
                        row_core,
                        members,
                        entries,
                        known,
                        boards,
                        Ghost(position as int),
                        Ghost(capability),
                        Ghost(memberships_of(address_space.tie@)),
                        Ghost(MachineIdentifier(self.number@.loc())),
                    );
                    proof {
                        assert(copies_of(self.parts.joined@) =~= copies_of(
                            before.parts.joined@,
                        ).remove(capability));
                        let buffer = address_space.presumed_translation_lookaside_buffers();
                        assert forall|other: CoreIndex| #[trigger]
                            buffer.contains_key(other) implies buffer[other]
                            == space_before.presumed_translation_lookaside_buffers()[other] by {}
                        assert(buffer
                            =~= space_before.presumed_translation_lookaside_buffers().remove(
                            row_core as nat,
                        ));
                        assert(address_space.state() =~= space_before.state());
                    }
                    if self.leaves < u64::MAX {
                        self.leaves = self.leaves + 1;
                    }
                    // The core stops caching under the next index, leaving its own row in place.

                }
            },
            None => {
                if joins_any {
                    let row_core = self.index;
                    proof {
                        use_type_invariant(&*address_space);
                        assert((row_core as nat) < cores_of(self.number@));
                        assert(cores_of(self.number@) == cores_of(address_space.tie@));
                        assert((row_core as nat) < address_space.shared.pred().cores);
                        assert((row_core as int) < address_space.parts.members@.len());
                        // The core's record has no entry of this number: an entry would name a capability it has joined, which would be this one.
                        if self.parts.memberships@@.contains_key(address_space.capability.number) {
                            let other = SoftwareAddressSpaceCapability {
                                number: address_space.capability.number,
                                length: self.parts.memberships@@[address_space.capability.number],
                                machine: Ghost(MachineIdentifier(self.number@.loc())),
                            };
                            assert(self.parts.known@.contains(other));
                            self.lemma_same_number_same_capability(&*address_space, other);
                        }
                    }
                    // A second core value with an index that already caches the address space is enrolled again.
                    // VERUS: the prover does not bound a vector's length by usize::MAX from its view, so the length is read, which bounds
                    // the cast of the index.
                    let rows = address_space.parts.members.len();
                    proof {
                        assert((row_core as usize) as int == row_core as int);
                    }
                    if address_space.parts.members[row_core as usize] {
                        return;
                    }
                    let ghost space_before = *address_space;
                    let shared = Arc::clone(&address_space.shared);
                    let (mut board, handle) = address_space.open_board(&shared);
                    let members = flags_with(&address_space.parts.members, row_core, true);
                    let cleared = numbers_with(
                        &address_space.parts.cleared,
                        row_core,
                        address_space.parts.changes,
                    );
                    let tracked name = address_space.name.borrow().duplicate();
                    proof {
                        self.lemma_known_of_machine();
                    }
                    let (place, _, _) = find_sorted(&self.parts.known, &found_capability);
                    let known = known_inserted(&self.parts.known, place, found_capability);
                    let added = Arc::clone(&address_space.shared);
                    let ghost added_board = added;
                    let boards = boards_inserted(&self.parts.boards, place, added);
                    CoreParts::commit_join(
                        &mut self.parts,
                        self.index,
                        &mut address_space.parts,
                        &mut board,
                        Tracked(address_space.joined_by.borrow_mut()),
                        row_core,
                        members,
                        cleared,
                        known,
                        boards,
                        Ghost(place as int),
                        Ghost(capability),
                        Ghost(added_board),
                        Tracked(name),
                        Ghost(memberships_of(address_space.tie@)),
                        Ghost(MachineIdentifier(self.number@.loc())),
                    );
                    handle.release_write(board);
                    if self.joins < u64::MAX {
                        self.joins = self.joins + 1;
                    }
                    proof {
                        assert(copies_of(self.parts.joined@).dom() =~= self.parts.joined@.dom());
                        let buffer = address_space.presumed_translation_lookaside_buffers();
                        assert forall|other: CoreIndex| #[trigger]
                            buffer.contains_key(other) && other
                                != row_core as nat implies buffer[other]
                            == space_before.presumed_translation_lookaside_buffers()[other] by {}
                        assert(buffer
                            =~= space_before.presumed_translation_lookaside_buffers().insert(
                            row_core as nat,
                            Set::empty(),
                        ));
                        assert(address_space.state() =~= space_before.state());
                    }
                }
            },
        }
    }

    /// Two capabilities of address spaces this core joined, with the same number as an address space of its machine, are that
    /// address space's.
    proof fn lemma_same_number_same_capability(
        tracked &self,
        tracked address_space: &SoftwareAddressSpace<V>,
        capability: SoftwareAddressSpaceCapability,
    )
        requires
            address_space.machine() == self.machine(),
            self.parts.joined@.contains_key(capability),
            capability.number == address_space.capability.number,
        ensures
            capability == address_space.capability(),
    {
        use_type_invariant(self);
        use_type_invariant(address_space);
        lemma_places_agree(self.number.borrow(), address_space.tie.borrow());
        let tracked row = self.parts.joined.borrow().tracked_borrow(capability);
        assert(joined_holds_copies(*row, capability, self.index as nat, self.parts.spaces@));
        let tracked mut name = row.name.duplicate();
        name.intersection_agrees(address_space.name.borrow());
    }

    proof fn lemma_entry_lends<B: VolatileBytes>(
        core: Self,
        address: u64,
        length: u64,
        access: Access,
        position: int,
        bytes: B,
    )
        requires
            core.is_well_formed(),
            0 <= position < core.parts.entries@.len(),
            core.parts.entries@[position].start_in_task <= address,
            shard_allows_access(
                core.parts.entries@[position].start,
                core.parts.entries@[position].shard@,
                (address - core.parts.entries@[position].start_in_task) as u64,
                length as nat,
                access,
            ),
            wcontainers_volatile_bytes::views_bytes_of(
                bytes,
                core.parts.entries@[position].shard@.backing,
                address - core.parts.entries@[position].start_in_task
                    - core.parts.entries@[position].start,
                length as int,
            ),
        ensures
            copy_lends_bytes(
                core.translation_lookaside_buffer(),
                core.memory_capabilities(),
                address,
                length,
                access,
                bytes,
            ),
    {
        let memory = core.memory_capabilities();
        let entry = core.parts.entries@[position];
        assert(entry_is_placed(entry, core.parts.memory_capabilities@, core.parts.joined@));
        assert(joined_holds_copies(
            core.parts.joined@[entry.capability@],
            entry.capability@,
            core.index as nat,
            core.parts.spaces@,
        ));
        assert(copy_is_justified(
            core.parts.joined@[entry.capability@],
            (entry.start, entry.shard@),
        ));
        assert(copy_allows_access(
            core.translation_lookaside_buffer(),
            memory,
            entry.start_in_task,
            entry.start,
            entry.shard@,
            address,
            length,
            access,
        ));
    }

    /// Today's one-address-space invalidate: takes the memory shards over the ranges out of this core's row, dropping its copies of them.
    fn invalidate_one(
        &mut self,
        address_space: &mut SoftwareAddressSpace<V>,
        ranges: &[AddressRange],
    )
        requires
            old(address_space).machine() == old(self).machine(),
            old(self).translation_lookaside_buffer().contains_key(old(address_space).capability()),
        ensures
            final(self).host == old(self).host,
            final(self).index() == old(self).index(),
            final(self).machine() == old(self).machine(),
            final(self).memory_capabilities() == old(self).memory_capabilities(),
            final(self).translation_lookaside_buffer().dom() == old(
                self,
            ).translation_lookaside_buffer().dom(),
            keeps_memory_shards_and_capability(*old(address_space), *final(address_space)),
            forgets_ranges(
                old(address_space).presumed_translation_lookaside_buffers(),
                final(address_space).presumed_translation_lookaside_buffers(),
                old(self).index(),
                ranges@,
            ),
            copies_over_ranges_are_newest(
                final(self).translation_lookaside_buffer().index(old(address_space).capability()),
                CapabilityTable::state(final(address_space)),
                ranges@,
            ),
            forall|capability: SoftwareAddressSpaceCapability| #[trigger]
                final(self).translation_lookaside_buffer().contains_key(capability)
                    ==> final(self).translation_lookaside_buffer()[capability].subset_of(
                    old(self).translation_lookaside_buffer()[capability],
                ),
    {
        proof {
            use_type_invariant(&*self);
            use_type_invariant(&*address_space);
        }
        let ghost capability = address_space.capability();
        let ghost before = *self;
        let ghost space_before = *address_space;
        proof {
            self.lemma_row_is_of(&*address_space);
            let tracked joined = self.parts.joined.borrow().tracked_borrow(capability);
            assert(joined_holds_copies(*joined, capability, self.index as nat, self.parts.spaces@));
            joined.member.agree(&address_space.parts.ghost_parts.borrow().members);
        }
        let row_core = self.index;
        let (full, cleared, cleared_list) = address_space.invalidate_plan(row_core, ranges);
        let kept = if full {
            Vec::new()
        } else {
            self.entries_outside(ranges)
        };
        {
            if self.drops < u64::MAX {
                self.drops = self.drops + 1;
            }
        }
        if self.row_updates < u64::MAX {
            self.row_updates = self.row_updates + 1;
        }
        let shared = Arc::clone(&address_space.shared);
        let (mut board, handle) = address_space.open_board(&shared);
        CoreParts::commit_invalidate(
            &mut self.parts,
            self.index,
            kept,
            &mut address_space.parts,
            &mut board,
            row_core,
            cleared,
            cleared_list,
            Ghost(capability),
            Ghost(ranges@),
            Ghost(full),
        );
        handle.release_write(board);
        proof {
            let buffer_before = space_before.presumed_translation_lookaside_buffers();
            let buffer_after = address_space.presumed_translation_lookaside_buffers();
            let core = self.index as nat;
            let row_before = buffer_before[core];
            let row_after = buffer_after[core];
            assert(buffer_after.dom() =~= buffer_before.dom());
            assert forall|other: CoreIndex| #[trigger]
                buffer_after.remove(core).contains_key(other) implies buffer_after.remove(
                core,
            )[other] == buffer_before.remove(core)[other] by {}
            assert(buffer_after.remove(core) =~= buffer_before.remove(core));
            assert forall|start: u64, shard: MemoryShard<V>| #[trigger]
                row_after.contains((start, shard)) implies exists|from: u64, whole: MemoryShard<V>|
             #[trigger]
                row_before.contains((from, whole)) && is_part_of(start, shard, from, whole) by {
                lemma_part_of_itself(start, shard);
                assert(row_before.contains((start, shard)));
            }
            assert forall|start: u64, shard: MemoryShard<V>| #[trigger]
                row_after.contains((start, shard)) implies shard_is_outside_ranges(
                start,
                shard,
                ranges@,
            ) by {}
            let copies = self.translation_lookaside_buffer()[capability];
            assert(copies == self.parts.joined@[capability].copies);
            assert forall|held: (u64, MemoryShard<V>)| #[trigger]
                copies.contains(held) implies shard_is_outside_ranges(held.0, held.1, ranges@) by {}
            assert(copies.filter(
                |copy: (u64, MemoryShard<V>)| !shard_is_outside_ranges(copy.0, copy.1, ranges@),
            ) =~= Set::empty());
            assert(copies_of(self.parts.joined@).dom() =~= copies_of(before.parts.joined@).dom());
            assert forall|other: SoftwareAddressSpaceCapability| #[trigger]
                self.translation_lookaside_buffer().contains_key(
                    other,
                ) implies self.translation_lookaside_buffer()[other].subset_of(
                before.translation_lookaside_buffer()[other],
            ) by {}
        }
    }

    /// Returns the copies this core holds that lie outside the ranges, of whichever address space; copies of other address spaces over the ranges' addresses go too.
    #[verifier::loop_isolation(false)]
    fn entries_outside(&self, ranges: &[AddressRange]) -> (kept: Vec<CachedShard<V>>)
        ensures
            forall|position: int|
                0 <= position < kept@.len() ==> {
                    &&& entry_is_placed(
                        #[trigger] kept@[position],
                        self.parts.memory_capabilities@,
                        self.parts.joined@,
                    )
                    &&& shard_is_outside_ranges(
                        kept@[position].start,
                        kept@[position].shard@,
                        ranges@,
                    )
                },
    {
        proof {
            use_type_invariant(self);
        }
        let mut kept: Vec<CachedShard<V>> = Vec::new();
        let mut position = 0;
        while position < self.parts.entries.len()
            invariant
                position <= self.parts.entries@.len(),
                forall|earlier: int|
                    0 <= earlier < kept@.len() ==> {
                        &&& entry_is_placed(
                            #[trigger] kept@[earlier],
                            self.parts.memory_capabilities@,
                            self.parts.joined@,
                        )
                        &&& shard_is_outside_ranges(
                            kept@[earlier].start,
                            kept@[earlier].shard@,
                            ranges@,
                        )
                    },
            decreases self.parts.entries@.len() - position,
        {
            let entry = &self.parts.entries[position];
            proof {
                entry.shard@.backing.lemma_bare_views_the_same_bytes();
            }
            let keep = outside::<V>(
                entry.start,
                entry.bare.backing.len(),
                ranges,
                Ghost(entry.shard@),
            );
            if keep {
                proof {
                    assert(entry_is_placed(
                        self.parts.entries@[position as int],
                        self.parts.memory_capabilities@,
                        self.parts.joined@,
                    ));
                }
                kept.push(
                    CachedShard {
                        start_in_task: entry.start_in_task,
                        start: entry.start,
                        bare: MemoryShard {
                            backing: entry.bare.backing,
                            permissions: entry.bare.permissions,
                        },
                        shard: Ghost(entry.shard@),
                        capability: Ghost(entry.capability@),
                    },
                );
            }
            position = position + 1;
        }
        kept
    }
}

impl<V: CachedView + 'static> MachineOwned for SoftwareLogicalCore<V> {
    closed spec fn machine(&self) -> MachineIdentifier {
        MachineIdentifier(self.number@.loc())
    }
}

impl<V: CachedView + 'static> LogicalCore<
    SoftwareMemory<V>,
    SoftwareMemoryCapabilityTable<V>,
> for SoftwareLogicalCore<V> {
    closed spec fn index(&self) -> CoreIndex {
        self.index as nat
    }

    proof fn lemma_index_is_unique(tracked &mut self, tracked other: &Self) {
        use_type_invariant(&*self);
        use_type_invariant(other);
        lemma_numbers_differ(
            self.number.borrow_mut(),
            other.number.borrow(),
            self.index as nat,
            other.index as nat,
        );
    }

    closed spec fn memory_capabilities(&self) -> SoftwareMemoryCapabilityTable<V> {
        self.parts.memory_capabilities@
    }

    closed spec fn translation_lookaside_buffer(&self) -> Map<
        SoftwareAddressSpaceCapability,
        Set<(u64, MemoryShard<V>)>,
    > {
        copies_of(self.parts.joined@)
    }

    proof fn lemma_presumed_translation_lookaside_buffer_covers_this_core(
        tracked &self,
        tracked address_space: &SoftwareAddressSpace<V>,
    ) {
        use_type_invariant(self);
        use_type_invariant(address_space);
        let core = self.index as nat;
        let capability = address_space.capability();
        let tracked space_ghost = address_space.parts.ghost_parts.borrow();
        // a row for this core holds the address space's entry in this core's record, so the core has joined it.
        if address_space.presumed_translation_lookaside_buffers().contains_key(core) {
            assert(space_ghost.members@.dom().contains(core));
            lemma_places_agree(self.number.borrow(), address_space.tie.borrow());
            assert(memberships_of(address_space.tie@).dom().contains(core));
            let tracked entry = address_space.joined_by.borrow().tracked_borrow(core);
            entry.agree(self.parts.memberships.borrow());
            let records = self.parts.memberships@@;
            assert(records.contains_key(address_space.capability.number));
            assert(self.parts.known@.contains(
                SoftwareAddressSpaceCapability {
                    number: address_space.capability.number,
                    length: records[address_space.capability.number],
                    machine: Ghost(MachineIdentifier(self.number@.loc())),
                },
            ));
            assert(self.parts.known@.contains(capability));
            assert(self.translation_lookaside_buffer().contains_key(capability));
        }
        if !self.translation_lookaside_buffer().contains_key(capability) {
            return;
        }
        self.lemma_row_is_of(address_space);
        let tracked joined = self.parts.joined.borrow().tracked_borrow(capability);
        assert(joined_holds_copies(*joined, capability, core, self.parts.spaces@));
        assert(board_of(*joined) == address_space.shared.pred());
        joined.member.agree(&space_ghost.members);
        assert(space_ghost.members@.dom().subset_of(
            core_indexes(address_space.shared.pred().cores),
        ));
        assert(core_indexes(address_space.shared.pred().cores).contains(core));
        assert(space_ghost.floors.contains_key(core));
        joined.part.agree(space_ghost.floors.tracked_borrow(core));
        joined.seen.agree(&space_ghost.history);
        let records = space_ghost.history@;
        let length = space_ghost.length@ as int;
        let floor = space_ghost.floors[core]@;
        let state = address_space.state();
        assert(state == records[length - 1].0);
        let row = address_space.presumed_translation_lookaside_buffers()[core];
        assert(row == row_of(address_space.parts, core));
        assert(row_covers(records, length, floor, row));
        let copies = joined.copies;
        assert(self.translation_lookaside_buffer()[capability] == copies);
        assert forall|start: u64, part: MemoryShard<V>| #[trigger]
            copies.contains((start, part)) implies exists|from: u64, shard: MemoryShard<V>|
         #[trigger]
            state.kv_pairs().union(row).contains((from, shard)) && is_part_of(
                start,
                part,
                from,
                shard,
            ) by {
            let held = (start, part);
            assert(copy_is_justified(*joined, held));
            let position = joined.positions[held];
            assert(joined.seen@.contains_key(position));
            assert(records.contains_key(position));
            assert(records[position] == joined.seen@[position]);
            assert(floor_is_placed(floor, space_ghost.length@));
            assert(0 <= floor(held));
            lemma_kv_pairs(records[position].0, start, part);
            lemma_kv_pairs(records[length - 1].0, start, part);
            if !records[length - 1].0.kv_pairs().contains(held) {
                lemma_taken_out_since(records, position, length, held);
                let step = choose|step: int|
                    position <= step < length - 1 && #[trigger] taken_out_at(records, step, held);
                assert(taken_out_at(records, step, held));
            }
            lemma_part_of_itself(start, part);
            assert(state.kv_pairs().union(row).contains(held));
        }
    }

    fn core_index(&self) -> (core_index: u64) {
        self.index
    }

    type RunError = RunError;

    fn run<Input, Output>(
        &mut self,
        input: Input,
        work: impl FnOnce(&mut Self, Input) -> Output,
    ) -> (ran: Result<Output, (RunError, Input)>) {
        // A software core runs wherever its caller's thread runs, so the work is called here.
        let output = work(self, input);
        let ran: Result<Output, (RunError, Input)> = Ok(output);
        proof {
            // VERUS: the existential in the clause is found only through a term of the returned value's output.
            let returned = ran->Ok_0;
            assert(exists|core: &mut Self|
                *core == *old(self) && *final(core) == *final(self) && #[trigger] work.ensures(
                    (core, input),
                    returned,
                ));
        }
        ran
    }

    closed spec fn allocation_log_sequence(&self) -> Seq<MemoryAllocationChange> {
        self.host.allocation_log_sequence()
    }

    proof fn borrow_allocation_log(tracked &self) -> (tracked log: &MemoryAllocationLog) {
        self.host.borrow_allocation_log()
    }

    fn allocate(&mut self, length: u64) -> (allocated: Result<V, AllocateError>) {
        proof {
            use_type_invariant(&*self);
        }
        let tracked token = fresh_token(self.machine(), length);
        match self.host.make(length, Ghost(token)) {
            Some(bytes) => Ok(V::from_bare(bytes, Tracked(token), BareBytesKey::new())),
            None => Err(AllocateError::OutOfMemory),
        }
    }

    fn deallocate(&mut self, view: V) {
        proof {
            use_type_invariant(&*self);
        }
        let (bytes, share) = view.into_bare(BareBytesKey::new());
        self.host.end(bytes, share);
    }

    fn set_memory_capabilities(
        &mut self,
        memory: &SoftwareMemoryCapabilityTable<V>,
        address_spaces: &mut [&mut SoftwareAddressSpace<V>],
    ) -> (missing: Vec<u64>) {
        proof {
            use_type_invariant(&*self);
        }
        // A switch back to a table the core found fully joined, with nothing handed, takes a constant number of steps.
        {
            if address_spaces.len() == 0 {
                let ghost copies_before = self.translation_lookaside_buffer();
                if self.switch_back(memory) {
                    proof {
                        assert(self.translation_lookaside_buffer() == copies_before);
                    }
                    return Vec::new();
                }
            }
        }
        let ghost before = address_spaces@;
        let ghost core_before = *self;
        let ghost original = core_before.translation_lookaside_buffer();
        let count = address_spaces.len();
        let mut position: usize = 0;
        while position < count
            invariant
                count <= address_spaces@.len(),
                address_spaces@.len() == before.len(),
                position <= count,
                self.index == core_before.index,
                self.number == core_before.number,
                self.host == core_before.host,
                self.parts.memory_capabilities == core_before.parts.memory_capabilities,
                memory.machine() == core_before.machine(),
                forall|index: int|
                    0 <= index < before.len() ==> (*#[trigger] before[index]).machine()
                        == core_before.machine(),
                forall|index: int|
                    0 <= index < before.len() ==> *final(#[trigger] address_spaces@[index])
                        == *final(before[index]),
                forall|index: int|
                    position <= index < before.len() ==> *#[trigger] address_spaces@[index]
                        == *before[index],
                forall|index: int|
                    0 <= index < position ==> joins_or_leaves::<
                        SoftwareMemory<V>,
                        SoftwareMemoryCapabilityTable<V>,
                    >(
                        *before[index],
                        *#[trigger] address_spaces@[index],
                        core_before.index(),
                        original,
                        self.translation_lookaside_buffer(),
                        *memory,
                    ),
                forall|capability: SoftwareAddressSpaceCapability| #[trigger]
                    self.translation_lookaside_buffer().contains_key(capability)
                        && !original.contains_key(capability) ==> {
                        &&& memory.state().values().contains(capability)
                        &&& self.translation_lookaside_buffer()[capability] == Set::<
                            (u64, MemoryShard<V>),
                        >::empty()
                        &&& exists|index: int|
                            0 <= index < position && #[trigger] (*before[index]).capability()
                                == capability && !(
                            *before[index]).presumed_translation_lookaside_buffers().contains_key(
                                core_before.index(),
                            ) && (*address_spaces@[index]).presumed_translation_lookaside_buffers()
                                == (*before[index]).presumed_translation_lookaside_buffers().insert(
                                core_before.index(),
                                Set::empty(),
                            )
                    },
                forall|capability: SoftwareAddressSpaceCapability| #[trigger]
                    original.contains_key(capability)
                        && !self.translation_lookaside_buffer().contains_key(capability) ==> {
                        &&& !memory.state().values().contains(capability)
                        &&& exists|index: int|
                            0 <= index < position && #[trigger] (*before[index]).capability()
                                == capability && (
                            *before[index]).presumed_translation_lookaside_buffers().contains_key(
                                core_before.index(),
                            ) && (*address_spaces@[index]).presumed_translation_lookaside_buffers()
                                == (*before[index]).presumed_translation_lookaside_buffers().remove(
                                core_before.index(),
                            )
                    },
                forall|capability: SoftwareAddressSpaceCapability| #[trigger]
                    self.translation_lookaside_buffer().contains_key(capability)
                        && original.contains_key(capability)
                        ==> self.translation_lookaside_buffer()[capability] == original[capability],
            decreases count - position,
        {
            let ghost copies_before = self.translation_lookaside_buffer();
            let ghost space_before = *address_spaces@[position as int];
            self.reconcile_one(&mut *address_spaces[position], memory);
            proof {
                let copies = self.translation_lookaside_buffer();
                let capability = space_before.capability();
                let held = memory.state().values().contains(capability);
                assert forall|index: int| 0 <= index < position implies joins_or_leaves::<
                    SoftwareMemory<V>,
                    SoftwareMemoryCapabilityTable<V>,
                >(
                    *before[index],
                    *#[trigger] address_spaces@[index],
                    core_before.index(),
                    original,
                    copies,
                    *memory,
                ) by {
                    let other = (*before[index]).capability();
                    if other == capability {
                    } else {
                        assert(copies.contains_key(other) == copies_before.contains_key(other));
                    }
                }
                assert(joins_or_leaves::<SoftwareMemory<V>, SoftwareMemoryCapabilityTable<V>>(
                    *before[position as int],
                    *address_spaces@[position as int],
                    core_before.index(),
                    original,
                    copies,
                    *memory,
                ));
                assert forall|other: SoftwareAddressSpaceCapability| #[trigger]
                    copies.contains_key(other) && !original.contains_key(other) implies {
                    &&& memory.state().values().contains(other)
                    &&& copies[other] == Set::<(u64, MemoryShard<V>)>::empty()
                    &&& exists|index: int|
                        0 <= index < position + 1 && #[trigger] (*before[index]).capability()
                            == other && !(
                        *before[index]).presumed_translation_lookaside_buffers().contains_key(
                            core_before.index(),
                        ) && (*address_spaces@[index]).presumed_translation_lookaside_buffers() == (
                        *before[index]).presumed_translation_lookaside_buffers().insert(
                            core_before.index(),
                            Set::empty(),
                        )
                } by {
                    if copies_before.contains_key(other) {
                        assert(copies_before.contains_key(other) && !original.contains_key(other));
                        let index = choose|index: int|
                            0 <= index < position && #[trigger] (*before[index]).capability()
                                == other && !(
                            *before[index]).presumed_translation_lookaside_buffers().contains_key(
                                core_before.index(),
                            ) && (*address_spaces@[index]).presumed_translation_lookaside_buffers()
                                == (*before[index]).presumed_translation_lookaside_buffers().insert(
                                core_before.index(),
                                Set::empty(),
                            );
                        assert(0 <= index < position + 1);
                    } else {
                        assert(other == capability);
                        assert((*before[position as int]).capability() == other);
                    }
                }
                assert forall|other: SoftwareAddressSpaceCapability| #[trigger]
                    original.contains_key(other) && !copies.contains_key(other) implies {
                    &&& !memory.state().values().contains(other)
                    &&& exists|index: int|
                        0 <= index < position + 1 && #[trigger] (*before[index]).capability()
                            == other && (
                        *before[index]).presumed_translation_lookaside_buffers().contains_key(
                            core_before.index(),
                        ) && (*address_spaces@[index]).presumed_translation_lookaside_buffers() == (
                        *before[index]).presumed_translation_lookaside_buffers().remove(
                            core_before.index(),
                        )
                } by {
                    if !copies_before.contains_key(other) {
                        let index = choose|index: int|
                            0 <= index < position && #[trigger] (*before[index]).capability()
                                == other && (
                            *before[index]).presumed_translation_lookaside_buffers().contains_key(
                                core_before.index(),
                            ) && (*address_spaces@[index]).presumed_translation_lookaside_buffers()
                                == (*before[index]).presumed_translation_lookaside_buffers().remove(
                                core_before.index(),
                            );
                        assert(0 <= index < position + 1);
                    } else {
                        assert(other == capability);
                        assert((*before[position as int]).capability() == other);
                    }
                }
            }
            position = position + 1;
        }
        proof {
            use_type_invariant(&*self);
        }
        let ghost after_loop = self.translation_lookaside_buffer();
        proof {
            use_type_invariant(&*self);
            self.lemma_known_of_machine();
        }
        let (missing, compared) = memory.starts_not_in_counted(&self.parts.known);
        let entries = memory.entry_count() as u64;
        proof {
            use_type_invariant(&*self);
        }
        self.compared = add_saturating(self.compared, compared);
        self.looked_at = add_saturating(self.looked_at, add_saturating(entries, count as u64));
        self.copied = add_saturating(self.copied, entries);
        let ghost complete = missing@.len() == 0;
        proof {
            use_type_invariant(&*self);
            assert(copies_of(self.parts.joined@).dom() =~= self.parts.joined@.dom());
            if complete {
                assert forall|start: u64| #[trigger]
                    memory.state().contains_key(
                        start,
                    ) implies self.translation_lookaside_buffer().contains_key(
                    memory.state().index(start),
                ) by {
                    assert(!missing@.contains(start));
                    assert(self.parts.known@.contains(memory.state().index(start)));
                }
            }
        }
        let is_complete = missing.len() == 0;
        let table = memory.copy();
        let previous = self.current.take();
        {
            let old_table = CoreParts::commit_load_keeping(
                &mut self.parts,
                self.index,
                Vec::new(),
                table,
                Ghost(*memory),
            );
            self.remember(previous, old_table, memory, is_complete);
        }
        proof {
            let copies = self.translation_lookaside_buffer();
            assert(copies_of(self.parts.joined@) == after_loop);
            assert(copies == after_loop);
            assert forall|capability: SoftwareAddressSpaceCapability| #[trigger]
                copies.contains_key(capability) != original.contains_key(capability) implies exists|
                index: int,
            |
                0 <= index < before.len() && #[trigger] (*before[index]).capability() == capability
                    && (*address_spaces@[index]).presumed_translation_lookaside_buffers() != (
                *before[index]).presumed_translation_lookaside_buffers() by {
                if copies.contains_key(capability) {
                    let index = choose|index: int|
                        0 <= index < count && #[trigger] (*before[index]).capability() == capability
                            && !(
                        *before[index]).presumed_translation_lookaside_buffers().contains_key(
                            core_before.index(),
                        ) && (*address_spaces@[index]).presumed_translation_lookaside_buffers() == (
                        *before[index]).presumed_translation_lookaside_buffers().insert(
                            core_before.index(),
                            Set::empty(),
                        );
                    assert((
                    *address_spaces@[index]).presumed_translation_lookaside_buffers().contains_key(
                        core_before.index(),
                    ));
                } else {
                    let index = choose|index: int|
                        0 <= index < count && #[trigger] (*before[index]).capability() == capability
                            && (
                        *before[index]).presumed_translation_lookaside_buffers().contains_key(
                            core_before.index(),
                        ) && (*address_spaces@[index]).presumed_translation_lookaside_buffers() == (
                        *before[index]).presumed_translation_lookaside_buffers().remove(
                            core_before.index(),
                        );
                    assert(!(
                    *address_spaces@[index]).presumed_translation_lookaside_buffers().contains_key(
                        core_before.index(),
                    ));
                }
            }
        }
        missing
    }

    type ReadOnlyBytes<'memory> = ReadWindow<'memory, V::Bare>;

    type WritableBytes<'memory> = Window<'memory, V::Bare>;

    fn borrow_for_read(&mut self, address: u64, length: u64, access: Access) -> (borrowed: Result<
        ReadWindow<'_, V::Bare>,
        BorrowForReadError,
    >) {
        match self.reach(address, length, &access) {
            None => { Err(BorrowForReadError::NotAllowed) },
            Some(position) => {
                proof {
                    use_type_invariant(&*self);
                }
                let entry = &self.parts.entries[position];
                proof {
                    assert(entry_is_placed(
                        self.parts.entries@[position as int],
                        self.parts.memory_capabilities@,
                        self.parts.joined@,
                    ));
                    lemma_bare_keeps_bytes(entry.shard@);
                }
                let bytes = ReadWindow::new(
                    entry.bare.backing,
                    address - entry.start_in_task - entry.start,
                    length,
                );
                proof {
                    Self::lemma_entry_lends(*self, address, length, access, position as int, bytes);
                }
                Ok(bytes)
            },
        }
    }

    fn borrow_for_write(&mut self, address: u64, length: u64) -> (borrowed: Result<
        Window<'_, V::Bare>,
        BorrowForWriteError,
    >) {
        match self.reach(address, length, &Access::Write) {
            None => Err(BorrowForWriteError::NotWritable),
            Some(position) => {
                proof {
                    use_type_invariant(&*self);
                }
                let entry = &self.parts.entries[position];
                proof {
                    assert(entry_is_placed(
                        self.parts.entries@[position as int],
                        self.parts.memory_capabilities@,
                        self.parts.joined@,
                    ));
                    lemma_bare_keeps_bytes(entry.shard@);
                }
                let bytes = Window::new(
                    entry.bare.backing,
                    address - entry.start_in_task - entry.start,
                    length,
                );
                proof {
                    Self::lemma_entry_lends(
                        *self,
                        address,
                        length,
                        Access::Write,
                        position as int,
                        bytes,
                    );
                }
                Ok(bytes)
            },
        }
    }

    // reconciler: verified in its own prover, so that the load's added well-formedness does not push this loop past the resource limit.
    #[verifier::spinoff_prover]
    fn invalidate_translation_lookaside_buffer(
        &mut self,
        address_spaces: &mut [AddressSpaceRanges<'_, SoftwareAddressSpace<V>>],
    ) {
        let ghost before = address_spaces@;
        let ghost core_before = *self;
        let count = address_spaces.len();
        let mut position: usize = 0;
        while position < count
            invariant
                count <= address_spaces@.len(),
                address_spaces@.len() == before.len(),
                position <= count,
                before.len() == 0 ==> *self == core_before,
                self.index() == core_before.index(),
                self.machine() == core_before.machine(),
                self.host == core_before.host,
                self.memory_capabilities() == core_before.memory_capabilities(),
                self.translation_lookaside_buffer().dom()
                    == core_before.translation_lookaside_buffer().dom(),
                forall|index: int|
                    0 <= index < before.len()
                        ==> core_before.translation_lookaside_buffer().contains_key(
                        (*#[trigger] before[index].address_space).capability(),
                    ),
                forall|index: int|
                    0 <= index < before.len() ==> (
                    *#[trigger] before[index].address_space).machine() == core_before.machine(),
                forall|index: int|
                    0 <= index < before.len() ==> (#[trigger] address_spaces@[index]).ranges
                        == before[index].ranges,
                forall|index: int|
                    0 <= index < before.len()
                        ==> *final(#[trigger] address_spaces@[index].address_space)
                        == *final(before[index].address_space),
                forall|index: int|
                    position <= index < before.len() ==> *(
                    #[trigger] address_spaces@[index]).address_space
                        == *before[index].address_space,
                forall|index: int|
                    0 <= index < position ==> {
                        let done = #[trigger] address_spaces@[index];
                        &&& keeps_memory_shards_and_capability(
                            *before[index].address_space,
                            *done.address_space,
                        )
                        &&& forgets_ranges(
                            before[index].address_space.presumed_translation_lookaside_buffers(),
                            done.address_space.presumed_translation_lookaside_buffers(),
                            core_before.index(),
                            before[index].ranges@,
                        )
                        &&& copies_over_ranges_are_newest(
                            self.translation_lookaside_buffer().index(
                                before[index].address_space.capability(),
                            ),
                            CapabilityTable::state(&*done.address_space),
                            before[index].ranges@,
                        )
                    },
            decreases count - position,
        {
            let ghost copies_before = self.translation_lookaside_buffer();
            let ranges = address_spaces[position].ranges;
            self.invalidate_one(&mut *address_spaces[position].address_space, ranges);
            proof {
                let copies = self.translation_lookaside_buffer();
                assert forall|index: int|
                    0 <= index < position implies copies_over_ranges_are_newest(
                    copies.index(before[index].address_space.capability()),
                    CapabilityTable::state(&*(#[trigger] address_spaces@[index]).address_space),
                    before[index].ranges@,
                ) by {
                    let capability = before[index].address_space.capability();
                    let state = CapabilityTable::state(&*address_spaces@[index].address_space);
                    let ranges = before[index].ranges@;
                    assert(copies_over_ranges_are_newest(
                        copies_before.index(capability),
                        state,
                        ranges,
                    ));
                    assert forall|start: u64, part: MemoryShard<V>| #[trigger]
                        copies.index(capability).contains(
                            (start, part),
                        ) implies shard_is_outside_ranges(start, part, ranges) || exists|
                        from: u64,
                        shard: MemoryShard<V>,
                    | #[trigger]
                        state.kv_pairs().contains((from, shard)) && is_part_of(
                            start,
                            part,
                            from,
                            shard,
                        ) by {
                        if !shard_is_outside_ranges(start, part, ranges) {
                            assert(copies_before.index(capability).filter(
                                |copy: (u64, MemoryShard<V>)|
                                    !shard_is_outside_ranges(copy.0, copy.1, ranges),
                            ).contains((start, part)));
                        }
                    }
                }
            }
            position = position + 1;
        }
    }

    // The kind the core was made with, such as the identification its processor reports; the label promises nothing.
    type Kind = u64;

    fn kind(&self) -> Self::Kind {
        self.kind
    }
}

} // verus!
