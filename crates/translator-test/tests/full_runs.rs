//! What code translated at full look-ahead does as it runs, as the translator documents it, counted by the slow paths
//! it takes: what a call knows of the stack pointer after it, where a call returns, which pages a frame check tests,
//! the flags the runner gets on a way out, the progress count, and where a trap leaves the program counter.

use dynasmrt::aarch64::Aarch64Relocation;
use dynasmrt::{DynasmApi, DynasmLabelApi, VecAssembler, dynasm};
use std::ops::Range;
use wcontainers_abi::{Access, Exit, PAGE_SIZE, Permissions, RegisterBlock};
use wcontainers_arm64::Arm64;
use wcontainers_guest_cpu::{Guest, Personality};
use wcontainers_translator::contract::Reason;
use wcontainers_translator::{LookAhead, Optimise};
use wcontainers_translator_test::guest::GuestTest;
use wcontainers_translator_test::runner::{Machine, Pause, Paused, Stopped, Syscalls, fields};
use wcontainers_x86::X86_64;

type Ops = VecAssembler<Aarch64Relocation>;

/// Where the code is loaded, on one page.
const LOAD: u64 = 0x10000;
/// The guest memory.
const MEMORY_BYTES: u64 = 1 << 20;
/// The bytes of one instruction.
const INSTRUCTION_BYTES: u64 = size_of::<u32>() as u64;
/// Where the stack pointer starts: a page boundary, with pages to spare above and below.
const STACK: u64 = 0x40000;
/// Linux's `exit` on ARM64 (<https://github.com/torvalds/linux/blob/master/include/uapi/asm-generic/unistd.h>).
const EXIT: u32 = 93;

/// How a run is set up: what it is translated for, which ranges allow reading and writing, and whether the progress
/// count is kept.
struct Setup<'a> {
    look_ahead: LookAhead,
    optimise: Optimise,
    writable: &'a [Range<u64>],
    count: bool,
}

/// A setup at full look-ahead for speed with the pages of `writable` reading and writing, the count not kept.
fn full(writable: &[Range<u64>]) -> Setup<'_> {
    Setup {
        look_ahead: LookAhead::Full,
        optimise: Optimise::Speed,
        writable,
        count: false,
    }
}

/// Runs ARM64 code from its start with the stack pointer at [`STACK`], x4 given and every other register 0: how it
/// stopped, the registers then, and the machine for its counters.
fn run(code: &[u8], setup: &Setup<'_>, x4: u64) -> (Stopped, RegisterBlock, Machine<Arm64>) {
    let slots = (PAGE_SIZE / Arm64::ALIGN) as u32;
    let mut machine = Machine::<Arm64>::new(MEMORY_BYTES, LOAD, slots, Syscalls::StandIn);
    machine.optimise_for(setup.optimise);
    if setup.count {
        machine.keep_progress_count();
    }
    machine.set_permissions(
        LOAD..LOAD + PAGE_SIZE,
        Permissions::READ | Permissions::EXECUTE,
    );
    for range in setup.writable {
        machine.set_permissions(range.clone(), Permissions::READ | Permissions::WRITE);
    }
    machine.load(
        code,
        0..code.len() as u64,
        (LOAD, None),
        &[0],
        setup.look_ahead,
    );
    let mut x = [0; 31];
    x[4] = x4;
    machine.set_registers(&RegisterBlock {
        x,
        pc: LOAD,
        sp: STACK,
        ..RegisterBlock::ZERO
    });
    let (stopped, registers) = machine.run();
    (stopped, registers, machine)
}

/// The page at `page` pages from the stack pointer's start (negative below it).
fn page(page: i64) -> Range<u64> {
    pages(page, page)
}

/// The pages from `first` to `last` pages from the stack pointer's start (negative below it).
fn pages(first: i64, last: i64) -> Range<u64> {
    let at = |page: i64| STACK.wrapping_add_signed(page * PAGE_SIZE as i64);
    at(first)..at(last) + PAGE_SIZE
}

