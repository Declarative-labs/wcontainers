//! The Advanced SIMD loads and stores of structures: [LD1 to LD4 and ST1 to ST4 of multiple structures](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/aarch64-functions-advsimd#:~:text=LDSTMULTIPLE),
//! of one lane, and LD1R to LD4R, each decoded from its fixed bits and its word as Arm's shared decode of the encoding
//! class does, and stated as a relation ([`structure_outcome`]) that the step relation takes for them.

use alloc::vec::Vec;
use core::convert::Infallible;

#[cfg(verus_keep_ghost)]
use vstd::arithmetic::power2::pow2;
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use wcontainers_processor_architecture::{Assignment, Memory, apply_all, memory_of, receives};
use wcontainers_processor_architecture::{MemoryDelta, MemorySink, ProcessorArchitecture};

#[cfg(verus_keep_ghost)]
use crate::AccessDirection;
use crate::behavior::{FaultAddressTag, MisalignedStackPointer, StoreAcrossFault};
#[cfg(verus_keep_ghost)]
use crate::branch::branch_address;
use crate::branch::to_untagged_address;
use crate::encoding::{Field, FixedBits, RM, RN, RT};
#[cfg(verus_keep_ghost)]
use crate::load_store::lemma_receives_none;
use crate::load_store::{LoadStoreChoices, little_endian_value, load, push_little_endian, store};
#[cfg(verus_keep_ghost)]
use crate::load_store::{
    RegisterView, byte_of, data_abort, first_fault, little_endian, little_endian_bytes,
    memory_bytes, only_registers_changed, read_x, register_view, store_across_fault, store_outcome,
    write_x,
};
use crate::operand::RegisterThirtyOne;
use crate::registers::{read_register, write_register};
use crate::{Exception, Instruction, PagePermission, PreciseInstruction, Processor};

/// The class of the encoding: op0 0b0x00 with bits 29 to 25 0b00110, the structure loads and stores.
const STRUCTURE_SPACE: FixedBits = FixedBits {
    mask: 0xBE00_0000,
    value: 0x0C00_0000,
};
/// The feature of the structure loads and stores of the base Advanced SIMD extension.
const ADVANCED_SIMD: &str = "FEAT_AdvSIMD";

/// Compares byte by byte, as `==` on text cannot run in a constant, where a baked structure instruction is made.
const fn is_same_text(left: &str, right: &str) -> bool {
    let (left, right) = (left.as_bytes(), right.as_bytes());
    if left.len() != right.len() {
        return false;
    }
    let mut index = 0;
    while index < left.len() {
        if left[index] != right[index] {
            return false;
        }
        index += 1;
    }
    true
}
/// L: a load, not a store.
const LOAD: Field = Field::new(22, 1);
/// Whether the instruction writes its base back, after the access.
const POST_INDEX: Field = Field::new(23, 1);
/// The bits of a single-structure encoding that may hold the lane's index, below Q.
const INDEX_BITS: u32 = 0x1C00;

verus! {

/// A load or store of structures whose behavior is modeled.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StructureInstruction(Instruction<Infallible>);

impl StructureInstruction {
    /// The listed instruction this structure load or store is.
    pub closed spec fn listed(self) -> Instruction<Infallible> {
        self.0
    }

    pub const fn instruction(self) -> (instruction: Instruction<Infallible>)
        ensures
            instruction == self.listed(),
    {
        self.0
    }
}

/// What the instruction does in each case the manual leaves open or a chip does its own way.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(
    feature = "bake",
    derive(databake::Bake),
    databake(path = wcontainers_processor_architecture_arm64)
)]
pub struct StructureChoices {
    pub misaligned_stack_pointer: MisalignedStackPointer,
    /// None for a load.
    pub across_fault: Option<StoreAcrossFault>,
    pub fault_address_tag: FaultAddressTag,
}

impl StructureChoices {
    /// The choices as the step relation takes a load or store's: the stack pointer's alignment, a store across a fault
    /// and the fault address's tag, every other case none, as no structure load or store has it.
    pub const fn to_load_store_choices(self) -> (choices: LoadStoreChoices)
        ensures
            choices.misaligned_stack_pointer == Some(self.misaligned_stack_pointer),
            choices.across_fault == self.across_fault,
            choices.fault_address_tag == Some(self.fault_address_tag),
    {
        LoadStoreChoices {
            misaligned_stack_pointer: Some(self.misaligned_stack_pointer),
            across_fault: self.across_fault,
            load_into_base: None,
            store_of_base: None,
            load_pair_into_one_register: None,
            failed_store_exclusive: None,
            store_exclusive_overlap: None,
            misaligned_exclusive: None,
            misaligned_ordered_or_atomic: None,
            fault_address_tag: Some(self.fault_address_tag),
            reservation_granule_bytes: None,
        }
    }
}

/// How a structure encoding takes its elements, as Arm's shared decode of its class gives it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StructureForm {
    /// Whole registers (LD1 to LD4 and ST1 to ST4 of multiple structures): `registers` registers, the structures of
    /// `structure_elements` elements each interleaved across them: `rpt` times `selem`, one of which is 1.
    Multiple { registers: u32, structure_elements: u32 },
    /// One lane of each of `structure_elements` registers, of 2^`scale` bytes.
    Lane { structure_elements: u32, scale: u32 },
    /// One element for each of `structure_elements` registers, in every lane of it (LD1R to LD4R).
    Replicate { structure_elements: u32 },
}

/// What one structure load or store does: whether it loads, whether it writes its base back, and its form.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StructureOperation {
    pub load: bool,
    pub post_index: bool,
    pub form: StructureForm,
}

/// A single structure's `selem`, opcode<0>:R<21> plus one, where both bits are fixed.
pub open spec fn single_structure_elements(fixed: FixedBits) -> Option<u32> {
    if fixed.holds(13, 13, 0) && fixed.holds(21, 21, 0) {
        Some(1)
    } else if fixed.holds(13, 13, 0) && fixed.holds(21, 21, 1) {
        Some(2)
    } else if fixed.holds(13, 13, 1) && fixed.holds(21, 21, 0) {
        Some(3)
    } else if fixed.holds(13, 13, 1) && fixed.holds(21, 21, 1) {
        Some(4)
    } else {
        None
    }
}

