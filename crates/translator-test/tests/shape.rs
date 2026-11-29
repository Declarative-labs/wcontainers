//! What a translation is made of, as the translator documents it: the pieces the lookup table holds, the loop
//! pieces that follow them, and the blob bytes it read.

use wasmparser::{ElementItems, ElementKind, Parser, Payload, TypeRef};
use wcontainers_arm64::{Arm64, Host, Offer};
use wcontainers_translator::{LookAhead, Optimise, ProgressCount, Translation, translate};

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
