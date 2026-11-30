//! How form P is driven (plan 4.6), the one place that implements the executor interface: [`HostProcess`] and its
//! memories.

use std::cell::{RefCell, RefMut};
use std::ops::Range;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use aarch64_cpu::registers::ESR_EL1;
use rangemap::RangeSet;
use wcontainers_abi::{
    Access, CpuError, Exit, MemoryId, PAGE_SIZE, Permissions, RegisterBlock, Resume, SharedId,
    SystemCallRequest, ThreadId,
};
use wcontainers_behavior_source::BehaviorSource;
use wcontainers_executor::memory_space::{
    CopyMemoryError, InvalidAddressError, MapMemoryError, MemorySpace, PageTable,
};
use wcontainers_executor::{
    Execution, ExecutionInterrupter, ExecutionStop, Executor, InterruptResponse,
    MemoryFaultResponse, SystemCallResponse, TrapHandler,
};
use wcontainers_processor_architecture::{
    MemoryDelta, MemorySink, MemorySnapshot, ProcessorArchitecture,
};
use wcontainers_processor_architecture_arm64::encoding::{FixedBits, IMM16};
use wcontainers_processor_architecture_arm64::memory::report_changed_bytes;
use wcontainers_processor_architecture_arm64::system_register::{
    NEOVERSE_V2_SYSTEM_REGISTERS, simulate_system_register_move,
};
use wcontainers_processor_architecture_arm64::{
    AccessDirection, Arm64, ConditionFlags, DataAccess, Exception, ExclusiveMonitor, FaultStatus,
    INSTRUCTION_SIZE, InstructionFetch, PagePermission, Processor, User, ZERO_PROCESSOR,
};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

use super::native::Ran;
use super::{GUEST, HostProcessExecutor, data_extents, page_cover, pieces};
use crate::host::HostProcessHost;
use crate::stub::{StopTarget, StopWhen};

/// The bytes a copy between memories moves at a time.
const COPY_CHUNK: usize = 1 << 20;

impl HostProcessExecutor {
    /// The guest instructions the thread has completed, as its translated code counts them.
    pub fn guest_count(&self, thread: ThreadId) -> u64 {
        self.guests[thread.0 as usize]
            .as_ref()
            .expect("a thread the kernel holds")
            .count()
    }

    /// Prints each slow path whose count reached a power of two since the last call: the executor interface has no
    /// channel for warnings, and a path taken at every entry must not flood the output.
    fn print_warnings(&mut self) {
        for (reason, count, detail) in self.take_warnings() {
            if count.is_power_of_two() {
                eprintln!("wcontainers warning: {reason}, {count} so far, the last at {detail:#x}");
            }
        }
    }

    /// Drops every block no memory maps: under the executor interface a block lives only while it is mapped.
    fn drop_unmapped_blocks(&mut self) {
        let mut mapped = vec![false; self.blocks.len()];
        for memory in self.memories.iter().flatten() {
            for (_, (block, _)) in memory.shared.iter() {
                mapped[block.0 as usize] = true;
            }
        }
        for (index, mapped) in mapped.into_iter().enumerate() {
            if !mapped && self.blocks[index].is_some() {
                self.shared_drop(SharedId(index as u32));
            }
        }
    }

    /// The parts of `range` of `id`'s private pages that may hold bytes other than zeros.
    fn private_data(&mut self, id: MemoryId, range: Range<u64>) -> Result<RangeSet<u64>, CpuError> {
        let mut data = RangeSet::new();
        match data_extents(self.memory(id).stub.memory()).map_err(super::host_error)? {
            Some(extents) => {
                for extent in extents {
                    let start = extent.start.max(range.start);
                    let end = extent.end.min(range.end);
                    if start < end {
                        data.insert(start..end);
                    }
                }
            }
            None => {
                self.counters.extents_unknown += 1;
                eprintln!(
                    "wcontainers warning: memory extents unknown, a copy reads every private page, {} so far",
                    self.counters.extents_unknown
                );
                data.insert(range.clone());
            }
        }
        for (piece, state) in pieces(&self.memory(id).pages, range) {
            if matches!(state, Some(super::PageState::Borrowed(_))) {
                data.insert(piece);
            }
        }
        Ok(data)
    }

    /// Maps the pages of `other` from `from` at `to` of `id`; the private ones first become a block both map.
    fn map_pages(
        &mut self,
        id: MemoryId,
        to: Range<u64>,
        other: MemoryId,
        from: u64,
    ) -> Result<(), CpuError> {
        let shift = to.start.wrapping_sub(from);
        let source = from..from + (to.end - to.start);
        let mut buffer = vec![0; COPY_CHUNK];
        for (piece, shared) in pieces(&self.memory(other).shared, source) {
            let length = piece.end - piece.start;
            let (block, offset) = match shared {
                Some((block, delta)) => (block, piece.start.wrapping_add(delta)),
                None => {
                    let block = self.shared_new(length)?;
                    for part in self.private_data(other, piece.clone())?.iter() {
                        for at in part.clone().step_by(COPY_CHUNK) {
                            let bytes =
                                &mut buffer[..(part.end - at).min(COPY_CHUNK as u64) as usize];
                            self.read_guest(other, at, bytes)?;
                            self.shared_write(block, at - piece.start, bytes)?;
                        }
                    }
                    self.shared_map(block, 0, other, piece.start, length)?;
                    (block, 0)
                }
            };
            self.shared_map(block, offset, id, piece.start.wrapping_add(shift), length)?;
        }
        Ok(())
    }

