//! Every listed instruction whose step the relation states, taken from the list's own table (the generated listing's
//! source, which shares no code with any family's FPCR guard), against every FPCR control bit: a family added to the
//! relation later is covered here with no new test.

use alloc::vec::Vec;
use alloc::{format, vec};
use core::convert::Infallible;

use crate::floating_point::documented_bits::{AHP, DN, FZ, FZ16, RMODE_SHIFT, UNSTATED_CONTROLS};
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
    // 363 floating-point operations (171 scalar and 192 Advanced SIMD ones: 34 lanewise of a scalar formula, 82 of
    // FMULX, FABD, the compares, the pairwise forms, the reductions across the lanes, FCVTL and FCVTN, 48
    // conversions to and from an integer as wide as the lane, vector and scalar, 20 of FRECPE, FRSQRTE, FRECPS,
    // FRSQRTS, FRECPX and FCVTXN, and 8 conversions to and from fixed point by an immediate), 413 other
    // instructions with a stated step (PMULL, the 18 saturating shifts by an immediate and the 8 adds and subtracts long
    // and wide among them), 11 the relation
    // only refuses on these words, and the rest of the 4,429 stated elsewhere (loads and stores, and MRS and MSR with a
    // chip's choices) or not at all.
    assert_eq!(
        (floating_point, other, refused, not_stated),
        (363, 413, 11, 3642)
    );
}

/// A value format an instruction reads or writes, as the list's name spells it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Format {
    Half,
    Single,
    Double,
    /// BFloat16, which BFCVT writes.
    BFloat,
    /// An integer, in a general-purpose or a vector register.
    Integer,
}

/// The source and destination formats in an instruction's name: `<Source>To<Destination>` for a conversion (`32` and
/// `64` are integers), otherwise one precision for both, at the name's end (`FdivHalf`) or as the letter before `Float`
/// (`FmaxmgSFloatdp2`).
fn formats(name: &str) -> Option<(Format, Format)> {
    const WORDS: [(&str, Format); 5] = [
        ("Half", Format::Half),
        ("Single", Format::Single),
        ("Double", Format::Double),
        ("32", Format::Integer),
        ("64", Format::Integer),
    ];
    let ending = |text: &str| {
        WORDS
            .into_iter()
            .find(|(word, _)| text.ends_with(word))
            .map(|(_, format)| format)
    };
    let starting = |text: &str| {
        WORDS
            .into_iter()
            .find(|(word, _)| text.starts_with(word))
            .map(|(_, format)| format)
    };
    if let Some(at) = name.rfind("To") {
        return Some((ending(&name[..at])?, starting(&name[at + 2..])?));
    }
    let one = ending(name).or_else(|| {
        let at = name.find("Float")?;
        match &name[..at] {
            letters if letters.ends_with('H') => Some(Format::Half),
            letters if letters.ends_with('S') => Some(Format::Single),
            letters if letters.ends_with('D') => Some(Format::Double),
            _ => None,
        }
    })?;
    Some((one, one))
}

/// Where an instruction's result goes: the vector register Rd<4:0> in a format, the vector register Rd<4:0> as lanes of
/// a format (an Advanced SIMD instruction's), the general-purpose register Rd<4:0>, NZCV, or both of the last two.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Written {
    Vector(Format),
    Lanes(Format),
    General,
    Flags,
    GeneralAndFlags,
}

/// What Arm's pseudocode for an instruction reads of FPCR outside FEAT_AFP's fields and the trap enables.
struct Reads {
    /// The bits that can change the result and FPSR's cumulative flags: FZ (FPUnpack and FPRound of single and double),
    /// FZ16 (the same for half precision), RMode (FPRoundingMode, for an instruction that rounds in FPCR's mode),
    /// AHP (FPConvert's half precision).
    result: u64,
    /// Whether DN can change the result, and then only from a NaN to the destination's default NaN (FPProcessNaN,
    /// FPProcessNaNs, FPProcessNaNs3, FPConvert), with the same flags.
    default_nan: bool,
    /// Whether the result is negated after it is computed, the default NaN too: FNMUL's FPNeg of FPMul's result.
    negated: bool,
    written: Written,
}

/// The flush to zero bit for a format: FZ16 for half precision, FZ for single, double and BFloat16, none for an integer.
fn flush(format: Format) -> u64 {
    match format {
        Format::Half => FZ16,
        Format::Single | Format::Double | Format::BFloat => FZ,
        Format::Integer => 0,
    }
}

