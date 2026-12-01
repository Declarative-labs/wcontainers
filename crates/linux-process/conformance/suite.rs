//! The tests every implementation of wcontainers-linux-process runs, written against its trait alone.
#![cfg(target_os = "linux")]

use std::os::unix::process::ExitStatusExt;
use std::process::{Command, Stdio};
#[cfg(target_arch = "aarch64")]
use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;

use nix::sys::signal::Signal as NixSignal;
#[cfg(target_arch = "aarch64")]
use wcontainers_linux_process::Entry;
use wcontainers_linux_process::{Errno, LinuxProcess, Pid, ProtFlags, Signal};

/// Where the fixed page search starts: far above any heap or library a test process holds.
const SEARCH_START: usize = 1 << 40;
/// Where each test that maps a file within a fixed mapping searches: apart from every other test's search, so no test
/// maps the pages another has just unmapped and checks are unmapped.
const MAPPED_FILE_SEARCH_START: usize = SEARCH_START << 1;
const REFUSED_FILE_SEARCH_START: usize = SEARCH_START << 2;
/// How many pages the search tries before it gives up.
const SEARCH_PAGES: usize = 1 << 12;
/// The bytes of the shared memory the tests make.
const SHARED_BYTES: usize = 1 << 16;
/// The pages of the fixed mapping a file is mapped within.
const MAPPING_PAGES: usize = 4;
/// The file's pages mapped there, after the mapping's first.
const FILE_PAGES: usize = 2;
/// A word the tests write and read back.
const WORD: u64 = 0x0123_4567_89ab_cdef;
/// CTR_EL0's bit 31, which the architecture reserves as one.
#[cfg(target_arch = "aarch64")]
const CTR_EL0_RES1: u64 = 1 << 31;
/// Where the test of bad addresses searches: apart from the test that checks its page is unmapped after a drop.
const BAD_ADDRESS_SEARCH_START: usize = SEARCH_START * 7;
/// Where the instruction tests search: apart from the others.
const CODE_SEARCH_START: usize = SEARCH_START * 3;
#[cfg(target_arch = "aarch64")]
const RUN_SEARCH_START: usize = SEARCH_START * 5;
#[cfg(target_arch = "aarch64")]
const EVERY_REGISTER_SEARCH_START: usize = SEARCH_START * 15;
#[cfg(target_arch = "aarch64")]
const REFUSED_RUN_SEARCH_START: usize = SEARCH_START * 17;
#[cfg(target_arch = "aarch64")]
const KEPT_FLOATS_SEARCH_START: usize = SEARCH_START * 21;
/// The pages of instructions mapped.
const CODE_PAGES: usize = 2;
/// No window: instructions mapped displaced, whose stack pointer is their own wherever it points.
#[cfg(target_arch = "aarch64")]
const NO_WINDOW: core::ops::Range<u64> = 0..0;
/// The window of the run test's instructions, which holds both their stack pointers, and the register a run sets to
/// its first address.
#[cfg(target_arch = "aarch64")]
const RUN_WINDOW: core::ops::Range<u64> = 0x8_0000..0x40_0000;
#[cfg(target_arch = "aarch64")]
const WINDOW_BASE: usize = wcontainers_linux_process::WINDOW_BASE_REGISTER as usize;
/// A tag in an address's top byte, which the chip ignores in a data address at EL0, the whole top byte, and the highest
/// bit below it.
///
/// [TCR_EL1.TBI0](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/TCR-EL1--Translation-Control-Register--EL1-),
/// which Linux sets ([tagged addresses](https://docs.kernel.org/arch/arm64/tagged-pointers.html)).
#[cfg(target_arch = "aarch64")]
const TAG: u64 = 0x5a << 56;
#[cfg(target_arch = "aarch64")]
const EVERY_TAG_BIT: u64 = 0xff << 56;
#[cfg(target_arch = "aarch64")]
const HIGHEST_ADDRESS_BIT: u64 = 1 << 55;
/// Instructions that change the thread pointer, the rounding mode, the stack pointer, d8 and x19, then exits (Arm ARM, C6.2):
/// `add x23, x23, #0x100` (the exit, from its own first address), `movz x5, #0x1234`, `msr tpidr_el0, x5`,
/// `msr fpcr, x6`, `mov sp, x7`, `fmov d8, xzr`, `movz x19, #0`, `blr x23`.
#[cfg(target_arch = "aarch64")]
const CODE_TO_EXIT: [u32; 8] = [
    0x9104_02f7,
    0xd282_4685,
    0xd51b_d045,
    0xd51b_4406,
    0x9100_00ff,
    0x9e67_03e8,
    0xd280_0013,
    0xd63f_02e0,
];
/// Where that code's exit is, past its first address.
#[cfg(target_arch = "aarch64")]
const EXIT_AT: usize = 0x100;
/// The registers it moves `MOVED` into, takes the rounding mode and the stack pointer from, zeroes (one a call
/// keeps, d8 and x19), and the ones a run names: the exit's scratch x23, the frame's x28, the link x30.
#[cfg(target_arch = "aarch64")]
const MOVED_TO: usize = 5;
#[cfg(target_arch = "aarch64")]
const MOVED: u64 = 0x1234;
#[cfg(target_arch = "aarch64")]
const NEW_ROUNDING_FROM: usize = 6;
#[cfg(target_arch = "aarch64")]
const NEW_STACK_FROM: usize = 7;
#[cfg(target_arch = "aarch64")]
const ZEROED_VECTOR: usize = 8;
#[cfg(target_arch = "aarch64")]
const KEPT_BY_A_CALL: usize = 19;
#[cfg(target_arch = "aarch64")]
const EXIT_SCRATCH: usize = wcontainers_linux_process::EXIT_SCRATCH_REGISTER as usize;
#[cfg(target_arch = "aarch64")]
const FRAME: usize = wcontainers_linux_process::FRAME_REGISTER as usize;
#[cfg(target_arch = "aarch64")]
const LINK: usize = 30;
#[cfg(target_arch = "aarch64")]
const EXIT_BYTES: usize = wcontainers_linux_process::EXIT_BYTES;
/// The code's stack pointers, which it never uses as addresses.
#[cfg(target_arch = "aarch64")]
const CODE_STACK: u64 = 0x10_0000;
#[cfg(target_arch = "aarch64")]
const NEW_STACK: u64 = 0x20_0000;
/// A tenth, rounded to nearest: rounding toward zero makes it one unit in the last place smaller
/// ([binary64](https://en.wikipedia.org/wiki/Double-precision_floating-point_format)).
#[cfg(target_arch = "aarch64")]
const TENTH_ROUNDED_TO_NEAREST: u64 = 0x3fb9_9999_9999_999a;
#[cfg(target_arch = "aarch64")]
const TEN: f64 = 10.0;
/// What this thread's float control gives, as IEEE 754's defaults have it with FPCR zero
/// ([binary64](https://en.wikipedia.org/wiki/Double-precision_floating-point_format)): a tenth rounded to nearest, half
/// the least normal number kept as a subnormal (no flush to zero), and a NaN's payload carried through an add (no
/// default NaN).
#[cfg(target_arch = "aarch64")]
const DEFAULT_FLOAT_BEHAVIOR: [u64; 3] =
    [TENTH_ROUNDED_TO_NEAREST, 0x0008_0000_0000_0000, PAYLOAD_NAN];
/// A quiet NaN with a payload of one.
#[cfg(target_arch = "aarch64")]
const PAYLOAD_NAN: u64 = 0x7ff8_0000_0000_0001;
/// Where the fault, stop and early-stop tests search: apart from the others.
#[cfg(target_arch = "aarch64")]
const FAULT_SEARCH_START: usize = SEARCH_START * 9;
#[cfg(target_arch = "aarch64")]
const STOP_SEARCH_START: usize = SEARCH_START * 11;
#[cfg(target_arch = "aarch64")]
const EARLY_STOP_SEARCH_START: usize = SEARCH_START * 13;
/// Instructions that fault or raise a signal, each followed by an exit that only a mutant reaches
/// ([Arm ARM, C6.2](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions)): `ldr x0, [x1]`,
/// `str x0, [x1]`, `ldr x0, [sp]`, `br x1`, `udf #0`, `brk #0`; then `add x23, x23, #0x100` and `blr x23`.
#[cfg(target_arch = "aarch64")]
const LOAD_THROUGH_X1: u32 = 0xf940_0020;
#[cfg(target_arch = "aarch64")]
const STORE_THROUGH_X1: u32 = 0xf900_0020;
#[cfg(target_arch = "aarch64")]
const LOAD_THROUGH_SP: u32 = 0xf940_03e0;
#[cfg(target_arch = "aarch64")]
const BRANCH_TO_X1: u32 = 0xd61f_0020;
#[cfg(target_arch = "aarch64")]
const UNDEFINED: u32 = 0;
#[cfg(target_arch = "aarch64")]
const BREAKPOINT: u32 = 0xd420_0000;
#[cfg(target_arch = "aarch64")]
const TO_EXIT: [u32; 2] = [0x9104_02f7, 0xd63f_02e0];
/// `b .`: code that runs until it is stopped.
#[cfg(target_arch = "aarch64")]
const BRANCH_TO_ITSELF: u32 = 0x1400_0000;
/// The register the faulting instructions take their address from.
#[cfg(target_arch = "aarch64")]
const ADDRESS_FROM: usize = 1;
/// The hostile stack's bytes, a pattern no signal frame leaves.
#[cfg(target_arch = "aarch64")]
const HOSTILE_STACK_WORDS: usize = 1 << 13;
/// How long the stopping thread waits between stops.
#[cfg(target_arch = "aarch64")]
const BETWEEN_STOPS: std::time::Duration = std::time::Duration::from_millis(1);
/// The signals a prepared thread leaves unblocked, and the two no mask can block.
#[cfg(target_arch = "aarch64")]
const UNBLOCKED: [Signal; 8] = [
    Signal::SEGV,
    Signal::BUS,
    Signal::ILL,
    Signal::TRAP,
    Signal::FPE,
    wcontainers_linux_process::RUN_STOP_SIGNAL,
    Signal::KILL,
    Signal::STOP,
];
/// The line of `/proc/thread-self/status` that holds the thread's blocked signals, in hexadecimal.
#[cfg(target_arch = "aarch64")]
const BLOCKED_LINE: &str = "SigBlk:";
#[cfg(target_arch = "aarch64")]
const HEXADECIMAL: u32 = 16;

/// FPCR's rounding mode toward zero (RMode, bits 23 and 22).
#[cfg(target_arch = "aarch64")]
const ROUND_TOWARD_ZERO: u64 = 0b11 << 22;
/// Every flag of [NZCV](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/NZCV--Condition-Flags)
/// (bits 31 to 28), and FPSR's QC and IOC.
#[cfg(target_arch = "aarch64")]
const FLAGS: u64 = 0xf000_0000;
#[cfg(target_arch = "aarch64")]
const STATUS: u64 = 0x0800_0001;

