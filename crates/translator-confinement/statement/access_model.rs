//! THE LOAD AND STORE BINDING: what a load, store or atomic word does, taken from the instruction-proof model, so that
//! a meaning with an access is met by Arm's model and not only by a hand-written step.
//!
//! A word's operation is Arm's decode of the word itself (`decoded_load_store` of [`word_bits`]); its operands, as the
//! model's `operands_addressed` reads them, are written here from the Arm ARM's encoding diagrams (the model's own list
//! is outside `verus!`); what it does is the model's `accessed_outcome` (the transcription of Arm's pseudocode) from
//! the processor at the machine ([`processor_at`]), with every choice the manual leaves open left at none
//! ([`no_choices`]). With no choice, the model's `constrained` (private to it, READ) runs every word as it is, writing a
//! pre- or post-indexed base back; [`access_step`] does the same.
//!
//! THE MEMORY is a window ([`window_memory`]): the bytes from `lo` up to `hi` are mapped for reading and writing and no
//! other is. An access then COMPLETES where all its bytes are in the window and FAULTS, ending the run, where one is not
//! ([`lemma_access`]), so a witness from this step meets both disjuncts of an access meaning: the run going on at the
//! next word, and the run ended.

use super::*;
use super::model::*;
use super::access::two_to_64;
use super::arm_access_frame::{kept_outside, same_on};
use wcontainers_processor_architecture::{Assignment, apply_all};
use core::convert::Infallible;
#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::pow2;
use wcontainers_processor_architecture_arm64::{AccessDirection, DataAccess, ExclusiveMonitor, FaultAddressTag, InstructionFetch, PagePermission, Processor};
use wcontainers_processor_architecture_arm64::branch::branch_address;
use wcontainers_processor_architecture_arm64::encoding::Field;
use wcontainers_processor_architecture_arm64::load_store::{
    Alignment, AtomicOperation, LoadStoreChoices, LoadStoreOperation, Transfer, accessed_outcome, atomic_outcome,
    byte_fault, data_count, first_fault, is_access_size, little_endian, load_outcome, operands_addressed,
    loaded_value, memory_bytes, read_x, register_view, store_outcome, stored_bytes, transfer_outcome, well_shaped, write_loaded, write_x,
};
use wcontainers_processor_architecture_arm64::operand::{
    Indexing, Operand, OperandAccess, RegisterThirtyOne, RegisterWidth, Signedness,
};

