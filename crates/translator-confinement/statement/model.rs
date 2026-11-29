//! THE BINDING to the instruction-proof model: what a word does, taken from the model where Arm's decode gives it a
//! family the model covers, instead of written out by hand.
//!
//! A word's family is Arm's decode of the word itself ([`word_bits`]: every bit fixed), which instruction-proof states
//! from the A64 encoding index (`decoded_branch`, `decoded_integer`, `decoded_load_store`) and proves its three tables
//! equal to. Its step is then the model's effect (`branch_effect`, the transcription of Arm's pseudocode) from some
//! processor at the machine ([`at`]): the registers the machine names are the processor's, every other one (the flags
//! among them) the hardware's. What is still the statement's own is the operand list of each bound word, written here
//! from the Arm ARM's encoding diagram (the model takes it from its generated list, which is outside `verus!`).
//!
//! WHAT BINDING FOUND: the model's branches go through BranchAddr, which clears an address's top byte when its bit 55
//! is clear (TBI0 at EL0). The hand-written meanings ([`jumps`], [`branches`], [`goes_either`], `branches_if`,
//! `floor_means`) now go through their own BranchAddr too (meaning.rs `branch_to`, from the Arm ARM's text), proven the
//! model's for every address ([`lemma_branch_to_is_the_models`]) and checked at and above 2^56
//! ([`branch_to_at_and_above_2_56`]); every target the pieces compute is below 2^47, which both keep.

use super::*;
use super::meaning::*;
use super::copy::*;
use super::compose::*;
use super::branch::*;
use core::convert::Infallible;
#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::pow2;
use wcontainers_processor_architecture_arm64::Processor;
use wcontainers_processor_architecture_arm64::branch::{
    BranchOperation, BranchWhen, branch_address, branch_effect, decoded_branch,
};
use wcontainers_processor_architecture_arm64::encoding::{Field, FixedBits};
use wcontainers_processor_architecture_arm64::integer::{
    BitfieldFill, FlagSetting, IntegerOperation, decoded_integer,
};
use wcontainers_processor_architecture_arm64::load_store::decoded_load_store;
use wcontainers_processor_architecture_arm64::operand::{
    Operand, OperandAccess, RegisterThirtyOne, RegisterWidth,
};

verus! {

broadcast use super::meaning::lemma_branch_to_low;

/// Arm's decode of the word itself: every bit fixed.
pub open spec fn word_bits(word: u32) -> FixedBits {
    FixedBits { mask: 0xffff_ffff, value: word }
}

/// A processor of the model at the machine: its x0 to x30, stack pointer and program counter; every other register
/// (the flags among them) is free.
pub open spec fn at(p: Processor<Infallible>, m: Machine) -> bool {
    p.general_purpose_registers@ == m.x && p.stack_pointer == m.sp && p.program_counter == m.pc
}

/// The machine after a register write of the model: x0 to x30.
pub open spec fn written(m: Machine, write: Option<(u32, u64, RegisterThirtyOne)>) -> Machine {
    match write {
        // No bound word writes register 31 (`b`, `cbz`, `cbnz` and `br` write none, `blr` x30), so the stack pointer's
        // write is not modelled here.
        Some((number, value, _)) => if number < 31 { Machine { x: m.x.update(number as int, value), ..m } } else { m },
        None => m,
    }
}

/// The step the model gives a word of a branch family with these operands, from processor `p` at `m`: UNDEFINED ends
/// the run; else the register written, and the target or the next word.
pub open spec fn branch_step(p: Processor<Infallible>, m: Machine, word: u32, operands: Seq<Operand>, operation: BranchOperation) -> Stepped {
    match branch_effect(p, word, operands, operation) {
        Err(_) => Stepped { after: Machine { ended: true, ..m }, accesses: Seq::empty(), system_call: false },
        Ok((write, target)) => Stepped {
            after: Machine {
                pc: match target {
                    Some(t) => t,
                    None => (m.pc + 4) as u64,
                },
                ..written(m, write)
            },
            accesses: Seq::empty(),
            system_call: false,
        },
    }
}

/// THE BINDING OF A BRANCH WORD: Arm's decode gives it a branch family, and from every machine its step is the model's
/// from some processor at the machine (the flags, and every register the machine does not name, are the hardware's).
pub open spec fn follows_branch(step: spec_fn(Machine, u32) -> Stepped, word: u32, operands: Seq<Operand>) -> bool {
    &&& decoded_branch(word_bits(word)) is Some
    &&& forall|m: Machine| m.x.len() == 31 ==> exists|p: Processor<Infallible>|
        #[trigger] at(p, m) && step(m, word) == branch_step(p, m, word, operands, decoded_branch(word_bits(word))->Some_0)
}

/// Rn<9:5>.
pub open spec fn rn_field() -> Field {
    Field { lowest_bit: 5, width: 5 }
}

/// Rn of a word, read as the model reads a field.
pub proof fn lemma_rn_of(word: u32, n: nat)
    requires
        (word >> 5u32) & 31 == n,
    ensures
        rn_field().value(word) == n,
{
    vstd::arithmetic::power2::lemma2_to64();
    assert(pow2(5) == 32);
    assert((word >> 5u32) & 31 == (word / 32) % 32) by (bit_vector);
}

/// The operand a register branch reads: Rn<9:5>, 64 bits, 31 the zero register (Arm ARM, BR and BLR).
pub open spec fn rn_read() -> Operand {
    Operand::GeneralPurposeRegister {
        number: rn_field(),
        width: RegisterWidth::Bits64,
        thirty_one: RegisterThirtyOne::ZeroRegister,
        access: OperandAccess::Read,
    }
}

/// BranchAddr leaves an address whose top byte is zero as it is.
pub proof fn lemma_branch_address_keeps(v: u64)
    requires
        v >> 56u64 == 0,
    ensures
        branch_address(v) == v,
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    assert(pow2(56) - 1 == 0xff_ffff_ffff_ffff);
    assert(v >> 56u64 == 0u64 ==> v & 0xff_ffff_ffff_ffffu64 == v) by (bit_vector);
}

