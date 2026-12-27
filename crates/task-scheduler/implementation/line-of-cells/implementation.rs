#![no_std]
#![allow(
    unused_variables,
    unused_mut,
    unused_assignments,
    dead_code,
    unreachable_code,
    reason = "proofs read them, and a build without Verus drops proofs"
)]

extern crate alloc;

mod access_turns;
mod awaited_changes;
mod call_log;
mod cell_lists;
mod group_keys;
mod groups;
mod join;
mod kept_turns;
mod kernel_task;
mod log;
mod memory_writer;
mod model;
mod refused_cores;
mod spin_lock;
mod turns;
mod value_drop;
mod waiting;
mod walk;

use alloc::sync::Arc;
use alloc::vec::Vec;
use core::task::Poll;
use vstd::invariant::{AtomicInvariant, InvariantPredicate, OpenInvariantCredit};
use vstd::predicate::Predicate;
use vstd::prelude::*;
use vstd::resource::Loc;
use vstd::resource::agree::AgreementRA;
use vstd::resource::ghost_var::{GhostVar, GhostVarAuth};
use vstd::resource::map::{
    GhostMapAuth, GhostPersistentPointsTo, GhostPersistentSubmap, GhostPointsTo,
};
use vstd::resource::pcm::Resource;
use wcontainers_address_space::{AddressSpace as _, AddressSpaceCapability as _};
use wcontainers_capability_table::CapabilityTable as _;
use wcontainers_core_preempter::CorePreempter;
use wcontainers_guest_executor::{Execution, GuestExecutor};
use wcontainers_infallible_clone::InfallibleClone;
use wcontainers_infallible_partial_eq::InfalliblePartialEq as _;
use wcontainers_infallible_waker::InfallibleContext;
use wcontainers_interrupter::Interrupter;
use wcontainers_invariant_namespace::InvariantNamespace;
use wcontainers_kernel_core::{Task, TaskRunner as _};
use wcontainers_logical_core::LogicalCore;
use wcontainers_machine_owned::{CoreIndex, MachineIdentifier, MachineOwned};
use wcontainers_memory::MemoryWriterOf;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_write_logs::memory_allocation::AccessTurnLoc;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_precise_instruction_set::PreciseInstructionSet;
use wcontainers_processor_architecture::{InstructionBehavior, ProcessorArchitecture};
use wcontainers_standard_library_assumptions::{
    insert_within_capacity_vector, new_vector, try_new_arc, try_reserve_vector,
};
use wcontainers_task_scheduler::*;

use crate::access_turns::*;
use crate::awaited_changes::{AwaitedChanges, PartialAddressSpaces};
use crate::call_log::*;
use crate::cell_lists::*;
use crate::group_keys::*;
use crate::join::{CoreOf, join_address_spaces};
use crate::kept_turns::*;
use crate::kernel_task::*;
use crate::log::*;
use crate::memory_writer::*;
use crate::model::*;
use crate::spin_lock::{AnyValue, SpinLock, SpinLockGuard};
use crate::turns::*;
use crate::value_drop::*;
use crate::waiting::{SharedFlag, WaitingCores};
use crate::walk::*;