    /// Lends `borrower` every private page of `owner` in `range` that may hold bytes, at the same addresses; a page
    /// `owner` borrows is borrowed from its own owner.
    fn lend_private(
        &mut self,
        owner: MemoryId,
        borrower: MemoryId,
        range: Range<u64>,
    ) -> Result<(), CpuError> {
        let data: Vec<Range<u64>> = self.private_data(owner, range)?.into_iter().collect();
        for part in data {
            for (pages, state) in pieces(&self.memory(owner).pages, page_cover(&part)) {
                let from = match state {
                    Some(super::PageState::Borrowed(from)) => from,
                    _ => owner,
                };
                self.add_borrower(from, pages.clone(), borrower);
                self.memory_mut(borrower)
                    .pages
                    .insert(pages, super::PageState::Borrowed(from));
            }
        }
        Ok(())
    }

    /// Queues the loss of write in the view of every writable range of `id` inside `range`, before any of its pages
    /// is recorded as lent; true when one was queued.
    fn take_write_from_lent(&mut self, id: MemoryId, range: Range<u64>) -> Result<bool, CpuError> {
        let writable: Vec<(Range<u64>, Permissions)> = self
            .memory(id)
            .permissions
            .overlapping(range.clone())
            .filter(|(_, granted)| granted.contains(Permissions::WRITE))
            .map(|(part, granted)| {
                (
                    part.start.max(range.start)..part.end.min(range.end),
                    *granted,
                )
            })
            .collect();
        self.room(id, writable.len())?;
        for (part, granted) in &writable {
            let view = self.view_bound(id, part.clone(), *granted) - rustix::mm::ProtFlags::WRITE;
            self.memory_mut(id)
                .push(super::protect(part.clone(), view), None);
        }
        Ok(!writable.is_empty())
    }

    /// Zeroes the parts of `range` that show a block.
    fn unmap_pages(&mut self, id: MemoryId, range: Range<u64>) -> Result<(), CpuError> {
        for (piece, shared) in pieces(&self.memory(id).shared, range) {
            if shared.is_some() {
                self.zero(id, piece.start, piece.end - piece.start)?;
            }
        }
        Ok(())
    }

    /// Makes `to` of `id` what `other` holds from `from`: its private bytes lent at the same addresses (as a fork lends
    /// them) or else copied, its blocks mapped, its permissions.
    fn copy_pages(
        &mut self,
        id: MemoryId,
        to: Range<u64>,
        other: MemoryId,
        from: u64,
    ) -> Result<(), CpuError> {
        let length = to.end - to.start;
        let shift = to.start.wrapping_sub(from);
        let source = from..from + length;
        if id == other {
            if shift == 0 {
                return Ok(());
            }
            // The source's bytes are first lent to a memory of their own, since the destination may overlap them.
            let held = self.memory_new()?;
            let copied = self
                .copy_pages(held, source.clone(), other, from)
                .and_then(|()| self.copy_pages(id, to, held, from));
            self.memory_drop(held);
            return copied;
        }
        self.zero(id, to.start, length)?;
        self.set_permissions(id, to.start, length, Permissions::empty())?;
        // The source loses write in its view before any page is recorded as lent: a refusal here or later then
        // leaves no store of its own reaching a page a borrower reads.
        if shift == 0 && self.take_write_from_lent(other, source.clone())? {
            self.apply_now(other)?;
        }
        let mut buffer = vec![0; COPY_CHUNK];
        for (piece, shared) in pieces(&self.memory(other).shared, source.clone()) {
            let length = piece.end - piece.start;
            match shared {
                Some((block, delta)) => self.shared_map(
                    block,
                    piece.start.wrapping_add(delta),
                    id,
                    piece.start.wrapping_add(shift),
                    length,
                )?,
                None if shift == 0 => self.lend_private(other, id, piece)?,
                None => {
                    for part in self.private_data(other, piece)?.iter() {
                        for at in part.clone().step_by(COPY_CHUNK) {
                            let bytes =
                                &mut buffer[..(part.end - at).min(COPY_CHUNK as u64) as usize];
                            self.read_guest(other, at, bytes)?;
                            if bytes.iter().any(|&byte| byte != 0) {
                                self.write(id, at.wrapping_add(shift), bytes)?;
                            }
                        }
                    }
                }
            }
        }
        let granted: Vec<(Range<u64>, Permissions)> = self
            .memory(other)
            .permissions
            .overlapping(source.clone())
            .map(|(range, allowed)| {
                (
                    range.start.max(source.start)..range.end.min(source.end),
                    *allowed,
                )
            })
            .collect();
        for (range, allowed) in granted {
            self.set_permissions(
                id,
                range.start.wrapping_add(shift),
                range.end - range.start,
                allowed,
            )?;
        }
        Ok(())
    }
}

