//! THE MOVES ARE ARM'S MODEL'S: `movz` and `movk` of x23 (the exit) and x30 (a floor call), any half and any shift
//! below 48, as the model's `integer_effect` gives them, from Arm's decode of the word itself (`decoded_integer` of
//! [`word_bits`]) and the operands of the Arm ARM's encoding diagram ([`move_operands`]). The exit's meaning
//! (copy.rs `exit_means`) and the floor call's (branch.rs `floor_means`, process_compose.rs `process_floor_means`)
//! say what those moves do in the statement's own words (`kept_half`); the toy steps that meet them take each move
//! from here ([`model_move`]), so a wrong `kept_half` is caught by Arm's model and not only by a step written with the
//! same `kept_half`.

use super::*;
use super::model::*;
use super::copy::*;
use super::branch::{movz_x30, movk_x30};
use super::access_model::lemma_field;
use core::convert::Infallible;
#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::pow2;
use wcontainers_processor_architecture_arm64::Processor;
use wcontainers_processor_architecture_arm64::encoding::{Field, FixedBits};
use wcontainers_processor_architecture_arm64::integer::{IntegerOperation, decoded_integer, integer_effect, operands_read};
use wcontainers_processor_architecture_arm64::operand::{Operand, OperandAccess, RegisterThirtyOne, RegisterWidth};

