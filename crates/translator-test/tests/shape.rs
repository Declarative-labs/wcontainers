//! What a translation is made of, as the translator documents it: the pieces the lookup table holds, the loop
//! pieces that follow them, and the blob bytes it read.

use wasmparser::{ElementItems, ElementKind, Operator, Parser, Payload, TypeRef};
use wcontainers_arm64::{Arm64, Host, Offer};
use wcontainers_guest_cpu::Guest;
use wcontainers_guest_cpu::Reason;
use wcontainers_translator::{
    FUNCTION_BLOCKS, LookAhead, Means, Omit, Optimise, ProgressCount, Translation, translate,
    translate_omitting,
};
use wcontainers_x86::X86_64;

/// A host that needs no fix-up.
const HOST: Host = Host {
    fused_multiply_add: true,
    arm_nans: true,
};

/// ADD X1, X1, #1 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/ADD--immediate---Add-immediate-value->).
const ADD_ONE_TO_X1: u32 = 0x9100_0421;
/// SUB X0, X0, #1 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/SUB--immediate---Subtract-immediate-value->).
const SUBTRACT_ONE: u32 = 0xD100_0400;
/// CBNZ X0 back one instruction (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/CBNZ--Compare-and-branch-on-nonzero->).
const BRANCH_BACK_UNLESS_ZERO: u32 = 0xB5FF_FFE0;
/// RET (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/RET--Return-from-subroutine->).
const RETURN: u32 = 0xD65F_03C0;
/// CMP X0, #0 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/CMP--immediate---Compare-immediate--an-alias-of-SUBS--immediate-->).
const COMPARE_WITH_ZERO: u32 = 0xF100_001F;
/// B.HI six instructions on (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/B-cond--Branch-conditionally->).
const SKIP_SIX_IF_HIGHER: u32 = 0x5400_00C8;
/// ADR X1 six instructions on (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/ADR--Form-PC-relative-address->).
const TABLE_ADDRESS_SIX_ON: u32 = 0x1000_00C1;
/// ADR X2 one instruction back (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/ADR--Form-PC-relative-address->).
const BASE_ADDRESS_ONE_BACK: u32 = 0x10FF_FFE2;
/// LDRB W3, [X1, X0] (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LDRB--register---Load-register-byte--register-->).
const LOAD_TABLE_BYTE: u32 = 0x3860_6823;
/// ADD X2, X2, X3, LSL #2 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/ADD--shifted-register---Add-optionally-shifted-register->).
const ADD_CASE_INSTRUCTIONS: u32 = 0x8B03_0842;
/// BR X2 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/BR--Branch-to-register->).
const BRANCH_TO_X2: u32 = 0xD61F_0040;

/// The bytes of one instruction.
const INSTRUCTION_BYTES: u64 = size_of::<u32>() as u64;

/// A function whose loop header is not its entry: `add x1, x1, #1`, then `sub x0, x0, #1; cbnz x0` back to the
/// `sub`, then `ret`.
const LOOP_AFTER_ENTRY: [u32; 4] = [ADD_ONE_TO_X1, SUBTRACT_ONE, BRANCH_BACK_UNLESS_ZERO, RETURN];

/// A switch of one case that jumps back into its own block, with the table's one byte in the word after the
/// return the bound check skips to: data past the code, so the address `adr x1` builds names no instruction.
const SWITCH: [u32; 9] = [
    COMPARE_WITH_ZERO,
    SKIP_SIX_IF_HIGHER,
    TABLE_ADDRESS_SIX_ON,
    BASE_ADDRESS_ONE_BACK,
    LOAD_TABLE_BYTE,
    ADD_CASE_INSTRUCTIONS,
    BRANCH_TO_X2,
    RETURN,
    u32::MIN,
];

/// The bytes of the words.
fn blob(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|word| word.to_le_bytes()).collect()
}

/// The words translated from offset 0 at the look-ahead, for speed or size, without the progress count, with
/// the first `code` of them as the code.
fn translated_code(
    words: &[u32],
    code: usize,
    look_ahead: LookAhead,
    optimise: Optimise,
) -> Translation {
    let blob = blob(words);
    translate::<Arm64>(
        &blob,
        0..code as u64 * INSTRUCTION_BYTES,
        None,
        &[0],
        look_ahead,
        optimise,
        ProgressCount::Absent,
        HOST,
        Offer::default(),
    )
    .expect("a translation")
}

/// The words translated as [`translated_code`] does, all of them code.
fn translated(words: &[u32], look_ahead: LookAhead, optimise: Optimise) -> Translation {
    translated_code(words, words.len(), look_ahead, optimise)
}

/// The functions of a module past the pieces its lookup table holds: the table's pieces take the function
/// indices from the first one its element segment names, in order, and the loop pieces follow them.
fn loop_pieces(wasm: &[u8], pieces: usize) -> usize {
    let mut functions = 0;
    let mut first_piece = None;
    for payload in Parser::new(0).parse_all(wasm) {
        match payload.expect("a module the parser reads") {
            Payload::ImportSection(imports) => {
                for import in imports.into_imports() {
                    if matches!(import.expect("an import").ty, TypeRef::Func(_)) {
                        functions += 1;
                    }
                }
            }
            Payload::FunctionSection(section) => functions += section.count() as usize,
            Payload::ElementSection(section) => {
                for element in section {
                    let element = element.expect("an element segment");
                    assert!(
                        matches!(element.kind, ElementKind::Active { .. }),
                        "the lookup table's segment is active"
                    );
                    let ElementItems::Expressions(_, items) = element.items else {
                        panic!("the lookup table holds references")
                    };
                    let first = items
                        .into_iter()
                        .next()
                        .expect("a piece")
                        .expect("a reference");
                    let index = first.get_operators_reader().read().expect("an operator");
                    let wasmparser::Operator::RefFunc { function_index } = index else {
                        panic!("a reference to a function")
                    };
                    first_piece = Some(function_index as usize);
                }
            }
            _ => {}
        }
    }
    functions - first_piece.expect("a lookup table segment") - pieces
}

/// Each loop of a function but one at its entry gets a loop piece when stop checks carry on there, which they
/// do in a translation for speed; translated for size there are none.
#[test]
fn a_loop_after_the_entry_has_a_loop_piece_only_for_speed() {
    for (optimise, expected) in [(Optimise::Speed, 1), (Optimise::Size, 0)] {
        let translation = translated(&LOOP_AFTER_ENTRY, LookAhead::Full, optimise);
        let module = &translation.modules[0];
        assert_eq!(
            (
                translation.modules.len(),
                module.pieces.clone(),
                loop_pieces(&module.wasm, module.pieces.len())
            ),
            (1, vec![0], expected),
            "{optimise:?}: the modules, the table's pieces and the loop pieces"
        );
    }
}

/// With the stop checks left out nothing enters a loop piece, so a translation for speed has none.
#[test]
fn without_stop_checks_no_loop_gets_a_loop_piece() {
    let blob = blob(&LOOP_AFTER_ENTRY);
    let omit = Omit {
        stop: true,
        ..Omit::default()
    };
    let translation = translate_omitting::<Arm64>(
        &blob,
        0..blob.len() as u64,
        None,
        &[0],
        LookAhead::Full,
        Optimise::Speed,
        ProgressCount::Absent,
        HOST,
        Offer::default(),
        omit,
    )
    .expect("a translation");
    let module = &translation.modules[0];
    assert_eq!(
        loop_pieces(&module.wasm, module.pieces.len()),
        0,
        "the loop pieces"
    );
}

/// The bodies of a module's functions, in order.
fn bodies(wasm: &[u8]) -> Vec<Vec<u8>> {
    Parser::new(0)
        .parse_all(wasm)
        .filter_map(
            |payload| match payload.expect("a module the parser reads") {
                Payload::CodeSectionEntry(body) => {
                    let range = body.range();
                    Some(wasm[range.start as usize..range.end as usize].to_vec())
                }
                _ => None,
            },
        )
        .collect()
}

/// The function bodies of the words translated at full look-ahead for speed.
fn translated_bodies(words: &[u32]) -> Vec<Vec<u8>> {
    bodies(&translated(words, LookAhead::Full, Optimise::Speed).modules[0].wasm)
}

/// ADC X1, X1, X2 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/ADC--Add-with-carry->).
const ADD_X2_WITH_CARRY: u32 = 0x9A02_0021;
/// ADCS X1, X1, X2: [`ADD_X2_WITH_CARRY`] setting the flags (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/ADCS--Add-with-carry--setting-flags->).
const ADD_X2_WITH_CARRY_SETTING_FLAGS: u32 = 0xBA02_0021;

/// ADDS X1, X1, #1: [`ADD_ONE_TO_X1`] setting every flag and reading none (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/ADDS--immediate---Add-immediate-value--setting-flags->).
const ADD_ONE_TO_X1_SETTING_FLAGS: u32 = 0xB100_0421;

/// Flags that nothing reads before they are set again are not written (`Emitter::flags_live`): an add with carry
/// setting them, before an add that sets them all, translates to the same code as the one that does not set them. Both
/// programs set the flags both ways before it and after it, so they keep the same flag shapes in the same order.
#[test]
fn flags_nothing_reads_are_not_written() {
    let code = |subject| {
        translated_bodies(&[
            ADD_X2_WITH_CARRY_SETTING_FLAGS,
            ADD_ONE_TO_X1_SETTING_FLAGS,
            subject,
            ADD_ONE_TO_X1_SETTING_FLAGS,
            ADD_X2_WITH_CARRY_SETTING_FLAGS,
            RETURN,
        ])
    };
    assert_eq!(
        code(ADD_X2_WITH_CARRY_SETTING_FLAGS),
        code(ADD_X2_WITH_CARRY),
        "the function bodies"
    );
}

/// The code of the stack pointer's alignment check for an access through it (`i64.const 15; i64.and; i64.const 0;
/// i64.ne`, <https://webassembly.github.io/spec/core/binary/instructions.html#numeric-instructions>).
const ALIGNMENT_CHECK: [u8; 6] = [0x42, 0x0F, 0x83, 0x42, 0x00, 0x52];

/// The alignment checks in the function bodies of the words translated at full look-ahead for speed.
fn alignment_checks(words: &[u32]) -> usize {
    translated_bodies(words)
        .iter()
        .map(|body| {
            body.windows(ALIGNMENT_CHECK.len())
                .filter(|w| *w == ALIGNMENT_CHECK)
                .count()
        })
        .sum()
}

