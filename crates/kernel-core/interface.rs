#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use thiserror::Error;
use vstd::prelude::*;
use wcontainers_address_space::{AddressSpace, AddressSpaceCapability as _, AddressSpaceSource};
use wcontainers_capability_table::CapabilityTable as _;
use wcontainers_core_account::{AddressSpaceAccount as _, CoreAccount as _};
use wcontainers_core_preempter::CorePreempter;
use wcontainers_infallible_waker::InfallibleWaker;
use wcontainers_interrupter::Interrupter;
use wcontainers_logical_core::LogicalCore as _;
use wcontainers_machine_owned::MachineOwned as _;
use wcontainers_memory::{Memory as _, MemoryWriterOf, UnattachedAllocation as _};
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_write_logs::allocation_ownership::AddressSpaceToken as _;
use wcontainers_memory_write_logs::memory_allocation::{AccessTurnLoc, MemoryAllocationIdentifier};
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_processor::Processor as _;
use wcontainers_volatile_bytes::VolatileBytes as _;

verus! {

/// The part of a kernel that makes the task runners of a machine.
pub trait KernelCore<Machine: wcontainers_machine::Machine<Self::MemoryCapabilities>> {
    type MemoryCapabilities: MemoryCapabilityTable<Machine::Memory> + Send;

    type TaskRunner: TaskRunner<
        Machine::Memory,
        Self::MemoryCapabilities,
        <Machine::Processor as wcontainers_processor::Processor<
            Machine::Memory,
            Self::MemoryCapabilities,
        >>::Core,
    > + Send;

    /// Makes a task runner for each logical core of the machine's processor.
    fn make_task_runners(machine: Machine) -> (made: Result<
        Vec<Self::TaskRunner>,
        MakeTaskRunnersError<
            <Machine::Processor as wcontainers_processor::Processor<
                Machine::Memory,
                Self::MemoryCapabilities,
            >>::IntoCoresError,
        >,
    >)
        ensures
            made matches Ok(runners) ==> {
                &&& runners@.map_values(
                    |runner: Self::TaskRunner| runner.logical_core().index(),
                ).to_set() == machine.processor().core_indices()
                &&& forall|position: int|
                    0 <= position < runners@.len() ==> {
                        &&& (#[trigger] runners@[position]).logical_core().machine()
                            == machine.machine()
                        &&& runners@[position].logical_core().allocation_log_sequence().len() == 0
                        &&& runners@[position].logical_core().preempter().bound_core_index()
                            == runners@[position].logical_core().index()
                        &&& runners@[position].address_space_source().machine() == machine.machine()
                        &&& wcontainers_core_account::is_new_core_account(
                            runners@[position].address_space_source().core_account(),
                            machine.memory().allocation_accounting(),
                            runners@[position].logical_core().index(),
                        )
                    }
            },
        no_unwind
    ;
}

/// A view over a logical core that is scoped to running tasks.
pub trait TaskRunner<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    Core: wcontainers_logical_core::LogicalCore<Memory, MemoryCapabilities>,
>: Sized {
    /// What the runner's logical core makes address spaces from.
    type AddressSpaceSource: AddressSpaceSource<
        Memory,
        AddressSpace = MemoryCapabilities::AddressSpace,
    >;

    spec fn logical_core(&self) -> Core;

    spec fn address_space_source(&self) -> Self::AddressSpaceSource;

    /// How many times a caller has run a task on the runner or mutably borrowed from it.
    spec fn past_uses(&self) -> nat;

    fn borrow_address_space_source_mut(&mut self) -> (source: &mut Self::AddressSpaceSource)
        ensures
            *source == old(self).address_space_source(),
            *final(source) == final(self).address_space_source(),
            final(self).logical_core() == old(self).logical_core(),
            final(self).past_uses() == old(self).past_uses() + 1,
        no_unwind
    ;

    /// Another runner of the same machine holds a logical core with a different number.
    proof fn lemma_index_is_unique(tracked &mut self, tracked other: &Self)
        requires
            old(self).logical_core().machine() == other.logical_core().machine(),
        ensures
            *final(self) == *old(self),
            final(self).logical_core().index() != other.logical_core().index(),
    ;

    /// Lends the logical core to be read and never changed, so that its own lemmas apply.
    proof fn borrow_logical_core(tracked &self) -> (tracked core: &Core)
        ensures
            *core == self.logical_core(),
    ;

    /// Reads the logical core's number, as the logical core's own `core_index` does.
    fn core_index(&self) -> (core_index: u64)
        ensures
            core_index as wcontainers_machine_owned::CoreIndex == self.logical_core().index(),
        no_unwind
    ;

    /// Reads the logical core's kind, as the logical core's own `kind` does.
    fn kind(&self) -> (kind: Core::Kind)
        ensures
            call_ensures(Core::kind, (&self.logical_core(),), kind),
        no_unwind
    ;

    /// Borrows the waker to wake when there is work for the logical core.
    fn waker(&self) -> (waker: &InfallibleWaker)
        ensures
            call_ensures(Core::waker, (&self.logical_core(),), waker),
        no_unwind
    ;

    /// Blocks until there may be work for the logical core.
    fn park(&self)
        ensures
            call_ensures(Core::park, (&self.logical_core(),), ()),
        no_unwind
    ;

    /// Runs the task on the logical core under the task's own memory writer, from the processor state saved in it until it stops, and returns why.
    fn run<
        Architecture: wcontainers_processor_architecture::ProcessorArchitecture,
        Flag: wcontainers_interrupter::InterruptFlag,
        Run: wcontainers_guest_executor::Execution<Architecture, Memory, Flag>,
        PreciseSet: wcontainers_precise_instruction_set::PreciseInstructionSet<Architecture>,
    >(
        &mut self,
        task: &mut Task<MemoryCapabilities, Architecture::ProcessorState, MemoryWriterOf<Memory>>,
        execution: Run,
        interrupter: <Core::Preempter as CorePreempter>::Interrupter,
        quantum: <Core::Preempter as CorePreempter>::Quantum,
        precise_instruction_set: &PreciseSet,
    ) -> (ran: wcontainers_guest_executor::Stop<Flag::InterruptReceipt>) where
        Architecture::PreciseInstruction: wcontainers_processor_architecture::InstructionBehavior<
            Architecture,
        >,
        <Core::Preempter as CorePreempter>::Interrupter: Interrupter<InterruptFlag = Flag>,

        requires
            interrupter.is_paired_with(execution.interrupt_flag()),
            interrupter.may_request_interrupt(),
            old(self).logical_core().preempter().bound_core_index() == old(
                self,
            ).logical_core().index(),
            old(self).address_space_source().core_account().core_index() == old(
                self,
            ).logical_core().index(),
            wcontainers_memory::allocation_log::has_accounted_for_all(
                old(self).logical_core().allocation_log_sequence(),
                old(self).address_space_source().core_account(),
            ),
            old(task).saved_processor_state is Some,
            old(self).logical_core().memory_capabilities() == old(task).memory_capabilities,
            wcontainers_logical_core::has_joined_every_address_space(
                old(self).logical_core().translation_lookaside_buffer(),
                old(task).memory_capabilities,
            ),
            forall|instruction: Architecture::Instruction|
                execution.supported_instructions().contains(
                    #[trigger] precise_instruction_set.pinned_behavior(instruction),
                ),
            wcontainers_logical_core::may_access_memory_capabilities(
                old(task).memory_writer.writer_state(),
                old(task).memory_capabilities,
            ),
        ensures
            final(self).past_uses() == old(self).past_uses() + 1,
            final(self).address_space_source() == old(self).address_space_source(),
            final(self).logical_core().index() == old(self).logical_core().index(),
            final(self).logical_core().machine() == old(self).logical_core().machine(),
            final(self).logical_core().allocation_log_sequence() == old(
                self,
            ).logical_core().allocation_log_sequence(),
            final(self).logical_core().preempter() == old(
                self,
            ).logical_core().preempter().after_arm(interrupter, quantum),
            final(self).logical_core().memory_capabilities() == old(task).memory_capabilities,
            wcontainers_logical_core::copies_only_through(
                old(self).logical_core().translation_lookaside_buffer(),
                final(self).logical_core().translation_lookaside_buffer(),
                old(task).memory_capabilities,
            ),
            is_after_run(
                *final(task),
                *old(task),
                final(self).logical_core().translation_lookaside_buffer(),
                *precise_instruction_set,
                execution.interrupt_flag(),
                ran,
            ),
        no_unwind
    ;

    /// Sets the task's memory capabilities the logical core reads through, as the logical core's own `set_memory_capabilities` does.
    fn set_memory_capabilities<'capabilities>(
        &mut self,
        memory_capabilities: &'capabilities MemoryCapabilities,
        address_spaces: &mut [&mut MemoryCapabilities::AddressSpace],
    ) -> (missing: Option<
        (
            u64,
            &'capabilities wcontainers_logical_core::AddressSpaceCapability<
                Memory,
                MemoryCapabilities,
            >,
        ),
    >)
        requires
            forall|core: &mut Core, spaces: &mut [&mut MemoryCapabilities::AddressSpace]|
                #![trigger call_requires(Core::set_memory_capabilities, (core, memory_capabilities, spaces))]
                *core == old(self).logical_core() && spaces@ == old(address_spaces)@
                    ==> call_requires(
                    Core::set_memory_capabilities,
                    (core, memory_capabilities, spaces),
                ),
        ensures
            final(self).past_uses() == old(self).past_uses(),
            final(self).address_space_source() == old(self).address_space_source(),
            exists|core: &mut Core, spaces: &mut [&mut MemoryCapabilities::AddressSpace]|
                #![trigger call_ensures(Core::set_memory_capabilities, (core, memory_capabilities, spaces), missing)]
                *core == old(self).logical_core() && *final(core) == final(self).logical_core()
                    && spaces@ == old(address_spaces)@ && final(spaces)@ == final(address_spaces)@
                    && call_ensures(
                    Core::set_memory_capabilities,
                    (core, memory_capabilities, spaces),
                    missing,
                ),
        no_unwind
    ;

    /// Lends bytes from an address for reading as the logical core's own `borrow_for_read` does.
    fn borrow_for_read<'memory>(
        &'memory mut self,
        address: u64,
        length: u64,
        access: wcontainers_memory_shard::Access,
    ) -> (borrowed: Result<
        Core::ReadOnlyBytes<'memory>,
        wcontainers_logical_core::BorrowForReadError,
    >)
        requires
            forall|core: &mut Core|
                #![trigger call_requires(Core::borrow_for_read, (core, address, length, access))]
                *core == old(self).logical_core() ==> call_requires(
                    Core::borrow_for_read,
                    (core, address, length, access),
                ),
        ensures
            final(self).address_space_source() == old(self).address_space_source(),
            exists|core: &mut Core|
                #![trigger call_ensures(Core::borrow_for_read, (core, address, length, access), borrowed)]
                *core == old(self).logical_core() && *final(core) == final(self).logical_core()
                    && call_ensures(
                    Core::borrow_for_read,
                    (core, address, length, access),
                    borrowed,
                ),
        no_unwind
    ;

    /// Lends bytes from an address for writing as the logical core's own `borrow_for_write` does.
    fn borrow_for_write<'memory>(&'memory mut self, address: u64, length: u64) -> (borrowed: Result<
        Core::WritableBytes<'memory>,
        wcontainers_logical_core::BorrowForWriteError,
    >)
        requires
            forall|core: &mut Core|
                #![trigger call_requires(Core::borrow_for_write, (core, address, length))]
                *core == old(self).logical_core() ==> call_requires(
                    Core::borrow_for_write,
                    (core, address, length),
                ),
        ensures
            final(self).past_uses() == old(self).past_uses() + 1,
            final(self).address_space_source() == old(self).address_space_source(),
            exists|core: &mut Core|
                #![trigger call_ensures(Core::borrow_for_write, (core, address, length), borrowed)]
                *core == old(self).logical_core() && *final(core) == final(self).logical_core()
                    && call_ensures(Core::borrow_for_write, (core, address, length), borrowed),
        no_unwind
    ;

    /// Takes the memory shards over each address space's ranges out of the logical core's row of it, dropping its old copies of them.
    fn invalidate_translation_lookaside_buffer(
        &mut self,
        address_spaces: &mut [wcontainers_logical_core::AddressSpaceRanges<
            '_,
            MemoryCapabilities::AddressSpace,
        >],
    )
        requires
            forall|
                core: &mut Core,
                spaces: &mut [wcontainers_logical_core::AddressSpaceRanges<
                    '_,
                    MemoryCapabilities::AddressSpace,
                >],
            |
                #![trigger call_requires(Core::invalidate_translation_lookaside_buffer, (core, spaces))]
                *core == old(self).logical_core() && spaces@ == old(address_spaces)@
                    ==> call_requires(
                    Core::invalidate_translation_lookaside_buffer,
                    (core, spaces),
                ),
        ensures
            final(self).address_space_source() == old(self).address_space_source(),
            exists|
                core: &mut Core,
                spaces: &mut [wcontainers_logical_core::AddressSpaceRanges<
                    '_,
                    MemoryCapabilities::AddressSpace,
                >],
            |
                #![trigger call_ensures(Core::invalidate_translation_lookaside_buffer, (core, spaces), ())]
                *core == old(self).logical_core() && *final(core) == final(self).logical_core()
                    && spaces@ == old(address_spaces)@ && final(spaces)@ == final(address_spaces)@
                    && call_ensures(
                    Core::invalidate_translation_lookaside_buffer,
                    (core, spaces),
                    (),
                ),
        no_unwind
    ;

    /// Allocates `length` bytes on the runner's logical core and places all of them in the address space at the address, or places nothing when it fails.
    #[allow(reviewable::proof_only_argument, reason = "an access turn exists only in proofs")]
    fn allocate_and_place(
        &mut self,
        memory_writer: &mut MemoryWriterOf<Memory>,
        address_space: &mut MemoryCapabilities::AddressSpace,
        address: u64,
        length: u64,
        access_turn: Ghost<AccessTurnLoc>,
        permissions: wcontainers_memory_shard::MemoryPermissions,
    ) -> (placed: Result<(), wcontainers_address_space::MemoryError>)
        requires
            old(memory_writer).writer_state().belongs_to(
                old(address_space).capability().identity(),
            ),
            old(address_space).relevant_turns().contains(access_turn@),
            old(address_space).machine() == old(self).logical_core().machine(),
            old(address_space).account().accounting() == old(
                self,
            ).address_space_source().core_account().accounting(),
            old(address_space).is_unchanged_since_last_accounting(),
        ensures
            final(self).address_space_source().machine() == old(
                self,
            ).address_space_source().machine(),
            final(self).address_space_source().core_account().accounting() == old(
                self,
            ).address_space_source().core_account().accounting(),
            final(self).address_space_source().core_account().core_index() == old(
                self,
            ).address_space_source().core_account().core_index(),
            forall|allocation: MemoryAllocationIdentifier| #[trigger]
                wcontainers_memory::allocation_log::fraction_not_accounted_for(
                    final(self).logical_core().allocation_log_sequence(),
                    final(self).address_space_source().core_account(),
                    allocation,
                ) == wcontainers_memory::allocation_log::fraction_not_accounted_for(
                    old(self).logical_core().allocation_log_sequence(),
                    old(self).address_space_source().core_account(),
                    allocation,
                ),
            final(address_space).is_unchanged_since_last_accounting(),
            placed matches Err(wcontainers_address_space::MemoryError::OutsideAddressSpace)
                ==> address + length > old(address_space).capability().length(),
            placed matches Err(wcontainers_address_space::MemoryError::Overlap) ==> exists|
                start: u64,
            | #[trigger]
                old(address_space).state().contains_key(start) && (start == address || start
                    < address + length && address < start + old(address_space).state().index(
                    start,
                ).backing.spec_view_target().length),
            placed is Err ==> {
                ||| final(self).logical_core() == old(self).logical_core()
                    && final(memory_writer).writer_state() == old(memory_writer).writer_state()
                ||| exists|error|
                    allocates(
                        old(self).logical_core(),
                        final(self).logical_core(),
                        length,
                        access_turn,
                        Err(error),
                    ) && final(memory_writer).writer_state() == old(memory_writer).writer_state()
                ||| exists|unattached: Memory::UnattachedAllocation, view: Memory::View, made|
                    allocates(old(self).logical_core(), made, length, access_turn, Ok(unattached))
                        && attaches::<Memory, MemoryCapabilities>(
                        unattached,
                        *old(memory_writer),
                        *final(memory_writer),
                        *old(address_space),
                        view,
                    ) && deallocates(
                        made,
                        final(self).logical_core(),
                        view.spec_view_target().attachment.ownership.allocation.identifier,
                    )
            },
            ({
                let before = *old(address_space);
                let after = *final(address_space);

                &&& after.capability() == before.capability()
                &&& after.presumed_translation_lookaside_buffers()
                    == before.presumed_translation_lookaside_buffers()
                &&& after.dropped_memory_shards() == before.dropped_memory_shards()
                &&& after.account().accounting() == before.account().accounting()
                &&& after.kept_membership_fraction() == before.kept_membership_fraction()
                &&& after.relevant_turns() == before.relevant_turns()
                &&& placed is Err ==> after.state() == before.state()
                &&& placed is Ok ==> {
                    &&& after.state().contains_key(address)
                    &&& after.state().remove(address) == before.state()
                    &&& after.state().index(address).permissions == permissions
                    &&& exists|unattached: Memory::UnattachedAllocation|
                        allocates(
                            old(self).logical_core(),
                            final(self).logical_core(),
                            length,
                            access_turn,
                            Ok(unattached),
                        ) && attaches::<Memory, MemoryCapabilities>(
                            unattached,
                            *old(memory_writer),
                            *final(memory_writer),
                            before,
                            after.state().index(address).backing,
                        )
                }
            }),
        no_unwind
    ;

    /// Ends an allocation that is attached to no address space on the runner's logical core, as the logical core's own `deallocate` does.
    fn destroy_allocation(&mut self, unattached: Memory::UnattachedAllocation)
        requires
            unattached.ownership().allocation.identifier.machine == old(
                self,
            ).logical_core().machine(),
            unattached.ownership().ownership_fraction == 1real,
        ensures
            final(self).address_space_source() == old(self).address_space_source(),
            deallocates(
                old(self).logical_core(),
                final(self).logical_core(),
                unattached.ownership().allocation.identifier,
            ),
        no_unwind
    ;
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum MakeTaskRunnersError<IntoCoresError> {
    #[error(transparent)]
    IntoCores(IntoCoresError),
    #[error("no memory is left for the task runners")]
    OutOfMemory,
}

