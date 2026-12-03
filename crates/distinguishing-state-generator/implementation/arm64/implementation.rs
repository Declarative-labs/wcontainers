//! A generator of ARM64 states that forms every combination of the critical values of an instruction's operands,
//! except where the other operands' values already decide what a value could change, for every known behavior and
//! every flag the instruction may write: there that operand takes one value, or each of its values once.
//!
//! Register numbers are chosen together, not in every combination: first every register operand names a register of
//! its own, and only there do the other operands take every combination; then each operand names each special
//! register (the zero register or stack pointer, the link register, the vector register and the predicate holding
//! zero) while the others keep their own, and each two operands of one kind name the same register, an ordinary one and
//! each special one.
//! Under those numbers the values, controls and written state take each of their values once, beside each other.
//!
//! By what the values mean, an operand's value cannot change the outcome when:
//! - the word is undefined: a reserved operand value makes it so whatever the rest hold, so every operand but the
//!   register numbers, the fields and the flags takes one value (the flags, with the condition, choose the path before
//!   the fields are chosen, so they take every value there too);
//! - the value only moves where the access or the code lies, or the access faults whatever is stored: any access but
//!   the one at the lower page's start, untagged, on a page it may read and write, and any instruction at its page's
//!   end; there every field, every register's value, the flags and what memory holds take one value, but not the
//!   offset an access adds to its base, which is where it lies, and a store that faults part-way keeps every value
//!   of its data and of memory, since what it writes below the fault depends on them;
//! - the state does not hold it, so that changing it leaves the state as it was: a register's value given to the zero
//!   register, to the base of an access, or to a register a later operand names again;
//! - the condition and the flags only choose which path the instruction takes: each path takes every value of its
//!   sources at one condition and flags, the first in order where it holds and the first where it fails, and every
//!   other condition and flags take one value of each source, a different one for each (the source of rank r its
//!   value r + 1), and of FPCR and FPSR;
//! - a source is a NaN or an infinity in every lane it gives a result of its own: no result is rounded, so the rounding
//!   mode takes one value, and without a subnormal lane in any source nothing is flushed, so the flush controls do too.
//!   The sources are the scalar floating-point values, the Advanced SIMD lanes and elements of the kinds rounded lane
//!   by lane (floating point, grouped, addend, converted and estimate: not pairs or BFloat16), and the floating-point
//!   kinds of the domain's `sve_remaining`;
//! - a page the access does not reach: its permission takes one value.
//!
//! A floating-point source of an SVE instruction whose size field sizes its elements takes only the values of that size:
//! the domain gives each size's values, and those of another size are bits the instruction does not read as its own.
//!
//! Where an SVE access is moved, its predicate chooses which elements reach which page and its offset only where the
//! base lies, so the two take each of their values once beside each other. The offsets or addresses a vector gives
//! each element of a gather, scatter or prefetch are its offset, and so is FFR before a first-fault or non-fault load,
//! which only chooses which elements it keeps.
//!
//! A predicate of an SVE instruction that leaves some element inactive only chooses which elements it computes: only
//! where every element is active do the values, controls and written state take every combination; under any other
//! predicate they take each of their values once.
//!
//! A source the instruction is documented not to read on a path (the register a conditional select does not select,
//! what a conditional compare compares where its condition fails, with FPCR) is not decided by that: a wrong model
//! could read it, and raise a flag on a signaling NaN or fault on an address, so on that path's first condition and
//! flags it takes each of its values once. The immediate fields such a path does not read take one value.
//!
//! FPSR before an instruction takes no flag and every flag with each control; each flag alone takes FPCR's first
//! value, since the instruction only adds flags to it.
//!
//! An MRS or MSR reaches the one register its encoding names: each other register the state holds takes each of its
//! values once, and an MSR (immediate) likewise varies only the PSTATE control it writes.
//!
//! An operand that takes one value takes its second, which is not zero, but its first for the pattern in memory, FPCR,
//! a page's permission and a comparand. Where operands take each of their values once, what their values decide of the
//! later ones (a source that is a NaN or an infinity, or subnormal, and FPCR's first value) is read from the first of
//! each.
//!
//! The states come grouped by what their data pages hold and allow, so that consecutive states differ in as few bytes
//! and permissions as they can; every state is one the chip can hold.

#![no_std]

extern crate alloc;

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;
use core::convert::Infallible;
use core::ops::ControlFlow;

use wcontainers_distinguishing_state_generator::DistinguishingStateGenerator;
use wcontainers_instruction_input_domain::InstructionInputDomain;
use wcontainers_instruction_input_domain_arm64::advanced_simd::{self, SimdRole};
use wcontainers_instruction_input_domain_arm64::sve_remaining;
use wcontainers_instruction_input_domain_arm64::{
    AccessPlacement, Arm64InputDomain, CodePlacement, DataPage, OperandType, OperandValue,
    encode_word,
};
use wcontainers_processor_architecture::ExecutionState;
use wcontainers_processor_architecture_arm64::encoding::{Field, FixedBits};
use wcontainers_processor_architecture_arm64::floating_point::{
    FLUSH_HALF_TO_ZERO, FLUSH_TO_ZERO, FloatingPointOperation, Precision, ROUNDING_MODE_BITS,
    ROUNDING_MODE_SHIFT,
};
use wcontainers_processor_architecture_arm64::integer::IntegerOperation;
use wcontainers_processor_architecture_arm64::load_store::Transfer;
use wcontainers_processor_architecture_arm64::load_store::scalable_access::{
    AccessKind, Offset, RM, to_scalable_access,
};
use wcontainers_processor_architecture_arm64::load_store::scalable_element_access::{
    Addressing, IMMEDIATE4, IMMEDIATE5, to_element_access,
};
use wcontainers_processor_architecture_arm64::operand::Operand;
use wcontainers_processor_architecture_arm64::scalable::is_unallocated;
use wcontainers_processor_architecture_arm64::system_instruction::{
    to_system_instruction_bytes, to_written_process_state_control,
};
use wcontainers_processor_architecture_arm64::system_register::{
    HeldRegister, SystemRegisterAccess, to_system_register_access,
};
use wcontainers_processor_architecture_arm64::{
    Arm64, CONDITIONS, DataAccess, DocumentedOperation, Instruction, InstructionFetch,
    LoadStoreInstruction, PagePermission, StructureInstruction, User, to_documented_operation,
};

