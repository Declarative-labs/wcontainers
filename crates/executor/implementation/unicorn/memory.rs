//! One address space of the stand-in: a unicorn engine whose guest memory is host memory lent to it, under the mapping
//! rule of the unicorn trait (`unicorn/interface.rs`).
//!
//! THE SPACE'S RULE, which the hostile-guest test below checks: unicorn maps each host memory once, allowing everything,
//! and the guest reaches a byte only through its TLB, which the TLB hook fills from the page table alone. The space's own
//! pages are one host memory at the physical addresses equal to theirs; each block of shared pages the space shows is a
//! host memory of its own, mapped past them at a physical address no other block of the space ever had. A page refusing
//! an access gets a physical page nothing maps, so the access faults at the address the guest used. Every change of the
//! page table or of the shared ranges flushes the TLB before the guest next runs, and our side reaches every byte only
//! through views of the host memories, so the guest and our side see the same bytes and nothing is copied between turns.
//! The helper code that passes the predicate registers in and out of a turn is one more host memory, mapped where the
//! space's own pages end, which the TLB hook translates only while that code runs, at EL1, whose translations unicorn
//! keeps apart from those of EL0, where the guest always runs.
//! A read of RNDR or RNDRRS is undefined, as on a chip without FEAT_RNG.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use wcontainers_abi::{
    Access, CpuError, Exit, PAGE_SIZE, Permissions, RegisterBlock, SYSTEM_CALL_ARGUMENT_COUNT,
    SystemCallNumber, SystemCallRequest,
};
use wcontainers_processor_architecture_arm64::encoding::IMM16;
use wcontainers_processor_architecture_arm64::{INSTRUCTION_SIZE, PREDICATE_REGISTERS};
use wcontainers_unicorn::{
    Arch, Arm64CpuModel, Arm64Insn, HookType, MemType, Mode, Prot, RegisterARM64, RegisterARM64CP,
    Requests, TlbEntry, TlbType, Unicorn, uc_error,
};
use wcontainers_unicorn_direct::DirectUnicorn;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

use crate::standin::Unsupported;

/// The engine every space of the stand-in runs on.
pub(crate) type Emulator = DirectUnicorn<Guest>;

// QEMU's exception numbers, as unicorn's interrupt hook reports them.
/// [EXCP_UDEF](https://github.com/unicorn-engine/unicorn/blob/master/qemu/target/arm/cpu.h).
const EXCEPTION_UNDEFINED: u32 = 1;
/// [EXCP_SWI](https://github.com/unicorn-engine/unicorn/blob/master/qemu/target/arm/cpu.h).
const EXCEPTION_SYSCALL: u32 = 2;
/// [EXCP_DATA_ABORT](https://github.com/unicorn-engine/unicorn/blob/master/qemu/target/arm/cpu.h).
const EXCEPTION_DATA_ABORT: u32 = 4;
/// [EXCP_BKPT](https://github.com/unicorn-engine/unicorn/blob/master/qemu/target/arm/cpu.h).
const EXCEPTION_BREAKPOINT: u32 = 7;

/// [PSTATE](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/SPSR-EL1--Saved-Program-Status-Register--EL1-)
/// of a program Linux runs: EL0 on SP_EL0 (M is 0b0000), interrupts unmasked, the condition flags loaded apart.
const USER_PSTATE: u64 = 0;
/// PSTATE at EL1 with its own stack pointer (M\[3:0\] 0b0101), where the helper code runs.
const HELPER_PSTATE: u64 = 0b0101;
/// [SCTLR_EL1](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/SCTLR-EL1--System-Control-Register--EL1-)
/// as op0, op1, CRn, CRm and op2.
const SYSTEM_CONTROL: RegisterARM64CP = RegisterARM64CP::new().op0(3).op1(0).crn(1).crm(0).op2(0);
/// The SCTLR_EL1 bits Linux sets for its programs that QEMU leaves clear: UCI (bit 26, cache maintenance at EL0), UCT
/// (bit 15, CTR_EL0 at EL0) and DZE (bit 14, DC ZVA at EL0).
const USER_CONTROLS_SET: u64 = (1 << 26) + (1 << 15) + (1 << 14);
/// The SCTLR_EL1 bit Linux clears that QEMU sets: nTWI (bit 16), so that EL1 traps WFI at EL0.
const USER_CONTROLS_CLEAR: u64 = 1 << 16;
/// [CPACR_EL1](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/CPACR-EL1--Architectural-Feature-Access-Control-Register)
/// with FPEN (bits 21:20) and ZEN (bits 17:16) at 0b11: neither floating point nor SVE traps at EL0.
const USER_FEATURE_ACCESS: u64 = (0b11 << 20) + (0b11 << 16);
/// [CPTR_EL3](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/CPTR-EL3--Architectural-Feature-Trap-Register--EL3-)
/// as op0, op1, CRn, CRm and op2: unicorn's model has EL3, which traps SVE until EZ is set.
const MONITOR_FEATURE_TRAPS: RegisterARM64CP =
    RegisterARM64CP::new().op0(3).op1(6).crn(1).crm(1).op2(2);
/// CPTR_EL3 with EZ (bit 8) set and every trap bit clear.
const MONITOR_TRAPS_NONE: u64 = 1 << 8;
/// [TCR_EL1](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/TCR-EL1--Translation-Control-Register--EL1-)
/// as op0, op1, CRn, CRm and op2.
const TRANSLATION_CONTROL: RegisterARM64CP =
    RegisterARM64CP::new().op0(3).op1(0).crn(2).crm(0).op2(2);
/// TCR_EL1 as Linux sets it for a program's addresses: T0SZ (bits 5:0) at 16 for 48-bit addresses, which sets where a
/// pointer authentication code lies, and TBI0 (bit 37), so a data address's top byte is a tag the access ignores.
const USER_TRANSLATION_CONTROL: u64 = (64 - 48) + (1 << 37);
/// [CNTKCTL_EL1](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/CNTKCTL-EL1--Counter-timer-Kernel-Control-Register)
/// as op0, op1, CRn, CRm and op2.
const COUNTER_CONTROL: RegisterARM64CP = RegisterARM64CP::new().op0(3).op1(0).crn(14).crm(1).op2(0);
/// CNTKCTL_EL1 with EL0PCTEN and EL0VCTEN (bits 0 and 1) clear, and every other EL0 timer access too: a read of the
/// counter or its frequency at EL0 traps to EL1, so the kernel answers it from its own clock and a replay repeats it.
const USER_COUNTERS_TRAPPED: u64 = 0;

/// RNDR and RNDRRS as op0, op1, CRn, CRm and op2.
const RANDOM_NUMBER_REGISTERS: [RegisterARM64CP; 2] = [
    RegisterARM64CP::new().op0(3).op1(3).crn(2).crm(4).op2(0),
    RegisterARM64CP::new().op0(3).op1(3).crn(2).crm(4).op2(1),
];

/// The bits of a lower-half address below its tag, the top byte TBI0 leaves out of translation.
pub(crate) const UNTAGGED: u64 = (1 << 56) - 1;

/// The count of instructions or of microseconds that unicorn takes as no limit.
const UNICORN_NO_LIMIT: usize = 0;
const UNICORN_NO_TIMEOUT: u64 = 0;
/// The slice that runs one instruction, at one instruction a nanosecond.
const ONE_INSTRUCTION_NANOSECONDS: u64 = ONE_INSTRUCTION_COUNT as u64;
/// The count of instructions unicorn runs that is one instruction.
const ONE_INSTRUCTION_COUNT: usize = 1;

/// A page's length as an index into host memory.
const PAGE_BYTES: usize = PAGE_SIZE as usize;
/// The pages one bit of a touched-page word stands for.
const PAGES_PER_WORD: u64 = u64::BITS as u64;
/// The most pages a copy between host memories moves at once.
const PAGES_PER_COPY: u64 = 16;

/// Where unicorn maps the first block of shared pages a space shows, past every address of a space.
const SHARED_BASE: u64 = 1 << 52;
/// Where the pages that stand for refusing guest pages start, past every block of shared pages.
const FAULT_PAGES: u64 = 1 << 60;
/// The pages of the helper code that loads and stores the predicates, then the page they pass through.
const HELPER_PAGES: u64 = 2;
/// Where the helper's pages are while its code runs, the first upper-half address (bit 55 set), which the TLB hook
/// translates at no other time; unicorn maps them at the physical address where the space's own pages end.
const HELPER_ADDRESS: u64 = 0x0080_0000_0000_0000;
/// Where the predicates pass through, the helper's second page.
const HELPER_DATA: u64 = HELPER_ADDRESS + PAGE_SIZE;

/// What the engine's hooks read and record: the space's page table, and what stopped the turn.
#[derive(Default)]
pub(crate) struct Guest {
    /// What each page allows, as the kernel last said.
    pages: Vec<Permissions>,
    /// The ranges that show shared pages, by their start, each with its end and the physical address of its start.
    physical: BTreeMap<u64, (u64, u64)>,
    /// The pages of addresses found refusing an access since the TLB was last flushed, each translated to a page of
    /// [`FAULT_PAGES`] by its place here, so the fault hook gives back the address the guest used.
    fault_pages: Vec<u64>,
    exception: Option<u32>,
    fault: Option<(u64, Access)>,
    /// Instructions of the blocks entered, for how long the turn took.
    instructions: u64,
    /// When a turn on the machine's clock ends, whatever it has run: on the clock at the
    /// resolution of the machine's tick, which is cheap to read at every block, as Linux looks at
    /// CPU time at its tick.
    deadline: Option<coarsetime::Instant>,
    /// Raised from another thread to end the turn at the next block.
    interrupt: Option<Arc<AtomicBool>>,
    /// Whether the run stopped at a read of a random-number register, which it skipped: from then on every access is
    /// refused, so the rest of the block unicorn runs before it stops changes no memory, and its state is put back.
    random_number_read: bool,
    /// Whether the helper code runs, the only time the TLB hook translates the helper's pages.
    helper: bool,
}

/// What stopped a run, as the hooks recorded it.
struct Stopped {
    exception: Option<u32>,
    fault: Option<(u64, Access)>,
    instructions: u64,
    random_number_read: bool,
}

impl Guest {
    /// Forgets what stopped the last run, for one that ends at the deadline or the interrupt.
    fn start_run(
        &mut self,
        deadline: Option<coarsetime::Instant>,
        interrupt: Option<Arc<AtomicBool>>,
    ) {
        self.exception = None;
        self.fault = None;
        self.random_number_read = false;
        self.instructions = u64::MIN;
        self.deadline = deadline;
        self.interrupt = interrupt;
    }

    /// Returns what stopped the run.
    fn take_stopped(&mut self) -> Stopped {
        self.deadline = None;
        self.interrupt = None;
        Stopped {
            exception: self.exception.take(),
            fault: self.fault.take(),
            instructions: std::mem::take(&mut self.instructions),
            random_number_read: std::mem::take(&mut self.random_number_read),
        }
    }

    /// Returns the TLB entry of a page of addresses for the access: the physical page that holds it with what the page
    /// allows, or a physical page nothing maps when the page refuses the access.
    fn translate(&mut self, page: u64, needed: Prot) -> TlbEntry {
        if self.random_number_read {
            return self.refuse(page, needed);
        }
        if self.helper && (page == HELPER_ADDRESS || page == HELPER_DATA) {
            return TlbEntry {
                paddr: self.pages.len() as u64 * PAGE_SIZE + (page - HELPER_ADDRESS),
                perms: Prot::ALL,
            };
        }
        let address = untag(page);
        let allowed = usize::try_from(address / PAGE_SIZE)
            .ok()
            .and_then(|index| self.pages.get(index))
            .map_or(Prot::NONE, |permissions| prot(*permissions));
        if allowed.0 & needed.0 != needed.0 {
            return self.refuse(page, needed);
        }
        let paddr = match self.physical.range(..=address).next_back() {
            Some((start, (end, base))) if address < *end => base + (address - start),
            _ => address,
        };
        TlbEntry {
            paddr,
            perms: allowed,
        }
    }

    /// Returns the TLB entry of a page of addresses that refuses the access: a physical page nothing maps, which stands
    /// for the page.
    fn refuse(&mut self, page: u64, needed: Prot) -> TlbEntry {
        let place = self
            .fault_pages
            .iter()
            .position(|kept| *kept == page)
            .unwrap_or_else(|| {
                self.fault_pages.push(page);
                self.fault_pages.len() - 1
            });
        // Only the access asked for, so another kind of access to the page is translated again.
        TlbEntry {
            paddr: FAULT_PAGES + place as u64 * PAGE_SIZE,
            perms: needed,
        }
    }

    /// Returns the address the guest used for the physical address a fault gave, which a page of [`FAULT_PAGES`] stands
    /// for.
    fn to_guest_address(&self, address: u64) -> u64 {
        let place = address
            .checked_sub(FAULT_PAGES)
            .map(|offset| offset / PAGE_SIZE);
        place
            .and_then(|place| self.fault_pages.get(usize::try_from(place).ok()?))
            .map_or(address, |page| page + address % PAGE_SIZE)
    }
}

/// Returns an address without its tag, as TBI0 has it for a lower-half address; an upper-half one keeps bit 55, so it
/// lies past every space and reaches no page.
fn untag(address: u64) -> u64 {
    address & UNTAGGED
}

/// Returns the permission an access needs.
fn to_needed(access: MemType) -> Prot {
    match access {
        MemType::WRITE => Prot::WRITE,
        MemType::FETCH => Prot::EXEC,
        _ => Prot::READ,
    }
}

/// Pages that may hold something other than zeros, one bit each.
#[derive(Clone)]
struct TouchedPages {
    words: Vec<u64>,
}

impl TouchedPages {
    fn new(pages: u64) -> Self {
        Self {
            words: vec![u64::MIN; to_index(pages.div_ceil(PAGES_PER_WORD))],
        }
    }

    fn touch(&mut self, pages: Range<u64>) {
        for page in pages {
            self.words[to_index(page / PAGES_PER_WORD)] |= 1 << (page % PAGES_PER_WORD);
        }
    }

    fn forget(&mut self, page: u64) {
        self.words[to_index(page / PAGES_PER_WORD)] &= !(1 << (page % PAGES_PER_WORD));
    }

    fn contains(&self, page: u64) -> bool {
        self.words[to_index(page / PAGES_PER_WORD)] & (1 << (page % PAGES_PER_WORD)) != 0
    }

    /// Returns the touched pages among the pages, in order, passing over words with none.
    fn list(&self, pages: Range<u64>) -> Vec<u64> {
        let mut listed = Vec::new();
        let mut page = pages.start;
        while page < pages.end {
            if self.words[to_index(page / PAGES_PER_WORD)] == u64::MIN {
                page = (page / PAGES_PER_WORD + 1) * PAGES_PER_WORD;
                continue;
            }
            if self.contains(page) {
                listed.push(page);
            }
            page += 1;
        }
        listed
    }

    /// Returns every touched page, in order, and forgets them all.
    fn take_all(&mut self) -> Vec<u64> {
        let mut taken = Vec::new();
        for (index, word) in self.words.iter_mut().enumerate() {
            let mut left = std::mem::take(word);
            while left != u64::MIN {
                let bit = u64::from(left.trailing_zeros());
                taken.push(index as u64 * PAGES_PER_WORD + bit);
                left &= left - 1;
            }
        }
        taken
    }
}

/// Returns the pages as runs of pages that follow each other, none longer than [`PAGES_PER_COPY`].
fn to_runs(pages: &[u64]) -> Vec<Range<u64>> {
    let mut runs: Vec<Range<u64>> = Vec::new();
    for page in pages {
        match runs.last_mut() {
            Some(run) if run.end == *page && run.end - run.start < PAGES_PER_COPY => run.end += 1,
            _ => runs.push(*page..*page + 1),
        }
    }
    runs
}

/// Copies the bytes of the pages, in runs of pages next to each other, from one host memory to another, `shift` bytes
/// earlier there.
fn copy_pages<U: Unicorn<Guest>>(
    from: &U::HostMemory,
    pages: &[u64],
    to: &U::HostMemory,
    shift: u64,
) {
    for run in to_runs(pages) {
        let at = run.start * PAGE_SIZE;
        copy_between::<U>(from, at..run.end * PAGE_SIZE, to, at - shift);
    }
}

/// Copies the bytes at the offsets of one host memory to the same length from an offset of another.
fn copy_between<U: Unicorn<Guest>>(
    from: &U::HostMemory,
    offsets: Range<u64>,
    to: &U::HostMemory,
    at: u64,
) {
    let mut bytes = vec![u8::MIN; to_index(offsets.end - offsets.start)];
    U::host_memory_bytes(from, offsets)
        .expect("copied bytes lie inside their host memory")
        .read(&mut bytes);
    U::host_memory_bytes(to, at..at + bytes.len() as u64)
        .expect("copied bytes lie inside their host memory")
        .write(&bytes);
}

