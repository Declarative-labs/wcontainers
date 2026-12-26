// The line of cells as the proofs read it, what is true of it whenever no thread has the lock, and how each step changes it.
// A given task is one with a turn lease: a dequeue gave it its access turns, which the scheduler has yet to receive.
// A tried task is out of its cell for a moment while a logical core joins an address space of it.
use vstd::prelude::*;
use vstd::resource::Loc;
use vstd::resource::map::GhostPointsTo;
use wcontainers_kernel_core::Task;
use wcontainers_machine_owned::{CoreIndex, MachineIdentifier};
use wcontainers_memory::MemoryWriterOf;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_write_logs::memory_allocation::AccessTurnLoc;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_task_scheduler::*;

use crate::access_turns::*;
use crate::call_log::LogConstant;
use crate::kernel_task::*;
use crate::log::*;
use crate::turns::*;
use crate::{AccessTurnIndex, LineParameters};

verus! {

/// The logical cores that a task may run on.
#[derive(Clone, Copy)]
pub(crate) enum AllowedCores {
    /// All logical cores of the machine.
    Every,
}

impl AllowedCores {
    /// Whether a task with this value may run on the logical core.
    pub(crate) open spec fn has_core(self, core_index: CoreIndex) -> bool {
        match self {
            AllowedCores::Every => true,
        }
    }

    /// Checks whether a task with this value may run on the logical core.
    pub(crate) fn allows(self, core_index: u64) -> (allowed: bool)
        ensures
            allowed == self.has_core(core_index as CoreIndex),
        no_unwind
    {
        match self {
            AllowedCores::Every => true,
        }
    }
}

/// The access turns that a cell's task needs, and while the task is given, those that the dequeue gave it with the dequeue's position.
pub(crate) ghost struct CellTurns {
    pub(crate) dequeued_position: Option<int>,
    pub(crate) owned_turns: Map<AccessTurnLoc, real>,
    /// The access turns that the cell's task needs.
    pub(crate) relevant_turns: Set<AccessTurnLoc>,
    /// How many indices fit in the line's own list of the cell.
    pub(crate) list_capacity: nat,
    /// Whether a logical core has taken the cell's waiting task out for a moment to join an address space of it.
    pub(crate) is_tried: bool,
}

/// Whether the event receives the access turns of the task dequeued at `dequeued_position`.
pub(crate) open spec fn receives_turns_of<Task>(
    event: SchedulerEvent<Task>,
    dequeued_position: int,
) -> bool {
    event == (SchedulerEvent::<Task>::TurnsReceived { dequeued_position: dequeued_position as nat })
}

/// What a waiting task is compared with, for each given task that has an entry.
pub(crate) ghost struct GivenTask {
    pub(crate) relevant_turns: Set<AccessTurnLoc>,
    /// The access turns that the dequeue gave the task with all of their ownership.
    pub(crate) serial_turns: Set<AccessTurnLoc>,
}

/// Whether a waiting task that needs these access turns, of which these are serial now, may have them at the same time as the given task.
pub(crate) open spec fn may_be_given_together(
    relevant_turns: Set<AccessTurnLoc>,
    serial_turns: Set<AccessTurnLoc>,
    given: GivenTask,
) -> bool {
    forall|turn: AccessTurnLoc| #[trigger]
        relevant_turns.contains(turn) && given.relevant_turns.contains(turn) ==> {
            &&& !serial_turns.contains(turn)
            &&& !given.serial_turns.contains(turn)
        }
}

/// What a waiting task is compared with once the dequeue has given its task the access turns.
pub(crate) open spec fn given_task_of<KernelTask, Preempter>(
    dequeue: SchedulerEvent<SchedulableTask<KernelTask, impl SchedulingParameters, Preempter>>,
) -> GivenTask {
    GivenTask {
        relevant_turns: dequeue->Dequeued_task.scheduling_parameters.state().relevant_turns,
        serial_turns: dequeue->Dequeued_serial_turns,
    }
}

/// The access turns that are serial after the event.
pub(crate) open spec fn serial_turns_after<Task>(
    serial_turns: Set<AccessTurnLoc>,
    event: SchedulerEvent<Task>,
) -> Set<AccessTurnLoc> {
    match event {
        SchedulerEvent::AccessOrderingSet {
            turn,
            access_ordering: AccessOrdering::Serial,
        } => serial_turns.insert(turn),
        SchedulerEvent::AccessOrderingSet {
            turn,
            access_ordering: AccessOrdering::Parallel,
        } => serial_turns.remove(turn),
        _ => serial_turns,
    }
}

/// A task's own cell of one scheduler's line, where the task waits while the scheduler has it.
pub(crate) struct LineCell {
    pub(crate) index: usize,
    pub(crate) credit: Tracked<GhostPointsTo<nat, CellTurns>>,
}

/// Whether the cell is one of the line of the scheduler that the identity token is of, and the needed turns are those of its task.
pub(crate) open spec fn is_bound(scheduling_parameters: LineParameters) -> bool {
    let constant = scheduling_parameters.identity_token@.value()@;
    let cell = scheduling_parameters.cell.credit@.value();
    &&& is_cell_of(constant.credits, scheduling_parameters.cell)
    &&& scheduling_parameters.needed.is_of_cell(
        constant.made_turns,
        cell.relevant_turns,
        cell.list_capacity,
    )
    &&& cell.dequeued_position is Some ==> !cell.relevant_turns.is_empty()
    &&& !cell.is_tried
}

impl SchedulingParameters for LineParameters {
    type AccessTurnIdentifier = AccessTurnIndex;

    open(crate) spec fn state(&self) -> SchedulingParametersState {
        SchedulingParametersState {
            scheduler: SchedulerLoc(self.identity_token@.loc()),
            allowed_cores: ISet::new(
                |core_index: CoreIndex| is_bound(*self) && self.cores.has_core(core_index),
            ),
            turn_lease: if is_bound(*self) {
                self.cell.turn_lease()
            } else {
                Some(TurnLease { dequeued_position: 0, owned_turns: no_such_fraction() })
            },
            relevant_turns: self.needed.turns(),
        }
    }

    fn set_relevant_turns(&mut self, turns: &[AccessTurnIndex]) -> (set: Result<
        (),
        SetRelevantTurnsError,
    >) {
        let ghost before = *self;
        let set = self.needed.replace(
            turns,
            Tracked(self.identity_token.borrow()),
            Ghost(is_bound(before)),
        );
        proof {
            assert(is_bound(*self) == is_bound(before));
            assert(self.state().allowed_cores =~= before.state().allowed_cores);
        }
        set
    }
}

/// Fractions of a turn's ownership that no memory writer has.
pub(crate) open spec fn no_such_fraction() -> Map<AccessTurnLoc, real> {
    Map::empty().insert(arbitrary::<AccessTurnLoc>(), -1real)
}

impl LineCell {
    /// The access turns that the scheduler gave to the task of the cell and has not received since.
    pub(crate) open spec fn turn_lease(self) -> Option<TurnLease> {
        match self.credit@.value().dequeued_position {
            Some(dequeued_position) => Some(
                TurnLease {
                    dequeued_position: dequeued_position as nat,
                    owned_turns: self.credit@.value().owned_turns,
                },
            ),
            None => None,
        }
    }
}

/// A schedulable task with the parameters of a scheduler of a line of cells.
pub(crate) type LineTask<Memory, Tables, ProcessorState, Preempter> = SchedulableTask<
    Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
    LineParameters,
    Preempter,
>;

/// Whether the cell is one of the line whose cells are named.
pub(crate) open spec fn is_cell_of(credits: Loc, cell: LineCell) -> bool {
    &&& cell.credit@.id() == credits
    &&& cell.credit@.key() == cell.index
}

/// Whether the cell is one of the line whose cells are named, and its task is neither a given nor a tried task.
pub(crate) open spec fn is_idle_cell(credits: Loc, cell: LineCell) -> bool {
    &&& is_cell_of(credits, cell)
    &&& cell.credit@.value().dequeued_position is None
    &&& !cell.credit@.value().is_tried
}

/// Whether the scheduling parameters are of the scheduler whose line this is, with a cell of the line.
pub(crate) open spec fn is_of_line(
    scheduling_parameters: LineParameters,
    constant: LineConstant,
) -> bool {
    &&& is_bound(scheduling_parameters)
    &&& scheduling_parameters.identity_token@.loc() == constant.scheduler
    &&& scheduling_parameters.identity_token@.value()@ == constant.log()
    &&& is_cell_of(constant.credits, scheduling_parameters.cell)
}

/// What never changes about one scheduler of a line of cells.
pub(crate) ghost struct LineConstant {
    pub(crate) scheduler: Loc,
    /// The shares of the log that the scheduler and its callers have.
    pub(crate) shares: Loc,
    /// The copy of the log that the line of tasks has.
    pub(crate) line_copy: Loc,
    /// The access turns of the cells of the line.
    pub(crate) credits: Loc,
    /// The access turns that the scheduler made, each under its index.
    pub(crate) made_turns: Loc,
    /// The tasks that logical cores have taken out of their cells for a moment, each under its cell.
    pub(crate) tried_tasks: Loc,
    pub(crate) machine: MachineIdentifier,
}

impl LineConstant {
    pub(crate) open spec fn log(self) -> LogConstant {
        LogConstant {
            shares: self.shares,
            line_copy: self.line_copy,
            credits: self.credits,
            made_turns: self.made_turns,
        }
    }
}

/// What the proofs read of a line: its executable fields as sequences, with each tried task in its cell, and its proof-only fields.
pub(crate) ghost struct LineModel<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
> {
    pub(crate) cells: Seq<Option<LineTask<Memory, Tables, ProcessorState, Preempter>>>,
    pub(crate) cells_made: nat,
    pub(crate) given_tasks: Seq<Option<GivenTask>>,
    pub(crate) given_cells: Seq<usize>,
    pub(crate) given_index: Seq<usize>,
    pub(crate) given_count: nat,
    /// For each cell: whether its task needs an access turn.
    pub(crate) may_need_a_turn: Seq<bool>,
    /// The cells of the waiting tasks, in the order in which these were scheduled.
    pub(crate) line: Seq<int>,
    /// For the cell of each waiting task: where in the log the task was scheduled.
    pub(crate) cell_positions: Seq<int>,
    /// For each task the scheduler has, by where in the log it was scheduled: its cell.
    pub(crate) waiting_cells: Map<int, int>,
    /// For each given task with an entry, in the order of `given_tasks`: where in the log it was dequeued.
    pub(crate) given_positions: Seq<int>,
    /// For each given task with an entry, by where in the log it was dequeued: where in `given_tasks` it is.
    pub(crate) given_entries: Map<int, int>,
    /// The cells given to callers whose task neither waits nor is a given task.
    pub(crate) idle_cells: Set<nat>,
    pub(crate) log: Seq<SchedulerEvent<LineTask<Memory, Tables, ProcessorState, Preempter>>>,
    pub(crate) log_copy: Loc,
    /// For each cell given to callers: the access turns that its task needs, and those that it has.
    pub(crate) credits: Map<nat, CellTurns>,
    /// The access turns that the scheduler made.
    pub(crate) made_turns: Set<AccessTurnLoc>,
    /// The access turns whose access ordering is `Serial`.
    pub(crate) serial_turns: Set<AccessTurnLoc>,
    pub(crate) credits_identifier: Loc,
    pub(crate) constant: LineConstant,
}

impl<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
> LineModel<Memory, Tables, ProcessorState, Preempter> {
    pub(crate) open spec fn has_consistent_sizes(self) -> bool {
        let cell_count = self.cells.len();
        &&& cell_count <= usize::MAX
        &&& self.given_tasks.len() == cell_count
        &&& self.given_cells.len() == cell_count
        &&& self.given_index.len() == cell_count
        &&& self.may_need_a_turn.len() == cell_count
        &&& self.cell_positions.len() == cell_count
        &&& self.given_positions.len() == cell_count
        &&& self.cells_made <= cell_count
        &&& self.log_copy == self.constant.line_copy
        &&& self.credits_identifier == self.constant.credits
        &&& forall|cell: nat| #[trigger] self.credits.contains_key(cell) <==> cell < self.cells_made
        &&& forall|cell: int|
            self.cells_made <= cell < cell_count ==> (#[trigger] self.cells[cell]) is None
        &&& forall|cell: nat| #[trigger]
            self.idle_cells.contains(cell) <==> cell < self.cells_made
                && self.cells[cell as int] is None && self.credits.index(
                cell,
            ).dequeued_position is None
        &&& self.idle_cells.len() + self.line.len() + self.given_count == self.cells_made
        &&& forall|cell: int|
            0 <= cell < cell_count ==> (#[trigger] self.may_need_a_turn[cell]) == (cell
                < self.cells_made && !self.credits.index(cell as nat).relevant_turns.is_empty())
    }

    /// Whether the line has the cell of each waiting task once.
    pub(crate) open spec fn has_well_formed_line(self) -> bool {
        let line = self.line;
        &&& line.no_duplicates()
        &&& forall|line_index: int|
            0 <= line_index < line.len() ==> 0 <= (#[trigger] line[line_index]) < self.cells.len()
                && self.cells[line[line_index]] is Some
        &&& forall|cell: int|
            0 <= cell < self.cells.len() && (#[trigger] self.cells[cell]) is Some ==> line.contains(
                cell,
            )
    }
}

/// Whether the task is the scheduled one but for joined address spaces, the turns that it has and its cell's value.
pub(crate) open spec fn is_same_task_but_turns<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
>(
    scheduled: LineTask<Memory, Tables, ProcessorState, Preempter>,
    kept: LineTask<Memory, Tables, ProcessorState, Preempter>,
) -> bool {
    &&& is_bound(scheduled.scheduling_parameters)
    &&& is_same_but_joins_and_turns::<Memory, _, _>(kept.kernel_task, scheduled.kernel_task)
    &&& kept.scheduling_parameters.cores == scheduled.scheduling_parameters.cores
    &&& kept.scheduling_parameters.identity_token == scheduled.scheduling_parameters.identity_token
    &&& kept.scheduling_parameters.cell.index == scheduled.scheduling_parameters.cell.index
    &&& kept.scheduling_parameters.cell.credit@.id()
        == scheduled.scheduling_parameters.cell.credit@.id()
    &&& kept.scheduling_parameters.cell.credit@.key()
        == scheduled.scheduling_parameters.cell.credit@.key()
    &&& kept.scheduling_parameters.needed.turns() == scheduled.scheduling_parameters.needed.turns()
    &&& kept.preempter == scheduled.preempter
}

/// Whether the line keeps the scheduled task as `kept`: the same task with no fraction of a turn.
pub(crate) open spec fn is_kept_as<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
>(
    scheduled: LineTask<Memory, Tables, ProcessorState, Preempter>,
    kept: LineTask<Memory, Tables, ProcessorState, Preempter>,
) -> bool {
    &&& is_same_task_but_turns::<Memory, _, _, _>(scheduled, kept)
    &&& kept.kernel_task.memory_writer.writer_state().owned_turns == Map::<
        AccessTurnLoc,
        real,
    >::empty()
}

impl<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
> LineModel<Memory, Tables, ProcessorState, Preempter> {
    /// Whether the task in the cell is one the log says the scheduler has, as it was scheduled but for joins and its access turns.
    pub(crate) open spec fn waits_in_cell(self, cell: int) -> bool {
        let task = self.cells[cell]->0;
        let enqueued_position = self.cell_positions[cell];
        &&& has_task_at(self.log, enqueued_position, self.log.len() as int)
        &&& self.log[enqueued_position] is Enqueued
        &&& is_kept_as::<Memory, _, _, _>(self.log[enqueued_position]->Enqueued_task, task)
        &&& self.waiting_cells.index(enqueued_position) == cell
        &&& task.scheduling_parameters.cell.index == cell
        &&& is_idle_cell(self.constant.credits, task.scheduling_parameters.cell)
        &&& is_of_line(task.scheduling_parameters, self.constant)
        &&& can_run::<Memory, _>(task.kernel_task, self.constant.machine)
        &&& self.credits.index(cell as nat).relevant_turns
            == task.scheduling_parameters.state().relevant_turns
    }

    pub(crate) open spec fn has_consistent_waiting_tasks(self) -> bool {
        &&& forall|cell: int|
            0 <= cell < self.cells.len() && (#[trigger] self.cells[cell]) is Some
                ==> self.waits_in_cell(cell)
        &&& forall|enqueued_position: int| #[trigger]
            has_task_at(self.log, enqueued_position, self.log.len() as int) ==> {
                let cell = self.waiting_cells.index(enqueued_position);
                &&& 0 <= cell < self.cells.len()
                &&& self.cells[cell] is Some
                &&& self.cell_positions[cell] == enqueued_position
            }
    }
}

/// Whether the fractions are those of a given task: of each turn that the task needs, and all of each serial one.
pub(crate) open spec fn are_given_fractions<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
>(
    owned_turns: Map<AccessTurnLoc, real>,
    task: LineTask<Memory, Tables, ProcessorState, Preempter>,
    serial_turns: Set<AccessTurnLoc>,
) -> bool {
    &&& owned_turns.dom() == relevant_turns_of(task.kernel_task)
    &&& forall|turn: AccessTurnLoc| #[trigger]
        owned_turns.contains_key(turn) ==> 0real < owned_turns.index(turn)
    &&& forall|turn: AccessTurnLoc| #[trigger]
        serial_turns.contains(turn) ==> owned_turns.contains_key(turn) && owned_turns.index(turn)
            == 1real
}

impl<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
> LineModel<Memory, Tables, ProcessorState, Preempter> {
    /// Whether the entry is of a dequeue whose task has its access turns by the log, with that task's needed access turns, cell and fractions.
    pub(crate) open spec fn is_given_in_entry(self, entry: int) -> bool {
        let dequeued_position = self.given_positions[entry];
        let cell = self.given_cells[entry] as int;
        &&& has_turns_at(self.log, dequeued_position, self.log.len() as int)
        &&& self.given_tasks[entry] == Some(given_task_of(self.log[dequeued_position]))
        &&& 0 <= cell < self.cells_made
        &&& self.cells[cell] is None
        &&& self.given_index[cell] == entry
        &&& self.credits.index(cell as nat).dequeued_position == Some(dequeued_position)
        &&& are_given_fractions::<Memory, _, _, _>(
            self.credits.index(cell as nat).owned_turns,
            self.log[dequeued_position]->Dequeued_task,
            self.log[dequeued_position]->Dequeued_serial_turns,
        )
        &&& self.given_entries.index(dequeued_position) == entry
        &&& self.may_need_a_turn[cell]
        &&& self.credits.index(cell as nat).relevant_turns
            == self.log[dequeued_position]->Dequeued_task.scheduling_parameters.state().relevant_turns
        &&& self.log[dequeued_position]->Dequeued_task.scheduling_parameters.cell.index == cell
    }

    /// Whether the dequeue is of a task that needs no access turn.
    pub(crate) open spec fn needs_no_turn_in(self, dequeued_position: int) -> bool {
        self.log[dequeued_position]->Dequeued_task.scheduling_parameters.state().relevant_turns.is_empty()
    }

    pub(crate) open spec fn has_consistent_given_tasks(self) -> bool {
        &&& forall|entry: int|
            0 <= entry < self.given_count ==> #[trigger] self.is_given_in_entry(entry)
        &&& forall|dequeued_position: int| #[trigger]
            has_turns_at(self.log, dequeued_position, self.log.len() as int) ==> {
                let entry = self.given_entries.index(dequeued_position);
                ||| self.needs_no_turn_in(dequeued_position)
                ||| 0 <= entry < self.given_count && self.given_positions[entry]
                    == dequeued_position
            }
        &&& forall|cell: nat|
            cell < self.cells_made && (#[trigger] self.credits.index(
                cell,
            )).dequeued_position is Some ==> {
                let entry = self.given_index[cell as int] as int;
                let dequeued_position = self.credits.index(cell).dequeued_position->0;
                &&& 0 <= entry < self.given_count
                &&& self.given_cells[entry] == cell
                &&& self.given_positions[entry] == dequeued_position
            }
    }
}

/// Whether the scheduling parameters are of a task that needs exactly the turns that the task needs.
pub(crate) open spec fn has_every_relevant_turn<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
>(task: LineTask<Memory, Tables, ProcessorState, Preempter>) -> bool {
    task.scheduling_parameters.state().relevant_turns == relevant_turns_of(task.kernel_task)
}

impl<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
> LineModel<Memory, Tables, ProcessorState, Preempter> {
    /// Whether the scheduling parameters of every task that the log says was scheduled or dequeued are of a task that needs the same turns.
    pub(crate) open spec fn has_every_relevant_turn_in_log(self) -> bool {
        forall|position: int|
            0 <= position < self.log.len() ==> {
                &&& (#[trigger] self.log[position]) is Enqueued ==> has_every_relevant_turn::<
                    Memory,
                    _,
                    _,
                    _,
                >(self.log[position]->Enqueued_task)
                &&& self.log[position] is Dequeued ==> has_every_relevant_turn::<Memory, _, _, _>(
                    self.log[position]->Dequeued_task,
                )
            }
    }

    /// Whether the scheduler made exactly the access turns that the log says it made.
    pub(crate) open spec fn has_every_made_turn_of_log(self) -> bool {
        &&& forall|position: int|
            0 <= position < self.log.len() && (
            #[trigger] self.log[position]) is ParallelAccessTurnCreated
                ==> self.made_turns.contains(self.log[position]->ParallelAccessTurnCreated_turn)
        &&& forall|turn: AccessTurnLoc| #[trigger]
            self.made_turns.contains(turn) ==> self.log.contains(
                SchedulerEvent::ParallelAccessTurnCreated { turn },
            )
    }

    /// Whether the serial access turns are those that the log says are, each of which the scheduler made.
    pub(crate) open spec fn has_consistent_access_orderings(self) -> bool {
        &&& self.serial_turns.subset_of(self.made_turns)
        &&& forall|turn: AccessTurnLoc|
            #![trigger self.serial_turns.contains(turn)]
            #![trigger is_serial_turn_at(self.log, turn, self.log.len() as int)]
            self.serial_turns.contains(turn) == is_serial_turn_at(
                self.log,
                turn,
                self.log.len() as int,
            )
    }

    /// The access turns that a dequeue of the task now gives it with all of their ownership.
    pub(crate) open spec fn serial_turns_of(
        self,
        task: LineTask<Memory, Tables, ProcessorState, Preempter>,
    ) -> Set<AccessTurnLoc> {
        task.scheduling_parameters.state().relevant_turns.intersect(self.serial_turns)
    }

    pub(crate) open spec fn is_consistent(self) -> bool {
        &&& self.has_consistent_sizes()
        &&& self.has_well_formed_line()
        &&& self.has_consistent_waiting_tasks()
        &&& self.has_consistent_given_tasks()
        &&& self.has_every_relevant_turn_in_log()
        &&& self.has_every_made_turn_of_log()
        &&& self.has_consistent_access_orderings()
        &&& is_possible_log(self.log)
    }

    /// Whether the task waiting in the cell may run on the logical core and have its access turns with every given task.
    pub(crate) open spec fn is_runnable_cell(self, cell: int, core_index: CoreIndex) -> bool {
        let task = self.cells[cell]->0;
        &&& task.scheduling_parameters.cores.has_core(core_index)
        &&& self.may_join_given_tasks(cell)
    }

    /// Whether the task waiting in the cell may have its access turns at the same time as each given task.
    pub(crate) open spec fn may_join_given_tasks(self, cell: int) -> bool {
        let task = self.cells[cell]->0;
        forall|entry: int|
            0 <= entry < self.given_count ==> may_be_given_together(
                task.scheduling_parameters.state().relevant_turns,
                self.serial_turns,
                #[trigger] self.given_tasks[entry]->0,
            )
    }

    /// Shows that the log allows a dequeue of a runnable cell's task.
    pub(crate) proof fn lemma_runnable_cell_may_be_dequeued(self, cell: int, core_index: CoreIndex)
        requires
            self.is_consistent(),
            0 <= cell < self.cells.len(),
            self.cells[cell] is Some,
            self.is_runnable_cell(cell, core_index),
        ensures
            ({
                let enqueued_position = self.cell_positions[cell];
                let task = self.cells[cell]->0;
                let scheduled = self.log[enqueued_position]->Enqueued_task;
                let end = self.log.len() as int;
                &&& has_task_at(self.log, enqueued_position, end)
                &&& self.log[enqueued_position] is Enqueued
                &&& is_kept_as::<Memory, _, _, _>(scheduled, task)
                &&& has_every_relevant_turn::<Memory, _, _, _>(scheduled)
                &&& may_be_dequeued_at(self.log, enqueued_position, core_index, end)
            }),
    {
        let enqueued_position = self.cell_positions[cell];
        let task = self.cells[cell]->0;
        let end = self.log.len() as int;
        let log = self.log;
        let scheduled = log[enqueued_position]->Enqueued_task;
        assert(self.waits_in_cell(cell));
        assert(log[enqueued_position] is Enqueued);
        assert(has_every_relevant_turn::<Memory, _, _, _>(scheduled));
        assert forall|given: int| #[trigger]
            has_turns_at(log, given, end) implies may_have_turns_together(
            log,
            scheduled,
            given,
            end,
        ) by {
            if !self.needs_no_turn_in(given) {
                let entry = self.given_entries.index(given);
                assert(self.is_given_in_entry(entry));
                let relevant_turns = task.scheduling_parameters.state().relevant_turns;
                let other = self.given_tasks[entry]->0;
                assert(may_be_given_together(relevant_turns, self.serial_turns, other));
                assert(relevant_turns == scheduled.scheduling_parameters.state().relevant_turns);
                assert(other == given_task_of(log[given]));
            }
        }
        assert(scheduled.scheduling_parameters.state().allowed_cores.contains(core_index));
    }

    /// Shows that each task that is runnable on the logical core is a skipped one when the task of each cell that is runnable there is.
    pub(crate) proof fn lemma_every_runnable_task_is_skipped(
        self,
        core_index: CoreIndex,
        skipped_tasks: Set<LineTask<Memory, Tables, ProcessorState, Preempter>>,
    )
        requires
            self.is_consistent(),
            forall|line_index: int|
                0 <= line_index < self.line.len() && self.is_runnable_cell(
                    #[trigger] self.line[line_index],
                    core_index,
                ) ==> skipped_tasks.contains(
                    self.log[self.cell_positions[self.line[line_index]]]->Enqueued_task,
                ),
        ensures
            forall|enqueued_position: int| #[trigger]
                may_be_dequeued_at(self.log, enqueued_position, core_index, self.log.len() as int)
                    ==> skipped_tasks.contains(self.log[enqueued_position]->Enqueued_task),
    {
        let log = self.log;
        let end = log.len() as int;
        assert forall|enqueued_position: int| #[trigger]
            may_be_dequeued_at(
                log,
                enqueued_position,
                core_index,
                end,
            ) implies skipped_tasks.contains(log[enqueued_position]->Enqueued_task) by {
            assert(has_task_at(log, enqueued_position, end));
            let cell = self.waiting_cells.index(enqueued_position);
            assert(self.cells[cell] is Some);
            assert(self.waits_in_cell(cell));
            assert(self.line.contains(cell));
            let line_index = choose|line_index: int|
                0 <= line_index < self.line.len() && self.line[line_index] == cell;
            let task = self.cells[cell]->0;
            let scheduled = log[enqueued_position]->Enqueued_task;
            assert(is_kept_as::<Memory, _, _, _>(scheduled, task));
            assert(task.scheduling_parameters.cores.has_core(core_index));
            assert forall|entry: int| 0 <= entry < self.given_count implies may_be_given_together(
                task.scheduling_parameters.state().relevant_turns,
                self.serial_turns,
                #[trigger] self.given_tasks[entry]->0,
            ) by {
                assert(self.is_given_in_entry(entry));
                let given = self.given_positions[entry];
                assert(has_turns_at(log, given, end));
                assert(self.given_tasks[entry]->0 == given_task_of(log[given]));
                assert(may_have_turns_together(log, scheduled, given, end));
            }
            assert(self.is_runnable_cell(self.line[line_index], core_index));
        }
    }

    /// Shows that the line is well formed with a cell added at its end.
    pub(crate) proof fn lemma_line_with_cell(
        self,
        before: LineModel<Memory, Tables, ProcessorState, Preempter>,
        cell: int,
    )
        requires
            before.has_well_formed_line(),
            0 <= cell < before.cells.len(),
            before.cells[cell] is None,
            self.cells.len() == before.cells.len(),
            self.cells[cell] is Some,
            forall|other: int|
                0 <= other < before.cells.len() && other != cell ==> #[trigger] self.cells[other]
                    == before.cells[other],
            self.line == before.line.push(cell),
        ensures
            self.has_well_formed_line(),
    {
        let line = before.line;
        let longer = self.line;
        assert forall|line_index: int| 0 <= line_index < line.len() implies line[line_index]
            != cell by {
            assert(before.cells[line[line_index]] is Some);
        }
        assert forall|first: int, second: int|
            0 <= first < longer.len() && 0 <= second < longer.len() && first
                != second implies longer[first] != longer[second] by {
            if first < line.len() && second < line.len() {
                assert(line[first] != line[second]);
            }
        }
        assert forall|line_index: int| 0 <= line_index < longer.len() implies 0 <= (
        #[trigger] longer[line_index]) < self.cells.len()
            && self.cells[longer[line_index]] is Some by {
            if line_index < line.len() {
                assert(0 <= line[line_index] < before.cells.len());
                assert(before.cells[line[line_index]] is Some);
            }
        }
        assert forall|other: int|
            0 <= other < self.cells.len() && (
            #[trigger] self.cells[other]) is Some implies longer.contains(other) by {
            if other == cell {
                assert(longer[line.len() as int] == other);
            } else {
                assert(before.cells[other] is Some);
                assert(line.contains(other));
                let line_index = choose|line_index: int|
                    0 <= line_index < line.len() && line[line_index] == other;
                assert(longer[line_index] == other);
            }
        }
    }
}

/// Whether `shorter` is the line without its cell at `line_index`.
pub(crate) open spec fn is_line_without(
    line: Seq<int>,
    shorter: Seq<int>,
    line_index: int,
) -> bool {
    &&& 0 <= line_index < line.len()
    &&& shorter.len() == line.len() - 1
    &&& forall|at: int|
        0 <= at < shorter.len() ==> #[trigger] shorter[at] == line[if at < line_index {
            at
        } else {
            at + 1
        }]
}

/// Shows that a sequence with one element removed is the line without its cell there.
pub(crate) proof fn lemma_remove_is_line_without(line: Seq<int>, line_index: int)
    requires
        0 <= line_index < line.len(),
    ensures
        is_line_without(line, line.remove(line_index), line_index),
{
}

impl<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
> LineModel<Memory, Tables, ProcessorState, Preempter> {
    /// Shows that the line is well formed without one of its cells once that cell's task has left it.
    pub(crate) proof fn lemma_line_without_cell(
        self,
        before: LineModel<Memory, Tables, ProcessorState, Preempter>,
        line_index: int,
    )
        requires
            before.has_well_formed_line(),
            is_line_without(before.line, self.line, line_index),
            self.cells == before.cells.update(before.line[line_index], None),
        ensures
            self.has_well_formed_line(),
    {
        let line = before.line;
        let shorter = self.line;
        let cell = line[line_index];
        assert forall|first: int, second: int|
            0 <= first < shorter.len() && 0 <= second < shorter.len() && first
                != second implies shorter[first] != shorter[second] by {
            let first_before = if first < line_index {
                first
            } else {
                first + 1
            };
            let second_before = if second < line_index {
                second
            } else {
                second + 1
            };
            assert(line[first_before] != line[second_before]);
        }
        assert forall|at: int| 0 <= at < shorter.len() implies 0 <= (#[trigger] shorter[at])
            < self.cells.len() && self.cells[shorter[at]] is Some by {
            let at_before = if at < line_index {
                at
            } else {
                at + 1
            };
            assert(shorter[at] == line[at_before]);
            assert(line[at_before] != line[line_index]);
            assert(0 <= line[at_before] < before.cells.len());
            assert(before.cells[line[at_before]] is Some);
        }
        assert forall|other: int|
            0 <= other < self.cells.len() && (
            #[trigger] self.cells[other]) is Some implies shorter.contains(other) by {
            assert(other != cell);
            assert(before.cells[other] is Some);
            assert(line.contains(other));
            let at = choose|at: int| 0 <= at < line.len() && line[at] == other;
            if at < line_index {
                assert(shorter[at] == other);
            } else {
                assert(shorter[at - 1] == other);
            }
        }
    }

    /// Shows that a consistent line keeps each cell, entry and task with no entry as it was when its log gains an event.
    pub(crate) proof fn lemma_kept_with_event(
        self,
        event: SchedulerEvent<LineTask<Memory, Tables, ProcessorState, Preempter>>,
    )
        requires
            self.is_consistent(),
            is_possible_event_at(self.log.push(event), self.log.len() as int),
        ensures
            forall|cell: int|
                0 <= cell < self.cells.len() && (#[trigger] self.cells[cell]) is Some ==> {
                    let enqueued_position = self.cell_positions[cell];
                    &&& 0 <= enqueued_position < self.log.len()
                    &&& self.log.push(event)[enqueued_position] == self.log[enqueued_position]
                    &&& has_task_at(
                        self.log.push(event),
                        enqueued_position,
                        self.log.len() as int + 1,
                    ) == !(event is Dequeued && event->Dequeued_enqueued_position
                        == enqueued_position)
                },
            forall|entry: int|
                0 <= entry < self.given_count ==> {
                    let dequeued_position = #[trigger] self.given_positions[entry];
                    &&& 0 <= dequeued_position < self.log.len()
                    &&& self.log.push(event)[dequeued_position] == self.log[dequeued_position]
                    &&& has_turns_at(
                        self.log.push(event),
                        dequeued_position,
                        self.log.len() as int + 1,
                    ) == !receives_turns_of(event, dequeued_position)
                },
            forall|position: int|
                0 <= position < self.log.len() ==> {
                    &&& (#[trigger] self.log.push(event)[position]) is Enqueued
                        ==> has_every_relevant_turn::<Memory, _, _, _>(
                        self.log.push(event)[position]->Enqueued_task,
                    )
                    &&& self.log.push(event)[position] is Dequeued ==> has_every_relevant_turn::<
                        Memory,
                        _,
                        _,
                        _,
                    >(self.log.push(event)[position]->Dequeued_task)
                },
            forall|turn: AccessTurnLoc| #[trigger]
                is_serial_turn_at(self.log.push(event), turn, self.log.len() as int + 1)
                    == serial_turns_after(self.serial_turns, event).contains(turn),
            forall|turn: AccessTurnLoc| #[trigger]
                self.made_turns.contains(turn) ==> self.log.push(event).contains(
                    SchedulerEvent::ParallelAccessTurnCreated { turn },
                ),
    {
        broadcast use vstd::set::group_set_lemmas;

        let log = self.log;
        let pushed = log.push(event);
        let end = log.len() as int;
        lemma_end_of_log_with_event(log, event);
        assert forall|cell: int|
            0 <= cell < self.cells.len() && (#[trigger] self.cells[cell]) is Some implies {
            let enqueued_position = self.cell_positions[cell];
            &&& 0 <= enqueued_position < end
            &&& pushed[enqueued_position] == log[enqueued_position]
            &&& has_task_at(pushed, enqueued_position, end + 1) == !(event is Dequeued
                && event->Dequeued_enqueued_position == enqueued_position)
        } by {
            assert(self.waits_in_cell(cell));
            let enqueued_position = self.cell_positions[cell];
            assert(has_task_at(log, enqueued_position, end));
            assert(has_task_at(pushed, enqueued_position, end + 1) == !(event is Dequeued
                && event->Dequeued_enqueued_position == enqueued_position));
        }
        assert forall|entry: int| 0 <= entry < self.given_count implies {
            let dequeued_position = #[trigger] self.given_positions[entry];
            &&& 0 <= dequeued_position < end
            &&& pushed[dequeued_position] == log[dequeued_position]
            &&& has_turns_at(pushed, dequeued_position, end + 1) == !receives_turns_of(
                event,
                dequeued_position,
            )
        } by {
            assert(self.is_given_in_entry(entry));
            let dequeued_position = self.given_positions[entry];
            assert(has_turns_at(log, dequeued_position, end));
            assert(has_turns_at(pushed, dequeued_position, end + 1) == !receives_turns_of(
                event,
                dequeued_position,
            ));
        }
        assert forall|position: int| 0 <= position < end implies {
            &&& (#[trigger] pushed[position]) is Enqueued ==> has_every_relevant_turn::<
                Memory,
                _,
                _,
                _,
            >(pushed[position]->Enqueued_task)
            &&& pushed[position] is Dequeued ==> has_every_relevant_turn::<Memory, _, _, _>(
                pushed[position]->Dequeued_task,
            )
        } by {
            assert(pushed[position] == log[position]);
            assert(log[position] is Enqueued ==> has_every_relevant_turn::<Memory, _, _, _>(
                log[position]->Enqueued_task,
            ));
        }
        assert forall|turn: AccessTurnLoc| #[trigger]
            is_serial_turn_at(pushed, turn, end + 1) == serial_turns_after(
                self.serial_turns,
                event,
            ).contains(turn) by {
            lemma_access_ordering_after_event(log, event, turn);
            assert(self.serial_turns.contains(turn) == is_serial_turn_at(log, turn, end));
        }
        assert forall|turn: AccessTurnLoc| #[trigger]
            self.made_turns.contains(turn) implies pushed.contains(
            SchedulerEvent::ParallelAccessTurnCreated { turn },
        ) by {
            let made = SchedulerEvent::<
                LineTask<Memory, Tables, ProcessorState, Preempter>,
            >::ParallelAccessTurnCreated { turn };
            assert(log.contains(made));
            let position = choose|position: int| 0 <= position < end && log[position] == made;
            assert(pushed[position] == made);
        }
    }

    /// The line after a step that scheduled the task, which waits in the cell.
    pub(crate) open spec fn model_scheduled(
        self,
        cell: int,
        scheduled: LineTask<Memory, Tables, ProcessorState, Preempter>,
        kept: LineTask<Memory, Tables, ProcessorState, Preempter>,
    ) -> LineModel<Memory, Tables, ProcessorState, Preempter> {
        let end = self.log.len() as int;
        LineModel {
            cells: self.cells.update(cell, Some(kept)),
            line: self.line.push(cell),
            cell_positions: self.cell_positions.update(cell, end),
            waiting_cells: self.waiting_cells.insert(end, cell),
            idle_cells: self.idle_cells.remove(cell as nat),
            log: self.log.push(SchedulerEvent::Enqueued { task: scheduled }),
            ..self
        }
    }

    /// Shows that the line is consistent after a step that scheduled a task whose own cell is idle.
    pub(crate) proof fn lemma_model_scheduled(
        self,
        cell: int,
        scheduled: LineTask<Memory, Tables, ProcessorState, Preempter>,
        kept: LineTask<Memory, Tables, ProcessorState, Preempter>,
    )
        requires
            self.is_consistent(),
            0 <= cell < self.cells_made,
            self.cells[cell] is None,
            self.credits.index(cell as nat).dequeued_position is None,
            kept.scheduling_parameters.cell.index == cell,
            is_idle_cell(self.constant.credits, kept.scheduling_parameters.cell),
            is_of_line(kept.scheduling_parameters, self.constant),
            can_run::<Memory, _>(kept.kernel_task, self.constant.machine),
            is_kept_as::<Memory, _, _, _>(scheduled, kept),
            has_every_relevant_turn::<Memory, _, _, _>(scheduled),
            self.credits.index(cell as nat).relevant_turns
                == kept.scheduling_parameters.state().relevant_turns,
        ensures
            self.model_scheduled(cell, scheduled, kept).is_consistent(),
    {
        broadcast use vstd::set::group_set_lemmas;

        let after = self.model_scheduled(cell, scheduled, kept);
        let event = SchedulerEvent::Enqueued { task: scheduled };
        let end = self.log.len() as int;
        assert(self.log.push(event)[end] == event);
        assert(is_possible_event_at(self.log.push(event), end));
        lemma_end_of_log_with_event(self.log, event);
        self.lemma_kept_with_event(event);
        assert(after.log == self.log.push(event));
        assert(after.log.len() == end + 1);
        assert(after.log[end] == event);
        assert(self.idle_cells.contains(cell as nat));
        assert(after.has_consistent_sizes()) by {
            assert forall|other: nat| #[trigger]
                after.idle_cells.contains(other) <==> other < after.cells_made
                    && after.cells[other as int] is None && after.credits.index(
                    other,
                ).dequeued_position is None by {
                if other != cell {
                    assert(self.idle_cells.contains(other) <==> other < self.cells_made
                        && self.cells[other as int] is None && self.credits.index(
                        other,
                    ).dequeued_position is None);
                }
            }
        }
        after.lemma_line_with_cell(self, cell);
        assert(has_task_at(after.log, end, end + 1));
        assert forall|other: int|
            0 <= other < after.cells.len() && (
            #[trigger] after.cells[other]) is Some implies after.waits_in_cell(other) by {
            if other != cell {
                assert(self.cells[other] is Some);
                assert(self.waits_in_cell(other));
                let enqueued_position = self.cell_positions[other];
                assert(has_task_at(after.log, enqueued_position, end + 1));
            }
        }
        assert forall|enqueued_position: int| #[trigger]
            has_task_at(after.log, enqueued_position, after.log.len() as int) implies {
            let other = after.waiting_cells.index(enqueued_position);
            &&& 0 <= other < after.cells.len()
            &&& after.cells[other] is Some
            &&& after.cell_positions[other] == enqueued_position
        } by {
            assert(has_task_at(after.log, enqueued_position, end + 1));
            if enqueued_position != end {
                assert(has_task_at(self.log, enqueued_position, end));
            }
        }
        assert forall|entry: int|
            0 <= entry < after.given_count implies #[trigger] after.is_given_in_entry(entry) by {
            assert(self.is_given_in_entry(entry));
            let dequeued_position = self.given_positions[entry];
            assert(has_turns_at(after.log, dequeued_position, end + 1));
            assert(self.given_cells[entry] != cell);
        }
        assert forall|dequeued_position: int| #[trigger]
            has_turns_at(after.log, dequeued_position, after.log.len() as int) implies {
            let entry = after.given_entries.index(dequeued_position);
            ||| after.needs_no_turn_in(dequeued_position)
            ||| 0 <= entry < after.given_count && after.given_positions[entry] == dequeued_position
        } by {
            assert(has_turns_at(after.log, dequeued_position, end + 1));
            assert(has_turns_at(self.log, dequeued_position, end));
            assert(after.log[dequeued_position] == self.log[dequeued_position]);
        }
        assert forall|other: nat|
            other < after.cells_made && (#[trigger] after.credits.index(
                other,
            )).dequeued_position is Some implies {
            let entry = after.given_index[other as int] as int;
            let dequeued_position = after.credits.index(other).dequeued_position->0;
            &&& 0 <= entry < after.given_count
            &&& after.given_cells[entry] == other
            &&& after.given_positions[entry] == dequeued_position
        } by {
            assert(other != cell);
        }
        assert(after.has_every_relevant_turn_in_log());
        crate::log::lemma_log_with_possible_event(self.log, event);
    }

    /// The line after a dequeue of the task waiting at `line_index`, which gets an entry when it needs an access turn.
    pub(crate) open spec fn model_dequeued(
        self,
        line_index: int,
        core_index: CoreIndex,
        owned_turns: Map<AccessTurnLoc, real>,
    ) -> LineModel<Memory, Tables, ProcessorState, Preempter> {
        let cell = self.line[line_index];
        let enqueued_position = self.cell_positions[cell];
        let task = self.log[enqueued_position]->Enqueued_task;
        let entry = self.given_count as int;
        let end = self.log.len() as int;
        let may_need_a_turn = self.may_need_a_turn[cell];
        let event = SchedulerEvent::Dequeued {
            enqueued_position: enqueued_position as nat,
            task,
            core_index,
            serial_turns: self.serial_turns_of(task),
        };
        LineModel {
            cells: self.cells.update(cell, None),
            line: self.line.remove(line_index),
            given_tasks: if may_need_a_turn {
                self.given_tasks.update(entry, Some(given_task_of(event)))
            } else {
                self.given_tasks
            },
            given_cells: if may_need_a_turn {
                self.given_cells.update(entry, cell as usize)
            } else {
                self.given_cells
            },
            given_index: if may_need_a_turn {
                self.given_index.update(cell, entry as usize)
            } else {
                self.given_index
            },
            given_count: if may_need_a_turn {
                (entry + 1) as nat
            } else {
                self.given_count
            },
            given_positions: if may_need_a_turn {
                self.given_positions.update(entry, end)
            } else {
                self.given_positions
            },
            given_entries: if may_need_a_turn {
                self.given_entries.insert(end, entry)
            } else {
                self.given_entries
            },
            idle_cells: if may_need_a_turn {
                self.idle_cells
            } else {
                self.idle_cells.insert(cell as nat)
            },
            credits: if may_need_a_turn {
                self.credits.insert(
                    cell as nat,
                    CellTurns {
                        dequeued_position: Some(end),
                        owned_turns,
                        ..self.credits.index(cell as nat)
                    },
                )
            } else {
                self.credits
            },
            log: self.log.push(event),
            ..self
        }
    }

    /// Shows that the line is consistent after a dequeue of a runnable task, and that an entry for it was free.
    pub(crate) proof fn lemma_model_dequeued(
        self,
        line_index: int,
        core_index: CoreIndex,
        owned_turns: Map<AccessTurnLoc, real>,
    )
        requires
            self.is_consistent(),
            0 <= line_index < self.line.len(),
            are_given_fractions::<Memory, _, _, _>(
                owned_turns,
                self.log[self.cell_positions[self.line[line_index]]]->Enqueued_task,
                self.serial_turns_of(
                    self.log[self.cell_positions[self.line[line_index]]]->Enqueued_task,
                ),
            ),
            may_be_dequeued_at(
                self.log,
                self.cell_positions[self.line[line_index]],
                core_index,
                self.log.len() as int,
            ),
        ensures
            self.model_dequeued(line_index, core_index, owned_turns).is_consistent(),
            self.given_count < self.cells.len(),
    {
        broadcast use vstd::set::group_set_lemmas;

        let after = self.model_dequeued(line_index, core_index, owned_turns);
        let cell = self.line[line_index];
        let enqueued_position = self.cell_positions[cell];
        let task = self.log[enqueued_position]->Enqueued_task;
        let entry = self.given_count as int;
        let end = self.log.len() as int;
        let may_need_a_turn = self.may_need_a_turn[cell];
        let event = SchedulerEvent::Dequeued {
            enqueued_position: enqueued_position as nat,
            task,
            core_index,
            serial_turns: self.serial_turns_of(task),
        };
        crate::log::lemma_dequeue_is_possible(
            self.log,
            enqueued_position as nat,
            task,
            core_index,
            self.serial_turns_of(task),
        );
        lemma_end_of_log_with_event(self.log, event);
        self.lemma_kept_with_event(event);
        assert(after.log == self.log.push(event));
        assert(after.log.len() == end + 1);
        assert(after.log[end] == event);
        assert(self.cells[cell] is Some);
        assert(self.waits_in_cell(cell));
        assert(self.log[enqueued_position] is Enqueued);
        assert(has_every_relevant_turn::<Memory, _, _, _>(task));
        assert(cell < self.cells_made);
        assert(entry < self.cells.len());
        assert(task.scheduling_parameters.cell.index == cell);
        assert(may_need_a_turn == !task.scheduling_parameters.state().relevant_turns.is_empty());
        assert(self.credits.index(cell as nat).dequeued_position is None) by {
            if self.credits.index(cell as nat).dequeued_position is Some {
                self.lemma_given_cell_is_at_its_dequeue(cell);
            }
        }
        assert(after.has_consistent_sizes()) by {
            assert(!self.idle_cells.contains(cell as nat));
            assert forall|other: nat| #[trigger]
                after.idle_cells.contains(other) <==> other < after.cells_made
                    && after.cells[other as int] is None && after.credits.index(
                    other,
                ).dequeued_position is None by {
                assert(self.idle_cells.contains(other) <==> other < self.cells_made
                    && self.cells[other as int] is None && self.credits.index(
                    other,
                ).dequeued_position is None);
            }
            assert forall|other: nat| #[trigger]
                after.credits.contains_key(other) <==> other < after.cells_made by {
                assert(self.credits.contains_key(other) <==> other < self.cells_made);
            }
        }
        lemma_remove_is_line_without(self.line, line_index);
        after.lemma_line_without_cell(self, line_index);
        assert forall|other: int|
            0 <= other < after.cells.len() && (
            #[trigger] after.cells[other]) is Some implies after.waits_in_cell(other) by {
            assert(self.cells[other] is Some);
            assert(self.waits_in_cell(other));
            let other_at = self.cell_positions[other];
            assert(other_at != enqueued_position);
            assert(has_task_at(after.log, other_at, end + 1));
        }
        assert forall|other_at: int| #[trigger]
            has_task_at(after.log, other_at, after.log.len() as int) implies {
            let other = after.waiting_cells.index(other_at);
            &&& 0 <= other < after.cells.len()
            &&& after.cells[other] is Some
            &&& after.cell_positions[other] == other_at
        } by {
            assert(has_task_at(after.log, other_at, end + 1));
            assert(has_task_at(self.log, other_at, end));
            assert(other_at != enqueued_position);
        }
        assert(has_turns_at(after.log, end, end + 1));
        assert forall|other: int|
            0 <= other < after.given_count implies #[trigger] after.is_given_in_entry(other) by {
            if other < entry {
                assert(self.is_given_in_entry(other));
                let other_at = self.given_positions[other];
                assert(has_turns_at(after.log, other_at, end + 1));
                assert(self.given_cells[other] != cell);
            }
        }
        assert forall|other_at: int| #[trigger]
            has_turns_at(after.log, other_at, after.log.len() as int) implies {
            let other = after.given_entries.index(other_at);
            ||| after.needs_no_turn_in(other_at)
            ||| 0 <= other < after.given_count && after.given_positions[other] == other_at
        } by {
            assert(has_turns_at(after.log, other_at, end + 1));
            if other_at != end {
                assert(has_turns_at(self.log, other_at, end));
                assert(after.log[other_at] == self.log[other_at]);
            }
        }
        assert forall|other: nat|
            other < after.cells_made && (#[trigger] after.credits.index(
                other,
            )).dequeued_position is Some implies {
            let other_entry = after.given_index[other as int] as int;
            let dequeued_position = after.credits.index(other).dequeued_position->0;
            &&& 0 <= other_entry < after.given_count
            &&& after.given_cells[other_entry] == other
            &&& after.given_positions[other_entry] == dequeued_position
        } by {
            if other != cell || !may_need_a_turn {
                assert(self.credits.index(other).dequeued_position is Some);
            }
        }
        assert(self.log[enqueued_position] is Enqueued);
        assert(has_every_relevant_turn::<Memory, _, _, _>(task));
        assert(after.has_every_relevant_turn_in_log());
        crate::log::lemma_log_with_possible_event(self.log, event);
    }

    /// The line after a step that received the access turns of the given task of the cell, whose entry is gone.
    pub(crate) open spec fn model_received(self, cell: int) -> LineModel<
        Memory,
        Tables,
        ProcessorState,
        Preempter,
    > {
        let dequeued_position = self.credits.index(cell as nat).dequeued_position->0;
        let entry = self.given_index[cell] as int;
        let last = self.given_count - 1;
        let moved_cell = self.given_cells[last];
        let moved_at = self.given_positions[last];
        LineModel {
            credits: self.credits.insert(
                cell as nat,
                CellTurns {
                    dequeued_position: None,
                    owned_turns: Map::empty(),
                    ..self.credits.index(cell as nat)
                },
            ),
            idle_cells: self.idle_cells.insert(cell as nat),
            log: self.log.push(
                SchedulerEvent::TurnsReceived { dequeued_position: dequeued_position as nat },
            ),
            given_tasks: self.given_tasks.update(entry, self.given_tasks[last]),
            given_cells: self.given_cells.update(entry, moved_cell),
            given_index: self.given_index.update(moved_cell as int, entry as usize),
            given_count: last as nat,
            given_positions: self.given_positions.update(entry, moved_at),
            given_entries: self.given_entries.insert(moved_at, entry),
            ..self
        }
    }

    /// Shows that the given tasks stay consistent after a step that received the access turns of the cell's given task.
    proof fn lemma_given_tasks_after_receive(self, cell: int)
        requires
            self.is_consistent(),
            0 <= cell < self.cells_made,
            self.credits.index(cell as nat).dequeued_position is Some,
        ensures
            self.model_received(cell).has_consistent_given_tasks(),
            self.given_count > 0,
    {
        broadcast use vstd::set::group_set_lemmas;

        let after = self.model_received(cell);
        let dequeued_position = self.credits.index(cell as nat).dequeued_position->0;
        let entry = self.given_index[cell] as int;
        let last = self.given_count - 1;
        let moved_cell = self.given_cells[last] as int;
        let moved_at = self.given_positions[last];
        let end = self.log.len() as int;
        let event = SchedulerEvent::<
            LineTask<Memory, Tables, ProcessorState, Preempter>,
        >::TurnsReceived { dequeued_position: dequeued_position as nat };
        assert(self.log.push(event)[end] == event);
        self.lemma_given_cell_is_at_its_dequeue(cell);
        lemma_push_keeps_turns(self.log, event, dequeued_position, end);
        assert(is_possible_event_at(self.log.push(event), end));
        lemma_end_of_log_with_event(self.log, event);
        self.lemma_kept_with_event(event);
        assert(after.log == self.log.push(event));
        assert(after.log.len() == end + 1);
        self.lemma_given_cell_is_at_its_dequeue(cell);
        assert(self.is_given_in_entry(entry));
        assert(self.is_given_in_entry(last));
        assert(entry != last ==> moved_at != dequeued_position && moved_cell != cell);
        assert forall|other: int|
            0 <= other < after.given_count implies #[trigger] after.is_given_in_entry(other) by {
            if other == entry {
                assert(entry != last);
                assert(has_turns_at(after.log, moved_at, end + 1));
            } else {
                assert(self.is_given_in_entry(other));
                let other_at = self.given_positions[other];
                let other_cell = self.given_cells[other] as int;
                assert(other_at != dequeued_position);
                assert(other_cell != cell);
                assert(other_at != moved_at);
                assert(other_cell != moved_cell);
                assert(has_turns_at(after.log, other_at, end + 1));
            }
        }
        assert forall|other_at: int| #[trigger]
            has_turns_at(after.log, other_at, after.log.len() as int) implies {
            let other = after.given_entries.index(other_at);
            ||| after.needs_no_turn_in(other_at)
            ||| 0 <= other < after.given_count && after.given_positions[other] == other_at
        } by {
            assert(has_turns_at(after.log, other_at, end + 1));
            assert(has_turns_at(self.log, other_at, end));
            assert(other_at != dequeued_position);
            assert(after.log[other_at] == self.log[other_at]);
            if !self.needs_no_turn_in(other_at) {
                let other = self.given_entries.index(other_at);
                assert(self.is_given_in_entry(other));
                if other == last {
                    assert(other_at == moved_at);
                    assert(entry != last);
                } else {
                    assert(other != entry);
                    assert(other_at != moved_at);
                }
            }
        }
        assert forall|other: nat|
            other < after.cells_made && (#[trigger] after.credits.index(
                other,
            )).dequeued_position is Some implies {
            let other_entry = after.given_index[other as int] as int;
            let other_at = after.credits.index(other).dequeued_position->0;
            &&& 0 <= other_entry < after.given_count
            &&& after.given_cells[other_entry] == other
            &&& after.given_positions[other_entry] == other_at
        } by {
            assert(other != cell);
            assert(self.credits.index(other).dequeued_position is Some);
            let other_entry = self.given_index[other as int] as int;
            assert(self.is_given_in_entry(other_entry));
            if other == moved_cell {
                assert(other_entry == last);
                assert(entry != last);
            } else {
                assert(other_entry != entry);
                assert(other_entry != last);
            }
        }
    }

    /// Shows that a cell with a given task is where the log says that the task was dequeued, and that the task has its access turns there.
    pub(crate) proof fn lemma_given_cell_is_at_its_dequeue(self, cell: int)
        requires
            self.is_consistent(),
            0 <= cell < self.cells_made,
            self.credits.index(cell as nat).dequeued_position is Some,
        ensures
            ({
                let dequeued_position = self.credits.index(cell as nat).dequeued_position->0;
                &&& has_turns_at(self.log, dequeued_position, self.log.len() as int)
                &&& self.log[dequeued_position]->Dequeued_task.scheduling_parameters.cell.index
                    == cell
                &&& self.cells[cell] is None
                &&& self.credits.index(cell as nat).relevant_turns
                    == self.log[dequeued_position]->Dequeued_task.scheduling_parameters.state().relevant_turns
                &&& !self.idle_cells.contains(cell as nat)
                &&& 0 <= self.given_index[cell] < self.given_count
                &&& self.given_cells[self.given_index[cell] as int] == cell
                &&& self.given_positions[self.given_index[cell] as int] == dequeued_position
                &&& self.is_given_in_entry(self.given_index[cell] as int)
                &&& self.may_need_a_turn[cell]
            }),
    {
        assert(self.has_consistent_given_tasks());
        assert(self.is_given_in_entry(self.given_index[cell] as int));
    }

    /// Shows that the line is consistent after a step that received a given task's access turns, and that the log says it had them.
    pub(crate) proof fn lemma_model_received(self, cell: int)
        requires
            self.is_consistent(),
            0 <= cell < self.cells_made,
            self.credits.index(cell as nat).dequeued_position is Some,
        ensures
            self.model_received(cell).is_consistent(),
            0 <= self.credits.index(cell as nat).dequeued_position->0,
            has_turns_at(
                self.log,
                self.credits.index(cell as nat).dequeued_position->0,
                self.log.len() as int,
            ),
    {
        broadcast use vstd::set::group_set_lemmas;

        let after = self.model_received(cell);
        let dequeued_position = self.credits.index(cell as nat).dequeued_position->0;
        let end = self.log.len() as int;
        let event = SchedulerEvent::<
            LineTask<Memory, Tables, ProcessorState, Preempter>,
        >::TurnsReceived { dequeued_position: dequeued_position as nat };
        assert(self.log.push(event)[end] == event);
        self.lemma_given_cell_is_at_its_dequeue(cell);
        lemma_push_keeps_turns(self.log, event, dequeued_position, end);
        assert(is_possible_event_at(self.log.push(event), end));
        lemma_end_of_log_with_event(self.log, event);
        self.lemma_kept_with_event(event);
        self.lemma_given_cell_is_at_its_dequeue(cell);
        self.lemma_given_tasks_after_receive(cell);
        assert(after.log == self.log.push(event));
        assert(after.log.len() == end + 1);
        assert(after.has_consistent_sizes()) by {
            assert forall|other: nat| #[trigger]
                after.idle_cells.contains(other) <==> other < after.cells_made
                    && after.cells[other as int] is None && after.credits.index(
                    other,
                ).dequeued_position is None by {
                assert(self.idle_cells.contains(other) <==> other < self.cells_made
                    && self.cells[other as int] is None && self.credits.index(
                    other,
                ).dequeued_position is None);
            }
            assert forall|other: nat| #[trigger]
                after.credits.contains_key(other) <==> other < after.cells_made by {
                assert(self.credits.contains_key(other) <==> other < self.cells_made);
            }
        }
        assert(after.has_well_formed_line());
        assert forall|other: int|
            0 <= other < after.cells.len() && (
            #[trigger] after.cells[other]) is Some implies after.waits_in_cell(other) by {
            assert(self.waits_in_cell(other));
            let other_at = self.cell_positions[other];
            assert(has_task_at(after.log, other_at, end + 1));
        }
        assert forall|other_at: int| #[trigger]
            has_task_at(after.log, other_at, after.log.len() as int) implies {
            let other = after.waiting_cells.index(other_at);
            &&& 0 <= other < after.cells.len()
            &&& after.cells[other] is Some
            &&& after.cell_positions[other] == other_at
        } by {
            assert(has_task_at(after.log, other_at, end + 1));
            assert(has_task_at(self.log, other_at, end));
        }
        assert(after.has_every_relevant_turn_in_log());
        crate::log::lemma_log_with_possible_event(self.log, event);
    }

    /// The line after a step that took the task of the cell out for a moment, or put it back as `task`.
    pub(crate) open spec fn model_with_try(
        self,
        cell: int,
        task: LineTask<Memory, Tables, ProcessorState, Preempter>,
        is_tried: bool,
    ) -> LineModel<Memory, Tables, ProcessorState, Preempter> {
        LineModel {
            cells: self.cells.update(cell, Some(task)),
            credits: self.credits.insert(
                cell as nat,
                CellTurns { is_tried, ..self.credits.index(cell as nat) },
            ),
            ..self
        }
    }

    /// Shows that the line stays consistent, and each access turn where it is, after a waiting task was taken out for a moment or put back.
    pub(crate) proof fn lemma_model_with_try(
        self,
        cell: int,
        task: LineTask<Memory, Tables, ProcessorState, Preempter>,
        is_tried: bool,
        kept_turns: Map<AccessTurnLoc, real>,
    )
        requires
            self.is_consistent(),
            self.accounts_for_every_turn(kept_turns),
            0 <= cell < self.cells.len(),
            self.cells[cell] is Some,
            is_idle_cell(self.constant.credits, task.scheduling_parameters.cell),
            is_of_line(task.scheduling_parameters, self.constant),
            is_same_task_but_turns::<Memory, _, _, _>(self.cells[cell]->0, task),
            task.kernel_task.memory_writer.writer_state().owned_turns == Map::<
                AccessTurnLoc,
                real,
            >::empty(),
        ensures
            self.model_with_try(cell, task, is_tried).is_consistent(),
            self.model_with_try(cell, task, is_tried).accounts_for_every_turn(kept_turns),
    {
        let after = self.model_with_try(cell, task, is_tried);
        let before = self.cells[cell]->0;
        let scheduled = self.log[self.cell_positions[cell]]->Enqueued_task;
        assert(self.waits_in_cell(cell));
        assert(cell < self.cells_made);
        lemma_same_but_joins_and_turns::<Memory, _, _>(
            task.kernel_task,
            before.kernel_task,
            scheduled.kernel_task,
        );
        assert(after.has_consistent_sizes()) by {
            assert forall|other: nat| #[trigger]
                after.idle_cells.contains(other) <==> other < after.cells_made
                    && after.cells[other as int] is None && after.credits.index(
                    other,
                ).dequeued_position is None by {
                assert(self.idle_cells.contains(other) <==> other < self.cells_made
                    && self.cells[other as int] is None && self.credits.index(
                    other,
                ).dequeued_position is None);
            }
            assert forall|other: nat| #[trigger]
                after.credits.contains_key(other) <==> other < after.cells_made by {
                assert(self.credits.contains_key(other) <==> other < self.cells_made);
            }
        }
        assert(after.has_well_formed_line()) by {
            assert forall|other: int|
                0 <= other < after.cells.len() && (
                #[trigger] after.cells[other]) is Some implies after.line.contains(other) by {
                assert(self.cells[other] is Some);
            }
        }
        assert forall|other: int|
            0 <= other < after.cells.len() && (
            #[trigger] after.cells[other]) is Some implies after.waits_in_cell(other) by {
            assert(self.cells[other] is Some);
            assert(self.waits_in_cell(other));
        }
        assert forall|enqueued_position: int| #[trigger]
            has_task_at(after.log, enqueued_position, after.log.len() as int) implies {
            let other = after.waiting_cells.index(enqueued_position);
            &&& 0 <= other < after.cells.len()
            &&& after.cells[other] is Some
            &&& after.cell_positions[other] == enqueued_position
        } by {
            assert(has_task_at(self.log, enqueued_position, self.log.len() as int));
        }
        assert forall|entry: int|
            0 <= entry < after.given_count implies #[trigger] after.is_given_in_entry(entry) by {
            assert(self.is_given_in_entry(entry));
            assert(self.given_cells[entry] != cell);
        }
        assert forall|other: nat|
            other < after.cells_made && (#[trigger] after.credits.index(
                other,
            )).dequeued_position is Some implies {
            let entry = after.given_index[other as int] as int;
            let dequeued_position = after.credits.index(other).dequeued_position->0;
            &&& 0 <= entry < after.given_count
            &&& after.given_cells[entry] == other
            &&& after.given_positions[entry] == dequeued_position
        } by {
            assert(self.credits.index(other).dequeued_position is Some);
        }
        assert forall|turn: AccessTurnLoc| #[trigger]
            after.made_turns.contains(turn) implies after.accounted_fraction(kept_turns, turn)
            == 1real by {
            assert forall|entry: int|
                0 <= entry < self.given_count implies #[trigger] after.fraction_in_entry(
                entry,
                turn,
            ) == self.fraction_in_entry(entry, turn) by {
                assert(self.is_given_in_entry(entry));
            }
            after.lemma_same_given_fractions(self, turn);
        }
        assert forall|entry: int, turn: AccessTurnLoc|
            0 <= entry < after.given_count && #[trigger] after.relevant_in_entry(entry).contains(
                turn,
            ) && !after.given_tasks[entry]->0.serial_turns.contains(
                turn,
            ) implies kept_turns.contains_key(turn) by {
            assert(self.is_given_in_entry(entry));
            assert(self.relevant_in_entry(entry).contains(turn));
        }
        assert forall|other: nat, turn: AccessTurnLoc|
            after.credits.contains_key(other) && #[trigger] after.credits.index(
                other,
            ).relevant_turns.contains(turn) implies after.made_turns.contains(turn) by {
            assert(self.credits.contains_key(other));
            assert(self.credits.index(other).relevant_turns.contains(turn));
        }
    }

    /// The line after a step that added an event of no task.
    pub(crate) open spec fn model_with_event(
        self,
        event: SchedulerEvent<LineTask<Memory, Tables, ProcessorState, Preempter>>,
    ) -> LineModel<Memory, Tables, ProcessorState, Preempter> {
        LineModel {
            log: self.log.push(event),
            made_turns: match event {
                SchedulerEvent::ParallelAccessTurnCreated { turn } => self.made_turns.insert(turn),
                _ => self.made_turns,
            },
            serial_turns: serial_turns_after(self.serial_turns, event),
            ..self
        }
    }

    /// Shows that the line is consistent with one more event of no task at the end of its log, which the rules allow.
    pub(crate) proof fn lemma_model_with_event(
        self,
        event: SchedulerEvent<LineTask<Memory, Tables, ProcessorState, Preempter>>,
    )
        requires
            self.is_consistent(),
            event is NothingDequeued || event is ParallelAccessTurnCreated
                || event is AccessOrderingSet,
            event matches SchedulerEvent::AccessOrderingSet { turn, .. }
                ==> self.made_turns.contains(turn),
            is_possible_event_at(self.log.push(event), self.log.len() as int),
        ensures
            self.model_with_event(event).is_consistent(),
    {
        broadcast use vstd::set::group_set_lemmas;

        let after = self.model_with_event(event);
        let end = self.log.len() as int;
        lemma_end_of_log_with_event(self.log, event);
        self.lemma_kept_with_event(event);
        assert(after.log.len() == end + 1);
        assert(after.log[end] == event);
        assert(after.has_consistent_sizes());
        assert(after.has_well_formed_line());
        assert forall|other: int|
            0 <= other < after.cells.len() && (
            #[trigger] after.cells[other]) is Some implies after.waits_in_cell(other) by {
            assert(self.waits_in_cell(other));
            let other_at = self.cell_positions[other];
            assert(has_task_at(after.log, other_at, end + 1));
        }
        assert forall|other_at: int| #[trigger]
            has_task_at(after.log, other_at, after.log.len() as int) implies {
            let other = after.waiting_cells.index(other_at);
            &&& 0 <= other < after.cells.len()
            &&& after.cells[other] is Some
            &&& after.cell_positions[other] == other_at
        } by {
            assert(has_task_at(after.log, other_at, end + 1));
            assert(has_task_at(self.log, other_at, end));
        }
        assert forall|other: int|
            0 <= other < after.given_count implies #[trigger] after.is_given_in_entry(other) by {
            assert(self.is_given_in_entry(other));
            let other_at = self.given_positions[other];
            assert(has_turns_at(after.log, other_at, end + 1));
        }
        assert forall|other_at: int| #[trigger]
            has_turns_at(after.log, other_at, after.log.len() as int) implies {
            let other = after.given_entries.index(other_at);
            ||| after.needs_no_turn_in(other_at)
            ||| 0 <= other < after.given_count && after.given_positions[other] == other_at
        } by {
            assert(has_turns_at(after.log, other_at, end + 1));
            assert(has_turns_at(self.log, other_at, end));
            assert(after.log[other_at] == self.log[other_at]);
        }
        assert(after.has_every_relevant_turn_in_log());
        assert(after.has_every_made_turn_of_log()) by {
            assert forall|turn: AccessTurnLoc| #[trigger]
                after.made_turns.contains(turn) implies after.log.contains(
                SchedulerEvent::ParallelAccessTurnCreated { turn },
            ) by {
                if !self.made_turns.contains(turn) {
                    assert(after.log[end] == event);
                }
            }
        }
        crate::log::lemma_log_with_possible_event(self.log, event);
    }

    /// Shows that the log allows that the scheduler makes an access turn which it has not made.
    pub(crate) proof fn lemma_made_turn_is_possible(self, made: AccessTurnLoc)
        requires
            self.is_consistent(),
            !self.made_turns.contains(made),
        ensures
            is_possible_event_at(
                self.log.push(SchedulerEvent::ParallelAccessTurnCreated { turn: made }),
                self.log.len() as int,
            ),
    {
        let event = SchedulerEvent::<
            LineTask<Memory, Tables, ProcessorState, Preempter>,
        >::ParallelAccessTurnCreated { turn: made };
        let pushed = self.log.push(event);
        let earlier = pushed.take(self.log.len() as int);
        assert(earlier =~= self.log);
        if earlier.contains(event) {
            let position = choose|position: int|
                0 <= position < earlier.len() && earlier[position] == event;
            assert(self.log[position] is ParallelAccessTurnCreated);
            assert(false);
        }
        assert(pushed[self.log.len() as int] == event);
    }

    /// Shows that the log allows that a caller sets the access ordering of an access turn which the scheduler made.
    pub(crate) proof fn lemma_set_access_ordering_is_possible(
        self,
        turn: AccessTurnLoc,
        access_ordering: AccessOrdering,
    )
        requires
            self.is_consistent(),
            self.made_turns.contains(turn),
        ensures
            is_possible_event_at(
                self.log.push(SchedulerEvent::AccessOrderingSet { turn, access_ordering }),
                self.log.len() as int,
            ),
    {
        let event = SchedulerEvent::<
            LineTask<Memory, Tables, ProcessorState, Preempter>,
        >::AccessOrderingSet { turn, access_ordering };
        let pushed = self.log.push(event);
        assert(pushed.take(self.log.len() as int) =~= self.log);
        assert(pushed[self.log.len() as int] == event);
    }

    /// The line after a step that gave a caller one more cell, with a list for so many indices.
    pub(crate) open spec fn model_with_cell_made(self, list_capacity: nat) -> LineModel<
        Memory,
        Tables,
        ProcessorState,
        Preempter,
    > {
        LineModel {
            cells_made: self.cells_made + 1,
            credits: self.credits.insert(
                self.cells_made,
                CellTurns {
                    dequeued_position: None,
                    owned_turns: Map::empty(),
                    relevant_turns: Set::empty(),
                    list_capacity,
                    is_tried: false,
                },
            ),
            idle_cells: self.idle_cells.insert(self.cells_made),
            ..self
        }
    }

    /// The line after a step that changed which access turns the task of an idle cell needs, and the line's list of them.
    pub(crate) open spec fn model_with_relevant_turns(
        self,
        cell: int,
        relevant_turns: Set<AccessTurnLoc>,
        list_capacity: nat,
    ) -> LineModel<Memory, Tables, ProcessorState, Preempter> {
        LineModel {
            credits: self.credits.insert(
                cell as nat,
                CellTurns { relevant_turns, list_capacity, ..self.credits.index(cell as nat) },
            ),
            may_need_a_turn: self.may_need_a_turn.update(cell, !relevant_turns.is_empty()),
            ..self
        }
    }

    /// Shows that the line is consistent after a step that changed which access turns the task of an idle cell needs.
    pub(crate) proof fn lemma_model_with_relevant_turns(
        self,
        cell: int,
        relevant_turns: Set<AccessTurnLoc>,
        list_capacity: nat,
    )
        requires
            self.is_consistent(),
            0 <= cell < self.cells_made,
            self.cells[cell] is None,
            self.credits.index(cell as nat).dequeued_position is None,
        ensures
            self.model_with_relevant_turns(cell, relevant_turns, list_capacity).is_consistent(),
    {
        broadcast use vstd::set::group_set_lemmas;

        let after = self.model_with_relevant_turns(cell, relevant_turns, list_capacity);
        assert(after.has_consistent_sizes()) by {
            assert forall|other: nat| #[trigger]
                after.idle_cells.contains(other) <==> other < after.cells_made
                    && after.cells[other as int] is None && after.credits.index(
                    other,
                ).dequeued_position is None by {
                assert(self.idle_cells.contains(other) <==> other < self.cells_made
                    && self.cells[other as int] is None && self.credits.index(
                    other,
                ).dequeued_position is None);
            }
            assert forall|other: nat| #[trigger]
                after.credits.contains_key(other) <==> other < after.cells_made by {
                assert(self.credits.contains_key(other) <==> other < self.cells_made);
            }
        }
        assert(after.has_well_formed_line());
        assert forall|other: int|
            0 <= other < after.cells.len() && (
            #[trigger] after.cells[other]) is Some implies after.waits_in_cell(other) by {
            assert(self.waits_in_cell(other));
        }
        assert forall|other: int|
            0 <= other < after.given_count implies #[trigger] after.is_given_in_entry(other) by {
            assert(self.is_given_in_entry(other));
        }
        assert forall|other: nat|
            other < after.cells_made && (#[trigger] after.credits.index(
                other,
            )).dequeued_position is Some implies {
            let other_entry = after.given_index[other as int] as int;
            let other_at = after.credits.index(other).dequeued_position->0;
            &&& 0 <= other_entry < after.given_count
            &&& after.given_cells[other_entry] == other
            &&& after.given_positions[other_entry] == other_at
        } by {
            assert(other != cell);
            assert(self.credits.index(other).dequeued_position is Some);
        }
    }

    /// Shows that the line is consistent after a step that gave one more cell to a caller.
    pub(crate) proof fn lemma_model_with_cell_made(self, list_capacity: nat)
        requires
            self.is_consistent(),
            self.cells_made < self.cells.len(),
        ensures
            self.model_with_cell_made(list_capacity).is_consistent(),
    {
        broadcast use vstd::set::group_set_lemmas;

        let after = self.model_with_cell_made(list_capacity);
        assert(!self.idle_cells.contains(self.cells_made));
        assert(after.has_consistent_sizes()) by {
            assert forall|other: nat| #[trigger]
                after.idle_cells.contains(other) <==> other < after.cells_made
                    && after.cells[other as int] is None && after.credits.index(
                    other,
                ).dequeued_position is None by {
                assert(self.idle_cells.contains(other) <==> other < self.cells_made
                    && self.cells[other as int] is None && self.credits.index(
                    other,
                ).dequeued_position is None);
                if other == self.cells_made {
                    assert(self.cells[other as int] is None);
                }
            }
            assert forall|other: nat| #[trigger]
                after.credits.contains_key(other) <==> other < after.cells_made by {
                assert(self.credits.contains_key(other) <==> other < self.cells_made);
            }
        }
        assert(after.has_well_formed_line());
        assert forall|other: int|
            0 <= other < after.cells.len() && (
            #[trigger] after.cells[other]) is Some implies after.waits_in_cell(other) by {
            assert(self.waits_in_cell(other));
        }
        assert forall|other: int|
            0 <= other < after.given_count implies #[trigger] after.is_given_in_entry(other) by {
            assert(self.is_given_in_entry(other));
        }
        assert forall|other: nat|
            other < after.cells_made && (#[trigger] after.credits.index(
                other,
            )).dequeued_position is Some implies {
            let other_entry = after.given_index[other as int] as int;
            let other_at = after.credits.index(other).dequeued_position->0;
            &&& 0 <= other_entry < after.given_count
            &&& after.given_cells[other_entry] == other
            &&& after.given_positions[other_entry] == other_at
        } by {
            assert(self.credits.index(other).dequeued_position is Some);
        }
    }

    /// The line after a step that made it one cell longer, with the cell given to no caller yet.
    pub(crate) open spec fn model_grown(self, unused: usize) -> LineModel<
        Memory,
        Tables,
        ProcessorState,
        Preempter,
    > {
        LineModel {
            cells: self.cells.push(None),
            given_tasks: self.given_tasks.push(None),
            given_cells: self.given_cells.push(unused),
            given_index: self.given_index.push(unused),
            may_need_a_turn: self.may_need_a_turn.push(false),
            cell_positions: self.cell_positions.push(0),
            given_positions: self.given_positions.push(0),
            ..self
        }
    }

    /// Shows that the line is consistent after a step that made it one cell longer, and that every access turn stays where it is.
    pub(crate) proof fn lemma_model_grown(self, unused: usize, kept_turns: Map<AccessTurnLoc, real>)
        requires
            self.is_consistent(),
            self.cells.len() < usize::MAX,
            self.accounts_for_every_turn(kept_turns),
        ensures
            self.model_grown(unused).is_consistent(),
            self.model_grown(unused).accounts_for_every_turn(kept_turns),
    {
        let after = self.model_grown(unused);
        assert(after.has_consistent_sizes()) by {
            assert forall|other: nat| #[trigger]
                after.idle_cells.contains(other) <==> other < after.cells_made
                    && after.cells[other as int] is None && after.credits.index(
                    other,
                ).dequeued_position is None by {
                assert(self.idle_cells.contains(other) <==> other < self.cells_made
                    && self.cells[other as int] is None && self.credits.index(
                    other,
                ).dequeued_position is None);
            }
        }
        assert(after.has_well_formed_line()) by {
            assert forall|line_index: int| 0 <= line_index < self.line.len() implies 0 <= (
            #[trigger] self.line[line_index]) < self.cells.len()
                && after.cells[self.line[line_index]] is Some by {}
            assert forall|cell: int|
                0 <= cell < after.cells.len() && (
                #[trigger] after.cells[cell]) is Some implies after.line.contains(cell) by {
                assert(self.cells[cell] is Some);
            }
        }
        assert forall|other: int|
            0 <= other < after.cells.len() && (
            #[trigger] after.cells[other]) is Some implies after.waits_in_cell(other) by {
            assert(self.cells[other] is Some);
            assert(self.waits_in_cell(other));
        }
        assert forall|enqueued_position: int| #[trigger]
            has_task_at(after.log, enqueued_position, after.log.len() as int) implies {
            let cell = after.waiting_cells.index(enqueued_position);
            &&& 0 <= cell < after.cells.len()
            &&& after.cells[cell] is Some
            &&& after.cell_positions[cell] == enqueued_position
        } by {
            assert(has_task_at(self.log, enqueued_position, self.log.len() as int));
        }
        assert forall|entry: int|
            0 <= entry < after.given_count implies #[trigger] after.is_given_in_entry(entry)
            && after.given_cells[entry] == self.given_cells[entry] && after.given_tasks[entry]
            == self.given_tasks[entry] by {
            assert(self.is_given_in_entry(entry));
        }
        assert forall|turn: AccessTurnLoc| #[trigger]
            after.made_turns.contains(turn) implies after.accounted_fraction(kept_turns, turn)
            == 1real by {
            assert(after.given_fractions(turn) =~= self.given_fractions(turn)) by {
                assert forall|entry: int|
                    0 <= entry < self.given_count implies #[trigger] after.given_fractions(
                    turn,
                )[entry] == self.given_fractions(turn)[entry] by {
                    assert(after.is_given_in_entry(entry));
                    assert(after.fraction_in_entry(entry, turn) == self.fraction_in_entry(
                        entry,
                        turn,
                    ));
                }
            }
        }
        assert forall|entry: int, turn: AccessTurnLoc|
            0 <= entry < after.given_count && #[trigger] after.relevant_in_entry(entry).contains(
                turn,
            ) && !after.given_tasks[entry]->0.serial_turns.contains(
                turn,
            ) implies kept_turns.contains_key(turn) by {
            assert(after.is_given_in_entry(entry));
            assert(self.relevant_in_entry(entry).contains(turn));
        }
    }
}

} // verus!
