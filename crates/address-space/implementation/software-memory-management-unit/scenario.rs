//! Three cores on three threads, one address space held by three tasks, changes while other cores run, a range invalidate that keeps
//! the copy outside the range, and the kernel asking about each core until every row is clear.
use alloc::sync::Arc;
use alloc::vec::Vec;
use vstd::prelude::*;
use vstd::rwlock::{RwLock, RwLockPredicate};
use vstd::thread::spawn;
use wcontainers_address_space::*;
use wcontainers_capability_table::*;
use wcontainers_guest_executor::{Execution, Stop};
use wcontainers_logical_core::*;
use wcontainers_machine_owned::{MachineIdentifier, MachineOwned};
use wcontainers_memory_capability_table::*;
use wcontainers_memory_shard::{DataPermission, MemoryPermissions, MemoryShard};
use wcontainers_volatile_bytes::{SharedVolatileBytes, VolatileBytes};

use crate::execution::{NeverInterrupted, TwoStores};
use crate::machine::{SoftwareAddressSpace, SoftwareLogicalCore};
use crate::numbers::*;
use crate::shared::{CORES, SPACE_LENGTH};
use crate::table::{SoftwareAddressSpaceCapability, SoftwareMemoryCapabilityTable};

verus! {

/// Where the address space starts in the first, second and third task's memory.
pub const FIRST_START_IN_TASK: u64 = 0x1_0000;

pub const SECOND_START_IN_TASK: u64 = 0x2_0000;

pub const THIRD_START_IN_TASK: u64 = 0x3_0000;

/// Where the address space's shards start, where the first is split, and where its duplicates go.
pub const SHARD_START: u64 = 0;

pub const OTHER_SHARD_START: u64 = 0x2000;

pub const SPLIT_OFFSET: u64 = 0x800;

pub const DUPLICATE_START: u64 = 0x4000;

pub const BORROWED_START: u64 = 0x6000;

/// How many bytes the first shard holds.
pub const SHARD_LENGTH: u64 = 0x1000;

/// How many addresses the other address space covers: a length of its own, not the first one's.
pub const OTHER_SPACE_LENGTH: u64 = 0x1000;

/// The range the kernel's core invalidates after the narrowing: the narrowed half and the gap up to the other shard.
pub const INVALIDATED_LENGTH: u64 = 0x2000;

/// An address in the other shard, whose copy the range invalidate keeps.
pub const IN_KEPT_COPY: u64 = 0x2900;

/// The byte each run stores.
pub const STORED_BYTE: u8 = 0x5a;

/// How many times the kernel asks about every core before it gives up.
pub const QUESTION_LIMIT: u64 = 100_000_000;

/// How far the scenario got, and what it saw.
#[derive(PartialEq, Eq, Debug)]
pub enum Reached {
    Made,
    Mapped,
    Placed,
    Held,
    Cached,
    SecondCoreWithOneIndexCached,
    Ran,
    Changed,
    RowsNeverCleared,
    IndexNotFreed,
    Done { hits: u64, kept_outside_range: bool, kept_copy_hit: bool, questions: u64 },
}

/// What the kernel's lock around the address space keeps: that it is the same address space, of the same machine.
pub ghost struct HoldsAddressSpace {
    pub capability: SoftwareAddressSpaceCapability,
    pub machine: MachineIdentifier,
}

impl<V: SharedVolatileBytes + Copy> RwLockPredicate<
    (SoftwareAddressSpace<V>, bool),
> for HoldsAddressSpace {
    open spec fn inv(self, held: (SoftwareAddressSpace<V>, bool)) -> bool {
        &&& held.0.capability() == self.capability
        &&& held.0.machine() == self.machine
    }
}

/// The kernel's lock around the address space, with whether the kernel's change is done and the other cores are interrupted.
pub type KernelLock<V> = Arc<RwLock<(SoftwareAddressSpace<V>, bool), HoldsAddressSpace>>;

/// Whether the core caches the address space and the task's page table holds only capabilities of it.
pub open spec fn ready<V: SharedVolatileBytes + Copy + 'static>(
    core: SoftwareLogicalCore<V>,
    memory_capabilities: SoftwareMemoryCapabilityTable<V>,
    capability: SoftwareAddressSpaceCapability,
) -> bool {
    &&& core.translation_lookaside_buffer().contains_key(capability)
    &&& forall|start: u64| #[trigger]
        memory_capabilities.state().contains_key(start) ==> memory_capabilities.state().index(start)
            == capability
}

