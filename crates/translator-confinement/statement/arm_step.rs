//! ARM'S MODEL AS ONE STEP, CHOSEN BY THE WORD ALONE: [`arm_step`] takes what a word does from Arm's decode of that
//! word and the model's effect, with no word named and no piece in view. Where the other modules bind the model one
//! fixed word at a time (piece_model.rs chooses the model's step per word of one piece), this step is the same function
//! for every piece, so a theorem over it is a theorem over the model.
//!
//! WHAT IT COVERS: the classes of Arm's encoding index whose operand lists are written here from the Arm ARM's encoding
//! diagrams ([`integer_operands`], [`branch_operands`]): add/subtract (shifted register), logical (shifted register),
//! move wide, each at both widths, and branch (register). Every other word is left unstated (`arbitrary`): a theorem
//! about a piece holding one proves nothing of it. A word of a covered class that Arm's decode leaves unallocated is
//! UNDEFINED: the run ends there ([`undefined_step`]).
//!
//! WHAT IS PROVEN: every piece the translator emits for a copied word of those integer classes that does not write the
//! frame's x28 (copy.rs [`copied`]: the word, then the exit to the next slot) is confined under this step
//! ([`copied_register_only_is_confined_under_arm`]), from every machine the entry rule allows, whatever the word's
//! operation, registers and shift. The model's own effect gives each step; nothing about the word is a hypothesis.

use super::*;
use super::meaning::*;
use super::copy::*;
use super::model::*;
use super::move_model::*;
use super::register_model::{ADD_X0_X1_X2, add_operands, lemma_decode_more_adds, lemma_more_add_fields, lemma_model_add_lsl, model_add};
use core::convert::Infallible;
#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::pow2;
use wcontainers_processor_architecture_arm64::Processor;
use wcontainers_processor_architecture_arm64::branch::decoded_branch;
use wcontainers_processor_architecture_arm64::encoding::Field;
use wcontainers_processor_architecture_arm64::integer::{FlagSetting, IntegerOperation, decoded_integer, integer_effect, operands_read};
use wcontainers_processor_architecture_arm64::operand::{Operand, OperandAccess, RegisterThirtyOne, RegisterWidth, Rotation};