/// The format of an Advanced SIMD floating-point instruction's lanes in the word: half precision for an FP16 encoding
/// (whose name ends in 16), else single where sz<22> is clear and double where it is set; none for an instruction of
/// another class.
fn lane_format(row: &Row<'_>, word: u32) -> Option<Format> {
    if row.class != "AdvancedSimd" {
        None
    } else if row.name.ends_with("16") {
        Some(Format::Half)
    } else if (word >> 22) & 1 == 0 {
        Some(Format::Single)
    } else {
        Some(Format::Double)
    }
}

/// The bits of a lane of the format.
fn lane_bits(format: Format) -> u32 {
    match format {
        Format::Half | Format::BFloat => 16,
        Format::Single => 32,
        _ => 64,
    }
}

/// What each floating-point instruction's pseudocode reads of FPCR in the word, transcribed from Arm's text by
/// mnemonic (https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions and the shared pseudocode it
/// calls), written here and sharing nothing with the model's guard or its arithmetic: an Advanced SIMD one reads what
/// its scalar form's formula reads, in each lane. None for an instruction not described here.
fn reads(row: &Row<'_>, word: u32) -> Option<Reads> {
    const RMODE: u64 = 0b11 << RMODE_SHIFT;
    let (mnemonic, name) = (row.mnemonic, row.name);
    // FCVTL and FCVTN: FPConvert of each lane, halves and singles (sz<22> clear) or singles and doubles, to the wider
    // (FCVTL) or the narrower (FCVTN).
    // FCVTXN: FPConvert of each double lane (scalar: the lowest) to a single, rounding to odd (FPRounding_ODD, never
    // FPCR's mode): FPUnpackCV and FPRoundCV with FZ.
    if mnemonic == "fcvtxn" {
        return Some(Reads {
            result: FZ,
            default_nan: true,
            negated: false,
            written: Written::Lanes(Format::Single),
        });
    }
    if matches!(mnemonic, "fcvtl" | "fcvtn") {
        let (narrow, wide) = if (word >> 22) & 1 == 0 {
            (Format::Half, Format::Single)
        } else {
            (Format::Single, Format::Double)
        };
        let (source, destination) = if mnemonic == "fcvtn" {
            (wide, narrow)
        } else {
            (narrow, wide)
        };
        return Some(Reads {
            written: Written::Lanes(destination),
            ..converts(source, destination)
        });
    }
    // FCVTZS, FCVTZU, SCVTF and UCVTF by an immediate (fixed point), vector and scalar: each lane's precision from
    // immh<22:19>, half for 001x, single for 01xx, double for 1xxx; FPToFixed unpacks with the precision's flush bit and
    // rounds toward zero, FixedToFP rounds in FPCR's mode; a lane is an integer or a value from one, never a NaN.
    if row.class == "AdvancedSimd"
        && name.contains("Immediate")
        && matches!(mnemonic, "fcvtzs" | "fcvtzu" | "scvtf" | "ucvtf")
    {
        let immh = (word >> 19) & 0xF;
        let format = if immh >= 8 {
            Format::Double
        } else if immh >= 4 {
            Format::Single
        } else {
            Format::Half
        };
        let rounds = if mnemonic.ends_with("cvtf") { RMODE } else { 0 };
        return Some(Reads {
            result: flush(format) | rounds,
            default_nan: false,
            negated: false,
            written: Written::Lanes(format),
        });
    }
    if let Some(format) = lane_format(row, word) {
        let lanes = |result: u64| Reads {
            result,
            default_nan: true,
            negated: false,
            written: Written::Lanes(format),
        };
        return match mnemonic {
            // FPAdd, FPSub, FPMul, FPDiv, FPMulAdd and FPSqrt of each lane: FPUnpack, FPProcessNaNs and FPRound in
            // FPCR's mode.
            "fadd" | "fsub" | "fmul" | "fdiv" | "fmla" | "fmls" | "fsqrt" => {
                Some(lanes(flush(format) | RMODE))
            }
            // FPMax, FPMin, FPMaxNum and FPMinNum of each lane return an operand unrounded.
            "fmax" | "fmin" | "fmaxnm" | "fminnm" => Some(lanes(flush(format))),
            // FPMulX of each lane, and FPAbs of FPSub (FABD): FPUnpack, FPProcessNaNs and FPRound in FPCR's mode; FPAdd of
            // each pair (FADDP).
            "fmulx" | "fabd" | "faddp" => Some(lanes(flush(format) | RMODE)),
            // FPMax, FPMin, FPMaxNum and FPMinNum of each pair, and across the lanes (Reduce), unrounded.
            "fmaxp" | "fminp" | "fmaxnmp" | "fminnmp" | "fmaxv" | "fminv" | "fmaxnmv"
            | "fminnmv" => Some(lanes(flush(format))),
            // FPCompareEQ, FPCompareGE and FPCompareGT of each lane: FPUnpack only; a lane is all ones or none, never a
            // NaN.
            "fcmeq" | "fcmge" | "fcmgt" | "fcmle" | "fcmlt" | "facge" | "facgt" => Some(Reads {
                default_nan: false,
                ..lanes(flush(format))
            }),
            // FPToFixed of each lane in the instruction's rounding, to an integer as wide as the lane: FPUnpack only;
            // a lane is an integer, never a NaN.
            "fcvtns" | "fcvtnu" | "fcvtps" | "fcvtpu" | "fcvtms" | "fcvtmu" | "fcvtzs"
            | "fcvtzu" | "fcvtas" | "fcvtau" => Some(Reads {
                default_nan: false,
                ..lanes(flush(format))
            }),
            // FixedToFP of each lane, an integer as wide as the lane: FPRound in FPCR's mode; an integer is never a
            // NaN.
            "scvtf" | "ucvtf" => Some(Reads {
                default_nan: false,
                ..lanes(flush(format) | RMODE)
            }),
            // FPRecipStepFused and FPRSqrtStepFused of each lane: FPUnpack, FPProcessNaNs and FPRound in FPCR's mode.
            // FPRecipEstimate: FPUnpack, FPProcessNaN, FPRoundingMode for a tiny operand's overflow and FZ for a large
            // one's flushed result.
            "frecps" | "frsqrts" | "frecpe" => Some(lanes(flush(format) | RMODE)),
            // FPRSqrtEstimate and FPRecpX: FPUnpack and FPProcessNaN; neither rounds.
            "frsqrte" | "frecpx" => Some(lanes(flush(format))),
            _ => None,
        };
    }
    let vector = |result: u64, default_nan: bool, format: Format| Reads {
        result,
        default_nan,
        negated: false,
        written: Written::Vector(format),
    };
    // FJCVTZS converts a double to a 32-bit integer and sets Z: FPToFixedJS unpacks with FZ.
    if mnemonic == "fjcvtzs" {
        return Some(Reads {
            result: FZ,
            default_nan: false,
            negated: false,
            written: Written::GeneralAndFlags,
        });
    }
    let (source, destination) = formats(name)?;
    Some(match mnemonic {
        // FPAbs and FPNeg read only AH; FCSEL reads no FPCR field.
        "fabs" | "fneg" | "fcsel" => vector(0, false, destination),
        // FPAdd, FPSub, FPMul, FPDiv, FPMulAdd, FPSqrt: FPUnpack, FPProcessNaNs and FPRound in FPCR's mode.
        "fadd" | "fsub" | "fmul" | "fdiv" | "fmadd" | "fmsub" | "fnmadd" | "fnmsub" | "fsqrt" => {
            vector(flush(source) | RMODE, true, destination)
        }
        "fnmul" => Reads {
            negated: true,
            ..vector(flush(source) | RMODE, true, destination)
        },
        // FPMax and FPMin return an operand unrounded: FPRound of an exact value in any mode is that value.
        "fmax" | "fmin" | "fmaxnm" | "fminnm" => vector(flush(source), true, destination),
        // FPCompare: FPUnpack only; the result is NZCV.
        "fcmp" | "fcmpe" | "fccmp" | "fccmpe" => Reads {
            result: flush(source),
            default_nan: false,
            negated: false,
            written: Written::Flags,
        },
        // FPRoundInt in the instruction's rounding, or FPCR's for FRINTX and FRINTI.
        "frintn" | "frintp" | "frintm" | "frintz" | "frinta" => {
            vector(flush(source), true, destination)
        }
        "frintx" | "frinti" => vector(flush(source) | RMODE, true, destination),
        // FPRoundIntN: a NaN gives the most negative integer, not a NaN.
        "frint32z" | "frint64z" => vector(flush(source), false, destination),
        "frint32x" | "frint64x" => vector(flush(source) | RMODE, false, destination),
        // FPToFixed in the instruction's rounding: FPUnpack of the source only.
        "fcvtns" | "fcvtnu" | "fcvtps" | "fcvtpu" | "fcvtms" | "fcvtmu" | "fcvtzs" | "fcvtzu"
        | "fcvtas" | "fcvtau" => Reads {
            result: flush(source),
            default_nan: false,
            negated: false,
            written: match destination {
                Format::Integer => Written::General,
                format => Written::Vector(format),
            },
        },
        // FixedToFP: FPRound of the destination in FPCR's mode.
        "scvtf" | "ucvtf" => vector(flush(destination) | RMODE, false, destination),
        "fcvt" => converts(source, destination),
        // FPConvertBF: FPUnpack with FZ, FPRoundBase in FPCR's mode.
        "bfcvt" => vector(FZ | RMODE, true, Format::BFloat),
        _ => return None,
    })
}

