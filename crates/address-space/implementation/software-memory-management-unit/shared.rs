//! What an address space shares with the cores that read it: the newest shards, a record of every state, and each core's floors.
use alloc::sync::Arc;
use alloc::vec::Vec;
use vstd::prelude::*;
use vstd::resource::Loc;
use vstd::resource::frac::FracGhost;
use vstd::resource::ghost_var::GhostVar;
use vstd::resource::map::GhostPersistentPointsTo;
use vstd::rwlock::{RwLock, RwLockPredicate};
use wcontainers_address_space::*;
use wcontainers_memory_shard::MemoryShard;
use wcontainers_volatile_bytes::VolatileBytes;

use crate::entries::*;

verus! {

broadcast use vstd::set_lib::range_set_properties;

/// How many cores the software machine has.
pub const CORES: u64 = 3;

/// How many addresses an address space made by `new` covers, from zero; `new_covering` makes one of another length.
pub const SPACE_LENGTH: u64 = 0x1_0000;

/// The indexes of the machine's cores.
pub open spec fn core_indexes() -> Set<nat> {
    Set::<nat>::range(0, CORES as nat)
}

/// A state of an address space, kept in its record with the places its board uses.
pub type Record<V> = (Map<u64, MemoryShard<V>>, BoardPredicate);

/// A core's floor: per shard, the first recorded state from which the core may hold a copy of it.
pub type Floor<V> = spec_fn((u64, MemoryShard<V>)) -> int;

/// The key of the record under which the board's places are kept; states are kept under their positions from zero.
pub open spec fn board_key() -> int {
    -1
}

/// The share of a core's floor that the address space holds.
pub open spec fn space_part() -> real {
    (1 as real) / (4 as real)
}

/// The share of a core's floor that the board holds.
pub open spec fn board_part() -> real {
    (1 as real) / (4 as real)
}

/// The share of a core's floor that the core holds while it caches the address space, or the address space before.
pub open spec fn core_part() -> real {
    (1 as real) / (2 as real)
}

/// The places of an address space's ghost records, and how many addresses it covers.
pub ghost struct BoardPredicate {
    pub history: Loc,
    pub length: Loc,
    pub floors: Map<nat, Loc>,
    pub members: Loc,
    pub covers: u64,
}

/// The newest shards, and the board's shares of the record, the length and each core's floor.
#[verifier::reject_recursive_types(V)]
pub struct Board<V> {
    pub newest: Vec<(u64, MemoryShard<V>)>,
    pub newest_record: Tracked<GhostPersistentPointsTo<int, Record<V>>>,
    pub board_record: Tracked<GhostPersistentPointsTo<int, Record<V>>>,
    pub length: Tracked<GhostVar<nat>>,
    pub floors: Tracked<Map<nat, FracGhost<Floor<V>>>>,
}

pub open spec fn floors_are_placed(predicate: BoardPredicate) -> bool {
    predicate.floors.dom() == core_indexes()
}

/// Whether every value of a floor is a recorded position below `length`.
pub open spec fn floor_is_placed<V>(floor: Floor<V>, length: nat) -> bool {
    forall|held: (u64, MemoryShard<V>)| 0 <= #[trigger] floor(held) <= length - 1
}

pub open spec fn board_is_well_formed<V: VolatileBytes>(
    predicate: BoardPredicate,
    board: Board<V>,
) -> bool {
    let length = board.length@@;

    &&& floors_are_placed(predicate)
    &&& board.board_record@.id() == predicate.history
    &&& board.board_record@.key() == board_key()
    &&& board.board_record@.value().1 == predicate
    &&& board.newest_record@.id() == predicate.history
    &&& board.newest_record@.key() == length - 1
    &&& board.newest_record@.value().0 == view_of(board.newest@)
    &&& keys_unique(board.newest@)
    &&& memory_shards_lie_within(view_of(board.newest@), predicate.covers)
    &&& board.length@.id() == predicate.length
    &&& length >= 1
    &&& forall|core: nat|
        core < CORES ==> {
            &&& #[trigger] board.floors@.contains_key(core)
            &&& board.floors@[core].id() == predicate.floors[core]
            &&& board.floors@[core].frac() == board_part()
            &&& floor_is_placed(board.floors@[core]@, length)
        }
}

impl<V: VolatileBytes> RwLockPredicate<Board<V>> for BoardPredicate {
    open spec fn inv(self, board: Board<V>) -> bool {
        board_is_well_formed(self, board)
    }
}

/// The board behind its lock, shared by the address space and its capabilities.
pub type Shared<V> = Arc<RwLock<Board<V>, BoardPredicate>>;

pub proof fn lemma_parts_make_whole()
    ensures
        space_part() + board_part() + core_part() == 1 as real,
        (0 as real) < space_part(),
        (0 as real) < board_part(),
        (0 as real) < core_part(),
        core_part() < board_part() + core_part(),
{
}

/// Copies the shards one by one into a new vector.
pub fn copy_shards<V: VolatileBytes + Copy>(shards: &Vec<(u64, MemoryShard<V>)>) -> (copied: Vec<
    (u64, MemoryShard<V>),
>)
    ensures
        copied@ == shards@,
{
    let mut copied = Vec::new();
    let mut index = 0;
    while index < shards.len()
        invariant
            index <= shards@.len(),
            copied@ == shards@.subrange(0, index as int),
        decreases shards@.len() - index,
    {
        let shard = &shards[index].1;
        let entry = (
            shards[index].0,
            MemoryShard { backing: shard.backing, permissions: shard.permissions },
        );
        copied.push(entry);
        index = index + 1;
        proof {
            assert(copied@ =~= shards@.subrange(0, index as int));
        }
    }
    proof {
        assert(copied@ =~= shards@);
    }
    copied
}

/// The pairs of a map hold a key with a value exactly when the map does.
pub proof fn lemma_kv_pairs<V>(shards: Map<u64, MemoryShard<V>>, start: u64, shard: MemoryShard<V>)
    ensures
        shards.kv_pairs().contains((start, shard)) <==> shards.contains_key(start) && shards[start]
            == shard,
{
    broadcast use vstd::set::Set::lemma_map_contains;

    if shards.contains_key(start) && shards[start] == shard {
        assert(shards.dom().contains(start) && (start, shard) == (|k: u64| (k, shards[k]))(start));
    }
}

/// Whether the change from recorded position `position` to the next took the shard out.
pub open spec fn taken_out_at<V>(
    records: Map<int, Record<V>>,
    position: int,
    held: (u64, MemoryShard<V>),
) -> bool {
    records[position].0.kv_pairs().contains(held) && !records[position + 1].0.kv_pairs().contains(
        held,
    )
}

/// Whether a row holds every shard that a change took out at or after the core's floor of it.
pub open spec fn row_covers<V>(
    records: Map<int, Record<V>>,
    length: int,
    floor: Floor<V>,
    row: Set<(u64, MemoryShard<V>)>,
) -> bool {
    forall|position: int, held: (u64, MemoryShard<V>)|
        floor(held) <= position < length - 1 && #[trigger] taken_out_at(records, position, held)
            ==> row.contains(held)
}

/// A shard held at a recorded position but not in the newest state was taken out by some change from that position on.
pub proof fn lemma_taken_out_since<V>(
    records: Map<int, Record<V>>,
    position: int,
    length: int,
    held: (u64, MemoryShard<V>),
)
    requires
        position <= length - 1,
        records[position].0.kv_pairs().contains(held),
        !records[length - 1].0.kv_pairs().contains(held),
    ensures
        exists|step: int|
            position <= step < length - 1 && #[trigger] taken_out_at(records, step, held),
    decreases length - position,
{
    if position == length - 1 {
        assert(false);
    } else if !records[position + 1].0.kv_pairs().contains(held) {
        assert(taken_out_at(records, position, held));
    } else {
        lemma_taken_out_since(records, position + 1, length, held);
        let step = choose|step: int|
            position + 1 <= step < length - 1 && #[trigger] taken_out_at(records, step, held);
        assert(taken_out_at(records, step, held));
    }
}

/// A shard is part of itself.
pub proof fn lemma_part_of_itself<V: VolatileBytes>(start: u64, shard: MemoryShard<V>)
    ensures
        is_part_of(start, shard, start, shard),
{
}

/// A part of a part of a shard is part of that shard.
pub proof fn lemma_part_of_part<V: VolatileBytes>(
    start: u64,
    part: MemoryShard<V>,
    middle_start: u64,
    middle: MemoryShard<V>,
    from: u64,
    shard: MemoryShard<V>,
)
    requires
        is_part_of(start, part, middle_start, middle),
        is_part_of(middle_start, middle, from, shard),
    ensures
        is_part_of(start, part, from, shard),
{
}

/// A part of a shard outside the ranges lies outside them too.
pub proof fn lemma_part_of_outside_is_outside<V: VolatileBytes>(
    start: u64,
    part: MemoryShard<V>,
    from: u64,
    shard: MemoryShard<V>,
    ranges: Seq<AddressRange>,
)
    requires
        is_part_of(start, part, from, shard),
        shard_is_outside_ranges(from, shard, ranges),
    ensures
        shard_is_outside_ranges(start, part, ranges),
{
    assert forall|index: int, address: u64|
        #![trigger ranges[index], contains_address(start, part, address)]
        0 <= index < ranges.len() && contains_address(start, part, address) implies !(
    ranges[index].address <= address < ranges[index].address + ranges[index].length) by {
        assert(contains_address(from, shard, address));
    }
}

} // verus!
