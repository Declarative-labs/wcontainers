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
//!
//! EVERY BINDING IS MET: a binding is a hypothesis, and one nobody meets would prove nothing. Arm's model, as a step
//! ([`the_models_step`], from the processor at each machine), meets each one for a word of its family: `br x23`,
//! `blr x30`, `b`, `cbz`, `cbnz`, `b.cond`, `tbz` and `tbnz` (the `the_model_meets_*` lemmas).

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
        // No bound word writes register 31 (`b`, `b.cond`, `cbz`, `cbnz`, `tbz`, `tbnz` and `br` write none, `blr`
        // x30), so the stack pointer's write is not modelled here.
        Some((number, value, _)) => if number < 31 { Machine { x: m.x.update(number as int, value), ..m } } else { m },
        None => m,
    }
}

/// The step the model gives a word of a branch family with these operands, from processor `p` at `m`: the register
/// written, and the target or the next word. Every word a binding names is one the model defines (its operands are
/// read and its family's outcome given), so the model's UNDEFINED is left unstated here.
pub open spec fn branch_step(p: Processor<Infallible>, m: Machine, word: u32, operands: Seq<Operand>, operation: BranchOperation) -> Stepped {
    let (write, target) = branch_effect(p, word, operands, operation)->Ok_0;
    Stepped {
        after: Machine {
            pc: match target {
                Some(t) => t,
                None => (m.pc + 4) as u64,
            },
            ..written(m, write)
        },
        accesses: Seq::empty(),
        system_call: false,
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
    assert(wcontainers_processor_architecture_arm64::integer::register_operand(p, word, rn_field(), RegisterThirtyOne::ZeroRegister)
        == v as int);
    vstd::arithmetic::div_mod::lemma_small_mod(v as nat, pow2(64));
    assert(wcontainers_processor_architecture_arm64::integer::source_value(p, word, rn_read()) == Some(v as int));
    let read = wcontainers_processor_architecture_arm64::integer::operands_read(p, word, ops);
    assert(read is Some);
    assert(read->Some_0.0 is None);
    assert(read->Some_0.1 == Some(RegisterWidth::Bits64));
    assert(read->Some_0.2 =~= seq![v as int]);
    assert(read == Some((None::<(u32, RegisterThirtyOne)>, Some(RegisterWidth::Bits64), seq![v as int])));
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

/// The register a compare or test and branch tests: Rt<4:0>, 31 the zero register (Arm ARM, CBZ, CBNZ, TBZ, TBNZ).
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

/// The condition a conditional branch reads: cond<3:0> (Arm ARM, B.cond).
pub open spec fn is_condition(op: Operand) -> bool {
    match op {
        Operand::Condition(field) => field == (Field { lowest_bit: 0, width: 4 }),
        _ => false,
    }
}

/// The bit a test and branch tests: b5:b40, b5<31> and b40<23:19> (Arm ARM, TBZ and TBNZ).
pub open spec fn is_bit_number(op: Operand) -> bool {
    match op {
        Operand::SplitImmediate(fields) => fields@ == seq![Field { lowest_bit: 31, width: 1 }, Field { lowest_bit: 19, width: 5 }],
        _ => false,
    }
}

/// What the model's B.cond gives from any processor: no write, and the target its offset from the processor's pc or
/// none.
pub proof fn lemma_conditional_branch_effect(p: Processor<Infallible>, word: u32, cond: Operand, op: Operand)
    requires
        is_condition(cond),
        is_offset(op, 5, 19),
    ensures
        ({
            let e = branch_effect(p, word, seq![cond, op], BranchOperation::BranchConditionally);
            &&& e is Ok
            &&& e->Ok_0.0 is None
            &&& e->Ok_0.1 is None || e->Ok_0.1 == Some(branch_address(wcontainers_processor_architecture_arm64::branch::offset_address(
                p.program_counter, (offset_in(word, 5, 19) % (pow2(64) as int)) as u64)))
        }),
{
    lemma_offset_value(p, word, op, 5, 19);
    let f = Field { lowest_bit: 0, width: 4 };
    f.lemma_value_below(word, 4);
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    let ops = seq![cond, op];
    assert(ops.drop_last() =~= seq![cond]);
    assert(ops.drop_last().drop_last() =~= Seq::<Operand>::empty());
    reveal_with_fuel(wcontainers_processor_architecture_arm64::integer::operands_read, 3);
    let read = wcontainers_processor_architecture_arm64::integer::operands_read(p, word, ops);
    let src = offset_in(word, 5, 19) % (pow2(64) as int);
    assert(read is Some);
    assert(read->Some_0.0 is None);
    assert(read->Some_0.2.len() == 2 && read->Some_0.2[0] == f.value(word) && read->Some_0.2[1] == src);
    assert(f.value(word) < 16);
}

/// What the model's TBZ or TBNZ gives from any processor: no write (its bit number b5:b40 is below 64, so never
/// UNDEFINED), and the target its offset from the processor's pc or none.
pub proof fn lemma_test_branch_effect(p: Processor<Infallible>, word: u32, rt: Operand, bit: Operand, op: Operand, when: BranchWhen)
    requires
        is_rt_read(rt),
        is_bit_number(bit),
        is_offset(op, 5, 14),
    ensures
        ({
            let e = branch_effect(p, word, seq![rt, bit, op], BranchOperation::TestBitAndBranch(when));
            &&& e is Ok
            &&& e->Ok_0.0 is None
            &&& e->Ok_0.1 is None || e->Ok_0.1 == Some(branch_address(wcontainers_processor_architecture_arm64::branch::offset_address(
                p.program_counter, (offset_in(word, 5, 14) % (pow2(64) as int)) as u64)))
        }),
{
    lemma_offset_value(p, word, op, 5, 14);
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    let high = Field { lowest_bit: 31, width: 1 };
    let low = Field { lowest_bit: 19, width: 5 };
    high.lemma_value_below(word, 1);
    low.lemma_value_below(word, 5);
    let number = high.value(word) * 32 + low.value(word);
    if let Operand::SplitImmediate(fields) = bit {
        let fs = fields@;
        assert(fs.drop_last() =~= seq![high]);
        assert(fs.drop_last().drop_last() =~= Seq::<Field>::empty());
        reveal_with_fuel(wcontainers_processor_architecture_arm64::encoding::concatenation, 3);
        reveal_with_fuel(wcontainers_processor_architecture_arm64::encoding::fields_width, 3);
        assert(wcontainers_processor_architecture_arm64::encoding::fields_width(fs) == 6);
        assert(wcontainers_processor_architecture_arm64::encoding::concatenation(word, fs.drop_last()) == high.value(word));
        assert(wcontainers_processor_architecture_arm64::encoding::concatenation(word, fs) == number);
        assert(fs[0].fits() && fs[1].fits());
        assert(wcontainers_processor_architecture_arm64::encoding::fields_fit(fs));
    }
    assert(number < 64);
    let ops = seq![rt, bit, op];
    assert(ops.drop_last() =~= seq![rt, bit]);
    assert(ops.drop_last().drop_last() =~= seq![rt]);
    assert(ops.drop_last().drop_last().drop_last() =~= Seq::<Operand>::empty());
    reveal_with_fuel(wcontainers_processor_architecture_arm64::integer::operands_read, 4);
    let read = wcontainers_processor_architecture_arm64::integer::operands_read(p, word, ops);
    let src = offset_in(word, 5, 14) % (pow2(64) as int);
    assert(read is Some);
    assert(read->Some_0.0 is None);
    assert(read->Some_0.2.len() == 3 && read->Some_0.2[1] == number && read->Some_0.2[2] == src);
}

/// From every processor the model's step of the word writes no register and goes `by` bytes from the processor's pc,
/// or to the next word: what [`lemma_compare_branch_effect`], [`lemma_conditional_branch_effect`] and
/// [`lemma_test_branch_effect`] prove of their families.
pub open spec fn model_goes_either(word: u32, operands: Seq<Operand>, operation: BranchOperation, by: int) -> bool {
    forall|p: Processor<Infallible>| #[trigger] goes_either_from(p, word, operands, operation, by)
}

/// [`model_goes_either`] from the processor `p`.
pub open spec fn goes_either_from(p: Processor<Infallible>, word: u32, operands: Seq<Operand>, operation: BranchOperation, by: int) -> bool {
    let e = branch_effect(p, word, operands, operation);
    &&& e->Ok_0.0 is None
    &&& e->Ok_0.1 is None || e->Ok_0.1 == Some(branch_address(wcontainers_processor_architecture_arm64::branch::offset_address(
        p.program_counter, (by % (pow2(64) as int)) as u64)))
}

/// A word bound to a family the model gives [`model_goes_either`] goes its offset from itself or on to the next word,
/// changing nothing else, wherever the target's top byte is zero (compose.rs `goes_either`).
pub proof fn lemma_either_follows(step: spec_fn(Machine, u32) -> Stepped, word: u32, operands: Seq<Operand>, operation: BranchOperation, by: int)
    requires
        follows_branch(step, word, operands),
        decoded_branch(word_bits(word)) == Some(operation),
        model_goes_either(word, operands, operation, by),
    ensures
        goes_either_near(step, word, by),
{
    assert forall|m: Machine| m.x.len() == 31 && 0 <= m.pc + by < 0x100_0000_0000_0000 implies {
        let s = #[trigger] step(m, word);
        &&& s.accesses.len() == 0 && !s.system_call
        &&& s.after == Machine { pc: s.after.pc, ..m }
        &&& s.after.pc == (m.pc + by) as u64 || s.after.pc == (m.pc + 4) as u64
    } by {
        let p = choose|p: Processor<Infallible>| #[trigger] at(p, m)
            && step(m, word) == branch_step(p, m, word, operands, operation);
        assert(goes_either_from(p, word, operands, operation, by));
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

/// A `cbz` or `cbnz` with these operands and this condition, bound: see [`bound_either`].
pub open spec fn bound_compare_with(
    step: spec_fn(Machine, u32) -> Stepped,
    word: u32,
    by: int,
    rt: Operand,
    op: Operand,
    when: BranchWhen,
) -> bool {
    &&& is_offset(op, 5, 19) && is_rt_read(rt)
    &&& follows_branch(step, word, seq![rt, op])
    &&& decoded_branch(word_bits(word)) == Some(BranchOperation::CompareAndBranch(when)) && offset_in(word, 5, 19) == by
}

/// A `b.cond` with these operands, bound: see [`bound_either`].
pub open spec fn bound_conditional_with(step: spec_fn(Machine, u32) -> Stepped, word: u32, by: int, cond: Operand, op: Operand) -> bool {
    &&& is_offset(op, 5, 19) && is_condition(cond)
    &&& follows_branch(step, word, seq![cond, op])
    &&& decoded_branch(word_bits(word)) == Some(BranchOperation::BranchConditionally) && offset_in(word, 5, 19) == by
}

/// A `tbz` or `tbnz` with these operands and this condition, bound: see [`bound_either`].
pub open spec fn bound_test_with(
    step: spec_fn(Machine, u32) -> Stepped,
    word: u32,
    by: int,
    rt: Operand,
    bit: Operand,
    op: Operand,
    when: BranchWhen,
) -> bool {
    &&& is_offset(op, 5, 14) && is_rt_read(rt) && is_bit_number(bit)
    &&& follows_branch(step, word, seq![rt, bit, op])
    &&& decoded_branch(word_bits(word)) == Some(BranchOperation::TestBitAndBranch(when)) && offset_in(word, 5, 14) == by
}

/// THE BOUND MEANING OF A `cbz`, `cbnz`, `b.cond`, `tbz` OR `tbnz`: Arm's decode gives the word that family, its offset
/// is `by`, and its step is the model's.
pub open spec fn bound_either(step: spec_fn(Machine, u32) -> Stepped, word: u32, by: int) -> bool {
    ||| exists|rt: Operand, op: Operand, when: BranchWhen| #[trigger] bound_compare_with(step, word, by, rt, op, when)
    ||| exists|cond: Operand, op: Operand| #[trigger] bound_conditional_with(step, word, by, cond, op)
    ||| exists|rt: Operand, bit: Operand, op: Operand, when: BranchWhen| #[trigger] bound_test_with(step, word, by, rt, bit, op, when)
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

/// A bound `cbz` or `cbnz` goes either way: [`lemma_either_follows`] on [`lemma_compare_branch_effect`].
proof fn lemma_compare_near(step: spec_fn(Machine, u32) -> Stepped, word: u32, by: int, rt: Operand, op: Operand, when: BranchWhen)
    requires
        bound_compare_with(step, word, by, rt, op, when),
    ensures
        goes_either_near(step, word, by),
{
    let operation = BranchOperation::CompareAndBranch(when);
    let ops = seq![rt, op];
    assert forall|p: Processor<Infallible>| #[trigger] goes_either_from(p, word, ops, operation, by) by {
        lemma_compare_branch_effect(p, word, rt, op, when);
    }
    lemma_either_follows(step, word, ops, operation, by);
}

/// A bound `b.cond` goes either way: [`lemma_either_follows`] on [`lemma_conditional_branch_effect`].
proof fn lemma_conditional_near(step: spec_fn(Machine, u32) -> Stepped, word: u32, by: int, cond: Operand, op: Operand)
    requires
        bound_conditional_with(step, word, by, cond, op),
    ensures
        goes_either_near(step, word, by),
{
    let operation = BranchOperation::BranchConditionally;
    let ops = seq![cond, op];
    assert forall|p: Processor<Infallible>| #[trigger] goes_either_from(p, word, ops, operation, by) by {
        lemma_conditional_branch_effect(p, word, cond, op);
    }
    lemma_either_follows(step, word, ops, operation, by);
}

/// A bound `tbz` or `tbnz` goes either way: [`lemma_either_follows`] on [`lemma_test_branch_effect`].
proof fn lemma_test_near(step: spec_fn(Machine, u32) -> Stepped, word: u32, by: int, rt: Operand, bit: Operand, op: Operand, when: BranchWhen)
    requires
        bound_test_with(step, word, by, rt, bit, op, when),
    ensures
        goes_either_near(step, word, by),
{
    let operation = BranchOperation::TestBitAndBranch(when);
    let ops = seq![rt, bit, op];
    assert forall|p: Processor<Infallible>| #[trigger] goes_either_from(p, word, ops, operation, by) by {
        lemma_test_branch_effect(p, word, rt, bit, op, when);
    }
    lemma_either_follows(step, word, ops, operation, by);
}

/// Either meaning of a `cbz`, `cbnz`, `b.cond`, `tbz` or `tbnz`, written by hand or bound to the model, gives what the
/// blocks need.
pub proof fn lemma_either_near(step: spec_fn(Machine, u32) -> Stepped, word: u32, by: int)
    requires
        goes_either(step, word, by) || bound_either(step, word, by),
    ensures
        goes_either_near(step, word, by),
{
    if goes_either(step, word, by) {
    } else if exists|rt: Operand, op: Operand, when: BranchWhen| #[trigger] bound_compare_with(step, word, by, rt, op, when) {
        let (rt, op, when) = choose|rt: Operand, op: Operand, when: BranchWhen| #[trigger] bound_compare_with(step, word, by, rt, op, when);
        lemma_compare_near(step, word, by, rt, op, when);
    } else if exists|cond: Operand, op: Operand| #[trigger] bound_conditional_with(step, word, by, cond, op) {
        let (cond, op) = choose|cond: Operand, op: Operand| #[trigger] bound_conditional_with(step, word, by, cond, op);
        lemma_conditional_near(step, word, by, cond, op);
    } else {
        let (rt, bit, op, when) = choose|rt: Operand, bit: Operand, op: Operand, when: BranchWhen|
            #[trigger] bound_test_with(step, word, by, rt, bit, op, when);
        lemma_test_near(step, word, by, rt, bit, op, when);
    }
}