/// One range from address zero.
fn range_from_zero(length: u64) -> (ranges: Vec<AddressRange>) {
    let mut ranges = Vec::new();
    ranges.push(AddressRange { address: 0, length });
    ranges
}

/// A core's handler: takes the kernel's lock, clears the core's own row over the ranges, and says whether its own row is clear of them.
fn invalidate_own_core<V: SharedVolatileBytes + Copy + 'static>(
    core: &mut SoftwareLogicalCore<V>,
    index: u64,
    kernel: &KernelLock<V>,
    ranges: &Vec<AddressRange>,
) -> (cleared: bool)
    requires
        old(core).translation_lookaside_buffer().contains_key(kernel.pred().capability),
        old(core).machine() == kernel.pred().machine,
    ensures
        final(core).index() == old(core).index(),
        final(core).machine() == old(core).machine(),
        final(core).memory_capabilities() == old(core).memory_capabilities(),
        final(core).translation_lookaside_buffer().dom() == old(
            core,
        ).translation_lookaside_buffer().dom(),
{
    let ((mut address_space, interrupted), handle) = kernel.acquire_write();
    let mut cleared = false;
    if interrupted {
        let space = &mut address_space;
        let mut batch = [
            AddressSpaceRanges { address_space: &mut *space, ranges: ranges.as_slice() },
        ];
        core.invalidate_translation_lookaside_buffer(&mut batch);
        proof {
            assert(*final(batch@[0].address_space) == *final(space));
        }
        cleared =
        !address_space.presumed_translation_lookaside_buffer_may_overlap(index, ranges.as_slice());
    }
    handle.release_write((address_space, interrupted));
    cleared
}

/// Sets a task's table on a core that has joined the task's one address space, handing nothing over: the core keeps every
/// address space it joined, so it holds every address space of the table, which is what a run requires.
fn set_handing_nothing<V: SharedVolatileBytes + Copy + 'static>(
    core: &mut SoftwareLogicalCore<V>,
    memory_capabilities: &SoftwareMemoryCapabilityTable<V>,
    Ghost(capability): Ghost<SoftwareAddressSpaceCapability>,
)
    requires
        ready(*old(core), *memory_capabilities, capability),
    ensures
        final(core).index() == old(core).index(),
        final(core).machine() == old(core).machine(),
        final(core).memory_capabilities() == *memory_capabilities,
        ready(*final(core), *memory_capabilities, capability),
        has_joined_every_address_space(
            final(core).translation_lookaside_buffer(),
            *memory_capabilities,
        ),
{
    let mut handed: [&mut SoftwareAddressSpace<V>; 0] = [];
    let _missing = core.set_memory_capabilities(memory_capabilities, &mut handed);
    proof {
        assert(handed@.len() == 0);
        if !core.translation_lookaside_buffer().contains_key(capability) {
            assert(old(core).translation_lookaside_buffer().contains_key(capability)
                && !core.translation_lookaside_buffer().contains_key(capability));
        }
    }
}