/// The structure load or store Arm's decode gives every encoding with these fixed bits, from the
/// [A64 encoding index](https://developer.arm.com/documentation/ddi0602/latest/Index-by-Encoding)'s Advanced SIMD
/// load/store multiple structures and single structure (0<31>, Q<30>, 0011<29:26>... 0<25>, single<24>, post<23>, L<22>,
/// R<21>, Rm or 00000<20:16>, opcode<15:12> or opcode<15:13>:S<12>, size<11:10>): of multiple structures, opcode 0000
/// LD4/ST4 (rpt 1, selem 4), 0010 LD1/ST1 of four registers, 0100 LD3/ST3, 0110 LD1/ST1 of three, 0111 of one, 1000
/// LD2/ST2, 1010 LD1/ST1 of two, R 0; of a single structure, scale opcode<2:1> and selem opcode<0>:R plus one, scale 3
/// replicating (a load with S 0), scale 1 with size<0> 0, scale 2 with size 00 a word lane or with S 0 and size 01 a
/// doubleword lane; none for every other encoding.
// VERUS: opaque, so that a proof about the step relation never unfolds the decode of a symbolic instruction's bits.
#[verifier::opaque]
pub open spec fn decoded_structure(fixed: FixedBits) -> Option<StructureOperation> {
    let load = fixed.holds(22, 22, 1);
    let post_index = fixed.holds(23, 23, 1);
    let form = if !(fixed.holds(31, 31, 0) && fixed.holds(29, 25, 0b00110) && (load || fixed.holds(22, 22, 0)) && (
    post_index || fixed.holds(23, 23, 0)) && (post_index || fixed.holds(20, 16, 0))) {
        None
    } else if fixed.holds(24, 24, 0) {
        if !fixed.holds(21, 21, 0) {
            None
        } else if fixed.holds(15, 12, 0b0000) {
            Some(StructureForm::Multiple { registers: 4, structure_elements: 4 })
        } else if fixed.holds(15, 12, 0b0010) {
            Some(StructureForm::Multiple { registers: 4, structure_elements: 1 })
        } else if fixed.holds(15, 12, 0b0100) {
            Some(StructureForm::Multiple { registers: 3, structure_elements: 3 })
        } else if fixed.holds(15, 12, 0b0110) {
            Some(StructureForm::Multiple { registers: 3, structure_elements: 1 })
        } else if fixed.holds(15, 12, 0b0111) {
            Some(StructureForm::Multiple { registers: 1, structure_elements: 1 })
        } else if fixed.holds(15, 12, 0b1000) {
            Some(StructureForm::Multiple { registers: 2, structure_elements: 2 })
        } else if fixed.holds(15, 12, 0b1010) {
            Some(StructureForm::Multiple { registers: 2, structure_elements: 1 })
        } else {
            None
        }
    } else if fixed.holds(24, 24, 1) {
        match single_structure_elements(fixed) {
            None => None,
            Some(structure_elements) => if fixed.holds(15, 14, 0b11) {
                if load && fixed.holds(12, 12, 0) {
                    Some(StructureForm::Replicate { structure_elements })
                } else {
                    None
                }
            } else if fixed.holds(15, 14, 0b00) {
                Some(StructureForm::Lane { structure_elements, scale: 0 })
            } else if fixed.holds(15, 14, 0b01) && fixed.holds(10, 10, 0) {
                Some(StructureForm::Lane { structure_elements, scale: 1 })
            } else if fixed.holds(15, 14, 0b10) && fixed.holds(11, 10, 0b00) {
                Some(StructureForm::Lane { structure_elements, scale: 2 })
            } else if fixed.holds(15, 14, 0b10) && fixed.holds(12, 10, 0b001) {
                Some(StructureForm::Lane { structure_elements, scale: 3 })
            } else {
                None
            },
        }
    } else {
        None
    };
    match form {
        Some(form) => Some(StructureOperation { load, post_index, form }),
        None => None,
    }
}

/// Whether the form is one the decode gives: one to four registers, `selem` 1 or all of them, a scale below 4.
pub open spec fn is_well_formed(form: StructureForm) -> bool {
    match form {
        StructureForm::Multiple { registers, structure_elements } => 1 <= registers <= 4 && (structure_elements == 1
            || structure_elements == registers),
        StructureForm::Lane { structure_elements, scale } => 1 <= structure_elements <= 4 && scale <= 3,
        StructureForm::Replicate { structure_elements } => 1 <= structure_elements <= 4,
    }
}

/// Every form the decode gives is well formed.
pub proof fn lemma_decoded_structure_is_well_formed(fixed: FixedBits)
    ensures
        decoded_structure(fixed) matches Some(operation) ==> is_well_formed(operation.form),
{
    reveal(decoded_structure);
}

/// The element size's log2: the lane's for a single lane, size<11:10> otherwise.
pub open spec fn structure_scale(word: u32, form: StructureForm) -> nat {
    match form {
        StructureForm::Lane { scale, .. } => scale as nat,
        _ => ((word >> 10u32) & 3) as nat,
    }
}

/// The bytes of an element of the scale: 1, 2, 4 or 8.
pub open spec fn scale_bytes(scale: nat) -> nat {
    if scale == 0 {
        1
    } else if scale == 1 {
        2
    } else if scale == 2 {
        4
    } else {
        8
    }
}

/// The bytes of a register a whole-register or replicating form takes, `datasize` / 8: 16 where Q<30> is set, else 8.
pub open spec fn register_bytes_of(word: u32) -> nat {
    if (word >> 30u32) & 1 == 1 {
        16
    } else {
        8
    }
}

/// The registers of the list.
pub open spec fn listed_registers(form: StructureForm) -> nat {
    match form {
        StructureForm::Multiple { registers, .. } => registers as nat,
        StructureForm::Lane { structure_elements, .. } => structure_elements as nat,
        StructureForm::Replicate { structure_elements } => structure_elements as nat,
    }
}

/// `elements`: the elements of each register a whole-register form takes.
pub open spec fn register_elements(word: u32, form: StructureForm) -> nat {
    register_bytes_of(word) / scale_bytes(structure_scale(word, form))
}

/// The elements the access moves: every element of each register, or one for each register.
pub open spec fn structure_count(word: u32, form: StructureForm) -> nat {
    match form {
        StructureForm::Multiple { registers, .. } => registers as nat * register_elements(word, form),
        _ => listed_registers(form),
    }
}

/// The bytes the access moves from its base.
pub open spec fn structure_total(word: u32, form: StructureForm) -> nat {
    structure_count(word, form) * scale_bytes(structure_scale(word, form))
}

/// A lane's `index`, by its scale: Q:S:size, Q:S:size<1>, Q:S or Q.
pub open spec fn lane_index(word: u32, scale: nat) -> nat {
    let (q, s, size) = (((word >> 30u32) & 1) as nat, ((word >> 12u32) & 1) as nat, ((word >> 10u32) & 3) as nat);
    if scale == 0 {
        8 * q + 4 * s + size
    } else if scale == 1 {
        4 * q + 2 * s + size / 2
    } else if scale == 2 {
        2 * q + s
    } else {
        q
    }
}

/// The register of the list (counted from Vt) that the access's element `k` is of: in the pseudocode's loops, `r + s`
/// for whole registers (element `k` is repeat `r`, element `e`, structure element `s`), the k-th register otherwise.
pub open spec fn element_register(word: u32, form: StructureForm, k: nat) -> nat {
    match form {
        StructureForm::Multiple { structure_elements, .. } => k / (register_elements(word, form) * structure_elements as nat)
            + k % (structure_elements as nat),
        _ => k,
    }
}

/// The element of its register that the access's element `k` is: `e` for whole registers, the lane's `index`, or 0 for
/// the one element a replicating load reads.
pub open spec fn element_index(word: u32, form: StructureForm, k: nat) -> nat {
    match form {
        StructureForm::Multiple { structure_elements, .. } => (k % (register_elements(word, form)
            * structure_elements as nat)) / (structure_elements as nat),
        StructureForm::Lane { scale, .. } => lane_index(word, scale as nat),
        StructureForm::Replicate { .. } => 0,
    }
}