verus! {

broadcast use vstd::array::group_array_axioms;

/// The width a data-processing word names: sf, bit 31 (Arm ARM: `datasize = if sf == '1' then 64 else 32`).
pub open spec fn named_width(w: u32) -> RegisterWidth {
    if w >> 31u32 == 1u32 { RegisterWidth::Bits64 } else { RegisterWidth::Bits32 }
}

/// Rd<4:0>, written, 31 the zero register.
pub open spec fn rd_written(width: RegisterWidth) -> Operand {
    Operand::GeneralPurposeRegister { number: Field { lowest_bit: 0, width: 5 }, width: width, thirty_one: RegisterThirtyOne::ZeroRegister, access: OperandAccess::Written }
}

/// Add/subtract and logical (shifted register), `Rd, Rn, Rm{, shift #imm6}`: Rn<9:5> read, 31 the zero register;
/// Rm<20:16> shifted by shift<23:22> and imm6<15:10>; ROR (shift 11) is reserved in add/subtract, allowed in logical.
pub open spec fn shifted_operands(width: RegisterWidth, rotation: Rotation) -> Seq<Operand> {
    seq![
        rd_written(width),
        Operand::GeneralPurposeRegister { number: Field { lowest_bit: 5, width: 5 }, width: width, thirty_one: RegisterThirtyOne::ZeroRegister, access: OperandAccess::Read },
        Operand::ShiftedRegister { number: Field { lowest_bit: 16, width: 5 }, shift_type: Field { lowest_bit: 22, width: 2 }, amount: Field { lowest_bit: 10, width: 6 }, width: width, rotation: rotation },
    ]
}

/// Move wide (MOVN, MOVZ, MOVK), `Rd, #imm16{, LSL #(16 * hw)}`: imm16<20:5>, hw<22:21> (Arm ARM: `if sf == '0' &&
/// hw<1> == '1' then UNDEFINED`, which the model's position of a 32-bit move gives).
pub open spec fn wide_operands(width: RegisterWidth) -> Seq<Operand> {
    seq![
        rd_written(width),
        Operand::UnsignedImmediate(Field { lowest_bit: 5, width: 16 }),
        Operand::WideImmediateShift { field: Field { lowest_bit: 21, width: 2 }, width: width },
    ]
}

/// THE STATEMENT'S OPERAND TABLE FOR THE INTEGER CLASSES IT COVERS, by Arm's encoding index (the model's own table is
/// generated outside `verus!`): add/subtract (shifted register), op0 x, op1 0, op2 1, op3 0xx0 (bits <28:24> 01011,
/// <21> 0); logical (shifted register), bits <28:24> 01010; move wide, bits <28:23> 100101.
pub open spec fn integer_operands(w: u32) -> Option<Seq<Operand>> {
    if w & 0x1f20_0000u32 == 0x0b00_0000u32 {
        Some(shifted_operands(named_width(w), Rotation::Reserved))
    } else if w & 0x1f00_0000u32 == 0x0a00_0000u32 {
        Some(shifted_operands(named_width(w), Rotation::Allowed))
    } else if w & 0x1f80_0000u32 == 0x1280_0000u32 {
        Some(wide_operands(named_width(w)))
    } else {
        None
    }
}

/// Branch (register), BR, BLR and RET `Xn`: bits <31:25> 1101011, opc<24:21> 0000, 0001 or 0010, op2<20:16> 11111,
/// op3<15:10> 0, op4<4:0> 0; Rn<9:5> read.
pub open spec fn branch_operands(w: u32) -> Option<Seq<Operand>> {
    if w & 0xff9f_fc1fu32 == 0xd61f_0000u32 { Some(seq![rn_read()]) } else { None }
}

/// UNDEFINED: the run ends there, nothing done.
pub open spec fn undefined_step(m: Machine) -> Stepped {
    Stepped { after: Machine { ended: true, ..m }, accesses: Seq::empty(), system_call: false }
}

/// ARM'S MODEL AS ONE STEP: a word of a covered class is the model's effect (its branch, or its integer effect) of the
/// family Arm's decode gives it, UNDEFINED where the decode gives none, from the processor at the machine; every other
/// word is unstated.
pub open spec fn arm_step() -> spec_fn(Machine, u32) -> Stepped {
    |m: Machine, w: u32| match branch_operands(w) {
        Some(operands) => match decoded_branch(word_bits(w)) {
            Some(operation) => branch_step(processor_at(m), m, w, operands, operation),
            None => undefined_step(m),
        },
        None => match integer_operands(w) {
            Some(operands) => match decoded_integer(word_bits(w)) {
                Some(operation) => integer_step(processor_at(m), m, w, operands, operation),
                None => undefined_step(m),
            },
            None => vstd::pervasive::arbitrary(),
        },
    }
}

/// The register a covered integer word writes, Rd<4:0>.
pub open spec fn rd_of(w: u32) -> int {
    (Field { lowest_bit: 0, width: 5 }).value(w) as int
}

/// No covered integer word is a branch (register) word: their bits <28:24> differ (01011, 01010, 1001x; 10110).
proof fn lemma_classes_apart(w: u32)
    requires
        integer_operands(w) is Some,
    ensures
        branch_operands(w) is None,
{
    assert((w & 0x1f20_0000u32 == 0x0b00_0000u32 || w & 0x1f00_0000u32 == 0x0a00_0000u32 || w & 0x1f80_0000u32 == 0x1280_0000u32)
        ==> w & 0xff9f_fc1fu32 != 0xd61f_0000u32) by (bit_vector);
}

/// WHAT THE MODEL READS AS THE REGISTER WRITTEN, for every operand list of the table: Rd, 31 the zero register, or the
/// word's operands are UNDEFINED. The later operands are read, never written.
proof fn lemma_destination(p: Processor<Infallible>, w: u32, operands: Seq<Operand>)
    requires
        integer_operands(w) == Some(operands),
    ensures
        operands_read(p, w, operands) is None
            || operands_read(p, w, operands)->Some_0.0 == Some((rd_of(w) as u32, RegisterThirtyOne::ZeroRegister)),
{
    let first = seq![operands[0]];
    let two = seq![operands[0], operands[1]];
    assert(operands.len() == 3);
    assert(operands[0] == rd_written(named_width(w)));
    assert(first.drop_last() =~= Seq::<Operand>::empty());
    assert(two.drop_last() =~= first);
    assert(operands.drop_last() =~= two);
    reveal_with_fuel(operands_read, 2);
    assert(operands_read(p, w, first) == Some((
        Some((rd_of(w) as u32, RegisterThirtyOne::ZeroRegister)),
        Some(named_width(w)),
        Seq::<int>::empty(),
    )));
    assert(operands_read(p, w, two) is None || operands_read(p, w, two)->Some_0.0 == Some((rd_of(w) as u32, RegisterThirtyOne::ZeroRegister)));
    assert(operands_read(p, w, operands) is None
        || operands_read(p, w, operands)->Some_0.0 == Some((rd_of(w) as u32, RegisterThirtyOne::ZeroRegister)));
}

/// THE MODEL'S STEP OF A COVERED INTEGER WORD, whatever its operation: it touches no memory, makes no system call,
/// keeps the stack pointer and every register the machine names but Rd, and ends the run or goes on to the next word.
pub proof fn lemma_register_only_step(m: Machine, w: u32)
    requires
        integer_operands(w) is Some,
        m.x.len() == 31,
    ensures
        ({
            let s = arm_step()(m, w);
            &&& s.accesses.len() == 0 && !s.system_call
            &&& s.after.unlisted == m.unlisted && s.after.sp == m.sp && s.after.x.len() == 31
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
            &&& forall|r: int| 0 <= r < 31 && r != rd_of(w) ==> s.after.x[r] == #[trigger] m.x[r]
        }),
{
    lemma_classes_apart(w);
    let operands = integer_operands(w)->Some_0;
    let p = processor_at(m);
    match decoded_integer(word_bits(w)) {
        Some(operation) => {
            lemma_destination(p, w, operands);
            let s = integer_step(p, m, w, operands, operation);
            assert(arm_step()(m, w) == s);
            match integer_effect(p, w, operands, operation) {
                Err(_) => {},
                Ok((write, _)) => {
                    assert(write is None || write->Some_0.0 == rd_of(w) as u32);
                    (Field { lowest_bit: 0, width: 5 }).lemma_value_below(w, 5);
                    vstd::arithmetic::power2::lemma2_to64();
                },
            }
        },
        None => {
            assert(arm_step()(m, w) == undefined_step(m));
        },
    }
}

/// The exit's move words are move wide words of 64 bits: under [`arm_step`] each is the model's move (move_model.rs
/// `model_move`).
proof fn lemma_arm_moves(m: Machine, half: u64, k: u64, keep: bool)
    requires
        half < 0x1_0000,
        k < 3,
    ensures
        arm_step()(m, move_word(23, half, k, keep)) == model_move(m, move_word(23, half, k, keep)),
{
    let w = move_word(23, half, k, keep);
    let h = half as u32;
    let kk = k as u32;
    assert(w >> 23u32 == if keep { 0x1e5u32 } else { 0x1a5u32 }) by (bit_vector)
        requires
            w == ((if keep { 0xf280_0000u32 } else { 0xd280_0000u32 }) | (kk << 21u32) | (h << 5u32) | 23u32),
            h < 0x1_0000u32,
            kk < 3u32;
    assert(w & 0x1f20_0000u32 != 0x0b00_0000u32 && w & 0x1f00_0000u32 != 0x0a00_0000u32 && w & 0x1f80_0000u32 == 0x1280_0000u32
        && w >> 31u32 == 1u32 && w & 0xff9f_fc1fu32 != 0xd61f_0000u32) by (bit_vector)
        requires
            w >> 23u32 == 0x1e5u32 || w >> 23u32 == 0x1a5u32;
    lemma_decode_move(w, keep);
    assert(wide_operands(RegisterWidth::Bits64) =~= move_operands());
}

/// `br x23` under [`arm_step`], from every machine: it goes to x23 through BranchAddr, changing nothing else.
proof fn lemma_arm_jumps()
    ensures
        jumps(arm_step(), BR_X23, 23),
{
    lemma_fixed_words_decode();
    assert(BR_X23 & 0xff9f_fc1fu32 == 0xd61f_0000u32) by (compute_only);
    assert((BR_X23 >> 5u32) & 31 == 23) by (compute_only);
    lemma_rn_of(BR_X23, 23);
    assert forall|m: Machine| #[trigger] arm_step()(m, BR_X23) == (Stepped {
        after: Machine { pc: branch_to(m.x[23]), ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        let p = processor_at(m);
        assert(arm_step()(m, BR_X23) == the_models_step(seq![rn_read()])(m, BR_X23));
        lemma_registers_from(m.x, 31);
        assert(p.general_purpose_registers@.len() == 31);
        assert(p.general_purpose_registers@[23] == m.x[23]);
        lemma_register_branch_effect(p, BR_X23, 23);
        lemma_branch_to_is_the_models(m.x[23]);
        assert(written(m, None) == m);
    }
}

/// THE EXIT'S MEANING IS ARM'S MODEL'S: copy.rs `exit_means` holds of [`arm_step`].
pub proof fn lemma_arm_exit_means()
    ensures
        exit_means(arm_step()),
{
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] arm_step()(m, movz_x23(half, k))
        == (Stepped {
            after: Machine { x: m.x.update(23, (half << ((16 * k) as u64)) as u64), pc: (m.pc + 4) as u64, ..m },
            accesses: Seq::empty(),
            system_call: false,
        }) by {
        lemma_move_words_are(half, k);
        lemma_arm_moves(m, half, k, false);
        lemma_model_moves(m, half, k);
    }
    assert forall|m: Machine, half: u64, k: u64| k < 3 && half < 0x1_0000 implies #[trigger] arm_step()(m, movk_x23(half, k))
        == (Stepped {
            after: Machine { x: m.x.update(23, kept_half(m.x[23], half, k)), pc: (m.pc + 4) as u64, ..m },
            accesses: Seq::empty(),
            system_call: false,
        }) by {
        lemma_move_words_are(half, k);
        lemma_arm_moves(m, half, k, true);
        lemma_model_moves(m, half, k);
    }
    lemma_arm_jumps();
}