/// Switches a core to a task's table, then runs two stores of the task through it.
fn run_task<V: SharedVolatileBytes + Copy + 'static>(
    core: &mut SoftwareLogicalCore<V>,
    memory_capabilities: &SoftwareMemoryCapabilityTable<V>,
    address: u64,
    Ghost(capability): Ghost<SoftwareAddressSpaceCapability>,
) -> (stopped: Result<(Stop<(), ()>, ()), ()>)
    requires
        ready(*old(core), *memory_capabilities, capability),
    ensures
        final(core).index() == old(core).index(),
        final(core).machine() == old(core).machine(),
        final(core).memory_capabilities() == *memory_capabilities,
        ready(*final(core), *memory_capabilities, capability),
{
    let execution = TwoStores { address, byte: STORED_BYTE, flag: NeverInterrupted };
    set_handing_nothing(core, memory_capabilities, Ghost(capability));
    let stopped = <TwoStores as Execution<(), (), (), V, NeverInterrupted>>::run::<
        SoftwareMemoryCapabilityTable<V>,
        SoftwareLogicalCore<V>,
    >(execution, core, memory_capabilities);
    stopped
}

/// Loads a task's table into a core, handing it one address space; true when the core then holds every address space of the table.
fn load_handing<V: SharedVolatileBytes + Copy + 'static>(
    core: &mut SoftwareLogicalCore<V>,
    memory_capabilities: &SoftwareMemoryCapabilityTable<V>,
    address_space: &mut SoftwareAddressSpace<V>,
) -> (loaded: bool)
    requires
        old(address_space).machine() == old(core).machine(),
    ensures
        final(core).index() == old(core).index(),
        final(core).machine() == old(core).machine(),
        final(core).memory_capabilities() == *memory_capabilities,
        final(address_space).capability() == old(address_space).capability(),
        final(address_space).machine() == old(address_space).machine(),
        loaded ==> has_joined_every_address_space(
            final(core).translation_lookaside_buffer(),
            *memory_capabilities,
        ),
{
    let space = &mut *address_space;
    let mut handed = [&mut *space];
    let missing = core.set_memory_capabilities(memory_capabilities, &mut handed);
    proof {
        assert(*final(handed@[0]) == *final(space));
        if missing@.len() == 0 {
            assert forall|start: u64| #[trigger]
                memory_capabilities.state().contains_key(
                    start,
                ) implies core.translation_lookaside_buffer().contains_key(
                memory_capabilities.state().index(start),
            ) by {
                assert(!missing@.contains(start));
            }
        }
    }
    missing.len() == 0
}

/// What another core's thread does: runs its task twice, is interrupted, and clears its own row over the narrowed range.
fn other_core<V: SharedVolatileBytes + Copy + 'static>(
    mut core: SoftwareLogicalCore<V>,
    index: u64,
    kernel: KernelLock<V>,
    memory_capabilities: SoftwareMemoryCapabilityTable<V>,
    address: u64,
) -> (done: SoftwareLogicalCore<V>)
    requires
        ready(core, memory_capabilities, kernel.pred().capability),
        core.machine() == kernel.pred().machine,
    ensures
        done.index() == core.index(),
        done.machine() == core.machine(),
        done.translation_lookaside_buffer().contains_key(kernel.pred().capability),
{
    let ghost old_index = core.index();
    let ghost machine = core.machine();
    let _first = run_task(
        &mut core,
        &memory_capabilities,
        address,
        Ghost(kernel.pred().capability),
    );
    let _second = run_task(
        &mut core,
        &memory_capabilities,
        address,
        Ghost(kernel.pred().capability),
    );
    let ranges = range_from_zero(SPLIT_OFFSET);
    // The core is interrupted until the kernel's change is done and its own row holds nothing over the range.
    let mut interrupts: u64 = 0;
    while interrupts < QUESTION_LIMIT
        invariant
            interrupts <= QUESTION_LIMIT,
            core.index() == old_index,
            core.machine() == machine,
            machine == kernel.pred().machine,
            core.translation_lookaside_buffer().contains_key(kernel.pred().capability),
        decreases QUESTION_LIMIT - interrupts,
    {
        if invalidate_own_core(&mut core, index, &kernel, &ranges) {
            break;
        }
        interrupts = interrupts + 1;
    }
    core
}