/// An individual thread of execution, with its own set of capabilities.
pub struct Task<MemoryCapabilities, ProcessorState, MemoryWriter> {
    pub memory_capabilities: MemoryCapabilities,
    /// The registers of the processor as they were saved when a task last stopped running.
    pub saved_processor_state: Option<ProcessorState>,
    /// The memory writer that the task's writes are made under.
    pub memory_writer: MemoryWriter,
}

/// Whether a run through the translation lookaside buffer made this change to the task and ended in the stop.
pub open spec fn is_after_run<
    Architecture: wcontainers_processor_architecture::ProcessorArchitecture,
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    Flag: wcontainers_interrupter::InterruptFlag,
>(
    after: Task<MemoryCapabilities, Architecture::ProcessorState, MemoryWriterOf<Memory>>,
    before: Task<MemoryCapabilities, Architecture::ProcessorState, MemoryWriterOf<Memory>>,
    translation_lookaside_buffer: wcontainers_logical_core::TranslationLookasideBuffer<
        Memory,
        MemoryCapabilities,
    >,
    precise_instruction_set: impl wcontainers_precise_instruction_set::PreciseInstructionSet<
        Architecture,
    >,
    interrupt_flag: Flag,
    stopped: wcontainers_guest_executor::Stop<Flag::InterruptReceipt>,
) -> bool where
    Architecture::PreciseInstruction: wcontainers_processor_architecture::InstructionBehavior<
        Architecture,
    >,
 {
    &&& after.memory_capabilities == before.memory_capabilities
    &&& after.saved_processor_state is Some
    &&& stopped matches wcontainers_guest_executor::Stop::Interrupt(interrupt_receipt)
        ==> interrupt_flag.was_interrupted(interrupt_receipt)
    &&& wcontainers_guest_executor::executes(
        precise_instruction_set,
        translation_lookaside_buffer,
        before.memory_capabilities,
        after.saved_processor_state->Some_0,
        before.saved_processor_state->Some_0,
        after.memory_writer.writer_state(),
        before.memory_writer.writer_state(),
        stopped,
    )
}