verus! {

/// Memory whose bytes from `lo` up to `hi` are mapped for reading and writing, each holding its address's low eight
/// bits; no other byte is mapped.
pub open spec fn window_memory(lo: int, hi: int) -> spec_fn(u64) -> (u8, PagePermission) {
    |address: u64| (
        (address % 256) as u8,
        if lo <= address && address < hi {
            PagePermission::Mapped { data_access: DataAccess::ReadWrite, instruction_fetch: InstructionFetch::Forbidden }
        } else {
            PagePermission::Unmapped
        },
    )
}

/// No choice made for any case the manual leaves open.
pub open spec fn no_choices() -> LoadStoreChoices {
    LoadStoreChoices {
        misaligned_stack_pointer: None,
        across_fault: None,
        load_into_base: None,
        store_of_base: None,
        load_pair_into_one_register: None,
        failed_store_exclusive: None,
        store_exclusive_overlap: None,
        misaligned_exclusive: None,
        misaligned_ordered_or_atomic: None,
        fault_address_tag: None,
        reservation_granule_bytes: None,
    }
}

/// The address an access starts at (Arm ARM): its base plus its offset, or its base itself when post-indexed; for a
/// literal, the program counter plus the offset.
pub open spec fn address_of(p: Processor<Infallible>, base: Option<(u32, Indexing)>, offset: int) -> int {
    match base {
        None => (p.program_counter + (offset as u64)) % two_to_64(),
        Some((n, indexing)) => {
            let b = read_x(register_view(p), n, RegisterThirtyOne::StackPointer);
            if indexing == Indexing::PostIndex { b as int } else { (b + (offset as u64)) % two_to_64() }
        },
    }
}

/// THE MODEL'S STEP OF A LOAD OR STORE WORD with these operands and this operation, from processor `p` at `m`, in
/// `memory`: it touches the bytes from its address, and a fault ends the run there, or its registers are the model's
/// after it and the run goes on at the next word. Every word a witness names is one whose operands the model reads and
/// whose registers are well shaped (each word's `lemma_operands_*`, met_access.rs, and [`lemma_access`]), so the
/// model's UNDEFINED for the others is left unstated here.
pub open spec fn access_step(
    memory: spec_fn(u64) -> (u8, PagePermission),
    p: Processor<Infallible>,
    m: Machine,
    word: u32,
    operands: Seq<Operand>,
    operation: LoadStoreOperation,
) -> Stepped {
    let (registers, vector, base, offset) = operands_addressed(p, word, operands, operation.bytes)->Some_0;
    let writeback = base matches Some((_, indexing)) && indexing != Indexing::Offset;
    let (outcome, view, _) = accessed_outcome(
        register_view(p),
        p.program_counter,
        memory,
        registers,
        vector,
        base,
        offset as u64,
        writeback,
        false,
        operation,
        no_choices(),
    );
    Stepped {
        after: if outcome is Ok {
            Machine { x: view.0, sp: view.1, pc: (m.pc + 4) as u64, ended: false, ..m }
        } else {
            Machine { ended: true, ..m }
        },
        accesses: seq![(address_of(p, base, offset), (operation.bytes * data_count(operation.transfer, registers.len())) as nat)],
        system_call: false,
    }
}

/// The register an access writes first and last (31: none): a load's own registers, an atomic's second, a store's
/// none, and none of the general registers for a SIMD and floating-point access.
pub open spec fn written_first(registers: Seq<(u32, RegisterWidth)>, vector: bool, transfer: Transfer) -> int {
    match transfer {
        Transfer::Load(_) => if vector { 31 } else { registers[0].0 as int },
        Transfer::Atomic(_) => registers[1].0 as int,
        _ => 31,
    }
}

pub open spec fn written_last(registers: Seq<(u32, RegisterWidth)>, vector: bool, transfer: Transfer) -> int {
    match transfer {
        Transfer::Load(_) => if vector { 31 } else { registers[registers.len() - 1].0 as int },
        Transfer::Atomic(_) => registers[1].0 as int,
        _ => 31,
    }
}

/// An address below 2^56 is where an access goes: BranchAddr keeps it whole.
pub proof fn lemma_untagged(v: u64)
    requires
        v < 0x100_0000_0000_0000,
    ensures
        branch_address(v) == v,
{
    lemma_branch_to_is_the_models(v);
    super::meaning::lemma_branch_to(v);
    assert((v as int / 0x80_0000_0000_0000) % 2 == 1 ==> v == v);
}

/// A byte of the window memory faults exactly where it is outside the window, for an address below 2^56 and a window
/// in the lower 2^48 bytes (an address at or above 2^48 is outside the lower addresses and faults).
proof fn lemma_window_byte(lo: int, hi: int, address: u64, access: AccessDirection)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
        address < 0x100_0000_0000_0000,
    ensures
        (byte_fault(window_memory(lo, hi), address, access) is None) == (lo <= address && address < hi),
{
    lemma_untagged(address);
    assert(address >> 48u32 != 0 <==> address >= 0x1_0000_0000_0000) by (bit_vector);
}

/// THE WINDOW'S FAULTS: an access of `length` bytes from `start` takes no fault exactly where all its bytes are in the
/// window.
pub proof fn lemma_window_first_fault(lo: int, hi: int, start: u64, length: nat, access: AccessDirection)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
        start + length <= 0x100_0000_0000_0000,
    ensures
        (first_fault(window_memory(lo, hi), start, length, access) is None) == (length == 0 || (lo <= start && start + length <= hi)),
    decreases length,
{
    if length > 0 {
        lemma_window_first_fault(lo, hi, start, (length - 1) as nat, access);
        let address = start.wrapping_add((length - 1) as u64);
        assert(address == start + length - 1);
        lemma_window_byte(lo, hi, address, access);
    }
}

/// `stored_bytes` holds `bytes` bytes of each register.
pub proof fn lemma_stored_length(view: (Seq<u64>, u64, Seq<u128>, ExclusiveMonitor), registers: Seq<(u32, RegisterWidth)>, vector: bool, bytes: nat)
    ensures
        stored_bytes(view, registers, vector, bytes).len() == registers.len() * bytes,
    decreases registers.len(),
{
    if registers.len() > 0 {
        lemma_stored_length(view, registers.drop_last(), vector, bytes);
        assert(registers.len() * bytes == (registers.len() - 1) * bytes + bytes) by (nonlinear_arith);
    }
}

/// The bytes an access touches: one register's for an atomic, each register's for a load or store.
pub open spec fn total_of(op: LoadStoreOperation, registers: Seq<(u32, RegisterWidth)>) -> int {
    if op.transfer is Atomic { op.bytes as int } else { op.bytes * registers.len() }
}

/// The base register's value: x`n`, or the stack pointer for 31.
pub open spec fn base_value(m: Machine, n: u32) -> u64 {
    if n < 31 { m.x[n as int] } else { m.sp }
}

/// The address an access with base x`n` starts at.
pub open spec fn start_of(m: Machine, n: u32, indexing: Indexing, offset: int) -> int {
    if indexing == Indexing::PostIndex { base_value(m, n) as int } else { (base_value(m, n) + offset) % two_to_64() }
}

/// What the model's step of an access does, as the meanings need it: it touches its bytes from its address; it ends
/// the run, changing nothing, exactly where a byte is outside the window; else it goes on at the next word, having
/// written no general register but the ones it loads (an atomic's second) and its written-back base.
pub open spec fn access_facts(
    lo: int,
    hi: int,
    m: Machine,
    word: u32,
    operands: Seq<Operand>,
    op: LoadStoreOperation,
    registers: Seq<(u32, RegisterWidth)>,
    vector: bool,
    n: u32,
    indexing: Indexing,
    offset: int,
) -> bool {
    let s = access_step(window_memory(lo, hi), processor_at(m), m, word, operands, op);
    let b = base_value(m, n);
    let address = start_of(m, n, indexing, offset);
    let total = total_of(op, registers);
    let back = indexing != Indexing::Offset;
    let w1 = written_first(registers, vector, op.transfer);
    let w2 = written_last(registers, vector, op.transfer);
    &&& s.accesses == seq![(address, total as nat)]
    &&& !s.system_call && s.after.unlisted == m.unlisted && s.after.x.len() == 31
    &&& s.after.ended ==> s.after == Machine { ended: true, ..m }
    &&& !s.after.ended ==> s.after.pc == (m.pc + 4) as u64
    &&& forall|r: int| 0 <= r < 31 && r != w1 && r != w2 && (!back || r != n) ==> #[trigger] s.after.x[r] == m.x[r]
    &&& !s.after.ended ==> s.after.sp == if back && n == 31 { ((b + offset) % two_to_64()) as u64 } else { m.sp }
    &&& !s.after.ended && back && n < 31 ==> s.after.x[n as int] == ((b + offset) % two_to_64()) as u64
    &&& address + total <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= address && address + total <= hi))
    &&& !s.after.ended && op.transfer is Load && !vector && op.bytes == 1 && registers.len() == 1 && w1 < 31
        ==> s.after.x[w1] < 256
}

/// A register an access loads, `r` (31: none), is kept from its written-back base x`n` (n 31: the stack pointer): Arm
/// leaves a load into its own written-back base open (LDR, LDP: Unpredictable_WBOVERLAPLD, writeback suppressed or
/// UNKNOWN, UNDEFINED, or no operation), and the model's no-choice outcome, the base written over the loaded value,
/// breaks the loaded values ([`lemma_base_written_keeps`]). Each register is kept on its own: `ldp x1, xzr, [x1, #16]!`
/// is refused. A store of its written-back base (STR, STP: Rt or Rt2 is Rn, n not 31) loads none, so it is in: Arm
/// leaves it open too (Unpredictable_WBOVERLAPST: the original value stored, an UNKNOWN value stored, UNDEFINED, or no
/// operation), and each outcome touches no byte but the access's and writes no register but the base. The model's
/// no-choice outcome stores the original value: met_access.rs `store_of_base_values`.
pub open spec fn kept_from_base(r: int, n: u32, indexing: Indexing) -> bool {
    indexing == Indexing::Offset || r == 31 || r != n
}

