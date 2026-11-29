//! What a translation is made of, as the translator documents it: the pieces the lookup table holds, the loop
//! pieces that follow them, and the blob bytes it read.

use wasmparser::{ElementItems, ElementKind, Parser, Payload, TypeRef};
use wcontainers_arm64::{Arm64, Host, Offer};
use wcontainers_guest_cpu::Reason;
use wcontainers_translator::{
    FUNCTION_BLOCKS, LookAhead, Means, Optimise, ProgressCount, Translation, translate,
};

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
    let cases = [
        (
            "short last block",
            short_last,
            vec![0, offset(short_half)],
            1,
        ),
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