/// V[(t + j) MOD 32], the list's register `j`.
pub open spec fn list_register(word: u32, j: nat) -> int {
    ((RT.value(word) + j) % 32) as int
}

/// The bytes a store writes of its first `k` elements, in the order of the pseudocode's loops: each element's bytes
/// from its register, lowest first.
pub open spec fn structure_stored(view: RegisterView, word: u32, form: StructureForm, k: nat) -> Seq<u8>
    decreases k,
{
    if k == 0 {
        Seq::empty()
    } else {
        let element = (k - 1) as nat;
        let bytes = scale_bytes(structure_scale(word, form));
        structure_stored(view, word, form, element) + little_endian_bytes(
            view.2[list_register(word, element_register(word, form, element))] as int / pow2(
                8 * element_index(word, form, element) * bytes,
            ) as int,
            bytes,
        )
    }
}

/// Byte `b` of the list's register `j`, which held `kept`, after a load of the data: for whole registers each element
/// from its place in the data and zero above `datasize`; for a lane the element in the lane's bytes and the register's
/// own bytes elsewhere; for a replicating load its element in every lane, and zero above `datasize`.
pub open spec fn structure_loaded_byte(kept: u128, word: u32, form: StructureForm, data: Seq<u8>, j: nat, b: nat) -> u8 {
    let bytes = scale_bytes(structure_scale(word, form));
    match form {
        StructureForm::Multiple { structure_elements, .. } => if b < register_bytes_of(word) {
            let selem = structure_elements as nat;
            let k = (j / selem) * register_elements(word, form) * selem + (b / bytes) * selem + j % selem;
            data[(k * bytes + b % bytes) as int]
        } else {
            0
        },
        StructureForm::Lane { scale, .. } => {
            let start = lane_index(word, scale as nat) * bytes;
            if start <= b < start + bytes {
                data[(j * bytes + (b - start)) as int]
            } else {
                byte_of(kept as int, b)
            }
        },
        StructureForm::Replicate { .. } => if b < register_bytes_of(word) {
            data[(j * bytes + b % bytes) as int]
        } else {
            0
        },
    }
}

/// The list's register `j` after a load of the data: its 16 bytes.
pub open spec fn structure_loaded_value(view: RegisterView, word: u32, form: StructureForm, data: Seq<u8>, j: nat) -> int {
    little_endian(Seq::new(16, |b: int| structure_loaded_byte(view.2[list_register(word, j)], word, form, data, j, b as nat)))
}

/// The registers after a load of the data: each register of the list, V[(t + j) MOD 32], its value; every other as it
/// was.
pub open spec fn structure_loaded(view: RegisterView, word: u32, form: StructureForm, data: Seq<u8>) -> RegisterView {
    (
        view.0,
        view.1,
        Seq::new(
            32,
            |i: int|
                {
                    let j = ((i + 32 - RT.value(word)) % 32) as nat;
                    if j < listed_registers(form) {
                        structure_loaded_value(view, word, form, data, j) as u128
                    } else {
                        view.2[i]
                    }
                },
        ),
        view.3,
    )
}

/// What a structure load or store does, as its Arm pseudocode does with the chip's choices: SP as the base raises
/// CheckSPAlignment's fault where it is misaligned and the chip faults; the access to the base, its top byte left out,
/// of every byte the structures take, with no alignment check (SCTLR_EL1.A clear); a load's fault changes nothing, and
/// a store across a fault writes as the chip's choice has it; then a post-indexed base is written back, by Xm or,
/// where Rm is 11111, by the bytes accessed.
pub open spec fn structure_outcome<LevelSpecific>(
    processor: Processor<LevelSpecific>,
    memory: Memory<PagePermission>,
    word: u32,
    operation: StructureOperation,
    choices: LoadStoreChoices,
) -> (Result<(), Exception>, RegisterView, Seq<Assignment<PagePermission>>) {
    let view = register_view(processor);
    let n = RN.value(word) as u32;
    let base = read_x(view, n, RegisterThirtyOne::StackPointer);
    if n >= 31 && base % 16 != 0 && choices.misaligned_stack_pointer == Some(MisalignedStackPointer::Faults) {
        (Err(Exception::StackPointerAlignmentFault), view, Seq::empty())
    } else {
        let form = operation.form;
        let total = structure_total(word, form);
        let location = branch_address(base);
        let tag = match choices.fault_address_tag {
            Some(tag) => tag,
            None => FaultAddressTag::KeepsTopByte,
        };
        let (outcome, after, changes) = if operation.load {
            match first_fault(memory, location, total, AccessDirection::Read) {
                Some(fault) => (Err(data_abort(fault, AccessDirection::Read, base, tag)), view, Seq::empty()),
                None => (Ok(()), structure_loaded(view, word, form, memory_bytes(memory, location, total)), Seq::empty()),
            }
        } else {
            let (outcome, changes) = store_outcome(
                memory,
                base,
                location,
                tag,
                structure_stored(view, word, form, structure_count(word, form)),
                store_across_fault(choices),
            );
            (outcome, view, changes)
        };
        if operation.post_index && outcome is Ok {
            let m = RM.value(word) as u32;
            let offset = if m == 31 {
                total as u64
            } else {
                read_x(view, m, RegisterThirtyOne::ZeroRegister)
            };
            (outcome, write_x(after, n, base.wrapping_add(offset), RegisterThirtyOne::StackPointer), changes)
        } else {
            (outcome, after, changes)
        }
    }
}

/// Where a structure load or store's access goes and how many bytes it moves: its base with its top byte left out, and
/// every byte of its structures.
pub open spec fn structure_accessed<LevelSpecific>(processor: Processor<LevelSpecific>, word: u32, form: StructureForm) -> (
    u64,
    nat,
) {
    (
        branch_address(read_x(register_view(processor), RN.value(word) as u32, RegisterThirtyOne::StackPointer)),
        structure_total(word, form),
    )
}

/// A store's bytes of its first `k` elements are `k` elements' bytes.
proof fn lemma_structure_stored_length(view: RegisterView, word: u32, form: StructureForm, k: nat)
    ensures
        structure_stored(view, word, form, k).len() == k * scale_bytes(structure_scale(word, form)),
    decreases k,
{
    if k > 0 {
        lemma_structure_stored_length(view, word, form, (k - 1) as nat);
        let bytes = scale_bytes(structure_scale(word, form));
        assert(((k - 1) as nat) * bytes + bytes == k * bytes) by (nonlinear_arith)
            requires
                k > 0,
        ;
    }
}

