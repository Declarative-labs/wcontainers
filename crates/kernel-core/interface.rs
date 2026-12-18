#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use thiserror::Error;
use vstd::prelude::*;
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_address_space::AddressSpace as _;
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_capability_table::CapabilityTable as _;
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_logical_core::LogicalCore as _;
use wcontainers_machine_owned::MachineOwned;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_processor::Processor as _;
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_volatile_bytes::VolatileBytes as _;
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_volatile_bytes::memory_allocation::MemoryAllocationIdentifier;

verus! {

/// All of a kernel except its userspace ABI.
pub trait KernelCore<Machine: wcontainers_machine::Machine<Self::MemoryCapabilities>>: KernelMemory<
    Machine,
> {
    type CreateTaskError;

    type TaskRunner: TaskRunner<
        Machine::Memory,
        Self::MemoryCapabilities,
        <Machine::Processor as wcontainers_processor::Processor<
            Machine::Memory,
            Self::MemoryCapabilities,
        >>::Core,
        Machine,
        Self,
    > + Send;

    /// Makes a kernel core from the machine and a task runner for each logical core of its processor.
    fn new(machine: Machine) -> (made: Result<
        (Self, Vec<Self::TaskRunner>),
        NewError<
            <Machine::Processor as wcontainers_processor::Processor<
                Machine::Memory,
                Self::MemoryCapabilities,
            >>::IntoCoresError,
        >,
    >) where Self: Sized
        requires
            <Self::MemoryCapabilities>::type_requirements(),
            <<Self::MemoryCapabilities as MemoryCapabilityTable<
                Machine::Memory,
            >>::AddressSpace>::type_requirements(),
        ensures
            made matches Ok((made, runners)) ==> {
                &&& made.machine() == machine.machine()
                &&& made.address_spaces().is_empty()
                &&& forall|allocation: MemoryAllocationIdentifier| #[trigger]
                    made.expected_allocation_share(allocation) == address_spaces_allocation_share::<
                        Machine::Memory,
                        _,
                        _,
                    >(made.address_spaces(), allocation)
                &&& runners@.map_values(
                    |runner: Self::TaskRunner| runner.logical_core().index(),
                ).to_set() == machine.processor().core_indices()
                &&& forall|position: int|
                    0 <= position < runners@.len() ==> {
                        &&& (#[trigger] runners@[position]).logical_core().machine()
                            == machine.machine()
                        &&& runners@[position].logical_core().allocation_log_sequence().len() == 0
                    }
            },
        no_unwind
    ;

    fn create_task<ProcessorState>(&mut self) -> (created: Result<
        Task<Self::MemoryCapabilities, ProcessorState>,
        Self::CreateTaskError,
    >)
        ensures
            final(self).machine() == old(self).machine(),
            final(self).address_spaces() == old(self).address_spaces(),
            final(self).destroyed_capabilities() == old(self).destroyed_capabilities(),
            forall|allocation: MemoryAllocationIdentifier| #[trigger]
                final(self).expected_allocation_share(allocation) == old(
                    self,
                ).expected_allocation_share(allocation),
            created matches Ok(task) ==> holds_no_memory(task.memory_capabilities),
            created matches Ok(task) ==> task.memory_capabilities.machine() == old(self).machine(),
            created matches Ok(task) ==> {
                &&& task.memory_writer.writer_logs@.write_log_sequence().len() == 0
                &&& task.memory_writer.writer_logs@.identifiers().dom().is_empty()
            },
        no_unwind
    ;
}

/// A view over a logical core that is scoped to running tasks.
pub trait TaskRunner<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    Core: wcontainers_logical_core::LogicalCore<Memory, MemoryCapabilities>,
    Machine: wcontainers_machine::Machine<MemoryCapabilities, Memory = Memory>,
    Kernel: KernelMemory<Machine, MemoryCapabilities = MemoryCapabilities> + ?Sized,
>: Sized {
    spec fn logical_core(&self) -> Core;

    /// The answer of the last `lemma_account_for_stop` on this runner, while only operations that keep it have run on it since.
    spec fn last_stop_is_accounted_for(&self) -> bool;

    /// Counts the runner's stop accounted for when the address spaces hold the share of each allocation that the kernel core counts.
    proof fn lemma_account_for_stop(tracked &mut self, tracked kernel: &Kernel)
        requires
            kernel.machine() == old(self).logical_core().machine(),
        ensures
            final(self).logical_core() == old(self).logical_core(),
            final(self).last_stop_is_accounted_for() == forall|
                allocation: MemoryAllocationIdentifier,
            | #[trigger]
                kernel.expected_allocation_share(allocation) == address_spaces_allocation_share::<
                    Machine::Memory,
                    _,
                    _,
                >(kernel.address_spaces(), allocation),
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
            core_index as wcontainers_address_space::CoreIndex == self.logical_core().index(),
        no_unwind
    ;

    /// Reads the logical core's kind, as the logical core's own `kind` does.
    fn kind(&self) -> (kind: Core::Kind)
        ensures
            call_ensures(Core::kind, (&self.logical_core(),), kind),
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
        task: &mut Task<MemoryCapabilities, Architecture::ProcessorState>,
        execution: Run,
        precise_instruction_set: &PreciseSet,
    ) -> (ran: wcontainers_guest_executor::Stop<Flag::InterruptReceipt>) where
        Architecture::PreciseInstruction: wcontainers_processor_architecture::InstructionBehavior<
            Architecture,
        >,

        requires
            old(self).last_stop_is_accounted_for(),
            old(task).saved_processor_state is Some,
            forall|
                core: &mut Core,
                memory_writer: &mut wcontainers_volatile_bytes::memory_writer::MemoryWriter,
                processor_state: &mut Architecture::ProcessorState,
            |
                #![trigger call_requires(Run::run::<MemoryCapabilities, Core, PreciseSet>, (execution, core, memory_writer, &old(task).memory_capabilities, precise_instruction_set, processor_state))]
                *core == old(self).logical_core() && *memory_writer == old(task).memory_writer
                    && Some(*processor_state) == old(task).saved_processor_state ==> call_requires(
                    Run::run::<MemoryCapabilities, Core, PreciseSet>,
                    (
                        execution,
                        core,
                        memory_writer,
                        &old(task).memory_capabilities,
                        precise_instruction_set,
                        processor_state,
                    ),
                ),
        ensures
            !final(self).last_stop_is_accounted_for(),
            final(task).memory_capabilities == old(task).memory_capabilities,
            exists|
                core: &mut Core,
                memory_writer: &mut wcontainers_volatile_bytes::memory_writer::MemoryWriter,
                processor_state: &mut Architecture::ProcessorState,
            |
                #![trigger call_ensures(Run::run::<MemoryCapabilities, Core, PreciseSet>, (execution, core, memory_writer, &old(task).memory_capabilities, precise_instruction_set, processor_state), ran)]
                {
                    &&& *core == old(self).logical_core()
                    &&& *final(core) == final(self).logical_core()
                    &&& *memory_writer == old(task).memory_writer
                    &&& *final(memory_writer) == final(task).memory_writer
                    &&& Some(*processor_state) == old(task).saved_processor_state
                    &&& Some(*final(processor_state)) == final(task).saved_processor_state
                    &&& call_ensures(
                        Run::run::<MemoryCapabilities, Core, PreciseSet>,
                        (
                            execution,
                            core,
                            memory_writer,
                            &old(task).memory_capabilities,
                            precise_instruction_set,
                            processor_state,
                        ),
                        ran,
                    )
                },
        no_unwind
    ;

    /// Sets the task's memory capabilities the logical core reads through, as the logical core's own `set_memory_capabilities` does.
    fn set_memory_capabilities<'capabilities>(
        &mut self,
        memory_capabilities: &'capabilities MemoryCapabilities,
        address_spaces: &mut [&mut MemoryCapabilities::AddressSpace],
    ) -> (missing: Option<
        &'capabilities wcontainers_logical_core::AddressSpaceCapability<Memory, MemoryCapabilities>,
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
            final(self).last_stop_is_accounted_for() == old(self).last_stop_is_accounted_for(),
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
        memory_writer: &'memory mut wcontainers_volatile_bytes::memory_writer::MemoryWriter,
        address: u64,
        length: u64,
        access: wcontainers_memory_shard::Access,
    ) -> (borrowed: Result<
        Core::ReadOnlyBytes<'memory>,
        wcontainers_logical_core::BorrowForReadError,
    >)
        requires
            forall|
                core: &mut Core,
                writer: &mut wcontainers_volatile_bytes::memory_writer::MemoryWriter,
            |
                #![trigger call_requires(Core::borrow_for_read, (core, writer, address, length, access))]
                *core == old(self).logical_core() && *writer == *old(memory_writer)
                    ==> call_requires(
                    Core::borrow_for_read,
                    (core, writer, address, length, access),
                ),
        ensures
            final(self).last_stop_is_accounted_for() == old(self).last_stop_is_accounted_for(),
            exists|
                core: &mut Core,
                writer: &mut wcontainers_volatile_bytes::memory_writer::MemoryWriter,
            |
                #![trigger call_ensures(Core::borrow_for_read, (core, writer, address, length, access), borrowed)]
                *core == old(self).logical_core() && *final(core) == final(self).logical_core()
                    && *writer == *old(memory_writer) && *final(writer) == *final(memory_writer)
                    && call_ensures(
                    Core::borrow_for_read,
                    (core, writer, address, length, access),
                    borrowed,
                ),
        no_unwind
    ;

    /// Lends bytes from an address for writing as the logical core's own `borrow_for_write` does.
    fn borrow_for_write<'memory>(
        &'memory mut self,
        memory_writer: &'memory mut wcontainers_volatile_bytes::memory_writer::MemoryWriter,
        address: u64,
        length: u64,
    ) -> (borrowed: Result<
        Core::WritableBytes<'memory>,
        wcontainers_logical_core::BorrowForWriteError,
    >)
        requires
            forall|
                core: &mut Core,
                writer: &mut wcontainers_volatile_bytes::memory_writer::MemoryWriter,
            |
                #![trigger call_requires(Core::borrow_for_write, (core, writer, address, length))]
                *core == old(self).logical_core() && *writer == *old(memory_writer)
                    ==> call_requires(Core::borrow_for_write, (core, writer, address, length)),
        ensures
            final(self).last_stop_is_accounted_for() == old(self).last_stop_is_accounted_for(),
            exists|
                core: &mut Core,
                writer: &mut wcontainers_volatile_bytes::memory_writer::MemoryWriter,
            |
                #![trigger call_ensures(Core::borrow_for_write, (core, writer, address, length), borrowed)]
                *core == old(self).logical_core() && *final(core) == final(self).logical_core()
                    && *writer == *old(memory_writer) && *final(writer) == *final(memory_writer)
                    && call_ensures(
                    Core::borrow_for_write,
                    (core, writer, address, length),
                    borrowed,
                ),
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
            final(self).last_stop_is_accounted_for() == old(self).last_stop_is_accounted_for(),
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
    fn allocate_and_place(
        &mut self,
        kernel: &mut Kernel,
        capability: &wcontainers_logical_core::AddressSpaceCapability<
            Machine::Memory,
            MemoryCapabilities,
        >,
        address: u64,
        length: u64,
        permissions: wcontainers_memory_shard::MemoryPermissions,
    ) -> (placed: Result<(), wcontainers_address_space::MemoryError>)
        requires
            old(self).logical_core().machine() == old(kernel).machine(),
            address_spaces_are_well_formed::<Machine::Memory, _>(
                old(kernel).address_spaces(),
                old(kernel).machine(),
            ),
            old(kernel).address_spaces().contains_key(*capability),
        ensures
            final(kernel).machine() == old(kernel).machine(),
            final(kernel).destroyed_capabilities() == old(kernel).destroyed_capabilities(),
            final(self).last_stop_is_accounted_for() == old(self).last_stop_is_accounted_for(),
            counts_new_changes::<Machine, Kernel>(
                old(kernel),
                final(kernel),
                old(self).logical_core().allocation_log_sequence(),
                final(self).logical_core().allocation_log_sequence(),
            ),
            placed is Err ==> final(self).logical_core() == old(self).logical_core() || (exists|
                error,
            |
                allocates(old(self).logical_core(), final(self).logical_core(), length, Err(error)))
                || exists|view, made|
                allocates(old(self).logical_core(), made, length, Ok(view)) && deallocates(
                    made,
                    final(self).logical_core(),
                    view.spec_view_target().ownership@,
                ),
            ({
                let before = old(kernel).address_spaces().index(*capability);
                let after = final(kernel).address_spaces().index(*capability);

                &&& final(kernel).address_spaces() == old(kernel).address_spaces().insert(
                    *capability,
                    after,
                )
                &&& after.capability() == before.capability()
                &&& after.presumed_translation_lookaside_buffers()
                    == before.presumed_translation_lookaside_buffers()
                &&& after.dropped_memory_shards() == before.dropped_memory_shards()
                &&& placed is Err ==> after.state() == before.state()
                &&& placed is Ok ==> {
                    &&& after.state().contains_key(address)
                    &&& after.state().remove(address) == before.state()
                    &&& after.state().index(address).permissions == permissions
                    &&& allocates(
                        old(self).logical_core(),
                        final(self).logical_core(),
                        length,
                        Ok(after.state().index(address).backing),
                    )
                }
            }),
        no_unwind
    ;

    /// Ends the allocation of a view that holds all of it on the runner's logical core, as the logical core's own `deallocate` does.
    fn destroy_allocation(
        &mut self,
        kernel: &mut Kernel,
        view: <Machine::Memory as wcontainers_memory::Memory>::View,
    )
        requires
            old(self).logical_core().machine() == old(kernel).machine(),
            view.spec_view_target().ownership@.machine == old(kernel).machine(),
            view.spec_view_target().ownership.frac() == 1real,
            view.spec_view_target().start == 0,
            view.spec_view_target().length == view.spec_view_target().ownership@.length,
        ensures
            final(kernel).machine() == old(kernel).machine(),
            final(kernel).address_spaces() == old(kernel).address_spaces(),
            final(kernel).destroyed_capabilities() == old(kernel).destroyed_capabilities(),
            final(self).last_stop_is_accounted_for() == old(self).last_stop_is_accounted_for(),
            counts_new_changes::<Machine, Kernel>(
                old(kernel),
                final(kernel),
                old(self).logical_core().allocation_log_sequence(),
                final(self).logical_core().allocation_log_sequence(),
            ),
            deallocates(
                old(self).logical_core(),
                final(self).logical_core(),
                view.spec_view_target().ownership@,
            ),
        no_unwind
    ;
}

