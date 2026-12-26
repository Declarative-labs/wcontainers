#![no_std]

use core::task::Poll;
use thiserror::Error;
use vstd::invariant::OpenInvariantCredit;
use vstd::prelude::*;
use vstd::resource::Loc;
use wcontainers_address_space::{AddressSpaceCapability as _, AddressSpaceSource as _};
use wcontainers_capability_table::CapabilityTable as _;
use wcontainers_core_account::CoreAccount as _;
use wcontainers_core_preempter::CorePreempter;
use wcontainers_guest_executor::{GuestExecutor, Stop};
use wcontainers_infallible_waker::InfallibleContext;
use wcontainers_interrupter::{InterruptFlag, Interrupter};
use wcontainers_invariant_namespace::InvariantNamespace;
use wcontainers_kernel_core::{Task, TaskRunner as _};
use wcontainers_logical_core::LogicalCore;
use wcontainers_machine_owned::{CoreIndex, MachineIdentifier, MachineOwned as _};
use wcontainers_memory::MemoryWriterOf;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_write_logs::memory_allocation::AccessTurnLoc;
use wcontainers_memory_write_logs::memory_writer::{MemoryWriter as _, MemoryWriterState};
use wcontainers_precise_instruction_set::PreciseInstructionSet;
use wcontainers_processor::Processor;
use wcontainers_processor_architecture::{InstructionBehavior, ProcessorArchitecture};