/// A structure load or store changes memory only inside the bytes its access reaches in the model
/// ([`structure_accessed`]): its changes are none, or one value assignment from the access's location, of all its
/// bytes where it completes; so after them every address keeps its permission, and every address outside those bytes
/// holds what it held before.
pub proof fn lemma_structure_changes_only_accessed_bytes<LevelSpecific>(
    processor: Processor<LevelSpecific>,
    memory: Memory<PagePermission>,
    word: u32,
    operation: StructureOperation,
    choices: LoadStoreChoices,
    address: u64,
)
    ensures
        ({
            let outcome = structure_outcome(processor, memory, word, operation, choices);
            let (location, total) = structure_accessed(processor, word, operation.form);
            crate::load_store::is_one_access(outcome.2, location, total, outcome.0 is Ok)
        }),
        apply_all(memory, structure_outcome(processor, memory, word, operation, choices).2)(address).1 == memory(address).1,
        !crate::load_store::is_accessed_byte(
            structure_accessed(processor, word, operation.form).0,
            structure_accessed(processor, word, operation.form).1,
            address,
        ) ==> apply_all(memory, structure_outcome(processor, memory, word, operation, choices).2)(address) == memory(
            address,
        ),
{
    reveal(store_outcome);
    let view = register_view(processor);
    let form = operation.form;
    let (location, total) = structure_accessed(processor, word, form);
    let data = structure_stored(view, word, form, structure_count(word, form));
    lemma_structure_stored_length(view, word, form, structure_count(word, form));
    crate::load_store::lemma_first_fault_offset(memory, location, data.len(), AccessDirection::Write);
    crate::load_store::lemma_changes_confined(
        memory,
        structure_outcome(processor, memory, word, operation, choices).2,
        location,
        total,
        address,
    );
}

/// Whether `<high:low>` of every encoding with these fixed bits is `value`, as `FixedBits::holds` states.
fn holds_fixed(fixed: FixedBits, high: u32, low: u32, value: u32) -> (holds: bool)
    requires
        low <= high < 32,
    ensures
        holds == fixed.holds(high as nat, low as nat, value as nat),
{
    let ones_mask = u32::MAX >> (31 + low - high);
    (fixed.mask >> low) & ones_mask == ones_mask && (fixed.value >> low) & ones_mask == value
}

/// A single structure's `selem`, as `single_structure_elements` states.
fn to_single_structure_elements(fixed: FixedBits) -> (structure_elements: Option<u32>)
    ensures
        structure_elements == single_structure_elements(fixed),
{
    if holds_fixed(fixed, 13, 13, 0) && holds_fixed(fixed, 21, 21, 0) {
        Some(1)
    } else if holds_fixed(fixed, 13, 13, 0) && holds_fixed(fixed, 21, 21, 1) {
        Some(2)
    } else if holds_fixed(fixed, 13, 13, 1) && holds_fixed(fixed, 21, 21, 0) {
        Some(3)
    } else if holds_fixed(fixed, 13, 13, 1) && holds_fixed(fixed, 21, 21, 1) {
        Some(4)
    } else {
        None
    }
}

/// The structure load or store of the fixed bits, as `decoded_structure` states.
pub fn to_structure_operation(fixed: FixedBits) -> (operation: Option<StructureOperation>)
    ensures
        operation == decoded_structure(fixed),
{
    reveal(decoded_structure);
    let load = holds_fixed(fixed, 22, 22, 1);
    let post_index = holds_fixed(fixed, 23, 23, 1);
    let form = if !(holds_fixed(fixed, 31, 31, 0) && holds_fixed(fixed, 29, 25, 0b00110) && (load || holds_fixed(
        fixed,
        22,
        22,
        0,
    )) && (post_index || holds_fixed(fixed, 23, 23, 0)) && (post_index || holds_fixed(fixed, 20, 16, 0))) {
        None
    } else if holds_fixed(fixed, 24, 24, 0) {
        if !holds_fixed(fixed, 21, 21, 0) {
            None
        } else if holds_fixed(fixed, 15, 12, 0b0000) {
            Some(StructureForm::Multiple { registers: 4, structure_elements: 4 })
        } else if holds_fixed(fixed, 15, 12, 0b0010) {
            Some(StructureForm::Multiple { registers: 4, structure_elements: 1 })
        } else if holds_fixed(fixed, 15, 12, 0b0100) {
            Some(StructureForm::Multiple { registers: 3, structure_elements: 3 })
        } else if holds_fixed(fixed, 15, 12, 0b0110) {
            Some(StructureForm::Multiple { registers: 3, structure_elements: 1 })
        } else if holds_fixed(fixed, 15, 12, 0b0111) {
            Some(StructureForm::Multiple { registers: 1, structure_elements: 1 })
        } else if holds_fixed(fixed, 15, 12, 0b1000) {
            Some(StructureForm::Multiple { registers: 2, structure_elements: 2 })
        } else if holds_fixed(fixed, 15, 12, 0b1010) {
            Some(StructureForm::Multiple { registers: 2, structure_elements: 1 })
        } else {
            None
        }
    } else if holds_fixed(fixed, 24, 24, 1) {
        match to_single_structure_elements(fixed) {
            None => None,
            Some(structure_elements) => if holds_fixed(fixed, 15, 14, 0b11) {
                if load && holds_fixed(fixed, 12, 12, 0) {
                    Some(StructureForm::Replicate { structure_elements })
                } else {
                    None
                }
            } else if holds_fixed(fixed, 15, 14, 0b00) {
                Some(StructureForm::Lane { structure_elements, scale: 0 })
            } else if holds_fixed(fixed, 15, 14, 0b01) && holds_fixed(fixed, 10, 10, 0) {
                Some(StructureForm::Lane { structure_elements, scale: 1 })
            } else if holds_fixed(fixed, 15, 14, 0b10) && holds_fixed(fixed, 11, 10, 0b00) {
                Some(StructureForm::Lane { structure_elements, scale: 2 })
            } else if holds_fixed(fixed, 15, 14, 0b10) && holds_fixed(fixed, 12, 10, 0b001) {
                Some(StructureForm::Lane { structure_elements, scale: 3 })
            } else {
                None
            },
        }
    } else {
        None
    };
    let form = form?;
    Some(StructureOperation { load, post_index, form })
}

/// The sizes of the access: the bytes of an element, of a register, the elements of each register, and the elements
/// the access moves.
struct Layout {
    element_bytes: usize,
    register_bytes: usize,
    register_elements: usize,
    count: usize,
}

/// Every size of the access is small: the bytes of an element 1, 2, 4 or 8, of a register 8 or 16, the elements of a
/// register those bytes over the element's, and at most 64 elements of at most 64 bytes in all.
proof fn lemma_layout(word: u32, form: StructureForm)
    requires
        is_well_formed(form),
    ensures
        ({
            let bytes = scale_bytes(structure_scale(word, form));
            &&& bytes == 1 || bytes == 2 || bytes == 4 || bytes == 8
            &&& register_bytes_of(word) == 8 || register_bytes_of(word) == 16
            &&& register_elements(word, form) * bytes == register_bytes_of(word)
            &&& 1 <= register_elements(word, form) <= 16
            &&& structure_count(word, form) <= 64
            &&& structure_total(word, form) <= 64
            &&& 1 <= listed_registers(form) <= 4
        }),
{
    assert((word >> 10u32) & 3 <= 3) by (bit_vector);
    let bytes = scale_bytes(structure_scale(word, form));
    let elements = register_elements(word, form);
    let registers = listed_registers(form);
    assert(elements * bytes == register_bytes_of(word));
    match form {
        StructureForm::Multiple { .. } => {
            assert(registers * elements <= 64) by (nonlinear_arith)
                requires
                    registers <= 4,
                    elements <= 16,
            ;
            assert(registers * elements * bytes == registers * (elements * bytes)) by (nonlinear_arith);
            assert(registers * (elements * bytes) <= 64) by (nonlinear_arith)
                requires
                    registers <= 4,
                    elements * bytes <= 16,
            ;
        },
        _ => {
            assert(registers * bytes <= 32) by (nonlinear_arith)
                requires
                    registers <= 4,
                    bytes <= 8,
            ;
        },
    }
}

