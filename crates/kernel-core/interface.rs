#![no_std]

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
use wcontainers_machine_owned::MachineOwned;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_volatile_bytes::memory_allocation::MemoryAllocationIdentifier;

verus! {

/// All of a kernel except its userspace ABI.
pub trait KernelCore<Machine: wcontainers_machine::Machine<Self::MemoryCapabilities>>: KernelMemory<
    Machine,
> + TaskLifecycle<Machine> {
    type CreateTaskError;

    fn new(machine: Machine) -> (made: Self) where Self: Sized
        ensures
            made.machine() == machine.machine(),
            made.address_spaces().is_empty(),
            forall|core_index: wcontainers_address_space::CoreIndex| #[trigger]
                made.allocation_log_at_last_stop(core_index).len() == 0,
            forall|allocation: MemoryAllocationIdentifier| #[trigger]
                made.allocation_share_at_last_stop(allocation) == address_spaces_allocation_share::<
                    Machine::Memory,
                    _,
                    _,
                >(made.address_spaces(), allocation),
    ;

    fn create_task<ProcessorState>(&mut self) -> (created: Result<
        Task<Self::MemoryCapabilities, ProcessorState>,
        Self::CreateTaskError,
    >)
        ensures
            final(self).machine() == old(self).machine(),
            final(self).address_spaces() == old(self).address_spaces(),
            final(self).destroyed_capabilities() == old(self).destroyed_capabilities(),
            forall|core_index: wcontainers_address_space::CoreIndex| #[trigger]
                final(self).allocation_log_at_last_stop(core_index) == old(
                    self,
                ).allocation_log_at_last_stop(core_index),
            forall|allocation: MemoryAllocationIdentifier| #[trigger]
                final(self).allocation_share_at_last_stop(allocation) == old(
                    self,
                ).allocation_share_at_last_stop(allocation),
            created matches Ok(task) ==> holds_no_memory(task.memory_capabilities),
            created matches Ok(task) ==> task.memory_capabilities.machine() == old(self).machine(),
    ;
}

/// The hooks over a task's life.
pub trait TaskLifecycle<Machine: wcontainers_machine::Machine<Self::MemoryCapabilities>>:
    KernelMemory<Machine> {
    #[allow(unused_variables, reason = "the empty body of a hook reads none of what it is given")]
    fn on_task_stopped<
        Core: wcontainers_logical_core::LogicalCore<Machine::Memory, Self::MemoryCapabilities>,
        ProcessorState,
        ProcessorException,
        InterruptReceipt,
    >(
        &mut self,
        core: &mut Core,
        task: &mut Task<Self::MemoryCapabilities, ProcessorState>,
        stop: wcontainers_guest_executor::Stop<ProcessorException, InterruptReceipt>,
    )
        requires
            old(self).machine() == old(core).machine(),
            old(task).memory_capabilities.machine() == old(core).machine(),
            old(core).allocation_log_sequence() == old(self).allocation_log_at_last_stop(
                old(core).index(),
            ),
            forall|allocation: MemoryAllocationIdentifier| #[trigger]
                old(self).allocation_share_at_last_stop(allocation)
                    == address_spaces_allocation_share::<Machine::Memory, _, _>(
                    old(self).address_spaces(),
                    allocation,
                ),
            address_spaces_are_well_formed::<Machine::Memory, _>(
                old(self).address_spaces(),
                old(core).machine(),
            ),
        ensures
            final(core).index() == old(core).index(),
            final(core).machine() == old(core).machine(),
            final(self).machine() == old(core).machine(),
            final(self).allocation_log_at_last_stop(old(core).index())
                == final(core).allocation_log_sequence(),
            forall|core_index: wcontainers_address_space::CoreIndex|
                core_index != old(core).index()
                    ==> #[trigger] final(self).allocation_log_at_last_stop(core_index) == old(
                    self,
                ).allocation_log_at_last_stop(core_index),
            forall|allocation: MemoryAllocationIdentifier| #[trigger]
                final(self).allocation_share_at_last_stop(allocation)
                    == address_spaces_allocation_share::<Machine::Memory, _, _>(
                    final(self).address_spaces(),
                    allocation,
                ),
            changes_only_as_operations_may::<Machine::Memory, _>(
                old(self).address_spaces(),
                old(self).destroyed_capabilities(),
                final(self).address_spaces(),
                final(self).destroyed_capabilities(),
                old(core).index(),
            ),
            final(core).translation_lookaside_buffer().dom().subset_of(
                final(self).address_spaces().dom().union(
                    old(core).translation_lookaside_buffer().dom().difference(
                        old(self).address_spaces().dom(),
                    ),
                ),
            ),
            final(task).memory_capabilities.state().values().subset_of(
                old(task).memory_capabilities.state().values().union(
                    final(self).address_spaces().dom(),
                ).union(
                    final(self).destroyed_capabilities().difference(
                        old(self).destroyed_capabilities(),
                    ),
                ),
            ),
            final(task).memory_capabilities.machine() == old(core).machine(),
            address_spaces_are_well_formed::<Machine::Memory, _>(
                final(self).address_spaces(),
                old(core).machine(),
            ),
            wcontainers_memory::allocation_log::accounts_for_allocations(
                old(core).allocation_log_sequence(),
                final(core).allocation_log_sequence(),
                |allocation|
                    address_spaces_allocation_share::<Machine::Memory, _, _>(
                        final(self).address_spaces(),
                        allocation,
                    ) - address_spaces_allocation_share::<Machine::Memory, _, _>(
                        old(self).address_spaces(),
                        allocation,
                    ),
            ),
    {
    }
}