/// How form P runs its executions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostProcessConfig {
    /// How long an execution runs with no trap before the handler is asked about an interrupt, as at one from
    /// outside: the end of the guest's slice.
    pub slice: Duration,
}

/// One tick of a kernel built with HZ at 1000, the slice of a Linux task that runs alone on its CPU.
///
/// <https://github.com/torvalds/linux/blob/master/kernel/Kconfig.hz>
const DEFAULT_SLICE: Duration = Duration::from_millis(1);

impl Default for HostProcessConfig {
    fn default() -> Self {
        Self {
            slice: DEFAULT_SLICE,
        }
    }
}

/// Form P under the executor interface: the executor's state, shared with every memory it made.
pub struct HostProcess {
    host: Arc<HostProcessHost>,
    executor: Rc<RefCell<HostProcessExecutor>>,
    config: HostProcessConfig,
    /// Runs single instructions, each in a memory of its own; made at the first.
    single: Option<HostProcessExecutor>,
}

impl HostProcess {
    /// Stands in for the way the executor interface does not yet give to make an executor.
    pub fn new(host: Arc<HostProcessHost>) -> Self {
        Self::with_config(host, HostProcessConfig::default())
    }

    /// [`Self::new`] with its runs set by `config`.
    pub fn with_config(host: Arc<HostProcessHost>, config: HostProcessConfig) -> Self {
        Self {
            executor: Rc::new(RefCell::new(HostProcessExecutor::new(Arc::clone(&host)))),
            host,
            config,
            single: None,
        }
    }

    /// The executor's counts so far.
    pub fn counters(&self) -> super::Counters {
        lock(&self.executor).counters()
    }
}

/// One memory's stub, ended once its space and its page table are both dropped.
struct Held {
    executor: Rc<RefCell<HostProcessExecutor>>,
    id: MemoryId,
}

impl Drop for Held {
    fn drop(&mut self) {
        let mut executor = lock(&self.executor);
        executor.memory_drop(self.id);
        executor.drop_unmapped_blocks();
    }
}

impl Held {
    fn lock(&self) -> RefMut<'_, HostProcessExecutor> {
        lock(&self.executor)
    }
}

/// A guest memory of form P: a stub of the executor that made it.
pub struct HostProcessMemory {
    held: Rc<Held>,
}

/// The one holder of a form P memory's pages.
pub struct HostProcessPageTable {
    held: Rc<Held>,
}

impl HostProcessPageTable {
    /// Panics unless `other` was made by the same executor: its pages are another executor's stubs.
    fn same_executor(&self, other: &Self) {
        assert!(
            Rc::ptr_eq(&self.held.executor, &other.held.executor),
            "a memory of another executor"
        );
    }
}

/// Bytes of a form P memory, read and written by position in the stub's memfd.
pub struct HostProcessBytes<'space> {
    held: &'space Held,
    addresses: Range<u64>,
}

impl VolatileBytes for HostProcessBytes<'_> {
    fn len(&self) -> u64 {
        self.addresses.end - self.addresses.start
    }

    /// Reads all the bytes or, when they do not fit or the host refuses, none.
    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> Option<[u8; LENGTH]> {
        let mut bytes = [u8::MIN; LENGTH];
        (holds(self.len(), offset, LENGTH) && self.read_at(offset, &mut bytes) == LENGTH)
            .then_some(bytes)
    }

    /// A host refusal to read the stub's memfd reads none, counted and warned as "guest bytes refused".
    fn read_at(&self, offset: u64, into: &mut [u8]) -> usize {
        let count = copied(self.len(), offset, into.len());
        if count == usize::MIN {
            return count;
        }
        let mut executor = self.held.lock();
        match executor.read_guest(
            self.held.id,
            self.addresses.start + offset,
            &mut into[..count],
        ) {
            Ok(()) => count,
            Err(error) => {
                executor.guest_bytes_refused(error);
                0
            }
        }
    }
}

impl VolatileBytesMut for HostProcessBytes<'_> {
    /// Writes all the bytes or, when they do not fit or the host refuses, says none were written.
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) -> bool {
        holds(self.len(), offset, LENGTH) && self.write_at(offset, &bytes) == LENGTH
    }

    /// A host refusal to write the stub's memfd writes none, counted and warned as "guest bytes refused".
    fn write_at(&mut self, offset: u64, bytes: &[u8]) -> usize {
        let count = copied(self.len(), offset, bytes.len());
        if count == usize::MIN {
            return count;
        }
        let mut executor = self.held.lock();
        match executor.write(self.held.id, self.addresses.start + offset, &bytes[..count]) {
            Ok(()) => count,
            Err(error) => {
                executor.guest_bytes_refused(error);
                0
            }
        }
    }
}

impl MemorySpace for HostProcessMemory {
    type Bytes<'space> = HostProcessBytes<'space>;
    type PageTable = HostProcessPageTable;