/// THE HAND-WRITTEN BRANCH TARGET IS THE MODEL'S, for every address (meaning.rs `branch_to`, in whole numbers from the
/// Arm ARM's BranchAddr; the model's `branch_address`, in bits).
pub proof fn lemma_branch_to_is_the_models(v: u64)
    ensures
        branch_to(v) == branch_address(v),
{
    lemma_branch_to(v);
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::bits::lemma_u64_shr_is_div(v, 55);
    let top = v >> 55u64;
    vstd::bits::lemma_u64_low_bits_mask_is_mod(top, 1);
    vstd::bits::lemma_u64_low_bits_mask_is_mod(v, 56);
    vstd::bits::lemma_low_bits_mask_values();
    assert(top & 1u64 == top % 2u64);
    assert(v & 0xff_ffff_ffff_ffffu64 == v % 0x100_0000_0000_0000u64);
}

/// The two BranchAddrs at and above 2^56: an address whose bit 55 is clear loses its top byte, one whose bit 55 is set
/// keeps it, and one whose top byte is zero is kept.
proof fn branch_to_at_and_above_2_56() {
    lemma_branch_to(0x100_0000_0000_0000);
    assert(branch_to(0x100_0000_0000_0000) == 0);
    lemma_branch_to(0x100_0000_0040_1004);
    assert(branch_to(0x100_0000_0040_1004) == 0x40_1004);
    lemma_branch_to(0xff7f_ffff_ffff_fffc);
    assert(branch_to(0xff7f_ffff_ffff_fffc) == 0x7f_ffff_ffff_fffc);
    lemma_branch_to(0x180_0000_0000_0000);
    assert(branch_to(0x180_0000_0000_0000) == 0x180_0000_0000_0000);
    lemma_branch_to(0xff_ffff_ffff_fffc);
    assert(branch_to(0xff_ffff_ffff_fffc) == 0xff_ffff_ffff_fffc);
    lemma_branch_to(0xff_0000_0000_0000);
    assert(branch_to(0xff_0000_0000_0000) == 0xff_0000_0000_0000);
    lemma_branch_to(0x7f_ffff_ffff_fffc);
    assert(branch_to(0x7f_ffff_ffff_fffc) == 0x7f_ffff_ffff_fffc);
    lemma_branch_to_is_the_models(0x100_0000_0000_0000);
    lemma_branch_to_is_the_models(0x180_0000_0000_0000);
    assert(branch_address(0x100_0000_0000_0000) == 0);
}