verus! {

/// A scheduler that runs the tasks it is given on the logical cores of one machine.
pub trait TaskScheduler<
    Architecture: ProcessorArchitecture,
    Machine: wcontainers_machine::Machine<KernelCore::MemoryCapabilities>,
    KernelCore: wcontainers_kernel_core::KernelCore<Machine>,
    Preempter: TaskPreempter,
>: Sized + Send where Architecture::PreciseInstruction: InstructionBehavior<Architecture> {
    type SchedulingParameters: SchedulingParameters + Send;

    type Config;

    /// The quantum that the scheduler gives the preempter of a logical core for each run.
    type Quantum;

    spec fn state(&self) -> SchedulerState<
        SchedulableTask<
            KernelTaskOf<Architecture, Machine, KernelCore>,
            Self::SchedulingParameters,
            Preempter,
        >,
    >;

    /// Gives the scheduler a task to run.
    fn enqueue(
        &mut self,
        task: SchedulableTask<
            KernelTaskOf<Architecture, Machine, KernelCore>,
            Self::SchedulingParameters,
            Preempter,
        >,
    )
        requires
            is_schedulable(old(self).state().machine, old(self).state().identity, task),
            task.scheduling_parameters.state().turn_lease is None,
        ensures
            adds_event(final(self).state(), old(self).state(), SchedulerEvent::Enqueued { task }),
        no_unwind
    ;

    /// Runs a runnable task on the logical core until it stops, and optionally requeues a task first.
    ///
    /// Requeuing returns a task to the scheduler's queue once the caller has inspected why it stopped.
    fn run_next(
        &mut self,
        task_runner: &mut KernelCore::TaskRunner,
        guest_executor: &mut impl GuestExecutor<
            Architecture,
            Machine::Memory,
            Preempter::Interrupter,
        >,
        precise_instruction_set: &impl PreciseInstructionSet<Architecture>,
        task_to_requeue: Option<
            SchedulableTask<
                KernelTaskOf<Architecture, Machine, KernelCore>,
                Self::SchedulingParameters,
                Preempter,
            >,
        >,
    ) -> (next: RunNextOutcome<
        SchedulableTask<
            KernelTaskOf<Architecture, Machine, KernelCore>,
            Self::SchedulingParameters,
            Preempter,
        >,
        Preempter::Interrupter,
    >) where
        <<Machine::Processor as Processor<
            Machine::Memory,
            KernelCore::MemoryCapabilities,
        >>::Core as LogicalCore<Machine::Memory, KernelCore::MemoryCapabilities>>::Preempter:
            CorePreempter<Interrupter = Preempter::Interrupter, Quantum = Self::Quantum>,

        requires
            old(task_runner).logical_core().machine() == old(self).state().machine,
            old(task_runner).logical_core().preempter().bound_core_index() == old(
                task_runner,
            ).logical_core().index(),
            has_accounted_for_every_allocation(*old(task_runner)),
            forall|instruction: Architecture::Instruction|
                old(guest_executor).supported_instructions().contains(
                    #[trigger] precise_instruction_set.pinned_behavior(instruction),
                ),
            task_to_requeue matches Some(task) ==> is_schedulable(
                old(self).state().machine,
                old(self).state().identity,
                task,
            ),
        ensures
            final(guest_executor).supported_instructions() == old(
                guest_executor,
            ).supported_instructions(),
            is_after_run_next(
                final(self).state(),
                old(self).state(),
                *final(task_runner),
                *old(task_runner),
                *precise_instruction_set,
                task_to_requeue,
                next,
            ),
        no_unwind
    ;

    /// Receives back the access turns that the scheduler leased to the task.
    fn receive_turns(
        &mut self,
        task: &mut SchedulableTask<
            KernelTaskOf<Architecture, Machine, KernelCore>,
            Self::SchedulingParameters,
            Preempter,
        >,
    )
        requires
            old(task).scheduling_parameters.state().scheduler == old(self).state().identity,
            has_every_leased_turn(
                old(task).scheduling_parameters.state().turn_lease,
                old(task).kernel_task.memory_writer,
            ),
        ensures
            match old(task).scheduling_parameters.state().turn_lease {
                Some(TurnLease { dequeued_position, .. }) => adds_event(
                    final(self).state(),
                    old(self).state(),
                    SchedulerEvent::TurnsReceived { dequeued_position },
                ),
                None => final(self).state() == old(self).state(),
            },
            *final(task) == (SchedulableTask {
                kernel_task: Task {
                    memory_writer: final(task).kernel_task.memory_writer,
                    ..old(task).kernel_task
                },
                scheduling_parameters: final(task).scheduling_parameters,
                ..*old(task)
            }),
            final(task).scheduling_parameters.state() == (SchedulingParametersState {
                turn_lease: None,
                ..old(task).scheduling_parameters.state()
            }),
            final(task).kernel_task.memory_writer.writer_state() == without_turns(
                old(task).kernel_task.memory_writer.writer_state(),
            ),
        no_unwind
    ;

    /// Hints whether a task is runnable on the runner's logical core.
    #[allow(reviewable::method_without_clause, reason = "a hint promises nothing")]
    fn poll_runnable(
        &self,
        task_runner: &KernelCore::TaskRunner,
        context: &mut InfallibleContext<'_>,
    ) -> Poll<()>
        no_unwind
    ;

    /// Makes a scheduler for the tasks of one machine.
    #[allow(
        reviewable::proof_only_argument,
        reason = "the identity of a machine exists only in proofs"
    )]
    fn new(config: Self::Config, machine: Ghost<MachineIdentifier>) -> (made: Result<
        Self,
        NewError,
    >)
        ensures
            made matches Ok(scheduler) ==> scheduler.state() == (SchedulerState {
                identity: scheduler.state().identity,
                machine: machine@,
                ownership_fraction: 1real,
                events: Seq::empty(),
            }),
        no_unwind
    ;

    /// Makes the scheduling parameters of a new task.
    fn new_scheduling_parameters(&self) -> (made: Result<
        Self::SchedulingParameters,
        NewSchedulingParametersError,
    >)
        ensures
            made matches Ok(scheduling_parameters) ==> scheduling_parameters.state() == (
            SchedulingParametersState {
                scheduler: self.state().identity,
                allowed_cores: ISet::full(),
                turn_lease: None,
                relevant_turns: Set::empty(),
            }),
        no_unwind
    ;

    /// Destroys the scheduling parameters of a task.
    fn destroy_scheduling_parameters(&self, scheduling_parameters: Self::SchedulingParameters)
        requires
            scheduling_parameters.state().scheduler == self.state().identity,
            scheduling_parameters.state().turn_lease is None,
        no_unwind
    ;

    /// Creates an access turn for the scheduler's tasks.
    fn create_access_turn(&mut self) -> (made: Result<
        <Self::SchedulingParameters as SchedulingParameters>::AccessTurnIdentifier,
        NewAccessTurnError,
    >)
        ensures
            match made {
                Ok(identifier) => identifier.scheduler() == old(self).state().identity
                    && adds_event(
                    final(self).state(),
                    old(self).state(),
                    SchedulerEvent::ParallelAccessTurnCreated { turn: identifier.turn() },
                ),
                Err(_) => final(self).state() == old(self).state(),
            },
        no_unwind
    ;

    /// Sets the access ordering of the access turn from the scheduler's next dequeue on.
    fn set_access_ordering(
        &mut self,
        turn: <Self::SchedulingParameters as SchedulingParameters>::AccessTurnIdentifier,
        access_ordering: AccessOrdering,
    )
        requires
            turn.scheduler() == old(self).state().identity,
        ensures
            adds_event(
                final(self).state(),
                old(self).state(),
                SchedulerEvent::AccessOrderingSet { turn: turn.turn(), access_ordering },
            ),
        no_unwind
    ;

    /// Makes another caller's handle on the same scheduler, with a part of this one's ownership of the call log.
    fn split_ownership(&mut self) -> (split: Self)
        ensures
            final(self).state() == (SchedulerState {
                ownership_fraction: final(self).state().ownership_fraction,
                ..old(self).state()
            }),
            split.state() == (SchedulerState {
                ownership_fraction: old(self).state().ownership_fraction
                    - final(self).state().ownership_fraction,
                events: Seq::empty(),
                ..old(self).state()
            }),
        no_unwind
    ;

    /// Takes back another caller's handle on the same scheduler, with its events and its ownership of the call log.
    fn combine_ownership(&mut self, other: Self)
        requires
            other.state().identity == old(self).state().identity,
        ensures
            final(self).state() == (SchedulerState {
                ownership_fraction: old(self).state().ownership_fraction
                    + other.state().ownership_fraction,
                events: old(self).state().events + other.state().events,
                ..old(self).state()
            }),
            forall|own: int, others: int|
                0 <= own < old(self).state().events.len() && 0 <= others
                    < other.state().events.len() ==> (#[trigger] old(
                    self,
                ).state().events[own]).global_position != (
                #[trigger] other.state().events[others]).global_position,
        no_unwind
    ;

    /// Returns a possible log of the scheduler that has the events of the call log.
    proof fn read_log(tracked &self, tracked credit: OpenInvariantCredit) -> (log: Seq<
        SchedulerEvent<
            SchedulableTask<
                KernelTaskOf<Architecture, Machine, KernelCore>,
                Self::SchedulingParameters,
                Preempter,
            >,
        >,
    >)
        ensures
            are_events_of_log(self.state(), log),
            forall|position: int|
                0 <= position < log.len() ==> #[trigger] is_possible_event_at(log, position),
        opens_invariants [InvariantNamespace::SchedulerLog as int]
    ;
}

