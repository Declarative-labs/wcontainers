//! `b` UNDER ARM'S MODEL: on a chip that has B, [`arm_step`] gives every word of B the meaning model.rs `branches_near`
//! states, the one the blocks' proofs take for a `b` ([`lemma_arm_b`]).
//!
//! THE FLOOR CALL'S `blr x30` UNDER ARM'S MODEL: on a chip that has BLR, [`arm_step`] gives `blr x30` the meaning
//! branch.rs `floor_means` states for it ([`lemma_arm_floor_blr`]); with arm_step.rs's moves (`lemma_arm_floor_moves`),
//! every clause of `floor_means` but the store of x30 to the frame holds under Arm's model.
//!
//! What the store still waits on: it is a load or store, which [`arm_step`] leaves unstated (it steps with no load or
//! store decided and no memory); the model's `load_store_outcome` states it once the step takes the chip's choices and
//! the memory.

use super::*;
use super::meaning::*;
use super::model::*;
use super::arm_step::*;
use super::arm_rows::*;
use super::branch::{BLR_X30, resumes_at};
use vstd::arithmetic::power2::pow2;
use wcontainers_processor_architecture_arm64::Exception;
use wcontainers_processor_architecture_arm64::branch::{BranchOperation, branch_address, decoded_branch, offset_address};
use wcontainers_processor_architecture_arm64::encoding::{Field, FixedBits};
use wcontainers_processor_architecture_arm64::operand::Operand;
use wcontainers_processor_architecture_arm64::operand::RegisterThirtyOne;
use wcontainers_processor_architecture_arm64::step::{StatedEffect, lacks};

verus! {

/// The next word's address as the model adds 4 (`offset_address`), modulo 2^64.
pub proof fn lemma_offset_next(pc: u64)
    ensures
        offset_address(pc, 4) == (pc + 4) as u64,
{
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    if pc + 4 < 0x1_0000_0000_0000_0000 {
        lemma_next(pc);
    } else {
        let m = 0x1_0000_0000_0000_0000int;
        assert(pow2(64) as int == m);
        vstd::arithmetic::div_mod::lemma_mod_add_multiples_vanish(pc + 4 - m, m);
        vstd::arithmetic::div_mod::lemma_small_mod((pc + 4 - m) as nat, m as nat);
        assert(((pc + 4) as u64) == ((pc - 0xffff_ffff_ffff_fffcu64) as u64)) by (bit_vector)
            requires
                pc > 0xffff_ffff_ffff_fffbu64;
    }
}

/// THE FLOOR CALL'S `blr x30` IS ARM'S MODEL'S (branch.rs `floor_means`'s last clause): on a chip that has BLR, under
/// [`arm_step`] x30 takes the next word's address and the run goes to x30's value through BranchAddr, from every
/// machine.
pub proof fn lemma_arm_floor_blr(lacking: Seq<FixedBits>)
    requires
        !lacks(lacking, row_fixed(row_of_blr())),
    ensures
        forall|m: Machine| !resumes_at(m.x[30]) ==> #[trigger] arm_step(lacking)(m, BLR_X30) == (Stepped {
            after: Machine { x: m.x.update(30, (m.pc + 4) as u64), pc: branch_to(m.x[30]), ..m },
            accesses: Seq::empty(),
            system_call: false,
        }),
{
    let k = row_of_blr();
    assert(row_fixed(k) == (FixedBits { mask: 0xffff_fc1f, value: 0xd63f_0000 }) && row_reserved(k).len() == 0
        && row_operands(k) =~= seq![rn_read()] && row_is_branch(k) && 0 <= k < row_count());
    assert(decoded_branch(row_fixed(k)) == Some(BranchOperation::BranchWithLinkToRegister)) by {
        reveal(decoded_branch);
        assert(decoded_branch(FixedBits { mask: 0xffff_fc1f, value: 0xd63f_0000 }) == Some(BranchOperation::BranchWithLinkToRegister))
            by (compute_only);
    }
    assert(BLR_X30 & 0xffff_fc1fu32 == 0xd63f_0000u32) by (compute_only);
    assert((BLR_X30 >> 5u32) & 31 == 30) by (compute_only);
    lemma_rn_of(BLR_X30, 30);
    assert forall|m: Machine| !resumes_at(m.x[30]) implies #[trigger] arm_step(lacking)(m, BLR_X30) == (Stepped {
        after: Machine { x: m.x.update(30, (m.pc + 4) as u64), pc: branch_to(m.x[30]), ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        lemma_arm_step_is_row(lacking, m, BLR_X30, k);
        lemma_row(k);
        let p = processor_at(m);
        lemma_registers_from(m.x, 31);
        lemma_register_branch_effect(p, BLR_X30, 30);
        lemma_branch_to_is_the_models(m.x[30]);
        lemma_offset_next(m.pc);
        let link = offset_address(p.program_counter, 4);
        let effect = StatedEffect {
            write: Some((30u32, link, RegisterThirtyOne::ZeroRegister)),
            flags: None,
            target: Some(branch_address(m.x[30])),
            opens_exclusive_monitor: false,
            vector: None,
            status: None,
        };
        assert(row_effect(k, p, BLR_X30) == Some(Ok::<StatedEffect, Exception>(effect)));
        let registers = p.general_purpose_registers@.update(30, link);
        assert(registers.len() == 31);
        lemma_registers_from(registers, 31);
        let q = row_after(lacking, k, p, BLR_X30);
        assert(stepped_from(m, q).after.x =~= m.x.update(30, (m.pc + 4) as u64));
    }
}