/// Each hand-written branch meaning, at a target of 2^56 or 2^56 + 4 (bit 55 clear): the run goes to address 0 or 4,
/// as Arm's BranchAddr sends it, not to the target itself; and at 2^56 + 2^55 (bit 55 set) to the address itself.
proof fn every_hand_branch_meaning_follows_branch_addr_at_2_56(step: spec_fn(Machine, u32) -> Stepped, word: u32, m: Machine)
    requires
        m.x.len() == 31,
        m.pc == 0xff_ffff_ffff_fffc,
        m.x[23] == 0x100_0000_0000_0000,
        m.x[30] == 0x180_0000_0000_0000,
    ensures
        branches(step, word, 4) ==> step(m, word).after.pc == 0,
        branches_if(step, word, 23, 4, true) ==> step(m, word).after.pc == 0,
        goes_either(step, word, 8) ==> step(m, word).after.pc == 4 || step(m, word).after.pc == 0x100_0000_0000_0000,
        jumps(step, word, 23) ==> step(m, word).after.pc == 0,
        jumps(step, word, 30) ==> step(m, word).after.pc == 0x180_0000_0000_0000,
        floor_means(step) && !resumes_at(m.x[30]) ==> step(m, BLR_X30).after.pc == 0x180_0000_0000_0000,
{
    lemma_branch_to(0x100_0000_0000_0000);
    lemma_branch_to(0x180_0000_0000_0000);
    lemma_branch_to(0x100_0000_0000_0004);
    assert((m.pc + 4) as u64 == 0x100_0000_0000_0000u64);
    assert((m.pc + 8) as u64 == 0x100_0000_0000_0004u64);
}

/// What the model's `br` with Rn x`n` gives from any processor: the register's value through BranchAddr, no write;
/// and `blr`'s, which also writes the next word's address to x30.
pub proof fn lemma_register_branch_effect(p: Processor<Infallible>, word: u32, n: int)
    requires
        0 <= n < 31,
        p.general_purpose_registers@.len() == 31,
        rn_field().value(word) == n,
    ensures
        branch_effect(p, word, seq![rn_read()], BranchOperation::BranchToRegister)
            == Ok::<(Option<(u32, u64, RegisterThirtyOne)>, Option<u64>), wcontainers_processor_architecture_arm64::Exception>(
                (None, Some(branch_address(p.general_purpose_registers@[n])))),
        branch_effect(p, word, seq![rn_read()], BranchOperation::BranchWithLinkToRegister)
            == Ok::<(Option<(u32, u64, RegisterThirtyOne)>, Option<u64>), wcontainers_processor_architecture_arm64::Exception>(
                (Some((30u32, wcontainers_processor_architecture_arm64::branch::offset_address(p.program_counter, 4), RegisterThirtyOne::ZeroRegister)),
                Some(branch_address(p.general_purpose_registers@[n])))),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    let ops = seq![rn_read()];
    assert(ops.drop_last() =~= Seq::<Operand>::empty());
    reveal_with_fuel(wcontainers_processor_architecture_arm64::integer::operands_read, 2);
    let v = p.general_purpose_registers@[n];
    assert(wcontainers_processor_architecture_arm64::integer::operands_read(p, word, ops)
        == Some((None::<(u32, RegisterThirtyOne)>, Some(RegisterWidth::Bits64), seq![v as int])));
}