/// x0 to x30 of a machine as the model's array: the first `n` from `x`, the rest 0.
pub open spec fn registers_from(x: Seq<u64>, n: nat) -> [u64; 31]
    decreases n,
{
    if n == 0 {
        vstd::array::spec_array_fill_for_copy_type::<u64, 31>(0)
    } else {
        vstd::array::spec_array_update(registers_from(x, (n - 1) as nat), n - 1, x[n - 1])
    }
}

/// The model's processor at a machine ([`at`]): its x0 to x30, stack pointer and program counter; every other register
/// any.
pub open spec fn processor_at(m: Machine) -> Processor<Infallible> {
    Processor {
        general_purpose_registers: registers_from(m.x, 31),
        stack_pointer: m.sp,
        program_counter: m.pc,
        ..vstd::pervasive::arbitrary::<Processor<Infallible>>()
    }
}

pub proof fn lemma_registers_from(x: Seq<u64>, n: nat)
    requires
        n <= 31,
    ensures
        forall|i: int| 0 <= i < n ==> #[trigger] registers_from(x, n)@[i] == x[i],
    decreases n,
{
    broadcast use vstd::array::group_array_axioms;
    if n > 0 {
        lemma_registers_from(x, (n - 1) as nat);
        assert(registers_from(x, n)@ == registers_from(x, (n - 1) as nat)@.update(n - 1, x[n - 1]));
    }
}