/// Where the top byte of an address starts, which TBI0 leaves out of translation.
const ADDRESS_TAG_BITS_SHIFT: u32 = u64::BITS - u8::BITS;

#[derive(Clone, Copy, Default, Debug)]
pub struct CriticalValueCut {
    domain: Arm64InputDomain,
}

impl CriticalValueCut {
    pub const fn new(domain: Arm64InputDomain) -> Self {
        Self { domain }
    }

    /// Every state the generator makes for the instruction, in the order a run takes them, with its operands in the
    /// domain's order. Every state is one a chip can hold: the domain gives FPCR only bits the Neoverse V2, which holds
    /// the fewest of the known chips, holds.
    pub fn generate_states_with_operands(
        &self,
        instruction: Instruction<Infallible>,
    ) -> impl Iterator<Item = (Vec<OperandValue>, ExecutionState<'static, Arm64<User>>)> + use<>
    {
        let domain = self.domain;
        self.generate_operands_within(instruction, usize::MAX)
            .into_iter()
            .flatten()
            .map(move |operands| {
                let state = domain.build_state(instruction, &operands);
                (operands, state)
            })
    }

    /// The operands of every state, each in the domain's order, grouped by what the data pages hold and allow, as
    /// [`Self::generate_states_with_operands`] gives them, where the instruction has at most `bound` states. Where it
    /// has more, the walk stops at the first state past the bound and makes none of the rest: it gives
    /// [`BeyondBound`] with `bound + 1` states made.
    pub fn generate_operands_within(
        &self,
        instruction: Instruction<Infallible>,
        bound: usize,
    ) -> Result<Vec<Vec<OperandValue>>, BeyondBound> {
        let cut = Cut::new(self.domain, instruction);
        let mut walk = Walk {
            chosen: vec![0; cut.types.len()],
            pending: Vec::new(),
            all: Vec::new(),
            bound,
        };
        for (number, assignment) in cut.register_assignments.iter().enumerate() {
            for &(operand, value) in assignment {
                walk.chosen[operand] = value;
            }
            let facts = Facts {
                register_representative: number == 0,
                ..Facts::UNKNOWN
            };
            if cut
                .descend(cut.register_operands, facts, &mut walk)
                .is_break()
            {
                return Err(BeyondBound {
                    made: walk.all.len(),
                });
            }
        }
        let mut all = walk.all;
        all.sort_by_key(|chosen| {
            cut.layout
                .iter()
                .map(|operand| chosen[*operand])
                .collect::<Vec<_>>()
        });
        Ok(all
            .into_iter()
            .map(|chosen| {
                chosen
                    .iter()
                    .zip(&cut.values)
                    .map(|(value, values)| values[*value])
                    .collect()
            })
            .collect())
    }
}

/// A walk that stopped past its bound: how many states it made, which is one more than the bound.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct BeyondBound {
    pub made: usize,
}

/// Where a walk of the operands is: the value chosen of each operand, the operands taking each of their values once
/// that wait for the end of the walk, the states made so far, and how many it may make before it stops.
struct Walk {
    chosen: Vec<usize>,
    pending: Vec<(usize, Vec<usize>)>,
    all: Vec<Vec<usize>>,
    bound: usize,
}

impl DistinguishingStateGenerator<Arm64<User>> for CriticalValueCut {
    // The states come from a method that returns `impl Iterator`, a type no name reaches, so they are boxed.
    type States<'generator>
        = Box<dyn Iterator<Item = ExecutionState<'static, Arm64<User>>> + 'generator>
    where
        Self: 'generator;

    fn generate_states(&self, instruction: Instruction<Infallible>) -> Self::States<'_> {
        Box::new(
            self.generate_states_with_operands(instruction)
                .map(|(_, state)| state),
        )
    }
}

/// How an operand takes its values, given the operands chosen before it.
enum Allowed {
    /// Each value with every combination of the later operands' values.
    Every(Vec<usize>),
    /// Each value once, beside the other operands that take each of theirs once: as many states as the longest list.
    EachOnce(Vec<usize>),
}

/// The kinds of operand, in the order the generator chooses them, so that each decides what the later ones take.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Group {
    Register,
    /// The field that names the system register an MRS or MSR reaches, or the operation SYS does, which decides what
    /// else it reads.
    Selector,
    Placement,
    /// The field that names a condition, which with the flags decides what the instruction reads.
    Condition,
    Flags,
    Field,
    /// The value of an SVE predicate, which decides which elements the instruction computes.
    Predicate,
    Data,
    Control,
    Written,
}

const GROUPS: [Group; 10] = [
    Group::Register,
    Group::Selector,
    Group::Placement,
    Group::Condition,
    Group::Flags,
    Group::Field,
    Group::Predicate,
    Group::Data,
    Group::Control,
    Group::Written,
];

/// The group of an operand, the field naming a condition aside.
/// The field that encodes a register number operand; none for any other operand.
const fn to_register_field(operand_type: OperandType) -> Option<Field> {
    match operand_type {
        OperandType::RegisterNumber(field)
        | OperandType::VectorRegisterNumber(field)
        | OperandType::PredicateRegisterNumber(field)
        | OperandType::ScalableVectorNumber { field, .. }
        | OperandType::PredicateNumber(field)
        | OperandType::VectorListNumber(field) => Some(field),
        _ => None,
    }
}

