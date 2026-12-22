//! A kernel core that makes a task runner for each logical core of a machine, with that core's source of address spaces.
#![no_std]

extern crate alloc;

mod allocation_fraction;

use alloc::vec::Vec;
use core::marker::PhantomData;
use vstd::prelude::*;
use wcontainers_address_space::{
    AddressSpace, AddressSpaceCapability, AddressSpaceSource, MemoryError,
};
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_core_account::{AddressSpaceAccount, CoreAccount};
use wcontainers_capability_table::CapabilityTable;
use wcontainers_guest_executor::{Execution, Stop};
use wcontainers_kernel_core::{KernelCore, MakeTaskRunnersError, Task, TaskRunner};
use wcontainers_logical_core::LogicalCore;
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_machine_owned::{CoreIndex, MachineIdentifier, MachineOwned as _};
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_memory::allocation_log::MemoryAllocationChange;
use wcontainers_memory::{Memory, MemoryWriterOf};
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_write_logs::memory_allocation::{
    AccessOrdering, MemoryAllocationIdentifier,
};
#[allow(
    unused_imports,
    reason = "only specifications use it, which a build without Verus drops"
)]
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_processor::Processor;
use wcontainers_standard_library_assumptions::{
    new_vector, pop_vector, try_push_vector, try_reserve_vector,
};
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_volatile_bytes::VolatileBytes as _;

