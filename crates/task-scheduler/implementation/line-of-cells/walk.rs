// The walk along the line of groups to a task that a logical core can run, and what it leaves behind: groups under the given tasks that keep them waiting, and tasks behind the first one that waits for the same change.
use vstd::prelude::*;

use crate::groups::CellStatement;
use crate::*;

verus! {

/// The result of a look at the line for a logical core that is about to sleep.
pub(crate) enum Look {
    /// A task that the core may run, and was not refused, or one that another core has out for a moment.
    Task,
    /// No such task, but one that only needs access turns that other tasks have.
    OnlyTurnsLacked,
    Nothing,
}

/// The facts that decide which waiting logical cores the enqueue of a task wakes.
pub(crate) struct EnqueuedTask {
    pub(crate) cell: usize,
    /// The ticket of the enqueue, which a later enqueue of the same task changes.
    pub(crate) ticket: u64,
    pub(crate) cores: AllowedCores,
    pub(crate) returned_turns: ReturnedTurns,
}

/// The access turns that came back from a task, by whether a waiting task may have lacked one of them.
#[derive(Clone, Copy)]
pub(crate) enum ReturnedTurns {
    /// None that a waiting task lacked.
    NoneLacked,
    /// One that a waiting task may have lacked, and the line still lists all of them for the task.
    Listed {
        /// Whether one of these is parallel by now, which nobody lacks once a task has given all of it back.
        is_parallel_one_lacked: bool,
    },
    /// One that a waiting task may have lacked, and the task needs others now.
    Former,
}

/// The result of a check whether a waiting task lacks an access turn.
pub(crate) enum TurnWait {
    /// The task and its group wait under a given task from now on, and this is the cell that comes next in the line.
    UnderKeeper { next: Option<usize> },
    /// The task lacks one, and stays where it is.
    Lacks,
    /// The task may have all of them now.
    LacksNone,
}

impl<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
> Line<Memory, Tables, ProcessorState, Preempter> {
    /// Returns whether the logical core may still have to join an address space of the cell's task.
    fn refuses_core(&self, cell: usize, core_index: u64) -> bool
        requires
            self.is_consistent(),
            cell < self.cells@.len(),
        no_unwind
    {
        self.changes[cell].refuses_core(core_index) || has_key_that_refuses_core(
            &self.keys[cell],
            core_index,
        )
    }

    /// Returns whether the logical core may still have to join the address space of the group's key.
    fn refuses_core_as_group(&self, cell: usize, core_index: u64) -> bool
        requires
            self.is_consistent(),
            cell < self.cells@.len(),
        no_unwind
    {
        match &self.keys[cell] {
            Some(GroupKey { address_space: Some(address_space), .. }) => address_space.refuses_core(
                core_index,
            ) || self.changes[cell].refuses_join(core_index, &address_space.capability),
            _ => false,
        }
    }

    /// Hints whether a given task keeps the whole group of the cell waiting.
    fn has_keeper_of_group(&self, cell: usize) -> bool
        requires
            self.is_consistent(),
            cell < self.cells_made,
            self.waiting.is_listed(cell as int),
        no_unwind
    {
        match &self.keys[cell] {
            Some(GroupKey { turn: Some(turn), .. }) => {
                proof {
                    assert(self.is_well_placed(cell as int));
                    self.lemma_turn_with_index(cell as int, *turn);
                }
                self.find_keeper_of_turn(*turn).is_some()
            },
            _ => false,
        }
    }

    /// Hints whether a given task keeps a group waiting that the logical core could run otherwise.
    fn has_group_under_given_task(&self, core_index: u64) -> bool
        requires
            self.is_consistent(),
        no_unwind
    {
        let mut entry: usize = usize::MIN;
        while entry < self.given_count
            invariant
                self.is_consistent(),
            decreases self.given_count - entry,
        {
            proof {
                assert(self.model().has_consistent_sizes());
                assert(self.model().has_consistent_given_tasks());
                assert(self.model().is_given_in_entry(entry as int));
            }
            let above = self.given_cells[entry];
            assert(self.waiting.is_list(Some(above as int)));
            let ghost groups = self.waiting.list(Some(above as int));
            let ghost mut index: int = 0;
            let mut current = self.waiting.first(Some(above));
            loop
                invariant
                    self.is_consistent(),
                    self.waiting.is_list(Some(above as int)),
                    groups == self.waiting.list(Some(above as int)),
                    0 <= index <= groups.len(),
                    current == cell_at(groups, index),
                decreases groups.len() - index,
            {
                let cell = match current {
                    Some(cell) => cell,
                    None => break,
                };
                proof {
                    self.lemma_cell_in_list(Some(above as int), index);
                }
                let may_run_here = match &self.cells[cell] {
                    Some(task) => task.scheduling_parameters.cores.allows(core_index),
                    None => true,
                };
                if (may_run_here || self.waiting.first(Some(cell)).is_some()) && !self.refuses_core(
                    cell,
                    core_index,
                ) {
                    return true;
                }
                current = self.waiting.find_next_cell(Some(above), cell);
                proof {
                    index = index + 1;
                }
            }
            entry += 1;
        }
        false
    }

    /// Returns whether the logical core may run a task of the line now, or only once access turns are back.
    pub(crate) fn look_for_task(&self, core_index: u64) -> Look
        requires
            self.is_consistent(),
        no_unwind
    {
        let mut are_only_turns_lacked = false;
        assert(self.waiting.is_list(None));
        let ghost line = self.waiting.list(None);
        let ghost mut index: int = 0;
        let mut current = self.waiting.first(None);
        loop
            invariant
                self.is_consistent(),
                self.waiting.is_list(None),
                line == self.waiting.list(None),
                0 <= index <= line.len(),
                current == cell_at(line, index),
            decreases line.len() - index,
        {
            let cell = match current {
                Some(cell) => cell,
                None => break,
            };
            proof {
                self.lemma_cell_in_list(None, index);
                assert(self.model().has_consistent_sizes());
            }
            match &self.cells[cell] {
                Some(task) => {
                    proof {
                        assert(self.model().cells[cell as int] == Some(*task));
                    }
                    if task.scheduling_parameters.cores.allows(core_index) && !self.refuses_core(
                        cell,
                        core_index,
                    ) {
                        if self.find_keeper(cell).is_none() {
                            return Look::Task;
                        }
                        are_only_turns_lacked = true;
                    }
                },
                None => return Look::Task,
            }
            assert(self.waiting.is_list(Some(cell as int)));
            if self.waiting.first(Some(cell)).is_some() && !self.refuses_core_as_group(
                cell,
                core_index,
            ) {
                if !self.has_keeper_of_group(cell) {
                    return Look::Task;
                }
                are_only_turns_lacked = true;
            }
            current = self.waiting.find_next_cell(None, cell);
            proof {
                index = index + 1;
            }
        }
        if are_only_turns_lacked || self.has_group_under_given_task(core_index) {
            Look::OnlyTurnsLacked
        } else {
            Look::Nothing
        }
    }

    /// Returns the cell after the previous one in the line, or the first cell.
    fn find_next_in_line(&self, previous: Option<usize>) -> (next: Option<usize>)
        requires
            self.waiting.is_well_formed(),
            previous matches Some(earlier) ==> self.waiting.is_in_line(earlier as int),
        ensures
            next == cell_at(self.waiting.list(None), self.waiting.index_after(previous)),
        no_unwind
    {
        assert(self.waiting.is_list(None));
        match previous {
            None => self.waiting.first(None),
            Some(earlier) => self.waiting.find_next_cell(None, earlier),
        }
    }

    /// Moves the group of the line under a given task when its first task lacks an access turn.
    #[verifier::spinoff_prover]
    pub(crate) fn wait_for_turn(&mut self, cell: usize, previous: Option<usize>) -> (waits:
        TurnWait)
        requires
            old(self).is_consistent(),
            old(self).waiting.is_in_line(cell as int),
            previous == cell_before(
                old(self).waiting.list(None),
                old(self).waiting.place(cell as int).index,
            ),
            old(self).cells@[cell as int] is Some,
        ensures
            final(self).is_consistent(),
            *final(self) == (Line {
                waiting: final(self).waiting,
                keys: final(self).keys,
                ..*old(self)
            }),
            match waits {
                TurnWait::UnderKeeper { next } => {
                    &&& final(self).keeps_first_groups(
                        *old(self),
                        old(self).waiting.place(cell as int).index,
                    )
                    &&& next == cell_at(
                        final(self).waiting.list(None),
                        old(self).waiting.place(cell as int).index,
                    )
                    &&& previous == cell_before(
                        final(self).waiting.list(None),
                        old(self).waiting.place(cell as int).index,
                    )
                },
                TurnWait::Lacks => {
                    &&& *final(self) == *old(self)
                    &&& forall|core_index: CoreIndex|
                        !#[trigger] old(self).model().is_runnable_cell(cell as int, core_index)
                },
                TurnWait::LacksNone => {
                    &&& *final(self) == *old(self)
                    &&& old(self).model().may_join_given_tasks(cell as int)
                },
            },
        no_unwind
    {
        let ghost at = self.waiting.place(cell as int).index;
        let ghost before = *self;
        let ghost line = self.waiting.list(None);
        proof {
            assert(before.waiting.is_list(None));
            before.lemma_cell_in_list(None, at);
            assert(before.model().has_consistent_sizes());
            assert(before.model().cells[cell as int] == Some(before.cells@[cell as int]->0));
        }
        // A task that needs no access turn is compared with no given task.
        if !self.needs_a_turn(cell) {
            assert(before.model().waits_in_cell(cell as int));
            return TurnWait::LacksNone;
        }
        let turn = match &self.keys[cell] {
            Some(GroupKey { turn: Some(turn), .. }) => Some(*turn),
            _ => None,
        };
        if let Some(turn) = turn {
            proof {
                assert(before.is_well_placed(cell as int));
                before.lemma_turn_with_index(cell as int, turn);
            }
            if let Some(entry) = self.find_keeper_of_turn(turn) {
                self.park(cell, previous, entry);
                proof {
                    lemma_shorter_line_before(line, at);
                }
                let next = self.find_next_in_line(previous);
                return TurnWait::UnderKeeper { next };
            }
        }
        let (entry, turn) = match self.find_keeper(cell) {
            Some(found) => found,
            None => return TurnWait::LacksNone,
        };
        if let Some(rest) = self.split_rest(cell) {
            let ghost split = *self;
            proof {
                assert(split.waiting.list(None)[at + 1] == rest);
                assert(split.waiting.list(None)[at] == cell);
            }
            self.move_by_ticket(rest, Some(cell));
            proof {
                assert(split.waiting.list(None)[at] == cell);
                assert(self.waiting.list(None)[at] == cell);
                lemma_first_groups_twice(*self, split, before, at + 1, at);
                assert(self.waiting.list(Some(cell as int)).len() == 0);
            }
        }
        let ghost alone = *self;
        proof {
            assert(alone.waiting.is_list(None));
            alone.lemma_cell_in_list(None, at);
            if at > 0 {
                assert(alone.waiting.list(None)[at - 1] == line[at - 1]);
            }
        }
        self.set_turn_of_key(cell, turn);
        let ghost keyed = *self;
        self.park(cell, previous, entry);
        proof {
            lemma_shorter_line_before(keyed.waiting.list(None), at);
            lemma_first_groups_twice(*self, keyed, before, at, at);
        }
        let next = self.find_next_in_line(previous);
        TurnWait::UnderKeeper { next }
    }

    /// Sets the access turn of the task's key, behind which no other task waits.
    fn set_turn_of_key(&mut self, cell: usize, turn: u64)
        requires
            old(self).is_consistent(),
            cell < old(self).cells@.len(),
            old(self).waiting.is_listed(cell as int),
            old(self).waiting.place(cell as int).under is None,
            old(self).waiting.list(Some(cell as int)).len() == 0,
            old(self).needs_turn(cell as int, turn),
        ensures
            final(self).is_consistent(),
            *final(self) == (Line { keys: final(self).keys, ..*old(self) }),
            final(self).keys@[cell as int] matches Some(key) && key.turn == Some(turn),
        no_unwind
    {
        let ghost before = *self;
        let mut former = None;
        core::mem::swap(&mut self.keys[cell], &mut former);
        let address_space = match former {
            Some(GroupKey { address_space, .. }) => address_space,
            None => None,
        };
        set_value(&mut self.keys[cell], Some(GroupKey { turn: Some(turn), address_space }));
        proof {
            assert(before.keys@[cell as int] matches Some(key) ==> key.is_of_machine(
                before.constant@.machine,
            ));
            assert(self.keys@ =~= before.keys@.update(cell as int, self.keys@[cell as int]));
            self.lemma_groups_with_new_key(before, cell as int);
            self.lemma_consistent_with_groups(before);
        }
    }

    /// Shows that the groups are consistent when only the logical cores that groups' changes refuse differ.
    proof fn lemma_groups_with_other_refused_cores(self, before: Self)
        requires
            before.has_consistent_groups(),
            self == (Line { keys: self.keys, ..before }),
            self.keys@.len() == before.keys@.len(),
            forall|cell: int|
                0 <= cell < before.keys@.len() ==> has_same_facts(
                    #[trigger] self.keys@[cell],
                    before.keys@[cell],
                ),
        ensures
            self.has_consistent_groups(),
    {
        assert(self.model() =~= before.model());
        assert forall|cell: int| #[trigger]
            self.waiting.is_listed(cell) implies self.is_well_placed(cell) by {
            assert(before.waiting.is_listed(cell));
            assert(before.is_well_placed(cell));
            assert(has_same_facts(self.keys@[cell], before.keys@[cell]));
            assert(forall|turn: u64| before.needs_turn(cell, turn) == self.needs_turn(cell, turn));
            if self.waiting.place(cell).under is Some {
                let above = self.waiting.place(cell).under->0;
                assert(before.waiting.is_list(Some(above)));
                if before.waiting.is_listed(above) {
                    assert(has_same_facts(self.keys@[above], before.keys@[above]));
                    assert(before.has_key(cell, before.keys@[above]->0));
                    assert(self.has_key(cell, self.keys@[above]->0));
                } else {
                    let turn = before.keys@[cell]->0.turn->0;
                    assert(before.is_keeper(above, turn) == self.is_keeper(above, turn));
                }
            }
        }
        assert forall|cell: int| 0 <= cell < self.cells@.len() implies ((
        #[trigger] self.keys@[cell]) matches Some(key) ==> key.is_of_machine(
            self.constant@.machine,
        )) by {
            assert(has_same_facts(self.keys@[cell], before.keys@[cell]));
            assert(before.keys@[cell] matches Some(key) ==> key.is_of_machine(
                self.constant@.machine,
            ));
        }
        assert forall|cell: int|
            0 <= cell < self.cells@.len() implies #[trigger] self.waiting.is_listed(cell) == (
        self.model().cells[cell] is Some) by {
            assert(before.waiting.is_listed(cell) == (before.model().cells[cell] is Some));
        }
    }

    /// Adds the logical core to those that have to join the address space for which the group waits.
    fn refuse_group(&mut self, cell: usize, core_index: u64)
        requires
            old(self).is_consistent(),
            cell < old(self).cells@.len(),
        ensures
            final(self).is_consistent(),
            *final(self) == (Line { keys: final(self).keys, ..*old(self) }),
        no_unwind
    {
        let ghost before = *self;
        if let Some(GroupKey { address_space: Some(address_space), .. }) = &mut self.keys[cell] {
            address_space.refused_cores.add(core_index);
        }
        proof {
            assert forall|other: int| 0 <= other < before.keys@.len() implies has_same_facts(
                #[trigger] self.keys@[other],
                before.keys@[other],
            ) by {
                if other != cell {
                    assert(self.keys@[other] == before.keys@[other]);
                }
            }
            self.lemma_groups_with_other_refused_cores(before);
            self.lemma_consistent_with_groups(before);
        }
    }

    /// Splits the tasks behind the first one off as a group, and calls the waiting logical cores that may run its first task.
    #[verifier::spinoff_prover]
    fn release_rest(&mut self, cell: usize, waiting_cores: &WaitingCores, is_one_called: &mut bool)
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
            final(self).keeps_first_groups(*old(self), old(self).waiting.place(cell as int).index),
            old(self).waiting.place(cell as int).index < final(self).waiting.list(None).len(),
            final(self).waiting.list(None)[old(self).waiting.place(cell as int).index] == cell,
            final(self).waiting.list(Some(cell as int)).len() == 0,
        no_unwind
    {
        let ghost at = self.waiting.place(cell as int).index;
        let ghost before = *self;
        if let Some(rest) = self.split_rest(cell) {
            let ghost split = *self;
            proof {
                assert(split.waiting.list(None)[at + 1] == rest);
                assert(split.waiting.list(None)[at] == cell);
            }
            self.move_by_ticket(rest, Some(cell));
            proof {
                assert(self.waiting.list(None)[at] == cell);
                lemma_first_groups_twice(*self, split, before, at + 1, at);
            }
            self.call_cores_for(rest, waiting_cores, is_one_called);
        }
    }

    /// Calls the waiting logical cores that may run the task of the cell.
    fn call_cores_for(&self, cell: usize, waiting_cores: &WaitingCores, is_one_called: &mut bool)
        requires
            self.is_consistent(),
            cell < self.cells@.len(),
        no_unwind
    {
        if let Some(task) = &self.cells[cell] {
            if waiting_cores.call(
                task.scheduling_parameters.cores,
                &self.changes[cell],
                &self.keys[cell],
            ) {
                *is_one_called = true;
            }
        }
    }

    /// Calls the waiting logical cores that may run the enqueued task, unless it lacks an access turn, for which they wait then.
    fn call_cores_for_enqueued_task(
        &self,
        enqueued: &EnqueuedTask,
        waiting_cores: &WaitingCores,
        is_one_called: &mut bool,
    )
        requires
            self.is_consistent(),
            enqueued.cell < self.cells@.len(),
        no_unwind
    {
        let cell = enqueued.cell;
        if let Some(task) = &self.cells[cell] {
            proof {
                assert(self.model().has_consistent_sizes());
                assert(self.model().cells[cell as int] == Some(*task));
            }
            if self.find_keeper(cell).is_some() {
                waiting_cores.tell_of_turns(enqueued.cores, &self.changes[cell], &self.keys[cell]);
                return;
            }
        }
        // Another logical core may have the task out for a moment, and be refused it.

        if waiting_cores.call(enqueued.cores, &self.changes[cell], &self.keys[cell]) {
            *is_one_called = true;
        }
    }

    /// Checks whether a waiting task may have an access turn now that it lacked until the enqueued task gave the turn back.
    fn leaves_returned_turn_free(&self, enqueued: &EnqueuedTask, is_dequeued: bool) -> bool
        requires
            self.is_consistent(),
            enqueued.cell < self.cells@.len(),
        no_unwind
    {
        let is_parallel_one_lacked = match enqueued.returned_turns {
            ReturnedTurns::NoneLacked => return false,
            // The line has no list of them any more.
            ReturnedTurns::Former => return true,
            ReturnedTurns::Listed { is_parallel_one_lacked } => is_parallel_one_lacked,
        };
        let cell = enqueued.cell;
        proof {
            assert(self.model().has_consistent_sizes());
        }
        // The list may be another one once another logical core has dequeued the task.
        let is_list_kept = is_dequeued || (self.cells[cell].is_some() && self.tickets[cell]
            == enqueued.ticket);
        if !is_list_kept || cell >= self.cells_made {
            return true;
        }
        let indices = &self.relevant_indices[cell];
        proof {
            assert(self.relevant_indices@[cell as int].is_well_formed());
            lemma_listed_index(
                indices@,
                self.made_turns@@,
                self.credits@@.index(cell as nat).relevant_turns,
                self.turns@.len(),
            );
        }
        let mut at: usize = usize::MIN;
        while at < indices.len()
            invariant
                indices.is_well_formed(),
                self.turns@.len() <= usize::MAX,
                forall|at: int|
                    0 <= at < indices@.len() ==> #[trigger] indices@[at] < self.turns@.len(),
            decreases indices@.len() - at,
        {
            let turn = self.turns[indices.get(at) as usize];
            // Every waiting task that needs a serial turn lacked it while the enqueued task had any of it.
            if !turn.check_kept_away() && (turn.is_serial || is_parallel_one_lacked) {
                return true;
            }
            at += 1;
        }
        false
    }

    /// Calls the waiting logical cores on which a task is runnable since the task was enqueued, but for the one that this core dequeued.
    ///
    /// It returns whether those that await access turns are to look too.
    pub(crate) fn call_cores_after_enqueue(
        &self,
        enqueued: &EnqueuedTask,
        dequeued_cell: Option<usize>,
        waiting_cores: &WaitingCores,
        is_one_called: &mut bool,
    ) -> (may_have_turns: bool)
        requires
            self.is_consistent(),
        no_unwind
    {
        if !waiting_cores.has_waiting_core() {
            return false;
        }
        // VERUS: no clause of the lock says that the line has as many cells as before, so that is checked here.

        if enqueued.cell >= self.cells.len() {
            return true;
        }
        let is_dequeued = match dequeued_cell {
            Some(cell) => cell == enqueued.cell && self.tickets[cell] == enqueued.ticket,
            None => false,
        };
        if !is_dequeued {
            self.call_cores_for_enqueued_task(enqueued, waiting_cores, is_one_called);
        }
        self.leaves_returned_turn_free(enqueued, is_dequeued)
    }

    /// Dequeues the runnable first task of a group of the line, and moves the rest of the group under that task or on in the line.
    #[verifier::spinoff_prover]
    pub(crate) fn dequeue_first_of_group(
        &mut self,
        log: &LineLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
        call_log: &mut LineCallLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
        cell: usize,
        previous: Option<usize>,
        core_index: u64,
        place: &mut Option<LineTask<Memory, Tables, ProcessorState, Preempter>>,
        waiting_cores: &WaitingCores,
        is_one_called: &mut bool,
    ) -> (dequeued: Dequeue<LineTask<Memory, Tables, ProcessorState, Preempter>>)
        requires
            *old(place) is None,
            old(self).is_consistent(),
            is_call_log_of_line(*log, *old(call_log), *old(self)),
            old(self).waiting.is_in_line(cell as int),
            previous == cell_before(
                old(self).waiting.list(None),
                old(self).waiting.place(cell as int).index,
            ),
            old(self).cells@[cell as int] is Some,
            old(self).model().is_runnable_cell(cell as int, core_index as CoreIndex),
        ensures
            final(self).is_consistent(),
            final(self).constant@ == old(self).constant@,
            is_event_added(*final(call_log), *old(call_log), final(call_log).events().last().event),
            *final(place) is Some,
            final(call_log).events().last() == (LoggedEvent {
                global_position: dequeued.dequeued_position@,
                event: SchedulerEvent::Dequeued {
                    enqueued_position: dequeued.enqueued_position@,
                    task: dequeued.scheduled@,
                    core_index: core_index as CoreIndex,
                    serial_turns: dequeued.serial_turns@,
                },
            }),
            is_task_of_dequeue::<Memory, _, _, _>(
                old(self).constant@,
                dequeued,
                final(place)->0,
                core_index as CoreIndex,
            ),
            is_same_but_turns::<Memory, _, _>(
                final(place)->0.kernel_task,
                old(self).cells@[cell as int]->0.kernel_task,
            ),
        no_unwind
    {
        let ghost at = self.waiting.place(cell as int).index;
        let ghost before = *self;
        let rest = self.split_rest(cell);
        let ghost split = *self;
        let ghost line = split.waiting.list(None);
        proof {
            assert(before.model() =~= split.model());
            assert(line[at] == cell);
            assert(split.waiting.is_list(None));
            split.lemma_cell_in_list(None, at);
        }
        let dequeued = self.dequeue(log, call_log, cell, previous, core_index, place);
        if let Some(rest) = rest {
            let ghost alone = *self;
            proof {
                assert(line[at + 1] == rest);
                assert(alone.waiting.list(None)[at] == rest);
                lemma_shorter_line_before(line, at);
                split.lemma_cell_in_list(None, at + 1);
                assert(split.waiting.place(rest as int).index != split.waiting.place(
                    cell as int,
                ).index);
                assert(alone.cells@[rest as int] == split.cells@[rest as int]);
                assert(alone.waiting.is_list(None));
                alone.lemma_cell_in_list(None, at);
            }
            let turn = match &self.keys[rest] {
                Some(GroupKey { turn: Some(turn), .. }) => Some(*turn),
                _ => None,
            };
            // The dequeued task is the given one that came last, if it needs an access turn.
            if self.given_count > usize::MIN {
                let entry = self.given_count - 1;
                if let Some(turn) = turn {
                    proof {
                        assert(alone.is_well_placed(rest as int));
                        alone.lemma_turn_with_index(rest as int, turn);
                    }
                    if self.keeps_away(entry, turn) {
                        self.park(rest, previous, entry);
                        return dequeued;
                    }
                }
            }
            self.move_by_ticket(rest, previous);
            self.call_cores_for(rest, waiting_cores, is_one_called);
        }
        dequeued
    }
}

