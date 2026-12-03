//! What the ARM64 decoder (`wcontainers_arm64::decode`) makes of words whose meaning the native output copies rather
//! than runs, so that the stop harness does not see it: each expected value from the Arm ARM's encoding tables and
//! pseudocode, the words encoded here.

use wcontainers_arm64::{
    AtomicOp, Cond, Instruction as I, Reg, Rounding, SystemRegister, VectorImmediate, Width, decode,
};

/// `fmov` (scalar, immediate) of every imm8, single (ftype 00) and double (ftype 01) precision, into v3: the
/// register's low element is the value of Arm's VFPExpandImm, computed here as a number: imm8 `abcdefgh` is
/// (-1)^a × (16 + efgh) / 16 × 2^(n - 3), n the three bits NOT(b) c d. Its bits are the value's as an `f32` or `f64`.
#[test]
fn fmov_immediate_holds_the_value_of_its_imm8() {
    for (ftype, size) in [(0u32, 4), (1, 8)] {
        for imm8 in 0..256u32 {
            let word = 0x1e20_1003 | ftype << 22 | imm8 << 13;
            let (a, b, cd, low) = (imm8 >> 7, imm8 >> 6 & 1, imm8 >> 4 & 3, imm8 & 15);
            let n = ((b ^ 1) << 2 | cd) as i32;
            let magnitude = f64::from(16 + low) / 16.0 * 2f64.powi(n - 3);
            let value = if a == 1 { -magnitude } else { magnitude };
            let imm = if size == 4 {
                u64::from((value as f32).to_bits())
            } else {
                value.to_bits()
            };
            assert_eq!(
                decode(word),
                I::VectorImmediate {
                    op: VectorImmediate::Move,
                    rd: 3,
                    imm,
                    whole: false,
                },
                "{word:#010x}: imm8 {imm8:#04x} is {value}"
            );
        }
    }
}

/// The single instruction atomics of a doubleword, `ld<op> x2, x3, [x1]`: opc 000 to 111 are add, clr, eor, set,
/// smax, smin, umax and umin; o3 1 with opc 000 is swp.
#[test]
fn an_atomic_does_the_operation_its_opc_names() {
    for (o3, opc, op) in [
        (0u32, 0u32, AtomicOp::Add),
        (0, 1, AtomicOp::Clear),
        (0, 2, AtomicOp::Xor),
        (0, 3, AtomicOp::Set),
        (0, 4, AtomicOp::SignedMax),
        (0, 5, AtomicOp::SignedMin),
        (0, 6, AtomicOp::UnsignedMax),
        (0, 7, AtomicOp::UnsignedMin),
        (1, 0, AtomicOp::Swap),
    ] {
        let word = 0xf822_0023 | o3 << 15 | opc << 12;
        assert_eq!(
            decode(word),
            I::Atomic {
                op,
                bytes: 8,
                rs: Reg::X(2),
                rt: Reg::X(3),
                rn: Reg::X(1),
            },
            "{word:#010x}"
        );
    }
}

/// TPIDRRO_EL0 and CNTVCT_EL0 are read-only at EL0: `mrs x0` of each reads 0 (Linux leaves the read-only thread
/// pointer 0 for a process) and the counter, `msr` of each is undefined.
#[test]
fn a_read_only_register_is_read_and_never_written() {
    for (word, decoded) in [
        (
            0xd53b_d060,
            I::ReadSystem {
                register: SystemRegister::Fixed(0),
                rt: Reg::X(0),
            },
        ),
        (0xd51b_d060, I::Undefined),
        (
            0xd53b_e040,
            I::ReadSystem {
                register: SystemRegister::Counter,
                rt: Reg::X(0),
            },
        ),
        (0xd51b_e040, I::Undefined),
    ] {
        assert_eq!(decode(word), decoded, "{word:#010x}");
    }
}

/// `fcmp d1, d2`, `fcmpe d1, d2` and `fcmp d1, #0.0` (opc 00000, 10000, 01000); `fccmp d1, d2, #0, eq` and `fccmpe`
/// (op bit 4).
#[test]
fn a_float_compare_names_its_operands_and_whether_it_signals() {
    let compare = |signaling, rm| I::FloatCompare {
        signaling,
        size: 8,
        rn: 1,
        rm,
    };
    let conditional = |signaling| I::FloatCondCompare {
        signaling,
        size: 8,
        rn: 1,
        rm: 2,
        nzcv: 0,
        cond: Cond(0),
    };
    for (word, decoded) in [
        (0x1e62_2020, compare(false, Some(2))),
        (0x1e62_2030, compare(true, Some(2))),
        (0x1e60_2028, compare(false, None)),
        (0x1e62_0420, conditional(false)),
        (0x1e62_0430, conditional(true)),
    ] {
        assert_eq!(decode(word), decoded, "{word:#010x}");
    }
}

/// `fcvt<r>s x0, d1` by rmode and opcode: ns (00, 000) to nearest, as (00, 100) away, ps (01, 000) up, ms (10, 000)
/// down, zs (11, 000) to zero; the fixed-point `fcvtzs` with scale 64 - fbits: x0 with 10 and with 44 fraction bits,
/// w0 with 24, and w0 with scale 31 (33 fraction bits, more than a word holds) undefined.
#[test]
fn a_float_to_integer_rounds_as_its_rmode_says_with_its_fraction_bits() {
    let to = |width, rounding, fraction_bits| I::FloatToInteger {
        size: 8,
        width,
        signed: true,
        rounding,
        fraction_bits,
        rd: Reg::X(0),
        rn: 1,
    };
    for (word, decoded) in [
        (0x9e60_0020, to(Width::X64, Rounding::Nearest, 0)),
        (0x9e64_0020, to(Width::X64, Rounding::Away, 0)),
        (0x9e68_0020, to(Width::X64, Rounding::Ceiling, 0)),
        (0x9e70_0020, to(Width::X64, Rounding::Floor, 0)),
        (0x9e78_0020, to(Width::X64, Rounding::Zero, 0)),
        (0x9e58_d820, to(Width::X64, Rounding::Zero, 10)),
        (0x9e58_5020, to(Width::X64, Rounding::Zero, 44)),
        (0x1e58_a020, to(Width::W32, Rounding::Zero, 24)),
        (0x1e58_7c20, I::Undefined),
    ] {
        assert_eq!(decode(word), decoded, "{word:#010x}");
    }
}