verus! {

broadcast use vstd::seq::Seq::to_set_ensures;

/// The logical core type of a machine's processor.
type CoreOf<Machine, Tables> = <<Machine as wcontainers_machine::Machine<
    Tables,
>>::Processor as Processor<
    <Machine as wcontainers_machine::Machine<Tables>>::Memory,
    Tables,
>>::Core;

/// The source of the address spaces of a memory that a task's memory capabilities hold.
type SourceOf<Memory, Tables> = <<Tables as MemoryCapabilityTable<
    Memory,
>>::AddressSpace as AddressSpace<Memory>>::AddressSpaceSource;

/// The task runner type of a machine: its logical core with the core's source of address spaces.
type RunnerOf<Machine, Tables> = LogicalCoreRunner<
    CoreOf<Machine, Tables>,
    SourceOf<<Machine as wcontainers_machine::Machine<Tables>>::Memory, Tables>,
>;

/// The kernel core of a machine whose tasks have their memory capabilities in the given type of table.
pub struct RunnerPerLogicalCore<Machine, Tables> {
    machine: PhantomData<Machine>,
    tables: PhantomData<Tables>,
}

/// A logical core, and the logical core's source of address spaces.
pub struct LogicalCoreRunner<Core, Source> {
    pub core: Core,
    pub source: Source,
}

/// Shows that the logical core is not the one of any of the first `length` runners of its machine.
proof fn lemma_index_is_of_no_runner<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    Core: LogicalCore<Memory, Tables>,
    Source,
>(tracked core: &Core, tracked runners: &mut [LogicalCoreRunner<Core, Source>], length: nat)
    requires
        length <= old(runners)@.len(),
        forall|position: int|
            0 <= position < length ==> (#[trigger] old(runners)@[position]).core.machine()
                == core.machine(),
    ensures
        final(runners)@ == old(runners)@,
        forall|position: int|
            0 <= position < length ==> (#[trigger] old(runners)@[position]).core.index()
                != core.index(),
    decreases length,
{
    if length > 0 {
        let last = (length - 1) as nat;
        vstd::slice::tracked_borrow_mut(runners, last as int).core.lemma_index_is_unique(core);
        assert(runners@ =~= old(runners)@);
        lemma_index_is_of_no_runner::<Memory, Tables, Core, Source>(core, runners, last);
    }
}

proof fn lemma_keeps_dropped<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    before: Space,
    after: Space,
)
    requires
        before.ensures_on_change(&after),
        forall|address: u64| #[trigger]
            before.state().contains_key(address) ==> after.state().contains_key(address),
    ensures
        after.dropped_memory_shards() == before.dropped_memory_shards(),
        after.capability() == before.capability(),
{
    before.lemma_ensures_on_change(&after);
    let gone = before.state().dom().filter(|address: u64| !after.state().contains_key(address));
    assert(gone =~= Set::empty());
    let fresh = gone.map(
        |address: u64|
            wcontainers_address_space::DroppedMemoryShardIdentifier {
                address,
                drop_epoch: before.next_drop_epoch(),
            },
    );
    assert(fresh =~= Set::empty()) by {
        assert forall|dropped: wcontainers_address_space::DroppedMemoryShardIdentifier|
            !fresh.contains(dropped) by {
            gone.lemma_map_contains(
                |address: u64|
                    wcontainers_address_space::DroppedMemoryShardIdentifier {
                        address,
                        drop_epoch: before.next_drop_epoch(),
                    },
                dropped,
            );
        }
    }
    assert(before.dropped_memory_shards().union_prefer_right(
        Map::new(
            fresh,
            |dropped: wcontainers_address_space::DroppedMemoryShardIdentifier|
                before.state().index(dropped.address),
        ),
    ) =~= before.dropped_memory_shards());
}

proof fn lemma_allocation_count_after_change(
    log: Seq<MemoryAllocationChange>,
    change: MemoryAllocationChange,
    allocation: MemoryAllocationIdentifier,
)
    ensures
        wcontainers_memory::allocation_log::allocation_count_change(log.push(change), allocation)
            == wcontainers_memory::allocation_log::allocation_count_change(log, allocation)
            + if change == MemoryAllocationChange::Allocated(allocation) {
            1int
        } else if change == MemoryAllocationChange::Deallocated(allocation) {
            -1int
        } else {
            0int
        },
{
    assert(log.push(change).drop_last() =~= log);
}

impl<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    Core: LogicalCore<Memory, Tables>,
> TaskRunner<Memory, Tables, Core> for LogicalCoreRunner<Core, SourceOf<Memory, Tables>> {
    closed spec fn logical_core(&self) -> Core {
        self.core
    }

    closed spec fn address_space_source(&self) -> SourceOf<Memory, Tables> {
        self.source
    }

    fn borrow_address_space_source_mut(&mut self) -> (source: &mut SourceOf<Memory, Tables>) {
        &mut self.source
    }

    proof fn lemma_index_is_unique(tracked &mut self, tracked other: &Self) {
        self.core.lemma_index_is_unique(&other.core);
    }

    proof fn borrow_logical_core(tracked &self) -> (tracked core: &Core) {
        &self.core
    }

    fn core_index(&self) -> (core_index: u64) {
        self.core.core_index()
    }

    fn kind(&self) -> (kind: Core::Kind) {
        self.core.kind()
    }

    fn run<
        Architecture: wcontainers_processor_architecture::ProcessorArchitecture,
        Flag: wcontainers_interrupter::InterruptFlag,
        Run: Execution<Architecture, Memory, Flag>,
        PreciseSet: wcontainers_precise_instruction_set::PreciseInstructionSet<Architecture>,
    >(
        &mut self,
        task: &mut Task<Tables, Architecture::ProcessorState, MemoryWriterOf<Memory>>,
        execution: Run,
        precise_instruction_set: &PreciseSet,
    ) -> (ran: Stop<Flag::InterruptReceipt>) where
        Architecture::PreciseInstruction: wcontainers_processor_architecture::InstructionBehavior<
            Architecture,
        >,
     {
        let ran = match &mut task.saved_processor_state {
            Some(processor_state) => execution.run(
                &mut self.core,
                &mut task.memory_writer,
                &task.memory_capabilities,
                precise_instruction_set,
                processor_state,
            ),
            None => vstd::pervasive::unreached(),
        };
        ran
    }

    fn set_memory_capabilities<'capabilities>(
        &mut self,
        memory_capabilities: &'capabilities Tables,
        address_spaces: &mut [&mut Tables::AddressSpace],
    ) -> (missing: Option<
        (u64, &'capabilities wcontainers_logical_core::AddressSpaceCapability<Memory, Tables>),
    >) {
        self.core.set_memory_capabilities(memory_capabilities, address_spaces)
    }

    fn borrow_for_read<'memory>(
        &'memory mut self,
        address: u64,
        length: u64,
        access: wcontainers_memory_shard::Access,
    ) -> (borrowed: Result<
        Core::ReadOnlyBytes<'memory>,
        wcontainers_logical_core::BorrowForReadError,
    >) {
        self.core.borrow_for_read(address, length, access)
    }

    fn borrow_for_write<'memory>(&'memory mut self, address: u64, length: u64) -> (borrowed: Result<
        Core::WritableBytes<'memory>,
        wcontainers_logical_core::BorrowForWriteError,
    >) {
        self.core.borrow_for_write(address, length)
    }

    fn invalidate_translation_lookaside_buffer(
        &mut self,
        address_spaces: &mut [wcontainers_logical_core::AddressSpaceRanges<
            '_,
            Tables::AddressSpace,
        >],
    ) {
        self.core.invalidate_translation_lookaside_buffer(address_spaces)
    }

    fn allocate_and_place(
        &mut self,
        memory_writer: &mut MemoryWriterOf<Memory>,
        address_space: &mut Tables::AddressSpace,
        address: u64,
        length: u64,
        access_ordering: AccessOrdering,
        permissions: wcontainers_memory_shard::MemoryPermissions,
    ) -> (placed: Result<(), MemoryError>) {
        let ghost log_before = self.core.allocation_log_sequence();
        let ghost space_before = *address_space;
        proof {
            space_before.lemma_always_true();
        }
        let space_length = address_space.as_capability().len();
        if address > space_length || length > space_length - address {
            return Err(MemoryError::OutsideAddressSpace);
        }
        let ghost core_before = self.core;
        let ghost writer_before = *memory_writer;
        let view = match self.core.allocate(length, access_ordering, memory_writer, address_space) {
            Ok(view) => view,
            Err(_error) => {
                proof {
                    assert(wcontainers_kernel_core::allocates(
                        core_before,
                        self.core,
                        length,
                        access_ordering,
                        writer_before,
                        *memory_writer,
                        *old(address_space),
                        Err(_error),
                    ));
                }
                return Err(MemoryError::OutOfMemory);
            },
        };
        let ghost core_allocated = self.core;
        let ghost allocated_view = view;
        let ghost allocation = view.spec_view_target().attachment.ownership.allocation.identifier;
        let shard = wcontainers_memory_shard::MemoryShard { backing: view, permissions };
        // The address space is accounted for: from here this logical core owns it and accounts for its changes.
        let tracked first_credit = vstd::invariant::create_open_invariant_credit();
        let ghost source_at_start = self.source;
        proof {
            address_space.account_for_changes(first_credit, &mut self.source);
            assert forall|other: MemoryAllocationIdentifier| #[trigger]
                self.source.core_account().fraction_placed(other)
                    == source_at_start.core_account().fraction_placed(other) by {
                assert(space_before.account().fraction(other)
                    == wcontainers_address_space::allocation_fraction(
                    space_before.state(),
                    space_before.dropped_memory_shards(),
                    other,
                ));
            }
        }
        let ghost space_before = *address_space;
        let created = address_space.create(address, shard);
        proof {
            space_before.lemma_ensures_on_change(&*address_space);
            assert forall|kept_address: u64| #[trigger]
                space_before.state().contains_key(
                    kept_address,
                ) implies address_space.state().contains_key(kept_address) by {
                if created is Ok {
                    assert(address_space.state().remove(address).contains_key(kept_address));
                }
            }
            lemma_keeps_dropped::<Memory, Tables::AddressSpace>(space_before, *address_space);
            let lost = space_before.state().kv_pairs().difference(address_space.state().kv_pairs());
            assert forall|placed| lost.contains(placed) implies false by {
                assert(space_before.state().contains_key(placed.0));
                assert(space_before.state()[placed.0] == placed.1);
                if created is Ok {
                    assert(address_space.state().remove(address).contains_key(placed.0));
                    assert(address_space.state().remove(address).index(placed.0) == placed.1);
                }
                assert(address_space.state().kv_pairs().contains(placed));
            }
            assert(lost =~= Set::empty());
            assert forall|core| #[trigger]
                address_space.presumed_translation_lookaside_buffers().contains_key(
                    core,
                ) implies address_space.presumed_translation_lookaside_buffers()[core]
                == space_before.presumed_translation_lookaside_buffers()[core] by {
                assert(space_before.presumed_translation_lookaside_buffers()[core].union(lost)
                    =~= space_before.presumed_translation_lookaside_buffers()[core]);
            }
            assert(address_space.presumed_translation_lookaside_buffers()
                =~= space_before.presumed_translation_lookaside_buffers());
        }
        match created {
            Ok(_) => {
                let tracked credit = vstd::invariant::create_open_invariant_credit();
                proof {
                    let space_placed = *address_space;
                    let account_before = self.source.core_account();
                    allocation_fraction::lemma_allocation_fraction_after_create(
                        space_before.state(),
                        space_placed.state(),
                        space_before.dropped_memory_shards(),
                        address,
                    );
                    address_space.account_for_changes(credit, &mut self.source);
                    assert forall|other: MemoryAllocationIdentifier| #[trigger]
                        wcontainers_memory::allocation_log::fraction_not_accounted_for(
                            self.core.allocation_log_sequence(),
                            self.source.core_account(),
                            other,
                        ) == wcontainers_memory::allocation_log::fraction_not_accounted_for(
                            log_before,
                            account_before,
                            other,
                        ) by {
                        lemma_allocation_count_after_change(
                            log_before,
                            MemoryAllocationChange::Allocated(allocation),
                            other,
                        );
                    }
                }
                Ok(())
            },
            Err((_, returned)) => {
                self.core.deallocate(returned.backing);
                proof {
                    assert(wcontainers_kernel_core::allocates(
                        core_before,
                        core_allocated,
                        length,
                        access_ordering,
                        writer_before,
                        *memory_writer,
                        *old(address_space),
                        Ok(allocated_view),
                    ));
                    assert(wcontainers_kernel_core::deallocates(
                        core_allocated,
                        self.core,
                        allocation,
                    ));
                    assert forall|other: MemoryAllocationIdentifier| #[trigger]
                        wcontainers_memory::allocation_log::fraction_not_accounted_for(
                            self.core.allocation_log_sequence(),
                            self.source.core_account(),
                            other,
                        ) == wcontainers_memory::allocation_log::fraction_not_accounted_for(
                            log_before,
                            self.source.core_account(),
                            other,
                        ) by {
                        lemma_allocation_count_after_change(
                            log_before,
                            MemoryAllocationChange::Allocated(allocation),
                            other,
                        );
                        lemma_allocation_count_after_change(
                            log_before.push(MemoryAllocationChange::Allocated(allocation)),
                            MemoryAllocationChange::Deallocated(allocation),
                            other,
                        );
                    }
                }
                Err(MemoryError::Overlap)
            },
        }
    }

    fn destroy_allocation(&mut self, view: Memory::View) {
        self.core.deallocate(view);
    }
}