    fn borrow(&self, addresses: Range<u64>) -> Result<HostProcessBytes<'_>, InvalidAddressError> {
        inside(&addresses)?;
        Ok(HostProcessBytes {
            held: &self.held,
            addresses,
        })
    }

    fn zero(&self, addresses: Range<u64>) -> Result<(), InvalidAddressError> {
        inside(&addresses)?;
        let mut executor = self.held.lock();
        let zeroed = executor.zero(
            self.held.id,
            addresses.start,
            addresses.end - addresses.start,
        );
        executor.drop_unmapped_blocks();
        zeroed.map_err(refused)
    }
}

impl PageTable for HostProcessPageTable {
    /// Every page the addresses touch gets the permissions.
    fn set_permissions(
        &mut self,
        addresses: Range<u64>,
        allowed: Permissions,
    ) -> Result<(), InvalidAddressError> {
        inside(&addresses)?;
        let pages = page_cover(&addresses);
        self.held
            .lock()
            .set_permissions(self.held.id, pages.start, pages.end - pages.start, allowed)
            .map_err(refused)
    }

    /// Only whole pages are mapped: addresses that do not start and end on a page are refused.
    fn map_from(
        &mut self,
        addresses: Range<u64>,
        other: &Self,
        other_start: u64,
    ) -> Result<(), MapMemoryError> {
        self.same_executor(other);
        let source =
            whole_pages(&addresses, other_start).map_err(MapMemoryError::InvalidAddress)?;
        let mut executor = self.held.lock();
        let mapped = executor.map_pages(self.held.id, addresses, other.held.id, source.start);
        executor.drop_unmapped_blocks();
        mapped.map_err(|error| match error {
            CpuError::BadAddress => MapMemoryError::InvalidAddress(InvalidAddressError),
            _ => MapMemoryError::OutOfMemory,
        })
    }

    fn unmap_from(&mut self, addresses: Range<u64>) -> Result<(), InvalidAddressError> {
        inside(&addresses)?;
        let mut executor = self.held.lock();
        let unmapped = executor.unmap_pages(self.held.id, addresses);
        executor.drop_unmapped_blocks();
        unmapped.map_err(refused)
    }

    /// Only whole pages are copied: addresses that do not start and end on a page are refused.
    fn copy_from(
        &mut self,
        addresses: Range<u64>,
        other: &Self,
        other_start: u64,
    ) -> Result<(), CopyMemoryError> {
        self.same_executor(other);
        let source =
            whole_pages(&addresses, other_start).map_err(CopyMemoryError::InvalidAddress)?;
        let mut executor = self.held.lock();
        let copied = executor.copy_pages(self.held.id, addresses, other.held.id, source.start);
        executor.drop_unmapped_blocks();
        copied.map_err(|error| match error {
            CpuError::BadAddress => CopyMemoryError::InvalidAddress(InvalidAddressError),
            _ => CopyMemoryError::OutOfMemory,
        })
    }
}

/// Why an instruction run alone was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SingleInstructionRefusal {
    /// The state's exclusive monitor holds an address, which no host call can set in a stub's thread.
    ExclusiveMonitorHeld(ExclusiveMonitor),
    /// The host refused a stub, a thread or a change to the state's memory.
    Host(CpuError),
}

impl BehaviorSource for HostProcess {
    type Architecture = Arm64<User>;
    type Error = SingleInstructionRefusal;

    /// Runs the instruction alone in a memory made of the deltas, its piece a stretch of that one instruction, never
    /// linked, so its first landing ends the run; the pages it may write are compared before and after.
    fn execute_single_instruction_in_place(
        &mut self,
        processor: &mut Processor<()>,
        memory: MemorySnapshot<'_, '_, Arm64<User>>,
        mutation_hook: &mut impl MemorySink<Arm64<User>>,
    ) -> Result<(), SingleInstructionRefusal> {
        if processor.exclusive_monitor != ExclusiveMonitor::Open {
            return Err(SingleInstructionRefusal::ExclusiveMonitorHeld(
                processor.exclusive_monitor,
            ));
        }
        let host = &self.host;
        let executor = self.single.get_or_insert_with(|| {
            let mut executor = HostProcessExecutor::new(Arc::clone(host));
            executor.lone = true;
            executor
        });
        let space = executor
            .memory_new()
            .map_err(SingleInstructionRefusal::Host)?;
        let ran = run_alone(
            executor,
            space,
            processor,
            memory.mutations,
            mutation_hook,
            self.config.slice,
        );
        executor.memory_drop(space);
        ran
    }
}