/// The sizes of the word's access, as the specifications above give them.
fn to_layout(word: u32, form: StructureForm) -> (layout: Layout)
    requires
        is_well_formed(form),
    ensures
        layout.element_bytes as nat == scale_bytes(structure_scale(word, form)),
        layout.register_bytes as nat == register_bytes_of(word),
        layout.register_elements as nat == register_elements(word, form),
        layout.count as nat == structure_count(word, form),
{
    proof {
        lemma_layout(word, form);
    }
    let scale = match form {
        StructureForm::Lane { scale, .. } => scale,
        _ => (word >> 10u32) & 3,
    };
    let element_bytes: usize = if scale == 0 {
        1
    } else if scale == 1 {
        2
    } else if scale == 2 {
        4
    } else {
        8
    };
    let register_bytes: usize = if (word >> 30u32) & 1 == 1 {
        16
    } else {
        8
    };
    let register_elements = register_bytes / element_bytes;
    let count = match form {
        StructureForm::Multiple { registers, .. } => registers as usize * register_elements,
        StructureForm::Lane { structure_elements, .. } => structure_elements as usize,
        StructureForm::Replicate { structure_elements } => structure_elements as usize,
    };
    Layout { element_bytes, register_bytes, register_elements, count }
}

/// A lane's `index`, as `lane_index` states, below 16 / its bytes.
fn to_lane_index(word: u32, scale: u32) -> (index: usize)
    requires
        scale <= 3,
    ensures
        index as nat == lane_index(word, scale as nat),
        (index as nat + 1) * scale_bytes(scale as nat) <= 16,
        index <= 15,
{
    let (q, s, size) = (((word >> 30u32) & 1) as usize, ((word >> 12u32) & 1) as usize, ((word >> 10u32) & 3) as usize);
    proof {
        assert((word >> 30u32) & 1 <= 1) by (bit_vector);
        assert((word >> 12u32) & 1 <= 1) by (bit_vector);
        assert((word >> 10u32) & 3 <= 3) by (bit_vector);
        assert(size / 2 <= 1);
        if scale == 0 {
            assert(scale_bytes(scale as nat) == 1);
        } else if scale == 1 {
            assert(scale_bytes(scale as nat) == 2);
            assert((4 * q + 2 * s + size / 2 + 1) * 2 <= 16) by (nonlinear_arith)
                requires
                    q <= 1,
                    s <= 1,
                    size / 2 <= 1,
            ;
        } else if scale == 2 {
            assert(scale_bytes(scale as nat) == 4);
            assert((2 * q + s + 1) * 4 <= 16) by (nonlinear_arith)
                requires
                    q <= 1,
                    s <= 1,
            ;
        } else {
            assert(scale_bytes(scale as nat) == 8);
            assert((q + 1) * 8 <= 16) by (nonlinear_arith)
                requires
                    q <= 1,
            ;
        }
    }
    // The planted bug leaves Q out of a byte lane's index.
    if scale == 0 && crate::planted::is(714) {
        4 * s + size
    } else if scale == 0 {
        8 * q + 4 * s + size
    } else if scale == 1 {
        4 * q + 2 * s + size / 2
    } else if scale == 2 {
        2 * q + s
    } else {
        q
    }
}

/// The access's element `k`: the register of the list it is of, and the element of that register, as
/// `element_register` and `element_index` state.
fn to_element_place(word: u32, form: StructureForm, layout: &Layout, k: usize) -> (place: (usize, usize))
    requires
        is_well_formed(form),
        layout.element_bytes as nat == scale_bytes(structure_scale(word, form)),
        layout.register_elements as nat == register_elements(word, form),
        k <= 64,
    ensures
        place.0 as nat == element_register(word, form, k as nat),
        place.1 as nat == element_index(word, form, k as nat),
        place.0 <= 68,
        place.1 <= 64,
{
    proof {
        lemma_layout(word, form);
    }
    match form {
        StructureForm::Multiple { structure_elements, .. } => {
            let selem = structure_elements as usize;
            let elements = layout.register_elements;
            proof {
                assert(1 <= elements <= 16);
                assert(1 <= selem <= 4);
                assert(1 <= elements * selem <= 64) by (nonlinear_arith)
                    requires
                        1 <= elements <= 16,
                        1 <= selem <= 4,
                ;
            }
            let per = elements * selem;
            proof {
                vstd::arithmetic::div_mod::lemma_mod_decreases(k as nat, per as nat);
                vstd::arithmetic::div_mod::lemma_div_basics((k % per) as int);
                vstd::arithmetic::div_mod::lemma_div_basics(k as int);
                vstd::arithmetic::div_mod::lemma_div_is_ordered_by_denominator((k % per) as int, 1, selem as int);
                vstd::arithmetic::div_mod::lemma_div_is_ordered_by_denominator(k as int, 1, per as int);
                vstd::arithmetic::div_mod::lemma_mod_pos_bound(k as int, selem as int);
                assert((k % per) / selem <= 64);
                assert(k / per <= 64);
            }
            // The planted bug takes every repeat to the first register.
            let repeat = if crate::planted::is(716) {
                0
            } else {
                k / per
            };
            (repeat + k % selem, (k % per) / selem)
        },
        StructureForm::Lane { scale, .. } => (k, to_lane_index(word, scale)),
        StructureForm::Replicate { .. } => (k, 0),
    }
}

/// `value / 2^shift`, the value's bytes from byte `shift / 8` on.
fn shifted_right(value: u128, shift: u64) -> (shifted: u128)
    ensures
        shifted as int == value as int / pow2(shift as nat) as int,
{
    proof {
        vstd::arithmetic::power2::lemma_pow2_pos(shift as nat);
    }
    if shift < 128 {
        proof {
            vstd::bits::lemma_u128_shr_is_div(value, shift as u128);
        }
        value >> (shift as u128)
    } else {
        proof {
            vstd::arithmetic::power2::lemma2_to64();
            vstd::arithmetic::power2::lemma2_to64_rest();
            vstd::arithmetic::power2::lemma_pow2_adds(64, 64);
            if shift > 128 {
                vstd::arithmetic::power2::lemma_pow2_strictly_increases(128, shift as nat);
            }
            vstd::arithmetic::div_mod::lemma_basic_div(value as int, pow2(shift as nat) as int);
        }
        0
    }
}

/// `value<8 * index + 7:8 * index>`, as `byte_of` states.
fn to_byte_of(value: u128, index: usize) -> (byte: u8)
    requires
        index < 16,
    ensures
        byte == byte_of(value as int, index as nat),
{
    let shift = 8 * index as u128;
    proof {
        vstd::bits::lemma_u128_shr_is_div(value, shift);
        let shifted = value >> shift;
        assert(shifted & 0xff == shifted % 256) by (bit_vector);
    }
    ((value >> shift) & 0xff) as u8
}