/// The type of the kernel core tasks that a scheduler of the machine runs.
pub type KernelTaskOf<Architecture, Machine, KernelCore> = Task<
    <KernelCore as wcontainers_kernel_core::KernelCore<Machine>>::MemoryCapabilities,
    <Architecture as ProcessorArchitecture>::ProcessorState,
    MemoryWriterOf<
        <Machine as wcontainers_machine::Machine<
            <KernelCore as wcontainers_kernel_core::KernelCore<Machine>>::MemoryCapabilities,
        >>::Memory,
    >,
>;

/// A kernel core task with what a scheduler needs to run it.
pub struct SchedulableTask<KernelTask, Parameters, Preempter> {
    pub kernel_task: KernelTask,
    pub scheduling_parameters: Parameters,
    pub preempter: Preempter,
}

/// The data of one task that decides when and where a scheduler runs it.
pub trait SchedulingParameters {
    type AccessTurnIdentifier: AccessTurnIdentifier;

    spec fn state(&self) -> SchedulingParametersState;

    /// Replaces the relevant access turns of the task.
    fn set_relevant_turns(&mut self, turns: &[Self::AccessTurnIdentifier]) -> (set: Result<
        (),
        SetRelevantTurnsError,
    >)
        requires
            turns@.all(
                |identifier: Self::AccessTurnIdentifier|
                    identifier.scheduler() == old(self).state().scheduler,
            ),
        ensures
            match set {
                Ok(()) => final(self).state() == (SchedulingParametersState {
                    relevant_turns: turns@.map_values(
                        |identifier: Self::AccessTurnIdentifier| identifier.turn(),
                    ).to_set(),
                    ..old(self).state()
                }),
                Err(_) => final(self).state() == old(self).state() && turns@.len() > old(
                    self,
                ).state().relevant_turns.len(),
            },
        no_unwind
    ;
}