/// Whether two keys say the same of all tasks of a group.
spec fn has_same_facts<Capability>(
    first: Option<GroupKey<Capability>>,
    second: Option<GroupKey<Capability>>,
) -> bool {
    match (first, second) {
        (Some(first), Some(second)) => {
            &&& first.turn == second.turn
            &&& match (first.address_space, second.address_space) {
                (Some(one), Some(other)) => one.capability == other.capability,
                (None, None) => true,
                _ => false,
            }
        },
        (None, None) => true,
        _ => false,
    }
}

/// Shows that the cell before the index stays the same when the cell at the index leaves the line.
proof fn lemma_shorter_line_before(line: Seq<int>, at: int)
    requires
        0 <= at < line.len(),
    ensures
        cell_before(line.remove(at), at) == cell_before(line, at),
{
    if at > 0 {
        assert(line.remove(at)[at - 1] == line[at - 1]);
    }
}

/// Shows that the first groups are the ones that they were after two steps that each kept them.
pub(crate) proof fn lemma_first_groups_twice<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
>(
    after: Line<Memory, Tables, ProcessorState, Preempter>,
    between: Line<Memory, Tables, ProcessorState, Preempter>,
    before: Line<Memory, Tables, ProcessorState, Preempter>,
    kept: int,
    end: int,
)
    requires
        0 <= end <= kept,
        after.keeps_first_groups(between, kept),
        between.keeps_first_groups(before, end),
    ensures
        after.keeps_first_groups(before, end),
{
    assert forall|index: int| 0 <= index < end implies {
        let cell = #[trigger] before.waiting.list(None)[index];
        &&& after.waiting.list(None)[index] == cell
        &&& after.waiting.list(Some(cell)) == before.waiting.list(Some(cell))
    } by {
        assert(between.waiting.list(None)[index] == before.waiting.list(None)[index]);
    }
}