/// Pages that several spaces may show, in host memory that lives while any shows them.
pub(crate) struct SharedPages<U: Unicorn<Guest> = Emulator> {
    length: u64,
    memory: U::HostMemory,
    touched: RefCell<TouchedPages>,
    /// Counts the changes of the bytes no space's store hook sees: our side's writes and the turns of guests that may
    /// write them, so a space drops what it translated from them after one.
    changes: Cell<u64>,
}

impl<U: Unicorn<Guest>> SharedPages<U> {
    /// Returns new zeroed pages for the number of bytes.
    pub(crate) fn new(length: u64) -> Result<Self, CpuError> {
        // A host memory of no bytes is refused, so an empty block holds one page no one reaches.
        let pages = length.div_ceil(PAGE_SIZE).max(1);
        let memory = U::new_host_memory(pages * PAGE_SIZE).map_err(|_| CpuError::OutOfMemory)?;
        Ok(Self {
            length,
            memory,
            touched: RefCell::new(TouchedPages::new(pages)),
            changes: Cell::new(u64::MIN),
        })
    }

    /// Returns new pages holding these pages' bytes, which take host memory only for the pages that hold any.
    pub(crate) fn copy(&self) -> Result<Self, CpuError> {
        let copy = Self::new(self.length)?;
        let touched = self
            .touched
            .borrow()
            .list(0..self.length.div_ceil(PAGE_SIZE));
        copy_pages::<U>(&self.memory, &touched, &copy.memory, u64::MIN);
        for page in touched {
            copy.touched.borrow_mut().touch(page..page + 1);
        }
        Ok(copy)
    }

    pub(crate) fn len(&self) -> u64 {
        self.length
    }

    /// Copies the bytes from the offset into the buffer, which must lie inside the pages.
    pub(crate) fn read(&self, offset: u64, into: &mut [u8]) {
        U::host_memory_bytes(&self.memory, offset..offset + into.len() as u64)
            .expect("the bytes read lie inside the pages")
            .read(into);
    }

    /// Returns the length of its host memory, whole pages.
    fn host_length(&self) -> u64 {
        self.length.div_ceil(PAGE_SIZE).max(1) * PAGE_SIZE
    }

    /// Copies the buffer to the offset, which must lie inside the pages.
    pub(crate) fn write(&self, offset: u64, from: &[u8]) {
        if from.is_empty() {
            return;
        }
        let end = offset + from.len() as u64;
        U::host_memory_bytes(&self.memory, offset..end)
            .expect("the bytes written lie inside the pages")
            .write(from);
        self.touched
            .borrow_mut()
            .touch(offset / PAGE_SIZE..end.div_ceil(PAGE_SIZE));
        self.changes.set(self.changes.get().wrapping_add(1));
    }

    fn is_touched(&self, page: u64) -> bool {
        self.touched.borrow().contains(page)
    }
}

/// A range of a space that shows shared pages.
pub(crate) struct Shown<U: Unicorn<Guest> = Emulator> {
    end: u64,
    pub(crate) pages: Rc<SharedPages<U>>,
    /// Where in the shared pages the range's start lies.
    offset: u64,
    /// Whether the range was mapped from elsewhere, so a copy shows the pages too instead of their bytes.
    pub(crate) mapped: bool,
}

impl<U: Unicorn<Guest>> Clone for Shown<U> {
    fn clone(&self) -> Self {
        Self {
            end: self.end,
            pages: Rc::clone(&self.pages),
            offset: self.offset,
            mapped: self.mapped,
        }
    }
}

/// A part of a space: its own pages, or shared pages it shows.
pub(crate) enum Part<U: Unicorn<Guest> = Emulator> {
    Own,
    Shown {
        pages: Rc<SharedPages<U>>,
        offset: u64,
        mapped: bool,
    },
}

/// A block of shared pages unicorn maps for a space, where, and how many of its changes the space's translations know of.
struct Base<U: Unicorn<Guest>> {
    pages: Rc<SharedPages<U>>,
    address: u64,
    /// The count of the block's changes unicorn's translations of it know of, none when unknown.
    seen: Option<u64>,
}

pub(crate) struct Memory<U: Unicorn<Guest> = Emulator> {
    unicorn: U,
    /// The CPU state as made, with the exclusive monitor clear, put back before each turn: a return to
    /// a program clears the monitor (`ClearExclusiveLocal` at exception return), and nothing of one
    /// thread's turn may reach another's.
    fresh: U::Context,
    /// The bytes of the space's own pages, all of its addresses, which unicorn maps at the same physical addresses.
    own: U::HostMemory,
    /// The helper's code and the page the predicates pass through, which unicorn maps where the space's own pages end.
    helper: U::HostMemory,
    /// Ranges that show shared pages, by their start.
    shared: BTreeMap<u64, Shown<U>>,
    /// The blocks of shared pages unicorn maps, past the space's own pages.
    bases: Vec<Base<U>>,
    /// Where the next block is mapped.
    next_base: u64,
    /// Whether the page table or the shared ranges changed since unicorn's TLB and mappings last followed them.
    stale: bool,
    /// The blocks the guest may write, as the TLB last followed the pages.
    writable: Vec<Rc<SharedPages<U>>>,
    /// The addresses of each block the guest may run, as the TLB last followed the pages.
    executable: Vec<(Rc<SharedPages<U>>, Range<u64>)>,
    /// Own pages that may hold something other than zeros, so a copy copies only those.
    touched: TouchedPages,
    /// Whether unicorn may hold translations of the space's code, which a write of our side then makes stale.
    translated: bool,
    /// Whether its translated blocks count instructions. Unicorn adds its counting hook without
    /// translating again, so blocks made without it would never stop at a turn's end.
    counting: bool,
    /// Where its address space ends.
    end: u64,
    /// SCTLR_EL1 under the controls Linux gives its programs.
    user_control: u64,
}

impl<U: Unicorn<Guest>> Memory<U> {
    pub(crate) fn new(end: u64) -> Result<Self, CpuError> {
        let guest = Guest {
            pages: vec![Permissions::empty(); to_index(end / PAGE_SIZE)],
            ..Guest::default()
        };
        let mut unicorn =
            U::new(Arch::ARM64, Mode::ARM, guest).map_err(|_| CpuError::NotSupported)?;
        unicorn
            .ctl_set_cpu_model(Arm64CpuModel::MAX as i32)
            .expect("unicorn has the max ARM64 model");
        // A run would stop at its `until` address as at a WFI, which a guest may branch to: with exits on and none set,
        // no address stops it.
        unicorn.ctl_exits_enable().expect("unicorn's exits enabled");
        unicorn
            .add_intr_hook(|guest: &mut Guest, requests: &mut Requests, exception| {
                guest.exception.get_or_insert(exception);
                requests.stop = true;
            })
            .expect("adding the interrupt hook");
        // QEMU's max model reads RNDR and RNDRRS from a generator of the host thread, which every space and execution of
        // the stand-in shares: each read is undefined instead, as on a chip without FEAT_RNG, which the kernel presents.
        // Unicorn stops only once the block ends, so the hook saves the state at the read and the TLB refuses every
        // access until then, the next block's fetch among them, which stops the run.
        unicorn
            .add_insn_sys_hook_arm64(
                Arm64Insn::UC_ARM64_INS_MRS,
                1,
                0,
                |guest: &mut Guest, requests: &mut Requests, _, system| {
                    if !is_random_number_register(system) {
                        return false;
                    }
                    if !guest.random_number_read {
                        guest.random_number_read = true;
                        guest.exception = Some(EXCEPTION_UNDEFINED);
                        requests.save_context = true;
                        requests.flush_tlb = true;
                    }
                    true
                },
            )
            .expect("adding the system register hook");
        unicorn
            .add_block_hook(
                1,
                0,
                |guest: &mut Guest, requests: &mut Requests, _, size| {
                    guest.instructions += u64::from(size) / INSTRUCTION_SIZE;
                    requests.stop = guest
                        .deadline
                        .is_some_and(|deadline| coarsetime::Instant::now() >= deadline)
                        || guest
                            .interrupt
                            .as_ref()
                            .is_some_and(|interrupt| interrupt.load(Ordering::Acquire));
                },
            )
            .expect("adding the block hook");
        let invalid = HookType(
            HookType::MEM_READ_UNMAPPED.0
                | HookType::MEM_WRITE_UNMAPPED.0
                | HookType::MEM_FETCH_UNMAPPED.0
                | HookType::MEM_READ_PROT.0
                | HookType::MEM_WRITE_PROT.0
                | HookType::MEM_FETCH_PROT.0,
        );
        unicorn
            .add_mem_hook(
                invalid,
                1,
                0,
                |guest: &mut Guest, _: &mut Requests, kind, address, _, _| {
                    if guest.random_number_read {
                        return false;
                    }
                    let access = match kind {
                        MemType::WRITE_UNMAPPED | MemType::WRITE_PROT => Access::Write,
                        MemType::FETCH_UNMAPPED | MemType::FETCH_PROT => Access::Execute,
                        _ => Access::Read,
                    };
                    // QEMU stores an access that crosses pages one byte at a time and goes on past the first
                    // byte that faults, so the first is the instruction's fault.
                    let address = guest.to_guest_address(address);
                    guest.fault.get_or_insert((address, access));
                    false
                },
            )
            .expect("adding the fault hook");
        // Every address is translated by the page table: QEMU's own translation with the MMU off would reach every
        // byte unicorn maps, raise an address beyond its physical addresses as an abort with no address, and drop a
        // tag from a fault's address.
        unicorn
            .add_tlb_hook(1, 0, |guest: &mut Guest, _: &mut Requests, page, access| {
                Some(guest.translate(page, to_needed(access)))
            })
            .expect("adding the TLB hook");
        unicorn
            .ctl_set_tlb_type(TlbType::VIRTUAL)
            .expect("setting unicorn's TLB");
        let user_control = enter_user_level(&mut unicorn);
        let fresh = unicorn
            .context_init()
            .expect("saving unicorn's fresh CPU state");
        let own = U::new_host_memory(end).map_err(|_| CpuError::OutOfMemory)?;
        unicorn
            .mem_map_host_memory(u64::MIN, end, Prot::ALL, &own, u64::MIN)
            .expect("mapping a space's own pages in unicorn");
        let helper =
            U::new_host_memory(HELPER_PAGES * PAGE_SIZE).map_err(|_| CpuError::OutOfMemory)?;
        for (at, code) in [
            (u64::MIN, to_code(&PREDICATE_LOADER)),
            (PREDICATE_SAVER, to_code(&PREDICATE_SAVER_CODE)),
        ] {
            U::host_memory_bytes(&helper, at..at + code.len() as u64)
                .expect("the helper code lies on its page")
                .write(&code);
        }
        unicorn
            .mem_map_host_memory(end, HELPER_PAGES * PAGE_SIZE, Prot::ALL, &helper, u64::MIN)
            .expect("mapping the helper's pages in unicorn");
        Ok(Self {
            unicorn,
            fresh,
            own,
            helper,
            shared: BTreeMap::new(),
            bases: Vec::new(),
            next_base: SHARED_BASE,
            stale: true,
            writable: Vec::new(),
            executable: Vec::new(),
            touched: TouchedPages::new(end / PAGE_SIZE),
            counting: false,
            translated: false,
            end,
            user_control,
        })
    }

    pub(crate) fn end(&self) -> u64 {
        self.end
    }

    /// Makes the space all zeros allowing nothing again, with nothing translated, as a new space is.
    pub(crate) fn clear(&mut self) {
        let zeros = [u8::MIN; PAGE_BYTES];
        for page in self.touched.take_all() {
            self.own_bytes(page_bytes(page, self.end)).write(&zeros);
        }
        self.shared.clear();
        self.unicorn.get_data_mut().pages.fill(Permissions::empty());
        self.unicorn
            .ctl_flush_tb()
            .expect("flushing unicorn's translated blocks");
        self.translated = false;
        self.stale = true;
    }

    /// Returns what each page allows.
    fn pages(&self) -> &[Permissions] {
        &self.unicorn.get_data().pages
    }

    /// Returns a view of the space's own bytes at the addresses.
    fn own_bytes(&self, addresses: Range<u64>) -> U::Bytes {
        U::host_memory_bytes(&self.own, addresses)
            .expect("a space's addresses lie inside its own memory")
    }

    /// Returns what the page at the address allows, nothing past the end of the space.
    pub(crate) fn read_permissions(&self, address: u64) -> Permissions {
        usize::try_from(address / PAGE_SIZE)
            .ok()
            .and_then(|page| self.pages().get(page).copied())
            .unwrap_or_else(Permissions::empty)
    }

    /// Returns the addresses as host indices if they lie inside the space.
    pub(crate) fn range(&self, address: u64, length: u64) -> Result<Range<usize>, CpuError> {
        let end = address.checked_add(length).ok_or(CpuError::BadAddress)?;
        if end > self.end {
            return Err(CpuError::BadAddress);
        }
        Ok(to_index(address)..to_index(end))
    }

    /// Returns the shared range holding the address, with its start.
    fn find_shown(&self, address: u64) -> Option<(u64, &Shown<U>)> {
        self.shared
            .range(..=address)
            .next_back()
            .filter(|(_, shown)| address < shown.end)
            .map(|(start, shown)| (*start, shown))
    }

    /// Returns where the part of the space holding the address ends: its shared range's end, or the next one's start.
    fn part_end(&self, address: u64) -> u64 {
        match self.find_shown(address) {
            Some((_, shown)) => shown.end,
            None => self
                .shared
                .range(address..)
                .next()
                .map_or(self.end, |(start, _)| *start),
        }
    }

    /// Copies the bytes at the address into the buffer, whatever the pages allow.
    pub(crate) fn read(&self, address: u64, into: &mut [u8]) -> Result<(), CpuError> {
        self.range(address, into.len() as u64)?;
        let mut done = usize::MIN;
        while done < into.len() {
            let at = address + done as u64;
            let count = to_index((self.part_end(at) - at).min((into.len() - done) as u64));
            let piece = &mut into[done..done + count];
            match self.find_shown(at) {
                Some((start, shown)) => shown.pages.read(shown.offset + (at - start), piece),
                None => {
                    self.own_bytes(at..at + count as u64).read(piece);
                }
            }
            done += count;
        }
        Ok(())
    }

    /// Copies the buffer to the address, whatever the pages allow.
    pub(crate) fn write(&mut self, address: u64, from: &[u8]) -> Result<(), CpuError> {
        self.range(address, from.len() as u64)?;
        let mut done = usize::MIN;
        while done < from.len() {
            let at = address + done as u64;
            let count = to_index((self.part_end(at) - at).min((from.len() - done) as u64));
            let piece = &from[done..done + count];
            let end = at + count as u64;
            match self.find_shown(at) {
                Some((start, shown)) => shown.pages.write(shown.offset + (at - start), piece),
                None => {
                    self.own_bytes(at..end).write(piece);
                    self.touched.touch(at / PAGE_SIZE..end.div_ceil(PAGE_SIZE));
                    self.forget_code(at..end);
                }
            }
            done += count;
        }
        Ok(())
    }

    /// Sets the bytes over the addresses to zero and ends any sharing there.
    pub(crate) fn zero(&mut self, addresses: Range<u64>) -> Result<(), CpuError> {
        self.range(addresses.start, addresses.end - addresses.start)?;
        self.unshare(addresses.clone());
        let zeros = [u8::MIN; PAGE_BYTES];
        for page in addresses.start / PAGE_SIZE..addresses.end.div_ceil(PAGE_SIZE) {
            let bytes = page_bytes(page, self.end);
            let cut = bytes.start.max(addresses.start)..bytes.end.min(addresses.end);
            if cut == bytes {
                self.forget_page(page);
            } else {
                self.write(cut.start, &zeros[..to_index(cut.end - cut.start)])?;
            }
        }
        Ok(())
    }

    /// Makes an own page read as zeros.
    fn forget_page(&mut self, page: u64) {
        if self.touched.contains(page) {
            let bytes = page_bytes(page, self.end);
            self.own_bytes(bytes.clone())
                .write(&[u8::MIN; PAGE_BYTES][..to_index(bytes.end - bytes.start)]);
            self.touched.forget(page);
            self.forget_code(bytes);
        }
    }

    /// Sets what the pages over the addresses allow, dropping first what unicorn translated from pages that no longer
    /// allow running, while its TLB still reaches them: the next translation of a page made executable again then reads
    /// the bytes it holds by then.
    pub(crate) fn set_permissions(&mut self, addresses: Range<u64>, allowed: Permissions) {
        if !allowed.contains(Permissions::EXECUTE) {
            self.forget_code(addresses.clone());
        }
        let pages = to_index(addresses.start / PAGE_SIZE)..to_index(addresses.end / PAGE_SIZE);
        self.unicorn.get_data_mut().pages[pages].fill(allowed);
        self.remap(addresses);
    }

