//! An executor whose executions a container's interrupter reaches, through each execution's own interrupter.
//!
//! The kernel keeps the interrupter of the turn it runs to itself, so the runtime keeps a share of each one too.

use std::ops::Range;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use wcontainers_abi::{CpuError, Permissions, ThreadId};
use wcontainers_behavior_source::BehaviorSource;
use wcontainers_executor::{ExecutionInterrupter, Executor, PageTableOf, PerThreadWatch};
use wcontainers_processor_architecture::{MemorySink, MemorySnapshot, ProcessorArchitecture};

/// The executor `E`, each of whose executions an [`InterruptSlot`] can end from any host thread.
pub struct Interruptible<E: Executor> {
    executor: E,
    slot: Arc<InterruptSlot<E::Interrupter>>,
}

/// Where a runner's executor keeps the interrupter of the execution it runs, and whether its run is to end.
pub(crate) struct InterruptSlot<I> {
    state: Mutex<SlotState<I>>,
}

struct SlotState<I> {
    /// Whether every execution until the slot is lowered ends at once.
    raised: bool,
    /// The interrupter of the execution prepared last.
    running: Option<Arc<I>>,
}

/// An execution's interrupter, shared by the kernel and the runtime.
pub struct SharedInterrupter<I>(Arc<I>);

impl<I: ExecutionInterrupter> ExecutionInterrupter for SharedInterrupter<I> {
    fn interrupt(&self) {
        self.0.interrupt();
    }
}

impl<I: ExecutionInterrupter> InterruptSlot<I> {
    fn new() -> Self {
        Self {
            state: Mutex::new(SlotState {
                raised: false,
                running: None,
            }),
        }
    }

    fn state(&self) -> MutexGuard<'_, SlotState<I>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Keeps the interrupter of an execution about to run, which ends at once if the slot is raised.
    fn keep(&self, interrupter: Arc<I>) {
        let mut state = self.state();
        if state.raised {
            interrupter.interrupt();
        }
        state.running = Some(interrupter);
    }

    /// Ends the execution running, and every later one until the slot is lowered.
    pub(crate) fn raise(&self) {
        let mut state = self.state();
        state.raised = true;
        if let Some(running) = &state.running {
            running.interrupt();
        }
    }

    /// Lets executions run again, once the run they were ended for is over.
    pub(crate) fn lower(&self) {
        let mut state = self.state();
        state.raised = false;
        state.running = None;
    }
}

impl<E: Executor> Interruptible<E> {
    /// Returns `executor` with a slot of its own.
    pub fn new(executor: E) -> Self {
        Self {
            executor,
            slot: Arc::new(InterruptSlot::new()),
        }
    }

    /// Returns the slot that ends this executor's executions.
    pub(crate) fn slot(&self) -> Arc<InterruptSlot<E::Interrupter>> {
        Arc::clone(&self.slot)
    }
}

impl<E: Executor> BehaviorSource for Interruptible<E> {
    type Architecture = E::Architecture;
    type Error = E::Error;

    fn execute_single_instruction_in_place(
        &mut self,
        processor: &mut <E::Architecture as ProcessorArchitecture>::ProcessorState,
        memory: MemorySnapshot<'_, '_, E::Architecture>,
        mutation_hook: &mut impl MemorySink<E::Architecture>,
    ) -> Result<(), E::Error> {
        self.executor
            .execute_single_instruction_in_place(processor, memory, mutation_hook)
    }
}

impl<E: Executor> Executor for Interruptible<E> {
    type TranslatorConfig = E::TranslatorConfig;
    type GuestMemory = E::GuestMemory;
    type Interrupter = SharedInterrupter<E::Interrupter>;
    type Execution<'execution>
        = E::Execution<'execution>
    where
        Self: 'execution;
    type CreateGuestMemoryError = E::CreateGuestMemoryError;

    fn create_guest_memory(
        &self,
    ) -> Result<(E::GuestMemory, PageTableOf<E>), E::CreateGuestMemoryError> {
        self.executor.create_guest_memory()
    }

    /// Prepares `E`'s execution and keeps a share of its interrupter in the slot.
    fn prepare_execution<'execution>(
        &'execution mut self,
        processor: wcontainers_executor::ProcessorStateOf<E>,
        memory: &'execution E::GuestMemory,
    ) -> (E::Execution<'execution>, SharedInterrupter<E::Interrupter>) {
        let (execution, interrupter) = self.executor.prepare_execution(processor, memory);
        let interrupter = Arc::new(interrupter);
        self.slot.keep(Arc::clone(&interrupter));
        (execution, SharedInterrupter(interrupter))
    }
}

impl<E: PerThreadWatch> PerThreadWatch for Interruptible<E> {
    fn set_thread_permissions(
        &mut self,
        thread: ThreadId,
        range: Range<u64>,
        allowed: Permissions,
    ) -> Result<(), CpuError> {
        self.executor.set_thread_permissions(thread, range, allowed)
    }
}