/// Exit with status 0.
fn exit(ops: &mut Ops) {
    dynasm!(ops ; .arch aarch64 ; movz x0, #0 ; movz x8, #EXIT ; svc #0);
}

/// `before`, then a call of a function that moves the stack pointer up by 16 (when `moves`) and returns, then an exit.
fn call_after(before: impl FnOnce(&mut Ops), moves: bool) -> Vec<u8> {
    let mut ops = Ops::new(0);
    let callee = ops.new_dynamic_label();
    before(&mut ops);
    dynasm!(ops ; .arch aarch64 ; bl =>callee);
    exit(&mut ops);
    dynasm!(ops ; .arch aarch64 ; =>callee);
    if moves {
        dynasm!(ops ; .arch aarch64 ; add sp, sp, #16);
    }
    dynasm!(ops ; .arch aarch64 ; ret);
    ops.finalize().expect("labels resolve")
}

/// What is known of the stack pointer before a call, that it is a multiple of 16 or that a frame below it allows
/// access, holds after it only if the callee gave it back unchanged: when the callee moved it, its caller carries on
/// from code that checks every access, which leaves once; with nothing known, or the stack pointer given back, it
/// carries on in place.
#[test]
fn what_a_call_knows_of_the_stack_pointer_holds_only_while_the_callee_keeps_it() {
    let stack = pages(-2, 1);
    let cases: [(&str, Vec<u8>, u64); 6] = [
        (
            "aligned by an access through it",
            call_after(|ops| dynasm!(ops ; .arch aarch64 ; str x0, [sp]), true),
            1,
        ),
        (
            "aligned, then moved up by 16",
            call_after(
                |ops| dynasm!(ops ; .arch aarch64 ; str x0, [sp] ; add sp, sp, #16),
                true,
            ),
            1,
        ),
        (
            "a frame below it",
            call_after(|ops| dynasm!(ops ; .arch aarch64 ; sub sp, sp, #16), true),
            1,
        ),
        ("nothing known", call_after(|_| {}, true), 0),
        (
            "aligned, given back unchanged",
            call_after(|ops| dynasm!(ops ; .arch aarch64 ; str x0, [sp]), false),
            0,
        ),
        (
            "nothing known, given back unchanged",
            call_after(|_| {}, false),
            0,
        ),
    ];
    for (case, code, expected) in cases {
        let (stopped, _, machine) = run(&code, &full(std::slice::from_ref(&stack)), 0);
        assert_eq!(
            (stopped, machine.count(Reason::LeftToAddress)),
            (Stopped::Finished(0), expected),
            "{case}: the stop and the times it left to code that checks every access"
        );
    }
}

/// A call returns where its caller expects it to, also when the caller reads the flags after it, with the flags the
/// callee left: the return goes straight back, never by the bottom loop.
#[test]
fn a_call_returns_where_its_caller_expects() {
    let plain = {
        let mut ops = Ops::new(0);
        let callee = ops.new_dynamic_label();
        dynasm!(ops ; .arch aarch64 ; bl =>callee ; movz x0, #3 ; movz x8, #EXIT ; svc #0 ; =>callee ; ret);
        ops.finalize().expect("labels resolve")
    };
    let flags_after = {
        let mut ops = Ops::new(0);
        let (callee, equal) = (ops.new_dynamic_label(), ops.new_dynamic_label());
        dynasm!(ops ; .arch aarch64
            ; cmp x0, #0
            ; bl =>callee
            ; b.eq =>equal
            ; movz x0, #1
            ; movz x8, #EXIT
            ; svc #0
            ; =>equal
            ; movz x0, #2
            ; movz x8, #EXIT
            ; svc #0
            ; =>callee
            ; ret
        );
        ops.finalize().expect("labels resolve")
    };
    // The callee sets the flags (x4 is 0), which the caller reads after it.
    let flags_from_the_callee = {
        let mut ops = Ops::new(0);
        let (callee, equal) = (ops.new_dynamic_label(), ops.new_dynamic_label());
        dynasm!(ops ; .arch aarch64
            ; cmp x0, #1
            ; bl =>callee
            ; b.eq =>equal
            ; movz x0, #1
            ; movz x8, #EXIT
            ; svc #0
            ; =>equal
            ; movz x0, #4
            ; movz x8, #EXIT
            ; svc #0
            ; =>callee
            ; cmp x4, #0
            ; ret
        );
        ops.finalize().expect("labels resolve")
    };
    for (case, code, status) in [
        ("plain", plain, 3),
        ("flags read after", flags_after, 2),
        ("flags the callee set read after", flags_from_the_callee, 4),
    ] {
        let (stopped, _, machine) = run(&code, &full(&[]), 0);
        assert_eq!(
            (stopped, machine.count(Reason::ContinuedAfterStackLoss)),
            (Stopped::Finished(status), 0),
            "{case}: the stop and the times a return went by the bottom loop"
        );
    }
}

/// ARM64 code from ops.
fn assembled(emit: impl FnOnce(&mut Ops)) -> Vec<u8> {
    let mut ops = Ops::new(0);
    emit(&mut ops);
    exit(&mut ops);
    ops.finalize().expect("labels resolve")
}

/// A frame check tests the pages of exactly the frame's bytes: a page of the frame that allows nothing fails it,
/// which leaves to code that checks every access, so an access there faults exactly, whichever page of the frame
/// it is; a page past the frame's top fails nothing.
#[test]
fn a_frame_check_tests_every_page_of_the_frame_and_no_more() {
    let below_two = [pages(-4, -2)];
    let below_one = [pages(-3, -1)];
    // Two pages: a store into the upper one, which allows nothing.
    let two_pages = assembled(|ops| {
        dynasm!(ops ; .arch aarch64
            ; sub sp, sp, #2, lsl #12
            ; str x0, [sp, #4096]
            ; add sp, sp, #2, lsl #12
        )
    });
    // Sixteen bytes on a page that allows nothing, with the page of the stack pointer allowed.
    let sixteen = assembled(
        |ops| dynasm!(ops ; .arch aarch64 ; sub sp, sp, #16 ; str x0, [sp] ; add sp, sp, #16),
    );
    let sixteen_allowed_above = [pages(-3, -2), page(0)];
    // A page and 16 bytes, in two moves, all allowed, the page past the frame's top not.
    let a_page_and_sixteen = assembled(|ops| {
        dynasm!(ops ; .arch aarch64
            ; sub sp, sp, #1, lsl #12
            ; sub sp, sp, #16
            ; str x0, [sp]
            ; add sp, sp, #16
            ; add sp, sp, #1, lsl #12
        )
    });
    // Sixteen bytes on a page that allows nothing, and no access there.
    let untouched =
        assembled(|ops| dynasm!(ops ; .arch aarch64 ; sub sp, sp, #16 ; add sp, sp, #16));
    let fault = |address| {
        Stopped::Exit(Exit::MemoryFault {
            address,
            access: Access::Write,
        })
    };
    let cases: [(&str, Vec<u8>, &[Range<u64>], (Stopped, u64)); 4] = [
        (
            "a store into the upper of two pages",
            two_pages,
            &below_two,
            (fault(STACK - PAGE_SIZE), 1),
        ),
        (
            "a store sixteen bytes down",
            sixteen,
            &sixteen_allowed_above,
            (fault(STACK - 16), 1),
        ),
        (
            "a page and sixteen bytes",
            a_page_and_sixteen,
            &below_one,
            (Stopped::Finished(0), 0),
        ),
        (
            "sixteen bytes untouched",
            untouched,
            &below_two,
            (Stopped::Finished(0), 1),
        ),
    ];
    for (case, code, writable, expected) in cases {
        let (stopped, _, machine) = run(&code, &full(writable), 0);
        assert_eq!(
            (stopped, machine.count(Reason::LeftToAddress)),
            expected,
            "{case}: the stop and the times it left to code that checks every access"
        );
    }
}

/// `sub rsp, imm32` (<https://www.felixcloutier.com/x86/sub>) with the bytes given.
fn stack_down_x86_64(bytes: u32) -> Vec<u8> {
    [&[0x48, 0x81, 0xEC][..], &bytes.to_le_bytes()].concat()
}

/// `add rsp, imm32` (<https://www.felixcloutier.com/x86/add>) with the bytes given.
fn stack_up_x86_64(bytes: u32) -> Vec<u8> {
    [&[0x48, 0x81, 0xC4][..], &bytes.to_le_bytes()].concat()
}

/// `mov [rsp-128], rax` (<https://www.felixcloutier.com/x86/mov>): the lowest word of x86-64's red zone.
const STORE_RAX_AT_THE_RED_ZONE_BOTTOM: [u8; 5] = [0x48, 0x89, 0x44, 0x24, 0x80];
/// `ret` (<https://www.felixcloutier.com/x86/ret>).
const RETURN_X86_64: [u8; 1] = [0xC3];
/// x86-64's red zone below the stack pointer, which a frame check covers too.
const RED_ZONE_X86_64: u64 = 128;
/// The return address a call leaves at the stack pointer, which a frame check covers when nothing is known.
const RETURN_ADDRESS_X86_64: u64 = 8;

/// Runs x86-64 code from its start with the stack pointer at `sp` and the pages of `writable` reading and writing:
/// how it stopped, and the times it left to code that checks every access.
fn run_x86_64(code: &[u8], writable: &[Range<u64>], sp: u64) -> (Stopped, u64) {
    let slots = (PAGE_SIZE / X86_64::ALIGN) as u32;
    let mut machine = Machine::<X86_64>::new(MEMORY_BYTES, LOAD, slots, Syscalls::StandIn);
    machine.set_permissions(
        LOAD..LOAD + PAGE_SIZE,
        Permissions::READ | Permissions::EXECUTE,
    );
    for range in writable {
        machine.set_permissions(range.clone(), Permissions::READ | Permissions::WRITE);
    }
    machine.load(
        code,
        0..code.len() as u64,
        (LOAD, None),
        &[0],
        LookAhead::Full,
    );
    machine.set_registers(&X86_64::initial_block(LOAD, sp));
    let (stopped, _) = machine.run();
    (stopped, machine.count(Reason::LeftToAddress))
}

/// An x86-64 frame check with nothing known tests the pages of exactly its bytes, from the red zone's bottom below the
/// move down to the end of the return address above: its lowest byte alone, or its highest byte alone, on a page that
/// allows nothing fails it, which leaves to code that checks every access, so the access there faults exactly.
#[test]
fn a_frame_check_tests_the_pages_of_its_lowest_and_highest_byte_x86_64() {
    // A move down that puts the red zone's bottom at the last byte of the page two below the stack pointer's start.
    let down = PAGE_SIZE + 1 - RED_ZONE_X86_64;
    let lowest = [
        stack_down_x86_64(down as u32),
        STORE_RAX_AT_THE_RED_ZONE_BOTTOM.to_vec(),
        stack_up_x86_64(down as u32),
        RETURN_X86_64.to_vec(),
    ]
    .concat();
    let red_zone_bottom = STACK - down - RED_ZONE_X86_64;
    // A frame whose return address ends a byte into the page above the stack pointer, read by the return.
    let highest = [
        stack_down_x86_64(16),
        stack_up_x86_64(16),
        RETURN_X86_64.to_vec(),
    ]
    .concat();
    let cases: [(&str, Vec<u8>, &[Range<u64>], u64, Stopped); 2] = [
        (
            "the lowest byte",
            lowest,
            &[pages(-1, 0)],
            STACK,
            Stopped::Exit(Exit::MemoryFault {
                address: red_zone_bottom,
                access: Access::Write,
            }),
        ),
        (
            "the highest byte",
            highest,
            &[page(-1)],
            STACK + 1 - RETURN_ADDRESS_X86_64,
            Stopped::Exit(Exit::MemoryFault {
                address: STACK,
                access: Access::Read,
            }),
        ),
    ];
    for (case, code, writable, sp, expected) in cases {
        assert_eq!(
            run_x86_64(&code, writable, sp),
            (expected, 1),
            "{case} on a page that allows nothing: the stop and the times it left to code that checks every access"
        );
    }
}

/// The progress count at full look-ahead, for speed and for size, is the count at none
/// ([`wcontainers_translator::ProgressCount`]): a loop of jumps back, a call and a return.
#[test]
fn the_progress_count_at_full_is_the_count_at_none() {
    let code = assembled(|ops| {
        let (top, callee, after) = (
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
        );
        dynasm!(ops ; .arch aarch64
            ; movz x1, #10
            ; =>top
            ; bl =>callee
            ; subs x1, x1, #1
            ; b.ne =>top
            ; b =>after
            ; =>callee
            ; add x2, x2, #1
            ; ret
            ; =>after
        )
    });
    let count = |look_ahead, optimise| {
        let setup = Setup {
            look_ahead,
            optimise,
            writable: &[],
            count: true,
        };
        let (stopped, _, machine) = run(&code, &setup, 0);
        (stopped, machine.progress_count())
    };
    let none = count(LookAhead::None, Optimise::Speed);
    for optimise in [Optimise::Speed, Optimise::Size] {
        assert_eq!(
            count(LookAhead::Full, optimise),
            none,
            "{optimise:?}: the stop and the progress count"
        );
    }
}

/// The flag bits of the program state (<https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/NZCV--Condition-Flags>).
const N: u64 = 1 << 31;
const Z: u64 = 1 << 30;
const C: u64 = 1 << 29;
const V: u64 = 1 << 28;

/// The 16 bit parts of a value, lowest first, with their shifts.
fn parts(value: u64) -> impl Iterator<Item = (u32, u32)> {
    (0..4u32).map(move |half| ((value >> (16 * half)) as u32 & 0xffff, 16 * half))
}

/// x1 and x2 set to `a` and `b`, the flags set by `set_flags`, then a load through x4, which reaches no page.
fn flags_then_a_fault(a: u64, b: u64, set_flags: fn(&mut Ops)) -> Vec<u8> {
    let mut ops = Ops::new(0);
    dynasm!(ops ; .arch aarch64 ; movz x1, #0 ; movz x2, #0);
    for (part, shift) in parts(a) {
        dynasm!(ops ; .arch aarch64 ; movk x1, #part, lsl #shift);
    }
    for (part, shift) in parts(b) {
        dynasm!(ops ; .arch aarch64 ; movk x2, #part, lsl #shift);
    }
    set_flags(&mut ops);
    dynasm!(ops ; .arch aarch64 ; ldr x3, [x4]);
    ops.finalize().expect("labels resolve")
}

/// The flags reach the runner on a way out after the instruction that set them, translated for speed and for size,
/// as Arm defines them for each way of setting them (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/SUBS--shifted-register---Subtract-optionally-shifted-register--setting-flags->,
/// ADDS and ANDS likewise).
#[test]
fn the_flags_reach_the_runner_on_a_way_out() {
    let compare: fn(&mut Ops) = |ops| dynasm!(ops ; .arch aarch64 ; cmp x1, x2);
    let compare_negative: fn(&mut Ops) = |ops| dynasm!(ops ; .arch aarch64 ; cmn x1, x2);
    let test: fn(&mut Ops) = |ops| dynasm!(ops ; .arch aarch64 ; tst x1, x2);
    let lowest = 1 << 63;
    let cases: [(&str, u64, u64, fn(&mut Ops), u64); 6] = [
        ("5 compared with 7", 5, 7, compare, N),
        ("7 compared with 7", 7, 7, compare, Z | C),
        ("7 compared with 5", 7, 5, compare, C),
        ("the lowest compared with 1", lowest, 1, compare, C | V),
        (
            "all ones compared negated with 1",
            u64::MAX,
            1,
            compare_negative,
            Z | C,
        ),
        ("the top bit tested", lowest, lowest, test, N),
    ];
    let unmapped = 0;
    for optimise in [Optimise::Speed, Optimise::Size] {
        for (case, a, b, set_flags, flags) in cases {
            let setup = Setup {
                optimise,
                ..full(&[])
            };
            let (stopped, registers, _) =
                run(&flags_then_a_fault(a, b, set_flags), &setup, unmapped);
            assert_eq!(
                (stopped, registers.pstate),
                (
                    Stopped::Exit(Exit::MemoryFault {
                        address: unmapped,
                        access: Access::Read
                    }),
                    flags
                ),
                "{optimise:?}, {case}: the stop and the flags"
            );
        }
    }
}

/// `int3` (<https://www.felixcloutier.com/x86/intn:into:int3:int1>) stops the program with the program counter after
/// it, at full look-ahead as at none.
#[test]
fn a_trap_after_its_instruction_leaves_the_program_counter_after_it_x86_64() {
    /// `nop; int3`.
    const CODE: [u8; 2] = [0x90, 0xCC];
    let stop = |look_ahead| {
        let slots = (PAGE_SIZE / X86_64::ALIGN) as u32;
        let mut machine = Machine::<X86_64>::new(MEMORY_BYTES, LOAD, slots, Syscalls::StandIn);
        machine.set_permissions(
            LOAD..LOAD + PAGE_SIZE,
            Permissions::READ | Permissions::EXECUTE,
        );
        machine.load(&CODE, 0..CODE.len() as u64, (LOAD, None), &[0], look_ahead);
        machine.set_registers(&X86_64::initial_block(LOAD, STACK));
        let (stopped, registers) = machine.run();
        (stopped, fields::<X86_64>(&registers).0[X86_64::PC_FIELD])
    };
    let at_full = stop(LookAhead::Full);
    assert_eq!(
        (at_full, at_full.1),
        (stop(LookAhead::None), u128::from(LOAD) + CODE.len() as u128),
        "the stop and the program counter, and the program counter alone"
    );
}

/// A group's check covers exactly the bytes its accesses touch, measured from where each is after the write backs
/// before it: a page past them fails nothing, and a page they reach, even by their last byte, fails it, so the access
/// there faults exactly.
#[test]
fn a_group_check_covers_the_bytes_its_accesses_touch() {
    // Two loads 8 bytes apart, ending just below a page that allows nothing.
    let below_a_page =
        assembled(|ops| dynasm!(ops ; .arch aarch64 ; ldr x1, [x4, #8] ; ldr x2, [x4, #16]));
    // A load 8 bytes below x4 that moves x4 there first, then one 16 bytes past it, which reaches the page above.
    let moved_before =
        assembled(|ops| dynasm!(ops ; .arch aarch64 ; ldr x1, [x4, #-8]! ; ldr x2, [x4, #16]));
    // A load of 8 bytes, then one byte just past them, which is the first byte of the page above.
    let a_byte_past =
        assembled(|ops| dynasm!(ops ; .arch aarch64 ; ldr x1, [x4] ; ldrb w2, [x4, #8]));
    let below = [pages(-2, -1)];
    let cases: [(&str, Vec<u8>, u64, (Stopped, u64)); 3] = [
        (
            "two loads just below a page that allows nothing",
            below_a_page,
            STACK - 24,
            (Stopped::Finished(0), 0),
        ),
        (
            "a load that moves its base first, then one into the page above",
            moved_before,
            STACK - 8,
            (
                Stopped::Exit(Exit::MemoryFault {
                    address: STACK,
                    access: Access::Read,
                }),
                1,
            ),
        ),
        (
            "a load, then its last byte in the page above",
            a_byte_past,
            STACK - 8,
            (
                Stopped::Exit(Exit::MemoryFault {
                    address: STACK,
                    access: Access::Read,
                }),
                1,
            ),
        ),
    ];
    for (case, code, x4, expected) in cases {
        let (stopped, _, machine) = run(&code, &full(&below), x4);
        assert_eq!(
            (stopped, machine.count(Reason::LeftToAddress)),
            expected,
            "{case}: the stop and the times it left to code that checks every access"
        );
    }
}

/// `xor edi, edi; mov eax, 60; syscall` (<https://www.felixcloutier.com/x86/syscall>): Linux's `exit`
/// (<https://github.com/torvalds/linux/blob/master/arch/x86/entry/syscalls/syscall_64.tbl>) with status 0.
const EXIT_X86_64: [u8; 9] = [0x31, 0xFF, 0xB8, 0x3C, 0x00, 0x00, 0x00, 0x0F, 0x05];
/// `mov rdi, rsp` (<https://www.felixcloutier.com/x86/mov>).
const RDI_FROM_RSP_X86_64: [u8; 3] = [0x48, 0x89, 0xE7];
/// `mov rax, [rdi]`.
const LOAD_RAX_AT_RDI: [u8; 3] = [0x48, 0x8B, 0x07];
/// `mov al, [rdi + 8]`: the byte just past [`LOAD_RAX_AT_RDI`]'s.
const LOAD_AL_AT_RDI_8: [u8; 3] = [0x8A, 0x47, 0x08];

/// One bound a frame or group check is emitted with: a run, given a value, of the smallest function whose check's
/// first untested byte sits at that bound on a page that allows nothing; the value on the tested side and the one a
/// byte past it; and, at each, how the run stopped and the times it left to code that checks every access.
struct EmittedBound {
    place: &'static str,
    run: fn(i64) -> (Stopped, u64),
    tested: i64,
    untested: i64,
    ends: [(Stopped, u64); 2],
}

/// A read that faults at `address`.
fn read_fault(address: u64) -> Stopped {
    Stopped::Exit(Exit::MemoryFault {
        address,
        access: Access::Read,
    })
}

/// ARM64 code from ops run with x4 given and the pages of `writable` reading and writing: how it stopped, and the times
/// it left to code that checks every access.
fn run_arm64(code: &[u8], writable: &[Range<u64>], x4: u64) -> (Stopped, u64) {
    let (stopped, _, machine) = run(code, &full(writable), x4);
    (stopped, machine.count(Reason::LeftToAddress))
}

/// Every bound a frame or group check is emitted with tests exactly its bytes: with its first untested byte on a page
/// that allows nothing it passes, and a byte further it fails and leaves, so an access there faults exactly.
#[test]
fn every_emitted_frame_and_group_bound_tests_exactly_its_bytes() {
    let page_bytes = PAGE_SIZE as i64;
    let bounds = [
        EmittedBound {
            place: "a frame check's lowest byte, the red zone's bottom below the move",
            run: |down| {
                let code = [
                    stack_down_x86_64(down as u32),
                    stack_up_x86_64(down as u32),
                    EXIT_X86_64.to_vec(),
                ]
                .concat();
                run_x86_64(&code, &[pages(-1, 0)], STACK)
            },
            tested: page_bytes - RED_ZONE_X86_64 as i64,
            untested: page_bytes - RED_ZONE_X86_64 as i64 + 1,
            ends: [(Stopped::Finished(0), 0), (Stopped::Finished(0), 1)],
        },
        EmittedBound {
            place: "a frame check's highest byte, the return address's last above the stack pointer",
            run: |sp| {
                let code = [
                    stack_down_x86_64(16),
                    stack_up_x86_64(16),
                    EXIT_X86_64.to_vec(),
                ]
                .concat();
                run_x86_64(&code, &[page(-1)], STACK.wrapping_add_signed(sp))
            },
            tested: -(RETURN_ADDRESS_X86_64 as i64),
            untested: -(RETURN_ADDRESS_X86_64 as i64) + 1,
            ends: [(Stopped::Finished(0), 0), (Stopped::Finished(0), 1)],
        },
        EmittedBound {
            place: "a group check's lowest byte, from its second access",
            run: |sp| {
                let code = [
                    RDI_FROM_RSP_X86_64.to_vec(),
                    LOAD_AL_AT_RDI_8.to_vec(),
                    LOAD_RAX_AT_RDI.to_vec(),
                    EXIT_X86_64.to_vec(),
                ]
                .concat();
                run_x86_64(&code, &[page(0)], STACK.wrapping_add_signed(sp))
            },
            tested: 0,
            untested: -1,
            ends: [(Stopped::Finished(0), 0), (read_fault(STACK - 1), 1)],
        },
        EmittedBound {
            place: "a group check's highest byte, from its second access",
            run: |sp| {
                let code = [
                    RDI_FROM_RSP_X86_64.to_vec(),
                    LOAD_RAX_AT_RDI.to_vec(),
                    LOAD_AL_AT_RDI_8.to_vec(),
                    EXIT_X86_64.to_vec(),
                ]
                .concat();
                run_x86_64(&code, &[page(-1)], STACK.wrapping_add_signed(sp))
            },
            tested: -9,
            untested: -8,
            ends: [(Stopped::Finished(0), 0), (read_fault(STACK), 1)],
        },
        EmittedBound {
            place: "a group check's highest byte, after a write back before its first access",
            run: |at| {
                let at = at as u32;
                let code = assembled(
                    |ops| dynasm!(ops ; .arch aarch64 ; ldr x1, [x4, #-8]! ; ldrb w2, [x4, #at]),
                );
                run_arm64(&code, &[pages(-2, -1)], STACK - 8)
            },
            tested: 15,
            untested: 16,
            ends: [(Stopped::Finished(0), 0), (read_fault(STACK), 1)],
        },
        EmittedBound {
            place: "a group check's highest byte, after a write back after its first access",
            run: |at| {
                let at = at as u32;
                let code = assembled(
                    |ops| dynasm!(ops ; .arch aarch64 ; ldr x1, [x4], #8 ; ldrb w2, [x4, #at]),
                );
                run_arm64(&code, &[pages(-2, -1)], STACK - 16)
            },
            tested: 7,
            untested: 8,
            ends: [(Stopped::Finished(0), 0), (read_fault(STACK), 1)],
        },
    ];
    for bound in bounds {
        assert_eq!(
            (bound.untested - bound.tested).abs(),
            1,
            "{}: the untested value is a byte past the tested one",
            bound.place
        );
        for (value, end) in [bound.tested, bound.untested].into_iter().zip(bound.ends) {
            assert_eq!(
                (bound.run)(value),
                end,
                "{} at {value}: the stop and the times it left to code that checks every access",
                bound.place
            );
        }
    }
}

/// `mov eax, 5; mov ebx, 7; cmp eax, ebx; mov ecx, [rdx]` with rdx 0, which reaches no page, then `cmp eax, [rsi]`,
/// which sets every flag again but reads memory, so the load that faults still reads the first comparison's flags.
const FLAGS_THEN_A_FAULT_X86_64: [u8; 18] = [
    0xB8, 0x05, 0x00, 0x00, 0x00, 0xBB, 0x07, 0x00, 0x00, 0x00, 0x39, 0xD8, 0x8B, 0x0A, 0x3B, 0x06,
    0xC3, 0xC3,
];

/// The runner gets the flags of the last instruction that set them on a way out between it and an instruction that
/// sets them again but is no plain computation, at full look-ahead as at none: every register alike.
#[test]
fn the_flags_reach_the_runner_before_a_flag_setter_that_reads_memory_x86_64() {
    let stop = |look_ahead| {
        let slots = (PAGE_SIZE / X86_64::ALIGN) as u32;
        let mut machine = Machine::<X86_64>::new(MEMORY_BYTES, LOAD, slots, Syscalls::StandIn);
        machine.set_permissions(
            LOAD..LOAD + PAGE_SIZE,
            Permissions::READ | Permissions::EXECUTE,
        );
        let code = &FLAGS_THEN_A_FAULT_X86_64;
        machine.load(code, 0..code.len() as u64, (LOAD, None), &[0], look_ahead);
        machine.set_registers(&X86_64::initial_block(LOAD, STACK));
        let (stopped, registers) = machine.run();
        (stopped, fields::<X86_64>(&registers).0)
    };
    let at_none = stop(LookAhead::None);
    assert!(
        matches!(
            at_none.0,
            Stopped::Exit(Exit::MemoryFault { address: 0, .. })
        ),
        "at none, the load faults: {:?}",
        at_none.0
    );
    assert_eq!(
        stop(LookAhead::Full),
        at_none,
        "the stop and every register"
    );
}

/// The pauses a run may take after the page is changed before it is taken to never end.
const PAUSES_AFTER_THE_CHANGE: u32 = 64;

/// A loop whose one access, through x4, is proven allowed before it runs, after one instruction: three turns.
fn proven_loop() -> Vec<u8> {
    assembled(|ops| {
        let top = ops.new_dynamic_label();
        dynasm!(ops ; .arch aarch64
            ; movz x5, #3
            ; =>top
            ; ldr x2, [x4]
            ; subs x5, x5, #1
            ; b.ne =>top
        )
    })
}

/// A stop at the jump back of a loop whose accesses were proven allowed, while the page it reads is made to allow
/// nothing, makes the proof again where the loop carries on (its loop piece for speed, its own entry for size), so
/// the next access faults exactly.
#[test]
fn a_stop_in_a_proven_loop_proves_it_again() {
    let data = page(-1);
    let header = LOAD + INSTRUCTION_BYTES;
    for optimise in [Optimise::Speed, Optimise::Size] {
        let slots = (PAGE_SIZE / Arm64::ALIGN) as u32;
        let mut machine = Machine::<Arm64>::new(MEMORY_BYTES, LOAD, slots, Syscalls::StandIn);
        machine.optimise_for(optimise);
        machine.set_permissions(
            LOAD..LOAD + PAGE_SIZE,
            Permissions::READ | Permissions::EXECUTE,
        );
        machine.set_permissions(data.clone(), Permissions::READ | Permissions::WRITE);
        let code = proven_loop();
        machine.load(
            &code,
            0..code.len() as u64,
            (LOAD, None),
            &[0],
            LookAhead::Full,
        );
        let mut x = [0; 31];
        x[4] = data.start;
        machine.set_registers(&RegisterBlock {
            x,
            pc: LOAD,
            sp: STACK,
            ..RegisterBlock::ZERO
        });
        let mut after_the_change = None;
        let revoked = data.clone();
        machine.on_pause(
            move |_: Pause, paused: &mut Paused<'_, '_, Arm64>| match after_the_change.as_mut() {
                None if paused.pc() == header => {
                    paused.set_permissions(revoked.clone(), Permissions::empty());
                    after_the_change = Some(0);
                }
                None => {}
                Some(pauses) => {
                    *pauses += 1;
                    if *pauses > PAUSES_AFTER_THE_CHANGE {
                        paused.end_run();
                    }
                }
            },
        );
        machine.stop_at_every_check();
        let (stopped, _) = machine.run();
        assert_eq!(
            stopped,
            Stopped::Exit(Exit::MemoryFault {
                address: data.start,
                access: Access::Read
            }),
            "{optimise:?}: the stop"
        );
    }
}

/// Two ways to one conditional branch, each setting the flags its own way (`adds` when x4 is 0, `cmp` otherwise),
/// so where the branch reads them is known only at run time; 7 and 7 make Z clear after `adds` and set after `cmp`.
fn flags_set_two_ways() -> Vec<u8> {
    let mut ops = Ops::new(0);
    let (other, merge, equal) = (
        ops.new_dynamic_label(),
        ops.new_dynamic_label(),
        ops.new_dynamic_label(),
    );
    dynasm!(ops ; .arch aarch64
        ; movz x1, #7
        ; movz x2, #7
        ; cbz x4, =>other
        ; cmp x1, x2
        ; b =>merge
        ; =>other
        ; adds x3, x1, x2
        ; =>merge
        ; b.eq =>equal
        ; movz x0, #1
        ; movz x8, #EXIT
        ; svc #0
        ; =>equal
        ; movz x0, #2
        ; movz x8, #EXIT
        ; svc #0
    );
    ops.finalize().expect("labels resolve")
}

/// A condition read where the flags were set one of two ways reads those of the way taken, for speed and for size.
#[test]
fn a_condition_reads_the_flags_of_the_way_taken() {
    for optimise in [Optimise::Speed, Optimise::Size] {
        for (way, x4, status) in [("adds", 0, 1), ("cmp", 1, 2)] {
            let setup = Setup {
                optimise,
                ..full(&[])
            };
            let (stopped, _, _) = run(&flags_set_two_ways(), &setup, x4);
            assert_eq!(
                stopped,
                Stopped::Finished(status),
                "{optimise:?}, after {way}: the stop"
            );
        }
    }
}

/// A frame of 16 bytes is checked; the stack pointer then moves down by more than one frame check reaches, which no
/// check covers, then by 16 more, which a check covers: a store 8 KiB above the stack pointer, on a page that allows
/// nothing and that no check tested, faults for writing there, as a store to a page without write permission does, for
/// speed and for size, at full as at none.
#[test]
fn a_frame_far_above_the_stack_pointer_covers_none_of_the_bytes_below_it() {
    let code = assembled(|ops| {
        dynasm!(ops ; .arch aarch64
            ; sub sp, sp, #16
            ; sub sp, sp, #0x11, lsl #12
            ; sub sp, sp, #16
            ; str x0, [sp, #0x2000]
        )
    });
    let stack_pointer = STACK - 16 - 0x11000 - 16;
    let writable = [page(-1), page(-18)];
    let expected = Stopped::Exit(Exit::MemoryFault {
        address: stack_pointer + 0x2000,
        access: Access::Write,
    });
    for look_ahead in [LookAhead::None, LookAhead::Full] {
        for optimise in [Optimise::Speed, Optimise::Size] {
            let setup = Setup {
                look_ahead,
                optimise,
                writable: &writable,
                count: false,
            };
            let (stopped, _, _) = run(&code, &setup, 0);
            assert_eq!(stopped, expected, "{look_ahead:?} {optimise:?}: the stop");
        }
    }
}

/// `mov eax, [rsi]; add [rsi + 8], eax; int3` (<https://www.felixcloutier.com/x86/add>).
const A_READ_THEN_A_READ_WRITE_X86_64: [u8; 6] = [0x8B, 0x06, 0x01, 0x46, 0x08, 0xCC];

/// With rsi on a page that allows only reading, the read passes and the add, which reads and writes, faults for
/// writing at rsi + 8, at full look-ahead as at none: an access that reads and writes is checked for writing.
#[test]
fn a_read_write_after_a_read_on_a_read_only_page_faults_for_writing_x86_64() {
    const READ_ONLY: u64 = 0x30000;
    let stop = |look_ahead| {
        let slots = (PAGE_SIZE / X86_64::ALIGN) as u32;
        let mut machine = Machine::<X86_64>::new(MEMORY_BYTES, LOAD, slots, Syscalls::StandIn);
        machine.set_permissions(
            LOAD..LOAD + PAGE_SIZE,
            Permissions::READ | Permissions::EXECUTE,
        );
        machine.set_permissions(READ_ONLY..READ_ONLY + PAGE_SIZE, Permissions::READ);
        let code = &A_READ_THEN_A_READ_WRITE_X86_64;
        machine.load(code, 0..code.len() as u64, (LOAD, None), &[0], look_ahead);
        let mut block = X86_64::initial_block(LOAD, STACK);
        // rsi is general register 6 (<https://www.felixcloutier.com/x86/add>, the ModR/M table).
        block.gpr[6] = READ_ONLY;
        machine.set_registers(&block);
        machine.run().0
    };
    let expected = Stopped::Exit(Exit::MemoryFault {
        address: READ_ONLY + 8,
        access: Access::Write,
    });
    for look_ahead in [LookAhead::None, LookAhead::Full] {
        assert_eq!(stop(look_ahead), expected, "{look_ahead:?}: the stop");
    }
}

/// A loop whose one access, through x4, would be proven allowed before it runs, but whose jump back is a switch's
/// (`br x2` through a table of halfword entries from the loop's top): case 1 goes back to the top while x5 counts down
/// from 3, case 0 leaves. Returns the code and the bytes of it that are instructions; the table follows them.
fn a_loop_with_a_switch_back() -> (Vec<u8>, u64) {
    let mut ops = Ops::new(0);
    let (top, table, out) = (
        ops.new_dynamic_label(),
        ops.new_dynamic_label(),
        ops.new_dynamic_label(),
    );
    dynasm!(ops ; .arch aarch64 ; movz x5, #3 ; =>top);
    let top_at = ops.offset().0;
    dynasm!(ops ; .arch aarch64
        ; ldr x6, [x4]
        ; subs x5, x5, #1
        ; cset x0, ne
        ; cmp x0, #1
        ; b.hi =>out
        ; adr x1, =>table
        ; ldrh w3, [x1, x0, lsl #1]
        ; adr x2, =>top
        ; add x2, x2, x3, lsl #2
        ; br x2
        ; =>out
    );
    let out_at = ops.offset().0;
    exit(&mut ops);
    let code = ops.offset().0 as u64;
    let to_out = ((out_at - top_at) as u64 / INSTRUCTION_BYTES) as u16;
    dynasm!(ops ; .arch aarch64 ; =>table ; .u16 to_out ; .u16 0);
    (ops.finalize().expect("labels resolve"), code)
}

/// A stop at a switch's jump back, while the page the loop reads is made to allow nothing, carries on where nothing
/// is taken as proven: a loop with such a jump back has its accesses checked as they run, so the next access faults
/// exactly, for speed and for size.
#[test]
fn a_stop_at_a_switchs_jump_back_leaves_no_access_unchecked() {
    let data = page(-1);
    let header = LOAD + INSTRUCTION_BYTES;
    let (code, instructions) = a_loop_with_a_switch_back();
    for optimise in [Optimise::Speed, Optimise::Size] {
        let slots = (PAGE_SIZE / Arm64::ALIGN) as u32;
        let mut machine = Machine::<Arm64>::new(MEMORY_BYTES, LOAD, slots, Syscalls::StandIn);
        machine.optimise_for(optimise);
        machine.set_permissions(
            LOAD..LOAD + PAGE_SIZE,
            Permissions::READ | Permissions::EXECUTE,
        );
        machine.set_permissions(data.clone(), Permissions::READ | Permissions::WRITE);
        machine.load(&code, 0..instructions, (LOAD, None), &[0], LookAhead::Full);
        let mut x = [0; 31];
        x[4] = data.start;
        machine.set_registers(&RegisterBlock {
            x,
            pc: LOAD,
            sp: STACK,
            ..RegisterBlock::ZERO
        });
        let mut after_the_change = None;
        let revoked = data.clone();
        machine.on_pause(
            move |_: Pause, paused: &mut Paused<'_, '_, Arm64>| match after_the_change.as_mut() {
                None if paused.pc() == header => {
                    paused.set_permissions(revoked.clone(), Permissions::empty());
                    after_the_change = Some(0);
                }
                None => {}
                Some(pauses) => {
                    *pauses += 1;
                    if *pauses > PAUSES_AFTER_THE_CHANGE {
                        paused.end_run();
                    }
                }
            },
        );
        machine.stop_at_every_check();
        let (stopped, _) = machine.run();
        assert_eq!(
            stopped,
            Stopped::Exit(Exit::MemoryFault {
                address: data.start,
                access: Access::Read
            }),
            "{optimise:?}: the stop"
        );
    }
}

/// A frame of 48 bytes is checked below the stack pointer's start, which then moves to its bottom; a load that first
/// moves the stack pointer up by 64 (pre-index) reads 16 bytes above where it started, past the frame, on a page that
/// allows nothing: it faults for reading there, at full look-ahead as at none, as the frame is measured from where the
/// stack pointer is after the move.
#[test]
fn a_load_that_moves_the_stack_pointer_up_first_is_checked_from_where_it_moved() {
    let code = assembled(|ops| {
        dynasm!(ops ; .arch aarch64
            ; sub sp, sp, #32
            ; sub sp, sp, #16
            ; ldr x1, [sp, #64]!
        )
    });
    let writable = [page(-1)];
    let expected = Stopped::Exit(Exit::MemoryFault {
        address: STACK + 16,
        access: Access::Read,
    });
    for look_ahead in [LookAhead::None, LookAhead::Full] {
        for optimise in [Optimise::Speed, Optimise::Size] {
            let setup = Setup {
                look_ahead,
                optimise,
                writable: &writable,
                count: false,
            };
            let (stopped, _, _) = run(&code, &setup, 0);
            assert_eq!(stopped, expected, "{look_ahead:?} {optimise:?}: the stop");
        }
    }
}
