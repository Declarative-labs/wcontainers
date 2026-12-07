//! The capability a task's table holds, and the task's table of capabilities under the addresses they start at.
use alloc::sync::Arc;
use alloc::vec::Vec;
use core::marker::PhantomData;
use vstd::prelude::*;
use wcontainers_address_space::*;
use wcontainers_capability_table::*;
use wcontainers_memory_capability_table::*;
use wcontainers_volatile_bytes::{SharedVolatileBytesMut, VolatileBytes};

use vstd::resource::algebra::ResourceAlgebra;
use vstd::resource::map::{GhostMapAuth, GhostPersistentPointsTo};
use vstd::resource::pcm::Resource;
use vstd::resource::Loc;
use vstd::tokens::InstanceId;
use wcontainers_machine_owned::{MachineIdentifier, MachineOwned};

use crate::entries::*;
use crate::machine::SoftwareAddressSpace;
use crate::numbers::*;
use crate::shared::*;

use crate::memory::SoftwareMemory;
use crate::view::CachedView;

verus! {

/// What a task's table holds: the address space's number in its machine, how many addresses it covers, and its machine.
pub struct SoftwareAddressSpaceCapability {
    pub number: u64,
    pub length: u64,
    pub machine: Ghost<MachineIdentifier>,
}

impl CapabilityConfig<SoftwareAddressSpaceCapability> for SoftwareAddressSpaceCapability {
    open spec fn describes(self, capability: SoftwareAddressSpaceCapability) -> bool {
        capability == self
    }
}

impl MachineOwned for SoftwareAddressSpaceCapability {
    open spec fn machine(&self) -> MachineIdentifier {
        self.machine@
    }
}

impl Clone for SoftwareAddressSpaceCapability {
    fn clone(&self) -> (cloned: SoftwareAddressSpaceCapability)
        ensures
            cloned == *self,
    {
        SoftwareAddressSpaceCapability {
            number: self.number,
            length: self.length,
            machine: self.machine,
        }
    }
}

impl wcontainers_address_space::AddressSpaceCapability for SoftwareAddressSpaceCapability {
    open spec fn length(&self) -> u64 {
        self.length
    }

    proof fn lemma_clone_is_equal() {
        assert forall|first: SoftwareAddressSpaceCapability, second: SoftwareAddressSpaceCapability|
         #[trigger]
            vstd::pervasive::cloned(first, second) implies first == second by {
            if vstd::pervasive::strictly_cloned(first, second) {
                assert(call_ensures(SoftwareAddressSpaceCapability::clone, (&first,), second));
            }
        }
    }

    fn len(&self) -> (length: u64) {
        self.length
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
    /// Two capabilities of one machine are one when they have the same number and length: two integer comparisons.
    fn eq(&self, other: &SoftwareAddressSpaceCapability) -> (same: bool) {
        self.number == other.number && self.length == other.length
    }
}

/// What `==` says to a caller that compares two capabilities of one machine.
pub proof fn lemma_eq_is_same()
    ensures
        forall|first: SoftwareAddressSpaceCapability, second: SoftwareAddressSpaceCapability|
            first.machine@ == second.machine@ ==> (
            #[trigger] vstd::std_specs::cmp::PartialEqSpec::eq_spec(&first, &second) <==> first
                == second),
{
}

/// Whether a capability comes before another, by number and then by length.
pub open spec fn capability_precedes(
    first: SoftwareAddressSpaceCapability,
    second: SoftwareAddressSpaceCapability,
) -> bool {
    first.number < second.number || (first.number == second.number && first.length < second.length)
}

/// Whether capabilities are in strictly increasing order, by number and then by length.
pub open spec fn capabilities_are_sorted(known: Seq<SoftwareAddressSpaceCapability>) -> bool {
    forall|first: int, second: int|
        0 <= first < second < known.len() ==> capability_precedes(
            #[trigger] known[first],
            #[trigger] known[second],
        )
}

/// Finds where a capability is, or would go, in sorted capabilities, whether it is there, and how many capability comparisons
/// that took.
pub fn find_sorted(
    known: &Vec<SoftwareAddressSpaceCapability>,
    capability: &SoftwareAddressSpaceCapability,
) -> (found: (usize, bool, u64))
    requires
        capabilities_are_sorted(known@),
        forall|at: int|
            0 <= at < known@.len() ==> (#[trigger] known@[at]).machine@ == capability.machine@,
    ensures
        found.0 <= known@.len(),
        found.1 <==> known@.contains(*capability),
        found.1 ==> found.0 < known@.len() && known@[found.0 as int] == *capability,
        !found.1 ==> forall|at: int|
            0 <= at < found.0 ==> capability_precedes(#[trigger] known@[at], *capability),
        !found.1 ==> forall|at: int|
            found.0 <= at < known@.len() ==> capability_precedes(
                *capability,
                #[trigger] known@[at],
            ),
{
    let mut low: usize = 0;
    let mut high: usize = known.len();
    let mut compared: u64 = 0;
    while low < high
        invariant
            low <= high <= known@.len(),
            capabilities_are_sorted(known@),
            forall|at: int|
                0 <= at < known@.len() ==> (#[trigger] known@[at]).machine@ == capability.machine@,
            forall|at: int|
                0 <= at < low ==> capability_precedes(#[trigger] known@[at], *capability),
            forall|at: int|
                high <= at < known@.len() ==> capability_precedes(
                    *capability,
                    #[trigger] known@[at],
                ),
        decreases high - low,
    {
        let middle = low + (high - low) / 2;
        let here = &known[middle];
        compared =
        if compared < u64::MAX {
            compared + 1
        } else {
            u64::MAX
        };
        if here.number == capability.number && here.length == capability.length {
            proof {
                assert(known@[middle as int] == *capability);
            }
            return (middle, true, compared);
        }
        compared =
        if compared < u64::MAX {
            compared + 1
        } else {
            u64::MAX
        };
        if here.number < capability.number || (here.number == capability.number && here.length
            < capability.length) {
            proof {
                assert forall|at: int| 0 <= at < middle + 1 implies capability_precedes(
                    #[trigger] known@[at],
                    *capability,
                ) by {
                    if at < middle {
                        assert(capability_precedes(known@[at], known@[middle as int]));
                    }
                }
            }
            low = middle + 1;
        } else {
            proof {
                assert forall|at: int| middle <= at < known@.len() implies capability_precedes(
                    *capability,
                    #[trigger] known@[at],
                ) by {
                    if at > middle {
                        assert(capability_precedes(known@[middle as int], known@[at]));
                    }
                }
            }
            high = middle;
        }
    }
    proof {
        if known@.contains(*capability) {
            let at = choose|at: int| 0 <= at < known@.len() && known@[at] == *capability;
            assert(capability_precedes(known@[at], *capability) || capability_precedes(
                *capability,
                known@[at],
            ));
        }
    }
    (low, false, compared)
}

pub fn clone_capability(capability: &SoftwareAddressSpaceCapability) -> (cloned:
    SoftwareAddressSpaceCapability)
    ensures
        cloned == *capability,
{
    capability.clone()
}

#[verifier::reject_recursive_types(V)]
pub struct SoftwareMemoryCapabilityTable<V: CachedView> {
    capabilities: Vec<(u64, SoftwareAddressSpaceCapability)>,
    // The kind of memory view the table's address spaces hold; the capabilities themselves are plain numbers.
    view: PhantomData<V>,
    // fast-switch-back: the table's number in its machine and its change count, with the proof-only tokens that tie them to its state.
    stamp: TableStamp,
}

/// A task's table's number among its machine's numbers, how many times it has changed, and the proof-only tokens that tie the two to
/// its state: a log of its state at each count, and its name in the machine's numbers, which names that log.
pub struct TableStamp {
    // Whether the number and the count name the state; false for a core's own copy, and after the count has run out.
    numbered: bool,
    number: u64,
    version: u64,
    // VERUS: a field that only proofs read is erased from plain builds, so its never-read warning is allowed.
    #[allow(dead_code)]
    log: Tracked<GhostMapAuth<u64, Map<u64, SoftwareAddressSpaceCapability>>>,
    // VERUS: a field that only proofs read is erased from plain builds, so its never-read warning is allowed.
    #[allow(dead_code)]
    current: Tracked<GhostPersistentPointsTo<u64, Map<u64, SoftwareAddressSpaceCapability>>>,
    // VERUS: a field that only proofs read is erased from plain builds, so its never-read warning is allowed.
    #[allow(dead_code)]
    name: Tracked<GhostPersistentPointsTo<u64, BoardPredicate>>,
    // VERUS: a field that only proofs read is erased from plain builds, so its never-read warning is allowed.
    #[allow(dead_code)]
    tie: Tracked<Resource<CoreNumbers>>,
}

/// Whether the stamp's name is in the numbers of the machine that `tie` is a part of, and, while numbered, the log the name names
/// holds the state under the count and nothing past it.
pub closed spec fn stamp_is_sound(
    stamp: TableStamp,
    state: Map<u64, SoftwareAddressSpaceCapability>,
) -> bool {
    &&& stamp.tie@.value() is Owned
    &&& stamp.tie@.value()->Owned_0 == Set::<nat>::empty()
    &&& stamp.tie@.value()->Owned_1 is Some
    &&& spaces_of(stamp.tie@) == stamp.name@.id()
    &&& stamp.name@.key() == stamp.number
    &&& stamp.numbered ==> {
        &&& stamp.name@.value().history == stamp.log@.id()
        &&& stamp.current@.id() == stamp.log@.id()
        &&& stamp.current@.key() == stamp.version
        &&& stamp.current@.value() == state
        &&& forall|version: u64| #[trigger]
            stamp.log@@.contains_key(version) ==> version <= stamp.version
    }
}

/// Makes a numbered stamp for an empty table, with the next number of the machine whose numbers `numbers` gives.
fn fresh_stamp(numbers: &mut SpaceNumbers) -> (made: TableStamp)
    requires
        old(numbers).next() < u64::MAX,
    ensures
        final(numbers).machine() == old(numbers).machine(),
        made.tie@.loc() == old(numbers).machine(),
        made.numbered,
        stamp_is_sound(made, Map::empty()),
{
    let tracked (mut log, _all) = GhostMapAuth::<
        u64,
        Map<u64, SoftwareAddressSpaceCapability>,
    >::new(Map::empty());
    let tracked current = log.insert(0, Map::empty()).persist();
    let ghost board = BoardPredicate {
        history: log.id(),
        length: log.id(),
        floors: Map::empty(),
        members: log.id(),
        covers: 0,
        cores: numbers.core_count(),
    };
    let (number, name, tie) = numbers.number(Ghost(board));
    TableStamp {
        numbered: true,
        number,
        version: 0,
        log: Tracked(log),
        current: Tracked(current),
        name,
        tie,
    }
}

/// Makes an unnumbered stamp for a copy of a table, in the same machine.
fn copy_stamp(
    stamp: &TableStamp,
    Ghost(state): Ghost<Map<u64, SoftwareAddressSpaceCapability>>,
) -> (made: TableStamp)
    requires
        stamp_is_sound(*stamp, state),
    ensures
        made.tie@.loc() == stamp.tie@.loc(),
        !made.numbered,
        stamp_is_sound(made, state),
{
    let tracked (log, _all) = GhostMapAuth::<u64, Map<u64, SoftwareAddressSpaceCapability>>::new(
        Map::empty(),
    );
    let tracked mut log = log;
    let tracked current = log.insert(0, state).persist();
    let tracked name = stamp.name.borrow().duplicate();
    proof {
        assert(CoreNumbers::op(stamp.tie@.value(), stamp.tie@.value()) =~= stamp.tie@.value());
    }
    let tracked tie = stamp.tie.borrow().duplicate_previous(stamp.tie@.value());
    TableStamp {
        numbered: false,
        number: stamp.number,
        version: 0,
        log: Tracked(log),
        current: Tracked(current),
        name: Tracked(name),
        tie: Tracked(tie),
    }
}

/// Puts the new capabilities in place and counts the change, recording the new state in the log under the new count; once the count
/// has run out the table stops being numbered.
fn commit_change(
    capabilities: &mut Vec<(u64, SoftwareAddressSpaceCapability)>,
    stamp: &mut TableStamp,
    new: Vec<(u64, SoftwareAddressSpaceCapability)>,
)
    requires
        stamp_is_sound(*old(stamp), view_of(old(capabilities)@)),
    ensures
        final(capabilities)@ == new@,
        final(stamp).tie == old(stamp).tie,
        stamp_is_sound(*final(stamp), view_of(new@)),
    no_unwind
{
    let mut new = new;
    core::mem::swap(capabilities, &mut new);
    if stamp.numbered && stamp.version < u64::MAX {
        stamp.version = stamp.version + 1;
        proof {
            let tracked mut current = stamp.log.borrow_mut().insert(
                stamp.version,
                view_of(capabilities@),
            ).persist();
            vstd::modes::tracked_swap(stamp.current.borrow_mut(), &mut current);
        }
    } else {
        stamp.numbered = false;
    }
}

/// Whether no two capabilities' address spaces span one address.
pub open spec fn placed(capabilities: Map<u64, SoftwareAddressSpaceCapability>) -> bool {
    forall|first: u64, second: u64|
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

/// Whether every capability is of the machine.
pub open spec fn capabilities_are_of(
    capabilities: Seq<(u64, SoftwareAddressSpaceCapability)>,
    machine: MachineIdentifier,
) -> bool {
    forall|index: int|
        0 <= index < capabilities.len() ==> (#[trigger] capabilities[index]).1.machine@ == machine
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

impl<V: CachedView> SoftwareMemoryCapabilityTable<V> {
    /// Copies the table, as a core keeps the task's table it reads through.
    pub fn copy(&self) -> (copied: Self)
        ensures
            copied.state() == self.state(),
            copied.table_machine() == self.table_machine(),
    {
        proof {
            use_type_invariant(self);
        }
        let stamp = copy_stamp(&self.stamp, Ghost(view_of(self.capabilities@)));
        SoftwareMemoryCapabilityTable {
            capabilities: copy_capabilities(&self.capabilities),
            view: PhantomData,
            stamp,
        }
    }

    #[verifier::type_invariant]
    spec fn is_placed(self) -> bool {
        &&& capabilities_are_placed(self.capabilities@)
        &&& capabilities_are_of(self.capabilities@, MachineIdentifier(self.table_machine()))
        &&& stamp_is_sound(self.stamp, view_of(self.capabilities@))
    }

    /// The machine whose numbers numbered this table.
    pub closed spec fn table_machine(&self) -> InstanceId {
        self.stamp.tie@.loc()
    }

    /// Whether the table's number and change count name its state.
    pub closed spec fn numbered(&self) -> bool {
        self.stamp.numbered
    }

    pub closed spec fn number(&self) -> u64 {
        self.stamp.number
    }

    pub closed spec fn version(&self) -> u64 {
        self.stamp.version
    }

    /// The place of the numbers the table's name is among.
    pub closed spec fn names_place(&self) -> Loc {
        self.stamp.name@.id()
    }

    /// A change keeps the table's machine.
    pub proof fn lemma_table_change_keeps_machine(&self, after: &Self)
        requires
            self.ensures_on_change(after),
        ensures
            after.table_machine() == self.table_machine(),
    {
    }

    /// Makes an empty table numbered by the machine whose numbers `numbers` gives, or none when the machine has no number left.
    pub fn new_on(numbers: &mut SpaceNumbers) -> (made: Option<Self>)
        ensures
            final(numbers).machine() == old(numbers).machine(),
            made matches Some(made) ==> made.state() == Map::<
                u64,
                SoftwareAddressSpaceCapability,
            >::empty() && made.table_machine() == old(numbers).machine(),
    {
        if !numbers.has_room() {
            return None;
        }
        let stamp = fresh_stamp(numbers);
        let made = SoftwareMemoryCapabilityTable {
            capabilities: Vec::new(),
            view: PhantomData,
            stamp,
        };
        proof {
            assert(view_of(made.capabilities@) =~= Map::<
                u64,
                SoftwareAddressSpaceCapability,
            >::empty());
        }
        Some(made)
    }

    /// Makes an empty table numbered by a machine of its own, which has no core; for the liars and the checks of placement alone.
    pub fn new_of_its_own() -> (made: Option<Self>)
        ensures
            made matches Some(made) ==> made.state() == Map::<
                u64,
                SoftwareAddressSpaceCapability,
            >::empty(),
    {
        let (_no_cores, mut numbers) = SpaceNumbers::new_machine(u64::MIN);
        Self::new_on(&mut numbers)
    }

    /// Reads the table's number and change count, when they name its state; one step.
    pub fn stamp(&self) -> (stamp: Option<(u64, u64)>)
        ensures
            match stamp {
                Some((number, version)) => self.numbered() && number == self.number() && version
                    == self.version(),
                None => !self.numbered(),
            },
    {
        if self.stamp.numbered {
            Some((self.stamp.number, self.stamp.version))
        } else {
            None
        }
    }

    /// Gives the proof-only tokens that tie the table's number and change count to its state now.
    pub proof fn tracked_mark(tracked &self) -> (tracked made: (
        GhostPersistentPointsTo<u64, BoardPredicate>,
        GhostPersistentPointsTo<u64, Map<u64, SoftwareAddressSpaceCapability>>,
    ))
        requires
            self.numbered(),
        ensures
            made.0.id() == self.names_place(),
            made.0.key() == self.number(),
            made.1.id() == made.0.value().history,
            made.1.key() == self.version(),
            made.1.value() == self.state(),
    {
        use_type_invariant(self);
        (self.stamp.name.borrow().duplicate(), self.stamp.current.borrow().duplicate())
    }

    /// The table's name is among the numbers of the machine whose registry part `tie` is.
    pub proof fn lemma_place_of_machine(tracked &self, tracked tie: &Resource<CoreNumbers>)
        requires
            tie.loc() == self.table_machine(),
            tie.value() is Owned,
            tie.value()->Owned_1 is Some,
        ensures
            self.names_place() == spaces_of(*tie),
    {
        use_type_invariant(self);
        lemma_places_agree(tie, self.stamp.tie.borrow());
    }

    /// Tokens for this table's number and change count, in its machine's numbers, name the state the table holds now.
    pub proof fn lemma_mark_names_state(
        tracked &self,
        tracked name: &GhostPersistentPointsTo<u64, BoardPredicate>,
        tracked entry: &GhostPersistentPointsTo<u64, Map<u64, SoftwareAddressSpaceCapability>>,
    )
        requires
            self.numbered(),
            name.id() == self.names_place(),
            name.key() == self.number(),
            entry.id() == name.value().history,
            entry.key() == self.version(),
        ensures
            entry.value() == self.state(),
    {
        use_type_invariant(self);
        let tracked mut own_name = name.duplicate();
        own_name.intersection_agrees(self.stamp.name.borrow());
        let tracked mut own_entry = entry.duplicate();
        own_entry.intersection_agrees(self.stamp.current.borrow());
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

impl<V: CachedView> SoftwareMemoryCapabilityTable<V> {
    /// Says whether the table holds the capability under some start.
    pub fn holds(&self, capability: &SoftwareAddressSpaceCapability) -> (held: bool)
        requires
            capability.machine() == self.machine(),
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
                capabilities_are_of(self.capabilities@, MachineIdentifier(self.table_machine())),
                capability.machine() == self.machine(),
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
    /// How many capabilities the table holds; for host tests that count the cost of a load.
    pub fn entry_count(&self) -> usize {
        self.capabilities.len()
    }

    /// Lists the starts whose capabilities are not among the sorted known ones.
    pub fn starts_not_in(&self, known: &Vec<SoftwareAddressSpaceCapability>) -> (missing: Vec<u64>)
        requires
            capabilities_are_sorted(known@),
            forall|at: int|
                0 <= at < known@.len() ==> (#[trigger] known@[at]).machine() == self.machine(),
        ensures
            forall|start: u64|
                #![trigger missing@.contains(start)]
                #![trigger self.state().contains_key(start)]
                missing@.contains(start) <==> self.state().contains_key(start) && !known@.contains(
                    self.state()[start],
                ),
    {
        self.starts_not_in_counted(known).0
    }

    /// Lists the starts whose capabilities are not among the sorted known ones, with how many capability comparisons that took.
    pub fn starts_not_in_counted(&self, known: &Vec<SoftwareAddressSpaceCapability>) -> (made: (
        Vec<u64>,
        u64,
    ))
        requires
            capabilities_are_sorted(known@),
            forall|at: int|
                0 <= at < known@.len() ==> (#[trigger] known@[at]).machine() == self.machine(),
        ensures
            forall|start: u64|
                #![trigger made.0@.contains(start)]
                #![trigger self.state().contains_key(start)]
                made.0@.contains(start) <==> self.state().contains_key(start) && !known@.contains(
                    self.state()[start],
                ),
    {
        proof {
            use_type_invariant(self);
            lemma_eq_is_same();
        }
        let mut missing: Vec<u64> = Vec::new();
        let mut compared: u64 = 0;
        let mut index = 0;
        while index < self.capabilities.len()
            invariant
                index <= self.capabilities@.len(),
                capabilities_are_placed(self.capabilities@),
                capabilities_are_of(self.capabilities@, MachineIdentifier(self.table_machine())),
                capabilities_are_sorted(known@),
                forall|at: int|
                    0 <= at < known@.len() ==> (#[trigger] known@[at]).machine() == self.machine(),
                forall|start: u64| #[trigger]
                    missing@.contains(start) <==> exists|earlier: int|
                        0 <= earlier < index && #[trigger] self.capabilities@[earlier].0 == start
                            && !known@.contains(self.capabilities@[earlier].1),
            decreases self.capabilities@.len() - index,
        {
            let (_, found, probes) = find_sorted(known, &self.capabilities[index].1);
            compared =
            if compared <= u64::MAX - probes {
                compared + probes
            } else {
                u64::MAX
            };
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
        (missing, compared)
    }
}

impl<V: CachedView> CapabilityTable<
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
        if capabilities_are_placed(self.capabilities@) && capabilities_are_of(
            self.capabilities@,
            MachineIdentifier(self.table_machine()),
        ) {
            view_of(self.capabilities@)
        } else {
            Map::empty()
        }
    }

    open spec fn type_requirements() -> bool {
        true
    }

    open spec fn create_requirements(
        &self,
        identifier: u64,
        config: SoftwareAddressSpaceCapability,
    ) -> bool {
        config.machine() == self.machine()
    }

    open spec fn duplicate_from_requirements(&self, other: &Self) -> bool {
        other.machine() == self.machine()
    }

    closed spec fn ensures_on_change(&self, after: &Self) -> bool {
        after.table_machine() == self.table_machine()
    }

    /// A duplicate is an exact copy, and the original stays as it was.
    open spec fn ensures_on_duplicate(
        capability: SoftwareAddressSpaceCapability,
        kept: SoftwareAddressSpaceCapability,
        copy: SoftwareAddressSpaceCapability,
    ) -> bool {
        kept == capability && copy == capability
    }

    open spec fn new_failure_is_applicable(failure: PlacementError) -> bool {
        failure is OutOfMemory
    }

    open spec fn create_failure_is_applicable(
        &self,
        identifier: u64,
        config: SoftwareAddressSpaceCapability,
        failure: PlacementError,
    ) -> bool {
        wcontainers_memory_capability_table::placement_failure_is_applicable(
            self.state(),
            identifier,
            config,
            failure,
        )
    }

    open spec fn duplicate_within_failure_is_applicable(
        &self,
        new_identifier: u64,
        capability: SoftwareAddressSpaceCapability,
        failure: PlacementError,
    ) -> bool {
        wcontainers_memory_capability_table::placement_failure_is_applicable(
            self.state(),
            new_identifier,
            capability,
            failure,
        )
    }

    open spec fn duplicate_from_failure_is_applicable(
        &self,
        new_identifier: u64,
        capability: SoftwareAddressSpaceCapability,
        failure: PlacementError,
    ) -> bool {
        wcontainers_memory_capability_table::placement_failure_is_applicable(
            self.state(),
            new_identifier,
            capability,
            failure,
        )
    }

    type Config = SoftwareMemory<V>;

    open spec fn ensures_on_new(&self, config: &SoftwareMemory<V>) -> bool {
        self.machine() == config.machine()
    }

    fn new(memory: &SoftwareMemory<V>) -> (made: Result<Self, PlacementError>) {
        let (mut numbers, handle) = memory.numbers().acquire_write();
        let made = Self::new_on(&mut numbers);
        handle.release_write(numbers);
        match made {
            Some(made) => Ok(made),
            None => Err(PlacementError::OutOfMemory),
        }
    }

    #[verifier::loop_isolation(false)]
    fn create(&mut self, identifier: u64, config: SoftwareAddressSpaceCapability) -> (created:
        Result<(), (CreateError<PlacementError>, SoftwareAddressSpaceCapability)>) {
        proof {
            use_type_invariant(&*self);
        }
        if self.find(identifier).is_some() {
            return Err((CreateError::IdentifierTaken, config));
        }
        let length = config.length;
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
                proof {
                    lemma_view_index(self.capabilities@, index as int);
                    lemma_view_contains(self.capabilities@, identifier);
                    let placed_after = self.state().insert(identifier, config);
                    assert(placed_after.contains_key(identifier) && placed_after.contains_key(start)
                        && identifier != start);
                }
                return Err((CreateError::Failed(PlacementError::Overlap), config));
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
        }
        let mut capabilities = copy_capabilities(&self.capabilities);
        capabilities.push((identifier, config));
        commit_change(&mut self.capabilities, &mut self.stamp, capabilities);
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
                    assert forall|first: u64, second: u64|
                        after.contains_key(first) && after.contains_key(second) && first
                            != second implies first + after[first].length <= second || second
                        + after[second].length <= first by {
                        assert(previous.contains_key(first));
                        assert(previous.contains_key(second));
                    }
                }
                commit_change(&mut self.capabilities, &mut self.stamp, capabilities);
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
        // made-on-a-machine liar: every duplicate is refused as an overlap, also one that fits.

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
                    assert(self.state() =~= before.insert(
                        *identifier,
                        self.state().index(*identifier),
                    ).insert(new_identifier, self.state().index(new_identifier)));
                }
                Ok(())
            },
            Err((CreateError::IdentifierTaken, _)) => Err(DuplicateWithinError::IdentifierTaken),
            // made-on-a-machine attack liar: an overlap is reported as no memory left.
            Err((CreateError::Failed(failure), _)) => Err(DuplicateWithinError::Failed(failure)),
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
                    assert(other.state() =~= other.state().insert(
                        *identifier,
                        other.state().index(*identifier),
                    ));
                }
                Ok(())
            },
            Err((CreateError::IdentifierTaken, _)) => Err(DuplicateFromError::IdentifierTaken),
            // made-on-a-machine liar: an overlap is reported as no memory left.
            Err((CreateError::Failed(failure), _)) => Err(DuplicateFromError::Failed(failure)),
        }
    }
}

impl<V: CachedView> MachineOwned for SoftwareMemoryCapabilityTable<V> {
    // fast-switch-back liar: the table claims a machine that no registry ties it to.
    open spec fn machine(&self) -> MachineIdentifier {
        MachineIdentifier(self.table_machine())
    }
}

impl<V: CachedView> MemoryCapabilityTable<SoftwareMemory<V>> for SoftwareMemoryCapabilityTable<V> {
    type AddressSpace = SoftwareAddressSpace<V>;

    proof fn lemma_ensures_on_change(&self, after: &Self) {
    }

    proof fn lemma_always_true(&self) {
        assert forall|start: u64| #[trigger]
            self.state().contains_key(start) implies self.state().index(start).machine()
            == self.machine() by {
            lemma_view_contains(self.capabilities@, start);
            let position = choose|position: int|
                0 <= position < self.capabilities@.len()
                    && #[trigger] self.capabilities@[position].0 == start;
            lemma_view_index(self.capabilities@, position);
        }
    }

    proof fn lemma_ensures_on_duplicate(
        capability: SoftwareAddressSpaceCapability,
        kept: SoftwareAddressSpaceCapability,
        copy: SoftwareAddressSpaceCapability,
    ) {
    }

    proof fn lemma_new_failure_is_applicable(failure: PlacementError) {
    }

    proof fn lemma_ensures_on_new(&self, memory: &SoftwareMemory<V>) {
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
                self.state().contains_key(
                    start,
                ) implies !wcontainers_memory_capability_table::spans_address(
                start,
                self.state().index(start),
                address,
            ) by {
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