/// The result of a walk along the line for a logical core.
pub(crate) enum Found {
    /// The cell of a task that is runnable there and whose address spaces the core has joined, with the cell before it in the line.
    Ready { cell: usize, previous: Option<usize> },
    /// The cell of a task that is runnable there but for an address space that the core has yet to join.
    ToJoin { cell: usize },
    /// No such task; it is certain when each task that is runnable there has a fractionally owned address space that the core has yet to join.
    Nothing { is_certain: bool },
}

/// The statement that a logical core with these copies has yet to join the address space.
pub(crate) open spec fn lacked_with<Capability, Shards>(copies: Map<Capability, Shards>) -> spec_fn(
    Capability,
) -> bool {
    |capability: Capability| !copies.contains_key(capability)
}

/// The next step of a walk along the line.
struct WentOn {
    previous: Option<usize>,
    next: Option<usize>,
    /// Whether it is certain that no task behind the passed one is one that the logical core can be sure to join.
    is_proven: bool,
    index: Ghost<int>,
}

/// Whether the task of the cell is in the cell, with a fractionally owned address space that a logical core with these copies has yet to join.
pub(crate) open spec fn has_partial_task<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
>(
    line: Line<Memory, Tables, ProcessorState, Preempter>,
    cell: int,
    copies: wcontainers_logical_core::TranslationLookasideBuffer<Memory, Tables>,
) -> bool {
    &&& line.cells@[cell] is Some
    &&& has_fractionally_owned_address_space_to_join::<Memory, Tables>(
        line.cells@[cell]->0.kernel_task.memory_capabilities,
        copies,
    )
}