    /// Returns what the pages over the addresses allow, one entry a page.
    pub(crate) fn list_permissions(&self, addresses: Range<u64>) -> Vec<Permissions> {
        self.pages()[to_index(addresses.start / PAGE_SIZE)..to_index(addresses.end / PAGE_SIZE)]
            .to_vec()
    }

    /// Sets what the pages from the address allow, one entry a page; the caller remaps them.
    pub(crate) fn copy_permissions(&mut self, start: u64, permissions: &[Permissions]) {
        let end = start + permissions.len() as u64 * PAGE_SIZE;
        if permissions
            .iter()
            .any(|allowed| !allowed.contains(Permissions::EXECUTE))
        {
            self.forget_code(start..end);
        }
        let first = to_index(start / PAGE_SIZE);
        self.unicorn.get_data_mut().pages[first..first + permissions.len()]
            .copy_from_slice(permissions);
    }

    /// Drops what unicorn translated from the executable pages over the addresses, after their code changed.
    pub(crate) fn forget_code(&mut self, addresses: Range<u64>) {
        if !self.translated {
            return;
        }
        let runs = self.list_executable(addresses);
        if runs.is_empty() {
            return;
        }
        self.sync();
        for run in runs {
            // Unicorn translates the run's first address and drops as many bytes from its physical page on, so a run
            // stops at the end of the part of the space it starts in.
            let mut at = run.start;
            while at < run.end {
                let end = self.part_end(at).min(run.end);
                self.unicorn
                    .ctl_remove_cache(at, end)
                    .expect("dropping unicorn's translations");
                at = end;
            }
        }
    }

    /// Returns the runs of executable pages over the addresses, each cut to them.
    fn list_executable(&self, addresses: Range<u64>) -> Vec<Range<u64>> {
        let mut runs: Vec<Range<u64>> = Vec::new();
        let first = addresses.start / PAGE_SIZE;
        let last = addresses.end.div_ceil(PAGE_SIZE);
        for (page, allowed) in (first..last).zip(&self.pages()[to_index(first)..to_index(last)]) {
            if !allowed.contains(Permissions::EXECUTE) {
                continue;
            }
            let start = (page * PAGE_SIZE).max(addresses.start);
            let end = ((page + 1) * PAGE_SIZE).min(addresses.end);
            match runs.last_mut() {
                Some(run) if run.end == start => run.end = end,
                _ => runs.push(start..end),
            }
        }
        runs
    }

    /// Returns the parts of the space over the addresses, each cut to them, with its start and end.
    pub(crate) fn list_parts(&self, addresses: Range<u64>) -> Vec<(Range<u64>, Part<U>)> {
        let mut parts = Vec::new();
        let mut at = addresses.start;
        while at < addresses.end {
            let end = self.part_end(at).min(addresses.end);
            match self.find_shown(at) {
                Some((start, shown)) => parts.push((
                    at..end,
                    Part::Shown {
                        pages: Rc::clone(&shown.pages),
                        offset: shown.offset + (at - start),
                        mapped: shown.mapped,
                    },
                )),
                None => parts.push((at..end, Part::Own)),
            }
            at = end;
        }
        parts
    }

    /// Returns whether the page may hold something other than zeros.
    pub(crate) fn is_touched(&self, page: u64) -> bool {
        match self.find_shown(page * PAGE_SIZE) {
            Some((start, shown)) => shown
                .pages
                .is_touched((shown.offset + (page * PAGE_SIZE - start)) / PAGE_SIZE),
            None => self.touched.contains(page),
        }
    }

    /// Returns whether the page, which shows no shared pages, may hold something other than zeros.
    pub(crate) fn is_own_touched(&self, page: u64) -> bool {
        self.touched.contains(page)
    }

    /// Takes the addresses out of the shared ranges, splitting those at its ends, and returns the parts taken.
    ///
    /// The addresses taken read as whatever the space's own pages last held there.
    pub(crate) fn unshare(&mut self, addresses: Range<u64>) -> Vec<(Range<u64>, Shown<U>)> {
        let overlapping: Vec<u64> = self
            .shared
            .range(..addresses.end)
            .filter(|(_, shown)| shown.end > addresses.start)
            .map(|(start, _)| *start)
            .collect();
        let mut taken = Vec::new();
        for range_start in overlapping {
            let shown = self.shared.remove(&range_start).expect("a shared range");
            if range_start < addresses.start {
                self.shared.insert(
                    range_start,
                    Shown {
                        end: addresses.start,
                        ..shown.clone()
                    },
                );
            }
            if shown.end > addresses.end {
                self.shared.insert(
                    addresses.end,
                    Shown {
                        offset: shown.offset + (addresses.end - range_start),
                        ..shown.clone()
                    },
                );
            }
            let from = range_start.max(addresses.start);
            let to = shown.end.min(addresses.end);
            let offset = shown.offset + (from - range_start);
            taken.push((
                from..to,
                Shown {
                    end: to,
                    offset,
                    ..shown
                },
            ));
        }
        if !taken.is_empty() {
            self.remap(addresses);
        }
        taken
    }

    /// Makes the addresses show the shared pages from the offset.
    pub(crate) fn show_unmapped(
        &mut self,
        addresses: Range<u64>,
        pages: Rc<SharedPages<U>>,
        offset: u64,
        mapped: bool,
    ) {
        self.unshare(addresses.clone());
        self.shared.insert(
            addresses.start,
            Shown {
                end: addresses.end,
                pages,
                offset,
                mapped,
            },
        );
        self.remap(addresses);
    }

    /// Makes the addresses show the shared pages from the offset.
    pub(crate) fn show(
        &mut self,
        addresses: Range<u64>,
        pages: Rc<SharedPages<U>>,
        offset: u64,
        mapped: bool,
    ) {
        self.show_unmapped(addresses, pages, offset, mapped);
    }

    /// Ends the sharing over the addresses, the space keeping as its own what the shared pages held.
    pub(crate) fn keep_shared_bytes(&mut self, addresses: Range<u64>) {
        for (taken, shown) in self.unshare(addresses) {
            let mut bytes = vec![u8::MIN; to_index(taken.end - taken.start)];
            shown.pages.read(shown.offset, &mut bytes);
            self.write(taken.start, &bytes)
                .expect("a shared range lies inside the space");
        }
    }

    /// Ends the sharing over the addresses where they were mapped from elsewhere, those parts reading as zeros.
    pub(crate) fn drop_mappings(&mut self, addresses: Range<u64>) {
        let mapped: Vec<Range<u64>> = self
            .list_parts(addresses)
            .into_iter()
            .filter_map(|(range, part)| match part {
                Part::Shown { mapped: true, .. } => Some(range),
                _ => None,
            })
            .collect();
        for range in mapped {
            self.unshare(range.clone());
            for page in range.start / PAGE_SIZE..range.end.div_ceil(PAGE_SIZE) {
                self.forget_page(page);
            }
        }
    }

    /// Makes the space's own pages over the addresses shared pages it shows, and returns every part as shared pages.
    pub(crate) fn share_out(
        &mut self,
        addresses: Range<u64>,
    ) -> Result<Vec<(Range<u64>, Rc<SharedPages<U>>, u64)>, CpuError> {
        let mut shared = Vec::new();
        for (range, part) in self.list_parts(addresses) {
            match part {
                Part::Shown { pages, offset, .. } => shared.push((range, pages, offset)),
                Part::Own => {
                    let pages = Rc::new(SharedPages::new(range.end - range.start)?);
                    let first = range.start / PAGE_SIZE;
                    let touched = self.touched.list(first..range.end / PAGE_SIZE);
                    copy_pages::<U>(&self.own, &touched, &pages.memory, range.start);
                    for page in touched {
                        pages
                            .touched
                            .borrow_mut()
                            .touch(page - first..page - first + 1);
                    }
                    self.show_unmapped(range.clone(), Rc::clone(&pages), u64::MIN, false);
                    shared.push((range, pages, u64::MIN));
                }
            }
        }
        Ok(shared)
    }

    /// Points every shared range at the pages `to_copy` gives for its pages.
    pub(crate) fn retarget(
        &mut self,
        mut to_copy: impl FnMut(&Rc<SharedPages<U>>) -> Rc<SharedPages<U>>,
    ) {
        for shown in self.shared.values_mut() {
            shown.pages = to_copy(&shown.pages);
        }
        self.remap(0..self.end);
    }

    /// Returns whether the page lies in a range that shows shared pages.
    fn is_shared(&self, page: u64) -> bool {
        self.find_shown(page * PAGE_SIZE).is_some()
    }

    /// A copy with the same bytes, permissions and shared ranges, on a new unicorn engine.
    pub(crate) fn duplicate(&self) -> Result<Self, CpuError> {
        let mut copy = Self::new(self.end)?;
        let own: Vec<u64> = self
            .touched
            .list(0..self.end / PAGE_SIZE)
            .into_iter()
            .filter(|page| !self.is_shared(*page))
            .collect();
        copy_pages::<U>(&self.own, &own, &copy.own, u64::MIN);
        copy.touched.clone_from(&self.touched);
        copy.unicorn
            .get_data_mut()
            .pages
            .clone_from(&self.unicorn.get_data().pages);
        copy.shared = self.shared.clone();
        Ok(copy)
    }

    /// Makes unicorn follow the page table and the shared ranges over the addresses before the guest next runs, and
    /// records that the guest may write the pages there that allow it.
    pub(crate) fn remap(&mut self, addresses: Range<u64>) {
        self.stale = true;
        for (range, part) in self.list_parts(addresses) {
            for page in range.start / PAGE_SIZE..range.end.div_ceil(PAGE_SIZE) {
                if !self.pages()[to_index(page)].contains(Permissions::WRITE) {
                    continue;
                }
                match &part {
                    Part::Own => self.touched.touch(page..page + 1),
                    Part::Shown { pages, offset, .. } => {
                        let at = (offset + (page * PAGE_SIZE - range.start)) / PAGE_SIZE;
                        pages.touched.borrow_mut().touch(at..at + 1);
                    }
                }
            }
        }
    }

    /// Makes unicorn's mappings and TLB follow the shared ranges and the page table, if either changed.
    fn sync(&mut self) {
        if !self.stale {
            return;
        }
        self.stale = false;
        let shown: Vec<Rc<SharedPages<U>>> = self
            .shared
            .values()
            .map(|shown| Rc::clone(&shown.pages))
            .collect();
        for pages in &shown {
            if self.bases.iter().any(|base| Rc::ptr_eq(&base.pages, pages)) {
                continue;
            }
            let address = self.next_base;
            let length = pages.host_length();
            self.unicorn
                .mem_map_host_memory(address, length, Prot::ALL, &pages.memory, u64::MIN)
                .expect("mapping a block of shared pages in unicorn");
            self.next_base = address + length;
            self.bases.push(Base {
                pages: Rc::clone(pages),
                address,
                seen: None,
            });
        }
        let unused: Vec<(u64, u64)> = self
            .bases
            .iter()
            .filter(|base| !shown.iter().any(|pages| Rc::ptr_eq(&base.pages, pages)))
            .map(|base| (base.address, base.pages.host_length()))
            .collect();
        for (address, length) in unused {
            self.unicorn
                .mem_unmap(address, length)
                .expect("unmapping a block of shared pages unicorn has");
            self.bases.retain(|base| base.address != address);
        }
        let physical = self
            .shared
            .iter()
            .map(|(start, shown)| {
                let base = self
                    .bases
                    .iter()
                    .find(|base| Rc::ptr_eq(&base.pages, &shown.pages))
                    .expect("a block shown is mapped");
                (*start, (shown.end, base.address + shown.offset))
            })
            .collect();
        self.writable.clear();
        self.executable.clear();
        for (start, shown) in &self.shared {
            let pages = &self.unicorn.get_data().pages
                [to_index(start / PAGE_SIZE)..to_index(shown.end.div_ceil(PAGE_SIZE))];
            if pages
                .iter()
                .any(|allowed| allowed.contains(Permissions::WRITE))
                && !self
                    .writable
                    .iter()
                    .any(|block| Rc::ptr_eq(block, &shown.pages))
            {
                self.writable.push(Rc::clone(&shown.pages));
            }
            for (page, allowed) in (*start / PAGE_SIZE..).zip(pages) {
                let at = page * PAGE_SIZE;
                if !allowed.contains(Permissions::EXECUTE) {
                    continue;
                }
                match self.executable.last_mut() {
                    Some((block, run)) if Rc::ptr_eq(block, &shown.pages) && run.end == at => {
                        run.end = at + PAGE_SIZE;
                    }
                    _ => self
                        .executable
                        .push((Rc::clone(&shown.pages), at..at + PAGE_SIZE)),
                }
            }
        }
        let guest = self.unicorn.get_data_mut();
        guest.physical = physical;
        guest.fault_pages.clear();
        self.unicorn
            .ctl_flush_tlb()
            .expect("flushing unicorn's TLB");
    }

    /// Drops what unicorn translated from every executable block whose pages changed since its translations were made.
    fn refresh_shared_code(&mut self) {
        let mut stale = Vec::new();
        for base in &mut self.bases {
            let changes = base.pages.changes.get();
            if base.seen == Some(changes) {
                continue;
            }
            base.seen = Some(changes);
            stale.extend(
                self.executable
                    .iter()
                    .filter(|(pages, _)| Rc::ptr_eq(pages, &base.pages))
                    .map(|(_, addresses)| addresses.clone()),
            );
        }
        for addresses in stale {
            self.forget_code(addresses);
        }
    }

    /// Counts a change of every block the guest could write in the turn just run, which this space's own translations
    /// of it already know of, since unicorn drops a translation itself at a guest's store to its physical page.
    fn count_guest_writes(&mut self) {
        for pages in &self.writable {
            pages.changes.set(pages.changes.get().wrapping_add(1));
        }
        for base in &mut self.bases {
            if self
                .writable
                .iter()
                .any(|pages| Rc::ptr_eq(pages, &base.pages))
            {
                base.seen = Some(base.pages.changes.get());
            }
        }
    }

    /// Writes the registers into unicorn over whatever else its CPU holds.
    fn load_registers(&mut self, registers: &RegisterBlock) -> Result<(), uc_error> {
        let unicorn = &mut self.unicorn;
        for (index, value) in registers.x.iter().enumerate() {
            unicorn.reg_write(x_register(index), *value)?;
        }
        unicorn.reg_write(RegisterARM64::SP as i32, registers.sp)?;
        unicorn.reg_write(RegisterARM64::PC as i32, registers.pc)?;
        unicorn.reg_write(RegisterARM64::NZCV as i32, registers.pstate)?;
        for (index, value) in registers.v.iter().enumerate() {
            let mut bytes = [0u8; 16];
            bytes[..8].copy_from_slice(&value[0].to_le_bytes());
            bytes[8..].copy_from_slice(&value[1].to_le_bytes());
            unicorn.reg_write_long(q_register(index), &bytes)?;
        }
        unicorn.reg_write(RegisterARM64::FPSR as i32, u64::from(registers.fpsr))?;
        unicorn.reg_write(RegisterARM64::FPCR as i32, u64::from(registers.fpcr))?;
        unicorn.reg_write(RegisterARM64::TPIDR_EL0 as i32, registers.tpidr_el0)?;
        Ok(())
    }

    fn save_registers(&self, registers: &mut RegisterBlock) -> Result<(), uc_error> {
        let unicorn = &self.unicorn;
        for (index, value) in registers.x.iter_mut().enumerate() {
            *value = unicorn.reg_read(x_register(index))?;
        }
        registers.sp = unicorn.reg_read(RegisterARM64::SP as i32)?;
        registers.pc = unicorn.reg_read(RegisterARM64::PC as i32)?;
        registers.pstate =
            unicorn.reg_read(RegisterARM64::NZCV as i32)? & wcontainers_abi::pstate::NZCV;
        for (index, value) in registers.v.iter_mut().enumerate() {
            let bytes = unicorn.reg_read_long(q_register(index))?;
            value[0] = u64::from_le_bytes(bytes[..8].try_into().expect("16 bytes"));
            value[1] = u64::from_le_bytes(bytes[8..16].try_into().expect("16 bytes"));
        }
        registers.fpsr = unicorn.reg_read(RegisterARM64::FPSR as i32)? as u32;
        registers.fpcr = unicorn.reg_read(RegisterARM64::FPCR as i32)? as u32;
        registers.tpidr_el0 = unicorn.reg_read(RegisterARM64::TPIDR_EL0 as i32)?;
        Ok(())
    }