std::thread_local! {
    /// A thread-local the run test reads after its code changed the thread pointer.
    static THREAD_OWN: core::cell::Cell<u64> = const { core::cell::Cell::new(0) };
}

/// A process that waits until it is signalled.
const WAITING_PROGRAM: &str = "sleep";
const WAITING_SECONDS: &str = "30";

fn own_process() -> Pid {
    rustix::process::getpid()
}

fn own_thread() -> Pid {
    rustix::thread::gettid()
}

fn waiting_child() -> std::process::Child {
    match Command::new(WAITING_PROGRAM)
        .arg(WAITING_SECONDS)
        .stdin(Stdio::null())
        .spawn()
    {
        Ok(child) => child,
        Err(error) => panic!("starting {WAITING_PROGRAM}: {error}"),
    }
}

fn pid_of(child: &std::process::Child) -> Pid {
    let raw = i32::try_from(child.id()).expect("a process id fits");
    Pid::from_raw(raw).expect("a child's id is not zero")
}

/// Returns the first page at or above [`SEARCH_START`] the implementation maps.
fn fixed_page<L: LinuxProcess>(linux: &L) -> (usize, L::FixedMapping) {
    let page = rustix::param::page_size();
    (0..SEARCH_PAGES)
        .map(|index| SEARCH_START + index * page)
        .find_map(|address| {
            linux
                .mmap_fixed_noreplace(address, page)
                .ok()
                .map(|mapping| (address, mapping))
        })
        .expect("a free page above the search start")
}

/// Whether this process maps the page at `address`, read from its own `/proc/self/maps`.
fn is_mapped(address: usize) -> bool {
    let maps = std::fs::read_to_string("/proc/self/maps").expect("the process's own maps");
    maps.lines().any(|line| {
        let range = line.split_whitespace().next().unwrap_or_default();
        let Some((start, end)) = range.split_once('-') else {
            return false;
        };
        let parse = |text: &str| usize::from_str_radix(text, 16).unwrap_or_default();
        (parse(start)..parse(end)).contains(&address)
    })
}

/// Returns the first pages at or above `from` the implementation maps, `count` of them.
fn fixed_pages<L: LinuxProcess>(linux: &L, from: usize, count: usize) -> (usize, L::FixedMapping) {
    let page = rustix::param::page_size();
    (0..SEARCH_PAGES)
        .map(|index| from + index * count * page)
        .find_map(|address| {
            linux
                .mmap_fixed_noreplace(address, count * page)
                .ok()
                .map(|mapping| (address, mapping))
        })
        .expect("free pages above the search start")
}

/// The protection and sharing this process maps the page at `address` with, as `/proc/self/maps` writes them
/// (`rw-s`), if it maps it.
fn protection_of(address: usize) -> Option<String> {
    let maps = std::fs::read_to_string("/proc/self/maps").expect("the process's own maps");
    maps.lines().find_map(|line| {
        let mut fields = line.split_whitespace();
        let (start, end) = fields.next()?.split_once('-')?;
        let parse = |text: &str| usize::from_str_radix(text, 16).ok();
        (parse(start)?..parse(end)?)
            .contains(&address)
            .then(|| fields.next().unwrap_or_default().to_owned())
    })
}

/// The bytes this process holds at `address`, read through `/proc/self/mem`, which reads a page whatever its
/// protection.
fn bytes_at(address: usize, length: usize) -> Vec<u8> {
    use std::os::unix::fs::FileExt;
    let memory = std::fs::File::open("/proc/self/mem").expect("the process's own memory");
    let mut bytes = vec![0_u8; length];
    memory
        .read_exact_at(&mut bytes, address as u64)
        .expect("the bytes at a mapped address");
    bytes
}

/// A memory file of `pages` pages, each filled with its own index plus one.
fn numbered_file(pages: usize) -> std::os::fd::OwnedFd {
    let page = rustix::param::page_size();
    let file = rustix::fs::memfd_create("wcontainers conformance", rustix::fs::MemfdFlags::CLOEXEC)
        .expect("a memory file");
    for index in 0..pages {
        let fill = vec![u8::try_from(index + 1).expect("few pages"); page];
        let written =
            rustix::io::pwrite(&file, &fill, (index * page) as u64).expect("the file is written");
        assert_eq!(written, page);
    }
    file
}

/// Ends the main thread of another process with the signal.
pub fn signals_one_thread_of_another_process(linux: impl LinuxProcess) {
    let mut child = waiting_child();
    let process = pid_of(&child);
    linux
        .tgkill(process, process, Signal::TERM)
        .expect("the child's main thread is signalled");
    let status = child.wait().expect("the child is reaped");
    assert_eq!(status.signal(), Some(NixSignal::SIGTERM as i32));
}

/// Refuses a thread that is not one of the process's, so a forged thread id reaches no other process.
pub fn refuses_a_thread_of_another_process(linux: impl LinuxProcess) {
    let mut child = waiting_child();
    let process = pid_of(&child);
    let refused = linux.tgkill(process, own_thread(), Signal::TERM);
    let refused_here = linux.tgkill(own_process(), process, Signal::TERM);
    child.kill().expect("the child is killed");
    let status = child.wait().expect("the child is reaped");
    assert_eq!(refused, Err(Errno::SRCH));
    assert_eq!(refused_here, Err(Errno::SRCH));
    assert_eq!(status.signal(), Some(NixSignal::SIGKILL as i32));
}

/// Maps a page where asked, refuses that page while it is held, and unmaps it on drop.
pub fn maps_a_fixed_page_and_unmaps_it_on_drop(linux: impl LinuxProcess) {
    let page = rustix::param::page_size();
    let (address, mapping) = fixed_page(&linux);
    assert!(is_mapped(address));
    assert_eq!(
        linux.mmap_fixed_noreplace(address, page).err(),
        Some(Errno::EXIST)
    );
    drop(mapping);
    assert!(!is_mapped(address));
    let again = linux.mmap_fixed_noreplace(address, page);
    assert!(again.is_ok());
}

/// Refuses a page this process already maps, leaving its bytes as they were.
pub fn refuses_to_replace_a_mapping(linux: impl LinuxProcess) {
    let page = rustix::param::page_size();
    let held = vec![WORD; 2 * page / size_of::<u64>()];
    let inside = (held.as_ptr() as usize).next_multiple_of(page);
    assert_eq!(
        linux.mmap_fixed_noreplace(inside, page).err(),
        Some(Errno::EXIST)
    );
    assert!(held.iter().all(|word| *word == WORD));
}

/// Refuses lengths and addresses Linux refuses, with Linux's error.
pub fn refuses_a_page_at_a_bad_address_or_length(linux: impl LinuxProcess) {
    let page = rustix::param::page_size();
    let (address, mapping) = fixed_pages(&linux, BAD_ADDRESS_SEARCH_START, 1);
    drop(mapping);
    assert_eq!(
        linux.mmap_fixed_noreplace(address + 1, page).err(),
        Some(Errno::INVAL)
    );
    assert_eq!(
        linux.mmap_fixed_noreplace(address, 0).err(),
        Some(Errno::INVAL)
    );
    assert!(
        linux
            .mmap_fixed_noreplace(usize::MAX - page + 1, page)
            .is_err()
    );
}

/// Shows a file's pages inside a fixed mapping where asked, with the protection asked, its other pages untouched, and
/// changes their protection; the bytes seen there are the file's, and the drop unmaps them all.
pub fn maps_a_file_within_a_fixed_mapping(linux: impl LinuxProcess) {
    let page = rustix::param::page_size();
    let (address, mut mapping) = fixed_pages(&linux, MAPPED_FILE_SEARCH_START, MAPPING_PAGES);
    let file = numbered_file(FILE_PAGES);
    linux
        .map_file_within(
            &mut mapping,
            page,
            FILE_PAGES * page,
            std::os::fd::AsFd::as_fd(&file),
            0,
            ProtFlags::READ,
        )
        .expect("the file is mapped within");
    assert_eq!(protection_of(address).as_deref(), Some("---p"));
    for index in 0..FILE_PAGES {
        let at = address + (index + 1) * page;
        assert_eq!(protection_of(at).as_deref(), Some("r--s"));
        assert_eq!(
            bytes_at(at, page),
            vec![u8::try_from(index + 1).expect("few pages"); page]
        );
    }
    let last = address + (MAPPING_PAGES - 1) * page;
    assert_eq!(protection_of(last).as_deref(), Some("---p"));
    linux
        .protect_within(&mut mapping, page, page, ProtFlags::READ | ProtFlags::WRITE)
        .expect("the protection changes");
    assert_eq!(protection_of(address + page).as_deref(), Some("rw-s"));
    assert_eq!(protection_of(address + 2 * page).as_deref(), Some("r--s"));
    linux
        .protect_within(&mut mapping, page, page, ProtFlags::empty())
        .expect("the protection changes");
    assert_eq!(protection_of(address + page).as_deref(), Some("---s"));
    // The mapping's last page, which ends where the mapping does.
    linux
        .map_file_within(
            &mut mapping,
            (MAPPING_PAGES - 1) * page,
            page,
            std::os::fd::AsFd::as_fd(&file),
            0,
            ProtFlags::READ,
        )
        .expect("the last page is mapped within");
    assert_eq!(protection_of(last).as_deref(), Some("r--s"));
    drop(mapping);
    assert!(!is_mapped(address + page));
    assert!(!is_mapped(last));
}

/// Refuses pages that are not whole pages inside the mapping, and an executable protection, changing nothing.
pub fn refuses_pages_outside_a_fixed_mapping_or_executable(linux: impl LinuxProcess) {
    let page = rustix::param::page_size();
    let (address, mut mapping) = fixed_pages(&linux, REFUSED_FILE_SEARCH_START, MAPPING_PAGES);
    let file = numbered_file(MAPPING_PAGES);
    let whole = MAPPING_PAGES * page;
    let refused = [
        (page + 1, page, ProtFlags::READ, Errno::INVAL),
        (page, page + 1, ProtFlags::READ, Errno::INVAL),
        (page, 0, ProtFlags::READ, Errno::INVAL),
        (page, whole, ProtFlags::READ, Errno::INVAL),
        (whole, page, ProtFlags::READ, Errno::INVAL),
        (usize::MAX - page + 1, page, ProtFlags::READ, Errno::INVAL),
        (page, page, ProtFlags::READ | ProtFlags::EXEC, Errno::PERM),
        (page, page, ProtFlags::EXEC, Errno::PERM),
    ];
    for (offset, length, protection, error) in refused {
        let fd = std::os::fd::AsFd::as_fd(&file);
        assert_eq!(
            linux.map_file_within(&mut mapping, offset, length, fd, 0, protection),
            Err(error),
            "a file mapped at {offset:#x}, {length:#x} bytes, {protection:?}"
        );
        assert_eq!(
            linux.protect_within(&mut mapping, offset, length, protection),
            Err(error),
            "a protection at {offset:#x}, {length:#x} bytes, {protection:?}"
        );
    }
    for index in 0..MAPPING_PAGES {
        assert_eq!(
            protection_of(address + index * page).as_deref(),
            Some("---p")
        );
    }
}