/// The statement that a cell's task is not runnable on the logical core or has a fractionally owned address space to join.
spec fn is_passed_by<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
>(
    line: Line<Memory, Tables, ProcessorState, Preempter>,
    core_index: CoreIndex,
    copies: wcontainers_logical_core::TranslationLookasideBuffer<Memory, Tables>,
) -> CellStatement {
    |cell: int|
        line.model().is_runnable_cell(cell, core_index) ==> has_partial_task::<Memory, _, _, _>(
            line,
            cell,
            copies,
        )
}

/// The result of a look at one waiting task for a logical core.
enum Looked {
    /// The task is runnable there, and the core reads through its table and has joined its address spaces.
    Ready,
    /// The task is runnable there but for an address space that the core has yet to join.
    ToJoin,
    /// Neither; it is proven when the task is not runnable there or has a fractionally owned address space that the core lacks.
    Passed { is_proven: bool },
}

/// Checks whether the logical core can run the waiting task of the cell, which lacks no access turn.
#[allow(
    reviewable::proof_only_argument,
    reason = "what a logical core has joined is known only to proofs"
)]
fn look_at_task<
    Machine: wcontainers_machine::Machine<Tables>,
    Tables: MemoryCapabilityTable<Machine::Memory>,
    Runner: wcontainers_kernel_core::TaskRunner<Machine::Memory, Tables, CoreOf<Machine, Tables>>,
    ProcessorState,
    Preempter,