/// What FPConvert reads of FPCR from one format to another: FPUnpackCV and FPRoundCV leave FZ16 out and read AHP for
/// half precision; a widening is exact, a narrowing rounds in FPCR's mode.
fn converts(source: Format, destination: Format) -> Reads {
    const RMODE: u64 = 0b11 << RMODE_SHIFT;
    let half = if source == Format::Half || destination == Format::Half {
        AHP
    } else {
        0
    };
    let wider = |format: Format| match format {
        Format::Half => 0,
        Format::Single => 1,
        _ => 2,
    };
    let widening = wider(destination) > wider(source);
    let source_flush = if source == Format::Half { 0 } else { FZ };
    let narrowing = if widening {
        0
    } else {
        RMODE | flush(destination) & !FZ16
    };
    Reads {
        result: half | source_flush | narrowing,
        default_nan: true,
        negated: false,
        written: Written::Vector(destination),
    }
}

/// The format's default NaN, its sign bit, and whether a value in it is a NaN: the exponent all ones and the fraction
/// not zero.
fn default_nan_and_is_nan(format: Format, value: u128) -> (u128, u128, bool) {
    let (default_nan, sign, exponent, fraction): (u128, u128, u128, u128) = match format {
        Format::Half => (0x7E00, 0x8000, 0x7C00, 0x03FF),
        Format::Single => (0x7FC0_0000, 0x8000_0000, 0x7F80_0000, 0x007F_FFFF),
        Format::Double => (
            0x7FF8_0000_0000_0000,
            0x8000_0000_0000_0000,
            0x7FF0_0000_0000_0000,
            0x000F_FFFF_FFFF_FFFF,
        ),
        Format::BFloat => (0x7FC0, 0x8000, 0x7F80, 0x007F),
        Format::Integer => (0, 0, 0, 0),
    };
    (
        default_nan,
        sign,
        value & exponent == exponent && value & fraction != 0,
    )
}