const fn to_group(operand_type: OperandType) -> Group {
    match operand_type {
        OperandType::RegisterNumber(_)
        | OperandType::VectorRegisterNumber(_)
        | OperandType::PredicateRegisterNumber(_)
        | OperandType::ScalableVectorNumber { .. }
        | OperandType::PredicateNumber(_)
        | OperandType::VectorListNumber(_) => Group::Register,
        OperandType::ScalablePredicateValue(_) => Group::Predicate,
        OperandType::AccessPlacement
        | OperandType::ScalableStructurePlacement
        | OperandType::ElementPlacement
        | OperandType::AddressTag
        | OperandType::DataPagePermission(_)
        | OperandType::CodePlacement => Group::Placement,
        OperandType::UnsignedImmediate(_)
        | OperandType::SignedImmediate(_)
        | OperandType::ShiftAmount { .. }
        | OperandType::BitmaskImmediate(_)
        | OperandType::ProgramCounterOffset(_)
        | OperandType::SplitImmediate(_)
        | OperandType::Pattern(_)
        | OperandType::EveryValue(_)
        | OperandType::Word(_) => Group::Field,
        OperandType::ConditionFlags => Group::Flags,
        OperandType::RegisterValue { .. }
        | OperandType::Address { .. }
        | OperandType::ImplicitAddress(_)
        | OperandType::FloatingPointValue { .. }
        | OperandType::ConvertedInteger { .. }
        | OperandType::ConvertedFloatingPoint { .. }
        | OperandType::Comparand { .. }
        | OperandType::SoftwareThreadId
        | OperandType::ProcessStateControl(_)
        | OperandType::VectorValue { .. }
        | OperandType::GoverningPredicate(_)
        | OperandType::PredicateValue(_)
        | OperandType::NextVectorValue(_)
        | OperandType::ShiftAmountVector(_)
        | OperandType::RegisterBound(_)
        | OperandType::RegisterNearSaturation(_)
        | OperandType::FirstFaultValue
        | OperandType::ScalableVectorValue { .. }
        | OperandType::ElementOffsets { .. }
        | OperandType::ElementAddresses { .. }
        | OperandType::ListedVectorValue { .. } => Group::Data,
        OperandType::SystemRegister(_) => Group::Selector,
        OperandType::FloatingPointControl(_) => Group::Control,
        OperandType::StatusFlags
        | OperandType::WrittenConditionFlags
        | OperandType::MemoryFill
        | OperandType::WrittenFirstFault => Group::Written,
        OperandType::AdvancedSimd(operand) => match operand.to_role() {
            SimdRole::Field => Group::Field,
            SimdRole::Data => Group::Data,
            SimdRole::Written => Group::Written,
        },
        OperandType::Remaining(operand) => match operand.to_role() {
            SimdRole::Field => Group::Field,
            SimdRole::Data => Group::Data,
            SimdRole::Written => Group::Written,
        },
    }
}

/// Which of its sources (register values and immediates, in the syntax's order) an instruction with a condition reads.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Selection {
    /// Every one whatever its condition.
    Always,
    /// The first when its condition holds, the second when it fails.
    OneOfTwo,
    /// The two it compares when its condition holds, the third, the flags it sets instead, when it fails.
    ComparesWhenHolding,
}

/// The rank of the flags a conditional compare sets where its condition fails among its sources.
const FLAGS_SOURCE: usize = 2;

/// What the operands chosen so far decide about the rest.
#[derive(Clone, Copy, Debug)]
struct Facts {
    /// The operands whose value the state holds, one bit each.
    held: u64,
    moved: bool,
    partial_store: bool,
    word: u32,
    undefined: bool,
    condition_holds: Option<bool>,
    /// Whether the condition and the flags are the first where the condition holds or the first where it fails, or
    /// the instruction has no condition, so that its sources take every value.
    path_representative: bool,
    nonfinite_source: bool,
    subnormal_source: bool,
    first_control: bool,
    /// Whether every register operand names a register of its own, the one choice of register numbers under which the
    /// other operands take every combination.
    register_representative: bool,
    /// Whether some predicate leaves an element of the instruction inactive. One the state does not hold is named
    /// again by a later operand, a register choice under which every value is taken once anyway.
    partial_predicate: bool,
}

impl Facts {
    const UNKNOWN: Self = Self {
        held: u64::MAX,
        moved: false,
        partial_store: false,
        word: 0,
        undefined: false,
        condition_holds: None,
        path_representative: true,
        nonfinite_source: false,
        subnormal_source: false,
        first_control: true,
        register_representative: true,
        partial_predicate: false,
    };
}

struct Cut {
    domain: Arm64InputDomain,
    instruction: Instruction<Infallible>,
    types: Vec<OperandType>,
    values: Vec<Vec<OperandValue>>,
    groups: Vec<Group>,
    /// Each operand's index, by group and then in the domain's order.
    order: Vec<usize>,
    /// Each operand's rank among the sources a condition selects from, none for every other operand.
    sources: Vec<Option<usize>>,
    selection: Selection,
    writes_memory: bool,
    /// The fields of the offset an access adds to its base, an immediate or a register with its extension.
    addressing: Vec<Field>,
    reserved: &'static [FixedBits],
    /// The reserved patterns that the fixed bits and the register numbers alone decide.
    register_reserved: Vec<FixedBits>,
    /// The register operands, which come first in `order`.
    register_operands: usize,
    /// Each choice of register numbers: the value of each register operand; the first names a register of its own
    /// for every operand. There is always one, which names nothing where there is no register operand.
    register_assignments: Vec<Vec<(usize, usize)>>,
    /// The operands that set what the data pages and the code page hold and allow, the order's key.
    layout: Vec<usize>,
}