/// The value by which running code names one of a scheduler's access turns.
pub trait AccessTurnIdentifier: Copy + Send {
    spec fn scheduler(&self) -> SchedulerLoc;

    spec fn turn(&self) -> AccessTurnLoc;
}

/// A `CorePreempter` that is bound to one task in place of one logical core.
pub trait TaskPreempter: Sized + Send {
    type Interrupter: Interrupter;

    spec fn after_arm(self, interrupter: Self::Interrupter) -> Self;

    fn arm(&mut self, interrupter: Self::Interrupter)
        requires
            interrupter.may_request_interrupt(),
        ensures
            *final(self) == old(self).after_arm(interrupter),
        no_unwind
    ;
}

/// The order in which the tasks of an access turn may access the allocations that name it.
pub enum AccessOrdering {
    /// Only one task may access the allocations at a time.
    ///
    /// A task signals that by having all of the turn's ownership.
    Serial,
    /// Many tasks may access the allocations in parallel.
    Parallel,
}

/// The outcome of one `run_next`.
pub enum RunNextOutcome<Task, Interrupter: wcontainers_interrupter::Interrupter> {
    /// The task ran once on the logical core until it stopped.
    Ran { task: Task, stop: Stop<<Interrupter::InterruptFlag as InterruptFlag>::InterruptReceipt> },
    /// No task was available to run on the logical core.
    NothingRunnable,
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum NewError {
    #[error("no memory is left for the scheduler")]
    OutOfMemory,
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum NewSchedulingParametersError {
    #[error("no memory is left for the scheduling parameters")]
    OutOfMemory,
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum NewAccessTurnError {
    #[error("no memory is left for the access turn")]
    OutOfMemory,
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum SetRelevantTurnsError {
    #[error("no memory is left for a longer list of relevant access turns")]
    OutOfMemory,
}

/// Identifies one scheduler and the log of its events.
pub ghost struct SchedulerLoc(pub Loc);

/// One scheduler with the log of the calls that one of its callers made.
pub ghost struct SchedulerState<Task> {
    pub identity: SchedulerLoc,
    pub machine: MachineIdentifier,
    /// The fraction of the ownership of the scheduler's whole call log that the caller has.
    pub ownership_fraction: real,
    /// The events of the caller's calls, each with its position in the scheduler's log.
    pub events: Seq<LoggedEvent<Task>>,
}

pub ghost struct SchedulingParametersState {
    /// The scheduler that made the parameters.
    pub scheduler: SchedulerLoc,
    /// The logical cores that the task may run on.
    pub allowed_cores: ISet<CoreIndex>,
    /// The lease of access turns that the task has from the scheduler, if it has one.
    pub turn_lease: Option<TurnLease>,
    /// The access turns that the task needs to access every allocation in its address spaces.
    pub relevant_turns: Set<AccessTurnLoc>,
}

/// The lease of access turns that a task is handed when it is dequeued from the scheduler.
pub ghost struct TurnLease {
    /// The position of the dequeue in the scheduler's log.
    pub dequeued_position: nat,
    /// The fraction of each access turn's ownership that the task has for the lease.
    pub owned_turns: Map<AccessTurnLoc, real>,
}

/// One event in a scheduler's log.
pub ghost enum SchedulerEvent<Task> {
    /// A caller gave the scheduler the task.
    Enqueued { task: Task },
    /// The scheduler dequeued the task of the event at `enqueued_position` for the logical core, with all of each serial turn's ownership.
    Dequeued {
        enqueued_position: nat,
        task: Task,
        core_index: CoreIndex,
        serial_turns: Set<AccessTurnLoc>,
    },
    /// The scheduler dequeued no task for the logical core, and skipped every task that it could have dequeued for it.
    NothingDequeued { core_index: CoreIndex, skipped_tasks: Set<Task> },
    /// The scheduler received back the access turns that the dequeue at `dequeued_position` leased.
    TurnsReceived { dequeued_position: nat },
    /// The scheduler created the access turn.
    ParallelAccessTurnCreated { turn: AccessTurnLoc },
    /// A caller set the access ordering of the access turn.
    AccessOrderingSet { turn: AccessTurnLoc, access_ordering: AccessOrdering },
}

pub ghost struct LoggedEvent<Task> {
    /// The event's position in the scheduler's whole log, among the events of every caller.
    pub global_position: nat,
    pub event: SchedulerEvent<Task>,
}

/// Whether the runner's logical core has accounted, in its own account, for every allocation it made or ended.
pub open spec fn has_accounted_for_every_allocation<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    Core: wcontainers_logical_core::LogicalCore<Memory, MemoryCapabilities>,
>(task_runner: impl wcontainers_kernel_core::TaskRunner<Memory, MemoryCapabilities, Core>) -> bool {
    let core_account = task_runner.address_space_source().core_account();
    &&& core_account.core_index() == task_runner.logical_core().index()
    &&& wcontainers_memory::allocation_log::has_accounted_for_all(
        task_runner.logical_core().allocation_log_sequence(),
        core_account,
    )
}

/// The access turns that the task's memory writer needs to access every allocation in the task's address spaces.
pub open spec fn relevant_turns_of<Memory: wcontainers_memory::Memory, ProcessorState>(
    kernel_task: Task<impl MemoryCapabilityTable<Memory>, ProcessorState, MemoryWriterOf<Memory>>,
) -> Set<AccessTurnLoc> {
    let address_spaces = kernel_task.memory_capabilities.state();
    address_spaces.dom().map(
        |start: u64|
            kernel_task.memory_writer.writer_state().membership(
                address_spaces.index(start).identity(),
            ).relevant_turns,
    ).flatten()
}

/// Whether a caller may enqueue the task once the scheduler has received its access turns back.
pub open spec fn is_schedulable<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    ProcessorState,
    Parameters: SchedulingParameters,
    Preempter,
>(
    machine: MachineIdentifier,
    scheduler: SchedulerLoc,
    task: SchedulableTask<
        Task<MemoryCapabilities, ProcessorState, MemoryWriterOf<Memory>>,
        Parameters,
        Preempter,
    >,
) -> bool {
    let table = task.kernel_task.memory_capabilities;
    let writer = task.kernel_task.memory_writer.writer_state();
    let parameters = task.scheduling_parameters.state();
    &&& parameters.scheduler == scheduler
    &&& task.kernel_task.saved_processor_state is Some
    &&& table.machine() == machine
    &&& forall|start: u64| #[trigger]
        table.state().contains_key(start) ==> writer.belongs_to(
            table.state().index(start).identity(),
        )
    &&& has_every_leased_turn(parameters.turn_lease, task.kernel_task.memory_writer)
    &&& parameters.relevant_turns == relevant_turns_of(task.kernel_task)
}

/// Whether the memory writer has exactly the fractions of access turns' ownership that the scheduler leased to its task.
pub open spec fn has_every_leased_turn(
    turn_lease: Option<TurnLease>,
    memory_writer: impl wcontainers_memory_write_logs::memory_writer::MemoryWriter,
) -> bool {
    memory_writer.writer_state().owned_turns == match turn_lease {
        Some(lease) => lease.owned_turns,
        None => Map::empty(),
    }
}

/// Whether a `run_next` took the scheduler and the logical core from `before` to `after` and returned `next`.
pub open spec fn is_after_run_next<
    Architecture: ProcessorArchitecture,
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    Core: wcontainers_logical_core::LogicalCore<Memory, MemoryCapabilities>,
    Runner: wcontainers_kernel_core::TaskRunner<Memory, MemoryCapabilities, Core>,
    Parameters: SchedulingParameters,
    Preempter: TaskPreempter,
>(
    after: SchedulerState<
        SchedulableTask<
            Task<MemoryCapabilities, Architecture::ProcessorState, MemoryWriterOf<Memory>>,
            Parameters,
            Preempter,
        >,
    >,
    before: SchedulerState<
        SchedulableTask<
            Task<MemoryCapabilities, Architecture::ProcessorState, MemoryWriterOf<Memory>>,
            Parameters,
            Preempter,
        >,
    >,
    runner_after: Runner,
    runner_before: Runner,
    precise_instruction_set: impl PreciseInstructionSet<Architecture>,
    task_to_requeue: Option<
        SchedulableTask<
            Task<MemoryCapabilities, Architecture::ProcessorState, MemoryWriterOf<Memory>>,
            Parameters,
            Preempter,
        >,
    >,
    next: RunNextOutcome<
        SchedulableTask<
            Task<MemoryCapabilities, Architecture::ProcessorState, MemoryWriterOf<Memory>>,
            Parameters,
            Preempter,
        >,
        Preempter::Interrupter,
    >,
) -> bool where
    Architecture::PreciseInstruction: InstructionBehavior<Architecture>,
    Core::Preempter: CorePreempter<Interrupter = Preempter::Interrupter>,
 {
    let core = runner_after.logical_core();
    let copies = core.translation_lookaside_buffer();
    let last = after.events.last();
    let before_dequeue = SchedulerState { events: after.events.drop_last(), ..before };
    let before_enqueue = SchedulerState { events: before_dequeue.events.drop_last(), ..before };
    &&& core.machine() == runner_before.logical_core().machine()
    &&& runner_before.logical_core().translation_lookaside_buffer().dom().subset_of(copies.dom())
    &&& runner_after.address_space_source() == runner_before.address_space_source()
    &&& has_accounted_for_every_allocation(runner_after)
    &&& adds_event(after, before_dequeue, last.event)
    &&& match task_to_requeue {
        Some(task) => {
            &&& adds_event(before_dequeue, before_enqueue, SchedulerEvent::Enqueued { task })
            &&& match task.scheduling_parameters.state().turn_lease {
                Some(TurnLease { dequeued_position, .. }) => adds_event(
                    before_enqueue,
                    before,
                    SchedulerEvent::TurnsReceived { dequeued_position },
                ),
                None => before_enqueue == before,
            }
        },
        None => before_dequeue == before,
    }
    &&& match next {
        RunNextOutcome::NothingRunnable => {
            let skipped_tasks = last.event->NothingDequeued_skipped_tasks;
            &&& runner_after.past_uses() == runner_before.past_uses()
            &&& core.preempter() == runner_before.logical_core().preempter()
            &&& last.event == (SchedulerEvent::NothingDequeued {
                core_index: core.index(),
                skipped_tasks,
            })
            &&& forall|task: SchedulableTask<_, _, _>| #[trigger]
                skipped_tasks.contains(task) ==> has_fractionally_owned_address_space_to_join::<
                    Memory,
                    _,
                >(task.kernel_task.memory_capabilities, copies)
        },
        RunNextOutcome::Ran { task, stop } => {
            let enqueued = last.event->Dequeued_task;
            let table = task.kernel_task.memory_capabilities;
            let writer = task.kernel_task.memory_writer.writer_state();
            let parameters = task.scheduling_parameters.state();
            let lease = TurnLease {
                dequeued_position: last.global_position,
                owned_turns: writer.owned_turns,
            };
            &&& runner_after.past_uses() == runner_before.past_uses() + 1
            &&& last.event is Dequeued && last.event->Dequeued_core_index == core.index()
            &&& is_schedulable::<Memory, _, _, _, _>(core.machine(), after.identity, task)
            &&& parameters == (SchedulingParametersState {
                turn_lease: if parameters.relevant_turns.is_empty() {
                    None
                } else {
                    Some(lease)
                },
                ..enqueued.scheduling_parameters.state()
            })
            &&& writer.owned_turns.dom() == parameters.relevant_turns
            &&& forall|turn: AccessTurnLoc| #[trigger]
                last.event->Dequeued_serial_turns.contains(turn) ==> writer.owned_turns.index(turn)
                    == 1real
            &&& is_after_joining_address_spaces::<Memory, _>(
                table,
                enqueued.kernel_task.memory_capabilities,
            )
            &&& core.memory_capabilities() == table
            &&& wcontainers_logical_core::has_joined_every_address_space(copies, table)
            &&& exists|
                interrupter: Preempter::Interrupter,
                core_interrupter: Preempter::Interrupter,
                quantum: <Core::Preempter as CorePreempter>::Quantum,
                interrupt_flag: <Preempter::Interrupter as Interrupter>::InterruptFlag,
                memory_writer: MemoryWriterOf<Memory>,
            |
                {
                    &&& #[trigger] interrupter.is_paired_with(interrupt_flag)
                    &&& task.preempter == enqueued.preempter.after_arm(interrupter)
                    &&& core_interrupter.is_paired_with(interrupt_flag)
                    &&& core.preempter()
                        == #[trigger] runner_before.logical_core().preempter().after_arm(
                        core_interrupter,
                        quantum,
                    )
                    &&& without_turns(memory_writer.writer_state()) == without_turns(
                        enqueued.kernel_task.memory_writer.writer_state(),
                    )
                    &&& #[trigger] wcontainers_kernel_core::is_after_run::<
                        Architecture,
                        Memory,
                        _,
                        _,
                    >(
                        task.kernel_task,
                        Task { memory_capabilities: table, memory_writer, ..enqueued.kernel_task },
                        copies,
                        precise_instruction_set,
                        interrupt_flag,
                        stop,
                    )
                }
        },
    }
}

/// Whether the memory capabilities have a fractionally owned address space that a logical core with these copies has yet to join.
pub open spec fn has_fractionally_owned_address_space_to_join<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(
    memory_capabilities: MemoryCapabilities,
    copies: wcontainers_logical_core::TranslationLookasideBuffer<Memory, MemoryCapabilities>,
) -> bool {
    exists|start: u64|
        {
            let own = memory_capabilities.configs().index(start);
            &&& #[trigger] memory_capabilities.state().contains_key(start)
            &&& !copies.contains_key(memory_capabilities.state().index(start))
            &&& own.fraction + memory_capabilities.unowned_fraction(own.identity) < 1real
        }
}

/// Whether the memory capabilities differ at most in joined logical cores and the contents of fractionally owned address spaces.
pub open spec fn is_after_joining_address_spaces<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(after: MemoryCapabilities, before: MemoryCapabilities) -> bool {
    &&& after.state() == before.state()
    &&& after.allocation_accounting() == before.allocation_accounting()
    &&& forall|identity: wcontainers_capability_table::CapabilityConfigLoc| #[trigger]
        after.unowned_fraction(identity) == before.unowned_fraction(identity)
    &&& forall|start: u64| #[trigger]
        before.configs().contains_key(start) ==> {
            let own_after = after.configs().index(start);
            let own_before = before.configs().index(start);
            &&& own_after.identity == own_before.identity
            &&& own_after.fraction == own_before.fraction
            &&& own_before.fraction == 1real
                ==> wcontainers_logical_core::keeps_memory_shards_and_capability::<Memory, _>(
                own_before.config,
                own_after.config,
            )
        }
}

/// The state of the memory writer with no fraction of any access turn's ownership.
pub open spec fn without_turns(writer_state: MemoryWriterState) -> MemoryWriterState {
    MemoryWriterState { owned_turns: Map::empty(), ..writer_state }
}

/// Whether the caller's log gained exactly this event.
pub open spec fn adds_event<Task>(
    after: SchedulerState<Task>,
    before: SchedulerState<Task>,
    event: SchedulerEvent<Task>,
) -> bool {
    let last = after.events.last();
    &&& after == (SchedulerState { events: before.events.push(last), ..before })
    &&& last.event == event
    &&& forall|index: int|
        0 <= index < before.events.len() ==> (#[trigger] before.events[index]).global_position
            < last.global_position
}

/// Whether the log has every event of the caller's log.
pub open spec fn are_events_of_log<Task>(
    state: SchedulerState<Task>,
    log: Seq<SchedulerEvent<Task>>,
) -> bool {
    let events = state.events;
    &&& forall|index: int|
        0 <= index < events.len() ==> (#[trigger] events[index]).global_position < log.len()
            && log[events[index].global_position as int] == events[index].event
    &&& state.ownership_fraction == 1real ==> forall|position: nat|
        #![trigger log[position as int]]
        position < log.len() ==> exists|index: int|
            0 <= index < events.len() && #[trigger] events[index] == (LoggedEvent {
                global_position: position,
                event: log[position as int],
            })
}

/// Whether the scheduler has the task of the event at `enqueued_position` when the event at `position` happens.
pub open spec fn has_task_at<Task>(
    log: Seq<SchedulerEvent<Task>>,
    enqueued_position: int,
    position: int,
) -> bool {
    &&& 0 <= enqueued_position < position
    &&& log[enqueued_position] is Enqueued
    &&& forall|earlier: int|
        0 <= earlier < position && (#[trigger] log[earlier]) is Dequeued
            ==> log[earlier]->Dequeued_enqueued_position != enqueued_position
}

/// Whether the task dequeued at `dequeued_position` has its access turns when the event at `position` happens.
pub open spec fn has_turns_at<Task>(
    log: Seq<SchedulerEvent<Task>>,
    dequeued_position: int,
    position: int,
) -> bool {
    &&& 0 <= dequeued_position < position
    &&& log[dequeued_position] is Dequeued
    &&& forall|earlier: int|
        0 <= earlier < position ==> #[trigger] log[earlier] != (SchedulerEvent::TurnsReceived {
            dequeued_position: dequeued_position as nat,
        })
}

/// Whether the access ordering of the access turn is `Serial` when the event at `position` happens.
pub open spec fn is_serial_turn_at<Task>(
    log: Seq<SchedulerEvent<Task>>,
    turn: AccessTurnLoc,
    position: int,
) -> bool {
    exists|set_position: int|
        {
            &&& 0 <= set_position < position
            &&& #[trigger] log[set_position] == (SchedulerEvent::AccessOrderingSet {
                turn,
                access_ordering: AccessOrdering::Serial,
            })
            &&& forall|later: int|
                set_position < later < position ==> #[trigger] log[later] != (
                SchedulerEvent::AccessOrderingSet {
                    turn,
                    access_ordering: AccessOrdering::Parallel,
                })
        }
}