>(
    line: &mut Line<Machine::Memory, Tables, ProcessorState, Preempter>,
    task_runner: &mut Runner,
    core_index: u64,
    trusts_hints: bool,
    cell: usize,
    missing: &mut Option<AddressSpaceCapabilityOf<Machine::Memory, Tables>>,
    Ghost(copies): Ghost<
        wcontainers_logical_core::TranslationLookasideBuffer<Machine::Memory, Tables>,
    >,
) -> (looked: Looked)
    requires
        old(line).is_consistent(),
        cell < old(line).cells@.len(),
        old(line).keys@.len() == old(line).cells@.len(),
        old(line).cells@[cell as int] is Some,
        old(line).model().waits_in_cell(cell as int),
        old(line).model().may_join_given_tasks(cell as int),
        old(task_runner).logical_core().machine() == old(line).constant@.machine,
        old(task_runner).logical_core().index() == core_index as CoreIndex,
        has_same_keys(old(task_runner).logical_core().translation_lookaside_buffer(), copies),
        *old(missing) matches Some(missing) ==> !copies.contains_key(missing) && missing.machine()
            == old(line).constant@.machine,
    ensures
        final(line).is_consistent(),
        *final(line) == (Line { changes: final(line).changes, ..*old(line) }),
        final(line).model() == old(line).model(),
        crate::join::is_same_runner::<Machine, Tables, Runner>(
            *final(task_runner),
            *old(task_runner),
        ),
        has_same_keys(final(task_runner).logical_core().translation_lookaside_buffer(), copies),
        *final(missing) matches Some(missing) ==> !copies.contains_key(missing) && missing.machine()
            == old(line).constant@.machine,
        match looked {
            Looked::Ready => {
                let core = final(task_runner).logical_core();
                let task = final(line).cells@[cell as int]->0;
                &&& final(line).model().is_runnable_cell(cell as int, core_index as CoreIndex)
                &&& core.memory_capabilities() == task.kernel_task.memory_capabilities
                &&& wcontainers_logical_core::has_joined_every_address_space(
                    core.translation_lookaside_buffer(),
                    task.kernel_task.memory_capabilities,
                )
            },
            Looked::ToJoin => true,
            Looked::Passed { is_proven } => is_proven ==> (final(line).model().is_runnable_cell(
                cell as int,
                core_index as CoreIndex,
            ) ==> has_partial_task::<Machine::Memory, _, _, _>(*final(line), cell as int, copies)),
        },
    no_unwind
{
    hide(Line::has_consistent_groups);
    hide(Line::has_consistent_free_cells);
    hide(Line::has_consistent_turns);
    hide(Line::has_consistent_tried_tasks);
    hide(LineModel::has_consistent_given_tasks);
    hide(LineModel::has_every_relevant_turn_in_log);
    hide(LineModel::has_every_made_turn_of_log);
    hide(is_possible_log);
    let ghost core = core_index as CoreIndex;
    // Whether the walk goes on without a proof that the core cannot join the task's address spaces.
    let mut is_passed_unproven = false;
    match &line.cells[cell] {
        Some(task) => {
            let may_run_here = task.scheduling_parameters.cores.allows(core_index);
            assert(line.model().cells[cell as int] == Some(*task));
            if may_run_here {
                let table = &task.kernel_task.memory_capabilities;
                let ghost kernel_task = task.kernel_task;
                let ghost is_partial_at = partial_address_spaces::<Machine::Memory, Tables>(
                    kernel_task.memory_capabilities,
                );
                proof {
                    reveal(can_run);
                    reveal(is_fractionally_owned_at);
                    assert(line.model().is_runnable_cell(cell as int, core));
                    table.lemma_always_true();
                }
                let is_refused_by_hint = line.changes[cell].refuses_core(core_index)
                    || has_key_that_refuses_core(&line.keys[cell], core_index);
                if trusts_hints && is_refused_by_hint {
                    is_passed_unproven = true;
                } else {
                    let mut is_refused = match &*missing {
                        Some(missing) => {
                            let ghost before = *line;
                            let is_refused = line.changes[cell].refuse(
                                core_index,
                                missing,
                                Ghost(is_partial_at),
                            );
                            proof {
                                line.lemma_changes_stay_consistent(before, cell as int);
                                if is_refused {
                                    lemma_partial_address_space_to_join::<Machine::Memory, Tables>(
                                        kernel_task.memory_capabilities,
                                        *missing,
                                        copies,
                                    );
                                }
                            }
                            is_refused
                        },
                        None => false,
                    };
                    if !is_refused {
                        let mut none: [&mut Tables::AddressSpace; usize::MIN] = [];
                        let ghost core_before = task_runner.logical_core();
                        let asked = task_runner.set_memory_capabilities(
                            &task.kernel_task.memory_capabilities,
                            &mut none,
                        );
                        let lacked = match asked {
                            Some((_, lacked)) => InfallibleClone::clone(lacked),
                            None => {
                                return Looked::Ready;
                            },
                        };
                        proof {
                            assert(!copies.contains_key(lacked));
                            assert(lacked.machine() == line.constant@.machine);
                        }
                        let ghost before = *line;
                        is_refused =
                        line.changes[cell].refuse(core_index, &lacked, Ghost(is_partial_at));
                        proof {
                            line.lemma_changes_stay_consistent(before, cell as int);
                            if is_refused {
                                lemma_partial_address_space_to_join::<Machine::Memory, Tables>(
                                    kernel_task.memory_capabilities,
                                    lacked,
                                    copies,
                                );
                            }
                            lemma_same_keys_are_kept(
                                task_runner.logical_core().translation_lookaside_buffer(),
                                copies,
                            );
                        }
                        if !is_refused {
                            drop_value(lacked);
                            return Looked::ToJoin;
                        }
                        set_value(missing, Some(lacked));
                    }
                }
            }
        },
        None => {
            is_passed_unproven = true;
        },
    }
    Looked::Passed { is_proven: !is_passed_unproven }
}