/// Makes a task's table that holds a capability of the address space where it starts in the task.
fn task_memory<V: SharedVolatileBytes + Copy>(
    address_space: &SoftwareAddressSpace<V>,
    start_in_task: u64,
) -> (made: Option<SoftwareMemoryCapabilityTable<V>>)
    ensures
        made matches Some(memory) ==> forall|start: u64| #[trigger]
            memory.state().contains_key(start) ==> memory.state().index(start)
                == address_space.capability(),
        made matches Some(memory) ==> memory.state().contains_key(start_in_task),
{
    let mut memory = match SoftwareMemoryCapabilityTable::<V>::new() {
        Ok(table) => table,
        Err(_) => {
            return None;
        },
    };
    match memory.create(start_in_task, address_space.make_capability()) {
        Ok(()) => Some(memory),
        Err(_) => None,
    }
}

/// Whether a task's table places two address spaces by their own lengths: the long one cannot start inside the short one, and can right after it.
fn places_by_own_length<V: SharedVolatileBytes + Copy>(
    long: &SoftwareAddressSpace<V>,
    short: &SoftwareAddressSpace<V>,
) -> bool {
    let mut memory = match SoftwareMemoryCapabilityTable::<V>::new() {
        Ok(table) => table,
        Err(_) => {
            return false;
        },
    };
    let short_length = short.len();
    if memory.create(0, short.make_capability()).is_err() {
        return false;
    }
    if short_length < 2 || memory.create(short_length / 2, long.make_capability()).is_ok() {
        return false;
    }
    memory.create(short_length, long.make_capability()).is_ok()
}

/// Asks the address space about every core of the machine; true when no core's row may still hold a shard over the ranges.
fn every_row_clear<V: SharedVolatileBytes + Copy>(
    address_space: &SoftwareAddressSpace<V>,
    ranges: &Vec<AddressRange>,
) -> bool {
    let mut core: u64 = 0;
    let mut clear = true;
    while core < CORES
        invariant
            core <= CORES,
        decreases CORES - core,
    {
        if address_space.presumed_translation_lookaside_buffer_may_overlap(
            core,
            ranges.as_slice(),
        ) {
            clear = false;
        }
        core = core + 1;
    }
    clear
}

