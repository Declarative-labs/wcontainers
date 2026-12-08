//! Every listed instruction whose step the relation states, taken from the list's own table (the generated listing's
//! source, which shares no code with any family's FPCR guard), against every FPCR control bit: a family added to the
//! relation later is covered here with no new test.

use alloc::vec::Vec;
use core::convert::Infallible;

use crate::floating_point::documented_bits::UNSTATED_CONTROLS;
use crate::step::simulate_stated;
use crate::{Instruction, LISTED_INSTRUCTIONS, Nzcv, Processor, ZERO_PROCESSOR};

/// The list: one row per A64 encoding, from Arm's release (`list/from_arm_release.py`).
const TABLE: &str = include_str!("list/a64-instructions.tsv");

/// The columns of an instruction's row this test reads.
struct Row<'a> {
    name: &'a str,
    /// The encoding's fixed bits: mask and value.
    fixed: (u32, u32),
    mnemonic: &'a str,
    class: &'a str,
    /// The list's example word, and the encoding's fixed bits with its should-be bits, as words to try.
    words: Vec<u32>,
}

/// Every instruction row of the table, each column found by its header's name.
fn rows() -> Vec<Row<'static>> {
    let mut lines = TABLE.lines().filter(|line| !line.starts_with('#'));
    let header: Vec<&str> = lines.next().unwrap().split('\t').collect();
    let column = |name: &str| header.iter().position(|column| *column == name).unwrap();
    let (kind, name, mnemonic, class, mask, value, should_be_value, example) = (
        column("kind"),
        column("name"),
        column("mnemonic"),
        column("class"),
        column("mask"),
        column("value"),
        column("should_be_value"),
        column("example"),
    );
    let word = |text: &str| u32::from_str_radix(text.trim_start_matches("0x"), 16).ok();
    lines
        .map(|line| line.split('\t').collect::<Vec<&str>>())
        .filter(|columns| columns[kind] == "instruction")
        .map(|columns| Row {
            name: columns[name],
            fixed: (word(columns[mask]).unwrap(), word(columns[value]).unwrap()),
            mnemonic: columns[mnemonic],
            class: columns[class],
            words: [
                word(columns[example]),
                Some(word(columns[value]).unwrap() | word(columns[should_be_value]).unwrap()),
            ]
            .into_iter()
            .flatten()
            .collect(),
        })
        .collect()
}

/// Whether Arm's text makes the instruction a floating-point operation, whose result FPCR's FEAT_AFP fields (FIZ, AH,
/// NEP) and trap enables can change: an instruction of the SIMD and floating-point classes whose mnemonic names one,
/// beginning with F or BF or converting to floating point (SCVTF, UCVTF). FMOV copies bits and reads no FPCR field:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FMOV--register---Floating-point-move-register-without-conversion-
fn is_floating_point_operation(row: &Row<'_>) -> bool {
    let mnemonic = row.mnemonic;
    matches!(row.class, "FloatingPoint" | "AdvancedSimd" | "Sve" | "Sme")
        && (mnemonic.starts_with('f') || mnemonic.starts_with("bf") || mnemonic.ends_with("cvtf"))
        && mnemonic != "fmov"
}

/// Every register holding bits that differ from register to register, the flags set, FPSR holding a bit none raises.
fn patterned() -> Processor<()> {
    let mut processor = ZERO_PROCESSOR;
    for (index, register) in processor.general_purpose_registers.iter_mut().enumerate() {
        *register = 0x0123_4567_89AB_CDEF_u64.rotate_left(5 * index as u32);
    }
    for (index, register) in processor.vector_registers.iter_mut().enumerate() {
        *register = 0x3FF8_0000_0000_0000_4040_0000_3E00_4200_u128.rotate_left(7 * index as u32);
    }
    processor.stack_pointer = 0x0000_7FFF_FFFF_0000;
    processor.program_counter = 0x0040_0000;
    processor.condition_flags = Nzcv {
        negative: true,
        zero: false,
        carry: true,
        overflow: false,
    };
    processor.floating_point_status = 1 << 31;
    processor
}

