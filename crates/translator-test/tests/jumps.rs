//! Jumps through a register at full look-ahead, as the translator documents them: a switch whose table it recognises
//! goes to each case without the slow path, also to a case in another part of a function cut in parts, as long as one
//! `br_table` can hold its cases; a jump it does not recognise to inside its function (up to the next function's
//! entry) takes the slow path, counted, and one to outside it is a tail call, not counted.

use dynasmrt::aarch64::Aarch64Relocation;
use dynasmrt::{DynamicLabel, DynasmApi, DynasmLabelApi, VecAssembler, dynasm};
use wcontainers_abi::{Permissions, RegisterBlock};
use wcontainers_arm64::{Arm64, Host, Offer};
use wcontainers_guest_cpu::Personality;
use wcontainers_translator::contract::Reason;
use wcontainers_translator::{
    BR_TABLE_TARGETS, LookAhead, Means, Optimise, ProgressCount, Translation, translate,
};
use wcontainers_translator_test::runner::{Machine, Stopped, Syscalls};
use wcontainers_x86::X86_64;

type Ops = VecAssembler<Aarch64Relocation>;

/// Where the blob is loaded; the stack pointer starts there too, so code can build an address from it that is no
/// address the translator sees built.
const LOAD: u64 = 0x10000;
/// The guest memory, enough for the largest blob here past `LOAD`.
const MEMORY_BYTES: u64 = 1 << 21;
/// The bytes of one instruction.
const INSTRUCTION_BYTES: u64 = size_of::<u32>() as u64;
/// Linux's `exit` on ARM64 (<https://github.com/torvalds/linux/blob/master/include/uapi/asm-generic/unistd.h>).
const EXIT: u32 = 93;
/// The status case `k` of a switch exits with is this plus `k`.
const FIRST_CASE_STATUS: u32 = 10;
/// The status of the way out of a switch for an index past its cases.
const PAST_THE_CASES_STATUS: u32 = 99;
/// A host that needs no fix-up.
const HOST: Host = Host {
    fused_multiply_add: true,
    arm_nans: true,
};

/// A blob, how many of its bytes from the start are code, and the starts of its functions.
struct Program {
    bytes: Vec<u8>,
    code: u64,
    starts: Vec<u64>,
}

/// The program's code translated at full look-ahead for speed, without the progress count.
fn translated(program: &Program) -> Translation {
    translate::<Arm64>(
        &program.bytes,
        0..program.code,
        None,
        &program.starts,
        LookAhead::Full,
        Optimise::Speed,
        ProgressCount::Absent,
        HOST,
        Offer::default(),
    )
    .expect("a translation")
}

/// Runs the program at full look-ahead from its first start with x5 as given, the stack pointer at `LOAD` and every
/// other register 0: how it stopped and how often a jump through a register took the slow path.
fn run(program: &Program, x5: u64) -> (Stopped, u64) {
    let slots = program.bytes.len().div_ceil(INSTRUCTION_BYTES as usize) as u32;
    let mut machine = Machine::<Arm64>::new(MEMORY_BYTES, LOAD, slots, Syscalls::StandIn);
    let page = wcontainers_abi::PAGE_SIZE;
    let end = (LOAD + program.bytes.len() as u64).next_multiple_of(page);
    machine.set_permissions(LOAD..end, Permissions::READ | Permissions::EXECUTE);
    machine.load(
        &program.bytes,
        0..program.code,
        (LOAD, None),
        &program.starts,
        LookAhead::Full,
    );
    let mut x = [0; 31];
    x[5] = x5;
    machine.set_registers(&RegisterBlock {
        x,
        pc: LOAD + program.starts[0],
        sp: LOAD,
        ..RegisterBlock::ZERO
    });
    let (stopped, _) = machine.run();
    (
        stopped,
        machine.count(Reason::JumpThroughRegisterNotRecognised),
    )
}