/// Whether the task may have its access turns at the same time as the task dequeued at `dequeued_position`, when the event at `position` happens.
pub open spec fn may_have_turns_together<KernelTask, Parameters: SchedulingParameters, Preempter>(
    log: Seq<SchedulerEvent<SchedulableTask<KernelTask, Parameters, Preempter>>>,
    task: SchedulableTask<KernelTask, Parameters, Preempter>,
    dequeued_position: int,
    position: int,
) -> bool {
    let dequeued = log[dequeued_position];
    forall|turn: AccessTurnLoc| #[trigger]
        task.scheduling_parameters.state().relevant_turns.contains(turn)
            && dequeued->Dequeued_task.scheduling_parameters.state().relevant_turns.contains(turn)
            ==> {
            &&& !is_serial_turn_at(log, turn, position)
            &&& !dequeued->Dequeued_serial_turns.contains(turn)
        }
}

/// Whether the scheduler may dequeue the task of the event at `enqueued_position` for the logical core when the event at `position` happens.
pub open spec fn may_be_dequeued_at<KernelTask, Preempter>(
    log: Seq<SchedulerEvent<SchedulableTask<KernelTask, impl SchedulingParameters, Preempter>>>,
    enqueued_position: int,
    core_index: CoreIndex,
    position: int,
) -> bool {
    let task = log[enqueued_position]->Enqueued_task;
    &&& has_task_at(log, enqueued_position, position)
    &&& task.scheduling_parameters.state().allowed_cores.contains(core_index)
    &&& forall|dequeued_position: int| #[trigger]
        has_turns_at(log, dequeued_position, position) ==> may_have_turns_together(
            log,
            task,
            dequeued_position,
            position,
        )
}