/// The instruction applied to the word from the processor under FPCR: the outcome and the processor after.
fn stepped(
    instruction: Instruction<Infallible>,
    start: &Processor<()>,
    word: u32,
    fpcr: u64,
) -> (Option<Result<Option<u64>, crate::Exception>>, Processor<()>) {
    let mut processor = start.clone();
    processor.floating_point_control = fpcr;
    let outcome = simulate_stated(instruction, &mut processor, word);
    (outcome, processor)
}

/// For every listed instruction whose step the relation states on the list's example word or on its fixed bits, from a
/// zero and a patterned
/// processor with FPCR zero: with any one of FPCR's FEAT_AFP fields FIZ<0>, AH<1>, NEP<2> or trap enables IOE<8>,
/// DZE<9>, OFE<10>, UFE<11>, IXE<12>, IDE<15> set, a floating-point operation states no step and leaves the processor as
/// it was; an exception its decode raises (UNDEFINED) is raised before any FPCR field is read, so it stays; and an
/// instruction that is not a floating-point operation reads no FPCR bit, so with any one bit of the 64 set its step is
/// the one with FPCR zero:
/// https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/FPCR--Floating-point-Control-Register
#[test]
fn every_stated_family_against_every_unstated_control() {
    // The listing holds the table's rows in the table's order; each row's fixed bits name its instruction.
    let rows = rows();
    assert_eq!(rows.len(), LISTED_INSTRUCTIONS.len());
    // Rows by what the relation states for them: a floating-point step, another step, only an exception, nothing.
    let (mut floating_point, mut other, mut refused, mut not_stated) = (0, 0, 0, 0);
    for (row, instruction) in rows.iter().zip(LISTED_INSTRUCTIONS) {
        let fixed = instruction.to_fixed_bits();
        assert_eq!((fixed.mask, fixed.value), row.fixed, "{}", row.name);
        let reads_controls = is_floating_point_operation(row);
        let (mut stated_floating_point, mut stated_other, mut stated_refused) =
            (false, false, false);
        assert!(!row.words.is_empty(), "{}", row.name);
        for (start, word) in [ZERO_PROCESSOR, patterned()]
            .into_iter()
            .flat_map(|start| row.words.iter().map(move |word| (start.clone(), *word)))
        {
            let (outcome, after) = stepped(instruction, &start, word, 0);
            match outcome {
                None => continue,
                Some(Err(exception)) => {
                    stated_refused = true;
                    for (name, bit) in UNSTATED_CONTROLS {
                        let (other_outcome, other_after) = stepped(instruction, &start, word, bit);
                        let mut before = start.clone();
                        before.floating_point_control = bit;
                        assert_eq!(other_outcome, Some(Err(exception)), "{} {name}", row.name);
                        assert_eq!(other_after, before, "{} {name}", row.name);
                    }
                }
                Some(Ok(_)) if reads_controls => {
                    for (name, bit) in UNSTATED_CONTROLS {
                        let (other_outcome, other_after) = stepped(instruction, &start, word, bit);
                        let mut before = start.clone();
                        before.floating_point_control = bit;
                        assert_eq!(other_outcome, None, "{} {name}", row.name);
                        assert_eq!(other_after, before, "{} {name}", row.name);
                    }
                    stated_floating_point = true;
                }
                Some(Ok(_)) => {
                    for bit in (0..u64::BITS).map(|shift| 1_u64 << shift) {
                        let (other_outcome, mut other_after) =
                            stepped(instruction, &start, word, bit);
                        assert_eq!(
                            other_after.floating_point_control, bit,
                            "{} fpcr {bit:#x}",
                            row.name
                        );
                        other_after.floating_point_control = 0;
                        assert_eq!(other_outcome, outcome, "{} fpcr {bit:#x}", row.name);
                        assert_eq!(other_after, after, "{} fpcr {bit:#x}", row.name);
                    }
                    stated_other = true;
                }
            }
        }
        floating_point += usize::from(stated_floating_point);
        other += usize::from(stated_other);
        refused += usize::from(stated_refused && !stated_floating_point && !stated_other);
        not_stated += usize::from(!stated_floating_point && !stated_other && !stated_refused);
    }
    // 78 scalar floating-point operations, 386 other instructions with a stated step, 11 the relation only refuses on
    // these words, and the rest of the 4,429 stated elsewhere (loads and stores) or not at all.
    assert_eq!(
        (floating_point, other, refused, not_stated),
        (78, 386, 11, 3954)
    );
}
