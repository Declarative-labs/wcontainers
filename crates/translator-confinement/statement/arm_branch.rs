//! THE FLOOR CALL'S `blr x30` UNDER ARM'S MODEL: on a chip that has BLR, [`arm_step`] gives `blr x30` the meaning
//! branch.rs `floor_means` states for it ([`lemma_arm_floor_blr`]); with arm_step.rs's moves (`lemma_arm_floor_moves`),
//! every clause of `floor_means` but the store of x30 to the frame holds under Arm's model.
//!
//! What the `b` and the store still wait on: B, B.cond, CBZ, CBNZ, TBZ and TBNZ hold their label in a slice, which the
//! model's list writes with its `slice_of`, private to the model's crate, so a row of them cannot be shown the model's
//! own from here; the store is a load or store row, stepped by the model's `load_store_outcome`.

use super::*;
use super::meaning::*;
use super::model::*;
use super::arm_step::*;
use super::arm_rows::*;
use super::branch::{BLR_X30, resumes_at};
use vstd::arithmetic::power2::pow2;
use wcontainers_processor_architecture_arm64::Exception;
use wcontainers_processor_architecture_arm64::branch::{BranchOperation, branch_address, decoded_branch, offset_address};
use wcontainers_processor_architecture_arm64::encoding::FixedBits;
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

} // verus!