/// Walks along the line, from its start or after a cell, to the first task that the logical core can run or try to join.
///
/// It passes a task that the core was refused by a hint, or else only by a proof that the core cannot be sure to join it.
pub(crate) fn find_task<
    Machine: wcontainers_machine::Machine<Tables>,
    Tables: MemoryCapabilityTable<Machine::Memory>,
    Runner: wcontainers_kernel_core::TaskRunner<Machine::Memory, Tables, CoreOf<Machine, Tables>>,
    ProcessorState,
    Preempter,
>(
    line: &mut Line<Machine::Memory, Tables, ProcessorState, Preempter>,
    task_runner: &mut Runner,
    core_index: u64,
    trusts_hints: bool,
    after: Option<usize>,
    waiting_cores: &WaitingCores,
    is_one_called: &mut bool,
) -> (found: Found)
    requires
        old(line).is_consistent(),
        after matches Some(cell) ==> old(line).waiting.is_listed(cell as int) && old(
            line,
        ).waiting.place(cell as int).under is None,
        old(task_runner).logical_core().machine() == old(line).constant@.machine,
        old(task_runner).logical_core().index() == core_index as CoreIndex,
    ensures
        final(line).is_consistent(),
        final(line).constant@ == old(line).constant@,
        final(line).log@@ == old(line).log@@,
        crate::join::is_same_runner::<Machine, Tables, Runner>(
            *final(task_runner),
            *old(task_runner),
        ),
        crate::join::keeps_joined_address_spaces(
            final(task_runner).logical_core().translation_lookaside_buffer(),
            old(task_runner).logical_core().translation_lookaside_buffer(),
        ),
        match found {
            Found::Ready { cell, previous } => {
                let core = final(task_runner).logical_core();
                let task = final(line).cells@[cell as int]->0;
                let cells = final(line).waiting.list(None);
                &&& final(line).waiting.is_in_line(cell as int)
                &&& previous == cell_before(cells, final(line).waiting.place(cell as int).index)
                &&& 0 <= cell < final(line).cells@.len()
                &&& final(line).cells@[cell as int] is Some
                &&& final(line).model().is_runnable_cell(cell as int, core_index as CoreIndex)
                &&& core.memory_capabilities() == task.kernel_task.memory_capabilities
                &&& wcontainers_logical_core::has_joined_every_address_space(
                    core.translation_lookaside_buffer(),
                    task.kernel_task.memory_capabilities,
                )
            },
            Found::ToJoin { cell } => {
                &&& 0 <= cell < final(line).cells@.len()
                &&& final(line).cells@[cell as int] is Some
                &&& final(line).waiting.is_listed(cell as int)
                &&& final(line).waiting.place(cell as int).under is None
            },
            Found::Nothing { is_certain } => is_certain ==> forall|cell: int|
                0 <= cell < final(line).cells@.len() && (
                #[trigger] final(line).model().cells[cell]) is Some
                    && final(line).model().is_runnable_cell(cell, core_index as CoreIndex)
                    ==> has_partial_task::<Machine::Memory, _, _, _>(
                    *final(line),
                    cell,
                    final(task_runner).logical_core().translation_lookaside_buffer(),
                ),
        },
    no_unwind
{
    hide(Line::has_consistent_free_cells);
    hide(Line::has_consistent_turns);
    hide(Line::has_consistent_tried_tasks);
    hide(LineModel::has_consistent_given_tasks);
    hide(LineModel::has_every_relevant_turn_in_log);
    hide(LineModel::has_every_made_turn_of_log);
    hide(is_possible_log);
    let ghost at_start = *line;
    let ghost runner_before = *task_runner;
    let ghost copies = task_runner.logical_core().translation_lookaside_buffer();
    let ghost core = core_index as CoreIndex;
    let ghost is_passed = is_passed_by::<Machine::Memory, _, _, _>(at_start, core, copies);
    let mut is_certain = after.is_none();
    // An address space that the core has yet to join, so that it is asked once for all tasks that have this one.
    let mut missing: Option<AddressSpaceCapabilityOf<Machine::Memory, Tables>> = None;
    let ghost mut index: int = 0;
    proof {
        line.lemma_has_consistent_groups();
        lemma_same_keys_are_kept(copies, copies);
        reveal(Line::is_true_of_first_groups);
        assert(line.waiting.is_list(None));
        if let Some(cell) = after {
            index = line.waiting.place(cell as int).index + 1;
            assert(line.waiting.list(None)[index - 1] == cell);
        }
    }
    let mut previous: Option<usize> = after;
    let mut current: Option<usize> = line.find_next_in_line(previous);
    let mut steps_left = u64::MAX;
    loop
        invariant
            line.is_consistent(),
            line.waiting.is_well_formed(),
            line.waiting.is_list(None),
            line.cells@.len() == line.waiting.cell_count(),
            *line == (Line {
                changes: line.changes,
                waiting: line.waiting,
                keys: line.keys,
                ..at_start
            }),
            line.model() == at_start.model(),
            at_start == *old(line),
            runner_before == *old(task_runner),
            copies == runner_before.logical_core().translation_lookaside_buffer(),
            core == core_index as CoreIndex,
            is_passed == is_passed_by::<Machine::Memory, _, _, _>(at_start, core, copies),
            crate::join::is_same_runner::<Machine, Tables, Runner>(*task_runner, runner_before),
            runner_before.logical_core().machine() == line.constant@.machine,
            runner_before.logical_core().index() == core,
            has_same_keys(task_runner.logical_core().translation_lookaside_buffer(), copies),
            missing matches Some(missing) ==> !copies.contains_key(missing) && missing.machine()
                == line.constant@.machine,
            0 <= index <= line.waiting.list(None).len(),
            current == cell_at(line.waiting.list(None), index),
            previous == cell_before(line.waiting.list(None), index),
            is_certain ==> line.is_true_of_first_groups(is_passed, index),
        decreases steps_left,
    {
        let ghost walked = *line;
        proof {
            lemma_same_keys_are_kept(
                task_runner.logical_core().translation_lookaside_buffer(),
                copies,
            );
        }
        if steps_left == u64::MIN {
            drop_value(missing);
            return Found::Nothing { is_certain: false };
        }
        steps_left = steps_left - 1;
        let cell = match current {
            None => {
                proof {
                    let after = task_runner.logical_core().translation_lookaside_buffer();
                    if is_certain {
                        lemma_every_runnable_task_is_partial::<Machine::Memory, _, _, _>(
                            *line,
                            at_start,
                            core,
                            after,
                            copies,
                        );
                    }
                }
                drop_value(missing);
                return Found::Nothing { is_certain };
            },
            Some(cell) => cell,
        };
        proof {
            line.lemma_has_consistent_groups();
            line.lemma_cell_in_list(None, index);
            line.lemma_model_has_task_of_cell(cell as int);
        }
        let is_out = line.cells[cell].is_none();
        // Whether it is certain that the logical core need not run the task of the cell.
        let mut is_passed_rightly = false;
        if !is_out {
            match line.wait_for_turn(cell, previous) {
                TurnWait::UnderKeeper { next } => {
                    proof {
                        line.lemma_has_consistent_groups();
                        lemma_same_model(*line, walked);
                        if is_certain {
                            line.lemma_first_groups_stay(walked, is_passed, index);
                        }
                    }
                    current = next;
                    continue;
                },
                TurnWait::Lacks => {
                    is_passed_rightly = true;
                },
                TurnWait::LacksNone => {
                    match look_at_task::<Machine, _, _, _, _>(
                        line,
                        task_runner,
                        core_index,
                        trusts_hints,
                        cell,
                        &mut missing,
                        Ghost(copies),
                    ) {
                        Looked::Ready => {
                            proof {
                                lemma_same_keys_are_kept(
                                    task_runner.logical_core().translation_lookaside_buffer(),
                                    copies,
                                );
                            }
                            drop_value(missing);
                            return Found::Ready { cell, previous };
                        },
                        Looked::ToJoin => {
                            proof {
                                lemma_same_keys_are_kept(
                                    task_runner.logical_core().translation_lookaside_buffer(),
                                    copies,
                                );
                            }
                            drop_value(missing);
                            return Found::ToJoin { cell };
                        },
                        Looked::Passed { is_proven } => {
                            is_passed_rightly = is_proven;
                        },
                    }
                },
            }
        }
        let ghost looked = *line;
        proof {
            line.lemma_has_consistent_groups();
            if is_certain {
                line.lemma_first_groups_stay(walked, is_passed, index);
            }
            assert(is_passed_rightly ==> is_passed(cell as int));
        }
        let went_on = line.continue_walk(
            cell,
            previous,
            core_index,
            &missing,
            waiting_cores,
            is_one_called,
            Ghost(copies),
            Ghost(is_passed),
        );
        proof {
            line.lemma_has_consistent_groups();
            lemma_same_model(*line, looked);
        }
        previous = went_on.previous;
        current = went_on.next;
        if !went_on.is_proven || !is_passed_rightly {
            is_certain = false;
        }
        proof {
            index = went_on.index@;
        }
    }
}

impl<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
> Line<Memory, Tables, ProcessorState, Preempter> {
    /// Shows that a consistent line has consistent groups and a key for each of its cells.
    proof fn lemma_has_consistent_groups(self)
        requires
            self.is_consistent(),
        ensures
            self.has_consistent_groups(),
            self.model().is_consistent(),
            self.waiting.is_list(None),
            self.keys@.len() == self.cells@.len(),
    {
    }

    /// Shows that the model of a consistent line has the task that is in the cell.
    proof fn lemma_model_has_task_of_cell(self, cell: int)
        requires
            self.is_consistent(),
            0 <= cell < self.cells@.len(),
        ensures
            self.cells@[cell] is Some ==> self.model().cells[cell] == self.cells@[cell],
    {
    }
}

/// Shows that two lines that differ only in where their tasks wait have the same model.
proof fn lemma_same_model<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
>(
    after: Line<Memory, Tables, ProcessorState, Preempter>,
    before: Line<Memory, Tables, ProcessorState, Preempter>,
)
    requires
        after == (Line { waiting: after.waiting, keys: after.keys, ..before }),
    ensures
        after.model() == before.model(),
{
    assert(after.model() =~= before.model());
}

/// Shows that each runnable task has a fractionally owned address space to join once a walk has passed every group of the line.
proof fn lemma_every_runnable_task_is_partial<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
>(
    line: Line<Memory, Tables, ProcessorState, Preempter>,
    at_start: Line<Memory, Tables, ProcessorState, Preempter>,
    core_index: CoreIndex,
    after: wcontainers_logical_core::TranslationLookasideBuffer<Memory, Tables>,
    copies: wcontainers_logical_core::TranslationLookasideBuffer<Memory, Tables>,
)
    requires
        line.is_consistent(),
        line.model() == at_start.model(),
        line.cells == at_start.cells,
        line.is_true_of_first_groups(
            is_passed_by::<Memory, _, _, _>(at_start, core_index, copies),
            line.waiting.list(None).len() as int,
        ),
        has_same_keys(after, copies),
    ensures
        forall|cell: int|
            0 <= cell < line.cells@.len() && (#[trigger] line.model().cells[cell]) is Some
                && line.model().is_runnable_cell(cell, core_index) ==> has_partial_task::<
                Memory,
                _,
                _,
                _,
            >(line, cell, after),
{
    reveal(Line::is_true_of_first_groups);
    let passed = is_passed_by::<Memory, _, _, _>(at_start, core_index, copies);
    let cells = line.waiting.list(None);
    assert forall|cell: int|
        0 <= cell < line.cells@.len() && (#[trigger] line.model().cells[cell]) is Some
            && line.model().is_runnable_cell(cell, core_index) implies has_partial_task::<
        Memory,
        _,
        _,
        _,
    >(line, cell, after) by {
        assert(line.waiting.is_listed(cell));
        assert(line.is_well_placed(cell));
        let place = line.waiting.place(cell);
        match place.under {
            None => {
                assert(cells[place.index] == cell);
                assert(line.is_true_of_group(passed, cells[place.index]));
                assert(passed(cell));
            },
            Some(above) => {
                assert(line.waiting.is_list(Some(above)));
                if line.waiting.is_listed(above) {
                    assert(line.is_well_placed(above));
                    let place_above = line.waiting.place(above);
                    assert(line.waiting.list(Some(above))[place.index] == cell);
                    match place_above.under {
                        None => {
                            assert(cells[place_above.index] == above);
                            assert(line.is_true_of_group(passed, cells[place_above.index]));
                            assert(passed(line.waiting.list(Some(above))[place.index]));
                        },
                        Some(keeper) => {
                            // The whole group lacks an access turn that the given task has.
                            assert(!line.waiting.is_listed(keeper));
                            let turn = line.keys@[above]->0.turn->0;
                            assert(line.is_keeper(keeper, turn));
                            assert(line.needs_turn(cell, turn));
                            line.lemma_task_that_lacks_a_turn_is_not_runnable(
                                cell,
                                turn,
                                line.given_index@[keeper] as int,
                                core_index,
                            );
                        },
                    }
                } else {
                    let turn = line.keys@[cell]->0.turn->0;
                    assert(line.is_keeper(above, turn));
                    assert(line.needs_turn(cell, turn));
                    line.lemma_task_that_lacks_a_turn_is_not_runnable(
                        cell,
                        turn,
                        line.given_index@[above] as int,
                        core_index,
                    );
                }
            },
        }
        assert(has_partial_task::<Memory, _, _, _>(at_start, cell, copies));
        lemma_partial_with_same_keys::<Memory, Tables>(
            line.cells@[cell]->0.kernel_task.memory_capabilities,
            after,
            copies,
        );
    }
}

/// Shows that a task has a fractionally owned address space to join for a logical core that lacks the one for which its group waits.
proof fn lemma_blocked_task_is_partial<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
>(
    line: Line<Memory, Tables, ProcessorState, Preempter>,
    cell: int,
    capability: AddressSpaceCapabilityOf<Memory, Tables>,
    copies: wcontainers_logical_core::TranslationLookasideBuffer<Memory, Tables>,
)
    requires
        line.is_consistent(),
        0 <= cell < line.cells@.len(),
        line.cells@[cell] is Some,
        line.changes@[cell].has_partial(capability),
        !copies.contains_key(capability),
    ensures
        has_partial_task::<Memory, _, _, _>(line, cell, copies),
{
    let kernel_task = line.cells@[cell]->0.kernel_task;
    line.changes@[cell].lemma_partial_is_at_a_start(
        capability,
        partial_address_spaces::<Memory, Tables>(kernel_task.memory_capabilities),
    );
    lemma_partial_address_space_to_join::<Memory, Tables>(
        kernel_task.memory_capabilities,
        capability,
        copies,
    );
}

impl<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
> Line<Memory, Tables, ProcessorState, Preempter> {
    /// Goes on to the next group of the line, past the whole group when the logical core lacks the address space of its key.
    #[allow(
        reviewable::proof_only_argument,
        reason = "where in the line a task is, and what a logical core has joined, is known only to proofs"
    )]
    #[verifier::spinoff_prover]
    fn continue_walk(
        &mut self,
        cell: usize,
        previous: Option<usize>,
        core_index: u64,
        missing: &Option<AddressSpaceCapabilityOf<Memory, Tables>>,
        waiting_cores: &WaitingCores,
        is_one_called: &mut bool,
        Ghost(copies): Ghost<wcontainers_logical_core::TranslationLookasideBuffer<Memory, Tables>>,
        Ghost(is_passed): Ghost<CellStatement>,
    ) -> (went_on: WentOn)
        requires
            old(self).is_consistent(),
            old(self).waiting.is_in_line(cell as int),
            previous == cell_before(
                old(self).waiting.list(None),
                old(self).waiting.place(cell as int).index,
            ),
            *missing matches Some(missing) ==> !copies.contains_key(missing) && missing.machine()
                == old(self).constant@.machine,
            forall|other: int|
                has_partial_task::<Memory, _, _, _>(*old(self), other, copies)
                    ==> #[trigger] is_passed(other),
        ensures
            final(self).is_consistent(),
            *final(self) == (Line {
                waiting: final(self).waiting,
                keys: final(self).keys,
                ..*old(self)
            }),
            0 <= went_on.index@ <= final(self).waiting.list(None).len(),
            went_on.previous == cell_before(final(self).waiting.list(None), went_on.index@),
            went_on.next == cell_at(final(self).waiting.list(None), went_on.index@),
            went_on.is_proven && old(self).is_true_of_first_groups(
                is_passed,
                old(self).waiting.place(cell as int).index,
            ) && is_passed(cell as int) ==> final(self).is_true_of_first_groups(
                is_passed,
                went_on.index@,
            ),
        no_unwind
    {
        let ghost at = self.waiting.place(cell as int).index;
        let ghost before = *self;
        proof {
            assert(before.waiting.is_list(None));
            before.lemma_cell_in_list(None, at);
            assert(before.waiting.is_list(Some(cell as int)));
        }
        if self.waiting.first(Some(cell)).is_some() {
            let is_said = match (&self.keys[cell], missing) {
                (Some(GroupKey { address_space: Some(address_space), .. }), Some(missing)) => {
                    proof {
                        address_space.capability.lemma_eq_on_one_machine(missing);
                    }
                    address_space.capability.eq(missing)
                },
                _ => false,
            };
            if is_said || self.refuses_core_as_group(cell, core_index) {
                self.refuse_group(cell, core_index);
                proof {
                    if is_said {
                        self.lemma_group_is_passed(before, cell as int, at, copies, is_passed);
                    }
                }
                let next = self.find_next_in_line(Some(cell));
                return WentOn {
                    previous: Some(cell),
                    next,
                    is_proven: is_said,
                    index: Ghost(at + 1),
                };
            }
            self.release_rest(cell, waiting_cores, is_one_called);
            proof {
                self.lemma_passed_one_more(before, cell as int, at, is_passed);
            }
        } else {
            if self.cells[cell].is_some() && self.changes[cell].refuses_core(core_index) {
                self.set_change_of_key(cell, core_index);
                let ghost noted = *self;
                proof {
                    assert(noted.keeps_first_groups(before, at));
                }
                if self.join_earlier_group(core_index, cell, previous) {
                    proof {
                        lemma_shorter_line_before(before.waiting.list(None), at);
                        if before.is_true_of_first_groups(is_passed, at) && is_passed(cell as int) {
                            noted.lemma_first_groups_stay(before, is_passed, at);
                        }
                    }
                    let next = self.find_next_in_line(previous);
                    return WentOn { previous, next, is_proven: true, index: Ghost(at) };
                }
            }
            proof {
                assert(self.keeps_first_groups(before, at));
                self.lemma_passed_one_more(before, cell as int, at, is_passed);
            }
        }
        let next = self.find_next_in_line(Some(cell));
        WentOn { previous: Some(cell), next, is_proven: true, index: Ghost(at + 1) }
    }

    /// Shows that a statement is true of one group more when it is true of a task behind which nobody waits.
    proof fn lemma_passed_one_more(self, before: Self, cell: int, at: int, statement: CellStatement)
        requires
            0 <= at < self.waiting.list(None).len(),
            self.waiting.list(None)[at] == cell,
            self.waiting.list(Some(cell)).len() == 0,
            self.keeps_first_groups(before, at),
        ensures
            before.is_true_of_first_groups(statement, at) && statement(cell)
                ==> self.is_true_of_first_groups(statement, at + 1),
    {
        if before.is_true_of_first_groups(statement, at) && statement(cell) {
            self.lemma_first_groups_stay(before, statement, at);
            reveal(Line::is_true_of_first_groups);
        }
    }

    /// Shows that a walk has passed the whole group whose tasks all wait for an address space that the logical core lacks.
    proof fn lemma_group_is_passed(
        self,
        before: Self,
        cell: int,
        at: int,
        copies: wcontainers_logical_core::TranslationLookasideBuffer<Memory, Tables>,
        is_passed: CellStatement,
    )
        requires
            before.is_consistent(),
            self.waiting == before.waiting,
            0 <= at < before.waiting.list(None).len(),
            before.waiting.list(None)[at] == cell,
            before.keys@[cell] matches Some(key) && key.address_space matches Some(address_space)
                && !copies.contains_key(address_space.capability),
            forall|other: int|
                has_partial_task::<Memory, _, _, _>(before, other, copies) ==> #[trigger] is_passed(
                    other,
                ),
        ensures
            before.is_true_of_first_groups(is_passed, at) && is_passed(cell)
                ==> self.is_true_of_first_groups(is_passed, at + 1),
    {
        reveal(Line::is_true_of_first_groups);
        assert(before.waiting.is_list(Some(cell))) by {
            assert(before.waiting.is_list(None));
            before.lemma_cell_in_list(None, at);
        }
        let behind = before.waiting.list(Some(cell));
        let capability = before.keys@[cell]->0.address_space->0.capability;
        assert forall|index: int| 0 <= index < behind.len() implies is_passed(
            #[trigger] behind[index],
        ) by {
            assert(before.waiting.is_list(None));
            before.lemma_cell_in_list(None, at);
            before.lemma_cell_in_list(Some(cell), index);
            assert(before.has_key(behind[index], before.keys@[cell]->0));
            lemma_blocked_task_is_partial::<Memory, _, _, _>(
                before,
                behind[index],
                capability,
                copies,
            );
        }
        if before.is_true_of_first_groups(is_passed, at) && is_passed(cell) {
            assert(before.is_true_of_group(is_passed, cell));
            assert forall|index: int| 0 <= index < at + 1 implies self.is_true_of_group(
                is_passed,
                #[trigger] self.waiting.list(None)[index],
            ) by {
                assert(before.is_true_of_group(is_passed, before.waiting.list(None)[index]));
            }
        }
    }
}

} // verus!