/// The words written here are the file's bytes, which another holder can neither shrink nor seal further.
///
/// Further seals give `EPERM` after `F_SEAL_SEAL` ([fcntl(2)](https://man7.org/linux/man-pages/man2/fcntl.2.html)); the
/// file is closed on exec.
pub fn shares_words_through_a_file_that_cannot_shrink(linux: impl LinuxProcess) {
    let words = linux
        .create_shared_words("wcontainers conformance", SHARED_BYTES)
        .expect("shared words");
    assert_eq!(
        linux.shared_words32(&words).len(),
        SHARED_BYTES / size_of::<u32>()
    );
    assert_eq!(
        linux.shared_words64(&words).len(),
        SHARED_BYTES / size_of::<u64>()
    );
    let last = SHARED_BYTES / size_of::<u64>() - 1;
    linux.shared_words64(&words)[last].store(WORD, Ordering::Release);
    linux.shared_words32(&words)[0].store(u32::MAX, Ordering::Release);
    let file = linux.shared_words_file(&words);
    let mut bytes = [0_u8; size_of::<u64>()];
    let read = rustix::io::pread(file, &mut bytes, (last * size_of::<u64>()) as u64)
        .expect("the file reads");
    assert_eq!(read, bytes.len());
    assert_eq!(u64::from_le_bytes(bytes), WORD);
    let mut first = [0_u8; size_of::<u32>()];
    rustix::io::pread(file, &mut first, 0).expect("the file reads");
    assert_eq!(u32::from_le_bytes(first), u32::MAX);
    assert_eq!(rustix::fs::ftruncate(file, 0), Err(Errno::PERM));
    assert_eq!(
        rustix::fs::fstat(file).expect("the file's size").st_size,
        i64::try_from(SHARED_BYTES).expect("fits")
    );
    assert_eq!(
        rustix::fs::fcntl_add_seals(file, rustix::fs::SealFlags::FUTURE_WRITE),
        Err(Errno::PERM)
    );
    assert_eq!(
        rustix::io::fcntl_getfd(file).expect("the file's flags"),
        rustix::io::FdFlags::CLOEXEC
    );
}

/// Maps instructions where asked, readable and executable, which no one can write, even through `/proc/self/mem`;
/// refuses what is not whole pages and a place already mapped; unmaps them on drop.
pub fn maps_instructions_no_one_can_write(linux: impl LinuxProcess) {
    let page = rustix::param::page_size();
    let (address, held) = fixed_pages(&linux, CODE_SEARCH_START, CODE_PAGES);
    drop(held);
    let code: Vec<u8> = (0..CODE_PAGES * page).map(|k| k as u8).collect();
    for (at, bytes) in [
        (address + 1, &code[..]),
        (address, &code[..page - 1]),
        (address, &code[..0]),
    ] {
        assert_eq!(
            linux.map_instructions(at, bytes, 0..0, true).err(),
            Some(Errno::INVAL),
            "instructions of {} bytes at {at:#x}",
            bytes.len()
        );
    }
    let mapping = linux
        .map_instructions(address, &code, 0..0, true)
        .expect("the instructions are mapped");
    assert_eq!(
        linux
            .map_instructions(address, &code[..page], 0..0, true)
            .err(),
        Some(Errno::EXIST)
    );
    for index in 0..CODE_PAGES {
        assert_eq!(
            protection_of(address + index * page).as_deref(),
            Some("r-xs")
        );
    }
    assert_eq!(bytes_at(address, code.len()), code);
    let memory = std::fs::OpenOptions::new()
        .write(true)
        .open("/proc/self/mem")
        .expect("the process's own memory");
    let written = std::os::unix::fs::FileExt::write_at(&memory, &[0; 8], address as u64);
    assert!(
        written.is_err(),
        "a write through /proc/self/mem: {written:?}"
    );
    assert_eq!(bytes_at(address, code.len()), code);
    // The file it is mapped from is sealed: neither a write nor a second, writable mapping of it is allowed.
    let file = linux.instructions_file(&mapping);
    assert_eq!(
        rustix::io::fcntl_getfd(file).expect("the file's flags"),
        rustix::io::FdFlags::CLOEXEC
    );
    let seals = rustix::fs::fcntl_get_seals(file).expect("the file's seals");
    let sealed = rustix::fs::SealFlags::WRITE
        | rustix::fs::SealFlags::SHRINK
        | rustix::fs::SealFlags::GROW
        | rustix::fs::SealFlags::SEAL;
    assert!(seals.contains(sealed), "{seals:?}");
    assert_eq!(rustix::io::pwrite(file, &[0; 8], 0), Err(Errno::PERM));
    assert_eq!(rustix::fs::ftruncate(file, 0), Err(Errno::PERM));
    assert_eq!(
        rustix::fs::ftruncate(file, 2 * code.len() as u64),
        Err(Errno::PERM)
    );
    let writable = memmap2::MmapOptions::new().len(code.len()).map_raw(&file);
    assert_eq!(
        writable.map_err(|error| error.raw_os_error()).err(),
        Some(Some(Errno::PERM.raw_os_error())),
        "a second, writable mapping of the instructions' file"
    );
    assert_eq!(bytes_at(address, code.len()), code);
    drop(mapping);
    assert!(!is_mapped(address));
}

/// Runs instructions until they branch to an exit: they start with every register the frame gives them, x23 the first
/// one's address, x24 the window's and x28 the frame's; the frame then holds every register they left; the thread's
/// own registers, its thread pointer, rounding mode and the registers a call keeps, which they changed, are as before.
#[cfg(target_arch = "aarch64")]
pub fn runs_instructions_until_an_exit_and_keeps_the_thread_s_own<L: LinuxProcess + Sync>(linux: L)
where
    L::InstructionMapping: Sync,
{
    use wcontainers_linux_process::{Arm64Registers, RunEnd, RunFrame};
    let page = rustix::param::page_size();
    let (address, held) = fixed_pages(&linux, RUN_SEARCH_START, 1);
    drop(held);
    let mut code = vec![0_u8; page];
    for (at, word) in (0..).step_by(size_of::<u32>()).zip(CODE_TO_EXIT) {
        code[at..at + size_of::<u32>()].copy_from_slice(&word.to_le_bytes());
    }
    code[EXIT_AT..EXIT_AT + EXIT_BYTES].copy_from_slice(&linux.exit_instructions());
    let mapping = linux
        .map_instructions(address, &code, RUN_WINDOW, false)
        .expect("the instructions are mapped");
    let mut frame = RunFrame::default();
    let mut registers = Arm64Registers::default();
    for (r, value) in registers.x.iter_mut().enumerate() {
        *value = WORD.rotate_left(r as u32);
    }
    for (r, value) in registers.v.iter_mut().enumerate() {
        *value = u128::from(WORD.rotate_right(r as u32)) << 64 | r as u128;
    }
    registers.x[NEW_STACK_FROM] = NEW_STACK;
    registers.x[NEW_ROUNDING_FROM] = ROUND_TOWARD_ZERO;
    registers.sp = CODE_STACK;
    registers.pc = address as u64;
    registers.nzcv = FLAGS;
    registers.fpsr = STATUS;
    registers.fpcr = 0;
    registers.tpidr_el0 = WORD;
    frame.registers = registers;
    frame.words = [WORD; wcontainers_linux_process::RUN_FRAME_WORDS];
    THREAD_OWN.set(WORD);
    let mut thread = linux.prepare_run_thread().expect("the thread is prepared");
    // A process starts with its float control zero, and a thread with its creator's
    // ([fpsimd.c](https://github.com/torvalds/linux/blob/v7.0/arch/arm64/kernel/fpsimd.c), `fpsimd_flush_thread`).
    assert_eq!(
        (linux.read_fpcr(), float_behavior()),
        (0, DEFAULT_FLOAT_BEHAVIOR)
    );
    let exit = linux.run_instructions(&mut thread, &mapping, Entry::Start, &mut frame);
    assert_eq!(THREAD_OWN.get(), WORD, "the thread's own thread-local");
    assert_eq!(
        (linux.read_fpcr(), float_behavior()),
        (0, DEFAULT_FLOAT_BEHAVIOR),
        "the thread's floating-point control"
    );
    let exit_at = address as u64 + EXIT_AT as u64;
    assert_eq!(exit, RunEnd::Exit(exit_at));
    let left = frame.registers;
    let mut wanted = registers;
    wanted.x[EXIT_SCRATCH] = exit_at;
    wanted.x[FRAME] = core::ptr::from_ref(&frame) as u64;
    wanted.x[WINDOW_BASE] = RUN_WINDOW.start;
    wanted.x[MOVED_TO] = MOVED;
    wanted.x[KEPT_BY_A_CALL] = 0;
    wanted.x[LINK] = address as u64 + (CODE_TO_EXIT.len() * size_of::<u32>()) as u64;
    wanted.pc = wanted.x[LINK];
    wanted.sp = NEW_STACK;
    wanted.tpidr_el0 = MOVED;
    wanted.fpcr = ROUND_TOWARD_ZERO;
    wanted.v[ZEROED_VECTOR] = 0;
    assert_eq!(left, wanted);
    assert_eq!(
        frame.words,
        [WORD; wcontainers_linux_process::RUN_FRAME_WORDS]
    );
    // Again, on another thread, while this one runs it too.
    std::thread::scope(|scope| {
        let linux = &linux;
        let mapping = &mapping;
        let runs: Vec<_> = (0..2)
            .map(|_| {
                scope.spawn(move || {
                    let mut frame = RunFrame {
                        registers,
                        ..RunFrame::default()
                    };
                    let mut thread = linux.prepare_run_thread().expect("the thread is prepared");
                    (
                        linux.run_instructions(&mut thread, mapping, Entry::Start, &mut frame),
                        frame.registers.sp,
                    )
                })
            })
            .collect();
        for run in runs {
            assert_eq!(
                run.join().expect("the thread ends"),
                (RunEnd::Exit(exit_at), NEW_STACK)
            );
        }
    });
}

/// A tenth, half the least normal number and a NaN plus one, computed under this thread's float control.
#[cfg(target_arch = "aarch64")]
fn float_behavior() -> [u64; 3] {
    use std::hint::black_box;
    [
        black_box(1.0_f64) / black_box(TEN),
        black_box(f64::MIN_POSITIVE) / black_box(2.0),
        black_box(f64::from_bits(PAYLOAD_NAN)) + black_box(1.0),
    ]
    .map(f64::to_bits)
}

