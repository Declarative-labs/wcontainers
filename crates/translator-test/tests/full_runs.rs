//! What code translated at full look-ahead does as it runs, as the translator documents it, counted by the slow paths
//! it takes: what a call knows of the stack pointer after it, where a call returns, which pages a frame check tests,
//! the flags the runner gets on a way out, the progress count, where a trap leaves the program counter, and at which
//! byte each frame, group and loop proof bound stops testing.

use dynasmrt::aarch64::Aarch64Relocation;
use dynasmrt::{DynamicLabel, DynasmApi, DynasmLabelApi, VecAssembler, dynasm};
use std::ops::Range;
use wcontainers_abi::{Access, Exit, PAGE_SIZE, Permissions, RegisterBlock};
use wcontainers_arm64::{Addresses, Arm64, Host, Offer};
use wcontainers_guest_cpu::{Guest, Personality};
use wcontainers_translator::contract::{Reason, WINDOW_BYTES};
use wcontainers_translator::{LookAhead, Optimise, ProgressCount, translate};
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
    run_from(code, setup, x4, STACK)
}

/// [`run`] with the stack pointer starting at `sp`.
fn run_from(
    code: &[u8],
    setup: &Setup<'_>,
    x4: u64,
    sp: u64,
) -> (Stopped, RegisterBlock, Machine<Arm64>) {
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
        sp,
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
        EmittedBound {
            place: "an ARM64 frame check's lowest byte, the bottom of the moves down it covers",
            run: |down| {
                let rest = down as u32 - 4000;
                let code = assembled(|ops| {
                    stack_down(ops, 4000);
                    stack_down(ops, rest);
                    stack_up(ops, rest);
                    stack_up(ops, 4000);
                });
                run_arm64(&code, &[page(-1)], 0)
            },
            tested: page_bytes,
            untested: page_bytes + 1,
            // Past it the check leaves, the first move runs alone, and the second, entered from the table with nothing
            // known, checks its own frame, which reaches the same page.
            ends: [(Stopped::Finished(0), 0), (Stopped::Finished(0), 2)],
        },
        EmittedBound {
            place: "an ARM64 frame check's highest byte, the last below the stack pointer",
            run: |sp| {
                let code = assembled(|ops| {
                    stack_down(ops, 16);
                    stack_up(ops, 16);
                });
                let (stopped, _, machine) =
                    run_from(&code, &full(&[page(-1)]), 0, STACK.wrapping_add_signed(sp));
                (stopped, machine.count(Reason::LeftToAddress))
            },
            tested: 0,
            untested: 1,
            ends: [(Stopped::Finished(0), 0), (Stopped::Finished(0), 1)],
        },
        EmittedBound {
            place: "an ARM64 group check's lowest byte, from its second access",
            run: |at| {
                let code = assembled(
                    |ops| dynasm!(ops ; .arch aarch64 ; ldrb w2, [x4, #8] ; ldr x1, [x4]),
                );
                run_arm64(&code, &[page(0)], STACK.wrapping_add_signed(at))
            },
            tested: 0,
            untested: -1,
            ends: [(Stopped::Finished(0), 0), (read_fault(STACK - 1), 1)],
        },
        EmittedBound {
            place: "an ARM64 group check's highest byte, from its second access",
            run: |at| {
                let code = assembled(
                    |ops| dynasm!(ops ; .arch aarch64 ; ldr x1, [x4] ; ldrb w2, [x4, #8]),
                );
                run_arm64(&code, &[page(-1)], STACK.wrapping_add_signed(at))
            },
            tested: -9,
            untested: -8,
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

/// The shift ARM64's `add` and `sub` of an immediate may apply to it, so a count of pages fits in one instruction
/// (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/SUB--immediate---Subtract-immediate-value->).
const SHIFTED_IMMEDIATE: u32 = 12;

/// `sub sp, sp, #bytes`, as a count of pages shifted by [`SHIFTED_IMMEDIATE`] when the bytes do not fit unshifted.
fn stack_down(ops: &mut Ops, bytes: u32) {
    if bytes >> SHIFTED_IMMEDIATE == 0 {
        dynasm!(ops ; .arch aarch64 ; sub sp, sp, #bytes);
    } else {
        assert_eq!(bytes % (1 << SHIFTED_IMMEDIATE), 0, "a move of whole pages");
        let pages = bytes >> SHIFTED_IMMEDIATE;
        dynasm!(ops ; .arch aarch64 ; sub sp, sp, #pages, lsl #12);
    }
}

/// `add sp, sp, #bytes`, as [`stack_down`] writes its move.
fn stack_up(ops: &mut Ops, bytes: u32) {
    if bytes >> SHIFTED_IMMEDIATE == 0 {
        dynasm!(ops ; .arch aarch64 ; add sp, sp, #bytes);
    } else {
        assert_eq!(bytes % (1 << SHIFTED_IMMEDIATE), 0, "a move of whole pages");
        let pages = bytes >> SHIFTED_IMMEDIATE;
        dynasm!(ops ; .arch aarch64 ; add sp, sp, #pages, lsl #12);
    }
}

/// `ldrb w1, [sp, #at]`, or `ldurb` below the stack pointer
/// (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LDURB--Load-register-byte--unscaled-->).
fn load_byte_at_sp(ops: &mut Ops, at: i64) {
    if at >= 0 {
        let at = at as u32;
        dynasm!(ops ; .arch aarch64 ; ldrb w1, [sp, #at]);
    } else {
        let at = at as i32;
        dynasm!(ops ; .arch aarch64 ; ldurb w1, [sp, #at]);
    }
}

/// `ldrb w2, [x4, #at]`, or `ldurb` below x4.
fn load_byte_at_x4(ops: &mut Ops, at: i64) {
    if at >= 0 {
        let at = at as u32;
        dynasm!(ops ; .arch aarch64 ; ldrb w2, [x4, #at]);
    } else {
        let at = at as i32;
        dynasm!(ops ; .arch aarch64 ; ldurb w2, [x4, #at]);
    }
}

/// `cbz x0` to the second way, the first way, a branch past the second, then the second way: two ways that meet after
/// the second, of which a run, where x0 is 0, takes the second.
fn ways(ops: &mut Ops, first: impl FnOnce(&mut Ops), second: impl FnOnce(&mut Ops)) {
    let (other, join) = (ops.new_dynamic_label(), ops.new_dynamic_label());
    dynasm!(ops ; .arch aarch64 ; cbz x0, =>other);
    first(ops);
    dynasm!(ops ; .arch aarch64 ; b =>join ; =>other);
    second(ops);
    dynasm!(ops ; .arch aarch64 ; =>join);
}

/// The places a translation of ARM64 code at full look-ahead for speed checks memory: the accesses it checks by
/// themselves and the frame and group checks, as in `shape.rs`.
fn checked_arm64(code: &[u8]) -> (u64, u64) {
    let translation = translate::<Arm64>(
        code,
        0..code.len() as u64,
        None,
        &[0],
        LookAhead::Full,
        Optimise::Speed,
        ProgressCount::Absent,
        Host {
            fused_multiply_add: true,
            arm_nans: true,
        },
        Offer::default(),
    )
    .expect("a translation");
    let sites = translation.modules[0].sites;
    (
        sites[Reason::MemoryFault as usize],
        sites[Reason::LeftToAddress as usize],
    )
}

/// Where an ARM64 run starts: the stack pointer, x4, and the pages that allow reading and writing.
struct Start {
    sp: u64,
    x4: u64,
    writable: Vec<Range<u64>>,
}

/// A start with the stack pointer `sp` bytes from [`STACK`], x4 0 and the pages of `writable`.
fn from_stack(sp: i64, writable: &[Range<u64>]) -> Start {
    Start {
        sp: STACK.wrapping_add_signed(sp),
        x4: 0,
        writable: writable.to_vec(),
    }
}

/// A start with x4 `x4` bytes from [`STACK`], the stack pointer at [`STACK`] and the pages of `writable`.
fn from_x4(x4: i64, writable: &[Range<u64>]) -> Start {
    Start {
        sp: STACK,
        x4: STACK.wrapping_add_signed(x4),
        writable: writable.to_vec(),
    }
}

/// What one side of an ARM64 bound gives: the accesses checked alone and the frame and group checks, how the run
/// stopped, and the times it left to code that checks every access.
type Arm64End = ((u64, u64), Stopped, u64);

/// A write that faults at `address`.
fn write_fault(address: u64) -> Stopped {
    Stopped::Exit(Exit::MemoryFault {
        address,
        access: Access::Write,
    })
}

/// One place on ARM64 where a frame or group bound is made, joined, shifted or compared, or where an access is placed
/// against one: the smallest function whose first untested byte sits at that bound, built for a value, and where its
/// run starts for that value; the value on the tested side and the one past it, `step` away (a byte, or the least move
/// the instruction's offset allows); and what each side gives. The stack pointer is a multiple of 16 at every access
/// through it, as ARM64 checks, so a run's untested byte lies on a page that allows nothing only where that allows; the
/// others run with every byte allowed, and their site counts decide.
struct Arm64Bound {
    place: &'static str,
    code: fn(i64) -> Vec<u8>,
    start: fn(i64) -> Start,
    tested: i64,
    untested: i64,
    step: i64,
    ends: [Arm64End; 2],
}

/// Every place on ARM64 where a frame or group bound is made, joined, shifted or compared, and every way an access
/// through the stack pointer or a group's base is placed against one (write backs before and after the access, moving
/// the base down and up, accesses wider than the move), at the byte where what one check tests ends: on the tested
/// side the access goes unchecked or the check is left out, and past it the access is checked alone (faulting where its
/// byte allows nothing) or the check is made, as the frame and group rules say. ARM64 has no red zone and keeps its
/// return address in a register, so the frame rules' arms for those are x86-64's alone (`shape.rs`).
#[test]
fn every_frame_and_group_bound_holds_on_both_sides_of_its_byte_arm64() {
    let fine = Stopped::Finished(0);
    let bounds = [
        // A frame on the one way out of a branch (the other returns, so nothing joins it) is met with itself at every
        // pass, so a meeting that moves a bound by a byte settles there; where two ways meet it never settles, so that
        // place has a test of its own (`every_frame_bound_holds_where_two_ways_meet_arm64`).
        Arm64Bound {
            place: "a frame on the one way out of a branch, met with itself: its bottom",
            code: |at| {
                assembled(|ops| {
                    let way = ops.new_dynamic_label();
                    stack_down(ops, 32);
                    dynasm!(ops ; .arch aarch64 ; cbz x0, =>way ; ret ; =>way);
                    load_byte_at_sp(ops, at);
                })
            },
            start: |_| from_stack(32, &[page(0)]),
            tested: 0,
            untested: -1,
            step: 1,
            ends: [((0, 1), fine, 0), ((1, 1), read_fault(STACK - 1), 0)],
        },
        Arm64Bound {
            place: "a frame on the one way out of a branch, met with itself: its top",
            code: |at| {
                assembled(|ops| {
                    let way = ops.new_dynamic_label();
                    stack_down(ops, 32);
                    dynasm!(ops ; .arch aarch64 ; cbz x0, =>way ; ret ; =>way);
                    load_byte_at_sp(ops, at);
                })
            },
            start: |_| from_stack(0, &[page(-1)]),
            tested: 31,
            untested: 32,
            step: 1,
            ends: [((0, 1), fine, 0), ((1, 1), read_fault(STACK), 0)],
        },
        Arm64Bound {
            place: "a check with nothing known: its bottom, the move's, a shift down, an access's start",
            code: |at| {
                assembled(|ops| {
                    stack_down(ops, 32);
                    load_byte_at_sp(ops, at);
                    stack_up(ops, 32);
                })
            },
            start: |_| from_stack(32, &[page(0)]),
            tested: 0,
            untested: -1,
            step: 1,
            ends: [((0, 1), fine, 0), ((1, 1), read_fault(STACK - 1), 0)],
        },
        Arm64Bound {
            place: "a check with nothing known: its top, where the stack pointer was, a shift down, an access's end",
            code: |at| {
                assembled(|ops| {
                    stack_down(ops, 32);
                    load_byte_at_sp(ops, at);
                    stack_up(ops, 32);
                })
            },
            start: |_| from_stack(0, &[page(-1)]),
            tested: 31,
            untested: 32,
            step: 1,
            ends: [((0, 1), fine, 0), ((1, 1), read_fault(STACK), 0)],
        },
        Arm64Bound {
            place: "a check joined to the frame a move up left: the joined bottom is the check's",
            code: |at| {
                assembled(|ops| {
                    stack_down(ops, 32);
                    stack_up(ops, 16);
                    stack_down(ops, 32);
                    load_byte_at_sp(ops, at);
                    stack_up(ops, 48);
                })
            },
            start: |_| from_stack(48, &[page(0)]),
            tested: 0,
            untested: -1,
            step: 1,
            ends: [((0, 2), fine, 0), ((1, 2), read_fault(STACK - 1), 0)],
        },
        Arm64Bound {
            place: "a check joined to the frame a move up left: the joined top is the frame's",
            code: |at| {
                assembled(|ops| {
                    stack_down(ops, 32);
                    stack_up(ops, 16);
                    stack_down(ops, 32);
                    load_byte_at_sp(ops, at);
                    stack_up(ops, 48);
                })
            },
            start: |_| from_stack(0, &[page(-1)]),
            tested: 47,
            untested: 48,
            step: 1,
            ends: [((0, 2), fine, 0), ((1, 2), read_fault(STACK), 0)],
        },
        Arm64Bound {
            place: "a frame left the given gap above a check: joined only when they touch",
            code: |gap| {
                let gap = gap as u32;
                assembled(|ops| {
                    stack_down(ops, 16);
                    // Too far for one check, so what is known is left far above the stack pointer, then brought back.
                    stack_down(ops, 17 << SHIFTED_IMMEDIATE);
                    stack_up(ops, 16 << SHIFTED_IMMEDIATE);
                    stack_up(ops, (1 << SHIFTED_IMMEDIATE) - gap);
                    stack_down(ops, 16);
                    load_byte_at_sp(ops, 16);
                })
            },
            start: |gap| from_stack(32 + gap, &[page(0)]),
            tested: 0,
            untested: 1,
            step: 1,
            ends: [((0, 2), fine, 0), ((1, 2), fine, 0)],
        },
        Arm64Bound {
            place: "a move up by 16: no frame below the stack pointer",
            code: |at| {
                assembled(|ops| {
                    stack_down(ops, 32);
                    stack_up(ops, 16);
                    load_byte_at_sp(ops, at);
                })
            },
            start: |_| from_stack(16, &[pages(-1, 0)]),
            tested: 0,
            untested: -1,
            step: 1,
            ends: [((0, 1), fine, 0), ((1, 1), fine, 0)],
        },
        Arm64Bound {
            place: "a move up by a byte: no frame below the stack pointer",
            code: |at| {
                assembled(|ops| {
                    stack_down(ops, 32);
                    stack_up(ops, 1);
                    load_byte_at_sp(ops, at);
                })
            },
            start: |_| from_stack(31, &[pages(-1, 0)]),
            tested: 0,
            untested: -1,
            step: 1,
            ends: [((0, 1), fine, 0), ((1, 1), fine, 0)],
        },
        Arm64Bound {
            place: "a move up that leaves a byte of the frame, or none: a frame known, or nothing",
            code: |up| {
                assembled(|ops| {
                    stack_down(ops, 32);
                    stack_up(ops, up as u32);
                    load_byte_at_sp(ops, 0);
                })
            },
            start: |up| from_stack(32 - up, &[pages(-1, 0)]),
            tested: 31,
            untested: 32,
            step: 1,
            ends: [((0, 1), fine, 0), ((1, 1), fine, 0)],
        },
        Arm64Bound {
            place: "a move down by nothing or by a byte under a frame that reaches the stack pointer: no check, or one",
            code: |down| {
                assembled(|ops| {
                    stack_down(ops, 32);
                    stack_up(ops, 16);
                    stack_down(ops, down as u32);
                })
            },
            start: |_| from_stack(0, &[page(-1)]),
            tested: 0,
            untested: 1,
            step: 1,
            ends: [((0, 1), fine, 0), ((0, 2), fine, 0)],
        },
        Arm64Bound {
            place: "a move by nothing among the moves one check covers, a move up by a byte ending them",
            code: |up| {
                assembled(|ops| {
                    stack_down(ops, 16);
                    load_byte_at_sp(ops, -15);
                    stack_up(ops, up as u32);
                    stack_down(ops, 16);
                })
            },
            start: |_| from_stack(16, &[pages(-1, 0)]),
            tested: 0,
            untested: 1,
            step: 1,
            ends: [((0, 1), fine, 0), ((1, 2), fine, 0)],
        },
        Arm64Bound {
            place: "the most one check covers, over moves that follow: one check, or two whose pages are more",
            code: |last| {
                assembled(|ops| {
                    stack_down(ops, 15 << SHIFTED_IMMEDIATE);
                    stack_down(ops, 4000);
                    stack_down(ops, last as u32);
                })
            },
            start: |_| from_stack(0, &[pages(-16, -1)]),
            tested: 96,
            untested: 97,
            step: 1,
            ends: [((0, 16), fine, 0), ((0, 17), fine, 1)],
        },
        Arm64Bound {
            place: "a store that moves the stack pointer down first (pre-index), wider than its move: its end",
            code: |down| {
                let by = -(down as i32);
                assembled(|ops| {
                    dynasm!(ops ; .arch aarch64 ; str q0, [sp, #by]!);
                    stack_up(ops, down as u32);
                })
            },
            start: |_| from_stack(0, &[page(-1)]),
            tested: 16,
            untested: 15,
            step: 1,
            ends: [((0, 1), fine, 0), ((1, 1), write_fault(STACK), 0)],
        },
        Arm64Bound {
            place: "a load that moves the stack pointer up first (pre-index): its end at the frame's top",
            code: |up| {
                let by = up as i32;
                assembled(|ops| {
                    stack_down(ops, 32);
                    dynasm!(ops ; .arch aarch64 ; ldr q0, [sp, #by]!);
                })
            },
            start: |_| from_stack(0, &[page(-1)]),
            tested: 16,
            untested: 17,
            step: 1,
            ends: [((0, 1), fine, 0), ((1, 1), read_fault(STACK), 0)],
        },
        Arm64Bound {
            place: "a store that moves the stack pointer down after it (post-index): placed before the move, its end",
            code: |frame| {
                assembled(|ops| {
                    stack_down(ops, frame as u32);
                    dynasm!(ops ; .arch aarch64 ; str q0, [sp], #-16);
                    stack_up(ops, frame as u32 + 16);
                })
            },
            start: |frame| from_stack(frame, &[pages(-1, 0)]),
            tested: 16,
            untested: 15,
            step: 1,
            // The store's move follows the first with nothing between, so the first's check covers both.
            ends: [((0, 1), fine, 0), ((1, 1), fine, 0)],
        },
        Arm64Bound {
            place: "a load that moves the stack pointer up after it (post-index): placed before the move, its end",
            code: |frame| {
                assembled(|ops| {
                    stack_down(ops, frame as u32);
                    dynasm!(ops ; .arch aarch64 ; ldr q0, [sp], #16);
                })
            },
            start: |frame| from_stack(frame, &[page(0)]),
            tested: 16,
            untested: 15,
            step: 1,
            ends: [((0, 1), fine, 0), ((1, 1), fine, 0)],
        },
        Arm64Bound {
            place: "a pair stored before a move down of 48 (post-index): placed before the move, its end",
            code: |frame| {
                assembled(|ops| {
                    stack_down(ops, frame as u32);
                    dynasm!(ops ; .arch aarch64 ; stp q0, q1, [sp], #-48);
                    stack_up(ops, frame as u32 + 48);
                })
            },
            start: |_| from_stack(0, &[page(-1)]),
            tested: 32,
            untested: 16,
            step: 16,
            // The pair's move follows the first with nothing between, so the first's check covers both.
            ends: [((0, 1), fine, 0), ((1, 1), write_fault(STACK), 0)],
        },
        Arm64Bound {
            place: "a pair stored after a move down (pre-index), then a move down: placed after the move, its end",
            code: |down| {
                let by = -(down as i32);
                assembled(|ops| {
                    dynasm!(ops ; .arch aarch64 ; stp q0, q1, [sp, #by]!);
                    stack_down(ops, 16);
                    stack_up(ops, down as u32 + 16);
                })
            },
            start: |_| from_stack(0, &[page(-1)]),
            tested: 32,
            untested: 16,
            step: 16,
            ends: [((0, 1), fine, 0), ((1, 1), write_fault(STACK), 0)],
        },
        Arm64Bound {
            place: "a group's span: its top, from a later access, the bottom of a new group and an access's end",
            code: |at| {
                assembled(|ops| {
                    dynasm!(ops ; .arch aarch64 ; ldur x1, [x4, #-8]);
                    load_byte_at_x4(ops, at);
                })
            },
            start: |_| from_x4(8 - PAGE_SIZE as i64, &[page(-1)]),
            tested: 4087,
            untested: 4088,
            step: 1,
            ends: [((0, 1), fine, 0), ((2, 0), read_fault(STACK), 0)],
        },
        Arm64Bound {
            place: "a group's span: its bottom, from a later access, the top of a new group",
            code: |at| {
                assembled(|ops| {
                    dynasm!(ops ; .arch aarch64 ; ldr x1, [x4, #4000]);
                    load_byte_at_x4(ops, at);
                })
            },
            start: |_| from_x4(88, &[page(0)]),
            tested: -88,
            untested: -89,
            step: 1,
            ends: [((0, 1), fine, 0), ((2, 0), read_fault(STACK - 1), 0)],
        },
        Arm64Bound {
            place: "a group's bottom kept from its second access, against a third",
            code: |at| {
                assembled(|ops| {
                    dynasm!(ops ; .arch aarch64 ; ldr x1, [x4] ; ldurb w3, [x4, #-1]);
                    load_byte_at_x4(ops, at);
                })
            },
            start: |_| from_x4(1 - PAGE_SIZE as i64, &[page(-1)]),
            tested: 4094,
            untested: 4095,
            step: 1,
            ends: [((0, 1), fine, 0), ((1, 1), read_fault(STACK), 0)],
        },
        Arm64Bound {
            place: "a group's top kept from its second access, against a third",
            code: |at| {
                assembled(|ops| {
                    dynasm!(ops ; .arch aarch64 ; ldrb w3, [x4, #100] ; ldr x1, [x4, #4000]);
                    load_byte_at_x4(ops, at);
                })
            },
            start: |_| from_x4(88, &[page(0)]),
            tested: -88,
            untested: -89,
            step: 1,
            ends: [((0, 1), fine, 0), ((1, 1), read_fault(STACK - 1), 0)],
        },
        Arm64Bound {
            place: "a group after a load that moves its base after it (post-index): placed before it, the next after",
            code: |at| {
                assembled(|ops| {
                    dynasm!(ops ; .arch aarch64 ; ldr x1, [x4], #8);
                    load_byte_at_x4(ops, at);
                })
            },
            start: |_| from_x4(-(PAGE_SIZE as i64), &[page(-1)]),
            tested: 4087,
            untested: 4088,
            step: 1,
            ends: [((0, 1), fine, 0), ((2, 0), read_fault(STACK), 0)],
        },
        Arm64Bound {
            place: "a group joined by a load that moves its base first (pre-index): placed after the move",
            code: |at| {
                assembled(|ops| {
                    load_byte_at_x4(ops, at);
                    dynasm!(ops ; .arch aarch64 ; ldr x1, [x4, #-16]!);
                })
            },
            start: |_| from_x4(16 - PAGE_SIZE as i64, &[page(-1)]),
            tested: 4079,
            untested: 4080,
            step: 1,
            ends: [((0, 1), fine, 0), ((2, 0), read_fault(STACK), 0)],
        },
    ];
    holds_on_both_sides(bounds);
}

/// Runs and translates each ARM64 bound on both sides, and states every side of every place at once, so one run names
/// each place that does not hold.
fn holds_on_both_sides<const N: usize>(bounds: [Arm64Bound; N]) {
    let mut got = Vec::new();
    let mut want = Vec::new();
    for bound in bounds {
        assert_eq!(
            (bound.untested - bound.tested).abs(),
            bound.step,
            "{}: the untested value is a step past the tested one",
            bound.place
        );
        for (value, end) in [bound.tested, bound.untested].into_iter().zip(bound.ends) {
            let code = (bound.code)(value);
            let start = (bound.start)(value);
            let (stopped, _, machine) = run_from(&code, &full(&start.writable), start.x4, start.sp);
            let ran = (
                checked_arm64(&code),
                stopped,
                machine.count(Reason::LeftToAddress),
            );
            got.push((bound.place, value, ran));
            want.push((bound.place, value, end));
        }
    }
    assert_eq!(
        got, want,
        "at each place and value: the accesses checked alone and the frame and group checks, the stop, and the times \
         it left to code that checks every access"
    );
}

/// Where two ways meet, on ARM64: kept apart from the other places, since a meeting that moves a bound by a byte never
/// settles where two ways meet, while every other place states its value.
#[test]
fn every_frame_bound_holds_where_two_ways_meet_arm64() {
    let fine = Stopped::Finished(0);
    holds_on_both_sides([Arm64Bound {
        place: "two ways' frames meet in a byte, or only touch: a frame known, or nothing",
        code: |up| {
            let up = up as u32;
            assembled(|ops| {
                ways(
                    ops,
                    |ops| stack_down(ops, 32),
                    |ops| {
                        stack_down(ops, 32);
                        stack_down(ops, 17 << SHIFTED_IMMEDIATE);
                        stack_up(ops, 16 << SHIFTED_IMMEDIATE);
                        stack_up(ops, (1 << SHIFTED_IMMEDIATE) - up);
                    },
                );
                load_byte_at_sp(ops, 31);
            })
        },
        start: |up| from_stack(32 + up, &[page(0)]),
        tested: 31,
        untested: 32,
        step: 1,
        ends: [((0, 2), fine, 0), ((1, 2), fine, 0)],
    }]);
}

/// `movz x5, #4`, then a loop of `body`, `subs x5, x5, #1` and `b.ne` back: four turns, then an exit.
fn four_turns(body: fn(&mut Ops)) -> Vec<u8> {
    loop_of(&[body], count_down_back)
}

/// `movz x5, #4`, then a loop of one block for each of `blocks`, each but the last ending with a jump to the next and
/// the last going back as `back` does, then an exit.
fn loop_of(blocks: &[fn(&mut Ops)], back: fn(&mut Ops, DynamicLabel)) -> Vec<u8> {
    assembled(|ops| {
        let top = ops.new_dynamic_label();
        dynasm!(ops ; .arch aarch64 ; movz x5, #4 ; =>top);
        let (last, before) = blocks.split_last().expect("a loop has a block");
        for block in before {
            let next = ops.new_dynamic_label();
            block(ops);
            dynasm!(ops ; .arch aarch64 ; b =>next ; =>next);
        }
        last(ops);
        back(ops, top);
    })
}

/// `subs x5, x5, #1` and `b.ne` to `top`: x5 counted down and compared in one block, so four turns from 4.
fn count_down_back(ops: &mut Ops, top: DynamicLabel) {
    dynasm!(ops ; .arch aarch64 ; subs x5, x5, #1 ; b.ne =>top);
}

/// `cmp x5, #0` and `b.ne` to `top`: x5 compared where an earlier block counts it down.
fn compare_back(ops: &mut Ops, top: DynamicLabel) {
    dynasm!(ops ; .arch aarch64 ; cmp x5, #0 ; b.ne =>top);
}

/// `movz x5, #4`, then a loop whose top block runs `top_body` and leaves when x5 is 0 (`cmp x5, #0`, `b.eq` out), then
/// one block for each of `blocks`, each ending with a jump to the next, then a last block of `sub x5, x5, #1` and a jump
/// back to the top: the top runs five times, the other blocks four, then an exit.
fn leaves_at_its_top(top_body: fn(&mut Ops), blocks: &[fn(&mut Ops)]) -> Vec<u8> {
    assembled(|ops| {
        let (top, out) = (ops.new_dynamic_label(), ops.new_dynamic_label());
        dynasm!(ops ; .arch aarch64 ; movz x5, #4 ; =>top);
        top_body(ops);
        dynasm!(ops ; .arch aarch64 ; cmp x5, #0 ; b.eq =>out);
        for block in blocks {
            let next = ops.new_dynamic_label();
            block(ops);
            dynasm!(ops ; .arch aarch64 ; b =>next ; =>next);
        }
        dynasm!(ops ; .arch aarch64 ; sub x5, x5, #1 ; b =>top ; =>out);
    })
}

/// [`four_turns`] of `body` run for size from x4 `x4` bytes from [`STACK`], with the pages of `writable` reading and
/// writing: how it stopped, and the times the proof that its accesses are allowed failed at its entry.
fn proven_run(body: fn(&mut Ops), x4: i64, writable: &[Range<u64>]) -> (Stopped, u64) {
    proven(&four_turns(body), x4, writable)
}

/// `code` run for size from x4 `x4` bytes from [`STACK`], with the pages of `writable` reading and writing: how it
/// stopped, and the times the proof that a loop's accesses are allowed failed at its entry.
fn proven(code: &[u8], x4: i64, writable: &[Range<u64>]) -> (Stopped, u64) {
    proven_for(Optimise::Size, code, x4, writable)
}

/// [`proven`] with `code` translated for `optimise`.
fn proven_for(optimise: Optimise, code: &[u8], x4: i64, writable: &[Range<u64>]) -> (Stopped, u64) {
    let setup = Setup {
        look_ahead: LookAhead::Full,
        optimise,
        writable,
        count: false,
    };
    let (stopped, _, machine) = run(code, &setup, STACK.wrapping_add_signed(x4));
    (stopped, machine.count(Reason::LoopNotProven))
}

/// Every bound of the bytes a loop's proof covers, from where its access is placed (its displacement and a write back
/// before it), the turn its moving base has taken no step in, and the first and last turns, tests exactly the bytes its
/// four turns touch: with the first byte past them on a page that allows nothing the proof holds and the copy without
/// checks runs, and a byte further the proof fails, so the copy with checks runs and the access faults exactly.
#[test]
fn every_proven_region_bound_tests_exactly_its_bytes() {
    let bounds = [
        EmittedBound {
            place: "a load that moves its base after it (post-index): the last turn's last byte",
            run: |x4| {
                proven_run(
                    |ops| dynasm!(ops ; .arch aarch64 ; ldr x2, [x4], #8),
                    x4,
                    &[page(-1)],
                )
            },
            tested: -32,
            untested: -31,
            ends: [(Stopped::Finished(0), 0), (read_fault(STACK), 1)],
        },
        EmittedBound {
            place: "a load that moves its base after it (post-index): the first turn's first byte",
            run: |x4| {
                proven_run(
                    |ops| dynasm!(ops ; .arch aarch64 ; ldr x2, [x4], #8),
                    x4,
                    &[page(0)],
                )
            },
            tested: 0,
            untested: -1,
            ends: [(Stopped::Finished(0), 0), (read_fault(STACK - 1), 1)],
        },
        EmittedBound {
            place: "a load that moves its base first (pre-index): the last turn's last byte",
            run: |x4| {
                proven_run(
                    |ops| dynasm!(ops ; .arch aarch64 ; ldr x2, [x4, #8]!),
                    x4,
                    &[page(-1)],
                )
            },
            tested: -40,
            untested: -39,
            ends: [(Stopped::Finished(0), 0), (read_fault(STACK), 1)],
        },
        EmittedBound {
            place: "a load that moves its base first (pre-index): the first turn's first byte",
            run: |x4| {
                proven_run(
                    |ops| dynasm!(ops ; .arch aarch64 ; ldr x2, [x4, #8]!),
                    x4,
                    &[page(0)],
                )
            },
            tested: -8,
            untested: -9,
            ends: [(Stopped::Finished(0), 0), (read_fault(STACK - 1), 1)],
        },
        EmittedBound {
            place: "a load after its base moves in the turn: the last turn's last byte",
            run: |x4| {
                proven_run(
                    |ops| dynasm!(ops ; .arch aarch64 ; add x4, x4, #8 ; ldr x2, [x4]),
                    x4,
                    &[page(-1)],
                )
            },
            tested: -40,
            untested: -39,
            ends: [(Stopped::Finished(0), 0), (read_fault(STACK), 1)],
        },
        EmittedBound {
            place: "a load after its base moves in the turn: the first turn's first byte",
            run: |x4| {
                proven_run(
                    |ops| dynasm!(ops ; .arch aarch64 ; add x4, x4, #8 ; ldr x2, [x4]),
                    x4,
                    &[page(0)],
                )
            },
            tested: -8,
            untested: -9,
            ends: [(Stopped::Finished(0), 0), (read_fault(STACK - 1), 1)],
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
                "{} from x4 at {value}: the stop and the times the proof failed",
                bound.place
            );
        }
    }
}

/// A loop of several blocks with one access through x4 that the proof covers, and its bounds: the x4 at which the last
/// byte the proof covers is the one below [`STACK`], with how a run from a byte higher stops; and the x4 at which the
/// first byte it covers is [`STACK`].
struct StepsBound {
    place: &'static str,
    code: fn() -> Vec<u8>,
    last: i64,
    past_the_last: Stopped,
    first: i64,
}

/// `movz x5, #4`, then a loop of four blocks: a top that goes to `odd` when x5 is odd, else on to a block of `ldr x2,
/// [x4]` and a jump to `join`; `odd` moves x4 up by 8 and falls through to `join`, which counts x5 down and goes back.
/// Neither the load nor the move comes before the other in every turn: the turns load at x4, move it, load at x4 + 8 and
/// move it.
fn two_ways_in_a_turn() -> Vec<u8> {
    assembled(|ops| {
        let (top, odd, join) = (
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
        );
        dynasm!(ops ; .arch aarch64
            ; movz x5, #4
            ; =>top
            ; tbnz x5, #0, =>odd
            ; ldr x2, [x4]
            ; b =>join
            ; =>odd
            ; add x4, x4, #8
            ; =>join
            ; subs x5, x5, #1
            ; b.ne =>top
        )
    })
}

/// Every arm of the rule for how many steps a moving register has taken where it is read, in a loop of two and of three
/// blocks (the block that moves it comes first in every turn, comes last, or neither), for an access's base and for the
/// counter of the turns, tests exactly the bytes the loop's turns touch: with the first byte past the proven ones on a
/// page that allows nothing the proof holds and the copy without checks runs, and a byte further it fails, so the copy
/// with checks runs and an access there faults exactly. Where neither block comes first, the proof covers every turn's
/// address with the step taken and not taken (from x4 to x4 + 4 * 8 for four turns), more than the turns touch.
#[test]
fn every_steps_bound_of_a_loop_of_several_blocks_tests_exactly_its_bytes() {
    let finished = Stopped::Finished(0);
    let bounds = [
        StepsBound {
            place: "two blocks, the base moved in the first and read in the second",
            code: || {
                loop_of(
                    &[
                        |ops| dynasm!(ops ; .arch aarch64 ; add x4, x4, #8),
                        |ops| dynasm!(ops ; .arch aarch64 ; ldr x2, [x4]),
                    ],
                    count_down_back,
                )
            },
            last: -40,
            past_the_last: read_fault(STACK),
            first: -8,
        },
        StepsBound {
            place: "three blocks, the base moved in the first and read in the third",
            code: || {
                loop_of(
                    &[
                        |ops| dynasm!(ops ; .arch aarch64 ; add x4, x4, #8),
                        |ops| dynasm!(ops ; .arch aarch64 ; nop),
                        |ops| dynasm!(ops ; .arch aarch64 ; ldr x2, [x4]),
                    ],
                    count_down_back,
                )
            },
            last: -40,
            past_the_last: read_fault(STACK),
            first: -8,
        },
        StepsBound {
            place: "two blocks, the base read in the first and moved in the second",
            code: || {
                loop_of(
                    &[
                        |ops| dynasm!(ops ; .arch aarch64 ; ldr x2, [x4]),
                        |ops| dynasm!(ops ; .arch aarch64 ; add x4, x4, #8),
                    ],
                    count_down_back,
                )
            },
            last: -32,
            past_the_last: read_fault(STACK),
            first: 0,
        },
        StepsBound {
            place: "three blocks, the base read in the first and moved in the third",
            code: || {
                loop_of(
                    &[
                        |ops| dynasm!(ops ; .arch aarch64 ; ldr x2, [x4]),
                        |ops| dynasm!(ops ; .arch aarch64 ; nop),
                        |ops| dynasm!(ops ; .arch aarch64 ; add x4, x4, #8),
                    ],
                    count_down_back,
                )
            },
            last: -32,
            past_the_last: read_fault(STACK),
            first: 0,
        },
        StepsBound {
            place: "two blocks, the counter moved in the first and compared in the second",
            code: || {
                loop_of(
                    &[
                        |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #1 ; ldr x2, [x4], #8),
                        |_| {},
                    ],
                    compare_back,
                )
            },
            last: -32,
            past_the_last: read_fault(STACK),
            first: 0,
        },
        StepsBound {
            place: "three blocks, the counter moved in the first and compared in the third",
            code: || {
                loop_of(
                    &[
                        |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #1),
                        |ops| dynasm!(ops ; .arch aarch64 ; ldr x2, [x4], #8),
                        |_| {},
                    ],
                    compare_back,
                )
            },
            last: -32,
            past_the_last: read_fault(STACK),
            first: 0,
        },
        StepsBound {
            place: "two blocks, the counter compared in the first and moved in the second",
            code: || leaves_at_its_top(|ops| dynasm!(ops ; .arch aarch64 ; ldr x2, [x4], #8), &[]),
            last: -40,
            past_the_last: read_fault(STACK),
            first: 0,
        },
        StepsBound {
            place: "three blocks, the counter compared in the first and moved in the third",
            code: || {
                leaves_at_its_top(
                    |ops| dynasm!(ops ; .arch aarch64 ; ldr x2, [x4], #8),
                    &[|ops| dynasm!(ops ; .arch aarch64 ; nop)],
                )
            },
            last: -40,
            past_the_last: read_fault(STACK),
            first: 0,
        },
        StepsBound {
            place: "four blocks, the base read on one way of the turn and moved on the other",
            code: two_ways_in_a_turn,
            last: -40,
            past_the_last: finished,
            first: 0,
        },
    ];
    for bound in bounds {
        let code = (bound.code)();
        let sides = [
            (bound.last, page(-1), (finished, 0)),
            (bound.last + 1, page(-1), (bound.past_the_last, 1)),
            (bound.first, page(0), (finished, 0)),
            (bound.first - 1, page(0), (read_fault(STACK - 1), 1)),
        ];
        for (x4, writable, end) in sides {
            assert_eq!(
                proven(&code, x4, &[writable]),
                end,
                "{} from x4 at {x4}: the stop and the times the proof failed",
                bound.place
            );
        }
    }
}

/// `movz x5, #4`, then a loop whose top loads at x4 and moves it up by 8 (`ldr x2, [x4], #8`) and leaves when x5 is 0;
/// a second block goes back to the top while bit 3 of x4 is set, and a third counts x5 down and goes back. From
/// [`STACK`] less 40 the turns load at 8 byte steps and count down on every second turn from the first, so the sixth
/// load is at [`STACK`].
fn counted_on_one_way_back() -> Vec<u8> {
    assembled(|ops| {
        let (top, out) = (ops.new_dynamic_label(), ops.new_dynamic_label());
        dynasm!(ops ; .arch aarch64
            ; movz x5, #4
            ; =>top
            ; ldr x2, [x4], #8
            ; cmp x5, #0
            ; b.eq =>out
            ; tbnz x4, #3, =>top
            ; sub x5, x5, #1
            ; b =>top
            ; =>out
        )
    })
}

/// A counter that one way back to the top skips does not count the turns, so the loop gets no proof and every access is
/// checked: from [`STACK`] less 40 with only the page below [`STACK`] allowed, the sixth load faults at [`STACK`] and no
/// proof was tried.
#[test]
fn a_counter_one_way_back_skips_bounds_no_turns() {
    assert_eq!(
        proven(&counted_on_one_way_back(), -40, &[page(-1)]),
        (read_fault(STACK), 0),
        "the stop and the times the proof failed"
    );
}

/// A loop and the runs of it a test states.
///
/// A loop and runs of it: from each x4, with the one page given (as [`page`] counts) reading and writing, how the run
/// stops and the times the proof failed.
struct StatedRuns {
    place: &'static str,
    code: Vec<u8>,
    runs: Vec<(i64, i64, (Stopped, u64))>,
}

/// The runs a byte inside and a byte outside each bound of the bytes a loop's turns touch.
///
/// The runs at both bounds of the bytes a loop's turns touch, when `failed` is 1 for a loop whose proof covers exactly
/// them and 0 for one with no proof: from `last` (the last byte touched is the one below [`STACK`]) the run finishes, a
/// byte higher an access faults at [`STACK`]; from `first` (the first byte touched is [`STACK`]) the run finishes, a
/// byte lower an access faults at the byte below [`STACK`].
fn at_both_bounds(last: i64, first: i64, failed: u64) -> Vec<(i64, i64, (Stopped, u64))> {
    let finished = Stopped::Finished(0);
    vec![
        (last, -1, (finished, 0)),
        (last + 1, -1, (read_fault(STACK), failed)),
        (first, 0, (finished, 0)),
        (first - 1, 0, (read_fault(STACK - 1), failed)),
    ]
}

/// Runs every loop as its runs state, translated for size.
///
/// Runs every loop of `loops` as its runs state, all of them before one comparison, so that a failure lists every run
/// that differs: each as its place, its x4, and its stop with the times the proof failed.
fn runs_as_stated(loops: Vec<StatedRuns>) {
    runs_as_stated_for(Optimise::Size, loops);
}

/// [`runs_as_stated`] with the loops translated for `optimise`.
fn runs_as_stated_for(optimise: Optimise, loops: Vec<StatedRuns>) {
    let mut got = Vec::new();
    let mut stated = Vec::new();
    for laid_out in loops {
        for (x4, at, end) in laid_out.runs {
            let ran = proven_for(optimise, &laid_out.code, x4, &[page(at)]);
            got.push((laid_out.place, x4, ran));
            stated.push((laid_out.place, x4, end));
        }
    }
    assert_eq!(got, stated, "the stop and the times the proof failed");
}

/// A loop whose base move is placed after the access it comes before.
///
/// `movz x5, #4` and a jump to a block placed last that moves x4 up by 8 and jumps back to a block placed before it,
/// which loads at x4 (`ldr x2, [x4]`), counts x5 down and goes back to the move while it is not 0: the move comes first
/// in every turn although it is placed after the load, so the four loads are at x4 + 8 to x4 + 32.
fn moved_in_a_block_placed_after_its_access() -> Vec<u8> {
    assembled(|ops| {
        let (access, change, out) = (
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
        );
        dynasm!(ops ; .arch aarch64
            ; movz x5, #4
            ; b =>change
            ; =>access
            ; ldr x2, [x4]
            ; subs x5, x5, #1
            ; b.ne =>change
            ; b =>out
            ; =>change
            ; add x4, x4, #8
            ; b =>access
            ; =>out
        )
    })
}

/// A loop whose access is placed after the base move it comes before.
///
/// `movz x5, #4` and a jump to a block placed last that loads at x4 and jumps back to a block placed before it, which
/// moves x4 up by 8, counts x5 down and goes back to the load while it is not 0: the load comes first in every turn
/// although it is placed after the move, so the four loads are at x4 to x4 + 24.
fn access_in_a_block_placed_after_its_move() -> Vec<u8> {
    assembled(|ops| {
        let (access, change, out) = (
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
        );
        dynasm!(ops ; .arch aarch64
            ; movz x5, #4
            ; b =>access
            ; =>change
            ; add x4, x4, #8
            ; subs x5, x5, #1
            ; b.ne =>access
            ; b =>out
            ; =>access
            ; ldr x2, [x4]
            ; b =>change
            ; =>out
        )
    })
}

/// A loop of two ways in a turn with the way that moves the base placed first.
///
/// [`two_ways_in_a_turn`] with the block that moves x4 placed first, before the top: the turns still load at x4, move
/// it, load at x4 + 8 and move it, and neither the load nor the move comes before the other in every turn.
fn two_ways_in_a_turn_moved_first() -> Vec<u8> {
    assembled(|ops| {
        let (top, odd, join) = (
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
        );
        dynasm!(ops ; .arch aarch64
            ; movz x5, #4
            ; b =>top
            ; =>odd
            ; add x4, x4, #8
            ; b =>join
            ; =>top
            ; tbnz x5, #0, =>odd
            ; ldr x2, [x4]
            ; =>join
            ; subs x5, x5, #1
            ; b.ne =>top
        )
    })
}

/// Count laid out last, compared first.
///
/// `movz x5, #4` and a jump to a block placed last that counts x5 down and jumps back to a block placed before it,
/// which loads at x4 and moves it up by 8 (`ldr x2, [x4], #8`) and goes back while x5 is not 0: the count comes before
/// the comparison in every turn although it is placed after it, so the loop turns four times.
fn counted_in_a_block_placed_after_its_comparison() -> Vec<u8> {
    assembled(|ops| {
        let (compare, change, out) = (
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
        );
        dynasm!(ops ; .arch aarch64
            ; movz x5, #4
            ; b =>change
            ; =>compare
            ; ldr x2, [x4], #8
            ; cmp x5, #0
            ; b.ne =>change
            ; b =>out
            ; =>change
            ; sub x5, x5, #1
            ; b =>compare
            ; =>out
        )
    })
}

/// A loop whose comparison is placed after the count it comes before.
///
/// `movz x5, #4`, then a top that loads at x4 and moves it up by 8 and jumps to a block placed last, which leaves when
/// x5 is 0 and otherwise jumps back to a block placed between them that counts x5 down and goes to the top: the
/// comparison comes before the count in every turn although it is placed after it, so the top runs five times.
fn compared_in_a_block_placed_after_its_count() -> Vec<u8> {
    assembled(|ops| {
        let (top, change, compare, out) = (
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
        );
        dynasm!(ops ; .arch aarch64
            ; movz x5, #4
            ; =>top
            ; ldr x2, [x4], #8
            ; b =>compare
            ; =>change
            ; sub x5, x5, #1
            ; b =>top
            ; =>compare
            ; cmp x5, #0
            ; b.eq =>out
            ; b =>change
            ; =>out
        )
    })
}

/// A loop whose count is on its only way back, placed first.
///
/// `movz x5, #4` and a jump to the top, placed after the only way back, which counts x5 down and jumps to the top; the
/// top loads at x4 and moves it up by 8 and goes to the way back while x5 is not 0: the comparison comes before the
/// count in every turn, so the top runs five times.
fn counted_on_a_way_back_placed_first() -> Vec<u8> {
    assembled(|ops| {
        let (top, change) = (ops.new_dynamic_label(), ops.new_dynamic_label());
        dynasm!(ops ; .arch aarch64
            ; movz x5, #4
            ; b =>top
            ; =>change
            ; sub x5, x5, #1
            ; b =>top
            ; =>top
            ; ldr x2, [x4], #8
            ; cmp x5, #0
            ; b.ne =>change
        )
    })
}

/// A loop whose count is placed after its only way back.
///
/// `movz x5, #4` and a jump to the top, placed after the only way back, which is a jump to the top alone; the top loads
/// at x4 and moves it up by 8 and leaves when x5 is 0, and a block after it counts x5 down and jumps to the way back:
/// the count, placed after the way back, comes on every way back, so the top runs five times.
fn counted_after_a_way_back_placed_first() -> Vec<u8> {
    assembled(|ops| {
        let (back, top, out) = (
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
        );
        dynasm!(ops ; .arch aarch64
            ; movz x5, #4
            ; b =>top
            ; =>back
            ; b =>top
            ; =>top
            ; ldr x2, [x4], #8
            ; cmp x5, #0
            ; b.eq =>out
            ; sub x5, x5, #1
            ; b =>back
            ; =>out
        )
    })
}

/// Count laid out ahead of a skipping return path.
///
/// [`counted_on_one_way_back`] with the way back that counts x5 down placed first, before the top: the top loads at x4
/// and moves it up by 8 and leaves when x5 is 0, a block after it goes back to the top while bit 3 of x4 is set, and
/// otherwise jumps to the count. The count is placed before the way back that skips it, and the loop has no proof.
fn counted_on_one_way_back_placed_first() -> Vec<u8> {
    assembled(|ops| {
        let (change, top, out) = (
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
        );
        dynasm!(ops ; .arch aarch64
            ; movz x5, #4
            ; b =>top
            ; =>change
            ; sub x5, x5, #1
            ; b =>top
            ; =>top
            ; ldr x2, [x4], #8
            ; cmp x5, #0
            ; b.eq =>out
            ; tbnz x4, #3, =>top
            ; b =>change
            ; =>out
        )
    })
}

/// A loop whose counting exit is placed before a way back that skips it.
///
/// `movz x5, #4` and a jump to the top, placed after a block that counts x5 down and goes back to the top while it is
/// not 0; the top loads at x4 and moves it up by 8, goes back to itself while bit 3 of x4 is set and otherwise jumps to
/// the count. The counting exit is placed first but is not on the top's own way back, and the loop has no proof.
fn counting_exit_placed_before_a_way_back_that_skips_it() -> Vec<u8> {
    assembled(|ops| {
        let (exit, top, out) = (
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
        );
        dynasm!(ops ; .arch aarch64
            ; movz x5, #4
            ; b =>top
            ; =>exit
            ; sub x5, x5, #1
            ; cmp x5, #0
            ; b.ne =>top
            ; b =>out
            ; =>top
            ; ldr x2, [x4], #8
            ; tbnz x4, #3, =>top
            ; b =>exit
            ; =>out
        )
    })
}

/// A loop whose counting exit is placed after a way back that skips it.
///
/// `movz x5, #4`, then a top that loads at x4 and moves it up by 8 and goes back to itself while bit 3 of x4 is set,
/// then a block that counts x5 down and goes back to the top while it is not 0: the counting exit is not on the top's
/// own way back, and the loop has no proof.
fn counting_exit_placed_after_a_way_back_that_skips_it() -> Vec<u8> {
    assembled(|ops| {
        let top = ops.new_dynamic_label();
        dynasm!(ops ; .arch aarch64
            ; movz x5, #4
            ; =>top
            ; ldr x2, [x4], #8
            ; tbnz x4, #3, =>top
            ; sub x5, x5, #1
            ; cmp x5, #0
            ; b.ne =>top
        )
    })
}

/// A loop counted on one way of its turn, placed before the comparison.
///
/// `movz x5, #4`, then a top that skips a count of x5 down while bit 3 of x4 is clear, then a block that loads at x4
/// and moves it up by 8 and goes back while x5 is not 0: the count is placed before the comparison but comes only in
/// some turns, and the loop has no proof.
fn counted_on_one_way_placed_before_its_comparison() -> Vec<u8> {
    assembled(|ops| {
        let (top, compare) = (ops.new_dynamic_label(), ops.new_dynamic_label());
        dynasm!(ops ; .arch aarch64
            ; movz x5, #4
            ; =>top
            ; tbz x4, #3, =>compare
            ; sub x5, x5, #1
            ; =>compare
            ; ldr x2, [x4], #8
            ; cmp x5, #0
            ; b.ne =>top
        )
    })
}

/// Count on one path, laid out last.
///
/// [`counted_on_one_way_placed_before_its_comparison`] with the count placed last, after the comparison, reached by a
/// jump while bit 3 of x4 is set and jumping back to the comparison: the turns run as there, and the loop has no proof.
fn counted_on_one_way_placed_after_its_comparison() -> Vec<u8> {
    assembled(|ops| {
        let (top, compare, change, out) = (
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
        );
        dynasm!(ops ; .arch aarch64
            ; movz x5, #4
            ; =>top
            ; tbz x4, #3, =>compare
            ; b =>change
            ; =>compare
            ; ldr x2, [x4], #8
            ; cmp x5, #0
            ; b.ne =>top
            ; b =>out
            ; =>change
            ; sub x5, x5, #1
            ; b =>compare
            ; =>out
        )
    })
}

/// Steps follow execution order, never layout.
///
/// The rule for how many steps a moving register has taken where it is read goes by which block comes first in every
/// turn, never by which is placed first: in loops whose blocks are placed in an order that differs from the order the
/// turn runs them, for an access's base (the move placed after the access it comes before, the access placed after the
/// move it comes before, and neither first with the move placed first), for the counter at the counting exit (the count
/// placed after the comparison it comes before, the comparison placed after the count it comes before, and the only way
/// back placed first), for the rule that the count comes on every way back (placed after a way back, and placed before
/// a way back that skips it), for the rule that the counting exit is on every way back (placed before and after a way
/// back that skips it), and for a count on only one way of the turn (placed before and after the comparison), the proof
/// covers exactly the bytes the turns touch, or covers more where neither block comes first, or is not made. From
/// [`STACK`] less 40 and less 48 with only the page below allowed, the loops with no proof load at [`STACK`] on their
/// last turn, checked, and fault there.
#[test]
fn every_steps_rule_use_goes_by_the_turn_not_by_the_placing() {
    let finished = Stopped::Finished(0);
    let unproven = || {
        vec![
            (-40, -1, (read_fault(STACK), 0)),
            (-48, -1, (read_fault(STACK), 0)),
        ]
    };
    runs_as_stated(vec![
        StatedRuns {
            place: "the base moved in a block placed after the access it comes before",
            code: moved_in_a_block_placed_after_its_access(),
            runs: at_both_bounds(-40, -8, 1),
        },
        StatedRuns {
            place: "the base read in a block placed after the move it comes before",
            code: access_in_a_block_placed_after_its_move(),
            runs: at_both_bounds(-32, 0, 1),
        },
        StatedRuns {
            place: "the base read on one way of the turn and moved on the other, the move placed first",
            code: two_ways_in_a_turn_moved_first(),
            runs: vec![
                (-40, -1, (finished, 0)),
                (-39, -1, (finished, 1)),
                (0, 0, (finished, 0)),
                (-1, 0, (read_fault(STACK - 1), 1)),
            ],
        },
        StatedRuns {
            place: "the counter moved in a block placed after the comparison it comes before",
            code: counted_in_a_block_placed_after_its_comparison(),
            runs: at_both_bounds(-32, 0, 1),
        },
        StatedRuns {
            place: "the counter compared in a block placed after the count it comes before",
            code: compared_in_a_block_placed_after_its_count(),
            runs: at_both_bounds(-40, 0, 1),
        },
        StatedRuns {
            place: "the counter moved on the only way back, placed first",
            code: counted_on_a_way_back_placed_first(),
            runs: at_both_bounds(-40, 0, 1),
        },
        StatedRuns {
            place: "the counter moved in a block placed after the only way back",
            code: counted_after_a_way_back_placed_first(),
            runs: at_both_bounds(-40, 0, 1),
        },
        StatedRuns {
            place: "the counter moved in a block placed before a way back that skips it",
            code: counted_on_one_way_back_placed_first(),
            runs: unproven(),
        },
        StatedRuns {
            place: "the counting exit placed before a way back that skips it",
            code: counting_exit_placed_before_a_way_back_that_skips_it(),
            runs: unproven(),
        },
        StatedRuns {
            place: "the counting exit placed after a way back that skips it",
            code: counting_exit_placed_after_a_way_back_that_skips_it(),
            runs: unproven(),
        },
        StatedRuns {
            place: "the counter moved on one way of the turn, placed before the comparison",
            code: counted_on_one_way_placed_before_its_comparison(),
            runs: unproven(),
        },
        StatedRuns {
            place: "the counter moved on one way of the turn, placed after the comparison",
            code: counted_on_one_way_placed_after_its_comparison(),
            runs: unproven(),
        },
    ]);
}

/// Puts `start` in x5.
///
/// x5 set to `start` (`movz`, or `movn` of its complement when it is negative).
fn set_x5(ops: &mut Ops, start: i16) {
    if start < 0 {
        let complement = u32::from((!start).cast_unsigned());
        dynasm!(ops ; .arch aarch64 ; movn x5, #complement);
    } else {
        let start = u32::from(start.cast_unsigned());
        dynasm!(ops ; .arch aarch64 ; movz x5, #start);
    }
}

/// A loop of one block counted by a comparison of x5 at its end.
///
/// x5 set to `start`, then a loop of one block: `change` (which moves x5 by one), a load at x4 that moves x4 up by 8
/// (`ldr x2, [x4], #8`) and `compare` (a comparison of x5 and a branch back to the top under it), then an exit.
fn counted_by_a_comparison(
    start: i16,
    change: fn(&mut Ops),
    compare: fn(&mut Ops, DynamicLabel),
) -> Vec<u8> {
    assembled(|ops| {
        let top = ops.new_dynamic_label();
        set_x5(ops, start);
        dynasm!(ops ; .arch aarch64 ; =>top);
        change(ops);
        dynasm!(ops ; .arch aarch64 ; ldr x2, [x4], #8);
        compare(ops, top);
    })
}

/// A loop left by a comparison of x5 at its top and counted after it.
///
/// x5 set to `start`, then a loop whose top loads at x4 and moves it up by 8 and leaves under `leave` (a comparison of
/// x5 and a branch out), then a block that runs `change` (which moves x5 by one) and jumps back to the top.
fn left_by_a_comparison_at_its_top(
    start: i16,
    leave: fn(&mut Ops, DynamicLabel),
    change: fn(&mut Ops),
) -> Vec<u8> {
    assembled(|ops| {
        let (top, out) = (ops.new_dynamic_label(), ops.new_dynamic_label());
        set_x5(ops, start);
        dynasm!(ops ; .arch aarch64 ; =>top ; ldr x2, [x4], #8);
        leave(ops, out);
        change(ops);
        dynasm!(ops ; .arch aarch64 ; b =>top ; =>out);
    })
}

/// Every relation of a counting exit, with the count before and after it, gives exactly its turns.
///
/// The counting exit's turns, for each relation a comparison of the counter can go on under (below or above the bound,
/// that bound itself in or out, unsigned and signed, the signed ones with the counter crossing 0), with the count
/// before the comparison in the turn (it reads the counter one step ahead) and after it (no step ahead), cover exactly
/// the bytes the turns touch: four turns from a count before the comparison, five loads from one after it, as the ARM64
/// conditions decide. Steps of 3, whose distance to the bound is not a multiple of the step, give the turns the
/// counter's values in each place's name decide (three or four turns, five loads).
#[test]
fn every_counting_exit_relation_and_step_ahead_tests_exactly_its_turns() {
    let loops = [
        (
            "up by one while below 4, unsigned (b.lo), the count first",
            counted_by_a_comparison(
                0,
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #4 ; b.lo =>top),
            ),
            -32,
        ),
        (
            "up by one while at most 3, unsigned (b.ls), the count first",
            counted_by_a_comparison(
                0,
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #3 ; b.ls =>top),
            ),
            -32,
        ),
        (
            "down by one from 5 while above 1, unsigned (b.hi), the count first",
            counted_by_a_comparison(
                5,
                |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #1 ; b.hi =>top),
            ),
            -32,
        ),
        (
            "down by one from 5 while at least 2, unsigned (b.hs), the count first",
            counted_by_a_comparison(
                5,
                |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #2 ; b.hs =>top),
            ),
            -32,
        ),
        (
            "up by one from -4 while below 0, signed (b.lt), the count first",
            counted_by_a_comparison(
                -4,
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #0 ; b.lt =>top),
            ),
            -32,
        ),
        (
            "down by one from 5 while above 1, signed (b.gt), the count first",
            counted_by_a_comparison(
                5,
                |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #1 ; b.gt =>top),
            ),
            -32,
        ),
        (
            "up by one from -3 while at most 0, signed (b.le), the count first",
            counted_by_a_comparison(
                -3,
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #0 ; b.le =>top),
            ),
            -32,
        ),
        (
            "down by one from 3 while at least 0, signed (b.ge), the count first",
            counted_by_a_comparison(
                3,
                |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #0 ; b.ge =>top),
            ),
            -32,
        ),
        (
            "up by one from -3, leaving at its top above 0, signed (b.gt out), the count after",
            left_by_a_comparison_at_its_top(
                -3,
                |ops, out| dynasm!(ops ; .arch aarch64 ; cmp x5, #0 ; b.gt =>out),
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #1),
            ),
            -40,
        ),
        (
            "down by one from 3, leaving at its top below 0, signed (b.lt out), the count after",
            left_by_a_comparison_at_its_top(
                3,
                |ops, out| dynasm!(ops ; .arch aarch64 ; cmp x5, #0 ; b.lt =>out),
                |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #1),
            ),
            -40,
        ),
        (
            "up by one, leaving at its top at 4 or more, unsigned (b.hs out), the count after",
            left_by_a_comparison_at_its_top(
                0,
                |ops, out| dynasm!(ops ; .arch aarch64 ; cmp x5, #4 ; b.hs =>out),
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #1),
            ),
            -40,
        ),
        (
            "down by one from 4, leaving at its top at 0 or less, unsigned (b.ls out), the count after",
            left_by_a_comparison_at_its_top(
                4,
                |ops, out| dynasm!(ops ; .arch aarch64 ; cmp x5, #0 ; b.ls =>out),
                |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #1),
            ),
            -40,
        ),
        (
            "up by 3 from 0 while below 10, unsigned (b.lo), the count first: 3, 6, 9 go on, 12 stops",
            counted_by_a_comparison(
                0,
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #3),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #10 ; b.lo =>top),
            ),
            -32,
        ),
        (
            "up by 3 from 0 while at most 8, unsigned (b.ls), the count first: 3, 6 go on, 9 stops",
            counted_by_a_comparison(
                0,
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #3),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #8 ; b.ls =>top),
            ),
            -24,
        ),
        (
            "down by 3 from 12 while above 2, unsigned (b.hi), the count first: 9, 6, 3 go on, 0 stops",
            counted_by_a_comparison(
                12,
                |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #3),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #2 ; b.hi =>top),
            ),
            -32,
        ),
        (
            "down by 3 from 12 while at least 4, unsigned (b.hs), the count first: 9, 6 go on, 3 stops",
            counted_by_a_comparison(
                12,
                |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #3),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #4 ; b.hs =>top),
            ),
            -24,
        ),
        (
            "up by 3 from 0, leaving at its top at 10 or more, unsigned (b.hs out), the count after",
            left_by_a_comparison_at_its_top(
                0,
                |ops, out| dynasm!(ops ; .arch aarch64 ; cmp x5, #10 ; b.hs =>out),
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #3),
            ),
            -40,
        ),
        (
            "down by 3 from 12, leaving at its top at 2 or less, unsigned (b.ls out), the count after",
            left_by_a_comparison_at_its_top(
                12,
                |ops, out| dynasm!(ops ; .arch aarch64 ; cmp x5, #2 ; b.ls =>out),
                |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #3),
            ),
            -40,
        ),
    ];
    runs_as_stated(
        loops
            .into_iter()
            .map(|(place, code, last)| StatedRuns {
                place,
                code,
                runs: at_both_bounds(last, 0, 1),
            })
            .collect(),
    );
}

/// A counter whose last compared value would wrap past 0 gets no proof.
///
/// Down by 3 from 5 while above 1, unsigned, at 64 and at 32 bits: the counter is 2 after the first turn, then 2^64 - 1
/// (or 2^32 - 1), still above 1, so the loop does not stop after two turns. Up by 3 from 2^32 - 5 while below 2^32 - 1
/// at 32 bits: 2^32 - 2, then 1, still below. Each proof fails at the entry, and from 16 bytes below [`STACK`] with
/// that page allowed the third load faults, checked, at [`STACK`].
#[test]
fn a_counter_that_would_wrap_gets_no_proof() {
    runs_as_stated(vec![
        StatedRuns {
            place: "down by 3 from 5 while above 1 (b.hi), 64 bits",
            code: counted_by_a_comparison(
                5,
                |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #3),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #1 ; b.hi =>top),
            ),
            runs: vec![(-16, -1, (read_fault(STACK), 1))],
        },
        StatedRuns {
            place: "down by 3 from 5 while above 1 (b.hi), 32 bits",
            code: counted_by_a_comparison(
                5,
                |ops| dynasm!(ops ; .arch aarch64 ; sub w5, w5, #3),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp w5, #1 ; b.hi =>top),
            ),
            runs: vec![(-16, -1, (read_fault(STACK), 1))],
        },
        StatedRuns {
            place: "up by 3 from 2^32 - 5 while below 2^32 - 1 (b.lo), 32 bits",
            code: counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movn w5, #4 ; movn w6, #0),
                |ops| dynasm!(ops ; .arch aarch64 ; add w5, w5, #3),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp w5, w6 ; b.lo =>top),
            ),
            runs: vec![(-16, -1, (read_fault(STACK), 1))],
        },
    ]);
}

/// Puts `x5` in x5 and `x6` in x6, each with a `movz` and three `movk`s.
fn set_x5_and_x6(ops: &mut Ops, x5: u64, x6: u64) {
    let part = |value: u64, n: u32| {
        u32::try_from((value >> (n * u16::BITS)) & u64::from(u16::MAX)).expect("16 bits")
    };
    let (a0, a1, a2, a3) = (part(x5, 0), part(x5, 1), part(x5, 2), part(x5, 3));
    let (b0, b1, b2, b3) = (part(x6, 0), part(x6, 1), part(x6, 2), part(x6, 3));
    dynasm!(ops ; .arch aarch64
        ; movz x5, #a0
        ; movk x5, #a1, lsl #16
        ; movk x5, #a2, lsl #32
        ; movk x5, #a3, lsl #48
        ; movz x6, #b0
        ; movk x6, #b1, lsl #16
        ; movk x6, #b2, lsl #32
        ; movk x6, #b3, lsl #48
    );
}

/// A loop of one block that counts x5 from `start` and compares it with x6, which is `bound`.
///
/// x5 is `start` and x6 `bound` (all 64 bits; a 32-bit count reads their low 32), then each turn runs `count`, a load at
/// x4 that moves x4 up by 8 (`ldr x2, [x4], #8`) and `compare`, a comparison and a branch back to the top under it.
fn counted_from(
    start: u64,
    bound: u64,
    count: fn(&mut Ops),
    compare: fn(&mut Ops, DynamicLabel),
) -> Vec<u8> {
    assembled(|ops| {
        let top = ops.new_dynamic_label();
        set_x5_and_x6(ops, start, bound);
        dynasm!(ops ; .arch aarch64 ; =>top);
        count(ops);
        dynasm!(ops ; .arch aarch64 ; ldr x2, [x4], #8);
        compare(ops, top);
    })
}

/// The largest 64-bit count a proof allows, and the negative of the smallest signed one, as the translator documents.
const LARGEST_64_BIT_COUNT: u64 = 1 << 62;

/// Each end of a counter's domain holds at exactly its value.
///
/// A counter whose value that stops the loop is exactly an end of its domain gets a proof of exactly the bytes its turns
/// touch: at 32 bits 0 and 2^32 - 1 unsigned and -2^31 and 2^31 - 1 signed, at 64 bits the ends the translator
/// documents, 0 and 2^62 unsigned and -2^62 and 2^62 signed. One past an end at 32 bits the counter wraps, to 0, 2^32 -
/// 1, -2^31 or 2^31 - 1, so by ARM64 meaning the loop never stops: from where the turns a proof one past the end would
/// count lie on the allowed page, the proof fails at the entry and the next load faults, checked, at [`STACK`]. One past
/// an end at 64 bits the loop stops as usual but the proof fails at the entry: the loads finish, and from a byte higher
/// the last one faults, checked, at [`STACK`]. A 32-bit unsigned count from below 2^31 to above it, and a signed one
/// from below 0 to above it, are proven as the instructions count them.
#[test]
fn every_domain_end_holds_at_exactly_its_value() {
    let finished = Stopped::Finished(0);
    let never_stops = |x4: i64| vec![(x4, -1, (read_fault(STACK), 1))];
    let refused = vec![(-32, -1, (finished, 1)), (-31, -1, (read_fault(STACK), 1))];
    let up_32: fn(&mut Ops) = |ops| dynasm!(ops ; .arch aarch64 ; add w5, w5, #1);
    let down_32: fn(&mut Ops) = |ops| dynasm!(ops ; .arch aarch64 ; sub w5, w5, #1);
    let up_64: fn(&mut Ops) = |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #1);
    let down_64: fn(&mut Ops) = |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #1);
    let u32_max = u64::from(u32::MAX);
    let s32_max = u64::from(i32::MAX.cast_unsigned());
    let s32_min = u64::from(i32::MIN.cast_unsigned());
    let wide = LARGEST_64_BIT_COUNT;
    let wide_min = wide.wrapping_neg();
    runs_as_stated(vec![
        StatedRuns {
            place: "32 bits unsigned, up by one from 2^32 - 4 while below 2^32 - 1 (b.lo): 2^32 - 1 stops",
            code: counted_from(u32_max - 3, u32_max, up_32, |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp w5, w6 ; b.lo =>top);
            }),
            runs: at_both_bounds(-24, 0, 1),
        },
        StatedRuns {
            place: "32 bits unsigned, up by one from 2^32 - 3 while at most 2^32 - 1 (b.ls): 0 goes on",
            code: counted_from(u32_max - 2, u32_max, up_32, |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp w5, w6 ; b.ls =>top);
            }),
            runs: never_stops(-24),
        },
        StatedRuns {
            place: "32 bits unsigned, down by one from 4 while above 0 (b.hi): 0 stops",
            code: counted_from(4, 0, down_32, |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp w5, w6 ; b.hi =>top);
            }),
            runs: at_both_bounds(-32, 0, 1),
        },
        StatedRuns {
            place: "32 bits unsigned, down by one from 3 while at least 0 (b.hs): 2^32 - 1 goes on",
            code: counted_from(3, 0, down_32, |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp w5, w6 ; b.hs =>top);
            }),
            runs: never_stops(-32),
        },
        StatedRuns {
            place: "32 bits signed, up by one from 2^31 - 4 while below 2^31 - 1 (b.lt): 2^31 - 1 stops",
            code: counted_from(s32_max - 3, s32_max, up_32, |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp w5, w6 ; b.lt =>top);
            }),
            runs: at_both_bounds(-24, 0, 1),
        },
        StatedRuns {
            place: "32 bits signed, up by one from 2^31 - 3 while at most 2^31 - 1 (b.le): -2^31 goes on",
            code: counted_from(s32_max - 2, s32_max, up_32, |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp w5, w6 ; b.le =>top);
            }),
            runs: never_stops(-24),
        },
        StatedRuns {
            place: "32 bits signed, down by one from -2^31 + 4 while above -2^31 (b.gt): -2^31 stops",
            code: counted_from(s32_min + 4, s32_min, down_32, |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp w5, w6 ; b.gt =>top);
            }),
            runs: at_both_bounds(-32, 0, 1),
        },
        StatedRuns {
            place: "32 bits signed, down by one from -2^31 + 3 while at least -2^31 (b.ge): 2^31 - 1 goes on",
            code: counted_from(s32_min + 3, s32_min, down_32, |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp w5, w6 ; b.ge =>top);
            }),
            runs: never_stops(-32),
        },
        StatedRuns {
            place: "64 bits unsigned, up by one from 2^62 - 4 while below 2^62 (b.lo): 2^62 stops",
            code: counted_from(wide - 4, wide, up_64, |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp x5, x6 ; b.lo =>top);
            }),
            runs: at_both_bounds(-32, 0, 1),
        },
        StatedRuns {
            place: "64 bits unsigned, up by one from 2^62 - 3 while below 2^62 + 1 (b.lo): 2^62 + 1 stops",
            code: counted_from(wide - 3, wide + 1, up_64, |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp x5, x6 ; b.lo =>top);
            }),
            runs: refused.clone(),
        },
        StatedRuns {
            place: "64 bits unsigned, down by one from 4 while above 0 (b.hi): 0 stops",
            code: counted_from(4, 0, down_64, |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp x5, x6 ; b.hi =>top);
            }),
            runs: at_both_bounds(-32, 0, 1),
        },
        StatedRuns {
            place: "64 bits unsigned, down by one from 3 while at least 0 (b.hs): 2^64 - 1 goes on",
            code: counted_from(3, 0, down_64, |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp x5, x6 ; b.hs =>top);
            }),
            runs: never_stops(-32),
        },
        StatedRuns {
            place: "64 bits signed, up by one from 2^62 - 4 while below 2^62 (b.lt): 2^62 stops",
            code: counted_from(wide - 4, wide, up_64, |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp x5, x6 ; b.lt =>top);
            }),
            runs: at_both_bounds(-32, 0, 1),
        },
        StatedRuns {
            place: "64 bits signed, up by one from 2^62 - 3 while below 2^62 + 1 (b.lt): 2^62 + 1 stops",
            code: counted_from(wide - 3, wide + 1, up_64, |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp x5, x6 ; b.lt =>top);
            }),
            runs: refused.clone(),
        },
        StatedRuns {
            place: "64 bits signed, down by one from -2^62 + 4 while above -2^62 (b.gt): -2^62 stops",
            code: counted_from(wide_min + 4, wide_min, down_64, |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp x5, x6 ; b.gt =>top);
            }),
            runs: at_both_bounds(-32, 0, 1),
        },
        StatedRuns {
            place: "64 bits signed, down by one from -2^62 + 3 while above -2^62 - 1 (b.gt): -2^62 - 1 stops",
            code: counted_from(wide_min + 3, wide_min - 1, down_64, |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp x5, x6 ; b.gt =>top);
            }),
            runs: refused,
        },
        StatedRuns {
            place: "32 bits unsigned, up by one from 2^31 - 2 while below 2^31 + 2 (b.lo): 2^31 + 2 stops",
            code: counted_from(s32_max - 1, s32_min + 2, up_32, |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp w5, w6 ; b.lo =>top);
            }),
            runs: at_both_bounds(-32, 0, 1),
        },
        StatedRuns {
            place: "32 bits signed, up by one from -2 while below 2 (b.lt): 2 stops",
            code: counted_from(u32_max - 1, 2, up_32, |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp w5, w6 ; b.lt =>top);
            }),
            runs: at_both_bounds(-32, 0, 1),
        },
    ]);
}

/// A 32-bit not-equal count reads its distance to the bound modulo 2^32, every bit of it.
///
/// Up by one from 0 while not 4 (a distance of 3 past the first turn's count, odd) and from 2^32 - 2 while not 2 (the
/// distance wraps past 0) turn four times and get a proof of exactly the bytes the turns touch. Up by one from 0 while
/// not 2^31 + 4 runs 2^31 + 4 turns, far more than the allowed page holds: the proof fails at the entry, and from 32
/// bytes below [`STACK`] the fifth load faults, checked, at [`STACK`].
#[test]
fn a_32_bit_not_equal_count_reads_every_bit_of_its_distance() {
    let up_32: fn(&mut Ops) = |ops| dynasm!(ops ; .arch aarch64 ; add w5, w5, #1);
    let ne: fn(&mut Ops, DynamicLabel) = |ops, top| {
        dynasm!(ops ; .arch aarch64 ; cmp w5, w6 ; b.ne =>top);
    };
    runs_as_stated(vec![
        StatedRuns {
            place: "up by one from 0 while not 4 (b.ne), 32 bits",
            code: counted_from(0, 4, up_32, ne),
            runs: at_both_bounds(-32, 0, 1),
        },
        StatedRuns {
            place: "up by one from 2^32 - 2 while not 2 (b.ne), 32 bits",
            code: counted_from(u64::from(u32::MAX) - 1, 2, up_32, ne),
            runs: at_both_bounds(-32, 0, 1),
        },
        StatedRuns {
            place: "up by one from 0 while not 2^31 + 4 (b.ne), 32 bits",
            code: counted_from(0, (1 << 31) + 4, up_32, ne),
            runs: vec![(-32, -1, (read_fault(STACK), 1))],
        },
    ]);
}

/// A 32-bit count by a register step reads the step's low 32 bits signed.
///
/// w5 from 4, moved each turn by w6, which is 2^32 - 1 (its top half clear), so at 32 bits a step of -1: 3, 2 and 1 go
/// on while above 0 and 0 stops, four turns, and the proof covers exactly the bytes they touch. The same holds for x5
/// moved by all 64 bits of x6 (`add x5, x5, x6`) and compared at 32 bits: its low 32 bits fall by one a turn.
#[test]
fn a_narrow_register_step_counts_as_its_32_bits_signed() {
    let compare: fn(&mut Ops, DynamicLabel) = |ops, top| {
        dynasm!(ops ; .arch aarch64 ; cmp w5, #0 ; b.hi =>top);
    };
    runs_as_stated(vec![
        StatedRuns {
            place: "down from 4 by w6 = 2^32 - 1 while above 0 (b.hi), 32 bits",
            code: counted_from(
                4,
                u64::from(u32::MAX),
                |ops| dynasm!(ops ; .arch aarch64 ; add w5, w5, w6),
                compare,
            ),
            runs: at_both_bounds(-32, 0, 1),
        },
        StatedRuns {
            place: "x5 from 4 by x6 = 2^32 - 1, w5 while above 0 (b.hi)",
            code: counted_from(
                4,
                u64::from(u32::MAX),
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, x6),
                compare,
            ),
            runs: at_both_bounds(-32, 0, 1),
        },
    ]);
}

/// The largest step a proven loop allows, as the translator documents it.
const LARGEST_STEP: u64 = 1 << 24;

/// The most turns a proven loop may run, as the translator documents it.
const MOST_TURNS: u64 = 1 << 32;

/// Puts `x6` in x6 and `x7` in x7, each with a `movz` and three `movk`s.
fn set_x6_and_x7(ops: &mut Ops, x6: u64, x7: u64) {
    let part = |value: u64, n: u32| {
        u32::try_from((value >> (n * u16::BITS)) & u64::from(u16::MAX)).expect("16 bits")
    };
    let (a0, a1, a2, a3) = (part(x6, 0), part(x6, 1), part(x6, 2), part(x6, 3));
    let (b0, b1, b2, b3) = (part(x7, 0), part(x7, 1), part(x7, 2), part(x7, 3));
    dynasm!(ops ; .arch aarch64
        ; movz x6, #a0
        ; movk x6, #a1, lsl #16
        ; movk x6, #a2, lsl #32
        ; movk x6, #a3, lsl #48
        ; movz x7, #b0
        ; movk x7, #b1, lsl #16
        ; movk x7, #b2, lsl #32
        ; movk x7, #b3, lsl #48
    );
}

/// A loop counted by a register step in x6.
///
/// x6 is `step` and x7 four times it, x5 starts at 0 (`up`) or at x7, and each turn moves x5 by x6 (`add` up, `sub`
/// down), loads at x4 and moves x4 up by 8, then runs `compare`.
fn counted_by_x6(step: u64, up: bool, compare: fn(&mut Ops, DynamicLabel)) -> Vec<u8> {
    assembled(|ops| {
        let top = ops.new_dynamic_label();
        set_x6_and_x7(ops, step, 4 * step);
        if up {
            dynasm!(ops ; .arch aarch64 ; movz x5, #0 ; =>top ; add x5, x5, x6);
        } else {
            dynasm!(ops ; .arch aarch64 ; mov x5, x7 ; =>top ; sub x5, x5, x6);
        }
        dynasm!(ops ; .arch aarch64 ; ldr x2, [x4], #8);
        compare(ops, top);
    })
}

/// A loop of one turn whose load at x4 is followed by a move of x4 by x6, which is `step` (`add` up, `sub` down).
fn one_turn_moved_by_x6(step: u64, up: bool) -> Vec<u8> {
    assembled(|ops| {
        let top = ops.new_dynamic_label();
        set_x6_and_x7(ops, step, 0);
        dynasm!(ops ; .arch aarch64 ; movz x5, #1 ; =>top ; ldr x2, [x4]);
        if up {
            dynasm!(ops ; .arch aarch64 ; add x4, x4, x6);
        } else {
            dynasm!(ops ; .arch aarch64 ; sub x4, x4, x6);
        }
        dynasm!(ops ; .arch aarch64 ; subs x5, x5, #1 ; b.ne =>top);
    })
}

/// A loop whose load at x4 does not move, counted up by one from 0 to x7, which is `bound`, and left at its first turn.
///
/// Each turn loads x2 at x4, counts x5 up by one, compares it with x7 and leaves when it is equal (or, when `below`, at
/// least x7), then leaves when x2 is 0, which it is in these runs, else goes back.
fn counted_to_x7_left_early(bound: u64, below: bool) -> Vec<u8> {
    assembled(|ops| {
        let (top, out) = (ops.new_dynamic_label(), ops.new_dynamic_label());
        set_x6_and_x7(ops, 0, bound);
        dynasm!(ops ; .arch aarch64 ; movz x5, #0 ; =>top ; ldr x2, [x4] ; add x5, x5, #1 ; cmp x5, x7);
        if below {
            dynasm!(ops ; .arch aarch64 ; b.hs =>out);
        } else {
            dynasm!(ops ; .arch aarch64 ; b.eq =>out);
        }
        dynasm!(ops ; .arch aarch64 ; cbz x2, =>out ; b =>top ; =>out);
    })
}

/// Every limit on a step and on the turns holds at exactly its value.
///
/// A counter moved by a register step of exactly the largest step, up or down, under not equal, below and above, turns
/// four times and gets a proof of exactly the bytes the turns touch; a step one more is refused, so the proof fails at
/// the entry and the checked loads fault at [`STACK`]. A base moved by the largest step after its load in a loop of one
/// turn is proven, and by one more refused; either way the one load finishes. A step of 0 is refused for each relation
/// (one turn, which finishes). A loop counted to exactly the most turns is proven, and to one more refused, whether it
/// leaves at an equal count or at one at least the bound; it leaves at its first turn, and its one load finishes.
#[test]
fn every_step_and_turn_limit_holds_at_exactly_its_value() {
    let finished = Stopped::Finished(0);
    let refused = vec![(-32, -1, (finished, 1)), (-31, -1, (read_fault(STACK), 1))];
    type Counted = (&'static str, &'static str, bool, fn(&mut Ops, DynamicLabel));
    let counted: [Counted; 4] = [
        (
            "not equal, up by the largest step",
            "not equal, up by one more",
            true,
            |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp x5, x7 ; b.ne =>top);
            },
        ),
        (
            "not equal, down by the largest step",
            "not equal, down by one more",
            false,
            |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp x5, #0 ; b.ne =>top);
            },
        ),
        (
            "below, up by the largest step (b.lo)",
            "below, up by one more (b.lo)",
            true,
            |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp x5, x7 ; b.lo =>top);
            },
        ),
        (
            "above, down by the largest step (b.hi)",
            "above, down by one more (b.hi)",
            false,
            |ops, top| {
                dynasm!(ops ; .arch aarch64 ; cmp x5, #0 ; b.hi =>top);
            },
        ),
    ];
    let mut loops = Vec::new();
    for (largest, over, up, compare) in counted {
        loops.push(StatedRuns {
            place: largest,
            code: counted_by_x6(LARGEST_STEP, up, compare),
            runs: at_both_bounds(-32, 0, 1),
        });
        loops.push(StatedRuns {
            place: over,
            code: counted_by_x6(LARGEST_STEP + 1, up, compare),
            runs: refused.clone(),
        });
    }
    for up in [true, false] {
        loops.push(StatedRuns {
            place: "a base moved by the largest step",
            code: one_turn_moved_by_x6(LARGEST_STEP, up),
            runs: vec![(-8, -1, (finished, 0))],
        });
        loops.push(StatedRuns {
            place: "a base moved by one more than the largest step",
            code: one_turn_moved_by_x6(LARGEST_STEP + 1, up),
            runs: vec![(-8, -1, (finished, 1))],
        });
    }
    let step_0: [(&'static str, fn(&mut Ops), fn(&mut Ops, DynamicLabel)); 3] = [
        (
            "a step of 0, not equal",
            |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #0),
            |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #4 ; b.ne =>top),
        ),
        (
            "a step of 0, below (b.lo)",
            |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #0),
            |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #4 ; b.lo =>top),
        ),
        (
            "a step of 0, above (b.hi)",
            |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #0),
            |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #4 ; b.hi =>top),
        ),
    ];
    for (place, count, compare) in step_0 {
        loops.push(StatedRuns {
            place,
            code: counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x5, #4),
                count,
                compare,
            ),
            runs: vec![(-8, -1, (finished, 1))],
        });
    }
    for below in [false, true] {
        loops.push(StatedRuns {
            place: "counted to exactly the most turns",
            code: counted_to_x7_left_early(MOST_TURNS, below),
            runs: vec![(0, 0, (finished, 0))],
        });
        loops.push(StatedRuns {
            place: "counted to one more than the most turns",
            code: counted_to_x7_left_early(MOST_TURNS + 1, below),
            runs: vec![(0, 0, (finished, 1))],
        });
    }
    runs_as_stated(loops);
}

/// A counter that never meets its bound, or moves away from it, gets no proof.
///
/// Up by 4 from 0 while not 6, up by one from 0 while not 2^32 + 4 (more turns than a proof allows), down by one from 4
/// while below 10 (it goes on until it wraps past 0), and up by one from 4 while above 2: each proof fails at the entry,
/// and the checked loads fault at [`STACK`].
#[test]
fn a_counter_that_never_meets_its_bound_gets_no_proof() {
    let faults = |x4: i64| vec![(x4, -1, (read_fault(STACK), 1))];
    runs_as_stated(vec![
        StatedRuns {
            place: "up by 4 from 0 while not 6 (b.ne)",
            code: counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x5, #0),
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #4),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #6 ; b.ne =>top),
            ),
            runs: faults(-16),
        },
        StatedRuns {
            place: "up by one from 0 while not 2^32 + 4 (b.ne)",
            code: assembled(|ops| {
                let top = ops.new_dynamic_label();
                set_x6_and_x7(ops, 0, MOST_TURNS + 4);
                dynasm!(ops ; .arch aarch64
                    ; movz x5, #0
                    ; =>top
                    ; add x5, x5, #1
                    ; ldr x2, [x4], #8
                    ; cmp x5, x7
                    ; b.ne =>top
                );
            }),
            runs: faults(-32),
        },
        StatedRuns {
            place: "down by one from 4 while below 10 (b.lo)",
            code: counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x5, #4),
                |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #10 ; b.lo =>top),
            ),
            runs: faults(-8),
        },
        StatedRuns {
            place: "up by one from 4 while above 2 (b.hi)",
            code: counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x5, #4),
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #2 ; b.hi =>top),
            ),
            runs: faults(-8),
        },
    ]);
}

/// Out-of-range counters and bounds are refused.
///
/// Up by 4 from 0, leaving at its top at 2^64 - 1 or more (unsigned, the count after the comparison): the counter never
/// gets there, so the loop does not stop, and from 16 bytes below [`STACK`] the third load faults, checked, at
/// [`STACK`]. Up by one from 2^64 - 5 while below 10 (unsigned): already past, one turn; read as a signed value the
/// counter is -5, outside the values the proof works with, so the proof fails at the entry even from 120 bytes below
/// [`STACK`], where fifteen loads would lie on the allowed page, and the one load finishes.
#[test]
fn a_counter_or_bound_outside_its_domain_gets_no_proof() {
    runs_as_stated(vec![
        StatedRuns {
            place: "up by 4 from 0, leaving at its top at 2^64 - 1 or more (b.hs out)",
            code: assembled(|ops| {
                let (top, out) = (ops.new_dynamic_label(), ops.new_dynamic_label());
                dynasm!(ops ; .arch aarch64
                    ; movz x5, #0
                    ; movn x6, #0
                    ; =>top
                    ; ldr x2, [x4], #8
                    ; cmp x5, x6
                    ; b.hs =>out
                    ; add x5, x5, #4
                    ; b =>top
                    ; =>out
                );
            }),
            runs: vec![(-16, -1, (read_fault(STACK), 1))],
        },
        StatedRuns {
            place: "up by one from 2^64 - 5 while below 10 (b.lo)",
            code: counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movn x5, #4),
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #10 ; b.lo =>top),
            ),
            runs: vec![(-120, -1, (Stopped::Finished(0), 1))],
        },
    ]);
}

/// A counter already past its bound at the entry is proven for one turn only when it is past by less than a step.
///
/// Up by 4 from 0 while below 2 and down by 4 from 4 while above 2 run one turn, and the proof covers exactly its load.
/// Up by one from 5 while below 4, down by one from 1 while above 4, up by 4 from 2 while below 2 and down by 4 from 6
/// while above 6 also run one turn, but are past by a step or more, so the proof fails at the entry; the one load finishes, and a byte higher it faults, checked, at [`STACK`].
#[test]
fn a_counter_past_its_bound_is_proven_only_within_a_step() {
    let finished = Stopped::Finished(0);
    let refused = vec![(-8, -1, (finished, 1)), (-7, -1, (read_fault(STACK), 1))];
    runs_as_stated(vec![
        StatedRuns {
            place: "up by 4 from 0 while below 2 (b.lo)",
            code: counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x5, #0),
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #4),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #2 ; b.lo =>top),
            ),
            runs: at_both_bounds(-8, 0, 1),
        },
        StatedRuns {
            place: "down by 4 from 4 while above 2 (b.hi)",
            code: counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x5, #4),
                |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #4),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #2 ; b.hi =>top),
            ),
            runs: at_both_bounds(-8, 0, 1),
        },
        StatedRuns {
            place: "up by one from 5 while below 4 (b.lo)",
            code: counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x5, #5),
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #4 ; b.lo =>top),
            ),
            runs: refused.clone(),
        },
        StatedRuns {
            place: "up by 4 from 2 while below 2 (b.lo), past by exactly a step",
            code: counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x5, #2),
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #4),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #2 ; b.lo =>top),
            ),
            runs: refused.clone(),
        },
        StatedRuns {
            place: "down by 4 from 6 while above 6 (b.hi), past by exactly a step",
            code: counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x5, #6),
                |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #4),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #6 ; b.hi =>top),
            ),
            runs: refused.clone(),
        },
        StatedRuns {
            place: "down by one from 1 while above 4 (b.hi)",
            code: counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x5, #1),
                |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #4 ; b.hi =>top),
            ),
            runs: refused,
        },
    ]);
}

/// A loop that goes on while its counter equals a value, or moves a register more than once a turn, gets no proof.
///
/// Down by one from 1 while equal to 0 runs two turns; a base and an index that both move add 16 a turn; a base moved
/// in an inner loop that runs twice a turn moves 16 a turn. None of their moving loads has a proof (translated for
/// speed, where a loop with a loop inside it has a copy without checks), so a run whose loads end at the byte below
/// [`STACK`] finishes, and one that starts 8 bytes higher faults, checked, at [`STACK`].
#[test]
fn a_register_that_moves_other_than_once_a_turn_gives_no_proof() {
    let finished = Stopped::Finished(0);
    let ends = |last: i64| {
        vec![
            (last, -1, (finished, 0)),
            (last + 8, -1, (read_fault(STACK), 0)),
        ]
    };
    runs_as_stated_for(
        Optimise::Speed,
        vec![
            StatedRuns {
                place: "down by one from 1 while equal to 0 (b.eq)",
                code: counted_after(
                    |ops| dynasm!(ops ; .arch aarch64 ; movz x5, #1),
                    |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #1),
                    |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #0 ; b.eq =>top),
                ),
                runs: vec![(-16, -1, (finished, 0)), (-8, -1, (read_fault(STACK), 0))],
            },
            StatedRuns {
                place: "a base and an index that both move (ldr x2, [x4, x6, lsl #3])",
                code: assembled(|ops| {
                    let top = ops.new_dynamic_label();
                    dynasm!(ops ; .arch aarch64
                        ; movz x5, #4
                        ; movz x6, #0
                        ; =>top
                        ; ldr x2, [x4, x6, lsl #3]
                        ; add x4, x4, #8
                        ; add x6, x6, #1
                        ; subs x5, x5, #1
                        ; b.ne =>top
                    );
                }),
                runs: ends(-56),
            },
            StatedRuns {
                place: "a base moved in an inner loop that runs twice a turn",
                code: assembled(|ops| {
                    let (top, inner) = (ops.new_dynamic_label(), ops.new_dynamic_label());
                    dynasm!(ops ; .arch aarch64
                        ; movz x5, #4
                        ; =>top
                        ; ldr x2, [x4]
                        ; movz x7, #2
                        ; =>inner
                        ; add x4, x4, #8
                        ; subs x7, x7, #1
                        ; b.ne =>inner
                        ; subs x5, x5, #1
                        ; b.ne =>top
                    );
                }),
                runs: ends(-56),
            },
        ],
    );
}

/// An access whose address lies outside the page table is never proven.
///
/// Four loads at x4, which does not move: from 8 bytes below address 0 (the top of the 64-bit space), from 4 bytes
/// below 2^63, and from 2^44 bytes above and below [`STACK`] (whose page numbers, cut to 32 bits, are the stack's own
/// page, which allows reading), the proof fails at the entry and the first load faults, checked, at its address.
#[test]
fn an_address_outside_the_table_is_never_proven() {
    /// An offset of 2^44 bytes, whose page number cut to 32 bits is 0.
    const FAR: i64 = 1 << 44;
    let code = four_turns(|ops| dynasm!(ops ; .arch aarch64 ; ldr x2, [x4]));
    let from_stack = |address: u64| address.wrapping_sub(STACK).cast_signed();
    let below_0 = 0u64.wrapping_sub(8);
    let below_half = (1 << 63) - 4;
    runs_as_stated(vec![StatedRuns {
        place: "four loads at an address that does not move",
        code,
        runs: vec![
            (from_stack(below_0), 0, (read_fault(below_0), 1)),
            (from_stack(below_half), 0, (read_fault(below_half), 1)),
            (FAR, 0, (read_fault(STACK.wrapping_add_signed(FAR)), 1)),
            (-FAR, 0, (read_fault(STACK.wrapping_add_signed(-FAR)), 1)),
        ],
    }]);
}

/// `code` run for size from x4 at `address` beside a table whose neighbors allow everything.
///
/// Address 0's page allows reading, and every byte between the thread state and the permission table allows
/// everything: how the run stopped, and the times the proof that a loop's accesses are allowed failed at its entry.
fn proven_beside_allowed_bytes(code: &[u8], address: u64) -> (Stopped, u64) {
    let slots = (PAGE_SIZE / Arm64::ALIGN) as u32;
    let mut machine = Machine::<Arm64>::new(MEMORY_BYTES, LOAD, slots, Syscalls::StandIn);
    machine.optimise_for(Optimise::Size);
    machine.set_permissions(
        LOAD..LOAD + PAGE_SIZE,
        Permissions::READ | Permissions::EXECUTE,
    );
    machine.set_permissions(0..PAGE_SIZE, Permissions::READ);
    machine.fill_before_the_table(u8::MAX);
    machine.load(
        code,
        0..code.len() as u64,
        (LOAD, None),
        &[0],
        LookAhead::Full,
    );
    let mut x = [0; 31];
    x[4] = address;
    machine.set_registers(&RegisterBlock {
        x,
        pc: LOAD,
        sp: STACK,
        ..RegisterBlock::ZERO
    });
    let (stopped, _) = machine.run();
    (stopped, machine.count(Reason::LoopNotProven))
}

/// No proof reads a byte outside the table, even where the bytes before it allow everything.
///
/// With every byte between the thread state and the permission table allowing everything and the page at address 0
/// allowing reading, four loads at x4 from 4 bytes below 2^63 (so the last byte is past 2^63, below 0 as a signed
/// number) and from 8 bytes below address 0 still fail the proof at the entry, and the first load faults, checked, at
/// its address; from address 0 itself the proof holds and the loads finish. Four loads that move x4 up by 8 from 16
/// bytes below address 0 (up to the bytes at 0 and 8, which allow reading) fail the proof too, and the first faults,
/// checked, at its address.
#[test]
fn no_proof_reads_beside_the_table() {
    let code = four_turns(|ops| dynasm!(ops ; .arch aarch64 ; ldr x2, [x4]));
    let moving = four_turns(|ops| dynasm!(ops ; .arch aarch64 ; ldr x2, [x4], #8));
    let below_half: u64 = (1 << 63) - 4;
    let below_0 = 0u64.wrapping_sub(8);
    let further_below_0 = 0u64.wrapping_sub(16);
    assert_eq!(
        [
            proven_beside_allowed_bytes(&code, below_half),
            proven_beside_allowed_bytes(&code, below_0),
            proven_beside_allowed_bytes(&code, 0),
            proven_beside_allowed_bytes(&moving, further_below_0),
        ],
        [
            (read_fault(below_half), 1),
            (read_fault(below_0), 1),
            (Stopped::Finished(0), 0),
            (read_fault(further_below_0), 1),
        ],
        "from 4 bytes below 2^63, from 8 bytes below 0, from 0, then moving up from 16 bytes below 0",
    );
}

/// `code` run beside the end of a table whose following bytes allow everything.
///
/// Run for size from x4 at `address`, with the last page of memory allowing reading and every byte after the
/// permission table's zero byte allowing everything: how the run stopped, and the times the proof that a loop's
/// accesses are allowed failed at its entry.
fn proven_after_allowed_bytes(code: &[u8], address: u64) -> (Stopped, u64) {
    let slots = (PAGE_SIZE / Arm64::ALIGN) as u32;
    let mut machine = Machine::<Arm64>::new(MEMORY_BYTES, LOAD, slots, Syscalls::StandIn);
    machine.optimise_for(Optimise::Size);
    machine.set_permissions(
        LOAD..LOAD + PAGE_SIZE,
        Permissions::READ | Permissions::EXECUTE,
    );
    machine.set_permissions(MEMORY_BYTES - PAGE_SIZE..MEMORY_BYTES, Permissions::READ);
    machine.fill_after_the_table(u8::MAX);
    machine.load(
        code,
        0..code.len() as u64,
        (LOAD, None),
        &[0],
        LookAhead::Full,
    );
    let mut x = [0; 31];
    x[4] = address;
    machine.set_registers(&RegisterBlock {
        x,
        pc: LOAD,
        sp: STACK,
        ..RegisterBlock::ZERO
    });
    let (stopped, _) = machine.run();
    (stopped, machine.count(Reason::LoopNotProven))
}

/// A proof ends at the end of the permission table, whatever the bytes after it allow.
///
/// The table covers exactly the memory. With its last page allowing reading and every byte after the table's zero byte
/// allowing everything, four loads that move x4 up by 8 from 32 bytes below the end of memory are proven and finish; a
/// byte higher the proof fails and the fourth load faults, checked, at the end of memory; and from a page past the end
/// the proof fails too, and the first load faults, checked, at its address.
#[test]
fn a_proof_ends_at_the_end_of_the_table() {
    let code = four_turns(|ops| dynasm!(ops ; .arch aarch64 ; ldr x2, [x4], #8));
    let past = MEMORY_BYTES + PAGE_SIZE;
    assert_eq!(
        [
            proven_after_allowed_bytes(&code, MEMORY_BYTES - 32),
            proven_after_allowed_bytes(&code, MEMORY_BYTES - 31),
            proven_after_allowed_bytes(&code, past),
        ],
        [
            (Stopped::Finished(0), 0),
            (read_fault(MEMORY_BYTES), 1),
            (read_fault(past), 1),
        ],
        "from 32 bytes below the end, from 31, then from a page past it",
    );
}

/// No region is made for a base that a 32-bit add moves.
///
/// Four loads at x4, each followed by `add w4, w4, #8`, which clears x4's top half: such a change is not a fixed step
/// of all 64 bits, so the loop has nothing to prove. From 32 bytes below [`STACK`] the loads finish, and from 31 the
/// fourth faults, checked, at [`STACK`], with no proof made. With the add before the load and x4 starting 2^32 above 40
/// bytes below [`STACK`], the first add clears the top half, so by ARM64 meaning the loads are at 32 to 8 bytes below
/// [`STACK`] and finish, with no proof made; a fixed step of all 64 bits from there would reach no page of the table.
#[test]
fn a_base_moved_by_a_32_bit_add_gets_no_region() {
    let code = four_turns(|ops| dynasm!(ops ; .arch aarch64 ; ldr x2, [x4] ; add w4, w4, #8));
    let moved_first =
        four_turns(|ops| dynasm!(ops ; .arch aarch64 ; add w4, w4, #8 ; ldr x2, [x4]));
    let above = 1 << u32::BITS;
    runs_as_stated(vec![
        StatedRuns {
            place: "a load at x4, then add w4, w4, #8",
            code,
            runs: vec![
                (-32, -1, (Stopped::Finished(0), 0)),
                (-31, -1, (read_fault(STACK), 0)),
            ],
        },
        StatedRuns {
            place: "add w4, w4, #8, then a load at x4, from 2^32 above",
            code: moved_first,
            runs: vec![(above - 40, -1, (Stopped::Finished(0), 0))],
        },
    ]);
}

/// Where window 2 is placed in the guest memory: right after the page that follows window 0's place.
///
/// That page shows window 1's first page, as the contract asks, and nothing more.
const WINDOW_2_PLACE: u64 = WINDOW_BYTES + PAGE_SIZE;

/// Where window 1 is placed in the guest memory: after window 2's first page.
const WINDOW_1_PLACE: u64 = WINDOW_2_PLACE + PAGE_SIZE;

/// The guest memory of a machine with address windows: window 0's place, then window 1's first two pages.
const WINDOWS_MEMORY_BYTES: u64 = WINDOW_1_PLACE + 2 * PAGE_SIZE;

/// Runs `code` from x4 `x4` on a host with address windows: how it stopped, and the times a proof failed.
///
/// The code is translated for speed, which address windows need. The host places window 2 right after the page that
/// shows window 1's first page. Readable: window 0's last page, the page after window 0's place, window 2's first page and window 1's first page;
/// window 1's second page allows nothing.
fn proven_with_windows(code: &[u8], x4: u64) -> (Stopped, u64) {
    let slots = (PAGE_SIZE / Arm64::ALIGN) as u32;
    let mut machine = Machine::<Arm64>::with_address_windows(
        WINDOWS_MEMORY_BYTES,
        LOAD,
        slots,
        Syscalls::StandIn,
    );
    machine.set_offer(Offer {
        addresses: Addresses::Windows,
        ..Offer::default()
    });
    machine.optimise_for(Optimise::Speed);
    machine.set_window_place(1, WINDOW_1_PLACE);
    machine.set_window_place(2, WINDOW_2_PLACE);
    machine.set_permissions(
        LOAD..LOAD + PAGE_SIZE,
        Permissions::READ | Permissions::EXECUTE,
    );
    for readable in [
        WINDOW_BYTES - PAGE_SIZE,
        WINDOW_BYTES,
        WINDOW_2_PLACE,
        WINDOW_1_PLACE,
    ] {
        machine.set_permissions(readable..readable + PAGE_SIZE, Permissions::READ);
    }
    machine.load(
        code,
        0..code.len() as u64,
        (LOAD, None),
        &[0],
        LookAhead::Full,
    );
    let mut x = [0; 31];
    x[4] = x4;
    machine.set_registers(&RegisterBlock {
        x,
        pc: LOAD,
        sp: STACK,
        ..RegisterBlock::ZERO
    });
    let (stopped, _) = machine.run();
    (stopped, machine.count(Reason::LoopNotProven))
}

/// Pages placed after window 0 never stretch a loop's proof, or a run of pages its checks keep, past window 0.
///
/// Four loads at x4, each followed by `add x4, x4, #4096`, from 8 bytes below 2^32: the first is on window 0's last
/// page, the second on window 1's first page, which allows reading, and the third on window 1's second page, which
/// allows nothing, so it faults there, checked. The pages placed after window 0's place, which an address as computed
/// past 2^32 would reach, allow reading, yet the proof, which starts in window 0 and ends past it, fails.
#[test]
fn a_proof_ends_at_the_end_of_window_0() {
    let code =
        four_turns(|ops| dynasm!(ops ; .arch aarch64 ; ldr x2, [x4] ; add x4, x4, #1, lsl #12));
    let start = WINDOW_BYTES - size_of::<u64>() as u64;
    assert_eq!(
        proven_with_windows(&code, start),
        (read_fault(start + 2 * PAGE_SIZE), 1),
        "how the run stopped, and the times the proof failed"
    );
}

/// The value 2^32 - 2, the start of a 64-bit index whose low 32 bits wrap two steps up.
const TWO_BELOW_2_TO_THE_32: u64 = (1 << u32::BITS) - 2;

/// Four loads at x4 plus x6 read at all 64 bits, by `load`, with x6 moved up by one each turn.
///
/// `movz x5, #4` and `movn w6, #1`, which sets x6 to 2^32 - 2, then a loop of one block: `load`, x6 moved up by one,
/// by `add w6, w6, #1` when `narrow` and by `add x6, x6, #1` otherwise, and x5 counted down and compared with a branch
/// back while not 0. By ARM64 meaning a 32-bit add writes the low 32 bits and clears the top half, so the narrow
/// index goes 2^32 - 2, 2^32 - 1, 0, 1, and the wide one 2^32 - 2 to 2^32 + 1.
fn wide_index_moved(load: fn(&mut Ops), narrow: bool) -> Vec<u8> {
    assembled(|ops| {
        let top = ops.new_dynamic_label();
        dynasm!(ops ; .arch aarch64 ; movz x5, #4 ; movn w6, #1 ; =>top);
        load(ops);
        if narrow {
            dynasm!(ops ; .arch aarch64 ; add w6, w6, #1);
        } else {
            dynasm!(ops ; .arch aarch64 ; add x6, x6, #1);
        }
        dynasm!(ops ; .arch aarch64 ; subs x5, x5, #1 ; b.ne =>top);
    })
}

/// A 64-bit index that a 32-bit add moves gets no region; one that a 64-bit add moves gets one.
///
/// Each load of [`wide_index_moved`] reads `1 << shift` bytes at x4 plus x6 shifted left by `shift`: `ldrb` with no
/// shift, `ldr` of x2 with `lsl #3` and with `sxtx #3`. x4 starts where the four loads of the wide index end exactly
/// at [`STACK`], on the one allowed page: they finish with the proof held, and from `1 << shift` bytes higher the
/// proof fails and the fourth faults at [`STACK`], checked. The narrow index's first two loads are on that page too,
/// but its third, at x4 plus 0, is at that start, 2^32 + 2 index steps below [`STACK`], which wraps to near 2^64,
/// where no page is: it faults there, checked, with no proof made.
#[test]
fn a_64_bit_index_moved_by_a_32_bit_add_gets_no_region() {
    let loads: [(&'static str, &'static str, fn(&mut Ops), u32); 3] = [
        (
            "ldrb w2, [x4, x6], x6 moved by add w6",
            "ldrb w2, [x4, x6], x6 moved by add x6",
            |ops| dynasm!(ops ; .arch aarch64 ; ldrb w2, [x4, x6]),
            0,
        ),
        (
            "ldr x2, [x4, x6, lsl #3], x6 moved by add w6",
            "ldr x2, [x4, x6, lsl #3], x6 moved by add x6",
            |ops| dynasm!(ops ; .arch aarch64 ; ldr x2, [x4, x6, lsl #3]),
            3,
        ),
        (
            "ldr x2, [x4, x6, sxtx #3], x6 moved by add w6",
            "ldr x2, [x4, x6, sxtx #3], x6 moved by add x6",
            |ops| dynasm!(ops ; .arch aarch64 ; ldr x2, [x4, x6, sxtx #3]),
            3,
        ),
    ];
    let mut loops = Vec::new();
    for (narrow_place, wide_place, load, shift) in loads {
        let step = 1 << shift;
        let start = -(i64::try_from(TWO_BELOW_2_TO_THE_32).expect("below 2^63") + 4) * step;
        loops.push(StatedRuns {
            place: narrow_place,
            code: wide_index_moved(load, true),
            runs: vec![(start, -1, (read_fault(STACK.wrapping_add_signed(start)), 0))],
        });
        loops.push(StatedRuns {
            place: wide_place,
            code: wide_index_moved(load, false),
            runs: vec![
                (start, -1, (Stopped::Finished(0), 0)),
                (start + step, -1, (read_fault(STACK), 1)),
            ],
        });
    }
    runs_as_stated(loops);
}

/// `mov esi, 0xFFFFFFFE`, which sets rsi to 2^32 - 2.
const ESI_TWO_BELOW_2_TO_THE_32_X86_64: [u8; 5] = [0xBE, 0xFE, 0xFF, 0xFF, 0xFF];

/// `mov al, [rdi + rsi]`.
const LOAD_AL_AT_RDI_PLUS_RSI_X86_64: [u8; 3] = [0x8A, 0x04, 0x37];

/// `add esi, 1`.
const ADD_ONE_TO_ESI_X86_64: [u8; 3] = [0x83, 0xC6, 0x01];

/// `add rsi, 1`.
const ADD_ONE_TO_RSI_X86_64: [u8; 4] = [0x48, 0x83, 0xC6, 0x01];

/// `sub rcx, 1`.
const SUBTRACT_ONE_FROM_RCX_X86_64: [u8; 4] = [0x48, 0x83, 0xE9, 0x01];

/// A 64-bit index that a 32-bit add moves gets no region on x86-64 too.
///
/// rdi from the stack pointer, `mov ecx, 4` and rsi set to 2^32 - 2, then four turns of a byte load at rdi plus rsi,
/// rsi moved up by one by `add esi, 1` (which by x86-64 meaning clears the top half, so rsi goes 2^32 - 2, 2^32 - 1,
/// 0, 1) or by `add rsi, 1`, `sub rcx, 1` and `jne` back. From a stack pointer 2^32 + 2 below [`STACK`] the wide
/// index's loads end exactly at [`STACK`] and finish with the proof held, and from a byte higher the proof fails and
/// the fourth faults at [`STACK`], checked; the narrow index's third load is at rdi itself, which wraps to near 2^64:
/// it faults there, checked, with no proof made.
#[test]
fn a_64_bit_index_moved_by_a_32_bit_add_gets_no_region_x86_64() {
    let moved_by = |add: &[u8]| {
        let back = LOAD_AL_AT_RDI_PLUS_RSI_X86_64.len()
            + add.len()
            + SUBTRACT_ONE_FROM_RCX_X86_64.len()
            + SHORT_JUMP_BYTES_X86_64;
        let back = (-i8::try_from(back).expect("a short jump")).cast_unsigned();
        [
            &RDI_FROM_RSP_X86_64[..],
            &RCX_FOUR_X86_64,
            &ESI_TWO_BELOW_2_TO_THE_32_X86_64,
            &LOAD_AL_AT_RDI_PLUS_RSI_X86_64,
            add,
            &SUBTRACT_ONE_FROM_RCX_X86_64,
            &[JNE_SHORT_X86_64, back],
            &EXIT_X86_64,
        ]
        .concat()
    };
    let start = STACK.wrapping_sub(TWO_BELOW_2_TO_THE_32 + 4);
    assert_eq!(
        [
            proven_x86_64(&moved_by(&ADD_ONE_TO_ESI_X86_64), &[page(-1)], start),
            proven_x86_64(&moved_by(&ADD_ONE_TO_RSI_X86_64), &[page(-1)], start),
            proven_x86_64(&moved_by(&ADD_ONE_TO_RSI_X86_64), &[page(-1)], start + 1),
        ],
        [
            (read_fault(start), 0),
            (Stopped::Finished(0), 0),
            (read_fault(STACK), 1),
        ],
        "add esi, then add rsi, then add rsi from a byte higher",
    );
}

/// A group's proof covers its lowest access from the first turn.
///
/// Two loads through one base, the higher (`ldr x3, [x4, #8]`) first, then x4 up by 16, four turns: from 8 bytes below
/// [`STACK`] with only the page above allowed, the lower load of the first turn faults there, checked. The times the
/// proof failed are not stated: no document says whether code that checks each access proves the loop again.
#[test]
fn a_group_proof_covers_its_lowest_access_from_the_first_turn() {
    let code = assembled(|ops| {
        let top = ops.new_dynamic_label();
        dynasm!(ops ; .arch aarch64
            ; movz x5, #4
            ; =>top
            ; ldr x3, [x4, #8]
            ; ldr x2, [x4]
            ; add x4, x4, #16
            ; subs x5, x5, #1
            ; b.ne =>top
        );
    });
    let (stopped, _) = proven(&code, -8, &[page(0)]);
    assert_eq!(stopped, read_fault(STACK - 8), "how the run stopped");
}

/// A loop counted in its own block around an inner loop, its exit outside or inside the inner loop.
///
/// `movz x5, #4`, then a top that loads at x4 and moves it up by 8, counts x5 down and sets x7 to 2, then an inner loop
/// that counts x7 down to 0, then a jump back to the top; the comparison of x5 with 0 that leaves the loop is at the
/// top's end when `inside` is false and at the inner loop's top when it is true, so it runs twice a turn: either way
/// the top runs four times.
fn counted_around_an_inner_loop(inside: bool) -> Vec<u8> {
    assembled(|ops| {
        let (top, inner, out) = (
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
            ops.new_dynamic_label(),
        );
        dynasm!(ops ; .arch aarch64
            ; movz x5, #4
            ; =>top
            ; ldr x2, [x4], #8
            ; sub x5, x5, #1
        );
        if !inside {
            dynasm!(ops ; .arch aarch64 ; cmp x5, #0 ; b.eq =>out);
        }
        dynasm!(ops ; .arch aarch64 ; movz x7, #2 ; =>inner);
        if inside {
            dynasm!(ops ; .arch aarch64 ; cmp x5, #0 ; b.eq =>out);
        }
        dynasm!(ops ; .arch aarch64
            ; subs x7, x7, #1
            ; b.ne =>inner
            ; b =>top
            ; =>out
        );
    })
}

/// Exits nested deeper bound nothing.
///
/// Only a block the loop runs at most once a turn, outside every loop within it, is looked at for the counting exit:
/// translated for speed (for size a loop with a loop inside it has no copy without checks), with the comparison of the
/// counter in the outer loop's own block the proof covers exactly the bytes the four turns touch, and with it inside
/// the inner loop there is no counting exit and so no proof, and a run a byte past either bound loads there, checked,
/// and faults.
#[test]
fn only_a_counting_exit_outside_every_inner_loop_bounds_the_turns() {
    runs_as_stated_for(
        Optimise::Speed,
        vec![
            StatedRuns {
                place: "the counting exit in the outer loop's own block",
                code: counted_around_an_inner_loop(false),
                runs: at_both_bounds(-32, 0, 1),
            },
            StatedRuns {
                place: "the counting exit inside the inner loop",
                code: counted_around_an_inner_loop(true),
                runs: at_both_bounds(-32, 0, 0),
            },
        ],
    );
}

/// Where x4 starts for a given index start and top.
///
/// The bytes x4 is from [`STACK`] for the loads of [`moving_32_bit_index`] from `start` to cover 32 bytes up to `top`
/// bytes from [`STACK`]: its first load, at x4 plus `start` read as `extend` reads it, times 8, is 8 bytes below `top`.
fn index_base(start: u32, signed: bool, top: i64) -> i64 {
    let index = if signed {
        i64::from(start.cast_signed())
    } else {
        i64::from(start)
    };
    top - 8 - index * 8
}

/// Four indexed loads, descending.
///
/// `movz x5, #4` and w6 set to `start`, then a loop of one block: a load at x4 plus w6 read as 32 bits, zero extended
/// (or sign extended when `signed`) and times 8 (`ldr x2, [x4, w6, uxtw #3]`), w6 counted down by one, and x5 counted
/// down and compared with a branch back while not 0: four loads, at w6 from `start` down to `start` less 3, each read
/// as the extend reads it, so the index wraps when one of them is not a 32-bit value of that kind.
fn moving_32_bit_index(start: u32, signed: bool) -> Vec<u8> {
    moving_32_bit_index_by(start, signed, false)
}

/// Four indexed loads, ascending.
///
/// [`moving_32_bit_index`] with w6 counted up by one: four loads, at w6 from `start` up to `start` plus 3.
fn moving_32_bit_index_up(start: u32, signed: bool) -> Vec<u8> {
    moving_32_bit_index_by(start, signed, true)
}

/// Four indexed loads, ascending when `up`, else descending.
///
/// `movz x5, #4` and w6 set to `start`, then a loop of one block: a load at x4 plus w6 read as `signed` says, times 8,
/// w6 counted by one (up when `up`), and x5 counted down and compared with a branch back while not 0.
fn moving_32_bit_index_by(start: u32, signed: bool, up: bool) -> Vec<u8> {
    let (low, high) = (start & 0xffff, start >> 16);
    assembled(|ops| {
        let top = ops.new_dynamic_label();
        dynasm!(ops ; .arch aarch64
            ; movz x5, #4
            ; movz w6, #low
            ; movk w6, #high, lsl #16
            ; =>top
        );
        if signed {
            dynasm!(ops ; .arch aarch64 ; ldr x2, [x4, w6, sxtw #3]);
        } else {
            dynasm!(ops ; .arch aarch64 ; ldr x2, [x4, w6, uxtw #3]);
        }
        if up {
            dynasm!(ops ; .arch aarch64 ; add w6, w6, #1);
        } else {
            dynasm!(ops ; .arch aarch64 ; sub w6, w6, #1);
        }
        dynasm!(ops ; .arch aarch64
            ; subs x5, x5, #1
            ; b.ne =>top
        );
    })
}

/// A moving 32-bit index is proven only while its last value stays a 32-bit value of its kind.
///
/// A moving 32-bit index whose last value stays a 32-bit value of its kind (zero extended at least 0, sign extended at
/// least -2^31) gets a proof that covers exactly the bytes its four turns touch; one whose last value is one less wraps
/// to the far end of the 32 bits, so the proof fails though every other load lies on the allowed page, and the checked
/// copy faults at the wrapped address: x4 plus the index's largest value times 8.
#[test]
fn every_moving_32_bit_index_bound_tests_exactly_its_turns() {
    let largest = |signed: bool| -> i64 {
        if signed {
            i64::from(i32::MAX)
        } else {
            i64::from(u32::MAX)
        }
    };
    let mut loops = Vec::new();
    for (signed, lowest) in [(false, 0), (true, i32::MIN.cast_unsigned())] {
        let kept = lowest + 3;
        let wraps = lowest + 2;
        let last = index_base(kept, signed, 0);
        let first = index_base(kept, signed, 32);
        loops.push(StatedRuns {
            place: if signed {
                "sign extended, the last value -2^31"
            } else {
                "zero extended, the last value 0"
            },
            code: moving_32_bit_index(kept, signed),
            runs: at_both_bounds(last, first, 1),
        });
        let x4 = index_base(wraps, signed, 0);
        loops.push(StatedRuns {
            place: if signed {
                "sign extended, the last value -2^31 less 1"
            } else {
                "zero extended, the last value -1"
            },
            code: moving_32_bit_index(wraps, signed),
            runs: vec![(
                x4,
                -1,
                (
                    read_fault(STACK.wrapping_add_signed(x4 + largest(signed) * 8)),
                    1,
                ),
            )],
        });
    }
    runs_as_stated(loops);
}

/// A rising 32-bit index is proven only while its last value stays a 32-bit value of its kind.
///
/// A moving 32-bit index counted up whose last value is exactly the largest of its kind (zero extended 2^32 - 1, sign
/// extended 2^31 - 1) gets a proof that covers exactly the bytes its four turns touch. One whose last value would be one
/// more wraps, by ARM64 meaning, to the smallest of its kind (0, or -2^31): from where the four loads as counted without
/// wrapping lie on the allowed page the proof fails, and the fourth load faults, checked, at the wrapped address, x4
/// plus the smallest value times 8.
#[test]
fn every_rising_32_bit_index_bound_tests_exactly_its_turns() {
    let value = |start: u32, signed: bool| -> i64 {
        if signed {
            i64::from(start.cast_signed())
        } else {
            i64::from(start)
        }
    };
    let mut loops = Vec::new();
    for (signed, largest, smallest) in [
        (false, u32::MAX, 0),
        (true, i32::MAX.cast_unsigned(), i64::from(i32::MIN)),
    ] {
        let kept = largest - 3;
        let wraps = largest - 2;
        loops.push(StatedRuns {
            place: if signed {
                "sign extended, the last value 2^31 - 1"
            } else {
                "zero extended, the last value 2^32 - 1"
            },
            code: moving_32_bit_index_up(kept, signed),
            runs: at_both_bounds(-8 * (value(kept, signed) + 4), -8 * value(kept, signed), 1),
        });
        let x4 = -8 * (value(wraps, signed) + 4);
        loops.push(StatedRuns {
            place: if signed {
                "sign extended, the last value 2^31, which wraps to -2^31"
            } else {
                "zero extended, the last value 2^32, which wraps to 0"
            },
            code: moving_32_bit_index_up(wraps, signed),
            runs: vec![(
                x4,
                -1,
                (read_fault(STACK.wrapping_add_signed(x4 + smallest * 8)), 1),
            )],
        });
    }
    runs_as_stated(loops);
}

/// A loop of one block that counts x5 with `count` and leaves under `compare`, after `before` sets up.
///
/// `before` runs once before the loop; each turn runs `count`, a load at x4 that moves x4 up by 8 (`ldr x2, [x4], #8`)
/// and `compare`, a comparison and a branch back to the top under it.
fn counted_after(
    before: fn(&mut Ops),
    count: fn(&mut Ops),
    compare: fn(&mut Ops, DynamicLabel),
) -> Vec<u8> {
    assembled(|ops| {
        let top = ops.new_dynamic_label();
        before(ops);
        dynasm!(ops ; .arch aarch64 ; =>top);
        count(ops);
        dynasm!(ops ; .arch aarch64 ; ldr x2, [x4], #8);
        compare(ops, top);
    })
}

/// Every kind of counter and bound a counting exit can have gives exactly its turns, and every other kind gives none.
///
/// A bound in a register the loop does not change, on either side of the comparison, 32-bit counts compared at 32 bits
/// (unsigned and signed, with a bound register whose top half is set, from 2^31, and up to 2^32 - 1), counters and bounds far beyond 32 bits (unsigned above, signed above and below), and a count
/// to a bound it equals (from below 0, and by steps of 4) each turn four times and get a proof of exactly the bytes the
/// turns touch. A bound that moves too, a 32-bit count compared at 64 bits, and a counter a load sets (its write back
/// moves only the base) get no counting exit, so their moving load has no proof and a run a byte past either bound
/// loads there, checked, and faults. Two loads through one base, 16 bytes a turn, are proven over the 64 bytes of the
/// four turns; from a byte below the allowed page that proof fails at the entry and the first load faults, checked.
#[test]
fn every_counter_and_bound_kind_gives_exactly_its_turns() {
    let rows: [(&'static str, Vec<u8>, u64); 16] = [
        (
            "a bound in a register after the counter (cmp x5, x6, b.lo)",
            counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x5, #0 ; movz x6, #4),
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, x6 ; b.lo =>top),
            ),
            1,
        ),
        (
            "a bound in a register before the counter (cmp x6, x5, b.hi)",
            counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x5, #0 ; movz x6, #4),
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x6, x5 ; b.hi =>top),
            ),
            1,
        ),
        (
            "a bound that moves too (x5 up by 2 from 0, x6 up by 1 from 4, b.lo)",
            counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x5, #0 ; movz x6, #4),
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #2 ; add x6, x6, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, x6 ; b.lo =>top),
            ),
            0,
        ),
        (
            "a 32-bit count compared at 32 bits, unsigned (b.lo)",
            counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz w5, #0),
                |ops| dynasm!(ops ; .arch aarch64 ; add w5, w5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp w5, #4 ; b.lo =>top),
            ),
            1,
        ),
        (
            "a 32-bit count compared at 32 bits, signed, from -4 (b.lt)",
            counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movn w5, #3),
                |ops| dynasm!(ops ; .arch aarch64 ; add w5, w5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp w5, #0 ; b.lt =>top),
            ),
            1,
        ),
        (
            "a 32-bit bound in a register whose top half is set (x6 2^32 + 4, cmp w5, w6, b.lo)",
            counted_after(
                |ops| {
                    set_x6_and_x7(ops, MOST_TURNS + 4, 0);
                    dynasm!(ops ; .arch aarch64 ; movz w5, #0);
                },
                |ops| dynasm!(ops ; .arch aarch64 ; add w5, w5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp w5, w6 ; b.lo =>top),
            ),
            1,
        ),
        (
            "a 32-bit unsigned count from 2^31 while below 2^31 + 4 (b.lo)",
            counted_after(
                |ops| {
                    dynasm!(ops ; .arch aarch64
                        ; movz w5, #0x8000, lsl #16
                        ; movz w6, #4
                        ; movk w6, #0x8000, lsl #16
                    );
                },
                |ops| dynasm!(ops ; .arch aarch64 ; add w5, w5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp w5, w6 ; b.lo =>top),
            ),
            1,
        ),
        (
            "a 32-bit count from 2^32 - 5 while below 2^32 - 1, its largest value (b.lo)",
            counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movn w5, #4 ; movn w6, #0),
                |ops| dynasm!(ops ; .arch aarch64 ; add w5, w5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp w5, w6 ; b.lo =>top),
            ),
            1,
        ),
        (
            "a 32-bit count compared at 64 bits (b.lo)",
            counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x5, #0),
                |ops| dynasm!(ops ; .arch aarch64 ; add w5, w5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #4 ; b.lo =>top),
            ),
            0,
        ),
        (
            "unsigned up to 2^40 (b.lo)",
            counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x6, #0x100, lsl #32 ; sub x5, x6, #4),
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, x6 ; b.lo =>top),
            ),
            1,
        ),
        (
            "signed up to 2^40 (b.lt)",
            counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x6, #0x100, lsl #32 ; sub x5, x6, #4),
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, x6 ; b.lt =>top),
            ),
            1,
        ),
        (
            "signed up to -2^40 (b.lt)",
            counted_after(
                |ops| {
                    dynasm!(ops ; .arch aarch64
                        ; movz x6, #0x100, lsl #32
                        ; neg x6, x6
                        ; sub x5, x6, #4
                    );
                },
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, x6 ; b.lt =>top),
            ),
            1,
        ),
        (
            "not equal, up by one from -4 to 0 (b.ne)",
            counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movn x5, #3),
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #0 ; b.ne =>top),
            ),
            1,
        ),
        (
            "not equal, down by 4 from 16 to 0 (b.ne)",
            counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x5, #16),
                |ops| dynasm!(ops ; .arch aarch64 ; sub x5, x5, #4),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #0 ; b.ne =>top),
            ),
            1,
        ),
        (
            "a base moved by a register the loop does not change (add x4, x4, x6)",
            assembled(|ops| {
                let top = ops.new_dynamic_label();
                dynasm!(ops ; .arch aarch64
                    ; movz x5, #4
                    ; movz x6, #8
                    ; =>top
                    ; ldr x2, [x4]
                    ; add x4, x4, x6
                    ; subs x5, x5, #1
                    ; b.ne =>top
                );
            }),
            1,
        ),
        (
            "a moving 64-bit index (ldr x2, [x4, x6, lsl #3])",
            assembled(|ops| {
                let top = ops.new_dynamic_label();
                dynasm!(ops ; .arch aarch64
                    ; movz x5, #4
                    ; movz x6, #0
                    ; =>top
                    ; ldr x2, [x4, x6, lsl #3]
                    ; add x6, x6, #1
                    ; subs x5, x5, #1
                    ; b.ne =>top
                );
            }),
            1,
        ),
    ];
    let mut loops: Vec<StatedRuns> = rows
        .into_iter()
        .map(|(place, code, failed)| StatedRuns {
            place,
            code,
            runs: at_both_bounds(-32, 0, failed),
        })
        .collect();
    let finished = (Stopped::Finished(0), 0);
    loops.push(StatedRuns {
        place: "a counter a load with a write back sets (ldr x5, [x4], #8), memory 0 so one turn",
        code: assembled(|ops| {
            let top = ops.new_dynamic_label();
            dynasm!(ops ; .arch aarch64
                ; =>top
                ; ldr x5, [x4], #8
                ; cmp x5, #0
                ; b.ne =>top
            );
        }),
        runs: vec![(-8, -1, finished), (0, 0, finished)],
    });
    loops.push(StatedRuns {
        place: "two loads through one base, 16 bytes a turn",
        code: assembled(|ops| {
            let top = ops.new_dynamic_label();
            dynasm!(ops ; .arch aarch64
                ; movz x5, #4
                ; =>top
                ; ldr x2, [x4]
                ; ldr x3, [x4, #8]
                ; add x4, x4, #16
                ; subs x5, x5, #1
                ; b.ne =>top
            );
        }),
        runs: vec![
            (-64, -1, finished),
            (0, 0, finished),
            (-1, 0, (read_fault(STACK - 1), 1)),
        ],
    });
    runs_as_stated(loops);
}

/// A proof asks each page for the access its region makes: reading for a load, writing for a store.
///
/// Four loads from the code page, which allows reading but not writing, are proven and run unchecked; four stores to
/// it fail the proof, and the checked store faults for writing at the page's first byte.
#[test]
fn a_proof_asks_each_page_for_the_access_it_makes() {
    let code_page = LOAD as i64 - STACK as i64;
    let four = |store: bool| {
        assembled(|ops| {
            let top = ops.new_dynamic_label();
            dynasm!(ops ; .arch aarch64 ; movz x5, #4 ; =>top);
            if store {
                dynasm!(ops ; .arch aarch64 ; str x2, [x4], #8);
            } else {
                dynasm!(ops ; .arch aarch64 ; ldr x2, [x4], #8);
            }
            dynasm!(ops ; .arch aarch64 ; subs x5, x5, #1 ; b.ne =>top);
        })
    };
    runs_as_stated(vec![
        StatedRuns {
            place: "four loads from the code page",
            code: four(false),
            runs: vec![(code_page, -1, (Stopped::Finished(0), 0))],
        },
        StatedRuns {
            place: "four stores to the code page",
            code: four(true),
            runs: vec![(code_page, -1, (write_fault(LOAD), 1))],
        },
    ]);
}

/// A loop of four turns whose block `guard` may skip a load through x4 plus x6 times 8.
///
/// Each turn loads x6 from x4 (`ldr x6, [x4]`, 0 in these runs), runs `guard` (a comparison and a branch to the skip),
/// then, unless skipped, loads at x4 plus x6 times 8; then x5 counts down from 4 and the loop goes back while not 0.
fn switch_guarded(guard: fn(&mut Ops, DynamicLabel)) -> Vec<u8> {
    switch_guarded_after(
        |_| {},
        |ops| dynasm!(ops ; .arch aarch64 ; ldr x6, [x4]),
        guard,
    )
}

/// [`switch_guarded`] with `before` run once before the loop and the index loaded each turn by `load`.
///
/// `before` runs once; each turn loads the index with `load`, runs `guard`, then, unless skipped, loads at x4 plus x6
/// times 8; then x5 counts down from 4 and the loop goes back while not 0.
fn switch_guarded_after(
    before: fn(&mut Ops),
    load: fn(&mut Ops),
    guard: fn(&mut Ops, DynamicLabel),
) -> Vec<u8> {
    assembled(|ops| {
        let (top, skip) = (ops.new_dynamic_label(), ops.new_dynamic_label());
        before(ops);
        dynasm!(ops ; .arch aarch64 ; movz x5, #4 ; =>top);
        load(ops);
        guard(ops, skip);
        dynasm!(ops ; .arch aarch64
            ; ldr x2, [x4, x6, lsl #3]
            ; =>skip
            ; subs x5, x5, #1
            ; b.ne =>top
        );
    })
}

/// A loop of four turns that loads x6 at all 64 bits and, guarded by its low 32 bits, loads at x4 plus w6 times 8.
///
/// Each turn loads x6 from x4 (`ldr x6, [x4]`, 0 in these runs), skips the access unless w6 read as 32 bits unsigned is
/// below 4 (`cmp w6, #4`, `b.hs`), and loads at x4 plus w6 zero extended (or sign extended when `signed`) times 8; then
/// x5 counts down from 4 and the loop goes back while not 0.
fn guarded_32_bit_index(signed: bool) -> Vec<u8> {
    assembled(|ops| {
        let (top, skip) = (ops.new_dynamic_label(), ops.new_dynamic_label());
        dynasm!(ops ; .arch aarch64 ; movz x5, #4 ; =>top ; ldr x6, [x4] ; cmp w6, #4 ; b.hs =>skip);
        if signed {
            dynasm!(ops ; .arch aarch64 ; ldr x2, [x4, w6, sxtw #3]);
        } else {
            dynasm!(ops ; .arch aarch64 ; ldr x2, [x4, w6, uxtw #3]);
        }
        dynasm!(ops ; .arch aarch64 ; =>skip ; subs x5, x5, #1 ; b.ne =>top);
    })
}

/// A loop of four turns that loads its index with `load` and then loads at x4 plus the index times 8.
fn index_loaded(load: fn(&mut Ops)) -> Vec<u8> {
    assembled(|ops| {
        let top = ops.new_dynamic_label();
        dynasm!(ops ; .arch aarch64 ; movz x5, #4 ; =>top);
        load(ops);
        dynasm!(ops ; .arch aarch64
            ; ldr x2, [x4, x6, lsl #3]
            ; subs x5, x5, #1
            ; b.ne =>top
        );
    })
}

/// Every bounded index covers 0 to its largest value times its scale, and an index with no bound gets no region.
///
/// Memory is 0, so every index is 0 in these runs, and the proof alone tells the bounds apart. A byte load bounds the
/// index by 255, so with the load of x6 at x4 the proof covers x4 to x4 + 2047: from 2048 below [`STACK`] it holds and
/// a byte higher it fails, though the run reads only x4 to x4 + 7. A 4-byte load's bound times 8 is more than the
/// largest step, so that access has no region, and the proof of the index load alone holds. A guard `cmp x6, #4`,
/// `b.hs` past the access bounds it by 3 (x4 to x4 + 31); a guard `b.hi` past it at 2^21 bounds it by 2^21, whose
/// bytes times 8 are exactly the largest step and lie past the end of memory, so the proof fails even at x4 itself;
/// one at 2^22 bounds it past the largest step, so that access has no region and the proof of x6's load holds.
/// A guard on another register, a guard after which the index is set again, and a loop placed at the very start (so
/// its first turn comes in with no guard) bound nothing, and their proofs cover only their loads of x6. From 1 below
/// [`STACK`] with only the page above allowed, the load of x6 faults there, checked. A 32-bit guard bounds an index a
/// 4-byte load set in its block, and an index read as its low 32 bits, zero or sign extended, whatever set it (a 32-bit
/// guard below 4 leaves only 0 to 3 in those bits); so does a guard below 4 when the index is 4 at the loop's entry (the bound, not
/// that value, places the bytes); a guard at most 3 bounds it as one below 4 does. A signed guard (below 4, or at
/// most 3) lets the index -1 through, and a 32-bit guard lets through the
/// 64-bit index 2^32 that a load sets in its block or in the block before: none of them bounds anything, so the
/// access is checked and faults at x4 less 8, or at x4 plus 2^35.
#[test]
fn every_index_bound_covers_exactly_its_values() {
    let finished = Stopped::Finished(0);
    let below = |failed: u64| (-1, 0, (read_fault(STACK - 1), failed));
    runs_as_stated(vec![
        StatedRuns {
            place: "an index a byte load sets (ldrb w6, [x4])",
            code: index_loaded(|ops| dynasm!(ops ; .arch aarch64 ; ldrb w6, [x4])),
            runs: vec![
                (-2048, -1, (finished, 0)),
                (-2047, -1, (finished, 1)),
                (0, 0, (finished, 0)),
                below(1),
            ],
        },
        StatedRuns {
            place: "an index a 4-byte load sets (ldr w6, [x4])",
            code: index_loaded(|ops| dynasm!(ops ; .arch aarch64 ; ldr w6, [x4])),
            runs: vec![(0, 0, (finished, 0)), below(1)],
        },
        StatedRuns {
            place: "a guard below 4 (cmp x6, #4, b.hs past the access)",
            code: switch_guarded(
                |ops, skip| dynasm!(ops ; .arch aarch64 ; cmp x6, #4 ; b.hs =>skip),
            ),
            runs: vec![
                (-32, -1, (finished, 0)),
                (-31, -1, (finished, 1)),
                (0, 0, (finished, 0)),
                below(1),
            ],
        },
        StatedRuns {
            place: "a guard at most 2^21 (cmp x6, #0x200, lsl #12, b.hi past the access)",
            code: switch_guarded(|ops, skip| {
                dynasm!(ops ; .arch aarch64 ; cmp x6, #0x200, lsl #12 ; b.hi =>skip);
            }),
            runs: vec![(0, 0, (finished, 1)), below(1)],
        },
        StatedRuns {
            place: "a guard at most 2^22 (cmp x6, #0x400, lsl #12, b.hi past the access)",
            code: switch_guarded(|ops, skip| {
                dynasm!(ops ; .arch aarch64 ; cmp x6, #0x400, lsl #12 ; b.hi =>skip);
            }),
            runs: vec![(0, 0, (finished, 0)), below(1)],
        },
        StatedRuns {
            place: "a guard on another register (cmp x7, #4)",
            code: switch_guarded(|ops, skip| {
                dynasm!(ops ; .arch aarch64 ; ldr x7, [x4, #8] ; cmp x7, #4 ; b.hs =>skip);
            }),
            runs: vec![(-16, -1, (finished, 0)), (0, 0, (finished, 0)), below(1)],
        },
        StatedRuns {
            place: "a guard after which the index is set again (add x6, x6, #1)",
            code: switch_guarded(|ops, skip| {
                dynasm!(ops ; .arch aarch64 ; cmp x6, #4 ; add x6, x6, #1 ; b.hs =>skip);
            }),
            runs: vec![(-16, -1, (finished, 0)), (0, 0, (finished, 0)), below(1)],
        },
        StatedRuns {
            place: "a guarded loop at the very start, entered with no guard",
            code: assembled(|ops| {
                let (top, out) = (ops.new_dynamic_label(), ops.new_dynamic_label());
                dynasm!(ops ; .arch aarch64
                    ; =>top
                    ; ldr x2, [x4, x6, lsl #3]
                    ; ldr x6, [x4, #8]
                    ; add x5, x5, #1
                    ; cmp x5, #4
                    ; b.eq =>out
                    ; cmp x6, #4
                    ; b.lo =>top
                    ; =>out
                );
            }),
            runs: vec![(-16, -1, (finished, 0)), (0, 0, (finished, 0))],
        },
        StatedRuns {
            place: "a 32-bit guard below 4 on an index a 4-byte load sets (ldr w6, cmp w6, #4, b.hs)",
            code: switch_guarded_after(
                |_| {},
                |ops| dynasm!(ops ; .arch aarch64 ; ldr w6, [x4]),
                |ops, skip| dynasm!(ops ; .arch aarch64 ; cmp w6, #4 ; b.hs =>skip),
            ),
            runs: vec![
                (-32, -1, (finished, 0)),
                (-31, -1, (finished, 1)),
                (0, 0, (finished, 0)),
                below(1),
            ],
        },
        StatedRuns {
            place: "a 32-bit guard below 4 on an index read zero extended from 32 bits, which a 64-bit load sets",
            code: guarded_32_bit_index(false),
            runs: vec![
                (-32, -1, (finished, 0)),
                (-31, -1, (finished, 1)),
                (0, 0, (finished, 0)),
                below(1),
            ],
        },
        StatedRuns {
            place: "a 32-bit guard below 4 on an index read sign extended from 32 bits, which a 64-bit load sets",
            code: guarded_32_bit_index(true),
            runs: vec![
                (-32, -1, (finished, 0)),
                (-31, -1, (finished, 1)),
                (0, 0, (finished, 0)),
                below(1),
            ],
        },
        StatedRuns {
            place: "a signed guard below 4 (b.ge past the access), the index -1",
            code: switch_guarded_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movn x7, #0 ; str x7, [x4]),
                |ops| dynasm!(ops ; .arch aarch64 ; ldr x6, [x4]),
                |ops, skip| dynasm!(ops ; .arch aarch64 ; cmp x6, #4 ; b.ge =>skip),
            ),
            runs: vec![(0, 0, (read_fault(STACK - 8), 0))],
        },
        StatedRuns {
            place: "a 32-bit guard below 4 on an index a 64-bit load sets, the index 2^32",
            code: switch_guarded_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x7, #1, lsl #32 ; str x7, [x4]),
                |ops| dynasm!(ops ; .arch aarch64 ; ldr x6, [x4]),
                |ops, skip| dynasm!(ops ; .arch aarch64 ; cmp w6, #4 ; b.hs =>skip),
            ),
            runs: vec![(0, 0, (read_fault(STACK + (1 << 35)), 0))],
        },
        StatedRuns {
            place: "a 32-bit guard in a block after the one that loads the 64-bit index 2^32",
            code: assembled(|ops| {
                let (top, guard, skip) = (
                    ops.new_dynamic_label(),
                    ops.new_dynamic_label(),
                    ops.new_dynamic_label(),
                );
                dynasm!(ops ; .arch aarch64
                    ; movz x7, #1, lsl #32
                    ; str x7, [x4]
                    ; movz x5, #4
                    ; =>top
                    ; ldr x6, [x4]
                    ; b =>guard
                    ; =>guard
                    ; cmp w6, #4
                    ; b.hs =>skip
                    ; ldr x2, [x4, x6, lsl #3]
                    ; =>skip
                    ; subs x5, x5, #1
                    ; b.ne =>top
                );
            }),
            runs: vec![(0, 0, (read_fault(STACK + (1 << 35)), 0))],
        },
        StatedRuns {
            place: "a guard at most 3 (cmp x6, #3, b.hi past the access)",
            code: switch_guarded(
                |ops, skip| dynasm!(ops ; .arch aarch64 ; cmp x6, #3 ; b.hi =>skip),
            ),
            runs: vec![
                (-32, -1, (finished, 0)),
                (-31, -1, (finished, 1)),
                (0, 0, (finished, 0)),
                below(1),
            ],
        },
        StatedRuns {
            place: "a signed guard at most 3 (b.gt past the access), the index -1",
            code: switch_guarded_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movn x7, #0 ; str x7, [x4]),
                |ops| dynasm!(ops ; .arch aarch64 ; ldr x6, [x4]),
                |ops, skip| dynasm!(ops ; .arch aarch64 ; cmp x6, #3 ; b.gt =>skip),
            ),
            runs: vec![(0, 0, (read_fault(STACK - 8), 0))],
        },
        StatedRuns {
            place: "a guard below 4 with the index 4 at the loop's entry",
            code: switch_guarded_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x6, #4),
                |ops| dynasm!(ops ; .arch aarch64 ; ldr x6, [x4]),
                |ops, skip| dynasm!(ops ; .arch aarch64 ; cmp x6, #4 ; b.hs =>skip),
            ),
            runs: vec![
                (-32, -1, (finished, 0)),
                (-31, -1, (finished, 1)),
                (0, 0, (finished, 0)),
                below(1),
            ],
        },
    ]);
}

/// A loop of four turns whose block `guard` may skip a load through x7, 64 bytes above x4, plus x6 times 8.
///
/// x7 is set to x4 plus 64 once; each turn loads x6 from x4 (`ldr x6, [x4]`, 0 in these runs), runs `guard` (a
/// comparison and a branch to the skip), then, unless skipped, loads at x7 plus x6 times 8; then x5 counts down from 4
/// and the loop goes back while not 0.
fn switch_guarded_above(guard: fn(&mut Ops, DynamicLabel)) -> Vec<u8> {
    assembled(|ops| {
        let (top, skip) = (ops.new_dynamic_label(), ops.new_dynamic_label());
        dynasm!(ops ; .arch aarch64 ; add x7, x4, #64 ; movz x5, #4 ; =>top ; ldr x6, [x4]);
        guard(ops, skip);
        dynasm!(ops ; .arch aarch64
            ; ldr x2, [x7, x6, lsl #3]
            ; =>skip
            ; subs x5, x5, #1
            ; b.ne =>top
        );
    })
}

/// Guards below 1 and below 0 bound an index exactly: to 0 alone, and to nothing.
///
/// With the access 64 bytes above x4, a guard below 1 bounds the index to 0, so the proof covers the access's 8 bytes at
/// x4 + 64: from 72 bytes below [`STACK`] it holds and the run finishes, and a byte higher it fails and the access
/// faults, checked, at [`STACK`]. A guard below 0 lets no index through, so the access never runs and has no region:
/// from 8 bytes below [`STACK`] the proof of the load of x6 alone holds, though the access's place is on a page that
/// allows nothing.
#[test]
fn the_smallest_guards_bound_an_index_exactly() {
    let finished = Stopped::Finished(0);
    runs_as_stated(vec![
        StatedRuns {
            place: "a guard below 1 (cmp x6, #1, b.hs past the access)",
            code: switch_guarded_above(|ops, skip| {
                dynasm!(ops ; .arch aarch64 ; cmp x6, #1 ; b.hs =>skip);
            }),
            runs: vec![(-72, -1, (finished, 0)), (-71, -1, (read_fault(STACK), 1))],
        },
        StatedRuns {
            place: "a guard below 0 (cmp x6, #0, b.hs past the access)",
            code: switch_guarded_above(|ops, skip| {
                dynasm!(ops ; .arch aarch64 ; cmp x6, #0 ; b.hs =>skip);
            }),
            runs: vec![(-8, -1, (finished, 0))],
        },
    ]);
}

/// Every remaining kind of counter, step and moving base reads its turns and steps as the instructions do.
///
/// A count to 16 by steps of 4 up (`b.ne`), a 32-bit count that wraps to 0 (from 2^32 - 4, `b.ne`), a count below 16
/// by steps of 4, a base that moves with an
/// index that does not change (the step is the base's, not scaled as the index), and a 64-bit count by a register
/// step of 2^32 + 1 compared at 32 bits (a step of 1 there) each turn four times and get a proof of exactly the bytes
/// the turns touch; so do a moving base with a fixed index of 1, whose loads are 8 bytes up, a moving index moved
/// before its load (8 bytes up too), a 64-bit index moved by 2^32 + 1 but read as 32 bits (a step of 1 there), and two
/// loads through one base with the higher one first (64 bytes from x4). A base moved by a register step of 2^32 + 8 moves too far to prove: from 16 bytes below
/// [`STACK`] the proof fails and the second load faults, checked, 2^32 + 8 bytes above the first.
#[test]
fn every_remaining_step_kind_gives_exactly_its_turns() {
    let rows: [(&'static str, Vec<u8>); 5] = [
        (
            "not equal, up by 4 from 0 to 16 (b.ne)",
            counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x5, #0),
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #4),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #16 ; b.ne =>top),
            ),
        ),
        (
            "a 32-bit count up from 2^32 - 4 to 0, wrapping (b.ne)",
            counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movn w5, #3),
                |ops| dynasm!(ops ; .arch aarch64 ; add w5, w5, #1),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp w5, #0 ; b.ne =>top),
            ),
        ),
        (
            "below 16 by steps of 4 (b.lo)",
            counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x5, #0),
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, #4),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp x5, #16 ; b.lo =>top),
            ),
        ),
        (
            "a moving base with an index that does not change (ldr x2, [x4, x6, lsl #3], x6 0)",
            assembled(|ops| {
                let top = ops.new_dynamic_label();
                dynasm!(ops ; .arch aarch64
                    ; movz x5, #4
                    ; movz x6, #0
                    ; =>top
                    ; ldr x2, [x4, x6, lsl #3]
                    ; add x4, x4, #8
                    ; subs x5, x5, #1
                    ; b.ne =>top
                );
            }),
        ),
        (
            "a 64-bit count by a register step of 2^32 + 1 compared at 32 bits (b.lo)",
            counted_after(
                |ops| dynasm!(ops ; .arch aarch64 ; movz x5, #0 ; movz x6, #1 ; movk x6, #1, lsl #32),
                |ops| dynasm!(ops ; .arch aarch64 ; add x5, x5, x6),
                |ops, top| dynasm!(ops ; .arch aarch64 ; cmp w5, #4 ; b.lo =>top),
            ),
        ),
    ];
    let mut loops: Vec<StatedRuns> = rows
        .into_iter()
        .map(|(place, code)| StatedRuns {
            place,
            code,
            runs: at_both_bounds(-32, 0, 1),
        })
        .collect();
    loops.push(StatedRuns {
        place: "a moving base with a fixed index of 1 (ldr x2, [x4, x6, lsl #3], x6 1)",
        code: assembled(|ops| {
            let top = ops.new_dynamic_label();
            dynasm!(ops ; .arch aarch64
                ; movz x5, #4
                ; movz x6, #1
                ; =>top
                ; ldr x2, [x4, x6, lsl #3]
                ; add x4, x4, #8
                ; subs x5, x5, #1
                ; b.ne =>top
            );
        }),
        runs: at_both_bounds(-40, -8, 1),
    });
    loops.push(StatedRuns {
        place: "a moving 64-bit index moved before its load (add x6, x6, #1, ldr x2, [x4, x6, lsl #3])",
        code: assembled(|ops| {
            let top = ops.new_dynamic_label();
            dynasm!(ops ; .arch aarch64
                ; movz x5, #4
                ; movz x6, #0
                ; =>top
                ; add x6, x6, #1
                ; ldr x2, [x4, x6, lsl #3]
                ; subs x5, x5, #1
                ; b.ne =>top
            );
        }),
        runs: at_both_bounds(-40, -8, 1),
    });
    loops.push(StatedRuns {
        place: "a 64-bit index moved by 2^32 + 1 and read as 32 bits (ldr x2, [x4, w6, uxtw #3])",
        code: assembled(|ops| {
            let top = ops.new_dynamic_label();
            set_x6_and_x7(ops, 0, MOST_TURNS + 1);
            dynasm!(ops ; .arch aarch64
                ; movz x5, #4
                ; =>top
                ; ldr x2, [x4, w6, uxtw #3]
                ; add x6, x6, x7
                ; subs x5, x5, #1
                ; b.ne =>top
            );
        }),
        runs: at_both_bounds(-32, 0, 1),
    });
    loops.push(StatedRuns {
        place: "two loads through one base, the higher first, 16 bytes a turn",
        code: assembled(|ops| {
            let top = ops.new_dynamic_label();
            dynasm!(ops ; .arch aarch64
                ; movz x5, #4
                ; =>top
                ; ldr x3, [x4, #8]
                ; ldr x2, [x4]
                ; add x4, x4, #16
                ; subs x5, x5, #1
                ; b.ne =>top
            );
        }),
        runs: vec![
            (-64, -1, (Stopped::Finished(0), 0)),
            (0, 0, (Stopped::Finished(0), 0)),
        ],
    });
    let far = (1 << u32::BITS) + 8;
    loops.push(StatedRuns {
        place: "a base moved by a register step of 2^32 + 8, two turns",
        code: assembled(|ops| {
            let top = ops.new_dynamic_label();
            dynasm!(ops ; .arch aarch64
                ; movz x5, #2
                ; movz x6, #8
                ; movk x6, #1, lsl #32
                ; =>top
                ; ldr x2, [x4]
                ; add x4, x4, x6
                ; subs x5, x5, #1
                ; b.ne =>top
            );
        }),
        runs: vec![(-16, -1, (read_fault(STACK - 16 + far), 1))],
    });
    runs_as_stated(loops);
}

/// `code` run for size from x4 `x4` bytes from [`STACK`] with the pages of `read_only` allowing reading alone.
///
/// How it stopped, and the times the proof that a loop's accesses are allowed failed at its entry.
fn proven_on_read_only(code: &[u8], x4: i64, read_only: Range<u64>) -> (Stopped, u64) {
    let slots = (PAGE_SIZE / Arm64::ALIGN) as u32;
    let mut machine = Machine::<Arm64>::new(MEMORY_BYTES, LOAD, slots, Syscalls::StandIn);
    machine.optimise_for(Optimise::Size);
    machine.set_permissions(
        LOAD..LOAD + PAGE_SIZE,
        Permissions::READ | Permissions::EXECUTE,
    );
    machine.set_permissions(read_only, Permissions::READ);
    machine.load(
        code,
        0..code.len() as u64,
        (LOAD, None),
        &[0],
        LookAhead::Full,
    );
    let mut x = [0; 31];
    x[4] = STACK.wrapping_add_signed(x4);
    machine.set_registers(&RegisterBlock {
        x,
        pc: LOAD,
        sp: STACK,
        ..RegisterBlock::ZERO
    });
    let (stopped, _) = machine.run();
    (stopped, machine.count(Reason::LoopNotProven))
}

/// A proof asks every page its loop reaches for the access it makes.
///
/// A loop that loads the first byte of each of the eight pages below [`STACK`] is proven when all eight allow reading
/// alone, and runs without checks; with the lowest seven allowing reading and the eighth nothing, the proof fails and
/// the checked load faults at the eighth page's first byte.
#[test]
fn a_proof_tests_every_page_for_its_access() {
    let page_bytes = PAGE_SIZE as i64;
    let code = assembled(|ops| {
        let top = ops.new_dynamic_label();
        dynasm!(ops ; .arch aarch64
            ; movz x5, #8
            ; =>top
            ; ldr x2, [x4]
            ; add x4, x4, #1, lsl #12
            ; subs x5, x5, #1
            ; b.ne =>top
        );
    });
    let start = -8 * page_bytes;
    assert_eq!(
        [
            proven_on_read_only(&code, start, pages(-8, -1)),
            proven_on_read_only(&code, start, pages(-8, -2)),
        ],
        [
            (Stopped::Finished(0), 0),
            (read_fault(STACK - PAGE_SIZE), 1),
        ],
        "eight read-only pages, then the eighth allowing nothing",
    );
}

/// `code` run for size on x86-64 with the stack pointer at `sp` and the pages of `writable` reading and writing.
///
/// How it stopped, and the times the proof that a loop's accesses are allowed failed at its entry.
fn proven_x86_64(code: &[u8], writable: &[Range<u64>], sp: u64) -> (Stopped, u64) {
    let slots = (PAGE_SIZE / X86_64::ALIGN) as u32;
    let mut machine = Machine::<X86_64>::new(MEMORY_BYTES, LOAD, slots, Syscalls::StandIn);
    machine.optimise_for(Optimise::Size);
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
    (stopped, machine.count(Reason::LoopNotProven))
}

/// `mov ecx, 4`.
const RCX_FOUR_X86_64: [u8; 5] = [0xB9, 0x04, 0x00, 0x00, 0x00];

/// `mov rax, fs:[rdi]`.
const LOAD_RAX_AT_FS_RDI: [u8; 4] = [0x64, 0x48, 0x8B, 0x07];

/// `sub rcx, 1` and `jne` back 10 bytes, to the start of the load before it.
const COUNT_RCX_BACK_TO_THE_LOAD_X86_64: [u8; 6] = [0x48, 0x83, 0xE9, 0x01, 0x75, 0xF6];

/// An access through a segment gets no region, so a loop of it alone has no proof.
///
/// Four loads at fs plus rdi, which is the stack pointer at the start (fs is 0 here): from [`STACK`] with the page above
/// allowed the run finishes, and from a byte below it the first load faults there, checked, with no proof made.
#[test]
fn an_access_through_a_segment_has_no_proof_x86_64() {
    let code = [
        &RDI_FROM_RSP_X86_64[..],
        &RCX_FOUR_X86_64,
        &LOAD_RAX_AT_FS_RDI,
        &COUNT_RCX_BACK_TO_THE_LOAD_X86_64,
        &EXIT_X86_64,
    ]
    .concat();
    assert_eq!(
        [
            proven_x86_64(&code, &[page(0)], STACK),
            proven_x86_64(&code, &[page(0)], STACK - 1),
        ],
        [(Stopped::Finished(0), 0), (read_fault(STACK - 1), 0)],
        "from the page's first byte, then from a byte below it",
    );
}

/// `mov rax, [rdi]` and `add rdi, 8`: the loads of a loop that counts ecx.
const LOAD_RAX_AT_RDI_THEN_MOVE_RDI_X86_64: [u8; 7] = [0x48, 0x8B, 0x07, 0x48, 0x83, 0xC7, 0x08];

/// `add ecx, 0xFFFFFFFF` with a 4-byte immediate.
const ADD_ECX_ALL_ONES_IMM32_X86_64: [u8; 6] = [0x81, 0xC1, 0xFF, 0xFF, 0xFF, 0xFF];

/// `add ecx, -1` with a 1-byte immediate.
const ADD_ECX_MINUS_ONE_IMM8_X86_64: [u8; 3] = [0x83, 0xC1, 0xFF];

/// `cmp ecx, 0`.
const COMPARE_ECX_WITH_0_X86_64: [u8; 3] = [0x83, 0xF9, 0x00];

/// The bytes of a `jne` with a 1-byte offset.
const SHORT_JUMP_BYTES_X86_64: usize = 2;

/// The opcode of a `jne` with a 1-byte offset.
const JNE_SHORT_X86_64: u8 = 0x75;

/// A constant step of a 32-bit counter counts as its low 32 bits read signed.
///
/// `mov ecx, 4`, then four turns of a load at rdi that moves rdi up by 8, `add ecx` of all ones (at 32 bits, 1 less) as
/// a 4-byte and as a 1-byte immediate, `cmp ecx, 0` and `jne` back: four loads from rdi to rdi + 31, so from 32 below
/// [`STACK`] with that page allowed the proof holds and the run finishes, and a byte higher the proof fails and the
/// fourth load faults at [`STACK`], checked.
#[test]
fn a_narrow_constant_step_counts_as_its_32_bits_x86_64() {
    let counted_by = |add: &[u8]| {
        let back = LOAD_RAX_AT_RDI_THEN_MOVE_RDI_X86_64.len()
            + add.len()
            + COMPARE_ECX_WITH_0_X86_64.len()
            + SHORT_JUMP_BYTES_X86_64;
        let back = (-i8::try_from(back).expect("a short jump")).cast_unsigned();
        [
            &RDI_FROM_RSP_X86_64[..],
            &RCX_FOUR_X86_64,
            &LOAD_RAX_AT_RDI_THEN_MOVE_RDI_X86_64,
            add,
            &COMPARE_ECX_WITH_0_X86_64,
            &[JNE_SHORT_X86_64, back],
            &EXIT_X86_64,
        ]
        .concat()
    };
    let runs = |code: &[u8]| {
        [
            proven_x86_64(code, &[page(-1)], STACK - 32),
            proven_x86_64(code, &[page(-1)], STACK - 31),
        ]
    };
    let stated = [(Stopped::Finished(0), 0), (read_fault(STACK), 1)];
    assert_eq!(
        [
            runs(&counted_by(&ADD_ECX_ALL_ONES_IMM32_X86_64)),
            runs(&counted_by(&ADD_ECX_MINUS_ONE_IMM8_X86_64)),
        ],
        [stated, stated],
        "a 4-byte immediate, then a 1-byte one",
    );
}

/// The opcode of a `jg` with a 1-byte offset.
const JG_SHORT_X86_64: u8 = 0x7F;

/// The opcode bytes of `mov ecx` with a 4-byte immediate (which clears rcx's top half).
const MOV_ECX_IMM32_X86_64: [u8; 1] = [0xB9];

/// The opcode bytes of `add ecx` with a 4-byte immediate.
const ADD_ECX_IMM32_X86_64: [u8; 2] = [0x81, 0xC1];

/// A loop counted by rcx whose load at rdi moves rdi up by 8 each turn.
///
/// `start` sets rcx, then each turn loads at rdi and moves rdi up by 8, runs `step` and `compare`, and goes back under
/// the 1-byte `jump`.
fn counted_x86_64(start: &[u8], step: &[u8], compare: &[u8], jump: u8) -> Vec<u8> {
    let back = LOAD_RAX_AT_RDI_THEN_MOVE_RDI_X86_64.len()
        + step.len()
        + compare.len()
        + SHORT_JUMP_BYTES_X86_64;
    let back = (-i8::try_from(back).expect("a short jump")).cast_unsigned();
    [
        &RDI_FROM_RSP_X86_64[..],
        start,
        &LOAD_RAX_AT_RDI_THEN_MOVE_RDI_X86_64,
        step,
        compare,
        &[jump, back],
        &EXIT_X86_64,
    ]
    .concat()
}

/// A constant step of a 32-bit counter compared signed counts as its low 32 bits read signed.
///
/// ecx from 1024 by `add ecx, 0xFFFFFF00` (a 4-byte immediate, -256 at 32 bits) while above 0 signed (`jg`), with a
/// load at rdi that moves rdi up by 8 each turn: four turns by x86-64 meaning, so from 32 below [`STACK`] with that page
/// allowed the proof holds and the run finishes, and a byte higher the proof fails and the fourth load faults at
/// [`STACK`], checked.
#[test]
fn a_narrow_constant_step_of_a_signed_count_counts_as_its_32_bits_x86_64() {
    let step: i32 = 256;
    let add_ecx_minus_step = [
        &ADD_ECX_IMM32_X86_64[..],
        &(-step).cast_unsigned().to_le_bytes(),
    ]
    .concat();
    let start = [
        &MOV_ECX_IMM32_X86_64[..],
        &(4 * step).cast_unsigned().to_le_bytes(),
    ]
    .concat();
    let code = counted_x86_64(
        &start,
        &add_ecx_minus_step,
        &COMPARE_ECX_WITH_0_X86_64,
        JG_SHORT_X86_64,
    );
    assert_eq!(
        [
            proven_x86_64(&code, &[page(-1)], STACK - 32),
            proven_x86_64(&code, &[page(-1)], STACK - 31),
        ],
        [(Stopped::Finished(0), 0), (read_fault(STACK), 1)],
        "from 32 below the page's end, then from 31 below it",
    );
}

/// A moving 64-bit index below 0 is read as the address sums read it, with no bound on its own value.
///
/// `movz x5, #4` and `movn x6, #31`, which sets x6 to -32, then four turns of `ldr x2, [x4, x6]`, x6 moved up by 8 and
/// x5 counted down and compared with a branch back while not 0: four loads from x4 - 32 to x4 - 1. From x4 at [`STACK`]
/// with the page below allowed the proof holds and the run finishes; from a byte higher the proof fails and the fourth
/// load faults at [`STACK`], checked.
#[test]
fn a_moving_64_bit_index_below_0_is_proven() {
    let code = assembled(|ops| {
        let top = ops.new_dynamic_label();
        dynasm!(ops ; .arch aarch64
            ; movz x5, #4
            ; movn x6, #31
            ; =>top
            ; ldr x2, [x4, x6]
            ; add x6, x6, #8
            ; subs x5, x5, #1
            ; b.ne =>top
        );
    });
    assert_eq!(
        [proven(&code, 0, &[page(-1)]), proven(&code, 1, &[page(-1)]),],
        [(Stopped::Finished(0), 0), (read_fault(STACK), 1)],
        "from x4 at the page's end, then from a byte higher",
    );
}

/// A register step of a 64-bit counter counts all its 64 bits.
///
/// x5 from 0 moved each turn by x6, which is 2^32 + 1 (its low 32 bits 1), while below x7, which is 4, unsigned (`b.lo`)
/// and signed (`b.lt`): by ARM64 meaning one turn, whose load finishes, and the step is above the largest a proof
/// allows, so from 32 below [`STACK`] the proof fails at the entry.
#[test]
fn a_64_bit_register_step_counts_all_its_bits() {
    let step = (1 << u32::BITS) + 1;
    let below: [(&'static str, fn(&mut Ops, DynamicLabel)); 2] = [
        ("x5 by 2^32 + 1 while below 4 (b.lo)", |ops, top| {
            dynasm!(ops ; .arch aarch64 ; cmp x5, x7 ; b.lo =>top);
        }),
        ("x5 by 2^32 + 1 while less than 4 (b.lt)", |ops, top| {
            dynasm!(ops ; .arch aarch64 ; cmp x5, x7 ; b.lt =>top);
        }),
    ];
    runs_as_stated(
        below
            .into_iter()
            .map(|(place, compare)| StatedRuns {
                place,
                code: assembled(|ops| {
                    let top = ops.new_dynamic_label();
                    set_x6_and_x7(ops, step, 4);
                    dynasm!(ops ; .arch aarch64 ; movz x5, #0 ; =>top ; add x5, x5, x6 ; ldr x2, [x4], #8);
                    compare(ops, top);
                }),
                runs: vec![(-32, -1, (Stopped::Finished(0), 1))],
            })
            .collect(),
    );
}

/// `mov rdx, [rdi]`: the index of a switch, loaded each turn.
const LOAD_RDX_AT_RDI_X86_64: [u8; 3] = [0x48, 0x8B, 0x17];

/// The opcode bytes of `cmp rdx` with a 4-byte immediate.
const COMPARE_RDX_IMM32_X86_64: [u8; 3] = [0x48, 0x81, 0xFA];

/// `ja` past the 4-byte load after it.
const JUMP_ABOVE_PAST_THE_LOAD_X86_64: [u8; 2] = [0x77, 0x04];

/// `mov rax, [rdi + rdx * 8]`.
const LOAD_RAX_AT_RDI_PLUS_RDX_TIMES_8_X86_64: [u8; 4] = [0x48, 0x8B, 0x04, 0xD7];

/// `sub rcx, 1` and `jne` back 22 bytes, to the load of the index.
const COUNT_RCX_BACK_TO_THE_INDEX_LOAD_X86_64: [u8; 6] = [0x48, 0x83, 0xE9, 0x01, 0x75, 0xEA];

/// A bounded index reaches at most the largest step, times its scale.
///
/// Four turns of a load of rdx at rdi (0 in these runs), `cmp rdx` with a bound and `ja` past a load at rdi plus rdx
/// times 8. A guard at most 2^21 bounds the index's bytes to exactly the largest step, 2^24, which reaches past the end
/// of memory, so the proof fails at the entry; a guard at most 2^21 + 1 bounds it past the largest step, so that access
/// has no region and the proof of the load of rdx alone holds. Either way, from 8 bytes below [`STACK`] the run
/// finishes.
#[test]
fn a_bounded_index_reaches_at_most_the_largest_step_x86_64() {
    let guarded_at = |bound: u32| {
        [
            &RDI_FROM_RSP_X86_64[..],
            &RCX_FOUR_X86_64,
            &LOAD_RDX_AT_RDI_X86_64,
            &COMPARE_RDX_IMM32_X86_64,
            &bound.to_le_bytes(),
            &JUMP_ABOVE_PAST_THE_LOAD_X86_64,
            &LOAD_RAX_AT_RDI_PLUS_RDX_TIMES_8_X86_64,
            &COUNT_RCX_BACK_TO_THE_INDEX_LOAD_X86_64,
            &EXIT_X86_64,
        ]
        .concat()
    };
    let at_most = 1 << 21;
    assert_eq!(
        [
            proven_x86_64(&guarded_at(at_most), &[page(-1)], STACK - 8),
            proven_x86_64(&guarded_at(at_most + 1), &[page(-1)], STACK - 8),
        ],
        [(Stopped::Finished(0), 1), (Stopped::Finished(0), 0)],
        "a guard at most 2^21, then at most 2^21 + 1",
    );
}