/// Whether the events before `position` allow the event there.
pub open spec fn is_possible_event_at<KernelTask, Preempter>(
    log: Seq<SchedulerEvent<SchedulableTask<KernelTask, impl SchedulingParameters, Preempter>>>,
    position: int,
) -> bool {
    match log[position] {
        SchedulerEvent::Dequeued { enqueued_position, task, core_index, serial_turns } => {
            &&& may_be_dequeued_at(log, enqueued_position as int, core_index, position)
            &&& log[enqueued_position as int]->Enqueued_task == task
            &&& serial_turns == task.scheduling_parameters.state().relevant_turns.filter(
                |turn: AccessTurnLoc| is_serial_turn_at(log, turn, position),
            )
        },
        SchedulerEvent::NothingDequeued { core_index, skipped_tasks } => forall|
            enqueued_position: int,
        | #[trigger]
            may_be_dequeued_at(log, enqueued_position, core_index, position)
                ==> skipped_tasks.contains(log[enqueued_position]->Enqueued_task),
        SchedulerEvent::TurnsReceived { dequeued_position } => has_turns_at(
            log,
            dequeued_position as int,
            position,
        ),
        SchedulerEvent::ParallelAccessTurnCreated { .. } => !log.take(position).contains(
            log[position],
        ),
        SchedulerEvent::AccessOrderingSet { turn, .. } => log.take(position).contains(
            SchedulerEvent::ParallelAccessTurnCreated { turn },
        ),
        SchedulerEvent::Enqueued { .. } => true,
    }
}

} // verus!