/// Arm's decode of every word the statement fixes, whose meaning it writes by hand: its family in the model.
pub proof fn lemma_fixed_words_decode()
    ensures
        decoded_branch(word_bits(BR_X23)) == Some(BranchOperation::BranchToRegister),
        decoded_branch(word_bits(BLR_X30)) == Some(BranchOperation::BranchWithLinkToRegister),
        decoded_branch(word_bits(ADR_X23_12)) == Some(BranchOperation::FormAddress),
        decoded_integer(word_bits(UBFIZ_X23)) == Some(IntegerOperation::Bitfield(BitfieldFill::Zeros)),
        decoded_integer(word_bits(BFXIL_X23)) == Some(IntegerOperation::Bitfield(BitfieldFill::DestinationBits)),
        decoded_integer(word_bits(EOR_X23_TABLE)) == Some(IntegerOperation::ExclusiveOr),
        decoded_integer(word_bits(STACK_TO_X23)) == Some(IntegerOperation::Add(FlagSetting::Preserves)),
        decoded_branch(word_bits(STR_X30_FRAME)) is None && decoded_integer(word_bits(STR_X30_FRAME)) is None,
        decoded_load_store(word_bits(STR_X30_FRAME)) is Some,
        decoded_load_store(word_bits(LDR_X30_FRAME)) is Some,
{
    reveal(decoded_branch);
    reveal(decoded_integer);
    reveal(decoded_load_store);
    assert(decoded_branch(word_bits(BR_X23)) == Some(BranchOperation::BranchToRegister)) by (compute_only);
    assert(decoded_branch(word_bits(BLR_X30)) == Some(BranchOperation::BranchWithLinkToRegister)) by (compute_only);
    assert(decoded_branch(word_bits(ADR_X23_12)) == Some(BranchOperation::FormAddress)) by (compute_only);
    assert(decoded_integer(word_bits(UBFIZ_X23)) == Some(IntegerOperation::Bitfield(BitfieldFill::Zeros))) by (compute_only);
    assert(decoded_integer(word_bits(BFXIL_X23)) == Some(IntegerOperation::Bitfield(BitfieldFill::DestinationBits))) by (compute_only);
    assert(decoded_integer(word_bits(EOR_X23_TABLE)) == Some(IntegerOperation::ExclusiveOr)) by (compute_only);
    assert(decoded_integer(word_bits(STACK_TO_X23)) == Some(IntegerOperation::Add(FlagSetting::Preserves))) by (compute_only);
    assert(decoded_branch(word_bits(STR_X30_FRAME)) is None) by (compute_only);
    assert(decoded_integer(word_bits(STR_X30_FRAME)) is None) by (compute_only);
    assert(decoded_load_store(word_bits(STR_X30_FRAME)) is Some) by (compute_only);
    assert(decoded_load_store(word_bits(LDR_X30_FRAME)) is Some) by (compute_only);
}

/// `br x23` BOUND: under the model it goes to x23 and changes nothing else, wherever x23's top byte is zero.
pub proof fn lemma_br_x23_follows(step: spec_fn(Machine, u32) -> Stepped)
    requires
        follows_branch(step, BR_X23, seq![rn_read()]),
    ensures
        forall|m: Machine| m.x.len() == 31 && m.x[23] >> 56u64 == 0 ==> #[trigger] step(m, BR_X23) == (Stepped {
            after: Machine { pc: m.x[23], ..m },
            accesses: Seq::empty(),
            system_call: false,
        }),
{
    lemma_fixed_words_decode();
    vstd::arithmetic::power2::lemma2_to64();
    assert((BR_X23 >> 5u32) & 31 == 23) by (compute_only);
    lemma_rn_of(BR_X23, 23);
    assert forall|m: Machine| m.x.len() == 31 && m.x[23] >> 56u64 == 0 implies #[trigger] step(m, BR_X23) == (Stepped {
        after: Machine { pc: m.x[23], ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        let p = choose|p: Processor<Infallible>| #[trigger] at(p, m)
            && step(m, BR_X23) == branch_step(p, m, BR_X23, seq![rn_read()], BranchOperation::BranchToRegister);
        lemma_register_branch_effect(p, BR_X23, 23);
        lemma_branch_address_keeps(m.x[23]);
        let e = branch_effect(p, BR_X23, seq![rn_read()], BranchOperation::BranchToRegister);
        assert(e == Ok::<(Option<(u32, u64, RegisterThirtyOne)>, Option<u64>), wcontainers_processor_architecture_arm64::Exception>((None, Some(m.x[23]))));
        assert(written(m, None) == m);
    }
}