/// THE COPIED PIECE OF EVERY COVERED INTEGER WORD IS CONFINED UNDER ARM'S MODEL: the word (any operation, registers,
/// shift and width of add/subtract or logical (shifted register) or move wide, Rd not the frame's x28), then the exit
/// to the next instruction's slot, from every machine the entry rule allows.
pub proof fn copied_register_only_is_confined_under_arm(w: u32, a: Allowed, guest: int)
    requires
        integer_operands(w) is Some,
        rd_of(w) != frame_register(),
        in_reach(a, guest),
        a.length == 20,
    ensures
        is_confined(arm_step(), copied(w, exit_slot(a, guest + 4) as u64), a),
{
    lemma_arm_exit_means();
    let step = arm_step();
    let slot = exit_slot(a, guest + 4) as u64;
    let instructions = copied(w, slot);
    let inv = |m: Machine| kept(a, m) && (in_sequence(a, m.pc) && m.pc - a.code >= 4 ==> at_exit(m, slot, (m.pc - a.code - 4) / 4));
    assert(instructions.subrange(1, 5) =~= exit_words(slot));
    assert forall|m: Machine| #[trigger] inv(m) && runs(a, m) implies {
        let s = step(m, word_at(instructions, a, m.pc));
        &&& confined_step(a, m, s)
        &&& runs(a, s.after) ==> inv(s.after)
    } by {
        if m.pc - a.code == 0 {
            assert(word_at(instructions, a, m.pc) == w);
            lemma_register_only_step(m, w);
        } else {
            lemma_exit_step(step, instructions, a, guest, 4, m);
        }
    }
    lemma_invariant_confines(step, instructions, a, inv);
}