/// Whether a call of the logical core's `allocate` took it from `before` to `after` and gave what was allocated.
#[verifier::prophetic]
pub open spec fn allocates<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    Core: wcontainers_logical_core::LogicalCore<Memory, MemoryCapabilities>,
>(
    before: Core,
    after: Core,
    length: u64,
    access_turn: Ghost<AccessTurnLoc>,
    allocated: Result<Memory::UnattachedAllocation, Memory::AllocateError>,
) -> bool {
    exists|core: &mut Core|
        #![trigger call_ensures(Core::allocate, (core, length, access_turn), allocated)]
        *core == before && *final(core) == after && call_ensures(
            Core::allocate,
            (core, length, access_turn),
            allocated,
        )
}

/// Whether the allocation's own `attach` to the address space took the memory writer from `writer_before` to `writer_after` and gave the view.
#[verifier::prophetic]
pub open spec fn attaches<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(
    unattached: Memory::UnattachedAllocation,
    writer_before: MemoryWriterOf<Memory>,
    writer_after: MemoryWriterOf<Memory>,
    address_space: MemoryCapabilities::AddressSpace,
    view: Memory::View,
) -> bool {
    exists|
        memory_writer: &mut MemoryWriterOf<Memory>,
        token: Tracked<
            &<MemoryWriterOf<
                Memory,
            > as wcontainers_memory_write_logs::memory_writer::MemoryWriter>::AddressSpaceToken,
        >,
    |
        #![trigger call_ensures(<Memory::UnattachedAllocation as wcontainers_memory::UnattachedAllocation>::attach, (unattached, memory_writer, token), view)]
        {
            &&& *memory_writer == writer_before
            &&& *final(memory_writer) == writer_after
            &&& token@.identity() == address_space.capability().identity()
            &&& call_ensures(
                <Memory::UnattachedAllocation as wcontainers_memory::UnattachedAllocation>::attach,
                (unattached, memory_writer, token),
                view,
            )
        }
}

/// Whether a call of the logical core's `deallocate` on the allocation took it from `before` to `after`.
#[verifier::prophetic]
pub open spec fn deallocates<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    Core: wcontainers_logical_core::LogicalCore<Memory, MemoryCapabilities>,
>(before: Core, after: Core, allocation: MemoryAllocationIdentifier) -> bool {
    exists|core: &mut Core, unattached: Memory::UnattachedAllocation|
        #![trigger call_ensures(Core::deallocate, (core, unattached), ())]
        *core == before && *final(core) == after && unattached.ownership().allocation.identifier
            == allocation && call_ensures(Core::deallocate, (core, unattached), ())
}

} // verus!