verus! {

broadcast use vstd::array::group_array_axioms;

/// MOVZ and MOVK, 64 bits: `Xd, #imm16{, LSL #(16 * hw)}`; Rd<4:0> written (31 the zero register), imm16<20:5>,
/// hw<22:21>.
pub open spec fn move_operands() -> Seq<Operand> {
    seq![
        Operand::GeneralPurposeRegister {
            number: Field { lowest_bit: 0, width: 5 },
            width: RegisterWidth::Bits64,
            thirty_one: RegisterThirtyOne::ZeroRegister,
            access: OperandAccess::Written,
        },
        Operand::UnsignedImmediate(Field { lowest_bit: 5, width: 16 }),
        Operand::WideImmediateShift { field: Field { lowest_bit: 21, width: 2 }, width: RegisterWidth::Bits64 },
    ]
}

/// THE MODEL'S STEP OF AN INTEGER WORD with these operands, from processor `p` at `m`: UNDEFINED ends the run; else the
/// register it writes, and on to the next word. The flags are not the machine's (unlisted, free); a move sets none.
pub open spec fn integer_step(p: Processor<Infallible>, m: Machine, word: u32, operands: Seq<Operand>, operation: IntegerOperation) -> Stepped {
    match integer_effect(p, word, operands, operation) {
        Err(_) => Stepped { after: Machine { ended: true, ..m }, accesses: Seq::empty(), system_call: false },
        Ok((write, _)) => Stepped { after: Machine { pc: (m.pc + 4) as u64, ..written(m, write) }, accesses: Seq::empty(), system_call: false },
    }
}

/// THE MODEL'S STEP OF AN INTEGER WORD THAT WRITES A REGISTER BELOW 31 (Arm ARM: `X[d] = result`, then the next
/// instruction): that register takes the value, the run goes on to the next word, and nothing is touched.
pub proof fn lemma_integer_step_writes(
    p: Processor<Infallible>,
    m: Machine,
    word: u32,
    operands: Seq<Operand>,
    operation: IntegerOperation,
    d: u32,
    value: u64,
    thirty_one: RegisterThirtyOne,
)
    requires
        integer_effect(p, word, operands, operation) is Ok,
        integer_effect(p, word, operands, operation)->Ok_0.0 == Some((d, value, thirty_one)),
        d < 31,
    ensures
        integer_step(p, m, word, operands, operation) == (Stepped {
            after: Machine { x: m.x.update(d as int, value), pc: (m.pc + 4) as u64, ..m },
            accesses: Seq::empty(),
            system_call: false,
        }),
{
}

/// The model's step of a move word, from the processor at the machine.
pub open spec fn model_move(m: Machine, w: u32) -> Stepped {
    integer_step(processor_at(m), m, w, move_operands(), decoded_integer(word_bits(w))->Some_0)
}

/// A field of the word, as the decode reads it.
proof fn lemma_holds(w: u32, high: nat, low: nat, l: u32, sh: u32, value: u32)
    requires
        low <= high < 32,
        l == low,
        sh == 31 + low - high,
        (w >> l) & (u32::MAX >> sh) == value,
    ensures
        word_bits(w).holds(high, low, value as nat),
        word_bits(w).field(high, low) == Some(value as nat),
{
    assert((0xffff_ffffu32 >> l) & (u32::MAX >> sh) == (u32::MAX >> sh)) by (bit_vector)
        requires
            l <= sh,
            sh < 32;
}

/// ARM'S DECODE OF A MOVE: bits <31:23> 110100101 are MOVZ (64 bits), 111100101 MOVK.
pub proof fn lemma_decode_move(w: u32, keep: bool)
    requires
        w >> 23u32 == if keep { 0x1e5u32 } else { 0x1a5u32 },
    ensures
        decoded_integer(word_bits(w)) == Some(if keep { IntegerOperation::MoveWideKeep } else { IntegerOperation::MoveWideZero }),
{
    reveal(decoded_integer);
    assert(u32::MAX >> 29u32 == 7u32 && u32::MAX >> 30u32 == 3u32 && u32::MAX >> 26u32 == 63u32 && u32::MAX >> 31u32 == 1u32
        && u32::MAX >> 24u32 == 255u32) by (bit_vector);
    assert((w >> 26u32) & 7u32 == 4u32 && (w >> 25u32) & 7u32 == 1u32 && (w >> 23u32) & 63u32 == 37u32) by (bit_vector)
        requires
            w >> 23u32 == 0x1e5u32 || w >> 23u32 == 0x1a5u32;
    assert((w >> 29u32) & 3u32 == if keep { 3u32 } else { 2u32 }) by (bit_vector)
        requires
            w >> 23u32 == if keep { 0x1e5u32 } else { 0x1a5u32 };
    assert((w >> 31u32) & 1u32 == 1u32 && (w >> 30u32) & 1u32 == if keep { 1u32 } else { 1u32 }) by (bit_vector)
        requires
            w >> 23u32 == if keep { 0x1e5u32 } else { 0x1a5u32 };
    assert((w >> 29u32) & 1u32 == if keep { 1u32 } else { 0u32 }) by (bit_vector)
        requires
            w >> 23u32 == if keep { 0x1e5u32 } else { 0x1a5u32 };
    lemma_holds(w, 28, 26, 26, 29, 4);
    lemma_holds(w, 27, 25, 25, 29, 1);
    lemma_holds(w, 28, 23, 23, 26, 37);
    lemma_holds(w, 30, 29, 29, 30, if keep { 3u32 } else { 2u32 });
    lemma_holds(w, 31, 31, 31, 31, 1);
    lemma_holds(w, 30, 30, 30, 31, 1);
    lemma_holds(w, 29, 29, 29, 31, if keep { 1u32 } else { 0u32 });
    let f = word_bits(w);
    assert(f.holds(28, 26, 0b100));
    assert(!f.holds(28, 23, 0b10_0010) && !f.holds(28, 23, 0b10_0100) && f.holds(28, 23, 0b10_0101));
}

/// The word `movz` (or `movk`, `keep`) `Xrd, #half, lsl #(16 * k)`.
pub open spec fn move_word(rd: u32, half: u64, k: u64, keep: bool) -> u32 {
    ((if keep { 0xf280_0000u32 } else { 0xd280_0000u32 }) | ((k as u32) << 21u32) | ((half as u32) << 5u32) | rd) as u32
}

/// THE MODEL AT A MOVE: `movz` writes `half << 16k` to x`rd`, `movk` puts `half` at bits `16k` of x`rd`, keeping the
/// rest, and either goes on to the next word, changing nothing else.
pub proof fn lemma_model_move(m: Machine, rd: u32, half: u64, k: u64, keep: bool)
    requires
        rd < 31,
        half < 0x1_0000,
        k < 3,
    ensures
        model_move(m, move_word(rd, half, k, keep)) == (Stepped {
            after: Machine {
                x: m.x.update(rd as int, if keep { kept_half(m.x[rd as int], half, k) } else { (half << ((16 * k) as u64)) as u64 }),
                pc: (m.pc + 4) as u64,
                ..m
            },
            accesses: Seq::empty(),
            system_call: false,
        }),
{
    let w = move_word(rd, half, k, keep);
    let h = half as u32;
    let kk = k as u32;
    assert(w >> 23u32 == if keep { 0x1e5u32 } else { 0x1a5u32 }) by (bit_vector)
        requires
            w == ((if keep { 0xf280_0000u32 } else { 0xd280_0000u32 }) | (kk << 21u32) | (h << 5u32) | rd),
            h < 0x1_0000u32,
            kk < 3u32,
            rd < 31u32;
    lemma_decode_move(w, keep);
    // The fields, as the model reads them.
    vstd::bits::lemma_low_bits_mask_values();
    assert(((w as u64) >> 0u64) & 0x1fu64 == rd as u64 && ((w as u64) >> 5u64) & 0xffffu64 == half
        && ((w as u64) >> 21u64) & 0x3u64 == k) by (bit_vector)
        requires
            w == ((if keep { 0xf280_0000u32 } else { 0xd280_0000u32 }) | (kk << 21u32) | (h << 5u32) | rd),
            h < 0x1_0000u32,
            kk < 3u32,
            rd < 31u32,
            half == h as u64,
            k == kk as u64;
    lemma_field(w, 0, 5, 0x1f, rd as u64);
    lemma_field(w, 5, 16, 0xffff, half);
    lemma_field(w, 21, 2, 0x3, k);
    let p = processor_at(m);
    let ops = move_operands();
    assert(ops.drop_last().drop_last().drop_last() =~= Seq::<Operand>::empty());
    reveal_with_fuel(operands_read, 4);
    assert(operands_read(p, w, ops) == Some((
        Some((rd, RegisterThirtyOne::ZeroRegister)),
        Some(RegisterWidth::Bits64),
        seq![half as int, (16 * k) as int],
    ))) by {
        assert(ops.drop_last().drop_last() =~= seq![ops[0]]);
        assert(ops.drop_last() =~= seq![ops[0], ops[1]]);
        assert(seq![ops[0]].drop_last() =~= Seq::<Operand>::empty());
        assert(seq![ops[0], ops[1]].drop_last() =~= seq![ops[0]]);
        assert(Seq::<int>::empty().push(half as int).push((16 * k) as int) =~= seq![half as int, (16 * k) as int]);
    }
    // The registers read: x`rd` of the processor at the machine is the machine's.
    super::model::lemma_registers_from(m.x, 31);
    assert(p.general_purpose_registers@.len() == 31);
    assert(p.general_purpose_registers@[rd as int] == m.x[rd as int]);
    let x = m.x[rd as int];
    let value = if keep { kept_half(x, half, k) } else { (half << ((16 * k) as u64)) as u64 };
    let operation = decoded_integer(word_bits(w))->Some_0;
    lemma_move_effect(p, w, rd, half, k, keep, x);
    lemma_integer_step_writes(p, m, w, ops, operation, rd, value, RegisterThirtyOne::ZeroRegister);
}

/// THE MODEL'S EFFECT OF A MOVE, from what it reads: `movz` writes `half << 16k` to x`rd`, `movk` puts `half` at bits
/// `16k` of x`rd` (holding `x`), keeping the rest.
proof fn lemma_move_effect(p: Processor<Infallible>, w: u32, rd: u32, half: u64, k: u64, keep: bool, x: u64)
    requires
        rd < 31,
        half < 0x1_0000,
        k < 3,
        decoded_integer(word_bits(w)) == Some(if keep { IntegerOperation::MoveWideKeep } else { IntegerOperation::MoveWideZero }),
        operands_read(p, w, move_operands()) == Some((
            Some((rd, RegisterThirtyOne::ZeroRegister)),
            Some(RegisterWidth::Bits64),
            seq![half as int, (16 * k) as int],
        )),
        p.general_purpose_registers@[rd as int] == x,
        p.general_purpose_registers@.len() == 31,
    ensures
        integer_effect(p, w, move_operands(), decoded_integer(word_bits(w))->Some_0) is Ok,
        integer_effect(p, w, move_operands(), decoded_integer(word_bits(w))->Some_0)->Ok_0.0
            == Some((rd, if keep { kept_half(x, half, k) } else { (half << ((16 * k) as u64)) as u64 }, RegisterThirtyOne::ZeroRegister)),
{
    lemma_move_writes(p, w, rd, half, k, keep, x, if keep { kept_half(x, half, k) } else { (half << ((16 * k) as u64)) as u64 });
}

/// [`lemma_move_effect`] for the value written, named.
proof fn lemma_move_writes(p: Processor<Infallible>, w: u32, rd: u32, half: u64, k: u64, keep: bool, x: u64, written: u64)
    requires
        rd < 31,
        half < 0x1_0000,
        k < 3,
        decoded_integer(word_bits(w)) == Some(if keep { IntegerOperation::MoveWideKeep } else { IntegerOperation::MoveWideZero }),
        operands_read(p, w, move_operands()) == Some((
            Some((rd, RegisterThirtyOne::ZeroRegister)),
            Some(RegisterWidth::Bits64),
            seq![half as int, (16 * k) as int],
        )),
        p.general_purpose_registers@[rd as int] == x,
        p.general_purpose_registers@.len() == 31,
        written == if keep { kept_half(x, half, k) } else { (half << ((16 * k) as u64)) as u64 },
    ensures
        integer_effect(p, w, move_operands(), decoded_integer(word_bits(w))->Some_0) is Ok,
        integer_effect(p, w, move_operands(), decoded_integer(word_bits(w))->Some_0)->Ok_0.0
            == Some((rd, written, RegisterThirtyOne::ZeroRegister)),
{
    let ops = move_operands();
    // The register MOVK keeps, x`rd`, is `x`.
    assert(p.general_purpose_registers@[rd as int] == x);
    let sources = seq![half as int, (16 * k) as int].map_values(|value: int| value as u64);
    assert(sources =~= seq![half, (16 * k) as u64]);
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    let s = (16 * k) as u64;
    assert(s == 0 || s == 16 || s == 32);
    assert(pow2(s as nat) <= 0x1_0000_0000);
    assert(half * pow2(s as nat) < 0x1_0000_0000_0000) by (nonlinear_arith)
        requires
            half < 0x1_0000,
            pow2(s as nat) <= 0x1_0000_0000;
    vstd::bits::lemma_u64_shl_is_mul(half, s);
    if keep {
        // MOVK: the kept register less its 16 bits at the shift, plus the half there.
        let field = (x >> s) & 0xffff;
        let low = x & !(0xffffu64 << s);
        assert(low == (x - (field << s)) as u64 && field << s <= x && (low | (half << s)) == (low + (half << s)) as u64
            && low + (half << s) < 0x1_0000_0000_0000_0000) by (bit_vector)
            requires
                half < 0x1_0000u64,
                s == 0 || s == 16 || s == 32,
                field == (x >> s) & 0xffff,
                low == x & !(0xffffu64 << s);
        assert(field <= 0xffff) by (bit_vector)
            requires
                field == (x >> s) & 0xffff;
        assert(field * pow2(s as nat) < 0x1_0000_0000_0000) by (nonlinear_arith)
            requires
                field <= 0xffff,
                pow2(s as nat) <= 0x1_0000_0000;
        vstd::bits::lemma_u64_shr_is_div(x, s);
        vstd::bits::lemma_u64_low_bits_mask_is_mod(x >> s, 16);
        vstd::bits::lemma_u64_shl_is_mul(field, s);
        vstd::arithmetic::div_mod::lemma_small_mod(x as nat, pow2(64));
        vstd::arithmetic::div_mod::lemma_small_mod((low + (half << s)) as nat, pow2(64));
        assert(kept_half(x, half, k) == (low | (half << s)));
    } else {
        vstd::arithmetic::div_mod::lemma_small_mod((half << s) as nat, pow2(64));
    }
    // The model writes x`rd` with the move's value; its step is then integer_step's.
    let value = if keep { kept_half(x, half, k) } else { (half << s) as u64 };
    let operation = decoded_integer(word_bits(w))->Some_0;
    assert(integer_effect(p, w, ops, operation) is Ok);
    assert(integer_effect(p, w, ops, operation)->Ok_0.0 == Some((rd, value, RegisterThirtyOne::ZeroRegister)));
}

/// The exit's and the floor call's move words are [`move_word`]s.
pub proof fn lemma_move_words_are(half: u64, k: u64)
    ensures
        movz_x23(half, k) == move_word(23, half, k, false),
        movk_x23(half, k) == move_word(23, half, k, true),
        movz_x30(half, k) == move_word(30, half, k, false),
        movk_x30(half, k) == move_word(30, half, k, true),
{
    let h = half as u32;
    let kk = k as u32;
    assert((0xd280_0000u32 | (kk << 21u32) | (h << 5u32) | 23u32) == (0xd280_0000u32 | (kk << 21u32) | (h << 5u32) | 23u32));
    assert((0xd280_001eu32 | (kk << 21u32) | (h << 5u32)) == (0xd280_0000u32 | (kk << 21u32) | (h << 5u32) | 30u32)
        && (0xf280_001eu32 | (kk << 21u32) | (h << 5u32)) == (0xf280_0000u32 | (kk << 21u32) | (h << 5u32) | 30u32)) by (bit_vector);
}

/// THE MOVES OF THE EXIT AND OF A FLOOR CALL, AS ARM'S MODEL HAS THEM: what copy.rs `exit_means` and branch.rs
/// `floor_means` say of each.
pub proof fn lemma_model_moves(m: Machine, half: u64, k: u64)
    requires
        half < 0x1_0000,
        k < 3,
    ensures
        model_move(m, movz_x23(half, k)) == (Stepped {
            after: Machine { x: m.x.update(23, (half << ((16 * k) as u64)) as u64), pc: (m.pc + 4) as u64, ..m },
            accesses: Seq::empty(),
            system_call: false,
        }),
        model_move(m, movk_x23(half, k)) == (Stepped {
            after: Machine { x: m.x.update(23, kept_half(m.x[23], half, k)), pc: (m.pc + 4) as u64, ..m },
            accesses: Seq::empty(),
            system_call: false,
        }),
        model_move(m, movz_x30(half, k)) == (Stepped {
            after: Machine { x: m.x.update(30, (half << ((16 * k) as u64)) as u64), pc: (m.pc + 4) as u64, ..m },
            accesses: Seq::empty(),
            system_call: false,
        }),
        model_move(m, movk_x30(half, k)) == (Stepped {
            after: Machine { x: m.x.update(30, kept_half(m.x[30], half, k)), pc: (m.pc + 4) as u64, ..m },
            accesses: Seq::empty(),
            system_call: false,
        }),
{
    lemma_move_words_are(half, k);
    lemma_model_move(m, 23, half, k, false);
    lemma_model_move(m, 23, half, k, true);
    lemma_model_move(m, 30, half, k, false);
    lemma_model_move(m, 30, half, k, true);
}

/// THE MODEL'S MOVES BY VALUE (Arm ARM, MOVZ and MOVK): `movz x23, #0x1234, lsl #16` gives 0x1234_0000;
/// `movk x23, #0xbeef, lsl #32` on 0xffff_ffff_ffff_ffff gives 0xffff_beef_ffff_ffff and on 0 gives 0xbeef_0000_0000.
proof fn moves_by_value(m: Machine)
    requires
        m.x.len() == 31,
    ensures
        model_move(m, movz_x23(0x1234, 1)).after.x[23] == 0x1234_0000u64,
        model_move(Machine { x: m.x.update(23, 0xffff_ffff_ffff_ffffu64), ..m }, movk_x23(0xbeef, 2)).after.x[23] == 0xffff_beef_ffff_ffffu64,
        model_move(Machine { x: m.x.update(23, 0u64), ..m }, movk_x23(0xbeef, 2)).after.x[23] == 0xbeef_0000_0000u64,
{
    lemma_model_moves(m, 0x1234, 1);
    lemma_model_moves(Machine { x: m.x.update(23, 0xffff_ffff_ffff_ffffu64), ..m }, 0xbeef, 2);
    lemma_model_moves(Machine { x: m.x.update(23, 0u64), ..m }, 0xbeef, 2);
    assert((0x1234u64 << 16u64) == 0x1234_0000u64) by (bit_vector);
    assert((0xffff_ffff_ffff_ffffu64 & !(0xffffu64 << 32u64)) | (0xbeefu64 << 32u64) == 0xffff_beef_ffff_ffffu64) by (bit_vector);
    assert((0u64 & !(0xffffu64 << 32u64)) | (0xbeefu64 << 32u64) == 0xbeef_0000_0000u64) by (bit_vector);
}

} // verus!