/// The odd number `2 * index + 3` in half precision: exponent e = floor(log2(n)) biased by 15, the 10 bits below n's
/// leading one as the fraction.
fn half_of(index: usize) -> u128 {
    let n = 2 * index as u32 + 3;
    let e = 31 - n.leading_zeros();
    u128::from(((e + 15) << 10) | ((n << (10 - e)) & 0x3FF))
}

/// Starting points whose values make FPCR's bits matter, over the patterned processor's other registers: denormals in
/// every precision at once (the integer index + 1), quiet NaNs in every precision at once whose payloads are not the
/// default NaN's, and per precision the odd numbers 2 * index + 3, whose quotients and products round.
fn telling() -> Vec<Processor<()>> {
    let with = |value: &dyn Fn(usize) -> u128| {
        let mut processor = patterned();
        for (index, register) in processor.vector_registers.iter_mut().enumerate() {
            *register = value(index);
        }
        processor
    };
    vec![
        with(&|index| index as u128 + 1),
        with(&|index| 0x7FF8_0000_7FC0_7E00 | (index as u128 + 1)),
        with(&half_of),
        with(&|index| u128::from(((2 * index as u32 + 3) as f32).to_bits())),
        with(&|index| u128::from(f64::from(2 * index as u32 + 3).to_bits())),
    ]
}

