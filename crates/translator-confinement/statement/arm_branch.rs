//! `b` UNDER ARM'S MODEL: on a chip that has B, [`arm_step`] gives every word of B the meaning model.rs `branches_near`
//! states, the one the blocks' proofs take for a `b` ([`lemma_arm_b`]).
//!
//! THE FLOOR CALL'S `blr x30` UNDER ARM'S MODEL: on a chip that has BLR, [`arm_step`] gives `blr x30` the meaning
//! branch.rs `floor_means` states for it ([`lemma_arm_floor_blr`]); arm_step.rs proves its moves (`lemma_arm_floor_moves`).
//!
//! THE FLOOR CALL'S STORE UNDER ARM'S MODEL: on a chip that has STR (immediate, unsigned offset, 64 bits) and decides
//! its open cases, [`arm_step`] gives `str x30, [x28, #88]` the meaning `floor_means` states for it, whatever the memory
//! ([`lemma_arm_floor_store`]); so `floor_means` holds of Arm's model whole ([`lemma_arm_floor_means`]), and every piece
//! of `b`s, floor calls and exits is confined under it with no hypothesis ([`branch_call_pieces_are_confined_under_arm`]).

use super::*;
use super::meaning::*;
use super::model::*;
use super::arm_step::*;
use super::arm_rows::*;
use super::arm_access_rows::*;
use super::compose::{Desc, described, described_is_confined, meant, placed};
use super::branch::{BLR_X30, resumes_at};
use vstd::arithmetic::power2::pow2;
use wcontainers_processor_architecture_arm64::Exception;
use wcontainers_processor_architecture_arm64::branch::{BranchOperation, branch_address, decoded_branch, offset_address};
use wcontainers_processor_architecture_arm64::encoding::{Field, FixedBits};
use wcontainers_processor_architecture_arm64::operand::Operand;
use wcontainers_processor_architecture_arm64::operand::RegisterThirtyOne;
use wcontainers_processor_architecture_arm64::step::{StatedEffect, decided_choices, is_loaded_or_stored, lacks, matches_any, raised};
use wcontainers_processor_architecture_arm64::LoadStoreChoices;
use wcontainers_processor_architecture_arm64::{PagePermission, Processor};
use wcontainers_processor_architecture_arm64::load_store::{
    Alignment, LoadStoreOperation, Transfer, byte_fault, constrained, decoded_load_store, load_store_outcome,
    register_view, store_outcome, transfer_outcome, accessed_outcome, well_shaped, first_fault,
};
use wcontainers_processor_architecture_arm64::AccessDirection;
use wcontainers_processor_architecture_arm64::operand::{Indexing, RegisterWidth};
use super::branch::{STR_X30_FRAME, floor_means};
use super::access::two_to_64;
use super::access_model::unsigned_offset;
use super::met_access::lemma_operands_str_x30_frame;
use core::convert::Infallible;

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
pub proof fn lemma_arm_floor_blr(lacking: Seq<FixedBits>, decided: Decided)
    requires
        has_encoding(lacking, row_fixed(row_of_blr())),
    ensures
        forall|m: Machine| !resumes_at(m.x[30]) ==> #[trigger] arm_step(lacking, decided)(m, BLR_X30) == (Stepped {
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
    assert forall|m: Machine| !resumes_at(m.x[30]) implies #[trigger] arm_step(lacking, decided)(m, BLR_X30) == (Stepped {
        after: Machine { x: m.x.update(30, (m.pc + 4) as u64), pc: branch_to(m.x[30]), ..m },
        accesses: Seq::empty(),
        system_call: false,
    }) by {
        lemma_arm_step_is_row(lacking, decided, m, BLR_X30, k);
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
            system: None,
        };
        assert(row_effect(k, p, BLR_X30) == Some(Ok::<StatedEffect, Exception>(effect)));
        let registers = p.general_purpose_registers@.update(30, link);
        assert(registers.len() == 31);
        lemma_registers_from(registers, 31);
        let q = row_after(lacking, k, p, BLR_X30);
        assert(stepped_from(m, q, Seq::empty()).after.x =~= m.x.update(30, (m.pc + 4) as u64));
    }
}