impl Cut {
    fn new(domain: Arm64InputDomain, instruction: Instruction<Infallible>) -> Self {
        let types: Vec<OperandType> = domain.list_operand_types(instruction).collect();
        assert!(
            types.len() <= u64::BITS as usize,
            "{instruction:?} has too many operands"
        );
        let values: Vec<Vec<OperandValue>> = types
            .iter()
            .map(|operand_type| {
                let mut values: Vec<OperandValue> =
                    domain.generate_critical_values(*operand_type).collect();
                for number in domain.generate_distinct_register_numbers(*operand_type) {
                    if !values.contains(&number) {
                        values.push(number);
                    }
                }
                values
            })
            .collect();
        let selection = match to_documented_operation(instruction) {
            Some(
                DocumentedOperation::Integer(IntegerOperation::ConditionalSelect(_))
                | DocumentedOperation::FloatingPoint(FloatingPointOperation::ConditionalSelect),
            ) => Selection::OneOfTwo,
            Some(
                DocumentedOperation::Integer(IntegerOperation::ConditionalCompare(_))
                | DocumentedOperation::FloatingPoint(FloatingPointOperation::ConditionalCompare {
                    ..
                }),
            ) => Selection::ComparesWhenHolding,
            _ => Selection::Always,
        };
        let record = instruction.to_record();
        let condition = record.and_then(|record| {
            record.operands.iter().find_map(|operand| match *operand {
                Operand::Condition(field) => Some(field),
                _ => None,
            })
        });
        let groups: Vec<Group> = types
            .iter()
            .map(|operand_type| match *operand_type {
                OperandType::UnsignedImmediate(field) if Some(field) == condition => {
                    Group::Condition
                }
                other => to_group(other),
            })
            .collect();
        let mut order: Vec<usize> = (0..types.len()).collect();
        order.sort_by_key(|index| groups[*index]);
        let mut rank = 0;
        let sources = types
            .iter()
            .zip(&groups)
            .map(|(operand_type, group)| {
                let source = matches!(
                    operand_type,
                    OperandType::RegisterValue { .. }
                        | OperandType::Address { .. }
                        | OperandType::FloatingPointValue { .. }
                        | OperandType::UnsignedImmediate(_)
                        | OperandType::SignedImmediate(_)
                ) && *group != Group::Condition;
                source.then(|| {
                    rank += 1;
                    rank - 1
                })
            })
            .collect();
        let structure = StructureInstruction::new(instruction);
        let writes_memory = LoadStoreInstruction::new(instruction).is_some_and(|load_store| {
            matches!(
                load_store.to_operation().transfer,
                Transfer::Store
                    | Transfer::StoreExclusive
                    | Transfer::Atomic(_)
                    | Transfer::CompareAndSwapPair
            )
        }) || to_scalable_access(instruction)
            .is_some_and(|access| access.kind == AccessKind::Store)
            || to_element_access(instruction)
                .is_some_and(|access| access.kind == AccessKind::Store)
            || structure.is_some_and(StructureInstruction::is_store)
            || wcontainers_processor_architecture_arm64::memory_tagging::TagAccessInstruction::new(
                instruction,
            )
            .is_some_and(|access| access.writes_data());
        // A structure's register post-index is the offset it writes back.
        let structure_offset = structure
            .filter(|structure| structure.has_register_offset())
            .map(|_| wcontainers_processor_architecture_arm64::encoding::RM);
        let mut addressing = record.map_or(Vec::new(), |record| {
            record
                .operands
                .iter()
                .flat_map(|operand| match *operand {
                    Operand::AddressOffset { field, .. } => vec![field],
                    Operand::SplitAddressOffset { fields, .. } => fields.to_vec(),
                    Operand::RegisterOffset {
                        number,
                        signed,
                        doubleword,
                        shift,
                    } => [Some(number), signed, doubleword, Some(shift)]
                        .into_iter()
                        .flatten()
                        .collect(),
                    _ => Vec::new(),
                })
                .chain(structure_offset)
                .collect()
        });
        // An SVE access's offset: its register or its immediate's fields.
        if let Some(access) = to_scalable_access(instruction) {
            match access.offset {
                Offset::Register => addressing.push(RM),
                Offset::Immediate { fields, .. } => addressing.extend(fields.iter().copied()),
            }
        }
        if let Some(access) = to_element_access(instruction) {
            match access.addressing {
                Addressing::ScalarPlusScalar | Addressing::VectorPlusScalar => addressing.push(RM),
                Addressing::ScalarPlusImmediate => addressing.push(IMMEDIATE4),
                Addressing::ScalarPlusVector { extension, .. } => addressing.extend(extension),
                Addressing::VectorPlusImmediate => addressing.push(IMMEDIATE5),
            }
        }
        let register_operands = groups
            .iter()
            .filter(|group| **group == Group::Register)
            .count();
        let reserved = record.map_or(&[][..], |record| record.reserved);
        let register_bits = types
            .iter()
            .filter_map(|operand_type| to_register_field(*operand_type))
            .fold(instruction.to_fixed_bits().mask, |bits, field| {
                bits | field.to_bits(u32::MAX)
            });
        let register_reserved = reserved
            .iter()
            .filter(|pattern| pattern.mask & !register_bits == 0)
            .copied()
            .collect();
        let register_assignments = to_register_assignments(domain, &types, &values);
        let layout = [
            OperandType::DataPagePermission(DataPage::Lower),
            OperandType::DataPagePermission(DataPage::Upper),
            OperandType::MemoryFill,
            OperandType::CodePlacement,
        ]
        .into_iter()
        .filter_map(|wanted| {
            types
                .iter()
                .position(|operand_type| *operand_type == wanted)
        })
        .collect();
        Self {
            domain,
            instruction,
            types,
            values,
            groups,
            order,
            sources,
            selection,
            writes_memory,
            addressing,
            reserved,
            register_reserved,
            register_operands,
            register_assignments,
            layout,
        }
    }

    /// Chooses the operands from `depth` in the order on; at the end, makes one state for each row of the operands
    /// that take each value once, each operand's values in turn from its own place in the rows. Stops at the first
    /// state past the walk's bound.
    fn descend(&self, depth: usize, facts: Facts, walk: &mut Walk) -> ControlFlow<()> {
        let Some(&index) = self.order.get(depth) else {
            let rows = walk
                .pending
                .iter()
                .map(|(_, values)| values.len())
                .max()
                .unwrap_or(1);
            for row in 0..rows {
                for (place, (operand, values)) in walk.pending.iter().enumerate() {
                    walk.chosen[*operand] = values[(row + place) % values.len()];
                }
                walk.all.push(walk.chosen.clone());
                if walk.all.len() > walk.bound {
                    return ControlFlow::Break(());
                }
            }
            for (operand, values) in walk.pending.iter() {
                walk.chosen[*operand] = values[0];
            }
            return ControlFlow::Continue(());
        };
        let group = self.groups[index];
        // What the groups chosen since the last operand's own decide; nothing where it is of this group.
        let facts = match depth.checked_sub(1) {
            Some(last) => self.learn(facts, self.groups[self.order[last]], group, &walk.chosen),
            None => facts,
        };
        match self.allow(index, &walk.chosen, facts) {
            Allowed::Every(values) => {
                for value in values {
                    walk.chosen[index] = value;
                    self.descend(depth + 1, facts, walk)?;
                }
            }
            Allowed::EachOnce(values) => {
                walk.chosen[index] = values[0];
                walk.pending.push((index, values));
                self.descend(depth + 1, facts, walk)?;
                walk.pending.pop();
            }
        }
        ControlFlow::Continue(())
    }