/// Operand pairs, as bits of each precision, for the first and the second source: 1.25 times the smallest normal over
/// 3 and times 0.375 (a quotient and a product below the normal range, which FZ flushes on output); the denormals 1 and
/// 3 (which FZ flushes on input); 3 and 7 each way (a quotient that rounds); and a quiet NaN whose payload is not the
/// default NaN's with 3.
fn operand_pairs(format: Format) -> [(u128, u128); 6] {
    let (small, three, three_eighths, seven, nan) = match format {
        Format::Half => (0x0500, 0x4200, 0x3600, 0x4700, 0x7E01),
        Format::Single => (
            0x00A0_0000,
            0x4040_0000,
            0x3EC0_0000,
            0x40E0_0000,
            0x7FC0_0001,
        ),
        _ => (
            0x0014_0000_0000_0000,
            0x4008_0000_0000_0000,
            0x3FD8_0000_0000_0000,
            0x401C_0000_0000_0000,
            0x7FF8_0000_0000_0001,
        ),
    };
    [
        (small, three),
        (small, three_eighths),
        (1, 3),
        (three, seven),
        (seven, three),
        (nan, three),
    ]
}

/// The patterned processor with the word's sources set to each operand pair of the instruction's source precision: Rm<20:16>
/// and Ra<14:10> to the second, then Rn<9:5> to the first; for an integer source, Rn as a general-purpose and as a
/// vector register to 1, 3 and a number with more bits than any precision holds. An Advanced SIMD instruction takes the
/// pair in every lane, with Rd<4:0> (its addend), and Rm<19:16> (a half-precision by-element register), set to the
/// second too.
fn telling_operands(row: &Row<'_>, word: u32) -> Vec<Processor<()>> {
    let (n, m, a, d) = (
        ((word >> 5) & 0x1F) as usize,
        ((word >> 16) & 0x1F) as usize,
        ((word >> 10) & 0x1F) as usize,
        (word & 0x1F) as usize,
    );
    let lanes = lane_format(row, word);
    let pairs: Vec<(u128, u128)> = match (lanes, formats(row.name)) {
        (Some(format), _) => {
            let bits = lane_bits(format);
            let every_lane = |value: u128| {
                (0..u128::BITS / bits).fold(0, |all, lane| all | (value << (lane * bits)))
            };
            operand_pairs(format)
                .map(|(first, second)| (every_lane(first), every_lane(second)))
                .to_vec()
        }
        (None, Some((Format::Integer, _)) | None) => [1, 3, 0x0123_4567_89AB_CDEF]
            .map(|value| (value, value))
            .to_vec(),
        (None, Some((format, _))) => operand_pairs(format).to_vec(),
    };
    pairs
        .into_iter()
        .map(|(first, second)| {
            let mut processor = patterned();
            if lanes.is_some() {
                processor.vector_registers[d] = second;
                processor.vector_registers[m & 0xF] = second;
            }
            processor.vector_registers[m] = second;
            processor.vector_registers[a] = second;
            processor.vector_registers[n] = first;
            if n < 31 {
                processor.general_purpose_registers[n] = first as u64;
            }
            processor
        })
        .collect()
}