/// `blr x30` BY VALUE under [`arm_step`] (Arm ARM, BLR: `X[30] = PC[] + 4; BranchTo(target)`): from a machine at
/// 0x40_1000 whose x30 is 0x40_2000, x30 becomes 0x40_1004 and the run goes to 0x40_2000.
proof fn arm_blr_by_value(lacking: Seq<FixedBits>, decided: Decided, m: Machine)
    requires
        m.x.len() == 31,
        m.pc == 0x40_1000,
        m.x[30] == 0x40_2000,
        has_encoding(lacking, row_fixed(row_of_blr())),
    ensures
        arm_step(lacking, decided)(m, BLR_X30).after.x[30] == 0x40_1004,
        arm_step(lacking, decided)(m, BLR_X30).after.pc == 0x40_2000,
{
    lemma_arm_floor_blr(lacking, decided);
    assert(!resumes_at(m.x[30]));
    assert(0x40_2000u64 >> 56u64 == 0u64) by (bit_vector);
    lemma_branch_address_keeps(0x40_2000);
    lemma_branch_to_is_the_models(0x40_2000);
}

/// `b` IS ARM'S MODEL'S (model.rs `branches_near`, the meaning the blocks take for a `b`): on a chip that has B, under
/// [`arm_step`] every word of B goes its signed imm26 words from itself, changing nothing else, from every machine whose
/// target lies below 2^56.
pub proof fn lemma_arm_b(lacking: Seq<FixedBits>, decided: Decided, w: u32)
    requires
        !lacks(lacking, row_fixed(row_of_b()), w),
        w & 0xfc00_0000u32 == 0x1400_0000u32,
    ensures
        branches_near(arm_step(lacking, decided), w, offset_in(w, 0, 26)),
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
    assert forall|m: Machine| m.x.len() == 31 && 0 <= m.pc + by < 0x100_0000_0000_0000 implies #[trigger] arm_step(lacking, decided)(m, w)
        == (Stepped { after: Machine { pc: (m.pc + by) as u64, ..m }, accesses: Seq::empty(), system_call: false }) by {
        lemma_arm_step_is_row(lacking, decided, m, w, k);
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
            system: None,
        };
        assert(row_effect(k, p, w) == Some(Ok::<StatedEffect, Exception>(effect)));
        let q = row_after(lacking, k, p, w);
        assert(q.general_purpose_registers@ == m.x);
        assert(stepped_from(m, q, Seq::empty()).after.x =~= m.x);
    }
}

/// `b` BY VALUE under [`arm_step`] (Arm ARM, B: `BranchTo(PC[] + SignExtend(imm26:'00', 64))`): `b .+8` (imm26 2) at
/// 0x40_1000 goes to 0x40_1008, and `b .-4` (imm26 all ones) at 0x40_1000 goes to 0x40_0ffc.
proof fn arm_b_by_value(lacking: Seq<FixedBits>, decided: Decided, m: Machine)
    requires
        m.x.len() == 31,
        m.pc == 0x40_1000,
        has_encoding(lacking, row_fixed(row_of_b())),
    ensures
        arm_step(lacking, decided)(m, 0x1400_0002).after.pc == 0x40_1008,
        arm_step(lacking, decided)(m, 0x17ff_ffff).after.pc == 0x40_0ffc,
{
    assert(0x1400_0002u32 & 0xfc00_0000u32 == 0x1400_0000u32 && 0x17ff_ffffu32 & 0xfc00_0000u32 == 0x1400_0000u32)
        by (compute_only);
    lemma_arm_b(lacking, decided, 0x1400_0002);
    lemma_arm_b(lacking, decided, 0x17ff_ffff);
    vstd::arithmetic::power2::lemma2_to64();
    assert(pow2(0) == 1 && pow2(25) == 0x200_0000 && pow2(26) == 0x400_0000);
    assert(0x1400_0002int / 1 == 0x1400_0002int && 0x1400_0002int % 0x400_0000int == 2);
    assert(0x17ff_ffffint / 1 == 0x17ff_ffffint && 0x17ff_ffffint % 0x400_0000int == 0x3ff_ffff);
    assert(Field { lowest_bit: 0, width: 26 }.value(0x1400_0002) == 2);
    assert(Field { lowest_bit: 0, width: 26 }.value(0x17ff_ffff) == 0x3ff_ffff);
    assert(offset_in(0x1400_0002, 0, 26) == 8);
    assert(offset_in(0x17ff_ffff, 0, 26) == -4);
}