/// The bytes a store writes, as `structure_stored` states of every element.
fn to_stored_bytes<LevelSpecific>(processor: &Processor<LevelSpecific>, word: u32, form: StructureForm, layout: &Layout) -> (data: Vec<u8>)
    requires
        is_well_formed(form),
        layout.element_bytes as nat == scale_bytes(structure_scale(word, form)),
        layout.register_elements as nat == register_elements(word, form),
        layout.count as nat == structure_count(word, form),
    ensures
        data@ == structure_stored(register_view(*processor), word, form, structure_count(word, form)),
{
    proof {
        lemma_layout(word, form);
        RT.lemma_value_below(word, 5);
        vstd::arithmetic::power2::lemma2_to64();
    }
    let ghost view = register_view(*processor);
    let first = RT.read(word) as usize;
    let mut data: Vec<u8> = Vec::new();
    let mut k: usize = 0;
    while k < layout.count
        invariant
            k <= layout.count <= 64,
            first as nat == RT.value(word),
            first < 32,
            is_well_formed(form),
            layout.element_bytes as nat == scale_bytes(structure_scale(word, form)),
            layout.element_bytes <= 8,
            layout.register_elements as nat == register_elements(word, form),
            view == register_view(*processor),
            data@ == structure_stored(view, word, form, k as nat),
        decreases layout.count - k,
    {
        let (j, e) = to_element_place(word, form, layout, k);
        let register = (first + j) % 32;
        let value = processor.vector_registers[register];
        proof {
            assert(8 * e * layout.element_bytes <= 8 * 64 * 8) by (nonlinear_arith)
                requires
                    e <= 64,
                    layout.element_bytes <= 8,
            ;
            assert(register as int == list_register(word, j as nat));
        }
        let shift = (8 * e * layout.element_bytes) as u64;
        push_little_endian(&mut data, shifted_right(value, shift), layout.element_bytes);
        proof {
            assert(structure_stored(view, word, form, (k + 1) as nat) == structure_stored(view, word, form, k as nat)
                + little_endian_bytes(
                view.2[list_register(word, element_register(word, form, k as nat))] as int / pow2(
                    8 * element_index(word, form, k as nat) * layout.element_bytes as nat,
                ) as int,
                layout.element_bytes as nat,
            ));
        }
        k += 1;
    }
    data
}

/// Where byte `b` of the list's register `j` comes from in the data of a whole-register or replicating load: its index
/// is inside the data.
proof fn lemma_loaded_byte_in_data(word: u32, form: StructureForm, data: Seq<u8>, j: nat, b: nat)
    requires
        is_well_formed(form),
        data.len() == structure_total(word, form),
        j < listed_registers(form),
        b < 16,
    ensures
        ({
            let bytes = scale_bytes(structure_scale(word, form));
            match form {
                StructureForm::Multiple { structure_elements, .. } => b < register_bytes_of(word) ==> {
                    let selem = structure_elements as nat;
                    let k = (j / selem) * register_elements(word, form) * selem + (b / bytes) * selem + j % selem;
                    k * bytes + b % bytes < data.len()
                },
                StructureForm::Lane { scale, .. } => {
                    let start = lane_index(word, scale as nat) * bytes;
                    start <= b < start + bytes ==> j * bytes + (b - start) < data.len()
                },
                StructureForm::Replicate { .. } => j * bytes + b % bytes < data.len(),
            }
        }),
{
    lemma_layout(word, form);
    let bytes = scale_bytes(structure_scale(word, form));
    let elements = register_elements(word, form);
    let registers = listed_registers(form);
    vstd::arithmetic::div_mod::lemma_mod_pos_bound(b as int, bytes as int);
    match form {
        StructureForm::Multiple { structure_elements, .. } => {
            if b < register_bytes_of(word) {
                let selem = structure_elements as nat;
                vstd::arithmetic::div_mod::lemma_multiply_divide_lt(b as int, bytes as int, elements as int);
                let e = b / bytes;
                let k = (j / selem) * elements * selem + e * selem + j % selem;
                if selem == 1 {
                    assert(j / 1 == j && j % 1 == 0);
                    assert(k == j * elements + e);
                    assert(k < registers * elements) by (nonlinear_arith)
                        requires
                            k == j * elements + e,
                            e < elements,
                            j < registers,
                    ;
                } else {
                    vstd::arithmetic::div_mod::lemma_basic_div(j as int, selem as int);
                    vstd::arithmetic::div_mod::lemma_small_mod(j, selem);
                    assert(j / selem == 0);
                    assert((j / selem) * elements * selem == 0) by (nonlinear_arith)
                        requires
                            j / selem == 0,
                    ;
                    assert(k == e * selem + j);
                    assert(k < registers * elements) by (nonlinear_arith)
                        requires
                            k == e * selem + j,
                            e < elements,
                            j < selem,
                            selem == registers,
                    ;
                }
                assert(k * bytes + b % bytes < registers * elements * bytes) by (nonlinear_arith)
                    requires
                        k + 1 <= registers * elements,
                        b % bytes < bytes,
                        bytes >= 1,
                ;
                assert(data.len() == registers * elements * bytes);
            }
        },
        StructureForm::Lane { scale, .. } => {
            assert(j * bytes + bytes <= registers * bytes) by (nonlinear_arith)
                requires
                    j < registers,
            ;
        },
        StructureForm::Replicate { .. } => {
            assert(j * bytes + bytes <= registers * bytes) by (nonlinear_arith)
                requires
                    j < registers,
            ;
        },
    }
}