/// The stack alignment check is left out where the stack pointer is known to be a multiple of 16
/// (`Emitter::stack_aligned`): a store through it after one that checked it adds no check.
#[test]
fn an_access_through_a_stack_pointer_known_aligned_has_no_alignment_check() {
    assert_eq!(
        alignment_checks(&[STORE_X0_AT_SP, STORE_X1_AT_SP_8, RETURN]),
        alignment_checks(&[STORE_X0_AT_SP, RETURN]),
        "the alignment checks"
    );
}

/// The bytes a translation read are every instruction it decoded and every jump table it read, as sorted
/// ranges that neither overlap nor touch.
#[test]
fn the_bytes_read_are_the_instructions_decoded_and_the_tables() {
    let instructions = |count: usize| count as u64 * INSTRUCTION_BYTES;
    let one = |range| std::iter::once(range).collect::<Vec<_>>();
    // The switch decodes its eight instructions and reads its table's one byte just past them.
    let table_byte = instructions(8)..instructions(8) + 1;
    for look_ahead in [
        LookAhead::Full,
        LookAhead::Bounded(wcontainers_translator::BOUND),
    ] {
        assert_eq!(
            translated(&LOOP_AFTER_ENTRY, look_ahead, Optimise::Speed).read,
            one(0..instructions(LOOP_AFTER_ENTRY.len())),
            "{look_ahead:?}: the loop's bytes read"
        );
        assert_eq!(
            translated_code(&SWITCH, SWITCH.len() - 1, look_ahead, Optimise::Speed).read,
            one(0..table_byte.end),
            "{look_ahead:?}: the switch's bytes read"
        );
    }
}

/// SUB SP, SP, #16 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/SUB--immediate---Subtract-immediate-value->).
const STACK_DOWN_16: u32 = 0xD100_43FF;
/// SUB SP, SP, #32.
const STACK_DOWN_32: u32 = 0xD100_83FF;
/// ADD SP, SP, #16 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/ADD--immediate---Add-immediate-value->).
const STACK_UP_16: u32 = 0x9100_43FF;
/// ADD SP, SP, #32.
const STACK_UP_32: u32 = 0x9100_83FF;
/// STR X0, [SP] (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/STR--immediate---Store-register--immediate-->).
const STORE_X0_AT_SP: u32 = 0xF900_03E0;
/// STR X1, [SP, #8].
const STORE_X1_AT_SP_8: u32 = 0xF900_07E1;
/// LDR X1, [SP, #16] (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LDR--immediate---Load-register--immediate-->).
const LOAD_X1_AT_SP_16: u32 = 0xF940_0BE1;
/// LDR X2, [SP, #24].
const LOAD_X2_AT_SP_24: u32 = 0xF940_0FE2;
/// LDR X1, [X0].
const LOAD_X1_AT_X0: u32 = 0xF940_0001;
/// LDR X2, [X0].
const LOAD_X2_AT_X0: u32 = 0xF940_0002;
/// LDR X2, [X0, #8].
const LOAD_X2_AT_X0_8: u32 = 0xF940_0402;
/// LDR X3, [X0, #16].
const LOAD_X3_AT_X0_16: u32 = 0xF940_0803;
/// LDR X2, [X0, #4088]: the last word of the page from X0.
const LOAD_X2_AT_X0_4088: u32 = 0xF947_FC02;
/// LDR X2, [X0, #4096]: the first word past the page from X0.
const LOAD_X2_AT_X0_4096: u32 = 0xF948_0002;
/// STR X1, [X0, #24].
const STORE_X1_AT_X0_24: u32 = 0xF900_0C01;
/// LDR X1, [X0], #8: post-index, X0 moves on 8 after the load.
const LOAD_X1_AT_X0_THEN_8: u32 = 0xF840_8401;
/// LDR X1, [X0, #8]!: pre-index, X0 moves on 8 before the load.
const LOAD_X1_AT_X0_8_FIRST: u32 = 0xF840_8C01;
/// ADD X0, X0, #8.
const ADD_8_TO_X0: u32 = 0x9100_2000;
/// SVC #0 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/SVC--Supervisor-call->).
const SYSTEM_CALL: u32 = 0xD400_0001;

/// The places a translation of the words at full look-ahead checks memory: the accesses it checks by
/// themselves, which fault when refused, and the checks of a frame or of a group of accesses, each of which
/// leaves to code that checks every access when it fails.
fn checked(words: &[u32]) -> (u64, u64) {
    let translation = translated(words, LookAhead::Full, Optimise::Speed);
    let sites = translation.modules[0].sites;
    (
        sites[Reason::MemoryFault as usize],
        sites[Reason::LeftToAddress as usize],
    )
}

/// A move of the stack pointer down checks the frame it opens once, and the accesses inside it need no check
/// of their own; one past it does. Moves down that follow with nothing between that calls or makes a system
/// call share the first one's check.
#[test]
fn a_frame_is_checked_once_for_the_accesses_inside_it() {
    let cases: [(&str, &[u32], (u64, u64)); 4] = [
        (
            "three accesses inside the frame",
            &[
                STACK_DOWN_32,
                STORE_X0_AT_SP,
                STORE_X1_AT_SP_8,
                LOAD_X2_AT_SP_24,
                STACK_UP_32,
                RETURN,
            ],
            (0, 1),
        ),
        (
            "one access inside, one past the frame",
            &[
                STACK_DOWN_16,
                STORE_X0_AT_SP,
                LOAD_X1_AT_SP_16,
                STACK_UP_16,
                RETURN,
            ],
            (1, 1),
        ),
        (
            "two moves down in a row",
            &[
                STACK_DOWN_16,
                STACK_DOWN_16,
                STORE_X0_AT_SP,
                LOAD_X2_AT_SP_24,
                STACK_UP_32,
                RETURN,
            ],
            (0, 1),
        ),
        (
            "two moves down a system call apart",
            &[
                STACK_DOWN_16,
                SYSTEM_CALL,
                STACK_DOWN_16,
                STORE_X0_AT_SP,
                LOAD_X2_AT_SP_24,
                STACK_UP_32,
                RETURN,
            ],
            (0, 2),
        ),
    ];
    for (case, words, expected) in cases {
        assert_eq!(
            checked(words),
            expected,
            "{case}: the accesses checked and the frame checks"
        );
    }
}

/// CBZ X0 two instructions on (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/CBZ--Compare-and-branch-on-zero->).
const SKIP_ONE_IF_X0_ZERO: u32 = 0xB400_0040;

/// A frame both ways to a point know stays known there: a store inside it after the ways meet needs no check of its
/// own.
#[test]
fn a_frame_known_on_both_ways_to_a_point_holds_there() {
    assert_eq!(
        checked(&[
            STACK_DOWN_32,
            SKIP_ONE_IF_X0_ZERO,
            ADD_ONE_TO_X1,
            STORE_X0_AT_SP,
            STACK_UP_32,
            RETURN,
        ]),
        (0, 1),
        "the accesses checked alone and the frame checks"
    );
}

/// MOVZ X9, #7 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/MOVZ--Move-wide-with-zero->).
const SEVEN_INTO_X9: u32 = 0xD280_00E9;
/// MOVZ X0, #3.
const THREE_INTO_X0: u32 = 0xD280_0060;
/// ADD X9, X9, #1.
const ADD_ONE_TO_X9: u32 = 0x9100_0529;
/// Where x9 is kept in the thread block: its place in [`wcontainers_abi::RegisterBlock`].
const X9_IN_THE_BLOCK: u64 =
    (std::mem::offset_of!(wcontainers_abi::RegisterBlock, x) + 9 * 8) as u64;

/// In the code of the words translated at full look-ahead for size: the stores of x9 to the thread block and its
/// loads from it between a loop's start and its last branch back to it (each turn runs those), and its loads in all.
fn x9_in_the_block(words: &[u32]) -> (usize, usize, usize) {
    let wasm = translated(words, LookAhead::Full, Optimise::Size).modules[0]
        .wasm
        .clone();
    let mut counts = (0, 0, 0);
    for payload in Parser::new(0).parse_all(&wasm) {
        let Payload::CodeSectionEntry(body) = payload.expect("a module the parser reads") else {
            continue;
        };
        // The blocks open, innermost last: where each starts, and for a loop where its last branch back is so far.
        let mut open: Vec<(bool, usize)> = Vec::new();
        let mut turns: Vec<(usize, usize)> = Vec::new();
        let mut back = std::collections::HashMap::new();
        let (mut stored, mut loaded) = (Vec::new(), Vec::new());
        let mut operators = body.get_operators_reader().expect("operators");
        let mut at = 0;
        while !operators.eof() {
            let mut branch = |depth: u32, open: &[(bool, usize)]| {
                let (is_loop, start) = open[open.len() - 1 - depth as usize];
                if is_loop {
                    back.insert(start, at);
                }
            };
            match operators.read().expect("an operator") {
                Operator::Loop { .. } => open.push((true, at)),
                Operator::Block { .. } | Operator::If { .. } | Operator::TryTable { .. } => {
                    open.push((false, at))
                }
                Operator::End => {
                    if let Some((true, start)) = open.pop()
                        && let Some(&last) = back.get(&start)
                    {
                        turns.push((start, last));
                    }
                }
                Operator::Br { relative_depth } | Operator::BrIf { relative_depth } => {
                    branch(relative_depth, &open)
                }
                Operator::I64Store { memarg } if memarg.offset == X9_IN_THE_BLOCK => {
                    stored.push(at)
                }
                Operator::I64Load { memarg } if memarg.offset == X9_IN_THE_BLOCK => loaded.push(at),
                _ => {}
            }
            at += 1;
        }
        let in_a_turn = |at: &usize| turns.iter().any(|&(start, last)| start < *at && *at < last);
        counts.0 += stored.iter().filter(|at| in_a_turn(at)).count();
        counts.1 += loaded.iter().filter(|at| in_a_turn(at)).count();
        counts.2 += loaded.len();
    }
    counts
}