/// STR (immediate, unsigned offset, 64 bits) as the model's list has it: its row, fixed bits, operands and operation.
pub open spec fn store_row_facts() -> bool {
    let a = access_of_str_immediate_unsigned_offset64();
    &&& 0 <= a < access_count()
    &&& access_fixed(a) == (FixedBits { mask: 0xffc0_0000, value: 0xf900_0000 })
    &&& access_reserved(a).len() == 0
    &&& access_operands(a) == unsigned_offset(RegisterWidth::Bits64, false, 3)
    &&& decoded_load_store(access_fixed(a)) == Some(store_operation())
}

/// What the model's decode gives STR (immediate, 64 bits): a store of 8 bytes, unaligned allowed.
pub open spec fn store_operation() -> LoadStoreOperation {
    LoadStoreOperation { transfer: Transfer::Store, bytes: 8, alignment: Alignment::Unchecked }
}

proof fn lemma_store_row()
    ensures
        store_row_facts(),
{
    let a = access_of_str_immediate_unsigned_offset64();
    assert(0 <= access_of_str_immediate_unsigned_offset64() < access_count()
        && access_fixed(access_of_str_immediate_unsigned_offset64()) == (FixedBits { mask: 0xffc0_0000, value: 0xf900_0000 })
        && access_reserved(access_of_str_immediate_unsigned_offset64()).len() == 0) by (compute_only);
    assert(access_operands(a) =~= unsigned_offset(RegisterWidth::Bits64, false, 3));
    assert(decoded_load_store(FixedBits { mask: 0xffc0_0000, value: 0xf900_0000 }) == Some(store_operation())) by {
        reveal(decoded_load_store);
        assert(decoded_load_store(FixedBits { mask: 0xffc0_0000, value: 0xf900_0000 }) == Some(store_operation())) by (compute_only);
    }
}

/// THE MODEL'S STORE OF THE FLOOR CALL KEEPS THE REGISTERS: whatever the memory and the chip's choices, its
/// `load_store_outcome` leaves the register view as it was (a store writes no register; this one has no writeback).
proof fn lemma_frame_store_view(p: Processor<Infallible>, memory: GuestMemory, choices: LoadStoreChoices)
    ensures
        load_store_outcome(p, memory, STR_X30_FRAME, unsigned_offset(RegisterWidth::Bits64, false, 3), store_operation(), choices).1
            == register_view(p),
{
    lemma_operands_str_x30_frame(p);
    assert(STR_X30_FRAME == 0xf9002f9eu32) by (compute_only);
    reveal(well_shaped);
    reveal(constrained);
    reveal(accessed_outcome);
    reveal(transfer_outcome);
    let registers = seq![(30u32, RegisterWidth::Bits64)];
    assert(registers.len() == 1 && registers[0].0 == 30);
}

/// Memory with no byte mapped.
pub open spec fn unmapped_memory() -> GuestMemory {
    |address: u64| (0u8, PagePermission::Unmapped)
}