/// A WRITTEN-BACK BASE LEAVES A LOADED REGISTER KEPT FROM IT ([`kept_from_base`]) AS THE LOAD LEFT IT: the model's
/// `X[n] = address` (SP for 31) after the load changes no other register.
proof fn lemma_base_written_keeps(r: u32, n: u32, indexing: Indexing)
    requires
        kept_from_base(r as int, n, indexing),
        indexing != Indexing::Offset,
    ensures
        forall|view: (Seq<u64>, u64, Seq<u128>, ExclusiveMonitor), value: u64| view.0.len() == 31
            ==> (#[trigger] write_x(view, n, value, RegisterThirtyOne::StackPointer)).0[r as int] == view.0[r as int],
{
}

/// What [`lemma_access`] needs of an access.
pub open spec fn access_shape(
    m: Machine,
    word: u32,
    operands: Seq<Operand>,
    op: LoadStoreOperation,
    registers: Seq<(u32, RegisterWidth)>,
    vector: bool,
    n: u32,
    indexing: Indexing,
    offset: int,
) -> bool {
    &&& m.x.len() == 31
    &&& operands_addressed(processor_at(m), word, operands, op.bytes) == Some((registers, vector, Some((n, indexing)), offset))
    &&& (op.transfer == Transfer::Load(Signedness::Unsigned) && op.alignment == Alignment::Unchecked && 1 <= registers.len() <= 2
        || op.transfer == Transfer::Store && op.alignment == Alignment::Unchecked && 1 <= registers.len() <= 2
        || op.transfer == Transfer::Atomic(AtomicOperation::Add) && op.bytes == 1 && registers.len() == 2 && !vector)
    &&& is_access_size(op.bytes, vector)
    &&& forall|i: int| 0 <= i < registers.len() ==> #[trigger] registers[i].0 < 32
    &&& n < 32
    &&& 0 <= offset < two_to_64()
    &&& kept_from_base(written_first(registers, vector, op.transfer), n, indexing)
    &&& kept_from_base(written_last(registers, vector, op.transfer), n, indexing)
    &&& registers.len() == 2 && op.transfer is Load ==> registers[0].0 != registers[1].0
}

/// The parts of the model's `accessed_outcome` before the transfer: the base and the address; no stack pointer check
/// (no choice made) and no alignment fault (an unchecked access, or an atomic's one byte).
proof fn lemma_accessed(
    lo: int,
    hi: int,
    m: Machine,
    word: u32,
    operands: Seq<Operand>,
    op: LoadStoreOperation,
    registers: Seq<(u32, RegisterWidth)>,
    vector: bool,
    n: u32,
    indexing: Indexing,
    offset: int,
)
    requires
        access_shape(m, word, operands, op, registers, vector, n, indexing, offset),
    ensures
        ({
            let p = processor_at(m);
            let view = register_view(p);
            let address = start_of(m, n, indexing, offset);
            let total = total_of(op, registers);
            let back = indexing != Indexing::Offset;
            let (outcome, after, _) = accessed_outcome(view, p.program_counter, window_memory(lo, hi), registers, vector,
                Some((n, indexing)), offset as u64, back, false, op, no_choices());
            let (o2, a2, _) = transfer_outcome(view, window_memory(lo, hi), registers, vector, op, no_choices(), false,
                address as u64, branch_address(address as u64), FaultAddressTag::KeepsTopByte, total as nat);
            &&& view.0 == m.x && view.1 == m.sp
            &&& well_shaped(registers, vector, op)
            &&& address_of(p, Some((n, indexing)), offset) == address
            &&& 0 <= address < two_to_64()
            &&& outcome == o2
            &&& after == if back && o2 is Ok {
                    write_x(a2, n, ((base_value(m, n) + offset) % two_to_64()) as u64, RegisterThirtyOne::StackPointer)
                } else {
                    a2
                }
            &&& total == op.bytes * data_count(op.transfer, registers.len())
        }),
{
    let p = processor_at(m);
    lemma_processor_at(m);
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    reveal(well_shaped);
    reveal(accessed_outcome);
    let view = register_view(p);
    assert(view.0 == m.x);
    assert(read_x(view, n, RegisterThirtyOne::StackPointer) == base_value(m, n));
}

/// The `length` bytes the window memory holds from `first`, each its address's low eight bits.
pub open spec fn window_bytes(first: int, length: nat) -> Seq<u8> {
    Seq::new(length, |i: int| ((first + i) % 256) as u8)
}

/// Bytes read little-endian are below 2^(8 * their count).
pub proof fn lemma_little_endian_below(bytes: Seq<u8>)
    ensures
        0 <= little_endian(bytes) < pow2(8 * bytes.len()),
    decreases bytes.len(),
{
    vstd::arithmetic::power2::lemma2_to64();
    if bytes.len() > 0 {
        let rest = bytes.drop_first();
        lemma_little_endian_below(rest);
        vstd::arithmetic::power2::lemma_pow2_adds(8, 8 * rest.len());
        assert(8 * bytes.len() == 8 + 8 * rest.len());
        let r = little_endian(rest);
        let q = pow2(8 * rest.len()) as int;
        assert(little_endian(bytes) == bytes[0] + 256 * r);
        assert(256 * r <= 256 * (q - 1)) by (nonlinear_arith)
            requires
                r <= q - 1;
        assert(pow2(8 * bytes.len()) == 256 * q);
    }
}

/// The operation as an unsigned load, its size and alignment kept.
pub open spec fn unsigned_load(op: LoadStoreOperation) -> LoadStoreOperation {
    LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), ..op }
}

/// The load of eight bytes per register, unsigned, with this alignment.
pub open spec fn eight_byte_load(alignment: Alignment) -> LoadStoreOperation {
    LoadStoreOperation { transfer: Transfer::Load(Signedness::Unsigned), bytes: 8, alignment }
}

/// A PAIR LOAD'S VALUES (Arm ARM, LDP): from the window, the first register gets the eight bytes at the address and the
/// second the eight after them, each read little-endian; the zero register (31) takes none.
pub proof fn lemma_pair_values(
    lo: int,
    hi: int,
    m: Machine,
    word: u32,
    operands: Seq<Operand>,
    op: LoadStoreOperation,
    registers: Seq<(u32, RegisterWidth)>,
    n: u32,
    indexing: Indexing,
    offset: int,
)
    requires
        access_shape(m, word, operands, op, registers, false, n, indexing, offset),
        op.transfer == Transfer::Load(Signedness::Unsigned),
        op.bytes == 8,
        registers.len() == 2,
        registers[0].1 == RegisterWidth::Bits64 && registers[1].1 == RegisterWidth::Bits64,
        start_of(m, n, indexing, offset) + 16 <= 0x100_0000_0000_0000,
    ensures
        ({
            let s = access_step(window_memory(lo, hi), processor_at(m), m, word, operands, op);
            let address = start_of(m, n, indexing, offset);
            &&& !s.after.ended && registers[0].0 < 31
                ==> s.after.x[registers[0].0 as int] as int == little_endian(window_bytes(address, 8))
            &&& !s.after.ended && registers[1].0 < 31
                ==> s.after.x[registers[1].0 as int] as int == little_endian(window_bytes(address + 8, 8))
        }),
{
    // The operation is the eight-byte load and the registers two of 64 bits.
    assert(op == eight_byte_load(op.alignment));
    assert(registers =~= seq![(registers[0].0, RegisterWidth::Bits64), (registers[1].0, RegisterWidth::Bits64)]);
    lemma_pair_loads(lo, hi, m, word, operands, op.alignment, registers[0].0, registers[1].0, n, indexing, offset);
}