/// Every machine of 31 registers has a processor of the model at it.
pub proof fn lemma_processor_at(m: Machine)
    requires
        m.x.len() == 31,
    ensures
        at(processor_at(m), m),
{
    lemma_registers_from(m.x, 31);
    assert(processor_at(m).general_purpose_registers@ =~= m.x);
}

/// A slice of one field, as the model's operand list holds an operand's fields.
pub open spec fn one_field(f: Field) -> &'static [Field] {
    vstd::array::spec_array_as_slice(&vstd::array::spec_array_fill_for_copy_type::<Field, 1>(f))
}

/// A slice of two fields, the most significant first.
pub open spec fn two_fields(f: Field, g: Field) -> &'static [Field] {
    vstd::array::spec_array_as_slice(&vstd::array::spec_array_update(vstd::array::spec_array_fill_for_copy_type::<Field, 2>(f), 1, g))
}

/// The views of [`one_field`] and [`two_fields`]: their fields.
pub proof fn lemma_fields(f: Field, g: Field)
    ensures
        one_field(f)@ == seq![f],
        two_fields(f, g)@ == seq![f, g],
{
    broadcast use vstd::array::group_array_axioms;
    let a = vstd::array::spec_array_fill_for_copy_type::<Field, 1>(f);
    assert(a@ =~= seq![f]);
    let b = vstd::array::spec_array_update(vstd::array::spec_array_fill_for_copy_type::<Field, 2>(f), 1, g);
    assert(b@ =~= seq![f, g]);
}