/// In memory with no byte mapped the floor call's store faults at its first byte, writing nothing.
proof fn lemma_frame_store_faults(p: Processor<Infallible>, choices: LoadStoreChoices)
    ensures
        ({
            let effect = load_store_outcome(p, unmapped_memory(), STR_X30_FRAME, unsigned_offset(RegisterWidth::Bits64, false, 3), store_operation(), choices);
            &&& effect.0 is Err
            &&& effect.2.len() == 0
        }),
{
    lemma_operands_str_x30_frame(p);
    assert(STR_X30_FRAME == 0xf9002f9eu32) by (compute_only);
    reveal(well_shaped);
    reveal(constrained);
    reveal(accessed_outcome);
    reveal(transfer_outcome);
    reveal(store_outcome);
    let registers = seq![(30u32, RegisterWidth::Bits64)];
    assert(registers.len() == 1 && registers[0].0 == 30);
    assert forall|location: u64, n: nat| n >= 1 implies {
        let found = #[trigger] first_fault(unmapped_memory(), location, n, AccessDirection::Write);
        found is Some && found->Some_0.0 == location
    } by {
        lemma_unmapped_first_fault(location, n);
    }
    assert forall|location: u64| #[trigger] location.wrapping_sub(location) == 0 by {}
}

/// In memory with no byte mapped, a write of `n` bytes from `location` faults at its first byte.
proof fn lemma_unmapped_first_fault(location: u64, n: nat)
    requires
        n >= 1,
    ensures
        first_fault(unmapped_memory(), location, n, AccessDirection::Write) is Some,
        first_fault(unmapped_memory(), location, n, AccessDirection::Write)->Some_0.0 == location,
    decreases n,
{
    reveal(byte_fault);
    if n > 1 {
        lemma_unmapped_first_fault(location, (n - 1) as nat);
    } else {
        assert(location.wrapping_add(0u64) == location);
    }
    reveal_with_fuel(first_fault, 2);
}

/// The model's step of the floor call's store, from every processor in some memory: the chip has STR and decides it.
proof fn lemma_frame_store_steps(lacking: Seq<FixedBits>, decided: Decided, p: Processor<Infallible>)
    requires
        store_row_facts(),
        has_encoding(lacking, access_fixed(access_of_str_immediate_unsigned_offset64())),
        decided_choices(decided.0, access_fixed(access_of_str_immediate_unsigned_offset64()), 0) is Some,
    ensures
        exists|t: (Processor<Infallible>, GuestMemory, GuestMemory)| listed_step(lacking, decided, p, t.1, STR_X30_FRAME, t.0, t.2),
{
    let a = access_of_str_immediate_unsigned_offset64();
    let choices = decided_choices(decided.0, access_fixed(a), 0)->Some_0;
    let memory = unmapped_memory();
    lemma_frame_store_faults(p, choices);
    let effect = load_store_outcome(p, memory, STR_X30_FRAME, access_operands(a), store_operation(), choices);
    let q = raised(p, effect.0->Err_0);
    lemma_store_row();
    assert(STR_X30_FRAME & 0xffc0_0000u32 == 0xf900_0000u32) by (compute_only);
    lemma_first_decoded_access(STR_X30_FRAME, a);
    lemma_access(a);
    assert(!matches_any(access_reserved(a), STR_X30_FRAME));
    assert(is_loaded_or_stored(effect, p, memory, q, memory));
    assert(access_applied(decided, a, p, memory, STR_X30_FRAME, q, memory));
    let t = (q, memory, memory);
    assert(listed_step(lacking, decided, p, t.1, STR_X30_FRAME, t.0, t.2));
}