impl<
    Machine: wcontainers_machine::Machine<Tables>,
    Tables: MemoryCapabilityTable<Machine::Memory> + Send,
> KernelCore<Machine> for RunnerPerLogicalCore<Machine, Tables> {
    type MemoryCapabilities = Tables;

    type TaskRunner = RunnerOf<Machine, Tables>;

    fn make_task_runners(machine: Machine) -> (made: Result<
        Vec<RunnerOf<Machine, Tables>>,
        MakeTaskRunnersError<
            <Machine::Processor as Processor<Machine::Memory, Tables>>::IntoCoresError,
        >,
    >) {
        let ghost indices = machine.processor().core_indices();
        let ghost machine_identifier = machine.machine();
        let (mut memory, processor) = machine.into_parts();
        let ghost accounting = memory.allocation_accounting();
        let mut cores = match processor.into_cores() {
            Ok(cores) => cores,
            Err(error) => return Err(MakeTaskRunnersError::IntoCores(error)),
        };
        let ghost handed = cores@;
        proof {
            handed.to_set_ensures();
            handed.map_values(|core: CoreOf<Machine, Tables>| core.index()).to_set_ensures();
        }
        let mut runners: Vec<RunnerOf<Machine, Tables>> = new_vector();
        if try_reserve_vector(&mut runners, cores.len()).is_err() {
            return Err(MakeTaskRunnersError::OutOfMemory);
        }
        while !cores.is_empty()
            invariant
                runners@.len() + cores@.len() == handed.len(),
                forall|position: int|
                    0 <= position < cores@.len() ==> #[trigger] cores@[position]
                        == handed[position],
                forall|position: int|
                    0 <= position < runners@.len() ==> (#[trigger] runners@[position]).core
                        == handed[handed.len() - 1 - position],
                memory.allocation_accounting() == accounting,
                forall|core: CoreIndex| #[trigger]
                    memory.cores_with_accounts().contains(core) ==> exists|position: int|
                        0 <= position < runners@.len() && (
                        #[trigger] runners@[position]).core.index() == core,
                forall|position: int|
                    0 <= position < handed.len() ==> (#[trigger] handed[position]).machine()
                        == machine_identifier,
                memory.machine() == machine_identifier,
                forall|position: int|
                    0 <= position < runners@.len() ==> {
                        &&& (#[trigger] runners@[position]).source.machine() == machine_identifier
                        &&& wcontainers_core_account::is_new_core_account(
                            runners@[position].source.core_account(),
                            accounting,
                            runners@[position].core.index(),
                        )
                    },
            decreases cores@.len(),
        {
            let ghost remaining = cores@;
            if let Some(core) = pop_vector(&mut cores) {
                let ghost runners_before = runners@;
                proof {
                    assert(core == remaining[remaining.len() - 1]);
                    assert(core == handed[remaining.len() - 1]);
                    assert forall|position: int| 0 <= position < runners@.len() implies (
                    #[trigger] runners@[position]).core.machine() == core.machine() by {
                        assert(runners@[position].core == handed[handed.len() - 1 - position]);
                    }
                    lemma_index_is_of_no_runner::<Machine::Memory, Tables, _, _>(
                        &core,
                        vstd::std_specs::vec::tracked_borrow_mut_slice(&mut runners),
                        runners_before.len(),
                    );
                }
                let source = match SourceOf::<Machine::Memory, Tables>::new(
                    &mut memory,
                    core.core_index(),
                ) {
                    Ok(source) => source,
                    Err(_) => return Err(MakeTaskRunnersError::OutOfMemory),
                };
                if try_push_vector(&mut runners, LogicalCoreRunner { core, source }).is_err() {
                    return Err(MakeTaskRunnersError::OutOfMemory);
                }
                proof {
                    let last = runners_before.len() as int;
                    assert(runners@[last].core == core);
                    assert forall|other: CoreIndex| #[trigger]
                        memory.cores_with_accounts().contains(other) implies exists|position: int|
                        0 <= position < runners@.len() && (
                        #[trigger] runners@[position]).core.index() == other by {
                        if other != core.index() {
                            let position = choose|position: int|
                                0 <= position < runners_before.len() && (
                                #[trigger] runners_before[position]).core.index() == other;
                            assert(runners@[position] == runners_before[position]);
                        }
                    }
                }
            }
        }
        proof {
            let by_runner = runners@.map_values(
                |runner: RunnerOf<Machine, Tables>| runner.core.index(),
            );
            let by_core = handed.map_values(|core: CoreOf<Machine, Tables>| core.index());
            by_runner.to_set_ensures();
            by_core.to_set_ensures();
            assert forall|index: CoreIndex| #[trigger]
                by_runner.to_set().contains(index) == by_core.to_set().contains(index) by {
                if by_runner.contains(index) {
                    let at = choose|at: int| 0 <= at < by_runner.len() && by_runner[at] == index;
                    assert(by_core[handed.len() - 1 - at] == index);
                }
                if by_core.contains(index) {
                    let at = choose|at: int| 0 <= at < by_core.len() && by_core[at] == index;
                    assert(by_runner[handed.len() - 1 - at] == index);
                }
            }
            assert(by_runner.to_set() =~= indices);
            assert(runners@.map_values(
                |runner: <Self as KernelCore<Machine>>::TaskRunner|
                    <RunnerOf<Machine, Tables> as TaskRunner<
                        Machine::Memory,
                        Tables,
                        CoreOf<Machine, Tables>,
                    >>::logical_core(&runner).index(),
            ) =~= by_runner);
            assert forall|position: int| 0 <= position < runners@.len() implies (
            #[trigger] runners@[position]).core.allocation_log_sequence().len() == 0
                && runners@[position].core.machine() == machine_identifier by {
                assert(runners@[position].core == handed[handed.len() - 1 - position]);
            }
        }
        Ok(runners)
    }
}

} // verus!