/// `blr x30` BOUND: under the model it writes the next word's address to x30 and goes to x30's value, changing nothing
/// else, wherever x30's top byte is zero (meaning.rs `floor_means`, its last clause).
pub proof fn lemma_blr_x30_follows(step: spec_fn(Machine, u32) -> Stepped)
    requires
        follows_branch(step, BLR_X30, seq![rn_read()]),
    ensures
        forall|m: Machine| m.x.len() == 31 && m.x[30] >> 56u64 == 0 && m.pc + 4 < 0x1_0000_0000_0000_0000 ==> #[trigger] step(m, BLR_X30) == (Stepped {
            after: Machine { x: m.x.update(30, (m.pc + 4) as u64), pc: m.x[30], ..m },
            accesses: Seq::empty(),
            system_call: false,
        }),
{
    lemma_fixed_words_decode();
    vstd::arithmetic::power2::lemma2_to64();
    assert((BLR_X30 >> 5u32) & 31 == 30) by (compute_only);
    lemma_rn_of(BLR_X30, 30);
    assert forall|m: Machine| m.x.len() == 31 && m.x[30] >> 56u64 == 0 && m.pc + 4 < 0x1_0000_0000_0000_0000 implies #[trigger] step(m, BLR_X30) == (Stepped {
        after: Machine { x: m.x.update(30, (m.pc + 4) as u64), pc: m.x[30], ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        let p = choose|p: Processor<Infallible>| #[trigger] at(p, m)
            && step(m, BLR_X30) == branch_step(p, m, BLR_X30, seq![rn_read()], BranchOperation::BranchWithLinkToRegister);
        lemma_register_branch_effect(p, BLR_X30, 30);
        lemma_next(m.pc);
        lemma_branch_address_keeps(m.x[30]);
        let e = branch_effect(p, BLR_X30, seq![rn_read()], BranchOperation::BranchWithLinkToRegister);
        assert(e == Ok::<(Option<(u32, u64, RegisterThirtyOne)>, Option<u64>), wcontainers_processor_architecture_arm64::Exception>(
            (Some((30u32, (m.pc + 4) as u64, RegisterThirtyOne::ZeroRegister)), Some(m.x[30]))));
    }
}

/// SInt of a value of `n` bits (Arm's pseudocode): less 2^n where its top bit is set.
pub open spec fn signed(v: int, n: nat) -> int {
    if n > 0 && v >= pow2((n - 1) as nat) { v - pow2(n) } else { v }
}

/// The bytes a branch goes from itself: its signed field `<low + width - 1:low>`, in words.
pub open spec fn offset_in(word: u32, low: u32, width: u32) -> int {
    signed(Field { lowest_bit: low, width: width }.value(word) as int, width as nat) * 4
}

/// The operand of a branch's label: one signed field of words (Arm ARM: imm26, imm19, imm14 with `:00`).
pub open spec fn is_offset(op: Operand, low: u32, width: u32) -> bool {
    match op {
        Operand::ProgramCounterOffset { fields, scale } => fields@ == seq![Field { lowest_bit: low, width: width }] && scale == 2,
        _ => false,
    }
}

/// The register a compare and branch tests: Rt<4:0>, 31 the zero register (Arm ARM, CBZ and CBNZ).
pub open spec fn is_rt_read(op: Operand) -> bool {
    match op {
        Operand::GeneralPurposeRegister { number, thirty_one, access, .. } =>
            number == (Field { lowest_bit: 0, width: 5 }) && thirty_one == RegisterThirtyOne::ZeroRegister && access == OperandAccess::Read,
        _ => false,
    }
}

/// The model's value of a label operand: the offset, modulo 2^64.
pub proof fn lemma_offset_value(p: Processor<Infallible>, word: u32, op: Operand, low: u32, width: u32)
    requires
        is_offset(op, low, width),
        0 < width <= 26,
        low + width <= 32,
    ensures
        op.fits(),
        wcontainers_processor_architecture_arm64::integer::source_value(p, word, op)
            == Some(offset_in(word, low, width) % (pow2(64) as int)),
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    let f = Field { lowest_bit: low, width: width };
    if let Operand::ProgramCounterOffset { fields, scale } = op {
        assert(fields@.drop_last() =~= Seq::<Field>::empty());
        assert(fields@.last() == f);
        reveal_with_fuel(wcontainers_processor_architecture_arm64::encoding::concatenation, 2);
        reveal_with_fuel(wcontainers_processor_architecture_arm64::encoding::fields_width, 2);
        assert(wcontainers_processor_architecture_arm64::encoding::concatenation(word, Seq::<Field>::empty()) == 0);
        assert(wcontainers_processor_architecture_arm64::encoding::fields_width(Seq::<Field>::empty()) == 0);
        f.lemma_value_below(word, width as nat);
        let v = f.value(word);
        vstd::arithmetic::div_mod::lemma_small_mod(v, pow2(width as nat));
        assert(v as int % (pow2(width as nat) as int) == v as int);
        assert(fields@.len() == 1);
        assert(wcontainers_processor_architecture_arm64::encoding::concatenation(word, fields@)
            == wcontainers_processor_architecture_arm64::encoding::concatenation(word, fields@.drop_last()) * pow2(f.width as nat) + f.value(word));
        assert(0 * pow2(f.width as nat) == 0);
        assert(wcontainers_processor_architecture_arm64::encoding::concatenation(word, fields@) == f.value(word));
        assert(wcontainers_processor_architecture_arm64::encoding::fields_width(fields@) == width);
        assert(pow2(scale as nat) == 4);
    }
}