/// A register a loop neither reads nor writes is written back before the loop and loaded again where the loop is
/// left, so no turn of the loop stores or loads it: x9, set before a loop that counts x0 down and added to after, is
/// loaded once, after the loop.
#[test]
fn a_register_a_loop_leaves_alone_stays_in_the_thread_block_through_it() {
    assert_eq!(
        x9_in_the_block(&[
            SEVEN_INTO_X9,
            THREE_INTO_X0,
            SUBTRACT_ONE,
            BRANCH_BACK_UNLESS_ZERO,
            ADD_ONE_TO_X9,
            RETURN,
        ]),
        (0, 0, 1),
        "x9's stores and loads in a turn of the loop, and its loads in all"
    );
}

/// Plain accesses through one base register that is not the stack pointer, all reads or all writes, within
/// one page of each other, are checked once as a group, and a lone access by itself; writing the base
/// otherwise than by the access's own write back starts a new group, and the base moved by a write back counts.
#[test]
fn accesses_through_one_base_within_a_page_are_checked_once() {
    let cases: [(&str, &[u32], (u64, u64)); 6] = [
        (
            "three reads and a write",
            &[
                LOAD_X1_AT_X0,
                LOAD_X2_AT_X0_8,
                LOAD_X3_AT_X0_16,
                STORE_X1_AT_X0_24,
                RETURN,
            ],
            (1, 1),
        ),
        (
            "the base written between",
            &[LOAD_X1_AT_X0, ADD_8_TO_X0, LOAD_X2_AT_X0, RETURN],
            (2, 0),
        ),
        (
            "a page apart, end to end",
            &[LOAD_X1_AT_X0, LOAD_X2_AT_X0_4088, RETURN],
            (0, 1),
        ),
        (
            "past a page",
            &[LOAD_X1_AT_X0, LOAD_X2_AT_X0_4096, RETURN],
            (2, 0),
        ),
        (
            "after a post-index write back",
            &[LOAD_X1_AT_X0_THEN_8, LOAD_X2_AT_X0, RETURN],
            (0, 1),
        ),
        (
            "after a pre-index write back",
            &[LOAD_X1_AT_X0_8_FIRST, LOAD_X2_AT_X0, RETURN],
            (0, 1),
        ),
    ];
    for (case, words, expected) in cases {
        assert_eq!(
            checked(words),
            expected,
            "{case}: the accesses checked alone and the group checks"
        );
    }
}

/// BL two instructions on (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/BL--Branch-with-link->).
const CALL_TWO_ON: u32 = 0x9400_0002;
/// BL three instructions on.
const CALL_THREE_ON: u32 = 0x9400_0003;
/// ADR X1 two instructions on (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/ADR--Form-PC-relative-address->).
const ADDRESS_TWO_ON: u32 = 0x1000_0041;

/// How many pieces of the lookup table each means found, in [`Means::ALL`] order, with only the start given.
fn found(given: u64, call: u64, built: u64, cut: u64) -> [u64; Means::ALL.len()] {
    let mut found = [0; Means::ALL.len()];
    found[Means::Given as usize] = given;
    found[Means::Call as usize] = call;
    found[Means::Built as usize] = built;
    found[Means::Cut as usize] = cut;
    found
}

/// A direct call's target and an address the code builds that points into code are entries of pieces of their
/// own, an entry found both ways counted as a call; a run of plain instructions longer than a function's
/// blocks may be is one block, so its function is not cut.
#[test]
fn calls_and_built_addresses_are_entries_and_one_block_is_not_cut() {
    let second = 2 * INSTRUCTION_BYTES;
    let third = 3 * INSTRUCTION_BYTES;
    let mut long_block = vec![ADD_ONE_TO_X1; FUNCTION_BLOCKS + 1];
    long_block.push(RETURN);
    let cases: [(&str, &[u32], Vec<u64>, [u64; Means::ALL.len()]); 4] = [
        (
            "a call",
            &[CALL_TWO_ON, RETURN, ADD_ONE_TO_X1, RETURN],
            vec![0, second],
            found(1, 1, 0, 0),
        ),
        (
            "a built address",
            &[ADDRESS_TWO_ON, RETURN, ADD_ONE_TO_X1, RETURN],
            vec![0, second],
            found(1, 0, 1, 0),
        ),
        (
            "an address called and built",
            &[CALL_THREE_ON, ADDRESS_TWO_ON, RETURN, ADD_ONE_TO_X1, RETURN],
            vec![0, third],
            found(1, 1, 0, 0),
        ),
        ("one long block", &long_block, vec![0], found(1, 0, 0, 0)),
    ];
    for (case, words, pieces, expected) in cases {
        let translation = translated(words, LookAhead::Full, Optimise::Speed);
        assert_eq!(
            (translation.pieces().collect::<Vec<_>>(), translation.found),
            (pieces, expected),
            "{case}: the pieces and what found them"
        );
    }
}

/// B to the next instruction (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/B--Branch->).
const BRANCH_TO_NEXT: u32 = 0x1400_0001;

/// A function of one block more than a function may have is cut in two, and a part that still has too many is cut
/// again: a chain of branches each to the next instruction is that many blocks in one order, and the cut is where
/// the second half of the instructions in that order starts, between two blocks or inside one.
#[test]
fn a_function_of_too_many_blocks_is_cut_in_halves_until_none_has_too_many() {
    // An instruction's part is its place times the parts over the count: the second of two parts starts at the
    // first place whose double reaches the count.
    let half = |count: usize| count.div_ceil(2);
    let offset = |place: usize| place as u64 * INSTRUCTION_BYTES;
    let chain = vec![BRANCH_TO_NEXT; FUNCTION_BLOCKS];
    // The chain then a return alone: the halves have few enough blocks.
    let mut short_last = chain.clone();
    short_last.push(RETURN);
    let short_half = half(short_last.len());
    // The chain then a block twice as long: its first half holds the whole chain and the start of that block, one
    // block too many, so it is cut at its own half too.
    let mut long_last = chain;
    long_last.extend(vec![ADD_ONE_TO_X1; 2 * FUNCTION_BLOCKS]);
    long_last.push(RETURN);
    let long_half = half(long_last.len());
    // The chain then two instructions, so the count is even and the places of the halves meet exactly.
    let mut even = vec![BRANCH_TO_NEXT; FUNCTION_BLOCKS];
    even.extend([ADD_ONE_TO_X1, RETURN]);
    let even_half = half(even.len());
    let cases = [
        (
            "short last block",
            short_last,
            vec![0, offset(short_half)],
            1,
        ),
        ("an even count", even, vec![0, offset(even_half)], 1),
        (
            "long last block",
            long_last,
            vec![0, offset(half(long_half)), offset(long_half)],
            2,
        ),
    ];
    for (case, words, pieces, cuts) in cases {
        let translation = translated(&words, LookAhead::Full, Optimise::Speed);
        assert_eq!(
            (translation.pieces().collect::<Vec<_>>(), translation.found),
            (pieces, found(1, 0, 0, cuts)),
            "{case}: the pieces and what found them"
        );
    }
}

/// The places a translation of the words at full look-ahead, with the checks given left out, may call the stop hook
/// and may leave because the engine's stack is nearly full.
fn stop_and_depth_sites(words: &[u32], starts: &[u64], omit: Omit) -> (u64, u64) {
    let blob = blob(words);
    let translation = translate_omitting::<Arm64>(
        &blob,
        0..blob.len() as u64,
        None,
        starts,
        LookAhead::Full,
        Optimise::Speed,
        ProgressCount::Absent,
        HOST,
        Offer::default(),
        omit,
    )
    .expect("a translation");
    translation
        .modules
        .iter()
        .fold((0, 0), |(stops, depths), module| {
            (
                stops + module.sites[Reason::StoppedByFlag as usize],
                depths + module.sites[Reason::StackNearlyFull as usize],
            )
        })
}

/// A piece's entry looks at the stop flag and at the engine's stack in one check, and nothing else there looks at the
/// stack; a return and a system call look at the stop flag; with the stop checks left out only the one after a system
/// call stays.
#[test]
fn the_stop_and_depth_checks_are_at_entries_returns_and_system_calls() {
    let stop_left_out = Omit {
        stop: true,
        ..Omit::default()
    };
    let cases: [(&str, &[u32], Omit, (u64, u64)); 4] = [
        ("a return", &[RETURN], Omit::default(), (2, 1)),
        (
            "a call and two returns, two pieces",
            &[CALL_TWO_ON, RETURN, ADD_ONE_TO_X1, RETURN],
            Omit::default(),
            (4, 2),
        ),
        (
            "a system call and a return",
            &[SYSTEM_CALL, RETURN],
            Omit::default(),
            (3, 1),
        ),
        (
            "a system call and a return, stop checks left out",
            &[SYSTEM_CALL, RETURN],
            stop_left_out,
            (1, 0),
        ),
    ];
    for (case, words, omit, expected) in cases {
        assert_eq!(
            stop_and_depth_sites(words, &[0], omit),
            expected,
            "{case}: the stop checks and the depth checks"
        );
    }
}

/// B two instructions on (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/B--Branch->).
const BRANCH_TWO_ON: u32 = 0x1400_0002;

/// With no stop check at its entry, a piece checks the engine's stack there only when it can be part of deep
/// recursion: when it calls, jumps through a register, jumps to another piece or falls through into one.
#[test]
fn without_entry_stop_checks_only_pieces_that_call_or_leave_check_the_stack() {
    let stop_left_out = Omit {
        stop: true,
        ..Omit::default()
    };
    // The loop placed after two words, so its first block, which falls through into its second, is not at 0.
    let mut loop_after_two = vec![RETURN, RETURN];
    loop_after_two.extend(LOOP_AFTER_ENTRY);
    let loop_start = 2 * INSTRUCTION_BYTES;
    let cases: [(&str, &[u32], &[u64], u64); 6] = [
        ("a return", &[RETURN], &[0], 0),
        ("a loop and a return", &loop_after_two, &[loop_start], 0),
        ("a jump through a register", &[BRANCH_TO_X2], &[0], 1),
        (
            "a jump to another piece",
            &[BRANCH_TWO_ON, RETURN, ADD_ONE_TO_X1, RETURN],
            &[0, 2 * INSTRUCTION_BYTES],
            1,
        ),
        (
            "a fall into another piece",
            &[ADD_ONE_TO_X1, ADD_ONE_TO_X1, RETURN],
            &[0, INSTRUCTION_BYTES],
            1,
        ),
        (
            "a call",
            &[CALL_TWO_ON, RETURN, ADD_ONE_TO_X1, RETURN],
            &[0],
            1,
        ),
    ];
    for (case, words, starts, expected) in cases {
        assert_eq!(
            stop_and_depth_sites(words, starts, stop_left_out).1,
            expected,
            "{case}: the depth checks"
        );
    }
}