/// The list's register `j`, which holds `kept`, after a load of the data: its 16 bytes, as `structure_loaded_byte`
/// states.
fn to_loaded_value(word: u32, form: StructureForm, layout: &Layout, data: &[u8], kept: u128, j: usize) -> (value: u128)
    requires
        is_well_formed(form),
        layout.element_bytes as nat == scale_bytes(structure_scale(word, form)),
        layout.register_bytes as nat == register_bytes_of(word),
        layout.register_elements as nat == register_elements(word, form),
        data@.len() == structure_total(word, form),
        (j as nat) < listed_registers(form),
    ensures
        value as int == little_endian(Seq::new(16, |b: int| structure_loaded_byte(kept, word, form, data@, j as nat, b as nat))),
{
    proof {
        lemma_layout(word, form);
    }
    let bytes = layout.element_bytes;
    let start = match form {
        StructureForm::Lane { scale, .. } => {
            let index = to_lane_index(word, scale);
            proof {
                assert(index * bytes + bytes <= 16) by (nonlinear_arith)
                    requires
                        (index + 1) * bytes <= 16,
                ;
            }
            index * bytes
        },
        _ => 0,
    };
    let ghost expected = Seq::new(16, |b: int| structure_loaded_byte(kept, word, form, data@, j as nat, b as nat));
    let mut loaded: Vec<u8> = Vec::new();
    let mut b: usize = 0;
    while b < 16
        invariant
            b <= 16,
            is_well_formed(form),
            layout.element_bytes as nat == scale_bytes(structure_scale(word, form)),
            layout.register_bytes as nat == register_bytes_of(word),
            layout.register_elements as nat == register_elements(word, form),
            1 <= layout.register_elements <= 16,
            bytes == layout.element_bytes,
            1 <= bytes <= 8,
            data@.len() == structure_total(word, form),
            (j as nat) < listed_registers(form),
            j < 4,
            form matches StructureForm::Lane { scale, .. } ==> start as nat == lane_index(word, scale as nat) * bytes,
            start + bytes <= 16 || !(form is Lane),
            expected == Seq::new(16, |b: int| structure_loaded_byte(kept, word, form, data@, j as nat, b as nat)),
            loaded@ == expected.take(b as int),
        decreases 16 - b,
    {
        proof {
            lemma_loaded_byte_in_data(word, form, data@, j as nat, b as nat);
        }
        let byte = match form {
            StructureForm::Multiple { registers, structure_elements } => if b < layout.register_bytes {
                let selem = structure_elements as usize;
                proof {
                    vstd::arithmetic::div_mod::lemma_div_basics(j as int);
                    vstd::arithmetic::div_mod::lemma_div_basics(b as int);
                    vstd::arithmetic::div_mod::lemma_div_is_ordered_by_denominator(j as int, 1, selem as int);
                    vstd::arithmetic::div_mod::lemma_div_is_ordered_by_denominator(b as int, 1, bytes as int);
                    vstd::arithmetic::div_mod::lemma_mod_decreases(j as nat, selem as nat);
                    let (r, e) = (j / selem, b / bytes);
                    assert(r <= 3 && e <= 16);
                    assert(r * layout.register_elements * selem <= 3 * 16 * 4) by (nonlinear_arith)
                        requires
                            r <= 3,
                            layout.register_elements <= 16,
                            selem <= 4,
                    ;
                    assert(e * selem <= 16 * 4) by (nonlinear_arith)
                        requires
                            e <= 16,
                            selem <= 4,
                    ;
                }
                // The planted bug starts every repeat at Rt, so that the first register ends with the last repeat's.
                let repeat = if crate::planted::is(716) && selem == 1 {
                    registers as usize - 1
                } else {
                    j / selem
                };
                proof {
                    assert(repeat == j / selem);
                    assert(repeat * layout.register_elements <= 3 * 16) by (nonlinear_arith)
                        requires
                            repeat <= 3,
                            layout.register_elements <= 16,
                    ;
                }
                let k = repeat * layout.register_elements * selem + (b / bytes) * selem + j % selem;
                data[k * bytes + b % bytes]
            } else {
                0
            },
            StructureForm::Lane { .. } => if start <= b && b < start + bytes {
                data[j * bytes + (b - start)]
            } else {
                to_byte_of(kept, b)
            },
            StructureForm::Replicate { .. } => {
                // The planted bug fills all 16 bytes whatever Q.
                if b < layout.register_bytes || crate::planted::is(717) {
                    data[j * bytes + b % bytes]
                } else {
                    0
                }
            },
        };
        proof {
            assert(byte == expected[b as int]);
            assert(expected.take(b + 1) =~= expected.take(b as int).push(byte));
        }
        loaded.push(byte);
        b += 1;
    }
    let value = little_endian_value(&loaded, 0, 16);
    proof {
        assert(loaded@.subrange(0, 16) =~= expected);
    }
    value
}

/// The list's register `j` is V[(t + j) MOD 32]: register `i` is the list's `((i + 32 - t) MOD 32)`-th.
proof fn lemma_list_place(first: nat, j: nat, i: nat)
    requires
        first < 32,
        j < 32,
        i < 32,
    ensures
        ((i + 32 - first) % 32 == j) == (i == (first + j) % 32),
{
    if i >= first {
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod_converse((i + 32 - first) as int, 32, 1, (i - first) as int);
    } else {
        vstd::arithmetic::div_mod::lemma_small_mod((i + 32 - first) as nat, 32);
    }
    if first + j >= 32 {
        vstd::arithmetic::div_mod::lemma_fundamental_div_mod_converse((first + j) as int, 32, 1, (first + j - 32) as int);
    } else {
        vstd::arithmetic::div_mod::lemma_small_mod(first + j, 32);
    }
}