/// [`lemma_pair_values`] for the eight-byte load into two registers of 64 bits.
proof fn lemma_pair_loads(
    lo: int,
    hi: int,
    m: Machine,
    word: u32,
    operands: Seq<Operand>,
    alignment: Alignment,
    r0: u32,
    r1: u32,
    n: u32,
    indexing: Indexing,
    offset: int,
)
    requires
        access_shape(m, word, operands, eight_byte_load(alignment), seq![(r0, RegisterWidth::Bits64), (r1, RegisterWidth::Bits64)],
            false, n, indexing, offset),
        start_of(m, n, indexing, offset) + 16 <= 0x100_0000_0000_0000,
    ensures
        ({
            let s = access_step(window_memory(lo, hi), processor_at(m), m, word, operands, eight_byte_load(alignment));
            let address = start_of(m, n, indexing, offset);
            &&& !s.after.ended && r0 < 31 ==> s.after.x[r0 as int] as int == little_endian(window_bytes(address, 8))
            &&& !s.after.ended && r1 < 31 ==> s.after.x[r1 as int] as int == little_endian(window_bytes(address + 8, 8))
        }),
{
    // The address is untagged: below 2^56, BranchAddr keeps it.
    lemma_untagged(start_of(m, n, indexing, offset) as u64);
    let op = eight_byte_load(alignment);
    // LDP of X registers moves eight bytes to each (Arm ARM, LDP: `datasize = 64`, `dbytes = datasize DIV 8`).
    assert(op.bytes == 8 && op.transfer == Transfer::Load(Signedness::Unsigned));
    let registers = seq![(r0, RegisterWidth::Bits64), (r1, RegisterWidth::Bits64)];
    if indexing != Indexing::Offset {
        lemma_base_written_keeps(r0, n, indexing);
        lemma_base_written_keeps(r1, n, indexing);
    }
    lemma_accessed(lo, hi, m, word, operands, op, registers, false, n, indexing, offset);
    reveal(transfer_outcome);
    reveal(load_outcome);
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::arithmetic::power2::lemma_pow2_strictly_increases(64, 128);
    let p = processor_at(m);
    let view = register_view(p);
    let memory = window_memory(lo, hi);
    let address = start_of(m, n, indexing, offset);
    let s = access_step(memory, p, m, word, operands, op);
    let location = address as u64;
    if !s.after.ended {
        let data = memory_bytes(memory, location, 16);
        assert forall|i: int| 0 <= i < 8 implies #[trigger] data.subrange(0, 8)[i] == window_bytes(address, 8)[i] by {
            assert(location.wrapping_add(i as u64) == address + i);
        }
        assert forall|i: int| 0 <= i < 8 implies #[trigger] data.subrange(8, 16)[i] == window_bytes(address + 8, 8)[i] by {
            assert(location.wrapping_add((i + 8) as u64) == address + 8 + i);
        }
        assert(data.subrange(0, 8) =~= window_bytes(address, 8));
        assert(data.subrange(8, 16) =~= window_bytes(address + 8, 8));
        let first = little_endian(window_bytes(address, 8));
        let second = little_endian(window_bytes(address + 8, 8));
        lemma_little_endian_below(window_bytes(address, 8));
        lemma_little_endian_below(window_bytes(address + 8, 8));
        assert(loaded_value(data, 0, 8, Signedness::Unsigned) == first);
        assert(loaded_value(data, 1, 8, Signedness::Unsigned) == second);
        vstd::arithmetic::div_mod::lemma_small_mod(first as nat, pow2(128));
        vstd::arithmetic::div_mod::lemma_small_mod(second as nat, pow2(128));
        vstd::arithmetic::div_mod::lemma_small_mod(first as nat, pow2(64));
        vstd::arithmetic::div_mod::lemma_small_mod(second as nat, pow2(64));
        let one = write_loaded(view, (r0, RegisterWidth::Bits64), false, first as u128);
        let two = write_loaded(one, (r1, RegisterWidth::Bits64), false, second as u128);
        if r0 < 31 {
            assert(one.0[r0 as int] == first as u64);
            assert(two.0[r0 as int] == first as u64);
        }
        if r1 < 31 {
            assert(two.0[r1 as int] == second as u64);
        }
    }
}

/// A SINGLE LOAD'S VALUE (Arm ARM, LDR, LDRB, LDRH, unsigned): from the window, the register gets the access's bytes
/// at the address, read little-endian, which its width holds; the zero register (31) takes none.
pub proof fn lemma_load_value(
    lo: int,
    hi: int,
    m: Machine,
    word: u32,
    operands: Seq<Operand>,
    op: LoadStoreOperation,
    registers: Seq<(u32, RegisterWidth)>,
    n: u32,
    indexing: Indexing,
    offset: int,
)
    requires
        access_shape(m, word, operands, op, registers, false, n, indexing, offset),
        op.transfer == Transfer::Load(Signedness::Unsigned),
        registers.len() == 1,
        registers[0].1 == RegisterWidth::Bits64 || op.bytes <= 4,
        start_of(m, n, indexing, offset) + op.bytes <= 0x100_0000_0000_0000,
    ensures
        ({
            let s = access_step(window_memory(lo, hi), processor_at(m), m, word, operands, op);
            let address = start_of(m, n, indexing, offset);
            !s.after.ended && registers[0].0 < 31
                ==> s.after.x[registers[0].0 as int] as int == little_endian(window_bytes(address, op.bytes as nat))
        }),
{
    // The operation is an unsigned load and the registers one.
    assert(op == unsigned_load(op));
    assert(registers =~= seq![registers[0]]);
    lemma_load_loads(lo, hi, m, word, operands, op, registers[0], n, indexing, offset);
    // The register's width holds the access's bytes.
    let v = little_endian(window_bytes(start_of(m, n, indexing, offset), op.bytes as nat));
    lemma_little_endian_below(window_bytes(start_of(m, n, indexing, offset), op.bytes as nat));
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::div_mod::lemma_small_mod(v as nat, pow2(registers[0].1.bits()));
}