/// [`HostProcess::execute_single_instruction_in_place`] in the memory `space`, which the caller drops, each turn ended
/// after `slice`.
fn run_alone(
    executor: &mut HostProcessExecutor,
    space: MemoryId,
    processor: &mut Processor<()>,
    memory: &[MemoryDelta<'_, Arm64<User>>],
    mutation_hook: &mut impl MemorySink<Arm64<User>>,
    slice: Duration,
) -> Result<(), SingleInstructionRefusal> {
    let host = SingleInstructionRefusal::Host;
    let mut permissions = std::collections::BTreeMap::new();
    for delta in memory {
        match delta {
            MemoryDelta::PermissionAssignment {
                addresses,
                permission,
            } => {
                executor
                    .set_permissions(
                        space,
                        addresses.start,
                        addresses.end - addresses.start,
                        to_permissions(*permission),
                    )
                    .map_err(host)?;
                for page in addresses.clone().step_by(PAGE_SIZE as usize) {
                    permissions.insert(page, *permission);
                }
            }
            MemoryDelta::ValueAssignment { start, bytes } => {
                executor.write(space, *start, bytes).map_err(host)?;
            }
        }
    }
    let writable: Vec<u64> = permissions
        .iter()
        .filter(|(_, permission)| {
            matches!(
                permission,
                PagePermission::Mapped {
                    data_access: DataAccess::ReadWrite,
                    ..
                }
            )
        })
        .map(|(page, _)| *page)
        .collect();
    let read_page = |executor: &HostProcessExecutor, page: u64| {
        let mut bytes = vec![0; PAGE_SIZE as usize];
        executor.read_guest(space, page, &mut bytes).map(|()| bytes)
    };
    let before = writable
        .iter()
        .map(|page| read_page(executor, *page))
        .collect::<Result<Vec<_>, _>>()
        .map_err(host)?;
    let thread = executor.thread_new(space).map_err(host)?;
    executor.set_registers(thread, &to_register_block(processor));
    // Reached at the first instruction's end.
    let until = executor.guest_count(thread);
    let mut resume = Resume::FromRegisters;
    let mut registers = RegisterBlock::ZERO;
    let ran = loop {
        let when = StopWhen {
            slice: Some(slice),
            wanted: None,
        };
        let ran = executor.run_translated_trapping_counter(thread, resume, Some(until), when);
        executor.registers(thread, &mut registers);
        // A slice that ended before the instruction ran: neither its pc nor its count moved.
        if ran == Ran::Exit(Exit::Stop)
            && registers.pc == processor.program_counter
            && executor.guest_count(thread) == until
        {
            resume = Resume::Continue;
            continue;
        }
        // Otherwise a slice that ended with the pc where it started ended in a branch to itself, which every turn
        // round leaves as the first did: a direct branch writes at most the link, with the same address each time.
        break ran;
    };
    executor.print_warnings();
    let word = |executor: &HostProcessExecutor| {
        let mut word = [0; INSTRUCTION_SIZE as usize];
        let _ = executor.read_guest(space, processor.program_counter, &mut word);
        u32::from_le_bytes(word)
    };
    let exception = match ran {
        Ran::Exit(Exit::Stop) => None,
        Ran::Exit(Exit::Syscall(_)) => Some(system_call(word(executor))),
        Ran::Exit(Exit::MemoryFault { address, access }) => {
            let page = address & !(PAGE_SIZE - 1);
            let mapped = permissions
                .get(&page)
                .is_some_and(|permission| *permission != PagePermission::Unmapped);
            Some(abort(address | executor.fault_tag(thread), access, mapped))
        }
        Ran::Exit(other) => Some(to_exception(other, registers.pc, word(executor))),
        Ran::CounterRead => Some(counter_read(word(executor))),
    };
    *processor = to_processor(&registers, exception);
    for (page, before) in writable.iter().zip(before) {
        let after = read_page(executor, *page).map_err(host)?;
        report_changed_bytes(*page, &before, &after, mutation_hook);
    }
    executor.thread_drop(thread);
    Ok(())
}

impl Executor for HostProcess {
    type TranslatorConfig = ();
    type GuestMemory = HostProcessMemory;
    type Interrupter = HostProcessInterrupter;
    type Execution<'execution> = HostProcessExecution<'execution>;
    type CreateGuestMemoryError = CpuError;

    fn create_guest_memory(&self) -> Result<(HostProcessMemory, HostProcessPageTable), CpuError> {
        let id = lock(&self.executor).memory_new()?;
        let held = Rc::new(Held {
            executor: Rc::clone(&self.executor),
            id,
        });
        Ok((
            HostProcessMemory {
                held: Rc::clone(&held),
            },
            HostProcessPageTable { held },
        ))
    }

    fn prepare_execution<'execution>(
        &'execution mut self,
        processor: Processor<()>,
        memory: &'execution HostProcessMemory,
    ) -> (HostProcessExecution<'execution>, HostProcessInterrupter) {
        assert!(
            Rc::ptr_eq(&self.executor, &memory.held.executor),
            "a memory this executor made"
        );
        let interruption = Arc::new(Interruption::default());
        let interrupter = HostProcessInterrupter {
            interruption: Arc::clone(&interruption),
        };
        (
            HostProcessExecution {
                executor: &self.executor,
                memory,
                processor,
                interruption,
                slice: self.config.slice,
            },
            interrupter,
        )
    }
}

/// One execution of form P, run on a host thread of its memory's stub.
pub struct HostProcessExecution<'execution> {
    executor: &'execution RefCell<HostProcessExecutor>,
    memory: &'execution HostProcessMemory,
    processor: Processor<()>,
    interruption: Arc<Interruption>,
    slice: Duration,
}