/// The operands of a branch's label, its register and its bit number as Arm's encoding diagrams give them: imm26 or
/// imm19 or imm14 with `:00`; Rt<4:0>; b5:b40. And B.cond's cond<3:0>.
pub open spec fn label(low: u32, width: u32) -> Operand {
    Operand::ProgramCounterOffset { fields: one_field(Field { lowest_bit: low, width: width }), scale: 2 }
}

pub open spec fn rt(width: RegisterWidth) -> Operand {
    Operand::GeneralPurposeRegister {
        number: Field { lowest_bit: 0, width: 5 },
        width: width,
        thirty_one: RegisterThirtyOne::ZeroRegister,
        access: OperandAccess::Read,
    }
}

pub open spec fn bit_number() -> Operand {
    Operand::SplitImmediate(two_fields(Field { lowest_bit: 31, width: 1 }, Field { lowest_bit: 19, width: 5 }))
}

pub open spec fn condition() -> Operand {
    Operand::Condition(Field { lowest_bit: 0, width: 4 })
}

/// ARM'S MODEL AS A STEP: from every machine, the model's step of the word from the processor at the machine.
pub open spec fn the_models_step(operands: Seq<Operand>) -> spec_fn(Machine, u32) -> Stepped {
    |m: Machine, word: u32| branch_step(processor_at(m), m, word, operands, decoded_branch(word_bits(word))->Some_0)
}