/// [`lemma_load_value`] for one register of either width: it gets the access's bytes, read little-endian, cut to its
/// width (the model's `write_loaded`, UInt of the width's bits).
proof fn lemma_load_loads(
    lo: int,
    hi: int,
    m: Machine,
    word: u32,
    operands: Seq<Operand>,
    op: LoadStoreOperation,
    r0: (u32, RegisterWidth),
    n: u32,
    indexing: Indexing,
    offset: int,
)
    requires
        access_shape(m, word, operands, unsigned_load(op), seq![r0], false, n, indexing, offset),
        start_of(m, n, indexing, offset) + op.bytes <= 0x100_0000_0000_0000,
    ensures
        ({
            let s = access_step(window_memory(lo, hi), processor_at(m), m, word, operands, unsigned_load(op));
            let address = start_of(m, n, indexing, offset);
            !s.after.ended && r0.0 < 31
                ==> s.after.x[r0.0 as int] as int == little_endian(window_bytes(address, op.bytes as nat)) % (pow2(r0.1.bits()) as int)
        }),
{
    // The address is untagged: below 2^56, BranchAddr keeps it.
    lemma_untagged(start_of(m, n, indexing, offset) as u64);
    let registers = seq![r0];
    if indexing != Indexing::Offset {
        lemma_base_written_keeps(r0.0, n, indexing);
    }
    let op = unsigned_load(op);
    lemma_accessed(lo, hi, m, word, operands, op, registers, false, n, indexing, offset);
    reveal(transfer_outcome);
    reveal(load_outcome);
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::arithmetic::power2::lemma_pow2_strictly_increases(64, 128);
    let p = processor_at(m);
    let view = register_view(p);
    let memory = window_memory(lo, hi);
    let address = start_of(m, n, indexing, offset);
    let bytes = op.bytes as nat;
    let s = access_step(memory, p, m, word, operands, op);
    let location = address as u64;
    if !s.after.ended && r0.0 < 31 {
        let data = memory_bytes(memory, location, bytes);
        assert forall|i: int| 0 <= i < bytes implies #[trigger] data.subrange(0, bytes as int)[i] == window_bytes(address, bytes)[i] by {
            assert(location.wrapping_add(i as u64) == address + i);
        }
        assert(data.subrange(0, bytes as int) =~= window_bytes(address, bytes));
        let v = little_endian(window_bytes(address, bytes));
        lemma_little_endian_below(window_bytes(address, bytes));
        assert(loaded_value(data, 0, bytes, Signedness::Unsigned) == v);
        assert(bytes == 1 || bytes == 2 || bytes == 4 || bytes == 8);
        assert(pow2(8 * bytes) <= pow2(64));
        vstd::arithmetic::div_mod::lemma_small_mod(v as nat, pow2(128));
        let cut = v % (pow2(r0.1.bits()) as int);
        assert(pow2(r0.1.bits()) <= pow2(64));
        vstd::arithmetic::div_mod::lemma_mod_bound(v, pow2(r0.1.bits()) as int);
        let one = write_loaded(view, r0, false, v as u128);
        assert(one.0[r0.0 as int] == cut as u64);
    }
}

/// The memory changes of the model's step of the access in `memory`, as [`access_step`] takes its outcome.
pub open spec fn access_changes(
    memory: spec_fn(u64) -> (u8, PagePermission),
    p: Processor<Infallible>,
    word: u32,
    operands: Seq<Operand>,
    operation: LoadStoreOperation,
) -> Seq<Assignment<PagePermission>> {
    let (registers, vector, base, offset) = operands_addressed(p, word, operands, operation.bytes)->Some_0;
    let writeback = base matches Some((_, indexing)) && indexing != Indexing::Offset;
    accessed_outcome(register_view(p), p.program_counter, memory, registers, vector, base, offset as u64, writeback, false, operation, no_choices()).2
}

/// THE MODEL'S ACCESS, AS THE MEANINGS SAY IT ([`access_facts`]), and the model writes no byte of the window's memory
/// outside the bytes the access touches (from the location, its address with the top byte left out); it reads none
/// there either ([`lemma_access_reads_window`]).
pub proof fn lemma_access(
    lo: int,
    hi: int,
    m: Machine,
    word: u32,
    operands: Seq<Operand>,
    op: LoadStoreOperation,
    registers: Seq<(u32, RegisterWidth)>,
    vector: bool,
    n: u32,
    indexing: Indexing,
    offset: int,
)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
        access_shape(m, word, operands, op, registers, vector, n, indexing, offset),
    ensures
        access_facts(lo, hi, m, word, operands, op, registers, vector, n, indexing, offset),
        kept_outside(
            seq![(branch_address(start_of(m, n, indexing, offset) as u64) as int, total_of(op, registers) as nat)],
            window_memory(lo, hi),
            apply_all(window_memory(lo, hi), access_changes(window_memory(lo, hi), processor_at(m), word, operands, op)),
        ),
{
    lemma_accessed(lo, hi, m, word, operands, op, registers, vector, n, indexing, offset);
    let address = start_of(m, n, indexing, offset);
    let total = total_of(op, registers);
    assert(1 <= total <= 32) by {
        let k = registers.len() as int;
        assert(1 <= op.bytes * k <= 32) by (nonlinear_arith)
            requires
                1 <= op.bytes <= 16,
                1 <= k <= 2;
    }
    super::arm_access_frame::lemma_accessed_frame(processor_at(m), window_memory(lo, hi), window_memory(lo, hi), registers, vector,
        Some((n, indexing)), offset, indexing != Indexing::Offset, false, op, no_choices());
    if address + total <= 0x100_0000_0000_0000 {
        lemma_untagged(address as u64);
        lemma_window_first_fault(lo, hi, address as u64, total as nat, AccessDirection::Read);
        lemma_window_first_fault(lo, hi, address as u64, total as nat, AccessDirection::Write);
    }
    if op.transfer is Load {
        lemma_access_load(lo, hi, m, word, operands, op, registers, vector, n, indexing, offset);
    } else if op.transfer is Store {
        lemma_access_store(lo, hi, m, word, operands, op, registers, vector, n, indexing, offset);
    } else {
        lemma_access_atomic(lo, hi, m, word, operands, op, registers, vector, n, indexing, offset);
    }
}