impl Execution for HostProcessExecution<'_> {
    type ProcessorState = Processor<()>;
    /// Never made: the guest runs in another process, and nothing wakes a waiting future when that process answers, so
    /// every execution runs to its end.
    type Wait = core::future::Pending<()>;

    /// Runs until the next trap, then asks the handler, until an answer terminates the execution; the executor is not
    /// held while the handler runs, which may use the memories.
    fn run(self, handler: &mut impl TrapHandler) -> ExecutionStop<Processor<()>, Self::Wait> {
        let Self {
            executor: shared,
            memory,
            processor,
            interruption,
            slice,
        } = self;
        let id = memory.held.id;
        let mut executor = lock(shared);
        let Ok(thread) = executor.thread_new(id) else {
            return ExecutionStop::Terminated(Processor {
                exception: Some(stub_gone()),
                ..processor
            });
        };
        executor.set_registers(thread, &to_register_block(&processor));
        let index = executor.thread(thread).index;
        *interruption.target() = Some(executor.memory(id).stub.stop_target(index));
        let mut resume = Resume::FromRegisters;
        let ended = loop {
            let trap = run_until_trap(&mut executor, thread, resume, &interruption, slice);
            drop(executor);
            let next = ask_handler(handler, trap);
            executor = lock(shared);
            match next {
                // An interrupt answered continue before the thread entered goes on as it would have.
                Ok(Resume::Continue) if trap == Trap::InterruptBeforeEntry => {}
                Ok(next) => resume = next,
                Err(ended) => break ended,
            }
        };
        *interruption.target() = None;
        let mut registers = RegisterBlock::ZERO;
        executor.registers(thread, &mut registers);
        let exception = match ended {
            Ended::SystemCall => {
                let call = registers.pc - INSTRUCTION_SIZE;
                let mut word = [0; INSTRUCTION_SIZE as usize];
                let _ = executor.read_guest(id, call, &mut word);
                Some(system_call(u32::from_le_bytes(word)))
            }
            Ended::MemoryFault { address, access } => {
                let page = untagged(address) & !(PAGE_SIZE - 1);
                let mapped = executor.memory(id).permissions.get(&page).is_some();
                Some(abort(address, access, mapped))
            }
            Ended::Interrupt => None,
            Ended::CounterRead => Some(counter_read(word_at(&executor, id, registers.pc))),
            Ended::Exit(exit) => Some(to_exception(
                exit,
                registers.pc,
                word_at(&executor, id, registers.pc),
            )),
        };
        executor.thread_drop(thread);
        ExecutionStop::Terminated(to_processor(&registers, exception))
    }
}

/// Where a run stopped for the handler.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Trap {
    SystemCall(SystemCallRequest),
    /// A fault at the address as the chip reports it, its top byte kept.
    MemoryFault {
        address: u64,
        access: Access,
    },
    /// An interrupt asked for while the thread ran, which stopped it.
    Interrupt,
    /// An interrupt asked for before the thread entered, which did not run.
    InterruptBeforeEntry,
    /// A read of the counter, which the system answers: no handler is given it.
    CounterRead,
    /// An exit no handler is given.
    Exit(Exit),
}

/// How an execution ended.
enum Ended {
    /// A system call answered terminate: the state is after the call.
    SystemCall,
    MemoryFault {
        address: u64,
        access: Access,
    },
    /// An interrupt answered terminate.
    Interrupt,
    /// A read of the counter: the state is at it.
    CounterRead,
    /// An exit no handler is given.
    Exit(Exit),
}

/// Runs `thread` from `resume` until its next trap; an interrupt asked for is taken before the entry, or stops it, and
/// so does the end of `slice`, as an interrupt.
fn run_until_trap(
    executor: &mut HostProcessExecutor,
    thread: ThreadId,
    resume: Resume,
    interruption: &Interruption,
    slice: Duration,
) -> Trap {
    if interruption.requested.swap(false, Ordering::AcqRel) {
        return Trap::InterruptBeforeEntry;
    }
    let when = StopWhen {
        slice: Some(slice),
        wanted: Some(&interruption.requested),
    };
    let ran = executor.run_translated_trapping_counter(thread, resume, None, when);
    executor.print_warnings();
    match ran {
        Ran::Exit(Exit::Stop) => {
            interruption.requested.store(false, Ordering::Release);
            Trap::Interrupt
        }
        Ran::Exit(Exit::Syscall(request)) => {
            executor.counters.kernel_entries += 1;
            Trap::SystemCall(request)
        }
        Ran::Exit(Exit::MemoryFault { address, access }) => {
            executor.counters.kernel_entries += 1;
            Trap::MemoryFault {
                address: address | executor.fault_tag(thread),
                access,
            }
        }
        Ran::CounterRead => {
            executor.counters.kernel_entries += 1;
            Trap::CounterRead
        }
        Ran::Exit(other) => Trap::Exit(other),
    }
}

