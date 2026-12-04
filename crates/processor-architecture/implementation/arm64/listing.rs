//! Every A64 instruction variant, made by `build.rs` from `list/a64-instructions.tsv`.

use core::convert::Infallible;

use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
use crate::encoding::fixed_bits;
use crate::encoding::{Field, FixedBits};
use crate::floating_point::Precision;
use crate::operand::{
    Indexing, Operand, OperandAccess, RegisterThirtyOne, RegisterWidth, Rotation, Signedness,
};

include!(concat!(env!("OUT_DIR"), "/instruction_list.rs"));

/// What the list says of one instruction variant.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct InstructionRecord {
    pub mnemonic: &'static str,
    pub fixed_bits: FixedBits,
    /// Bits the manual says should hold a value but that select no other instruction.
    pub should_be: FixedBits,
    /// The patterns of operand values inside the fixed bits that are unallocated: a word matching one is undefined.
    pub reserved: &'static [FixedBits],
    /// A word LLVM decodes as this variant.
    pub example: Option<u32>,
    /// In the order of the assembler syntax, then the fields it does not name.
    pub operands: &'static [Operand],
    pub class: InstructionClass,
    /// The Arm features LLVM requires: `&` for all of, `|` for any of.
    pub feature: &'static str,
    pub privilege: PrivilegeBehavior,
}

/// The group of the A64 encoding space, with cryptography, pointer authentication and memory tagging taken out.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum InstructionClass {
    DataProcessingImmediate,
    DataProcessingRegister,
    LoadsAndStores,
    BranchesExceptionsAndSystem,
    FloatingPoint,
    AdvancedSimd,
    Sve,
    Sme,
    Cryptography,
    PointerAuthentication,
    MemoryTagging,
}

/// How an instruction behaves at EL0 compared with higher exception levels.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub enum PrivilegeBehavior {
    Unprivileged,
    /// Undefined or trapped at EL0 whatever higher levels configure.
    TrapsAtEl0,
    /// What it does at EL0 depends on what higher levels configure.
    DependsOnPrivilegeLevel,
}

impl<LevelSpecific> Instruction<LevelSpecific> {
    /// Returns the same instruction as one every privilege level has, none for one only `LevelSpecific` has.
    pub const fn to_every_level(&self) -> Option<Instruction<Infallible>> {
        match self.to_list_index() {
            Some(index) => Some(LISTED_INSTRUCTIONS[index]),
            None if matches!(self, Self::MrsCtrEl0) => Some(Instruction::MrsCtrEl0),
            None => None,
        }
    }
}

/// What the list's feature column holds for an instruction every chip has.
const MANDATORY_FEATURE: &str = "base";

/// The [hint space](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/HINT--Hint-instruction-), whose encodings a chip without their feature executes as NOP.
const HINT_SPACE: FixedBits = FixedBits {
    mask: 0xFFFF_F01F,
    value: 0xD503_201F,
};

impl Instruction<Infallible> {
    /// None for the variants the list does not hold.
    pub const fn to_record(self) -> Option<&'static InstructionRecord> {
        match self.to_list_index() {
            Some(index) => Some(&RECORDS[index]),
            None => None,
        }
    }

    /// Whether a chip has the instruction only with a feature; MRS of CTR_EL0 is mandatory.
    pub fn is_optional(self) -> bool {
        self.to_record()
            .is_some_and(|record| record.feature != MANDATORY_FEATURE)
    }

    /// Whether a chip without the instruction's feature executes its word as NOP: a hint, or
    /// [RPRFM](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/RPRFM--Range-prefetch-memory-), whose
    /// encoding is otherwise a PRFM of an unallocated operation, which is a hint.
    pub fn is_executed_as_hint_without_feature(self) -> bool {
        self == Self::Rprfm
            || self.to_record().is_some_and(|record| {
                record.fixed_bits.mask & HINT_SPACE.mask == HINT_SPACE.mask
                    && HINT_SPACE.is_matching(record.fixed_bits.value)
            })
    }
}

verus! {

/// What the list says of a variant's encoding that one step of it reads.
#[derive(Clone, Copy)]
pub struct ListedEncoding {
    pub fixed_bits: FixedBits,
    /// The patterns of operand values inside the fixed bits that are unallocated: a word matching one is undefined.
    pub reserved: &'static [FixedBits],
    /// In the order of the assembler syntax, then the fields it does not name.
    pub operands: &'static [Operand],
    /// The fixed bits of the variants that take precedence over this one: Arm's encoding of each lies inside this
    /// one's, so a word holding them is that variant's.
    pub preceding: &'static [FixedBits],
}

/// The slice whose view is the values.
pub open spec fn slice_of<T>(values: Seq<T>) -> &'static [T] {
    choose|slice: &'static [T]| slice@ == values
}

/// A slice is the one `slice_of` gives for its view, as two slices with one view are one slice.
pub proof fn lemma_slice_of<T>(slice: &'static [T])
    ensures
        slice_of(slice@) == slice,
{
}

/// The operand with each slice it holds written as the one `slice_of` gives for its view, as the list's
/// specification writes it.
pub open spec fn canonical_operand(operand: Operand) -> Operand {
    match operand {
        Operand::SplitImmediate(fields) => Operand::SplitImmediate(slice_of(fields@)),
        Operand::ProgramCounterOffset { fields, scale } => Operand::ProgramCounterOffset { fields: slice_of(fields@), scale },
        Operand::SplitAddressOffset { fields, scale } => Operand::SplitAddressOffset { fields: slice_of(fields@), scale },
        _ => operand,
    }
}

/// The fields of an operand that holds a slice of them, none for any other.
pub open spec fn operand_fields(operand: Operand) -> Seq<Field> {
    match operand {
        Operand::SplitImmediate(fields) => fields@,
        Operand::ProgramCounterOffset { fields, .. } => fields@,
        Operand::SplitAddressOffset { fields, .. } => fields@,
        _ => Seq::empty(),
    }
}

/// Every operand is its canonical one.
pub proof fn lemma_canonical_operands(operands: Seq<Operand>)
    ensures
        forall|index: int| canonical_operand(#[trigger] operands[index]) == operands[index],
{
    assert forall|index: int| canonical_operand(#[trigger] operands[index]) == operands[index] by {
        match operands[index] {
            Operand::SplitImmediate(fields) => lemma_slice_of(fields),
            Operand::ProgramCounterOffset { fields, .. } => lemma_slice_of(fields),
            Operand::SplitAddressOffset { fields, .. } => lemma_slice_of(fields),
            _ => {},
        }
    }
}

/// A property of every listed variant with its fixed bits, and of MRS of CTR_EL0 with its own, holds of every
/// instruction every level has with its fixed bits.
pub proof fn lemma_every_instruction(
    property: spec_fn(Instruction<Infallible>, FixedBits) -> bool,
    instruction: Instruction<Infallible>,
)
    requires
        holds_of_every_listed(property),
        property(Instruction::MrsCtrEl0, fixed_bits(Instruction::<Infallible>::MrsCtrEl0)),
        !(instruction is LevelSpecific),
    ensures
        property(instruction, fixed_bits(instruction)),
{
    if !(instruction is MrsCtrEl0) {
        lemma_every_listed(property, instruction);
    }
}

} // verus!