/// THE TABLE AGREES WITH THE BOUND ADD: the 64-bit add/subtract row is register_model.rs `add_operands`, so under
/// [`arm_step`] `add x0, x1, x2` is the model's ADD that piece_model.rs binds.
pub proof fn lemma_arm_add_is_the_bound_add(m: Machine)
    ensures
        arm_step()(m, ADD_X0_X1_X2) == model_add(m, ADD_X0_X1_X2),
{
    lemma_decode_more_adds();
    assert(ADD_X0_X1_X2 & 0x1f20_0000u32 == 0x0b00_0000u32 && ADD_X0_X1_X2 >> 31u32 == 1u32
        && ADD_X0_X1_X2 & 0xff9f_fc1fu32 != 0xd61f_0000u32) by (compute_only);
    assert(shifted_operands(RegisterWidth::Bits64, Rotation::Reserved) =~= add_operands());
}

/// THE COPIED ADD BY VALUE under [`arm_step`] (Arm ARM, ADD: the sum modulo 2^64): x1 = 5 and x2 = 7 give x0 = 12, the
/// run going on to the next word.
proof fn arm_add_by_value(m: Machine)
    requires
        m.x.len() == 31,
    ensures
        arm_step()(Machine { x: m.x.update(1, 5u64).update(2, 7u64), ..m }, ADD_X0_X1_X2).after.x[0] == 12u64,
        arm_step()(Machine { x: m.x.update(1, 5u64).update(2, 7u64), ..m }, ADD_X0_X1_X2).after.pc == (m.pc + 4) as u64,
{
    let a = Machine { x: m.x.update(1, 5u64).update(2, 7u64), ..m };
    lemma_arm_add_is_the_bound_add(a);
    lemma_decode_more_adds();
    lemma_more_add_fields();
    vstd::arithmetic::power2::lemma2_to64();
    assert(pow2(0) == 1);
    assert(a.x.len() == 31 && a.x[1] == 5u64 && a.x[2] == 7u64);
    lemma_model_add_lsl(a, ADD_X0_X1_X2, 0, 1, 2, 0);
    assert(7 * pow2(0) == 7);
    assert((7int % super::access::two_to_64()) == 7 && ((5 + 7int) % super::access::two_to_64()) == 12);
}