/// The encodings of `add xd, xn, #1`, `add xd, xn, xm` and `not vd.16b, vn.16b`, their registers clear
/// ([Arm ARM, C6.2 and C7.2](https://developer.arm.com/documentation/ddi0602/latest)), and where those lie.
#[cfg(target_arch = "aarch64")]
const ADD_ONE: u32 = 0x9100_0400;
#[cfg(target_arch = "aarch64")]
const ADD_REGISTER: u32 = 0x8b00_0000;
#[cfg(target_arch = "aarch64")]
const NOT_VECTOR: u32 = 0x6e20_5800;
#[cfg(target_arch = "aarch64")]
const SOURCE_SHIFT: u32 = 5;
#[cfg(target_arch = "aarch64")]
const SECOND_SOURCE_SHIFT: u32 = 16;
/// `msr fpsr, x0`, its register clear ([Arm ARM, C6.2](https://developer.arm.com/documentation/ddi0602/latest)), the
/// register it takes the new status from, after its add, and every flag FPSR keeps: QC, IDC, IXC, UFC, OFC, DZC, IOC.
#[cfg(target_arch = "aarch64")]
const WRITE_FPSR: u32 = 0xd51b_4420;
#[cfg(target_arch = "aarch64")]
const FPSR_FROM: usize = 22;
#[cfg(target_arch = "aarch64")]
const EVERY_STATUS_FLAG: u64 = 0x0800_009f;
/// The general register `add x29, x29, x30` sums into, after its own add.
#[cfg(target_arch = "aarch64")]
const SUMMED: usize = 29;

/// Instructions that change every general register they may (all but x23, which they exit through, x28, the frame,
/// and x30, which their branch to the exit sets) by adding one, add x30 into x29, invert every vector register and set
/// every FPSR flag; then exit. Each register's value goes in from the frame and comes back to it: every one is checked.
#[cfg(target_arch = "aarch64")]
pub fn takes_every_register_in_and_gives_every_register_back(linux: impl LinuxProcess) {
    use wcontainers_linux_process::{GENERAL_REGISTERS, RunEnd, RunFrame, VECTOR_REGISTERS};
    let changed: Vec<usize> = (0..GENERAL_REGISTERS - 1)
        .filter(|&r| r != EXIT_SCRATCH && r != FRAME)
        .collect();
    let mut instructions: Vec<u32> = changed
        .iter()
        .map(|&r| ADD_ONE | (r as u32) << SOURCE_SHIFT | r as u32)
        .collect();
    instructions.push(
        ADD_REGISTER
            | (LINK as u32) << SECOND_SOURCE_SHIFT
            | (SUMMED as u32) << SOURCE_SHIFT
            | SUMMED as u32,
    );
    instructions.extend((0..VECTOR_REGISTERS as u32).map(|v| NOT_VECTOR | v << SOURCE_SHIFT | v));
    instructions.push(WRITE_FPSR | FPSR_FROM as u32);
    instructions.extend(TO_EXIT);
    assert!(instructions.len() * size_of::<u32>() <= EXIT_AT);
    let (pc, mapping) = mapped_in(
        &linux,
        EVERY_REGISTER_SEARCH_START,
        &instructions,
        RUN_WINDOW,
        false,
    );
    let mut frame = RunFrame::default();
    for (r, value) in frame.registers.x.iter_mut().enumerate() {
        *value = WORD.rotate_left(r as u32 * 3) ^ r as u64;
    }
    for (v, value) in frame.registers.v.iter_mut().enumerate() {
        *value = u128::from(WORD.rotate_right(v as u32)) << 64 | u128::from(!WORD) ^ v as u128;
    }
    frame.registers.sp = CODE_STACK;
    frame.registers.pc = pc;
    frame.registers.nzcv = FLAGS;
    frame.registers.fpsr = STATUS;
    frame.registers.x[FPSR_FROM] = EVERY_STATUS_FLAG - 1;
    frame.registers.fpcr = ROUND_TOWARD_ZERO;
    frame.registers.tpidr_el0 = WORD;
    let before = frame.registers;
    let mut thread = linux.prepare_run_thread().expect("the thread is prepared");
    let exit_at = pc + EXIT_AT as u64;
    assert_eq!(
        linux.run_instructions(&mut thread, &mapping, Entry::Start, &mut frame),
        RunEnd::Exit(exit_at)
    );
    let mut wanted = before;
    wanted.x[WINDOW_BASE] = RUN_WINDOW.start;
    for &r in &changed {
        wanted.x[r] = wanted.x[r].wrapping_add(1);
    }
    wanted.x[SUMMED] = wanted.x[SUMMED].wrapping_add(before.x[LINK]);
    wanted.x[EXIT_SCRATCH] = exit_at;
    wanted.x[FRAME] = core::ptr::from_ref(&frame) as u64;
    wanted.x[LINK] = pc + (instructions.len() * size_of::<u32>()) as u64;
    wanted.pc = wanted.x[LINK];
    for value in &mut wanted.v {
        *value = !*value;
    }
    wanted.fpsr = EVERY_STATUS_FLAG;
    let left = frame.registers;
    let general: Vec<usize> = (0..GENERAL_REGISTERS)
        .filter(|&r| left.x[r] != wanted.x[r])
        .collect();
    let vector: Vec<usize> = (0..VECTOR_REGISTERS)
        .filter(|&v| left.v[v] != wanted.v[v])
        .collect();
    assert_eq!(
        (general, vector),
        (vec![], vec![]),
        "registers not as the instructions left them"
    );
    assert_eq!(left, wanted);
}

/// Refuses, running nothing and changing no register, a start whose stack pointer is outside the window of instructions
/// that are not displaced; takes a stack pointer inside it whatever its top byte, and any stack pointer for displaced
/// instructions; and starts at the mapping's first instruction whatever `pc` the frame holds.
#[cfg(target_arch = "aarch64")]
pub fn refuses_a_stack_outside_the_window_and_starts_at_the_first_instruction(
    linux: impl LinuxProcess,
) {
    use wcontainers_linux_process::RunEnd;
    let page = rustix::param::page_size() as u64;
    let (pc, inside) = mapped_in(
        &linux,
        REFUSED_RUN_SEARCH_START,
        &TO_EXIT,
        RUN_WINDOW,
        false,
    );
    let (displaced_pc, displaced) = mapped_in(
        &linux,
        REFUSED_RUN_SEARCH_START + CODE_PAGES * page as usize,
        &TO_EXIT,
        RUN_WINDOW,
        true,
    );
    let mut thread = linux.prepare_run_thread().expect("the thread is prepared");
    let in_window = RUN_WINDOW.start + page;
    let refused = [
        RUN_WINDOW.start - 1,
        RUN_WINDOW.end,
        RUN_WINDOW.end | TAG,
        in_window | HIGHEST_ADDRESS_BIT,
        0,
    ];
    for stack in refused {
        let mut frame = frame_at(pc, 0, stack);
        let before = frame.clone();
        assert_eq!(
            linux.run_instructions(&mut thread, &inside, Entry::Start, &mut frame),
            RunEnd::Refused,
            "stack pointer {stack:#x}"
        );
        assert_eq!(frame, before, "stack pointer {stack:#x}");
    }
    let last = pc + page - size_of::<u32>() as u64;
    let elsewhere = [
        pc,
        pc - size_of::<u32>() as u64,
        pc + page,
        pc + 1,
        displaced_pc,
        0,
        last,
    ];
    for (start, stack) in elsewhere
        .into_iter()
        .map(|start| (start, in_window))
        .chain([
            (pc, RUN_WINDOW.start),
            (pc, RUN_WINDOW.end - 1),
            (pc, in_window | TAG),
            (pc, in_window | EVERY_TAG_BIT),
        ])
    {
        let mut frame = frame_at(start, 0, stack);
        let end = linux.run_instructions(&mut thread, &inside, Entry::Start, &mut frame);
        assert_eq!(
            end,
            RunEnd::Exit(pc + EXIT_AT as u64),
            "pc {start:#x}, stack pointer {stack:#x}"
        );
        assert_eq!(frame.registers.x[WINDOW_BASE], RUN_WINDOW.start);
    }
    for stack in [0, RUN_WINDOW.end, u64::MAX] {
        let mut frame = frame_at(displaced_pc, 0, stack);
        assert_eq!(
            linux.run_instructions(&mut thread, &displaced, Entry::Start, &mut frame),
            RunEnd::Exit(displaced_pc + EXIT_AT as u64),
            "displaced, stack pointer {stack:#x}"
        );
        assert_eq!(frame.registers.sp, stack);
    }
}

/// The instructions of the resume test: from x23 the first address, the exit's, a branch to it; then x0 plus one and
/// the branch again; then an undefined instruction.
#[cfg(target_arch = "aarch64")]
const RESUMED: [u32; 4] = [TO_EXIT[0], TO_EXIT[1], ADD_ONE, TO_EXIT[1]];
#[cfg(target_arch = "aarch64")]
const RESUME_SEARCH_START: usize = SEARCH_START * 23;

/// A resume goes on from where the thread's last run of the mapping ended at an exit or a stop, with the whole frame
/// that run left, x23 among its registers, whatever the frame holds now; a stop before it starts leaves it to go on
/// later. A resume with no such run, after one of another mapping or after a run that ended otherwise, is refused,
/// changing nothing.
#[cfg(target_arch = "aarch64")]
pub fn resumes_where_a_run_of_the_mapping_ended_with_the_frame_it_left(linux: impl LinuxProcess) {
    use wcontainers_linux_process::{RUN_STOP_SIGNAL, RunEnd};
    let page = rustix::param::page_size();
    let (pc, code) = code_of(&linux, RESUME_SEARCH_START, &RESUMED);
    let (other_at, other) = code_of(&linux, RESUME_SEARCH_START + CODE_PAGES * page, &TO_EXIT);
    let exit_at = pc + EXIT_AT as u64;
    let after = |instructions: usize| pc + (instructions * size_of::<u32>()) as u64;
    let mut thread = linux.prepare_run_thread().expect("the thread is prepared");
    let mut frame = frame_at(pc, 0, CODE_STACK);
    frame.words = [WORD; wcontainers_linux_process::RUN_FRAME_WORDS];
    let before = frame.clone();
    assert_eq!(
        linux.run_instructions(&mut thread, &code, Entry::Resume, &mut frame),
        RunEnd::Refused,
        "no run yet"
    );
    assert_eq!(frame, before);
    assert_eq!(
        linux.run_instructions(&mut thread, &code, Entry::Start, &mut frame),
        RunEnd::Exit(exit_at)
    );
    let first = frame.clone();
    assert_eq!(first.registers.x[EXIT_SCRATCH], exit_at);
    assert_eq!(first.registers.x[LINK], after(2));
    assert_eq!(
        linux.run_instructions(&mut thread, &other, Entry::Resume, &mut frame),
        RunEnd::Refused,
        "another mapping"
    );
    // Nothing the frame holds now is read: every register and word is another's.
    frame.registers = wcontainers_linux_process::Arm64Registers::default();
    frame.words = [u64::MIN; wcontainers_linux_process::RUN_FRAME_WORDS];
    linux
        .tgkill(own_process(), own_thread(), RUN_STOP_SIGNAL)
        .expect("this thread is signalled");
    assert_eq!(
        linux.run_instructions(&mut thread, &code, Entry::Resume, &mut frame),
        RunEnd::NotEntered
    );
    assert_eq!(
        frame.registers, first.registers,
        "as the resume would start"
    );
    assert_eq!(
        linux.run_instructions(&mut thread, &code, Entry::Resume, &mut frame),
        RunEnd::Exit(exit_at)
    );
    let mut wanted = first.registers;
    wanted.x[0] = first.registers.x[0].wrapping_add(1);
    wanted.x[LINK] = after(RESUMED.len());
    wanted.pc = wanted.x[LINK];
    assert_eq!(frame.registers, wanted);
    assert_eq!(frame.words, first.words);
    let end = linux.run_instructions(&mut thread, &code, Entry::Resume, &mut frame);
    assert_eq!(
        (end, frame.registers.pc),
        (RunEnd::Raised(Signal::ILL), after(RESUMED.len()))
    );
    let raised = frame.clone();
    assert_eq!(
        linux.run_instructions(&mut thread, &code, Entry::Resume, &mut frame),
        RunEnd::Refused,
        "after a run that raised a signal"
    );
    assert_eq!(frame, raised);
    // After a run of the other mapping, only it goes on.
    assert_eq!(
        linux.run_instructions(&mut thread, &other, Entry::Start, &mut frame),
        RunEnd::Exit(other_at + EXIT_AT as u64)
    );
    assert_eq!(
        linux.run_instructions(&mut thread, &code, Entry::Resume, &mut frame),
        RunEnd::Refused,
        "the last run was of another mapping"
    );
    let end = linux.run_instructions(&mut thread, &other, Entry::Resume, &mut frame);
    assert_eq!(
        (end, frame.registers.pc),
        (
            RunEnd::Raised(Signal::ILL),
            other_at + (TO_EXIT.len() * size_of::<u32>()) as u64
        )
    );
}