    /// What the groups from `from` up to but not including `to` decide, once each of their operands is chosen.
    fn learn(&self, mut facts: Facts, from: Group, to: Group, chosen: &[usize]) -> Facts {
        for group in GROUPS
            .into_iter()
            .filter(|group| (from..to).contains(group))
        {
            match group {
                Group::Register => {
                    facts.held = self.find_held(chosen);
                    // A pattern the register numbers alone decide makes the word undefined before any later operand.
                    let word = encode_word(
                        self.instruction,
                        (0..self.types.len())
                            .filter(|index| self.groups[*index] == Group::Register)
                            .map(|index| (self.types[index], self.values[index][chosen[index]])),
                    );
                    facts.undefined |= self
                        .register_reserved
                        .iter()
                        .any(|pattern| pattern.is_matching(word));
                }
                Group::Placement => {
                    let placement = self.find(chosen, is_placement);
                    let page = |page| {
                        self.find(chosen, |operand_type| {
                            operand_type == OperandType::DataPagePermission(page)
                        })
                    };
                    let tag = self.find(chosen, |operand_type| {
                        operand_type == OperandType::AddressTag
                    });
                    let code = self.find(chosen, |operand_type| {
                        operand_type == OperandType::CodePlacement
                    });
                    let read_write = Some(OperandValue::PagePermission(PagePermission::Mapped {
                        data_access: DataAccess::ReadWrite,
                        instruction_fetch: InstructionFetch::Forbidden,
                    }));
                    let plain = placement
                        == Some(OperandValue::AccessPlacement(
                            AccessPlacement::LowerPageStart,
                        ))
                        && matches!(tag, None | Some(OperandValue::Bits(0)))
                        && page(DataPage::Lower) == read_write;
                    facts.moved = (placement.is_some() && !plain)
                        || code == Some(OperandValue::CodePlacement(CodePlacement::PageEnd));
                    facts.partial_store = self.writes_memory
                        && matches!(
                            placement,
                            Some(OperandValue::AccessPlacement(
                                AccessPlacement::StraddlesBoundary
                                    | AccessPlacement::StraddlesInsideVector
                                    | AccessPlacement::StraddlesInsideElement,
                            ))
                        )
                        && page(DataPage::Lower) == read_write
                        && page(DataPage::Upper) != read_write;
                }
                Group::Field => {
                    facts.word = encode_word(
                        self.instruction,
                        (0..self.types.len())
                            .filter(|index| {
                                matches!(
                                    self.groups[*index],
                                    Group::Register | Group::Condition | Group::Field
                                )
                            })
                            .map(|index| (self.types[index], self.values[index][chosen[index]])),
                    );
                    facts.undefined |= self
                        .reserved
                        .iter()
                        .any(|pattern| pattern.is_matching(facts.word))
                        || is_unallocated(self.instruction, facts.word);
                }
                Group::Condition => {}
                // An encoding that is undefined or that EL1 traps decides the outcome whatever the state holds.
                Group::Selector => {
                    if let Some(OperandValue::Bits(field)) = self.find(chosen, |operand_type| {
                        matches!(operand_type, OperandType::SystemRegister(_))
                    }) && self.instruction == Instruction::Sys
                    {
                        // A SYS encoding that reaches no memory decides the outcome alone. A SYSL has no operand after
                        // its encoding, so no SYSL state reaches this group (MEASURED: an assertion here holds for every
                        // state of every instruction).
                        facts.undefined |= to_system_instruction_bytes(field as u32).is_none();
                    } else if let Some(OperandValue::Bits(field)) = self
                        .find(chosen, |operand_type| {
                            matches!(operand_type, OperandType::SystemRegister(_))
                        })
                    {
                        let write = self.instruction == Instruction::MsrRegister;
                        facts.undefined |= match to_system_register_access(field as u32) {
                            SystemRegisterAccess::Undefined | SystemRegisterAccess::Trapped => true,
                            SystemRegisterAccess::Fixed(_)
                            | SystemRegisterAccess::ReadOnlyZero
                            | SystemRegisterAccess::ReadTrapped
                            | SystemRegisterAccess::RandomNumber => write,
                            SystemRegisterAccess::Held(_) | SystemRegisterAccess::ReadsZero => {
                                false
                            }
                        };
                    }
                }
                Group::Flags => {
                    let flags = self.find(chosen, |operand_type| {
                        operand_type == OperandType::ConditionFlags
                    });
                    let condition = (0..self.types.len())
                        .find(|index| self.groups[*index] == Group::Condition)
                        .map(|index| (index, self.values[index][chosen[index]]));
                    facts.condition_holds = match (condition, flags) {
                        (
                            Some((_, OperandValue::Bits(condition))),
                            Some(OperandValue::ConditionFlags(flags)),
                        ) => Some(CONDITIONS[condition as usize].holds(flags)),
                        _ => None,
                    };
                    facts.path_representative = match (condition, facts.condition_holds) {
                        (Some((index, OperandValue::Bits(condition))), Some(holds))
                            if self.selection != Selection::Always =>
                        {
                            chosen[index] == 0
                                && chosen[self.flags_index()]
                                    == self.find_first_flags(condition, holds)
                        }
                        _ => true,
                    };
                }
                Group::Data => {
                    for (index, operand_type) in self.types.iter().enumerate() {
                        let (OperandType::FloatingPointValue { precision, .. }
                        | OperandType::ConvertedFloatingPoint { precision, .. }) = *operand_type
                        else {
                            continue;
                        };
                        let OperandValue::Bits(bits) = self.values[index][chosen[index]] else {
                            continue;
                        };
                        let exponent = to_biased_exponent(bits, precision);
                        let exponent_ones = (1 << precision.to_exponent_bits()) - 1;
                        let sign = 1 << (precision.to_bits() - 1);
                        facts.nonfinite_source |= exponent == exponent_ones;
                        // Subnormal: the exponent zero, and not a zero of either sign.
                        facts.subnormal_source |= exponent == 0 && bits & !sign != 0;
                    }
                    // An Advanced SIMD source whose every lane is a NaN or an infinity, at the lanes the word gives.
                    for (index, operand_type) in self.types.iter().enumerate() {
                        let OperandType::AdvancedSimd(operand) = *operand_type else {
                            continue;
                        };
                        let value = self.values[index][chosen[index]];
                        facts.nonfinite_source |=
                            advanced_simd::is_nonfinite(operand, value, facts.word);
                        facts.subnormal_source |=
                            advanced_simd::is_subnormal(operand, value, facts.word);
                    }
                    // The same of an operand of the SVE instructions of `sve_remaining` that has a kind of its own.
                    for (index, operand_type) in self.types.iter().enumerate() {
                        let OperandType::Remaining(operand) = *operand_type else {
                            continue;
                        };
                        let value = self.values[index][chosen[index]];
                        facts.nonfinite_source |=
                            sve_remaining::is_nonfinite(operand, value, facts.word);
                        facts.subnormal_source |=
                            sve_remaining::is_subnormal(operand, value, facts.word);
                    }
                }
                Group::Predicate => {
                    facts.partial_predicate =
                        self.types.iter().enumerate().any(|(index, operand_type)| {
                            matches!(operand_type, OperandType::ScalablePredicateValue(_))
                                && self.values[index][chosen[index]]
                                    != OperandValue::Bits(u64::from(u16::MAX))
                        });
                }
                Group::Control => {
                    facts.first_control = self
                        .groups
                        .iter()
                        .zip(chosen)
                        .all(|(group, value)| *group != Group::Control || *value == 0);
                }
                Group::Written => {}
            }
        }
        facts
    }