/// THE WINDOW'S ACCESS READS NO BYTE OUTSIDE THE ONES IT TOUCHES: in every memory holding the window's bytes and
/// permissions there (from the location, its address with the top byte left out), the model's step of the access and
/// the bytes it writes are the window's.
pub proof fn lemma_access_reads_window(
    lo: int,
    hi: int,
    m: Machine,
    word: u32,
    operands: Seq<Operand>,
    op: LoadStoreOperation,
    registers: Seq<(u32, RegisterWidth)>,
    vector: bool,
    n: u32,
    indexing: Indexing,
    offset: int,
    other: spec_fn(u64) -> (u8, PagePermission),
)
    requires
        access_shape(m, word, operands, op, registers, vector, n, indexing, offset),
        same_on(
            seq![(branch_address(start_of(m, n, indexing, offset) as u64) as int, total_of(op, registers) as nat)],
            window_memory(lo, hi),
            other,
        ),
    ensures
        access_step(other, processor_at(m), m, word, operands, op) == access_step(window_memory(lo, hi), processor_at(m), m, word, operands, op),
        access_changes(other, processor_at(m), word, operands, op) == access_changes(window_memory(lo, hi), processor_at(m), word, operands, op),
{
    lemma_accessed(lo, hi, m, word, operands, op, registers, vector, n, indexing, offset);
    let p = processor_at(m);
    let window = window_memory(lo, hi);
    let back = indexing != Indexing::Offset;
    assert(1 <= total_of(op, registers) <= 32) by {
        let k = registers.len() as int;
        assert(1 <= op.bytes * k <= 32) by (nonlinear_arith)
            requires
                1 <= op.bytes <= 16,
                1 <= k <= 2;
    }
    super::arm_access_frame::lemma_accessed_frame(p, window, other, registers, vector, Some((n, indexing)), offset, back, false,
        op, no_choices());
    let e1 = accessed_outcome(register_view(p), p.program_counter, window, registers, vector, Some((n, indexing)), offset as u64, back, false, op, no_choices());
    let e2 = accessed_outcome(register_view(p), p.program_counter, other, registers, vector, Some((n, indexing)), offset as u64, back, false, op, no_choices());
    assert(e1 == e2);
}

/// [`lemma_access`] for a load.
proof fn lemma_access_load(
    lo: int,
    hi: int,
    m: Machine,
    word: u32,
    operands: Seq<Operand>,
    op: LoadStoreOperation,
    registers: Seq<(u32, RegisterWidth)>,
    vector: bool,
    n: u32,
    indexing: Indexing,
    offset: int,
)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
        access_shape(m, word, operands, op, registers, vector, n, indexing, offset),
        op.transfer is Load,
        ({
            let address = start_of(m, n, indexing, offset);
            let total = total_of(op, registers);
            address + total <= 0x100_0000_0000_0000 ==> (first_fault(window_memory(lo, hi), address as u64, total as nat, AccessDirection::Read) is None)
                == (lo <= address && address + total <= hi) && branch_address(address as u64) == address as u64
        }),
    ensures
        access_facts(lo, hi, m, word, operands, op, registers, vector, n, indexing, offset),
{
    lemma_accessed(lo, hi, m, word, operands, op, registers, vector, n, indexing, offset);
    reveal(transfer_outcome);
    reveal(load_outcome);
    reveal_with_fuel(little_endian, 2);
    vstd::arithmetic::power2::lemma2_to64();
    vstd::arithmetic::power2::lemma2_to64_rest();
    vstd::arithmetic::power2::lemma_pow2_strictly_increases(64, 128);
    {
        // A byte loaded is below 256: its one byte, below 2^128 and below the register's width.
        let address = start_of(m, n, indexing, offset);
        let s = access_step(window_memory(lo, hi), processor_at(m), m, word, operands, op);
        let w1 = written_first(registers, vector, op.transfer);
        if !s.after.ended && op.bytes == 1 && registers.len() == 1 && !vector && w1 < 31 {
            assert(total_of(op, registers) == 1);
            let data = memory_bytes(window_memory(lo, hi), branch_address(address as u64), 1);
            let one = data.subrange(0, 1);
            assert(one.drop_first() =~= Seq::<u8>::empty());
            assert(little_endian(one) == one[0] as int);
            let lv = loaded_value(data, 0, 1, Signedness::Unsigned);
            assert(lv == one[0] as int);
            assert(0 <= lv < 256);
            vstd::arithmetic::div_mod::lemma_small_mod(lv as nat, pow2(128));
            vstd::arithmetic::div_mod::lemma_small_mod(lv as nat, pow2(32));
            vstd::arithmetic::div_mod::lemma_small_mod(lv as nat, pow2(64));
        }
    }
    let p = processor_at(m);
    let s = access_step(window_memory(lo, hi), p, m, word, operands, op);
    let b = base_value(m, n);
    let address = start_of(m, n, indexing, offset);
    let total = total_of(op, registers);
    let back = indexing != Indexing::Offset;
    let w1 = written_first(registers, vector, op.transfer);
    let w2 = written_last(registers, vector, op.transfer);
    assert(s.accesses == seq![(address, total as nat)]);
    assert(!s.system_call && s.after.unlisted == m.unlisted);
    assert(s.after.x.len() == 31);
    assert(s.after.ended ==> s.after == Machine { ended: true, ..m });
    assert(!s.after.ended ==> s.after.pc == (m.pc + 4) as u64);
    assert(forall|r: int| 0 <= r < 31 && r != w1 && r != w2 && (!back || r != n) ==> #[trigger] s.after.x[r] == m.x[r]);
    assert(!s.after.ended ==> s.after.sp == if back && n == 31 { ((b + offset) % two_to_64()) as u64 } else { m.sp });
    assert(!s.after.ended && back && n < 31 ==> s.after.x[n as int] == ((b + offset) % two_to_64()) as u64);
    assert(address + total <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= address && address + total <= hi)));
}