/// The model's step follows the model, for every word Arm's decode gives a branch family.
pub proof fn lemma_the_model_follows(word: u32, operands: Seq<Operand>)
    requires
        decoded_branch(word_bits(word)) is Some,
    ensures
        follows_branch(the_models_step(operands), word, operands),
{
    assert forall|m: Machine| m.x.len() == 31 implies exists|p: Processor<Infallible>| #[trigger] at(p, m)
        && the_models_step(operands)(m, word) == branch_step(p, m, word, operands, decoded_branch(word_bits(word))->Some_0) by {
        lemma_processor_at(m);
        assert(at(processor_at(m), m));
    }
}

/// `b .-4`, `cbz x0, .+8`, `cbnz w2, .+8`, `b.ne .-8`, `tbz x1, #35, .+8` and `tbnz x1, #35, .+8` (Arm ARM encodings).
pub const B_BACK: u32 = 0x17ff_ffff;
pub const CBZ_X0: u32 = 0xb400_0040;
pub const CBNZ_W2: u32 = 0x3500_0042;
pub const B_NE_BACK: u32 = 0x54ff_ffc1;
pub const TBZ_X1_35: u32 = 0xb618_0041;
pub const TBNZ_X1_35: u32 = 0xb718_0041;

/// Arm's decode of those words, and their offsets.
proof fn lemma_witness_words()
    ensures
        decoded_branch(word_bits(B_BACK)) == Some(BranchOperation::Branch),
        decoded_branch(word_bits(CBZ_X0)) == Some(BranchOperation::CompareAndBranch(BranchWhen::Zero)),
        decoded_branch(word_bits(CBNZ_W2)) == Some(BranchOperation::CompareAndBranch(BranchWhen::NonZero)),
        decoded_branch(word_bits(B_NE_BACK)) == Some(BranchOperation::BranchConditionally),
        decoded_branch(word_bits(TBZ_X1_35)) == Some(BranchOperation::TestBitAndBranch(BranchWhen::Zero)),
        decoded_branch(word_bits(TBNZ_X1_35)) == Some(BranchOperation::TestBitAndBranch(BranchWhen::NonZero)),
        offset_in(B_BACK, 0, 26) == -4,
        offset_in(CBZ_X0, 5, 19) == 8,
        offset_in(CBNZ_W2, 5, 19) == 8,
        offset_in(B_NE_BACK, 5, 19) == -8,
        offset_in(TBZ_X1_35, 5, 14) == 8,
        offset_in(TBNZ_X1_35, 5, 14) == 8,
{
    reveal(decoded_branch);
    assert(decoded_branch(word_bits(B_BACK)) == Some(BranchOperation::Branch)) by (compute_only);
    assert(decoded_branch(word_bits(CBZ_X0)) == Some(BranchOperation::CompareAndBranch(BranchWhen::Zero))) by (compute_only);
    assert(decoded_branch(word_bits(CBNZ_W2)) == Some(BranchOperation::CompareAndBranch(BranchWhen::NonZero))) by (compute_only);
    assert(decoded_branch(word_bits(B_NE_BACK)) == Some(BranchOperation::BranchConditionally)) by (compute_only);
    assert(decoded_branch(word_bits(TBZ_X1_35)) == Some(BranchOperation::TestBitAndBranch(BranchWhen::Zero))) by (compute_only);
    assert(decoded_branch(word_bits(TBNZ_X1_35)) == Some(BranchOperation::TestBitAndBranch(BranchWhen::NonZero))) by (compute_only);
    // The fields as whole numbers: with pow2's values, Field::value's terms are these.
    vstd::arithmetic::power2::lemma2_to64();
    assert(B_BACK as int / 1 % 0x400_0000 == 0x3ff_ffff);
    assert(CBZ_X0 as int / 32 % 0x8_0000 == 2);
    assert(CBNZ_W2 as int / 32 % 0x8_0000 == 2);
    assert(B_NE_BACK as int / 32 % 0x8_0000 == 0x7_fffe);
    assert(TBZ_X1_35 as int / 32 % 0x4000 == 2);
    assert(TBNZ_X1_35 as int / 32 % 0x4000 == 2);
}

