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
use wcontainers_volatile_bytes::{SharedVolatileBytes, VolatileBytes, VolatileBytesMut};

use crate::entries::*;
use crate::numbers::*;
use crate::shared::*;
use crate::table::{
    clone_capability, SoftwareAddressSpaceCapability, SoftwareMemoryCapabilityTable,
};
use crate::window::Window;

verus! {

/// Whether some copy the core holds allows the access (the logical core's helper, moved here because no interface uses it any more).
pub open spec fn copies_allow_access<
    MemoryView: VolatileBytes,
    MemoryCapabilities: MemoryCapabilityTable<MemoryView>,
>(
    copies: TranslationLookasideBuffer<MemoryView, MemoryCapabilities>,
    memory_capabilities: MemoryCapabilities,
    address: u64,
    length: u64,
    access: Access,
) -> bool {
    exists|start_in_task: u64, start: u64, shard: wcontainers_memory_shard::MemoryShard<MemoryView>|
     #[trigger]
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
pub struct SoftwareAddressSpace<V: SharedVolatileBytes + Copy> {
    shared: Shared<V>,
    parts: SpaceParts<V>,
    length: u64,
    number: u64,
    // VERUS: a field that only proofs read is erased from plain builds, so its never-read warning is allowed.
    #[allow(dead_code)]
    name: Tracked<GhostPersistentPointsTo<u64, BoardPredicate>>,
    // VERUS: a field that only proofs read is erased from plain builds, so its never-read warning is allowed.
    #[allow(dead_code)]
    tie: Tracked<Resource<CoreNumbers>>,
}

impl<V: SharedVolatileBytes + Copy> SoftwareAddressSpace<V> {
    #[verifier::type_invariant]
    spec fn is_well_formed(self) -> bool {
        &&& parts_are_well_formed(self.parts, self.shared.pred())
        &&& self.length == self.shared.pred().covers
        &&& names_board(self.number, self.name@, self.tie@, self.shared.pred())
    }

    pub closed spec fn ghost_parts(self) -> SpaceGhost<V> {
        self.parts.ghost_parts@
    }

    pub closed spec fn predicate(self) -> BoardPredicate {
        self.shared.pred()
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
// one-machine: verified in its own prover; in the module's shared prover it failed once the address space gained its name (it
// verifies alone).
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

/// Says whether two sets of permissions are the same.
fn same_permissions(first: MemoryPermissions, second: MemoryPermissions) -> (same: bool)
    ensures
        same == (first == second),
{
    let data = match (first.data, second.data) {
        (DataPermission::None, DataPermission::None) => true,
        (DataPermission::Read, DataPermission::Read) => true,
        (DataPermission::ReadWrite, DataPermission::ReadWrite) => true,
        _ => false,
    };
    data && first.execute == second.execute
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

impl<V: SharedVolatileBytes + Copy> SoftwareAddressSpace<V> {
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

    /// Makes the shards the newest state, here and in the board, adds the taken shards to every caching core's row, and counts the change.
    fn apply_change(
        parts: &mut SpaceParts<V>,
        board: &mut Board<V>,
        shards: Vec<(u64, MemoryShard<V>)>,
        newest: Vec<(u64, MemoryShard<V>)>,
        last: AddressRange,
        Ghost(taken): Ghost<Set<(u64, MemoryShard<V>)>>,
        Ghost(predicate): Ghost<BoardPredicate>,
    )
        requires
            parts_are_well_formed(*old(parts), predicate),
            keys_unique(shards@),
            shards_are_disjoint(view_of(shards@)),
            memory_shards_lie_within(view_of(shards@), predicate.covers),
            newest@ == shards@,
            taken == newest_of(old(parts).ghost_parts@).kv_pairs().difference(
                view_of(shards@).kv_pairs(),
            ),
            forall|held: (u64, MemoryShard<V>)| #[trigger]
                taken.contains(held) ==> lies_in(held, last),
            board_is_well_formed(predicate, *old(board)),
            old(board).length@@ == old(parts).ghost_parts@.length@,
        ensures
            parts_are_well_formed(*final(parts), predicate),
            board_is_well_formed(predicate, *final(board)),
            final(parts).shards@ == shards@,
            final(parts).ghost_parts@.members == old(parts).ghost_parts@.members,
            newest_of(final(parts).ghost_parts@) == view_of(shards@),
            forall|core: nat| #[trigger]
                final(parts).ghost_parts@.members@.contains_key(core) ==> row_of(
                    *final(parts),
                    core,
                ) == row_of(*old(parts), core).union(taken),
        no_unwind
    {
        let ghost before = *parts;
        let ghost records = parts.ghost_parts@.history@;
        let ghost length = parts.ghost_parts@.length@ as int;
        let ghost state = view_of(shards@);
        parts.shards = shards;
        board.newest = newest;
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
    }

    /// Makes the shards the newest state and adds the shards the change took out to every caching core's row.
    fn change(&mut self, shards: Vec<(u64, MemoryShard<V>)>, taken: &Vec<(u64, MemoryShard<V>)>)
        requires
            keys_unique(shards@),
            shards_are_disjoint(view_of(shards@)),
            memory_shards_lie_within(view_of(shards@), old(self).shared.pred().covers),
            taken@.to_set() == old(self).state().kv_pairs().difference(view_of(shards@).kv_pairs()),
        ensures
            old(self).ensures_on_change(final(self)),
            final(self).state() == view_of(shards@),
            final(self).shared == old(self).shared,
            final(self).length == old(self).length,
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
        let last = if taken.len() == 1 {
            AddressRange { address: taken[0].0, length: taken[0].1.backing.len() }
        } else {
            AddressRange { address: 0, length: self.length }
        };
        proof {
            assert forall|held: (u64, MemoryShard<V>)| #[trigger]
                taken@.to_set().contains(held) implies lies_in(held, last) by {
                if taken@.len() == 1 {
                    assert(taken@.contains(held));
                    let index = choose|index: int|
                        0 <= index < taken@.len() && taken@[index] == held;
                    assert(index == 0);
                } else {
                    lemma_kv_pairs(before.state(), held.0, held.1);
                    assert(before.state().contains_key(held.0));
                }
            }
        }
        let newest = copy_shards(&shards);
        let shared = Arc::clone(&self.shared);
        let (mut board, handle) = self.open_board(&shared);
        let ghost predicate = self.shared.pred();
        Self::apply_change(
            &mut self.parts,
            &mut board,
            shards,
            newest,
            last,
            Ghost(taken@.to_set()),
            Ghost(predicate),
        );
        handle.release_write(board);
        proof {
            let buffer_before = before.presumed_translation_lookaside_buffers();
            let buffer_after = self.presumed_translation_lookaside_buffers();
            assert(buffer_after.dom() =~= buffer_before.dom());
            assert forall|core: CoreIndex| #[trigger]
                buffer_before.contains_key(core) implies buffer_after[core]
                == buffer_before[core].union(
                before.state().kv_pairs().difference(self.state().kv_pairs()),
            ) by {}
        }
    }

    /// A call that changed nothing keeps the buffer.
    proof fn lemma_unchanged_keeps_buffer(space: Self)
        ensures
            space.ensures_on_change(&space),
    {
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
        if start > self.length || length > self.length - start {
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
            // core-rename port: one conjunct stated first; without it this assertion fails once the core trait gains `Kind`, and in its own prover.
            assert(board.newest_record@.value().0 == view_of(board.newest@));
            assert(board_is_well_formed(predicate, *board));
        }
        Tracked(joined)
    }

    /// Gives core `core` its share of its floor and an empty row, unless that core already caches the address space.
    fn admit(&mut self, core: u64) -> (admitted: Option<Tracked<JoinedSpace<V>>>)
        requires
            (core as nat) < old(self).shared.pred().cores,
        ensures
            final(self).shared == old(self).shared,
            final(self).length == old(self).length,
            final(self).number == old(self).number,
            final(self).name == old(self).name,
            final(self).tie == old(self).tie,
            admitted matches Some(joined) ==> joined@.name.id() == old(self).name@.id()
                && joined@.name@ == old(self).name@@,
            final(self).state() == old(self).state(),
            admitted is Some == !old(self).presumed_translation_lookaside_buffers().contains_key(
                core as nat,
            ),
            admitted is Some ==> final(self).presumed_translation_lookaside_buffers() == old(
                self,
            ).presumed_translation_lookaside_buffers().insert(core as nat, Set::empty()),
            admitted is None ==> final(self).presumed_translation_lookaside_buffers() == old(
                self,
            ).presumed_translation_lookaside_buffers(),
            admitted matches Some(joined) ==> joined_is_well_formed(
                joined@,
                final(self).shared.pred(),
                core as nat,
            ),
    {
        proof {
            use_type_invariant(&*self);
        }
        let count = self.parts.members.len();
        proof {
            assert((core as int) < count);
        }
        // A second core value with an index that already caches the address space is enrolled again.
        if self.parts.members[core as usize] {
            return None;
        }
        let ghost before = *self;
        let shared = Arc::clone(&self.shared);
        let (mut board, handle) = self.open_board(&shared);
        let ghost predicate = self.shared.pred();
        let members = flags_with(&self.parts.members, core, true);
        let cleared = numbers_with(&self.parts.cleared, core, self.parts.changes);
        let tracked name = self.name.borrow().duplicate();
        let joined = Self::enroll(
            &mut self.parts,
            &mut board,
            core,
            members,
            cleared,
            Ghost(predicate),
            Tracked(name),
        );
        handle.release_write(board);
        proof {
            let buffer = self.presumed_translation_lookaside_buffers();
            assert forall|other: CoreIndex| #[trigger]
                buffer.contains_key(other) && other != core as nat implies buffer[other]
                == before.presumed_translation_lookaside_buffers()[other] by {}
            assert(buffer =~= before.presumed_translation_lookaside_buffers().insert(
                core as nat,
                Set::empty(),
            ));
        }
        Some(joined)
    }

    /// Takes a core's membership and share of its floor back, and drops its row.
    fn release(&mut self, core: u64, Tracked(joined): Tracked<JoinedSpace<V>>)
        requires
            (core as nat) < old(self).shared.pred().cores,
            joined_is_well_formed(joined, old(self).shared.pred(), core as nat),
        ensures
            final(self).shared == old(self).shared,
            final(self).length == old(self).length,
            final(self).number == old(self).number,
            final(self).name == old(self).name,
            final(self).tie == old(self).tie,
            final(self).state() == old(self).state(),
            final(self).presumed_translation_lookaside_buffers() == old(
                self,
            ).presumed_translation_lookaside_buffers().remove(core as nat),
    {
        proof {
            use_type_invariant(&*self);
        }
        let ghost before = *self;
        let members = flags_with(&self.parts.members, core, false);
        Self::unenroll(&mut self.parts, core, members, Tracked(joined), Ghost(self.shared.pred()));
        proof {
            let buffer = self.presumed_translation_lookaside_buffers();
            assert forall|other: CoreIndex| #[trigger]
                buffer.contains_key(other) implies buffer[other]
                == before.presumed_translation_lookaside_buffers()[other] by {}
            assert(buffer =~= before.presumed_translation_lookaside_buffers().remove(core as nat));
        }
    }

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
            assert(board_is_well_formed(predicate, *board));
        }
    }
}

impl<V: SharedVolatileBytes + Copy> SoftwareAddressSpace<V> {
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
                &&& Self::length_of(made.capability()) == length_covered
                &&& made.machine() == MachineIdentifier(old(numbers).machine())
            },
    {
        if !numbers.has_room() {
            return None;
        }
        Some(Self::make(numbers, length_covered))
    }

    /// Makes an empty address space that covers `length_covered` addresses, of a machine of its own that has no core.
    pub fn new_covering(length_covered: u64) -> (made: Self)
        ensures
            made.state() == Map::<u64, MemoryShard<V>>::empty(),
            made.presumed_translation_lookaside_buffers() == Map::<
                CoreIndex,
                Set<(u64, MemoryShard<V>)>,
            >::empty(),
            Self::length_of(made.capability()) == length_covered,
    {
        let (_no_cores, mut numbers) = SpaceNumbers::new_machine(u64::MIN);
        Self::make(&mut numbers, length_covered)
    }

    // one-machine: verified in its own prover, for the same reason as `lemma_floors_agree`.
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
            Self::length_of(made.capability()) == length_covered,
            made.machine() == MachineIdentifier(old(numbers).machine()),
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
            newest: Vec::new(),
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
        let made = SoftwareAddressSpace {
            shared,
            parts,
            length: length_covered,
            number,
            name,
            tie,
        };
        proof {
            assert(made.state() =~= Map::<u64, MemoryShard<V>>::empty());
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

impl<V: SharedVolatileBytes + Copy> CapabilityTable<
    u64,
    MemoryShard<V>,
    MemoryShard<V>,
    MemoryError,
    MemoryError,
    MemoryError,
    MemoryError,
> for SoftwareAddressSpace<V> {
    closed spec fn state(&self) -> Map<u64, MemoryShard<V>> {
        state_of(self.parts.ghost_parts@, self.length)
    }

    open spec fn type_requirements() -> bool {
        true
    }

    closed spec fn ensures_on_change(&self, after: &Self) -> bool {
        &&& after.shared == self.shared
        &&& after.length == self.length
        &&& after.number == self.number
        &&& after.name == self.name
        &&& after.tie == self.tie
        &&& keeps_presumed_translation_lookaside_buffers(
            state_of(self.parts.ghost_parts@, self.length),
            buffer_of(self.parts),
            state_of(after.parts.ghost_parts@, after.length),
            buffer_of(after.parts),
        )
    }

    fn new() -> (made: Result<Self, MemoryError>) {
        // An address space made alone covers every address a `u64` names below the last.
        let made = Self::new_covering(u64::MAX);
        Ok(made)
    }

    fn create(&mut self, identifier: u64, config: MemoryShard<V>) -> (created: Result<
        (),
        CreateError<MemoryError>,
    >) {
        proof {
            use_type_invariant(&*self);
            Self::lemma_unchanged_keeps_buffer(*self);
        }
        if self.find(identifier).is_some() {
            return Err(CreateError::IdentifierTaken);
        }
        let length = config.backing.len();
        if !self.fits(identifier, length) {
            return Err(CreateError::Failed(MemoryError::Overlap));
        }
        let ghost before = self.parts.shards@;
        let mut shards = copy_shards(&self.parts.shards);
        shards.push((identifier, config));
        let taken = Vec::new();
        proof {
            lemma_view_contains(before, identifier);
            lemma_push_keeps_unique(before, (identifier, config));
            lemma_view_push(before, (identifier, config));
            lemma_fits_beside(view_of(before), identifier, config, self.shared.pred().covers);
            lemma_insert_takes_nothing(view_of(before), identifier, config);
            assert(taken@.to_set() =~= Set::<(u64, MemoryShard<V>)>::empty());
        }
        self.change(shards, &taken);
        proof {
            assert(self.state().remove(identifier) =~= view_of(before));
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
                let ghost before = self.parts.shards@;
                let mut shards = copy_shards(&self.parts.shards);
                let (start, shard) = shards.remove(index);
                let mut taken = Vec::new();
                taken.push((start, shard));
                proof {
                    lemma_view_remove(before, index as int);
                    lemma_remove_keeps_placed(
                        view_of(before),
                        *identifier,
                        self.shared.pred().covers,
                    );
                    lemma_remove_takes_it(view_of(before), *identifier);
                    lemma_one_entry((start, shard));
                    assert(taken@ =~= seq![(start, shard)]);
                }
                self.change(shards, &taken);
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
        let shard = &self.parts.shards[index].1;
        let copy = MemoryShard { backing: shard.backing, permissions: shard.permissions };
        match self.create(new_identifier, copy) {
            Ok(()) => Ok(()),
            Err(CreateError::IdentifierTaken) => Err(DuplicateWithinError::IdentifierTaken),
            Err(CreateError::Failed(failure)) => Err(DuplicateWithinError::Failed(failure)),
        }
    }

    fn duplicate_from(
        &mut self,
        other: &mut Self,
        identifier: &u64,
        new_identifier: u64,
    ) -> (duplicated: Result<(), DuplicateFromError<MemoryError>>) {
        proof {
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
        let shard = &other.parts.shards[index].1;
        let copy = MemoryShard { backing: shard.backing, permissions: shard.permissions };
        match self.create(new_identifier, copy) {
            Ok(()) => Ok(()),
            Err(CreateError::IdentifierTaken) => Err(DuplicateFromError::IdentifierTaken),
            Err(CreateError::Failed(failure)) => Err(DuplicateFromError::Failed(failure)),
        }
    }
}

impl<V: SharedVolatileBytes + Copy> MachineOwned for SoftwareAddressSpace<V> {
    closed spec fn machine(&self) -> MachineIdentifier {
        MachineIdentifier(self.tie@.loc())
    }
}

impl<V: SharedVolatileBytes + Copy> AddressSpace<V> for SoftwareAddressSpace<V> {
    type AddressSpaceCapability = SoftwareAddressSpaceCapability;

    open spec fn length_of(capability: SoftwareAddressSpaceCapability) -> u64 {
        capability.length
    }

    closed spec fn capability(&self) -> SoftwareAddressSpaceCapability {
        SoftwareAddressSpaceCapability { number: self.number, length: self.length }
    }

    closed spec fn presumed_translation_lookaside_buffers(&self) -> Map<
        CoreIndex,
        Set<(u64, MemoryShard<V>)>,
    > {
        buffer_of(self.parts)
    }

    proof fn lemma_ensures_on_change(&self, after: &Self) {
    }

    proof fn lemma_always_true(&self) {
    }

    proof fn lemma_capability_describes_itself(
        config: SoftwareAddressSpaceCapability,
        capability: SoftwareAddressSpaceCapability,
    ) {
    }

    fn make_capability(&self) -> (capability: SoftwareAddressSpaceCapability) {
        SoftwareAddressSpaceCapability { number: self.number, length: self.length }
    }

    fn len(&self) -> (length: u64) {
        self.length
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
        SetPermissionsError,
    >) {
        proof {
            use_type_invariant(&*self);
            Self::lemma_unchanged_keeps_buffer(*self);
        }
        let found = self.find(*address);
        let index = match found {
            None => {
                return Err(SetPermissionsError::NothingHeld);
            },
            Some(index) => index,
        };
        let ghost before = self.state();
        let backing = self.parts.shards[index].1.backing;
        let index = match self.find(*address) {
            Some(index) => index,
            None => {
                proof {
                    assert(false);
                }
                return Err(SetPermissionsError::NothingHeld);
            },
        };
        proof {
            use_type_invariant(&*self);
            assert(self.state().remove(*address) =~= before.remove(*address));
            assert(self.state()[*address].backing == backing);
        }
        let current = self.parts.shards[index].1.permissions;
        let changed = MemoryShard { backing, permissions };
        let ghost shown = self.parts.shards@;
        let mut shards = copy_shards(&self.parts.shards);
        shards.set(index, (*address, changed));
        let mut taken = Vec::new();
        if !same_permissions(current, permissions) {
            taken.push((*address, MemoryShard { backing, permissions: current }));
        }
        proof {
            lemma_view_index(shown, index as int);
            lemma_view_update(shown, index as int, changed);
            lemma_same_backing_keeps_placed(
                view_of(shown),
                *address,
                changed,
                self.shared.pred().covers,
            );
            lemma_replace_takes_old(view_of(shown), *address, changed);
            lemma_one_entry((*address, MemoryShard { backing, permissions: current }));
            if taken@.len() == 0 {
                assert(taken@.to_set() =~= Set::<(u64, MemoryShard<V>)>::empty());
            } else {
                assert(taken@ =~= seq![(*address, MemoryShard { backing, permissions: current })]);
            }
        }
        self.change(shards, &taken);
        proof {
            assert(self.state().remove(*address) =~= before.remove(*address));
        }
        Ok(())
    }

    fn split(&mut self, address: &u64, offset: u64) -> (split: Result<(), SplitError>) {
        proof {
            use_type_invariant(&*self);
            Self::lemma_unchanged_keeps_buffer(*self);
        }
        let index = match self.find(*address) {
            None => {
                return Err(SplitError::NothingHeld);
            },
            Some(index) => index,
        };
        let shard = MemoryShard {
            backing: self.parts.shards[index].1.backing,
            permissions: self.parts.shards[index].1.permissions,
        };
        let length = shard.backing.len();
        if !(0 < offset && offset < length) {
            return Err(SplitError::OutsideShard);
        }
        let ghost before = self.state();
        proof {
            assert(before.contains_key(*address));
            assert(*address + length <= self.shared.pred().covers);
        }
        let mut whole = shard.backing;
        let first_view = whole.narrow(0, offset);
        let second_view = whole.narrow(offset, length - offset);
        let second_address = *address + offset;
        let first = MemoryShard { backing: first_view, permissions: shard.permissions };
        let second = MemoryShard { backing: second_view, permissions: shard.permissions };
        let ghost shown = self.parts.shards@;
        let mut shards = copy_shards(&self.parts.shards);
        shards.set(index, (*address, first));
        let mut taken = Vec::new();
        taken.push(
            (*address, MemoryShard { backing: shard.backing, permissions: shard.permissions }),
        );
        proof {
            lemma_view_index(shown, index as int);
            lemma_view_update(shown, index as int, first);
            assert(shards@ == shown.update(index as int, (*address, first)));
            let middle = before.insert(*address, first);
            assert(view_of(shards@) == middle);
            assert(!before.contains_key(second_address)) by {
                if before.contains_key(second_address) {
                    assert(second_address != *address);
                }
            }
            lemma_view_contains(shards@, second_address);
            assert(!middle.contains_key(second_address));
            lemma_push_keeps_unique(shards@, (second_address, second));
            lemma_view_push(shards@, (second_address, second));
            let after = middle.insert(second_address, second);
            assert forall|first_start: u64, second_start: u64|
                after.contains_key(first_start) && after.contains_key(second_start) && first_start
                    != second_start implies first_start + after.index(
                first_start,
            ).backing.spec_view_target().length <= second_start || second_start + after.index(
                second_start,
            ).backing.spec_view_target().length <= first_start by {
                if first_start != *address && first_start != second_address {
                    assert(before.contains_key(first_start));
                }
                if second_start != *address && second_start != second_address {
                    assert(before.contains_key(second_start));
                }
            }
            assert forall|other: u64| #[trigger] after.contains_key(other) implies other
                + after.index(other).backing.spec_view_target().length
                <= self.shared.pred().covers by {
                if other != *address && other != second_address {
                    assert(before.contains_key(other));
                }
            }
            assert(first != before[*address]);
            lemma_replace_takes_old(before, *address, first);
            lemma_insert_takes_nothing(middle, second_address, second);
            assert(before.kv_pairs().difference(after.kv_pairs()) =~= before.kv_pairs().difference(
                middle.kv_pairs(),
            )) by {
                assert forall|held: (u64, MemoryShard<V>)| #[trigger]
                    before.kv_pairs().difference(after.kv_pairs()).contains(held)
                        <==> before.kv_pairs().difference(middle.kv_pairs()).contains(held) by {
                    lemma_kv_pairs(before, held.0, held.1);
                    lemma_kv_pairs(middle, held.0, held.1);
                    lemma_kv_pairs(after, held.0, held.1);
                }
            }
            lemma_one_entry((*address, shard));
            assert(taken@ =~= seq![(*address, shard)]);
        }
        shards.push((second_address, second));
        self.change(shards, &taken);
        proof {
            assert(self.state().remove(*address).remove(second_address) =~= before.remove(
                *address,
            ));
        }
        Ok(())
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
pub struct CachedShard<V: VolatileBytes> {
    pub start_in_task: u64,
    pub start: u64,
    pub shard: MemoryShard<V>,
    pub capability: Ghost<SoftwareAddressSpaceCapability>,
}

/// A core's entries, the page table it reads through (and its own copy of it), and what it keeps for each address space it caches.
#[verifier::reject_recursive_types(V)]
pub struct CoreParts<V: SharedVolatileBytes + Copy> {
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
}

/// Whether an entry's address space starts where it says in the page table, and the entry is a copy the core holds.
pub open spec fn entry_is_placed<V: SharedVolatileBytes + Copy>(
    entry: CachedShard<V>,
    memory_capabilities: SoftwareMemoryCapabilityTable<V>,
    joined: Map<SoftwareAddressSpaceCapability, JoinedSpace<V>>,
) -> bool {
    &&& memory_capabilities.state().contains_key(entry.start_in_task)
    &&& memory_capabilities.state()[entry.start_in_task] == entry.capability@
    &&& joined.contains_key(entry.capability@)
    &&& joined[entry.capability@].copies.contains((entry.start, entry.shard))
}

pub open spec fn core_parts_are_well_formed<V: SharedVolatileBytes + Copy>(
    parts: CoreParts<V>,
    core: nat,
) -> bool {
    &&& parts.table.state() == parts.memory_capabilities@.state()
    &&& parts.known@.no_duplicates()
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
fn entries_with<V: VolatileBytes + Copy>(
    entries: &Vec<CachedShard<V>>,
    added: CachedShard<V>,
) -> (made: Vec<CachedShard<V>>)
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
                shard: MemoryShard {
                    backing: entry.shard.backing,
                    permissions: entry.shard.permissions,
                },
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

/// Copies the known capabilities, with one more at the end.
fn known_with(
    known: &Vec<SoftwareAddressSpaceCapability>,
    added: SoftwareAddressSpaceCapability,
) -> (made: Vec<SoftwareAddressSpaceCapability>)
    ensures
        made@ == known@.push(added),
{
    let mut made: Vec<SoftwareAddressSpaceCapability> = Vec::new();
    let mut index = 0;
    while index < known.len()
        invariant
            index <= known@.len(),
            made@ == known@.subrange(0, index as int),
        decreases known@.len() - index,
    {
        made.push(clone_capability(&known[index]));
        index = index + 1;
        proof {
            assert(made@ =~= known@.subrange(0, index as int));
        }
    }
    made.push(added);
    proof {
        assert(made@ =~= known@.push(added));
    }
    made
}

/// Copies the boards, with one more at the end.
fn boards_with<V: VolatileBytes>(boards: &Vec<Shared<V>>, added: Shared<V>) -> (made: Vec<
    Shared<V>,
>)
    ensures
        made@ == boards@.push(added),
{
    let mut made: Vec<Shared<V>> = Vec::new();
    let mut index = 0;
    while index < boards.len()
        invariant
            index <= boards@.len(),
            made@ == boards@.subrange(0, index as int),
        decreases boards@.len() - index,
    {
        made.push(Arc::clone(&boards[index]));
        index = index + 1;
        proof {
            assert(made@ =~= boards@.subrange(0, index as int));
        }
    }
    made.push(added);
    proof {
        assert(made@ =~= boards@.push(added));
    }
    made
}

/// Copies the boards without the one at `position`.
fn boards_without<V: VolatileBytes>(boards: &Vec<Shared<V>>, position: usize) -> (made: Vec<
    Shared<V>,
>)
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

#[verifier::reject_recursive_types(V)]
pub struct SoftwareLogicalCore<V: SharedVolatileBytes + Copy> {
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
}

impl<V: SharedVolatileBytes + Copy> CoreParts<V> {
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
                &&& (added.start, added.shard) == held
            }),
        ensures
            core_parts_are_well_formed(*final(parts), core as nat),
            final(parts).spaces == old(parts).spaces,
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
                        assert(old_joined.copies.contains((entry.start, entry.shard)));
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
        Ghost(capability): Ghost<SoftwareAddressSpaceCapability>,
        Ghost(board): Ghost<Shared<V>>,
        Tracked(joined): Tracked<JoinedSpace<V>>,
    )
        requires
            core_parts_are_well_formed(*old(parts), core as nat),
            known@ == old(parts).known@.push(capability),
            boards@ == old(parts).boards@.push(board),
            !old(parts).joined@.contains_key(capability),
            joined_is_well_formed(joined, board.pred(), core as nat),
            joined.name.id() == old(parts).spaces@,
            joined.name.key() == capability.number,
            joined.name.value() == board.pred(),
            capability.length == board.pred().covers,
        ensures
            core_parts_are_well_formed(*final(parts), core as nat),
            final(parts).spaces == old(parts).spaces,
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
            assert forall|position: int| 0 <= position < parts.known@.len() implies (
            #[trigger] parts.boards@[position]).pred() == board_of(
                parts.joined@[parts.known@[position]],
            ) by {
                if position < before.known@.len() {
                    assert(before.boards@[position] == parts.boards@[position]);
                    assert(before.known@[position] == parts.known@[position]);
                    assert(before.known@.contains(before.known@[position]));
                }
            }
            assert forall|other: SoftwareAddressSpaceCapability|
                parts.known@.contains(other) <==> parts.joined@.contains_key(other) by {
                if parts.known@.contains(other) && other != capability {
                    let position = choose|position: int|
                        0 <= position < parts.known@.len() && parts.known@[position] == other;
                    assert(before.known@[position] == other);
                }
                if before.known@.contains(other) {
                    let position = choose|position: int|
                        0 <= position < before.known@.len() && before.known@[position] == other;
                    assert(parts.known@[position] == other);
                }
                if other == capability {
                    assert(parts.known@[parts.known@.len() - 1] == other);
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

    /// Points the core at a task's table, keeping its own copy of it, and drops its entries, without a step that can unwind.
    fn commit_load(
        parts: &mut CoreParts<V>,
        core: u64,
        entries: Vec<CachedShard<V>>,
        table: SoftwareMemoryCapabilityTable<V>,
        Ghost(memory): Ghost<SoftwareMemoryCapabilityTable<V>>,
    )
        requires
            core_parts_are_well_formed(*old(parts), core as nat),
            entries@.len() == 0,
            table.state() == memory.state(),
        ensures
            core_parts_are_well_formed(*final(parts), core as nat),
            final(parts).spaces == old(parts).spaces,
            final(parts).memory_capabilities@ == memory,
            final(parts).joined == old(parts).joined,
        no_unwind
    {
        parts.entries = entries;
        parts.table = table;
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
                        entries@[position].shard,
                        ranges,
                    )
                },
        ensures
            core_parts_are_well_formed(*final(parts), core as nat),
            final(parts).spaces == old(parts).spaces,
            final(parts).memory_capabilities == old(parts).memory_capabilities,
            copies_of(final(parts).joined@) == copies_of(old(parts).joined@).insert(
                capability,
                kept_after_invalidate(old(parts).joined@[capability].copies, ranges, full),
            ),
            parts_are_well_formed(*final(space_parts), board_of(old(parts).joined@[capability])),
            board_is_well_formed(board_of(old(parts).joined@[capability]), *final(board)),
            final(space_parts).shards == old(space_parts).shards,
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

impl<V: SharedVolatileBytes + Copy + 'static> SoftwareLogicalCore<V> {
    #[verifier::type_invariant]
    spec fn is_well_formed(self) -> bool {
        &&& (self.index as nat) < cores_of(self.number@)
        &&& holds_number(self.number@, self.index as nat)
        &&& self.number@.value() is Owned
        &&& self.number@.value()->Owned_1 is Some
        &&& self.parts.spaces@ == spaces_of(self.number@)
        &&& core_parts_are_well_formed(self.parts, self.index as nat)
    }

    /// Makes the core with the index and kind, pointed at a task's table; the top level makes one per core of the machine.
    pub fn new(
        index: u64,
        kind: u64,
        memory: &SoftwareMemoryCapabilityTable<V>,
        Tracked(number): Tracked<Resource<CoreNumbers>>,
    ) -> (made: Self)
        requires
            holds_number(number, index as nat),
            number.value() is Owned,
            number.value()->Owned_1 is Some,
        ensures
            made.index() == index,
            made.kind_value() == kind,
            made.machine() == MachineIdentifier(number.loc()),
            made.memory_capabilities() == *memory,
            made.translation_lookaside_buffer() == Map::<
                SoftwareAddressSpaceCapability,
                Set<(u64, MemoryShard<V>)>,
            >::empty(),
    {
        proof {
            lemma_number_lies_below_cores(&number, index as nat);
        }
        let made = SoftwareLogicalCore {
            index,
            kind,
            number: Tracked(number),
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

    /// Makes a machine with one core of each kind given, in order, each pointed at a task's table, and the numbers of its address spaces.
    pub fn new_machine(kinds: &[u64], memory: &SoftwareMemoryCapabilityTable<V>) -> (made: (
        Vec<Self>,
        SpaceNumbers,
    ))
        ensures
            made.0@.len() == kinds@.len(),
            made.1.core_count() == kinds@.len(),
            forall|index: int|
                0 <= index < kinds@.len() ==> (#[trigger] made.0@[index]).index() == index as nat
                    && made.0@[index].kind_value() == kinds@[index] && made.0@[index].machine()
                    == MachineIdentifier(made.1.machine()),
    {
        let cores = kinds.len() as u64;
        let (registry, numbers) = SpaceNumbers::new_machine(cores);
        let tracked mut registry = registry.get();
        let mut made: Vec<Self> = Vec::new();
        let mut index = u64::MIN;
        while index < cores
            invariant
                index <= cores,
                registry.loc() == numbers.machine(),
                registry.value() is Owned,
                registry.value()->Owned_1 is Some,
                forall|number: nat|
                    index <= number < cores ==> #[trigger] registry.value()->Owned_0.contains(
                        number,
                    ),
                cores == kinds@.len(),
                made@.len() == index,
                forall|earlier: int|
                    0 <= earlier < index ==> (#[trigger] made@[earlier]).index() == earlier as nat
                        && made@[earlier].kind_value() == kinds@[earlier]
                        && made@[earlier].machine() == MachineIdentifier(numbers.machine()),
            decreases cores - index,
        {
            let tracked number = take_number(&mut registry, index as nat);
            made.push(
                SoftwareLogicalCore::new(index, kinds[index as usize], memory, Tracked(number)),
            );
            index = index + 1;
        }
        (made, numbers)
    }

    /// Counts the accesses this core lent through an entry it already held, without a lock.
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
                    entry.shard,
                    (address - entry.start_in_task) as u64,
                    length as nat,
                    *access,
                )
            },
    {
        let mut position = 0;
        while position < self.parts.entries.len()
            invariant
                position <= self.parts.entries@.len(),
            decreases self.parts.entries@.len() - position,
        {
            let entry = &self.parts.entries[position];
            if entry.start_in_task <= address && allows(
                entry.start,
                &entry.shard,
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
                        entry.shard,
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
        while index < board.newest.len()
            invariant
                index <= board.newest@.len(),
                self.parts == before.parts,
                self.index == before.index,
            decreases board.newest@.len() - index,
        {
            let start = board.newest[index].0;
            if allows(start, &board.newest[index].1, offset, length, access) {
                let shard = MemoryShard {
                    backing: board.newest[index].1.backing,
                    permissions: board.newest[index].1.permissions,
                };
                let ghost held = (start, shard);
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
                    CachedShard { start_in_task, start, shard, capability: Ghost(*capability) },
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
                        entry.shard,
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
        ensures
            match found {
                Some(position) => position < self.parts.known@.len()
                    && self.parts.known@[position as int] == *capability,
                None => !self.parts.known@.contains(*capability),
            },
    {
        let mut position = 0;
        while position < self.parts.known.len()
            invariant
                position <= self.parts.known@.len(),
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
        ensures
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
        let found_capability = address_space.make_capability();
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
                    let joined = CoreParts::commit_stop(
                        &mut self.parts,
                        self.index,
                        Vec::new(),
                        known,
                        boards,
                        Ghost(position as int),
                        Ghost(capability),
                    );
                    proof {
                        assert(joined_holds_copies(
                            joined@,
                            capability,
                            self.index as nat,
                            self.parts.spaces@,
                        ));
                        assert(copies_of(self.parts.joined@) =~= copies_of(
                            before.parts.joined@,
                        ).remove(capability));
                    }
                    // The address space keeps the core's row after it stops caching.
                    address_space.release(self.index, joined);
                    if self.leaves < u64::MAX {
                        self.leaves = self.leaves + 1;
                    }
                    // The core stops caching under the next index, leaving its own row in place.

                }
            },
            None => {
                if joins_any {
                    let admitted = address_space.admit(self.index);
                    match admitted {
                        None => {},
                        Some(joined) => {
                            proof {
                                use_type_invariant(&*address_space);
                            }
                            let known = known_with(&self.parts.known, found_capability);
                            let board = Arc::clone(&address_space.shared);
                            let ghost added = board;
                            let boards = boards_with(&self.parts.boards, board);
                            CoreParts::commit_start(
                                &mut self.parts,
                                self.index,
                                known,
                                boards,
                                Ghost(capability),
                                Ghost(added),
                                joined,
                            );
                            if self.joins < u64::MAX {
                                self.joins = self.joins + 1;
                            }
                        },
                    }
                }
            },
        }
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
                core.parts.entries@[position].shard,
                (address - core.parts.entries@[position].start_in_task) as u64,
                length as nat,
                access,
            ),
            wcontainers_volatile_bytes::views_bytes_of(
                bytes,
                core.parts.entries@[position].shard.backing,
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
            (entry.start, entry.shard),
        ));
        assert(copy_allows_access(
            core.translation_lookaside_buffer(),
            memory,
            entry.start_in_task,
            entry.start,
            entry.shard,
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
                        kept@[position].shard,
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
                            kept@[earlier].shard,
                            ranges@,
                        )
                    },
            decreases self.parts.entries@.len() - position,
        {
            let entry = &self.parts.entries[position];
            let keep = outside::<V>(
                entry.start,
                entry.shard.backing.len(),
                ranges,
                Ghost(entry.shard),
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
                        shard: MemoryShard {
                            backing: entry.shard.backing,
                            permissions: entry.shard.permissions,
                        },
                        capability: Ghost(entry.capability@),
                    },
                );
            }
            position = position + 1;
        }
        kept
    }
}

impl<V: SharedVolatileBytes + Copy + 'static> MachineOwned for SoftwareLogicalCore<V> {
    closed spec fn machine(&self) -> MachineIdentifier {
        MachineIdentifier(self.number@.loc())
    }
}

impl<V: SharedVolatileBytes + Copy + 'static> LogicalCore<
    V,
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

    fn set_memory_capabilities(
        &mut self,
        memory: &SoftwareMemoryCapabilityTable<V>,
        address_spaces: &mut [&mut SoftwareAddressSpace<V>],
    ) -> (missing: Vec<u64>) {
        proof {
            use_type_invariant(&*self);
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
                self.parts.memory_capabilities == core_before.parts.memory_capabilities,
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
                        V,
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
                    V,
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
                assert(joins_or_leaves::<V, SoftwareMemoryCapabilityTable<V>>(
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
        let missing = memory.starts_not_in(&self.parts.known);
        let table = memory.copy();
        CoreParts::commit_load(&mut self.parts, self.index, Vec::new(), table, Ghost(*memory));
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

    type ReadOnlyBytes<'memory> = Window<V>;

    type WritableBytes<'memory> = Window<V>;

    fn borrow_for_read(&mut self, address: u64, length: u64, access: Access) -> (borrowed: Result<
        Window<V>,
        BorrowForReadError,
    >) {
        match self.reach(address, length, &access) {
            None => { Err(BorrowForReadError::NotAllowed) },
            Some(position) => {
                proof {
                    use_type_invariant(&*self);
                }
                let entry = &self.parts.entries[position];
                let bytes = Window::new(
                    entry.shard.backing,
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
        Window<V>,
        BorrowForWriteError,
    >) {
        match self.reach(address, length, &Access::Write) {
            None => Err(BorrowForWriteError::NotWritable),
            Some(position) => {
                proof {
                    use_type_invariant(&*self);
                }
                let entry = &self.parts.entries[position];
                let bytes = Window::new(
                    entry.shard.backing,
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