/// `pc` plus a label's value modulo 2^64, as the model adds them, is `pc` plus the offset where that sum is an address.
pub proof fn lemma_target(pc: u64, by: int)
    requires
        0 <= pc + by < 0x1_0000_0000_0000_0000,
    ensures
        wcontainers_processor_architecture_arm64::branch::offset_address(pc, (by % (pow2(64) as int)) as u64) == pc + by,
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    let m = pow2(64) as int;
    assert(m == 0x1_0000_0000_0000_0000);
    vstd::arithmetic::div_mod::lemma_add_mod_noop(pc as int, by, m);
    vstd::arithmetic::div_mod::lemma_mod_bound(by, m);
    vstd::arithmetic::div_mod::lemma_small_mod(pc as nat, m as nat);
    vstd::arithmetic::div_mod::lemma_small_mod((pc + by) as nat, m as nat);
    assert((by % m) as u64 == by % m);
    assert((pc as int + by % m) % m == pc + by);
}

/// The next word's address, as the model adds 4, wherever it is an address.
pub proof fn lemma_next(pc: u64)
    requires
        pc + 4 < 0x1_0000_0000_0000_0000,
    ensures
        wcontainers_processor_architecture_arm64::branch::offset_address(pc, 4) == pc + 4,
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::arithmetic::div_mod::lemma_small_mod((pc + 4) as nat, pow2(64));
}

/// What the model's B gives from any processor: no write, the target its offset from the processor's pc.
pub proof fn lemma_label_branch_effect(p: Processor<Infallible>, word: u32, op: Operand)
    requires
        is_offset(op, 0, 26),
    ensures
        branch_effect(p, word, seq![op], BranchOperation::Branch)
            == Ok::<(Option<(u32, u64, RegisterThirtyOne)>, Option<u64>), wcontainers_processor_architecture_arm64::Exception>(
                (None, Some(branch_address(wcontainers_processor_architecture_arm64::branch::offset_address(
                    p.program_counter, (offset_in(word, 0, 26) % (pow2(64) as int)) as u64))))),
{
    lemma_offset_value(p, word, op, 0, 26);
    let ops = seq![op];
    assert(ops.drop_last() =~= Seq::<Operand>::empty());
    reveal_with_fuel(wcontainers_processor_architecture_arm64::integer::operands_read, 2);
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    let src = offset_in(word, 0, 26) % (pow2(64) as int);
    assert(wcontainers_processor_architecture_arm64::integer::operands_read(p, word, ops)
        == Some((None::<(u32, RegisterThirtyOne)>, None::<RegisterWidth>, seq![src])));
    assert(seq![src].map_values(|value: int| value as u64) =~= seq![src as u64]);
}

/// What the model's CBZ or CBNZ gives from any processor: no write, and the target its offset from the processor's
/// pc or none.
pub proof fn lemma_compare_branch_effect(p: Processor<Infallible>, word: u32, rt: Operand, op: Operand, when: BranchWhen)
    requires
        is_rt_read(rt),
        rt.fits(),
        is_offset(op, 5, 19),
    ensures
        ({
            let e = branch_effect(p, word, seq![rt, op], BranchOperation::CompareAndBranch(when));
            &&& e is Ok
            &&& e->Ok_0.0 is None
            &&& e->Ok_0.1 is None || e->Ok_0.1 == Some(branch_address(wcontainers_processor_architecture_arm64::branch::offset_address(
                p.program_counter, (offset_in(word, 5, 19) % (pow2(64) as int)) as u64)))
        }),
{
    lemma_offset_value(p, word, op, 5, 19);
    let ops = seq![rt, op];
    assert(ops.drop_last() =~= seq![rt]);
    assert(ops.drop_last().drop_last() =~= Seq::<Operand>::empty());
    reveal_with_fuel(wcontainers_processor_architecture_arm64::integer::operands_read, 3);
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    let read = wcontainers_processor_architecture_arm64::integer::operands_read(p, word, ops);
    let src = offset_in(word, 5, 19) % (pow2(64) as int);
    assert(read is Some);
    assert(read->Some_0.0 is None);
    assert(read->Some_0.2.len() == 2 && read->Some_0.2[1] == src);
}