/// THE FLOOR CALL'S STORE UNDER [`arm_step`], from one machine whose x28 + 88 has no top byte: the 8 bytes at x28 + 88
/// touched (the model's store is proven to write and read no other byte), no register written, no system call, the
/// unlisted registers kept, and the run ended (a fault) or going on at the next word.
proof fn lemma_arm_floor_store_at(lacking: Seq<FixedBits>, decided: Decided, m: Machine)
    requires
        m.x.len() == 31,
        (m.x[28] + 88) % two_to_64() + 8 <= 0x100_0000_0000_0000,
        has_encoding(lacking, access_fixed(access_of_str_immediate_unsigned_offset64())),
        decided_choices(decided.0, access_fixed(access_of_str_immediate_unsigned_offset64()), 0) is Some,
    ensures
        ({
            let s = arm_step(lacking, decided)(m, STR_X30_FRAME);
            &&& s.accesses == seq![((m.x[28] + 88) % two_to_64(), 8nat)]
            &&& !s.system_call
            &&& s.after.unlisted == m.unlisted
            &&& s.after.x.len() == 31
            &&& s.after.sp == m.sp
            &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
            &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
        }),
{
    lemma_store_row();
    let a = access_of_str_immediate_unsigned_offset64();
    let w = STR_X30_FRAME;
    let p = processor_at(m);
    assert(STR_X30_FRAME & 0xffc0_0000u32 == 0xf900_0000u32) by (compute_only);
    lemma_first_decoded_access(w, a);
    lemma_access(a);
    lemma_held_access(w, a);
    lemma_processor_at(m);
    lemma_registers_from(m.x, 31);
    lemma_operands_str_x30_frame(p);
    lemma_frame_store_steps(lacking, decided, p);
    assert(!matches_any(access_reserved(a), w));
    let t = choose|t: (Processor<Infallible>, GuestMemory, GuestMemory)| listed_step(lacking, decided, p, t.1, w, t.0, t.2);
    assert(listed_step(lacking, decided, p, t.1, w, t.0, t.2));
    assert(access_applied(decided, a, p, t.1, w, t.0, t.2));
    let choices = decided_choices(decided.0, access_fixed(a), 0)->Some_0;
    lemma_frame_store_view(p, t.1, choices);
    let effect = load_store_outcome(p, t.1, w, access_operands(a), store_operation(), choices);
    let q = t.0;
    // The machine's registers after: the model's, which the store leaves as they were.
    if effect.0 is Ok {
        assert(register_view(q) == register_view(p));
        assert(q.general_purpose_registers@ == p.general_purpose_registers@);
        lemma_next_pc(m.pc);
    }
    // The bytes it touches: its footprint, the 8 bytes from x28 + 88, an address with no top byte.
    lemma_access_step(lacking, decided, p, w, a, t.1, t.0, t.2);
    super::access_model::lemma_untagged(((m.x[28] + 88) % two_to_64()) as u64);
    assert(touched(p, w) == seq![((m.x[28] + 88) % two_to_64(), 8nat)]);
    let s = stepped_from(m, q, touched(p, w));
    assert(s.after.x =~= m.x);
    assert(arm_step(lacking, decided)(m, w) == s);
}

/// THE FLOOR CALL'S STORE IS ARM'S MODEL'S (branch.rs `floor_means`'s first clause, from every machine whose x28 + 88
/// has no top byte), on a chip that has STR (immediate, unsigned offset, 64 bits) and decides its open cases, whatever
/// the memory.
pub proof fn lemma_arm_floor_store(lacking: Seq<FixedBits>, decided: Decided)
    requires
        has_encoding(lacking, access_fixed(access_of_str_immediate_unsigned_offset64())),
        decided_choices(decided.0, access_fixed(access_of_str_immediate_unsigned_offset64()), 0) is Some,
    ensures
        accesses_untagged(arm_step(lacking, decided), STR_X30_FRAME, 31, |m: Machine| (m.x[28] + 88) % two_to_64(), 8),
{
    assert forall|m: Machine| m.x.len() == 31 && (m.x[28] + 88) % two_to_64() + 8 <= 0x100_0000_0000_0000 implies {
        let s = #[trigger] arm_step(lacking, decided)(m, STR_X30_FRAME);
        &&& s.accesses == seq![((|m: Machine| (m.x[28] + 88) % two_to_64())(m), 8nat)]
        &&& !s.system_call
        &&& s.after.unlisted == m.unlisted
        &&& s.after.x.len() == 31
        &&& s.after.sp == m.sp
        &&& forall|r: int| 0 <= r < 31 && r != 31 ==> s.after.x[r] == m.x[r]
        &&& s.after.ended || s.after.pc == (m.pc + 4) as u64
    } by {
        lemma_arm_floor_store_at(lacking, decided, m);
    }
}