/// The address spaces of a kernel's tasks, each under its capability.
pub trait KernelMemory<Machine: wcontainers_machine::Machine<Self::MemoryCapabilities>>:
    MachineOwned {
    type MemoryCapabilities: MemoryCapabilityTable<Machine::Memory>;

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

    /// The allocation log the core with this index had when the hook last finished on it.
    spec fn allocation_log_at_last_stop(
        &self,
        core_index: wcontainers_address_space::CoreIndex,
    ) -> Seq<wcontainers_memory::allocation_log::MemoryAllocationChange>;

    /// The share of the allocation that the address spaces had when the hook last finished on any core.
    spec fn allocation_share_at_last_stop(&self, allocation: MemoryAllocationIdentifier) -> real;

    /// Constructs a new untouched address space.
    fn create_address_space(&mut self) -> (created: Result<
        wcontainers_logical_core::AddressSpaceCapability<Machine::Memory, Self::MemoryCapabilities>,
        Self::CreateAddressSpaceError,
    >)
        ensures
            final(self).machine() == old(self).machine(),
            final(self).destroyed_capabilities() == old(self).destroyed_capabilities(),
            forall|core_index: wcontainers_address_space::CoreIndex| #[trigger]
                final(self).allocation_log_at_last_stop(core_index) == old(
                    self,
                ).allocation_log_at_last_stop(core_index),
            forall|allocation: MemoryAllocationIdentifier| #[trigger]
                final(self).allocation_share_at_last_stop(allocation) == old(
                    self,
                ).allocation_share_at_last_stop(allocation),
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
            forall|core_index: wcontainers_address_space::CoreIndex| #[trigger]
                final(self).allocation_log_at_last_stop(core_index) == old(
                    self,
                ).allocation_log_at_last_stop(core_index),
            forall|allocation: MemoryAllocationIdentifier| #[trigger]
                final(self).allocation_share_at_last_stop(allocation) == old(
                    self,
                ).allocation_share_at_last_stop(allocation),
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
    ;

    /// Destroys the address space that the capability refers to, which has no memory and which no core has joined.
    fn destroy_address_space(
        &mut self,
        capability: &wcontainers_logical_core::AddressSpaceCapability<
            Machine::Memory,
            Self::MemoryCapabilities,
        >,
    )
        requires
            old(self).address_spaces().contains_key(*capability),
            old(self).address_spaces().index(*capability).capability() == *capability,
            old(self).address_spaces().index(*capability).state().is_empty(),
            old(self).address_spaces().index(*capability).dropped_memory_shards().len() == 0,
            old(self).address_spaces().index(
                *capability,
            ).presumed_translation_lookaside_buffers().is_empty(),
        ensures
            final(self).destroyed_capabilities() == old(self).destroyed_capabilities().insert(
                *capability,
            ),
            final(self).machine() == old(self).machine(),
            final(self).address_spaces() == old(self).address_spaces().remove(*capability),
            forall|core_index: wcontainers_address_space::CoreIndex| #[trigger]
                final(self).allocation_log_at_last_stop(core_index) == old(
                    self,
                ).allocation_log_at_last_stop(core_index),
            forall|allocation: MemoryAllocationIdentifier| #[trigger]
                final(self).allocation_share_at_last_stop(allocation) == old(
                    self,
                ).allocation_share_at_last_stop(allocation),
    ;
}