/// `b` BOUND: under the model a word Arm decodes as B goes its offset from itself and changes nothing else, wherever
/// the target's top byte is zero (compose.rs `branches`).
pub proof fn lemma_b_follows(step: spec_fn(Machine, u32) -> Stepped, word: u32, op: Operand)
    requires
        follows_branch(step, word, seq![op]),
        decoded_branch(word_bits(word)) == Some(BranchOperation::Branch),
        is_offset(op, 0, 26),
    ensures
        forall|m: Machine| m.x.len() == 31 && 0 <= m.pc + offset_in(word, 0, 26) < 0x100_0000_0000_0000
            ==> #[trigger] step(m, word) == (Stepped {
                after: Machine { pc: (m.pc + offset_in(word, 0, 26)) as u64, ..m },
                accesses: Seq::empty(),
                system_call: false,
            }),
{
    let by = offset_in(word, 0, 26);
    assert forall|m: Machine| m.x.len() == 31 && 0 <= m.pc + by < 0x100_0000_0000_0000 implies #[trigger] step(m, word) == (Stepped {
        after: Machine { pc: (m.pc + by) as u64, ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        let p = choose|p: Processor<Infallible>| #[trigger] at(p, m)
            && step(m, word) == branch_step(p, m, word, seq![op], BranchOperation::Branch);
        lemma_label_branch_effect(p, word, op);
        lemma_target(m.pc, by);
        let t = (m.pc + by) as u64;
        assert(t < 0x100_0000_0000_0000u64 ==> t >> 56u64 == 0) by (bit_vector);
        lemma_branch_address_keeps((m.pc + by) as u64);
        assert(written(m, None) == m);
    }
}

/// `cbz` and `cbnz` BOUND: under the model a word Arm decodes as a compare and branch goes its offset from itself or on
/// to the next word, changing nothing else, wherever the target's top byte is zero (compose.rs `goes_either`).
pub proof fn lemma_compare_branch_follows(step: spec_fn(Machine, u32) -> Stepped, word: u32, rt: Operand, op: Operand, when: BranchWhen)
    requires
        follows_branch(step, word, seq![rt, op]),
        decoded_branch(word_bits(word)) == Some(BranchOperation::CompareAndBranch(when)),
        is_rt_read(rt),
        rt.fits(),
        is_offset(op, 5, 19),
    ensures
        forall|m: Machine| m.x.len() == 31 && 0 <= m.pc + offset_in(word, 5, 19) < 0x100_0000_0000_0000 ==> {
            let s = #[trigger] step(m, word);
            &&& s.accesses.len() == 0 && !s.system_call
            &&& s.after == Machine { pc: s.after.pc, ..m }
            &&& s.after.pc == (m.pc + offset_in(word, 5, 19)) as u64 || s.after.pc == (m.pc + 4) as u64
        },
{
    let by = offset_in(word, 5, 19);
    assert forall|m: Machine| m.x.len() == 31 && 0 <= m.pc + by < 0x100_0000_0000_0000 implies {
        let s = #[trigger] step(m, word);
        &&& s.accesses.len() == 0 && !s.system_call
        &&& s.after == Machine { pc: s.after.pc, ..m }
        &&& s.after.pc == (m.pc + by) as u64 || s.after.pc == (m.pc + 4) as u64
    } by {
        let p = choose|p: Processor<Infallible>| #[trigger] at(p, m)
            && step(m, word) == branch_step(p, m, word, seq![rt, op], BranchOperation::CompareAndBranch(when));
        lemma_compare_branch_effect(p, word, rt, op, when);
        lemma_target(m.pc, by);
        let t = (m.pc + by) as u64;
        assert(t < 0x100_0000_0000_0000u64 ==> t >> 56u64 == 0) by (bit_vector);
        lemma_branch_address_keeps((m.pc + by) as u64);
        assert(written(m, None) == m);
    }
}

