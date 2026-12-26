// Where the access turns are: of each access turn that the scheduler made, the line and the given tasks have all of it together.
use vstd::prelude::*;
use wcontainers_machine_owned::CoreIndex;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_write_logs::memory_allocation::AccessTurnLoc;
use wcontainers_task_scheduler::*;

use crate::model::*;
use crate::turns::*;

verus! {

pub(crate) open spec fn sum_of(fractions: Seq<real>) -> real
    decreases fractions.len(),
{
    if fractions.len() == 0 {
        0real
    } else {
        sum_of(fractions.drop_last()) + fractions.last()
    }
}

/// Shows that a sum changes by as much as one of its fractions does.
proof fn lemma_sum_with_other_fraction(fractions: Seq<real>, index: int, fraction: real)
    requires
        0 <= index < fractions.len(),
    ensures
        sum_of(fractions.update(index, fraction)) == sum_of(fractions) - fractions[index]
            + fraction,
    decreases fractions.len(),
{
    let updated = fractions.update(index, fraction);
    if index == fractions.len() - 1 {
        assert(updated.drop_last() =~= fractions.drop_last());
    } else {
        assert(updated.drop_last() =~= fractions.drop_last().update(index, fraction));
        lemma_sum_with_other_fraction(fractions.drop_last(), index, fraction);
    }
}

/// Shows that fractions that are all 0 have the sum 0.
proof fn lemma_sum_of_no_fractions(fractions: Seq<real>)
    requires
        forall|index: int| 0 <= index < fractions.len() ==> #[trigger] fractions[index] == 0real,
    ensures
        sum_of(fractions) == 0real,
    decreases fractions.len(),
{
    if fractions.len() > 0 {
        assert forall|index: int|
            0 <= index < fractions.drop_last().len() implies #[trigger] fractions.drop_last()[index]
            == 0real by {
            assert(fractions.drop_last()[index] == fractions[index]);
        }
        lemma_sum_of_no_fractions(fractions.drop_last());
        assert(fractions.last() == fractions[fractions.len() - 1]);
    }
}

/// Shows that fractions of which none is negative have a sum that is not either, and not less than two of them together.
proof fn lemma_sum_of_fractions(fractions: Seq<real>, first: int, second: int)
    requires
        forall|index: int| 0 <= index < fractions.len() ==> 0real <= #[trigger] fractions[index],
    ensures
        0real <= sum_of(fractions),
        0 <= first < fractions.len() ==> fractions[first] <= sum_of(fractions),
        0 <= first < fractions.len() && 0 <= second < fractions.len() && first != second
            ==> fractions[first] + fractions[second] <= sum_of(fractions),
    decreases fractions.len(),
{
    if fractions.len() > 0 {
        let last = fractions.len() - 1;
        let shorter = fractions.drop_last();
        assert forall|index: int| 0 <= index < shorter.len() implies 0real
            <= #[trigger] shorter[index] by {
            assert(shorter[index] == fractions[index]);
        }
        lemma_sum_of_fractions(
            shorter,
            if first == last {
                second
            } else {
                first
            },
            second,
        );
    }
}

