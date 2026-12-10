//! The lane operations against Arm's shared floating-point pseudocode: every case of `lanes_cases.txt` was worked out
//! by a transcription of Arm's pseudocode with exact rationals, apart from the model and sharing none of its code. The
//! cases of the operations the step relation states are checked against its proven lanes as well.
//! https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use super::*;

/// One case per line: operation, precision, FPCR, the lane's bits, the FPSR flags, then the sources, in hexadecimal.
const CASES: &str = include_str!("lanes_cases.txt");
/// A bit of FPSR no lane raises, which a lane keeps.
const KEPT: u64 = 1 << 31;

/// The lane operation a case names: the two-source steps and compares, the estimates, and the conversions with their
/// rounding (`fpcr` for FPCR's), signedness and fraction bits.
fn to_operation(name: &str) -> LaneOperation {
    let parts: Vec<&str> = name.split('-').collect();
    let unsigned = |part: &str| part == "u";
    let fraction_bits = |part: &str| part.parse::<u32>().expect("a number of fraction bits");
    match parts.as_slice() {
        ["mulx"] => LaneOperation::MultiplyExtended,
        ["abd"] => LaneOperation::AbsoluteDifference,
        ["recps"] => LaneOperation::ReciprocalStep,
        ["rsqrts"] => LaneOperation::ReciprocalSquareRootStep,
        ["recpe"] => LaneOperation::ReciprocalEstimate,
        ["rsqrte"] => LaneOperation::ReciprocalSquareRootEstimate,
        ["recpx"] => LaneOperation::ReciprocalExponent,
        ["cvtxn"] => LaneOperation::ConvertToOdd,
        ["eq"] => LaneOperation::Compare(LaneComparison::Equal),
        ["ge"] => LaneOperation::Compare(LaneComparison::GreaterOrEqual),
        ["gt"] => LaneOperation::Compare(LaneComparison::Greater),
        ["age"] => LaneOperation::Compare(LaneComparison::AbsoluteGreaterOrEqual),
        ["agt"] => LaneOperation::Compare(LaneComparison::AbsoluteGreater),
        ["le0"] => LaneOperation::CompareZeroWith(LaneComparison::GreaterOrEqual),
        ["lt0"] => LaneOperation::CompareZeroWith(LaneComparison::Greater),
        ["fadd"] => LaneOperation::Scalar(FloatingPointOperation::Add),
        ["fabs"] => LaneOperation::Scalar(FloatingPointOperation::Absolute),
        ["cvt", target] => LaneOperation::ConvertTo(to_precision(target)),
        ["fcvt", rounding, sign, bits] => LaneOperation::ToInteger {
            rounding: match *rounding {
                "fpcr" => None,
                "rn" => Some(Rounding::TiesToEven),
                "rp" => Some(Rounding::TowardPlusInfinity),
                "rm" => Some(Rounding::TowardMinusInfinity),
                "rz" => Some(Rounding::TowardZero),
                "ra" => Some(Rounding::TiesAway),
                _ => panic!("no rounding {rounding}"),
            },
            unsigned: unsigned(sign),
            fraction_bits: fraction_bits(bits),
        },
        ["cvtf", sign, bits] => LaneOperation::FromInteger {
            unsigned: unsigned(sign),
            fraction_bits: fraction_bits(bits),
        },
        _ => panic!("no lane operation {name}"),
    }
}

fn to_precision(name: &str) -> Precision {
    match name {
        "H" | "h" => Precision::Half,
        "S" | "s" => Precision::Single,
        "D" | "d" => Precision::Double,
        _ => panic!("no precision {name}"),
    }
}

/// The proven lane of an operation the step relation states (the steps, the estimates, FRECPX, the conversions to and
/// from an integer with the instruction's rounding, and FCVTXN's conversion to odd), its bits and the flags it raises;
/// none for another.
fn proven_lane(
    operation: LaneOperation,
    sources: &[u64],
    precision: Precision,
    fpcr: u64,
) -> Option<(u64, u64)> {
    let source = |index: usize| sources.get(index).copied().unwrap_or(0);
    match operation {
        LaneOperation::ConvertToOdd => Some(crate::floating_point::convert::to_converted(
            source(0),
            precision,
            Precision::Single,
            fpcr,
            true,
        )),
        LaneOperation::ReciprocalStep
        | LaneOperation::ReciprocalSquareRootStep
        | LaneOperation::ReciprocalEstimate
        | LaneOperation::ReciprocalSquareRootEstimate
        | LaneOperation::ReciprocalExponent
        | LaneOperation::ToInteger {
            rounding: Some(_), ..
        }
        | LaneOperation::FromInteger { .. } => Some(crate::simd::floating_point::to_lane_operated(
            operation,
            source(0),
            source(1),
            0,
            precision,
            fpcr,
        )),
        _ => None,
    }
}