/// Why the address spaces under several capabilities could not be borrowed at once.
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
}

/// The share of the allocation that the address spaces have together.
pub open spec fn address_spaces_allocation_share<
    Memory: wcontainers_memory::Memory,
    Capability,
    Space: wcontainers_address_space::AddressSpace<Memory>,
>(
    address_spaces: Map<Capability, Space>,
    allocation: wcontainers_volatile_bytes::memory_allocation::MemoryAllocationIdentifier,
) -> real {
    wcontainers_address_space::memory_shards_allocation_share(
        address_spaces_memory_shards::<Memory, Capability, Space>(address_spaces),
        allocation,
    )
}

/// The memory shards of the address spaces, placed and dropped.
pub open spec fn address_spaces_memory_shards<
    Memory: wcontainers_memory::Memory,
    Capability,
    Space: wcontainers_address_space::AddressSpace<Memory>,
>(address_spaces: Map<Capability, Space>) -> vstd::multiset::Multiset<
    (u64, wcontainers_memory_shard::MemoryShard<Memory::View>),
>
    decreases address_spaces.dom().len(),
{
    if address_spaces.dom().len() > 0 {
        let capability = address_spaces.dom().choose();
        let address_space = address_spaces.index(capability);
        vstd::multiset::Multiset::from_set(address_space.state().kv_pairs()).add(
            address_space.dropped_memory_shards(),
        ).add(address_spaces_memory_shards(address_spaces.remove(capability)))
    } else {
        vstd::multiset::Multiset::empty()
    }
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

/// Whether each capability stays, or is new and was never destroyed, or is gone and destroyed with no other core joined to it before.
pub open spec fn changes_only_as_operations_may<
    Memory: wcontainers_memory::Memory,
    Space: wcontainers_address_space::AddressSpace<Memory>,
>(
    before: Map<Space::AddressSpaceCapability, Space>,
    destroyed_before: Set<Space::AddressSpaceCapability>,
    after: Map<Space::AddressSpaceCapability, Space>,
    destroyed_after: Set<Space::AddressSpaceCapability>,
    core: wcontainers_address_space::CoreIndex,
) -> bool {
    &&& destroyed_before.subset_of(destroyed_after)
    &&& forall|capability: Space::AddressSpaceCapability| #[trigger]
        destroyed_after.contains(capability) && !destroyed_before.contains(capability)
            ==> !after.contains_key(capability)
    &&& forall|capability: Space::AddressSpaceCapability| #[trigger]
        after.contains_key(capability) && !before.contains_key(capability)
            ==> !destroyed_before.contains(capability)
    &&& forall|capability: Space::AddressSpaceCapability| #[trigger]
        before.contains_key(capability) && !after.contains_key(capability) ==> {
            &&& destroyed_after.contains(capability)
            &&& before.index(capability).presumed_translation_lookaside_buffers().remove(
                core,
            ).is_empty()
        }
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
