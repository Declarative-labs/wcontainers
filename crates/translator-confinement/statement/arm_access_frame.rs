//! WHERE THE MODEL'S LOADS AND STORES REACH, PROVEN FROM THE MODEL. For every load, store, prefetch and atomic the model's own
//! `load_store_outcome` (the transcription of Arm's pseudocode) writes no byte outside its [`footprint`], and what it
//! does (its outcome, the registers after it and the bytes it writes) is the same in every two memories that hold the
//! same bytes and permissions in its footprint: it reads no other byte ([`lemma_outcome_frame`]). The footprint is the
//! bytes from the location the model's `accessed_outcome` takes (the address with its top byte left out, as TBI
//! does), as many as the access moves.
//!
//! arm_step.rs reads the bytes a load and store row touches from [`footprint`] only where the model's own step is
//! proven to stay in them (arm_step.rs `stays_in`, `model_touched`): a model that reached another byte would make the
//! step touch all memory.

use super::*;
use super::access::two_to_64;
use super::access_model::{address_of, lemma_stored_length};
use core::convert::Infallible;
use wcontainers_processor_architecture::{Assignment, apply, apply_all};
use wcontainers_processor_architecture_arm64::{AccessDirection, Exception, FaultAddressTag, PagePermission, Processor};
use wcontainers_processor_architecture_arm64::LoadStoreChoices;
use wcontainers_processor_architecture_arm64::branch::branch_address;
use wcontainers_processor_architecture_arm64::load_store::{
    Constrained, LoadStoreOperation, RegisterView, Transfer, accessed_outcome, atomic_outcome, constrained, data_count, first_fault,
    load_outcome, load_store_outcome, memory_bytes, operands_addressed, register_view, store_outcome, stored_bytes,
    transfer_outcome, well_shaped,
};
use wcontainers_processor_architecture_arm64::operand::{Indexing, Operand, RegisterWidth};