/// Each case gives Arm's bits and adds Arm's flags to those already raised: the lane operations, FMLAL's FPMulAddH,
/// BFCVT's FPConvertBF and BFDOT's BFDotAdd (which raises nothing); the step relation's proven lanes give the same.
#[test]
fn each_lane_gives_arms_value_and_flags() {
    let mut failures: Vec<String> = Vec::new();
    let mut checked = 0;
    let mut proven = 0;
    for line in CASES.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<&str> = line.split(' ').collect();
        let number = |text: &str| u64::from_str_radix(text, 16).expect("hexadecimal");
        let [name, precision, fpcr, value, flags, ..] = fields[..] else {
            panic!("a short case: {line}")
        };
        let (fpcr, value, flags) = (number(fpcr), number(value), number(flags));
        let sources: Vec<u64> = fields[5..].iter().map(|text| number(text)).collect();
        let mut raised = KEPT;
        let lane = match name {
            "fmlal" => multiply_add_halves(sources[0], sources[1], sources[2], fpcr, &mut raised),
            "bfcvt" => convert_to_brain_float(sources[0], fpcr, &mut raised),
            "bfdot" => dot_add_brain(
                sources[0],
                [sources[1], sources[2]],
                [sources[3], sources[4]],
            ),
            // The steps are only the step relation's.
            "recps" | "rsqrts" => value,
            _ => compute_lane(
                to_operation(name),
                &sources,
                to_precision(precision),
                fpcr,
                &mut raised,
            ),
        };
        if matches!(name, "recps" | "rsqrts") {
            raised |= flags;
        }
        if (lane, raised) != (value, flags | KEPT) {
            failures.push(format!("{line}: gave {lane:x} {:x}", raised & !KEPT));
        }
        if let Some(operation) =
            (!matches!(name, "fmlal" | "bfcvt" | "bfdot")).then(|| to_operation(name))
            && let Some(lane) = proven_lane(operation, &sources, to_precision(precision), fpcr)
        {
            if lane != (value, flags) {
                failures.push(format!("{line}: proven gave {:x} {:x}", lane.0, lane.1));
            }
            proven += 1;
        }
        checked += 1;
    }
    assert!(
        failures.is_empty(),
        "{} of {checked} differ:\n{}",
        failures.len(),
        failures.join("\n")
    );
    assert_eq!(checked, 1483);
    // recpe 117, rsqrte 105, recpx 105, recps 67, rsqrts 67, cvtxn 19, the conversions to an integer of the instruction's
    // rounding 154 and from one 123.
    assert_eq!(proven, 117 + 105 + 105 + 67 + 67 + 19 + 154 + 123);
}