/// ADD SP, SP, #0: a move of the stack pointer by nothing.
const STACK_BY_NOTHING: u32 = 0x9100_03FF;
/// SUB SP, SP, #15, LSL #12: a page less than one frame check may cover.
const STACK_DOWN_15_PAGES: u32 = 0xD140_3FFF;
/// SUB SP, SP, #1, LSL #12: a page.
const STACK_DOWN_A_PAGE: u32 = 0xD140_07FF;
/// SUB SP, SP, #100.
const STACK_DOWN_100: u32 = 0xD101_93FF;

/// The pages one frame check of the most bytes it covers checks, each a place that may leave to code that checks
/// every access.
const PAGES_OF_THE_MOST: u64 =
    wcontainers_translator::contract::FRAME_CHECK_BYTES / wcontainers_abi::PAGE_SIZE;

/// The moves down one frame check covers: those that follow with only plain code between, a move by nothing among
/// them, up to [`wcontainers_translator::contract::FRAME_CHECK_BYTES`] in all; each page it checks may leave, so 15
/// pages and 100 bytes, then a page and 100 bytes, check 16 and 2 pages, where one check of them all would check 17.
#[test]
fn a_frame_check_covers_the_moves_down_that_follow_up_to_its_most() {
    let cases: [(&str, &[u32], (u64, u64)); 3] = [
        (
            "two moves down a store apart",
            &[
                STACK_DOWN_16,
                STORE_X0_AT_SP,
                STACK_DOWN_16,
                STORE_X0_AT_SP,
                LOAD_X2_AT_SP_24,
                STACK_UP_32,
                RETURN,
            ],
            (0, 1),
        ),
        (
            "two moves down a move by nothing apart",
            &[
                STACK_DOWN_16,
                STACK_BY_NOTHING,
                STACK_DOWN_16,
                STORE_X0_AT_SP,
                LOAD_X2_AT_SP_24,
                STACK_UP_32,
                RETURN,
            ],
            (0, 1),
        ),
        (
            "moves down past the most one check covers, each check a page and a little",
            &[
                STACK_DOWN_15_PAGES,
                STACK_DOWN_100,
                STACK_DOWN_A_PAGE,
                STACK_DOWN_100,
                RETURN,
            ],
            (0, PAGES_OF_THE_MOST + 2),
        ),
    ];
    for (case, words, expected) in cases {
        assert_eq!(
            checked(words),
            expected,
            "{case}: the accesses checked and the frame checks"
        );
    }
}

/// A host that needs no fix-up, for x86-64.
const HOST_X86_64: wcontainers_x86::Host = wcontainers_x86::Host {
    x86_nans: true,
    fused_multiply_add: true,
};

/// `sub rsp, imm32` (<https://www.felixcloutier.com/x86/sub>) with the bytes given.
fn stack_down_x86_64(bytes: u32) -> Vec<u8> {
    [&[0x48, 0x81, 0xEC][..], &bytes.to_le_bytes()].concat()
}

/// `add rsp, imm32` (<https://www.felixcloutier.com/x86/add>) with the bytes given.
fn stack_up_x86_64(bytes: u32) -> Vec<u8> {
    [&[0x48, 0x81, 0xC4][..], &bytes.to_le_bytes()].concat()
}

/// `mov [rsp], rax` (<https://www.felixcloutier.com/x86/mov>).
const STORE_RAX_AT_RSP: [u8; 4] = [0x48, 0x89, 0x04, 0x24];
/// `syscall` (<https://www.felixcloutier.com/x86/syscall>).
const SYSTEM_CALL_X86_64: [u8; 2] = [0x0F, 0x05];
/// `ret` (<https://www.felixcloutier.com/x86/ret>).
const RETURN_X86_64: [u8; 1] = [0xC3];
/// x86-64's red zone below the stack pointer, which a frame check covers too.
const RED_ZONE_X86_64: u32 = 128;
/// The return address a call leaves at the stack pointer, which a frame check covers when nothing is known.
const RETURN_ADDRESS_X86_64: u32 = 8;

/// [`checked`] for x86-64 code.
fn checked_x86_64(blob: &[u8]) -> (u64, u64) {
    let translation = translate::<X86_64>(
        blob,
        0..blob.len() as u64,
        None,
        &[0],
        LookAhead::Full,
        Optimise::Speed,
        ProgressCount::Absent,
        HOST_X86_64,
        wcontainers_x86::Offer::default(),
    )
    .expect("a translation");
    let sites = translation.modules[0].sites;
    (
        sites[Reason::MemoryFault as usize],
        sites[Reason::LeftToAddress as usize],
    )
}

/// On x86-64 a frame check covers the red zone below the moves down and, with nothing known, the return address
/// above, so a return reads it unchecked; it reaches no further than the most one check covers, not by a byte, each
/// page it checks a place that may leave; a move down after a system call, even by a byte, checks again what the frame
/// does not cover with its red zone.
#[test]
fn a_frame_check_covers_the_red_zone_and_the_return_address_x86_64() {
    let most = wcontainers_translator::contract::FRAME_CHECK_BYTES as u32;
    let deepest = most - RED_ZONE_X86_64 - RETURN_ADDRESS_X86_64;
    let past = deepest + 1;
    let cases: [(&str, Vec<u8>, (u64, u64)); 5] = [
        (
            "a frame and a return",
            [
                stack_down_x86_64(32),
                STORE_RAX_AT_RSP.to_vec(),
                stack_up_x86_64(32),
                RETURN_X86_64.to_vec(),
            ]
            .concat(),
            (0, 1),
        ),
        (
            "the deepest move one check covers",
            [
                stack_down_x86_64(deepest),
                STORE_RAX_AT_RSP.to_vec(),
                stack_up_x86_64(deepest),
                RETURN_X86_64.to_vec(),
            ]
            .concat(),
            (0, PAGES_OF_THE_MOST),
        ),
        (
            "a move a byte past it",
            [
                stack_down_x86_64(past),
                STORE_RAX_AT_RSP.to_vec(),
                stack_up_x86_64(past),
                RETURN_X86_64.to_vec(),
            ]
            .concat(),
            (2, 0),
        ),
        (
            "two moves down a system call apart",
            [
                stack_down_x86_64(32),
                SYSTEM_CALL_X86_64.to_vec(),
                stack_down_x86_64(16),
                STORE_RAX_AT_RSP.to_vec(),
                stack_up_x86_64(48),
                RETURN_X86_64.to_vec(),
            ]
            .concat(),
            (0, 2),
        ),
        (
            "a move down by a byte after a system call",
            [
                stack_down_x86_64(32),
                SYSTEM_CALL_X86_64.to_vec(),
                stack_down_x86_64(1),
                STORE_RAX_AT_RSP.to_vec(),
                stack_up_x86_64(33),
                RETURN_X86_64.to_vec(),
            ]
            .concat(),
            (0, 2),
        ),
    ];
    for (case, code, expected) in cases {
        assert_eq!(
            checked_x86_64(&code),
            expected,
            "{case}: the accesses checked and the frame checks"
        );
    }
}

/// `test rdi, rdi` (<https://www.felixcloutier.com/x86/test>).
const TEST_RDI_X86_64: [u8; 3] = [0x48, 0x85, 0xFF];
/// `mov rax, [rsp+16]` (<https://www.felixcloutier.com/x86/mov>).
const LOAD_RAX_AT_RSP_16: [u8; 5] = [0x48, 0x8B, 0x44, 0x24, 0x10];

/// Two ways whose known frames only touch where they meet: one moves down too far for one check, so what it knows is
/// left far above the stack pointer; the other moves down by one check's reach. Nothing is known after they meet, so
/// the move down there checks the return address with its frame, and the load just above that move needs no check of
/// its own.
#[test]
fn frames_that_only_touch_where_ways_meet_leave_nothing_known_x86_64() {
    let code = [
        stack_down_x86_64(16),
        TEST_RDI_X86_64.to_vec(),
        // jz past the first way's 9 bytes (<https://www.felixcloutier.com/x86/jcc>).
        vec![0x74, 0x09],
        stack_down_x86_64(65552),
        // jmp past the second way's 7 bytes (<https://www.felixcloutier.com/x86/jmp>).
        vec![0xEB, 0x07],
        stack_down_x86_64(65400),
        stack_down_x86_64(16),
        LOAD_RAX_AT_RSP_16.to_vec(),
        RETURN_X86_64.to_vec(),
    ]
    .concat();
    assert_eq!(checked_x86_64(&code).0, 0, "the accesses checked alone");
}

/// A known frame left a few bytes above where a check reaches: one way moves down too far for one check, then up
/// short of where it started, so what it knows lies the gap above the stack pointer; the move down after checks up
/// to the stack pointer only. The frame joins the check only where they touch: across a gap of even a byte, the
/// load that reads into it is checked alone.
#[test]
fn a_frame_a_gap_above_a_check_stays_apart_from_it_x86_64() {
    let far = 65552;
    for (gap, expected) in [(0, 0), (1, 1), (8, 1)] {
        let code = [
            stack_down_x86_64(16),
            stack_down_x86_64(far),
            stack_up_x86_64(far - RED_ZONE_X86_64 - gap),
            stack_down_x86_64(16),
            LOAD_RAX_AT_RSP_16.to_vec(),
            RETURN_X86_64.to_vec(),
        ]
        .concat();
        assert_eq!(
            checked_x86_64(&code).0,
            expected,
            "a gap of {gap} bytes: the accesses checked alone"
        );
    }
}

/// `mov rax, [rsp + disp32]` (<https://www.felixcloutier.com/x86/mov>) with the displacement given.
fn load_rax_at_rsp_x86_64(displacement: i32) -> Vec<u8> {
    [&[0x48, 0x8B, 0x84, 0x24][..], &displacement.to_le_bytes()].concat()
}

/// `test rdi, rdi; jz` past a second `test rdi, rdi`: two ways that meet after it, with the stack pointer unchanged.
fn two_ways_x86_64() -> Vec<u8> {
    [&TEST_RDI_X86_64[..], &[0x74, 0x03], &TEST_RDI_X86_64[..]].concat()
}