/// THE MODEL MEETS THE REGISTER BRANCHES' BINDINGS: `br x23` and `blr x30` ([`lemma_br_x23_follows`],
/// [`lemma_blr_x30_follows`]).
proof fn the_model_meets_the_register_bindings()
    ensures
        follows_branch(the_models_step(seq![rn_read()]), BR_X23, seq![rn_read()]),
        follows_branch(the_models_step(seq![rn_read()]), BLR_X30, seq![rn_read()]),
{
    lemma_fixed_words_decode();
    lemma_the_model_follows(BR_X23, seq![rn_read()]);
    lemma_the_model_follows(BLR_X30, seq![rn_read()]);
}

/// THE MODEL MEETS [`bound_branch`]: `b .-4`.
proof fn the_model_meets_the_branch_binding()
    ensures
        bound_branch(the_models_step(seq![label(0, 26)]), B_BACK, -4),
{
    lemma_witness_words();
    lemma_fields(Field { lowest_bit: 0, width: 26 }, Field { lowest_bit: 0, width: 26 });
    lemma_the_model_follows(B_BACK, seq![label(0, 26)]);
    assert(is_offset(label(0, 26), 0, 26));
}

/// THE MODEL MEETS [`bound_either`]'s COMPARE BINDING: `cbz x0, .+8`.
proof fn the_model_meets_the_compare_binding()
    ensures
        bound_either(the_models_step(seq![rt(RegisterWidth::Bits64), label(5, 19)]), CBZ_X0, 8),
{
    lemma_witness_words();
    lemma_fields(Field { lowest_bit: 5, width: 19 }, Field { lowest_bit: 5, width: 19 });
    let ops = seq![rt(RegisterWidth::Bits64), label(5, 19)];
    let step = the_models_step(ops);
    lemma_the_model_follows(CBZ_X0, ops);
    assert(is_offset(label(5, 19), 5, 19) && is_rt_read(rt(RegisterWidth::Bits64)));
    assert(bound_compare_with(step, CBZ_X0, 8, rt(RegisterWidth::Bits64), label(5, 19), BranchWhen::Zero));
}

/// The same for `cbnz w2, .+8`, whose register Arm's list reads as 32 bits.
proof fn the_model_meets_the_compare_binding_not_zero()
    ensures
        bound_either(the_models_step(seq![rt(RegisterWidth::Bits32), label(5, 19)]), CBNZ_W2, 8),
{
    lemma_witness_words();
    lemma_fields(Field { lowest_bit: 5, width: 19 }, Field { lowest_bit: 5, width: 19 });
    let ops = seq![rt(RegisterWidth::Bits32), label(5, 19)];
    let step = the_models_step(ops);
    lemma_the_model_follows(CBNZ_W2, ops);
    assert(is_offset(label(5, 19), 5, 19) && is_rt_read(rt(RegisterWidth::Bits32)));
    assert(bound_compare_with(step, CBNZ_W2, 8, rt(RegisterWidth::Bits32), label(5, 19), BranchWhen::NonZero));
}

/// THE MODEL MEETS [`bound_either`]'s CONDITIONAL BINDING: `b.ne .-8`.
proof fn the_model_meets_the_conditional_binding()
    ensures
        bound_either(the_models_step(seq![condition(), label(5, 19)]), B_NE_BACK, -8),
{
    lemma_witness_words();
    lemma_fields(Field { lowest_bit: 5, width: 19 }, Field { lowest_bit: 5, width: 19 });
    let ops = seq![condition(), label(5, 19)];
    lemma_the_model_follows(B_NE_BACK, ops);
    assert(bound_conditional_with(the_models_step(ops), B_NE_BACK, -8, condition(), label(5, 19)));
}