#[cfg(target_arch = "aarch64")]
const REMAPPED_SEARCH_START: usize = SEARCH_START * 25;
#[cfg(target_arch = "aarch64")]
const FAULTED_SEARCH_START: usize = SEARCH_START * 27;
/// Eight instructions that do nothing (`nop`), then the branch to the exit.
#[cfg(target_arch = "aarch64")]
const NOTHING_THEN_EXIT: [u32; 10] = [
    NOTHING, NOTHING, NOTHING, NOTHING, NOTHING, NOTHING, NOTHING, NOTHING, TO_EXIT[0], TO_EXIT[1],
];
#[cfg(target_arch = "aarch64")]
const NOTHING: u32 = 0xd503_201f;
/// A window that holds none of [`CODE_STACK`].
#[cfg(target_arch = "aarch64")]
const OTHER_WINDOW: core::ops::Range<u64> = 0x40_0000..0x80_0000;

/// A resume goes on only in the mapping whose run stopped: not in another mapped at the same address after that one
/// was dropped, which is refused, changing nothing, as a start with that stack pointer is.
#[cfg(target_arch = "aarch64")]
pub fn refuses_a_resume_in_another_mapping_at_the_same_address(linux: impl LinuxProcess) {
    use wcontainers_linux_process::RunEnd;
    let (pc, first) = code_of(&linux, REMAPPED_SEARCH_START, &NOTHING_THEN_EXIT);
    let mut thread = linux.prepare_run_thread().expect("the thread is prepared");
    let mut frame = frame_at(pc, 0, CODE_STACK);
    assert_eq!(
        linux.run_instructions(&mut thread, &first, Entry::Start, &mut frame),
        RunEnd::Exit(pc + EXIT_AT as u64)
    );
    drop(first);
    let (again_at, other) = mapped_in(&linux, pc as usize, &[], OTHER_WINDOW, false);
    assert_eq!(again_at, pc, "the other mapping is at the same address");
    let mut fresh = frame_at(pc, 0, CODE_STACK);
    let before = fresh.clone();
    assert_eq!(
        linux.run_instructions(&mut thread, &other, Entry::Start, &mut fresh),
        RunEnd::Refused,
        "a start with this stack pointer"
    );
    assert_eq!(
        linux.run_instructions(&mut thread, &other, Entry::Resume, &mut fresh),
        RunEnd::Refused,
        "a resume of a mapping that never ran"
    );
    assert_eq!(fresh, before);
}

/// A resume after a run that faulted is refused, changing nothing: the run went on from an exit, then faulted.
#[cfg(target_arch = "aarch64")]
pub fn refuses_a_resume_after_a_fault(linux: impl LinuxProcess) {
    use wcontainers_linux_process::RunEnd;
    let page = rustix::param::page_size();
    let (unmapped, held) = fixed_pages(&linux, FAULTED_SEARCH_START, 1);
    drop(held);
    let unmapped = unmapped as u64;
    let (pc, code) = code_of(
        &linux,
        FAULTED_SEARCH_START + CODE_PAGES * page,
        &[TO_EXIT[0], TO_EXIT[1], LOAD_THROUGH_X1],
    );
    let mut thread = linux.prepare_run_thread().expect("the thread is prepared");
    let mut frame = frame_at(pc, unmapped, CODE_STACK);
    assert_eq!(
        linux.run_instructions(&mut thread, &code, Entry::Start, &mut frame),
        RunEnd::Exit(pc + EXIT_AT as u64)
    );
    assert_eq!(
        linux.run_instructions(&mut thread, &code, Entry::Resume, &mut frame),
        RunEnd::Fault {
            address: unmapped,
            write: false,
            alignment: false,
        }
    );
    let faulted = frame.clone();
    assert_eq!(
        linux.run_instructions(&mut thread, &code, Entry::Resume, &mut frame),
        RunEnd::Refused,
        "after a run that faulted"
    );
    assert_eq!(frame, faulted);
}

#[cfg(target_arch = "aarch64")]
const REFUSED_START_SEARCH_START: usize = SEARCH_START * 29;
#[cfg(target_arch = "aarch64")]
const LAST_RAN_SEARCH_START: usize = SEARCH_START * 31;

/// A start that is refused runs nothing, so a resume after it goes on where the thread's last run that ran, an exit,
/// ended: at the instruction after the branch to the exit, an undefined one, with the registers the exit left.
#[cfg(target_arch = "aarch64")]
pub fn a_resume_after_a_refused_start_goes_on_from_the_last_run_that_ran(linux: impl LinuxProcess) {
    use wcontainers_linux_process::RunEnd;
    let page = rustix::param::page_size() as u64;
    let (pc, code) = mapped_in(
        &linux,
        REFUSED_START_SEARCH_START,
        &TO_EXIT,
        RUN_WINDOW,
        false,
    );
    let mut thread = linux.prepare_run_thread().expect("the thread is prepared");
    let mut frame = frame_at(pc, 0, RUN_WINDOW.start + page);
    assert_eq!(
        linux.run_instructions(&mut thread, &code, Entry::Start, &mut frame),
        RunEnd::Exit(pc + EXIT_AT as u64)
    );
    let exited = frame.registers;
    let mut refused = frame_at(pc, 0, RUN_WINDOW.end);
    refused.registers.x[0] = !exited.x[0];
    assert_eq!(
        linux.run_instructions(&mut thread, &code, Entry::Start, &mut refused),
        RunEnd::Refused,
        "a start with its stack pointer outside the window"
    );
    let end = linux.run_instructions(&mut thread, &code, Entry::Resume, &mut refused);
    assert_eq!(
        (end, refused.registers.pc, refused.registers.x[0]),
        (
            RunEnd::Raised(Signal::ILL),
            pc + (TO_EXIT.len() * size_of::<u32>()) as u64,
            exited.x[0]
        )
    );
}

/// Runs the instructions again while a stop that came before keeps them from starting, and returns how the run ended.
#[cfg(target_arch = "aarch64")]
fn run_past_early_stops<L: LinuxProcess>(
    linux: &L,
    thread: &mut L::RunThread,
    instructions: &L::InstructionMapping,
    entry: Entry,
    frame: &mut wcontainers_linux_process::RunFrame,
) -> wcontainers_linux_process::RunEnd {
    loop {
        match linux.run_instructions(thread, instructions, entry, frame) {
            wcontainers_linux_process::RunEnd::NotEntered => {}
            end => break end,
        }
    }
}

/// A resume goes on only from the thread's last run that ran: after a stop in one mapping and then an exit in another,
/// both mapped all along, a resume of the first is refused, changing nothing, and one of the second goes on from its
/// exit, at the undefined instruction after its branch to the exit.
#[cfg(target_arch = "aarch64")]
pub fn refuses_a_resume_of_a_mapping_after_another_one_ran<L: LinuxProcess + Sync>(linux: L)
where
    L::InstructionMapping: Sync,
{
    use wcontainers_linux_process::{RUN_STOP_SIGNAL, RunEnd};
    let page = rustix::param::page_size();
    let (looping_at, looping) = code_of(&linux, LAST_RAN_SEARCH_START, &[BRANCH_TO_ITSELF]);
    let (exiting_at, exiting) =
        code_of(&linux, LAST_RAN_SEARCH_START + CODE_PAGES * page, &TO_EXIT);
    let stopped = AtomicBool::new(false);
    let quiet = AtomicBool::new(false);
    let (tid_sender, tid) = std::sync::mpsc::channel();
    let ends = std::thread::scope(|scope| {
        let linux = &linux;
        let (stopped, quiet) = (&stopped, &quiet);
        let (looping, exiting) = (&looping, &exiting);
        let runner = scope.spawn(move || {
            let mut thread = linux.prepare_run_thread().expect("the thread is prepared");
            tid_sender.send(own_thread()).expect("the test waits");
            let mut frame = frame_at(looping_at, 0, CODE_STACK);
            let first = run_past_early_stops(linux, &mut thread, looping, Entry::Start, &mut frame);
            stopped.store(true, Ordering::Release);
            while !quiet.load(Ordering::Acquire) {
                std::thread::sleep(BETWEEN_STOPS);
            }
            let mut frame = frame_at(exiting_at, 0, CODE_STACK);
            let second =
                run_past_early_stops(linux, &mut thread, exiting, Entry::Start, &mut frame);
            let exited = frame.clone();
            let third = linux.run_instructions(&mut thread, looping, Entry::Resume, &mut frame);
            let unchanged = frame == exited;
            let fourth =
                run_past_early_stops(linux, &mut thread, exiting, Entry::Resume, &mut frame);
            (first, second, third, unchanged, fourth, frame.registers.pc)
        });
        let thread = tid.recv().expect("the runner's thread");
        while !stopped.load(Ordering::Acquire) {
            linux
                .tgkill(own_process(), thread, RUN_STOP_SIGNAL)
                .expect("the runner is signalled");
            std::thread::sleep(BETWEEN_STOPS);
        }
        quiet.store(true, Ordering::Release);
        runner.join().expect("the runner ends")
    });
    assert_eq!(
        ends,
        (
            RunEnd::Stopped,
            RunEnd::Exit(exiting_at + EXIT_AT as u64),
            RunEnd::Refused,
            true,
            RunEnd::Raised(Signal::ILL),
            exiting_at + (TO_EXIT.len() * size_of::<u32>()) as u64
        )
    );
}