/// The address spaces of a kernel's tasks, each under its capability.
pub trait KernelMemory<Machine: wcontainers_machine::Machine<Self::MemoryCapabilities>>:
    MachineOwned {
    type MemoryCapabilities: MemoryCapabilityTable<Machine::Memory> + Send;

    type CreateAddressSpaceError;

    /// A map that records the capability handle to the actual full object for address spaces.
    spec fn address_spaces(&self) -> Map<
        wcontainers_logical_core::AddressSpaceCapability<Machine::Memory, Self::MemoryCapabilities>,
        <Self::MemoryCapabilities as MemoryCapabilityTable<Machine::Memory>>::AddressSpace,
    >;

    /// The capabilities of the address spaces destroyed so far, which creating never gives out again.
    spec fn destroyed_capabilities(&self) -> Set<
        wcontainers_logical_core::AddressSpaceCapability<Machine::Memory, Self::MemoryCapabilities>,
    >;

    /// The share of the allocation that the kernel core counts from the allocations it made and ended.
    spec fn expected_allocation_share(&self, allocation: MemoryAllocationIdentifier) -> real;

    /// Constructs a new untouched address space.
    fn create_address_space(&mut self) -> (created: Result<
        wcontainers_logical_core::AddressSpaceCapability<Machine::Memory, Self::MemoryCapabilities>,
        Self::CreateAddressSpaceError,
    >)
        ensures
            final(self).machine() == old(self).machine(),
            final(self).destroyed_capabilities() == old(self).destroyed_capabilities(),
            forall|allocation: MemoryAllocationIdentifier| #[trigger]
                final(self).expected_allocation_share(allocation) == old(
                    self,
                ).expected_allocation_share(allocation),
            match created {
                Ok(capability) => {
                    let address_space = final(self).address_spaces().index(capability);

                    &&& !old(self).address_spaces().contains_key(capability)
                    &&& !old(self).destroyed_capabilities().contains(capability)
                    &&& final(self).address_spaces() == old(self).address_spaces().insert(
                        capability,
                        address_space,
                    )
                    &&& address_space.capability() == capability
                    &&& address_space.machine() == final(self).machine()
                    &&& address_space.state().is_empty()
                    &&& address_space.dropped_memory_shards().len() == 0
                    &&& address_space.presumed_translation_lookaside_buffers().is_empty()
                },
                Err(_) => final(self).address_spaces() == old(self).address_spaces(),
            },
        no_unwind
    ;

    /// Borrows the address space that each capability refers to, all at once.
    fn address_spaces_mut<const N: usize>(
        &mut self,
        capabilities: [&wcontainers_logical_core::AddressSpaceCapability<
            Machine::Memory,
            Self::MemoryCapabilities,
        >; N],
    ) -> (address_spaces: Result<
        [&mut <Self::MemoryCapabilities as MemoryCapabilityTable<
            Machine::Memory,
        >>::AddressSpace; N],
        AddressSpacesMutError,
    >)
        requires
            capabilities_belong_to_machine::<_, N>(capabilities, old(self).machine()),
        ensures
            final(self).machine() == old(self).machine(),
            final(self).destroyed_capabilities() == old(self).destroyed_capabilities(),
            forall|allocation: MemoryAllocationIdentifier| #[trigger]
                final(self).expected_allocation_share(allocation) == old(
                    self,
                ).expected_allocation_share(allocation),
            match address_spaces {
                Ok(address_spaces) => {
                    &&& forall|index: int|
                        #![trigger capabilities[index]]
                        0 <= index < N ==> old(self).address_spaces().contains_key(
                            *capabilities[index],
                        )
                    &&& forall|first: int, second: int|
                        #![trigger capabilities[first], capabilities[second]]
                        0 <= first < second < N ==> *capabilities[first] != *capabilities[second]
                    &&& forall|index: int|
                        #![trigger address_spaces[index]]
                        0 <= index < N ==> {
                            &&& *address_spaces[index] == old(self).address_spaces().index(
                                *capabilities[index],
                            )
                            &&& final(self).address_spaces().index(*capabilities[index])
                                == *final(address_spaces[index])
                        }
                    &&& final(self).address_spaces().dom() == old(self).address_spaces().dom()
                    &&& forall|capability|
                        #![trigger final(self).address_spaces().index(capability)]
                        old(self).address_spaces().contains_key(capability) && (forall|index: int|
                            #![trigger capabilities[index]]
                            0 <= index < N ==> *capabilities[index] != capability)
                            ==> final(self).address_spaces().index(capability) == old(
                            self,
                        ).address_spaces().index(capability)
                },
                Err(error) => {
                    &&& final(self).address_spaces() == old(self).address_spaces()
                    &&& match error {
                        AddressSpacesMutError::AddressSpaceNotFound => exists|index: int|
                            #![trigger capabilities[index]]
                            0 <= index < N && !old(self).address_spaces().contains_key(
                                *capabilities[index],
                            ),
                        AddressSpacesMutError::OverlappingCapabilities => exists|
                            first: int,
                            second: int,
                        |
                            #![trigger capabilities[first], capabilities[second]]
                            0 <= first < second < N && *capabilities[first]
                                == *capabilities[second],
                    }
                },
            },
        no_unwind
    ;

    /// Destroys the address space that the capability refers to, which has no memory and which no core has joined.
    fn destroy_address_space(
        &mut self,
        capability: &wcontainers_logical_core::AddressSpaceCapability<
            Machine::Memory,
            Self::MemoryCapabilities,
        >,
    ) -> (destroyed: Result<(), DestroyAddressSpaceError>)
        requires
            old(self).address_spaces().contains_key(*capability),
            old(self).address_spaces().index(*capability).capability() == *capability,
            old(self).address_spaces().index(*capability).state().is_empty(),
            old(self).address_spaces().index(*capability).dropped_memory_shards().len() == 0,
            old(self).address_spaces().index(
                *capability,
            ).presumed_translation_lookaside_buffers().is_empty(),
        ensures
            final(self).machine() == old(self).machine(),
            forall|allocation: MemoryAllocationIdentifier| #[trigger]
                final(self).expected_allocation_share(allocation) == old(
                    self,
                ).expected_allocation_share(allocation),
            match destroyed {
                Ok(()) => {
                    &&& final(self).destroyed_capabilities() == old(
                        self,
                    ).destroyed_capabilities().insert(*capability)
                    &&& final(self).address_spaces() == old(self).address_spaces().remove(
                        *capability,
                    )
                },
                Err(_) => {
                    &&& final(self).destroyed_capabilities() == old(self).destroyed_capabilities()
                    &&& final(self).address_spaces() == old(self).address_spaces()
                },
            },
        no_unwind
    ;
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum DestroyAddressSpaceError {
    #[error("no memory is left to list the destroyed capability")]
    OutOfMemory,
}

#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum NewError<IntoCoresError> {
    #[error(transparent)]
    IntoCores(IntoCoresError),
    #[error("no memory is left for the task runners")]
    OutOfMemory,
}