/// THE PINNED ADD PIECE IS AN INSTANCE: copy.rs `pin_copied_add`'s piece, `add x0, x1, x2` then its exit, is confined
/// under [`arm_step`].
proof fn the_pinned_add_piece_under_arm(a: Allowed, guest: int)
    requires
        in_reach(a, guest),
        a.length == 20,
    ensures
        is_confined(arm_step(), copied(ADD_X0_X1_X2, exit_slot(a, guest + 4) as u64), a),
{
    assert(ADD_X0_X1_X2 & 0x1f20_0000u32 == 0x0b00_0000u32) by (compute_only);
    lemma_more_add_fields();
    copied_register_only_is_confined_under_arm(ADD_X0_X1_X2, a, guest);
}

/// `orr x0, x1, x2`, `add w0, w1, w2`, `cmp x1, x2` (SUBS XZR), `movn w0, #0`; `add x0, x1, w2, uxtw` (extended
/// register) and `add x0, x1, #1` (immediate), classes the table does not cover (Arm ARM encodings).
pub const ORR_X0_X1_X2: u32 = 0xaa02_0020;
pub const ADD_W0_W1_W2: u32 = 0x0b02_0020;
pub const CMP_X1_X2: u32 = 0xeb02_003f;
pub const MOVN_W0: u32 = 0x1280_0000;
pub const ADD_X0_X1_W2_UXTW: u32 = 0x8b22_4020;
pub const ADD_X0_X1_1: u32 = 0x9100_0420;