    /// The operands whose value reaches the state once the register numbers are chosen: changing the value of a source
    /// that does not leaves the state as it was. Every other operand counts as held.
    fn find_held(&self, chosen: &[usize]) -> u64 {
        let base: Vec<usize> = self
            .groups
            .iter()
            .zip(chosen)
            .map(|(group, value)| if *group == Group::Register { *value } else { 0 })
            .collect();
        let build = |choice: &[usize]| {
            let operands: Vec<OperandValue> = choice
                .iter()
                .zip(&self.values)
                .map(|(value, values)| values[*value])
                .collect();
            self.domain.build_state(self.instruction, &operands)
        };
        let unchanged = build(&base);
        let mut held = u64::MAX;
        for index in 0..self.types.len() {
            // A source with a second value to change it to.
            if self.groups[index] != Group::Data || self.values[index].get(1).is_none() {
                continue;
            }
            let mut changed = base.clone();
            changed[index] = 1;
            if build(&changed) == unchanged {
                held &= !(1 << index);
            }
        }
        held
    }

    fn find(&self, chosen: &[usize], wanted: impl Fn(OperandType) -> bool) -> Option<OperandValue> {
        self.types
            .iter()
            .position(|operand_type| wanted(*operand_type))
            .map(|index| self.values[index][chosen[index]])
    }

    /// How the operand takes its values, given the operands chosen before it.
    fn allow(&self, index: usize, chosen: &[usize], facts: Facts) -> Allowed {
        let group = self.groups[index];
        let every: Vec<usize> = (0..self.values[index].len()).collect();
        // A source the path does not read, and the FPCR it would read with, take every value that would matter if a
        // model read them, on the path's first condition and flags.
        if facts.path_representative && !facts.undefined {
            let unread_source = group == Group::Data
                && !self.is_read(index, facts)
                && facts.held & (1 << index) != 0;
            let unread_control = group == Group::Control && !self.compares(facts);
            if unread_source || unread_control {
                return Allowed::EachOnce(every);
            }
        }
        // An MRS or MSR reads or writes one register: the others the state holds take each value once.
        if let Some(selected) = self.find(chosen, |operand_type| {
            matches!(operand_type, OperandType::SystemRegister(_))
        }) && let Some(held) = to_held_register(self.types[index])
        {
            let OperandValue::Bits(field) = selected else {
                return Allowed::Every(every);
            };
            let reached = to_system_register_access(field as u32);
            if facts.undefined {
                return Allowed::Every(vec![to_representative(self.types[index], every.len())]);
            }
            if reached != SystemRegisterAccess::Held(held) {
                return Allowed::EachOnce(every);
            }
            return Allowed::Every(every);
        }
        // An MSR (immediate) writes at most one PSTATE control: the others take each value once.
        if self.instruction == Instruction::MsrImmediate
            && let OperandType::ProcessStateControl(held) = self.types[index]
        {
            if facts.undefined {
                return Allowed::Every(vec![to_representative(self.types[index], every.len())]);
            }
            if to_written_process_state_control(facts.word) != Some(held) {
                return Allowed::EachOnce(every);
            }
            return Allowed::Every(every);
        }
        let values = self.allow_values(index, chosen, facts);
        let each_beside_the_rest = (!facts.register_representative || facts.partial_predicate)
            && matches!(group, Group::Data | Group::Control | Group::Written);
        let moved_access = facts.moved
            && (to_scalable_access(self.instruction).is_some()
                || to_element_access(self.instruction).is_some())
            && (group == Group::Predicate || self.is_addressing(self.types[index]));
        // Each register a structure store moves goes to bytes of its own, so the registers' combinations do not matter.
        let listed = matches!(self.types[index], OperandType::ListedVectorValue { .. });
        if listed || each_beside_the_rest || moved_access {
            Allowed::EachOnce(values)
        } else {
            Allowed::Every(values)
        }
    }