/// The reason that `address_spaces_mut` could not borrow the address spaces of several capabilities at once.
#[derive(Debug, Error)]
#[verifier::external_derive]
pub enum AddressSpacesMutError {
    #[error("no address space is under one of the capabilities")]
    AddressSpaceNotFound,
    #[error("two of the capabilities are the same")]
    OverlappingCapabilities,
}

/// An individual thread of execution, with its own set of capabilities.
pub struct Task<MemoryCapabilities, ProcessorState> {
    pub memory_capabilities: MemoryCapabilities,
    /// The registers of the processor as they were saved when a task last stopped running.
    pub saved_processor_state: Option<ProcessorState>,
    /// The memory writer that the task's writes are made under.
    pub memory_writer: wcontainers_volatile_bytes::memory_writer::MemoryWriter,
}

/// The share of the allocation that the address spaces have together.
pub open spec fn address_spaces_allocation_share<
    Memory: wcontainers_memory::Memory,
    Capability,
    Space: wcontainers_address_space::AddressSpace<Memory>,
>(
    address_spaces: Map<Capability, Space>,
    allocation: wcontainers_volatile_bytes::memory_allocation::MemoryAllocationIdentifier,
) -> real
    decreases address_spaces.dom().len(),
{
    if address_spaces.dom().len() > 0 {
        let capability = address_spaces.dom().choose();
        let address_space = address_spaces.index(capability);
        wcontainers_address_space::memory_shards_allocation_share(
            vstd::multiset::Multiset::from_set(address_space.state().kv_pairs()),
            allocation,
        ) + wcontainers_address_space::memory_shards_allocation_share(
            vstd::multiset::Multiset::from_set(address_space.dropped_memory_shards().kv_pairs()),
            allocation,
        ) + address_spaces_allocation_share::<Memory, Capability, Space>(
            address_spaces.remove(capability),
            allocation,
        )
    } else {
        0real
    }
}

