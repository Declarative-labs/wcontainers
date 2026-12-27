// The groups of waiting tasks: a logical core passes a whole group at once by its first task, and a group that lacks an access turn waits under the given task that has the turn, where no core walks past it.
use alloc::sync::Arc;
use vstd::prelude::*;
use wcontainers_address_space::AddressSpaceCapability as _;

use crate::cell_lists::*;
use crate::group_keys::*;
use crate::refused_cores::RefusedCores;
use crate::waiting::ChangeEnd;
use crate::*;

verus! {

/// A statement about the task of a cell.
pub(crate) type CellStatement = spec_fn(int) -> bool;

/// How many groups of the line a group passes at most to find where it goes by its ticket, before it goes to the end.
const MOST_EARLIER_GROUPS: u32 = u64::BITS;

/// How many groups a step looks at to find one that a task can join.
const MOST_GROUPS_TO_JOIN: u32 = 1 << u8::BITS;

impl<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
> Line<Memory, Tables, ProcessorState, Preempter> {
    /// Whether the cell's task needs the access turn with the index.
    pub(crate) open spec fn needs_turn(self, cell: int, turn: u64) -> bool {
        self.relevant_indices@[cell]@.contains(turn)
    }

    /// Whether each given task that has the access turn keeps each waiting task from running that needs it.
    pub(crate) open spec fn is_kept_away(self, turn: u64) -> bool {
        turn < self.turns@.len() && self.turns@[turn as int].is_kept_away()
    }

    /// Whether the given task of the entry keeps each waiting task from running that needs the access turn.
    pub(crate) open spec fn keeps_turn_away(self, entry: int, turn: u64) -> bool {
        &&& 0 <= entry < self.given_count
        &&& self.relevant_indices@[self.given_cells@[entry] as int]@.contains(turn)
        &&& self.is_kept_away(turn)
    }

    /// Whether the cell's given task keeps each waiting task from running that needs the access turn.
    pub(crate) open spec fn is_keeper(self, cell: int, turn: u64) -> bool {
        let entry = self.given_index@[cell] as int;
        &&& self.keeps_turn_away(entry, turn)
        &&& self.given_cells@[entry] == cell
    }

    /// Whether the cell's task has what the key says of an access turn.
    pub(crate) open spec fn has_turn_of_key(
        self,
        cell: int,
        key: GroupKey<AddressSpaceCapabilityOf<Memory, Tables>>,
    ) -> bool {
        key.turn matches Some(turn) ==> self.needs_turn(cell, turn)
    }

    /// Whether the cell's task has what the key says that all tasks of a group have in common.
    pub(crate) open spec fn has_key(
        self,
        cell: int,
        key: GroupKey<AddressSpaceCapabilityOf<Memory, Tables>>,
    ) -> bool {
        &&& self.has_turn_of_key(cell, key)
        &&& key.address_space matches Some(address_space) ==> self.changes@[cell].has_partial(
            address_space.capability,
        )
    }

    /// Whether the waiting task of the cell is in the line, behind its group's first task, or the first of a group under a given task.
    pub(crate) open spec fn is_well_placed(self, cell: int) -> bool {
        &&& self.keys@[cell] matches Some(key) ==> self.has_turn_of_key(cell, key)
        &&& self.waiting.place(cell).under matches Some(above) ==> if self.waiting.is_listed(
            above,
        ) {
            &&& self.cells@[cell] is Some
            &&& self.waiting.list(Some(cell)).len() == 0
            &&& self.keys@[above] matches Some(key) && self.has_key(cell, key)
        } else {
            self.keys@[cell] matches Some(key) && key.turn matches Some(turn) && self.is_keeper(
                above,
                turn,
            )
        }
    }

    /// Whether each waiting task is in one place, and what its group has in common is true of it.
    pub(crate) open spec fn has_consistent_groups(self) -> bool {
        &&& self.waiting.is_well_formed()
        &&& self.waiting.cell_count() == self.cells@.len()
        &&& self.keys@.len() == self.cells@.len()
        &&& self.tickets@.len() == self.cells@.len()
        &&& forall|cell: int|
            0 <= cell < self.cells@.len() ==> #[trigger] self.waiting.is_listed(cell) == (
            self.model().cells[cell] is Some)
        &&& forall|cell: int| #[trigger] self.waiting.is_listed(cell) ==> self.is_well_placed(cell)
        &&& forall|cell: int|
            0 <= cell < self.cells@.len() ==> ((#[trigger] self.keys@[cell]) matches Some(key)
                ==> key.is_of_machine(self.constant@.machine))
        &&& forall|cell: nat| #[trigger]
            self.tried_tasks@@.contains_key(cell) ==> self.waiting.place(cell as int).under is None
    }

    /// Whether the first groups of the line are the ones that they were.
    pub(crate) open spec fn keeps_first_groups(self, before: Self, end: int) -> bool {
        &&& end <= self.waiting.list(None).len()
        &&& end <= before.waiting.list(None).len()
        &&& forall|index: int|
            0 <= index < end ==> {
                let cell = #[trigger] before.waiting.list(None)[index];
                &&& self.waiting.list(None)[index] == cell
                &&& self.waiting.list(Some(cell)) == before.waiting.list(Some(cell))
            }
    }

    /// Whether the statement is true of each task of the group whose first task is in the cell.
    pub(crate) open spec fn is_true_of_group(self, statement: CellStatement, first: int) -> bool {
        &&& statement(first)
        &&& forall|index: int|
            0 <= index < self.waiting.list(Some(first)).len() ==> statement(
                #[trigger] self.waiting.list(Some(first))[index],
            )
    }

    /// Whether the statement is true of each task of the first groups of the line.
    #[verifier::opaque]
    pub(crate) open spec fn is_true_of_first_groups(
        self,
        statement: CellStatement,
        end: int,
    ) -> bool {
        forall|index: int|
            0 <= index < end ==> self.is_true_of_group(
                statement,
                #[trigger] self.waiting.list(None)[index],
            )
    }

    /// Shows that a statement that is true of the first groups of the line stays true of them.
    pub(crate) proof fn lemma_first_groups_stay(
        self,
        before: Self,
        statement: CellStatement,
        end: int,
    )
        requires
            self.keeps_first_groups(before, end),
            before.is_true_of_first_groups(statement, end),
        ensures
            self.is_true_of_first_groups(statement, end),
    {
        reveal(Line::is_true_of_first_groups);
        assert forall|index: int| 0 <= index < end implies self.is_true_of_group(
            statement,
            #[trigger] self.waiting.list(None)[index],
        ) by {
            let cell = before.waiting.list(None)[index];
            assert(before.is_true_of_group(statement, cell));
        }
    }

    /// Shows that the line is consistent when nothing but where its tasks wait and what their groups have in common changed.
    pub(crate) proof fn lemma_consistent_with_groups(self, before: Self)
        requires
            before.is_consistent(),
            self == (Line { waiting: self.waiting, keys: self.keys, ..before }),
            self.has_consistent_groups(),
        ensures
            self.is_consistent(),
            self.model() == before.model(),
    {
        assert(self.model() =~= before.model());
    }

    /// Shows that the groups are consistent after a step that kept where each task waits.
    pub(crate) proof fn lemma_groups_stay(self, before: Self)
        requires
            before.has_consistent_groups(),
            self.waiting.is_well_formed(),
            self.waiting.has_same_lists(before.waiting),
            self.keys@ == before.keys@,
            self.tickets@.len() == before.tickets@.len(),
            self.cells@.len() == before.cells@.len(),
            self.constant@ == before.constant@,
            forall|cell: int|
                0 <= cell < self.cells@.len() ==> (#[trigger] self.model().cells[cell] is Some) == (
                before.model().cells[cell] is Some),
            forall|cell: int| #[trigger]
                before.waiting.is_listed(cell) ==> {
                    &&& self.relevant_indices@[cell]@ == before.relevant_indices@[cell]@
                    &&& before.waiting.place(cell).under is Some && before.cells@[cell] is Some
                        ==> self.cells@[cell] is Some
                    &&& before.cells@[cell] is Some && self.cells@[cell] is Some ==> forall|
                        capability: AddressSpaceCapabilityOf<Memory, Tables>,
                    |
                        before.changes@[cell].has_partial(capability)
                            ==> #[trigger] self.changes@[cell].has_partial(capability)
                },
            forall|cell: int, turn: u64| #[trigger]
                before.is_keeper(cell, turn) && before.waiting.list(Some(cell)).len() > 0
                    ==> self.is_keeper(cell, turn),
            forall|cell: nat| #[trigger]
                self.tried_tasks@@.contains_key(cell) ==> before.waiting.place(
                    cell as int,
                ).under is None,
        ensures
            self.has_consistent_groups(),
    {
        assert forall|cell: int|
            0 <= cell < self.cells@.len() implies #[trigger] self.waiting.is_listed(cell) == (
        self.model().cells[cell] is Some) by {
            assert(before.waiting.is_listed(cell) == (before.model().cells[cell] is Some));
        }
        assert forall|cell: int| #[trigger]
            self.waiting.is_listed(cell) implies self.is_well_placed(cell) by {
            assert(before.waiting.is_listed(cell));
            assert(before.is_well_placed(cell));
            assert(before.waiting.is_list(before.waiting.place(cell).under));
            assert(before.waiting.is_list(Some(cell)));
            if self.waiting.place(cell).under is Some {
                let above = self.waiting.place(cell).under->0;
                assert(before.waiting.is_list(Some(above)));
                if !self.waiting.is_listed(above) {
                    let turn = before.keys@[cell]->0.turn->0;
                    assert(before.is_keeper(above, turn));
                }
            }
        }
        assert forall|cell: int| 0 <= cell < self.cells@.len() implies ((
        #[trigger] self.keys@[cell]) matches Some(key) ==> key.is_of_machine(
            self.constant@.machine,
        )) by {
            assert(before.keys@[cell] == self.keys@[cell]);
        }
    }

    /// Shows that the groups are consistent after a step that changed only what the line has of a cell whose task neither waits nor is given.
    pub(crate) proof fn lemma_groups_stay_without_cell(self, before: Self, cell: int)
        requires
            before.model().is_consistent(),
            before.has_consistent_groups(),
            before.model().cells[cell] is None,
            before.model().credits.contains_key(cell as nat) ==> before.credits@@.index(
                cell as nat,
            ).dequeued_position is None,
            self.waiting == before.waiting,
            self.keys@ == before.keys@,
            self.tickets@ == before.tickets@,
            self.cells@ == before.cells@,
            self.tried_tasks@ == before.tried_tasks@,
            self.constant@ == before.constant@,
            self.given_count == before.given_count,
            self.given_cells@ == before.given_cells@,
            self.turns@ == before.turns@,
            self.given_index@ == before.given_index@,
            forall|other: int|
                0 <= other < before.cells@.len() && other != cell
                    ==> #[trigger] self.relevant_indices@[other]@
                    == before.relevant_indices@[other]@,
            forall|other: int|
                0 <= other < before.cells@.len() && other != cell
                    ==> #[trigger] self.changes@[other] == before.changes@[other],
        ensures
            self.has_consistent_groups(),
    {
        assert(before.model().has_consistent_sizes());
        assert(before.model().has_consistent_given_tasks());
        assert forall|other: int, turn: u64| #[trigger]
            before.is_keeper(other, turn) && before.waiting.list(Some(other)).len()
                > 0 implies self.is_keeper(other, turn) by {
            assert(before.model().is_given_in_entry(before.given_index@[other] as int));
        }
        self.lemma_groups_stay(before);
    }

    /// Shows that the groups are consistent after an enqueue, whose task is a group of its own at the end of the line.
    pub(crate) proof fn lemma_groups_after_schedule(self, before: Self, cell: int)
        requires
            before.model().is_consistent(),
            before.has_consistent_groups(),
            before.has_consistent_tried_tasks(),
            0 <= cell < before.cells@.len(),
            before.model().cells[cell] is None,
            before.waiting.list(Some(cell)).len() == 0,
            self.waiting.is_well_formed(),
            self.waiting.differs_in(before.waiting, None),
            forall|other: int| #[trigger]
                self.waiting.is_listed(other) == (before.waiting.is_listed(other) || other == cell),
            forall|other: int| #[trigger]
                before.waiting.is_listed(other) ==> self.waiting.place(other)
                    == before.waiting.place(other),
            self.waiting.place(cell).under is None,
            self.keys@ == before.keys@.update(cell, None),
            self.tickets@.len() == before.tickets@.len(),
            self.cells@.len() == before.cells@.len(),
            self.cells@[cell] is Some,
            forall|other: int|
                0 <= other < before.cells@.len() && other != cell ==> #[trigger] self.cells@[other]
                    == before.cells@[other],
            forall|other: int|
                0 <= other < before.cells@.len() && other != cell
                    ==> #[trigger] self.changes@[other] == before.changes@[other],
            self.tried_tasks@ == before.tried_tasks@,
            self.constant@ == before.constant@,
            self.given_count == before.given_count,
            self.given_cells@ == before.given_cells@,
            self.turns@ == before.turns@,
            self.given_index@ == before.given_index@,
            self.relevant_indices@ == before.relevant_indices@,
        ensures
            self.has_consistent_groups(),
    {
        assert(!before.waiting.is_listed(cell));
        assert forall|other: int| 0 <= other < self.cells@.len() && other != cell implies (
        #[trigger] self.model().cells[other]) == before.model().cells[other] by {
            assert(self.cells@[other] == before.cells@[other]);
        }
        assert forall|other: int|
            0 <= other < self.cells@.len() implies #[trigger] self.waiting.is_listed(other) == (
        self.model().cells[other] is Some) by {
            assert(before.waiting.is_listed(other) == (before.model().cells[other] is Some));
        }
        assert forall|other: int| #[trigger]
            self.waiting.is_listed(other) implies self.is_well_placed(other) by {
            if other != cell {
                assert(before.waiting.is_listed(other));
                assert(before.is_well_placed(other));
                assert(self.model().cells[other] == before.model().cells[other]);
                assert(forall|turn: u64|
                    before.needs_turn(other, turn) == self.needs_turn(other, turn));
                if self.waiting.place(other).under is Some {
                    let above = self.waiting.place(other).under->0;
                    assert(before.waiting.is_list(Some(above)));
                    assert(self.waiting.is_list(Some(other)));
                    assert(self.waiting.list(Some(other)) == before.waiting.list(Some(other)));
                    assert(above != cell);
                    if before.waiting.is_listed(above) {
                        let key = before.keys@[above]->0;
                        assert(before.has_key(other, key) == self.has_key(other, key));
                    } else {
                        let turn = before.keys@[other]->0.turn->0;
                        assert(before.is_keeper(above, turn) == self.is_keeper(above, turn));
                    }
                }
            }
        }
        assert forall|other: int| 0 <= other < self.cells@.len() implies ((
        #[trigger] self.keys@[other]) matches Some(key) ==> key.is_of_machine(
            self.constant@.machine,
        )) by {
            assert(before.keys@[other] matches Some(key) ==> key.is_of_machine(
                self.constant@.machine,
            ));
        }
        assert forall|other: nat| #[trigger]
            self.tried_tasks@@.contains_key(other) implies self.waiting.place(
            other as int,
        ).under is None by {
            assert(before.tried_tasks@@.contains_key(other));
            assert(before.cells@[other as int] is None);
            assert(before.model().cells[other as int] is Some);
            assert(before.waiting.is_listed(other as int));
        }
    }

    /// Shows that the groups are consistent after a step that received the access turns of the given task of a cell, under which no group waited any more.
    pub(crate) proof fn lemma_groups_after_receive(self, before: Self, cell: int)
        requires
            before.model().is_consistent(),
            before.has_consistent_groups(),
            0 <= cell < before.cells@.len(),
            before.waiting.list(Some(cell)).len() == 0,
            before.is_entry_of(before.given_index@[cell] as int, cell),
            forall|entry: int, turn: u64| #[trigger]
                before.keeps_turn_away(entry, turn) && before.given_cells@[entry] != cell
                    ==> self.is_kept_away(turn),
            self.waiting == before.waiting,
            self.keys@ == before.keys@,
            self.tickets@ == before.tickets@,
            self.cells@ == before.cells@,
            self.changes@ == before.changes@,
            self.relevant_indices@ == before.relevant_indices@,
            self.tried_tasks@ == before.tried_tasks@,
            self.constant@ == before.constant@,
            ({
                let entry = before.given_index@[cell] as int;
                let last = before.given_count - 1;
                let moved = before.given_cells@[last];
                &&& self.given_count == last
                &&& self.given_cells@ == before.given_cells@.update(entry, moved)
                &&& self.given_index@ == before.given_index@.update(moved as int, entry as usize)
            }),
        ensures
            self.has_consistent_groups(),
    {
        assert(before.model().has_consistent_sizes());
        assert(before.model().has_consistent_given_tasks());
        let last = before.given_count - 1;
        assert(before.model().is_given_in_entry(last));
        let freed = before.given_index@[cell] as int;
        assert(before.model().is_given_in_entry(freed));
        assert forall|other: int, turn: u64| #[trigger]
            before.is_keeper(other, turn) && before.waiting.list(Some(other)).len()
                > 0 implies self.is_keeper(other, turn) by {
            let entry = before.given_index@[other] as int;
            assert(before.model().is_given_in_entry(entry));
            assert(other != cell);
            assert(entry != freed);
            assert(0 <= other < before.given_index@.len());
            if entry == last {
                assert(self.given_index@[other] == freed);
                assert(self.given_cells@[freed] == other);
            } else {
                assert(other != before.given_cells@[last]);
                assert(self.given_index@[other] == entry);
                assert(self.given_cells@[entry] == other);
            }
            assert(before.keeps_turn_away(entry, turn));
        }
        self.lemma_groups_stay(before);
    }

    /// Shows that the scheduler made the access turn with an index that a cell lists, and which one of the cell's turns it is.
    pub(crate) proof fn lemma_turn_with_index(self, cell: int, turn: u64)
        requires
            self.has_consistent_indices(),
            0 <= cell < self.cells_made,
            self.needs_turn(cell, turn),
        ensures
            turn < self.turns@.len(),
            self.made_turns@@.contains_key(turn as nat),
            self.credits@@.index(cell as nat).relevant_turns.contains(
                self.made_turns@@.index(turn as nat),
            ),
    {
        let indices = self.relevant_indices@[cell]@;
        assert(are_indices_of(
            indices,
            self.made_turns@@,
            self.credits@@.index(cell as nat).relevant_turns,
        ));
        let at = choose|at: int| 0 <= at < indices.len() && indices[at] == turn;
        assert(self.made_turns@@.contains_key(indices[at] as nat));
    }

    /// Whether the entry is that of a given task.
    pub(crate) open spec fn is_entry(self, entry: int) -> bool {
        0 <= entry < self.given_count
    }

    /// Whether a given task other than the cell's has the access turn with the index.
    pub(crate) open spec fn is_given_besides(self, turn: u64, cell: Option<usize>) -> bool {
        exists|entry: int| #[trigger]
            self.is_entry(entry) && Some(self.given_cells@[entry]) != cell && self.needs_turn(
                self.given_cells@[entry] as int,
                turn,
            )
    }

    /// Whether the entry is that of the cell's given task.
    pub(crate) open spec fn is_entry_of(self, entry: int, cell: int) -> bool {
        0 <= entry < self.given_count && self.given_cells@[entry] == cell
    }

    /// Shows that the groups are consistent after a dequeue of a task of the line that nobody waited behind.
    #[verifier::spinoff_prover]
    pub(crate) proof fn lemma_groups_after_dequeue(self, before: Self, cell: int)
        requires
            before.model().is_consistent(),
            before.has_consistent_groups(),
            before.has_consistent_tried_tasks(),
            before.waiting.is_listed(cell),
            before.cells@[cell] is Some,
            before.waiting.list(Some(cell)).len() == 0,
            self.waiting.is_well_formed(),
            self.waiting.differs_in(before.waiting, None),
            forall|other: int| #[trigger]
                self.waiting.is_listed(other) == (before.waiting.is_listed(other) && other != cell),
            forall|other: int| #[trigger]
                self.waiting.is_listed(other) ==> self.waiting.place(other).under
                    == before.waiting.place(other).under,
            self.keys@ == before.keys@,
            self.tickets@ == before.tickets@,
            self.cells@ == before.cells@.update(cell, None),
            self.changes@ == before.changes@,
            self.relevant_indices@ == before.relevant_indices@,
            self.tried_tasks@ == before.tried_tasks@,
            self.constant@ == before.constant@,
            before.given_count <= self.given_count,
            forall|entry: int|
                0 <= entry < before.given_count ==> #[trigger] self.given_cells@[entry]
                    == before.given_cells@[entry],
            forall|turn: u64| #[trigger] before.is_kept_away(turn) ==> self.is_kept_away(turn),
            forall|other: int|
                0 <= other < before.cells@.len() && other != cell
                    ==> #[trigger] self.given_index@[other] == before.given_index@[other],
        ensures
            self.has_consistent_groups(),
    {
        assert(before.waiting.is_list(before.waiting.place(cell).under));
        assert(!before.tried_tasks@@.contains_key(cell as nat));
        assert forall|other: int| 0 <= other < self.cells@.len() && other != cell implies (
        #[trigger] self.model().cells[other]) == before.model().cells[other] by {
            assert(self.cells@[other] == before.cells@[other]);
        }
        assert(self.model().cells[cell] is None);
        assert forall|other: int|
            0 <= other < self.cells@.len() implies #[trigger] self.waiting.is_listed(other) == (
        self.model().cells[other] is Some) by {
            assert(before.waiting.is_listed(other) == (before.model().cells[other] is Some));
        }
        assert forall|other: int| #[trigger]
            self.waiting.is_listed(other) implies self.is_well_placed(other) by {
            assert(before.waiting.is_listed(other));
            assert(before.is_well_placed(other));
            assert(self.model().cells[other] == before.model().cells[other]);
            assert(forall|turn: u64|
                before.needs_turn(other, turn) == self.needs_turn(other, turn));
            if self.waiting.place(other).under is Some {
                let above = self.waiting.place(other).under->0;
                assert(before.waiting.is_list(Some(above)));
                assert(above != cell);
                assert(before.waiting.is_list(before.waiting.place(other).under));
                assert(self.waiting.is_list(Some(other)));
                assert(self.waiting.list(Some(other)) == before.waiting.list(Some(other)));
                if before.waiting.is_listed(above) {
                    let key = before.keys@[above]->0;
                    assert(before.has_key(other, key) == self.has_key(other, key));
                } else {
                    let turn = before.keys@[other]->0.turn->0;
                    assert(before.is_keeper(above, turn));
                    assert(self.is_keeper(above, turn));
                }
            }
        }
        assert forall|other: nat| #[trigger]
            self.tried_tasks@@.contains_key(other) implies self.waiting.place(
            other as int,
        ).under is None by {
            assert(before.tried_tasks@@.contains_key(other));
            assert(before.model().cells[other as int] is Some);
            assert(before.waiting.is_listed(other as int));
            assert(before.cells@[other as int] is None);
            assert(other != cell);
            assert(self.waiting.is_listed(other as int));
        }
    }

    /// Shows that the groups are consistent in a line that is one cell longer.
    pub(crate) proof fn lemma_groups_after_growth(self, before: Self)
        requires
            before.model().is_consistent(),
            before.has_consistent_groups(),
            before.has_consistent_tried_tasks(),
            self.waiting.is_well_formed(),
            self.waiting.cell_count() == before.waiting.cell_count() + 1,
            self.waiting.places() == before.waiting.places(),
            forall|under: Option<int>|
                before.waiting.is_list(under) ==> #[trigger] self.waiting.list(under)
                    == before.waiting.list(under),
            self.cells@.len() == before.cells@.len() + 1,
            self.cells@[before.cells@.len() as int] is None,
            self.keys@ == before.keys@.push(None),
            self.tickets@.len() == before.tickets@.len() + 1,
            forall|cell: int|
                0 <= cell < before.cells@.len() ==> #[trigger] self.cells@[cell]
                    == before.cells@[cell] && self.changes@[cell] == before.changes@[cell],
            forall|cell: int|
                0 <= cell < before.cells@.len() ==> #[trigger] self.relevant_indices@[cell]
                    == before.relevant_indices@[cell],
            self.tried_tasks@ == before.tried_tasks@,
            self.constant@ == before.constant@,
            self.given_count == before.given_count,
            forall|entry: int|
                0 <= entry < before.given_count ==> #[trigger] self.given_cells@[entry]
                    == before.given_cells@[entry],
            self.turns@ == before.turns@,
            forall|cell: int|
                0 <= cell < before.cells@.len() ==> #[trigger] self.given_index@[cell]
                    == before.given_index@[cell],
        ensures
            self.has_consistent_groups(),
    {
        let length = before.cells@.len() as int;
        assert(before.model().has_consistent_sizes());
        assert(before.model().has_consistent_given_tasks());
        assert forall|cell: int| 0 <= cell < length implies (#[trigger] self.model().cells[cell])
            == before.model().cells[cell] by {
            assert(self.cells@[cell] == before.cells@[cell]);
        }
        assert(!self.tried_tasks@@.contains_key(length as nat));
        assert(self.model().cells[length] is None);
        assert forall|cell: int|
            0 <= cell < self.cells@.len() implies #[trigger] self.waiting.is_listed(cell) == (
        self.model().cells[cell] is Some) by {
            assert(self.waiting.is_listed(cell) == before.waiting.is_listed(cell));
            if cell < length {
                assert(before.waiting.is_listed(cell) == (before.model().cells[cell] is Some));
            } else {
                assert(!before.waiting.is_listed(cell)) by {
                    if before.waiting.is_listed(cell) {
                        assert(before.waiting.is_list(before.waiting.place(cell).under));
                    }
                }
            }
        }
        assert forall|cell: int| #[trigger]
            self.waiting.is_listed(cell) implies self.is_well_placed(cell) by {
            assert(before.waiting.is_listed(cell));
            assert(before.is_well_placed(cell));
            let under = before.waiting.place(cell).under;
            assert(before.waiting.is_list(under));
            assert(before.waiting.is_list(Some(cell)));
            assert(self.keys@[cell] == before.keys@[cell]);
            assert(self.relevant_indices@[cell] == before.relevant_indices@[cell]);
            assert(self.model().cells[cell] == before.model().cells[cell]);
            assert(forall|turn: u64| before.needs_turn(cell, turn) == self.needs_turn(cell, turn));
            if under is Some {
                let above = under->0;
                assert(self.waiting.is_listed(above) == before.waiting.is_listed(above));
                if before.waiting.is_listed(above) {
                    let key = before.keys@[above]->0;
                    assert(self.keys@[above] == before.keys@[above]);
                    assert(before.has_key(cell, key) == self.has_key(cell, key));
                } else {
                    let turn = before.keys@[cell]->0.turn->0;
                    assert(before.is_keeper(above, turn));
                    assert(before.model().is_given_in_entry(before.given_index@[above] as int));
                    assert(self.is_keeper(above, turn));
                }
            }
        }
        assert forall|cell: int| 0 <= cell < self.cells@.len() implies ((
        #[trigger] self.keys@[cell]) matches Some(key) ==> key.is_of_machine(
            self.constant@.machine,
        )) by {
            if cell < length {
                assert(before.keys@[cell] matches Some(key) ==> key.is_of_machine(
                    self.constant@.machine,
                ));
            }
        }
    }

    /// Shows that a cell whose task neither waits nor is given has no group under it.
    pub(crate) proof fn lemma_idle_cell_keeps_no_group(self, cell: int)
        requires
            self.model().is_consistent(),
            self.has_consistent_groups(),
            0 <= cell < self.cells@.len(),
            self.model().cells[cell] is None,
            self.model().credits.contains_key(cell as nat) ==> self.credits@@.index(
                cell as nat,
            ).dequeued_position is None,
        ensures
            self.waiting.list(Some(cell)).len() == 0,
    {
        if self.waiting.list(Some(cell)).len() > 0 {
            let first = self.waiting.list(Some(cell))[0];
            assert(self.waiting.is_list(Some(cell)));
            assert(self.waiting.is_listed(first));
            assert(self.is_well_placed(first));
            assert(!self.waiting.is_listed(cell));
            let entry = self.given_index@[cell] as int;
            assert(self.model().has_consistent_given_tasks());
            assert(self.model().is_given_in_entry(entry));
            assert(self.model().has_consistent_sizes());
            assert(false);
        }
    }

    /// Shows that a cell of the line, or under a cell, is one of a waiting task there.
    pub(crate) proof fn lemma_cell_in_list(self, under: Option<int>, index: int)
        requires
            self.model().is_consistent(),
            self.has_consistent_groups(),
            self.waiting.is_list(under),
            0 <= index < self.waiting.list(under).len(),
        ensures
            ({
                let cell = self.waiting.list(under)[index];
                &&& 0 <= cell < self.cells@.len()
                &&& cell < self.cells_made
                &&& self.waiting.is_listed(cell)
                &&& self.waiting.place(cell) == (CellPlace { under, index })
                &&& self.model().cells[cell] is Some
                &&& self.model().waits_in_cell(cell)
                &&& self.is_well_placed(cell)
                &&& self.line@.contains(cell)
            }),
    {
        let cell = self.waiting.list(under)[index];
        assert(self.waiting.is_listed(cell));
        assert(self.model().has_consistent_sizes());
        assert(self.model().has_well_formed_line());
        assert(self.model().cells[cell] is Some);
        assert(self.model().waits_in_cell(cell));
    }

    /// Checks whether the cell's task needs the access turn with the index.
    pub(crate) fn check_needs_turn(&self, cell: usize, turn: u64) -> (needs: bool)
        requires
            self.model().is_consistent(),
            self.has_consistent_indices(),
            cell < self.cells_made,
        ensures
            needs == self.needs_turn(cell as int, turn),
        no_unwind
    {
        proof {
            assert(self.model().has_consistent_sizes());
            assert(self.relevant_indices@[cell as int].is_well_formed());
        }
        let indices = &self.relevant_indices[cell];
        let mut at: usize = usize::MIN;
        while at < indices.len()
            invariant
                indices.is_well_formed(),
                *indices == self.relevant_indices@[cell as int],
                at <= indices@.len(),
                forall|earlier: int| 0 <= earlier < at ==> #[trigger] indices@[earlier] != turn,
            decreases indices@.len() - at,
        {
            if indices.get(at) == turn {
                assert(indices@[at as int] == turn);
                return true;
            }
            at += 1;
        }
        false
    }

    /// Checks whether the task of the cell and those behind it have all that the group of the first cell has in common.
    fn check_can_join(&self, first: usize, cell: usize) -> (joins: bool)
        requires
            self.is_consistent(),
            first < self.cells@.len(),
            cell < self.cells_made,
            self.cells@[cell as int] is Some,
        ensures
            joins ==> {
                &&& self.keys@[first as int] matches Some(key) && self.has_key(cell as int, key)
                &&& self.waiting.list(Some(cell as int)).len() > 0 ==> (
                self.keys@[cell as int] matches Some(own) && own.includes(
                    self.keys@[first as int]->0,
                ))
            },
        no_unwind
    {
        proof {
            assert(self.model().has_consistent_sizes());
        }
        let key = match &self.keys[first] {
            Some(key) => key,
            None => return false,
        };
        if let Some(turn) = key.turn {
            if !self.check_needs_turn(cell, turn) {
                return false;
            }
        }
        if let Some(address_space) = &key.address_space {
            let ghost kernel_task = self.cells@[cell as int]->0.kernel_task;
            proof {
                assert(self.model().cells[cell as int] == Some(self.cells@[cell as int]->0));
                assert(self.model().waits_in_cell(cell as int));
                lemma_partial_is_of_machine::<Memory, _, _>(kernel_task, self.constant@.machine);
            }
            if !self.changes[cell].has_fractionally_owned(
                &address_space.capability,
                Ghost(partial_address_spaces::<Memory, Tables>(kernel_task.memory_capabilities)),
            ) {
                return false;
            }
        }
        if self.waiting.first(Some(cell)).is_none() {
            return true;
        }
        match &self.keys[cell] {
            Some(own) => own.check_includes(key, Ghost(self.constant@.machine)),
            None => false,
        }
    }

    /// Shows that the groups are consistent once a group is at another place, in the line or under a given task that keeps an access turn away from it.
    proof fn lemma_groups_after_moving(self, before: Self, cell: int)
        requires
            before.has_consistent_groups(),
            before.waiting.is_listed(cell),
            self == (Line { waiting: self.waiting, ..before }),
            self.waiting.is_well_formed(),
            self.waiting.cell_count() == before.waiting.cell_count(),
            forall|other: int| #[trigger]
                self.waiting.is_listed(other) == before.waiting.is_listed(other),
            forall|other: int| #[trigger]
                before.waiting.is_listed(other) && other != cell ==> self.waiting.place(other).under
                    == before.waiting.place(other).under,
            forall|other: int| #[trigger]
                before.waiting.is_listed(other) ==> self.waiting.list(Some(other))
                    == before.waiting.list(Some(other)),
            match self.waiting.place(cell).under {
                None => true,
                Some(above) => {
                    &&& !before.waiting.is_listed(above)
                    &&& before.cells@[cell] is Some
                    &&& before.keys@[cell] matches Some(key) && key.turn matches Some(turn)
                        && before.is_keeper(above, turn)
                },
            },
            before.has_consistent_tried_tasks(),
        ensures
            self.has_consistent_groups(),
    {
        assert(self.model() =~= before.model());
        assert forall|other: int| #[trigger]
            self.waiting.is_listed(other) implies self.is_well_placed(other) by {
            assert(before.waiting.is_listed(other));
            assert(before.is_well_placed(other));
            if let Some(turn) = before.keys@[other]->0.turn {
                assert(before.needs_turn(other, turn) == self.needs_turn(other, turn));
            }
            if self.waiting.place(other).under is Some {
                let above = self.waiting.place(other).under->0;
                assert(self.waiting.is_listed(above) == before.waiting.is_listed(above));
                if other != cell && before.waiting.is_listed(above) {
                    let key = before.keys@[above]->0;
                    assert(before.has_key(other, key) == self.has_key(other, key));
                }
            }
        }
        assert forall|other: int|
            0 <= other < self.cells@.len() implies #[trigger] self.waiting.is_listed(other) == (
        self.model().cells[other] is Some) by {
            assert(before.waiting.is_listed(other) == (before.model().cells[other] is Some));
        }
        assert forall|other: nat| #[trigger]
            self.tried_tasks@@.contains_key(other) implies self.waiting.place(
            other as int,
        ).under is None by {
            let tried = other as int;
            assert(before.tried_tasks@@.contains_key(other));
            assert(before.cells@[tried] is None);
            assert(before.model().cells[tried] is Some);
            assert(before.waiting.is_listed(tried));
            assert(before.waiting.place(tried).under is None);
            if tried == cell {
                assert(self.waiting.place(tried).under is None);
            } else {
                assert(self.waiting.place(tried).under == before.waiting.place(tried).under);
                assert(self.waiting.place(tried).under is None);
            }
            assert(self.waiting.place(tried).under is None);
        }
    }

    /// Inserts a group that is in no list into the line after the previous cell, by when its first task was scheduled.
    ///
    /// Behind many earlier groups it goes to the end, so that the ones there do not wait for it again and again.
    #[verifier::spinoff_prover]
    fn insert_by_ticket(&mut self, cell: usize, previous: Option<usize>)
        requires
            old(self).waiting.is_well_formed(),
            old(self).tickets@.len() == old(self).waiting.cell_count(),
            cell < old(self).waiting.cell_count(),
            !old(self).waiting.is_listed(cell as int),
            previous matches Some(earlier) ==> old(self).waiting.is_in_line(earlier as int),
        ensures
            *final(self) == (Line { waiting: final(self).waiting, ..*old(self) }),
            final(self).waiting.is_well_formed(),
            final(self).waiting.differs_in(old(self).waiting, None),
            exists|index: int|
                old(self).waiting.index_after(previous) <= index <= old(self).waiting.list(
                    None,
                ).len() && final(self).waiting.list(None) == #[trigger] old(self).waiting.list(
                    None,
                ).insert(index, cell as int),
            forall|other: int| #[trigger]
                final(self).waiting.is_listed(other) == (old(self).waiting.is_listed(other) || other
                    == cell),
            forall|other: int| #[trigger]
                old(self).waiting.is_listed(other) ==> final(self).waiting.place(other).under
                    == old(self).waiting.place(other).under,
            final(self).waiting.place(cell as int).under is None,
        no_unwind
    {
        let ghost line = self.waiting.list(None);
        let ghost start = self.waiting.index_after(previous);
        let ticket = self.tickets[cell];
        let mut earlier = previous;
        let ghost mut index = start;
        let mut looks_left = MOST_EARLIER_GROUPS;
        assert(self.waiting.is_list(None));
        loop
            invariant
                *self == *old(self),
                self.waiting.is_well_formed(),
                self.tickets@.len() == self.waiting.cell_count(),
                cell < self.waiting.cell_count(),
                !self.waiting.is_listed(cell as int),
                self.waiting.is_list(None),
                line == self.waiting.list(None),
                start == self.waiting.index_after(previous),
                0 <= start <= index <= line.len(),
                earlier == cell_before(line, index),
            decreases looks_left,
        {
            let next = match earlier {
                None => self.waiting.first(None),
                Some(cell) => {
                    assert(self.waiting.is_listed(line[index - 1]));
                    self.waiting.find_next_cell(None, cell)
                },
            };
            match next {
                Some(_) if looks_left == u32::MIN => {
                    self.waiting.push(None, cell);
                    assert(self.waiting.list(None) == line.insert(line.len() as int, cell as int));
                    return;
                },
                Some(later) => {
                    assert(line[index] == later) by {
                        assert(self.waiting.is_listed(line[index]));
                    }
                    if self.tickets[later] >= ticket {
                        break;
                    }
                    earlier = Some(later);
                    looks_left = looks_left - 1;
                    proof {
                        index = index + 1;
                    }
                },
                None => break,
            }
        }
        proof {
            if index > 0 {
                assert(self.waiting.is_listed(line[index - 1]));
            }
        }
        self.waiting.insert_in_line(earlier, cell);
        assert(self.waiting.list(None) == line.insert(index, cell as int));
    }

    /// Splits the tasks behind the first one of a group off as a group right after it, and returns the cell of its first task.
    #[verifier::spinoff_prover]
    pub(crate) fn split_rest(&mut self, cell: usize) -> (rest: Option<usize>)
        requires
            old(self).is_consistent(),
            old(self).waiting.is_in_line(cell as int),
        ensures
            final(self).is_consistent(),
            *final(self) == (Line {
                waiting: final(self).waiting,
                keys: final(self).keys,
                ..*old(self)
            }),
            final(self).waiting.list(Some(cell as int)).len() == 0,
            final(self).keeps_first_groups(*old(self), old(self).waiting.place(cell as int).index),
            match rest {
                Some(rest) => {
                    &&& final(self).waiting.list(None) == old(self).waiting.list(None).insert(
                        old(self).waiting.place(cell as int).index + 1,
                        rest as int,
                    )
                    &&& old(self).waiting.list(Some(cell as int)).contains(rest as int)
                    &&& rest < final(self).cells@.len()
                    &&& final(self).cells@[rest as int] is Some
                },
                None => final(self).waiting == old(self).waiting && final(self).keys == old(
                    self,
                ).keys,
            },
        no_unwind
    {
        let ghost at = self.waiting.place(cell as int).index;
        let ghost before = *self;
        proof {
            assert(before.waiting.is_list(None));
            before.lemma_cell_in_list(None, at);
            assert(before.waiting.is_list(Some(cell as int)));
        }
        let rest = match self.waiting.first(Some(cell)) {
            Some(rest) => rest,
            None => return None,
        };
        let ghost behind = before.waiting.list(Some(cell as int));
        proof {
            before.lemma_cell_in_list(Some(cell as int), 0);
            assert(behind[0] == rest);
        }
        self.waiting.remove(Some(cell), None, rest);
        let ghost without = self.waiting;
        proof {
            assert(without.is_list(None));
            assert(without.list(None)[at] == cell);
            assert(without.place(cell as int) == (CellPlace { under: None, index: at }));
        }
        self.waiting.insert_in_line(Some(cell), rest);
        let ghost inserted = self.waiting;
        assert(inserted.is_list(Some(cell as int)) && inserted.is_list(Some(rest as int)));
        assert(inserted.list(Some(rest as int)) =~= Seq::<int>::empty()) by {
            assert(before.waiting.is_list(Some(rest as int)));
            assert(without.is_list(Some(rest as int)));
        }
        self.waiting.move_list(cell, rest);
        let mut key = None;
        core::mem::swap(&mut self.keys[cell], &mut key);
        set_value(&mut self.keys[rest], key);
        proof {
            assert forall|other: int| #[trigger]
                before.waiting.is_listed(other) implies self.waiting.place(other).under == if other
                == rest {
                None
            } else if before.waiting.place(other).under == Some(cell as int) {
                Some(rest as int)
            } else {
                before.waiting.place(other).under
            } by {
                if other != rest {
                    assert(without.is_listed(other));
                    assert(inserted.is_listed(other));
                    assert(inserted.place(other).under == before.waiting.place(other).under);
                } else {
                    assert(inserted.is_listed(other));
                }
            }
            self.lemma_groups_after_split(before, cell as int, rest as int, at);
            self.lemma_consistent_with_groups(before);
        }
        Some(rest)
    }

    /// Shows that the groups are consistent once the tasks behind the first one of a group in the line are a group after it.
    #[verifier::spinoff_prover]
    proof fn lemma_groups_after_split(self, before: Self, cell: int, rest: int, at: int)
        requires
            before.is_consistent(),
            0 <= at < before.waiting.list(None).len(),
            before.waiting.list(None)[at] == cell,
            before.waiting.list(Some(cell)).len() > 0,
            before.waiting.list(Some(cell))[0] == rest,
            self == (Line { waiting: self.waiting, keys: self.keys, ..before }),
            self.waiting.is_well_formed(),
            self.waiting.cell_count() == before.waiting.cell_count(),
            forall|other: int| #[trigger]
                self.waiting.is_listed(other) == before.waiting.is_listed(other),
            forall|other: int| #[trigger]
                before.waiting.is_listed(other) ==> self.waiting.place(other).under == if other
                    == rest {
                    None
                } else if before.waiting.place(other).under == Some(cell) {
                    Some(rest)
                } else {
                    before.waiting.place(other).under
                },
            self.waiting.list(None) == before.waiting.list(None).insert(at + 1, rest),
            forall|other: int|
                0 <= other < self.cells@.len() && other != rest && other != cell
                    ==> #[trigger] self.waiting.list(Some(other)) == before.waiting.list(
                    Some(other),
                ),
            self.waiting.list(Some(cell)).len() == 0,
            self.keys@ == before.keys@.update(cell, None).update(rest, before.keys@[cell]),
        ensures
            self.has_consistent_groups(),
            self.keeps_first_groups(before, at),
    {
        assert(self.model() =~= before.model());
        assert(before.waiting.is_list(None));
        assert(before.waiting.is_list(Some(cell)));
        before.lemma_cell_in_list(None, at);
        before.lemma_cell_in_list(Some(cell), 0);
        let key = before.keys@[cell];
        assert(before.waiting.place(rest).under == Some(cell));
        assert(before.has_key(rest, key->0));
        assert forall|other: int| #[trigger]
            self.waiting.is_listed(other) implies self.is_well_placed(other) by {
            assert(before.waiting.is_listed(other));
            assert(before.is_well_placed(other));
            let under = before.waiting.place(other).under;
            assert(forall|turn: u64|
                before.needs_turn(other, turn) == self.needs_turn(other, turn));
            if other != rest && under is Some {
                let above = under->0;
                if above == cell {
                    assert(self.waiting.place(other).under == Some(rest));
                    assert(before.waiting.list(Some(other)).len() == 0);
                    assert(self.has_key(other, key->0));
                } else if before.waiting.is_listed(above) {
                    assert(above != rest) by {
                        assert(before.waiting.list(Some(rest)).len() == 0);
                        assert(before.waiting.is_list(under));
                    }
                    assert(self.keys@[above] == before.keys@[above]);
                    assert(other != cell);
                    assert(self.waiting.list(Some(other)) == before.waiting.list(Some(other)));
                    assert(self.has_key(other, self.keys@[above]->0));
                } else {
                    assert(other != cell);
                    assert(self.keys@[other] == before.keys@[other]);
                    let turn = before.keys@[other]->0.turn->0;
                    assert(before.is_keeper(above, turn) == self.is_keeper(above, turn));
                }
            }
        }
        assert forall|other: int|
            0 <= other < self.cells@.len() implies #[trigger] self.waiting.is_listed(other) == (
        self.model().cells[other] is Some) by {
            assert(before.waiting.is_listed(other) == (before.model().cells[other] is Some));
        }
        assert forall|other: int| 0 <= other < self.cells@.len() implies ((
        #[trigger] self.keys@[other]) matches Some(key) ==> key.is_of_machine(
            self.constant@.machine,
        )) by {
            assert(before.keys@[cell] matches Some(key) ==> key.is_of_machine(
                self.constant@.machine,
            ));
            assert(before.keys@[other] matches Some(key) ==> key.is_of_machine(
                self.constant@.machine,
            ));
        }
        assert forall|other: nat| #[trigger]
            self.tried_tasks@@.contains_key(other) implies self.waiting.place(
            other as int,
        ).under is None by {
            assert(before.tried_tasks@@.contains_key(other));
            assert(before.cells@[other as int] is None);
            assert(before.model().cells[other as int] is Some);
            assert(before.waiting.is_listed(other as int));
            assert(before.waiting.place(other as int).under is None);
        }
        let line = before.waiting.list(None);
        assert forall|index: int| 0 <= index < at implies {
            let there = #[trigger] line[index];
            &&& self.waiting.list(None)[index] == there
            &&& self.waiting.list(Some(there)) == before.waiting.list(Some(there))
        } by {
            let there = line[index];
            before.lemma_cell_in_list(None, index);
            assert(before.waiting.place(cell).index == at);
            assert(there != cell && there != rest);
        }
    }

    /// Puts the group back in the line behind the later groups there that were scheduled earlier.
    #[verifier::spinoff_prover]
    pub(crate) fn move_by_ticket(&mut self, cell: usize, previous: Option<usize>)
        requires
            old(self).is_consistent(),
            old(self).waiting.is_in_line(cell as int),
            previous == cell_before(
                old(self).waiting.list(None),
                old(self).waiting.place(cell as int).index,
            ),
        ensures
            final(self).is_consistent(),
            *final(self) == (Line { waiting: final(self).waiting, ..*old(self) }),
            final(self).keeps_first_groups(*old(self), old(self).waiting.place(cell as int).index),
            final(self).waiting.list(None).len() == old(self).waiting.list(None).len(),
        no_unwind
    {
        let ghost at = self.waiting.place(cell as int).index;
        let ghost before = *self;
        proof {
            assert(before.waiting.is_list(None));
            before.lemma_cell_in_list(None, at);
        }
        self.waiting.remove(None, previous, cell);
        let ghost without = self.waiting;
        proof {
            let line = before.waiting.list(None);
            assert(without.list(None) == line.remove(at));
            if at > 0 {
                assert(line.remove(at)[at - 1] == line[at - 1]);
                assert(without.is_list(None));
                assert(without.place(without.list(None)[at - 1]) == (CellPlace {
                    under: None,
                    index: at - 1,
                }));
            }
        }
        self.insert_by_ticket(cell, previous);
        proof {
            self.lemma_moved_in_line(before, without, cell as int, at);
        }
    }

    /// Shows that the line is consistent after a group of the line moved to a place behind the first groups of it.
    proof fn lemma_moved_in_line(self, before: Self, without: CellLists, cell: int, at: int)
        requires
            before.is_consistent(),
            0 <= at < before.waiting.list(None).len(),
            before.waiting.list(None)[at] == cell,
            self == (Line { waiting: self.waiting, ..before }),
            without.differs_in(before.waiting, None),
            without.list(None) == before.waiting.list(None).remove(at),
            forall|other: int| #[trigger]
                without.is_listed(other) == (before.waiting.is_listed(other) && other != cell),
            forall|other: int| #[trigger]
                without.is_listed(other) ==> without.place(other).under == before.waiting.place(
                    other,
                ).under,
            self.waiting.is_well_formed(),
            self.waiting.differs_in(without, None),
            exists|index: int|
                at <= index <= without.list(None).len() && self.waiting.list(None)
                    == #[trigger] without.list(None).insert(index, cell),
            forall|other: int| #[trigger]
                self.waiting.is_listed(other) == (without.is_listed(other) || other == cell),
            forall|other: int| #[trigger]
                without.is_listed(other) ==> self.waiting.place(other).under == without.place(
                    other,
                ).under,
            self.waiting.place(cell).under is None,
        ensures
            self.is_consistent(),
            self.keeps_first_groups(before, at),
            self.waiting.list(None).len() == before.waiting.list(None).len(),
    {
        assert(before.waiting.is_list(None));
        before.lemma_cell_in_list(None, at);
        assert forall|other: int| #[trigger]
            before.waiting.is_listed(other) implies self.waiting.list(Some(other))
            == before.waiting.list(Some(other)) by {
            assert(before.waiting.is_list(before.waiting.place(other).under));
            assert(before.waiting.is_list(Some(other)));
            assert(without.is_list(Some(other)));
            assert(without.list(Some(other)) == before.waiting.list(Some(other)));
            assert(self.waiting.is_list(Some(other)));
            assert(self.waiting.list(Some(other)) == without.list(Some(other)));
        }
        assert forall|other: int| #[trigger]
            before.waiting.is_listed(other) && other != cell implies self.waiting.place(other).under
            == before.waiting.place(other).under by {
            assert(without.is_listed(other));
        }
        self.lemma_groups_after_moving(before, cell);
        self.lemma_consistent_with_groups(before);
        let line = before.waiting.list(None);
        let index = choose|index: int|
            at <= index <= without.list(None).len() && self.waiting.list(None)
                == #[trigger] without.list(None).insert(index, cell);
        assert forall|earlier: int| 0 <= earlier < at implies {
            let there = #[trigger] line[earlier];
            &&& self.waiting.list(None)[earlier] == there
            &&& self.waiting.list(Some(there)) == before.waiting.list(Some(there))
        } by {
            assert(line.remove(at)[earlier] == line[earlier]);
            assert(before.waiting.is_listed(line[earlier]));
        }
    }

    /// Moves the group from the line under a given task that keeps its access turn away, or behind the first task of the group there.
    #[verifier::spinoff_prover]
    fn put_under_keeper(
        &mut self,
        cell: usize,
        previous: Option<usize>,
        above: usize,
        group: Option<usize>,
    )
        requires
            old(self).is_consistent(),
            old(self).waiting.is_in_line(cell as int),
            previous == cell_before(
                old(self).waiting.list(None),
                old(self).waiting.place(cell as int).index,
            ),
            old(self).cells@[cell as int] is Some,
            old(self).keys@[cell as int] matches Some(key) && key.turn matches Some(turn) && old(
                self,
            ).is_keeper(above as int, turn),
            group matches Some(first) ==> {
                &&& old(self).waiting.is_listed(first as int)
                &&& old(self).waiting.place(first as int).under == Some(above as int)
                &&& old(self).keys@[first as int] matches Some(key) && old(self).has_key(
                    cell as int,
                    key,
                )
                &&& old(self).waiting.list(Some(cell as int)).len() > 0 ==> (old(
                    self,
                ).keys@[cell as int] matches Some(own) && own.includes(
                    old(self).keys@[first as int]->0,
                ))
            },
        ensures
            final(self).is_consistent(),
            *final(self) == (Line {
                waiting: final(self).waiting,
                keys: final(self).keys,
                ..*old(self)
            }),
            final(self).waiting.list(None) == old(self).waiting.list(None).remove(
                old(self).waiting.place(cell as int).index,
            ),
            final(self).keeps_first_groups(*old(self), old(self).waiting.place(cell as int).index),
        no_unwind
    {
        let ghost before = *self;
        let ghost at = before.waiting.place(cell as int).index;
        proof {
            before.lemma_keeper_does_not_wait(above as int, before.keys@[cell as int]->0.turn->0);
            assert(before.waiting.is_list(None));
            before.lemma_cell_in_list(None, at);
        }
        match group {
            None => {
                self.waiting.remove(None, previous, cell);
                let ghost without = self.waiting;
                assert(without.is_list(Some(above as int)));
                self.waiting.push(Some(above), cell);
                proof {
                    assert(self.waiting.is_list(None));
                    assert(self.waiting.list(None) == without.list(None));
                    assert forall|other: int| #[trigger]
                        before.waiting.is_listed(other) implies self.waiting.list(Some(other))
                        == before.waiting.list(Some(other)) by {
                        assert(before.waiting.is_list(before.waiting.place(other).under));
                        assert(self.waiting.is_list(Some(other)));
                        assert(without.is_list(Some(other)));
                    }
                    assert forall|other: int| #[trigger]
                        before.waiting.is_listed(other) && other != cell implies self.waiting.place(
                        other,
                    ).under == before.waiting.place(other).under by {
                        assert(without.is_listed(other));
                    }
                    self.lemma_groups_after_moving(before, cell as int);
                    self.lemma_consistent_with_groups(before);
                    self.lemma_keeps_groups_before(before, cell as int, at, None);
                }
            },
            Some(first) => {
                self.join_behind(first, cell, previous);
            },
        }
    }

    /// Shows that the first groups of the line stay when a group left it that none of them is.
    proof fn lemma_keeps_groups_before(self, before: Self, cell: int, at: int, joined: Option<int>)
        requires
            before.model().is_consistent(),
            before.has_consistent_groups(),
            0 <= at < before.waiting.list(None).len(),
            before.waiting.list(None)[at] == cell,
            self.waiting.list(None) == before.waiting.list(None).remove(at),
            joined matches Some(first) ==> before.waiting.is_listed(first) && before.waiting.place(
                first,
            ).under is Some,
            forall|other: int| #[trigger]
                before.waiting.is_listed(other) && other != cell && joined != Some(other)
                    ==> self.waiting.list(Some(other)) == before.waiting.list(Some(other)),
        ensures
            self.keeps_first_groups(before, at),
    {
        let line = before.waiting.list(None);
        assert(before.waiting.is_list(None));
        assert forall|index: int| 0 <= index < at implies {
            let there = #[trigger] line[index];
            &&& self.waiting.list(None)[index] == there
            &&& self.waiting.list(Some(there)) == before.waiting.list(Some(there))
        } by {
            assert(line.remove(at)[index] == line[index]);
            before.lemma_cell_in_list(None, index);
            before.lemma_cell_in_list(None, at);
        }
    }

    /// Shows that the task of a cell that keeps an access turn away does not wait.
    proof fn lemma_keeper_does_not_wait(self, cell: int, turn: u64)
        requires
            self.model().is_consistent(),
            self.has_consistent_groups(),
            self.is_keeper(cell, turn),
        ensures
            0 <= cell < self.cells@.len(),
            !self.waiting.is_listed(cell),
    {
        let entry = self.given_index@[cell] as int;
        assert(self.model().has_consistent_given_tasks());
        assert(self.model().is_given_in_entry(entry));
        assert(self.model().has_consistent_sizes());
        assert(self.model().cells[cell] is None);
    }

    /// Moves the group from the line behind the first task of another group, with whose key each of its tasks agrees.
    #[verifier::spinoff_prover]
    fn join_behind(&mut self, first: usize, cell: usize, previous: Option<usize>)
        requires
            old(self).is_consistent(),
            old(self).waiting.is_in_line(cell as int),
            previous == cell_before(
                old(self).waiting.list(None),
                old(self).waiting.place(cell as int).index,
            ),
            old(self).cells@[cell as int] is Some,
            first != cell,
            old(self).waiting.is_listed(first as int),
            // The other group is one of the line, or one that waits under a given task.
            old(self).waiting.place(first as int).under matches Some(above) ==> !old(
                self,
            ).waiting.is_listed(above),
            old(self).keys@[first as int] matches Some(key) && old(self).has_key(cell as int, key),
            old(self).waiting.list(Some(cell as int)).len() > 0 ==> (old(
                self,
            ).keys@[cell as int] matches Some(own) && own.includes(
                old(self).keys@[first as int]->0,
            )),
        ensures
            final(self).is_consistent(),
            *final(self) == (Line {
                waiting: final(self).waiting,
                keys: final(self).keys,
                ..*old(self)
            }),
            final(self).waiting.list(None) == old(self).waiting.list(None).remove(
                old(self).waiting.place(cell as int).index,
            ),
            final(self).waiting.list(Some(first as int)) == old(self).waiting.list(
                Some(first as int),
            ).push(cell as int) + old(self).waiting.list(Some(cell as int)),
            forall|other: int| #[trigger]
                old(self).waiting.is_listed(other) && other != cell && other != first
                    ==> final(self).waiting.list(Some(other)) == old(self).waiting.list(
                    Some(other),
                ),
            old(self).waiting.place(first as int).under is Some ==> final(self).keeps_first_groups(
                *old(self),
                old(self).waiting.place(cell as int).index,
            ),
        no_unwind
    {
        let ghost before = *self;
        let ghost at = before.waiting.place(cell as int).index;
        self.waiting.remove(None, previous, cell);
        let ghost without = self.waiting;
        proof {
            assert(before.waiting.is_list(None));
            before.lemma_cell_in_list(None, at);
            assert(before.waiting.is_list(before.waiting.place(first as int).under));
            assert(without.is_list(Some(first as int)) && without.is_list(Some(cell as int)));
        }
        let is_one_behind = self.waiting.first(Some(cell)).is_some();
        self.waiting.push(Some(first), cell);
        let ghost pushed = self.waiting;
        assert(pushed.is_list(Some(cell as int)));
        self.waiting.move_list(cell, first);
        let ghost joined = self.waiting;
        // The group goes by the end that its last task awaits, even one that came just now, because the table of an earlier task may be gone before it is told.
        let mut end: Option<Arc<ChangeEnd>> = None;
        proof {
            assert(before.model().has_consistent_sizes());
        }
        if let Some(GroupKey { address_space: Some(address_space), .. }) = &self.keys[first] {
            end =
            match &self.keys[cell] {
                Some(GroupKey { address_space: Some(own), .. }) if is_one_behind
                    && own.capability.eq(&address_space.capability) => Some(own.end.clone()),
                _ => self.changes[cell].find_change_end(&address_space.capability),
            };
        }
        if let Some(end) = end {
            if let Some(GroupKey { address_space: Some(address_space), .. }) =
                &mut self.keys[first] {
                address_space.end = end;
            }
        }
        proof {
            let key = self.keys@[first as int];
            let key_before = before.keys@[first as int];
            assert(self.keys@ =~= before.keys@.update(first as int, key));
            assert(key->0.turn == key_before->0.turn);
            assert(key->0.address_space is Some == key_before->0.address_space is Some);
            assert(key->0.address_space is Some ==> key->0.address_space->0.capability
                == key_before->0.address_space->0.capability);
            assert forall|other: int| #[trigger]
                before.waiting.is_listed(other) implies self.waiting.place(other).under == if other
                == cell || before.waiting.place(other).under == Some(cell as int) {
                Some(first as int)
            } else {
                before.waiting.place(other).under
            } by {
                if other != cell {
                    assert(without.is_listed(other));
                    assert(pushed.place(other) == without.place(other));
                }
                assert(pushed.is_listed(other));
            }
            assert forall|other: int| #[trigger]
                before.waiting.is_listed(other) && other != cell && other
                    != first implies self.waiting.list(Some(other)) == before.waiting.list(
                Some(other),
            ) by {
                assert(before.waiting.is_list(before.waiting.place(other).under));
                assert(joined.is_list(Some(other)));
                assert(pushed.is_list(Some(other)));
                assert(without.is_list(Some(other)));
            }
            assert(joined.is_list(None));
            assert(pushed.is_list(None));
            assert(self.waiting.list(None) == before.waiting.list(None).remove(at));
            self.lemma_groups_after_join(before, first as int, cell as int);
            self.lemma_consistent_with_groups(before);
            if before.waiting.place(first as int).under is Some {
                self.lemma_keeps_groups_before(before, cell as int, at, Some(first as int));
            }
        }
    }

    /// Shows that the groups are consistent once one of them waits behind the first task of another one.
    #[verifier::spinoff_prover]
    proof fn lemma_groups_after_join(self, before: Self, first: int, cell: int)
        requires
            before.is_consistent(),
            before.waiting.is_listed(cell),
            before.waiting.place(cell).under is None,
            before.cells@[cell] is Some,
            first != cell,
            before.waiting.is_listed(first),
            before.waiting.place(first).under matches Some(above) ==> !before.waiting.is_listed(
                above,
            ),
            before.keys@[first] matches Some(key) && before.has_key(cell, key),
            before.waiting.list(Some(cell)).len() > 0 ==> (before.keys@[cell] matches Some(own)
                && own.includes(before.keys@[first]->0)),
            self == (Line { waiting: self.waiting, keys: self.keys, ..before }),
            self.keys@ == before.keys@.update(first, self.keys@[first]),
            self.keys@[first] is Some,
            self.keys@[first]->0.turn == before.keys@[first]->0.turn,
            self.keys@[first]->0.address_space is Some
                == before.keys@[first]->0.address_space is Some,
            self.keys@[first]->0.address_space is Some
                ==> self.keys@[first]->0.address_space->0.capability
                == before.keys@[first]->0.address_space->0.capability,
            self.waiting.is_well_formed(),
            self.waiting.cell_count() == before.waiting.cell_count(),
            forall|other: int| #[trigger]
                self.waiting.is_listed(other) == before.waiting.is_listed(other),
            forall|other: int| #[trigger]
                before.waiting.is_listed(other) ==> self.waiting.place(other).under == if other
                    == cell || before.waiting.place(other).under == Some(cell) {
                    Some(first)
                } else {
                    before.waiting.place(other).under
                },
            forall|other: int| #[trigger]
                before.waiting.is_listed(other) && other != cell && other != first
                    ==> self.waiting.list(Some(other)) == before.waiting.list(Some(other)),
            self.waiting.list(Some(cell)).len() == 0,
        ensures
            self.has_consistent_groups(),
    {
        assert(self.model() =~= before.model());
        let key = before.keys@[first]->0;
        let key_now = self.keys@[first]->0;
        assert forall|other: int| #[trigger]
            before.has_key(other, key) == self.has_key(other, key_now) by {
            if key.turn is Some {
                assert(before.needs_turn(other, key.turn->0) == self.needs_turn(
                    other,
                    key.turn->0,
                ));
            }
        }
        assert forall|other: int| #[trigger]
            self.waiting.is_listed(other) implies self.is_well_placed(other) by {
            assert(before.waiting.is_listed(other));
            assert(before.is_well_placed(other));
            assert(forall|turn: u64|
                before.needs_turn(other, turn) == self.needs_turn(other, turn));
            let under = before.waiting.place(other).under;
            if other == cell {
                assert(self.has_key(other, key_now));
            } else if under == Some(cell) {
                assert(before.waiting.is_list(under));
                assert(before.waiting.list(Some(cell)).len() > 0);
                let own = before.keys@[cell]->0;
                assert(before.has_key(other, own));
                assert(before.has_key(other, key));
                assert(other != first) by {
                    if other == first {
                        assert(before.waiting.is_listed(cell));
                    }
                }
                assert(before.waiting.list(Some(other)).len() == 0);
            } else if under is Some {
                let above = under->0;
                if before.waiting.is_listed(above) {
                    if above == first {
                        assert(before.has_key(other, key));
                        assert(self.has_key(other, key_now));
                    } else {
                        assert(self.has_key(other, self.keys@[above]->0));
                    }
                    assert(other != first);
                } else {
                    let turn = before.keys@[other]->0.turn->0;
                    assert(before.is_keeper(above, turn) == self.is_keeper(above, turn));
                }
            }
        }
        assert forall|other: int|
            0 <= other < self.cells@.len() implies #[trigger] self.waiting.is_listed(other) == (
        self.model().cells[other] is Some) by {
            assert(before.waiting.is_listed(other) == (before.model().cells[other] is Some));
        }
        assert forall|other: int| 0 <= other < self.cells@.len() implies ((
        #[trigger] self.keys@[other]) matches Some(key) ==> key.is_of_machine(
            self.constant@.machine,
        )) by {
            assert(before.keys@[other] matches Some(key) ==> key.is_of_machine(
                self.constant@.machine,
            ));
        }
        assert forall|other: nat| #[trigger]
            self.tried_tasks@@.contains_key(other) implies self.waiting.place(
            other as int,
        ).under is None by {
            assert(before.tried_tasks@@.contains_key(other));
            assert(before.cells@[other as int] is None);
            assert(before.model().cells[other as int] is Some);
            assert(before.waiting.is_listed(other as int));
            assert(before.waiting.place(other as int).under is None);
            assert(other != cell);
        }
    }

    /// Finds a group under the given task's cell that the group of the cell can join.
    fn find_group_under(&self, above: usize, cell: usize) -> (found: Option<usize>)
        requires
            self.is_consistent(),
            above < self.cells@.len(),
            !self.waiting.is_listed(above as int),
            cell < self.cells_made,
            self.cells@[cell as int] is Some,
        ensures
            found matches Some(first) ==> {
                &&& self.waiting.is_listed(first as int)
                &&& self.waiting.place(first as int).under == Some(above as int)
                &&& self.keys@[first as int] matches Some(key) && self.has_key(cell as int, key)
                &&& self.waiting.list(Some(cell as int)).len() > 0 ==> (
                self.keys@[cell as int] matches Some(own) && own.includes(
                    self.keys@[first as int]->0,
                ))
            },
        no_unwind
    {
        let ghost groups = self.waiting.list(Some(above as int));
        assert(self.waiting.is_list(Some(above as int)));
        let mut current = self.waiting.first(Some(above));
        let ghost mut index: int = 0;
        let mut looks_left = MOST_GROUPS_TO_JOIN;
        while looks_left > u32::MIN
            invariant
                self.is_consistent(),
                above < self.cells@.len(),
                cell < self.cells_made,
                self.cells@[cell as int] is Some,
                self.waiting.is_list(Some(above as int)),
                groups == self.waiting.list(Some(above as int)),
                0 <= index <= groups.len(),
                current == if index < groups.len() {
                    Some(groups[index] as usize)
                } else {
                    None::<usize>
                },
            decreases looks_left,
        {
            let first = match current {
                Some(first) => first,
                None => return None,
            };
            proof {
                self.lemma_cell_in_list(Some(above as int), index);
            }
            if self.check_can_join(first, cell) {
                return Some(first);
            }
            current = self.waiting.find_next_cell(Some(above), first);
            looks_left = looks_left - 1;
            proof {
                index = index + 1;
            }
        }
        None
    }

    /// Moves the group from the line under the given task of the entry that keeps the access turn of the group's key away.
    #[verifier::spinoff_prover]
    pub(crate) fn park(&mut self, cell: usize, previous: Option<usize>, entry: usize)
        requires
            old(self).is_consistent(),
            old(self).waiting.is_in_line(cell as int),
            previous == cell_before(
                old(self).waiting.list(None),
                old(self).waiting.place(cell as int).index,
            ),
            old(self).cells@[cell as int] is Some,
            old(self).keys@[cell as int] matches Some(key) && key.turn matches Some(turn) && old(
                self,
            ).keeps_turn_away(entry as int, turn),
        ensures
            final(self).is_consistent(),
            *final(self) == (Line {
                waiting: final(self).waiting,
                keys: final(self).keys,
                ..*old(self)
            }),
            final(self).waiting.list(None) == old(self).waiting.list(None).remove(
                old(self).waiting.place(cell as int).index,
            ),
            final(self).keeps_first_groups(*old(self), old(self).waiting.place(cell as int).index),
        no_unwind
    {
        let ghost at = self.waiting.place(cell as int).index;
        let ghost before = *self;
        proof {
            assert(before.waiting.is_list(None));
            before.lemma_cell_in_list(None, at);
            assert(before.model().has_consistent_sizes());
            assert(before.model().has_consistent_given_tasks());
            assert(before.model().is_given_in_entry(entry as int));
        }
        let above = self.given_cells[entry];
        proof {
            let turn = before.keys@[cell as int]->0.turn->0;
            assert(before.is_keeper(above as int, turn));
            before.lemma_keeper_does_not_wait(above as int, turn);
        }
        let group = self.find_group_under(above, cell);
        self.put_under_keeper(cell, previous, above, group);
    }

    /// Moves each group that waits under the cell's given task back into the line, by when its first task was scheduled.
    #[verifier::spinoff_prover]
    pub(crate) fn release_groups(&mut self, above: usize)
        requires
            old(self).is_consistent(),
            above < old(self).cells@.len(),
            !old(self).waiting.is_listed(above as int),
        ensures
            final(self).is_consistent(),
            *final(self) == (Line { waiting: final(self).waiting, ..*old(self) }),
            final(self).waiting.list(Some(above as int)).len() == 0,
            forall|other: int|
                0 <= other < old(self).cells@.len() && other != above
                    ==> #[trigger] final(self).waiting.list(Some(other)) == old(self).waiting.list(
                    Some(other),
                ),
            forall|other: int| #[trigger]
                final(self).waiting.is_listed(other) == old(self).waiting.is_listed(other),
        no_unwind
    {
        assert(self.waiting.is_list(Some(above as int)));
        loop
            invariant
                self.is_consistent(),
                forall|other: int|
                    0 <= other < self.cells@.len() && other != above
                        ==> #[trigger] self.waiting.list(Some(other)) == old(self).waiting.list(
                        Some(other),
                    ),
                forall|other: int| #[trigger]
                    self.waiting.is_listed(other) == old(self).waiting.is_listed(other),
                *self == (Line { waiting: self.waiting, ..*old(self) }),
                above < self.cells@.len(),
                !self.waiting.is_listed(above as int),
                self.waiting.is_list(Some(above as int)),
            decreases self.waiting.list(Some(above as int)).len(),
        {
            let cell = match self.waiting.first(Some(above)) {
                Some(cell) => cell,
                None => return,
            };
            let ghost before = *self;
            proof {
                before.lemma_cell_in_list(Some(above as int), 0);
                assert(before.waiting.is_list(None));
            }
            self.waiting.remove(Some(above), None, cell);
            let ghost without = self.waiting;
            self.insert_by_ticket(cell, None);
            proof {
                assert(self.waiting.is_list(Some(above as int)));
                assert(self.waiting.list(Some(above as int)) == without.list(Some(above as int)));
                assert forall|other: int|
                    0 <= other < self.cells@.len() && other
                        != above implies #[trigger] self.waiting.list(Some(other))
                    == before.waiting.list(Some(other)) by {
                    assert(without.is_list(Some(other)));
                    assert(self.waiting.is_list(Some(other)));
                }
                assert forall|other: int| #[trigger]
                    before.waiting.is_listed(other) implies self.waiting.list(Some(other))
                    == before.waiting.list(Some(other)) by {
                    assert(before.waiting.is_list(before.waiting.place(other).under));
                    assert(self.waiting.is_list(Some(other)));
                    assert(without.is_list(Some(other)));
                }
                assert forall|other: int| #[trigger]
                    before.waiting.is_listed(other) && other != cell implies self.waiting.place(
                    other,
                ).under == before.waiting.place(other).under by {
                    assert(without.is_listed(other));
                }
                self.lemma_groups_after_moving(before, cell as int);
                self.lemma_consistent_with_groups(before);
            }
        }
    }

    /// Moves the refused task of the line behind the first task of an earlier group that waits for the same change, if there is one.
    #[verifier::spinoff_prover]
    pub(crate) fn join_earlier_group(
        &mut self,
        core_index: u64,
        cell: usize,
        previous: Option<usize>,
    ) -> (joined: bool)
        requires
            old(self).is_consistent(),
            old(self).waiting.is_in_line(cell as int),
            previous == cell_before(
                old(self).waiting.list(None),
                old(self).waiting.place(cell as int).index,
            ),
            old(self).cells@[cell as int] is Some,
            old(self).waiting.list(Some(cell as int)).len() == 0,
        ensures
            final(self).is_consistent(),
            *final(self) == (Line {
                waiting: final(self).waiting,
                keys: final(self).keys,
                ..*old(self)
            }),
            joined ==> final(self).waiting.list(None) == old(self).waiting.list(None).remove(
                old(self).waiting.place(cell as int).index,
            ) && forall|statement: CellStatement| #[trigger]
                old(self).is_true_of_first_groups(
                    statement,
                    old(self).waiting.place(cell as int).index,
                ) && statement(cell as int) ==> final(self).is_true_of_first_groups(
                    statement,
                    old(self).waiting.place(cell as int).index,
                ),
            !joined ==> *final(self) == *old(self),
        no_unwind
    {
        let ghost at = self.waiting.place(cell as int).index;
        let ghost before = *self;
        let ghost line = self.waiting.list(None);
        proof {
            assert(before.waiting.is_list(None));
            before.lemma_cell_in_list(None, at);
        }
        let mut current = self.waiting.first(None);
        let ghost mut index: int = 0;
        let mut looks_left = MOST_GROUPS_TO_JOIN;
        while looks_left > u32::MIN
            invariant
                before == *old(self),
                *self == before,
                before.is_consistent(),
                line == before.waiting.list(None),
                before.waiting.is_list(None),
                0 <= at < line.len(),
                line[at] == cell,
                before.waiting.place(cell as int) == (CellPlace { under: None, index: at }),
                previous == cell_before(line, at),
                cell < before.cells_made,
                before.cells@[cell as int] is Some,
                before.waiting.list(Some(cell as int)).len() == 0,
                0 <= index <= at,
                current == Some(line[index] as usize),
            decreases looks_left,
        {
            let first = match current {
                Some(first) => first,
                None => return false,
            };
            if first == cell {
                return false;
            }
            proof {
                before.lemma_cell_in_list(None, index);
                assert(index != at);
                assert(before.model().has_consistent_sizes());
            }
            if has_key_that_refuses_core(&self.keys[first], core_index) && self.check_can_join(
                first,
                cell,
            ) {
                self.join_behind(first, cell, previous);
                proof {
                    self.lemma_first_groups_with_joined_task(
                        before,
                        first as int,
                        index,
                        cell as int,
                        at,
                    );
                }
                return true;
            }
            current = self.waiting.find_next_cell(None, first);
            looks_left = looks_left - 1;
            proof {
                index = index + 1;
            }
        }
        false
    }

    /// Shows that a statement stays true of the first groups of the line when it is true of a task that joined one of them.
    proof fn lemma_first_groups_with_joined_task(
        self,
        before: Self,
        first: int,
        index: int,
        cell: int,
        at: int,
    )
        requires
            before.is_consistent(),
            0 <= index < at < before.waiting.list(None).len(),
            before.waiting.list(None)[at] == cell,
            before.waiting.list(None)[index] == first,
            before.waiting.list(Some(cell)).len() == 0,
            self.waiting.list(None) == before.waiting.list(None).remove(at),
            self.waiting.list(Some(first)) == before.waiting.list(Some(first)).push(cell)
                + before.waiting.list(Some(cell)),
            forall|other: int| #[trigger]
                before.waiting.is_listed(other) && other != cell && other != first
                    ==> self.waiting.list(Some(other)) == before.waiting.list(Some(other)),
        ensures
            forall|statement: CellStatement| #[trigger]
                before.is_true_of_first_groups(statement, at) && statement(cell)
                    ==> self.is_true_of_first_groups(statement, at),
    {
        reveal(Line::is_true_of_first_groups);
        let line = before.waiting.list(None);
        assert(before.waiting.is_list(None));
        assert forall|statement: CellStatement| #[trigger]
            before.is_true_of_first_groups(statement, at) && statement(
                cell,
            ) implies self.is_true_of_first_groups(statement, at) by {
            assert forall|other: int| 0 <= other < at implies self.is_true_of_group(
                statement,
                #[trigger] self.waiting.list(None)[other],
            ) by {
                assert(line.remove(at)[other] == line[other]);
                assert(before.is_true_of_group(statement, line[other]));
                before.lemma_cell_in_list(None, other);
                before.lemma_cell_in_list(None, at);
                if other != index {
                    before.lemma_cell_in_list(None, index);
                    assert(line[other] != first);
                } else {
                    let behind = self.waiting.list(Some(first));
                    let behind_before = before.waiting.list(Some(first));
                    assert forall|place: int| 0 <= place < behind.len() implies statement(
                        #[trigger] behind[place],
                    ) by {
                        if place < behind_before.len() {
                            assert(behind[place] == behind_before[place]);
                        }
                    }
                }
            }
        }
    }

    /// Sets the address space of the task's key to one that refuses the logical core, so that other tasks can wait behind the task.
    #[verifier::spinoff_prover]
    pub(crate) fn set_change_of_key(&mut self, cell: usize, core_index: u64)
        requires
            old(self).is_consistent(),
            cell < old(self).cells_made,
            old(self).cells@[cell as int] is Some,
            old(self).waiting.is_listed(cell as int),
            old(self).waiting.place(cell as int).under is None,
            old(self).waiting.list(Some(cell as int)).len() == 0,
        ensures
            final(self).is_consistent(),
            *final(self) == (Line { keys: final(self).keys, ..*old(self) }),
        no_unwind
    {
        let ghost before = *self;
        proof {
            assert(before.model().has_consistent_sizes());
        }
        if has_key_that_refuses_core(&self.keys[cell], core_index) {
            return;
        }
        let (capability, end) = match self.changes[cell].find_refusing_address_space(core_index) {
            Some(found) => found,
            None => return,
        };
        let ghost kernel_task = self.cells@[cell as int]->0.kernel_task;
        proof {
            assert(before.model().cells[cell as int] == Some(before.cells@[cell as int]->0));
            assert(before.model().waits_in_cell(cell as int));
            lemma_partial_is_of_machine::<Memory, _, _>(kernel_task, self.constant@.machine);
            before.changes@[cell as int].lemma_partial_is_at_a_start(
                capability,
                partial_address_spaces::<Memory, Tables>(kernel_task.memory_capabilities),
            );
            assert(before.relevant_indices@[cell as int].is_well_formed());
        }
        let mut refused_cores = RefusedCores::none();
        refused_cores.add(core_index);
        let turn = if self.relevant_indices[cell].len() > usize::MIN {
            Some(self.relevant_indices[cell].get(usize::MIN))
        } else {
            None
        };
        let key = GroupKey {
            turn,
            address_space: Some(ChangingAddressSpace { capability, end, refused_cores }),
        };
        set_value(&mut self.keys[cell], Some(key));
        proof {
            self.lemma_groups_with_new_key(before, cell as int);
            self.lemma_consistent_with_groups(before);
        }
    }

    /// Shows that the groups are consistent with another key at a task of the line that no other one waits behind.
    pub(crate) proof fn lemma_groups_with_new_key(self, before: Self, cell: int)
        requires
            before.has_consistent_groups(),
            before.waiting.is_listed(cell),
            before.waiting.place(cell).under is None,
            before.waiting.list(Some(cell)).len() == 0,
            0 <= cell < before.cells@.len(),
            self == (Line { keys: self.keys, ..before }),
            self.keys@ == before.keys@.update(cell, self.keys@[cell]),
            self.keys@[cell] matches Some(key) ==> before.has_turn_of_key(cell, key)
                && key.is_of_machine(before.constant@.machine),
        ensures
            self.has_consistent_groups(),
    {
        assert(self.model() =~= before.model());
        assert forall|other: int| #[trigger]
            self.waiting.is_listed(other) implies self.is_well_placed(other) by {
            assert(before.waiting.is_listed(other));
            assert(before.is_well_placed(other));
            assert(forall|turn: u64|
                before.needs_turn(other, turn) == self.needs_turn(other, turn));
            if self.waiting.place(other).under is Some {
                let above = self.waiting.place(other).under->0;
                assert(before.waiting.is_list(Some(above)));
                assert(above != cell);
                if before.waiting.is_listed(above) {
                    let key = before.keys@[above]->0;
                    assert(before.has_key(other, key) == self.has_key(other, key));
                } else {
                    let turn = before.keys@[other]->0.turn->0;
                    assert(before.is_keeper(above, turn) == self.is_keeper(above, turn));
                }
            }
        }
        assert forall|other: int| 0 <= other < self.cells@.len() implies ((
        #[trigger] self.keys@[other]) matches Some(key) ==> key.is_of_machine(
            self.constant@.machine,
        )) by {
            assert(before.keys@[other] matches Some(key) ==> key.is_of_machine(
                self.constant@.machine,
            ));
        }
        assert forall|other: int|
            0 <= other < self.cells@.len() implies #[trigger] self.waiting.is_listed(other) == (
        self.model().cells[other] is Some) by {
            assert(before.waiting.is_listed(other) == (before.model().cells[other] is Some));
        }
    }
}

} // verus!