/// Three cores on three threads read one address space through three tasks while the first changes it, then the kernel asks about each core.
pub fn three_cores_one_address_space<V: SharedVolatileBytes + Copy + Send + Sync + 'static>(
    view: V,
    other_view: V,
    borrowed_view: V,
) -> (reached: Reached) {
    let (registry, mut numbers) = SpaceNumbers::new_machine(Ghost(CORES as nat));
    let mut address_space = match SoftwareAddressSpace::<V>::new_on(&mut numbers, SPACE_LENGTH) {
        Some(made) => made,
        None => {
            return Reached::Made;
        },
    };
    let ghost machine = address_space.machine();
    let mut other_space = SoftwareAddressSpace::<V>::new_covering(OTHER_SPACE_LENGTH);
    let writable = MemoryPermissions { data: DataPermission::ReadWrite, execute: false };
    let ghost before = address_space;
    if address_space.create(
        SHARD_START,
        MemoryShard { backing: view, permissions: writable },
    ).is_err() {
        return Reached::Mapped;
    }
    proof {
        before.lemma_ensures_on_change(&address_space);
    }
    let ghost before = address_space;
    if address_space.create(
        OTHER_SHARD_START,
        MemoryShard { backing: other_view, permissions: writable },
    ).is_err() {
        return Reached::Mapped;
    }
    proof {
        before.lemma_ensures_on_change(&address_space);
    }
    if other_space.create(
        SHARD_START,
        MemoryShard { backing: borrowed_view, permissions: writable },
    ).is_err() {
        return Reached::Mapped;
    }
    if !places_by_own_length(&address_space, &other_space) {
        return Reached::Placed;
    }
    let ghost capability = address_space.capability();
    let first = match task_memory(&address_space, FIRST_START_IN_TASK) {
        Some(memory) => memory,
        None => {
            return Reached::Held;
        },
    };
    let second = match task_memory(&address_space, SECOND_START_IN_TASK) {
        Some(memory) => memory,
        None => {
            return Reached::Held;
        },
    };
    let third = match task_memory(&address_space, THIRD_START_IN_TASK) {
        Some(memory) => memory,
        None => {
            return Reached::Held;
        },
    };
    // The machine's registry numbers its three cores; a second value of a core cannot be made, so no core is refused twice.
    let tracked mut listing = registry.get();
    proof {
        assert(numbers_below(CORES as nat).contains(0));
        assert(numbers_below(CORES as nat).contains(1));
        assert(numbers_below(CORES as nat).contains(2));
    }
    let tracked first_number = take_number(&mut listing, 0);
    let tracked second_number = take_number(&mut listing, 1);
    let tracked third_number = take_number(&mut listing, 2);
    let mut first_core = SoftwareLogicalCore::<V>::new(0, &first, Tracked(first_number));
    let mut second_core = SoftwareLogicalCore::<V>::new(1, &second, Tracked(second_number));
    let mut third_core = SoftwareLogicalCore::<V>::new(2, &third, Tracked(third_number));
    if !load_handing(&mut first_core, &first, &mut address_space) || !load_handing(
        &mut second_core,
        &second,
        &mut address_space,
    ) || !load_handing(&mut third_core, &third, &mut address_space) {
        return Reached::Cached;
    }
    // The first core copies the first shard; its second store there hits its copy.

    let _stopped = run_task(
        &mut first_core,
        &first,
        FIRST_START_IN_TASK + SHARD_START,
        Ghost(capability),
    );
    let _stopped = run_task(
        &mut first_core,
        &first,
        FIRST_START_IN_TASK + SHARD_START,
        Ghost(capability),
    );
    let kernel: KernelLock<V> = Arc::new(
        RwLock::new((address_space, false), Ghost(HoldsAddressSpace { capability, machine })),
    );
    let second_kernel = Arc::clone(&kernel);
    let third_kernel = Arc::clone(&kernel);
    let second_run = spawn(
        move || -> (done: SoftwareLogicalCore<V>)
            requires
                ready(second_core, second, second_kernel.pred().capability),
                second_core.machine() == second_kernel.pred().machine,
            ensures
                done.translation_lookaside_buffer().contains_key(capability),
            { other_core(second_core, 1, second_kernel, second, SECOND_START_IN_TASK + SHARD_START)
            },
    );
    let third_run = spawn(
        move || -> (done: SoftwareLogicalCore<V>)
            requires
                ready(third_core, third, third_kernel.pred().capability),
                third_core.machine() == third_kernel.pred().machine,
            ensures
                done.translation_lookaside_buffer().contains_key(capability),
                done.machine() == machine,
            { other_core(third_core, 2, third_kernel, third, THIRD_START_IN_TASK + SHARD_START) },
    );
    // The kernel changes the address space while the other cores may still run.
    let read_only = MemoryPermissions { data: DataPermission::Read, execute: false };
    let narrowed_range = range_from_zero(SPLIT_OFFSET);
    let ((mut address_space, _interrupted), handle) = kernel.acquire_write();
    let ghost before = address_space;
    let split = address_space.split(&SHARD_START, SPLIT_OFFSET).is_ok();
    proof {
        before.lemma_ensures_on_change(&address_space);
    }
    let ghost before = address_space;
    let duplicated = address_space.duplicate_within(
        &(SHARD_START + SPLIT_OFFSET),
        DUPLICATE_START,
    ).is_ok();
    proof {
        before.lemma_ensures_on_change(&address_space);
    }
    let ghost before = address_space;
    let borrowed = address_space.duplicate_from(
        &mut other_space,
        &SHARD_START,
        BORROWED_START,
    ).is_ok();
    proof {
        before.lemma_ensures_on_change(&address_space);
    }
    // Three changes behind, the kernel's core clears everything; it then copies the other shard again.
    let everything = range_from_zero(SPACE_LENGTH);
    let space = &mut address_space;
    let mut batch = [
        AddressSpaceRanges { address_space: &mut *space, ranges: everything.as_slice() },
    ];
    first_core.invalidate_translation_lookaside_buffer(&mut batch);
    proof {
        assert(*final(batch@[0].address_space) == *final(space));
    }
    let _stopped = run_task(
        &mut first_core,
        &first,
        FIRST_START_IN_TASK + OTHER_SHARD_START,
        Ghost(capability),
    );
    // The narrowing: one change, whose range the kernel's core then clears, keeping its copy of the other shard outside the range.
    let ghost before = address_space;
    let narrowed = address_space.set_permissions(&SHARD_START, read_only).is_ok();
    proof {
        before.lemma_ensures_on_change(&address_space);
    }
    let invalidated = range_from_zero(INVALIDATED_LENGTH);
    {
        let space = &mut address_space;
        let mut batch = [
            AddressSpaceRanges { address_space: &mut *space, ranges: invalidated.as_slice() },
        ];
        first_core.invalidate_translation_lookaside_buffer(&mut batch);
        proof {
            assert(*final(batch@[0].address_space) == *final(space));
        }
    }
    handle.release_write((address_space, true));
    let kept_outside_range = first_core.copy_count() > 0;
    let hits_before = first_core.hits();
    let _stopped = run_task(
        &mut first_core,
        &first,
        FIRST_START_IN_TASK + IN_KEPT_COPY,
        Ghost(capability),
    );
    // The run's first store hits the kept copy only if its load kept it; its second store hits the copy the first one made.
    let hits_after = first_core.hits();
    let kept_copy_hit = hits_after > hits_before && hits_after - hits_before >= 2;
    // The kernel's loop: it asks about each core until none may still hold the narrowed range; the other cores' handlers clear their own.
    let mut questions: u64 = 0;
    let mut cleared = false;
    while questions < QUESTION_LIMIT && !cleared
        invariant
            questions <= QUESTION_LIMIT,
        decreases QUESTION_LIMIT - questions,
    {
        let ((address_space, interrupted), handle) = kernel.acquire_write();
        cleared = every_row_clear(&address_space, &narrowed_range);
        handle.release_write((address_space, interrupted));
        questions = questions + 1;
    }
    let _second_core = match second_run.join() {
        Ok(done) => done,
        Err(_) => {
            return Reached::Ran;
        },
    };
    let third_core = match third_run.join() {
        Ok(done) => done,
        Err(_) => {
            return Reached::Ran;
        },
    };
    if !(split && narrowed && duplicated && borrowed) {
        return Reached::Changed;
    }
    if !cleared {
        return Reached::RowsNeverCleared;
    }
    // The third core leaves the address space, which frees its row, and then joins it again.

    let mut third_core = third_core;
    let ((mut address_space, interrupted), handle) = kernel.acquire_write();
    let nothing = match SoftwareMemoryCapabilityTable::<V>::new() {
        Ok(table) => table,
        Err(_) => {
            handle.release_write((address_space, interrupted));
            return Reached::IndexNotFreed;
        },
    };
    let _left = load_handing(&mut third_core, &nothing, &mut address_space);
    let took_index = load_handing(&mut third_core, &first, &mut address_space);
    handle.release_write((address_space, interrupted));
    if !took_index {
        return Reached::IndexNotFreed;
    }
    Reached::Done { hits: first_core.hits(), kept_outside_range, kept_copy_hit, questions }
}

} // verus!