/// The handler's answer to a trap: how the thread resumes, or how the execution ended.
fn ask_handler(handler: &mut impl TrapHandler, trap: Trap) -> Result<Resume, Ended> {
    match trap {
        Trap::SystemCall(request) => match handler.handle_system_call(request) {
            SystemCallResponse::Return(value) => Ok(Resume::Return(value)),
            SystemCallResponse::Terminate => Err(Ended::SystemCall),
        },
        // The handler is given the address its pages are found at; the state the execution ends with keeps the tag.
        Trap::MemoryFault { address, access } => {
            match handler.handle_memory_fault(untagged(address), access) {
                MemoryFaultResponse::Retry => Ok(Resume::FromRegisters),
                MemoryFaultResponse::Terminate => Err(Ended::MemoryFault { address, access }),
            }
        }
        Trap::Interrupt | Trap::InterruptBeforeEntry => match handler.handle_interrupt() {
            InterruptResponse::Continue => Ok(Resume::Continue),
            InterruptResponse::Terminate => Err(Ended::Interrupt),
        },
        Trap::CounterRead => Err(Ended::CounterRead),
        Trap::Exit(exit) => Err(Ended::Exit(exit)),
    }
}

/// The executor's state, never held while a trap handler runs, which may use the memories.
fn lock(executor: &RefCell<HostProcessExecutor>) -> RefMut<'_, HostProcessExecutor> {
    executor.borrow_mut()
}

/// What an execution's interrupter and its run share.
#[derive(Default)]
struct Interruption {
    /// An interrupt asked for and not yet given to the handler.
    requested: AtomicBool,
    /// Where the stop goes while the run has a thread.
    target: Mutex<Option<StopTarget>>,
}