/// The frame after a move down of 32 bytes reaches from the red zone's bottom, 128 bytes below the stack pointer, up to
/// the end of the return address, 40 above it; after a move up it reaches no lower than the red zone's bottom. A load
/// is checked alone exactly when it reaches a byte past that, straight on and after two ways meet.
#[test]
fn a_load_is_checked_alone_exactly_when_it_reaches_past_the_frame_x86_64() {
    let down = 32;
    let below = -(RED_ZONE_X86_64 as i32);
    let above = (down + RETURN_ADDRESS_X86_64) as i32 - 8;
    for (place, ways) in [
        ("straight on", Vec::new()),
        ("after two ways meet", two_ways_x86_64()),
    ] {
        for (displacement, expected) in [(below, 0), (below - 1, 1), (above, 0), (above + 1, 1)] {
            let code = [
                stack_down_x86_64(down),
                ways.clone(),
                load_rax_at_rsp_x86_64(displacement),
                stack_up_x86_64(down),
                RETURN_X86_64.to_vec(),
            ]
            .concat();
            assert_eq!(
                checked_x86_64(&code),
                (expected, 1),
                "{place}, a load at {displacement}: the accesses checked alone and the frame checks"
            );
        }
    }
    let deep = 160;
    for (displacement, expected) in [(below, 0), (below - 1, 1)] {
        let code = [
            stack_down_x86_64(deep),
            stack_up_x86_64(deep),
            load_rax_at_rsp_x86_64(displacement),
            RETURN_X86_64.to_vec(),
        ]
        .concat();
        assert_eq!(
            checked_x86_64(&code),
            (expected, 1),
            "after a move up, a load at {displacement}: the accesses checked alone and the frame checks"
        );
    }
}

/// `mov rax, [rdi]` (<https://www.felixcloutier.com/x86/mov>).
const LOAD_RAX_AT_RDI: [u8; 3] = [0x48, 0x8B, 0x07];

/// `mov al, [rdi + disp32]` with the displacement given.
fn load_al_at_rdi_x86_64(displacement: i32) -> Vec<u8> {
    [&[0x8A, 0x87][..], &displacement.to_le_bytes()].concat()
}

/// Two loads through one base are checked once as a group while they lie within a page, end to end, and each alone a
/// byte past that; the return reads its address unchecked by any frame, so alone.
#[test]
fn a_group_reaches_a_page_and_not_a_byte_more_x86_64() {
    let page = wcontainers_abi::PAGE_SIZE as i32;
    for (last, expected) in [(page - 1, (1, 1)), (page, (3, 0))] {
        let code = [
            LOAD_RAX_AT_RDI.to_vec(),
            load_al_at_rdi_x86_64(last),
            RETURN_X86_64.to_vec(),
        ]
        .concat();
        assert_eq!(
            checked_x86_64(&code),
            expected,
            "a byte loaded at {last}: the accesses checked alone and the group checks"
        );
    }
}

/// `mov al, [rsp + disp32]` (<https://www.felixcloutier.com/x86/mov>) with the displacement given.
fn load_al_at_rsp_x86_64(displacement: i32) -> Vec<u8> {
    [&[0x8A, 0x84, 0x24][..], &displacement.to_le_bytes()].concat()
}

/// `push qword [rsp + disp32]` (<https://www.felixcloutier.com/x86/push>), whose address is worked out before the move.
fn push_at_rsp_x86_64(displacement: i32) -> Vec<u8> {
    [&[0xFF, 0xB4, 0x24][..], &displacement.to_le_bytes()].concat()
}

/// `mov rax, [rdi + disp32]` (<https://www.felixcloutier.com/x86/mov>) with the displacement given.
fn load_rax_at_rdi_x86_64(displacement: i32) -> Vec<u8> {
    [&[0x48, 0x8B, 0x87][..], &displacement.to_le_bytes()].concat()
}

/// `jz` (<https://www.felixcloutier.com/x86/jcc>) past the `by` bytes after it.
fn jump_if_zero_x86_64(by: u8) -> Vec<u8> {
    vec![0x74, by]
}

/// `jmp` (<https://www.felixcloutier.com/x86/jmp>) past the `by` bytes after it.
fn jump_x86_64(by: u8) -> Vec<u8> {
    vec![0xEB, by]
}

/// The most bytes one frame check covers.
const MOST_X86_64: u32 = wcontainers_translator::contract::FRAME_CHECK_BYTES as u32;
/// A move down one frame check cannot cover with a frame known, so what is known is left above the stack pointer.
const TOO_FAR_X86_64: u32 = MOST_X86_64 + 16;
/// The bytes a frame known after a move down of 32 with nothing known covers: the red zone, the move and the return
/// address.
const FRAME_OF_32_X86_64: u32 = RED_ZONE_X86_64 + 32 + RETURN_ADDRESS_X86_64;
/// A first move down whose check alone, with the red zone and the return address, covers a page and a byte: so checked
/// apart from the move after it, the two checks take a page more than one check of both would.
const FIRST_OF_TWO_X86_64: u32 =
    wcontainers_abi::PAGE_SIZE as u32 + 1 - RED_ZONE_X86_64 - RETURN_ADDRESS_X86_64;
/// A page, for groups.
const PAGE_X86_64: i32 = wcontainers_abi::PAGE_SIZE as i32;

/// Two ways from a `test rdi, rdi`, the first `first` and the second `second`, that meet after the second.
fn ways_x86_64(first: &[Vec<u8>], second: &[Vec<u8>]) -> Vec<u8> {
    let (first, second) = (first.concat(), second.concat());
    let width = |code: &Vec<u8>| u8::try_from(code.len()).expect("a short way");
    [
        TEST_RDI_X86_64.to_vec(),
        jump_if_zero_x86_64(width(&first) + 2),
        first,
        jump_x86_64(width(&second)),
        second,
    ]
    .concat()
}

/// One place where a frame or group bound is made, joined, shifted or compared: the smallest x86-64 function whose first
/// untested byte sits at that bound, built for a value; the value on the tested side and the one a byte past it; and,
/// at each, the accesses checked alone and the frame and group checks.
struct Bound {
    place: &'static str,
    code: fn(i32) -> Vec<u8>,
    tested: i32,
    untested: i32,
    sites: [(u64, u64); 2],
}