/// THE MODEL MEETS [`bound_either`]'s TEST BINDING: `tbz x1, #35, .+8`.
proof fn the_model_meets_the_test_binding()
    ensures
        bound_either(the_models_step(seq![rt(RegisterWidth::Bits64), bit_number(), label(5, 14)]), TBZ_X1_35, 8),
{
    lemma_witness_words();
    lemma_fields(Field { lowest_bit: 5, width: 14 }, Field { lowest_bit: 5, width: 14 });
    lemma_fields(Field { lowest_bit: 31, width: 1 }, Field { lowest_bit: 19, width: 5 });
    let ops = seq![rt(RegisterWidth::Bits64), bit_number(), label(5, 14)];
    lemma_the_model_follows(TBZ_X1_35, ops);
    assert(is_offset(label(5, 14), 5, 14) && is_rt_read(rt(RegisterWidth::Bits64)) && is_bit_number(bit_number()));
    assert(bound_test_with(the_models_step(ops), TBZ_X1_35, 8, rt(RegisterWidth::Bits64), bit_number(), label(5, 14), BranchWhen::Zero));
}

/// The same for `tbnz x1, #35, .+8`.
proof fn the_model_meets_the_test_binding_not_zero()
    ensures
        bound_either(the_models_step(seq![rt(RegisterWidth::Bits64), bit_number(), label(5, 14)]), TBNZ_X1_35, 8),
{
    lemma_witness_words();
    lemma_fields(Field { lowest_bit: 5, width: 14 }, Field { lowest_bit: 5, width: 14 });
    lemma_fields(Field { lowest_bit: 31, width: 1 }, Field { lowest_bit: 19, width: 5 });
    let ops = seq![rt(RegisterWidth::Bits64), bit_number(), label(5, 14)];
    lemma_the_model_follows(TBNZ_X1_35, ops);
    assert(is_offset(label(5, 14), 5, 14) && is_rt_read(rt(RegisterWidth::Bits64)) && is_bit_number(bit_number()));
    assert(bound_test_with(the_models_step(ops), TBNZ_X1_35, 8, rt(RegisterWidth::Bits64), bit_number(), label(5, 14), BranchWhen::NonZero));
}

/// `b.ne .+8`, `cbz x0, .-8` and `tbz x1, #35, .-8`: each family in its other direction, so that a binding narrowed to
/// one direction has a witness that fails it.
pub const B_NE_FORWARD: u32 = 0x5400_0041;
pub const CBZ_X0_BACK: u32 = 0xb4ff_ffc0;
pub const TBZ_X1_35_BACK: u32 = 0xb61f_ffc1;

/// Arm's decode of those words, and their offsets.
proof fn lemma_other_direction_words()
    ensures
        decoded_branch(word_bits(B_NE_FORWARD)) == Some(BranchOperation::BranchConditionally),
        decoded_branch(word_bits(CBZ_X0_BACK)) == Some(BranchOperation::CompareAndBranch(BranchWhen::Zero)),
        decoded_branch(word_bits(TBZ_X1_35_BACK)) == Some(BranchOperation::TestBitAndBranch(BranchWhen::Zero)),
        offset_in(B_NE_FORWARD, 5, 19) == 8,
        offset_in(CBZ_X0_BACK, 5, 19) == -8,
        offset_in(TBZ_X1_35_BACK, 5, 14) == -8,
{
    reveal(decoded_branch);
    assert(decoded_branch(word_bits(B_NE_FORWARD)) == Some(BranchOperation::BranchConditionally)) by (compute_only);
    assert(decoded_branch(word_bits(CBZ_X0_BACK)) == Some(BranchOperation::CompareAndBranch(BranchWhen::Zero))) by (compute_only);
    assert(decoded_branch(word_bits(TBZ_X1_35_BACK)) == Some(BranchOperation::TestBitAndBranch(BranchWhen::Zero))) by (compute_only);
    vstd::arithmetic::power2::lemma2_to64();
    assert(B_NE_FORWARD as int / 32 % 0x8_0000 == 2);
    assert(CBZ_X0_BACK as int / 32 % 0x8_0000 == 0x7_fffe);
    assert(TBZ_X1_35_BACK as int / 32 % 0x4000 == 0x3ffe);
}

/// THE MODEL MEETS EACH BINDING IN THE OTHER DIRECTION: `b.ne .+8` forward.
proof fn the_model_meets_the_conditional_binding_forward()
    ensures
        bound_either(the_models_step(seq![condition(), label(5, 19)]), B_NE_FORWARD, 8),
{
    lemma_other_direction_words();
    lemma_fields(Field { lowest_bit: 5, width: 19 }, Field { lowest_bit: 5, width: 19 });
    let c = seq![condition(), label(5, 19)];
    lemma_the_model_follows(B_NE_FORWARD, c);
    assert(bound_conditional_with(the_models_step(c), B_NE_FORWARD, 8, condition(), label(5, 19)));
}