verus! {

/// A task scheduler that runs the runnable task scheduled first on the logical core that asks first, for one time slice.
pub struct LineScheduler<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory> + Send,
    ProcessorState: Send,
    Preempter: Send,
> where MemoryWriterOf<Memory>: Send, AddressSpaceCapabilityOf<Memory, Tables>: Send {
    caller: LineCaller<Memory, Tables, ProcessorState, Preempter>,
}

/// The configuration of a scheduler of a line of cells.
pub struct LineConfig {
    /// How long a run may take.
    pub time_slice_nanoseconds: u64,
}

/// The scheduling parameters of a scheduler of a line of cells.
pub struct LineParameters {
    cores: AllowedCores,
    cell: LineCell,
    needed: RelevantTurns,
    identity_token: Tracked<SchedulerIdentityToken>,
}

/// The index of one access turn among those that a scheduler made.
#[derive(Clone, Copy)]
pub struct AccessTurnIndex {
    turn: IndexedTurn,
}

/// How many access turns the task of a process needs whose allocations all name the same one.
const ONE_TURN: usize = usize::MIN + 1;

/// How many times a logical core looks whether a task that another one has out for a moment is back, before it walks along the line again.
const MOST_LOOKS_FOR_A_TASK: u32 = u8::MAX as u32 * u64::BITS;

/// The line of waiting tasks, with the given tasks that a waiting one is compared with.
struct Line<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
> {
    /// The waiting task of each cell, unless a logical core has taken it out for a moment to join an address space of it.
    cells: Vec<Option<LineTask<Memory, Tables, ProcessorState, Preempter>>>,
    /// The line of groups of waiting tasks, the tasks behind the first one of each group, and the groups that wait under each given task.
    waiting: CellLists,
    /// For the cell of the first task of each group: what all tasks of the group have in common.
    keys: Vec<Option<GroupKey<AddressSpaceCapabilityOf<Memory, Tables>>>>,
    /// For the cell of each waiting task: how many schedules came before its own.
    tickets: Vec<u64>,
    /// How many schedules there were, from 0 again after 2^64 of them, which changes only the order of a few groups then.
    next_ticket: u64,
    /// How many cells were given to callers.
    cells_made: usize,
    /// The cell of each given task with an entry, in no order and with no gap.
    given_cells: Vec<usize>,
    /// The index of the only access turn that each given task with an entry needs, or nothing when it needs more, in the order of `given_cells`.
    ///
    /// Every walk reads it, so it is not behind a pointer.
    leased_turns: Vec<Option<u64>>,
    /// For the cell of each given task with an entry: where in `given_cells` it is.
    given_index: Vec<usize>,
    given_count: usize,
    /// For each cell: the indices of the access turns that its task needs.
    relevant_indices: Vec<TurnIndices>,
    /// For the cell of each waiting task: the address spaces that another task was changing when a logical core had to join them.
    changes: Vec<AwaitedChanges<AddressSpaceCapabilityOf<Memory, Tables>>>,
    /// The access turns that the scheduler made, each at its index.
    turns: Vec<MadeTurn>,
    /// The cells that callers gave back, which are the first `free_count` ones here, in no order.
    free_cells: Vec<usize>,
    free_count: usize,
    line: Ghost<Seq<int>>,
    may_need_a_turn: Ghost<Seq<bool>>,
    cell_positions: Ghost<Seq<int>>,
    waiting_cells: Ghost<Map<int, int>>,
    given_tasks: Ghost<Seq<Option<GivenTask>>>,
    given_positions: Ghost<Seq<int>>,
    given_entries: Ghost<Map<int, int>>,
    idle_cells: Ghost<Set<nat>>,
    log: Tracked<
        GhostVar<Seq<SchedulerEvent<LineTask<Memory, Tables, ProcessorState, Preempter>>>>,
    >,
    credits: Tracked<GhostMapAuth<nat, CellTurns>>,
    free_credits: Tracked<Map<nat, GhostPointsTo<nat, CellTurns>>>,
    made_turns: Tracked<GhostMapAuth<nat, AccessTurnLoc>>,
    /// The access turns whose access ordering is `Serial`.
    serial_turns: Ghost<Set<AccessTurnLoc>>,
    constant: Ghost<LineConstant>,
    /// The tasks that logical cores have taken out of their cells for a moment, as they were in there.
    tried_tasks: Tracked<GhostMapAuth<nat, LineTask<Memory, Tables, ProcessorState, Preempter>>>,
    /// What no given task has of each access turn's ownership.
    kept_turns: Tracked<TurnTokens>,
}

impl<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
> Line<Memory, Tables, ProcessorState, Preempter> {
    spec fn model(self) -> LineModel<Memory, Tables, ProcessorState, Preempter> {
        LineModel {
            cells: Seq::new(
                self.cells@.len(),
                |cell: int|
                    if self.cells@[cell] is None && self.tried_tasks@@.contains_key(cell as nat) {
                        Some(self.tried_tasks@@.index(cell as nat))
                    } else {
                        self.cells@[cell]
                    },
            ),
            cells_made: self.cells_made as nat,
            given_tasks: self.given_tasks@,
            given_cells: self.given_cells@,
            given_index: self.given_index@,
            given_count: self.given_count as nat,
            may_need_a_turn: self.may_need_a_turn@,
            line: self.line@,
            cell_positions: self.cell_positions@,
            waiting_cells: self.waiting_cells@,
            given_positions: self.given_positions@,
            given_entries: self.given_entries@,
            idle_cells: self.idle_cells@,
            log: self.log@@,
            log_copy: self.log@.id(),
            credits: self.credits@@,
            credits_identifier: self.credits@.id(),
            made_turns: self.made_turns@@.values(),
            serial_turns: self.serial_turns@,
            constant: self.constant@,
        }
    }

    /// What the line has of each access turn's ownership.
    spec fn kept_turns(self) -> Map<AccessTurnLoc, real> {
        fractions_of_tokens(self.kept_turns@)
    }

    /// Whether each cell has the indices of the access turns that its task needs.
    spec fn has_consistent_indices(self) -> bool {
        &&& self.made_turns@.id() == self.constant@.made_turns
        &&& self.turns@.len() <= usize::MAX
        &&& are_indexed(self.made_turns@@, self.turns@.len())
        &&& self.relevant_indices@.len() == self.cells@.len()
        &&& self.leased_turns@.len() == self.cells@.len()
        &&& forall|cell: int|
            0 <= cell < self.cells_made ==> {
                &&& are_indices_of(
                    (#[trigger] self.relevant_indices@[cell])@,
                    self.made_turns@@,
                    self.credits@@.index(cell as nat).relevant_turns,
                )
                &&& self.relevant_indices@[cell].is_well_formed()
                &&& self.relevant_indices@[cell].capacity() == self.credits@@.index(
                    cell as nat,
                ).list_capacity
            }
        &&& forall|entry: int|
            0 <= entry < self.given_count ==> ((#[trigger] self.leased_turns@[entry]) matches Some(
                index,
            ) ==> self.relevant_indices@[self.given_cells@[entry] as int]@ == seq![index])
    }

    /// Whether the line knows of each access turn whether it is serial and what given tasks have of it, when the line keeps these fractions.
    spec fn knows_each_turn(self, kept_turns: Map<AccessTurnLoc, real>) -> bool {
        forall|index: nat| #[trigger]
            self.made_turns@@.contains_key(index) ==> self.turns@[index as int].is_known_of(
                self.made_turns@@.index(index),
                self.serial_turns@,
                kept_turns,
            )
    }

    spec fn has_consistent_access_orderings(self) -> bool {
        self.knows_each_turn(self.kept_turns())
    }

    /// Whether the line has what each cell that a caller gave back is with, once.
    spec fn has_consistent_free_cells(self) -> bool {
        let free_credits = self.free_credits@;
        &&& self.free_cells@.len() == self.cells@.len()
        &&& self.free_count <= self.free_cells@.len()
        &&& free_credits.dom().len() == self.free_count
        &&& forall|at: int|
            0 <= at < self.free_count ==> free_credits.contains_key(
                #[trigger] self.free_cells@[at] as nat,
            )
        &&& forall|first: int, second: int|
            0 <= first < second < self.free_count ==> #[trigger] self.free_cells@[first]
                != #[trigger] self.free_cells@[second]
        &&& forall|cell: nat| #[trigger]
            free_credits.contains_key(cell) ==> {
                &&& cell < self.cells_made
                &&& free_credits.index(cell).id() == self.constant@.credits
                &&& free_credits.index(cell).key() == cell
                &&& free_credits.index(cell).value().dequeued_position is None
                &&& !free_credits.index(cell).value().is_tried
            }
    }

    /// Whether the line and the given tasks have all of each access turn that the scheduler made.
    spec fn has_consistent_turns(self) -> bool {
        &&& are_under_their_turns(self.kept_turns@)
        &&& self.model().accounts_for_every_turn(self.kept_turns())
    }

    /// Whether each tried task is one whose cell is empty and says so.
    spec fn has_consistent_tried_tasks(self) -> bool {
        &&& self.tried_tasks@.id() == self.constant@.tried_tasks
        &&& forall|cell: nat| #[trigger]
            self.tried_tasks@@.contains_key(cell) ==> cell < self.cells@.len()
                && self.cells@[cell as int] is None
        &&& forall|cell: nat| #[trigger]
            self.credits@@.contains_key(cell) ==> self.credits@@.index(cell).is_tried
                == self.tried_tasks@@.contains_key(cell)
    }

    /// Whether the awaited changes of each cell's task are of address spaces that its table owns fractionally, where they say so.
    spec fn has_consistent_changes(self) -> bool {
        &&& self.changes@.len() == self.cells@.len()
        &&& forall|cell: int|
            0 <= cell < self.cells@.len() && (#[trigger] self.cells@[cell]) is Some
                ==> self.changes@[cell].are_partial(
                partial_address_spaces::<Memory, Tables>(
                    self.cells@[cell]->0.kernel_task.memory_capabilities,
                ),
            )
    }

    /// Whether the cell is one of the line, and not one of another list.
    spec fn has_cell_in_line(self, cell: usize) -> bool {
        self.waiting.is_listed(cell as int) && self.waiting.place(cell as int).under is None
    }

    /// Whether the line keeps the invariant that it has whenever no thread has the lock.
    spec fn is_consistent(self) -> bool {
        &&& self.model().is_consistent()
        &&& self.has_consistent_indices()
        &&& self.has_consistent_access_orderings()
        &&& self.has_consistent_free_cells()
        &&& self.has_consistent_turns()
        &&& self.has_consistent_tried_tasks()
        &&& self.has_consistent_changes()
        &&& self.has_consistent_groups()
    }
}

impl<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
> Predicate<Line<Memory, Tables, ProcessorState, Preempter>> for LineConstant {
    /// Whether the line is a consistent one of the scheduler that the constant names.
    closed spec fn predicate(&self, line: Line<Memory, Tables, ProcessorState, Preempter>) -> bool {
        line.constant@ == *self && line.is_consistent()
    }
}

/// The positions of a task's enqueue and of its dequeue in the scheduler's log, with the task as it was scheduled and its serial access turns.
struct Dequeue<Task> {
    enqueued_position: Ghost<nat>,
    dequeued_position: Ghost<nat>,
    scheduled: Ghost<Task>,
    serial_turns: Ghost<Set<AccessTurnLoc>>,
}

/// Whether the dequeue gave the logical core the task, with a fraction of the ownership of each turn that the task needs.
spec fn is_task_of_dequeue<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
>(
    constant: LineConstant,
    dequeued: Dequeue<LineTask<Memory, Tables, ProcessorState, Preempter>>,
    task: LineTask<Memory, Tables, ProcessorState, Preempter>,
    core_index: CoreIndex,
) -> bool {
    let scheduled = dequeued.scheduled@;
    &&& is_same_task_but_turns::<Memory, _, _, _>(scheduled, task)
    &&& are_given_fractions::<Memory, _, _, _>(
        task.kernel_task.memory_writer.writer_state().owned_turns,
        scheduled,
        dequeued.serial_turns@,
    )
    &&& is_of_line(task.scheduling_parameters, constant)
    &&& scheduled.scheduling_parameters.cores.has_core(core_index)
    &&& is_cell_of(constant.credits, scheduled.scheduling_parameters.cell)
    &&& has_every_relevant_turn::<Memory, _, _, _>(scheduled)
    &&& can_run::<Memory, _>(task.kernel_task, constant.machine)
    &&& is_cell_of(constant.credits, task.scheduling_parameters.cell)
    &&& if scheduled.scheduling_parameters.needed.turns().is_empty() {
        task.scheduling_parameters.cell.credit@.value().dequeued_position is None
    } else {
        &&& task.scheduling_parameters.cell.credit@.value().dequeued_position == Some(
            dequeued.dequeued_position@ as int,
        )
        &&& task.scheduling_parameters.cell.credit@.value().owned_turns
            == task.kernel_task.memory_writer.writer_state().owned_turns
    }
}

/// The scheduler's log with the scheduler's own share of it and the copy that its line has.
tracked struct LogState<Task> {
    ghost log: Seq<SchedulerEvent<Task>>,
    tracked share: Resource<LogShare<Task>>,
    tracked line_copy: GhostVarAuth<Seq<SchedulerEvent<Task>>>,
}

/// The invariant of the scheduler's log, which is true whenever no call has the log open.
struct LogInvariant;

impl<KernelTask, Parameters: SchedulingParameters, Preempter> InvariantPredicate<
    LogConstant,
    LogState<SchedulableTask<KernelTask, Parameters, Preempter>>,
> for LogInvariant {
    closed spec fn inv(
        constant: LogConstant,
        state: LogState<SchedulableTask<KernelTask, Parameters, Preempter>>,
    ) -> bool {
        &&& state.share.loc() == constant.shares
        &&& state.share.value() == LogShare::of_scheduler(state.log)
        &&& state.line_copy.id() == constant.line_copy
        &&& state.line_copy@ == state.log
        &&& is_possible_log(state.log)
    }
}

/// The scheduler's log, which every caller of the scheduler can open.
struct LineLog<Task> {
    invariant: Tracked<AtomicInvariant<LogConstant, LogState<Task>, LogInvariant>>,
}

/// Whether the log and the call log are those of the scheduler whose line this is.
spec fn is_call_log_of_line<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
>(
    log: LineLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
    call_log: LineCallLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
    line: Line<Memory, Tables, ProcessorState, Preempter>,
) -> bool {
    &&& log.invariant@.namespace() == InvariantNamespace::SchedulerLog as int
    &&& log.invariant@.constant() == line.constant@.log()
    &&& call_log.constant() == line.constant@.log()
}

/// Whether the cell is one of the line whose cells are named, for a task that needs no access turn yet.
spec fn is_new_cell(credits: Loc, cell: LineCell) -> bool {
    &&& is_idle_cell(credits, cell)
    &&& cell.credit@.value().relevant_turns == Set::<AccessTurnLoc>::empty()
}

/// Whether the two are the same task but for its kernel task and what its cell says of its access turns.
spec fn is_same_but_turns_of_cell<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
>(
    after: LineTask<Memory, Tables, ProcessorState, Preempter>,
    before: LineTask<Memory, Tables, ProcessorState, Preempter>,
) -> bool {
    after == (SchedulableTask {
        kernel_task: after.kernel_task,
        scheduling_parameters: LineParameters {
            cell: after.scheduling_parameters.cell,
            ..before.scheduling_parameters
        },
        ..before
    })
}

/// Where in the line the cell is.
spec fn index_of_cell(line: Seq<int>, cell: int) -> int {
    choose|line_index: int| 0 <= line_index < line.len() && line[line_index] == cell
}

/// Whether a logical core has the task that it took out of the cell for a moment, with the token of what the task was in there.
spec fn is_tried_task<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
>(
    constant: LineConstant,
    token: GhostPointsTo<nat, LineTask<Memory, Tables, ProcessorState, Preempter>>,
    task: LineTask<Memory, Tables, ProcessorState, Preempter>,
) -> bool {
    let before = token.value();
    let cell = task.scheduling_parameters.cell;
    let cell_before = before.scheduling_parameters.cell;
    &&& token.id() == constant.tried_tasks
    &&& token.key() == cell.index
    &&& is_of_line(before.scheduling_parameters, constant)
    &&& is_idle_cell(constant.credits, cell_before)
    &&& is_cell_of(constant.credits, cell)
    &&& cell.index == cell_before.index
    &&& cell.credit@.value() == (CellTurns { is_tried: true, ..cell_before.credit@.value() })
    &&& is_same_but_joins_and_turns::<Memory, _, _>(task.kernel_task, before.kernel_task)
    &&& task.kernel_task.memory_writer.writer_state().owned_turns == Map::<
        AccessTurnLoc,
        real,
    >::empty()
    &&& can_run::<Memory, _>(task.kernel_task, constant.machine)
    &&& task == (SchedulableTask {
        kernel_task: task.kernel_task,
        scheduling_parameters: LineParameters { cell, ..before.scheduling_parameters },
        ..before
    })
}

impl<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
> Line<Memory, Tables, ProcessorState, Preempter> {
    /// Checks whether the task of the cell needs an access turn.
    pub(crate) fn needs_a_turn(&self, cell: usize) -> (needs: bool)
        requires
            self.model().is_consistent(),
            self.has_consistent_indices(),
            cell < self.cells_made,
        ensures
            needs == self.may_need_a_turn@[cell as int],
        no_unwind
    {
        proof {
            assert(self.model().has_consistent_sizes());
            assert(self.relevant_indices@[cell as int].is_well_formed());
            lemma_indices_have_turns(
                self.relevant_indices@[cell as int]@,
                self.made_turns@@,
                self.credits@@.index(cell as nat).relevant_turns,
            );
            assert(self.model().may_need_a_turn[cell as int] == self.may_need_a_turn@[cell as int]);
        }
        self.relevant_indices[cell].len() > usize::MIN
    }

    /// Shows that what the line has of the given tasks' turns stays true while no given task's turns change.
    proof fn lemma_leased_turns_stay(self, before: Self)
        requires
            before.model().is_consistent(),
            before.has_consistent_indices(),
            self.given_count == before.given_count,
            forall|entry: int|
                0 <= entry < before.given_count ==> #[trigger] self.leased_turns@[entry]
                    == before.leased_turns@[entry] && self.given_cells@[entry]
                    == before.given_cells@[entry],
            forall|cell: int|
                0 <= cell < before.cells_made && before.credits@@.index(
                    cell as nat,
                ).dequeued_position is Some ==> (#[trigger] self.relevant_indices@[cell])@
                    == before.relevant_indices@[cell]@,
        ensures
            forall|entry: int|
                0 <= entry < self.given_count ==> ((
                #[trigger] self.leased_turns@[entry]) matches Some(index)
                    ==> self.relevant_indices@[self.given_cells@[entry] as int]@ == seq![index]),
    {
        assert forall|entry: int| 0 <= entry < self.given_count implies ((
        #[trigger] self.leased_turns@[entry]) matches Some(index)
            ==> self.relevant_indices@[self.given_cells@[entry] as int]@ == seq![index]) by {
            assert(before.model().has_consistent_given_tasks());
            assert(before.model().is_given_in_entry(entry));
            assert(before.leased_turns@[entry] == self.leased_turns@[entry]);
        }
    }

    /// Checks whether the given task of the entry has the access turn with the index.
    fn has_turn(&self, entry: usize, turn: u64) -> (has: bool)
        requires
            self.model().is_consistent(),
            self.has_consistent_indices(),
            entry < self.given_count,
        ensures
            has == self.needs_turn(self.given_cells@[entry as int] as int, turn),
        no_unwind
    {
        proof {
            assert(self.model().has_consistent_sizes());
            assert(self.model().has_consistent_given_tasks());
            assert(self.model().is_given_in_entry(entry as int));
        }
        let cell = self.given_cells[entry];
        if let Some(only) = self.leased_turns[entry] {
            proof {
                assert(self.relevant_indices@[cell as int]@[0] == only);
            }
            return only == turn;
        }
        self.check_needs_turn(cell, turn)
    }

    /// Checks whether a given task other than the cell's has the access turn with the index.
    fn check_given_besides(&self, turn: u64, cell: Option<usize>) -> (is_given: bool)
        requires
            self.model().is_consistent(),
            self.has_consistent_indices(),
        ensures
            is_given == self.is_given_besides(turn, cell),
        no_unwind
    {
        let mut entry: usize = usize::MIN;
        while entry < self.given_count
            invariant
                self.model().is_consistent(),
                self.has_consistent_indices(),
                forall|earlier: int| #[trigger]
                    self.is_entry(earlier) && earlier < entry && Some(self.given_cells@[earlier])
                        != cell ==> !self.needs_turn(self.given_cells@[earlier] as int, turn),
            decreases self.given_count - entry,
        {
            proof {
                assert(self.model().has_consistent_sizes());
                assert(self.is_entry(entry as int));
            }
            let is_of_cell = match cell {
                Some(cell) => self.given_cells[entry] == cell,
                None => false,
            };
            if !is_of_cell && self.has_turn(entry, turn) {
                return true;
            }
            entry += 1;
        }
        false
    }

    /// Shows that which given tasks have an access turn does not depend on what the line knows of the turns.
    proof fn lemma_given_besides_stays(self, before: Self, turn: u64, cell: Option<usize>)
        requires
            self == (Line { turns: self.turns, ..before }),
        ensures
            self.is_given_besides(turn, cell) == before.is_given_besides(turn, cell),
    {
        if self.is_given_besides(turn, cell) {
            let entry = choose|entry: int| #[trigger]
                self.is_entry(entry) && Some(self.given_cells@[entry]) != cell && self.needs_turn(
                    self.given_cells@[entry] as int,
                    turn,
                );
            assert(before.is_entry(entry));
        }
        if before.is_given_besides(turn, cell) {
            let entry = choose|entry: int| #[trigger]
                before.is_entry(entry) && Some(before.given_cells@[entry]) != cell
                    && before.needs_turn(before.given_cells@[entry] as int, turn);
            assert(self.is_entry(entry));
        }
    }

    /// Shows that a given task has the access turn exactly when its cell lists the index of the turn.
    proof fn lemma_turn_is_listed(self, turn: u64)
        requires
            self.model().is_consistent(),
            self.has_consistent_indices(),
            self.made_turns@@.contains_key(turn as nat),
        ensures
            self.model().made_turns.contains(self.made_turns@@.index(turn as nat)),
            forall|entry: int| #[trigger]
                self.is_entry(entry) ==> self.model().relevant_in_entry(entry).contains(
                    self.made_turns@@.index(turn as nat),
                ) == self.needs_turn(self.given_cells@[entry] as int, turn),
    {
        broadcast use vstd::set::group_set_lemmas;

        assert forall|entry: int| #[trigger]
            self.is_entry(entry) implies self.model().relevant_in_entry(entry).contains(
            self.made_turns@@.index(turn as nat),
        ) == self.needs_turn(self.given_cells@[entry] as int, turn) by {
            assert(self.model().has_consistent_given_tasks());
            assert(self.model().is_given_in_entry(entry));
            let cell = self.given_cells@[entry] as int;
            lemma_listed_index(
                self.relevant_indices@[cell]@,
                self.made_turns@@,
                self.credits@@.index(cell as nat).relevant_turns,
                self.turns@.len(),
            );
        }
    }

    /// Updates what the line knows of the access turns of a cell whose given task gives them back, and returns whether a waiting task may have lacked one.
    #[verifier::spinoff_prover]
    fn update_turns_after_receive(&mut self, cell: usize) -> (returned: ReturnedTurns)
        requires
            old(self).is_consistent(),
            cell < old(self).cells_made,
            old(self).credits@@.index(cell as nat).dequeued_position is Some,
        ensures
            *final(self) == (Line { turns: final(self).turns, ..*old(self) }),
            final(self).turns@.len() == old(self).turns@.len(),
            final(self).knows_each_turn(
                kept_after_receive(
                    old(self).kept_turns(),
                    old(self).credits@@.index(cell as nat).owned_turns,
                ),
            ),
            forall|entry: int, turn: u64| #[trigger]
                old(self).keeps_turn_away(entry, turn) && old(self).given_cells@[entry] != cell
                    ==> final(self).is_kept_away(turn),
        no_unwind
    {
        let ghost before = *self;
        let ghost listed = before.relevant_indices@[cell as int]@;
        proof {
            assert(before.model().has_consistent_sizes());
            lemma_listed_index(
                listed,
                before.made_turns@@,
                before.credits@@.index(cell as nat).relevant_turns,
                before.turns@.len(),
            );
        }
        let mut is_one_lacked = false;
        let mut is_parallel_one_lacked = false;
        let mut at: usize = usize::MIN;
        while at < self.relevant_indices[cell].len()
            invariant
                before.is_consistent(),
                *self == (Line { turns: self.turns, ..before }),
                self.turns@.len() == before.turns@.len() <= usize::MAX,
                cell < before.cells_made <= before.relevant_indices@.len(),
                before.relevant_indices@[cell as int].is_well_formed(),
                listed == before.relevant_indices@[cell as int]@,
                forall|at: int|
                    0 <= at < listed.len() ==> #[trigger] listed[at] < before.turns@.len(),
                at <= listed.len(),
                forall|index: int|
                    0 <= index < before.turns@.len() ==> #[trigger] self.turns@[index]
                        == before.turn_without(cell, listed.take(at as int), index),
            decreases listed.len() - at,
        {
            let turn = self.relevant_indices[cell].get(at);
            let known = self.turns[turn as usize];
            if known.check_kept_away() {
                is_one_lacked = true;
                is_parallel_one_lacked = is_parallel_one_lacked || !known.is_serial;
            }
            proof {
                assert(self.model() =~= before.model());
                assert(listed[at as int] == turn);
                lemma_take_one_more(listed, at as int);
            }
            let awaits_parts = known.awaits_parts && self.check_given_besides(turn, Some(cell));
            proof {
                self.lemma_given_besides_stays(before, turn, Some(cell));
            }
            self.turns[turn as usize] = MadeTurn { is_given_whole: false, awaits_parts, ..known };
            at += 1;
        }
        proof {
            assert(listed.take(at as int) =~= listed);
            self.lemma_access_orderings_after_receive(before, cell);
        }
        if is_one_lacked {
            ReturnedTurns::Listed { is_parallel_one_lacked }
        } else {
            ReturnedTurns::NoneLacked
        }
    }

    /// What the line knows of an access turn once a cell's given task gave back the turns with these indices.
    spec fn turn_without(self, cell: usize, given_back: Seq<u64>, index: int) -> MadeTurn {
        let known = self.turns@[index];
        if given_back.contains(index as u64) {
            MadeTurn {
                is_given_whole: false,
                awaits_parts: known.awaits_parts && self.is_given_besides(index as u64, Some(cell)),
                ..known
            }
        } else {
            known
        }
    }

    /// Shows that the line knows each access turn as it is once the cell's given task gave its turns back.
    #[verifier::spinoff_prover]
    proof fn lemma_access_orderings_after_receive(self, before: Self, cell: usize)
        requires
            before.is_consistent(),
            cell < before.cells_made,
            before.credits@@.index(cell as nat).dequeued_position is Some,
            self.made_turns@ == before.made_turns@,
            self.serial_turns@ == before.serial_turns@,
            self.turns@.len() == before.turns@.len(),
            forall|index: int|
                0 <= index < before.turns@.len() ==> #[trigger] self.turns@[index]
                    == before.turn_without(cell, before.relevant_indices@[cell as int]@, index),
        ensures
            self.knows_each_turn(
                kept_after_receive(
                    before.kept_turns(),
                    before.credits@@.index(cell as nat).owned_turns,
                ),
            ),
            forall|entry: int, turn: u64| #[trigger]
                before.keeps_turn_away(entry, turn) && before.given_cells@[entry] != cell
                    ==> self.is_kept_away(turn),
    {
        broadcast use vstd::set::group_set_lemmas;

        let model = before.model();
        let after = model.model_received(cell as int);
        let given = before.credits@@.index(cell as nat);
        let listed = before.relevant_indices@[cell as int]@;
        let kept = before.kept_turns();
        let kept_after = kept_after_receive(kept, given.owned_turns);
        let entry = before.given_index@[cell as int] as int;
        let last = before.given_count - 1;
        assert(model.has_consistent_sizes());
        model.lemma_given_cell_is_at_its_dequeue(cell as int);
        model.lemma_given_task_has_turns(cell as int, kept);
        model.lemma_model_received(cell as int);
        model.lemma_turns_after_receive(cell as int, kept);
        lemma_listed_index(listed, before.made_turns@@, given.relevant_turns, before.turns@.len());
        assert forall|index: nat| #[trigger]
            before.made_turns@@.contains_key(index) implies self.turns@[index as int].is_known_of(
            before.made_turns@@.index(index),
            before.serial_turns@,
            kept_after,
        ) by {
            let turn = before.made_turns@@.index(index);
            assert(before.turns@[index as int].is_known_of(turn, before.serial_turns@, kept));
            before.lemma_turn_is_listed(index as u64);
            if given.relevant_turns.contains(turn) {
                assert(listed.contains(index as u64));
                after.lemma_whole_turn_is_kept(turn, kept_after);
                model.lemma_whole_turn_is_kept(turn, kept);
                assert(model.relevant_in_entry(entry).contains(turn));
                model.lemma_turn_in_entry(entry, turn, kept);
                if before.is_given_besides(index as u64, Some(cell)) {
                    let other = choose|other: int| #[trigger]
                        before.is_entry(other) && Some(before.given_cells@[other]) != Some(cell)
                            && before.needs_turn(before.given_cells@[other] as int, index as u64);
                    assert(model.relevant_in_entry(other).contains(turn));
                    let now = if other == last {
                        entry
                    } else {
                        other
                    };
                    assert(model.is_given_in_entry(other));
                    assert(after.given_cells[now] == before.given_cells@[other]);
                    assert(after.relevant_in_entry(now).contains(turn));
                } else {
                    assert forall|now: int| 0 <= now < after.given_count implies !(
                    #[trigger] after.relevant_in_entry(now)).contains(turn) by {
                        let other = if now == entry {
                            last
                        } else {
                            now
                        };
                        assert(model.is_given_in_entry(other));
                        assert(before.is_entry(other));
                        assert(after.given_cells[now] == before.given_cells@[other]);
                    }
                }
            } else {
                assert(!given.owned_turns.contains_key(turn));
            }
        }
        assert forall|other: int, turn: u64| #[trigger]
            before.keeps_turn_away(other, turn) && before.given_cells@[other]
                != cell implies self.is_kept_away(turn) by {
            assert(before.is_entry(other));
            assert(model.is_given_in_entry(other));
            before.lemma_turn_with_index(before.given_cells@[other] as int, turn);
            if listed.contains(turn) {
                let common = before.made_turns@@.index(turn as nat);
                before.lemma_turn_is_listed(turn);
                assert(model.relevant_in_entry(entry).contains(common));
                assert(model.relevant_in_entry(other).contains(common));
                model.lemma_turn_in_entry(entry, common, kept);
                assert(before.turns@[turn as int].is_known_of(common, before.serial_turns@, kept));
                assert(before.is_given_besides(turn, Some(cell)));
            }
        }
    }

    /// Checks whether the given task of the entry keeps each waiting task from running that needs the access turn.
    fn keeps_away(&self, entry: usize, turn: u64) -> (keeps: bool)
        requires
            self.model().is_consistent(),
            self.has_consistent_indices(),
            entry < self.given_count,
            turn < self.turns@.len(),
        ensures
            keeps == self.keeps_turn_away(entry as int, turn),
        no_unwind
    {
        self.turns[turn as usize].check_kept_away() && self.has_turn(entry, turn)
    }

    /// Finds a given task that keeps each waiting task from running that needs the access turn.
    pub(crate) fn find_keeper_of_turn(&self, turn: u64) -> (found: Option<usize>)
        requires
            self.model().is_consistent(),
            self.has_consistent_indices(),
            turn < self.turns@.len(),
        ensures
            match found {
                Some(entry) => self.keeps_turn_away(entry as int, turn),
                None => forall|entry: int| !#[trigger] self.keeps_turn_away(entry, turn),
            },
        no_unwind
    {
        if !self.turns[turn as usize].check_kept_away() {
            return None;
        }
        let mut entry: usize = usize::MIN;
        while entry < self.given_count
            invariant
                self.model().is_consistent(),
                self.has_consistent_indices(),
                self.is_kept_away(turn),
                forall|earlier: int|
                    0 <= earlier < entry ==> !#[trigger] self.keeps_turn_away(earlier, turn),
            decreases self.given_count - entry,
        {
            if self.has_turn(entry, turn) {
                return Some(entry);
            }
            entry += 1;
        }
        None
    }

    /// Finds a given task that keeps the waiting task of the cell from running, with the index of the access turn that keeps it.
    pub(crate) fn find_keeper(&self, cell: usize) -> (found: Option<(usize, u64)>)
        requires
            self.model().is_consistent(),
            self.has_consistent_indices(),
            self.has_consistent_access_orderings(),
            self.has_consistent_turns(),
            cell < self.cells_made,
            self.model().cells[cell as int] is Some,
        ensures
            match found {
                Some((entry, turn)) => self.keeps_turn_away(entry as int, turn) && self.needs_turn(
                    cell as int,
                    turn,
                ),
                None => self.model().may_join_given_tasks(cell as int),
            },
        no_unwind
    {
        proof {
            assert(self.model().has_consistent_sizes());
        }
        let indices = &self.relevant_indices[cell];
        let mut at: usize = usize::MIN;
        while at < indices.len()
            invariant
                self.model().is_consistent(),
                self.has_consistent_indices(),
                cell < self.cells_made,
                *indices == self.relevant_indices@[cell as int],
                indices.is_well_formed(),
                forall|earlier: int, entry: int|
                    0 <= earlier < at ==> !self.keeps_turn_away(entry, #[trigger] indices@[earlier])
                        || !#[trigger] self.is_entry(entry),
            decreases indices@.len() - at,
        {
            let turn = indices.get(at);
            proof {
                assert(indices@.contains(turn));
                self.lemma_turn_with_index(cell as int, turn);
            }
            if let Some(entry) = self.find_keeper_of_turn(turn) {
                return Some((entry, turn));
            }
            at += 1;
        }
        proof {
            self.lemma_task_that_lacks_no_turn(cell as int);
        }
        None
    }

    /// Shows that a waiting task may have its access turns with every given task when none of these keeps one of them away.
    proof fn lemma_task_that_lacks_no_turn(self, cell: int)
        requires
            self.model().is_consistent(),
            self.has_consistent_indices(),
            self.has_consistent_access_orderings(),
            self.has_consistent_turns(),
            0 <= cell < self.cells_made,
            self.model().cells[cell] is Some,
            forall|at: int, entry: int|
                0 <= at < self.relevant_indices@[cell]@.len() ==> !self.keeps_turn_away(
                    entry,
                    #[trigger] self.relevant_indices@[cell]@[at],
                ) || !#[trigger] self.is_entry(entry),
        ensures
            self.model().may_join_given_tasks(cell),
    {
        let model = self.model();
        let made_turns = self.made_turns@@;
        assert(model.has_consistent_sizes());
        assert(model.has_consistent_given_tasks());
        assert(model.waits_in_cell(cell));
        let needed = self.credits@@.index(cell as nat).relevant_turns;
        assert(are_indices_of(self.relevant_indices@[cell]@, made_turns, needed));
        assert forall|entry: int| 0 <= entry < model.given_count implies may_be_given_together(
            needed,
            self.serial_turns@,
            #[trigger] model.given_tasks[entry]->0,
        ) by {
            assert(model.is_given_in_entry(entry));
            assert(self.is_entry(entry));
            let given_cell = self.given_cells@[entry] as int;
            let given = model.given_tasks[entry]->0;
            assert forall|turn: AccessTurnLoc| #[trigger]
                needed.contains(turn) && given.relevant_turns.contains(turn) implies {
                &&& !self.serial_turns@.contains(turn)
                &&& !given.serial_turns.contains(turn)
            } by {
                let at = choose|at: int|
                    0 <= at < self.relevant_indices@[cell]@.len() && made_turns.index(
                        #[trigger] self.relevant_indices@[cell]@[at] as nat,
                    ) == turn;
                let index = self.relevant_indices@[cell]@[at];
                assert(self.needs_turn(cell, index));
                self.lemma_turn_with_index(cell, index);
                lemma_listed_index(
                    self.relevant_indices@[given_cell]@,
                    made_turns,
                    self.credits@@.index(given_cell as nat).relevant_turns,
                    self.turns@.len(),
                );
                assert(self.needs_turn(given_cell, index));
                assert(!self.keeps_turn_away(entry, index));
                assert(model.relevant_in_entry(entry).contains(turn));
                model.lemma_turn_in_entry(entry, turn, self.kept_turns());
                model.lemma_whole_turn_is_kept(turn, self.kept_turns());
            }
        }
    }

    /// Shows that a waiting task which needs an access turn is not runnable while a given task keeps that turn away.
    pub(crate) proof fn lemma_task_that_lacks_a_turn_is_not_runnable(
        self,
        cell: int,
        turn: u64,
        entry: int,
        core_index: CoreIndex,
    )
        requires
            self.model().is_consistent(),
            self.has_consistent_indices(),
            self.has_consistent_access_orderings(),
            self.has_consistent_turns(),
            0 <= cell < self.cells@.len(),
            self.model().cells[cell] is Some,
            self.needs_turn(cell, turn),
            self.keeps_turn_away(entry, turn),
        ensures
            !self.model().is_runnable_cell(cell, core_index),
    {
        let given_cell = self.given_cells@[entry] as int;
        let task = self.model().cells[cell]->0;
        assert(self.model().has_consistent_sizes());
        assert(self.model().has_consistent_given_tasks());
        assert(self.model().is_given_in_entry(entry));
        assert(self.model().waits_in_cell(cell));
        let common = self.made_turns@@.index(turn as nat);
        self.lemma_turn_with_index(cell, turn);
        self.lemma_turn_with_index(given_cell, turn);
        let given = self.given_tasks@[entry]->0;
        assert(self.model().relevant_in_entry(entry).contains(common));
        self.model().lemma_turn_in_entry(entry, common, self.kept_turns());
        assert(task.scheduling_parameters.state().relevant_turns.contains(common)
            && given.relevant_turns.contains(common));
        assert(!may_be_given_together(
            task.scheduling_parameters.state().relevant_turns,
            self.serial_turns@,
            given,
        ));
    }

    /// Checks whether a dequeue gave the task of the cell its access turns, which the scheduler has yet to receive.
    fn is_given_task(&self, scheduling_parameters: &LineParameters) -> (given: bool)
        requires
            self.model().is_consistent(),
            is_of_line(*scheduling_parameters, self.constant@),
        ensures
            given == (scheduling_parameters.cell.credit@.value().dequeued_position is Some),
        no_unwind
    {
        let cell = &scheduling_parameters.cell;
        let index = cell.index;
        proof {
            assert(self.model().has_consistent_sizes());
            assert(self.model().has_consistent_given_tasks());
            cell.credit.borrow().agree(self.credits.borrow());
            assert(self.model().credits.contains_key(index as nat));
        }
        let entry = self.given_index[index];
        let given = entry < self.given_count && self.given_cells[entry] == index;
        proof {
            if given {
                assert(self.model().is_given_in_entry(entry as int));
            }
            if cell.credit@.value().dequeued_position is Some {
                assert(self.model().credits.index(index as nat).dequeued_position is Some);
            }
        }
        given
    }

    /// Adds the task in its own cell at the end of the line.
    #[allow(
        reviewable::proof_only_argument,
        reason = "the task as it was scheduled in, before the scheduler took its turns, is known only to proofs"
    )]
    fn add_task(
        &mut self,
        log: &LineLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
        call_log: &mut LineCallLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
        task: LineTask<Memory, Tables, ProcessorState, Preempter>,
        scheduled: Ghost<LineTask<Memory, Tables, ProcessorState, Preempter>>,
    )
        requires
            old(self).is_consistent(),
            is_call_log_of_line(*log, *old(call_log), *old(self)),
            is_idle_cell(old(self).constant@.credits, task.scheduling_parameters.cell),
            is_of_line(task.scheduling_parameters, old(self).constant@),
            task.scheduling_parameters.needed.turns()
                == task.scheduling_parameters.cell.credit@.value().relevant_turns,
            can_run::<Memory, _>(task.kernel_task, old(self).constant@.machine),
            is_kept_as::<Memory, _, _, _>(scheduled@, task),
            has_every_relevant_turn::<Memory, _, _, _>(scheduled@),
        ensures
            final(self).is_consistent(),
            final(self).constant@ == old(self).constant@,
            is_event_added(
                *final(call_log),
                *old(call_log),
                SchedulerEvent::Enqueued { task: scheduled@ },
            ),
            task.scheduling_parameters.cell.index < final(self).changes@.len(),
        no_unwind
    {
        let ghost constant = self.constant@;
        let ghost scheduled = scheduled@;
        let mut task = task;
        let cell = task.scheduling_parameters.cell.index;
        proof {
            assert(self.model().has_consistent_sizes());
            assert(self.model().has_consistent_waiting_tasks());
            task.scheduling_parameters.cell.credit.borrow().agree(self.credits.borrow());
            assert(self.model().credits.contains_key(cell as nat));
        }
        self.show_idle_cell_has_no_task(&mut task.scheduling_parameters.cell);
        let ghost before = *self;
        proof {
            assert(before.waiting.is_list(None));
            assert(!before.waiting.is_listed(cell as int));
            before.lemma_idle_cell_keeps_no_group(cell as int);
        }
        self.waiting.push(None, cell);
        set_value(&mut self.keys[cell], None);
        self.tickets[cell] = self.next_ticket;
        self.next_ticket = self.next_ticket.wrapping_add(1);
        let ghost kept = task;
        if !self.changes[cell].is_empty() {
            self.changes[cell].keep_changes_of_table::<Memory, _>(
                &task.kernel_task.memory_capabilities,
            );
        }
        set_value(&mut self.cells[cell], Some(task));

        let ghost enqueued_position = before.log@@.len() as int;
        self.line = Ghost(before.line@.push(cell as int));
        self.cell_positions = Ghost(before.cell_positions@.update(cell as int, enqueued_position));
        self.waiting_cells = Ghost(before.waiting_cells@.insert(enqueued_position, cell as int));
        self.idle_cells = Ghost(before.idle_cells@.remove(cell as nat));
        let tracked credit = vstd::invariant::create_open_invariant_credit();
        proof {
            let event = SchedulerEvent::Enqueued { task: scheduled };
            vstd::invariant::open_atomic_invariant_in_proof!(credit => log.invariant.borrow() => state => {
                state.line_copy.agree(self.log.borrow());
                before.model().lemma_model_scheduled(cell as int, scheduled, kept);
                call_log.add_event(&mut state.share, state.log, event);
                state.log = state.log.push(event);
                state.line_copy.update(self.log.borrow_mut(), state.log);
            });
            assert(self.model().cells =~= before.model().cells.update(cell as int, Some(kept)));
            assert(self.model() =~= before.model().model_scheduled(cell as int, scheduled, kept));
            self.model().lemma_turns_stay(before.model(), before.kept_turns());
            self.lemma_groups_after_schedule(before, cell as int);
        }
    }

    /// Receives the access turns of a given task, removes its entry, and returns whether a waiting task may have lacked one of them.
    fn receive_turns_of_given_task(
        &mut self,
        log: &LineLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
        call_log: &mut LineCallLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
        task: &mut LineTask<Memory, Tables, ProcessorState, Preempter>,
    ) -> (returned: ReturnedTurns)
        requires
            old(self).is_consistent(),
            is_call_log_of_line(*log, *old(call_log), *old(self)),
            is_of_line(old(task).scheduling_parameters, old(self).constant@),
            old(task).scheduling_parameters.cell.credit@.value().dequeued_position is Some,
            old(task).kernel_task.memory_writer.writer_state().owned_turns == old(
                task,
            ).scheduling_parameters.cell.credit@.value().owned_turns,
        ensures
            final(self).is_consistent(),
            final(self).constant@ == old(self).constant@,
            final(call_log).constant() == old(call_log).constant(),
            0 <= old(task).scheduling_parameters.cell.credit@.value().dequeued_position->0,
            is_event_added(
                *final(call_log),
                *old(call_log),
                SchedulerEvent::TurnsReceived {
                    dequeued_position: old(
                        task,
                    ).scheduling_parameters.cell.credit@.value().dequeued_position->0 as nat,
                },
            ),
            is_kept_as::<Memory, _, _, _>(*old(task), *final(task)),
            is_same_but_turns::<Memory, _, _>(final(task).kernel_task, old(task).kernel_task),
            is_same_but_turns_of_cell(*final(task), *old(task)),
            final(task).scheduling_parameters.cell.credit@.value() == (CellTurns {
                dequeued_position: None,
                owned_turns: Map::empty(),
                ..old(task).scheduling_parameters.cell.credit@.value()
            }),
        no_unwind
    {
        let ghost constant = self.constant@;
        let index = task.scheduling_parameters.cell.index;
        proof {
            assert(self.model().has_consistent_sizes());
            task.scheduling_parameters.cell.credit.borrow().agree(self.credits.borrow());
            assert(self.model().credits.contains_key(index as nat));
            self.model().lemma_given_cell_is_at_its_dequeue(index as int);
            assert(!self.waiting.is_listed(index as int));
        }
        // The groups that this task kept waiting come back into the line, each as one.
        self.release_groups(index);
        let ghost before = *self;
        let ghost dequeued_position =
            task.scheduling_parameters.cell.credit@.value().dequeued_position->0;
        proof {
            assert(before.model().has_consistent_sizes());
            assert(before.model().has_consistent_given_tasks());
            task.scheduling_parameters.cell.credit.borrow().agree(self.credits.borrow());
            assert(before.model().credits.contains_key(index as nat));
            assert(before.model().credits.index(index as nat).dequeued_position is Some);
            before.model().lemma_given_cell_is_at_its_dequeue(index as int);
            assert(before.model().is_given_in_entry(before.given_count - 1));
        }
        let returned = self.update_turns_after_receive(index);
        {
            let entry = self.given_index[index];
            let last = self.given_count - 1;
            // The last entry takes the place of the task's entry, unless that is the last one.
            if entry != last {
                let moved_cell = self.given_cells[last];
                let moved_turn = self.leased_turns[last];
                self.leased_turns[entry] = moved_turn;
                self.given_cells[entry] = moved_cell;
                self.given_index[moved_cell] = entry;
            }
            self.given_tasks = Ghost(
                before.given_tasks@.update(entry as int, before.given_tasks@[last as int]),
            );
            self.given_count = last;
            let ghost moved_at = before.given_positions@[last as int];
            self.given_positions = Ghost(before.given_positions@.update(entry as int, moved_at));
            self.given_entries = Ghost(before.given_entries@.insert(moved_at, entry as int));

        }
        self.idle_cells = Ghost(before.idle_cells@.insert(index as nat));
        let tracked credit = vstd::invariant::create_open_invariant_credit();
        proof {
            let ghost given = before.model().credits.index(index as nat);
            let new_value = CellTurns {
                dequeued_position: None,
                owned_turns: Map::empty(),
                ..given
            };
            task.scheduling_parameters.cell.credit.borrow_mut().update(
                self.credits.borrow_mut(),
                new_value,
            );
            let event = SchedulerEvent::<
                LineTask<Memory, Tables, ProcessorState, Preempter>,
            >::TurnsReceived { dequeued_position: dequeued_position as nat };
            let ghost kept_turns = before.kept_turns();
            let ghost model_before = before.model();
            model_before.lemma_model_received(index as int);
            model_before.lemma_given_task_has_turns(index as int, kept_turns);
            receive_turns_of_task::<Memory, _, _>(
                self.kept_turns.borrow_mut(),
                &mut task.kernel_task,
                given.relevant_turns,
            );
            assert(self.kept_turns() == kept_after_receive(kept_turns, given.owned_turns));
            assert(self.kept_turns().dom() == self.kept_turns@.dom());
            lemma_turns_are_no_joins::<Memory, _, _>(task.kernel_task, old(task).kernel_task);
            vstd::invariant::open_atomic_invariant_in_proof!(credit => log.invariant.borrow() => state => {
                state.line_copy.agree(self.log.borrow());
                model_before.lemma_turns_after_receive(index as int, kept_turns);
                call_log.add_event(&mut state.share, state.log, event);
                state.log = state.log.push(event);
                state.line_copy.update(self.log.borrow_mut(), state.log);
            });
            let expected = model_before.model_received(index as int);
            assert(self.model().given_tasks =~= expected.given_tasks);
            assert(self.model().given_cells =~= expected.given_cells);
            assert(self.model().given_index =~= expected.given_index);
            assert(self.model().given_count =~= expected.given_count);
            assert(self.model().given_positions =~= expected.given_positions);
            assert(self.model().given_entries =~= expected.given_entries);
            assert(self.model().idle_cells =~= expected.idle_cells);
            assert(self.model().log =~= expected.log);
            assert(self.model().credits =~= expected.credits);
            assert(self.model() =~= expected);
            self.lemma_groups_after_receive(before, index as int);
        }
        returned
    }

    /// Receives the access turns that the task still has, and adds the task at the end of the line.
    fn enqueue_task(
        &mut self,
        log: &LineLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
        call_log: &mut LineCallLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
        task: LineTask<Memory, Tables, ProcessorState, Preempter>,
    ) -> (enqueued: (
        EnqueuedTask,
        Ghost<LineCallLog<LineTask<Memory, Tables, ProcessorState, Preempter>>>,
    ))
        requires
            old(self).is_consistent(),
            is_call_log_of_line(*log, *old(call_log), *old(self)),
            is_of_line(task.scheduling_parameters, old(self).constant@),
            has_every_leased_turn(
                task.scheduling_parameters.state().turn_lease,
                task.kernel_task.memory_writer,
            ),
            can_run::<Memory, _>(task.kernel_task, old(self).constant@.machine),
            has_every_relevant_turn::<Memory, _, _, _>(task),
        ensures
            final(self).is_consistent(),
            final(self).constant@ == old(self).constant@,
            match task.scheduling_parameters.state().turn_lease {
                Some(TurnLease { dequeued_position, .. }) => is_event_added(
                    enqueued.1@,
                    *old(call_log),
                    SchedulerEvent::TurnsReceived { dequeued_position },
                ),
                None => enqueued.1@ == *old(call_log),
            },
            is_event_added(*final(call_log), enqueued.1@, SchedulerEvent::Enqueued { task }),
        no_unwind
    {
        let ghost enqueued = task;
        let mut task = task;
        proof {
            lemma_is_same_as_itself::<Memory, _>(enqueued.kernel_task);
            lemma_turns_are_no_joins::<Memory, _, _>(enqueued.kernel_task, enqueued.kernel_task);
        }
        let cores = task.scheduling_parameters.cores;
        let cell = task.scheduling_parameters.cell.index;
        let mut returned_turns = ReturnedTurns::NoneLacked;
        // A task that needs no access turn was given none.
        if task.scheduling_parameters.needed.has_list() {
            if self.is_given_task(&task.scheduling_parameters) {
                returned_turns = self.receive_turns_of_given_task(log, call_log, &mut task);
                proof {
                    lemma_same_but_turns::<Memory, _, _>(
                        task.kernel_task,
                        enqueued.kernel_task,
                        enqueued.kernel_task,
                    );
                }
            }
            if task.scheduling_parameters.needed.check_to_be_given() {
                self.update_relevant_turns(&mut task.scheduling_parameters);
                if let ReturnedTurns::Listed { .. } = returned_turns {
                    returned_turns = ReturnedTurns::Former;
                }
            }
        }
        let ghost turns_received = *call_log;
        self.add_task(log, call_log, task, Ghost(enqueued));
        proof {
            assert(self.model().has_consistent_sizes());
        }
        let ticket = self.tickets[cell];
        (EnqueuedTask { cell, ticket, cores, returned_turns }, Ghost(turns_received))
    }

    /// Adds the event that nothing was dequeued, when each task of the line that is runnable on the logical core is a skipped one.
    #[allow(reviewable::proof_only_argument, reason = "the log and what it says exist only in proofs")]
    fn add_nothing_dequeued_event(
        &mut self,
        log: &LineLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
        call_log: &mut LineCallLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
        core_index: Ghost<CoreIndex>,
        skipped_tasks: Ghost<Set<LineTask<Memory, Tables, ProcessorState, Preempter>>>,
    )
        requires
            old(self).is_consistent(),
            is_call_log_of_line(*log, *old(call_log), *old(self)),
            forall|line_index: int|
                0 <= line_index < old(self).line@.len() && old(self).model().is_runnable_cell(
                    #[trigger] old(self).line@[line_index],
                    core_index@,
                ) ==> skipped_tasks@.contains(
                    old(self).log@@[old(self).cell_positions@[old(
                        self,
                    ).line@[line_index]]]->Enqueued_task,
                ),
        ensures
            final(self).is_consistent(),
            final(self).constant@ == old(self).constant@,
            final(call_log).constant() == old(call_log).constant(),
            is_event_added(
                *final(call_log),
                *old(call_log),
                SchedulerEvent::NothingDequeued {
                    core_index: core_index@,
                    skipped_tasks: skipped_tasks@,
                },
            ),
        no_unwind
    {
        let ghost before = *self;
        let tracked credit = vstd::invariant::create_open_invariant_credit();
        proof {
            let event = SchedulerEvent::NothingDequeued {
                core_index: core_index@,
                skipped_tasks: skipped_tasks@,
            };
            before.model().lemma_every_runnable_task_is_skipped(core_index@, skipped_tasks@);
            vstd::invariant::open_atomic_invariant_in_proof!(credit => log.invariant.borrow() => state => {
                state.line_copy.agree(self.log.borrow());
                lemma_no_dequeue_is_possible(state.log, core_index@, skipped_tasks@);
                before.model().lemma_model_with_event(event);
                call_log.add_event(&mut state.share, state.log, event);
                state.log = state.log.push(event);
                state.line_copy.update(self.log.borrow_mut(), state.log);
            });
            assert(self.model() =~= before.model().model_with_event(event));
            self.model().lemma_turns_stay(before.model(), before.kept_turns());
            self.lemma_groups_stay(before);
            assert(call_log.events().last().event == event);
        }
    }

    /// Takes the task out of the cell, behind which no other one waits, and removes the cell from the line.
    fn take_task_out(
        &mut self,
        cell: usize,
        previous: Option<usize>,
        place: &mut Option<LineTask<Memory, Tables, ProcessorState, Preempter>>,
    )
        requires
            old(self).is_consistent(),
            old(self).waiting.is_in_line(cell as int),
            previous == cell_before(
                old(self).waiting.list(None),
                old(self).waiting.place(cell as int).index,
            ),
        ensures
            *final(self) == (Line {
                cells: final(self).cells,
                waiting: final(self).waiting,
                ..*old(self)
            }),
            final(self).cells@ == old(self).cells@.update(cell as int, *old(place)),
            *final(place) == old(self).cells@[cell as int],
            final(self).waiting.is_well_formed(),
            final(self).waiting.differs_in(old(self).waiting, None),
            final(self).waiting.list(None) == old(self).waiting.list(None).remove(
                old(self).waiting.place(cell as int).index,
            ),
            forall|other: int| #[trigger]
                final(self).waiting.is_listed(other) == (old(self).waiting.is_listed(other) && other
                    != cell),
            forall|other: int| #[trigger]
                final(self).waiting.is_listed(other) ==> final(self).waiting.place(other).under
                    == old(self).waiting.place(other).under,
        no_unwind
    {
        let ghost at = self.waiting.place(cell as int).index;
        proof {
            assert(self.waiting.is_list(None));
            self.lemma_cell_in_list(None, at);
        }
        core::mem::swap(&mut self.cells[cell], place);
        self.waiting.remove(None, previous, cell);
    }

    /// Moves the runnable task of the cell to `place` with its access turns, and returns the dequeue's positions in the log.
    #[verifier::spinoff_prover]
    fn dequeue(
        &mut self,
        log: &LineLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
        call_log: &mut LineCallLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
        cell: usize,
        previous: Option<usize>,
        core_index: u64,
        place: &mut Option<LineTask<Memory, Tables, ProcessorState, Preempter>>,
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
            old(self).waiting.list(Some(cell as int)).len() == 0,
            old(self).cells@[cell as int] is Some,
            old(self).model().is_runnable_cell(cell as int, core_index as CoreIndex),
        ensures
            final(self).is_consistent(),
            final(self).constant@ == old(self).constant@,
            final(self).waiting.list(None) == old(self).waiting.list(None).remove(
                old(self).waiting.place(cell as int).index,
            ),
            final(self).cells@ == old(self).cells@.update(cell as int, None),
            final(self).keys@ == old(self).keys@,
            final(call_log).constant() == old(call_log).constant(),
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
        hide(Line::has_consistent_groups);
        hide(Line::has_consistent_free_cells);
        hide(Line::has_consistent_tried_tasks);
        hide(Line::has_consistent_changes);
        let ghost at = self.waiting.place(cell as int).index;
        let ghost core_index = core_index as CoreIndex;
        let ghost constant = self.constant@;
        let ghost before = *self;
        let tracked credit = vstd::invariant::create_open_invariant_credit();
        let ghost line_index = index_of_cell(before.line@, cell as int);
        let entry = self.given_count;
        proof {
            assert(before.waiting.is_list(None) && 0 <= at < before.waiting.list(None).len()
                && before.waiting.list(None)[at] == cell) by {
                reveal(Line::has_consistent_groups);
            }
            before.lemma_cell_in_list(None, at);
            assert(before.model().has_consistent_sizes());
            assert(before.model().has_well_formed_line());
            assert(before.model().has_consistent_waiting_tasks());
            assert(before.line@[line_index] == cell);
            assert(before.cells@[cell as int] is Some);
            assert(before.model().waits_in_cell(cell as int));
            before.model().lemma_runnable_cell_may_be_dequeued(cell as int, core_index);
            before.model().lemma_turns_after_dequeue(line_index, core_index, before.kept_turns());
            before.model().lemma_line_keeps_relevant_turns(
                cell as int,
                core_index,
                before.kept_turns(),
            );
            before.model().lemma_model_dequeued(
                line_index,
                core_index,
                dequeued_fractions(
                    before.kept_turns(),
                    before.credits@@.index(cell as nat).relevant_turns,
                    before.model().serial_turns_of(
                        before.log@@[before.cell_positions@[cell as int]]->Enqueued_task,
                    ),
                ),
            );
            assert(entry < before.cells@.len());
        }
        let may_need_a_turn = self.needs_a_turn(cell);
        self.take_task_out(cell, previous, place);
        match place {
            Some(task) => {
                let ghost enqueued_position = before.cell_positions@[cell as int];
                let ghost scheduled = before.log@@[enqueued_position]->Enqueued_task;
                let ghost dequeued_position = before.log@@.len() as int;
                let ghost needed = before.credits@@.index(cell as nat).relevant_turns;
                let ghost serial_turns = before.model().serial_turns_of(scheduled);
                let ghost given = dequeued_fractions(before.kept_turns(), needed, serial_turns);
                let ghost event = SchedulerEvent::Dequeued {
                    enqueued_position: enqueued_position as nat,
                    task: scheduled,
                    core_index,
                    serial_turns,
                };
                // No given task has a serial access turn of the task, so the line has all of it. Of each other one it gives half of what it has.
                proof {
                    assert(before.model().waits_in_cell(cell as int));
                    assert(before.kept_turns().dom() == before.kept_turns@.dom());
                    give_turns_to_task::<Memory, _, _>(
                        self.kept_turns.borrow_mut(),
                        &mut task.kernel_task,
                        needed,
                        serial_turns,
                    );
                    assert(Map::<AccessTurnLoc, real>::empty().union_prefer_right(given) =~= given);
                    lemma_turns_are_no_joins::<Memory, _, _>(
                        task.kernel_task,
                        before.cells@[cell as int]->0.kernel_task,
                    );
                    lemma_same_but_joins_and_turns::<Memory, _, _>(
                        task.kernel_task,
                        before.cells@[cell as int]->0.kernel_task,
                        scheduled.kernel_task,
                    );
                }

                // A task that needs no access turn gets no entry: no task is compared with it.
                if may_need_a_turn {
                    let indices = &self.relevant_indices[cell];
                    proof {
                        lemma_listed_index(
                            indices@,
                            before.made_turns@@,
                            needed,
                            before.turns@.len(),
                        );
                    }
                    give_serial_turns(&mut self.turns, indices);
                    self.leased_turns[entry] = if indices.len() == ONE_TURN {
                        assert(indices@ =~= seq![indices@[0]]);
                        Some(indices.get(usize::MIN))
                    } else {
                        None
                    };
                    self.given_tasks = Ghost(
                        before.given_tasks@.update(entry as int, Some(given_task_of(event))),
                    );
                    self.given_cells[entry] = cell;
                    self.given_index[cell] = entry;
                    self.given_count = entry + 1;
                    self.given_positions = Ghost(
                        before.given_positions@.update(entry as int, dequeued_position),
                    );
                    self.given_entries = Ghost(
                        before.given_entries@.insert(dequeued_position, entry as int),
                    );
                } else {
                    self.idle_cells = Ghost(before.idle_cells@.insert(cell as nat));
                }
                self.line = Ghost(before.line@.remove(line_index));
                proof {
                    task.scheduling_parameters.cell.credit.borrow().agree(self.credits.borrow());
                    if may_need_a_turn {
                        task.scheduling_parameters.cell.credit.borrow_mut().update(
                            self.credits.borrow_mut(),
                            CellTurns {
                                dequeued_position: Some(dequeued_position),
                                owned_turns: given,
                                ..before.model().credits.index(cell as nat)
                            },
                        );
                    } else {
                        assert(needed.is_empty());
                    }
                    vstd::invariant::open_atomic_invariant_in_proof!(credit => log.invariant.borrow() => state => {
                        state.line_copy.agree(self.log.borrow());
                        call_log.add_event(&mut state.share, state.log, event);
                        state.log = state.log.push(event);
                        state.line_copy.update(self.log.borrow_mut(), state.log);
                    });
                    let expected = before.model().model_dequeued(line_index, core_index, given);
                    before.lemma_waiting_task_is_not_tried(cell as int);
                    assert(self.model().cells =~= expected.cells);
                    assert(self.model().given_tasks =~= expected.given_tasks);
                    assert(self.model().given_cells =~= expected.given_cells);
                    assert(self.model().given_index =~= expected.given_index);
                    assert(self.model().given_count =~= expected.given_count);
                    assert(self.model().line =~= expected.line);
                    assert(self.model().given_positions =~= expected.given_positions);
                    assert(self.model().given_entries =~= expected.given_entries);
                    assert(self.model().idle_cells =~= expected.idle_cells);
                    assert(self.model().log =~= expected.log);
                    assert(self.model().credits =~= expected.credits);
                    assert(self.model() =~= expected);
                    self.lemma_waiting_tasks_after_dequeue(before, cell as int);
                    self.lemma_indices_after_dequeue(before, cell as int, scheduled);
                    self.lemma_groups_after_dequeue(before, cell as int);
                }
                proof {
                    let kept = before.cells@[cell as int]->0;
                    assert(before.model().waits_in_cell(cell as int));
                    assert(is_kept_as::<Memory, _, _, _>(scheduled, kept));
                    assert(is_cell_of(constant.credits, scheduled.scheduling_parameters.cell));
                    assert(is_cell_of(constant.credits, task.scheduling_parameters.cell));
                    assert(can_run::<Memory, _>(task.kernel_task, constant.machine));
                    assert(has_every_relevant_turn::<Memory, _, _, _>(scheduled));
                    assert(task.preempter == scheduled.preempter);
                    assert(task.scheduling_parameters.cores
                        == scheduled.scheduling_parameters.cores);
                    assert(scheduled.scheduling_parameters.cores.has_core(core_index));
                    assert(call_log.events().last() == (LoggedEvent {
                        global_position: dequeued_position as nat,
                        event: SchedulerEvent::Dequeued {
                            enqueued_position: enqueued_position as nat,
                            task: scheduled,
                            core_index,
                            serial_turns,
                        },
                    }));
                }
                Dequeue {
                    enqueued_position: Ghost(enqueued_position as nat),
                    dequeued_position: Ghost(dequeued_position as nat),
                    scheduled: Ghost(scheduled),
                    serial_turns: Ghost(serial_turns),
                }
            },
            None => {
                proof {
                    assert(false);
                }
                Dequeue {
                    enqueued_position: Ghost(0),
                    dequeued_position: Ghost(0),
                    scheduled: Ghost(arbitrary()),
                    serial_turns: Ghost(Set::empty()),
                }
            },
        }
    }

    /// Shows that the line knows of each access turn whether it is serial and given whole after a dequeue of the cell's task.
    proof fn lemma_indices_after_dequeue(
        self,
        before: Self,
        cell: int,
        scheduled: LineTask<Memory, Tables, ProcessorState, Preempter>,
    )
        requires
            before.has_consistent_indices(),
            before.has_consistent_access_orderings(),
            0 <= cell < before.cells_made,
            before.credits@@.index(cell as nat).relevant_turns
                == scheduled.scheduling_parameters.state().relevant_turns,
            // The line has all of each serial access turn of the task.
            forall|turn: AccessTurnLoc| #[trigger]
                before.credits@@.index(cell as nat).relevant_turns.contains(turn)
                    && before.serial_turns@.contains(turn) ==> before.kept_turns().index(turn)
                    == 1real,
            self.made_turns@ == before.made_turns@,
            self.serial_turns@ == before.serial_turns@,
            self.kept_turns() == kept_after_dequeue(
                before.kept_turns(),
                before.credits@@.index(cell as nat).relevant_turns,
                before.model().serial_turns_of(scheduled),
            ),
            self.turns@.len() == before.turns@.len(),
            if before.credits@@.index(cell as nat).relevant_turns.is_empty() {
                self.turns@ == before.turns@
            } else {
                forall|index: int|
                    0 <= index < before.turns@.len() ==> #[trigger] self.turns@[index] == (
                    MadeTurn {
                        is_given_whole: before.turns@[index].is_given_whole || (
                        before.turns@[index].is_serial && before.relevant_indices@[cell]@.contains(
                            index as u64,
                        )),
                        ..before.turns@[index]
                    })
            },
        ensures
            self.has_consistent_access_orderings(),
            forall|turn: u64| #[trigger] before.is_kept_away(turn) ==> self.is_kept_away(turn),
    {
        broadcast use vstd::set::group_set_lemmas;

        let needed = before.credits@@.index(cell as nat).relevant_turns;
        lemma_listed_index(
            before.relevant_indices@[cell]@,
            before.made_turns@@,
            needed,
            before.turns@.len(),
        );
        assert forall|index: nat| #[trigger]
            self.made_turns@@.contains_key(index) implies self.turns@[index as int].is_known_of(
            self.made_turns@@.index(index),
            self.serial_turns@,
            self.kept_turns(),
        ) by {
            assert(before.turns@[index as int].is_known_of(
                before.made_turns@@.index(index),
                before.serial_turns@,
                before.kept_turns(),
            ));
        }
    }

    /// Takes the waiting task and its awaited changes out of the cell, so that a logical core can join its address spaces without the lock.
    fn begin_try(
        &mut self,
        cell: usize,
        place: &mut Option<LineTask<Memory, Tables, ProcessorState, Preempter>>,
        changes: &mut AwaitedChanges<AddressSpaceCapabilityOf<Memory, Tables>>,
    ) -> (token: Tracked<GhostPointsTo<nat, LineTask<Memory, Tables, ProcessorState, Preempter>>>)
        requires
            *old(place) is None,
            old(self).is_consistent(),
            old(self).waiting.is_listed(cell as int),
            old(self).waiting.place(cell as int).under is None,
            old(self).cells@[cell as int] is Some,
            forall|is_partial_at: PartialAddressSpaces<AddressSpaceCapabilityOf<Memory, Tables>>|
             #[trigger]
                old(changes).are_partial(is_partial_at),
        ensures
            final(self).is_consistent(),
            final(self).constant@ == old(self).constant@,
            *final(place) is Some,
            is_tried_task::<Memory, _, _, _>(old(self).constant@, token@, final(place)->0),
            token@.key() == cell,
            final(changes).are_partial(
                partial_address_spaces::<Memory, Tables>(
                    final(place)->0.kernel_task.memory_capabilities,
                ),
            ),
        no_unwind
    {
        let ghost before = *self;
        let ghost task = before.cells@[cell as int]->0;
        proof {
            assert(before.model().has_consistent_sizes());
            assert(before.waiting.is_list(before.waiting.place(cell as int).under));
            assert(before.model().cells[cell as int] == Some(task));
            assert(before.model().waits_in_cell(cell as int));
            assert(before.credits@@.contains_key(cell as nat));
        }
        core::mem::swap(&mut self.cells[cell], place);
        core::mem::swap(&mut self.changes[cell], changes);
        let tracked token;
        proof {
            token = self.tried_tasks.borrow_mut().insert(cell as nat, task);
        }
        match place {
            Some(task) => {
                proof {
                    let value = CellTurns { is_tried: true, ..before.credits@@.index(cell as nat) };
                    task.scheduling_parameters.cell.credit.borrow().agree(self.credits.borrow());
                    task.scheduling_parameters.cell.credit.borrow_mut().update(
                        self.credits.borrow_mut(),
                        value,
                    );
                }
            },
            None => {
                assert(false);
            },
        }
        proof {
            lemma_is_same_as_itself::<Memory, _>(task.kernel_task);
            lemma_turns_are_no_joins::<Memory, _, _>(task.kernel_task, task.kernel_task);
            assert(is_same_task_but_turns::<Memory, _, _, _>(task, task));
            before.model().lemma_model_with_try(cell as int, task, true, before.kept_turns());
            let expected = before.model().model_with_try(cell as int, task, true);
            assert(self.model().cells =~= expected.cells);
            assert(self.model().credits =~= expected.credits);
            assert(self.model() =~= expected);
            assert(self.has_consistent_tried_tasks());
            assert(self.has_consistent_changes()) by {
                assert forall|other: int|
                    0 <= other < self.cells@.len() && (
                    #[trigger] self.cells@[other]) is Some implies self.changes@[other].are_partial(
                    partial_address_spaces::<Memory, Tables>(
                        self.cells@[other]->0.kernel_task.memory_capabilities,
                    ),
                ) by {
                    assert(self.cells@[other] == before.cells@[other]);
                    assert(self.changes@[other] == before.changes@[other]);
                }
            }
            self.lemma_groups_stay(before);
        }
        Tracked(token)
    }

    /// Puts a task that a logical core took out for a moment back in its cell.
    #[allow(
        reviewable::proof_only_argument,
        reason = "what the task was when it was taken out is known only to proofs"
    )]
    fn end_try(
        &mut self,
        task: LineTask<Memory, Tables, ProcessorState, Preempter>,
        changes: AwaitedChanges<AddressSpaceCapabilityOf<Memory, Tables>>,
        Tracked(token): Tracked<
            GhostPointsTo<nat, LineTask<Memory, Tables, ProcessorState, Preempter>>,
        >,
    )
        requires
            old(self).is_consistent(),
            is_tried_task::<Memory, _, _, _>(old(self).constant@, token, task),
            changes.are_partial(
                partial_address_spaces::<Memory, Tables>(task.kernel_task.memory_capabilities),
            ),
        ensures
            final(self).is_consistent(),
            final(self).constant@ == old(self).constant@,
            token.key() < final(self).cells@.len(),
            final(self).cells@[token.key() as int] is Some,
            final(self).waiting.is_listed(token.key() as int),
            final(self).waiting.place(token.key() as int).under is None,
        no_unwind
    {
        let ghost before = *self;
        let mut task = task;
        let cell = task.scheduling_parameters.cell.index;
        let ghost taken = token.value();
        proof {
            token.agree(self.tried_tasks.borrow());
            assert(before.tried_tasks@@.contains_key(cell as nat));
            assert(before.model().has_consistent_sizes());
            assert(before.model().cells[cell as int] == Some(taken));
            assert(before.model().waits_in_cell(cell as int));
            task.scheduling_parameters.cell.credit.borrow().agree(self.credits.borrow());
            task.scheduling_parameters.cell.credit.borrow_mut().update(
                self.credits.borrow_mut(),
                CellTurns { is_tried: false, ..before.credits@@.index(cell as nat) },
            );
            self.tried_tasks.borrow_mut().delete_points_to(token);
        }
        let ghost returned = task;
        set_value(&mut self.cells[cell], Some(task));

        set_value(&mut self.changes[cell], changes);
        proof {
            assert(is_same_task_but_turns::<Memory, _, _, _>(taken, returned));
            before.model().lemma_model_with_try(cell as int, returned, false, before.kept_turns());
            let expected = before.model().model_with_try(cell as int, returned, false);
            assert(self.model().cells =~= expected.cells);
            assert(self.model().credits =~= expected.credits);
            assert(self.model() =~= expected);
            assert(self.has_consistent_tried_tasks());
            assert(self.has_consistent_changes()) by {
                assert forall|other: int|
                    0 <= other < self.cells@.len() && (
                    #[trigger] self.cells@[other]) is Some implies self.changes@[other].are_partial(
                    partial_address_spaces::<Memory, Tables>(
                        self.cells@[other]->0.kernel_task.memory_capabilities,
                    ),
                ) by {
                    if other != cell {
                        assert(self.cells@[other] == before.cells@[other]);
                        assert(self.changes@[other] == before.changes@[other]);
                    }
                }
            }
            assert(before.waiting.is_listed(cell as int));
            self.lemma_groups_stay(before);
        }
    }

    /// Shows that no task waits in an idle cell, for which nothing is executed.
    fn show_idle_cell_has_no_task(&self, cell: &mut LineCell)
        requires
            self.is_consistent(),
            is_idle_cell(self.constant@.credits, *old(cell)),
        ensures
            *final(cell) == *old(cell),
            old(cell).index < self.cells_made <= self.cells@.len(),
            self.cells@[old(cell).index as int] is None,
            self.model().cells[old(cell).index as int] is None,
            self.model().credits.contains_key(old(cell).index as nat),
            self.credits@@.index(old(cell).index as nat) == old(cell).credit@.value(),
        no_unwind
    {
        proof {
            assert(self.model().has_consistent_sizes());
            cell.credit.borrow().agree(self.credits.borrow());
            assert(self.model().credits.contains_key(cell.index as nat));
        }
        match &self.cells[cell.index] {
            Some(waiting) => {
                proof {
                    assert(self.model().waits_in_cell(cell.index as int));
                    cell.credit.borrow_mut().disjoint(
                        waiting.scheduling_parameters.cell.credit.borrow(),
                    );
                    assert(false);
                }
            },
            None => {
                assert(!self.tried_tasks@@.contains_key(cell.index as nat));
            },
        }
    }

    /// Makes the line one cell longer, or changes nothing when no memory is left for it.
    fn extend_line(&mut self) -> (added: Result<(), NewSchedulingParametersError>)
        requires
            old(self).is_consistent(),
            old(self).cells_made == old(self).cells@.len(),
        ensures
            final(self).is_consistent(),
            final(self).constant@ == old(self).constant@,
            added is Ok ==> final(self).cells_made < final(self).cells@.len(),
        no_unwind
    {
        let ghost before = *self;
        proof {
            assert(before.model().has_consistent_sizes());
        }
        // Every list has memory for one more before any gets longer, so all stay equally long.
        if try_reserve_vector(&mut self.cells, ONE_CELL).is_err() || try_reserve_vector(
            &mut self.keys,
            ONE_CELL,
        ).is_err() || try_reserve_vector(&mut self.tickets, ONE_CELL).is_err()
            || try_reserve_vector(&mut self.given_cells, ONE_CELL).is_err() || try_reserve_vector(
            &mut self.leased_turns,
            ONE_CELL,
        ).is_err() || try_reserve_vector(&mut self.given_index, ONE_CELL).is_err()
            || try_reserve_vector(&mut self.relevant_indices, ONE_CELL).is_err()
            || try_reserve_vector(&mut self.changes, ONE_CELL).is_err() || try_reserve_vector(
            &mut self.free_cells,
            ONE_CELL,
        ).is_err() || !self.waiting.add_cell() {
            proof {
                assert(self.model() =~= before.model());
                self.lemma_groups_stay(before);
            }
            return Err(NewSchedulingParametersError::OutOfMemory);
        }
        let length = self.cells.len();
        insert_within_capacity_vector(&mut self.cells, length, None);
        insert_within_capacity_vector(&mut self.keys, length, None);
        insert_within_capacity_vector(&mut self.tickets, length, u64::MIN);
        insert_within_capacity_vector(&mut self.given_cells, length, usize::MIN);
        insert_within_capacity_vector(&mut self.leased_turns, length, None);
        insert_within_capacity_vector(&mut self.given_index, length, usize::MIN);
        insert_within_capacity_vector(&mut self.relevant_indices, length, TurnIndices::for_none());
        insert_within_capacity_vector(&mut self.changes, length, AwaitedChanges::none());
        insert_within_capacity_vector(&mut self.free_cells, length, usize::MIN);
        self.may_need_a_turn = Ghost(before.may_need_a_turn@.push(false));
        self.cell_positions = Ghost(before.cell_positions@.push(0));
        self.given_tasks = Ghost(before.given_tasks@.push(None));
        self.given_positions = Ghost(before.given_positions@.push(0));
        let longer = self.cells.len();
        proof {
            assert(longer == length + 1);
            before.model().lemma_model_grown(usize::MIN, before.kept_turns());
            let expected = before.model().model_grown(usize::MIN);
            assert(self.model().cells =~= expected.cells);
            assert(self.model().given_cells =~= expected.given_cells);
            assert(self.model().given_index =~= expected.given_index);
            assert(self.model().may_need_a_turn =~= expected.may_need_a_turn);
            assert(self.model() =~= expected);
            assert forall|cell: int| 0 <= cell < length implies #[trigger] self.cells@[cell]
                == before.cells@[cell] && self.changes@[cell] == before.changes@[cell] by {}
            assert(self.leased_turns@ =~= before.leased_turns@.push(None));
            assert(self.free_cells@ =~= before.free_cells@.push(usize::MIN));
            assert forall|cell: int|
                0 <= cell < length implies #[trigger] self.relevant_indices@[cell]
                == before.relevant_indices@[cell] by {}
            assert(self.keys@ =~= before.keys@.push(None));
            self.lemma_groups_after_growth(before);
            self.lemma_leased_turns_stay(before);
        }
        Ok(())
    }

    /// Gives a caller a cell for a task that needs no access turn yet, or nothing when no memory is left.
    fn make_cell(&mut self) -> (made: Option<LineCell>)
        requires
            old(self).is_consistent(),
        ensures
            final(self).is_consistent(),
            final(self).constant@ == old(self).constant@,
            made matches Some(cell) ==> is_new_cell(old(self).constant@.credits, cell),
        no_unwind
    {
        proof {
            assert(self.model().has_consistent_sizes());
        }
        if self.free_count > usize::MIN {
            return Some(self.reuse_cell());
        }
        if self.cells_made == self.cells.len() && self.extend_line().is_err() {
            return None;
        }
        let ghost before = *self;
        let index = self.cells_made;
        proof {
            assert(before.model().has_consistent_sizes());
        }
        self.cells_made = index + 1;
        self.relevant_indices[index] = TurnIndices::for_none();
        self.idle_cells = Ghost(before.idle_cells@.insert(index as nat));
        let tracked credit = self.credits.borrow_mut().insert(
            index as nat,
            CellTurns {
                dequeued_position: None,
                owned_turns: Map::empty(),
                relevant_turns: Set::empty(),
                list_capacity: 0,
                is_tried: false,
            },
        );
        proof {
            before.model().lemma_model_with_cell_made(0);
            assert(self.model() =~= before.model().model_with_cell_made(0));
            assert(!before.model().credits.contains_key(index as nat));
            self.model().lemma_turns_after_relevant_turns_changed(
                before.model(),
                index as nat,
                before.kept_turns(),
            );
            assert forall|cell: int|
                0 <= cell < index implies #[trigger] self.relevant_indices@[cell]
                == before.relevant_indices@[cell] by {}
            assert(are_indices_of(
                self.relevant_indices@[index as int]@,
                self.made_turns@@,
                Set::empty(),
            ));
            self.lemma_groups_stay_without_cell(before, index as int);
            self.lemma_leased_turns_stay(before);
        }
        Some(LineCell { index, credit: Tracked(credit) })
    }

    /// Gives a caller a cell that another one gave back.
    fn reuse_cell(&mut self) -> (cell: LineCell)
        requires
            old(self).is_consistent(),
            0 < old(self).free_count,
        ensures
            final(self).is_consistent(),
            final(self).constant@ == old(self).constant@,
            is_new_cell(old(self).constant@.credits, cell),
        no_unwind
    {
        let left = self.free_count - 1;
        let index = self.free_cells[left];
        let ghost at_start = *self;
        self.free_count = left;
        let tracked credit;
        proof {
            assert(self.free_credits@.contains_key(index as nat));
            credit = self.free_credits.borrow_mut().tracked_remove(index as nat);
            assert forall|at: int| 0 <= at < left implies self.free_credits@.contains_key(
                #[trigger] self.free_cells@[at] as nat,
            ) by {
                assert(self.free_cells@[at] != self.free_cells@[left as int]);
            }
            assert(self.model() =~= at_start.model());
        }
        let mut cell = LineCell { index, credit: Tracked(credit) };
        self.show_idle_cell_has_no_task(&mut cell);
        let ghost before = *self;
        self.may_need_a_turn = Ghost(before.may_need_a_turn@.update(index as int, false));
        self.relevant_indices[index] = TurnIndices::for_none();
        proof {
            let none = Set::<AccessTurnLoc>::empty();
            assert(none.is_empty());
            assert(are_indices_of(self.relevant_indices@[index as int]@, self.made_turns@@, none));
            let value = CellTurns {
                relevant_turns: none,
                list_capacity: 0,
                ..cell.credit@.value()
            };
            cell.credit.borrow_mut().update(self.credits.borrow_mut(), value);
            before.model().lemma_model_with_relevant_turns(index as int, none, 0);
            let expected = before.model().model_with_relevant_turns(index as int, none, 0);
            assert(self.model().may_need_a_turn =~= expected.may_need_a_turn);
            assert(self.model().credits =~= expected.credits);
            assert(self.model() =~= expected);
            self.model().lemma_turns_after_relevant_turns_changed(
                before.model(),
                index as nat,
                before.kept_turns(),
            );
            self.lemma_groups_stay_without_cell(before, index as int);
            self.lemma_leased_turns_stay(before);
        }
        cell
    }

    /// Takes the cell of a task that ended back from its caller, and moves the changes that the task awaited to `changes`.
    fn take_back_cell(
        &mut self,
        cell: LineCell,
        changes: &mut AwaitedChanges<AddressSpaceCapabilityOf<Memory, Tables>>,
    )
        requires
            old(self).is_consistent(),
            is_idle_cell(old(self).constant@.credits, cell),
        ensures
            final(self).is_consistent(),
            final(self).constant@ == old(self).constant@,
        no_unwind
    {
        let mut cell = cell;
        self.show_idle_cell_has_no_task(&mut cell);
        let ghost before = *self;
        let index = cell.index;
        let count = self.free_count;
        proof {
            broadcast use vstd::set_lib::range_set_properties;

            let tracked mut credit = cell.credit.get();
            if self.free_credits@.contains_key(index as nat) {
                credit.disjoint(self.free_credits.borrow().tracked_borrow(index as nat));
                assert(false);
            }
            let taken = self.free_credits@.dom().insert(index as nat);
            let made = Set::<nat>::range(0, self.cells_made as nat);
            assert(taken.subset_of(made)) by {
                assert forall|cell: nat| taken.contains(cell) implies made.contains(cell) by {
                    if cell != index {
                        assert(self.free_credits@.contains_key(cell));
                    }
                }
            }
            vstd::set_lib::lemma_len_subset(taken, made);
            assert(count < self.free_cells@.len());
            self.free_credits.borrow_mut().tracked_insert(index as nat, credit);
        }
        core::mem::swap(&mut self.changes[index], changes);
        self.free_cells[count] = index;
        self.free_count = count + 1;
        proof {
            assert(self.model() =~= before.model());
            assert forall|at: int|
                0 <= at < self.free_count implies self.free_credits@.contains_key(
                #[trigger] self.free_cells@[at] as nat,
            ) by {
                if at < count {
                    assert(self.free_cells@[at] == before.free_cells@[at]);
                }
            }
            assert forall|first: int, second: int|
                0 <= first < second < self.free_count implies #[trigger] self.free_cells@[first]
                != #[trigger] self.free_cells@[second] by {
                assert(self.free_cells@[first] == before.free_cells@[first]);
                assert(before.free_credits@.contains_key(before.free_cells@[first] as nat));
                if second < count {
                    assert(self.free_cells@[second] == before.free_cells@[second]);
                }
            }
            self.lemma_groups_stay_without_cell(before, index as int);
            self.lemma_leased_turns_stay(before);
        }
    }

    /// Updates the line's list of the access turns that the task of an idle cell needs, as its scheduling parameters say.
    fn update_relevant_turns(&mut self, scheduling_parameters: &mut LineParameters)
        requires
            old(self).is_consistent(),
            old(scheduling_parameters).needed.is_to_be_given(),
            is_of_line(*old(scheduling_parameters), old(self).constant@),
            is_idle_cell(old(self).constant@.credits, old(scheduling_parameters).cell),
        ensures
            final(self).is_consistent(),
            final(self).constant@ == old(self).constant@,
            is_of_line(*final(scheduling_parameters), old(self).constant@),
            is_idle_cell(old(self).constant@.credits, final(scheduling_parameters).cell),
            final(scheduling_parameters).needed.turns()
                == final(scheduling_parameters).cell.credit@.value().relevant_turns,
            final(scheduling_parameters).needed.turns() == old(
                scheduling_parameters,
            ).needed.turns(),
            final(scheduling_parameters).cell.index == old(scheduling_parameters).cell.index,
            *final(scheduling_parameters) == (LineParameters {
                cell: final(scheduling_parameters).cell,
                needed: final(scheduling_parameters).needed,
                ..*old(scheduling_parameters)
            }),
        no_unwind
    {
        let index = scheduling_parameters.cell.index;
        self.show_idle_cell_has_no_task(&mut scheduling_parameters.cell);
        let ghost before = *self;
        let ghost needed = scheduling_parameters.needed.turns();
        proof {
            assert(before.model().has_consistent_sizes());
        }
        scheduling_parameters.needed.give_to_line(
            &mut self.relevant_indices[index],
            Tracked(self.made_turns.borrow()),
            Ghost(before.credits@@.index(index as nat).relevant_turns),
        );
        self.may_need_a_turn = Ghost(
            before.may_need_a_turn@.update(
                index as int,
                self.relevant_indices@[index as int]@.len() > 0,
            ),
        );
        proof {
            let ghost capacity = self.relevant_indices@[index as int].capacity();
            let value = CellTurns {
                relevant_turns: needed,
                list_capacity: capacity,
                ..scheduling_parameters.cell.credit@.value()
            };
            scheduling_parameters.cell.credit.borrow_mut().update(self.credits.borrow_mut(), value);
            let made_turns = self.made_turns@@;
            lemma_indices_have_turns(self.relevant_indices@[index as int]@, made_turns, needed);
            before.model().lemma_model_with_relevant_turns(index as int, needed, capacity);
            let expected = before.model().model_with_relevant_turns(index as int, needed, capacity);
            assert(self.model().may_need_a_turn =~= expected.may_need_a_turn);
            assert(self.model().credits =~= expected.credits);
            assert(self.model() =~= expected);
            self.model().lemma_turns_after_relevant_turns_changed(
                before.model(),
                index as nat,
                before.kept_turns(),
            );
            self.lemma_groups_stay_without_cell(before, index as int);
            self.lemma_leased_turns_stay(before);
        }
    }

    /// Makes a new access turn, keeps all of it for the scheduler's tasks, and returns its index, or nothing when no memory is left for its access ordering.
    fn make_turn(
        &mut self,
        log: &LineLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
        call_log: &mut LineCallLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
    ) -> (made: Option<(u64, Tracked<GhostPersistentPointsTo<nat, AccessTurnLoc>>)>)
        requires
            old(self).is_consistent(),
            is_call_log_of_line(*log, *old(call_log), *old(self)),
        ensures
            final(self).is_consistent(),
            final(self).constant@ == old(self).constant@,
            match made {
                Some((index, entry)) => {
                    &&& entry@.key() == index
                    &&& entry@.id() == old(self).constant@.made_turns
                    &&& is_event_added(
                        *final(call_log),
                        *old(call_log),
                        SchedulerEvent::ParallelAccessTurnCreated { turn: entry@.value() },
                    )
                },
                None => *final(call_log) == *old(call_log),
            },
        no_unwind
    {
        let ghost before = *self;
        if try_reserve_vector(&mut self.turns, ONE_TURN).is_err() {
            proof {
                assert(self.model() =~= before.model());
                self.lemma_groups_stay(before);
            }
            return None;
        }
        let tracked credit = vstd::invariant::create_open_invariant_credit();
        let index = self.turns.len();
        insert_within_capacity_vector(
            &mut self.turns,
            index,
            MadeTurn { is_serial: false, is_given_whole: false, awaits_parts: false },
        );
        let count = self.turns.len();
        let tracked entry;
        proof {
            broadcast use vstd::set::group_set_lemmas;

            let made_before = before.made_turns@@;
            let all = made_before.values();
            let tracked token = new_turn_that_is_none_of(all);
            let turn = AccessTurnLoc(token.id());
            assert(!made_before.contains_key(index as nat));
            entry = self.made_turns.borrow_mut().insert(index as nat, turn).persist();
            assert(!made_before.values().contains(turn));
            lemma_values_with_made_turn(made_before, index as nat, turn);
            assert(self.turns@ =~= before.turns@.push(
                MadeTurn { is_serial: false, is_given_whole: false, awaits_parts: false },
            ));
            assert(count == self.turns@.len());
            assert(are_indexed(self.made_turns@@, self.turns@.len())) by {
                assert forall|other: nat| #[trigger]
                    made_before.contains_key(other) implies made_before.index(other) != turn by {
                    if made_before.index(other) == turn {
                        assert(made_before.values().contains(turn));
                    }
                }
            }
            assert forall|cell: int| 0 <= cell < self.cells_made implies {
                &&& are_indices_of(
                    (#[trigger] self.relevant_indices@[cell])@,
                    self.made_turns@@,
                    self.credits@@.index(cell as nat).relevant_turns,
                )
                &&& self.relevant_indices@[cell].is_well_formed()
                &&& self.relevant_indices@[cell].capacity() == self.credits@@.index(
                    cell as nat,
                ).list_capacity
            } by {
                assert(self.relevant_indices@[cell] == before.relevant_indices@[cell]);
                lemma_indices_stay(
                    self.relevant_indices@[cell]@,
                    made_before,
                    self.credits@@.index(cell as nat).relevant_turns,
                    index as nat,
                    turn,
                );
            }
            before.model().lemma_turns_after_turn_made(turn, before.kept_turns());
            let event = SchedulerEvent::ParallelAccessTurnCreated { turn };
            let with_turn = LineModel {
                made_turns: before.model().made_turns.insert(turn),
                ..before.model()
            };
            let expected = before.model().model_with_event(event);
            before.model().lemma_made_turn_is_possible(turn);
            before.model().lemma_model_with_event(event);
            expected.lemma_turns_stay(with_turn, before.kept_turns().insert(turn, 1real));
            vstd::invariant::open_atomic_invariant_in_proof!(credit => log.invariant.borrow() => state => {
                state.line_copy.agree(self.log.borrow());
                call_log.add_event(&mut state.share, state.log, event);
                state.log = state.log.push(event);
                state.line_copy.update(self.log.borrow_mut(), state.log);
            });
            self.kept_turns.borrow_mut().tracked_insert(turn, token);
            assert(self.kept_turns() =~= before.kept_turns().insert(turn, 1real));
            assert(self.model().made_turns =~= expected.made_turns);
            assert(self.model() =~= expected);
            assert(!before.serial_turns@.contains(turn)) by {
                assert(before.model().has_consistent_access_orderings());
            }
            assert forall|made: nat| #[trigger]
                self.made_turns@@.contains_key(made) implies self.turns@[made as int].is_known_of(
                self.made_turns@@.index(made),
                self.serial_turns@,
                self.kept_turns(),
            ) by {
                if made != index {
                    assert(made_before.contains_key(made));
                    assert(made_before.values().contains(made_before.index(made)));
                    assert(before.turns@[made as int].is_known_of(
                        made_before.index(made),
                        before.serial_turns@,
                        before.kept_turns(),
                    ));
                }
            }
            self.lemma_groups_stay(before);
        }
        Some((index as u64, Tracked(entry)))
    }

    /// Moves each group that waits under a given task with the access turn back into the line.
    fn release_groups_of_turn(&mut self, turn: u64)
        requires
            old(self).is_consistent(),
        ensures
            final(self).is_consistent(),
            *final(self) == (Line { waiting: final(self).waiting, ..*old(self) }),
            forall|entry: int| #[trigger]
                final(self).is_entry(entry) && final(self).needs_turn(
                    final(self).given_cells@[entry] as int,
                    turn,
                ) ==> final(self).waiting.list(Some(final(self).given_cells@[entry] as int)).len()
                    == 0,
        no_unwind
    {
        let mut entry: usize = usize::MIN;
        while entry < self.given_count
            invariant
                self.is_consistent(),
                *self == (Line { waiting: self.waiting, ..*old(self) }),
                forall|earlier: int| #[trigger]
                    self.is_entry(earlier) && earlier < entry && self.needs_turn(
                        self.given_cells@[earlier] as int,
                        turn,
                    ) ==> self.waiting.list(Some(self.given_cells@[earlier] as int)).len() == 0,
            decreases self.given_count - entry,
        {
            let ghost before = *self;
            proof {
                assert(before.model().has_consistent_sizes());
                assert(before.model().has_consistent_given_tasks());
                assert(before.model().is_given_in_entry(entry as int));
            }
            if self.has_turn(entry, turn) {
                let above = self.given_cells[entry];
                self.release_groups(above);
                proof {
                    assert forall|earlier: int| #[trigger]
                        self.is_entry(earlier) && earlier < entry && self.needs_turn(
                            self.given_cells@[earlier] as int,
                            turn,
                        ) implies self.waiting.list(Some(self.given_cells@[earlier] as int)).len()
                        == 0 by {
                        assert(before.is_entry(earlier));
                        assert(before.model().is_given_in_entry(earlier));
                    }
                }
            }
            entry += 1;
        }
    }

    /// Sets the access ordering of the access turn with the index, and returns whether a task may be runnable now that was not.
    #[allow(reviewable::proof_only_argument, reason = "which access turn has the index is known only to proofs")]
    #[verifier::spinoff_prover]
    fn set_turn_access_ordering(
        &mut self,
        log: &LineLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
        call_log: &mut LineCallLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
        index: u64,
        access_ordering: AccessOrdering,
        turn: Ghost<AccessTurnLoc>,
    ) -> (is_one_released: bool)
        requires
            old(self).is_consistent(),
            is_call_log_of_line(*log, *old(call_log), *old(self)),
            old(self).made_turns@@.contains_key(index as nat),
            old(self).made_turns@@.index(index as nat) == turn@,
        ensures
            final(self).is_consistent(),
            final(self).constant@ == old(self).constant@,
            is_event_added(
                *final(call_log),
                *old(call_log),
                SchedulerEvent::AccessOrderingSet { turn: turn@, access_ordering },
            ),
        no_unwind
    {
        let is_serial = match access_ordering {
            AccessOrdering::Serial => true,
            AccessOrdering::Parallel => false,
        };
        let known = self.turns[index as usize];
        // A given task with a part of the turn keeps others waiting only while the turn is serial.
        let is_one_released = !is_serial && known.awaits_parts;
        if is_one_released {
            self.release_groups_of_turn(index);
        }
        let ghost before = *self;
        let awaits_parts = is_serial && !known.is_given_whole && self.check_given_besides(
            index,
            None,
        );
        let ghost event = SchedulerEvent::<
            LineTask<Memory, Tables, ProcessorState, Preempter>,
        >::AccessOrderingSet { turn: turn@, access_ordering };
        self.turns[index as usize] = MadeTurn { is_serial, awaits_parts, ..known };
        self.serial_turns = Ghost(serial_turns_after(before.serial_turns@, event));
        let tracked credit = vstd::invariant::create_open_invariant_credit();
        proof {
            broadcast use vstd::set::group_set_lemmas;

            let turn = turn@;
            assert(before.model().made_turns.contains(turn));
            before.model().lemma_set_access_ordering_is_possible(turn, access_ordering);
            before.model().lemma_model_with_event(event);
            vstd::invariant::open_atomic_invariant_in_proof!(credit => log.invariant.borrow() => state => {
                state.line_copy.agree(self.log.borrow());
                call_log.add_event(&mut state.share, state.log, event);
                state.log = state.log.push(event);
                state.line_copy.update(self.log.borrow_mut(), state.log);
            });
            assert(self.model() =~= before.model().model_with_event(event));
            self.model().lemma_turns_stay(before.model(), before.kept_turns());
            before.lemma_turn_is_listed(index);
            before.model().lemma_whole_turn_is_kept(turn, before.kept_turns());
            assert(before.is_given_besides(index, None) == !(forall|entry: int|
                0 <= entry < before.model().given_count ==> !(
                #[trigger] before.model().relevant_in_entry(entry)).contains(turn))) by {
                if before.is_given_besides(index, None) {
                    let entry = choose|entry: int| #[trigger]
                        before.is_entry(entry) && Some(before.given_cells@[entry]) != None::<usize>
                            && before.needs_turn(before.given_cells@[entry] as int, index);
                    assert(before.model().relevant_in_entry(entry).contains(turn));
                } else {
                    assert forall|entry: int| 0 <= entry < before.model().given_count implies !(
                    #[trigger] before.model().relevant_in_entry(entry)).contains(turn) by {
                        assert(before.is_entry(entry));
                    }
                }
            }
            assert forall|made: nat| #[trigger]
                self.made_turns@@.contains_key(made) implies self.turns@[made as int].is_known_of(
                self.made_turns@@.index(made),
                self.serial_turns@,
                self.kept_turns(),
            ) by {
                assert(before.made_turns@@.contains_key(made));
                assert(before.made_turns@@.contains_key(index as nat));
                assert(before.turns@[made as int].is_known_of(
                    before.made_turns@@.index(made),
                    before.serial_turns@,
                    before.kept_turns(),
                ));
            }
            assert(before.model().has_consistent_given_tasks());
            assert forall|other: int, needed: u64| #[trigger]
                before.is_keeper(other, needed) && before.waiting.list(Some(other)).len()
                    > 0 implies self.is_keeper(other, needed) by {
                assert(before.is_entry(before.given_index@[other] as int));
            }
            self.lemma_groups_stay(before);
        }
        is_one_released
    }
}

/// Waits for a lock that the thread itself has, which is all that is left once a logical core has walked along the line 2^64 times for one run.
fn wait_for_ever() -> !
    no_unwind
{
    let lock: SpinLock<(), AnyValue> = SpinLock::new((), Ghost(AnyValue));
    let mut first = lock.lock();
    let second = lock.lock();
    proof {
        lock.lemma_one_thread_has_the_lock(&mut first, &second);
    }
    loop
        invariant
            false,
        decreases 0int,
    {
    }
}

/// The parts of one scheduler that the values of all its callers share.
struct SharedLine<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory> + Send,
    ProcessorState: Send,
    Preempter: Send,
> where MemoryWriterOf<Memory>: Send, AddressSpaceCapabilityOf<Memory, Tables>: Send {
    line: SpinLock<Line<Memory, Tables, ProcessorState, Preempter>, LineConstant>,
    log: LineLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
    waiting_cores: Arc<WaitingCores>,
    /// Hints that no logical core has a task out for a moment that another one waits for.
    is_task_back: SharedFlag,
    identity_token: Tracked<SchedulerIdentityToken>,
    no_turn: Tracked<GhostPersistentSubmap<nat, AccessTurnLoc>>,
    time_slice_nanoseconds: u64,
}

/// The shared parts of one scheduler, with the call log of one of its callers.
struct LineCaller<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory> + Send,
    ProcessorState: Send,
    Preempter: Send,
> where MemoryWriterOf<Memory>: Send, AddressSpaceCapabilityOf<Memory, Tables>: Send {
    shared: Arc<SharedLine<Memory, Tables, ProcessorState, Preempter>>,
    call_log: LineCallLog<LineTask<Memory, Tables, ProcessorState, Preempter>>,
}

impl<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory> + Send,
    ProcessorState: Send,
    Preempter: Send,
> LineCaller<Memory, Tables, ProcessorState, Preempter> where
    MemoryWriterOf<Memory>: Send,
    AddressSpaceCapabilityOf<Memory, Tables>: Send,
 {
    #[verifier::type_invariant]
    spec fn is_well_formed(&self) -> bool {
        let constant = self.shared.constant();
        &&& self.call_log.constant() == constant.log()
        &&& self.call_log.identity() == SchedulerLoc(constant.scheduler)
    }
}

impl<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory> + Send,
    ProcessorState: Send,
    Preempter: Send,
> SharedLine<Memory, Tables, ProcessorState, Preempter> where
    MemoryWriterOf<Memory>: Send,
    AddressSpaceCapabilityOf<Memory, Tables>: Send,
 {
    spec fn constant(&self) -> LineConstant {
        self.line.statement()
    }

    #[verifier::type_invariant]
    spec fn is_well_formed(&self) -> bool {
        let constant = self.constant();
        &&& self.log.invariant@.namespace() == InvariantNamespace::SchedulerLog as int
        &&& self.log.invariant@.constant() == constant.log()
        &&& self.identity_token@.loc() == constant.scheduler
        &&& self.identity_token@.value()@ == constant.log()
        &&& self.no_turn@.id() == constant.made_turns
    }

    /// Shows that scheduling parameters of this scheduler have a cell of its line.
    proof fn lemma_parameters_are_of_line(
        tracked &self,
        tracked scheduling_parameters: &LineParameters,
    )
        requires
            scheduling_parameters.state().scheduler == SchedulerLoc(self.constant().scheduler),
        ensures
            is_bound(*scheduling_parameters) ==> is_of_line(
                *scheduling_parameters,
                self.constant(),
            ),
    {
        use_type_invariant(self);
        vstd::resource::agree::lemma_agree(
            scheduling_parameters.identity_token.borrow(),
            self.identity_token.borrow(),
        );
    }

    /// Waits a little for a task that another logical core has out for a moment.
    fn await_task(&self)
        no_unwind
    {
        let mut looks_left = MOST_LOOKS_FOR_A_TASK;
        while looks_left > u32::MIN && !self.is_task_back.load()
            decreases looks_left,
        {
            looks_left = looks_left - 1;
        }
    }

    /// Wakes the logical cores that a step called while it had the lock, and those that await access turns when one may be free now.
    fn wake_cores(&self, is_one_called: bool, may_have_turns: bool)
        no_unwind
    {
        if is_one_called {
            self.waiting_cores.wake_cores_that_are_called();
        }
        if may_have_turns {
            self.waiting_cores.wake_cores_that_await_turns();
        }
    }

    /// Locks the line, and hints whether a task in it is runnable on the logical core.
    fn look_for_task(&self, core_index: u64) -> Look
        no_unwind
    {
        let mut guard = self.line.lock();
        let line = self.line.value_mut(&mut guard);
        let look = line.look_for_task(core_index);
        self.line.unlock(guard);
        look
    }
}

impl<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
> Line<Memory, Tables, ProcessorState, Preempter> {
    /// Shows that no logical core has taken a task out that is in its cell.
    proof fn lemma_waiting_task_is_not_tried(self, cell: int)
        requires
            self.has_consistent_tried_tasks(),
            0 <= cell < self.cells@.len(),
            self.cells@[cell] is Some,
        ensures
            !self.tried_tasks@@.contains_key(cell as nat),
    {
    }

    /// Shows that what the line says of free cells, tried tasks and awaited changes stays true once the task of the cell has left it.
    proof fn lemma_waiting_tasks_after_dequeue(self, before: Self, cell: int)
        requires
            before.has_consistent_free_cells(),
            before.has_consistent_tried_tasks(),
            before.has_consistent_changes(),
            self.cells@.len() == before.cells@.len(),
            0 <= cell < before.cells@.len(),
            before.cells@[cell] is Some,
            self.cells@[cell] is None,
            forall|other: int|
                0 <= other < before.cells@.len() && other != cell ==> #[trigger] self.cells@[other]
                    == before.cells@[other],
            self.cells_made == before.cells_made,
            self.free_cells@ == before.free_cells@,
            self.free_count == before.free_count,
            self.free_credits@ == before.free_credits@,
            self.constant@ == before.constant@,
            self.changes@ == before.changes@,
            self.tried_tasks@ == before.tried_tasks@,
            forall|other: nat|
                #![trigger self.credits@@.contains_key(other)]
                #![trigger self.credits@@.index(other)]
                self.credits@@.contains_key(other) == before.credits@@.contains_key(other)
                    && self.credits@@.index(other).is_tried == before.credits@@.index(
                    other,
                ).is_tried,
        ensures
            self.has_consistent_free_cells(),
            self.has_consistent_tried_tasks(),
            self.has_consistent_changes(),
    {
        assert forall|other: nat| #[trigger] self.tried_tasks@@.contains_key(other) implies other
            < self.cells@.len() && self.cells@[other as int] is None by {
            assert(before.cells@[other as int] is None);
        }
        assert forall|other: nat| #[trigger]
            self.credits@@.contains_key(other) implies self.credits@@.index(other).is_tried
            == self.tried_tasks@@.contains_key(other) by {
            assert(before.credits@@.contains_key(other));
        }
    }
}

/// Shows that the scheduling parameters of a task that has exactly the access turns that they say are bound to their cell.
proof fn show_parameters_are_bound<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
>(tracked task: &mut LineTask<Memory, Tables, ProcessorState, Preempter>)
    requires
        has_every_leased_turn(
            old(task).scheduling_parameters.state().turn_lease,
            old(task).kernel_task.memory_writer,
        ),
    ensures
        *final(task) == *old(task),
        is_bound(old(task).scheduling_parameters),
{
    if !is_bound(task.scheduling_parameters) {
        // Parameters with another scheduler's cell say that a task with less than nothing of a turn is given, and no memory writer has that.
        let had = task.kernel_task.memory_writer.writer_state().owned_turns;
        let turn = no_such_fraction().dom().choose();
        assert(no_such_fraction().dom().contains(arbitrary::<AccessTurnLoc>()));
        assert(no_such_fraction().contains_key(turn));
        assert(had.contains_key(turn) && had.index(turn) == -1real);
        let tracked token = task.kernel_task.memory_writer.give_turn(turn, -1real);
        token.bounded();
        assert(false);
    }
}

/// Whether two maps have the same keys.
spec fn has_same_keys<Key, Value>(after: Map<Key, Value>, before: Map<Key, Value>) -> bool {
    forall|key: Key|
        #![trigger after.contains_key(key)]
        #![trigger before.contains_key(key)]
        after.contains_key(key) == before.contains_key(key)
}

/// Shows that a logical core whose copies are of the same address spaces left none.
proof fn lemma_same_keys_are_kept<Key, Value>(after: Map<Key, Value>, before: Map<Key, Value>)
    ensures
        has_same_keys(after, before) ==> crate::join::keeps_joined_address_spaces(after, before),
        has_same_keys(before, before),
{
}

/// Shows that a table has a fractionally owned address space to join for one logical core when it has for one with copies of the same address spaces.
proof fn lemma_partial_with_same_keys<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
>(
    table: Tables,
    after: wcontainers_logical_core::TranslationLookasideBuffer<Memory, Tables>,
    before: wcontainers_logical_core::TranslationLookasideBuffer<Memory, Tables>,
)
    requires
        has_same_keys(after, before),
        has_fractionally_owned_address_space_to_join::<Memory, Tables>(table, before),
    ensures
        has_fractionally_owned_address_space_to_join::<Memory, Tables>(table, after),
{
    let start = choose|start: u64|
        {
            let own = table.configs().index(start);
            &&& #[trigger] table.state().contains_key(start)
            &&& !before.contains_key(table.state().index(start))
            &&& own.fraction + table.unowned_fraction(own.identity) < 1real
        };
    assert(table.state().contains_key(start));
    assert(!after.contains_key(table.state().index(start)));
}

/// Shows that a task has a fractionally owned address space to join when its table owns one fractionally that the logical core lacks.
proof fn lemma_partial_address_space_to_join<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
>(
    table: Tables,
    capability: AddressSpaceCapabilityOf<Memory, Tables>,
    copies: wcontainers_logical_core::TranslationLookasideBuffer<Memory, Tables>,
)
    requires
        !copies.contains_key(capability),
        exists|start: u64| #[trigger]
            partial_address_spaces::<Memory, Tables>(table)(start, capability),
    ensures
        has_fractionally_owned_address_space_to_join::<Memory, Tables>(table, copies),
{
    reveal(is_fractionally_owned_at);
    let start = choose|start: u64| #[trigger]
        partial_address_spaces::<Memory, Tables>(table)(start, capability);
    assert(table.state().contains_key(start));
}

/// Shows that a task as it was scheduled has a fractionally owned address space to join when it has one after joins.
proof fn lemma_partial_before_joins<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
>(
    after: Tables,
    before: Tables,
    copies: wcontainers_logical_core::TranslationLookasideBuffer<Memory, Tables>,
)
    requires
        is_after_joining_address_spaces::<Memory, Tables>(after, before),
        has_fractionally_owned_address_space_to_join::<Memory, Tables>(after, copies),
    ensures
        has_fractionally_owned_address_space_to_join::<Memory, Tables>(before, copies),
{
    before.lemma_always_true();
    let start = choose|start: u64|
        {
            let own = after.configs().index(start);
            &&& #[trigger] after.state().contains_key(start)
            &&& !copies.contains_key(after.state().index(start))
            &&& own.fraction + after.unowned_fraction(own.identity) < 1real
        };
    assert(before.state().contains_key(start));
    assert(before.configs().dom().contains(start));
    assert(before.configs().contains_key(start));
}

impl<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
> Line<Memory, Tables, ProcessorState, Preempter> {
    /// Shows that the line is consistent after a step that changed only the awaited changes of one cell.
    proof fn lemma_changes_stay_consistent(self, before: Self, cell: int)
        requires
            before.is_consistent(),
            0 <= cell < before.cells@.len(),
            before.cells@[cell] is Some,
            self == (Line { changes: self.changes, ..before }),
            self.changes@.len() == before.changes@.len(),
            forall|other: int|
                0 <= other < before.changes@.len() && other != cell
                    ==> #[trigger] self.changes@[other] == before.changes@[other],
            self.changes@[cell].are_partial(
                partial_address_spaces::<Memory, Tables>(
                    before.cells@[cell]->0.kernel_task.memory_capabilities,
                ),
            ),
            forall|capability: AddressSpaceCapabilityOf<Memory, Tables>|
                before.changes@[cell].has_partial(capability)
                    ==> #[trigger] self.changes@[cell].has_partial(capability),
        ensures
            self.is_consistent(),
            self.model() == before.model(),
    {
        assert(self.model() =~= before.model());
        self.lemma_groups_stay(before);
        assert(self.kept_turns() == before.kept_turns());
        assert(self.has_consistent_changes()) by {
            assert forall|other: int|
                0 <= other < self.cells@.len() && (
                #[trigger] self.cells@[other]) is Some implies self.changes@[other].are_partial(
                partial_address_spaces::<Memory, Tables>(
                    self.cells@[other]->0.kernel_task.memory_capabilities,
                ),
            ) by {
                assert(before.cells@[other] is Some);
                if other != cell {
                    assert(self.changes@[other] == before.changes@[other]);
                }
            }
        }
    }
}

/// Joins the logical core to the address spaces of a task, or awaits the end of the change that refuses one and returns true.
#[allow(
    reviewable::proof_only_argument,
    reason = "what the task was when it was taken out is known only to proofs"
)]
fn join_or_await_end<
    Machine: wcontainers_machine::Machine<Tables>,
    Tables: MemoryCapabilityTable<Machine::Memory>,
    Runner: wcontainers_kernel_core::TaskRunner<Machine::Memory, Tables, CoreOf<Machine, Tables>>,
    ProcessorState,
    Preempter,
>(
    task_runner: &mut Runner,
    task: &mut LineTask<Machine::Memory, Tables, ProcessorState, Preempter>,
    changes: &mut AwaitedChanges<AddressSpaceCapabilityOf<Machine::Memory, Tables>>,
    waiting_cores: &Arc<WaitingCores>,
    Ghost(constant): Ghost<LineConstant>,
    Tracked(token): Tracked<
        &GhostPointsTo<nat, LineTask<Machine::Memory, Tables, ProcessorState, Preempter>>,
    >,
) -> (refused: bool)
    requires
        old(task_runner).logical_core().machine() == constant.machine,
        is_tried_task::<Machine::Memory, _, _, _>(constant, *token, *old(task)),
        old(changes).are_partial(
            partial_address_spaces::<Machine::Memory, Tables>(
                old(task).kernel_task.memory_capabilities,
            ),
        ),
    ensures
        crate::join::is_same_runner::<Machine, Tables, Runner>(
            *final(task_runner),
            *old(task_runner),
        ),
        crate::join::keeps_joined_address_spaces(
            final(task_runner).logical_core().translation_lookaside_buffer(),
            old(task_runner).logical_core().translation_lookaside_buffer(),
        ),
        is_tried_task::<Machine::Memory, _, _, _>(constant, *token, *final(task)),
        final(changes).are_partial(
            partial_address_spaces::<Machine::Memory, Tables>(
                final(task).kernel_task.memory_capabilities,
            ),
        ),
    no_unwind
{
    let ghost before = task.kernel_task;
    proof {
        reveal(can_run);
        reveal(is_same_but_joins_and_turns);
    }
    let refused = join_address_spaces::<Machine, Tables, _>(
        task_runner,
        &mut task.kernel_task.memory_capabilities,
    );
    proof {
        let after = task.kernel_task;
        lemma_same_but_joins_and_turns::<Machine::Memory, _, _>(
            after,
            before,
            token.value().kernel_task,
        );
        lemma_partial_after_joins::<Machine::Memory, _, _>(after, before);
        lemma_partial_changes_after_joins::<Machine::Memory, Tables>(
            *changes,
            after.memory_capabilities,
            before.memory_capabilities,
        );
    }
    let start = match refused {
        Some(start) => start,
        None => return false,
    };
    {
        proof {
            reveal(is_fractionally_owned_at);
            task.kernel_task.memory_capabilities.lemma_always_true();
            assert(task.kernel_task.memory_capabilities.configs().dom().contains(start));
        }
        changes.await_end_of_change::<Machine::Memory, Tables>(
            &task.kernel_task.memory_capabilities,
            start,
            waiting_cores,
            Ghost(
                partial_address_spaces::<Machine::Memory, Tables>(
                    task.kernel_task.memory_capabilities,
                ),
            ),
        );
    }
    true
}

/// Shows that awaited changes stay of fractionally owned address spaces of a table when logical cores join address spaces of it.
proof fn lemma_partial_changes_after_joins<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
>(changes: AwaitedChanges<AddressSpaceCapabilityOf<Memory, Tables>>, after: Tables, before: Tables)
    requires
        changes.are_partial(partial_address_spaces::<Memory, Tables>(before)),
        forall|start: u64, capability: AddressSpaceCapabilityOf<Memory, Tables>| #[trigger]
            is_fractionally_owned_at::<Memory, Tables>(after, start, capability)
                == is_fractionally_owned_at::<Memory, Tables>(before, start, capability),
    ensures
        changes.are_partial(partial_address_spaces::<Memory, Tables>(after)),
{
    assert(partial_address_spaces::<Memory, Tables>(after) =~= partial_address_spaces::<
        Memory,
        Tables,
    >(before));
}

/// Whether the logical core has joined the address spaces of the dequeued task, or dequeued none and cannot be sure to join any skipped one.
spec fn is_answer_to_core<
    Machine: wcontainers_machine::Machine<Tables>,
    Tables: MemoryCapabilityTable<Machine::Memory>,
    Runner: wcontainers_kernel_core::TaskRunner<Machine::Memory, Tables, CoreOf<Machine, Tables>>,
    ProcessorState,
    Preempter,
>(
    constant: LineConstant,
    last: LoggedEvent<LineTask<Machine::Memory, Tables, ProcessorState, Preempter>>,
    task_runner: Runner,
    dequeued: Dequeue<LineTask<Machine::Memory, Tables, ProcessorState, Preempter>>,
    place: Option<LineTask<Machine::Memory, Tables, ProcessorState, Preempter>>,
) -> bool {
    let core = task_runner.logical_core();
    match place {
        Some(task) => {
            let table = task.kernel_task.memory_capabilities;
            &&& last == (LoggedEvent {
                global_position: dequeued.dequeued_position@,
                event: SchedulerEvent::Dequeued {
                    enqueued_position: dequeued.enqueued_position@,
                    task: dequeued.scheduled@,
                    core_index: core.index(),
                    serial_turns: dequeued.serial_turns@,
                },
            })
            &&& is_task_of_dequeue::<Machine::Memory, _, _, _>(
                constant,
                dequeued,
                task,
                core.index(),
            )
            &&& core.memory_capabilities() == table
            &&& wcontainers_logical_core::has_joined_every_address_space(
                core.translation_lookaside_buffer(),
                table,
            )
        },
        None => {
            let skipped_tasks = last.event->NothingDequeued_skipped_tasks;
            &&& last.event == (SchedulerEvent::NothingDequeued {
                core_index: core.index(),
                skipped_tasks,
            })
            &&& forall|task: SchedulableTask<_, _, _>| #[trigger]
                skipped_tasks.contains(task) ==> has_fractionally_owned_address_space_to_join::<
                    Machine::Memory,
                    Tables,
                >(task.kernel_task.memory_capabilities, core.translation_lookaside_buffer())
        },
    }
}

/// Dequeues a task for the logical core once the core has joined its address spaces, or none when it can be sure of no task.
///
/// Before it unlocks the line for good, it calls the waiting logical cores that the enqueued task concerns.
fn dequeue_and_join<
    Machine: wcontainers_machine::Machine<Tables>,
    Tables: MemoryCapabilityTable<Machine::Memory> + Send,
    Runner: wcontainers_kernel_core::TaskRunner<Machine::Memory, Tables, CoreOf<Machine, Tables>>,
    ProcessorState: Send,
    Preempter: Send,
>(
    shared: &SharedLine<Machine::Memory, Tables, ProcessorState, Preempter>,
    guard: SpinLockGuard<Line<Machine::Memory, Tables, ProcessorState, Preempter>>,
    enqueued: Option<EnqueuedTask>,
    call_log: &mut LineCallLog<LineTask<Machine::Memory, Tables, ProcessorState, Preempter>>,
    task_runner: &mut Runner,
    place: &mut Option<LineTask<Machine::Memory, Tables, ProcessorState, Preempter>>,
) -> (dequeued: Dequeue<LineTask<Machine::Memory, Tables, ProcessorState, Preempter>>) where
    MemoryWriterOf<Machine::Memory>: Send,
    AddressSpaceCapabilityOf<Machine::Memory, Tables>: Send,

    requires
        *old(place) is None,
        shared.line.is_guard_of(guard),
        shared.constant().predicate(guard.value()),
        old(call_log).constant() == shared.constant().log(),
        old(task_runner).logical_core().machine() == shared.constant().machine,
    ensures
        crate::join::is_same_runner::<Machine, Tables, Runner>(
            *final(task_runner),
            *old(task_runner),
        ),
        final(call_log).constant() == old(call_log).constant(),
        crate::join::keeps_joined_address_spaces(
            final(task_runner).logical_core().translation_lookaside_buffer(),
            old(task_runner).logical_core().translation_lookaside_buffer(),
        ),
        is_event_added(*final(call_log), *old(call_log), final(call_log).events().last().event),
        is_answer_to_core::<Machine, _, _, _, _>(
            shared.constant(),
            final(call_log).events().last(),
            *final(task_runner),
            dequeued,
            *final(place),
        ),
    no_unwind
{
    proof {
        use_type_invariant(shared);
    }
    let core_index = task_runner.core_index();
    let ghost constant = shared.constant();
    // First no task is looked at that the core was refused, and only when there is no other one is each of them.
    let mut trusts_hints = true;
    // The cell of a task that the core was refused just now, after which the walk goes on.
    let mut after: Option<usize> = None;
    let mut tries_left = u64::MAX;
    // Whether a sleeping logical core has to look at a task that a walk along the line finds only from now on.
    let mut is_one_called = false;
    let mut guard = guard;
    loop
        invariant
            shared.is_well_formed(),
            constant == shared.constant(),
            *place is None,
            *call_log == *old(call_log),
            call_log.constant() == constant.log(),
            core_index as CoreIndex == old(task_runner).logical_core().index(),
            old(task_runner).logical_core().machine() == constant.machine,
            crate::join::is_same_runner::<Machine, Tables, Runner>(*task_runner, *old(task_runner)),
            crate::join::keeps_joined_address_spaces(
                task_runner.logical_core().translation_lookaside_buffer(),
                old(task_runner).logical_core().translation_lookaside_buffer(),
            ),
            shared.line.is_guard_of(guard),
            constant.predicate(guard.value()),
            after matches Some(cell) ==> guard.value().has_cell_in_line(cell),
        decreases tries_left,
    {
        // The dequeue is added to the log while this thread has the lock, with the task's leaving the line and its access turns.
        let line = shared.line.value_mut(&mut guard);
        let found = find_task::<Machine, _, _, _, _>(
            line,
            task_runner,
            core_index,
            trusts_hints,
            after,
            &shared.waiting_cores,
            &mut is_one_called,
        );
        match found {
            Found::Ready { cell, previous } => {
                let ghost kept = line.cells@[cell as int]->0;
                let dequeued = line.dequeue_first_of_group(
                    &shared.log,
                    call_log,
                    cell,
                    previous,
                    core_index,
                    place,
                    &shared.waiting_cores,
                    &mut is_one_called,
                );
                let may_have_turns = match &enqueued {
                    Some(enqueued) => line.call_cores_after_enqueue(
                        enqueued,
                        Some(cell),
                        &shared.waiting_cores,
                        &mut is_one_called,
                    ),
                    None => false,
                };
                shared.line.unlock(guard);
                shared.wake_cores(is_one_called, may_have_turns);
                proof {
                    reveal(is_same_but_turns);
                    assert(place->0.kernel_task.memory_capabilities
                        == kept.kernel_task.memory_capabilities);
                }
                return dequeued;
            },
            Found::Nothing { is_certain } => {
                if is_certain {
                    let ghost copies = task_runner.logical_core().translation_lookaside_buffer();
                    let ghost skipped_tasks = skipped_tasks_of::<Machine::Memory, _, _, _>(
                        *line,
                        copies,
                    );
                    proof {
                        lemma_runnable_tasks_are_skipped::<Machine::Memory, _, _, _>(
                            *line,
                            core_index as CoreIndex,
                            copies,
                        );
                    }
                    line.add_nothing_dequeued_event(
                        &shared.log,
                        call_log,
                        Ghost(core_index as CoreIndex),
                        Ghost(skipped_tasks),
                    );
                    let may_have_turns = match &enqueued {
                        Some(enqueued) => line.call_cores_after_enqueue(
                            enqueued,
                            None,
                            &shared.waiting_cores,
                            &mut is_one_called,
                        ),
                        None => false,
                    };
                    shared.line.unlock(guard);
                    shared.wake_cores(is_one_called, may_have_turns);
                    return Dequeue {
                        enqueued_position: Ghost(0),
                        dequeued_position: Ghost(0),
                        scheduled: Ghost(arbitrary()),
                        serial_turns: Ghost(Set::empty()),
                    };
                }
                if !trusts_hints && after.is_none() {
                    // Another core has a task out for a moment to join it, and nothing is certain before the task is back.
                    // The core that has it needs the lock to put it back, so this one waits a little without the lock.
                    shared.is_task_back.store(false);
                    shared.line.unlock(guard);
                    shared.await_task();
                    guard = shared.line.lock();
                }
                trusts_hints = false;
                after = None;
            },
            Found::ToJoin { cell } => {
                let mut taken = None;
                let mut changes = AwaitedChanges::none();
                let token = line.begin_try(cell, &mut taken, &mut changes);
                shared.line.unlock(guard);
                let mut task = match taken {
                    Some(task) => task,
                    None => vstd::pervasive::unreached(),
                };
                // No code of the table, and no waker of its own, runs while this thread has the lock.
                let is_refused = join_or_await_end::<Machine, _, _, _, _>(
                    task_runner,
                    &mut task,
                    &mut changes,
                    &shared.waiting_cores,
                    Ghost(constant),
                    Tracked(token.borrow()),
                );
                guard = shared.line.lock();
                let line = shared.line.value_mut(&mut guard);
                line.end_try(task, changes, token);
                shared.is_task_back.store(true);
                // A task that the core has joined now is found again where it is in the line, unless another core has dequeued it meanwhile.
                after =
                if is_refused {
                    Some(cell)
                } else {
                    None
                };
            },
        }
        if tries_left == u64::MIN {
            wait_for_ever()
        }
        tries_left = tries_left - 1;
    }
}

/// The tasks of the line, as they were scheduled, with a fractionally owned address space that a core with these copies has yet to join.
spec fn skipped_tasks_of<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
>(
    line: Line<Memory, Tables, ProcessorState, Preempter>,
    copies: wcontainers_logical_core::TranslationLookasideBuffer<Memory, Tables>,
) -> Set<LineTask<Memory, Tables, ProcessorState, Preempter>> {
    line.line@.map_values(
        |cell: int| line.log@@[line.cell_positions@[cell]]->Enqueued_task,
    ).to_set().filter(
        |task: LineTask<Memory, Tables, ProcessorState, Preempter>|
            has_fractionally_owned_address_space_to_join::<Memory, Tables>(
                task.kernel_task.memory_capabilities,
                copies,
            ),
    )
}

/// Shows that each runnable task of the line is a skipped one when each has a fractionally owned address space to join.
proof fn lemma_runnable_tasks_are_skipped<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Preempter,
>(
    line: Line<Memory, Tables, ProcessorState, Preempter>,
    core_index: CoreIndex,
    copies: wcontainers_logical_core::TranslationLookasideBuffer<Memory, Tables>,
)
    requires
        line.is_consistent(),
        forall|cell: int|
            0 <= cell < line.cells@.len() && (#[trigger] line.model().cells[cell]) is Some
                && line.model().is_runnable_cell(cell, core_index) ==> has_partial_task::<
                Memory,
                _,
                _,
                _,
            >(line, cell, copies),
    ensures
        forall|line_index: int|
            0 <= line_index < line.line@.len() && line.model().is_runnable_cell(
                #[trigger] line.line@[line_index],
                core_index,
            ) ==> skipped_tasks_of::<Memory, _, _, _>(line, copies).contains(
                line.log@@[line.cell_positions@[line.line@[line_index]]]->Enqueued_task,
            ),
{
    reveal(is_same_but_joins_and_turns);
    let skipped = skipped_tasks_of::<Memory, _, _, _>(line, copies);
    let tasks = line.line@.map_values(
        |cell: int| line.log@@[line.cell_positions@[cell]]->Enqueued_task,
    );
    assert forall|line_index: int|
        0 <= line_index < line.line@.len() && line.model().is_runnable_cell(
            #[trigger] line.line@[line_index],
            core_index,
        ) implies skipped.contains(
        line.log@@[line.cell_positions@[line.line@[line_index]]]->Enqueued_task,
    ) by {
        let cell = line.line@[line_index];
        assert(line.model().has_well_formed_line());
        assert(line.model().cells[cell] is Some);
        assert(line.model().waits_in_cell(cell));
        assert(has_partial_task::<Memory, _, _, _>(line, cell, copies));
        let kept = line.cells@[cell]->0;
        assert(line.model().cells[cell] == Some(kept));
        let scheduled = line.log@@[line.cell_positions@[cell]]->Enqueued_task;
        lemma_partial_before_joins::<Memory, Tables>(
            kept.kernel_task.memory_capabilities,
            scheduled.kernel_task.memory_capabilities,
            copies,
        );
        assert(tasks[line_index] == scheduled);
        assert(tasks.contains(scheduled));
        assert(tasks.to_set().contains(scheduled));
    }
}

impl<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory> + Send,
    ProcessorState: Send,
    Architecture: ProcessorArchitecture<ProcessorState = ProcessorState>,
    Machine: wcontainers_machine::Machine<Tables, Memory = Memory>,
    KernelCore: wcontainers_kernel_core::KernelCore<Machine, MemoryCapabilities = Tables>,
    Preempter: TaskPreempter,
> TaskScheduler<Architecture, Machine, KernelCore, Preempter> for LineScheduler<
    Memory,
    Tables,
    ProcessorState,
    Preempter,
> where
    Architecture::PreciseInstruction: InstructionBehavior<Architecture>,
    MemoryWriterOf<Memory>: Send,
    AddressSpaceCapabilityOf<Memory, Tables>: Send,
 {
    type SchedulingParameters = LineParameters;

    type Config = LineConfig;

    type Quantum = u64;

    closed spec fn state(&self) -> SchedulerState<
        LineTask<Memory, Tables, ProcessorState, Preempter>,
    > {
        self.caller.call_log.state_on(self.caller.shared.constant().machine)
    }

    fn enqueue(&mut self, task: LineTask<Memory, Tables, ProcessorState, Preempter>) {
        proof {
            use_type_invariant(&self.caller);
            use_type_invariant(&*self.caller.shared);
            self.caller.shared.lemma_parameters_are_of_line(&task.scheduling_parameters);
            reveal(can_run);
        }
        let shared = &*self.caller.shared;
        let mut guard = shared.line.lock();
        let line = shared.line.value_mut(&mut guard);
        let (enqueued, _) = line.enqueue_task(&shared.log, &mut self.caller.call_log, task);
        let mut is_one_called = false;
        let may_have_turns = line.call_cores_after_enqueue(
            &enqueued,
            None,
            &shared.waiting_cores,
            &mut is_one_called,
        );
        shared.line.unlock(guard);
        shared.wake_cores(is_one_called, may_have_turns);
    }

    fn run_next(
        &mut self,
        task_runner: &mut KernelCore::TaskRunner,
        guest_executor: &mut impl GuestExecutor<Architecture, Memory, Preempter::Interrupter>,
        precise_instruction_set: &impl PreciseInstructionSet<Architecture>,
        task_to_requeue: Option<LineTask<Memory, Tables, ProcessorState, Preempter>>,
    ) -> (next: RunNextOutcome<
        LineTask<Memory, Tables, ProcessorState, Preempter>,
        Preempter::Interrupter,
    >) where
        <CoreOf<Machine, Tables> as LogicalCore<Memory, Tables>>::Preempter: CorePreempter<
            Interrupter = Preempter::Interrupter,
            Quantum = Self::Quantum,
        >,
     {
        proof {
            use_type_invariant(&self.caller);
            use_type_invariant(&*self.caller.shared);
        }
        let ghost constant = self.caller.shared.constant();
        let ghost runner_before = *task_runner;
        let ghost at_start = self.caller.call_log;
        let shared = &*self.caller.shared;
        let mut task_to_requeue = task_to_requeue;
        proof {
            if let Some(task) = &mut task_to_requeue {
                shared.lemma_parameters_are_of_line(&task.scheduling_parameters);
                show_parameters_are_bound::<Memory, _, _, _>(task);
            }
            reveal(can_run);
        }
        let mut guard = shared.line.lock();
        let mut enqueued = None;
        let ghost mut turns_received = at_start;
        if let Some(task) = task_to_requeue {
            let line = shared.line.value_mut(&mut guard);
            let (task, Ghost(call_log)) = line.enqueue_task(
                &shared.log,
                &mut self.caller.call_log,
                task,
            );
            enqueued = Some(task);
            proof {
                turns_received = call_log;
            }
        }
        let ghost with_task = self.caller.call_log;
        proof {
            // The states between the steps, as the interface names them.
            if task_to_requeue is Some {
                assert(with_task.events().drop_last() =~= turns_received.events());
            }
            assert forall|after: LineCallLog<_>, event: SchedulerEvent<_>| #[trigger]
                is_event_added(after, with_task, event) implies after.events().drop_last()
                == with_task.events() by {
                assert(after.events().drop_last() =~= with_task.events());
            }
        }
        // The task is moved from its cell to here and then to the caller, and nowhere else.
        let mut place = None;
        let dequeued = dequeue_and_join::<Machine, Tables, _, _, _>(
            shared,
            guard,
            enqueued,
            &mut self.caller.call_log,
            task_runner,
            &mut place,
        );
        let ghost scheduled = dequeued.scheduled@;
        let mut task = match place {
            None => {
                return RunNextOutcome::NothingRunnable;
            },
            Some(task) => task,
        };
        // The task has a fraction of each turn's ownership that it needs, which the line kept for it.
        let ghost given = task.kernel_task.memory_writer.writer_state().owned_turns;
        let ghost joined = task.kernel_task;
        let ghost runner_joined = *task_runner;
        proof {
            reveal(can_run);
            reveal(is_same_but_joins_and_turns);
            assert(without_turns(joined.memory_writer.writer_state()).memberships == without_turns(
                scheduled.kernel_task.memory_writer.writer_state(),
            ).memberships);
            lemma_relevant_turns_stay::<Memory, _, _>(joined, scheduled.kernel_task);
        }
        let (execution, interrupter) = guest_executor.prepare_execution();
        let ghost run_interrupter = interrupter;
        let ghost run_flag = execution.interrupt_flag();
        // The task's preempter and the logical core's each have a clone of the run's one interrupter.
        let core_interrupter = interrupter.clone();
        task.preempter.arm(interrupter);
        let nanoseconds = self.caller.shared.time_slice_nanoseconds;
        proof {
            lemma_may_access_address_spaces::<Memory, _, _>(joined);
        }
        let stop = task_runner.run(
            &mut task.kernel_task,
            execution,
            core_interrupter,
            nanoseconds,
            precise_instruction_set,
        );
        proof {
            // The task ran as it was scheduled, but for the joins and its access turns.
            assert(joined == Task {
                memory_capabilities: joined.memory_capabilities,
                memory_writer: joined.memory_writer,
                ..scheduled.kernel_task
            });
            lemma_run_keeps_memberships_and_turns::<Architecture, Memory, _, _, _>(
                task.kernel_task,
                joined,
                task_runner.logical_core().translation_lookaside_buffer(),
                *precise_instruction_set,
                run_flag,
                stop,
            );
            assert(run_interrupter.is_paired_with(run_flag));
            assert(task.preempter == scheduled.preempter.after_arm(run_interrupter));
            assert(task.kernel_task.memory_capabilities == joined.memory_capabilities);
            assert(wcontainers_logical_core::has_joined_every_address_space(
                task_runner.logical_core().translation_lookaside_buffer(),
                joined.memory_capabilities,
            )) by {
                assert(task_runner.logical_core().translation_lookaside_buffer().dom()
                    == runner_joined.logical_core().translation_lookaside_buffer().dom());
                assert forall|start: u64| #[trigger]
                    joined.memory_capabilities.state().contains_key(
                        start,
                    ) implies task_runner.logical_core().translation_lookaside_buffer().contains_key(
                joined.memory_capabilities.state().index(start)) by {
                    assert(runner_joined.logical_core().translation_lookaside_buffer().contains_key(
                        joined.memory_capabilities.state().index(start),
                    ));
                }
            }
        }
        proof {
            let returned = task.kernel_task;
            let table = returned.memory_capabilities;
            let writer = returned.memory_writer.writer_state();
            let events = self.caller.call_log.events();
            assert(events.last().event->Dequeued_task == scheduled);
            assert(table == joined.memory_capabilities);
            assert(writer.owned_turns == given);
            assert forall|start: u64| #[trigger]
                table.state().contains_key(start) implies writer.belongs_to(
                table.state().index(start).identity(),
            ) by {
                assert(joined.memory_writer.writer_state().belongs_to(
                    table.state().index(start).identity(),
                ));
                assert(writer.memberships.dom().contains(table.state().index(start).identity()));
            }
            // What the task needs is what it needed when it was scheduled: a run keeps the relevant turns of each address space.
            lemma_relevant_turns_stay::<Memory, _, _>(returned, joined);
            assert(relevant_turns_of(returned) == relevant_turns_of(scheduled.kernel_task));
            assert(given.dom() == relevant_turns_of(scheduled.kernel_task));
            assert(is_of_line(task.scheduling_parameters, constant));
            assert(relevant_turns_of(returned)
                == task.scheduling_parameters.state().relevant_turns);
            assert(task.scheduling_parameters.state().turn_lease == if given.dom().is_empty() {
                None
            } else {
                Some(
                    TurnLease {
                        dequeued_position: events.last().global_position,
                        owned_turns: given,
                    },
                )
            });
            if given.dom().is_empty() {
                assert(given =~= Map::<AccessTurnLoc, real>::empty());
            }
            assert(task.scheduling_parameters.state().allowed_cores
                =~= scheduled.scheduling_parameters.state().allowed_cores);
            assert(has_every_relevant_turn::<Memory, _, _, _>(scheduled));
            assert(has_every_leased_turn(
                task.scheduling_parameters.state().turn_lease,
                returned.memory_writer,
            ));
            assert(is_schedulable::<Memory, _, _, _, _>(
                constant.machine,
                self.caller.call_log.identity(),
                task,
            ));
            assert(is_after_joining_address_spaces::<Memory, _>(
                table,
                scheduled.kernel_task.memory_capabilities,
            ));
            assert(has_accounted_for_every_allocation(*task_runner));
        }
        proof {
            // The witnesses of the run: its interrupter, its flag, and the memory writer that it began with.
            assert(run_interrupter.is_paired_with(run_flag));
            assert(task_runner.logical_core().preempter()
                == runner_before.logical_core().preempter().after_arm(
                run_interrupter,
                nanoseconds,
            ));
            assert(wcontainers_kernel_core::is_after_run::<Architecture, Memory, _, _>(
                task.kernel_task,
                Task {
                    memory_capabilities: task.kernel_task.memory_capabilities,
                    memory_writer: joined.memory_writer,
                    ..scheduled.kernel_task
                },
                task_runner.logical_core().translation_lookaside_buffer(),
                *precise_instruction_set,
                run_flag,
                stop,
            ));
        }
        RunNextOutcome::Ran { task, stop }
    }

    fn receive_turns(&mut self, task: &mut LineTask<Memory, Tables, ProcessorState, Preempter>) {
        proof {
            use_type_invariant(&self.caller);
            use_type_invariant(&*self.caller.shared);
            self.caller.shared.lemma_parameters_are_of_line(&task.scheduling_parameters);
        }
        let ghost before = *task;
        let ghost had = task.kernel_task.memory_writer.writer_state().owned_turns;
        proof {
            show_parameters_are_bound::<Memory, _, _, _>(&mut *task);
            assert(had
                =~= match before.scheduling_parameters.cell.credit@.value().dequeued_position {
                Some(_) => before.scheduling_parameters.cell.credit@.value().owned_turns,
                None => Map::empty(),
            });
        }
        // A task that needs no access turn was given none, and nothing is executed for it.
        let mut returned_turns = ReturnedTurns::NoneLacked;
        if task.scheduling_parameters.needed.has_list() {
            let shared = &*self.caller.shared;
            let mut guard = shared.line.lock();
            let line = shared.line.value_mut(&mut guard);
            if line.is_given_task(&task.scheduling_parameters) {
                returned_turns =
                line.receive_turns_of_given_task(&shared.log, &mut self.caller.call_log, task);
            }
            shared.line.unlock(guard);
        }
        proof {
            reveal(is_same_but_turns);
            let after = *task;
            assert(is_bound(after.scheduling_parameters));
            assert(after.scheduling_parameters.state().turn_lease is None);
            assert(after.scheduling_parameters.state().allowed_cores
                =~= before.scheduling_parameters.state().allowed_cores);
            assert(without_turns(before.kernel_task.memory_writer.writer_state()).owned_turns
                =~= Map::<AccessTurnLoc, real>::empty());
        }
        if let ReturnedTurns::Listed { .. } = returned_turns {
            // Each task that needs an access turn which this one had may be runnable now, on each core that found such a task.
            self.caller.shared.waiting_cores.wake_cores_that_await_turns();
        }
    }

    fn poll_runnable(
        &self,
        task_runner: &KernelCore::TaskRunner,
        context: &mut InfallibleContext<'_>,
    ) -> Poll<()> {
        proof {
            use_type_invariant(&*self.caller.shared);
        }
        let core_index = task_runner.core_index();
        if let Look::Task = self.caller.shared.look_for_task(core_index) {
            return Poll::Ready(());
        }
        // The waker is kept before the second look, so each step that makes a task runnable is found by the look or wakes the logical core.

        if !self.caller.shared.waiting_cores.keep(core_index, context.waker().clone()) {
            return Poll::Ready(());
        }
        match self.caller.shared.look_for_task(core_index) {
            Look::Task => return Poll::Ready(()),
            Look::OnlyTurnsLacked => {},
            // The waker stays for a task that is scheduled later, and for the end of a change.
            Look::Nothing => self.caller.shared.waiting_cores.await_no_turns(core_index),
        }
        Poll::Pending
    }

    fn new(config: LineConfig, machine: Ghost<MachineIdentifier>) -> (made: Result<
        Self,
        NewError,
    >) {
        let waiting_cores = match try_new_arc(WaitingCores::new()) {
            Ok(waiting_cores) => waiting_cores,
            Err(_) => return Err(NewError::OutOfMemory),
        };
        let tracked (scheduler_share, callers_share) = LineCallLog::<
            LineTask<Memory, Tables, ProcessorState, Preempter>,
        >::new_shares();
        let tracked (log_of_scheduler, log_of_line) = GhostVarAuth::<
            Seq<SchedulerEvent<LineTask<Memory, Tables, ProcessorState, Preempter>>>,
        >::new(Seq::empty());
        let tracked (credits, _) = GhostMapAuth::<nat, CellTurns>::new(Map::empty());
        let tracked (made_turns, _) = GhostMapAuth::<nat, AccessTurnLoc>::new(Map::empty());
        let tracked no_turn = made_turns.empty().persist();
        let tracked (tried_tasks, _) = GhostMapAuth::<
            nat,
            LineTask<Memory, Tables, ProcessorState, Preempter>,
        >::new(Map::empty());
        let ghost log_constant = LogConstant {
            shares: scheduler_share.loc(),
            line_copy: log_of_scheduler.id(),
            credits: credits.id(),
            made_turns: made_turns.id(),
        };
        let tracked identity_token = SchedulerIdentityToken::alloc(
            AgreementRA::Agree(log_constant),
        );
        let ghost constant = LineConstant {
            scheduler: identity_token.loc(),
            shares: log_constant.shares,
            line_copy: log_constant.line_copy,
            credits: log_constant.credits,
            made_turns: log_constant.made_turns,
            tried_tasks: tried_tasks.id(),
            machine: machine@,
        };
        let tracked call_log_token = copy_identity_token(&identity_token);
        let call_log = LineCallLog::make_call_log(Tracked(call_log_token), Tracked(callers_share));
        let line = Line::<Memory, Tables, ProcessorState, Preempter> {
            cells: new_vector(),
            waiting: CellLists::new(),
            keys: new_vector(),
            tickets: new_vector(),
            next_ticket: u64::MIN,
            cells_made: usize::MIN,
            given_cells: new_vector(),
            leased_turns: new_vector(),
            given_index: new_vector(),
            given_count: usize::MIN,
            relevant_indices: new_vector(),
            changes: new_vector(),
            turns: new_vector(),
            free_cells: new_vector(),
            free_count: usize::MIN,
            line: Ghost(Seq::empty()),
            may_need_a_turn: Ghost(Seq::empty()),
            cell_positions: Ghost(Seq::empty()),
            waiting_cells: Ghost(Map::empty()),
            given_tasks: Ghost(Seq::empty()),
            given_positions: Ghost(Seq::empty()),
            given_entries: Ghost(Map::empty()),
            idle_cells: Ghost(Set::empty()),
            log: Tracked(log_of_line),
            credits: Tracked(credits),
            free_credits: Tracked(Map::tracked_empty()),
            made_turns: Tracked(made_turns),
            serial_turns: Ghost(Set::empty()),
            constant: Ghost(constant),
            tried_tasks: Tracked(tried_tasks),
            kept_turns: Tracked(Map::tracked_empty()),
        };
        proof {
            broadcast use vstd::set::group_set_lemmas;

            let model = line.model();
            assert(model.has_consistent_sizes());
            assert(model.has_well_formed_line());
            assert(model.has_consistent_waiting_tasks());
            assert(model.has_consistent_given_tasks());
            assert(model.has_every_relevant_turn_in_log());
            assert(is_possible_log(model.log));
            assert(line.kept_turns() =~= Map::<AccessTurnLoc, real>::empty());
            assert(model.made_turns =~= Set::<AccessTurnLoc>::empty());
            assert(model.accounts_for_every_turn(line.kept_turns()));
            assert(line.is_consistent());
        }
        let line = SpinLock::new(line, Ghost(constant));
        let tracked state = LogState {
            log: Seq::empty(),
            share: scheduler_share,
            line_copy: log_of_scheduler,
        };
        let tracked invariant = AtomicInvariant::new(
            log_constant,
            state,
            InvariantNamespace::SchedulerLog as int,
        );
        let shared = SharedLine {
            line,
            log: LineLog { invariant: Tracked(invariant) },
            waiting_cores,
            is_task_back: SharedFlag::new(true),
            identity_token: Tracked(identity_token),
            no_turn: Tracked(no_turn),
            time_slice_nanoseconds: config.time_slice_nanoseconds,
        };
        match try_new_arc(shared) {
            Ok(shared) => Ok(LineScheduler { caller: LineCaller { shared, call_log } }),
            Err(_) => Err(NewError::OutOfMemory),
        }
    }

    fn new_scheduling_parameters(&self) -> (made: Result<
        LineParameters,
        NewSchedulingParametersError,
    >) {
        proof {
            use_type_invariant(&self.caller);
            use_type_invariant(&*self.caller.shared);
        }
        let mut guard = self.caller.shared.line.lock();
        let line = self.caller.shared.line.value_mut(&mut guard);
        let made = line.make_cell();
        self.caller.shared.line.unlock(guard);
        let cell = match made {
            Some(cell) => cell,
            None => return Err(NewSchedulingParametersError::OutOfMemory),
        };
        let tracked identity_token = copy_identity_token(
            self.caller.shared.identity_token.borrow(),
        );
        let made = LineParameters {
            cores: AllowedCores::Every,
            cell,
            needed: RelevantTurns::new(Tracked(self.caller.shared.no_turn.borrow().empty())),
            identity_token: Tracked(identity_token),
        };
        proof {
            assert(is_bound(made));
            assert(made.state().allowed_cores =~= ISet::<CoreIndex>::full());
        }
        Ok(made)
    }

    fn destroy_scheduling_parameters(&self, scheduling_parameters: LineParameters) {
        proof {
            use_type_invariant(&*self.caller.shared);
            use_type_invariant(&self.caller);
            self.caller.shared.lemma_parameters_are_of_line(&scheduling_parameters);
        }
        // The changes that the task awaited are dropped once the lock is unlocked.
        let mut changes = AwaitedChanges::none();
        let mut guard = self.caller.shared.line.lock();
        let line = self.caller.shared.line.value_mut(&mut guard);
        line.take_back_cell(scheduling_parameters.cell, &mut changes);
        self.caller.shared.line.unlock(guard);
    }

    fn create_access_turn(&mut self) -> (made: Result<AccessTurnIndex, NewAccessTurnError>) {
        proof {
            use_type_invariant(&self.caller);
            use_type_invariant(&*self.caller.shared);
        }
        let shared = &*self.caller.shared;
        let mut guard = shared.line.lock();
        let line = shared.line.value_mut(&mut guard);
        let made = line.make_turn(&shared.log, &mut self.caller.call_log);
        shared.line.unlock(guard);
        let (index, entry) = match made {
            Some(made) => made,
            None => return Err(NewAccessTurnError::OutOfMemory),
        };
        let tracked identity_token = copy_identity_token(
            self.caller.shared.identity_token.borrow(),
        );
        Ok(make_turn_identifier(index, entry, Tracked(identity_token)))
    }

    fn set_access_ordering(&mut self, turn: AccessTurnIndex, access_ordering: AccessOrdering) {
        proof {
            use_type_invariant(&self.caller);
            use_type_invariant(&*self.caller.shared);
        }
        let shared = &*self.caller.shared;
        let mut guard = shared.line.lock();
        let line = shared.line.value_mut(&mut guard);
        let index = index_of_turn(
            turn,
            Tracked(shared.identity_token.borrow()),
            Tracked(line.made_turns.borrow()),
        );
        let is_one_released = line.set_turn_access_ordering(
            &shared.log,
            &mut self.caller.call_log,
            index,
            access_ordering,
            Ghost(turn.turn()),
        );
        shared.line.unlock(guard);
        if is_one_released {
            // A task that only lacked the turn while it was serial may be runnable now, on each core that found such a task.
            shared.waiting_cores.wake_cores_that_await_turns();
        }
    }

    fn split_ownership(&mut self) -> (split: Self) {
        proof {
            use_type_invariant(&self.caller);
        }
        let call_log = self.caller.call_log.split();
        LineScheduler { caller: LineCaller { shared: self.caller.shared.clone(), call_log } }
    }

    fn combine_ownership(&mut self, other: Self) {
        proof {
            use_type_invariant(&self.caller);
            use_type_invariant(&other.caller);
        }
        self.caller.call_log.combine(other.caller.call_log);
    }

    proof fn read_log(tracked &self, tracked credit: OpenInvariantCredit) -> (log: Seq<
        SchedulerEvent<LineTask<Memory, Tables, ProcessorState, Preempter>>,
    >) {
        use_type_invariant(&self.caller);
        use_type_invariant(&*self.caller.shared);
        let ghost mut log = Seq::empty();
        vstd::invariant::open_atomic_invariant_in_proof!(credit => self.caller.shared.log.invariant.borrow() => state => {
            log = state.log;
            self.caller.call_log.lemma_events_are_of_log(&state.share, state.log);
        });
        log
    }
}

} // verus!