verus! {

/// The model's memory: each address's byte and permission.
pub type FrameMemory = spec_fn(u64) -> (u8, PagePermission);

/// The address is one of the `bytes` bytes from `first`, counting on from address zero past the last, as the model's
/// `memory_bytes` and `apply` count.
pub open spec fn in_range(first: int, bytes: nat, address: u64) -> bool {
    (address as int - first) % two_to_64() < bytes
}

/// THE RANGES COUNT AS THE MODEL'S `memory_bytes` AND `apply` COUNT: the 8 bytes from 0x1000 are 0x1000 to 0x1007,
/// and the 8 bytes from 2^64 - 4 run on from address zero up to 3.
pub proof fn lemma_in_range_examples()
    ensures
        in_range(0x1000, 8, 0x1000u64),
        in_range(0x1000, 8, 0x1007u64),
        !in_range(0x1000, 8, 0x1008u64),
        !in_range(0x1000, 8, 0xfffu64),
        in_range(0xffff_ffff_ffff_fffc, 8, 0u64),
        in_range(0xffff_ffff_ffff_fffc, 8, 3u64),
        !in_range(0xffff_ffff_ffff_fffc, 8, 4u64),
        in_ranges(seq![(0x1000int, 8nat)], 0x1007u64),
        !in_ranges(seq![(0x1000int, 8nat)], 0x1008u64),
        in_ranges(seq![(0x1000int, 8nat), (0x2000int, 8nat)], 0x1000u64),
        !in_ranges(Seq::<(int, nat)>::empty(), 0x1000u64),
{
    reveal_with_fuel(in_ranges, 3);
    let one = seq![(0x1000int, 8nat)];
    let two = seq![(0x1000int, 8nat), (0x2000int, 8nat)];
    assert(one.drop_last() =~= Seq::<(int, nat)>::empty());
    assert(two.drop_last() =~= one);
    assert(in_range(0x1000, 8, 0x1000u64) && in_range(0x1000, 8, 0x1007u64) && !in_range(0x1000, 8, 0x1008u64)
        && !in_range(0x1000, 8, 0xfffu64)) by (compute_only);
    assert(in_range(0xffff_ffff_ffff_fffc, 8, 0u64) && in_range(0xffff_ffff_ffff_fffc, 8, 3u64)
        && !in_range(0xffff_ffff_ffff_fffc, 8, 4u64)) by (compute_only);
}

/// The address is in one of the ranges (first byte, length).
pub open spec fn in_ranges(ranges: Seq<(int, nat)>, address: u64) -> bool
    decreases ranges.len(),
{
    ranges.len() > 0 && (in_range(ranges.last().0, ranges.last().1, address) || in_ranges(ranges.drop_last(), address))
}

/// Two memories hold the same byte and permission at every address of the ranges.
pub open spec fn same_on(ranges: Seq<(int, nat)>, one: FrameMemory, other: FrameMemory) -> bool {
    forall|address: u64| #[trigger] in_ranges(ranges, address) ==> one(address) == other(address)
}

/// The memory after holds the byte and permission the memory before held at every address outside the ranges.
pub open spec fn kept_outside(ranges: Seq<(int, nat)>, before: FrameMemory, after: FrameMemory) -> bool {
    forall|address: u64| !(#[trigger] in_ranges(ranges, address)) ==> after(address) == before(address)
}

/// The memory with the byte and permission at one address replaced.
pub open spec fn changed_at(memory: FrameMemory, address: u64, value: (u8, PagePermission)) -> FrameMemory {
    |a: u64| if a == address { value } else { memory(a) }
}

/// [`same_on`] AND [`kept_outside`] COUNT EVERY BYTE AND PERMISSION OF THE RANGES, AND ONLY THOSE: a memory and the same
/// memory with one byte changed (its byte, its permission or both) hold the same in the ranges exactly where that byte
/// is outside them, and the change is kept outside them exactly where it is inside.
pub proof fn lemma_one_byte_changed(ranges: Seq<(int, nat)>, memory: FrameMemory, address: u64, value: (u8, PagePermission))
    requires
        memory(address) != value,
    ensures
        same_on(ranges, memory, changed_at(memory, address, value)) == !in_ranges(ranges, address),
        kept_outside(ranges, memory, changed_at(memory, address, value)) == in_ranges(ranges, address),
{
    assert(changed_at(memory, address, value)(address) != memory(address));
}

/// THE BYTES A LOAD OR STORE REACHES, from the model's addressing: from the location its address names (the address
/// with its top byte left out, as the model's `accessed_outcome` takes it), the operation's bytes times the registers
/// it moves; none where the model reads no operands from the word.
pub open spec fn footprint(p: Processor<Infallible>, w: u32, operands: Seq<Operand>, op: LoadStoreOperation) -> Seq<(int, nat)> {
    match operands_addressed(p, w, operands, op.bytes) {
        Some((registers, _, base, offset)) => seq![(
            branch_address(address_of(p, base, offset) as u64) as int,
            (op.bytes * data_count(op.transfer, registers.len())) as nat,
        )],
        None => Seq::empty(),
    }
}

/// The transfers [`lemma_outcome_frame`] covers: loads, stores, prefetches and atomics.
pub open spec fn is_framed_transfer(transfer: Transfer) -> bool {
    transfer is Load || transfer == Transfer::Store || transfer == Transfer::Prefetch || transfer is Atomic
}

/// The `o`-th byte from a location is in the range of `total` bytes from it.
pub proof fn lemma_in_own_range(location: u64, o: int, total: nat)
    requires
        0 <= o < total,
        o < two_to_64(),
    ensures
        in_range(location as int, total, location.wrapping_add(o as u64)),
{
    let m = two_to_64();
    let s = location.wrapping_add(o as u64);
    if location as int + o < m {
        assert(s as int == location + o);
        vstd::arithmetic::div_mod::lemma_small_mod(o as nat, m as nat);
        assert(s as int - location == o);
    } else {
        assert(s as int == location + o - m);
        vstd::arithmetic::div_mod::lemma_mod_add_multiples_vanish(o - m, m);
        vstd::arithmetic::div_mod::lemma_small_mod(o as nat, m as nat);
        assert(s as int - location == o - m);
    }
}

/// Going back from the `o`-th byte to the location gives `o`.
pub proof fn lemma_wrapping_back(location: u64, o: int)
    requires
        0 <= o < two_to_64(),
    ensures
        location.wrapping_add(o as u64).wrapping_sub(location) == o,
{
}

/// A value assignment of at most `total` bytes from a location leaves every address outside its range as it was.
pub proof fn lemma_apply_outside(memory: FrameMemory, location: u64, bytes: Seq<u8>, total: nat, address: u64)
    requires
        bytes.len() <= total,
        !in_range(location as int, total, address),
    ensures
        apply(memory, Assignment::ValueAssignment { start: location, bytes })(address) == memory(address),
{
    let m = two_to_64();
    let d = address as int - location as int;
    if location <= address {
        vstd::arithmetic::div_mod::lemma_small_mod(d as nat, m as nat);
    } else {
        vstd::arithmetic::div_mod::lemma_mod_add_multiples_vanish(d, m);
        vstd::arithmetic::div_mod::lemma_small_mod((m + d) as nat, m as nat);
    }
}

/// Changes applied to two memories leave the same byte and permission wherever the memories held the same.
pub proof fn lemma_apply_all_same(one: FrameMemory, other: FrameMemory, changes: Seq<Assignment<PagePermission>>, address: u64)
    requires
        one(address) == other(address),
    ensures
        apply_all(one, changes)(address) == apply_all(other, changes)(address),
    decreases changes.len(),
{
    if changes.len() > 0 {
        lemma_apply_all_same(one, other, changes.drop_last(), address);
    }
}

/// The first byte that faults is the same in two memories that hold the same at every byte of the access.
pub proof fn lemma_first_fault_same(one: FrameMemory, other: FrameMemory, start: u64, length: nat, access: AccessDirection)
    requires
        forall|o: int| 0 <= o < length ==> #[trigger] one(start.wrapping_add(o as u64)) == other(start.wrapping_add(o as u64)),
    ensures
        first_fault(one, start, length, access) == first_fault(other, start, length, access),
    decreases length,
{
    if length > 0 {
        lemma_first_fault_same(one, other, start, (length - 1) as nat, access);
        let o = (length - 1) as int;
        assert(one(start.wrapping_add(o as u64)) == other(start.wrapping_add(o as u64)));
    }
}

/// The byte that faults is one of the access's: `o` bytes from its start, `o` below its length.
pub proof fn lemma_first_fault_at(memory: FrameMemory, start: u64, length: nat, access: AccessDirection)
    requires
        length <= two_to_64(),
    ensures
        first_fault(memory, start, length, access) matches Some(found) ==> found.0.wrapping_sub(start) < length,
    decreases length,
{
    if length > 0 {
        lemma_first_fault_at(memory, start, (length - 1) as nat, access);
        lemma_wrapping_back(start, length - 1);
    }
}

/// THE TRANSFER STAYS IN ITS BYTES: a load, store, prefetch or atomic of `total` bytes from the location writes no byte outside
/// them, raises no SVC, and does the same in two memories that hold the same in them.
pub proof fn lemma_transfer_frame(
    view: RegisterView,
    one: FrameMemory,
    other: FrameMemory,
    registers: Seq<(u32, RegisterWidth)>,
    vector: bool,
    op: LoadStoreOperation,
    choices: LoadStoreChoices,
    reversed: bool,
    address: u64,
    location: u64,
    tag: FaultAddressTag,
    total: nat,
)
    requires
        is_framed_transfer(op.transfer),
        total == op.bytes * data_count(op.transfer, registers.len()),
        total < two_to_64(),
    ensures
        ({
            let r = seq![(location as int, total)];
            let e1 = transfer_outcome(view, one, registers, vector, op, choices, reversed, address, location, tag, total);
            let e2 = transfer_outcome(view, other, registers, vector, op, choices, reversed, address, location, tag, total);
            &&& kept_outside(r, one, apply_all(one, e1.2))
            &&& !(e1.0 matches Err(Exception::SupervisorCall { .. }))
            &&& same_on(r, one, other) ==> e1 == e2
        }),
{
    reveal(transfer_outcome);
    let r = seq![(location as int, total)];
    assert forall|o: int| 0 <= o < total implies #[trigger] in_ranges(r, location.wrapping_add(o as u64)) by {
        lemma_in_own_range(location, o, total);
        assert(in_range(r.last().0, r.last().1, location.wrapping_add(o as u64)));
    }
    if same_on(r, one, other) {
        assert forall|o: int| 0 <= o < total implies #[trigger] one(location.wrapping_add(o as u64)) == other(location.wrapping_add(o as u64)) by {
            assert(in_ranges(r, location.wrapping_add(o as u64)));
        }
        lemma_first_fault_same(one, other, location, total, AccessDirection::Read);
        lemma_first_fault_same(one, other, location, total, AccessDirection::Write);
        assert(memory_bytes(one, location, total) =~= memory_bytes(other, location, total));
    }
    let e1 = transfer_outcome(view, one, registers, vector, op, choices, reversed, address, location, tag, total);
    match op.transfer {
        Transfer::Load(_) => {
            reveal(load_outcome);
            assert(e1.2 == Seq::<Assignment<PagePermission>>::empty());
        },
        Transfer::Store => {
            reveal(store_outcome);
            let data = stored_bytes(view, registers, vector, op.bytes as nat);
            lemma_stored_length(view, registers, vector, op.bytes as nat);
            vstd::arithmetic::mul::lemma_mul_is_commutative(registers.len() as int, op.bytes as int);
            assert(data.len() == total);
            lemma_first_fault_at(one, location, total, AccessDirection::Write);
            assert forall|address: u64| !(#[trigger] in_ranges(r, address)) implies apply_all(one, e1.2)(address) == one(address) by {
                assert(!in_range(r.last().0, r.last().1, address));
                if e1.2.len() == 1 {
                    reveal_with_fuel(apply_all, 2);
                    let bytes = e1.2[0]->ValueAssignment_bytes;
                    assert(e1.2[0] == Assignment::<PagePermission>::ValueAssignment { start: location, bytes });
                    lemma_apply_outside(one, location, bytes, total, address);
                    assert(apply_all(one, e1.2) == apply(apply_all(one, e1.2.drop_last()), e1.2[0]));
                    assert(e1.2.drop_last() =~= Seq::<Assignment<PagePermission>>::empty());
                }
            }
        },
        Transfer::Atomic(_) => {
            reveal(atomic_outcome);
            let d = data_count(op.transfer, registers.len());
            assert(d == 1);
            assert(total == op.bytes) by (nonlinear_arith)
                requires
                    total == op.bytes * d,
                    d == 1;
            assert forall|address: u64| !(#[trigger] in_ranges(r, address)) implies apply_all(one, e1.2)(address) == one(address) by {
                assert(!in_range(r.last().0, r.last().1, address));
                if e1.2.len() == 1 {
                    reveal_with_fuel(apply_all, 2);
                    let bytes = e1.2[0]->ValueAssignment_bytes;
                    assert(e1.2[0] == Assignment::<PagePermission>::ValueAssignment { start: location, bytes });
                    lemma_apply_outside(one, location, bytes, total, address);
                    assert(apply_all(one, e1.2) == apply(apply_all(one, e1.2.drop_last()), e1.2[0]));
                    assert(e1.2.drop_last() =~= Seq::<Assignment<PagePermission>>::empty());
                }
            }
        },
        _ => {
            assert(e1.2 == Seq::<Assignment<PagePermission>>::empty());
        },
    }
}