/// THE FLOOR CALL'S MEANING IS ARM'S MODEL'S: branch.rs `floor_means` holds of [`arm_step`], whatever the memory, on
/// every chip that has STR (immediate, unsigned offset, 64 bits) and decides its open cases, MOVZ, MOVK, BR and BLR.
pub proof fn lemma_arm_floor_means(lacking: Seq<FixedBits>, decided: Decided)
    requires
        has_encoding(lacking, access_fixed(access_of_str_immediate_unsigned_offset64())),
        decided_choices(decided.0, access_fixed(access_of_str_immediate_unsigned_offset64()), 0) is Some,
        has_exit_words(lacking),
        has_encoding(lacking, row_fixed(row_of_blr())),
    ensures
        floor_means(arm_step(lacking, decided)),
{
    lemma_arm_floor_store(lacking, decided);
    lemma_arm_floor_moves(lacking, decided);
    lemma_arm_floor_blr(lacking, decided);
}

/// Arm's decode gives every word of B's encoding B (C6.2.26: 000101<31:26>).
pub proof fn lemma_b_word_decodes(w: u32)
    requires
        w & 0xfc00_0000u32 == 0x1400_0000u32,
    ensures
        decoded_branch(word_bits(w)) == Some(BranchOperation::Branch),
{
    reveal(decoded_branch);
    assert(u32::MAX >> 29u32 == 7u32 && u32::MAX >> 27u32 == 31u32 && u32::MAX >> 31u32 == 1u32) by (compute_only);
    assert((0xffff_ffffu32 >> 26u32) & 7u32 == 7u32 && (0xffff_ffffu32 >> 24u32) & 31u32 == 31u32
        && (0xffff_ffffu32 >> 26u32) & 31u32 == 31u32 && (0xffff_ffffu32 >> 31u32) & 1u32 == 1u32) by (bit_vector);
    assert((w >> 26u32) & 7u32 == 5u32 && (w >> 24u32) & 31u32 != 16u32 && (w >> 26u32) & 31u32 == 5u32 && (w >> 31u32) & 1u32 == 0u32)
        by (bit_vector)
        requires
            w & 0xfc00_0000u32 == 0x1400_0000u32;
    let f = word_bits(w);
    assert(f.holds(28, 26, 0b101));
    assert(!f.holds(28, 24, 0b1_0000));
    assert(f.holds(30, 26, 0b0_0101));
    assert(f.holds(31, 31, 0));
}

/// `b` IS BOUND UNDER ARM'S MODEL (model.rs `bound_branch`, the meaning compose.rs's blocks take for a `b`): on a chip
/// that has B, every word of B is B by Arm's decode, its offset is its imm26 words, and from every machine
/// [`arm_step`] takes the model's branch step.
pub proof fn lemma_arm_b_bound(lacking: Seq<FixedBits>, decided: Decided, w: u32)
    requires
        !lacks(lacking, row_fixed(row_of_b()), w),
        w & 0xfc00_0000u32 == 0x1400_0000u32,
    ensures
        bound_branch(arm_step(lacking, decided), w, offset_in(w, 0, 26)),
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
    lemma_b_word_decodes(w);
    let step = arm_step(lacking, decided);
    assert forall|m: Machine| m.x.len() == 31 implies exists|p: Processor<Infallible>|
        #[trigger] at(p, m) && step(m, w) == branch_step(p, m, w, seq![op], decoded_branch(word_bits(w))->Some_0) by {
        lemma_arm_step_is_row(lacking, decided, m, w, k);
        let p = processor_at(m);
        lemma_registers_view(m.x);
        lemma_label_branch_effect(p, w, op);
        let target = branch_address(offset_address(p.program_counter, (offset_in(w, 0, 26) % (pow2(64) as int)) as u64));
        let effect = StatedEffect { write: None, flags: None, target: Some(target), opens_exclusive_monitor: false, vector: None, status: None, system: None };
        assert(row_effect(k, p, w) == Some(Ok::<StatedEffect, Exception>(effect)));
        let q = row_after(lacking, k, p, w);
        assert(q.general_purpose_registers@ == m.x);
        assert(stepped_from(m, q, Seq::empty()).after.x =~= m.x);
        assert(at(p, m));
        assert(step(m, w) == branch_step(p, m, w, seq![op], BranchOperation::Branch));
    }
    assert(follows_branch(step, w, seq![op]));
}