    /// Whether the instruction reads the operand on the path the condition and flags chose. The source a conditional
    /// select does not select counts as read: it is the one value list taken once beside the others, so each of its
    /// values once and every value give the same states (MEASURED: every instruction gives the same set of states).
    fn is_read(&self, index: usize, facts: Facts) -> bool {
        match (self.selection, facts.condition_holds, self.sources[index]) {
            (Selection::ComparesWhenHolding, Some(holds), rank) => {
                (rank == Some(FLAGS_SOURCE)) != holds || rank.is_none()
            }
            _ => true,
        }
    }

    /// Whether the instruction compares anything: a conditional compare where its condition fails compares nothing,
    /// so it reads no control.
    fn compares(&self, facts: Facts) -> bool {
        !(self.selection == Selection::ComparesWhenHolding && facts.condition_holds == Some(false))
    }

    /// The values the operand takes, given the operands chosen before it.
    fn allow_values(&self, index: usize, chosen: &[usize], facts: Facts) -> Vec<usize> {
        let operand_type = self.types[index];
        let count = self.values[index].len();
        let all = (0..count).collect();
        let one = vec![to_representative(operand_type, count)];
        let read = self.is_read(index, facts);
        let path_one = vec![self.to_source_representative(index)];
        // Off the representative path every one of these takes one value (each source a different one); a field that
        // is no source is in none of the instructions with a condition (MEASURED: every instruction gives the same set
        // of states either way).
        if !facts.path_representative
            && matches!(
                self.groups[index],
                Group::Field | Group::Data | Group::Control | Group::Written
            )
        {
            return path_one;
        }
        let compares = self.compares(facts);
        match self.groups[index] {
            Group::Register | Group::Condition | Group::Selector => all,
            Group::Predicate if facts.undefined => one,
            Group::Predicate => all,
            Group::Placement => {
                let placement = self.find(chosen, is_placement);
                let reaches_upper = matches!(
                    placement,
                    Some(OperandValue::AccessPlacement(
                        AccessPlacement::StraddlesBoundary
                            | AccessPlacement::StraddlesInsideVector
                            | AccessPlacement::StraddlesInsideElement
                            | AccessPlacement::UpperPageStart
                    ))
                );
                let reaches_lower = placement
                    != Some(OperandValue::AccessPlacement(
                        AccessPlacement::UpperPageStart,
                    ));
                // An address above those a program can use, but for its tag, faults at level 0 whatever its pages allow.
                let past_addressable = matches!(
                    self.find(chosen, |operand_type| operand_type == OperandType::AddressTag),
                    Some(OperandValue::Bits(high)) if high & !(u64::MAX << ADDRESS_TAG_BITS_SHIFT) != 0
                );
                match operand_type {
                    // A SYS encoding that reaches no memory.
                    _ if facts.undefined => one,
                    OperandType::DataPagePermission(_) if past_addressable => one,
                    OperandType::DataPagePermission(DataPage::Lower) if !reaches_lower => one,
                    OperandType::DataPagePermission(DataPage::Upper) if !reaches_upper => one,
                    _ => all,
                }
            }
            Group::Field if (facts.moved && !self.is_addressing(operand_type)) || !read => one,
            Group::Field => all,
            Group::Flags if facts.moved => one,
            Group::Flags => all,
            Group::Data => {
                let decided = facts.undefined
                    || (facts.moved && !facts.partial_store && !self.is_addressing(operand_type));
                if decided || facts.held & (1 << index) == 0 || !read {
                    one
                } else {
                    // Only the values whose lanes are those the word gives the operand.
                    let own: Vec<usize> = (0..count)
                        .filter(|value| {
                            self.domain.is_value_of_word(
                                self.instruction,
                                operand_type,
                                self.values[index][*value],
                                facts.word,
                            )
                        })
                        .collect();
                    if own.is_empty() { one } else { own }
                }
            }
            Group::Control if facts.undefined || !compares => one,
            Group::Control => (0..count)
                .filter(|value| {
                    let OperandValue::Bits(control) = self.values[index][*value] else {
                        return true;
                    };
                    let mode = (control >> ROUNDING_MODE_SHIFT) & ((1 << ROUNDING_MODE_BITS) - 1);
                    let flushes = control & FLUSH_TO_ZERO != 0 || control & FLUSH_HALF_TO_ZERO != 0;
                    let flushes_nothing = facts.nonfinite_source && !facts.subnormal_source;
                    (!facts.nonfinite_source || mode == 0)
                        && (!flushes_nothing || !flushes)
                        && self.domain.is_value_of_word(
                            self.instruction,
                            operand_type,
                            self.values[index][*value],
                            facts.word,
                        )
                })
                .collect(),
            Group::Written => match operand_type {
                _ if facts.undefined => one,
                OperandType::MemoryFill if facts.moved && !facts.partial_store => one,
                // No flag and every flag with every control; each flag alone with the first.
                OperandType::StatusFlags if !facts.first_control => vec![0, 1],
                _ => all,
            },
        }
    }

    fn flags_index(&self) -> usize {
        self.types
            .iter()
            .position(|operand_type| *operand_type == OperandType::ConditionFlags)
            .unwrap_or(0)
    }

    /// The first value of the flags where the condition holds, or where it fails.
    ///
    /// # Panics
    ///
    /// When no value of the flags gives the condition that outcome.
    fn find_first_flags(&self, condition: u64, holds: bool) -> usize {
        let first = self.values[self.flags_index()].iter().position(|flags| {
            matches!(flags, OperandValue::ConditionFlags(flags) if CONDITIONS[condition as usize].holds(*flags) == holds)
        });
        let Some(first) = first else {
            panic!("the flags give condition {condition} each outcome");
        };
        first
    }

    /// The value an operand takes off the representative path: the source of rank r takes value r + 1, so that two
    /// sources differ and none takes the first; every source has more values than its rank and one (MEASURED: a cap
    /// at the last value changes no state).
    fn to_source_representative(&self, index: usize) -> usize {
        let count = self.values[index].len();
        match self.sources[index] {
            Some(rank) => 1 + rank,
            None => to_representative(self.types[index], count),
        }
    }