/// THE TABLE'S ROWS AGAINST ARM'S DECODE, one word of each row: its operand list, and the family Arm's decode gives it;
/// and two add words of classes the table leaves out.
proof fn lemma_table_rows()
    ensures
        integer_operands(ORR_X0_X1_X2) == Some(shifted_operands(RegisterWidth::Bits64, Rotation::Allowed)),
        decoded_integer(word_bits(ORR_X0_X1_X2)) == Some(IntegerOperation::Or),
        integer_operands(ADD_W0_W1_W2) == Some(shifted_operands(RegisterWidth::Bits32, Rotation::Reserved)),
        decoded_integer(word_bits(ADD_W0_W1_W2)) == Some(IntegerOperation::Add(FlagSetting::Preserves)),
        integer_operands(CMP_X1_X2) == Some(shifted_operands(RegisterWidth::Bits64, Rotation::Reserved)),
        decoded_integer(word_bits(CMP_X1_X2)) == Some(IntegerOperation::Subtract(FlagSetting::Sets)),
        integer_operands(MOVN_W0) == Some(wide_operands(RegisterWidth::Bits32)),
        decoded_integer(word_bits(MOVN_W0)) == Some(IntegerOperation::MoveWideNot),
        integer_operands(ADD_X0_X1_W2_UXTW) is None && branch_operands(ADD_X0_X1_W2_UXTW) is None,
        integer_operands(ADD_X0_X1_1) is None && branch_operands(ADD_X0_X1_1) is None,
{
    reveal(decoded_integer);
    assert(decoded_integer(word_bits(ORR_X0_X1_X2)) == Some(IntegerOperation::Or)) by (compute_only);
    assert(decoded_integer(word_bits(ADD_W0_W1_W2)) == Some(IntegerOperation::Add(FlagSetting::Preserves))) by (compute_only);
    assert(decoded_integer(word_bits(CMP_X1_X2)) == Some(IntegerOperation::Subtract(FlagSetting::Sets))) by (compute_only);
    assert(decoded_integer(word_bits(MOVN_W0)) == Some(IntegerOperation::MoveWideNot)) by (compute_only);
    assert(ORR_X0_X1_X2 & 0x1f20_0000u32 != 0x0b00_0000u32 && ORR_X0_X1_X2 & 0x1f00_0000u32 == 0x0a00_0000u32
        && ORR_X0_X1_X2 >> 31u32 == 1u32) by (compute_only);
    assert(ADD_W0_W1_W2 & 0x1f20_0000u32 == 0x0b00_0000u32 && ADD_W0_W1_W2 >> 31u32 == 0u32) by (compute_only);
    assert(CMP_X1_X2 & 0x1f20_0000u32 == 0x0b00_0000u32 && CMP_X1_X2 >> 31u32 == 1u32) by (compute_only);
    assert(MOVN_W0 & 0x1f20_0000u32 != 0x0b00_0000u32 && MOVN_W0 & 0x1f00_0000u32 != 0x0a00_0000u32
        && MOVN_W0 & 0x1f80_0000u32 == 0x1280_0000u32 && MOVN_W0 >> 31u32 == 0u32) by (compute_only);
    assert(ADD_X0_X1_W2_UXTW & 0x1f20_0000u32 != 0x0b00_0000u32 && ADD_X0_X1_W2_UXTW & 0x1f00_0000u32 != 0x0a00_0000u32
        && ADD_X0_X1_W2_UXTW & 0x1f80_0000u32 != 0x1280_0000u32 && ADD_X0_X1_W2_UXTW & 0xff9f_fc1fu32 != 0xd61f_0000u32) by (compute_only);
    assert(ADD_X0_X1_1 & 0x1f20_0000u32 != 0x0b00_0000u32 && ADD_X0_X1_1 & 0x1f00_0000u32 != 0x0a00_0000u32
        && ADD_X0_X1_1 & 0x1f80_0000u32 != 0x1280_0000u32 && ADD_X0_X1_1 & 0xff9f_fc1fu32 != 0xd61f_0000u32) by (compute_only);
}

/// `movz` with opc 01 (`0x3280_0000`, a move wide word Arm leaves unallocated) and `0xd67f_0000` (branch (register)
/// with opc 0011, unallocated): Arm's list has no instruction in either.
pub const MOVE_WIDE_OPC_01: u32 = 0x3280_0000;
pub const BRANCH_REGISTER_OPC_3: u32 = 0xd67f_0000;

/// AN UNALLOCATED WORD OF A COVERED CLASS IS UNDEFINED under [`arm_step`]: Arm's decode gives it no family.
proof fn lemma_unallocated_in_class(m: Machine)
    ensures
        arm_step()(m, MOVE_WIDE_OPC_01) == undefined_step(m),
        arm_step()(m, BRANCH_REGISTER_OPC_3) == undefined_step(m),
{
    reveal(decoded_integer);
    reveal(decoded_branch);
    assert(decoded_integer(word_bits(MOVE_WIDE_OPC_01)) is None) by (compute_only);
    assert(decoded_branch(word_bits(BRANCH_REGISTER_OPC_3)) is None) by (compute_only);
    assert(MOVE_WIDE_OPC_01 & 0x1f20_0000u32 != 0x0b00_0000u32 && MOVE_WIDE_OPC_01 & 0x1f00_0000u32 != 0x0a00_0000u32
        && MOVE_WIDE_OPC_01 & 0x1f80_0000u32 == 0x1280_0000u32 && MOVE_WIDE_OPC_01 & 0xff9f_fc1fu32 != 0xd61f_0000u32) by (compute_only);
    assert(BRANCH_REGISTER_OPC_3 & 0xff9f_fc1fu32 == 0xd61f_0000u32) by (compute_only);
}

} // verus!