/// THE BOUND MEANING OF A `b`: Arm's decode gives the word B, its offset is `by`, and its step is the model's.
pub open spec fn bound_branch(step: spec_fn(Machine, u32) -> Stepped, word: u32, by: int) -> bool {
    exists|op: Operand| #[trigger] is_offset(op, 0, 26) && follows_branch(step, word, seq![op])
        && decoded_branch(word_bits(word)) == Some(BranchOperation::Branch) && offset_in(word, 0, 26) == by
}

/// A `cbz` or `cbnz` with these operands and this condition, bound: see [`bound_compare`].
pub open spec fn bound_compare_with(
    step: spec_fn(Machine, u32) -> Stepped,
    word: u32,
    by: int,
    rt: Operand,
    op: Operand,
    when: BranchWhen,
) -> bool {
    &&& is_offset(op, 5, 19) && is_rt_read(rt) && rt.fits()
    &&& follows_branch(step, word, seq![rt, op])
    &&& decoded_branch(word_bits(word)) == Some(BranchOperation::CompareAndBranch(when)) && offset_in(word, 5, 19) == by
}

/// THE BOUND MEANING OF A `cbz` OR `cbnz`: Arm's decode gives the word a compare and branch, its offset is `by`, and
/// its step is the model's.
pub open spec fn bound_compare(step: spec_fn(Machine, u32) -> Stepped, word: u32, by: int) -> bool {
    exists|rt: Operand, op: Operand, when: BranchWhen| #[trigger] bound_compare_with(step, word, by, rt, op, when)
}

/// compose.rs `branches` where the run can be: the target below 2^56.
pub open spec fn branches_near(step: spec_fn(Machine, u32) -> Stepped, word: u32, by: int) -> bool {
    forall|m: Machine| m.x.len() == 31 && 0 <= m.pc + by < 0x100_0000_0000_0000 ==> #[trigger] step(m, word) == (Stepped {
        after: Machine { pc: (m.pc + by) as u64, ..m },
        accesses: Seq::empty(),
        system_call: false,
    })
}

/// compose.rs `goes_either` where the run can be: the target below 2^56.
pub open spec fn goes_either_near(step: spec_fn(Machine, u32) -> Stepped, word: u32, by: int) -> bool {
    forall|m: Machine| m.x.len() == 31 && 0 <= m.pc + by < 0x100_0000_0000_0000 ==> {
        let s = #[trigger] step(m, word);
        &&& s.accesses.len() == 0 && !s.system_call
        &&& s.after == Machine { pc: s.after.pc, ..m }
        &&& s.after.pc == (m.pc + by) as u64 || s.after.pc == (m.pc + 4) as u64
    }
}

/// Either meaning of a `b`, written by hand or bound to the model, gives what the blocks need.
pub proof fn lemma_branch_near(step: spec_fn(Machine, u32) -> Stepped, word: u32, by: int)
    requires
        branches(step, word, by) || bound_branch(step, word, by),
    ensures
        branches_near(step, word, by),
{
    if !branches(step, word, by) {
        let op = choose|op: Operand| #[trigger] is_offset(op, 0, 26) && follows_branch(step, word, seq![op])
            && decoded_branch(word_bits(word)) == Some(BranchOperation::Branch) && offset_in(word, 0, 26) == by;
        lemma_b_follows(step, word, op);
    }
}

/// Either meaning of a `cbz` or `cbnz`, written by hand or bound to the model, gives what the blocks need.
pub proof fn lemma_either_near(step: spec_fn(Machine, u32) -> Stepped, word: u32, by: int)
    requires
        goes_either(step, word, by) || bound_compare(step, word, by),
    ensures
        goes_either_near(step, word, by),
{
    if !goes_either(step, word, by) {
        let (rt, op, when) = choose|rt: Operand, op: Operand, when: BranchWhen| #[trigger] bound_compare_with(step, word, by, rt, op, when);
        lemma_compare_branch_follows(step, word, rt, op, when);
    }
}

} // verus!