/// The blocks a piece confined under Arm's model with no hypothesis is made of: a `b` whose word is B with the
/// block's offset, a floor call, or an exit.
pub open spec fn is_bound_branch_call_or_exit(instructions: Seq<u32>, d: Desc) -> bool {
    match d {
        Desc::Branch { j, by, .. } => instructions[j] & 0xfc00_0000u32 == 0x1400_0000u32 && offset_in(instructions[j], 0, 26) == by,
        Desc::Call { .. } => true,
        Desc::Exit { .. } => true,
        _ => false,
    }
}

/// THE CENSUS'S BLOCKS ARE BOUND, as tests/compose.rs `census_confined_with_no_hypothesis` checks them: a `b` (C6.2.26:
/// 000101 imm26) whose block's offset is its imm26 sign extended, times 4 (`census_b`), every floor call and every exit.
pub proof fn lemma_census_blocks_are_bound(instructions: Seq<u32>, d: Desc)
    requires
        match d {
            Desc::Branch { j, by, .. } => {
                let imm = (instructions[j] & 0x03ff_ffffu32) as int;
                &&& instructions[j] & 0xfc00_0000u32 == 0x1400_0000u32
                &&& by == (if imm >= 0x200_0000 { imm - 0x400_0000 } else { imm }) * 4
            },
            Desc::Call { .. } => true,
            Desc::Exit { .. } => true,
            _ => false,
        },
    ensures
        is_bound_branch_call_or_exit(instructions, d),
{
    match d {
        Desc::Branch { j, .. } => {
            let w = instructions[j];
            vstd::bits::lemma_low_bits_mask_values();
            assert(((w as u64) >> 0u64) & 0x3ff_ffffu64 == (w & 0x03ff_ffffu32) as u64) by (bit_vector);
            super::access_model::lemma_field(w, 0, 26, 0x3ff_ffff, (w & 0x03ff_ffffu32) as u64);
            assert(pow2(25) == 0x200_0000 && pow2(26) == 0x400_0000) by {
                vstd::arithmetic::power2::lemma2_to64();
            }
        },
        _ => {},
    }
}

/// A PIECE OF BRANCHES, FLOOR CALLS AND EXITS IS CONFINED UNDER ARM'S MODEL, WITH NO HYPOTHESIS ON WHAT ITS WORDS DO:
/// every described piece whose blocks are `b`s, floor calls and exits, on every chip that has B, STR (immediate,
/// unsigned offset, 64 bits) and decides it, MOVZ, MOVK, BR and BLR, whatever the memory.
pub proof fn branch_call_pieces_are_confined_under_arm(lacking: Seq<FixedBits>, decided: Decided, instructions: Seq<u32>, a: Allowed, descs: Seq<Desc>)
    requires
        placed(a, instructions),
        described(instructions, a, descs),
        forall|i: int| 0 <= i < descs.len() ==> is_bound_branch_call_or_exit(instructions, #[trigger] descs[i]),
        has_encoding(lacking, row_fixed(row_of_b())),
        has_encoding(lacking, access_fixed(access_of_str_immediate_unsigned_offset64())),
        decided_choices(decided.0, access_fixed(access_of_str_immediate_unsigned_offset64()), 0) is Some,
        has_exit_words(lacking),
        has_encoding(lacking, row_fixed(row_of_blr())),
    ensures
        is_confined(arm_step(lacking, decided), instructions, a),
{
    let step = arm_step(lacking, decided);
    lemma_arm_floor_means(lacking, decided);
    lemma_arm_exit_means(lacking, decided);
    assert forall|i: int| 0 <= i < descs.len() implies meant(step, instructions, a, #[trigger] descs[i]) by {
        match descs[i] {
            Desc::Branch { j, by, .. } => lemma_arm_b_bound(lacking, decided, instructions[j]),
            Desc::Call { .. } => {},
            Desc::Exit { .. } => {},
            // No other block is a piece's here.
            _ => assert(!is_bound_branch_call_or_exit(instructions, descs[i])),
        }
    }
    described_is_confined(step, instructions, a, descs);
}

} // verus!