/// Applies the structure load or store encoded in the word with the chip's choices, as `structure_outcome` states.
pub(crate) fn simulate_structure<LevelSpecific, Architecture>(
    processor: &mut Processor<LevelSpecific>,
    memory: &[MemoryDelta<'_, Architecture>],
    word: u32,
    operation: StructureOperation,
    choices: LoadStoreChoices,
    mutation_hook: &mut impl MemorySink<Architecture>,
) -> (result: Result<(), Exception>)
    where
        Architecture: ProcessorArchitecture<PagePermission = PagePermission>,
    requires
        is_well_formed(operation.form),
    ensures
        ({
            let (outcome, after, changes) = structure_outcome(*old(processor), memory_of(memory@), word, operation, choices);
            &&& result == outcome
            &&& register_view(*final(processor)) == after
            &&& only_registers_changed(*old(processor), *final(processor))
            &&& receives(*old(mutation_hook), *final(mutation_hook), changes)
        }),
{
    reveal(store_outcome);
    proof {
        lemma_receives_none(*mutation_hook);
        RN.lemma_value_below(word, 5);
        RM.lemma_value_below(word, 5);
        RT.lemma_value_below(word, 5);
        vstd::arithmetic::power2::lemma2_to64();
    }
    let ghost view = register_view(*processor);
    let form = operation.form;
    let n = RN.read(word);
    let base = read_register(processor, n, RegisterThirtyOne::StackPointer);
    if n >= 31 && !base.is_multiple_of(16) && matches!(choices.misaligned_stack_pointer, Some(MisalignedStackPointer::Faults)) {
        return Err(Exception::StackPointerAlignmentFault);
    }
    let layout = to_layout(word, form);
    proof {
        lemma_layout(word, form);
        assert(layout.count * layout.element_bytes <= 64);
    }
    let total = layout.count * layout.element_bytes;
    let location = to_untagged_address(base);
    let tag = match choices.fault_address_tag {
        Some(tag) => tag,
        None => FaultAddressTag::KeepsTopByte,
    };
    // Xm, read before the access, which changes no general-purpose register.
    let m = RM.read(word);
    let offset = if m == 31 {
        total as u64
    } else {
        read_register(processor, m, RegisterThirtyOne::ZeroRegister)
    };
    // The planted bug halves the post-index.
    let offset = if crate::planted::is(715) {
        offset / 2
    } else {
        offset
    };
    let accessed = if operation.load {
        match load(memory, base, location, tag, total) {
            Err(exception) => Err(exception),
            Ok(data) => {
                let first = RT.read(word) as usize;
                let registers = match form {
                    StructureForm::Multiple { registers, .. } => registers as usize,
                    StructureForm::Lane { structure_elements, .. } => structure_elements as usize,
                    StructureForm::Replicate { structure_elements } => structure_elements as usize,
                };
                let ghost loaded = structure_loaded(view, word, form, data@);
                let mut values: Vec<u128> = Vec::new();
                let mut j: usize = 0;
                while j < registers
                    invariant
                        j <= registers <= 4,
                        registers as nat == listed_registers(form),
                        first as nat == RT.value(word),
                        first < 32,
                        is_well_formed(form),
                        layout.element_bytes as nat == scale_bytes(structure_scale(word, form)),
                        layout.register_bytes as nat == register_bytes_of(word),
                        layout.register_elements as nat == register_elements(word, form),
                        data@.len() == structure_total(word, form),
                        view == register_view(*processor),
                        values@.len() == j,
                        forall|index: int| 0 <= index < j ==> #[trigger] values@[index] as int == structure_loaded_value(
                            view,
                            word,
                            form,
                            data@,
                            index as nat,
                        ),
                    decreases registers - j,
                {
                    let kept = processor.vector_registers[(first + j) % 32];
                    proof {
                        assert(((first + j) % 32) as int == list_register(word, j as nat));
                    }
                    let value = to_loaded_value(word, form, &layout, &data, kept, j);
                    values.push(value);
                    proof {
                        assert(values@[j as int] == value);
                    }
                    j += 1;
                }
                let mut j: usize = 0;
                while j < registers
                    invariant
                        j <= registers <= 4,
                        registers as nat == listed_registers(form),
                        first as nat == RT.value(word),
                        first < 32,
                        values@.len() == registers,
                        forall|index: int| 0 <= index < registers ==> #[trigger] values@[index] as int == structure_loaded_value(
                            view,
                            word,
                            form,
                            data@,
                            index as nat,
                        ),
                        processor.general_purpose_registers@ == view.0,
                        processor.stack_pointer == view.1,
                        processor.exclusive_monitor == view.3,
                        only_registers_changed(*old(processor), *processor),
                        processor.vector_registers@ =~= Seq::new(
                            32,
                            |i: int|
                                {
                                    let place = ((i + 32 - first) % 32) as nat;
                                    if place < j {
                                        values@[place as int]
                                    } else {
                                        view.2[i]
                                    }
                                },
                        ),
                    decreases registers - j,
                {
                    // The planted bug writes only the first register, which every repeat started at.
                    if !(crate::planted::is(716) && j > 0) {
                        processor.vector_registers[(first + j) % 32] = values[j];
                    }
                    proof {
                        assert forall|i: int| 0 <= i < 32 implies #[trigger] processor.vector_registers@[i] == ({
                            let place = ((i + 32 - first) % 32) as nat;
                            if place < j + 1 {
                                values@[place as int]
                            } else {
                                view.2[i]
                            }
                        }) by {
                            lemma_list_place(first as nat, j as nat, i as nat);
                        }
                    }
                    j += 1;
                }
                proof {
                    assert forall|i: int| 0 <= i < 32 implies #[trigger] processor.vector_registers@[i] == loaded.2[i] by {
                        let place = ((i + 32 - first) % 32) as nat;
                        if place < registers {
                            assert(values@[place as int] as int == structure_loaded_value(view, word, form, data@, place));
                        }
                    }
                    assert(processor.vector_registers@ =~= loaded.2);
                }
                Ok(())
            },
        }
    } else {
        let data = to_stored_bytes(processor, word, form, &layout);
        let across = match choices.across_fault {
            Some(across_fault) => across_fault,
            None => StoreAcrossFault::WritesNothing,
        };
        let stored = store(memory, base, location, tag, &data, across, mutation_hook);
        proof {
            reveal(store_outcome);
        }
        // VERUS: `Ok(())` made anew, which Verus takes as equal to the relation's.
        match stored {
            Ok(()) => Ok(()),
            Err(exception) => Err(exception),
        }
    };
    if accessed.is_ok() && operation.post_index {
        write_register(processor, n, base.wrapping_add(offset), RegisterThirtyOne::StackPointer);
    }
    accessed
}

} // verus!

impl StructureInstruction {
    /// None for an instruction that is not a structure load or store of the base Advanced SIMD extension.
    pub const fn new(instruction: Instruction<Infallible>) -> Option<Self> {
        let Some(record) = instruction.to_record() else {
            return None;
        };
        if is_same_text(record.feature, ADVANCED_SIMD)
            && record.fixed_bits.mask & STRUCTURE_SPACE.mask == STRUCTURE_SPACE.mask
            && STRUCTURE_SPACE.is_matching(record.fixed_bits.value)
        {
            Some(Self(instruction))
        } else {
            None
        }
    }

    fn to_fixed_bits(self) -> FixedBits {
        self.0.to_fixed_bits()
    }

    pub fn is_store(self) -> bool {
        LOAD.read(self.to_fixed_bits().value) == 0
    }

    /// Whether it writes back a register's value rather than the access's size.
    pub fn has_register_offset(self) -> bool {
        POST_INDEX.read(self.to_fixed_bits().value) == 1
            && self.to_fixed_bits().mask & RM.to_mask() == 0
    }

    /// The registers of the list the encoding names, from Rt.
    pub fn to_register_count(self) -> u32 {
        match to_structure_operation(self.to_fixed_bits()).map(|operation| operation.form) {
            Some(StructureForm::Multiple { registers, .. }) => registers,
            Some(
                StructureForm::Lane {
                    structure_elements, ..
                }
                | StructureForm::Replicate { structure_elements },
            ) => structure_elements,
            None => 0,
        }
    }

    /// The field below Q that selects the arrangement or the lane, none where the encoding fixes it.
    pub fn to_index_field(self) -> Option<Field> {
        let free = INDEX_BITS & !self.to_fixed_bits().mask;
        (free != 0).then(|| Field::new(free.trailing_zeros(), free.count_ones()))
    }

    /// The bytes the encoding accesses from its base, none for an encoding of no structure load or store.
    pub fn to_access_bytes(self, word: u32) -> Option<u64> {
        to_structure_operation(self.to_fixed_bits()).map(|operation| {
            let layout = to_layout(word, operation.form);
            (layout.count * layout.element_bytes) as u64
        })
    }
}

/// Each combination of the choices the instruction has, with the behavior of a chip without Advanced SIMD left to the
/// caller.
pub(crate) fn list_structure_behaviors(
    instruction: StructureInstruction,
) -> impl Iterator<Item = PreciseInstruction<Infallible>> {
    // A store of one byte never lies across a fault.
    let across: &[Option<StoreAcrossFault>] = if instruction.is_store()
        && instruction
            .to_access_bytes(instruction.to_fixed_bits().value)
            .is_some_and(|bytes| bytes > 1)
    {
        &[
            Some(StoreAcrossFault::WritesNothing),
            Some(StoreAcrossFault::WritesBytesBelowFault),
        ]
    } else {
        &[None]
    };
    [
        MisalignedStackPointer::Faults,
        MisalignedStackPointer::Accesses,
    ]
    .into_iter()
    .flat_map(move |misaligned_stack_pointer| {
        across.iter().flat_map(move |across_fault| {
            [
                FaultAddressTag::KeepsTopByte,
                FaultAddressTag::ClearsTopNibble,
            ]
            .into_iter()
            .map(move |fault_address_tag| PreciseInstruction::Structure {
                instruction,
                choices: StructureChoices {
                    misaligned_stack_pointer,
                    across_fault: *across_fault,
                    fault_address_tag,
                },
            })
        })
    })
}

#[cfg(test)]
#[path = "structure_tests.rs"]
mod tests;