/// [`lemma_access`] for a store.
proof fn lemma_access_store(
    lo: int,
    hi: int,
    m: Machine,
    word: u32,
    operands: Seq<Operand>,
    op: LoadStoreOperation,
    registers: Seq<(u32, RegisterWidth)>,
    vector: bool,
    n: u32,
    indexing: Indexing,
    offset: int,
)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
        access_shape(m, word, operands, op, registers, vector, n, indexing, offset),
        op.transfer is Store,
        ({
            let address = start_of(m, n, indexing, offset);
            let total = total_of(op, registers);
            address + total <= 0x100_0000_0000_0000 ==> (first_fault(window_memory(lo, hi), address as u64, total as nat, AccessDirection::Write) is None)
                == (lo <= address && address + total <= hi) && branch_address(address as u64) == address as u64
        }),
    ensures
        access_facts(lo, hi, m, word, operands, op, registers, vector, n, indexing, offset),
{
    lemma_accessed(lo, hi, m, word, operands, op, registers, vector, n, indexing, offset);
    let view = register_view(processor_at(m));
    lemma_stored_length(view, registers, vector, op.bytes as nat);
    vstd::arithmetic::mul::lemma_mul_is_commutative(registers.len() as int, op.bytes as int);
    reveal(transfer_outcome);
    reveal(store_outcome);
    let p = processor_at(m);
    let s = access_step(window_memory(lo, hi), p, m, word, operands, op);
    let b = base_value(m, n);
    let address = start_of(m, n, indexing, offset);
    let total = total_of(op, registers);
    let back = indexing != Indexing::Offset;
    let w1 = written_first(registers, vector, op.transfer);
    let w2 = written_last(registers, vector, op.transfer);
    assert(s.accesses == seq![(address, total as nat)]);
    assert(!s.system_call && s.after.unlisted == m.unlisted);
    assert(s.after.x.len() == 31);
    assert(s.after.ended ==> s.after == Machine { ended: true, ..m });
    assert(!s.after.ended ==> s.after.pc == (m.pc + 4) as u64);
    assert(forall|r: int| 0 <= r < 31 && r != w1 && r != w2 && (!back || r != n) ==> #[trigger] s.after.x[r] == m.x[r]);
    assert(!s.after.ended ==> s.after.sp == if back && n == 31 { ((b + offset) % two_to_64()) as u64 } else { m.sp });
    assert(!s.after.ended && back && n < 31 ==> s.after.x[n as int] == ((b + offset) % two_to_64()) as u64);
    assert(address + total <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= address && address + total <= hi)));
}

/// [`lemma_access`] for an atomic add.
proof fn lemma_access_atomic(
    lo: int,
    hi: int,
    m: Machine,
    word: u32,
    operands: Seq<Operand>,
    op: LoadStoreOperation,
    registers: Seq<(u32, RegisterWidth)>,
    vector: bool,
    n: u32,
    indexing: Indexing,
    offset: int,
)
    requires
        0 <= lo,
        hi <= 0x1_0000_0000_0000,
        access_shape(m, word, operands, op, registers, vector, n, indexing, offset),
        op.transfer is Atomic,
        ({
            let address = start_of(m, n, indexing, offset);
            let total = total_of(op, registers);
            address + total <= 0x100_0000_0000_0000 ==> (first_fault(window_memory(lo, hi), address as u64, total as nat, AccessDirection::Read) is None)
                == (lo <= address && address + total <= hi)
                && (first_fault(window_memory(lo, hi), address as u64, total as nat, AccessDirection::Write) is None)
                == (lo <= address && address + total <= hi) && branch_address(address as u64) == address as u64
        }),
    ensures
        access_facts(lo, hi, m, word, operands, op, registers, vector, n, indexing, offset),
{
    lemma_accessed(lo, hi, m, word, operands, op, registers, vector, n, indexing, offset);
    reveal(transfer_outcome);
    reveal(atomic_outcome);
    let p = processor_at(m);
    let s = access_step(window_memory(lo, hi), p, m, word, operands, op);
    let b = base_value(m, n);
    let address = start_of(m, n, indexing, offset);
    let total = total_of(op, registers);
    let back = indexing != Indexing::Offset;
    let w1 = written_first(registers, vector, op.transfer);
    let w2 = written_last(registers, vector, op.transfer);
    assert(s.accesses == seq![(address, total as nat)]);
    assert(!s.system_call && s.after.unlisted == m.unlisted);
    assert(s.after.x.len() == 31);
    assert(s.after.ended ==> s.after == Machine { ended: true, ..m });
    assert(!s.after.ended ==> s.after.pc == (m.pc + 4) as u64);
    assert(forall|r: int| 0 <= r < 31 && r != w1 && r != w2 && (!back || r != n) ==> #[trigger] s.after.x[r] == m.x[r]);
    assert(!s.after.ended ==> s.after.sp == if back && n == 31 { ((b + offset) % two_to_64()) as u64 } else { m.sp });
    assert(!s.after.ended && back && n < 31 ==> s.after.x[n as int] == ((b + offset) % two_to_64()) as u64);
    assert(address + total <= 0x100_0000_0000_0000 ==> (s.after.ended == !(lo <= address && address + total <= hi)));
}

/// A field's value, from the word's bits.
pub proof fn lemma_field(word: u32, low: u32, width: u32, mask: u64, value: u64)
    requires
        low + width <= 32,
        1 <= width,
        mask == vstd::bits::low_bits_mask(width as nat),
        ((word as u64) >> (low as u64)) & mask == value,
    ensures
        field(low, width).value(word) == value,
{
    let w = word as u64;
    vstd::bits::lemma_u64_shr_is_div(w, low as u64);
    vstd::bits::lemma_u64_low_bits_mask_is_mod(w >> (low as u64), width as nat);
    vstd::arithmetic::power2::lemma2_to64();
}

/// What the model reads of a register or base operand after the others: the register pushed, or the base set.
pub proof fn lemma_push_operand(p: Processor<Infallible>, word: u32, s: Seq<Operand>, o: Operand, bytes: u32)
    requires
        operands_addressed(p, word, s, bytes) is Some,
        o.fits(),
        o is GeneralPurposeRegister || o is VectorRegister || o is AddressBase,
        operands_addressed(p, word, s, bytes)->Some_0.0.len() < 4,
    ensures
        ({
            let r = operands_addressed(p, word, s, bytes)->Some_0;
            operands_addressed(p, word, s.push(o), bytes) == match o {
                Operand::GeneralPurposeRegister { number, width, .. } => Some((r.0.push((number.value(word) as u32, width)), r.1, r.2, r.3)),
                Operand::VectorRegister { number, .. } => Some((r.0.push((number.value(word) as u32, RegisterWidth::Bits64)), true, r.2, r.3)),
                Operand::AddressBase { number, indexing } => Some((r.0, r.1, Some((number.value(word) as u32, indexing)), r.3)),
                _ => None,
            }
        }),
{
    reveal_with_fuel(operands_addressed, 1);
    assert(s.push(o).drop_last() =~= s);
}

/// The model reads nothing of no operand.
pub proof fn lemma_no_operand(p: Processor<Infallible>, word: u32, bytes: u32)
    ensures
        operands_addressed(p, word, Seq::<Operand>::empty(), bytes)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, 0int)),
{
    reveal_with_fuel(operands_addressed, 1);
}