    /// Whether the operand is part of the offset an access adds to its base.
    fn is_addressing(&self, operand_type: OperandType) -> bool {
        match operand_type {
            OperandType::UnsignedImmediate(field)
            | OperandType::SignedImmediate(field)
            | OperandType::RegisterValue { field, .. } => self.addressing.contains(&field),
            OperandType::SplitImmediate(fields) | OperandType::ProgramCounterOffset(fields) => {
                fields.iter().all(|field| self.addressing.contains(field))
            }
            OperandType::ElementOffsets { .. } | OperandType::ElementAddresses { .. } => true,
            OperandType::FirstFaultValue => {
                to_element_access(self.instruction).is_some_and(|access| access.suppresses_faults())
            }
            _ => false,
        }
    }
}

/// Each choice of register numbers, as the value of each register operand: first every operand names a register of
/// its own, then each names each special register of its kind while the others keep theirs, then each two of a kind
/// name one register, an ordinary one and each special one. Operands that encode one field name one register. The
/// kinds are the general-purpose, the vector and the predicate registers. An instruction with no register operand has
/// one choice, which names none.
///
/// # Panics
///
/// When an instruction names more registers of a kind than the domain gives distinct numbers, or when two operands that
/// encode one field take different register numbers.
fn to_register_assignments(
    domain: Arm64InputDomain,
    types: &[OperandType],
    values: &[Vec<OperandValue>],
) -> Vec<Vec<(usize, usize)>> {
    let field = |operand_type: OperandType| match operand_type {
        OperandType::RegisterNumber(field) => Some((field, RegisterKind::General)),
        OperandType::VectorRegisterNumber(field)
        | OperandType::ScalableVectorNumber { field, .. }
        | OperandType::VectorListNumber(field) => Some((field, RegisterKind::Vector)),
        OperandType::PredicateRegisterNumber(field) | OperandType::PredicateNumber(field) => {
            Some((field, RegisterKind::Predicate))
        }
        _ => None,
    };
    // The first operand of each field, with its kind, and each register operand with the place of its field there.
    let mut named: Vec<(usize, Field, RegisterKind)> = Vec::new();
    let mut places: Vec<(usize, usize)> = Vec::new();
    for (index, operand_type) in types.iter().enumerate() {
        let Some((field, kind)) = field(*operand_type) else {
            continue;
        };
        let place = match named.iter().position(|(_, other, _)| *other == field) {
            Some(place) => place,
            None => {
                named.push((index, field, kind));
                named.len() - 1
            }
        };
        places.push((index, place));
    }
    let distinct = |index: usize| -> Vec<OperandValue> {
        domain
            .generate_distinct_register_numbers(types[index])
            .collect()
    };
    let special = |index: usize| -> Vec<OperandValue> {
        values[index]
            .iter()
            .copied()
            .filter(|value| !distinct(index).contains(value))
            .collect()
    };
    let mut used = [0_usize; REGISTER_KINDS];
    let base: Vec<OperandValue> = named
        .iter()
        .map(|(index, _, kind)| {
            let own = distinct(*index);
            let place = &mut used[*kind as usize];
            let Some(number) = own.get(*place).copied() else {
                panic!("more registers of one kind than distinct numbers in {types:?}")
            };
            *place += 1;
            number
        })
        .collect();
    let mut assignments = vec![base.clone()];
    for (place, (index, _, _)) in named.iter().enumerate() {
        for number in special(*index) {
            let mut assignment = base.clone();
            assignment[place] = number;
            assignments.push(assignment);
        }
    }
    for (first, (index, _, kind)) in named.iter().enumerate() {
        for (second, (_, _, other)) in named.iter().enumerate().skip(first + 1) {
            if kind != other {
                continue;
            }
            for number in [base[first]].into_iter().chain(special(*index)) {
                let mut assignment = base.clone();
                assignment[first] = number;
                assignment[second] = number;
                assignments.push(assignment);
            }
        }
    }
    let mut unique: Vec<Vec<OperandValue>> = Vec::new();
    for assignment in assignments {
        if !unique.contains(&assignment) {
            unique.push(assignment);
        }
    }
    unique
        .into_iter()
        .map(|assignment| {
            places
                .iter()
                .map(|&(index, place)| {
                    let Some(value) = values[index]
                        .iter()
                        .position(|value| *value == assignment[place])
                    else {
                        panic!("operands that encode one field take the same register numbers in {types:?}")
                    };
                    (index, value)
                })
                .collect()
        })
        .collect()
}

/// Whether the operand places the access.
fn is_placement(operand_type: OperandType) -> bool {
    matches!(
        operand_type,
        OperandType::AccessPlacement
            | OperandType::ScalableStructurePlacement
            | OperandType::ElementPlacement
    )
}

/// The kinds of register an operand can name, each with its own numbers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RegisterKind {
    General,
    Vector,
    Predicate,
}

const REGISTER_KINDS: usize = 3;

/// The register of the state an operand of an MRS or MSR gives a value.
const fn to_held_register(operand_type: OperandType) -> Option<HeldRegister> {
    match operand_type {
        OperandType::ConditionFlags => Some(HeldRegister::ConditionFlags),
        OperandType::FloatingPointControl(_) => Some(HeldRegister::FloatingPointControl),
        OperandType::StatusFlags => Some(HeldRegister::FloatingPointStatus),
        OperandType::SoftwareThreadId => Some(HeldRegister::SoftwareThreadId),
        OperandType::ProcessStateControl(register) => Some(register),
        _ => None,
    }
}

/// The critical value an operand takes where its value cannot change the outcome: the second, which is not zero, but
/// the first for the pattern in memory, which tells addresses apart, for FPCR, for a page's permission (unmapped, so
/// that an access that should not reach it faults where it does), and for a comparand (equal, so that it stores).
fn to_representative(operand_type: OperandType, count: usize) -> usize {
    let wanted = match operand_type {
        OperandType::MemoryFill
        | OperandType::FloatingPointControl(_)
        | OperandType::DataPagePermission(_)
        | OperandType::Comparand { .. } => 0,
        _ => 1,
    };
    wanted.min(count - 1)
}

/// The biased exponent of a value of the precision.
const fn to_biased_exponent(bits: u64, precision: Precision) -> u64 {
    (bits >> precision.to_fraction_bits()) & ((1 << precision.to_exponent_bits()) - 1)
}
