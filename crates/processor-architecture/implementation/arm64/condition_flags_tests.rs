//! The condition flags against Arm's definitions: the bit of each flag in
//! [NZCV](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/NZCV--Condition-Flags), and
//! [ConditionHolds](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-system#impl-shared.ConditionHolds.1)
//! transcribed apart from the model.

use super::*;

/// V's bit in NZCV; C, Z and N lie at the three bits above it.
const OVERFLOW_BIT: u32 = 28;
/// Every value of the four flags, N the most significant.
const FLAG_VALUES: u32 = 1 << 4;

/// The flags of a 4-bit NZCV value, N its most significant bit.
fn to_nzcv(value: u32) -> Nzcv {
    Nzcv {
        negative: value & 0b1000 != 0,
        zero: value & 0b0100 != 0,
        carry: value & 0b0010 != 0,
        overflow: value & 0b0001 != 0,
    }
}

/// Arm's ConditionHolds of the 4-bit condition on the flags.
fn arm_condition_holds(condition: u32, flags: Nzcv) -> bool {
    let Nzcv {
        negative: n,
        zero: z,
        carry: c,
        overflow: v,
    } = flags;
    let result = match condition >> 1 {
        0b000 => z,
        0b001 => c,
        0b010 => n,
        0b011 => v,
        0b100 => c && !z,
        0b101 => n == v,
        0b110 => n == v && !z,
        _ => true,
    };
    if condition & 1 == 1 && condition != 0b1111 {
        !result
    } else {
        result
    }
}

/// N, Z, C and V convert to and from bits 31, 30, 29 and 28 of NZCV, and no other bit.
#[test]
fn each_flag_converts_at_its_bit_of_nzcv() {
    for value in 0..FLAG_VALUES {
        let flags = ConditionFlags::from(to_nzcv(value));
        assert_eq!(flags.bits(), value << OVERFLOW_BIT, "{value:04b}");
        assert_eq!(
            Nzcv::from(ConditionFlags::from_bits_retain(value << OVERFLOW_BIT)),
            to_nzcv(value),
            "{value:04b}"
        );
    }
}

/// Each condition, at its encoding's place in `CONDITIONS`, holds in each value of the flags where Arm's ConditionHolds
/// does.
#[test]
fn each_condition_holds_where_arms_condition_holds() {
    for (encoding, condition) in CONDITIONS.into_iter().enumerate() {
        for value in 0..FLAG_VALUES {
            let flags = ConditionFlags::from_bits_retain(value << OVERFLOW_BIT);
            assert_eq!(
                condition.holds(flags),
                arm_condition_holds(encoding as u32, to_nzcv(value)),
                "{condition:?} at {value:04b}"
            );
        }
    }
}