/// RecipEstimate of 256 to 511 and RecipSqrtEstimate of 128 to 511, each an integer in 256 to 511.
#[test]
fn the_estimate_tables_are_arms() {
    let reciprocal: [u64; 256] = [
        511, 509, 507, 505, 503, 501, 499, 497, 496, 494, 492, 490, 488, 486, 485, 483, 481, 479,
        477, 476, 474, 472, 471, 469, 467, 466, 464, 462, 461, 459, 457, 456, 454, 453, 451, 450,
        448, 447, 445, 444, 442, 441, 439, 438, 436, 435, 433, 432, 430, 429, 428, 426, 425, 423,
        422, 421, 419, 418, 417, 415, 414, 413, 412, 410, 409, 408, 406, 405, 404, 403, 401, 400,
        399, 398, 397, 395, 394, 393, 392, 391, 390, 388, 387, 386, 385, 384, 383, 382, 380, 379,
        378, 377, 376, 375, 374, 373, 372, 371, 370, 369, 368, 367, 366, 365, 364, 363, 362, 361,
        360, 359, 358, 357, 356, 355, 354, 353, 352, 351, 350, 349, 348, 347, 346, 345, 344, 344,
        343, 342, 341, 340, 339, 338, 337, 337, 336, 335, 334, 333, 332, 331, 331, 330, 329, 328,
        327, 326, 326, 325, 324, 323, 322, 322, 321, 320, 319, 319, 318, 317, 316, 315, 315, 314,
        313, 312, 312, 311, 310, 309, 309, 308, 307, 307, 306, 305, 304, 304, 303, 302, 302, 301,
        300, 300, 299, 298, 298, 297, 296, 296, 295, 294, 294, 293, 292, 292, 291, 290, 290, 289,
        288, 288, 287, 286, 286, 285, 285, 284, 283, 283, 282, 282, 281, 280, 280, 279, 279, 278,
        277, 277, 276, 276, 275, 274, 274, 273, 273, 272, 272, 271, 271, 270, 269, 269, 268, 268,
        267, 267, 266, 266, 265, 265, 264, 263, 263, 262, 262, 261, 261, 260, 260, 259, 259, 258,
        258, 257, 257, 256,
    ];
    let square_root: [u64; 384] = [
        511, 509, 507, 505, 503, 501, 499, 498, 496, 494, 492, 490, 489, 487, 485, 484, 482, 480,
        479, 477, 475, 474, 472, 471, 469, 468, 466, 465, 463, 462, 460, 459, 457, 456, 454, 453,
        452, 450, 449, 448, 446, 445, 444, 442, 441, 440, 439, 437, 436, 435, 434, 432, 431, 430,
        429, 428, 426, 425, 424, 423, 422, 421, 420, 419, 418, 416, 415, 414, 413, 412, 411, 410,
        409, 408, 407, 406, 405, 404, 403, 402, 401, 400, 399, 398, 397, 396, 396, 395, 394, 393,
        392, 391, 390, 389, 388, 387, 387, 386, 385, 384, 383, 382, 382, 381, 380, 379, 378, 377,
        377, 376, 375, 374, 374, 373, 372, 371, 370, 370, 369, 368, 367, 367, 366, 365, 365, 364,
        363, 362, 361, 361, 360, 360, 359, 359, 357, 357, 356, 356, 355, 355, 353, 353, 352, 352,
        351, 351, 349, 349, 348, 348, 347, 347, 346, 346, 344, 344, 343, 343, 342, 342, 341, 341,
        340, 340, 338, 338, 337, 337, 336, 336, 335, 335, 334, 334, 333, 333, 332, 332, 331, 331,
        330, 330, 328, 328, 327, 327, 326, 326, 325, 325, 324, 324, 323, 323, 322, 322, 321, 321,
        320, 320, 319, 319, 318, 318, 317, 317, 316, 316, 316, 316, 315, 315, 314, 314, 313, 313,
        312, 312, 311, 311, 310, 310, 309, 309, 308, 308, 307, 307, 307, 307, 306, 306, 305, 305,
        304, 304, 303, 303, 302, 302, 302, 302, 301, 301, 300, 300, 299, 299, 298, 298, 298, 298,
        297, 297, 296, 296, 295, 295, 294, 294, 294, 294, 293, 293, 292, 292, 291, 291, 291, 291,
        290, 290, 289, 289, 289, 289, 288, 288, 287, 287, 286, 286, 286, 286, 285, 285, 284, 284,
        284, 284, 283, 283, 282, 282, 282, 282, 281, 281, 280, 280, 280, 280, 279, 279, 278, 278,
        278, 278, 277, 277, 276, 276, 276, 276, 275, 275, 275, 275, 274, 274, 273, 273, 273, 273,
        272, 272, 272, 272, 271, 271, 270, 270, 270, 270, 269, 269, 269, 269, 268, 268, 267, 267,
        267, 267, 266, 266, 266, 266, 265, 265, 265, 265, 264, 264, 264, 264, 263, 263, 262, 262,
        262, 262, 261, 261, 261, 261, 260, 260, 260, 260, 259, 259, 259, 259, 258, 258, 258, 258,
        257, 257, 257, 257, 256, 256,
    ];
    for (a, estimate) in (256..).zip(reciprocal) {
        assert_eq!(estimate_reciprocal_fraction(a), estimate, "{a}");
        assert_eq!(
            crate::floating_point::estimate::to_reciprocal_estimate(a),
            estimate,
            "{a}"
        );
    }
    for (a, estimate) in (128..).zip(square_root) {
        assert_eq!(estimate_reciprocal_square_root_fraction(a), estimate, "{a}");
        assert_eq!(
            crate::floating_point::estimate::to_reciprocal_square_root_estimate(a),
            estimate,
            "{a}"
        );
    }
}