/// For every listed scalar floating-point instruction whose step the relation states, from the zero, the patterned and
/// the telling processors and with each word's sources set to the telling operands, against every one of FPCR's 64
/// bits alone: under FEAT_AFP's fields and the trap enables no
/// step is stated (the processor stays); under a bit `reads` gives for it, only the destination and FPSR may change, and
/// under DN only a NaN result to the default NaN; under any other bit the step is the one with FPCR zero. A stated
/// instruction missing from `reads` fails here, so a family added later is covered with no new test:
/// https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/FPCR--Floating-point-Control-Register
#[test]
fn every_stated_family_against_every_control_it_reads_or_ignores() {
    let rows = rows();
    assert_eq!(rows.len(), LISTED_INSTRUCTIONS.len());
    let starts: Vec<Processor<()>> = [ZERO_PROCESSOR, patterned()]
        .into_iter()
        .chain(telling())
        .collect();
    // Rows tried; (row, start, word, bit) tries by what was expected; tries where a read bit or DN changed the result.
    let (mut tried_rows, mut refused, mut ignored, mut read, mut default_nan) = (0, 0, 0, 0, 0);
    let (mut changed_by_read, mut changed_by_default_nan) = (0, 0);
    for (row, instruction) in rows.iter().zip(LISTED_INSTRUCTIONS) {
        if !is_floating_point_operation(row) {
            continue;
        }
        let mut stated = false;
        for &word in &row.words {
            for start in starts.iter().cloned().chain(telling_operands(row, word)) {
                let start = &start;
                let (outcome, after) = stepped(instruction, start, word, 0);
                if !matches!(outcome, Some(Ok(_))) {
                    continue;
                }
                stated = true;
                let reads =
                    reads(row, word).unwrap_or_else(|| panic!("{}: not in the table", row.name));
                let destination = (word & 0x1F) as usize;
                for bit in (0..u64::BITS).map(|shift| 1_u64 << shift) {
                    let (bit_outcome, mut bit_after) = stepped(instruction, start, word, bit);
                    let at = || format!("{} word {word:#010x} fpcr {bit:#x}", row.name);
                    if UNSTATED_CONTROLS.iter().any(|(_, control)| *control == bit) {
                        let mut before = start.clone();
                        before.floating_point_control = bit;
                        assert_eq!((bit_outcome, bit_after), (None, before), "{}", at());
                        refused += 1;
                        continue;
                    }
                    assert_eq!(bit_after.floating_point_control, bit, "{}", at());
                    bit_after.floating_point_control = 0;
                    assert_eq!(bit_outcome, outcome, "{}", at());
                    if reads.result & bit != 0 {
                        read += 1;
                        changed_by_read += usize::from(bit_after != after);
                        bit_after.floating_point_status = after.floating_point_status;
                        match reads.written {
                            Written::Vector(_) | Written::Lanes(_) => {
                                bit_after.vector_registers[destination] =
                                    after.vector_registers[destination];
                            }
                            Written::General | Written::GeneralAndFlags | Written::Flags => {
                                if reads.written != Written::Flags && destination < 31 {
                                    bit_after.general_purpose_registers[destination] =
                                        after.general_purpose_registers[destination];
                                }
                                if reads.written != Written::General {
                                    bit_after.condition_flags = after.condition_flags;
                                }
                            }
                        }
                    } else if bit == DN && reads.default_nan {
                        default_nan += 1;
                        // One value of the format, or each lane of it, the register's lowest bits first.
                        let (format, lanes) = match reads.written {
                            Written::Vector(format) => (format, 1),
                            Written::Lanes(format) => (format, u128::BITS / lane_bits(format)),
                            _ => panic!("{}: DN with no vector result", row.name),
                        };
                        let (with, without) = (
                            bit_after.vector_registers[destination],
                            after.vector_registers[destination],
                        );
                        let bits = lane_bits(format);
                        let lane = |value: u128, index: u32| {
                            if lanes == 1 {
                                value
                            } else {
                                (value >> (index * bits)) & ((1 << bits) - 1)
                            }
                        };
                        for index in 0..lanes {
                            let (with, without) = (lane(with, index), lane(without, index));
                            let (nan, sign, was_nan) = default_nan_and_is_nan(format, without);
                            let nan = if reads.negated { nan | sign } else { nan };
                            assert!(
                                with == without || (was_nan && with == nan),
                                "{} lane {index}",
                                at()
                            );
                        }
                        changed_by_default_nan += usize::from(with != without);
                        bit_after.vector_registers[destination] = without;
                    } else {
                        ignored += 1;
                    }
                    assert_eq!(bit_after, after, "{}", at());
                }
            }
        }
        tried_rows += usize::from(stated);
    }
    // 363 rows, 9,052 stated (row, start, word) tries, each against 9 refused bits and 55 others; of those, 14,832
    // tries of a bit the table says the family reads change the step 3,039 times, and 3,744 of DN change a NaN (or a
    // lane's) 562 times.
    assert_eq!(
        (
            tried_rows,
            refused,
            ignored,
            read,
            default_nan,
            changed_by_read,
            changed_by_default_nan
        ),
        (
            363,
            9052 * 9,
            9052 * 55 - 14832 - 3744,
            14832,
            3744,
            3039,
            562
        )
    );
}

/// A word of the encoding: its fixed bits, every other bit drawn from the seed (SplitMix64).
fn drawn_word(fixed: (u32, u32), seed: u64) -> u32 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    fixed.1 | (((z ^ (z >> 31)) as u32) & !fixed.0)
}

/// How many words of each encoding are drawn.
const DRAWN_WORDS: u64 = 48;