/// THE ACCESS STAYS IN ITS BYTES: [`lemma_transfer_frame`] through the model's `accessed_outcome`, whose location is
/// the address [`footprint`] reads, with its top byte left out.
pub proof fn lemma_accessed_frame(
    p: Processor<Infallible>,
    one: FrameMemory,
    other: FrameMemory,
    registers: Seq<(u32, RegisterWidth)>,
    vector: bool,
    base: Option<(u32, Indexing)>,
    offset: int,
    writeback: bool,
    reversed: bool,
    op: LoadStoreOperation,
    choices: LoadStoreChoices,
)
    requires
        is_framed_transfer(op.transfer),
        op.bytes * data_count(op.transfer, registers.len()) < two_to_64(),
    ensures
        ({
            let r = seq![(
                branch_address(address_of(p, base, offset) as u64) as int,
                (op.bytes * data_count(op.transfer, registers.len())) as nat,
            )];
            let e1 = accessed_outcome(register_view(p), p.program_counter, one, registers, vector, base, offset as u64, writeback, reversed, op, choices);
            let e2 = accessed_outcome(register_view(p), p.program_counter, other, registers, vector, base, offset as u64, writeback, reversed, op, choices);
            &&& kept_outside(r, one, apply_all(one, e1.2))
            &&& !(e1.0 matches Err(Exception::SupervisorCall { .. }))
            &&& same_on(r, one, other) ==> e1 == e2
        }),
{
    reveal(accessed_outcome);
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    let view = register_view(p);
    let total = (op.bytes * data_count(op.transfer, registers.len())) as nat;
    let address = address_of(p, base, offset) as u64;
    let tag = match choices.fault_address_tag {
        Some(tag) => tag,
        None => FaultAddressTag::KeepsTopByte,
    };
    lemma_transfer_frame(view, one, other, registers, vector, op, choices, reversed, address, branch_address(address), tag, total);
}