impl Interruption {
    fn target(&self) -> MutexGuard<'_, Option<StopTarget>> {
        self.target.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Interrupts one execution of form P: the stop signal to its thread, and a request its run takes before its next entry
/// or sends the stop again for, once a stop sent while the thread was between turns has landed in its wait.
pub struct HostProcessInterrupter {
    interruption: Arc<Interruption>,
}

impl ExecutionInterrupter for HostProcessInterrupter {
    fn interrupt(&self) {
        self.interruption.requested.store(true, Ordering::Release);
        if let Some(target) = &*self.interruption.target() {
            let _ = target.stop();
        }
    }
}

fn inside(addresses: &Range<u64>) -> Result<(), InvalidAddressError> {
    if addresses.start <= addresses.end
        && addresses.start >= GUEST.start
        && addresses.end <= GUEST.end
    {
        Ok(())
    } else {
        Err(InvalidAddressError)
    }
}

/// The other space's addresses of a mapping or copy to `addresses` from `other_start`, both whole pages inside.
fn whole_pages(
    addresses: &Range<u64>,
    other_start: u64,
) -> Result<Range<u64>, InvalidAddressError> {
    inside(addresses)?;
    let length = addresses.end - addresses.start;
    let source = other_start..other_start.checked_add(length).ok_or(InvalidAddressError)?;
    inside(&source)?;
    let whole = |at: u64| at.is_multiple_of(PAGE_SIZE);
    if whole(addresses.start) && whole(length) && whole(other_start) {
        Ok(source)
    } else {
        Err(InvalidAddressError)
    }
}

/// An address refused, or a panic: the memory space's methods have no error for a host that refuses its resources.
fn refused(error: CpuError) -> InvalidAddressError {
    match error {
        CpuError::BadAddress => InvalidAddressError,
        other => panic!("the host refused a change to a guest memory ({other:?})"),
    }
}

fn to_permissions(permission: PagePermission) -> Permissions {
    match permission {
        PagePermission::Unmapped => Permissions::empty(),
        PagePermission::Mapped {
            data_access,
            instruction_fetch,
        } => {
            let data = match data_access {
                DataAccess::Forbidden => Permissions::empty(),
                DataAccess::ReadOnly => Permissions::READ,
                DataAccess::ReadWrite => Permissions::READ | Permissions::WRITE,
            };
            let fetch = match instruction_fetch {
                InstructionFetch::Forbidden => Permissions::empty(),
                InstructionFetch::Allowed => Permissions::EXECUTE,
            };
            data | fetch
        }
    }
}

fn to_register_block(processor: &Processor<()>) -> RegisterBlock {
    RegisterBlock {
        x: processor.general_purpose_registers,
        sp: processor.stack_pointer,
        pc: processor.program_counter,
        pstate: u64::from(processor.condition_flags.bits()),
        v: processor
            .vector_registers
            .map(|value| [value as u64, (value >> u64::BITS) as u64]),
        fpsr: processor.floating_point_status as u32,
        fpcr: processor.floating_point_control as u32,
        tpidr_el0: processor.software_thread_id,
    }
}

/// The processor the registers hold; the exclusive monitor is open, as no host call reads a stub thread's.
fn to_processor(registers: &RegisterBlock, exception: Option<Exception>) -> Processor<()> {
    Processor {
        general_purpose_registers: registers.x,
        stack_pointer: registers.sp,
        program_counter: registers.pc,
        condition_flags: ConditionFlags::from_bits_truncate(registers.pstate as u32),
        vector_registers: registers
            .v
            .map(|[low, high]| u128::from(low) | u128::from(high) << u64::BITS),
        floating_point_control: u64::from(registers.fpcr),
        floating_point_status: u64::from(registers.fpsr),
        software_thread_id: registers.tpidr_el0,
        exception,
        ..ZERO_PROCESSOR
    }
}

/// The exception of the system call instruction `word`.
fn system_call(word: u32) -> Exception {
    Exception::SupervisorCall {
        immediate: IMM16.read(word) as u16,
    }
}

/// The abort of an access to `address`, whose page held no permission unless `mapped`.
fn abort(address: u64, access: Access, mapped: bool) -> Exception {
    let status = if untagged(address) >= Arm64::<User>::ADDRESSABLE.end {
        FaultStatus::TranslationFaultLevel0
    } else if mapped {
        FaultStatus::PermissionFaultLevel3
    } else {
        FaultStatus::TranslationFaultLevel3
    };
    match access {
        Access::Execute => Exception::InstructionAbort { status, address },
        Access::Read => Exception::DataAbort {
            status,
            access: AccessDirection::Read,
            address,
        },
        Access::Write => Exception::DataAbort {
            status,
            access: AccessDirection::Write,
            address,
        },
    }
}

/// The exception a stub that ended gives: an SError, the interface having no other way to say the guest's process is
/// gone.
fn stub_gone() -> Exception {
    Exception::Undecoded {
        syndrome: ESR_EL1::EC::SError.value,
        fault_address: u64::MIN,
    }
}

/// The exception of an exit no handler is given, at `pc`, whose instruction is `word`.
fn to_exception(exit: Exit, pc: u64, word: u32) -> Exception {
    match exit {
        Exit::Breakpoint { comment } => Exception::Breakpoint { comment },
        // An access to a system register that the translation refused, which the chip refuses with a trap at EL0.
        Exit::IllegalInstruction => {
            system_access_trapped(word).unwrap_or(Exception::UndefinedInstruction)
        }
        Exit::AlignmentFault { address } if address == pc => {
            Exception::ProgramCounterAlignmentFault { address }
        }
        Exit::AlignmentFault { .. } => Exception::StackPointerAlignmentFault,
        Exit::MemoryFaultWithoutRegisters
        | Exit::Syscall(_)
        | Exit::MemoryFault { .. }
        | Exit::Stop => stub_gone(),
    }
}

/// The exception of the read of the counter `word`, which the chip refuses at EL0 and the system answers.
fn counter_read(word: u32) -> Exception {
    system_access_trapped(word).expect("the counter read the translation stopped at traps")
}

/// The trap of the system register move `word` where the chip traps it at EL0, as its instruction list says.
fn system_access_trapped(word: u32) -> Option<Exception> {
    let direction = match word & SYSTEM_MOVE.mask {
        read if read == SYSTEM_MOVE.value | SYSTEM_MOVE_READ => AccessDirection::Read,
        write if write == SYSTEM_MOVE.value => AccessDirection::Write,
        _ => return None,
    };
    let mut processor = ZERO_PROCESSOR;
    match simulate_system_register_move(
        &mut processor,
        word,
        direction,
        NEOVERSE_V2_SYSTEM_REGISTERS,
    ) {
        Err(trapped @ Exception::SystemAccessTrapped(_)) => Some(trapped),
        Ok(()) | Err(_) => None,
    }
}

/// [MSR (register)](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/MSR--register---Move-general-purpose-register-to-system-register-),
/// and with [`SYSTEM_MOVE_READ`] set [MRS](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/MRS--Move-system-register-to-general-purpose-register-).
const SYSTEM_MOVE: FixedBits = FixedBits {
    mask: 0xFFF0_0000,
    value: 0xD510_0000,
};
/// The L bit of a system register move: set in a read.
const SYSTEM_MOVE_READ: u32 = 1 << 21;

/// The instruction word at `pc` of memory `id`, zero where it cannot be read.
fn word_at(executor: &HostProcessExecutor, id: MemoryId, pc: u64) -> u32 {
    let mut word = [0; INSTRUCTION_SIZE as usize];
    let _ = executor.read_guest(id, pc, &mut word);
    u32::from_le_bytes(word)
}

/// The address without its top byte, which the chip ignores in an address of the lower half at EL0 (TCR_EL1.TBI0, as
/// Linux sets it).
fn untagged(address: u64) -> u64 {
    address & !super::native::TAG
}

/// How many bytes a copy at the offset moves: the shorter of the buffer and what lies from the offset to the end.
/// Returns whether all `count` bytes from the offset lie inside `length` bytes.
fn holds(length: u64, offset: u64, count: usize) -> bool {
    u64::try_from(count)
        .ok()
        .and_then(|count| offset.checked_add(count))
        .is_some_and(|end| end <= length)
}

fn copied(length: u64, offset: u64, buffer: usize) -> usize {
    length.checked_sub(offset).map_or(usize::MIN, |left| {
        buffer.min(usize::try_from(left).unwrap_or(usize::MAX))
    })
}