/// `instructions` mapped displaced at the first of `CODE_PAGES` free pages at or above `from`, their exit at
/// [`EXIT_AT`].
#[cfg(target_arch = "aarch64")]
fn code_of<L: LinuxProcess>(
    linux: &L,
    from: usize,
    instructions: &[u32],
) -> (u64, L::InstructionMapping) {
    mapped_in(linux, from, instructions, NO_WINDOW, true)
}

/// `instructions` at the first of `CODE_PAGES` free pages at or above `from`, made for `window`, their exit at
/// [`EXIT_AT`].
#[cfg(target_arch = "aarch64")]
fn mapped_in<L: LinuxProcess>(
    linux: &L,
    from: usize,
    instructions: &[u32],
    window: core::ops::Range<u64>,
    displaced: bool,
) -> (u64, L::InstructionMapping) {
    let page = rustix::param::page_size();
    let (address, held) = fixed_pages(linux, from, CODE_PAGES);
    drop(held);
    let mut code = vec![0_u8; page];
    for (at, word) in (0..).step_by(size_of::<u32>()).zip(instructions) {
        code[at..at + size_of::<u32>()].copy_from_slice(&word.to_le_bytes());
    }
    code[EXIT_AT..EXIT_AT + EXIT_BYTES].copy_from_slice(&linux.exit_instructions());
    let mapping = linux
        .map_instructions(address, &code, window, displaced)
        .expect("the instructions are mapped");
    (address as u64, mapping)
}

/// A frame whose code starts at `pc`, each general register its own value but `ADDRESS_FROM`, which holds `address`.
#[cfg(target_arch = "aarch64")]
fn frame_at(pc: u64, address: u64, sp: u64) -> wcontainers_linux_process::RunFrame {
    let mut frame = wcontainers_linux_process::RunFrame::default();
    for (r, value) in frame.registers.x.iter_mut().enumerate() {
        *value = WORD.rotate_left(r as u32);
    }
    frame.registers.x[ADDRESS_FROM] = address;
    frame.registers.sp = sp;
    frame.registers.pc = pc;
    frame
}

/// Ends a run at an access that faults, whether for its page or its alignment, and at an instruction that raises a
/// signal: the frame holds the registers at the instruction, and the thread goes on as before.
#[cfg(target_arch = "aarch64")]
pub fn ends_a_run_at_a_fault_of_its_instructions(linux: impl LinuxProcess) {
    use wcontainers_linux_process::RunEnd;
    let page = rustix::param::page_size();
    let (unmapped, held) = fixed_pages(&linux, FAULT_SEARCH_START, 1);
    drop(held);
    let unmapped = unmapped as u64 + (page / 2) as u64;
    let misaligned = CODE_STACK + 1;
    let fault = |address, write, alignment| RunEnd::Fault {
        address,
        write,
        alignment,
    };
    // Each instruction, the address in x1, the stack pointer, how the run ends, and whether it ends at the target of
    // a branch to x1 rather than at the instruction.
    let cases = [
        (
            LOAD_THROUGH_X1,
            unmapped,
            CODE_STACK,
            fault(unmapped, false, false),
            false,
        ),
        (
            STORE_THROUGH_X1,
            unmapped,
            CODE_STACK,
            fault(unmapped, true, false),
            false,
        ),
        (
            LOAD_THROUGH_SP,
            unmapped,
            misaligned,
            fault(misaligned, false, true),
            false,
        ),
        (
            UNDEFINED,
            unmapped,
            CODE_STACK,
            RunEnd::Raised(Signal::ILL),
            false,
        ),
        (
            BREAKPOINT,
            unmapped,
            CODE_STACK,
            RunEnd::Raised(Signal::TRAP),
            false,
        ),
        (
            BRANCH_TO_X1,
            0,
            CODE_STACK,
            RunEnd::Raised(Signal::ILL),
            true,
        ),
    ];
    let mut thread = linux.prepare_run_thread().expect("the thread is prepared");
    for (k, (instruction, address, stack, wanted, branches)) in cases.into_iter().enumerate() {
        let from = FAULT_SEARCH_START + (k + 1) * CODE_PAGES * page;
        let (pc, code) = code_of(&linux, from, &[instruction, TO_EXIT[0], TO_EXIT[1]]);
        // A branch to a misaligned address in the code faults at that address.
        let (address, wanted, ends_at) = if branches {
            let target = pc + 1;
            (target, fault(target, false, true), target)
        } else {
            (address, wanted, pc)
        };
        let mut frame = frame_at(pc, address, stack);
        let before = frame.registers;
        THREAD_OWN.set(WORD);
        let end = linux.run_instructions(&mut thread, &code, Entry::Start, &mut frame);
        assert_eq!(end, wanted, "the instruction {instruction:#010x}");
        let mut at_fault = before;
        at_fault.x[EXIT_SCRATCH] = pc;
        at_fault.x[FRAME] = core::ptr::from_ref(&frame) as u64;
        at_fault.x[WINDOW_BASE] = NO_WINDOW.start;
        assert_eq!(frame.registers.x, at_fault.x);
        assert_eq!(frame.registers.pc, ends_at);
        assert_eq!(frame.registers.sp, stack);
        assert_eq!(THREAD_OWN.get(), WORD, "the thread's own thread-local");
    }
}

/// Stops running instructions with the stop signal from another thread, and takes the signal on the thread's own signal stack,
/// never at their stack pointer, whether that points into this process's memory or at nothing.
#[cfg(target_arch = "aarch64")]
pub fn stops_a_run_on_its_signal_stack_whatever_its_stack_pointer<L: LinuxProcess + Sync>(linux: L)
where
    L::InstructionMapping: Sync,
{
    use wcontainers_linux_process::{RUN_STOP_SIGNAL, RunEnd};
    let page = rustix::param::page_size();
    let hostile = vec![WORD; HOSTILE_STACK_WORDS];
    let into_this_process = hostile.as_ptr() as u64 + (hostile.len() * size_of::<u64>()) as u64;
    let (nothing, held) = fixed_pages(&linux, STOP_SEARCH_START, 1);
    drop(held);
    let (pc, code) = code_of(&linux, STOP_SEARCH_START + page, &[BRANCH_TO_ITSELF]);
    for stack in [into_this_process, nothing as u64 + page as u64, 0] {
        let ran = AtomicBool::new(false);
        let (tid_sender, tid) = std::sync::mpsc::channel();
        let end = std::thread::scope(|scope| {
            let linux = &linux;
            let ran = &ran;
            let code = &code;
            let runner = scope.spawn(move || {
                let mut thread = linux.prepare_run_thread().expect("the thread is prepared");
                tid_sender.send(own_thread()).expect("the test waits");
                THREAD_OWN.set(WORD);
                let mut frame = frame_at(pc, 0, stack);
                let end = loop {
                    match linux.run_instructions(&mut thread, code, Entry::Start, &mut frame) {
                        RunEnd::NotEntered => {}
                        end => break end,
                    }
                };
                ran.store(true, Ordering::Release);
                (
                    end,
                    frame.registers.pc,
                    frame.registers.sp,
                    THREAD_OWN.get(),
                )
            });
            let thread = tid.recv().expect("the runner's thread");
            while !ran.load(Ordering::Acquire) {
                linux
                    .tgkill(own_process(), thread, RUN_STOP_SIGNAL)
                    .expect("the runner is signalled");
                std::thread::sleep(BETWEEN_STOPS);
            }
            runner.join().expect("the runner ends")
        });
        assert_eq!(
            end,
            (RunEnd::Stopped, pc, stack, WORD),
            "the stack {stack:#x}"
        );
        assert!(
            hostile.iter().all(|word| *word == WORD),
            "no signal frame written at the instructions' stack pointer"
        );
    }
}

/// A stop that reaches a prepared thread before its run ends the run before its instructions start, the frame as they
/// would start; the next run goes on as usual.
#[cfg(target_arch = "aarch64")]
pub fn ends_a_run_before_its_instructions_at_a_stop_that_came_before(linux: impl LinuxProcess) {
    use wcontainers_linux_process::{RUN_STOP_SIGNAL, RunEnd};
    let (pc, code) = code_of(&linux, EARLY_STOP_SEARCH_START, &TO_EXIT);
    let mut thread = linux.prepare_run_thread().expect("the thread is prepared");
    linux
        .tgkill(own_process(), own_thread(), RUN_STOP_SIGNAL)
        .expect("this thread is signalled");
    let mut frame = frame_at(pc, 0, CODE_STACK);
    let mut before = frame.registers;
    before.x[WINDOW_BASE] = NO_WINDOW.start;
    assert_eq!(
        linux.run_instructions(&mut thread, &code, Entry::Start, &mut frame),
        RunEnd::NotEntered
    );
    assert_eq!(frame.registers, before);
    assert_eq!(
        linux.run_instructions(&mut thread, &code, Entry::Start, &mut frame),
        RunEnd::Exit(pc + EXIT_AT as u64)
    );
}

/// Runs of a short piece one after another while another thread sends the stop signal as fast as it can.
#[cfg(target_arch = "aarch64")]
const STOPPED_RUNS: usize = 20_000;
/// The exits of each run of the stop storm's piece, each resumed but the last: the piece sets x23 to its exit's
/// address, then branches to it this many times.
#[cfg(target_arch = "aarch64")]
const STORM_EXITS: usize = 16;
/// The stops the runs go on until, unless that takes longer than the longest storm.
#[cfg(target_arch = "aarch64")]
const STOPS_WANTED: usize = 2_000;
#[cfg(target_arch = "aarch64")]
const STORM_LONGEST: std::time::Duration = std::time::Duration::from_secs(30);
/// The pauses between stops, in spins: a linear congruential sequence (Numerical Recipes' multiplier) below a bound.
#[cfg(target_arch = "aarch64")]
const PAUSE_MULTIPLIER: u32 = 1_664_525;
#[cfg(target_arch = "aarch64")]
const LONGEST_PAUSE: u32 = 20_000;
#[cfg(target_arch = "aarch64")]
const STOP_STORM_SEARCH_START: usize = SEARCH_START * 19;