/// Every listed encoding by what the step relation states for it, decided by the relation itself through
/// `apply_listed`, whose result is `is_stated` (proven in Verus). Words of the encoding: the list's example, its fixed
/// bits with its should-be bits, and words with every other bit drawn; each kept where it holds the fixed bits of no
/// encoding that takes precedence over it and no operand value the list marks unallocated (whose step is UNDEFINED for
/// every instruction alike). Each is tried from the zero and the patterned processor, each under FPCR zero and under
/// every FPCR control the relation states set (DN, FZ, FZ16, AHP and RMode 11), on a chip that lacks no encoding and
/// decides what the instruction's first known behavior that decides anything decides (a load or store's open cases, the
/// system registers or the PSTATE controls). A try is stated where the relation states the encoding's step; on a word
/// that also holds the fixed bits of an encoding the list leaves overlapping it with no precedence either way (the
/// modified immediates, which fix immh<22:19> to 0000, and the shifts by an immediate, which Arm's decode takes only for
/// immh other than 0000), where the relation states the step of either, as the guest step relation's "some listed
/// instruction the word decodes as" reads. An encoding is stated where every try is stated, partly stated where some
/// are, and not stated where none is or none of its words is kept.
#[test]
fn every_encoding_by_what_the_relation_states_for_it() {
    use wcontainers_processor_architecture::{MemoryDelta, ProcessorArchitecture};

    use crate::encoding::FixedBits;
    use crate::step::{ChipChoices, apply_listed};
    use crate::system_register::SystemRegisterChoices;
    use crate::{Arm64, LoadStoreChoices, PreciseInstruction, User};

    const NO_MEMORY: &[MemoryDelta<'static, Arm64<User>>] = &[];
    const STATED_CONTROLS: u64 = DN | FZ | FZ16 | AHP | (0b11 << RMODE_SHIFT);
    let rows = rows();
    assert_eq!(rows.len(), LISTED_INSTRUCTIONS.len());
    let starts: Vec<Processor<()>> = [ZERO_PROCESSOR, patterned()]
        .into_iter()
        .flat_map(|start| {
            [0, STATED_CONTROLS].map(|fpcr| {
                let mut start = start.clone();
                start.floating_point_control = fpcr;
                start
            })
        })
        .collect();
    let encodings: Vec<_> = LISTED_INSTRUCTIONS
        .iter()
        .map(|instruction| crate::listing::to_listed_encoding(*instruction))
        .collect();
    // What each instruction's chip decides: a load or store's open cases, of registers or of structures, and the system
    // registers.
    type Decided = (
        Vec<(FixedBits, LoadStoreChoices)>,
        Option<SystemRegisterChoices>,
    );
    let decided: Vec<Decided> = LISTED_INSTRUCTIONS
        .iter()
        .map(|instruction| {
            let loads = Arm64::<User>::list_known_behaviors(*instruction)
                .filter_map(|behavior| match behavior {
                    PreciseInstruction::LoadStore { choices, .. } => {
                        Some((instruction.to_fixed_bits(), choices))
                    }
                    PreciseInstruction::Structure { choices, .. } => {
                        Some((instruction.to_fixed_bits(), choices.to_load_store_choices()))
                    }
                    _ => None,
                })
                .take(1)
                .collect();
            let system =
                Arm64::<User>::list_known_behaviors(*instruction).find_map(
                    |behavior| match behavior {
                        PreciseInstruction::SystemRegisterMove { choices, .. } => Some(choices),
                        PreciseInstruction::SystemInstruction(
                            crate::system_instruction::SystemInstructionBehavior::PstateWrite(
                                features,
                            ),
                        ) => Some(features.to_process_state_choices()),
                        _ => None,
                    },
                );
            (loads, system)
        })
        .collect();
    let states = |index: usize, word: u32, start: &Processor<()>| {
        let (loads, system) = &decided[index];
        let mut processor = start.clone();
        apply_listed(
            &ChipChoices {
                lacking: &[],
                decided: loads,
                system: *system,
            },
            LISTED_INSTRUCTIONS[index],
            &mut processor,
            NO_MEMORY,
            word,
            &mut Vec::new(),
        )
    };
    let precedes = |inner: usize, outer: usize| {
        encodings[outer].as_ref().is_some_and(|outer| {
            outer
                .preceding
                .iter()
                .any(|fixed| (fixed.mask, fixed.value) == rows[inner].fixed)
        })
    };
    // The encodings each one overlaps with no precedence either way: some word holds both's fixed bits.
    let mut overlapping: Vec<Vec<usize>> = vec![Vec::new(); rows.len()];
    for first in 0..rows.len() {
        for second in first + 1..rows.len() {
            let ((m1, v1), (m2, v2)) = (rows[first].fixed, rows[second].fixed);
            if m1 & m2 & (v1 ^ v2) == 0 && !precedes(first, second) && !precedes(second, first) {
                overlapping[first].push(second);
                overlapping[second].push(first);
            }
        }
    }
    let (mut stated, mut partly, mut not_stated, mut no_word) = (0, 0, 0, 0);
    let (mut all_tries, mut overlapped_tries, mut overlapped) = (0, 0, 0);
    for (index, row) in rows.iter().enumerate() {
        let Some(encoding) = &encodings[index] else {
            not_stated += 1;
            continue;
        };
        overlapped += usize::from(!overlapping[index].is_empty());
        let words =
            row.words.iter().copied().chain(
                (0..DRAWN_WORDS).map(|draw| drawn_word(row.fixed, (index as u64) << 8 | draw)),
            );
        let (mut tries, mut stepped) = (0, 0);
        for word in words {
            let kept = word & row.fixed.0 == row.fixed.1
                && !encoding
                    .preceding
                    .iter()
                    .chain(encoding.reserved)
                    .any(|other| word & other.mask == other.value);
            if !kept {
                continue;
            }
            let others: Vec<usize> = overlapping[index]
                .iter()
                .copied()
                .filter(|other| word & rows[*other].fixed.0 == rows[*other].fixed.1)
                .collect();
            for start in &starts {
                tries += 1;
                overlapped_tries += usize::from(!others.is_empty());
                stepped += usize::from(
                    states(index, word, start)
                        || others.iter().any(|other| states(*other, word, start)),
                );
            }
        }
        all_tries += tries;
        if tries == 0 {
            no_word += 1;
        } else if stepped == tries {
            stated += 1;
        } else if stepped > 0 {
            partly += 1;
        } else {
            not_stated += 1;
        }
    }
    // On the list of 2026-09: 1,356 encodings stated on every try, the 150 structure loads and stores, the 18
    // saturating shifts by an immediate, the 48 conversions to and from an integer as wide as the lane, the 20
    // estimates, steps and FCVTXN, the 8 conversions to and from fixed point by an immediate and the 8 adds and
    // subtracts long and wide among them; none on only some; 3,073 on none. 28 encodings overlap another with no
    // precedence; 1,724 of the 844,892 tries are on such words.
    assert_eq!(
        (
            stated,
            partly,
            not_stated,
            no_word,
            overlapped,
            all_tries,
            overlapped_tries
        ),
        (1356, 0, 3073, 0, 28, 844_892, 1724)
    );
}

/// No encoding a chip without its feature runs as a hint (the hint space, or RPRFM) holds an operand value the list
/// marks unallocated, so for a lacked encoding the step relation's lacked case and its unallocated case never meet:
/// counted from the list's own reserved column.
#[test]
fn no_hint_without_feature_holds_an_unallocated_value() {
    let mut header = TABLE.lines().filter(|line| !line.starts_with('#'));
    let columns: Vec<&str> = header.next().unwrap().split('\t').collect();
    let reserved = columns
        .iter()
        .position(|column| *column == "reserved")
        .unwrap();
    let reserved_by_name: Vec<(&str, &str)> = header
        .map(|line| line.split('\t').collect::<Vec<&str>>())
        .filter(|row| row[0] == "instruction")
        .map(|row| (row[1], row[reserved]))
        .collect();
    let hints: Vec<(&str, &str)> = rows()
        .iter()
        .zip(reserved_by_name)
        .filter(|(row, _)| {
            // HINT<11:5> spans every hint: 1101 0101 0000 0011 0010 xxxx xxx1 1111.
            row.name == "Rprfm"
                || (row.fixed.0 & 0xFFFF_F01F == 0xFFFF_F01F
                    && row.fixed.1 & 0xFFFF_F01F == 0xD503_201F)
        })
        .map(|(row, (name, reserved))| {
            assert_eq!(row.name, name);
            (name, reserved)
        })
        .collect();
    assert!(
        hints.iter().all(|(_, reserved)| *reserved == "-"),
        "{hints:?}"
    );
    // The 35 encodings of the hint space and RPRFM.
    assert_eq!(hints.len(), 36);
}