impl<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
> LineModel<Memory, Tables, ProcessorState, Preempter> {
    /// The access turns that the entry's given task needs.
    pub(crate) open spec fn relevant_in_entry(self, entry: int) -> Set<AccessTurnLoc> {
        self.credits.index(self.given_cells[entry] as nat).relevant_turns
    }

    /// The fraction of the access turn that the entry's given task has.
    pub(crate) open spec fn fraction_in_entry(self, entry: int, turn: AccessTurnLoc) -> real {
        if self.relevant_in_entry(entry).contains(turn) {
            self.credits.index(self.given_cells[entry] as nat).owned_turns.index(turn)
        } else {
            0real
        }
    }

    /// The fraction of the access turn that each given task with an entry has.
    pub(crate) open spec fn given_fractions(self, turn: AccessTurnLoc) -> Seq<real> {
        Seq::new(self.given_count, |entry: int| self.fraction_in_entry(entry, turn))
    }

    /// What the line and the given tasks have of the access turn together.
    pub(crate) open spec fn accounted_fraction(
        self,
        kept_turns: Map<AccessTurnLoc, real>,
        turn: AccessTurnLoc,
    ) -> real {
        fraction_of(kept_turns, turn) + sum_of(self.given_fractions(turn))
    }

    /// Whether the line and the given tasks have all of each access turn, and the line has a part of each that is not given whole.
    pub(crate) open spec fn accounts_for_every_turn(
        self,
        kept_turns: Map<AccessTurnLoc, real>,
    ) -> bool {
        &&& kept_turns.dom().subset_of(self.made_turns)
        &&& forall|turn: AccessTurnLoc| #[trigger]
            kept_turns.contains_key(turn) ==> 0real < kept_turns.index(turn)
        &&& forall|turn: AccessTurnLoc| #[trigger]
            self.made_turns.contains(turn) ==> self.accounted_fraction(kept_turns, turn) == 1real
        &&& forall|entry: int, turn: AccessTurnLoc|
            0 <= entry < self.given_count && #[trigger] self.relevant_in_entry(entry).contains(turn)
                && !self.given_tasks[entry]->0.serial_turns.contains(turn)
                ==> kept_turns.contains_key(turn)
        &&& forall|cell: nat, turn: AccessTurnLoc|
            self.credits.contains_key(cell) && #[trigger] self.credits.index(
                cell,
            ).relevant_turns.contains(turn) ==> self.made_turns.contains(turn)
    }

    /// Shows that lines whose given tasks have the same fractions account for the same fraction of the access turn.
    pub(crate) proof fn lemma_same_given_fractions(
        self,
        before: LineModel<Memory, Tables, ProcessorState, Preempter>,
        turn: AccessTurnLoc,
    )
        requires
            self.given_count == before.given_count,
            forall|entry: int|
                0 <= entry < before.given_count ==> #[trigger] self.fraction_in_entry(entry, turn)
                    == before.fraction_in_entry(entry, turn),
        ensures
            self.given_fractions(turn) == before.given_fractions(turn),
    {
        assert forall|entry: int|
            0 <= entry < before.given_count implies #[trigger] self.given_fractions(turn)[entry]
            == before.given_fractions(turn)[entry] by {
            assert(self.fraction_in_entry(entry, turn) == before.fraction_in_entry(entry, turn));
        }
        assert(self.given_fractions(turn) =~= before.given_fractions(turn));
    }

    /// Shows that the access turns stay where they are after a step that changes no given task and no cell's access turns.
    pub(crate) proof fn lemma_turns_stay(
        self,
        before: LineModel<Memory, Tables, ProcessorState, Preempter>,
        kept_turns: Map<AccessTurnLoc, real>,
    )
        requires
            before.accounts_for_every_turn(kept_turns),
            self.given_count == before.given_count,
            self.given_cells == before.given_cells,
            self.given_tasks == before.given_tasks,
            self.credits == before.credits,
            self.made_turns == before.made_turns,
        ensures
            self.accounts_for_every_turn(kept_turns),
    {
        assert forall|turn: AccessTurnLoc| #[trigger]
            self.made_turns.contains(turn) implies self.accounted_fraction(kept_turns, turn)
            == 1real by {
            assert forall|entry: int|
                0 <= entry < before.given_count implies #[trigger] self.fraction_in_entry(
                entry,
                turn,
            ) == before.fraction_in_entry(entry, turn) by {}
            self.lemma_same_given_fractions(before, turn);
        }
        assert forall|entry: int, turn: AccessTurnLoc|
            0 <= entry < self.given_count && #[trigger] self.relevant_in_entry(entry).contains(turn)
                && !self.given_tasks[entry]->0.serial_turns.contains(
                turn,
            ) implies kept_turns.contains_key(turn) by {
            assert(before.relevant_in_entry(entry).contains(turn));
        }
    }

    /// Shows that the line keeps all of an access turn exactly when no given task has it.
    pub(crate) proof fn lemma_whole_turn_is_kept(
        self,
        turn: AccessTurnLoc,
        kept_turns: Map<AccessTurnLoc, real>,
    )
        requires
            self.is_consistent(),
            self.accounts_for_every_turn(kept_turns),
            self.made_turns.contains(turn),
        ensures
            (fraction_of(kept_turns, turn) == 1real) == (forall|entry: int|
                0 <= entry < self.given_count ==> !(#[trigger] self.relevant_in_entry(
                    entry,
                )).contains(turn)),
            fraction_of(kept_turns, turn) <= 1real,
    {
        let fractions = self.given_fractions(turn);
        assert(self.accounted_fraction(kept_turns, turn) == 1real);
        assert forall|entry: int| 0 <= entry < self.given_count implies {
            &&& 0real <= #[trigger] fractions[entry]
            &&& self.relevant_in_entry(entry).contains(turn) == (0real < fractions[entry])
        } by {
            self.lemma_fraction_in_entry(entry, turn);
        }
        lemma_sum_of_fractions(fractions, 0, 0);
        if forall|entry: int|
            0 <= entry < self.given_count ==> !(#[trigger] self.relevant_in_entry(entry)).contains(
                turn,
            ) {
            assert forall|entry: int|
                0 <= entry < fractions.len() implies #[trigger] fractions[entry] == 0real by {
                assert(!self.relevant_in_entry(entry).contains(turn));
            }
            lemma_sum_of_no_fractions(fractions);
        } else {
            let entry = choose|entry: int|
                0 <= entry < self.given_count && (#[trigger] self.relevant_in_entry(
                    entry,
                )).contains(turn);
            lemma_sum_of_fractions(fractions, entry, entry);
            assert(0real < fractions[entry]);
        }
    }

    /// Shows that a given task has a positive fraction of each access turn that it needs, all of each serial one of its dequeue, and none of any other.
    proof fn lemma_fraction_in_entry(self, entry: int, turn: AccessTurnLoc)
        requires
            self.is_consistent(),
            0 <= entry < self.given_count,
        ensures
            0real <= self.given_fractions(turn)[entry],
            self.relevant_in_entry(entry).contains(turn) == (0real < self.given_fractions(
                turn,
            )[entry]),
            self.relevant_in_entry(entry).contains(turn)
                && self.given_tasks[entry]->0.serial_turns.contains(turn) ==> self.given_fractions(
                turn,
            )[entry] == 1real,
    {
        assert(self.has_consistent_given_tasks());
        assert(self.has_every_relevant_turn_in_log());
        assert(self.is_given_in_entry(entry));
        assert(self.given_fractions(turn)[entry] == self.fraction_in_entry(entry, turn));
        let dequeued = self.log[self.given_positions[entry]]->Dequeued_task;
        assert(has_every_relevant_turn::<Memory, _, _, _>(dequeued));
        if self.relevant_in_entry(entry).contains(turn) {
            assert(self.credits.index(self.given_cells[entry] as nat).owned_turns.dom().contains(
                turn,
            ));
        }
    }

    /// Shows that a given task has all of an access turn exactly when the line keeps nothing of it, and that no other task has the turn then.
    pub(crate) proof fn lemma_turn_in_entry(
        self,
        entry: int,
        turn: AccessTurnLoc,
        kept_turns: Map<AccessTurnLoc, real>,
    )
        requires
            self.is_consistent(),
            self.accounts_for_every_turn(kept_turns),
            0 <= entry < self.given_count,
            self.relevant_in_entry(entry).contains(turn),
        ensures
            self.given_tasks[entry]->0.serial_turns.contains(turn) == !kept_turns.contains_key(
                turn,
            ),
            forall|other: int|
                0 <= other < self.given_count && other != entry
                    && #[trigger] self.relevant_in_entry(other).contains(turn)
                    ==> kept_turns.contains_key(turn),
    {
        broadcast use vstd::set::group_set_lemmas;

        let fractions = self.given_fractions(turn);
        assert(self.has_consistent_given_tasks());
        assert(self.has_every_relevant_turn_in_log());
        assert(self.is_given_in_entry(entry));
        assert(self.credits.contains_key(self.given_cells[entry] as nat));
        assert(self.made_turns.contains(turn));
        assert(self.accounted_fraction(kept_turns, turn) == 1real);
        assert forall|other: int| 0 <= other < self.given_count implies {
            &&& 0real <= #[trigger] fractions[other]
            &&& self.relevant_in_entry(other).contains(turn)
                && self.given_tasks[other]->0.serial_turns.contains(turn) ==> fractions[other]
                == 1real
        } by {
            self.lemma_fraction_in_entry(other, turn);
        }
        lemma_sum_of_fractions(fractions, entry, entry);
        assert forall|other: int|
            0 <= other < self.given_count && other != entry && #[trigger] self.relevant_in_entry(
                other,
            ).contains(turn) implies kept_turns.contains_key(turn) by {
            lemma_sum_of_fractions(fractions, entry, other);
        }
    }

    /// Shows that the line keeps a part of each access turn that a runnable task needs, and all of each serial one.
    pub(crate) proof fn lemma_line_keeps_relevant_turns(
        self,
        cell: int,
        core_index: CoreIndex,
        kept_turns: Map<AccessTurnLoc, real>,
    )
        requires
            self.is_consistent(),
            self.accounts_for_every_turn(kept_turns),
            0 <= cell < self.cells.len(),
            self.cells[cell] is Some,
            self.is_runnable_cell(cell, core_index),
        ensures
            ({
                let task = self.cells[cell]->0;
                forall|turn: AccessTurnLoc| #[trigger]
                    task.scheduling_parameters.state().relevant_turns.contains(turn)
                        ==> kept_turns.contains_key(turn) && (self.serial_turns.contains(turn)
                        ==> kept_turns.index(turn) == 1real)
            }),
    {
        let task = self.cells[cell]->0;
        assert(self.waits_in_cell(cell));
        assert forall|turn: AccessTurnLoc| #[trigger]
            task.scheduling_parameters.state().relevant_turns.contains(
                turn,
            ) implies kept_turns.contains_key(turn) && (self.serial_turns.contains(turn)
            ==> kept_turns.index(turn) == 1real) by {
            assert(cell < self.cells_made);
            assert(self.credits.contains_key(cell as nat));
            assert(self.credits.index(cell as nat).relevant_turns.contains(turn));
            assert(self.made_turns.contains(turn));
            if exists|entry: int|
                0 <= entry < self.given_count && #[trigger] self.relevant_in_entry(entry).contains(
                    turn,
                ) {
                let entry = choose|entry: int|
                    0 <= entry < self.given_count && #[trigger] self.relevant_in_entry(
                        entry,
                    ).contains(turn);
                assert(self.is_given_in_entry(entry));
                let other = self.given_tasks[entry]->0;
                assert(may_be_given_together(
                    task.scheduling_parameters.state().relevant_turns,
                    self.serial_turns,
                    other,
                ));
                assert(other.relevant_turns.contains(turn));
                assert(!self.serial_turns.contains(turn) && !other.serial_turns.contains(turn));
            } else {
                assert forall|entry: int|
                    0 <= entry < self.given_fractions(
                        turn,
                    ).len() implies #[trigger] self.given_fractions(turn)[entry] == 0real by {
                    assert(!self.relevant_in_entry(entry).contains(turn));
                }
                lemma_sum_of_no_fractions(self.given_fractions(turn));
            }
        }
    }

    /// Shows that a dequeue gives the dequeued task fractions of the access turns that it needs, which the line kept.
    pub(crate) proof fn lemma_turns_after_dequeue(
        self,
        line_index: int,
        core_index: CoreIndex,
        kept_turns: Map<AccessTurnLoc, real>,
    )
        requires
            self.is_consistent(),
            self.accounts_for_every_turn(kept_turns),
            0 <= line_index < self.line.len(),
            self.is_runnable_cell(self.line[line_index], core_index),
        ensures
            ({
                let cell = self.line[line_index];
                let scheduled = self.log[self.cell_positions[cell]]->Enqueued_task;
                let needed = self.credits.index(cell as nat).relevant_turns;
                let serial_turns = self.serial_turns_of(scheduled);
                let given = dequeued_fractions(kept_turns, needed, serial_turns);
                &&& needed.subset_of(kept_turns.dom())
                &&& are_given_fractions::<Memory, _, _, _>(given, scheduled, serial_turns)
                &&& self.model_dequeued(line_index, core_index, given).accounts_for_every_turn(
                    kept_after_dequeue(kept_turns, needed, serial_turns),
                )
            }),
    {
        broadcast use vstd::set::group_set_lemmas;

        let cell = self.line[line_index];
        let scheduled = self.log[self.cell_positions[cell]]->Enqueued_task;
        let needed = self.credits.index(cell as nat).relevant_turns;
        let serial_turns = self.serial_turns_of(scheduled);
        let given = dequeued_fractions(kept_turns, needed, serial_turns);
        let after = self.model_dequeued(line_index, core_index, given);
        let kept_after = kept_after_dequeue(kept_turns, needed, serial_turns);
        let entry = self.given_count as int;
        assert(self.has_well_formed_line());
        assert(self.cells[cell] is Some);
        assert(self.waits_in_cell(cell));
        assert(needed == scheduled.scheduling_parameters.state().relevant_turns);
        assert(has_every_relevant_turn::<Memory, _, _, _>(scheduled));
        self.lemma_line_keeps_relevant_turns(cell, core_index, kept_turns);
        assert(needed.subset_of(kept_turns.dom())) by {
            assert forall|turn: AccessTurnLoc|
                needed.contains(turn) implies kept_turns.dom().contains(turn) by {
                assert(kept_turns.contains_key(turn));
            }
        }
        assert forall|turn: AccessTurnLoc| #[trigger] needed.contains(turn) implies 0real
            < given.index(turn) && (serial_turns.contains(turn) ==> given.index(turn) == 1real) by {
            assert(kept_turns.contains_key(turn));
        }
        assert(given.dom() =~= needed);
        assert(are_given_fractions::<Memory, _, _, _>(given, scheduled, serial_turns));
        // Each given task before the dequeue has what it had.
        assert forall|other: int|
            0 <= other < self.given_count implies #[trigger] self.given_cells[other] != cell
            && after.given_cells[other] == self.given_cells[other] && after.given_tasks[other]
            == self.given_tasks[other] by {
            assert(self.is_given_in_entry(other));
        }
        if self.may_need_a_turn[cell] {
            assert(entry < self.cells.len()) by {
                assert(self.has_consistent_sizes());
            }
            assert(after.given_cells[entry] == cell);
            assert(after.relevant_in_entry(entry) == needed);
        } else {
            assert(needed.is_empty());
            assert(kept_after =~= kept_turns);
        }
        assert forall|turn: AccessTurnLoc| #[trigger]
            after.made_turns.contains(turn) implies after.accounted_fraction(kept_after, turn)
            == 1real by {
            assert(self.accounted_fraction(kept_turns, turn) == 1real);
            let fractions = after.given_fractions(turn);
            assert forall|other: int|
                0 <= other < self.given_count implies #[trigger] fractions[other]
                == self.given_fractions(turn)[other] by {
                assert(self.given_cells[other] != cell);
            }
            if self.may_need_a_turn[cell] {
                assert(fractions.drop_last() =~= self.given_fractions(turn));
                assert(fractions.last() == after.fraction_in_entry(entry, turn));
                if needed.contains(turn) {
                    assert(given.contains_key(turn));
                    assert(kept_turns.contains_key(turn));
                }
            } else {
                assert(fractions =~= self.given_fractions(turn));
            }
        }
        assert forall|other: int, turn: AccessTurnLoc|
            0 <= other < after.given_count && #[trigger] after.relevant_in_entry(other).contains(
                turn,
            ) && !after.given_tasks[other]->0.serial_turns.contains(
                turn,
            ) implies kept_after.contains_key(turn) by {
            if other < entry {
                assert(self.given_cells[other] != cell);
                assert(self.relevant_in_entry(other).contains(turn));
                assert(kept_turns.contains_key(turn));
                if needed.contains(turn) && serial_turns.contains(turn) {
                    // A task that needs a serial access turn is not dequeued while another has a fraction of it.
                    assert(self.is_given_in_entry(other));
                    assert(may_be_given_together(
                        self.cells[cell]->0.scheduling_parameters.state().relevant_turns,
                        self.serial_turns,
                        self.given_tasks[other]->0,
                    ));
                    assert(self.given_tasks[other]->0.relevant_turns.contains(turn));
                }
            } else {
                assert(needed.contains(turn));
                assert(kept_turns.contains_key(turn));
            }
        }
        assert forall|other: nat, turn: AccessTurnLoc|
            after.credits.contains_key(other) && #[trigger] after.credits.index(
                other,
            ).relevant_turns.contains(turn) implies after.made_turns.contains(turn) by {
            assert(self.credits.contains_key(other));
            assert(self.credits.index(other).relevant_turns.contains(turn));
        }
    }

    /// Shows that a given task has a fraction of each access turn's ownership that it needs, and of no other.
    pub(crate) proof fn lemma_given_task_has_turns(
        self,
        cell: int,
        kept_turns: Map<AccessTurnLoc, real>,
    )
        requires
            self.is_consistent(),
            self.accounts_for_every_turn(kept_turns),
            0 <= cell < self.cells_made,
            self.credits.index(cell as nat).dequeued_position is Some,
        ensures
            ({
                let given = self.credits.index(cell as nat);
                &&& given.owned_turns.dom() == given.relevant_turns
                &&& forall|turn: AccessTurnLoc| #[trigger]
                    given.relevant_turns.contains(turn) ==> 0real < given.owned_turns.index(turn)
            }),
    {
        broadcast use vstd::set::group_set_lemmas;

        let given = self.credits.index(cell as nat);
        let entry = self.given_index[cell] as int;
        assert(self.has_consistent_given_tasks());
        assert(self.is_given_in_entry(entry));
        let dequeued = self.log[self.given_positions[entry]]->Dequeued_task;
        assert(has_every_relevant_turn::<Memory, _, _, _>(dequeued)) by {
            assert(self.has_every_relevant_turn_in_log());
        }
        assert forall|turn: AccessTurnLoc| #[trigger]
            given.relevant_turns.contains(turn) implies 0real < given.owned_turns.index(turn) by {
            assert(given.owned_turns.contains_key(turn));
        }
    }

    /// Shows that the line keeps the fractions that a given task gave back.
    pub(crate) proof fn lemma_turns_after_receive(
        self,
        cell: int,
        kept_turns: Map<AccessTurnLoc, real>,
    )
        requires
            self.is_consistent(),
            self.accounts_for_every_turn(kept_turns),
            0 <= cell < self.cells_made,
            self.credits.index(cell as nat).dequeued_position is Some,
        ensures
            self.model_received(cell).accounts_for_every_turn(
                kept_after_receive(kept_turns, self.credits.index(cell as nat).owned_turns),
            ),
    {
        broadcast use vstd::set::group_set_lemmas;

        let after = self.model_received(cell);
        let given = self.credits.index(cell as nat);
        let needed = given.relevant_turns;
        let kept_after = kept_after_receive(kept_turns, given.owned_turns);
        let entry = self.given_index[cell] as int;
        let last = self.given_count - 1;
        assert(self.has_consistent_given_tasks());
        assert(self.credits.contains_key(cell as nat));
        self.lemma_given_task_has_turns(cell, kept_turns);
        // The entry of each given task after the step, as it was before.
        let was = |other: int|
            if other == entry {
                last
            } else {
                other
            };
        assert(self.is_given_in_entry(entry));
        assert(self.is_given_in_entry(last));
        assert(self.relevant_in_entry(entry) == needed);
        assert forall|other: int|
            0 <= other < after.given_count implies #[trigger] after.given_cells[other]
            == self.given_cells[was(other)] && self.given_cells[was(other)] != cell
            && after.given_tasks[other] == self.given_tasks[was(other)] by {
            assert(self.is_given_in_entry(was(other)));
        }
        assert forall|turn: AccessTurnLoc| #[trigger]
            after.made_turns.contains(turn) implies after.accounted_fraction(kept_after, turn)
            == 1real by {
            assert(self.made_turns.contains(turn));
            assert(self.accounted_fraction(kept_turns, turn) == 1real);
            let fractions = self.given_fractions(turn);
            let moved = fractions.update(entry, fractions[last]);
            assert(after.given_fractions(turn) =~= moved.drop_last()) by {
                assert forall|other: int|
                    0 <= other < after.given_count implies #[trigger] after.given_fractions(
                    turn,
                )[other] == moved.drop_last()[other] by {
                    assert(after.given_cells[other] == self.given_cells[was(other)]);
                    assert(self.given_cells[was(other)] != cell);
                    assert(after.fraction_in_entry(other, turn) == self.fraction_in_entry(
                        was(other),
                        turn,
                    ));
                }
            }
            lemma_sum_with_other_fraction(fractions, entry, fractions[last]);
            assert(moved.last() == fractions[last]);
            assert(fractions[entry] == self.fraction_in_entry(entry, turn));
            assert(needed.contains(turn) == given.owned_turns.contains_key(turn));
            if !kept_after.contains_key(turn) {
                assert(!needed.contains(turn) && !kept_turns.contains_key(turn));
            }
        }
        assert forall|turn: AccessTurnLoc| #[trigger] kept_after.contains_key(turn) implies 0real
            < kept_after.index(turn) && after.made_turns.contains(turn) by {
            assert(needed.contains(turn) == given.owned_turns.contains_key(turn));
            if needed.contains(turn) {
                assert(0real < given.owned_turns.index(turn));
            } else {
                assert(kept_turns.contains_key(turn));
            }
        }
        assert forall|other: int, turn: AccessTurnLoc|
            0 <= other < after.given_count && #[trigger] after.relevant_in_entry(other).contains(
                turn,
            ) && !after.given_tasks[other]->0.serial_turns.contains(
                turn,
            ) implies kept_after.contains_key(turn) by {
            assert(after.given_cells[other] == self.given_cells[was(other)]);
            assert(self.relevant_in_entry(was(other)).contains(turn));
            assert(kept_turns.contains_key(turn));
        }
        assert forall|other: nat, turn: AccessTurnLoc|
            after.credits.contains_key(other) && #[trigger] after.credits.index(
                other,
            ).relevant_turns.contains(turn) implies after.made_turns.contains(turn) by {
            assert(self.credits.contains_key(other));
            assert(self.credits.index(other).relevant_turns.contains(turn));
        }
    }

    /// Shows that the access turns stay where they are after a step that changed which access turns an idle cell's task needs, or made the cell.
    pub(crate) proof fn lemma_turns_after_relevant_turns_changed(
        self,
        before: LineModel<Memory, Tables, ProcessorState, Preempter>,
        cell: nat,
        kept_turns: Map<AccessTurnLoc, real>,
    )
        requires
            before.is_consistent(),
            before.accounts_for_every_turn(kept_turns),
            before.credits.contains_key(cell) ==> before.credits.index(
                cell,
            ).dequeued_position is None,
            self.credits == before.credits.insert(cell, self.credits.index(cell)),
            self.credits.index(cell).relevant_turns.subset_of(self.made_turns),
            self.given_count == before.given_count,
            self.given_cells == before.given_cells,
            self.given_tasks == before.given_tasks,
            self.made_turns == before.made_turns,
        ensures
            self.accounts_for_every_turn(kept_turns),
    {
        assert forall|entry: int|
            0 <= entry < before.given_count implies #[trigger] before.given_cells[entry]
            != cell by {
            assert(before.is_given_in_entry(entry));
            assert(before.credits.contains_key(before.given_cells[entry] as nat));
        }
        assert forall|turn: AccessTurnLoc| #[trigger]
            self.made_turns.contains(turn) implies self.accounted_fraction(kept_turns, turn)
            == 1real by {
            assert forall|entry: int|
                0 <= entry < before.given_count implies #[trigger] self.fraction_in_entry(
                entry,
                turn,
            ) == before.fraction_in_entry(entry, turn) by {
                assert(before.given_cells[entry] != cell);
            }
            self.lemma_same_given_fractions(before, turn);
        }
        assert forall|entry: int, turn: AccessTurnLoc|
            0 <= entry < self.given_count && #[trigger] self.relevant_in_entry(entry).contains(turn)
                && !self.given_tasks[entry]->0.serial_turns.contains(
                turn,
            ) implies kept_turns.contains_key(turn) by {
            assert(before.given_cells[entry] != cell);
            assert(before.relevant_in_entry(entry).contains(turn));
        }
        assert forall|other: nat, turn: AccessTurnLoc|
            self.credits.contains_key(other) && #[trigger] self.credits.index(
                other,
            ).relevant_turns.contains(turn) implies self.made_turns.contains(turn) by {
            if other != cell {
                assert(before.credits.contains_key(other));
                assert(before.credits.index(other).relevant_turns.contains(turn));
            }
        }
    }

    /// Shows that the line has all of a new access turn, and that no task needs it yet.
    pub(crate) proof fn lemma_turns_after_turn_made(
        self,
        made: AccessTurnLoc,
        kept_turns: Map<AccessTurnLoc, real>,
    )
        requires
            self.is_consistent(),
            self.accounts_for_every_turn(kept_turns),
            !self.made_turns.contains(made),
        ensures
            (LineModel {
                made_turns: self.made_turns.insert(made),
                ..self
            }).accounts_for_every_turn(kept_turns.insert(made, 1real)),
    {
        broadcast use vstd::set::group_set_lemmas;

        let after = LineModel { made_turns: self.made_turns.insert(made), ..self };
        let kept_after = kept_turns.insert(made, 1real);
        assert(!kept_turns.contains_key(made)) by {
            if kept_turns.contains_key(made) {
                assert(kept_turns.dom().contains(made));
            }
        }
        assert forall|entry: int|
            0 <= entry < self.given_count implies !#[trigger] self.relevant_in_entry(
            entry,
        ).contains(made) by {
            assert(self.is_given_in_entry(entry));
            assert(self.credits.contains_key(self.given_cells[entry] as nat));
        }
        assert forall|turn: AccessTurnLoc| #[trigger]
            after.made_turns.contains(turn) implies after.accounted_fraction(kept_after, turn)
            == 1real by {
            assert forall|entry: int|
                0 <= entry < self.given_count implies #[trigger] after.fraction_in_entry(
                entry,
                turn,
            ) == self.fraction_in_entry(entry, turn) by {}
            after.lemma_same_given_fractions(self, turn);
            if turn == made {
                assert forall|entry: int|
                    0 <= entry < self.given_fractions(
                        turn,
                    ).len() implies #[trigger] self.given_fractions(turn)[entry] == 0real by {
                    assert(!self.relevant_in_entry(entry).contains(made));
                }
                lemma_sum_of_no_fractions(self.given_fractions(turn));
            } else {
                assert(self.made_turns.contains(turn));
            }
        }
        assert forall|entry: int, turn: AccessTurnLoc|
            0 <= entry < after.given_count && #[trigger] after.relevant_in_entry(entry).contains(
                turn,
            ) && !after.given_tasks[entry]->0.serial_turns.contains(
                turn,
            ) implies kept_after.contains_key(turn) by {
            assert(self.relevant_in_entry(entry).contains(turn));
        }
    }
}

} // verus!