    /// Runs the registers on this memory and returns why they came back with the number of instructions run.
    ///
    /// Instructions are counted in whole blocks. With a slice, it stops after that many instructions; with a
    /// deadline, also once the machine's clock passes it; with an interrupt, also once it is raised. With predicates,
    /// the turn starts with them and gives back what it left in them; without, it starts with them all zero.
    pub(crate) fn run_turn(
        &mut self,
        registers: &mut RegisterBlock,
        predicates: Option<&mut Predicates>,
        slice_nanoseconds: Option<u64>,
        deadline: Option<coarsetime::Instant>,
        interrupt: Option<Arc<AtomicBool>>,
    ) -> (Result<Exit, Unsupported>, u64) {
        self.unicorn
            .context_restore(&self.fresh)
            .expect("restoring unicorn's fresh CPU state");
        let Some(predicates) = predicates else {
            return self.run_loaded(registers, slice_nanoseconds, deadline, interrupt);
        };
        U::host_memory_bytes(&self.helper, PAGE_SIZE..PAGE_SIZE + PREDICATE_BYTES as u64)
            .expect("the predicates lie on the helper's page")
            .write(&predicates.to_bytes());
        self.run_helper(HELPER_ADDRESS, PREDICATE_LOADER.len());
        let ran = self.run_loaded(registers, slice_nanoseconds, deadline, interrupt);
        self.run_helper(HELPER_ADDRESS + PREDICATE_SAVER, PREDICATE_SAVER_CODE.len());
        let mut bytes = [u8::MIN; PREDICATE_BYTES];
        U::host_memory_bytes(&self.helper, PAGE_SIZE..PAGE_SIZE + PREDICATE_BYTES as u64)
            .expect("the predicates lie on the helper's page")
            .read(&mut bytes);
        *predicates = Predicates::from_bytes(&bytes);
        ran
    }

    /// Runs as [`Memory::run_turn`] does, on what unicorn's CPU holds besides the registers.
    fn run_loaded(
        &mut self,
        registers: &mut RegisterBlock,
        slice_nanoseconds: Option<u64>,
        deadline: Option<coarsetime::Instant>,
        interrupt: Option<Arc<AtomicBool>>,
    ) -> (Result<Exit, Unsupported>, u64) {
        self.sync();
        self.refresh_shared_code();
        self.load_registers(registers)
            .expect("loading registers into unicorn");
        self.unicorn.get_data_mut().start_run(deadline, interrupt);
        let count = slice_nanoseconds.map_or(UNICORN_NO_LIMIT, |nanoseconds| {
            usize::try_from(nanoseconds.max(ONE_INSTRUCTION_NANOSECONDS)).unwrap_or(usize::MAX)
        });
        let result = self.start(registers.pc, count);
        let stopped = self.unicorn.get_data_mut().take_stopped();
        if stopped.random_number_read {
            let at_read = self
                .unicorn
                .take_hook_context()
                .expect("the hook saved the state at the read");
            self.unicorn
                .context_restore(&at_read)
                .expect("restoring the state at the read");
            // The rest of the block left only refusals, and unicorn asks the TLB hook again for a page an access was
            // refused at, so no turn after this one sees them.
        }
        self.save_registers(registers)
            .expect("reading registers from unicorn");
        // A fetch that faults leaves the program counter at the address fetched, where unicorn leaves it at the
        // instruction before when that one branched there in the same run.
        if let Some((address, Access::Execute)) = stopped.fault {
            registers.pc = address;
        }
        self.count_guest_writes();
        (
            self.to_exit(result, &stopped, registers),
            stopped.instructions,
        )
    }

    /// Starts unicorn at the address for the count of instructions, none for no limit, with its TLB following the
    /// page table.
    fn start(&mut self, address: u64, count: usize) -> Result<(), uc_error> {
        self.sync();
        let counting = count > UNICORN_NO_LIMIT;
        if counting && !self.counting {
            self.unicorn
                .ctl_flush_tb()
                .expect("flushing unicorn's translated blocks");
        }
        // Unicorn drops its blocks itself when counting stops.
        self.counting = counting;
        self.translated = true;
        self.unicorn
            .emu_start(address, u64::MAX, UNICORN_NO_TIMEOUT, count)
    }

    /// Puts unicorn's CPU in the PSTATE, its level among it, rebuilding the flags its translations read.
    fn enter_level(&mut self, pstate: u64) {
        self.unicorn
            .reg_write(RegisterARM64::PSTATE as i32, pstate)
            .expect("writing PSTATE");
        // A write of a system register through `CP_REG` is what makes unicorn rebuild those flags.
        self.unicorn
            .reg_write_arm64_coproc(&SYSTEM_CONTROL.val(self.user_control))
            .expect("writing SCTLR_EL1");
    }

    /// Runs the count of instructions of helper code at the address with X0 holding the predicates' address, at EL1,
    /// whose translations unicorn keeps apart from EL0's: so the helper's entries never serve the guest, which never
    /// leaves EL0, and the guest's entries outlive the helper's run.
    fn run_helper(&mut self, code: u64, count: usize) {
        self.unicorn
            .reg_write(x_register(PREDICATE_BASE), HELPER_DATA)
            .expect("writing X0");
        self.enter_level(HELPER_PSTATE);
        self.unicorn.get_data_mut().helper = true;
        self.unicorn.get_data_mut().start_run(None, None);
        let result = self.start(code, count);
        let stopped = self.unicorn.get_data_mut().take_stopped();
        self.unicorn.get_data_mut().helper = false;
        self.enter_level(USER_PSTATE);
        assert!(
            result.is_ok() && stopped.exception.is_none() && stopped.fault.is_none(),
            "the predicate helper code ran: {result:?}, exception {:?}, fault {:?}",
            stopped.exception,
            stopped.fault
        );
    }

    /// Returns what the hooks recorded and unicorn's result as the exit they are.
    fn to_exit(
        &self,
        result: Result<(), uc_error>,
        stopped: &Stopped,
        registers: &RegisterBlock,
    ) -> Result<Exit, Unsupported> {
        // A jump to an address that is not a multiple of 4 faults on alignment before any fetch.
        if let Some((address, access)) = stopped.fault {
            if access == Access::Execute && !address.is_multiple_of(INSTRUCTION_SIZE) {
                return Ok(Exit::AlignmentFault { address });
            }
            return Ok(Exit::MemoryFault { address, access });
        }
        let pc = registers.pc;
        Ok(match (result, stopped.exception) {
            (_, Some(EXCEPTION_SYSCALL)) => {
                let x = &registers.x;
                Exit::Syscall(SystemCallRequest {
                    number: SystemCallNumber(x[wcontainers_abi::SYSTEM_CALL_NUMBER_REGISTER]),
                    arguments: x[..SYSTEM_CALL_ARGUMENT_COUNT]
                        .try_into()
                        .expect("a system call's arguments are registers"),
                })
            }
            (_, Some(EXCEPTION_BREAKPOINT)) => {
                let mut instruction = [u8::MIN; INSTRUCTION_SIZE as usize];
                self.read(pc, &mut instruction)
                    .expect("the breakpoint's instruction lies inside the space");
                let comment = u16::try_from(IMM16.read(u32::from_le_bytes(instruction)))
                    .expect("a breakpoint's comment is 16 bits");
                Exit::Breakpoint { comment }
            }
            // QEMU raises a fetch from a pc that is not a multiple of 4 as undefined.
            (_, Some(EXCEPTION_UNDEFINED)) if !pc.is_multiple_of(INSTRUCTION_SIZE) => {
                Exit::AlignmentFault { address: pc }
            }
            (_, Some(EXCEPTION_UNDEFINED)) | (Err(uc_error::INSN_INVALID), None) => {
                Exit::IllegalInstruction
            }
            // Permission and mapping faults come through the fault hook, so a data abort here is QEMU's
            // alignment check.
            (_, Some(EXCEPTION_DATA_ABORT)) => return Err(Unsupported::AlignmentFault { pc }),
            (Ok(()), None) => Exit::Stop,
            (result, exception) => {
                return Err(Unsupported::UnknownStop {
                    pc,
                    result,
                    exception,
                });
            }
        })
    }
}

/// Returns whether the system register is [RNDR](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/RNDR--Random-Number)
/// (op0 3, op1 3, CRn 2, CRm 4, op2 0) or [RNDRRS](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/RNDRRS--Reseeded-Random-Number) (op2 1).
fn is_random_number_register(system: &RegisterARM64CP) -> bool {
    RANDOM_NUMBER_REGISTERS.iter().any(|register| {
        (
            register.op0,
            register.op1,
            register.crn,
            register.crm,
            register.op2,
        ) == (system.op0, system.op1, system.crn, system.crm, system.op2)
    })
}

/// Returns unicorn's permissions of a page that allows what the permissions do: both name reading, writing and running
/// by the bits 1, 2 and 4.
fn prot(permissions: Permissions) -> Prot {
    Prot(u32::from(permissions.bits()))
}

/// Unicorn's number of the general register `X<index>`; X0 to X28 are numbered in a run, X29 and X30 apart.
pub(crate) fn x_register(index: usize) -> i32 {
    match index {
        0..=28 => RegisterARM64::X0 as i32 + index as i32,
        29 => RegisterARM64::X29 as i32,
        30 => RegisterARM64::X30 as i32,
        _ => panic!("no general register X{index}"),
    }
}

/// Unicorn's number of the vector register `Q<index>`; Q0 to Q31 are numbered in a run.
pub(crate) fn q_register(index: usize) -> i32 {
    assert!(index < 32, "no vector register Q{index}");
    RegisterARM64::Q0 as i32 + index as i32
}

/// Returns the addresses of the page, cut at the end given.
fn page_bytes(page: u64, end: u64) -> Range<u64> {
    let start = page * PAGE_SIZE;
    start..(start + PAGE_SIZE).min(end.max(start))
}

/// Returns the number as an index into host memory.
fn to_index(number: u64) -> usize {
    usize::try_from(number).expect("an address of a space fits in host memory")
}

/// Puts unicorn's CPU at EL0 under the controls Linux gives its programs, from EL1h where unicorn starts it, and returns
/// the SCTLR_EL1 it wrote.
///
/// A write of a system register through `CP_REG` is what makes unicorn rebuild the flags its translations read, so the
/// level is changed before it.
fn enter_user_level<U: Unicorn<Guest>>(unicorn: &mut U) -> u64 {
    unicorn
        .reg_write(RegisterARM64::CPACR_EL1 as i32, USER_FEATURE_ACCESS)
        .expect("writing CPACR_EL1");
    unicorn
        .reg_write_arm64_coproc(&MONITOR_FEATURE_TRAPS.val(MONITOR_TRAPS_NONE))
        .expect("writing CPTR_EL3");
    unicorn
        .reg_write_arm64_coproc(&TRANSLATION_CONTROL.val(USER_TRANSLATION_CONTROL))
        .expect("writing TCR_EL1");
    unicorn
        .reg_write_arm64_coproc(&COUNTER_CONTROL.val(USER_COUNTERS_TRAPPED))
        .expect("writing CNTKCTL_EL1");
    unicorn
        .reg_write(RegisterARM64::PSTATE as i32, USER_PSTATE)
        .expect("writing PSTATE");
    let mut control = SYSTEM_CONTROL;
    unicorn
        .reg_read_arm64_coproc(&mut control)
        .expect("reading SCTLR_EL1");
    // Every bit the two sets name is cleared first, so adding the bits to set gives each bit once.
    let user = (control.val & !(USER_CONTROLS_CLEAR + USER_CONTROLS_SET)) + USER_CONTROLS_SET;
    unicorn
        .reg_write_arm64_coproc(&SYSTEM_CONTROL.val(user))
        .expect("writing SCTLR_EL1");
    user
}

/// The bytes of one predicate register at a 128-bit vector length, one bit for each byte of a vector.
const PREDICATE_REGISTER_BYTES: usize = size_of::<u16>();
/// The bytes the predicate registers and FFR take on the helper's page, FFR after P15.
const PREDICATE_BYTES: usize = (PREDICATE_REGISTERS + 1) * PREDICATE_REGISTER_BYTES;
/// Where on the helper's code page the code that stores the predicates starts, after the code that loads them.
const PREDICATE_SAVER: u64 = 0x100;
/// The general register that holds the predicates' address while the helper code runs, X0.
const PREDICATE_BASE: usize = 0;
/// The slot of FFR on the helper's page, in predicate registers from the start.
const FIRST_FAULT_SLOT: u32 = PREDICATE_REGISTERS as u32;

/// [LDR (predicate)](https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions/LDR--predicate---Load-predicate-register-)
/// of Pt from X0 plus `slot` predicate registers.
const fn load_predicate(register: u32, slot: u32) -> u32 {
    0x8580_0000 + ((slot >> 3) << 16) + ((slot & 0b111) << 10) + register
}

/// [STR (predicate)](https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions/STR--predicate---Store-predicate-register-)
/// of Pt to X0 plus `slot` predicate registers.
const fn store_predicate(register: u32, slot: u32) -> u32 {
    0xE580_0000 + ((slot >> 3) << 16) + ((slot & 0b111) << 10) + register
}

/// [WRFFR](https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions/WRFFR--Write-the-first-fault-register-)
/// from P0.
const WRITE_FIRST_FAULT_FROM_P0: u32 = 0x2528_9000;
/// [RDFFR (unpredicated)](https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions/RDFFR--unpredicated---Read-the-first-fault-register-)
/// into P0.
const READ_FIRST_FAULT_INTO_P0: u32 = 0x2519_F000;

/// Loads FFR through P0, then P0 to P15.
const PREDICATE_LOADER: [u32; PREDICATE_REGISTERS + 2] = {
    let mut code = [WRITE_FIRST_FAULT_FROM_P0; PREDICATE_REGISTERS + 2];
    code[0] = load_predicate(0, FIRST_FAULT_SLOT);
    let mut register = 0;
    while register < PREDICATE_REGISTERS {
        code[register + 2] = load_predicate(register as u32, register as u32);
        register += 1;
    }
    code
};

/// Stores P0 to P15, then FFR through P0.
const PREDICATE_SAVER_CODE: [u32; PREDICATE_REGISTERS + 2] = {
    let mut code = [READ_FIRST_FAULT_INTO_P0; PREDICATE_REGISTERS + 2];
    let mut register = 0;
    while register < PREDICATE_REGISTERS {
        code[register] = store_predicate(register as u32, register as u32);
        register += 1;
    }
    code[PREDICATE_REGISTERS + 1] = store_predicate(0, FIRST_FAULT_SLOT);
    code
};

/// Returns the instruction words as the bytes of code.
fn to_code(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|word| word.to_le_bytes()).collect()
}

/// SVE's predicate registers and FFR, each at a 128-bit vector length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Predicates {
    pub(crate) registers: [u16; PREDICATE_REGISTERS],
    pub(crate) first_fault: u16,
}

impl Predicates {
    fn to_bytes(self) -> [u8; PREDICATE_BYTES] {
        let mut bytes = [u8::MIN; PREDICATE_BYTES];
        let values = self.registers.into_iter().chain([self.first_fault]);
        for (slot, value) in bytes
            .as_chunks_mut::<PREDICATE_REGISTER_BYTES>()
            .0
            .iter_mut()
            .zip(values)
        {
            *slot = value.to_le_bytes();
        }
        bytes
    }