#[cfg(test)]
mod tests {
    use std::borrow::Cow;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use wcontainers_abi::{CpuError, LOWEST_ADDRESS, PAGE_SIZE, Permissions, ThreadId};
    use wcontainers_behavior_source::BehaviorSource;
    use wcontainers_executor::{ExecutionInterrupter, PerThreadWatch};
    use wcontainers_executor_unicorn::standin::StandIn;
    use wcontainers_processor_architecture::{MemoryDelta, MemorySnapshot};
    use wcontainers_processor_architecture_arm64::{
        DataAccess, INSTRUCTION_SIZE, InstructionFetch, PagePermission, Processor, ZERO_PROCESSOR,
    };

    use super::{InterruptSlot, Interruptible, SharedInterrupter};

    /// `ADD X0, X0, #1`, as the Arm Architecture Reference Manual encodes ADD (immediate) of 64 bits.
    const ADD_ONE_TO_X0: u32 = 0x9100_0400;

    /// What X0 holds before the addition.
    const BEFORE: u64 = 41;

    /// An execution's interrupter that counts how many times it is used.
    #[derive(Default)]
    struct Counted(AtomicUsize);

    impl Counted {
        fn times(&self) -> usize {
            self.0.load(Ordering::SeqCst)
        }
    }

    impl ExecutionInterrupter for Counted {
        fn interrupt(&self) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    /// Returns an interrupter that counts, and the share of it a slot keeps.
    fn counted() -> (Arc<Counted>, Arc<Counted>) {
        let interrupter = Arc::new(Counted::default());
        (Arc::clone(&interrupter), interrupter)
    }

    #[test]
    fn a_raise_ends_the_execution_running() {
        let slot = InterruptSlot::new();
        let (running, kept) = counted();
        slot.keep(kept);
        assert_eq!(running.times(), 0, "keeping alone ends nothing");
        slot.raise();
        assert_eq!(running.times(), 1);
    }

    #[test]
    fn an_execution_prepared_after_a_raise_ends_at_once() {
        let slot = InterruptSlot::new();
        slot.raise();
        let (later, kept) = counted();
        slot.keep(kept);
        assert_eq!(later.times(), 1);
    }

    #[test]
    fn a_lowered_slot_lets_the_next_execution_run() {
        let slot = InterruptSlot::new();
        slot.raise();
        slot.lower();
        let (next, kept) = counted();
        slot.keep(kept);
        assert_eq!(next.times(), 0);
    }

    #[test]
    fn a_raise_after_the_slot_is_lowered_reaches_no_execution_of_the_run_that_ended() {
        let slot = InterruptSlot::new();
        let (ended, kept) = counted();
        slot.keep(kept);
        slot.lower();
        slot.raise();
        assert_eq!(ended.times(), 0);
    }

    #[test]
    fn the_shared_interrupter_uses_the_execution_s_own() {
        let (own, shared) = counted();
        SharedInterrupter(shared).interrupt();
        assert_eq!(own.times(), 1);
    }

    #[test]
    fn a_thread_watch_is_asked_of_the_executor_within() {
        let mut executor = Interruptible::new(StandIn::new());
        // The stand-in has no watch of its own: the kernel watches a thread itself.
        assert_eq!(
            executor.set_thread_permissions(
                ThreadId(0),
                LOWEST_ADDRESS..LOWEST_ADDRESS + PAGE_SIZE,
                Permissions::READ
            ),
            Err(CpuError::NotSupported)
        );
    }

    #[test]
    fn one_instruction_runs_on_the_executor_within() {
        let mut executor = Interruptible::new(StandIn::new());
        let code = ADD_ONE_TO_X0.to_le_bytes();
        let memory = [
            MemoryDelta::ValueAssignment {
                start: LOWEST_ADDRESS,
                bytes: Cow::Borrowed(&code),
            },
            MemoryDelta::PermissionAssignment {
                addresses: LOWEST_ADDRESS..LOWEST_ADDRESS + PAGE_SIZE,
                permission: PagePermission::Mapped {
                    data_access: DataAccess::ReadOnly,
                    instruction_fetch: InstructionFetch::Allowed,
                },
            },
        ];
        let mut processor: Processor<()> = Processor {
            program_counter: LOWEST_ADDRESS,
            ..ZERO_PROCESSOR
        };
        processor.general_purpose_registers[0] = BEFORE;
        executor
            .execute_single_instruction_in_place(
                &mut processor,
                MemorySnapshot { mutations: &memory },
                &mut Vec::new(),
            )
            .expect("the stand-in runs an addition");
        assert_eq!(processor.general_purpose_registers[0], BEFORE + 1);
        assert_eq!(processor.program_counter, LOWEST_ADDRESS + INSTRUCTION_SIZE);
        assert_eq!(processor.exception, None);
    }
}