/// Stops that land anywhere, in the run's own entry, resume and exit instructions too, end a run only at an
/// instruction of the mapping with the registers the instructions had there, or before it starts with the frame as it
/// would start; a run that stopped or exited is resumed, as often as it does; and the run's last exit leaves every
/// register as the instructions alone leave it, x23 too, which they set before the first stop and use after it.
#[cfg(target_arch = "aarch64")]
pub fn keeps_every_register_through_stops_that_land_anywhere<L: LinuxProcess + Sync>(linux: L)
where
    L::InstructionMapping: Sync,
{
    use wcontainers_linux_process::{RUN_STOP_SIGNAL, RunEnd};
    let piece: Vec<u32> = core::iter::once(TO_EXIT[0])
        .chain([TO_EXIT[1]; STORM_EXITS])
        .collect();
    let (pc, code) = code_of(&linux, STOP_STORM_SEARCH_START, &piece);
    let exit_at = pc + EXIT_AT as u64;
    let fresh = || {
        let mut frame = frame_at(pc, 0, CODE_STACK);
        frame.registers.nzcv = FLAGS;
        frame
    };
    let done = AtomicBool::new(false);
    let (tid_sender, tid) = std::sync::mpsc::channel();
    let (stops, refused) = std::thread::scope(|scope| {
        let linux = &linux;
        let code = &code;
        let done = &done;
        let runner = scope.spawn(move || {
            let mut thread = linux.prepare_run_thread().expect("the thread is prepared");
            tid_sender.send(own_thread()).expect("the test waits");
            let mut stops = 0_usize;
            let mut wrong = Vec::new();
            let started = std::time::Instant::now();
            let mut run = 0;
            while run < STOPPED_RUNS || (stops < STOPS_WANTED && started.elapsed() < STORM_LONGEST)
            {
                run += 1;
                let mut frame = fresh();
                let start = frame.registers;
                let mut entry = Entry::Start;
                let mut exits = 0;
                let end = loop {
                    match linux.run_instructions(&mut thread, code, entry, &mut frame) {
                        RunEnd::NotEntered => stops += 1,
                        RunEnd::Exit(at) if at == exit_at && exits + 1 < STORM_EXITS => {
                            exits += 1;
                            frame = fresh();
                            entry = Entry::Resume;
                        }
                        RunEnd::Stopped => {
                            stops += 1;
                            let at = frame.registers;
                            let inside =
                                (pc..pc + rustix::param::page_size() as u64).contains(&at.pc);
                            let kept = (0..wcontainers_linux_process::GENERAL_REGISTERS)
                                .filter(|&r| ![EXIT_SCRATCH, WINDOW_BASE, FRAME, LINK].contains(&r))
                                .all(|r| at.x[r] == start.x[r]);
                            if !inside || !kept || at.sp != start.sp || at.nzcv != start.nzcv {
                                wrong.push((run, RunEnd::Stopped, at.pc));
                            }
                            // Whatever the frame holds, the resume goes on from where the run stopped.
                            frame = fresh();
                            entry = Entry::Resume;
                        }
                        end => break end,
                    }
                };
                let mut wanted = start;
                wanted.x[EXIT_SCRATCH] = exit_at;
                wanted.x[WINDOW_BASE] = NO_WINDOW.start;
                wanted.x[FRAME] = core::ptr::from_ref(&frame) as u64;
                wanted.x[LINK] = pc + (piece.len() * size_of::<u32>()) as u64;
                wanted.pc = wanted.x[LINK];
                if end != RunEnd::Exit(exit_at) || frame.registers != wanted {
                    wrong.push((run, end, frame.registers.pc));
                }
            }
            done.store(true, Ordering::Release);
            (stops, wrong)
        });
        let thread = tid.recv().expect("the runner's thread");
        // The runner's thread may end between the last look and a stop, which is then refused. Between stops a pause
        // of a varying length, so that they land all over a run and the runner still finishes runs.
        let mut pause = 1_u32;
        while !done.load(Ordering::Acquire) {
            let _ = linux.tgkill(own_process(), thread, RUN_STOP_SIGNAL);
            pause = pause.wrapping_mul(PAUSE_MULTIPLIER).wrapping_add(1);
            for _ in 0..pause % LONGEST_PAUSE {
                std::hint::spin_loop();
            }
        }
        runner.join().expect("the runner ends")
    });
    eprintln!("stops taken: {stops}");
    assert_eq!(refused, [], "runs that ended wrong: (run, end, pc)");
    assert!(stops > 0, "no stop came");
}

/// The signals this thread blocks, read from `/proc/thread-self/status`.
#[cfg(target_arch = "aarch64")]
fn blocked() -> u64 {
    let status = std::fs::read_to_string("/proc/thread-self/status").expect("the thread's status");
    let line = status
        .lines()
        .find_map(|line| line.strip_prefix(BLOCKED_LINE))
        .expect("the blocked signals");
    u64::from_str_radix(line.trim(), HEXADECIMAL).expect("a hexadecimal mask")
}

/// Blocks every signal but a run's on the prepared thread alone, the two glibc keeps for itself among them; refuses a
/// second preparation; puts the mask back on drop.
#[cfg(target_arch = "aarch64")]
pub fn blocks_every_signal_but_a_run_s_on_the_prepared_thread(linux: impl LinuxProcess + Sync) {
    let before = blocked();
    let unblocked = UNBLOCKED
        .iter()
        .fold(0_u64, |kept, signal| kept | 1 << (signal.as_raw() - 1));
    // Another thread, started before the preparation, which a new thread's mask would be taken from.
    let (prepared_sender, prepared) = std::sync::mpsc::channel::<()>();
    let (other, thread) = std::thread::scope(|scope| {
        let other = scope.spawn(move || {
            prepared.recv().expect("the test prepares its thread");
            blocked()
        });
        let thread = linux.prepare_run_thread().expect("the thread is prepared");
        prepared_sender.send(()).expect("the other thread waits");
        (other.join().expect("the other thread ends"), thread)
    });
    assert_eq!(blocked(), !unblocked);
    assert_eq!(linux.prepare_run_thread().err(), Some(Errno::BUSY));
    assert_eq!(other, before, "another thread's mask");
    drop(thread);
    assert_eq!(blocked(), before);
    drop(
        linux
            .prepare_run_thread()
            .expect("prepared again after the drop"),
    );
}

/// Each new memory starts zeroed, and two are apart.
pub fn makes_each_shared_memory_apart_and_zeroed(linux: impl LinuxProcess) {
    let first = linux
        .create_shared_words("first", SHARED_BYTES)
        .expect("shared words");
    let second = linux
        .create_shared_words("second", SHARED_BYTES)
        .expect("shared words");
    linux.shared_words64(&first)[0].store(WORD, Ordering::Release);
    assert!(
        linux
            .shared_words64(&second)
            .iter()
            .all(|word| word.load(Ordering::Acquire) == 0)
    );
    assert!(linux.create_shared_words("empty", 0).is_err());
}

/// Reads the cache type, whose reserved bit is one.
#[cfg(target_arch = "aarch64")]
pub fn reads_the_cache_type(linux: impl LinuxProcess) {
    assert_eq!(linux.read_ctr_el0() & CTR_EL0_RES1, CTR_EL0_RES1);
}

/// Cleans and invalidates every line of a mapped buffer, leaving its bytes as they were.
#[cfg(target_arch = "aarch64")]
pub fn cleans_and_invalidates_the_lines_of_a_buffer(linux: impl LinuxProcess) {
    let held = vec![WORD; rustix::param::page_size() / size_of::<u64>()];
    let start = held.as_ptr() as usize;
    for address in (start..start + held.len() * size_of::<u64>()).step_by(size_of::<u64>()) {
        linux.dc_cvau(address);
        linux.ic_ivau(address);
    }
    assert!(held.iter().all(|word| *word == WORD));
}

/// Where the test of line operations on an unmapped address searches: apart from the others.
#[cfg(target_arch = "aarch64")]
const LINE_SEARCH_START: usize = SEARCH_START * 33;
/// The variable that makes a run of a test's binary do one line operation on an unmapped address and exit, and its two
/// values.
#[cfg(target_arch = "aarch64")]
const LINE_OPERATION: &str = "WCONTAINERS_LINUX_PROCESS_LINE_OPERATION";
#[cfg(target_arch = "aarch64")]
const DATA_LINE: &str = "data";
#[cfg(target_arch = "aarch64")]
const INSTRUCTION_LINE: &str = "instruction";

/// Cleaning a data line or invalidating an instruction line at an address the process does not map faults, as a load
/// there does: Linux ends the process with SIGSEGV. Each operation runs in a new run of the test's own binary, the
/// test named `test`, which exits normally only when the operation does not fault.
#[cfg(target_arch = "aarch64")]
pub fn a_line_operation_on_an_unmapped_address_faults(linux: impl LinuxProcess, test: &str) {
    if let Ok(operation) = std::env::var(LINE_OPERATION) {
        let (address, mapping) = fixed_pages(&linux, LINE_SEARCH_START, 1);
        drop(mapping);
        match operation.as_str() {
            DATA_LINE => linux.dc_cvau(address),
            INSTRUCTION_LINE => linux.ic_ivau(address),
            other => panic!("no line operation {other}"),
        }
        std::process::exit(0);
    }
    let binary = std::env::current_exe().expect("the test's own binary");
    for operation in [DATA_LINE, INSTRUCTION_LINE] {
        let status = Command::new(&binary)
            .args([test, "--exact", "--include-ignored", "--test-threads=1"])
            .env(LINE_OPERATION, operation)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("the test's own binary runs");
        assert_eq!(
            status.signal(),
            Some(NixSignal::SIGSEGV as i32),
            "{operation}"
        );
    }
}

/// The bytes of the longest predicate register.
///
/// One bit for each byte of the longest vector SVE allows, 2048 bits
/// ([Arm ARM, A1.3.2 and the ZCR_ELx LEN field](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/ZCR-EL1--SVE-Control-Register--EL1-)).
#[cfg(target_arch = "aarch64")]
const LONGEST_PREDICATE_BYTES: usize = 2048 / 8 / 8;

/// On a host with SVE, a system call leaves p0 and FFR zero, as Linux's arm64 ABI says.
///
/// Each is given whole, as long as the longest predicate register.
#[cfg(target_arch = "aarch64")]
pub fn finds_the_predicates_a_system_call_leaves(linux: impl LinuxProcess) {
    let found = linux.predicates_after_system_call();
    if std::arch::is_aarch64_feature_detected!("sve") {
        let found = found.expect("a host with SVE answers");
        assert_eq!(found.p0.len(), LONGEST_PREDICATE_BYTES);
        assert_eq!(found.ffr.len(), LONGEST_PREDICATE_BYTES);
        assert!(found.p0.iter().chain(&found.ffr).all(|byte| *byte == 0));
    } else {
        assert_eq!(found, None);
    }
}

/// How many runs the floats are kept through, and the step each changes by after a run, a power of two so that every
/// value made is exact.
#[cfg(target_arch = "aarch64")]
const KEPT_FLOAT_RUNS: u32 = 16;
#[cfg(target_arch = "aarch64")]
const FLOAT_STEP: f64 = 0.25;
/// `cmp x0, x0` ([Arm ARM, C6.2](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/CMP--shifted-register---Compare--shifted-register---an-alias-of-SUBS--shifted-register--)),
/// which sets Z and C.
#[cfg(target_arch = "aarch64")]
const COMPARE_ITSELF: u32 = 0xeb00_001f;
#[cfg(target_arch = "aarch64")]
const ZERO_AND_CARRY: u64 = 0x6000_0000;