/// The same for `cbz x0, .-8` backward.
proof fn the_model_meets_the_compare_binding_backward()
    ensures
        bound_either(the_models_step(seq![rt(RegisterWidth::Bits64), label(5, 19)]), CBZ_X0_BACK, -8),
{
    lemma_other_direction_words();
    lemma_fields(Field { lowest_bit: 5, width: 19 }, Field { lowest_bit: 5, width: 19 });
    let z = seq![rt(RegisterWidth::Bits64), label(5, 19)];
    lemma_the_model_follows(CBZ_X0_BACK, z);
    assert(is_offset(label(5, 19), 5, 19) && is_rt_read(rt(RegisterWidth::Bits64)));
    assert(bound_compare_with(the_models_step(z), CBZ_X0_BACK, -8, rt(RegisterWidth::Bits64), label(5, 19), BranchWhen::Zero));
}

/// The same for `tbz x1, #35, .-8` backward.
proof fn the_model_meets_the_test_binding_backward()
    ensures
        bound_either(the_models_step(seq![rt(RegisterWidth::Bits64), bit_number(), label(5, 14)]), TBZ_X1_35_BACK, -8),
{
    lemma_other_direction_words();
    lemma_fields(Field { lowest_bit: 5, width: 14 }, Field { lowest_bit: 5, width: 14 });
    lemma_fields(Field { lowest_bit: 31, width: 1 }, Field { lowest_bit: 19, width: 5 });
    let b = seq![rt(RegisterWidth::Bits64), bit_number(), label(5, 14)];
    lemma_the_model_follows(TBZ_X1_35_BACK, b);
    assert(is_offset(label(5, 14), 5, 14) && is_rt_read(rt(RegisterWidth::Bits64)) && is_bit_number(bit_number()));
    assert(bound_test_with(the_models_step(b), TBZ_X1_35_BACK, -8, rt(RegisterWidth::Bits64), bit_number(), label(5, 14), BranchWhen::Zero));
}

/// THE MODEL MEETS THE DESCRIPTIONS THAT TAKE THE BINDINGS: a block of `cbz x0, .+8` and one of `b .-4`, in either way
/// of composing (compose.rs `meant`, process_compose.rs `process_meant`).
proof fn the_model_meets_the_branch_descriptions(a: Allowed)
    ensures
        meant(the_models_step(seq![rt(RegisterWidth::Bits64), label(5, 19)]), seq![CBZ_X0], a, Desc::Either { j: 0, by: 8, bb: 0, cut: 0 }),
        meant(the_models_step(seq![label(0, 26)]), seq![B_BACK], a, Desc::Branch { j: 0, by: -4, bb: 0, cut: 0 }),
        super::process_compose::process_meant(the_models_step(seq![rt(RegisterWidth::Bits64), label(5, 19)]), seq![CBZ_X0],
            super::process_compose::ProcessDesc::Either { j: 0, by: 8 }),
        super::process_compose::process_meant(the_models_step(seq![label(0, 26)]), seq![B_BACK],
            super::process_compose::ProcessDesc::Branch { j: 0, by: -4 }),
{
    the_model_meets_the_compare_binding();
    the_model_meets_the_branch_binding();
    assert(seq![CBZ_X0][0] == CBZ_X0);
    assert(seq![B_BACK][0] == B_BACK);
}

/// THE HAND-WRITTEN DISJUNCTS CAN HOLD: a step that goes on to the next word meets compose.rs `goes_either`, and one
/// that goes to its target meets meaning.rs `branches`.
proof fn the_hand_branch_meanings_can_hold() {
    let on = |m: Machine, word: u32| Stepped { after: Machine { pc: (m.pc + 4) as u64, ..m }, accesses: Seq::empty(), system_call: false };
    assert forall|m: Machine| m.x.len() == 31 implies {
        let s = #[trigger] on(m, CBZ_X0);
        &&& s.accesses.len() == 0 && !s.system_call
        &&& s.after == Machine { pc: s.after.pc, ..m }
        &&& s.after.pc == branch_to((m.pc + 8) as u64) || s.after.pc == (m.pc + 4) as u64
    } by {}
    assert(goes_either(on, CBZ_X0, 8));
    let to = |m: Machine, word: u32| Stepped {
        after: Machine { pc: branch_to((m.pc + -4) as u64), ..m },
        accesses: Seq::empty(),
        system_call: false,
    };
    assert(branches(to, B_BACK, -4));
}

} // verus!