/// Every place a frame or a group's bound is made, joined, shifted or compared, at the byte where what one check tests
/// ends: on the tested side the access goes unchecked or the check is left out, and a byte past it the access is
/// checked alone or the check is made, as the frame and group rules say.
#[test]
fn every_frame_and_group_bound_holds_on_both_sides_of_its_byte_x86_64() {
    let bounds = [
        Bound {
            place: "a check with nothing known: its bottom, the red zone below the move, a shift down, an access's start",
            code: |d| {
                [
                    stack_down_x86_64(32),
                    load_al_at_rsp_x86_64(d),
                    stack_up_x86_64(32),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: -(RED_ZONE_X86_64 as i32),
            untested: -(RED_ZONE_X86_64 as i32) - 1,
            sites: [(0, 1), (1, 1)],
        },
        Bound {
            place: "a check with nothing known: its top, the return address above the move, a shift down, an access's end",
            code: |d| {
                [
                    stack_down_x86_64(32),
                    load_al_at_rsp_x86_64(d),
                    stack_up_x86_64(32),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: (32 + RETURN_ADDRESS_X86_64) as i32 - 1,
            untested: (32 + RETURN_ADDRESS_X86_64) as i32,
            sites: [(0, 1), (1, 1)],
        },
        Bound {
            place: "a check joined to the frame known before it: the joined bottom is the check's",
            code: |d| {
                [
                    stack_down_x86_64(32),
                    SYSTEM_CALL_X86_64.to_vec(),
                    stack_down_x86_64(16),
                    load_al_at_rsp_x86_64(d),
                    stack_up_x86_64(48),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: -(RED_ZONE_X86_64 as i32),
            untested: -(RED_ZONE_X86_64 as i32) - 1,
            sites: [(0, 2), (1, 2)],
        },
        Bound {
            place: "a check joined to the frame known before it: the joined top is the frame's",
            code: |d| {
                [
                    stack_down_x86_64(32),
                    SYSTEM_CALL_X86_64.to_vec(),
                    stack_down_x86_64(16),
                    load_al_at_rsp_x86_64(d),
                    stack_up_x86_64(48),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: (48 + RETURN_ADDRESS_X86_64) as i32 - 1,
            untested: (48 + RETURN_ADDRESS_X86_64) as i32,
            sites: [(0, 2), (1, 2)],
        },
        Bound {
            place: "a check joined to a frame whose top is below the stack pointer: the joined top is the check's",
            code: |d| {
                [
                    stack_down_x86_64(32),
                    stack_up_x86_64(64),
                    stack_down_x86_64(16),
                    load_al_at_rsp_x86_64(d),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: 15,
            untested: 16,
            sites: [(0, 2), (1, 2)],
        },
        Bound {
            place: "a frame left the given gap above a check: joined only when they touch",
            code: |gap| {
                [
                    stack_down_x86_64(16),
                    stack_down_x86_64(TOO_FAR_X86_64),
                    stack_up_x86_64(TOO_FAR_X86_64 - RED_ZONE_X86_64 - gap as u32),
                    stack_down_x86_64(16),
                    LOAD_RAX_AT_RSP_16.to_vec(),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: 0,
            untested: 1,
            sites: [(0, 2), (1, 2)],
        },
        Bound {
            place: "a move down the frame reaches, or falls the given bytes short of, with its red zone: no check, or one",
            code: |short| match short {
                0 => [
                    stack_down_x86_64(16),
                    stack_down_x86_64(16),
                    stack_up_x86_64(32),
                    RETURN_X86_64.to_vec(),
                ]
                .concat(),
                _ => [
                    stack_down_x86_64(32),
                    SYSTEM_CALL_X86_64.to_vec(),
                    stack_down_x86_64(short as u32),
                    stack_up_x86_64(32 + short as u32),
                    RETURN_X86_64.to_vec(),
                ]
                .concat(),
            },
            tested: 0,
            untested: 1,
            sites: [(0, 1), (0, 2)],
        },
        Bound {
            place: "the most one check covers, from a first move",
            code: |down| {
                [
                    stack_down_x86_64(down as u32),
                    STORE_RAX_AT_RSP.to_vec(),
                    stack_up_x86_64(down as u32),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: (MOST_X86_64 - RED_ZONE_X86_64 - RETURN_ADDRESS_X86_64) as i32,
            untested: (MOST_X86_64 - RED_ZONE_X86_64 - RETURN_ADDRESS_X86_64) as i32 + 1,
            sites: [(0, PAGES_OF_THE_MOST), (2, 0)],
        },
        Bound {
            place: "the most one check covers, over a move that follows: one check, or two whose pages are more",
            code: |down| {
                [
                    stack_down_x86_64(FIRST_OF_TWO_X86_64),
                    stack_down_x86_64(down as u32),
                    STORE_RAX_AT_RSP.to_vec(),
                    stack_up_x86_64(FIRST_OF_TWO_X86_64 + down as u32),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: (MOST_X86_64 - RED_ZONE_X86_64 - RETURN_ADDRESS_X86_64 - FIRST_OF_TWO_X86_64)
                as i32,
            untested: (MOST_X86_64 - RED_ZONE_X86_64 - RETURN_ADDRESS_X86_64 - FIRST_OF_TWO_X86_64)
                as i32
                + 1,
            sites: [(0, PAGES_OF_THE_MOST), (0, PAGES_OF_THE_MOST + 2)],
        },
        Bound {
            place: "a move by nothing among the moves one check covers, a move up by a byte ending them",
            code: |up| {
                [
                    stack_down_x86_64(32),
                    load_al_at_rsp_x86_64(-(RED_ZONE_X86_64 as i32) - 1),
                    stack_up_x86_64(up as u32),
                    stack_down_x86_64(16),
                    stack_up_x86_64(48 - up as u32),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: 0,
            untested: 1,
            sites: [(0, 1), (1, 2)],
        },
        Bound {
            place: "a move up by a byte: no frame below the red zone",
            code: |d| {
                [
                    stack_down_x86_64(32),
                    stack_up_x86_64(1),
                    load_al_at_rsp_x86_64(d),
                    stack_up_x86_64(31),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: -(RED_ZONE_X86_64 as i32),
            untested: -(RED_ZONE_X86_64 as i32) - 1,
            sites: [(0, 1), (1, 1)],
        },
        Bound {
            place: "a move up that leaves a byte of the frame, or none: a frame known, or nothing, at the next check",
            code: |up| {
                [
                    stack_down_x86_64(32),
                    stack_up_x86_64(up as u32),
                    stack_down_x86_64(16),
                    load_al_at_rsp_x86_64(16),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: FRAME_OF_32_X86_64 as i32 - 1,
            untested: FRAME_OF_32_X86_64 as i32,
            sites: [(1, 2), (0, 2)],
        },
        Bound {
            place: "a call gives back the frame it had: its top, past the return address it pushed",
            code: |d| {
                [
                    stack_down_x86_64(32),
                    call_x86_64(15),
                    load_al_at_rsp_x86_64(d),
                    stack_up_x86_64(32),
                    RETURN_X86_64.to_vec(),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: (32 + RETURN_ADDRESS_X86_64) as i32 - 1,
            untested: (32 + RETURN_ADDRESS_X86_64) as i32,
            sites: [(1, 2), (2, 2)],
        },
        Bound {
            place: "the return address a call writes below the stack pointer before it, under a frame's top",
            code: |up| {
                [
                    stack_down_x86_64(32),
                    stack_up_x86_64(up as u32),
                    call_x86_64(1),
                    RETURN_X86_64.to_vec(),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: (32 + RETURN_ADDRESS_X86_64) as i32,
            untested: (32 + RETURN_ADDRESS_X86_64) as i32 + 1,
            sites: [(2, 2), (3, 2)],
        },
        Bound {
            place: "a push's read, addressed from the stack pointer before it: its end at the frame's top",
            code: |d| {
                [
                    stack_down_x86_64(32),
                    push_at_rsp_x86_64(d),
                    stack_up_x86_64(40),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: 32,
            untested: 33,
            sites: [(0, 1), (1, 1)],
        },
        Bound {
            place: "a push's read, addressed from the stack pointer before it: its start at the red zone below the push",
            code: |d| {
                [
                    stack_down_x86_64(32),
                    push_at_rsp_x86_64(d),
                    stack_up_x86_64(40),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: -((RETURN_ADDRESS_X86_64 + RED_ZONE_X86_64) as i32),
            untested: -((RETURN_ADDRESS_X86_64 + RED_ZONE_X86_64) as i32) - 1,
            sites: [(0, 1), (1, 1)],
        },
        Bound {
            place: "two ways' frames meet: the bottom of the higher",
            code: |d| {
                let first = [stack_down_x86_64(32)];
                let second = [
                    stack_down_x86_64(32),
                    stack_down_x86_64(TOO_FAR_X86_64),
                    stack_up_x86_64(TOO_FAR_X86_64 - 1),
                ];
                [
                    ways_x86_64(&first, &second),
                    load_al_at_rsp_x86_64(d),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: -(RED_ZONE_X86_64 as i32) + 1,
            untested: -(RED_ZONE_X86_64 as i32),
            sites: [(0, 2), (1, 2)],
        },
        Bound {
            place: "two ways' frames meet: the top of the lower",
            code: |d| {
                let first = [stack_down_x86_64(32)];
                let second = [
                    stack_down_x86_64(32),
                    stack_down_x86_64(TOO_FAR_X86_64),
                    stack_up_x86_64(TOO_FAR_X86_64 - 1),
                ];
                [
                    ways_x86_64(&first, &second),
                    load_al_at_rsp_x86_64(d),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: (32 + RETURN_ADDRESS_X86_64) as i32 - 1,
            untested: (32 + RETURN_ADDRESS_X86_64) as i32,
            sites: [(0, 2), (1, 2)],
        },
        Bound {
            place: "two ways' frames meet in a byte, or only touch: a frame known, or nothing, at the next check",
            code: |up| {
                let first = [stack_down_x86_64(32)];
                let second = [
                    stack_down_x86_64(32),
                    stack_down_x86_64(TOO_FAR_X86_64),
                    stack_up_x86_64(TOO_FAR_X86_64 - up as u32),
                ];
                [
                    ways_x86_64(&first, &second),
                    stack_down_x86_64(16),
                    load_al_at_rsp_x86_64(16),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: FRAME_OF_32_X86_64 as i32 - 1,
            untested: FRAME_OF_32_X86_64 as i32,
            sites: [(1, 3), (0, 3)],
        },
        Bound {
            place: "a group's span: its top, from a later access",
            code: |at| {
                [
                    LOAD_RAX_AT_RDI.to_vec(),
                    load_al_at_rdi_x86_64(at),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: PAGE_X86_64 - 1,
            untested: PAGE_X86_64,
            sites: [(1, 1), (3, 0)],
        },
        Bound {
            place: "a group's span: its bottom, from a later access",
            code: |at| {
                [
                    LOAD_RAX_AT_RDI.to_vec(),
                    load_al_at_rdi_x86_64(at),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: 8 - PAGE_X86_64,
            untested: 8 - PAGE_X86_64 - 1,
            sites: [(1, 1), (3, 0)],
        },
        Bound {
            place: "a group's bottom kept from its second access, against a third",
            code: |at| {
                [
                    load_rax_at_rdi_x86_64(PAGE_X86_64 - 8),
                    load_al_at_rdi_x86_64(0),
                    load_al_at_rdi_x86_64(at),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: PAGE_X86_64 - 1,
            untested: PAGE_X86_64,
            sites: [(1, 1), (2, 1)],
        },
        Bound {
            place: "a group's top kept from its second access, against a third",
            code: |at| {
                [
                    load_al_at_rdi_x86_64(0),
                    load_rax_at_rdi_x86_64(PAGE_X86_64 - 8),
                    load_al_at_rdi_x86_64(at),
                    RETURN_X86_64.to_vec(),
                ]
                .concat()
            },
            tested: 0,
            untested: -1,
            sites: [(1, 1), (2, 1)],
        },
    ];
    for bound in bounds {
        assert_eq!(
            (bound.untested - bound.tested).abs(),
            1,
            "{}: the untested value is a byte past the tested one",
            bound.place
        );
        for (value, sites) in [bound.tested, bound.untested].into_iter().zip(bound.sites) {
            assert_eq!(
                checked_x86_64(&(bound.code)(value)),
                sites,
                "{} at {value}: the accesses checked alone and the frame and group checks",
                bound.place
            );
        }
    }
}

/// SUBS X2, X2, #1 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/SUBS--immediate---Subtract-immediate--setting-flags->).
const COUNT_DOWN_X2: u32 = 0xF100_0442;
/// SUBS X4, X4, #1.
const COUNT_DOWN_X4: u32 = 0xF100_0484;
/// B.NE two instructions back (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/B-cond--Branch-conditionally->).
const BACK_TWO_UNLESS_EQUAL: u32 = 0x54FF_FFC1;
/// B.NE five instructions back.
const BACK_FIVE_UNLESS_EQUAL: u32 = 0x54FF_FF61;
/// LDR X5, [X0].
const LOAD_X5_AT_X0: u32 = 0xF940_0005;

/// A loop at the entry whose one access, through X0, does not move.
const LOOP_AT_ENTRY: [u32; 4] = [LOAD_X1_AT_X0, COUNT_DOWN_X2, BACK_TWO_UNLESS_EQUAL, RETURN];
/// The same loop after one instruction.
const LOOP_AFTER_ONE: [u32; 5] = [
    ADD_ONE_TO_X1,
    LOAD_X1_AT_X0,
    COUNT_DOWN_X2,
    BACK_TWO_UNLESS_EQUAL,
    RETURN,
];
/// A loop with an access of its own through X0 around that loop.
const LOOP_AROUND_A_LOOP: [u32; 8] = [
    ADD_ONE_TO_X1,
    LOAD_X5_AT_X0,
    LOAD_X1_AT_X0,
    COUNT_DOWN_X2,
    BACK_TWO_UNLESS_EQUAL,
    COUNT_DOWN_X4,
    BACK_FIVE_UNLESS_EQUAL,
    RETURN,
];

/// The places a translation of the words at full look-ahead, for speed or size and with the checks given left out,
/// warns that a loop's accesses were not proven allowed at its entry.
fn loop_not_proven_sites(words: &[u32], optimise: Optimise, omit: Omit) -> u64 {
    let blob = blob(words);
    let translation = translate_omitting::<Arm64>(
        &blob,
        0..blob.len() as u64,
        None,
        &[0],
        LookAhead::Full,
        optimise,
        ProgressCount::Absent,
        HOST,
        Offer::default(),
        omit,
    )
    .expect("a translation");
    translation
        .modules
        .iter()
        .map(|module| module.sites[Reason::LoopNotProven as usize])
        .sum()
}

/// A loop whose accesses are proven allowed before it runs gets a copy without their checks where a stop at its
/// jump back can carry on at a place that proves them again: a loop piece, or the entry of the piece, for speed; for
/// size, only a loop with no loop inside it, whose own jump back proves them again. Where no loop piece holds the
/// loop with its checks, the piece holds it, entered when the proof fails, with a warning; with the stop checks left
/// out every such loop gets its copy; with the permission checks left out none does.
#[test]
fn a_proven_loop_has_a_copy_without_checks_where_a_stop_proves_it_again() {
    let stop_left_out = Omit {
        stop: true,
        ..Omit::default()
    };
    let permissions_left_out = Omit {
        permissions: true,
        ..Omit::default()
    };
    let cases: [(&str, &[u32], Optimise, Omit, u64); 7] = [
        (
            "at the entry, for speed",
            &LOOP_AT_ENTRY,
            Optimise::Speed,
            Omit::default(),
            1,
        ),
        (
            "after the entry, for speed: in its loop piece",
            &LOOP_AFTER_ONE,
            Optimise::Speed,
            Omit::default(),
            1,
        ),
        (
            "after the entry, for size",
            &LOOP_AFTER_ONE,
            Optimise::Size,
            Omit::default(),
            1,
        ),
        (
            "around a loop, for speed: in each loop piece",
            &LOOP_AROUND_A_LOOP,
            Optimise::Speed,
            Omit::default(),
            2,
        ),
        (
            "around a loop, for size: only the inner loop",
            &LOOP_AROUND_A_LOOP,
            Optimise::Size,
            Omit::default(),
            1,
        ),
        (
            "around a loop, for size, stop checks left out: the outer loop, and the inner in each of its copies",
            &LOOP_AROUND_A_LOOP,
            Optimise::Size,
            stop_left_out,
            3,
        ),
        (
            "at the entry, permission checks left out",
            &LOOP_AT_ENTRY,
            Optimise::Speed,
            permissions_left_out,
            0,
        ),
    ];
    for (case, words, optimise, omit, expected) in cases {
        assert_eq!(
            loop_not_proven_sites(words, optimise, omit),
            expected,
            "{case}: the places that warn of a loop not proven"
        );
    }
}

/// AESE V0.16B, V1.16B (<https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/AESE--AES-single-round-encryption->):
/// of a feature the CPU we present does not have.
const AES_ROUND: u32 = 0x4E28_4820;
/// BRK #0 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/BRK--Breakpoint-instruction->).
const BREAKPOINT: u32 = 0xD420_0000;
/// `sysenter` (<https://www.felixcloutier.com/x86/sysenter>), which x86-64 Linux does not take, warned of, then `ret`.
const SYSENTER_X86_64: [u8; 3] = [0x0F, 0x34, 0xC3];

/// An instruction of a feature not offered is a place that reaches an unsupported instruction, a breakpoint is
/// not; a guest's own warning is a place of its own reason.
#[test]
fn unsupported_instructions_and_guest_warnings_are_counted_where_they_are() {
    for (case, words, expected) in [
        ("a feature not offered", [AES_ROUND, RETURN], 1),
        ("a breakpoint", [BREAKPOINT, RETURN], 0),
    ] {
        let translation = translated(&words, LookAhead::Full, Optimise::Speed);
        assert_eq!(
            translation.modules[0].sites[Reason::UnsupportedInstructionReached as usize],
            expected,
            "{case}: the places that reach an unsupported instruction"
        );
    }
    let translation = translate::<X86_64>(
        &SYSENTER_X86_64,
        0..SYSENTER_X86_64.len() as u64,
        None,
        &[0],
        LookAhead::Full,
        Optimise::Speed,
        ProgressCount::Absent,
        HOST_X86_64,
        wcontainers_x86::Offer::default(),
    )
    .expect("a translation");
    let guest_reasons =
        &translation.modules[0].sites[wcontainers_guest_cpu::GUEST_REASONS as usize..];
    assert_eq!(
        guest_reasons.iter().sum::<u64>(),
        1,
        "the places of the guest's own reasons"
    );
}

/// `mov rax, [rsp - 200]`: below x86-64's red zone.
const LOAD_BELOW_THE_RED_ZONE_X86_64: [u8; 8] = [0x48, 0x8B, 0x84, 0x24, 0x38, 0xFF, 0xFF, 0xFF];
/// `mov rax, [rsp - 128]`: the red zone's lowest word.
const LOAD_RED_ZONE_BOTTOM_X86_64: [u8; 5] = [0x48, 0x8B, 0x44, 0x24, 0x80];

/// `call` the instruction `by` bytes past the end of the call (<https://www.felixcloutier.com/x86/call>).
fn call_x86_64(by: u32) -> Vec<u8> {
    [&[0xE8][..], &by.to_le_bytes()].concat()
}

/// The frame of x86-64 code: a move up leaves no frame below the red zone, a move by nothing changes nothing, a
/// move up past the whole frame leaves none, a call gives back the frame it had (a place that may leave when the
/// callee did not give the stack pointer back), and the return address a call pushes is checked by itself, with no
/// frame check, as the callee checks its own.
#[test]
fn what_x86_64_moves_and_calls_leave_of_a_frame() {
    let tail = [&RETURN_X86_64[..], &RETURN_X86_64].concat();
    let cases: [(&str, Vec<u8>, (u64, u64)); 5] = [
        (
            "a move up, then a load below the red zone",
            [
                stack_down_x86_64(256),
                stack_up_x86_64(256),
                LOAD_BELOW_THE_RED_ZONE_X86_64.to_vec(),
                RETURN_X86_64.to_vec(),
            ]
            .concat(),
            (1, 1),
        ),
        (
            "two moves down a move by nothing apart",
            [
                stack_down_x86_64(16),
                stack_up_x86_64(0),
                stack_down_x86_64(16),
                STORE_RAX_AT_RSP.to_vec(),
                stack_up_x86_64(32),
                RETURN_X86_64.to_vec(),
            ]
            .concat(),
            (0, 1),
        ),
        (
            "a move up past the whole frame, then a frame and a return",
            [
                stack_down_x86_64(32),
                stack_up_x86_64(32 + RETURN_ADDRESS_X86_64 + RED_ZONE_X86_64),
                stack_down_x86_64(16),
                STORE_RAX_AT_RSP.to_vec(),
                stack_up_x86_64(16),
                RETURN_X86_64.to_vec(),
            ]
            .concat(),
            (0, 2),
        ),
        (
            "a frame, a call, a load at the red zone's bottom, and the callee's return",
            [
                stack_down_x86_64(32),
                call_x86_64(13),
                LOAD_RED_ZONE_BOTTOM_X86_64.to_vec(),
                stack_up_x86_64(32),
                RETURN_X86_64.to_vec(),
                RETURN_X86_64.to_vec(),
            ]
            .concat(),
            (1, 2),
        ),
        (
            "a call and two returns",
            [call_x86_64(1), tail].concat(),
            (3, 0),
        ),
    ];
    for (case, code, expected) in cases {
        assert_eq!(
            checked_x86_64(&code),
            expected,
            "{case}: the accesses checked and the frame and group checks"
        );
    }
}

/// `mov eax, [rcx * 4 + 0x1000]` (<https://www.felixcloutier.com/x86/mov>).
const LOAD_INDEXED_X86_64: [u8; 7] = [0x8B, 0x04, 0x8D, 0x00, 0x10, 0x00, 0x00];
/// `mov ebx, [rcx * 4 + 0x1008]`.
const LOAD_INDEXED_NEXT_X86_64: [u8; 7] = [0x8B, 0x1C, 0x8D, 0x08, 0x10, 0x00, 0x00];
/// `mov eax, [0x1000]`.
const LOAD_ABSOLUTE_X86_64: [u8; 7] = [0x8B, 0x04, 0x25, 0x00, 0x10, 0x00, 0x00];
/// `mov ebx, [0x1008]`.
const LOAD_ABSOLUTE_NEXT_X86_64: [u8; 7] = [0x8B, 0x1C, 0x25, 0x08, 0x10, 0x00, 0x00];
/// `mov eax, [rsp]`.
const LOAD_AT_RSP_X86_64: [u8; 3] = [0x8B, 0x04, 0x24];
/// `mov ebx, [rsp + 8]`.
const LOAD_AT_RSP_8_X86_64: [u8; 4] = [0x8B, 0x5C, 0x24, 0x08];
/// The `fs` segment prefix.
const FS_X86_64: u8 = 0x64;
/// `wrfsbase rax` (<https://www.felixcloutier.com/x86/wrfsbase:wrgsbase>).
const WRITE_FS_BASE_X86_64: [u8; 5] = [0xF3, 0x48, 0x0F, 0xAE, 0xD0];

/// The same access through `fs`.
fn through_fs(access: &[u8]) -> Vec<u8> {
    [&[FS_X86_64][..], access].concat()
}

/// On x86-64 accesses are grouped by a general register other than the stack pointer as base or by a segment base
/// alone, never by an index alone, an absolute address, a segment base with an index or the stack pointer with a
/// segment base; writing the segment base starts its groups afresh.
/// The return reads its address unchecked by no frame.
#[test]
fn x86_64_accesses_are_grouped_by_base_or_segment_base_alone() {
    let cases: [(&str, Vec<u8>, (u64, u64)); 6] = [
        (
            "an index alone",
            [
                &LOAD_INDEXED_X86_64[..],
                &LOAD_INDEXED_NEXT_X86_64,
                &RETURN_X86_64,
            ]
            .concat(),
            (3, 0),
        ),
        (
            "absolute addresses",
            [
                &LOAD_ABSOLUTE_X86_64[..],
                &LOAD_ABSOLUTE_NEXT_X86_64,
                &RETURN_X86_64,
            ]
            .concat(),
            (3, 0),
        ),
        (
            "a segment base alone",
            [
                through_fs(&LOAD_ABSOLUTE_X86_64),
                through_fs(&LOAD_ABSOLUTE_NEXT_X86_64),
                RETURN_X86_64.to_vec(),
            ]
            .concat(),
            (1, 1),
        ),
        (
            "a segment base and an index",
            [
                through_fs(&LOAD_INDEXED_X86_64),
                through_fs(&LOAD_INDEXED_NEXT_X86_64),
                RETURN_X86_64.to_vec(),
            ]
            .concat(),
            (3, 0),
        ),
        (
            "the stack pointer with a segment base",
            [
                through_fs(&LOAD_AT_RSP_X86_64),
                through_fs(&LOAD_AT_RSP_8_X86_64),
                RETURN_X86_64.to_vec(),
            ]
            .concat(),
            (3, 0),
        ),
        (
            "the segment base written between",
            [
                through_fs(&LOAD_ABSOLUTE_X86_64),
                WRITE_FS_BASE_X86_64.to_vec(),
                through_fs(&LOAD_ABSOLUTE_NEXT_X86_64),
                RETURN_X86_64.to_vec(),
            ]
            .concat(),
            (3, 0),
        ),
    ];
    for (case, code, expected) in cases {
        assert_eq!(
            checked_x86_64(&code),
            expected,
            "{case}: the accesses checked and the group checks"
        );
    }
}

/// LDR X1, [X0, #2048].
const LOAD_X1_AT_X0_2048: u32 = 0xF944_0001;
/// LDR X2, [X0, #4000].
const LOAD_X2_AT_X0_4000: u32 = 0xF947_D002;

/// A group ends at a system call, and holds accesses whose bytes together span at most a page wherever in the page
/// they are.
#[test]
fn a_group_ends_at_a_system_call_and_spans_at_most_a_page() {
    let cases: [(&str, &[u32], (u64, u64)); 2] = [
        (
            "a system call between",
            &[LOAD_X1_AT_X0, SYSTEM_CALL, LOAD_X2_AT_X0_8, RETURN],
            (2, 0),
        ),
        (
            "two reads far into a page",
            &[LOAD_X1_AT_X0_2048, LOAD_X2_AT_X0_4000, RETURN],
            (0, 1),
        ),
    ];
    for (case, words, expected) in cases {
        assert_eq!(
            checked(words),
            expected,
            "{case}: the accesses checked alone and the group checks"
        );
    }
}

/// LDR X1, [X0, X2] (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LDR--register---Load-register--register-->):
/// an access through a base and an index, checked by itself.
const LOAD_X1_AT_X0_X2: u32 = 0xF862_6801;
/// So many of them in one block that their code is more than an engine takes in one function, and half of them is
/// not.
const TOO_MANY_LOADS: usize = 50_000;

/// A function whose code is more than an engine takes in one function is cut in halves, by the place half of its
/// instructions in, and the entry added counts as a cut.
#[test]
fn a_function_too_large_for_an_engine_is_cut_in_halves() {
    let mut words = vec![LOAD_X1_AT_X0_X2; TOO_MANY_LOADS];
    words.push(RETURN);
    let half = words.len().div_ceil(2) as u64 * INSTRUCTION_BYTES;
    let translation = translated(&words, LookAhead::Full, Optimise::Speed);
    assert_eq!(
        (translation.pieces().collect::<Vec<_>>(), translation.found),
        (vec![0, half], found(1, 0, 0, 1)),
        "the pieces and what found them"
    );
}

/// x86-64 code whose instruction streams overlap and meet again, entered at three offsets by `jz` from the start:
/// `add eax, -112` (3 bytes) at 19, `rcl byte [rax + 0xC3], 0` (7 bytes) at 20 and `nop` at 21, the last byte of the
/// `add`. The `add` and the `nop` both end at 22, a `ret`, which the `rcl` reaches past; the `rcl` falls through
/// to the `ret` at 27. With `add` entered, the `ret` at 22 leads a block of its own; without it, it joins the `nop`.
fn meeting_streams_x86_64(add_entered: bool) -> Vec<u8> {
    // `jz` to 19, 20 and 21 (<https://www.felixcloutier.com/x86/jcc>), the first a `jz` to 20 again when the `add`
    // is not entered, then a `ret`.
    let to_add: [u8; 6] = if add_entered {
        [0x0F, 0x84, 0x0D, 0x00, 0x00, 0x00]
    } else {
        [0x0F, 0x84, 0x0E, 0x00, 0x00, 0x00]
    };
    [
        &to_add[..],
        &[0x0F, 0x84, 0x08, 0x00, 0x00, 0x00],
        &[0x0F, 0x84, 0x03, 0x00, 0x00, 0x00],
        &RETURN_X86_64,
        &[0x83, 0xC0, 0x90],
        &[0xC3, 0x00, 0x00, 0x00, 0x00],
        &RETURN_X86_64,
    ]
    .concat()
}

/// `jmp` to the next instruction (<https://www.felixcloutier.com/x86/jmp>): one block.
const JUMP_TO_NEXT_X86_64: [u8; 2] = [0xEB, 0x00];

/// The blocks of [`meeting_streams_x86_64`] without the `add` entered: the three `jz`, the `ret` after them, the
/// `rcl`, the `nop` with the `ret` it joins, and the last `ret`.
const MEETING_STREAMS_BLOCKS: usize = 7;

/// The x86-64 code at full look-ahead from 0, its pieces and what found them.
fn pieces_x86_64(code: &[u8]) -> (Vec<u64>, [u64; Means::ALL.len()]) {
    let translation = translate::<X86_64>(
        code,
        0..code.len() as u64,
        None,
        &[0],
        LookAhead::Full,
        Optimise::Speed,
        ProgressCount::Absent,
        HOST_X86_64,
        wcontainers_x86::Offer::default(),
    )
    .expect("a translation");
    (translation.pieces().collect(), translation.found)
}

/// Where two overlapping instruction streams meet again, the meeting point leads a block of its own; where only one
/// stream reaches an instruction, it joins the instruction before it, even with an instruction that reaches past it
/// before them: so a function of such code with as many blocks as a function may have is not cut, and one with one
/// block more is.
#[test]
fn overlapping_instructions_join_a_block_only_where_one_stream_reaches_x86_64() {
    let one_function = (vec![0], found(1, 0, 0, 0));
    assert_eq!(
        pieces_x86_64(&meeting_streams_x86_64(true)),
        one_function,
        "streams that meet: the pieces and what found them"
    );
    let chained = |blocks: usize| {
        let chain = JUMP_TO_NEXT_X86_64.repeat(blocks - MEETING_STREAMS_BLOCKS);
        let streams = meeting_streams_x86_64(false);
        // The `jz` offsets are relative, so the streams move whole past the chain.
        pieces_x86_64(&[chain, streams].concat())
    };
    assert_eq!(
        chained(FUNCTION_BLOCKS),
        one_function,
        "as many blocks as a function may have: the pieces and what found them"
    );
    assert_eq!(
        chained(FUNCTION_BLOCKS + 1).1[Means::Cut as usize],
        1,
        "one block more: the entries made by cutting"
    );
}

/// MSR NZCV, X0 (<https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/NZCV--Condition-Flags>):
/// the flags set from a register, so they are kept in the flags' own locals, in no shape.
const FLAGS_FROM_X0: u32 = 0xD51B_4200;

/// How many calls a module's code makes to the functions in `functions`, by index.
fn calls_to(wasm: &[u8], functions: std::ops::Range<u32>) -> usize {
    let mut calls = 0;
    for payload in Parser::new(0).parse_all(wasm) {
        if let Payload::CodeSectionEntry(body) = payload.expect("a module the parser reads") {
            let mut operators = body.get_operators_reader().expect("a body");
            while !operators.eof() {
                if let wasmparser::Operator::Call { function_index } =
                    operators.read().expect("an operator")
                    && functions.contains(&function_index)
                {
                    calls += 1;
                }
            }
        }
    }
    calls
}

/// The index of the first piece of the lookup table, as its element segment names it.
fn first_piece(wasm: &[u8]) -> u32 {
    let mut first = None;
    for payload in Parser::new(0).parse_all(wasm) {
        if let Payload::ElementSection(section) = payload.expect("a module the parser reads") {
            for element in section {
                let ElementItems::Expressions(_, items) =
                    element.expect("an element segment").items
                else {
                    panic!("the lookup table holds references")
                };
                let item = items
                    .into_iter()
                    .next()
                    .expect("a piece")
                    .expect("a reference");
                if let wasmparser::Operator::RefFunc { function_index } =
                    item.get_operators_reader().read().expect("an operator")
                {
                    first = Some(function_index);
                }
            }
        }
    }
    first.expect("a lookup table segment")
}

/// Translated for size, a way out to the runner (a memory fault) works out the flags word with the module's function
/// for where the flags are (the one for the flags' own locals, or the one for their shape) and saves the registers
/// with the module's function; for speed both are done in place. The depth check at the piece's entry saves through
/// the module's function either way, as it leaves. The module's own functions come just before its
/// pieces: the save function, the permission test, then the flags word functions, one for the flags' own locals and
/// one for each of the guest's shapes.
#[test]
fn for_size_a_way_out_works_out_the_flags_and_saves_through_the_modules_functions() {
    let flags_words = 1 + Arm64::SHAPES.len() as u32;
    for (case, setter) in [
        ("a comparison", COMPARE_WITH_ZERO),
        ("the flags from a register", FLAGS_FROM_X0),
    ] {
        for (optimise, expected) in [(Optimise::Size, (1, 2)), (Optimise::Speed, (0, 1))] {
            let translation = translated(
                &[setter, LOAD_X1_AT_X0_X2, RETURN],
                LookAhead::Full,
                optimise,
            );
            let wasm = &translation.modules[0].wasm;
            let flags_word = first_piece(wasm) - flags_words;
            let save = flags_word - 2;
            assert_eq!(
                (
                    calls_to(wasm, flags_word..flags_word + flags_words),
                    calls_to(wasm, save..save + 1)
                ),
                expected,
                "{case}, {optimise:?}: the calls of the flags word functions and of the save function"
            );
        }
    }
}