/// The floats a thread keeps across a call (d8 to d15) are its own after each run, whatever the instructions held.
///
/// Twelve values carried around a loop that makes a run each time, more than the eight registers a call keeps
/// ([AAPCS64, 6.1.2](https://github.com/ARM-software/abi-aa/blob/main/aapcs64/aapcs64.rst)), so that an optimized
/// build keeps eight of them there rather than in memory. The instructions' `cmp` leaves NZCV, which the run gives
/// back.
#[cfg(target_arch = "aarch64")]
pub fn keeps_the_floats_a_call_keeps(linux: impl LinuxProcess) {
    use std::hint::black_box;
    use wcontainers_linux_process::{RunEnd, RunFrame};
    let (address, mapping) = code_of(
        &linux,
        KEPT_FLOATS_SEARCH_START,
        &[
            COMPARE_ITSELF,
            CODE_TO_EXIT[0],
            CODE_TO_EXIT[CODE_TO_EXIT.len() - 1],
        ],
    );
    let mut thread = linux.prepare_run_thread().expect("the thread is prepared");
    let step = black_box(FLOAT_STEP);
    let mut kept: [f64; 12] =
        core::array::from_fn(|index| black_box(FLOAT_STEP * (index + 1) as f64));
    for _ in 0..KEPT_FLOAT_RUNS {
        let mut frame = RunFrame::default();
        frame.registers.pc = address;
        frame.registers.v = [u128::MAX; wcontainers_linux_process::VECTOR_REGISTERS];
        assert_eq!(
            linux.run_instructions(&mut thread, &mapping, Entry::Start, &mut frame),
            RunEnd::Exit(address + EXIT_AT as u64)
        );
        assert_eq!(
            frame.registers.nzcv, ZERO_AND_CARRY,
            "the instructions' flags"
        );
        let [a, b, c, d, e, f, g, h, i, j, k, l] = kept;
        kept = [
            a + step,
            b - step,
            c * 2.0,
            d / 2.0,
            e.mul_add(1.0, step),
            f.max(f + step),
            g.min(g - step),
            step - h,
            i + step * 2.0,
            j - step * 2.0,
            k.mul_add(2.0, -k),
            l.abs() + step,
        ];
    }
    let runs = f64::from(KEPT_FLOAT_RUNS);
    let start = |index: usize| FLOAT_STEP * (index + 1) as f64;
    let wanted = [
        start(0) + FLOAT_STEP * runs,
        start(1) - FLOAT_STEP * runs,
        start(2) * 2_f64.powf(runs),
        start(3) / 2_f64.powf(runs),
        start(4) + FLOAT_STEP * runs,
        start(5) + FLOAT_STEP * runs,
        start(6) - FLOAT_STEP * runs,
        start(7),
        start(8) + 2.0 * FLOAT_STEP * runs,
        start(9) - 2.0 * FLOAT_STEP * runs,
        start(10),
        start(11) + FLOAT_STEP * runs,
    ];
    assert_eq!(kept.map(f64::to_bits), wanted.map(f64::to_bits));
}

/// How many stops are sent to a thread blocked in a read, and how long apart.
#[cfg(target_arch = "aarch64")]
const STOPS_TO_A_BLOCKED_READ: usize = 8;
#[cfg(target_arch = "aarch64")]
const BETWEEN_STOPS_TO_A_READ: std::time::Duration = std::time::Duration::from_millis(5);
/// The byte written for the blocked read.
#[cfg(target_arch = "aarch64")]
const READ_BYTE: u8 = 0x5a;

/// A stop that comes between runs lets a read the prepared thread is blocked in go on, as `SA_RESTART` does.
///
/// [signal(7)](https://man7.org/linux/man-pages/man7/signal.7.html), "Interruption of system calls and library
/// functions by signal handlers", lists a read of a pipe: it returns the byte written after the stops, never `EINTR`.
#[cfg(target_arch = "aarch64")]
pub fn a_stop_between_runs_lets_a_blocked_call_go_on<L: LinuxProcess + Sync>(linux: L) {
    let (reader, writer) = rustix::pipe::pipe().expect("a pipe");
    std::thread::scope(|scope| {
        let linux = &linux;
        let (prepared_sender, prepared) = std::sync::mpsc::channel();
        let blocked = scope.spawn(move || {
            let _thread = linux.prepare_run_thread().expect("the thread is prepared");
            prepared_sender
                .send(rustix::thread::gettid())
                .expect("the test waits");
            let mut byte = [0_u8];
            rustix::io::read(&reader, &mut byte).map(|count| (count, byte[0]))
        });
        let thread = prepared.recv().expect("the thread is prepared");
        for _ in 0..STOPS_TO_A_BLOCKED_READ {
            std::thread::sleep(BETWEEN_STOPS_TO_A_READ);
            linux
                .tgkill(
                    own_process(),
                    thread,
                    wcontainers_linux_process::RUN_STOP_SIGNAL,
                )
                .expect("the thread is stopped");
        }
        rustix::io::write(&writer, &[READ_BYTE]).expect("the byte is written");
        assert_eq!(blocked.join().expect("the thread ends"), Ok((1, READ_BYTE)));
    });
}

#[macro_export]
macro_rules! tests {
    ($value:expr) => {
        #[test]
        fn signals_one_thread_of_another_process() {
            $crate::signals_one_thread_of_another_process($value);
        }

        #[test]
        fn refuses_a_thread_of_another_process() {
            $crate::refuses_a_thread_of_another_process($value);
        }

        #[test]
        fn maps_a_fixed_page_and_unmaps_it_on_drop() {
            $crate::maps_a_fixed_page_and_unmaps_it_on_drop($value);
        }

        #[test]
        fn refuses_to_replace_a_mapping() {
            $crate::refuses_to_replace_a_mapping($value);
        }

        #[test]
        fn refuses_a_page_at_a_bad_address_or_length() {
            $crate::refuses_a_page_at_a_bad_address_or_length($value);
        }

        #[test]
        fn maps_a_file_within_a_fixed_mapping() {
            $crate::maps_a_file_within_a_fixed_mapping($value);
        }

        #[test]
        fn refuses_pages_outside_a_fixed_mapping_or_executable() {
            $crate::refuses_pages_outside_a_fixed_mapping_or_executable($value);
        }

        #[test]
        fn shares_words_through_a_file_that_cannot_shrink() {
            $crate::shares_words_through_a_file_that_cannot_shrink($value);
        }

        #[test]
        fn maps_instructions_no_one_can_write() {
            $crate::maps_instructions_no_one_can_write($value);
        }

        #[cfg(target_arch = "aarch64")]
        #[test]
        fn runs_instructions_until_an_exit_and_keeps_the_thread_s_own() {
            $crate::runs_instructions_until_an_exit_and_keeps_the_thread_s_own($value);
        }

        #[cfg(target_arch = "aarch64")]
        #[test]
        fn keeps_the_floats_a_call_keeps() {
            $crate::keeps_the_floats_a_call_keeps($value);
        }

        #[cfg(target_arch = "aarch64")]
        #[test]
        fn a_stop_between_runs_lets_a_blocked_call_go_on() {
            $crate::a_stop_between_runs_lets_a_blocked_call_go_on($value);
        }

        #[cfg(target_arch = "aarch64")]
        #[test]
        fn takes_every_register_in_and_gives_every_register_back() {
            $crate::takes_every_register_in_and_gives_every_register_back($value);
        }

        #[cfg(target_arch = "aarch64")]
        #[test]
        fn refuses_a_stack_outside_the_window_and_starts_at_the_first_instruction() {
            $crate::refuses_a_stack_outside_the_window_and_starts_at_the_first_instruction($value);
        }

        #[test]
        fn resumes_where_a_run_of_the_mapping_ended_with_the_frame_it_left() {
            $crate::resumes_where_a_run_of_the_mapping_ended_with_the_frame_it_left($value);
        }

        #[cfg(target_arch = "aarch64")]
        #[test]
        fn refuses_a_resume_in_another_mapping_at_the_same_address() {
            $crate::refuses_a_resume_in_another_mapping_at_the_same_address($value);
        }

        #[cfg(target_arch = "aarch64")]
        #[test]
        fn a_resume_after_a_refused_start_goes_on_from_the_last_run_that_ran() {
            $crate::a_resume_after_a_refused_start_goes_on_from_the_last_run_that_ran($value);
        }

        #[cfg(target_arch = "aarch64")]
        #[test]
        fn refuses_a_resume_of_a_mapping_after_another_one_ran() {
            $crate::refuses_a_resume_of_a_mapping_after_another_one_ran($value);
        }

        #[cfg(target_arch = "aarch64")]
        #[test]
        fn refuses_a_resume_after_a_fault() {
            $crate::refuses_a_resume_after_a_fault($value);
        }

        #[cfg(target_arch = "aarch64")]
        #[test]
        fn ends_a_run_at_a_fault_of_its_instructions() {
            $crate::ends_a_run_at_a_fault_of_its_instructions($value);
        }

        #[cfg(target_arch = "aarch64")]
        #[test]
        fn stops_a_run_on_its_signal_stack_whatever_its_stack_pointer() {
            $crate::stops_a_run_on_its_signal_stack_whatever_its_stack_pointer($value);
        }

        #[cfg(target_arch = "aarch64")]
        #[test]
        fn ends_a_run_before_its_instructions_at_a_stop_that_came_before() {
            $crate::ends_a_run_before_its_instructions_at_a_stop_that_came_before($value);
        }

        #[cfg(target_arch = "aarch64")]
        #[test]
        fn keeps_every_register_through_stops_that_land_anywhere() {
            $crate::keeps_every_register_through_stops_that_land_anywhere($value);
        }

        #[cfg(target_arch = "aarch64")]
        #[test]
        fn blocks_every_signal_but_a_run_s_on_the_prepared_thread() {
            $crate::blocks_every_signal_but_a_run_s_on_the_prepared_thread($value);
        }

        #[test]
        fn makes_each_shared_memory_apart_and_zeroed() {
            $crate::makes_each_shared_memory_apart_and_zeroed($value);
        }

        #[cfg(target_arch = "aarch64")]
        #[test]
        fn reads_the_cache_type() {
            $crate::reads_the_cache_type($value);
        }

        #[cfg(target_arch = "aarch64")]
        #[test]
        fn cleans_and_invalidates_the_lines_of_a_buffer() {
            $crate::cleans_and_invalidates_the_lines_of_a_buffer($value);
        }

        #[cfg(target_arch = "aarch64")]
        #[test]
        fn a_line_operation_on_an_unmapped_address_faults() {
            $crate::a_line_operation_on_an_unmapped_address_faults(
                $value,
                "a_line_operation_on_an_unmapped_address_faults",
            );
        }

        #[cfg(target_arch = "aarch64")]
        #[test]
        fn finds_the_predicates_a_system_call_leaves() {
            $crate::finds_the_predicates_a_system_call_leaves($value);
        }
    };
}