/// AN OFFSET FIELD'S VALUE (Arm ARM, LDR and STR (immediate), LDP and STP: `offset = LSL(ZeroExtend(imm), scale)`, or
/// `LSL(SignExtend(imm), scale)` where the offset is signed, at 64 bits): the field's bits, less 2^width where signed
/// and the top bit set, times 2^scale, modulo 2^64.
pub open spec fn offset_value(word: u32, field: Field, signedness: Signedness, scale: u32) -> int {
    let v = field.value(word) as int;
    let extended = if signedness == Signedness::Signed && v >= pow2((field.width - 1) as nat) { v - pow2(field.width as nat) } else { v };
    (extended * pow2(scale as nat)) % (pow2(64) as int)
}

/// THE MODEL READS AN IMMEDIATE OFFSET OPERAND ALONE as [`offset_value`]: no register, no base, that offset.
pub proof fn lemma_offset_alone(p: Processor<Infallible>, word: u32, field: Field, signedness: Signedness, scale: u32, bytes: u32)
    requires
        (Operand::AddressOffset { field, signedness, scale }).fits(),
    ensures
        operands_addressed(p, word, seq![Operand::AddressOffset { field, signedness, scale }], bytes)
            == Some((Seq::<(u32, RegisterWidth)>::empty(), false, None::<(u32, Indexing)>, offset_value(word, field, signedness, scale))),
{
    let o = Operand::AddressOffset { field, signedness, scale };
    assert(seq![o].drop_last() =~= Seq::<Operand>::empty());
    vstd::arithmetic::power2::lemma_pow2_pos(field.width as nat);
    reveal_with_fuel(operands_addressed, 2);
}

/// The model reads an offset operand after the others as it reads it alone: the offset is the last one's.
pub proof fn lemma_last_operand(p: Processor<Infallible>, word: u32, s: Seq<Operand>, o: Operand, bytes: u32)
    requires
        operands_addressed(p, word, s, bytes) is Some,
        o is AddressOffset || o is RegisterOffset,
        operands_addressed(p, word, seq![o], bytes) is Some,
    ensures
        ({
            let r = operands_addressed(p, word, s, bytes)->Some_0;
            operands_addressed(p, word, s.push(o), bytes) == Some((r.0, r.1, r.2, operands_addressed(p, word, seq![o], bytes)->Some_0.3))
        }),
{
    reveal_with_fuel(operands_addressed, 2);
    assert(s.push(o).drop_last() =~= s);
    assert(seq![o].drop_last() =~= Seq::<Operand>::empty());
}

// ----------------------------------------------------------------------------------------------------------------
// The operands of each kind of word, from the Arm ARM's encoding diagrams.

pub open spec fn field(lowest_bit: u32, width: u32) -> Field {
    Field { lowest_bit, width }
}

/// Rt<4:0> (Rs<20:16>, Rt2<14:10>): a general register, 31 the zero register.
pub open spec fn register_at(lowest_bit: u32, width: RegisterWidth, access: OperandAccess) -> Operand {
    Operand::GeneralPurposeRegister { number: field(lowest_bit, 5), width, thirty_one: RegisterThirtyOne::ZeroRegister, access }
}

/// Rn<9:5>: the base, 31 the stack pointer.
pub open spec fn base_at(indexing: Indexing) -> Operand {
    Operand::AddressBase { number: field(5, 5), indexing }
}

/// LDR, LDRB and STR (immediate), unsigned offset: `Rt, [Xn|SP, #imm12 << size]`.
pub open spec fn unsigned_offset(width: RegisterWidth, load: bool, size: u32) -> Seq<Operand> {
    seq![
        register_at(0, width, if load { OperandAccess::Written } else { OperandAccess::Read }),
        base_at(Indexing::Offset),
        Operand::AddressOffset { field: field(10, 12), signedness: Signedness::Unsigned, scale: size },
    ]
}

/// LDR and STR (immediate), pre-index, post-index, and LDUR: `Rt, [Xn|SP, #simm9]`.
pub open spec fn nine_bit_offset(width: RegisterWidth, load: bool, indexing: Indexing) -> Seq<Operand> {
    seq![
        register_at(0, width, if load { OperandAccess::Written } else { OperandAccess::Read }),
        base_at(indexing),
        Operand::AddressOffset { field: field(12, 9), signedness: Signedness::Signed, scale: 0 },
    ]
}

/// LDR, LDRB and STRB (register): `Rt, [Xn|SP, (W|X)m{, extend {#amount}}]`; option<2> signed, option<0> the whole
/// register, S the scale.
pub open spec fn register_offset_operands(width: RegisterWidth, load: bool) -> Seq<Operand> {
    seq![
        register_at(0, width, if load { OperandAccess::Written } else { OperandAccess::Read }),
        base_at(Indexing::Offset),
        Operand::RegisterOffset { number: field(16, 5), signed: Some(field(15, 1)), doubleword: Some(field(13, 1)), shift: field(12, 1) },
    ]
}

/// LDADDB (STADDB is LDADDB with Rt the zero register): `Ws, Wt, [Xn|SP]`.
pub open spec fn atomic_operands() -> Seq<Operand> {
    seq![
        register_at(16, RegisterWidth::Bits32, OperandAccess::Read),
        register_at(0, RegisterWidth::Bits32, OperandAccess::Written),
        base_at(Indexing::Offset),
    ]
}

/// LDP and STP, 64 bits, signed offset, pre-index and post-index: `Xt, Xt2, [Xn|SP, #imm7 << 3]`.
pub open spec fn pair_operands(load: bool, indexing: Indexing) -> Seq<Operand> {
    let access = if load { OperandAccess::Written } else { OperandAccess::Read };
    seq![
        register_at(0, RegisterWidth::Bits64, access),
        register_at(10, RegisterWidth::Bits64, access),
        base_at(indexing),
        Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 3 },
    ]
}

/// STP and LDP (SIMD&FP), 128 bits, signed offset: `Qt, Qt2, [Xn|SP, #imm7 << 4]`.
pub open spec fn quad_pair_operands(load: bool) -> Seq<Operand> {
    let access = if load { OperandAccess::Written } else { OperandAccess::Read };
    seq![
        Operand::VectorRegister { number: field(0, 5), access },
        Operand::VectorRegister { number: field(10, 5), access },
        base_at(Indexing::Offset),
        Operand::AddressOffset { field: field(15, 7), signedness: Signedness::Signed, scale: 4 },
    ]
}

} // verus!