/// THE MODEL'S LOAD, STORE, PREFETCH OR ATOMIC STAYS IN ITS FOOTPRINT: whatever the word, operands and chip's choices, its
/// `load_store_outcome` writes no byte outside [`footprint`], raises no SVC, and is the same in two memories that hold
/// the same bytes and permissions in it.
pub proof fn lemma_outcome_frame(
    p: Processor<Infallible>,
    one: FrameMemory,
    other: FrameMemory,
    w: u32,
    operands: Seq<Operand>,
    op: LoadStoreOperation,
    choices: LoadStoreChoices,
)
    requires
        is_framed_transfer(op.transfer),
    ensures
        ({
            let r = footprint(p, w, operands, op);
            let e1 = load_store_outcome(p, one, w, operands, op, choices);
            let e2 = load_store_outcome(p, other, w, operands, op, choices);
            &&& kept_outside(r, one, apply_all(one, e1.2))
            &&& !(e1.0 matches Err(Exception::SupervisorCall { .. }))
            &&& same_on(r, one, other) ==> e1 == e2
        }),
{
    match operands_addressed(p, w, operands, op.bytes) {
        None => {},
        Some((registers, vector, base, offset)) => {
            if well_shaped(registers, vector, op) {
                match constrained(registers, vector, base, op, choices) {
                    Constrained::Runs { writeback, pair_order_reversed } => {
                        reveal(well_shaped);
                        let n = data_count(op.transfer, registers.len());
                        if op.transfer == Transfer::Prefetch {
                            assert(op.bytes * n == 0) by (nonlinear_arith)
                                requires
                                    n == 0;
                        } else if op.transfer is Atomic {
                            assert(op.bytes * n <= 8) by (nonlinear_arith)
                                requires
                                    n == 1,
                                    op.bytes <= 8;
                        } else {
                            assert(op.bytes * n <= 32) by (nonlinear_arith)
                                requires
                                    n <= 2,
                                    op.bytes <= 16;
                        }
                        lemma_accessed_frame(p, one, other, registers, vector, base, offset, writeback, pair_order_reversed, op, choices);
                    },
                    _ => {},
                }
            }
        },
    }
}

} // verus!