    fn from_bytes(bytes: &[u8; PREDICATE_BYTES]) -> Self {
        let mut values = bytes
            .as_chunks::<PREDICATE_REGISTER_BYTES>()
            .0
            .iter()
            .map(|slot| u16::from_le_bytes(*slot));
        let registers = std::array::from_fn(|_| values.next().expect("a predicate register"));
        Self {
            registers,
            first_fault: values.next().expect("FFR"),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use wcontainers_abi::{Access, CpuError, Exit, PAGE_SIZE, Permissions, RegisterBlock};
    use wcontainers_unicorn::{Prot, RegisterARM64, Unicorn};
    use wcontainers_unicorn_direct::DirectUnicorn;
    use wcontainers_unicorn_recording::{Call, RecordingUnicorn};

    use super::{
        FAULT_PAGES, Guest, HELPER_ADDRESS, HELPER_PAGES, Memory, Part, SHARED_BASE, SharedPages,
        TouchedPages, prot, q_register, to_runs, x_register,
    };

    /// Where the tests' spaces end: 16 pages.
    const END: u64 = 16 * PAGE_SIZE;
    /// Where the tests' code starts, the second page.
    const CODE: u64 = PAGE_SIZE;
    /// [SVC](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/SVC--Supervisor-call-) #0.
    const SYSTEM_CALL: u32 = 0xD400_0001;
    /// [STR (immediate)](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/STR--immediate---Store-register--immediate--)
    /// of X1 to the address in X0, unsigned offset 0.
    const STORE_X1_AT_X0: u32 = 0xF900_0001;
    /// The same of W1, the low 32 bits of X1.
    const STORE_W1_AT_X0: u32 = 0xB900_0001;
    /// The slice of the tests' turns, in instructions.
    const SLICE: u64 = 1000;
    /// A value the tests store.
    const WORD: u64 = 0x1122_3344_5566_7788;
    /// A tag in an address's top byte, which TBI0 leaves out of translation.
    const TAG: u64 = 0x5A << 56;
    /// Bit 55, which puts an address in the upper half.
    const UPPER: u64 = 1 << 55;

    type Direct = DirectUnicorn<Guest>;
    type Recording = RecordingUnicorn<DirectUnicorn<Guest>>;

    /// [MOVZ](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/MOVZ--Move-wide-with-zero-) of the
    /// 16-bit value into X1.
    const fn move_into_x1(value: u16) -> u32 {
        0xD280_0001 | (value as u32) << 5
    }

    fn read_write() -> Permissions {
        Permissions::READ | Permissions::WRITE
    }

    fn read_execute() -> Permissions {
        Permissions::READ | Permissions::EXECUTE
    }

    fn to_code(words: &[u32]) -> Vec<u8> {
        words.iter().flat_map(|word| word.to_le_bytes()).collect()
    }

    /// Returns a space with the code at [`CODE`], which allows reading and running it.
    fn with_code<U: Unicorn<Guest>>(code: &[u32]) -> Memory<U> {
        let mut memory = Memory::<U>::new(END).expect("a space");
        memory
            .write(CODE, &to_code(code))
            .expect("the code written");
        memory.set_permissions(CODE..CODE + PAGE_SIZE, read_execute());
        memory
    }

    /// Runs from the address with X0 and X1 holding the values, for a slice of the count of instructions, and returns
    /// how it ended and the registers it left.
    fn run<U: Unicorn<Guest>>(
        memory: &mut Memory<U>,
        from: u64,
        x0: u64,
        x1: u64,
        count: u64,
    ) -> (Exit, RegisterBlock) {
        let mut registers = RegisterBlock::ZERO;
        registers.pc = from;
        registers.x[0] = x0;
        registers.x[1] = x1;
        let exit = memory
            .run_turn(&mut registers, None, Some(count), None, None)
            .0
            .expect("a turn the stand-in supports");
        (exit, registers)
    }

    fn read_page<U: Unicorn<Guest>>(memory: &Memory<U>, address: u64) -> Vec<u8> {
        let mut bytes = vec![0; PAGE_SIZE as usize];
        memory
            .read(address, &mut bytes)
            .expect("a page of the space");
        bytes
    }

    fn read_word<U: Unicorn<Guest>>(memory: &Memory<U>, address: u64) -> u64 {
        let mut bytes = [0; 8];
        memory
            .read(address, &mut bytes)
            .expect("a word of the space");
        u64::from_le_bytes(bytes)
    }

    /// THE STAND-IN'S HOSTILE-GUEST TEST OF ITS RULE: a guest that stores to every address it can name, tagged, in the
    /// upper half, past the space's end, at the physical addresses unicorn maps its blocks, fault pages and helper at, and
    /// at the helper's own addresses, changes only bytes of pages the page table lets it write, through every view of
    /// them, and faults at the address it used.
    #[test]
    fn a_hostile_guest_writes_only_what_the_page_table_lets_it() {
        let mut memory = with_code::<Direct>(&[STORE_X1_AT_X0]);
        let mut other = with_code::<Direct>(&[STORE_X1_AT_X0]);
        let block: Rc<SharedPages<Direct>> = Rc::new(SharedPages::new(PAGE_SIZE).expect("a block"));
        let kept: Vec<u8> = (0..PAGE_SIZE).map(|index| (index % 251) as u8).collect();
        let page = |index: u64| index * PAGE_SIZE;
        memory.set_permissions(page(2)..page(3), read_write());
        memory
            .write(page(3), &kept)
            .expect("the read-only page's bytes");
        memory.set_permissions(page(3)..page(4), Permissions::READ);
        memory
            .write(page(4), &kept)
            .expect("the bytes of a page that allows nothing");
        memory.show(page(5)..page(6), Rc::clone(&block), 0, true);
        memory.set_permissions(page(5)..page(6), read_write());
        memory.show(page(6)..page(7), Rc::clone(&block), 0, true);
        memory.set_permissions(page(6)..page(7), Permissions::READ);
        other.show(page(5)..page(6), Rc::clone(&block), 0, true);
        other.set_permissions(page(5)..page(6), Permissions::READ);
        let code = read_page(&memory, CODE);
        let refused = [
            CODE,
            page(3),
            page(4) + 8,
            page(6),
            page(3) | TAG,
            page(2) | UPPER,
            END,
            END - 4,
            SHARED_BASE,
            FAULT_PAGES,
            HELPER_ADDRESS,
            HELPER_ADDRESS + PAGE_SIZE,
            u64::MAX - 7,
        ];
        for address in refused {
            assert_eq!(
                run(&mut memory, CODE, address, WORD, 1).0,
                Exit::MemoryFault {
                    address,
                    access: Access::Write,
                },
                "a store at {address:#x}"
            );
        }
        assert_eq!(
            run(&mut other, CODE, page(5), WORD, 1).0,
            Exit::MemoryFault {
                address: page(5),
                access: Access::Write,
            },
            "a store to the block through another space's read-only view"
        );
        assert_eq!(read_page(&memory, CODE), code);
        assert_eq!(read_page(&memory, page(3)), kept);
        assert_eq!(read_page(&memory, page(4)), kept);
        assert_eq!(read_page(&memory, page(6)), vec![0; PAGE_SIZE as usize]);
        // The stores the page table allows, a tagged one among them, reach the page and every view of the block.
        for address in [page(2), (page(2) + 8) | TAG, page(5) + 16] {
            assert_eq!(
                run(&mut memory, CODE, address, WORD, 1).0,
                Exit::Stop,
                "a store at {address:#x}"
            );
        }
        assert_eq!(read_word(&memory, page(2)), WORD);
        assert_eq!(read_word(&memory, page(2) + 8), WORD);
        assert_eq!(read_word(&memory, page(6) + 16), WORD);
        assert_eq!(read_word(&other, page(5) + 16), WORD);
    }

    /// Code changed after unicorn translated it runs as changed: written by our side, written by a guest through
    /// another view of the same block in the same space or in another space, and rewritten while not executable.
    #[test]
    fn changed_code_runs_as_changed() {
        let page = |index: u64| index * PAGE_SIZE;
        let ran = |memory: &mut Memory<Direct>, from: u64| {
            let (exit, registers) = run(memory, from, 0, 0, SLICE);
            assert!(
                matches!(exit, Exit::Syscall(_)),
                "the code ran to its system call: {exit:?}"
            );
            registers.x[1]
        };
        let mut storing = with_code::<Direct>(&[STORE_W1_AT_X0, SYSTEM_CALL]);
        let mut running = Memory::<Direct>::new(END).expect("a space");
        let block: Rc<SharedPages<Direct>> = Rc::new(SharedPages::new(PAGE_SIZE).expect("a block"));
        block.write(0, &to_code(&[move_into_x1(1), SYSTEM_CALL]));
        storing.show(page(5)..page(6), Rc::clone(&block), 0, true);
        storing.set_permissions(page(5)..page(6), read_write());
        storing.show(page(6)..page(7), Rc::clone(&block), 0, true);
        storing.set_permissions(page(6)..page(7), read_execute());
        running.show(page(8)..page(9), Rc::clone(&block), 0, true);
        running.set_permissions(page(8)..page(9), read_execute());
        assert_eq!(ran(&mut running, page(8)), 1);
        assert_eq!(ran(&mut storing, page(6)), 1);
        // Our side writes the block.
        block.write(0, &move_into_x1(2).to_le_bytes());
        assert_eq!(ran(&mut running, page(8)), 2);
        assert_eq!(ran(&mut storing, page(6)), 2);
        // The storing space's guest writes it through its writable view.
        let (exit, _) = run(&mut storing, CODE, page(5), u64::from(move_into_x1(3)), 1);
        assert_eq!(exit, Exit::Stop);
        assert_eq!(ran(&mut storing, page(6)), 3);
        assert_eq!(ran(&mut running, page(8)), 3);
        // Our side rewrites the running space's own code while it may not run, then lets it run again.
        let mut own = with_code::<Direct>(&[move_into_x1(4), SYSTEM_CALL]);
        assert_eq!(ran(&mut own, CODE), 4);
        own.set_permissions(CODE..CODE + PAGE_SIZE, read_write());
        own.write(CODE, &move_into_x1(5).to_le_bytes())
            .expect("the code rewritten");
        own.set_permissions(CODE..CODE + PAGE_SIZE, read_execute());
        assert_eq!(ran(&mut own, CODE), 5);
        // And while it may run.
        own.write(CODE, &move_into_x1(6).to_le_bytes())
            .expect("the code rewritten");
        assert_eq!(ran(&mut own, CODE), 6);
    }

    /// Unicorn maps the space's own memory once, and a block once from the first turn after a space shows it until the
    /// first after none of its ranges does; a change of permissions maps nothing, and code is dropped only where it ran.
    #[test]
    fn mappings_are_made_once_and_code_is_dropped_where_it_changed() {
        let page = |index: u64| index * PAGE_SIZE;
        let mut memory = Memory::<Recording>::new(END).expect("a space");
        let all = Prot::ALL.0;
        assert_eq!(
            memory.unicorn.take_calls(),
            vec![
                Call::MemMapHostMemory {
                    address: 0,
                    size: END,
                    perms: all,
                    offset: 0,
                },
                Call::MemMapHostMemory {
                    address: END,
                    size: HELPER_PAGES * PAGE_SIZE,
                    perms: all,
                    offset: 0,
                }
            ]
        );
        memory.set_permissions(CODE..CODE + PAGE_SIZE, read_execute());
        memory.set_permissions(page(2)..page(4), read_write());
        memory.set_permissions(page(3)..page(4), Permissions::READ);
        memory
            .write(CODE, &SYSTEM_CALL.to_le_bytes())
            .expect("the code written");
        assert_eq!(memory.unicorn.take_calls(), Vec::new());
        assert!(matches!(
            run(&mut memory, CODE, 0, 0, SLICE).0,
            Exit::Syscall(_)
        ));
        let start = Call::EmuStart {
            begin: CODE,
            count: SLICE as usize,
        };
        assert_eq!(
            memory.unicorn.take_calls(),
            vec![Call::CtlFlushTb, start.clone()]
        );
        memory
            .write(CODE, &SYSTEM_CALL.to_le_bytes())
            .expect("the code written again");
        memory.write(page(2), &[1]).expect("a byte of data written");
        memory.set_permissions(CODE..CODE + PAGE_SIZE, read_write());
        memory.set_permissions(CODE..CODE + PAGE_SIZE, read_execute());
        let block: Rc<SharedPages<Recording>> =
            Rc::new(SharedPages::new(PAGE_SIZE).expect("a block"));
        memory.show(page(5)..page(6), Rc::clone(&block), 0, true);
        memory.set_permissions(page(5)..page(6), read_write());
        assert!(matches!(
            run(&mut memory, CODE, 0, 0, SLICE).0,
            Exit::Syscall(_)
        ));
        assert_eq!(
            memory.unicorn.take_calls(),
            vec![
                Call::CtlRemoveCache {
                    address: CODE,
                    end: CODE + 4,
                },
                Call::CtlRemoveCache {
                    address: CODE,
                    end: CODE + PAGE_SIZE,
                },
                Call::MemMapHostMemory {
                    address: SHARED_BASE,
                    size: PAGE_SIZE,
                    perms: all,
                    offset: 0,
                },
                start.clone(),
            ]
        );
        memory.drop_mappings(page(5)..page(6));
        assert!(matches!(
            run(&mut memory, CODE, 0, 0, SLICE).0,
            Exit::Syscall(_)
        ));
        assert_eq!(
            memory.unicorn.take_calls(),
            vec![
                Call::MemUnmap {
                    address: SHARED_BASE,
                    size: PAGE_SIZE,
                },
                start,
            ]
        );
    }

    /// A branch to an address the guest may not run faults on the fetch there, with the program counter at that
    /// address, as an instruction abort leaves it; one to an address that is no multiple of 4 is an alignment fault.
    #[test]
    fn a_branch_to_code_the_guest_may_not_run_stops_at_its_target() {
        /// [BR](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/BR--Branch-to-register-) X0.
        const BRANCH_TO_X0: u32 = 0xD61F_0000;
        let mut memory = with_code::<Direct>(&[BRANCH_TO_X0]);
        let target = 8 * PAGE_SIZE;
        let (exit, registers) = run(&mut memory, CODE, target, 0, SLICE);
        assert_eq!(
            exit,
            Exit::MemoryFault {
                address: target,
                access: Access::Execute,
            }
        );
        assert_eq!(registers.pc, target);
        let (exit, registers) = run(&mut memory, CODE, target + 1, 0, SLICE);
        assert_eq!(
            exit,
            Exit::AlignmentFault {
                address: target + 1
            }
        );
        assert_eq!(registers.pc, target + 1);
        // An upper-half target, aligned or not, faults as a lower-half one does.
        for (target, exit) in [
            (
                UPPER | target,
                Exit::MemoryFault {
                    address: UPPER | target,
                    access: Access::Execute,
                },
            ),
            (
                UPPER | target | 2,
                Exit::AlignmentFault {
                    address: UPPER | target | 2,
                },
            ),
        ] {
            let mut memory = with_code::<Direct>(&[BRANCH_TO_X0]);
            for count in [1, SLICE] {
                let (stopped, registers) = run(&mut memory, CODE, target, 0, count);
                assert_eq!(stopped, exit, "a branch to {target:#x}, a slice of {count}");
                assert_eq!(
                    registers.pc, target,
                    "a branch to {target:#x}, a slice of {count}"
                );
            }
        }
    }

    /// A read of [RNDR](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/RNDR--Random-Number) or
    /// RNDRRS is undefined, as on a chip without FEAT_RNG, in every run of every space with a slice or without, stopping
    /// at the read with the registers, the flags and memory as the instructions before it left them, so no run sees a
    /// value of the host's generator the stand-in's spaces share, while another system register still reads.
    #[test]
    fn a_random_number_read_is_undefined_in_every_run() {
        /// MRS X1, RNDR.
        const READ_RNDR_INTO_X1: u32 = 0xD53B_2401;
        /// MRS X1, RNDRRS.
        const READ_RNDRRS_INTO_X1: u32 = 0xD53B_2421;
        /// MRS X1, TPIDR_EL0.
        const READ_THREAD_ID_INTO_X1: u32 = 0xD53B_D041;
        /// MOVZ X2, #7, which must not run after a read that stops.
        const MOVE_7_INTO_X2: u32 = 0xD280_00E2;
        /// NZCV all set, which a read of RNDR would clear.
        const FLAGS: u64 = 0xF << 28;
        let data = 2 * PAGE_SIZE;
        let start = |memory: &mut Memory<Direct>, slice: Option<u64>| {
            let mut registers = RegisterBlock::ZERO;
            registers.pc = CODE;
            registers.x[0] = data;
            registers.x[1] = WORD;
            registers.pstate = FLAGS;
            registers.tpidr_el0 = !WORD;
            let exit = memory
                .run_turn(&mut registers, None, slice, None, None)
                .0
                .expect("a turn the stand-in supports");
            (exit, registers)
        };
        for read in [READ_RNDR_INTO_X1, READ_RNDRRS_INTO_X1] {
            let code = [read, MOVE_7_INTO_X2, STORE_X1_AT_X0, SYSTEM_CALL];
            let mut first = with_code::<Direct>(&code);
            let mut second = with_code::<Direct>(&code);
            for memory in [&mut first, &mut second] {
                memory.set_permissions(data..data + PAGE_SIZE, read_write());
            }
            for slice in [Some(1), Some(SLICE), None] {
                for memory in [&mut first, &mut second] {
                    let (exit, registers) = start(memory, slice);
                    assert_eq!(exit, Exit::IllegalInstruction, "{read:#x}, {slice:?}");
                    assert_eq!(
                        (
                            registers.pc,
                            registers.x[1],
                            registers.x[2],
                            registers.pstate
                        ),
                        (CODE, WORD, 0, FLAGS),
                        "{read:#x}, {slice:?}"
                    );
                    assert_eq!(read_word(memory, data), 0, "{read:#x}, {slice:?}");
                }
            }
        }
        let mut memory =
            with_code::<Direct>(&[READ_THREAD_ID_INTO_X1, MOVE_7_INTO_X2, SYSTEM_CALL]);
        let (exit, registers) = start(&mut memory, Some(SLICE));
        assert!(matches!(exit, Exit::Syscall(_)), "{exit:?}");
        assert_eq!((registers.x[1], registers.x[2]), (!WORD, 7));
    }

    /// MRS X1, RNDR.
    const READ_RNDR_INTO_X1: u32 = 0xD53B_2401;
    /// MRS X1, RNDRRS.
    const READ_RNDRRS_INTO_X1: u32 = 0xD53B_2421;
    /// [B](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/B--Branch-) to the next
    /// instruction, which ends unicorn's block there.
    const BRANCH_TO_NEXT: u32 = 0x1400_0001;
    /// STR X1 to the address in X0 plus 8.
    const STORE_X1_AT_X0_PLUS_8: u32 = 0xF900_0401;
    /// MOVZ X2, #7.
    const MOVE_7_INTO_X2: u32 = 0xD280_00E2;

    /// Runs from the address with X0 and X1 holding the values and no slice, the stand-in's turn, and returns how it
    /// ended and the registers it left.
    fn run_without_slice(
        memory: &mut Memory<Direct>,
        from: u64,
        x0: u64,
        x1: u64,
    ) -> (Exit, RegisterBlock) {
        let mut registers = RegisterBlock::ZERO;
        registers.pc = from;
        registers.x[0] = x0;
        registers.x[1] = x1;
        let exit = memory
            .run_turn(&mut registers, None, None, None, None)
            .0
            .expect("a turn the stand-in supports");
        (exit, registers)
    }

    /// A store after a random-number read in the same run changes no memory, even to a page an earlier block of the run
    /// already stored to, whose translation unicorn holds: the read is undefined, so nothing after it runs.
    #[test]
    fn a_store_after_a_random_number_read_never_lands_through_an_earlier_translation() {
        let data = 2 * PAGE_SIZE;
        let mut memory = with_code::<Direct>(&[
            STORE_X1_AT_X0,
            BRANCH_TO_NEXT,
            READ_RNDR_INTO_X1,
            STORE_X1_AT_X0_PLUS_8,
            SYSTEM_CALL,
        ]);
        memory.set_permissions(data..data + PAGE_SIZE, read_write());
        let (exit, registers) = run_without_slice(&mut memory, CODE, data, WORD);
        assert_eq!(exit, Exit::IllegalInstruction);
        assert_eq!(registers.pc, CODE + 8);
        assert_eq!(read_word(&memory, data), WORD);
        assert_eq!(
            read_word(&memory, data + 8),
            0,
            "a store after the read landed"
        );
    }

    /// A second random-number read later in the same block leaves the run stopped at the first, with nothing between
    /// them run.
    #[test]
    fn a_second_random_number_read_in_the_block_keeps_the_stop_at_the_first() {
        let mut memory = with_code::<Direct>(&[
            READ_RNDR_INTO_X1,
            MOVE_7_INTO_X2,
            READ_RNDRRS_INTO_X1,
            SYSTEM_CALL,
        ]);
        let (exit, registers) = run_without_slice(&mut memory, CODE, 0, WORD);
        assert_eq!(exit, Exit::IllegalInstruction);
        assert_eq!(
            (registers.pc, registers.x[1], registers.x[2]),
            (CODE, WORD, 0)
        );
    }

    /// The turn after a random-number read runs as any other: its store to a page the read's block also stored to lands.
    #[test]
    fn the_turn_after_a_random_number_read_stores_as_any_other() {
        let data = 2 * PAGE_SIZE;
        let mut memory = with_code::<Direct>(&[READ_RNDR_INTO_X1, STORE_X1_AT_X0, SYSTEM_CALL]);
        memory.set_permissions(data..data + PAGE_SIZE, read_write());
        let (exit, _) = run_without_slice(&mut memory, CODE, data, WORD);
        assert_eq!(exit, Exit::IllegalInstruction);
        assert_eq!(read_word(&memory, data), 0);
        let (exit, _) = run_without_slice(&mut memory, CODE + 4, data, WORD);
        assert!(matches!(exit, Exit::Syscall(_)), "{exit:?}");
        assert_eq!(read_word(&memory, data), WORD);
    }

    /// A random-number read in a loop of one block that branches back to itself stops the run in that block, counted
    /// as its two instructions, with a slice far longer than the block or none, though the loop touches no memory and
    /// its next block was translated already.
    #[test]
    fn a_random_number_read_in_a_loop_stops_the_run_in_its_block() {
        /// [B](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/B--Branch-) to the instruction
        /// before.
        const BRANCH_BACK_ONE: u32 = 0x17FF_FFFF;
        /// A slice far longer than the loop's block.
        const LONG_SLICE: u64 = 1_000_000;
        let code = [READ_RNDR_INTO_X1, BRANCH_BACK_ONE];
        let mut memory = with_code::<Direct>(&code);
        for slice in [Some(LONG_SLICE), None] {
            let mut registers = RegisterBlock::ZERO;
            registers.pc = CODE;
            registers.x[1] = WORD;
            let (exit, instructions) = memory.run_turn(&mut registers, None, slice, None, None);
            assert_eq!(exit, Ok(Exit::IllegalInstruction), "{slice:?}");
            assert_eq!(
                (registers.pc, registers.x[1], instructions),
                (CODE, WORD, code.len() as u64),
                "{slice:?}"
            );
        }
    }

    /// Distinct values for each of the 16 predicate registers and FFR.
    fn distinct_predicates() -> super::Predicates {
        let mut registers = [0u16; super::PREDICATE_REGISTERS];
        for (register, value) in registers.iter_mut().zip(1u16..) {
            *register = 0x1111u16.wrapping_mul(value) ^ 0x0F0F;
        }
        super::Predicates {
            registers,
            first_fault: 0x00FF,
        }
    }

    /// A turn starts with every predicate register and FFR it is given and gives each back as the guest left it:
    /// unchanged after a system call alone, and P15 all zeros after a
    /// [PFALSE](https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions/PFALSE--Set-all-predicate-elements-to-false-)
    /// of it, with every other register kept.
    #[test]
    fn a_turn_loads_and_gives_back_every_predicate_register() {
        /// PFALSE P15.B.
        const CLEAR_P15: u32 = 0x2518_E40F;
        for (code, cleared) in [
            (&[SYSTEM_CALL][..], None),
            (&[CLEAR_P15, SYSTEM_CALL][..], Some(15)),
        ] {
            let mut memory = with_code::<Direct>(code);
            let mut registers = RegisterBlock::ZERO;
            registers.pc = CODE;
            let mut predicates = distinct_predicates();
            let (exit, _) = memory.run_turn(
                &mut registers,
                Some(&mut predicates),
                Some(SLICE),
                None,
                None,
            );
            assert!(matches!(exit, Ok(Exit::Syscall(_))), "{exit:?}");
            let mut expected = distinct_predicates();
            if let Some(register) = cleared {
                expected.registers[register] = 0;
            }
            assert_eq!(predicates, expected);
        }
    }

    /// The helper's pages stay hidden from a guest whose turns pass predicates, which the helper code loads just before
    /// each turn and stores just after it through those pages: every load or store of the guest there faults at the
    /// address it used, turn after turn, and the predicates come back as they went in.
    #[test]
    fn the_helper_pages_stay_hidden_from_turns_that_pass_predicates() {
        /// [LDR (immediate)](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LDR--immediate---Load-register--immediate--)
        /// of X1 from the address in X0, unsigned offset 0.
        const LOAD_X1_FROM_X0: u32 = 0xF940_0001;
        for (instruction, access) in [
            (STORE_X1_AT_X0, Access::Write),
            (LOAD_X1_FROM_X0, Access::Read),
        ] {
            let mut memory = with_code::<Direct>(&[instruction]);
            for address in [
                HELPER_ADDRESS,
                HELPER_ADDRESS + 8,
                HELPER_ADDRESS + PAGE_SIZE,
            ] {
                for turn in 0..2 {
                    let mut registers = RegisterBlock::ZERO;
                    registers.pc = CODE;
                    registers.x[0] = address;
                    registers.x[1] = WORD;
                    let mut predicates = distinct_predicates();
                    let (exit, _) = memory.run_turn(
                        &mut registers,
                        Some(&mut predicates),
                        Some(SLICE),
                        None,
                        None,
                    );
                    assert_eq!(
                        exit,
                        Ok(Exit::MemoryFault { address, access }),
                        "{access:?} at {address:#x}, turn {turn}"
                    );
                    assert_eq!(
                        registers.x[1], WORD,
                        "{access:?} at {address:#x}, turn {turn}"
                    );
                    assert_eq!(predicates, distinct_predicates());
                }
            }
        }
    }

    /// Zeroing addresses ends every sharing over them, the second shared range as the first, and zeroes only the bytes
    /// of a page they cover, from its start or not, while the blocks keep their bytes for every other view.
    #[test]
    fn zeroing_ends_every_sharing_and_zeroes_only_the_addresses() {
        let page = |index: u64| index * PAGE_SIZE;
        let mut memory = Memory::<Direct>::new(END).expect("a space");
        let first: Rc<SharedPages<Direct>> = Rc::new(SharedPages::new(PAGE_SIZE).expect("a block"));
        let second: Rc<SharedPages<Direct>> =
            Rc::new(SharedPages::new(PAGE_SIZE).expect("a block"));
        first.write(0, &[1; PAGE_SIZE as usize]);
        second.write(0, &[2; PAGE_SIZE as usize]);
        memory.show(page(2)..page(3), Rc::clone(&first), 0, true);
        memory.show(page(4)..page(5), Rc::clone(&second), 0, true);
        memory
            .write(page(7), &[u8::MAX; 2 * PAGE_SIZE as usize])
            .expect("two own pages written");
        memory
            .zero(page(2)..page(5))
            .expect("the shared pages zeroed");
        memory
            .zero(page(7)..page(7) + 16)
            .expect("the start of a page zeroed");
        memory
            .zero(page(8) + 16..page(8) + 32)
            .expect("the middle of a page zeroed");
        assert_eq!(memory.list_parts(page(2)..page(5)).len(), 1);
        for index in 2..5 {
            assert_eq!(read_page(&memory, page(index)), vec![0; PAGE_SIZE as usize]);
        }
        let mut kept = [0; PAGE_SIZE as usize];
        second.read(0, &mut kept);
        assert_eq!(kept, [2; PAGE_SIZE as usize]);
        let mut seventh = vec![u8::MAX; PAGE_SIZE as usize];
        seventh[..16].fill(0);
        assert_eq!(read_page(&memory, page(7)), seventh);
        let mut eighth = vec![u8::MAX; PAGE_SIZE as usize];
        eighth[16..32].fill(0);
        assert_eq!(read_page(&memory, page(8)), eighth);
    }

    /// A write of our side over several pages of a block marks each of them as holding bytes, so a copy of the block
    /// carries all of them.
    #[test]
    fn a_write_over_pages_of_a_block_reaches_its_copy() {
        let page = |index: u64| index * PAGE_SIZE;
        let mut memory = Memory::<Direct>::new(END).expect("a space");
        let block: Rc<SharedPages<Direct>> =
            Rc::new(SharedPages::new(3 * PAGE_SIZE).expect("a block"));
        memory.show(page(2)..page(5), Rc::clone(&block), 0, true);
        let written: Vec<u8> = (0..2 * PAGE_SIZE)
            .map(|index| (index % 251) as u8)
            .collect();
        memory
            .write(page(3), &written)
            .expect("two pages of the block written");
        let copy = block.copy().expect("a copy of the block");
        let mut read = vec![0; 3 * PAGE_SIZE as usize];
        copy.read(0, &mut read);
        assert_eq!(read[..PAGE_SIZE as usize], [0; PAGE_SIZE as usize]);
        assert_eq!(read[PAGE_SIZE as usize..], written[..]);
    }

    /// An access at the end of a shared range reaches the space's own page after it, not the block.
    #[test]
    fn an_access_at_a_shared_range_end_reaches_the_page_after_it() {
        let page = |index: u64| index * PAGE_SIZE;
        let mut memory = with_code::<Direct>(&[STORE_X1_AT_X0]);
        let block: Rc<SharedPages<Direct>> =
            Rc::new(SharedPages::new(2 * PAGE_SIZE).expect("a block"));
        memory.show(page(5)..page(6), Rc::clone(&block), 0, true);
        memory.set_permissions(page(5)..page(7), read_write());
        assert_eq!(run(&mut memory, CODE, page(6), WORD, 1).0, Exit::Stop);
        assert_eq!(read_word(&memory, page(6)), WORD);
        let mut held = vec![0; 2 * PAGE_SIZE as usize];
        block.read(0, &mut held);
        assert_eq!(held, vec![0; 2 * PAGE_SIZE as usize]);
    }

    /// A guest's store to its own writable page is kept by a copy of the space, which copies only pages that may hold
    /// bytes.
    #[test]
    fn a_guest_store_to_its_own_page_reaches_a_copy_of_the_space() {
        let page = |index: u64| index * PAGE_SIZE;
        let mut memory = with_code::<Direct>(&[STORE_X1_AT_X0]);
        memory.set_permissions(page(2)..page(3), read_write());
        assert_eq!(run(&mut memory, CODE, page(2) + 8, WORD, 1).0, Exit::Stop);
        let copy = memory.duplicate().expect("a copy of the space");
        assert_eq!(read_word(&copy, page(2) + 8), WORD);
    }

    /// A turn gives back how many instructions it ran in whole blocks: here one block of three instructions that
    /// ends at its system call.
    #[test]
    fn a_turn_counts_the_instructions_of_its_blocks() {
        let mut memory = with_code::<Direct>(&[move_into_x1(1), move_into_x1(2), SYSTEM_CALL]);
        let mut registers = RegisterBlock::ZERO;
        registers.pc = CODE;
        let (exit, instructions) = memory.run_turn(&mut registers, None, Some(SLICE), None, None);
        assert!(matches!(exit, Ok(Exit::Syscall(_))), "{exit:?}");
        assert_eq!(instructions, 3);
    }

    /// The page from its index.
    fn page(index: u64) -> u64 {
        index * PAGE_SIZE
    }

    /// Returns a block of the count of pages, each byte holding its index modulo 251 so that every page differs.
    fn numbered_block(pages: u64) -> Rc<SharedPages<Direct>> {
        let block = Rc::new(SharedPages::new(pages * PAGE_SIZE).expect("a block"));
        let bytes: Vec<u8> = (0..pages * PAGE_SIZE)
            .map(|index| (index % 251) as u8)
            .collect();
        block.write(0, &bytes);
        block
    }

    /// Returns the bytes of the block at the offsets.
    fn read_block(block: &SharedPages<Direct>, offsets: std::ops::Range<u64>) -> Vec<u8> {
        let mut bytes = vec![0; (offsets.end - offsets.start) as usize];
        block.read(offsets.start, &mut bytes);
        bytes
    }

    /// Returns each part of the space over the addresses as its addresses and, for shared pages, their offset.
    fn parts(
        memory: &Memory<Direct>,
        addresses: std::ops::Range<u64>,
    ) -> Vec<(std::ops::Range<u64>, Option<u64>)> {
        memory
            .list_parts(addresses)
            .into_iter()
            .map(|(range, part)| match part {
                Part::Own => (range, None),
                Part::Shown { offset, .. } => (range, Some(offset)),
            })
            .collect()
    }

    /// The space's last bytes lie inside it and one past its end does not.
    #[test]
    fn the_last_bytes_of_the_space_lie_inside_it() {
        let mut memory = Memory::<Direct>::new(END).expect("a space");
        memory
            .write(END - 8, &WORD.to_le_bytes())
            .expect("the last word written");
        assert_eq!(read_word(&memory, END - 8), WORD);
        assert_eq!(memory.write(END - 7, &[0; 8]), Err(CpuError::BadAddress));
        assert_eq!(memory.read(END, &mut [0]), Err(CpuError::BadAddress));
        memory.write(0, &[1, 2]).expect("the first bytes written");
        let mut first = [0; 2];
        memory.read(0, &mut first).expect("the first bytes read");
        assert_eq!(first, [1, 2]);
        assert_eq!(
            memory.zero(END - PAGE_SIZE..END + PAGE_SIZE),
            Err(CpuError::BadAddress)
        );
    }

    /// A read and a write that cross the space's own pages and a shared range reach each part at its own place, and mark
    /// as holding bytes exactly the pages they wrote.
    #[test]
    fn reads_and_writes_reach_each_part_they_cross() {
        let mut memory = Memory::<Direct>::new(END).expect("a space");
        let block: Rc<SharedPages<Direct>> =
            Rc::new(SharedPages::new(2 * PAGE_SIZE).expect("a block"));
        memory.show(page(3)..page(4), Rc::clone(&block), PAGE_SIZE, true);
        let written: Vec<u8> = (0..2 * PAGE_SIZE)
            .map(|index| (index % 251) as u8)
            .collect();
        let start = page(2) + PAGE_SIZE / 2;
        memory.write(start, &written).expect("the bytes written");
        let mut read = vec![0; written.len()];
        memory.read(start, &mut read).expect("the bytes read");
        assert_eq!(read, written);
        let half = (PAGE_SIZE / 2) as usize;
        assert_eq!(
            read_block(&block, PAGE_SIZE..2 * PAGE_SIZE),
            written[half..half + PAGE_SIZE as usize]
        );
        assert_eq!(
            read_block(&block, 0..PAGE_SIZE),
            vec![0; PAGE_SIZE as usize]
        );
        assert_eq!(
            [2, 3, 4, 5].map(|index| memory.is_touched(index)),
            [true, true, true, false]
        );
        assert_eq!(
            [2, 4, 5].map(|index| memory.is_own_touched(index)),
            [true, true, false]
        );
        assert!(!block.is_touched(0) && block.is_touched(1));
    }

    /// Clearing a space makes it all zeros allowing nothing and showing no shared pages, with no page marked as holding
    /// bytes, its pages past the first 64 among them.
    #[test]
    fn clearing_makes_the_space_as_new() {
        let end = 128 * PAGE_SIZE;
        let mut memory = Memory::<Direct>::new(end).expect("a space");
        for index in [2, 70, 127] {
            memory
                .write(page(index), &[u8::MAX; PAGE_SIZE as usize])
                .expect("a page written");
        }
        memory.set_permissions(page(2)..page(3), read_write());
        memory.show(page(5)..page(6), numbered_block(1), 0, true);
        memory.clear();
        for index in [2, 5, 70, 127] {
            assert_eq!(read_page(&memory, page(index)), vec![0; PAGE_SIZE as usize]);
            assert!(!memory.is_own_touched(index), "page {index}");
        }
        assert_eq!(memory.read_permissions(page(2)), Permissions::empty());
        assert_eq!(parts(&memory, 0..end), vec![(0..end, None)]);
    }

    /// Zeroing a whole page of the space's own pages makes it read as zeros and no longer marked as holding bytes.
    #[test]
    fn zeroing_a_whole_page_forgets_it() {
        let end = 128 * PAGE_SIZE;
        let mut memory = Memory::<Direct>::new(end).expect("a space");
        memory
            .write(page(70), &[u8::MAX; PAGE_SIZE as usize])
            .expect("a page written");
        memory.zero(page(70)..page(71)).expect("the page zeroed");
        assert_eq!(read_page(&memory, page(70)), vec![0; PAGE_SIZE as usize]);
        assert!(!memory.is_own_touched(70));
    }

    /// What the pages allow is listed a page at a time, and copied from such a list.
    #[test]
    fn permissions_are_listed_and_copied_a_page_at_a_time() {
        let mut memory = Memory::<Direct>::new(END).expect("a space");
        memory.set_permissions(page(2)..page(4), read_write());
        memory.set_permissions(page(4)..page(5), read_execute());
        let empty = Permissions::empty();
        assert_eq!(
            memory.list_permissions(page(1)..page(6)),
            vec![empty, read_write(), read_write(), read_execute(), empty]
        );
        memory.copy_permissions(page(8), &[read_execute(), read_write()]);
        assert_eq!(
            memory.list_permissions(page(7)..page(11)),
            vec![empty, read_execute(), read_write(), empty]
        );
    }

    /// A write of our side over code that ran drops unicorn's translations once over each run of executable pages it
    /// covers, adjacent pages as one run.
    #[test]
    fn a_write_over_code_drops_its_translations_a_run_at_a_time() {
        let mut memory = Memory::<Recording>::new(END).expect("a space");
        memory
            .write(CODE, &SYSTEM_CALL.to_le_bytes())
            .expect("the code written");
        memory.set_permissions(CODE..page(3), read_execute());
        memory.set_permissions(page(4)..page(5), read_execute());
        assert!(matches!(
            run(&mut memory, CODE, 0, 0, SLICE).0,
            Exit::Syscall(_)
        ));
        memory.unicorn.take_calls();
        memory
            .write(page(2) - 4, &[0; 8])
            .expect("bytes over two code pages written");
        memory
            .write(page(3) - 4, &[0; PAGE_SIZE as usize + 8])
            .expect("bytes over a data page and a code page written");
        assert_eq!(
            memory.unicorn.take_calls(),
            vec![
                Call::CtlRemoveCache {
                    address: page(2) - 4,
                    end: page(2) + 4,
                },
                Call::CtlRemoveCache {
                    address: page(3) - 4,
                    end: page(3),
                },
                Call::CtlRemoveCache {
                    address: page(4),
                    end: page(4) + 4,
                },
            ]
        );
    }

    /// The parts of a space carry the offset in their block of their first address, and ending the sharing in the
    /// middle of a range leaves both its ends showing the block at their own offsets.
    #[test]
    fn parts_carry_their_offsets_and_split_where_sharing_ends() {
        let mut memory = Memory::<Direct>::new(END).expect("a space");
        memory.show(page(4)..page(8), numbered_block(5), PAGE_SIZE, true);
        assert_eq!(
            parts(&memory, page(5)..page(7)),
            vec![(page(5)..page(7), Some(2 * PAGE_SIZE))]
        );
        let taken = memory.unshare(page(5)..page(6));
        let taken: Vec<_> = taken
            .into_iter()
            .map(|(range, shown)| (range, shown.offset, shown.end))
            .collect();
        assert_eq!(taken, vec![(page(5)..page(6), 2 * PAGE_SIZE, page(6))]);
        assert_eq!(
            parts(&memory, page(4)..page(8)),
            vec![
                (page(4)..page(5), Some(PAGE_SIZE)),
                (page(5)..page(6), None),
                (page(6)..page(8), Some(3 * PAGE_SIZE)),
            ]
        );
        let mut read = [0; 8];
        memory.read(page(6), &mut read).expect("a shown word");
        assert_eq!(
            read[..],
            read_block(&numbered_block(5), 3 * PAGE_SIZE..3 * PAGE_SIZE + 8)[..]
        );
    }

    /// Dropping the mappings over addresses leaves the pages they showed reading as zeros, whatever the space's own
    /// pages held there before.
    #[test]
    fn dropping_mappings_leaves_their_pages_zero() {
        let mut memory = Memory::<Direct>::new(END).expect("a space");
        memory
            .write(page(3), &[u8::MAX; 2 * PAGE_SIZE as usize])
            .expect("own pages written");
        memory.show(page(3)..page(5), numbered_block(2), 0, true);
        memory.drop_mappings(page(3)..page(5));
        assert_eq!(
            parts(&memory, page(3)..page(5)),
            vec![(page(3)..page(5), None)]
        );
        for index in [3, 4] {
            assert_eq!(read_page(&memory, page(index)), vec![0; PAGE_SIZE as usize]);
        }
    }

    /// Sharing out the space's own pages moves their bytes to a new block the space then shows, marking as holding bytes
    /// only the block's pages whose own pages did, and gives a part already shared as it is.
    #[test]
    fn sharing_out_moves_own_pages_to_a_block() {
        let mut memory = Memory::<Direct>::new(END).expect("a space");
        memory
            .write(page(3), &[1; PAGE_SIZE as usize])
            .expect("a page written");
        memory
            .write(page(5), &[2; PAGE_SIZE as usize])
            .expect("a page written");
        let other = numbered_block(2);
        memory.show(page(6)..page(7), Rc::clone(&other), PAGE_SIZE, true);
        let shared = memory
            .share_out(page(3)..page(7))
            .expect("the pages shared");
        assert_eq!(shared.len(), 2);
        let (range, block, offset) = &shared[0];
        assert_eq!((range.clone(), *offset), (page(3)..page(6), 0));
        assert_eq!(block.len(), 3 * PAGE_SIZE);
        assert_eq!(read_block(block, 0..PAGE_SIZE), vec![1; PAGE_SIZE as usize]);
        assert_eq!(
            read_block(block, PAGE_SIZE..2 * PAGE_SIZE),
            vec![0; PAGE_SIZE as usize]
        );
        assert_eq!(
            read_block(block, 2 * PAGE_SIZE..3 * PAGE_SIZE),
            vec![2; PAGE_SIZE as usize]
        );
        assert_eq!(
            [0, 1, 2].map(|index| block.is_touched(index)),
            [true, false, true]
        );
        let (range, block, offset) = &shared[1];
        assert_eq!((range.clone(), *offset), (page(6)..page(7), PAGE_SIZE));
        assert!(Rc::ptr_eq(block, &other));
        assert_eq!(
            parts(&memory, page(3)..page(7)),
            vec![
                (page(3)..page(6), Some(0)),
                (page(6)..page(7), Some(PAGE_SIZE))
            ]
        );
    }

    /// A copy of a space holds the bytes of its own pages and shows the blocks it shows, and its own pages under a shared
    /// range are not copied.
    #[test]
    fn a_copy_of_a_space_keeps_its_own_bytes_and_shows_its_blocks() {
        let mut memory = Memory::<Direct>::new(END).expect("a space");
        let bytes: Vec<u8> = (0..PAGE_SIZE).map(|index| (index % 249) as u8).collect();
        memory
            .write(page(2), &[u8::MAX; PAGE_SIZE as usize])
            .expect("an own page written");
        memory.write(page(3), &bytes).expect("an own page written");
        let block = numbered_block(1);
        memory.show(page(2)..page(3), Rc::clone(&block), 0, true);
        let mut copy = memory.duplicate().expect("a copy");
        assert_eq!(read_page(&copy, page(3)), bytes);
        assert_eq!(read_page(&copy, page(2)), read_block(&block, 0..PAGE_SIZE));
        copy.unshare(page(2)..page(3));
        assert_eq!(read_page(&copy, page(2)), vec![0; PAGE_SIZE as usize]);
    }

    /// A guest's store through a range that shows a block from an offset reaches the block's page at that offset, and a
    /// copy of the block carries it; two blocks a space shows are mapped apart.
    #[test]
    fn guest_stores_reach_the_block_pages_their_ranges_show() {
        let mut memory = with_code::<Direct>(&[STORE_X1_AT_X0]);
        let first: Rc<SharedPages<Direct>> =
            Rc::new(SharedPages::new(2 * PAGE_SIZE).expect("a block"));
        let second: Rc<SharedPages<Direct>> =
            Rc::new(SharedPages::new(3 * PAGE_SIZE).expect("a block"));
        memory.show(page(5)..page(6), Rc::clone(&first), PAGE_SIZE, true);
        memory.show(page(7)..page(9), Rc::clone(&second), 0, true);
        memory.set_permissions(page(5)..page(9), read_write());
        for address in [page(5) + 8, page(8) + 16] {
            assert_eq!(run(&mut memory, CODE, address, WORD, 1).0, Exit::Stop);
        }
        let word = |block: &SharedPages<Direct>, at: u64| {
            u64::from_le_bytes(read_block(block, at..at + 8).try_into().expect("a word"))
        };
        assert_eq!(word(&first.copy().expect("a copy"), PAGE_SIZE + 8), WORD);
        assert_eq!(word(&first, 8), 0);
        assert_eq!(word(&second.copy().expect("a copy"), PAGE_SIZE + 16), WORD);
        assert_eq!(word(&second, 16), 0);
    }

    /// Code in a block that runs from adjacent executable pages is dropped as one run once our side changes the block.
    #[test]
    fn a_changed_block_drops_its_code_a_run_at_a_time() {
        let mut memory = Memory::<Recording>::new(END).expect("a space");
        let block: Rc<SharedPages<Recording>> =
            Rc::new(SharedPages::new(2 * PAGE_SIZE).expect("a block"));
        block.write(0, &SYSTEM_CALL.to_le_bytes());
        memory.show(page(5)..page(7), Rc::clone(&block), 0, true);
        memory.set_permissions(page(5)..page(7), read_execute());
        assert!(matches!(
            run(&mut memory, page(5), 0, 0, SLICE).0,
            Exit::Syscall(_)
        ));
        memory.unicorn.take_calls();
        block.write(0, &SYSTEM_CALL.to_le_bytes());
        assert!(matches!(
            run(&mut memory, page(5), 0, 0, SLICE).0,
            Exit::Syscall(_)
        ));
        let removed: Vec<Call> = memory
            .unicorn
            .take_calls()
            .into_iter()
            .filter(|call| matches!(call, Call::CtlRemoveCache { .. }))
            .collect();
        assert_eq!(
            removed,
            vec![Call::CtlRemoveCache {
                address: page(5),
                end: page(7),
            }]
        );
    }

    /// A turn with a slice after one without stops at its slice: the blocks translated without counting are dropped.
    #[test]
    fn a_counted_turn_after_an_uncounted_one_stops_at_its_slice() {
        /// SUBS X0, X0, #1.
        const COUNT_DOWN_X0: u32 = 0xF100_0400;
        /// B.NE back one instruction.
        const BRANCH_BACK_UNLESS_ZERO: u32 = 0x54FF_FFE1;
        let mut memory =
            with_code::<Direct>(&[COUNT_DOWN_X0, BRANCH_BACK_UNLESS_ZERO, SYSTEM_CALL]);
        let mut registers = RegisterBlock::ZERO;
        registers.pc = CODE;
        registers.x[0] = 1000;
        let (exit, _) = memory.run_turn(&mut registers, None, None, None, None);
        assert!(matches!(exit, Ok(Exit::Syscall(_))), "{exit:?}");
        registers.pc = CODE;
        registers.x[0] = 1000;
        let (exit, instructions) = memory.run_turn(&mut registers, None, Some(10), None, None);
        assert_eq!(exit.expect("a turn the stand-in supports"), Exit::Stop);
        assert!(instructions < 100, "{instructions}");
    }

    /// A branch to an address that is no multiple of 4 inside a page the guest may run is an alignment fault there.
    #[test]
    fn a_misaligned_branch_into_code_is_an_alignment_fault() {
        /// BR X0.
        const BRANCH_TO_X0: u32 = 0xD61F_0000;
        let mut memory = with_code::<Direct>(&[BRANCH_TO_X0, SYSTEM_CALL, SYSTEM_CALL]);
        let (exit, registers) = run(&mut memory, CODE, CODE + 6, 0, SLICE);
        assert_eq!(exit, Exit::AlignmentFault { address: CODE + 6 });
        assert_eq!(registers.pc, CODE + 6);
    }

    /// Whether a page of a range that shows a block from an offset holds bytes is whether its own page of the block does.
    #[test]
    fn a_shown_page_holds_bytes_where_its_block_page_does() {
        let mut memory = Memory::<Direct>::new(END).expect("a space");
        let block: Rc<SharedPages<Direct>> =
            Rc::new(SharedPages::new(3 * PAGE_SIZE).expect("a block"));
        block.write(2 * PAGE_SIZE, &[1]);
        memory.show(page(3)..page(5), Rc::clone(&block), PAGE_SIZE, true);
        assert_eq!([3, 4].map(|index| memory.is_touched(index)), [false, true]);
        let copy = block
            .copy()
            .expect("a copy")
            .copy()
            .expect("a copy of the copy");
        assert_eq!(read_block(&copy, 2 * PAGE_SIZE..2 * PAGE_SIZE + 1), vec![1]);
        assert_eq!(copy.len(), 3 * PAGE_SIZE);
    }

    /// What the page at an address allows is read from its page, whatever the address's offset in it, and nothing past
    /// the space's end.
    #[test]
    fn the_permissions_at_an_address_are_its_pages() {
        let mut memory = Memory::<Direct>::new(END).expect("a space");
        memory.set_permissions(page(2)..page(3), read_write());
        assert_eq!(memory.read_permissions(page(2) + 8), read_write());
        assert_eq!(memory.read_permissions(page(3)), Permissions::empty());
        assert_eq!(memory.read_permissions(END), Permissions::empty());
    }

    /// Copying permissions that no longer allow running over code that ran drops its translations over exactly those
    /// pages, and copying ones that all allow running drops nothing.
    #[test]
    fn copied_permissions_that_end_running_drop_code() {
        let mut memory = Memory::<Recording>::new(END).expect("a space");
        memory
            .write(CODE, &SYSTEM_CALL.to_le_bytes())
            .expect("the code written");
        memory.set_permissions(CODE..page(3), read_execute());
        assert!(matches!(
            run(&mut memory, CODE, 0, 0, SLICE).0,
            Exit::Syscall(_)
        ));
        memory.unicorn.take_calls();
        memory.copy_permissions(page(2), &[read_execute()]);
        assert_eq!(memory.unicorn.take_calls(), Vec::new());
        memory.copy_permissions(CODE, &[read_write(), read_execute()]);
        assert_eq!(
            memory.unicorn.take_calls(),
            vec![Call::CtlRemoveCache {
                address: CODE,
                end: page(3),
            }]
        );
    }

    /// Ending the sharing over addresses takes nothing from a range that ends where they start.
    #[test]
    fn ending_sharing_takes_nothing_from_a_range_before() {
        let mut memory = Memory::<Direct>::new(END).expect("a space");
        memory.show(page(4)..page(5), numbered_block(1), 0, true);
        assert!(memory.unshare(page(5)..page(6)).is_empty());
        assert_eq!(
            parts(&memory, page(4)..page(5)),
            vec![(page(4)..page(5), Some(0))]
        );
    }

    /// A block unicorn stopped mapping once no range showed it is mapped again when a range shows it again, and the
    /// guest reaches it there.
    #[test]
    fn a_block_shown_again_is_mapped_again() {
        let mut memory = Memory::<Recording>::new(END).expect("a space");
        memory
            .write(CODE, &STORE_X1_AT_X0.to_le_bytes())
            .expect("the code written");
        memory.set_permissions(CODE..page(2), read_execute());
        let block: Rc<SharedPages<Recording>> =
            Rc::new(SharedPages::new(PAGE_SIZE).expect("a block"));
        memory.show(page(5)..page(6), Rc::clone(&block), 0, true);
        memory.set_permissions(page(5)..page(6), read_write());
        assert_eq!(run(&mut memory, CODE, page(5), WORD, 1).0, Exit::Stop);
        memory.drop_mappings(page(5)..page(6));
        assert_eq!(
            run(&mut memory, CODE, page(6), WORD, 1).0,
            Exit::MemoryFault {
                address: page(6),
                access: Access::Write
            }
        );
        memory.show(page(5)..page(6), Rc::clone(&block), 0, true);
        memory.set_permissions(page(5)..page(6), read_write());
        memory.unicorn.take_calls();
        assert_eq!(run(&mut memory, CODE, page(5) + 8, !WORD, 1).0, Exit::Stop);
        let mapped = memory
            .unicorn
            .take_calls()
            .into_iter()
            .filter(|call| matches!(call, Call::MemMapHostMemory { .. }))
            .count();
        assert_eq!(mapped, 1);
        let mut word = [0; 8];
        block.read(8, &mut word);
        assert_eq!(u64::from_le_bytes(word), !WORD);
    }

    /// A block the guest may not write keeps its translated code between turns, and a change of one block drops the code
    /// of that block alone.
    #[test]
    fn only_a_changed_block_drops_its_code() {
        let mut memory = Memory::<Recording>::new(END).expect("a space");
        let first: Rc<SharedPages<Recording>> =
            Rc::new(SharedPages::new(PAGE_SIZE).expect("a block"));
        let second: Rc<SharedPages<Recording>> =
            Rc::new(SharedPages::new(PAGE_SIZE).expect("a block"));
        for block in [&first, &second] {
            block.write(0, &SYSTEM_CALL.to_le_bytes());
        }
        memory.show(page(5)..page(6), Rc::clone(&first), 0, true);
        memory.show(page(6)..page(7), Rc::clone(&second), 0, true);
        memory.set_permissions(page(5)..page(7), read_execute());
        let removed = |memory: &mut Memory<Recording>| -> Vec<Call> {
            for at in [page(5), page(6)] {
                assert!(matches!(run(memory, at, 0, 0, SLICE).0, Exit::Syscall(_)));
            }
            memory
                .unicorn
                .take_calls()
                .into_iter()
                .filter(|call| matches!(call, Call::CtlRemoveCache { .. }))
                .collect()
        };
        removed(&mut memory);
        assert_eq!(removed(&mut memory), Vec::new());
        second.write(0, &SYSTEM_CALL.to_le_bytes());
        assert_eq!(
            removed(&mut memory),
            vec![Call::CtlRemoveCache {
                address: page(6),
                end: page(7),
            }]
        );
    }

    /// DC ZVA, X0.
    const ZERO_BLOCK_AT_X0: u32 = 0xD50B_7420;
    /// WFI.
    const WAIT_FOR_INTERRUPT: u32 = 0xD503_207F;
    /// The bytes DC ZVA zeroes on QEMU's max model, whose DCZID_EL0 gives 64.
    const ZERO_BLOCK_BYTES: usize = 64;

    /// Runs the code at [`CODE`] in a new space whose third page is all ones, with X0 at that page and X1 holding
    /// [`WORD`], in one turn that passes predicates or none, and returns how it ended, the registers it left and the
    /// block of the third page DC ZVA zeroes.
    fn run_on_ones(
        code: &[u32],
        with_predicates: bool,
    ) -> (Exit, RegisterBlock, [u8; ZERO_BLOCK_BYTES]) {
        let data = page(2);
        let mut memory = with_code::<Direct>(code);
        memory.set_permissions(data..data + PAGE_SIZE, read_write());
        memory
            .write(data, &[u8::MAX; PAGE_SIZE as usize])
            .expect("the data written");
        let mut registers = RegisterBlock::ZERO;
        registers.pc = CODE;
        registers.x[0] = data;
        registers.x[1] = WORD;
        let mut predicates = distinct_predicates();
        let exit = memory
            .run_turn(
                &mut registers,
                with_predicates.then_some(&mut predicates),
                Some(SLICE),
                None,
                None,
            )
            .0
            .expect("a turn the stand-in supports");
        let mut block = [u8::MAX; ZERO_BLOCK_BYTES];
        memory.read(data, &mut block).expect("the data's block");
        (exit, registers, block)
    }

    /// Each control Linux gives its programs holds at EL0 on its own, in a turn that passes predicates as in one that
    /// passes none: floating point runs (CPACR_EL1 FPEN), CTR_EL0 reads (SCTLR_EL1 UCT), DC ZVA zeroes its block (DZE),
    /// cache maintenance by address runs (UCI), WFI traps (nTWI clear), and CurrentEL, which EL0 may not read, is
    /// undefined (PSTATE at EL0).
    #[test]
    fn the_user_controls_are_linuxs() {
        /// FMOV D0, X1, then FMOV X2, D0.
        const FLOATING_POINT_MOVES: [u32; 2] = [0x9E67_0020, 0x9E66_0002];
        /// MRS X3, CTR_EL0.
        const READ_CACHE_TYPE: u32 = 0xD53B_0023;
        /// IC IVAU, X0, then DC CVAU, X0.
        const CACHE_MAINTENANCE: [u32; 2] = [0xD50B_7520, 0xD50B_7B20];
        /// MRS X4, CurrentEL.
        const READ_CURRENT_LEVEL: u32 = 0xD538_4244;
        let ones = [u8::MAX; ZERO_BLOCK_BYTES];
        let zeros = [u8::MIN; ZERO_BLOCK_BYTES];
        // Each control, its code, and the X2 and block that code leaves.
        let runs: [(&str, &[u32], u64, [u8; ZERO_BLOCK_BYTES]); 4] = [
            (
                "floating point",
                &[
                    FLOATING_POINT_MOVES[0],
                    FLOATING_POINT_MOVES[1],
                    SYSTEM_CALL,
                ],
                WORD,
                ones,
            ),
            ("UCT", &[READ_CACHE_TYPE, SYSTEM_CALL], 0, ones),
            ("DZE", &[ZERO_BLOCK_AT_X0, SYSTEM_CALL], 0, zeros),
            (
                "UCI",
                &[CACHE_MAINTENANCE[0], CACHE_MAINTENANCE[1], SYSTEM_CALL],
                0,
                ones,
            ),
        ];
        let traps: [(&str, u32); 2] = [("nTWI", WAIT_FOR_INTERRUPT), ("EL0", READ_CURRENT_LEVEL)];
        for with_predicates in [false, true] {
            for (control, code, x2, left) in runs {
                let (exit, registers, block) = run_on_ones(code, with_predicates);
                let case = format!("{control}, predicates {with_predicates}");
                assert!(matches!(exit, Exit::Syscall(_)), "{case}: {exit:?}");
                assert_eq!(
                    (registers.pc, registers.x[2], block),
                    (CODE + super::INSTRUCTION_SIZE * code.len() as u64, x2, left),
                    "{case}"
                );
            }
            for (control, instruction) in traps {
                let (exit, registers, _) = run_on_ones(&[instruction], with_predicates);
                assert_eq!(
                    (exit, registers.pc),
                    (Exit::IllegalInstruction, CODE),
                    "{control}, predicates {with_predicates}"
                );
            }
        }
    }

    /// A turn that passes predicates leaves unicorn's CPU in the controls a turn that passes none leaves it in, every
    /// bit of SCTLR_EL1 and PSTATE: SCTLR_EL1 with Linux's UCI, UCT and DZE set and nTWI clear, and PSTATE at EL0 on
    /// SP_EL0 with every exception unmasked and the flags the guest left, all clear.
    #[test]
    fn a_turn_that_passes_predicates_leaves_the_controls_of_one_that_passes_none() {
        /// [SCTLR_EL1](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/SCTLR-EL1--System-Control-Register--EL1-)
        /// UCI (bit 26), nTWI (bit 16), UCT (bit 15) and DZE (bit 14).
        const LINUX_CONTROLS: u64 = (1 << 26) | (1 << 16) | (1 << 15) | (1 << 14);
        /// Of those, the bits Linux sets: all but nTWI.
        const LINUX_CONTROLS_SET: u64 = (1 << 26) | (1 << 15) | (1 << 14);
        /// PSTATE's D, A, I and F masks (bits 9 to 6) and its mode M\[4:0\] (bits 4 to 0).
        const MASKS_AND_MODE: u64 = (0b1111 << 6) | 0b1_1111;
        let controls = |with_predicates: bool| {
            let mut memory = with_code::<Direct>(&[SYSTEM_CALL]);
            let mut registers = RegisterBlock::ZERO;
            registers.pc = CODE;
            let mut predicates = distinct_predicates();
            let (exit, _) = memory.run_turn(
                &mut registers,
                with_predicates.then_some(&mut predicates),
                Some(SLICE),
                None,
                None,
            );
            assert!(matches!(exit, Ok(Exit::Syscall(_))), "{exit:?}");
            let mut control = super::SYSTEM_CONTROL;
            memory
                .unicorn
                .reg_read_arm64_coproc(&mut control)
                .expect("SCTLR_EL1 read");
            let pstate = memory
                .unicorn
                .reg_read(RegisterARM64::PSTATE as i32)
                .expect("PSTATE read");
            (control.val, pstate)
        };
        let (control, pstate) = controls(false);
        assert_eq!(control & LINUX_CONTROLS, LINUX_CONTROLS_SET, "{control:#x}");
        assert_eq!(pstate & MASKS_AND_MODE, 0, "{pstate:#x}");
        assert_eq!(controls(true), (control, pstate));
    }

    /// DC ZVA zeroes its block (DZE) and WFI traps (nTWI clear) inside a turn that passes predicates, which runs the
    /// helper at EL1 just before the guest.
    #[test]
    fn the_user_controls_hold_in_a_turn_that_passes_predicates() {
        let data = page(2);
        let mut memory = with_code::<Direct>(&[ZERO_BLOCK_AT_X0, SYSTEM_CALL, WAIT_FOR_INTERRUPT]);
        memory.set_permissions(data..data + PAGE_SIZE, read_write());
        memory
            .write(data, &[u8::MAX; PAGE_SIZE as usize])
            .expect("the data written");
        let mut turn = |from: u64| {
            let mut registers = RegisterBlock::ZERO;
            registers.pc = from;
            registers.x[0] = data;
            let mut predicates = distinct_predicates();
            let (exit, _) = memory.run_turn(
                &mut registers,
                Some(&mut predicates),
                Some(SLICE),
                None,
                None,
            );
            (exit, registers.pc)
        };
        let (exit, _) = turn(CODE);
        assert!(matches!(exit, Ok(Exit::Syscall(_))), "{exit:?}");
        let wait_at = CODE + 2 * super::INSTRUCTION_SIZE;
        assert_eq!(turn(wait_at), (Ok(Exit::IllegalInstruction), wait_at));
        let mut zeroed = [u8::MAX; ZERO_BLOCK_BYTES];
        memory.read(data, &mut zeroed).expect("the zeroed block");
        assert_eq!(zeroed, [0; ZERO_BLOCK_BYTES]);
    }

    /// A space's CPU starts at EL0 with Linux's translation and access controls for its programs
    /// ([TCR_EL1](https://www.kernel.org/doc/html/latest/arch/arm64/memory.html) T0SZ 16 for 48-bit addresses and TBI0 set
    /// for [tagged addresses](https://www.kernel.org/doc/html/latest/arch/arm64/tagged-pointers.html); CPACR_EL1 FPEN and
    /// ZEN 0b11, so neither floating point nor SVE traps).
    #[test]
    fn a_space_starts_with_linuxs_controls() {
        let memory = Memory::<Direct>::new(END).expect("a space");
        let mut translation = super::TRANSLATION_CONTROL;
        memory
            .unicorn
            .reg_read_arm64_coproc(&mut translation)
            .expect("TCR_EL1 read");
        assert_eq!(translation.val & 0x3F, 16, "T0SZ");
        assert_eq!((translation.val >> 37) & 1, 1, "TBI0");
        let access = memory
            .unicorn
            .reg_read(RegisterARM64::CPACR_EL1 as i32)
            .expect("CPACR_EL1 read");
        assert_eq!(
            ((access >> 20) & 0b11, (access >> 16) & 0b11),
            (0b11, 0b11),
            "FPEN, ZEN"
        );
    }

    /// A turn of one space that cannot write a block it runs code from does not make another space that runs the block
    /// drop that code.
    #[test]
    fn a_turn_that_cannot_write_a_block_leaves_its_code_to_other_spaces() {
        let block: Rc<SharedPages<Recording>> =
            Rc::new(SharedPages::new(PAGE_SIZE).expect("a block"));
        block.write(0, &SYSTEM_CALL.to_le_bytes());
        let mut spaces = [(); 2].map(|()| {
            let mut memory = Memory::<Recording>::new(END).expect("a space");
            memory.show(page(5)..page(6), Rc::clone(&block), 0, true);
            memory.set_permissions(page(5)..page(6), read_execute());
            memory
        });
        let removed = |memory: &mut Memory<Recording>| -> usize {
            assert!(matches!(
                run(memory, page(5), 0, 0, SLICE).0,
                Exit::Syscall(_)
            ));
            memory
                .unicorn
                .take_calls()
                .into_iter()
                .filter(|call| matches!(call, Call::CtlRemoveCache { .. }))
                .count()
        };
        for memory in &mut spaces {
            removed(memory);
        }
        let [first, second] = &mut spaces;
        removed(first);
        assert_eq!(removed(second), 0);
    }

    /// Unicorn's permissions of a page are the page's own: reading, writing and running each its bit.
    #[test]
    fn unicorn_permissions_are_the_pages_own() {
        assert_eq!(prot(Permissions::empty()), Prot::NONE);
        assert_eq!(prot(Permissions::READ), Prot::READ);
        assert_eq!(prot(Permissions::WRITE), Prot::WRITE);
        assert_eq!(prot(Permissions::EXECUTE), Prot::EXEC);
        assert_eq!(prot(Permissions::all()), Prot::ALL);
    }

    #[test]
    fn touched_pages_are_listed_in_order_and_runs_are_cut() {
        let mut touched = TouchedPages::new(300);
        touched.touch(3..5);
        touched.touch(130..131);
        touched.touch(299..300);
        assert_eq!(touched.list(0..300), vec![3, 4, 130, 299]);
        assert_eq!(touched.list(4..299), vec![4, 130]);
        let pages: Vec<u64> = (10..30).chain([40, 41]).collect();
        assert_eq!(to_runs(&pages), vec![10..26, 26..30, 40..42]);
    }

    #[test]
    fn register_numbers_end_where_unicorn_numbers_them() {
        assert_eq!(x_register(28), RegisterARM64::X28 as i32);
        assert_eq!(x_register(29), RegisterARM64::X29 as i32);
        assert_eq!(x_register(30), RegisterARM64::X30 as i32);
        assert_eq!(q_register(31), RegisterARM64::Q31 as i32);
    }

    /// Before, this index became a value of unicorn's register enum that names no register, which
    /// is undefined behavior from a safe function.
    #[test]
    #[should_panic(expected = "no general register X31")]
    fn a_general_register_past_x30_is_refused() {
        x_register(31);
    }

    /// As for the general registers.
    #[test]
    #[should_panic(expected = "no vector register Q32")]
    fn a_vector_register_past_q31_is_refused() {
        q_register(32);
    }
}