/// Whether the later kernel core counts each allocation's share as the earlier one did plus the count of the changes the log gained.
pub open spec fn counts_new_changes<
    Machine: wcontainers_machine::Machine<Kernel::MemoryCapabilities>,
    Kernel: KernelMemory<Machine> + ?Sized,
>(
    earlier: &Kernel,
    later: &Kernel,
    before: Seq<wcontainers_memory::allocation_log::MemoryAllocationChange>,
    after: Seq<wcontainers_memory::allocation_log::MemoryAllocationChange>,
) -> bool {
    forall|allocation: MemoryAllocationIdentifier| #[trigger]
        later.expected_allocation_share(allocation) == earlier.expected_allocation_share(allocation)
            + wcontainers_memory::allocation_log::allocation_count_change(
            after.skip(before.len() as int),
            allocation,
        ) as real
}

/// Whether every capability belongs to the machine.
pub open spec fn capabilities_belong_to_machine<Capability: MachineOwned, const N: usize>(
    capabilities: [&Capability; N],
    machine: wcontainers_machine_owned::MachineIdentifier,
) -> bool {
    forall|index: int|
        #![trigger capabilities[index]]
        0 <= index < N ==> capabilities[index].machine() == machine
}

/// Whether each address space is under its own capability and belongs to the machine.
pub open spec fn address_spaces_are_well_formed<
    Memory: wcontainers_memory::Memory,
    Space: wcontainers_address_space::AddressSpace<Memory>,