/// `blr x30` BY VALUE under [`arm_step`] (Arm ARM, BLR: `X[30] = PC[] + 4; BranchTo(target)`): from a machine at
/// 0x40_1000 whose x30 is 0x40_2000, x30 becomes 0x40_1004 and the run goes to 0x40_2000.
proof fn arm_blr_by_value(lacking: Seq<FixedBits>, m: Machine)
    requires
        m.x.len() == 31,
        m.pc == 0x40_1000,
        m.x[30] == 0x40_2000,
        !lacks(lacking, row_fixed(row_of_blr())),
    ensures
        arm_step(lacking)(m, BLR_X30).after.x[30] == 0x40_1004,
        arm_step(lacking)(m, BLR_X30).after.pc == 0x40_2000,
{
    lemma_arm_floor_blr(lacking);
    assert(!resumes_at(m.x[30]));
    assert(0x40_2000u64 >> 56u64 == 0u64) by (bit_vector);
    lemma_branch_address_keeps(0x40_2000);
    lemma_branch_to_is_the_models(0x40_2000);
}

/// `b` IS ARM'S MODEL'S (model.rs `branches_near`, the meaning the blocks take for a `b`): on a chip that has B, under
/// [`arm_step`] every word of B goes its signed imm26 words from itself, changing nothing else, from every machine whose
/// target lies below 2^56.
pub proof fn lemma_arm_b(lacking: Seq<FixedBits>, w: u32)
    requires
        !lacks(lacking, row_fixed(row_of_b())),
        w & 0xfc00_0000u32 == 0x1400_0000u32,
    ensures
        branches_near(arm_step(lacking), w, offset_in(w, 0, 26)),
{
    let k = row_of_b();
    let f = Field { lowest_bit: 0, width: 26 };
    let op = Operand::ProgramCounterOffset { fields: one_field(f), scale: 2 };
    assert(row_fixed(k) == (FixedBits { mask: 0xfc00_0000, value: 0x1400_0000 }) && row_reserved(k).len() == 0
        && row_operands(k) =~= seq![op] && row_is_branch(k) && 0 <= k < row_count());
    lemma_fields(f, f);
    assert(is_offset(op, 0, 26));
    assert(decoded_branch(row_fixed(k)) == Some(BranchOperation::Branch)) by {
        reveal(decoded_branch);
        assert(decoded_branch(FixedBits { mask: 0xfc00_0000, value: 0x1400_0000 }) == Some(BranchOperation::Branch))
            by (compute_only);
    }
    let by = offset_in(w, 0, 26);
    assert forall|m: Machine| m.x.len() == 31 && 0 <= m.pc + by < 0x100_0000_0000_0000 implies #[trigger] arm_step(lacking)(m, w)
        == (Stepped { after: Machine { pc: (m.pc + by) as u64, ..m }, accesses: Seq::empty(), system_call: false }) by {
        lemma_arm_step_is_row(lacking, m, w, k);
        let p = processor_at(m);
        lemma_registers_view(m.x);
        lemma_label_branch_effect(p, w, op);
        lemma_target(m.pc, by);
        let t = (m.pc + by) as u64;
        assert(t < 0x100_0000_0000_0000u64 ==> t >> 56u64 == 0) by (bit_vector);
        lemma_branch_address_keeps(t);
        let effect = StatedEffect {
            write: None,
            flags: None,
            target: Some(branch_address(offset_address(p.program_counter, (by % (pow2(64) as int)) as u64))),
            opens_exclusive_monitor: false,
            vector: None,
            status: None,
        };
        assert(row_effect(k, p, w) == Some(Ok::<StatedEffect, Exception>(effect)));
        let q = row_after(lacking, k, p, w);
        assert(q.general_purpose_registers@ == m.x);
        assert(stepped_from(m, q).after.x =~= m.x);
    }
}

/// `b` BY VALUE under [`arm_step`] (Arm ARM, B: `BranchTo(PC[] + SignExtend(imm26:'00', 64))`): `b .+8` (imm26 2) at
/// 0x40_1000 goes to 0x40_1008, and `b .-4` (imm26 all ones) at 0x40_1000 goes to 0x40_0ffc.
proof fn arm_b_by_value(lacking: Seq<FixedBits>, m: Machine)
    requires
        m.x.len() == 31,
        m.pc == 0x40_1000,
        !lacks(lacking, row_fixed(row_of_b())),
    ensures
        arm_step(lacking)(m, 0x1400_0002).after.pc == 0x40_1008,
        arm_step(lacking)(m, 0x17ff_ffff).after.pc == 0x40_0ffc,
{
    assert(0x1400_0002u32 & 0xfc00_0000u32 == 0x1400_0000u32 && 0x17ff_ffffu32 & 0xfc00_0000u32 == 0x1400_0000u32)
        by (compute_only);
    lemma_arm_b(lacking, 0x1400_0002);
    lemma_arm_b(lacking, 0x17ff_ffff);
    vstd::arithmetic::power2::lemma2_to64();
    assert(pow2(0) == 1 && pow2(25) == 0x200_0000 && pow2(26) == 0x400_0000);
    assert(0x1400_0002int / 1 == 0x1400_0002int && 0x1400_0002int % 0x400_0000int == 2);
    assert(0x17ff_ffffint / 1 == 0x17ff_ffffint && 0x17ff_ffffint % 0x400_0000int == 0x3ff_ffff);
    assert(Field { lowest_bit: 0, width: 26 }.value(0x1400_0002) == 2);
    assert(Field { lowest_bit: 0, width: 26 }.value(0x17ff_ffff) == 0x3ff_ffff);
    assert(offset_in(0x1400_0002, 0, 26) == 8);
    assert(offset_in(0x17ff_ffff, 0, 26) == -4);
}

} // verus!