/// Exit with x0 as the status.
fn exit(ops: &mut Ops) {
    dynasm!(ops ; .arch aarch64 ; movz x8, #EXIT ; svc #0);
}

/// Zeros up to `offset` in the blob.
fn pad_to(ops: &mut Ops, offset: u64) {
    let here = ops.offset().0 as u64;
    ops.extend(std::iter::repeat_n(0u8, (offset - here) as usize));
}

/// A switch on x0 as compilers make one (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LDRH--register---Load-register-halfword--register-->):
/// the bound check, a table of halfword entries just past the code, each the instructions from `base` to its case,
/// and the jump through x2, which `jump` labels. Returns the labels of the table and of the way out past the cases;
/// the cases start right after the jump.
fn switch_head(ops: &mut Ops, cases: u32, jump: DynamicLabel) -> (DynamicLabel, DynamicLabel) {
    let (base, table, past) = (
        ops.new_dynamic_label(),
        ops.new_dynamic_label(),
        ops.new_dynamic_label(),
    );
    let last = cases - 1;
    dynasm!(ops ; .arch aarch64
        ; cmp x0, #last
        ; b.hi =>past
        ; adr x1, =>table
        ; ldrh w3, [x1, x0, lsl #1]
        ; adr x2, =>base
        ; add x2, x2, x3, lsl #2
        ; =>jump
        ; br x2
        ; =>base
    );
    (table, past)
}

/// The table of a switch: each entry the instructions from its base to its case.
fn switch_table(ops: &mut Ops, table: DynamicLabel, entries: &[u16]) {
    dynasm!(ops ; .arch aarch64 ; =>table);
    for &entry in entries {
        dynasm!(ops ; .arch aarch64 ; .u16 entry);
    }
}

/// Case `k`: x0 becomes its status, then it goes to `to`.
fn case(ops: &mut Ops, k: u32, to: DynamicLabel) {
    let status = FIRST_CASE_STATUS + k;
    dynasm!(ops ; .arch aarch64 ; movz x0, #status ; b =>to);
}

/// The instructions from a label at `from` to `to`, as a table entry.
fn entry(from: usize, to: usize) -> u16 {
    ((to - from) as u64 / INSTRUCTION_BYTES) as u16
}

/// Where the switch of [`four_cases`] starts: so far into the blob that its cases' offsets added together are more
/// targets than one `br_table` takes, so only their difference makes the table.
const FAR: u64 = 4 * BR_TABLE_TARGETS / 2 + 4096;

/// A switch of four cases on the index, which `movz` puts in x0, from [`FAR`] into the blob.
fn four_cases(index: u32) -> Program {
    let mut ops = Ops::new(0);
    pad_to(&mut ops, FAR);
    dynasm!(ops ; .arch aarch64 ; movz x0, #index);
    let jump = ops.new_dynamic_label();
    let (table, past) = switch_head(&mut ops, 4, jump);
    let out = ops.new_dynamic_label();
    let base_at = ops.offset().0;
    let mut entries = Vec::new();
    for k in 0..4 {
        entries.push(entry(base_at, ops.offset().0));
        case(&mut ops, k, out);
    }
    dynasm!(ops ; .arch aarch64 ; =>past ; movz x0, #PAST_THE_CASES_STATUS ; =>out);
    exit(&mut ops);
    let code = ops.offset().0 as u64;
    switch_table(&mut ops, table, &entries);
    Program {
        bytes: ops.finalize().expect("labels resolve"),
        code,
        starts: vec![FAR],
    }
}

/// A switch the translator recognises goes to each case, and past its cases for an index past them, without the slow
/// path; its code checks the stop flag at the entry and after the system call only, as its jumps all go forward, and
/// has one way out that may take the slow path, for an address no case has.
#[test]
fn a_recognised_switch_goes_to_every_case_without_the_slow_path() {
    for index in 0..4 {
        assert_eq!(
            run(&four_cases(index), 0),
            (Stopped::Finished((FIRST_CASE_STATUS + index) as i32), 0),
            "index {index}: the stop and the slow paths taken"
        );
    }
    assert_eq!(
        run(&four_cases(4), 0),
        (Stopped::Finished(PAST_THE_CASES_STATUS as i32), 0),
        "an index past the cases: the stop and the slow paths taken"
    );
    let translation = translated(&four_cases(0));
    let sites = translation.modules[0].sites;
    assert_eq!(
        (
            sites[Reason::StoppedByFlag as usize],
            sites[Reason::JumpThroughRegisterNotRecognised as usize]
        ),
        (2, 1),
        "the stop checks and the ways out through an address not recognised"
    );
}

/// A switch of two cases `slots - 1` instructions apart, taken with index 1.
fn two_cases_apart(slots: u64) -> Program {
    let mut ops = Ops::new(0);
    dynasm!(ops ; .arch aarch64 ; movz x0, #1);
    let jump = ops.new_dynamic_label();
    let (table, past) = switch_head(&mut ops, 2, jump);
    let out = ops.new_dynamic_label();
    let base_at = ops.offset().0;
    case(&mut ops, 0, out);
    let last = base_at as u64 + (slots - 1) * INSTRUCTION_BYTES;
    pad_to(&mut ops, last);
    case(&mut ops, 1, out);
    dynasm!(ops ; .arch aarch64 ; =>past ; movz x0, #PAST_THE_CASES_STATUS ; =>out);
    exit(&mut ops);
    let code = ops.offset().0 as u64;
    switch_table(&mut ops, table, &[0, (slots - 1) as u16]);
    Program {
        bytes: ops.finalize().expect("labels resolve"),
        code,
        starts: vec![0],
    }
}

/// A switch whose cases span as many addresses as one `br_table` takes goes to its case without the slow path; one
/// that spans one more is left unrecognised, so its jump takes the slow path.
#[test]
fn a_switch_is_recognised_while_one_br_table_holds_its_cases() {
    assert_eq!(
        run(&two_cases_apart(BR_TABLE_TARGETS), 0),
        (Stopped::Finished((FIRST_CASE_STATUS + 1) as i32), 0),
        "the most targets: the stop and the slow paths taken"
    );
    assert_eq!(
        run(&two_cases_apart(BR_TABLE_TARGETS + 1), 0),
        (Stopped::Finished((FIRST_CASE_STATUS + 1) as i32), 1),
        "one more: the stop and the slow paths taken"
    );
}

/// The status of the code between a switch's cases.
const BETWEEN_STATUS: u32 = 55;

/// A switch of two cases with code between them that no case starts at; with x5 not 0, the code builds the address of
/// that code from the stack pointer and jumps to the switch's jump through x2 with it.
fn a_way_into_the_jump() -> Program {
    let mut ops = Ops::new(0);
    let (other, jump) = (ops.new_dynamic_label(), ops.new_dynamic_label());
    dynasm!(ops ; .arch aarch64 ; cbnz x5, =>other ; movz x0, #1);
    let (table, past) = switch_head(&mut ops, 2, jump);
    let out = ops.new_dynamic_label();
    let base_at = ops.offset().0;
    case(&mut ops, 0, out);
    let between_at = ops.offset().0;
    let status = BETWEEN_STATUS;
    dynasm!(ops ; .arch aarch64 ; movz x0, #status ; b =>out);
    let second = ops.offset().0;
    case(&mut ops, 1, out);
    dynasm!(ops ; .arch aarch64 ; =>past ; movz x0, #PAST_THE_CASES_STATUS ; =>out);
    exit(&mut ops);
    let between = between_at as u32;
    dynasm!(ops ; .arch aarch64 ; =>other ; add x2, sp, #between ; b =>jump);
    let code = ops.offset().0 as u64;
    switch_table(
        &mut ops,
        table,
        &[entry(base_at, base_at), entry(base_at, second)],
    );
    Program {
        bytes: ops.finalize().expect("labels resolve"),
        code,
        starts: vec![0],
    }
}

/// A jump through a switch's register reached another way, with an address between its cases that no case starts at,
/// goes there as the register says, taking the slow path for an address inside its function.
#[test]
fn a_switchs_jump_reached_another_way_goes_where_its_register_says() {
    assert_eq!(
        run(&a_way_into_the_jump(), 0),
        (Stopped::Finished((FIRST_CASE_STATUS + 1) as i32), 0),
        "through the table: the stop and the slow paths taken"
    );
    assert_eq!(
        run(&a_way_into_the_jump(), 1),
        (Stopped::Finished(BETWEEN_STATUS as i32), 1),
        "the other way: the stop and the slow paths taken"
    );
}

/// The blocks of each case's chain: two chains are more blocks than a function may have, and the first case's chain
/// reaches past the half of the instructions, so the second case starts a part of its own.
const CHAIN: usize = 1100;

/// A switch of two cases on the index, each a chain of [`CHAIN`] branches each to the next instruction.
fn two_long_cases(index: u32) -> (Program, [u64; 2]) {
    let mut ops = Ops::new(0);
    dynasm!(ops ; .arch aarch64 ; movz x0, #index);
    let jump = ops.new_dynamic_label();
    let (table, past) = switch_head(&mut ops, 2, jump);
    let out = ops.new_dynamic_label();
    let base_at = ops.offset().0;
    let mut starts = [0; 2];
    for (k, start) in starts.iter_mut().enumerate() {
        *start = ops.offset().0 as u64;
        for _ in 0..CHAIN {
            let next = ops.new_dynamic_label();
            dynasm!(ops ; .arch aarch64 ; b =>next ; =>next);
        }
        case(&mut ops, k as u32, out);
    }
    dynasm!(ops ; .arch aarch64 ; =>past ; movz x0, #PAST_THE_CASES_STATUS ; =>out);
    exit(&mut ops);
    let code = ops.offset().0 as u64;
    let entries = starts.map(|s| entry(base_at, s as usize));
    switch_table(&mut ops, table, &entries);
    let program = Program {
        bytes: ops.finalize().expect("labels resolve"),
        code,
        starts: vec![0],
    };
    (program, starts)
}

/// A switch of a function cut in parts whose second case starts a part of its own goes to both cases without the slow
/// path: a jump to a case in another part is a tail call.
#[test]
fn a_switch_goes_to_a_case_in_another_part_without_the_slow_path() {
    let (program, cases) = two_long_cases(0);
    let translation = translated(&program);
    let pieces: Vec<u64> = translation.pieces().collect();
    assert_eq!(
        (
            cases.iter().filter(|c| pieces.contains(c)).count(),
            translation.found[Means::Cut as usize] > 0
        ),
        (1, true),
        "how many cases start a piece, and whether the function is cut"
    );
    for index in 0..2 {
        assert_eq!(
            run(&two_long_cases(index).0, 0),
            (Stopped::Finished((FIRST_CASE_STATUS + index) as i32), 0),
            "index {index}: the stop and the slow paths taken"
        );
    }
}

/// `add x2, sp, #offset`: the address of a blob offset, built from the stack pointer, which starts at `LOAD`.
fn address_into_x2(ops: &mut Ops, offset: u64) {
    let offset = offset as u32;
    dynasm!(ops ; .arch aarch64 ; add x2, sp, #offset);
}

/// A function that jumps over the start of another (a return at offset 4) and on through x2 to its own highest
/// instruction, the exit's system call, which a branch it never takes also reaches.
fn to_its_highest_instruction() -> Program {
    let mut ops = Ops::new(0);
    let (on, highest) = (ops.new_dynamic_label(), ops.new_dynamic_label());
    dynasm!(ops ; .arch aarch64 ; b =>on ; ret ; ret ; =>on ; movz x8, #EXIT ; cbz x8, =>highest);
    let highest_at = ops.offset().0 as u64 + 2 * INSTRUCTION_BYTES;
    address_into_x2(&mut ops, highest_at);
    dynasm!(ops ; .arch aarch64 ; br x2 ; =>highest ; svc #0);
    let code = ops.offset().0 as u64;
    Program {
        bytes: ops.finalize().expect("labels resolve"),
        code,
        starts: vec![0, INSTRUCTION_BYTES],
    }
}

/// A function's jump through a register to an address it reaches only so, `target`, then the start of another
/// function at `next`, whose second instruction is the exit's system call.
fn to_code_it_does_not_explore(target: u64, next: u64) -> Program {
    let mut ops = Ops::new(0);
    dynasm!(ops ; .arch aarch64 ; movz x8, #EXIT);
    address_into_x2(&mut ops, target);
    dynasm!(ops ; .arch aarch64 ; br x2 ; svc #0);
    pad_to(&mut ops, next);
    dynasm!(ops ; .arch aarch64 ; movz x0, #0 ; svc #0);
    let code = ops.offset().0 as u64;
    Program {
        bytes: ops.finalize().expect("labels resolve"),
        code,
        starts: vec![0, next],
    }
}

/// A jump through a register to inside its function, its highest instruction or code up to the next function's start
/// it never explored, takes the slow path; one to an instruction of the next function, or to a function's start
/// further on, is a tail call.
#[test]
fn a_jump_not_recognised_takes_the_slow_path_only_inside_its_function() {
    let after_the_jump = 3 * INSTRUCTION_BYTES;
    let next = 4 * INSTRUCTION_BYTES;
    let far = 64 * INSTRUCTION_BYTES;
    let cases = [
        (
            "to its highest instruction",
            to_its_highest_instruction(),
            1,
        ),
        (
            "to code before the next function",
            to_code_it_does_not_explore(after_the_jump, next),
            1,
        ),
        (
            "to the next function's second instruction",
            to_code_it_does_not_explore(next + INSTRUCTION_BYTES, next),
            0,
        ),
    ];
    for (case, program, expected) in cases {
        assert_eq!(
            run(&program, 0),
            (Stopped::Finished(0), expected),
            "{case}: the stop and the slow paths taken"
        );
    }
    // From a function that does not start at 0, to the start of one further on.
    let mut ops = Ops::new(0);
    pad_to(&mut ops, far);
    dynasm!(ops ; .arch aarch64 ; movz x8, #EXIT);
    address_into_x2(&mut ops, 2 * far);
    dynasm!(ops ; .arch aarch64 ; br x2);
    pad_to(&mut ops, 2 * far);
    dynasm!(ops ; .arch aarch64 ; svc #0);
    let code = ops.offset().0 as u64;
    let program = Program {
        bytes: ops.finalize().expect("labels resolve"),
        code,
        starts: vec![far, 2 * far],
    };
    assert_eq!(
        run(&program, 0),
        (Stopped::Finished(0), 0),
        "to a function's start further on: the stop and the slow paths taken"
    );
}

/// Two loops after the entry, so each gets a loop piece. The first counts x5 down from 3 and, through a switch on
/// whether x5 is 0, goes on to its jump back (case 0) or to the second loop's top (case 1); the second counts x6 down
/// from 2; then the exit with status 0.
fn a_switch_to_another_loop() -> Program {
    let mut ops = Ops::new(0);
    let (first, on, second, table) = (
        ops.new_dynamic_label(),
        ops.new_dynamic_label(),
        ops.new_dynamic_label(),
        ops.new_dynamic_label(),
    );
    dynasm!(ops ; .arch aarch64
        ; movz x5, #3
        ; movz x6, #2
        ; =>first
        ; subs x5, x5, #1
        ; cset x0, eq
        ; cmp x0, #1
        ; b.hi =>on
        ; adr x1, =>table
        ; ldrh w3, [x1, x0, lsl #1]
        ; adr x2, =>on
        ; add x2, x2, x3, lsl #2
        ; br x2
        ; =>on
    );
    let on_at = ops.offset().0;
    dynasm!(ops ; .arch aarch64 ; b =>first ; =>second);
    let second_at = ops.offset().0;
    dynasm!(ops ; .arch aarch64 ; subs x6, x6, #1 ; b.ne =>second ; movz x0, #0);
    exit(&mut ops);
    let code = ops.offset().0 as u64;
    switch_table(
        &mut ops,
        table,
        &[entry(on_at, on_at), entry(on_at, second_at)],
    );
    Program {
        bytes: ops.finalize().expect("labels resolve"),
        code,
        starts: vec![0],
    }
}

/// From a loop piece, which a stop at its jump back hands the loop to, a switch's case at another loop's top, which
/// starts no piece of the lookup table, is a jump inside the function: it takes the slow path, counted, once.
#[test]
fn a_switch_in_a_loop_piece_to_another_loops_top_takes_the_slow_path() {
    let program = a_switch_to_another_loop();
    let slots = program.bytes.len().div_ceil(INSTRUCTION_BYTES as usize) as u32;
    let mut machine = Machine::<Arm64>::new(MEMORY_BYTES, LOAD, slots, Syscalls::StandIn);
    let page = wcontainers_abi::PAGE_SIZE;
    let end = (LOAD + program.bytes.len() as u64).next_multiple_of(page);
    machine.set_permissions(LOAD..end, Permissions::READ | Permissions::EXECUTE);
    machine.load(
        &program.bytes,
        0..program.code,
        (LOAD, None),
        &program.starts,
        LookAhead::Full,
    );
    machine.set_registers(&RegisterBlock {
        pc: LOAD,
        sp: LOAD,
        ..RegisterBlock::ZERO
    });
    machine.stop_at_every_check();
    let (stopped, _) = machine.run();
    assert_eq!(
        (
            stopped,
            machine.count(Reason::JumpThroughRegisterNotRecognised)
        ),
        (Stopped::Finished(0), 1),
        "the stop and the slow paths taken"
    );
}

/// A loop that reads through x4 and counts x5 down to its exit, with a choice inside it on x5's lowest bit between two
/// ways that both go forward, to the jump back: through a switch (`switch`), or else by branches.
fn a_loop_with_a_choice_forward(switch: bool) -> Program {
    let mut ops = Ops::new(0);
    let (top, out, join, table, first, second) = (
        ops.new_dynamic_label(),
        ops.new_dynamic_label(),
        ops.new_dynamic_label(),
        ops.new_dynamic_label(),
        ops.new_dynamic_label(),
        ops.new_dynamic_label(),
    );
    dynasm!(ops ; .arch aarch64
        ; movz x5, #3
        ; =>top
        ; ldr x6, [x4]
        ; subs x5, x5, #1
        ; b.eq =>out
        ; and x0, x5, #1
    );
    if switch {
        dynasm!(ops ; .arch aarch64
            ; cmp x0, #1
            ; b.hi =>join
            ; adr x1, =>table
            ; ldrh w3, [x1, x0, lsl #1]
            ; adr x2, =>first
            ; add x2, x2, x3, lsl #2
            ; br x2
        );
    } else {
        dynasm!(ops ; .arch aarch64 ; cbnz x0, =>second ; b =>first);
    }
    dynasm!(ops ; .arch aarch64 ; =>first);
    let first_at = ops.offset().0;
    dynasm!(ops ; .arch aarch64 ; movz x7, #1 ; b =>join ; =>second);
    let second_at = ops.offset().0;
    dynasm!(ops ; .arch aarch64 ; movz x7, #2 ; =>join ; b =>top ; =>out ; movz x0, #0);
    exit(&mut ops);
    let code = ops.offset().0 as u64;
    switch_table(
        &mut ops,
        table,
        &[entry(first_at, first_at), entry(first_at, second_at)],
    );
    Program {
        bytes: ops.finalize().expect("labels resolve"),
        code,
        starts: vec![0],
    }
}

/// The loops in the code of a program translated at full look-ahead for size.
fn loops_for_size(program: &Program) -> usize {
    let translation = translate::<Arm64>(
        &program.bytes,
        0..program.code,
        None,
        &program.starts,
        LookAhead::Full,
        Optimise::Size,
        ProgressCount::Absent,
        HOST,
        Offer::default(),
    )
    .expect("a translation");
    let wasm = &translation.modules[0].wasm;
    let mut loops = 0;
    for payload in wasmparser::Parser::new(0).parse_all(wasm) {
        if let wasmparser::Payload::CodeSectionEntry(body) =
            payload.expect("a module the parser reads")
        {
            let mut operators = body.get_operators_reader().expect("operators");
            while !operators.eof() {
                if let wasmparser::Operator::Loop { .. } = operators.read().expect("an operator") {
                    loops += 1;
                }
            }
        }
    }
    loops
}

/// A loop whose switch only goes forward is proven as the same loop choosing by branches is (a stop at a switch's jump
/// back would carry on where nothing is proven again, but it has none): its code has as many loops, the copy without
/// the checks it proved among them.
#[test]
fn a_loop_whose_switch_goes_only_forward_is_proven() {
    assert_eq!(
        loops_for_size(&a_loop_with_a_choice_forward(true)),
        loops_for_size(&a_loop_with_a_choice_forward(false)),
        "the loops in the code, by a switch and by branches"
    );
}

/// Where x86-64 code is loaded, and where its stack pointer starts.
const STACK_X86_64: u64 = 0x80000;
/// Linux's `exit` on x86-64 (<https://github.com/torvalds/linux/blob/master/arch/x86/entry/syscalls/syscall_64.tbl>).
const EXIT_X86_64: u32 = 60;

/// `mov edi, imm32; mov eax, 60; syscall`: exit with the status given.
fn exit_x86_64(status: u32) -> Vec<u8> {
    [
        &[0xBF][..],
        &status.to_le_bytes(),
        &[0xB8],
        &EXIT_X86_64.to_le_bytes(),
        &[0x0F, 0x05],
    ]
    .concat()
}

/// A switch on the index, which `mov edi` sets, as compilers make one for x86-64: `cmp edi, 3; ja`, the table's
/// address by `lea rdx, [rip + d]`, its 32 bit entry by `movsxd rax, [rdx + rdi * 4]`, `add rax, rdx; jmp rax`,
/// then four cases and the way out past them, each an exit, then the table of the cases' offsets from it.
fn four_cases_x86_64(index: u32) -> Program {
    let head_bytes = 26;
    let exit_bytes = exit_x86_64(0).len();
    let past = head_bytes + 4 * exit_bytes;
    let table = past + exit_bytes;
    let mut bytes = [&[0xBF][..], &index.to_le_bytes(), &[0x83, 0xFF, 0x03]].concat();
    bytes.extend([0x77, (past - 10) as u8]);
    bytes.extend([0x48, 0x8D, 0x15]);
    bytes.extend(((table - 17) as u32).to_le_bytes());
    bytes.extend([0x48, 0x63, 0x04, 0xBA, 0x48, 0x01, 0xD0, 0xFF, 0xE0]);
    assert_eq!(bytes.len(), head_bytes, "the switch's head");
    for k in 0..4 {
        bytes.extend(exit_x86_64(FIRST_CASE_STATUS + k));
    }
    bytes.extend(exit_x86_64(PAST_THE_CASES_STATUS));
    for k in 0..4 {
        let case = head_bytes + k * exit_bytes;
        bytes.extend((case as i32 - table as i32).to_le_bytes());
    }
    Program {
        bytes,
        code: table as u64,
        starts: vec![0],
    }
}

/// Runs x86-64 code at full look-ahead from its first start: how it stopped and how often a jump through a register
/// took the slow path.
fn run_x86_64(program: &Program) -> (Stopped, u64) {
    let slots = program.bytes.len() as u32;
    let mut machine = Machine::<X86_64>::new(MEMORY_BYTES, LOAD, slots, Syscalls::StandIn);
    let page = wcontainers_abi::PAGE_SIZE;
    let end = (LOAD + program.bytes.len() as u64).next_multiple_of(page);
    machine.set_permissions(LOAD..end, Permissions::READ | Permissions::EXECUTE);
    machine.load(
        &program.bytes,
        0..program.code,
        (LOAD, None),
        &program.starts,
        LookAhead::Full,
    );
    machine.set_registers(&X86_64::initial_block(LOAD, STACK_X86_64));
    let (stopped, _) = machine.run();
    (
        stopped,
        machine.count(Reason::JumpThroughRegisterNotRecognised),
    )
}

/// x86-64's switch, which the translator recognises by walking back through the instructions that fall through into
/// its jump, goes to every case without the slow path.
#[test]
fn a_recognised_switch_goes_to_every_case_without_the_slow_path_x86_64() {
    for index in 0..4 {
        assert_eq!(
            run_x86_64(&four_cases_x86_64(index)),
            (Stopped::Finished((FIRST_CASE_STATUS + index) as i32), 0),
            "index {index}: the stop and the slow paths taken"
        );
    }
}