>(
    address_spaces: Map<Space::AddressSpaceCapability, Space>,
    machine: wcontainers_machine_owned::MachineIdentifier,
) -> bool {
    forall|capability: Space::AddressSpaceCapability| #[trigger]
        address_spaces.contains_key(capability) ==> {
            &&& address_spaces.index(capability).capability() == capability
            &&& address_spaces.index(capability).machine() == machine
        }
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
    allocated: Result<Memory::View, Memory::AllocateError>,
) -> bool {
    exists|core: &mut Core|
        #![trigger call_ensures(Core::allocate, (core, length), allocated)]
        *core == before && *final(core) == after && call_ensures(
            Core::allocate,
            (core, length),
            allocated,
        )
}

/// Whether a call of the logical core's `deallocate` on a view of the allocation took it from `before` to `after`.
#[verifier::prophetic]
pub open spec fn deallocates<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    Core: wcontainers_logical_core::LogicalCore<Memory, MemoryCapabilities>,
>(before: Core, after: Core, allocation: MemoryAllocationIdentifier) -> bool {
    exists|core: &mut Core, view: Memory::View|
        #![trigger call_ensures(Core::deallocate, (core, view), ())]
        *core == before && *final(core) == after && view.spec_view_target().ownership@ == allocation
            && call_ensures(Core::deallocate, (core, view), ())
}

pub open spec fn holds_no_memory<
    Memory: wcontainers_memory::Memory,
    Capabilities: MemoryCapabilityTable<Memory>,
>(capabilities: Capabilities) -> bool {
    capabilities.state() == Map::<
        u64,
        <Capabilities::AddressSpace as wcontainers_address_space::AddressSpace<
            Memory,
        >>::AddressSpaceCapability,
    >::empty()
}

} // verus!
