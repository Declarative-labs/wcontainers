//! What the module documentation promises of the states, checked on every listed instruction's states: the FPCR bits a
//! chip holds, register numbers chosen together, an access that only moves, FPSR beside FPCR, a system register
//! encoding that decides the outcome alone, a condition that only chooses a path, a source that rounds nothing, a
//! predicate that leaves an element inactive, the one PSTATE control an MSR (immediate) writes, a moved SVE load, and
//! a page an access does not reach.

use std::collections::BTreeMap;
use std::convert::Infallible;

use wcontainers_distinguishing_state_generator_arm64::{BeyondBound, CriticalValueCut};
use wcontainers_instruction_input_domain::InstructionInputDomain;
use wcontainers_instruction_input_domain_arm64::advanced_simd::{
    LaneKind, LaneWidth, SimdOperand, SimdRole,
};
use wcontainers_instruction_input_domain_arm64::sve_remaining::{ElementValues, RemainingOperand};
use wcontainers_instruction_input_domain_arm64::{
    AccessPlacement, Arm64InputDomain, CodePlacement, DataPage, OperandType, OperandValue,
};
use wcontainers_processor_architecture::{ExecutionState, MemoryDelta, ProcessorArchitecture};
use wcontainers_processor_architecture_arm64::encoding::Field;
use wcontainers_processor_architecture_arm64::floating_point::Precision;
use wcontainers_processor_architecture_arm64::load_store::Transfer;
use wcontainers_processor_architecture_arm64::load_store::scalable_access::{
    AccessKind, to_scalable_access,
};
use wcontainers_processor_architecture_arm64::load_store::scalable_element_access::to_element_access;
use wcontainers_processor_architecture_arm64::operand::{Operand, RegisterThirtyOne};
use wcontainers_processor_architecture_arm64::scalable::is_unallocated;
use wcontainers_processor_architecture_arm64::system_instruction::to_system_instruction_bytes;
use wcontainers_processor_architecture_arm64::system_register::{
    HeldRegister, SystemRegisterAccess, to_system_register_access,
};
use wcontainers_processor_architecture_arm64::{
    Arm64, CONDITIONS, DataAccess, Instruction, InstructionClass, InstructionFetch,
    LoadStoreInstruction, PagePermission, User,
};

/// The operand types of the instruction and the operands of each of its states.
fn to_cases(instruction: Instruction<Infallible>) -> (Vec<OperandType>, Vec<Vec<OperandValue>>) {
    let types = Arm64InputDomain.list_operand_types(instruction).collect();
    let operands = CriticalValueCut::default()
        .generate_states_with_operands(instruction)
        .map(|(operands, _)| operands)
        .collect();
    (types, operands)
}

/// The word the state holds at its program counter, little-endian; none where memory does not hold all four bytes.
fn to_word(state: &ExecutionState<'static, Arm64<User>>) -> Option<u32> {
    let byte = |address: u64| {
        state
            .memory_mutations
            .iter()
            .rev()
            .find_map(|mutation| match mutation {
                MemoryDelta::ValueAssignment { start, bytes } => {
                    let offset = usize::try_from(address.checked_sub(*start)?).ok()?;
                    bytes.get(offset).copied()
                }
                MemoryDelta::PermissionAssignment { .. } => None,
            })
    };
    let program_counter = state.processor.program_counter;
    (0..4).try_fold(0, |word, offset: u64| {
        Some(word | u32::from(byte(program_counter.wrapping_add(offset))?) << (8 * offset))
    })
}

/// The word each state of the instruction holds at its program counter, keyed by its operands.
fn to_words(instruction: Instruction<Infallible>) -> BTreeMap<String, Option<u32>> {
    CriticalValueCut::default()
        .generate_states_with_operands(instruction)
        .map(|(operands, state)| (format!("{operands:?}"), to_word(&state)))
        .collect()
}

/// The states grouped by the operands `key` keeps, each group as the operands of its states.
fn group(
    operands: &[Vec<OperandValue>],
    key: impl Fn(usize) -> bool,
) -> BTreeMap<String, Vec<&Vec<OperandValue>>> {
    let mut groups: BTreeMap<String, Vec<&Vec<OperandValue>>> = BTreeMap::new();
    for state in operands {
        let kept: Vec<_> = state
            .iter()
            .enumerate()
            .filter(|(index, _)| key(*index))
            .map(|(_, value)| value)
            .collect();
        groups.entry(format!("{kept:?}")).or_default().push(state);
    }
    groups
}

/// How many values the operand takes among the states.
fn count_values(states: &[&Vec<OperandValue>], operand: usize) -> usize {
    let mut values: Vec<OperandValue> = Vec::new();
    for state in states {
        if !values.contains(&state[operand]) {
            values.push(state[operand]);
        }
    }
    values.len()
}

/// The kind of register a register number operand names, each with numbers of its own: the general-purpose, the
/// SIMD and floating-point (and SVE vector) and the SVE predicate registers; none for any other operand.
const fn to_register_kind(operand_type: OperandType) -> Option<u8> {
    match operand_type {
        OperandType::RegisterNumber(_) => Some(0),
        OperandType::VectorRegisterNumber(_)
        | OperandType::ScalableVectorNumber { .. }
        | OperandType::VectorListNumber(_) => Some(1),
        OperandType::PredicateRegisterNumber(_) | OperandType::PredicateNumber(_) => Some(2),
        _ => None,
    }
}

/// Whether every register number operand of the state names a register of its own: an ordinary one, another than any
/// other field's of its kind. Only under this first choice do the other operands take every combination.
fn is_first_register_choice(types: &[OperandType], state: &[OperandValue]) -> bool {
    let numbers: Vec<usize> = (0..types.len())
        .filter(|index| to_register_kind(types[*index]).is_some())
        .collect();
    numbers.iter().all(|index| {
        Arm64InputDomain
            .generate_distinct_register_numbers(types[*index])
            .any(|number| number == state[*index])
    }) && numbers.iter().all(|first| {
        numbers.iter().all(|second| {
            types[*first] == types[*second]
                || to_register_kind(types[*first]) != to_register_kind(types[*second])
                || state[*first] != state[*second]
        })
    })
}

/// The field a register number operand encodes; none for any other operand.
const fn to_register_number_field(operand_type: OperandType) -> Option<Field> {
    match operand_type {
        OperandType::RegisterNumber(field)
        | OperandType::VectorRegisterNumber(field)
        | OperandType::ScalableVectorNumber { field, .. }
        | OperandType::VectorListNumber(field)
        | OperandType::PredicateRegisterNumber(field)
        | OperandType::PredicateNumber(field) => Some(field),
        _ => None,
    }
}

/// No two register number operands of a listed instruction encode one field, so each register operand's number is
/// chosen alone.
#[test]
fn no_two_register_operands_of_an_instruction_encode_one_field() {
    let mut operands = 0;
    for instruction in Arm64::<User>::list_instructions() {
        let fields: Vec<Field> = Arm64InputDomain
            .list_operand_types(instruction)
            .filter_map(to_register_number_field)
            .collect();
        for (place, field) in fields.iter().enumerate() {
            assert!(
                !fields[place + 1..].contains(field),
                "{instruction:?}: {fields:?}"
            );
        }
        operands += fields.len();
    }
    assert!(operands > 0);
}

/// The bits of [FPCR](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/FPCR--Floating-point-Control-Register)
/// a Neoverse V2 holds: AHP (26), DN (25), FZ (24), RMode (23:22) and FZ16 (19).
const NEOVERSE_V2_FPCR_BITS: u64 = (1 << 26) | (1 << 25) | (1 << 24) | (0b11 << 22) | (1 << 19);

#[test]
fn every_state_s_fpcr_holds_only_bits_a_neoverse_v2_holds_and_each_of_them_somewhere() {
    let mut set = 0;
    for instruction in Arm64::<User>::list_instructions() {
        for (_, state) in CriticalValueCut::default().generate_states_with_operands(instruction) {
            let control = state.processor.floating_point_control;
            assert_eq!(control & !NEOVERSE_V2_FPCR_BITS, 0, "{instruction:?}");
            set |= control;
        }
    }
    assert_eq!(set, NEOVERSE_V2_FPCR_BITS);
}

/// Whether the generator only lets the operand take each of its values once where another register number than the
/// first choice is chosen: a register's value or a flag the instruction writes.
const fn is_decided_by_the_register_choice(operand_type: OperandType) -> bool {
    matches!(
        operand_type,
        OperandType::RegisterValue { .. } | OperandType::WrittenConditionFlags
    )
}

/// The operand types of the instructions whose register choice the next test reads: register numbers and values,
/// fields, and the flags they read and write.
const fn is_plain_integer(operand_type: OperandType) -> bool {
    matches!(
        operand_type,
        OperandType::RegisterNumber(_)
            | OperandType::RegisterValue { .. }
            | OperandType::UnsignedImmediate(_)
            | OperandType::SignedImmediate(_)
            | OperandType::ShiftAmount { .. }
            | OperandType::BitmaskImmediate(_)
            | OperandType::ConditionFlags
            | OperandType::WrittenConditionFlags
    )
}

/// The register numbers are chosen together: only where every register operand names a register of its own do the
/// register values and the written flags take every combination; under any other choice each takes each of its values
/// once, beside the others.
#[test]
fn only_the_first_register_choice_takes_every_combination_of_the_values() {
    let (mut first_groups, mut other_groups) = (0, 0);
    for instruction in Arm64::<User>::list_instructions() {
        let Some(record) = instruction.to_record() else {
            continue;
        };
        let conditional = record
            .operands
            .iter()
            .any(|operand| matches!(operand, Operand::Condition(_)));
        let (types, operands) = to_cases(instruction);
        let integer_class = matches!(
            record.class,
            InstructionClass::DataProcessingImmediate | InstructionClass::DataProcessingRegister
        );
        if !integer_class || conditional || !types.iter().all(|t| is_plain_integer(*t)) {
            continue;
        }
        for states in group(&operands, |index| {
            !is_decided_by_the_register_choice(types[index])
        })
        .values()
        {
            let own = is_first_register_choice(&types, states[0]);
            let counts: Vec<usize> = (0..types.len())
                .filter(|index| is_decided_by_the_register_choice(types[*index]))
                .map(|index| count_values(states, index))
                .collect();
            let product: usize = counts.iter().product();
            let longest = counts.iter().copied().max().unwrap_or(1);
            if product == longest {
                continue;
            }
            if own {
                first_groups += 1;
                assert_eq!(states.len(), product, "{instruction:?}: {counts:?}");
            } else {
                other_groups += 1;
                assert_eq!(states.len(), longest, "{instruction:?}: {counts:?}");
            }
        }
    }
    assert!(
        first_groups > 0 && other_groups > 0,
        "{first_groups} {other_groups}"
    );
}

/// What a page the access may read and write and no code runs from allows.
const READ_WRITE: OperandValue = OperandValue::PagePermission(PagePermission::Mapped {
    data_access: DataAccess::ReadWrite,
    instruction_fetch: InstructionFetch::Forbidden,
});

/// Whether the transfer writes memory.
const fn writes(transfer: Transfer) -> bool {
    matches!(
        transfer,
        Transfer::Store
            | Transfer::StoreExclusive
            | Transfer::Atomic(_)
            | Transfer::CompareAndSwapPair
    )
}

/// An access that only moves (any but the one at the lower page's start, untagged, on a page it may read and write, or
/// an instruction at its page's end) leaves what memory holds one value; a store that faults part-way (across the
/// boundary from a page it may write into one it may not) and an access that does not move keep every value of it,
/// in a defined word under the first register choice.
#[test]
fn memory_takes_one_value_only_under_an_access_that_only_moves() {
    let (mut moved, mut kept) = (0, 0);
    for instruction in Arm64::<User>::list_instructions() {
        let Some(load_store) = LoadStoreInstruction::new(instruction) else {
            continue;
        };
        let (types, operands) = to_cases(instruction);
        let find = |wanted: OperandType| types.iter().position(|t| *t == wanted);
        let (Some(fill), Some(placement)) = (
            find(OperandType::MemoryFill),
            find(OperandType::AccessPlacement),
        ) else {
            continue;
        };
        let (tag, code) = (
            find(OperandType::AddressTag),
            find(OperandType::CodePlacement),
        );
        let (lower, upper) = (
            find(OperandType::DataPagePermission(DataPage::Lower)),
            find(OperandType::DataPagePermission(DataPage::Upper)),
        );
        let words = to_words(instruction);
        let reserved = instruction
            .to_record()
            .map_or(&[][..], |record| record.reserved);
        let fills = Arm64InputDomain
            .generate_critical_values(OperandType::MemoryFill)
            .count();
        let store = writes(load_store.to_operation().transfer);
        for states in group(&operands, |index| index != fill).values() {
            let state = states[0];
            let page = |page: Option<usize>| page.map(|index| state[index]);
            let plain = state[placement]
                == OperandValue::AccessPlacement(AccessPlacement::LowerPageStart)
                && tag.is_none_or(|index| state[index] == OperandValue::Bits(0))
                && page(lower) == Some(READ_WRITE);
            let only_moves = !plain
                || code.is_some_and(|index| {
                    state[index] == OperandValue::CodePlacement(CodePlacement::PageEnd)
                });
            let faults_part_way = store
                && matches!(
                    state[placement],
                    OperandValue::AccessPlacement(
                        AccessPlacement::StraddlesBoundary
                            | AccessPlacement::StraddlesInsideVector
                            | AccessPlacement::StraddlesInsideElement
                    )
                )
                && page(lower) == Some(READ_WRITE)
                && page(upper) != Some(READ_WRITE);
            let undefined = words[&format!("{state:?}")]
                .is_some_and(|word| reserved.iter().any(|pattern| pattern.is_matching(word)));
            if only_moves && !faults_part_way {
                moved += 1;
                assert_eq!(count_values(states, fill), 1, "{instruction:?}");
            } else if !undefined && is_first_register_choice(&types, state) {
                kept += 1;
                assert_eq!(count_values(states, fill), fills, "{instruction:?}");
            }
        }
    }
    assert!(moved > 0 && kept > 0, "{moved} {kept}");
}

/// FPSR before an instruction takes no flag and every flag with each value of FPCR, and each flag alone only with
/// FPCR's first value, where the values take every combination: under the first register choice, with no predicate
/// that leaves an element inactive (an instruction with no SVE predicate value), and not in an MRS or MSR, which
/// reaches one register and gives each other one each of its values once, nor in an instruction with a condition,
/// whose condition and flags choose what it reads.
#[test]
fn fpsr_takes_each_flag_alone_only_with_fpcr_s_first_value() {
    let domain = Arm64InputDomain;
    let status: Vec<OperandValue> = domain
        .generate_critical_values(OperandType::StatusFlags)
        .collect();
    let (mut other_control, mut alone, mut every) = (0, 0, 0);
    for instruction in Arm64::<User>::list_instructions() {
        let (types, operands) = to_cases(instruction);
        let Some(flags) = types.iter().position(|t| *t == OperandType::StatusFlags) else {
            continue;
        };
        let conditional = instruction.to_record().is_some_and(|record| {
            record
                .operands
                .iter()
                .any(|operand| matches!(operand, Operand::Condition(_)))
        });
        if conditional {
            continue;
        }
        if types.iter().any(|t| {
            matches!(
                t,
                OperandType::ScalablePredicateValue(_) | OperandType::SystemRegister(_)
            )
        }) {
            continue;
        }
        // Each FPCR operand with its first value.
        let controls: Vec<(usize, Option<OperandValue>)> = (0..types.len())
            .filter(|index| matches!(types[*index], OperandType::FloatingPointControl(_)))
            .map(|index| (index, domain.generate_critical_values(types[index]).next()))
            .collect();
        if controls.is_empty() {
            continue;
        }
        for state in operands
            .iter()
            .filter(|state| is_first_register_choice(&types, state))
        {
            if controls
                .iter()
                .any(|(index, first)| Some(state[*index]) != *first)
            {
                other_control += 1;
                assert!(
                    status[..2].contains(&state[flags]),
                    "{instruction:?}: {:?}",
                    state[flags]
                );
            } else if !status[..2].contains(&state[flags]) {
                alone += 1;
            }
        }
        // With FPCR's first value, FPSR takes every value beside each choice of the rest, in a defined word with no
        // access or code placement, which could move the instruction.
        let placed = types.iter().any(|t| {
            matches!(
                t,
                OperandType::AccessPlacement
                    | OperandType::ScalableStructurePlacement
                    | OperandType::ElementPlacement
                    | OperandType::CodePlacement
            )
        });
        if placed {
            continue;
        }
        let words = to_words(instruction);
        let reserved = instruction
            .to_record()
            .map_or(&[][..], |record| record.reserved);
        for states in group(&operands, |index| index != flags).values() {
            let state = states[0];
            let defined = words[&format!("{state:?}")].is_some_and(|word| {
                !reserved.iter().any(|pattern| pattern.is_matching(word))
                    && !is_unallocated(instruction, word)
            });
            if defined
                && is_first_register_choice(&types, state)
                && controls
                    .iter()
                    .all(|(index, first)| Some(state[*index]) == *first)
            {
                every += 1;
                assert_eq!(count_values(states, flags), status.len(), "{instruction:?}");
            }
        }
    }
    assert!(
        other_control > 0 && alone > 0 && every > 0,
        "{other_control} {alone} {every}"
    );
}

/// An MRS, MSR, SYS or SYSL whose encoding is undefined or trapped at EL0 (or an MSR of a register it may only read,
/// a SYS that reaches no memory, and every SYSL) decides the outcome whatever the state holds: each such word is in
/// one state, while a word that reaches a held register is in several.
#[test]
fn a_system_encoding_that_decides_the_outcome_alone_is_in_one_state() {
    let (mut decided, mut held) = (0, 0);
    for instruction in [
        Instruction::Mrs,
        Instruction::MsrRegister,
        Instruction::Sys,
        Instruction::Sysl,
    ] {
        let (types, operands) = to_cases(instruction);
        let Some(selector) = types
            .iter()
            .position(|t| matches!(t, OperandType::SystemRegister(_)))
        else {
            panic!("{instruction:?} has no system register operand");
        };
        let in_word = |index: usize| {
            matches!(
                types[index],
                OperandType::RegisterNumber(_) | OperandType::SystemRegister(_)
            )
        };
        for states in group(&operands, in_word).values() {
            let OperandValue::Bits(field) = states[0][selector] else {
                panic!("{instruction:?}: {:?}", states[0][selector]);
            };
            let field = field as u32;
            let alone = match instruction {
                Instruction::Sys => to_system_instruction_bytes(field).is_none(),
                Instruction::Sysl => true,
                _ => match to_system_register_access(field) {
                    SystemRegisterAccess::Undefined
                    | SystemRegisterAccess::MatrixState
                    | SystemRegisterAccess::Trapped => true,
                    SystemRegisterAccess::Held(_) | SystemRegisterAccess::ReadsZero => false,
                    _ => instruction == Instruction::MsrRegister,
                },
            };
            if alone {
                decided += 1;
                assert_eq!(states.len(), 1, "{instruction:?} {field:#x}");
            } else if instruction == Instruction::Sys && is_first_register_choice(&types, states[0])
            {
                // A SYS that reaches memory reads its address and the pages it reaches.
                held += 1;
                assert!(states.len() > 1, "{instruction:?} {field:#x}");
            } else if matches!(
                to_system_register_access(field),
                SystemRegisterAccess::Held(_)
            ) && states.len() > 1
            {
                held += 1;
            }
        }
    }
    assert!(decided > 0 && held > 0, "{decided} {held}");
}

/// A conditional select or compare: the condition and the flags only choose which sources it reads, so only the first
/// condition with the first flags where it holds, and with the first where it fails, take every value of the
/// sources; every other condition and flags take one value of each source, the source of rank r the value r + 1. On each path's first condition and flags,
/// under the first register choice, a source the path reads takes every value, a register the path does not read
/// takes each of its values, and an immediate it does not read takes one; where a compare's condition fails, the two
/// it would compare and FPCR take theirs once beside each other.
#[test]
fn only_the_first_condition_and_flags_of_each_path_vary_the_sources() {
    let domain = Arm64InputDomain;
    let (mut first, mut other, mut reached, mut failing, mut unrounded) = (0, 0, [0; 2], 0, 0);
    for instruction in Arm64::<User>::list_instructions() {
        let Some(record) = instruction.to_record() else {
            continue;
        };
        if ![
            "csel", "csinc", "csinv", "csneg", "fcsel", "ccmp", "ccmn", "fccmp", "fccmpe",
        ]
        .contains(&record.mnemonic)
        {
            continue;
        }
        let compares = record.mnemonic.contains("cm");
        let Some(condition_field) = record.operands.iter().find_map(|operand| match *operand {
            Operand::Condition(field) => Some(field),
            _ => None,
        }) else {
            continue;
        };
        let (types, operands) = to_cases(instruction);
        let condition = types
            .iter()
            .position(|t| *t == OperandType::UnsignedImmediate(condition_field))
            .expect("a condition operand");
        let flags = types
            .iter()
            .position(|t| *t == OperandType::ConditionFlags)
            .expect("flags");
        let first_condition = domain.generate_critical_values(types[condition]).next();
        let flag_values: Vec<OperandValue> =
            domain.generate_critical_values(types[flags]).collect();
        let source = |index: usize| {
            index != condition
                && matches!(
                    types[index],
                    OperandType::RegisterValue { .. }
                        | OperandType::FloatingPointValue { .. }
                        | OperandType::UnsignedImmediate(_)
                        | OperandType::SignedImmediate(_)
                )
        };
        let key = |index: usize| {
            matches!(
                types[index],
                OperandType::RegisterNumber(_) | OperandType::VectorRegisterNumber(_)
            ) || index == condition
                || index == flags
        };
        for states in group(&operands, key).values() {
            let state = states[0];
            let (Some(OperandValue::Bits(code)), OperandValue::ConditionFlags(now)) =
                (first_condition, state[flags])
            else {
                panic!("{instruction:?}");
            };
            let holds = |value: &OperandValue| match value {
                OperandValue::ConditionFlags(value) => CONDITIONS[code as usize].holds(*value),
                _ => false,
            };
            let first_of_path = flag_values
                .iter()
                .find(|value| holds(value) == CONDITIONS[code as usize].holds(now));
            let sources: Vec<usize> = (0..types.len()).filter(|index| source(*index)).collect();
            if Some(state[condition]) == first_condition && first_of_path == Some(&state[flags]) {
                if sources.iter().any(|index| count_values(states, *index) > 1) {
                    first += 1;
                }
                if !is_first_register_choice(&types, state) {
                    continue;
                }
                // Arm's operations: a select reads its first source where the condition holds and its second where it
                // fails; a compare compares its first two where it holds and sets the flags its third gives where it
                // fails. A source read takes every value; one not read takes each of its values where it is a
                // register's, and one value where it is an immediate's.
                let holds = CONDITIONS[code as usize].holds(now);
                for (rank, index) in sources.iter().enumerate() {
                    let read = if compares {
                        (rank < 2) == holds
                    } else {
                        rank == usize::from(!holds)
                    };
                    let register = matches!(
                        types[*index],
                        OperandType::RegisterValue { .. } | OperandType::FloatingPointValue { .. }
                    );
                    let values = domain.generate_critical_values(types[*index]).count();
                    let expected = if read || register { values } else { 1 };
                    reached[usize::from(read)] += 1;
                    assert_eq!(
                        count_values(states, *index),
                        expected,
                        "{instruction:?}: {:?}, read {read}",
                        types[*index]
                    );
                }
                // A compare whose condition holds rounds nothing: with a NaN or an infinity among the two it compares
                // and no subnormal, FPCR takes its first rounding mode and flush controls.
                let control = types
                    .iter()
                    .position(|t| matches!(t, OperandType::FloatingPointControl(_)));
                if compares
                    && holds
                    && let Some(control) = control
                {
                    for state in states {
                        let (mut nonfinite, mut subnormal) = (false, false);
                        for index in &sources[..2] {
                            if let (
                                OperandType::FloatingPointValue { precision, .. },
                                OperandValue::Bits(bits),
                            ) = (types[*index], state[*index])
                            {
                                nonfinite |= is_nonfinite(bits, precision);
                                subnormal |= is_subnormal(bits, precision);
                            }
                        }
                        if nonfinite && !subnormal {
                            unrounded += 1;
                            assert!(
                                matches!(state[control], OperandValue::Bits(bits) if bits & (ROUNDING | FLUSH) == 0),
                                "{instruction:?}: {:?}",
                                state[control]
                            );
                        }
                    }
                }
                // A compare whose condition fails compares nothing: the two it would compare and FPCR take each of
                // their values once beside each other, and every other operand every value with them.
                if compares && !holds {
                    let once = |index: usize| {
                        sources[..2].contains(&index)
                            || matches!(types[index], OperandType::FloatingPointControl(_))
                    };
                    let rest = (0..types.len()).filter(|index| !key(*index));
                    let every: usize = rest
                        .clone()
                        .filter(|index| !once(*index))
                        .map(|index| count_values(states, index))
                        .product();
                    let longest = rest
                        .filter(|index| once(*index))
                        .map(|index| count_values(states, index))
                        .max()
                        .unwrap_or(1);
                    failing += 1;
                    assert_eq!(states.len(), every * longest, "{instruction:?}");
                }
            } else {
                other += 1;
                // The source of rank r takes the domain's value r + 1: so no two take one value, and none the first.
                for (rank, index) in sources.iter().enumerate() {
                    let values: Vec<OperandValue> =
                        domain.generate_critical_values(types[*index]).collect();
                    assert_eq!(
                        count_values(states, *index),
                        1,
                        "{instruction:?}: {:?}",
                        types[*index]
                    );
                    assert_eq!(
                        state[*index],
                        values[rank + 1],
                        "{instruction:?}: {:?} of rank {rank}",
                        types[*index]
                    );
                }
            }
        }
    }
    assert!(
        first > 0 && other > 0 && reached[0] > 0 && reached[1] > 0 && failing > 0 && unrounded > 0,
        "{first} {other} {reached:?} {failing} {unrounded}"
    );
}

/// A register's value the state does not hold takes one value: one given to the zero register, or to a register a later
/// operand names again, whose value the state holds instead; one the state holds takes several somewhere.
#[test]
fn a_register_value_the_state_does_not_hold_takes_one_value() {
    let (mut not_held, mut held) = (0, 0);
    for instruction in Arm64::<User>::list_instructions() {
        let Some(record) = instruction.to_record() else {
            continue;
        };
        let integer_class = matches!(
            record.class,
            InstructionClass::DataProcessingImmediate | InstructionClass::DataProcessingRegister
        );
        let (types, operands) = to_cases(instruction);
        if !integer_class || !types.iter().all(|t| is_plain_integer(*t)) {
            continue;
        }
        // Each register value with the operand that names its register, and whether 31 is the zero register there.
        let values: Vec<(usize, usize, bool)> = (0..types.len())
            .filter_map(|index| match types[index] {
                OperandType::RegisterValue {
                    field, thirty_one, ..
                } => {
                    let number = types
                        .iter()
                        .position(|t| *t == OperandType::RegisterNumber(field))?;
                    Some((index, number, thirty_one == RegisterThirtyOne::ZeroRegister))
                }
                _ => None,
            })
            .collect();
        for states in group(&operands, |index| {
            !is_decided_by_the_register_choice(types[index])
        })
        .values()
        {
            let state = states[0];
            for (place, (value, number, zero)) in values.iter().enumerate() {
                // Number 31 is the zero register or the stack pointer, as each operand reads it.
                let named_again = values[place + 1..].iter().any(|(_, later, later_zero)| {
                    state[*later] == state[*number]
                        && (state[*number] != OperandValue::RegisterNumber(31)
                            || later_zero == zero)
                });
                if (*zero && state[*number] == OperandValue::RegisterNumber(31)) || named_again {
                    not_held += 1;
                    assert_eq!(
                        count_values(states, *value),
                        1,
                        "{instruction:?}: {:?}",
                        types[*value]
                    );
                } else if count_values(states, *value) > 1 {
                    held += 1;
                }
            }
        }
    }
    assert!(not_held > 0 && held > 0, "{not_held} {held}");
}

/// The biased exponent and the fraction of a value of the precision, as IEEE 754 lays them out.
fn to_exponent_and_fraction(bits: u64, precision: Precision) -> (u64, u64) {
    let fraction_bits = precision.to_fraction_bits();
    (
        (bits >> fraction_bits) & ((1 << precision.to_exponent_bits()) - 1),
        bits & ((1 << fraction_bits) - 1),
    )
}

/// FPCR's [RMode](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/FPCR--Floating-point-Control-Register),
/// bits 23:22, and its flush controls FZ (24) and FZ16 (19).
const ROUNDING: u64 = 0b11 << 22;
const FLUSH: u64 = (1 << 24) | (1 << 19);

/// A floating-point value of the precision is a NaN or an infinity: its biased exponent is all ones.
fn is_nonfinite(bits: u64, precision: Precision) -> bool {
    let (exponent, _) = to_exponent_and_fraction(bits, precision);
    exponent == (1 << precision.to_exponent_bits()) - 1
}

/// A floating-point value of the precision is subnormal: its biased exponent is zero and its fraction is not.
fn is_subnormal(bits: u64, precision: Precision) -> bool {
    let (exponent, fraction) = to_exponent_and_fraction(bits, precision);
    exponent == 0 && fraction != 0
}

/// The precision of a floating-point lane this many bits wide.
fn to_lane_precision(bits: u32) -> Option<Precision> {
    match bits {
        16 => Some(Precision::Half),
        32 => Some(Precision::Single),
        64 => Some(Precision::Double),
        _ => None,
    }
}

/// The bits of the word from `lowest` on, `width` of them.
const fn read(word: u32, lowest: u32, width: u32) -> u32 {
    (word >> lowest) & ((1 << width) - 1)
}

/// The width of an Advanced SIMD operand's lanes, as Arm's encodings give it: `size` (bits 23:22) for 8 << size bits,
/// `sz` (bit 22) for 32 << sz (or 16 << sz for FCVTL's source), and the highest set bit of `immh` (bits 22:19) for a
/// shift by immediate.
fn to_lane_bits(width: LaneWidth, word: u32) -> u32 {
    match width {
        LaneWidth::Size { doubled } => (8 << read(word, 22, 2)) << u32::from(doubled),
        LaneWidth::FloatSize => 32 << read(word, 22, 1),
        LaneWidth::FloatSizeHalved => 16 << read(word, 22, 1),
        LaneWidth::ShiftImmediate { doubled } => {
            let immh = read(word, 19, 4);
            let highest = immh.checked_ilog2().unwrap_or(0);
            ((8 << highest) << u32::from(doubled)).min(64)
        }
        LaneWidth::Fixed(bits) => bits,
    }
}

/// The register and the lane of a by-element operand, as Arm's encodings place them: Rm (bits 19:16), with M (bit 20)
/// above it for an element of a word or more, and the index in H (bit 11), L (bit 21) and M, as many as the element
/// size reads.
fn to_element_place(word: u32, bits: u32) -> (usize, u32) {
    let (h, l, m) = (read(word, 11, 1), read(word, 21, 1), read(word, 20, 1));
    let rm = read(word, 16, 4) as usize;
    match bits {
        8 | 16 => (rm, (h << 2) | (l << 1) | m),
        32 => (rm | ((m as usize) << 4), (h << 1) | l),
        _ => (rm | ((m as usize) << 4), h),
    }
}

/// The lanes of a register this many bits wide each, from the lowest.
fn to_lanes(register: u128, bits: u32) -> Vec<u64> {
    (0..u128::BITS / bits)
        .map(|lane| ((register >> (lane * bits)) & ((1 << bits) - 1)) as u64)
        .collect()
}

/// The lane kinds of an Advanced SIMD floating-point source whose lanes each give a result of their own: a pairwise
/// source's lanes give results beside the other source's, so it decides no rounding; the cut leaves BFloat16
/// lanes out of this rule, and so does this test.
const fn is_rounded_source(kind: LaneKind) -> bool {
    matches!(
        kind,
        LaneKind::FloatingPoint
            | LaneKind::FloatingPointGrouped
            | LaneKind::FloatingPointAddend
            | LaneKind::ConvertedFloatingPoint
            | LaneKind::FloatingPointEstimate
    )
}

/// The lanes the state holds of a floating-point source the operand names in the word, and their precision, read from
/// the state's registers; none for any other operand.
fn to_source_lanes(
    operand_type: OperandType,
    word: u32,
    state: &ExecutionState<'static, Arm64<User>>,
) -> Option<(Vec<u64>, Precision)> {
    let vectors = &state.processor.vector_registers;
    match operand_type {
        OperandType::FloatingPointValue { field, precision }
        | OperandType::ConvertedFloatingPoint {
            field, precision, ..
        } => {
            let register = vectors[field.read(word) as usize];
            Some((vec![to_lanes(register, precision.to_bits())[0]], precision))
        }
        OperandType::AdvancedSimd(SimdOperand::Lanes {
            field,
            offset,
            kind,
            width,
        }) if is_rounded_source(kind) => {
            let bits = to_lane_bits(width, word);
            let register = vectors[((field.read(word) + offset) % 32) as usize];
            Some((to_lanes(register, bits), to_lane_precision(bits)?))
        }
        OperandType::AdvancedSimd(SimdOperand::Element { kind, width })
            if is_rounded_source(kind) =>
        {
            let bits = to_lane_bits(width, word);
            let (register, index) = to_element_place(word, bits);
            let lane = to_lanes(vectors[register], bits)[index as usize];
            Some((vec![lane], to_lane_precision(bits)?))
        }
        // Arm's size field of an SVE floating-point operation: 01 half, 10 single and 11 double precision.
        OperandType::Remaining(RemainingOperand::SizedFloatingPoint { field, size }) => {
            let precision = match size.read(word) {
                0b01 => Precision::Half,
                0b10 => Precision::Single,
                0b11 => Precision::Double,
                _ => return None,
            };
            let register = vectors[field.read(word) as usize];
            Some((to_lanes(register, precision.to_bits()), precision))
        }
        _ => None,
    }
}

/// Which family of instructions a floating-point operation is in, by its operands: each must show the cut.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Family {
    Scalar,
    AdvancedSimd,
    Scalable,
}

/// A floating-point source that is a NaN or an infinity (every lane of it the state holds, at the lanes the word gives)
/// rounds no result, so the rounding mode takes one value; with no subnormal lane in any source nothing is flushed, so
/// the flush controls take one value too; otherwise each takes every value the domain gives it. The sources are read
/// from the state's registers, where the word names them. Under the first register choice, with every element of each
/// SVE predicate active and no condition, where the values take every combination, in a word the list does not mark
/// unallocated; in each family, the scalar, the Advanced SIMD and the SVE operations.
#[test]
fn a_nonfinite_source_leaves_the_rounding_mode_one_value() {
    let domain = Arm64InputDomain;
    let mut seen: BTreeMap<(Family, bool), usize> = BTreeMap::new();
    for instruction in Arm64::<User>::list_instructions() {
        let Some(record) = instruction.to_record() else {
            continue;
        };
        let conditional = record
            .operands
            .iter()
            .any(|operand| matches!(operand, Operand::Condition(_)));
        let types: Vec<OperandType> = Arm64InputDomain.list_operand_types(instruction).collect();
        let Some(control) = types
            .iter()
            .position(|t| matches!(t, OperandType::FloatingPointControl(_)))
        else {
            continue;
        };
        // An SVE indexed element is a source whose lane this test does not read.
        if conditional
            || types.iter().any(|t| {
                matches!(
                    t,
                    OperandType::SystemRegister(_)
                        | OperandType::ScalableVectorValue { .. }
                        | OperandType::Remaining(RemainingOperand::IndexedElement {
                            values: ElementValues::FloatingPoint,
                            ..
                        })
                )
            })
        {
            continue;
        }
        let family = if types.iter().any(|t| matches!(t, OperandType::Remaining(_))) {
            Family::Scalable
        } else if types
            .iter()
            .any(|t| matches!(t, OperandType::AdvancedSimd(_)))
        {
            Family::AdvancedSimd
        } else {
            Family::Scalar
        };
        let reserved = record.reserved;
        // The values of FPCR's bits under the mask that the domain gives the word's FPCR operand.
        let distinct = |mask: u64, word: u32| {
            let mut values: Vec<u64> = Vec::new();
            for value in domain.generate_critical_values(types[control]) {
                if let OperandValue::Bits(bits) = value
                    && domain.is_value_of_word(instruction, types[control], value, word)
                    && !values.contains(&(bits & mask))
                {
                    values.push(bits & mask);
                }
            }
            values.len()
        };
        // FPSR takes each flag alone only beside FPCR's first value, so the groups leave it out too.
        let key = |operands: &[OperandValue]| {
            let kept: Vec<_> = operands
                .iter()
                .enumerate()
                .filter(|(index, _)| *index != control && types[*index] != OperandType::StatusFlags)
                .map(|(_, value)| value)
                .collect();
            format!("{kept:?}")
        };
        // Each group: its word, whether some source is a NaN or an infinity and whether one has a subnormal lane, and
        // its controls.
        let mut groups: BTreeMap<String, (u32, bool, bool, Vec<u64>)> = BTreeMap::new();
        let mut every: Vec<Vec<OperandValue>> = Vec::new();
        for (operands, state) in
            CriticalValueCut::default().generate_states_with_operands(instruction)
        {
            every.push(operands.clone());
            let Some(word) = to_word(&state) else {
                continue;
            };
            let all_active = types.iter().all(|t| match t {
                OperandType::ScalablePredicateValue(field) => {
                    state.processor.predicate_registers[field.read(word) as usize] == u16::MAX
                }
                _ => true,
            });
            if !all_active
                || !is_first_register_choice(&types, &operands)
                || reserved.iter().any(|pattern| pattern.is_matching(word))
                || is_unallocated(instruction, word)
            {
                continue;
            }
            let (mut nonfinite, mut subnormal) = (false, false);
            for operand_type in &types {
                if let Some((lanes, precision)) = to_source_lanes(*operand_type, word, &state) {
                    nonfinite |= lanes.iter().all(|lane| is_nonfinite(*lane, precision));
                    subnormal |= lanes.iter().any(|lane| is_subnormal(*lane, precision));
                }
            }
            let OperandValue::Bits(bits) = operands[control] else {
                panic!("{instruction:?}: {:?}", operands[control]);
            };
            let group =
                groups
                    .entry(key(&operands))
                    .or_insert((word, nonfinite, subnormal, Vec::new()));
            assert_eq!(
                (group.0, group.1, group.2),
                (word, nonfinite, subnormal),
                "{instruction:?}: one group, one word and one set of sources"
            );
            group.3.push(bits);
        }
        // Every value of each scalar floating-point source is in some state: none is cut away with all its states.
        for (index, operand_type) in types.iter().enumerate() {
            if let OperandType::FloatingPointValue { .. } = operand_type {
                let all: Vec<&Vec<OperandValue>> = every.iter().collect();
                assert_eq!(
                    count_values(&all, index),
                    domain.generate_critical_values(*operand_type).count(),
                    "{instruction:?}: {operand_type:?}"
                );
            }
        }
        for (word, nonfinite, subnormal, controls) in groups.values() {
            let count = |mask: u64| {
                let mut values: Vec<u64> = Vec::new();
                for bits in controls {
                    if !values.contains(&(bits & mask)) {
                        values.push(bits & mask);
                    }
                }
                values.len()
            };
            *seen.entry((family, *nonfinite)).or_default() += 1;
            if *nonfinite {
                assert_eq!(count(ROUNDING), 1, "{instruction:?} {word:#010x}");
                let flush = if *subnormal {
                    distinct(FLUSH, *word)
                } else {
                    1
                };
                assert_eq!(count(FLUSH), flush, "{instruction:?} {word:#010x}");
            } else {
                assert_eq!(
                    count(ROUNDING),
                    distinct(ROUNDING, *word),
                    "{instruction:?} {word:#010x}"
                );
            }
        }
    }
    for family in [Family::Scalar, Family::AdvancedSimd, Family::Scalable] {
        for nonfinite in [false, true] {
            assert!(
                seen.get(&(family, nonfinite))
                    .is_some_and(|groups| *groups > 0),
                "{seen:?}"
            );
        }
    }
}

/// Where the top byte of an address starts: bits 48 to 55 lie past the 48 a program can use but inside what
/// [TBI0](https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/TCR-EL1--Translation-Control-Register--EL1-#:~:text=TBI0%2C%20bit%20%5B37%5D)
/// leaves out of translation.
const PAST_ADDRESSABLE_BELOW_TAG: u64 = 0x00FF_0000_0000_0000;

/// An address above those a program can use, but for its tag, faults at level 0 whatever its pages allow: each page's
/// permission takes one value there, and several at an address a program can use.
#[test]
fn an_address_past_those_a_program_can_use_leaves_each_page_one_permission() {
    let (mut past, mut usable) = (0, 0);
    for instruction in Arm64::<User>::list_instructions() {
        let (types, operands) = to_cases(instruction);
        let Some(tag) = types.iter().position(|t| *t == OperandType::AddressTag) else {
            continue;
        };
        let pages: Vec<usize> = (0..types.len())
            .filter(|index| matches!(types[*index], OperandType::DataPagePermission(_)))
            .collect();
        for states in group(&operands, |index| !pages.contains(&index)).values() {
            let OperandValue::Bits(high) = states[0][tag] else {
                panic!("{instruction:?}: {:?}", states[0][tag]);
            };
            if high & PAST_ADDRESSABLE_BELOW_TAG != 0 {
                past += 1;
                for page in &pages {
                    assert_eq!(count_values(states, *page), 1, "{instruction:?}");
                }
            } else if pages.iter().any(|page| count_values(states, *page) > 1) {
                usable += 1;
            }
        }
    }
    assert!(past > 0 && usable > 0, "{past} {usable}");
}

/// An instruction at its page's end only moves where the code lies: every operand but the register numbers, where the
/// code and the access lie, and a condition (which with the flags decides whether the next instruction is the next
/// page's) takes one value there, and some takes several at the page's start.
#[test]
fn an_instruction_at_its_page_s_end_takes_one_value_of_each_operand() {
    let (mut end, mut start) = (0, 0);
    for instruction in Arm64::<User>::list_instructions() {
        let (types, operands) = to_cases(instruction);
        let Some(code) = types.iter().position(|t| *t == OperandType::CodePlacement) else {
            continue;
        };
        let condition = instruction.to_record().and_then(|record| {
            record.operands.iter().find_map(|operand| match *operand {
                Operand::Condition(field) => types
                    .iter()
                    .position(|t| *t == OperandType::UnsignedImmediate(field)),
                _ => None,
            })
        });
        if types.iter().any(|t| {
            matches!(
                t,
                OperandType::AccessPlacement
                    | OperandType::ScalableStructurePlacement
                    | OperandType::ElementPlacement
            )
        }) {
            continue;
        }
        let key = |index: usize| {
            index == code
                || Some(index) == condition
                || matches!(
                    types[index],
                    OperandType::RegisterNumber(_)
                        | OperandType::VectorRegisterNumber(_)
                        | OperandType::PredicateRegisterNumber(_)
                        | OperandType::ScalableVectorNumber { .. }
                        | OperandType::PredicateNumber(_)
                        | OperandType::VectorListNumber(_)
                        | OperandType::AddressTag
                        | OperandType::DataPagePermission(_)
                )
        };
        for states in group(&operands, key).values() {
            let others: Vec<usize> = (0..types.len()).filter(|index| !key(*index)).collect();
            if states[0][code] == OperandValue::CodePlacement(CodePlacement::PageEnd) {
                end += 1;
                for index in &others {
                    assert_eq!(
                        count_values(states, *index),
                        1,
                        "{instruction:?}: {:?}",
                        types[*index]
                    );
                }
            } else if others.iter().any(|index| count_values(states, *index) > 1) {
                start += 1;
            }
        }
    }
    assert!(end > 0 && start > 0, "{end} {start}");
}

/// Whether the word, not the state, holds the operand: a register number, an immediate or another field.
const fn is_in_word(operand_type: OperandType) -> bool {
    match operand_type {
        OperandType::RegisterNumber(_)
        | OperandType::VectorRegisterNumber(_)
        | OperandType::PredicateRegisterNumber(_)
        | OperandType::ScalableVectorNumber { .. }
        | OperandType::PredicateNumber(_)
        | OperandType::VectorListNumber(_)
        | OperandType::UnsignedImmediate(_)
        | OperandType::SignedImmediate(_)
        | OperandType::ShiftAmount { .. }
        | OperandType::BitmaskImmediate(_)
        | OperandType::ProgramCounterOffset(_)
        | OperandType::SplitImmediate(_)
        | OperandType::Pattern(_)
        | OperandType::EveryValue(_)
        | OperandType::Word(_)
        | OperandType::SystemRegister(_) => true,
        OperandType::AdvancedSimd(operand) => matches!(operand.to_role(), SimdRole::Field),
        OperandType::Remaining(operand) => matches!(operand.to_role(), SimdRole::Field),
        _ => false,
    }
}

/// A predicate of an SVE instruction that leaves some element inactive only chooses which elements it computes: only
/// where every element of each predicate the state holds is active, under the first register choice, do the values the
/// state holds and the written state take every combination; under any other predicate each takes each of its values
/// once, beside the others. In a defined word of an instruction with no access, no FPCR (whose values the sources
/// decide) and no list of registers.
#[test]
fn only_every_element_active_takes_every_combination_of_the_values() {
    let (mut active, mut partial) = (0, 0);
    for instruction in Arm64::<User>::list_instructions() {
        let types: Vec<OperandType> = Arm64InputDomain.list_operand_types(instruction).collect();
        let predicates: Vec<Field> = types
            .iter()
            .filter_map(|t| match t {
                OperandType::ScalablePredicateValue(field) => Some(*field),
                _ => None,
            })
            .collect();
        if predicates.is_empty()
            || types.iter().any(|t| {
                matches!(
                    t,
                    OperandType::AccessPlacement
                        | OperandType::ScalableStructurePlacement
                        | OperandType::ElementPlacement
                        | OperandType::CodePlacement
                        | OperandType::FloatingPointControl(_)
                        | OperandType::ListedVectorValue { .. }
                )
            })
        {
            continue;
        }
        let reserved = instruction
            .to_record()
            .map_or(&[][..], |record| record.reserved);
        let values: Vec<usize> = (0..types.len())
            .filter(|index| {
                !is_in_word(types[*index])
                    && !matches!(types[*index], OperandType::ScalablePredicateValue(_))
            })
            .collect();
        // Each group of states that differ only in the values: its word, whether some predicate leaves an element
        // inactive, and its states.
        let mut groups: BTreeMap<String, (Option<u32>, bool, Vec<Vec<OperandValue>>)> =
            BTreeMap::new();
        for (operands, state) in
            CriticalValueCut::default().generate_states_with_operands(instruction)
        {
            let word = to_word(&state);
            let inactive = word.is_some_and(|word| {
                predicates.iter().any(|field| {
                    state.processor.predicate_registers[field.read(word) as usize] != u16::MAX
                })
            });
            let kept: Vec<_> = operands
                .iter()
                .enumerate()
                .filter(|(index, _)| !values.contains(index))
                .map(|(_, value)| value)
                .collect();
            groups
                .entry(format!("{kept:?}"))
                .or_insert((word, inactive, Vec::new()))
                .2
                .push(operands);
        }
        for (word, inactive, states) in groups.values() {
            let Some(word) = *word else {
                continue;
            };
            if reserved.iter().any(|pattern| pattern.is_matching(word))
                || is_unallocated(instruction, word)
            {
                continue;
            }
            let states: Vec<&Vec<OperandValue>> = states.iter().collect();
            let counts: Vec<usize> = values
                .iter()
                .map(|index| count_values(&states, *index))
                .collect();
            let product: usize = counts.iter().product();
            let longest = counts.iter().copied().max().unwrap_or(1);
            if product == longest {
                continue;
            }
            if !inactive && is_first_register_choice(&types, states[0]) {
                active += 1;
                assert_eq!(
                    states.len(),
                    product,
                    "{instruction:?} {word:#010x}: {counts:?}"
                );
            } else if *inactive {
                partial += 1;
                assert_eq!(
                    states.len(),
                    longest,
                    "{instruction:?} {word:#010x}: {counts:?}"
                );
            }
        }
    }
    assert!(active > 0 && partial > 0, "{active} {partial}");
}

/// The PSTATE control an [MSR (immediate)](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/MSR--immediate---Move-immediate-value-to-special-register-)
/// word writes, by op1 (bits 18:16) and op2 (bits 7:5): op1 3 with op2 1 SSBS, 2 DIT and 4 TCO; none for any other.
const fn to_written_control(word: u32) -> Option<HeldRegister> {
    match ((word >> 16) & 0b111, (word >> 5) & 0b111) {
        (3, 1) => Some(HeldRegister::SpeculativeStoreBypassSafe),
        (3, 2) => Some(HeldRegister::DataIndependentTiming),
        (3, 4) => Some(HeldRegister::TagCheckOverride),
        _ => None,
    }
}

/// An MSR (immediate) writes at most one PSTATE control: in a defined word, the one it writes takes every value with
/// each of the others' rows, and the others take each of their values once, beside each other.
#[test]
fn an_msr_immediate_varies_only_the_control_it_writes() {
    let instruction = Instruction::MsrImmediate;
    let reserved = instruction
        .to_record()
        .map_or(&[][..], |record| record.reserved);
    let (types, operands) = to_cases(instruction);
    let words = to_words(instruction);
    let controls: Vec<(usize, HeldRegister)> = (0..types.len())
        .filter_map(|index| match types[index] {
            OperandType::ProcessStateControl(held) => Some((index, held)),
            _ => None,
        })
        .collect();
    let (mut written, mut none) = (0, 0);
    for states in group(&operands, |index| {
        !controls.iter().any(|(control, _)| *control == index)
    })
    .values()
    {
        let Some(word) = words[&format!("{:?}", states[0])] else {
            continue;
        };
        if reserved.iter().any(|pattern| pattern.is_matching(word)) {
            continue;
        }
        let count = |index: usize| count_values(states, index);
        let longest = |except: Option<HeldRegister>| {
            controls
                .iter()
                .filter(|(_, held)| Some(*held) != except)
                .map(|(index, _)| count(*index))
                .max()
                .unwrap_or(1)
        };
        match to_written_control(word) {
            Some(held) => {
                written += 1;
                let Some((index, _)) = controls.iter().find(|(_, control)| *control == held) else {
                    panic!("{word:#010x} writes {held:?}, which no operand holds");
                };
                assert_eq!(
                    states.len(),
                    count(*index) * longest(Some(held)),
                    "{word:#010x}"
                );
                assert!(count(*index) > 1, "{word:#010x}");
            }
            None => {
                none += 1;
                assert_eq!(states.len(), longest(None), "{word:#010x}");
            }
        }
    }
    assert!(written > 0 && none > 0, "{written} {none}");
}

/// Where an SVE load is moved (any access but the one at the lower page's start, untagged, on a page it may read and
/// write, or code at its page's end), its predicate and its offset take each of their values once beside each other,
/// and every other value one: each group of states that differ only in what the state holds and the immediates is as
/// long as the longest list of values in it; FFR before a first-fault or non-fault load, an offset too, keeps every
/// value.
#[test]
fn a_moved_sve_load_takes_its_predicate_and_offset_each_once() {
    let (mut moved, mut beside, mut offset_kept) = (0, 0, 0);
    for instruction in Arm64::<User>::list_instructions() {
        let load = match (
            to_scalable_access(instruction),
            to_element_access(instruction),
        ) {
            (Some(access), _) => access.kind != AccessKind::Store,
            (None, Some(access)) => access.kind != AccessKind::Store,
            (None, None) => false,
        };
        if !load {
            continue;
        }
        let (types, operands) = to_cases(instruction);
        let is_place = |operand_type: OperandType| {
            matches!(
                operand_type,
                OperandType::AccessPlacement
                    | OperandType::ScalableStructurePlacement
                    | OperandType::ElementPlacement
                    | OperandType::AddressTag
                    | OperandType::DataPagePermission(_)
                    | OperandType::CodePlacement
            )
        };
        let find = |wanted: fn(OperandType) -> bool| types.iter().position(|t| wanted(*t));
        let placement = find(|t| {
            matches!(
                t,
                OperandType::AccessPlacement
                    | OperandType::ScalableStructurePlacement
                    | OperandType::ElementPlacement
            )
        });
        let tag = find(|t| t == OperandType::AddressTag);
        let lower = find(|t| t == OperandType::DataPagePermission(DataPage::Lower));
        let code = find(|t| t == OperandType::CodePlacement);
        let Some(placement) = placement else {
            continue;
        };
        let key = |index: usize| to_register_kind(types[index]).is_some() || is_place(types[index]);
        let first_fault = find(|t| t == OperandType::FirstFaultValue).filter(|_| {
            to_element_access(instruction).is_some_and(|access| access.suppresses_faults())
        });
        for states in group(&operands, key).values() {
            let state = states[0];
            let plain = state[placement]
                == OperandValue::AccessPlacement(AccessPlacement::LowerPageStart)
                && tag.is_none_or(|index| state[index] == OperandValue::Bits(0))
                && lower.is_some_and(|index| state[index] == READ_WRITE);
            let at_page_end = code.is_some_and(|index| {
                state[index] == OperandValue::CodePlacement(CodePlacement::PageEnd)
            });
            if plain && !at_page_end {
                continue;
            }
            moved += 1;
            let counts: Vec<usize> = (0..types.len())
                .filter(|index| !key(*index))
                .map(|index| count_values(states, index))
                .collect();
            let longest = counts.iter().copied().max().unwrap_or(1);
            if counts.iter().filter(|count| **count > 1).count() > 1 {
                beside += 1;
            }
            assert_eq!(states.len(), longest, "{instruction:?}: {counts:?}");
            // FFR before a first-fault or non-fault load is its offset too: it keeps every value.
            if let Some(first_fault) = first_fault {
                offset_kept += 1;
                assert_eq!(
                    count_values(states, first_fault),
                    Arm64InputDomain
                        .generate_critical_values(OperandType::FirstFaultValue)
                        .count(),
                    "{instruction:?}"
                );
            }
        }
    }
    assert!(
        moved > 0 && beside > 0 && offset_kept > 0,
        "{moved} {beside} {offset_kept}"
    );
}

/// A page the access does not reach takes one permission: the lower page where the access starts at the upper page's
/// start, and the upper page where it does not cross into it; each page takes every permission the domain gives where
/// the access reaches it, somewhere. Of the loads and stores that are not SVE's, whose elements each choose their own
/// pages.
#[test]
fn a_page_the_access_does_not_reach_takes_one_permission() {
    let domain = Arm64InputDomain;
    let (mut unreached, mut reached) = (0, [0; 2]);
    for instruction in Arm64::<User>::list_instructions() {
        if LoadStoreInstruction::new(instruction).is_none()
            || to_scalable_access(instruction).is_some()
            || to_element_access(instruction).is_some()
        {
            continue;
        }
        let (types, operands) = to_cases(instruction);
        let find = |wanted: OperandType| types.iter().position(|t| *t == wanted);
        let (Some(placement), Some(lower), Some(upper)) = (
            find(OperandType::AccessPlacement),
            find(OperandType::DataPagePermission(DataPage::Lower)),
            find(OperandType::DataPagePermission(DataPage::Upper)),
        ) else {
            continue;
        };
        let permissions = domain
            .generate_critical_values(OperandType::DataPagePermission(DataPage::Lower))
            .count();
        for states in group(&operands, |index| index != lower && index != upper).values() {
            let state = states[0];
            let OperandValue::AccessPlacement(place) = state[placement] else {
                panic!("{instruction:?}: {:?}", state[placement]);
            };
            let reaches_upper = matches!(
                place,
                AccessPlacement::StraddlesBoundary
                    | AccessPlacement::StraddlesInsideVector
                    | AccessPlacement::StraddlesInsideElement
                    | AccessPlacement::UpperPageStart
            );
            let reaches_lower = place != AccessPlacement::UpperPageStart;
            for (number, (page, reaches)) in [(lower, reaches_lower), (upper, reaches_upper)]
                .into_iter()
                .enumerate()
            {
                if !reaches {
                    unreached += 1;
                    assert_eq!(count_values(states, page), 1, "{instruction:?} {place:?}");
                } else if count_values(states, page) == permissions {
                    reached[number] += 1;
                }
            }
        }
    }
    assert!(
        unreached > 0 && reached[0] > 0 && reached[1] > 0,
        "{unreached} {reached:?}"
    );
}

/// The states come grouped by what their data pages hold and allow: the states with one permission of each data page
/// and one fill are consecutive, so a run never comes back to data pages it has left.
#[test]
fn the_states_come_grouped_by_what_their_data_pages_hold_and_allow() {
    let (mut grouped, mut checked) = (0, 0);
    for instruction in Arm64::<User>::list_instructions() {
        let types: Vec<_> = Arm64InputDomain.list_operand_types(instruction).collect();
        let pages: Vec<usize> = [
            OperandType::DataPagePermission(DataPage::Lower),
            OperandType::DataPagePermission(DataPage::Upper),
            OperandType::MemoryFill,
        ]
        .into_iter()
        .filter_map(|wanted| types.iter().position(|t| *t == wanted))
        .collect();
        if pages.is_empty() {
            continue;
        }
        let Ok(operands) =
            CriticalValueCut::default().generate_operands_within(instruction, usize::MAX)
        else {
            panic!("{instruction:?}: an unbounded walk stops");
        };
        let mut left: Vec<Vec<OperandValue>> = Vec::new();
        let mut current: Option<Vec<OperandValue>> = None;
        for state in &operands {
            let key: Vec<OperandValue> = pages.iter().map(|page| state[*page]).collect();
            if current.as_ref() == Some(&key) {
                continue;
            }
            assert!(
                !left.contains(&key),
                "{instruction:?}: the data pages {key:?} come back after others"
            );
            left.extend(current.replace(key));
        }
        checked += 1;
        if !left.is_empty() {
            grouped += 1;
        }
    }
    assert!(grouped > 0, "{grouped} of {checked}");
}

/// The fields of the offset a load or store adds to its base, as its record lists them: an immediate's, a split
/// immediate's, or a register's with its extension.
fn to_offset_fields(instruction: Instruction<Infallible>) -> Vec<Field> {
    instruction.to_record().map_or(Vec::new(), |record| {
        record
            .operands
            .iter()
            .flat_map(|operand| match *operand {
                Operand::AddressOffset { field, .. } => vec![field],
                Operand::SplitAddressOffset { fields, .. } => fields.to_vec(),
                Operand::RegisterOffset { number, .. } => vec![number],
                _ => Vec::new(),
            })
            .collect()
    })
}

/// An access that only moves keeps every value of the offset it adds to its base, which is where it lies: under the
/// first register choice, in a defined word, the offset of a load or store that is not SVE's and not a prefetch takes
/// every value the domain gives.
#[test]
fn an_access_that_only_moves_keeps_every_value_of_its_offset() {
    let domain = Arm64InputDomain;
    let mut kept = 0;
    for instruction in Arm64::<User>::list_instructions() {
        // A prefetch changes nothing a state shows, wherever it lies.
        let moves_data = LoadStoreInstruction::new(instruction)
            .is_some_and(|load_store| load_store.to_operation().transfer != Transfer::Prefetch);
        if !moves_data
            || to_scalable_access(instruction).is_some()
            || to_element_access(instruction).is_some()
        {
            continue;
        }
        let fields = to_offset_fields(instruction);
        let (types, operands) = to_cases(instruction);
        let offsets: Vec<usize> = (0..types.len())
            .filter(|index| match types[*index] {
                OperandType::UnsignedImmediate(field)
                | OperandType::SignedImmediate(field)
                | OperandType::RegisterValue { field, .. } => fields.contains(&field),
                OperandType::SplitImmediate(split) => {
                    split.iter().all(|field| fields.contains(field))
                }
                _ => false,
            })
            .collect();
        let find = |wanted: OperandType| types.iter().position(|t| *t == wanted);
        let (Some(placement), Some(lower)) = (
            find(OperandType::AccessPlacement),
            find(OperandType::DataPagePermission(DataPage::Lower)),
        ) else {
            continue;
        };
        let tag = find(OperandType::AddressTag);
        let words = to_words(instruction);
        let reserved = instruction
            .to_record()
            .map_or(&[][..], |record| record.reserved);
        for states in group(&operands, |index| !offsets.contains(&index)).values() {
            let state = states[0];
            let plain = state[placement]
                == OperandValue::AccessPlacement(AccessPlacement::LowerPageStart)
                && tag.is_none_or(|index| state[index] == OperandValue::Bits(0))
                && state[lower] == READ_WRITE;
            let defined = words[&format!("{state:?}")].is_some_and(|word| {
                !reserved.iter().any(|pattern| pattern.is_matching(word))
                    && !is_unallocated(instruction, word)
            });
            if plain || !defined || !is_first_register_choice(&types, state) {
                continue;
            }
            for index in &offsets {
                kept += 1;
                assert_eq!(
                    count_values(states, *index),
                    domain.generate_critical_values(types[*index]).count(),
                    "{instruction:?}: {:?}",
                    types[*index]
                );
            }
        }
    }
    assert!(kept > 0);
}

/// An SVE access that only moves keeps every value of its offset too, but its predicate takes its values beside the
/// offset's, so a group of states that differ only in the offset holds one value of it: under the first register
/// choice, in each group of moved states that differ only in what the state holds and the immediates, each offset (an
/// immediate's fields, Rm's value, or the offsets or addresses a vector gives each element) takes every value the
/// domain gives.
#[test]
fn a_moved_sve_access_keeps_every_value_of_its_offset() {
    let (mut scalable, mut element) = (0, 0);
    for instruction in Arm64::<User>::list_instructions() {
        let is_scalable = to_scalable_access(instruction).is_some();
        if !is_scalable && to_element_access(instruction).is_none() {
            continue;
        }
        let fields = Reference::new(instruction).offset;
        let (types, operands) = to_cases(instruction);
        let offsets: Vec<usize> = (0..types.len())
            .filter(|index| match types[*index] {
                OperandType::UnsignedImmediate(field)
                | OperandType::SignedImmediate(field)
                | OperandType::RegisterValue { field, .. } => fields.contains(&field),
                OperandType::SplitImmediate(split) => {
                    split.iter().all(|field| fields.contains(field))
                }
                OperandType::ElementOffsets { .. } | OperandType::ElementAddresses { .. } => true,
                _ => false,
            })
            .collect();
        let find = |wanted: fn(OperandType) -> bool| types.iter().position(|t| wanted(*t));
        let Some(placement) = find(|t| {
            matches!(
                t,
                OperandType::AccessPlacement
                    | OperandType::ScalableStructurePlacement
                    | OperandType::ElementPlacement
            )
        }) else {
            continue;
        };
        let tag = find(|t| t == OperandType::AddressTag);
        let lower = find(|t| t == OperandType::DataPagePermission(DataPage::Lower));
        let key = |index: usize| {
            to_register_kind(types[index]).is_some()
                || matches!(
                    types[index],
                    OperandType::AccessPlacement
                        | OperandType::ScalableStructurePlacement
                        | OperandType::ElementPlacement
                        | OperandType::AddressTag
                        | OperandType::DataPagePermission(_)
                        | OperandType::CodePlacement
                )
        };
        for states in group(&operands, key).values() {
            let state = states[0];
            let plain = state[placement]
                == OperandValue::AccessPlacement(AccessPlacement::LowerPageStart)
                && tag.is_none_or(|index| state[index] == OperandValue::Bits(0))
                && lower.is_some_and(|index| state[index] == READ_WRITE);
            if plain || !is_first_register_choice(&types, state) {
                continue;
            }
            for index in &offsets {
                if is_scalable {
                    scalable += 1;
                } else {
                    element += 1;
                }
                assert_eq!(
                    count_values(states, *index),
                    Arm64InputDomain
                        .generate_critical_values(types[*index])
                        .count(),
                    "{instruction:?}: {:?}",
                    types[*index]
                );
            }
        }
    }
    assert!(scalable > 0 && element > 0, "{scalable} {element}");
}

/// The kinds of operand in the order the documented rules read them: each kind's values decide what the later kinds
/// take.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Stage {
    Register,
    Selector,
    Placement,
    Condition,
    Flags,
    Field,
    Predicate,
    Data,
    Control,
    Written,
}

/// The stage of an operand, a condition field aside.
const fn to_stage(operand_type: OperandType) -> Stage {
    match operand_type {
        OperandType::RegisterNumber(_)
        | OperandType::VectorRegisterNumber(_)
        | OperandType::PredicateRegisterNumber(_)
        | OperandType::ScalableVectorNumber { .. }
        | OperandType::PredicateNumber(_)
        | OperandType::VectorListNumber(_) => Stage::Register,
        OperandType::SystemRegister(_) => Stage::Selector,
        OperandType::AccessPlacement
        | OperandType::ScalableStructurePlacement
        | OperandType::ElementPlacement
        | OperandType::AddressTag
        | OperandType::DataPagePermission(_)
        | OperandType::CodePlacement => Stage::Placement,
        OperandType::ConditionFlags => Stage::Flags,
        OperandType::ScalablePredicateValue(_) => Stage::Predicate,
        OperandType::FloatingPointControl(_) => Stage::Control,
        OperandType::StatusFlags
        | OperandType::WrittenConditionFlags
        | OperandType::MemoryFill
        | OperandType::WrittenFirstFault => Stage::Written,
        OperandType::AdvancedSimd(operand) => match operand.to_role() {
            SimdRole::Field => Stage::Field,
            SimdRole::Data => Stage::Data,
            SimdRole::Written => Stage::Written,
        },
        OperandType::Remaining(operand) => match operand.to_role() {
            SimdRole::Field => Stage::Field,
            SimdRole::Data => Stage::Data,
            SimdRole::Written => Stage::Written,
        },
        _ if is_in_word(operand_type) => Stage::Field,
        _ => Stage::Data,
    }
}

/// How an operand takes its values in a class of states.
enum Takes {
    /// Each value with every combination of the later operands' values.
    Every(Vec<usize>),
    /// Each value once, beside the other operands that take each of theirs once.
    EachOnce(Vec<usize>),
}

/// What the operands chosen so far decide, as the module documentation states it.
#[derive(Clone, Copy)]
struct Known {
    /// The operands whose value the state holds, one bit each.
    held: u64,
    word: u32,
    undefined: bool,
    moved: bool,
    partial_store: bool,
    holds: Option<bool>,
    first_of_path: bool,
    nonfinite: bool,
    subnormal: bool,
    first_control: bool,
    own_registers: bool,
    partial_predicate: bool,
}

/// The operands chosen so far, those of them that take each of their values once, and the classes found.
struct Walk {
    chosen: Vec<usize>,
    beside: Vec<(usize, Vec<usize>)>,
    classes: Classes,
}

/// What each class of states holds: how many states, and the values each operand that takes each of its values once
/// takes in them.
type Classes = BTreeMap<Vec<Option<usize>>, (usize, BTreeMap<usize, Vec<usize>>)>;

/// The states the module documentation gives an instruction, worked out from the domain's values and the documented
/// rules alone, without the generator.
struct Reference {
    instruction: Instruction<Infallible>,
    types: Vec<OperandType>,
    values: Vec<Vec<OperandValue>>,
    stages: Vec<Stage>,
    /// The operands by stage, each stage in the domain's order.
    order: Vec<usize>,
    /// Each source's rank, in the syntax's order.
    sources: Vec<Option<usize>>,
    /// A conditional compare: it compares two sources where its condition holds and sets the third as flags where it
    /// fails.
    compare: bool,
    condition: Option<usize>,
    flags: Option<usize>,
    stores: bool,
    /// The fields of the offset an access adds to its base.
    offset: Vec<Field>,
    /// Each choice of register numbers, the first naming a register of its own for every operand.
    assignments: Vec<Vec<(usize, usize)>>,
    /// The (fact, operand kind) pairs some class of the states sets.
    witnessed: std::cell::RefCell<std::collections::BTreeSet<String>>,
}

impl Reference {
    fn new(instruction: Instruction<Infallible>) -> Self {
        let domain = Arm64InputDomain;
        let record = instruction.to_record();
        let types: Vec<OperandType> = domain.list_operand_types(instruction).collect();
        let values: Vec<Vec<OperandValue>> = types
            .iter()
            .map(|t| {
                let mut values: Vec<OperandValue> = domain.generate_critical_values(*t).collect();
                for number in domain.generate_distinct_register_numbers(*t) {
                    if !values.contains(&number) {
                        values.push(number);
                    }
                }
                values
            })
            .collect();
        let condition_field = record.and_then(|record| {
            record.operands.iter().find_map(|operand| match *operand {
                Operand::Condition(field) => Some(field),
                _ => None,
            })
        });
        let condition = types
            .iter()
            .position(|t| Some(*t) == condition_field.map(OperandType::UnsignedImmediate));
        let stages: Vec<Stage> = (0..types.len())
            .map(|index| {
                if Some(index) == condition {
                    Stage::Condition
                } else {
                    to_stage(types[index])
                }
            })
            .collect();
        let mut order: Vec<usize> = (0..types.len()).collect();
        order.sort_by_key(|index| stages[*index]);
        let mut rank = 0;
        let sources = (0..types.len())
            .map(|index| {
                let source = Some(index) != condition
                    && matches!(
                        types[index],
                        OperandType::RegisterValue { .. }
                            | OperandType::Address { .. }
                            | OperandType::FloatingPointValue { .. }
                            | OperandType::UnsignedImmediate(_)
                            | OperandType::SignedImmediate(_)
                    );
                source.then(|| {
                    rank += 1;
                    rank - 1
                })
            })
            .collect();
        let mnemonic = record.map_or("", |record| record.mnemonic);
        let compare = ["ccmp", "ccmn", "fccmp", "fccmpe"].contains(&mnemonic);
        let flags = types.iter().position(|t| *t == OperandType::ConditionFlags);
        let structure =
            wcontainers_processor_architecture_arm64::StructureInstruction::new(instruction);
        let stores = LoadStoreInstruction::new(instruction)
            .is_some_and(|load_store| writes(load_store.to_operation().transfer))
            || to_scalable_access(instruction)
                .is_some_and(|access| access.kind == AccessKind::Store)
            || to_element_access(instruction)
                .is_some_and(|access| access.kind == AccessKind::Store)
            || structure.is_some_and(|structure| structure.is_store())
            || wcontainers_processor_architecture_arm64::memory_tagging::TagAccessInstruction::new(
                instruction,
            )
            .is_some_and(|access| access.writes_data());
        // Arm's offsets: an immediate's or a split immediate's fields, a register's with its extension and shift,
        // a structure's register post-index Rm (bits 20:16), an SVE access's Rm or immediate, and an SVE element
        // access's Rm, imm4 (bits 19:16), imm5 (bits 20:16) or the extension of its vector of offsets.
        let rm = Field {
            lowest_bit: 16,
            width: 5,
        };
        let mut offset: Vec<Field> = record.map_or(Vec::new(), |record| {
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
                .collect()
        });
        if structure.is_some_and(|structure| structure.has_register_offset()) {
            offset.push(rm);
        }
        if let Some(access) = to_scalable_access(instruction) {
            match access.offset {
                wcontainers_processor_architecture_arm64::load_store::scalable_access::Offset::Register => {
                    offset.push(rm);
                }
                wcontainers_processor_architecture_arm64::load_store::scalable_access::Offset::Immediate {
                    fields,
                    ..
                } => offset.extend(fields.iter().copied()),
            }
        }
        if let Some(access) = to_element_access(instruction) {
            use wcontainers_processor_architecture_arm64::load_store::scalable_element_access::Addressing;
            match access.addressing {
                Addressing::ScalarPlusScalar | Addressing::VectorPlusScalar => offset.push(rm),
                Addressing::ScalarPlusImmediate => offset.push(Field {
                    lowest_bit: 16,
                    width: 4,
                }),
                Addressing::ScalarPlusVector { extension, .. } => offset.extend(extension),
                Addressing::VectorPlusImmediate => offset.push(Field {
                    lowest_bit: 16,
                    width: 5,
                }),
            }
        }
        let assignments = to_documented_assignments(&types, &values);
        Self {
            instruction,
            types,
            values,
            stages,
            order,
            sources,
            compare,
            condition,
            flags,
            stores,
            offset,
            assignments,
            witnessed: std::cell::RefCell::new(std::collections::BTreeSet::new()),
        }
    }

    fn witness(&self, fact: &str, kind: impl std::fmt::Display) {
        self.witnessed
            .borrow_mut()
            .insert(format!("{fact} | {kind}"));
    }

    fn operands(&self, chosen: &[usize]) -> Vec<OperandValue> {
        chosen
            .iter()
            .zip(&self.values)
            .map(|(value, values)| values[*value])
            .collect()
    }

    fn build(&self, chosen: &[usize]) -> ExecutionState<'static, Arm64<User>> {
        Arm64InputDomain.build_state(self.instruction, &self.operands(chosen))
    }

    fn value(
        &self,
        chosen: &[usize],
        wanted: impl Fn(OperandType) -> bool,
    ) -> Option<OperandValue> {
        self.types
            .iter()
            .position(|t| wanted(*t))
            .map(|index| self.values[index][chosen[index]])
    }

    /// Whether the instruction reads the operand on the path its condition and flags chose: a conditional compare
    /// reads its first two sources where the condition holds and its third where it fails.
    fn is_read(&self, index: usize, known: &Known) -> bool {
        match (self.compare, known.holds, self.sources[index]) {
            (true, Some(holds), Some(rank)) => (rank == 2) != holds,
            _ => true,
        }
    }

    fn compares(&self, known: &Known) -> bool {
        !(self.compare && known.holds == Some(false))
    }

    fn is_offset(&self, index: usize) -> bool {
        match self.types[index] {
            OperandType::UnsignedImmediate(field)
            | OperandType::SignedImmediate(field)
            | OperandType::RegisterValue { field, .. } => self.offset.contains(&field),
            OperandType::SplitImmediate(fields) | OperandType::ProgramCounterOffset(fields) => {
                fields.iter().all(|field| self.offset.contains(field))
            }
            OperandType::ElementOffsets { .. } | OperandType::ElementAddresses { .. } => true,
            OperandType::FirstFaultValue => {
                to_element_access(self.instruction).is_some_and(|access| access.suppresses_faults())
            }
            _ => false,
        }
    }

    /// The value an operand takes where its value cannot change the outcome: the second, but the first for the
    /// pattern in memory, FPCR, a page's permission and a comparand.
    fn representative(&self, index: usize) -> usize {
        let first = matches!(
            self.types[index],
            OperandType::MemoryFill
                | OperandType::FloatingPointControl(_)
                | OperandType::DataPagePermission(_)
                | OperandType::Comparand { .. }
        );
        usize::from(!first).min(self.values[index].len() - 1)
    }

    /// What the stage tells, once its operands are chosen.
    fn learn(&self, mut known: Known, stage: Stage, chosen: &[usize], assignment: usize) -> Known {
        let defaults = |chosen: &[usize]| -> Vec<usize> {
            (0..chosen.len())
                .map(|index| {
                    if self.stages[index] == Stage::Register {
                        chosen[index]
                    } else {
                        0
                    }
                })
                .collect()
        };
        match stage {
            Stage::Register => {
                // The state does not hold a value whose change leaves it as it was.
                let base = defaults(chosen);
                let unchanged = self.build(&base);
                for index in 0..self.types.len() {
                    if self.stages[index] == Stage::Data && self.values[index].len() > 1 {
                        let mut changed = base.clone();
                        changed[index] = 1;
                        if self.build(&changed) == unchanged {
                            known.held &= !(1 << index);
                            self.witness("held", type_name(self.types[index]));
                        }
                    }
                }
                known.own_registers = assignment == 0;
                if assignment != 0 {
                    for (index, value) in &self.assignments[assignment] {
                        if !self.assignments[0].contains(&(*index, *value)) {
                            self.witness("register_representative", type_name(self.types[*index]));
                        }
                    }
                }
                // A reserved pattern the register numbers alone decide.
                let registers: Vec<usize> = (0..self.types.len())
                    .filter(|index| self.stages[*index] == Stage::Register)
                    .collect();
                let word = wcontainers_instruction_input_domain_arm64::encode_word(
                    self.instruction,
                    registers
                        .iter()
                        .map(|index| (self.types[*index], self.values[*index][chosen[*index]])),
                );
                let decided =
                    registers
                        .iter()
                        .fold(self.instruction.to_fixed_bits().mask, |mask, index| {
                            mask | match self.types[*index] {
                                OperandType::RegisterNumber(field)
                                | OperandType::VectorRegisterNumber(field)
                                | OperandType::PredicateRegisterNumber(field)
                                | OperandType::ScalableVectorNumber { field, .. }
                                | OperandType::PredicateNumber(field)
                                | OperandType::VectorListNumber(field) => field.to_bits(u32::MAX),
                                _ => 0,
                            }
                        });
                let reserved = self
                    .instruction
                    .to_record()
                    .map_or(&[][..], |record| record.reserved);
                if reserved
                    .iter()
                    .any(|pattern| pattern.mask & !decided == 0 && pattern.is_matching(word))
                {
                    known.undefined = true;
                    self.witness("undefined", "reserved register pattern");
                }
            }
            Stage::Selector => {
                if let Some(OperandValue::Bits(field)) =
                    self.value(chosen, |t| matches!(t, OperandType::SystemRegister(_)))
                {
                    let field = field as u32;
                    let alone = match self.instruction {
                        Instruction::Sysl => true,
                        Instruction::Sys => to_system_instruction_bytes(field).is_none(),
                        _ => match to_system_register_access(field) {
                            SystemRegisterAccess::Undefined
                            | SystemRegisterAccess::MatrixState
                            | SystemRegisterAccess::Trapped => true,
                            SystemRegisterAccess::Held(_) | SystemRegisterAccess::ReadsZero => {
                                false
                            }
                            _ => self.instruction == Instruction::MsrRegister,
                        },
                    };
                    if alone {
                        known.undefined = true;
                        self.witness("undefined", format!("{:?} encoding", self.instruction));
                    }
                }
            }
            Stage::Placement => {
                let placement = self.types.iter().position(|t| {
                    matches!(
                        t,
                        OperandType::AccessPlacement
                            | OperandType::ScalableStructurePlacement
                            | OperandType::ElementPlacement
                    )
                });
                let tag = self.value(chosen, |t| t == OperandType::AddressTag);
                let lower = self.value(chosen, |t| {
                    t == OperandType::DataPagePermission(DataPage::Lower)
                });
                let upper = self.value(chosen, |t| {
                    t == OperandType::DataPagePermission(DataPage::Upper)
                });
                let code = self.value(chosen, |t| t == OperandType::CodePlacement);
                let place = placement.map(|index| self.values[index][chosen[index]]);
                let at_start = place
                    == Some(OperandValue::AccessPlacement(
                        AccessPlacement::LowerPageStart,
                    ));
                let untagged = matches!(tag, None | Some(OperandValue::Bits(0)));
                let page_read_write = lower == Some(READ_WRITE);
                let code_at_end = code == Some(OperandValue::CodePlacement(CodePlacement::PageEnd));
                known.moved = (placement.is_some() && !(at_start && untagged && page_read_write))
                    || code_at_end;
                if let Some(index) = placement.filter(|_| !at_start) {
                    self.witness("moved", type_name(self.types[index]));
                }
                if placement.is_some() && at_start && !untagged {
                    self.witness("moved", "AddressTag");
                }
                if placement.is_some() && at_start && untagged && !page_read_write {
                    self.witness("moved", "DataPagePermission(Lower)");
                }
                if code_at_end {
                    self.witness("moved", "CodePlacement");
                }
                let straddles = matches!(
                    place,
                    Some(OperandValue::AccessPlacement(
                        AccessPlacement::StraddlesBoundary
                            | AccessPlacement::StraddlesInsideVector
                            | AccessPlacement::StraddlesInsideElement
                    ))
                );
                known.partial_store =
                    self.stores && straddles && page_read_write && upper != Some(READ_WRITE);
                if known.partial_store {
                    self.witness(
                        "partial_store",
                        type_name(self.types[placement.unwrap_or(0)]),
                    );
                    self.witness("partial_store", "DataPagePermission(Lower)");
                    self.witness("partial_store", "DataPagePermission(Upper)");
                    self.witness("partial_store", self.store_kind());
                }
            }
            Stage::Condition => {}
            Stage::Flags => {
                if let (Some(condition), Some(flags)) = (self.condition, self.flags)
                    && let (OperandValue::Bits(code), OperandValue::ConditionFlags(now)) = (
                        self.values[condition][chosen[condition]],
                        self.values[flags][chosen[flags]],
                    )
                {
                    let holds = CONDITIONS[code as usize].holds(now);
                    known.holds = Some(holds);
                    self.witness("condition_holds", "Condition and ConditionFlags");
                    // Only a select or a compare reads by its path; the first condition with the first flags where
                    // it holds, and where it fails, is each path's representative.
                    let mnemonic = self
                        .instruction
                        .to_record()
                        .map_or("", |record| record.mnemonic);
                    let chooses = self.compare
                        || ["csel", "csinc", "csinv", "csneg", "fcsel"].contains(&mnemonic);
                    let OperandValue::Bits(first) = self.values[condition][0] else {
                        panic!("{:?}", self.instruction);
                    };
                    let first_flags = self.values[flags].iter().position(|value| {
                        matches!(value, OperandValue::ConditionFlags(value)
                            if CONDITIONS[first as usize].holds(*value) == holds)
                    });
                    known.first_of_path =
                        !chooses || (chosen[condition] == 0 && Some(chosen[flags]) == first_flags);
                    if !chooses {
                        self.witness("path_representative", "selection");
                    }
                    if chooses && chosen[condition] != 0 {
                        self.witness("path_representative", "Condition");
                    }
                    if chooses && chosen[condition] == 0 && Some(chosen[flags]) != first_flags {
                        self.witness("path_representative", "ConditionFlags");
                    }
                }
            }
            Stage::Field => {
                let in_word: Vec<usize> = (0..self.types.len())
                    .filter(|index| {
                        matches!(
                            self.stages[*index],
                            Stage::Register | Stage::Condition | Stage::Field
                        )
                    })
                    .collect();
                known.word = wcontainers_instruction_input_domain_arm64::encode_word(
                    self.instruction,
                    in_word
                        .iter()
                        .map(|index| (self.types[*index], self.values[*index][chosen[*index]])),
                );
                let reserved = self
                    .instruction
                    .to_record()
                    .map_or(&[][..], |record| record.reserved);
                if reserved
                    .iter()
                    .any(|pattern| pattern.is_matching(known.word))
                {
                    known.undefined = true;
                    self.witness("undefined", "reserved field pattern");
                }
                if is_unallocated(self.instruction, known.word) {
                    known.undefined = true;
                    self.witness("undefined", "unallocated");
                }
                for index in in_word {
                    if self.stages[index] == Stage::Field {
                        self.witness("word", field_kind_name(self.types[index]));
                    }
                }
            }
            Stage::Predicate => {
                if self.types.iter().zip(chosen).zip(&self.values).any(
                    |((operand_type, value), values)| {
                        matches!(operand_type, OperandType::ScalablePredicateValue(_))
                            && values[*value] != OperandValue::Bits(u64::from(u16::MAX))
                    },
                ) {
                    known.partial_predicate = true;
                    self.witness("partial_predicate", "ScalablePredicateValue");
                }
            }
            Stage::Data => {
                // The lanes each floating-point source holds, read from a state whose register numbers are the first
                // choice, so that no later operand's value replaces one.
                let mut first_choice = chosen.to_vec();
                for (index, value) in &self.assignments[0] {
                    first_choice[*index] = *value;
                }
                let state = self.build(&first_choice);
                let Some(word) = to_word(&state) else {
                    return known;
                };
                for operand_type in &self.types {
                    if let Some((lanes, precision)) =
                        to_documented_source_lanes(*operand_type, word, &state)
                    {
                        if lanes.iter().all(|lane| is_nonfinite(*lane, precision)) {
                            known.nonfinite = true;
                            self.witness("nonfinite_source", kind_name(*operand_type));
                        }
                        if lanes.iter().any(|lane| is_subnormal(*lane, precision)) {
                            known.subnormal = true;
                            self.witness("subnormal_source", kind_name(*operand_type));
                        }
                    }
                }
            }
            Stage::Control => {
                known.first_control = true;
                for (index, value) in chosen.iter().enumerate() {
                    if self.stages[index] == Stage::Control && *value != 0 {
                        known.first_control = false;
                        self.witness("first_control", kind_name(self.types[index]));
                    }
                }
            }
            Stage::Written => {}
        }
        known
    }

    /// The kind of store the instruction is.
    fn store_kind(&self) -> String {
        if let Some(load_store) = LoadStoreInstruction::new(self.instruction) {
            return match load_store.to_operation().transfer {
                Transfer::Atomic(_) => "store: Transfer::Atomic(_)".into(),
                transfer => format!("store: Transfer::{transfer:?}"),
            };
        }
        if to_scalable_access(self.instruction).is_some() {
            "store: scalable".into()
        } else if to_element_access(self.instruction).is_some() {
            "store: element".into()
        } else if wcontainers_processor_architecture_arm64::StructureInstruction::new(
            self.instruction,
        )
        .is_some()
        {
            "store: structure".into()
        } else {
            "store: tag".into()
        }
    }

    /// How the operand takes its values, given the operands chosen before it.
    fn takes(&self, index: usize, chosen: &[usize], known: &Known) -> Takes {
        let stage = self.stages[index];
        let every: Vec<usize> = (0..self.values[index].len()).collect();
        let held = known.held & (1 << index) != 0;
        // A source the path does not read, and FPCR where it compares nothing, take each value on the path's first
        // condition and flags.
        if known.first_of_path
            && !known.undefined
            && ((stage == Stage::Data && !self.is_read(index, known) && held)
                || (stage == Stage::Control && !self.compares(known)))
        {
            return Takes::EachOnce(every);
        }
        // An MRS or MSR reaches one register: each other register the state holds takes each value once.
        let reached = |register: HeldRegister| -> Option<Takes> {
            let OperandValue::Bits(field) =
                self.value(chosen, |t| matches!(t, OperandType::SystemRegister(_)))?
            else {
                return None;
            };
            Some(if known.undefined {
                Takes::Every(vec![self.representative(index)])
            } else if to_system_register_access(field as u32)
                == SystemRegisterAccess::Held(register)
            {
                Takes::Every(every.clone())
            } else {
                Takes::EachOnce(every.clone())
            })
        };
        let register = match self.types[index] {
            OperandType::ConditionFlags => Some(HeldRegister::ConditionFlags),
            OperandType::FloatingPointControl(_) => Some(HeldRegister::FloatingPointControl),
            OperandType::StatusFlags => Some(HeldRegister::FloatingPointStatus),
            OperandType::SoftwareThreadId => Some(HeldRegister::SoftwareThreadId),
            OperandType::ProcessStateControl(register) => Some(register),
            _ => None,
        };
        if let Some(takes) = register.and_then(reached) {
            return takes;
        }
        // An MSR (immediate) writes at most one PSTATE control.
        if self.instruction == Instruction::MsrImmediate
            && let OperandType::ProcessStateControl(control) = self.types[index]
        {
            return if known.undefined {
                Takes::Every(vec![self.representative(index)])
            } else if to_written_control(known.word) == Some(control) {
                Takes::Every(every)
            } else {
                Takes::EachOnce(every)
            };
        }
        let values = self.allowed(index, chosen, known);
        let beside = (!known.own_registers || known.partial_predicate)
            && matches!(stage, Stage::Data | Stage::Control | Stage::Written);
        let moved_access = known.moved
            && (to_scalable_access(self.instruction).is_some()
                || to_element_access(self.instruction).is_some())
            && (stage == Stage::Predicate || self.is_offset(index));
        let listed = matches!(self.types[index], OperandType::ListedVectorValue { .. });
        if beside || moved_access || listed {
            Takes::EachOnce(values)
        } else {
            Takes::Every(values)
        }
    }

    /// The values the operand takes, given the operands chosen before it.
    fn allowed(&self, index: usize, chosen: &[usize], known: &Known) -> Vec<usize> {
        let stage = self.stages[index];
        let all: Vec<usize> = (0..self.values[index].len()).collect();
        let one = vec![self.representative(index)];
        // Off the representative path each source takes the value after its rank, every other operand one value.
        if !known.first_of_path
            && matches!(
                stage,
                Stage::Field | Stage::Data | Stage::Control | Stage::Written
            )
        {
            return vec![self.sources[index].map_or(self.representative(index), |rank| rank + 1)];
        }
        let read = self.is_read(index, known);
        let own = |filter: &dyn Fn(OperandValue) -> bool| -> Vec<usize> {
            all.iter()
                .copied()
                .filter(|value| {
                    let value = self.values[index][*value];
                    filter(value)
                        && Arm64InputDomain.is_value_of_word(
                            self.instruction,
                            self.types[index],
                            value,
                            known.word,
                        )
                })
                .collect()
        };
        match stage {
            Stage::Register | Stage::Selector | Stage::Condition => all,
            Stage::Predicate => {
                if known.undefined {
                    one
                } else {
                    all
                }
            }
            Stage::Placement => {
                let place = self.value(chosen, |t| {
                    matches!(
                        t,
                        OperandType::AccessPlacement
                            | OperandType::ScalableStructurePlacement
                            | OperandType::ElementPlacement
                    )
                });
                let reaches_upper = matches!(
                    place,
                    Some(OperandValue::AccessPlacement(
                        AccessPlacement::StraddlesBoundary
                            | AccessPlacement::StraddlesInsideVector
                            | AccessPlacement::StraddlesInsideElement
                            | AccessPlacement::UpperPageStart
                    ))
                );
                let reaches_lower = place
                    != Some(OperandValue::AccessPlacement(
                        AccessPlacement::UpperPageStart,
                    ));
                let past = matches!(
                    self.value(chosen, |t| t == OperandType::AddressTag),
                    Some(OperandValue::Bits(high)) if high & PAST_ADDRESSABLE_BELOW_TAG != 0
                );
                match self.types[index] {
                    _ if known.undefined => one,
                    OperandType::DataPagePermission(_) if past => one,
                    OperandType::DataPagePermission(DataPage::Lower) if !reaches_lower => one,
                    OperandType::DataPagePermission(DataPage::Upper) if !reaches_upper => one,
                    _ => all,
                }
            }
            Stage::Field => {
                if (known.moved && !self.is_offset(index)) || !read {
                    one
                } else {
                    all
                }
            }
            Stage::Flags => {
                if known.moved {
                    one
                } else {
                    all
                }
            }
            Stage::Data => {
                let decided = known.undefined
                    || (known.moved && !known.partial_store && !self.is_offset(index));
                if decided || known.held & (1 << index) == 0 || !read {
                    return one;
                }
                let own = own(&|_| true);
                if own.is_empty() { one } else { own }
            }
            Stage::Control => {
                if known.undefined || !self.compares(known) {
                    return one;
                }
                own(&|value| {
                    let OperandValue::Bits(bits) = value else {
                        return true;
                    };
                    (!known.nonfinite || bits & ROUNDING == 0)
                        && (!(known.nonfinite && !known.subnormal) || bits & FLUSH == 0)
                })
            }
            Stage::Written => match self.types[index] {
                _ if known.undefined => one,
                OperandType::MemoryFill if known.moved && !known.partial_store => one,
                OperandType::MemoryFill => all,
                // No flag and every flag with every control; each flag alone with the first.
                OperandType::StatusFlags if !known.first_control => vec![0, 1],
                _ => all,
            },
        }
    }

    /// Every class of states the documented rules give, with how many states each holds.
    fn to_classes(&self) -> Classes {
        let mut classes = Classes::new();
        for assignment in 0..self.assignments.len() {
            let mut chosen = vec![0; self.types.len()];
            for (index, value) in &self.assignments[assignment] {
                chosen[*index] = *value;
            }
            let known = Known {
                held: u64::MAX,
                word: 0,
                undefined: false,
                moved: false,
                partial_store: false,
                holds: None,
                first_of_path: true,
                nonfinite: false,
                subnormal: false,
                first_control: true,
                own_registers: true,
                partial_predicate: false,
            };
            let start = self
                .order
                .iter()
                .take_while(|index| self.stages[**index] == Stage::Register)
                .count();
            let known = self.learn(known, Stage::Register, &chosen, assignment);
            let mut walk = Walk {
                chosen,
                beside: Vec::new(),
                classes,
            };
            self.descend(start, Stage::Register, known, assignment, &mut walk);
            classes = walk.classes;
        }
        classes
    }

    /// Chooses the operands from `depth` on, the operands before it chosen in `walk`, and adds each class at the end.
    fn descend(
        &self,
        depth: usize,
        last: Stage,
        mut known: Known,
        assignment: usize,
        walk: &mut Walk,
    ) {
        let Walk {
            chosen,
            beside,
            classes,
        } = walk;
        let Some(&index) = self.order.get(depth) else {
            let rows = beside
                .iter()
                .map(|(_, values)| values.len())
                .max()
                .unwrap_or(1);
            let profile: Vec<Option<usize>> = (0..chosen.len())
                .map(|operand| {
                    (!beside.iter().any(|(other, _)| *other == operand)).then_some(chosen[operand])
                })
                .collect();
            let class = classes.entry(profile).or_default();
            class.0 += rows;
            for (operand, values) in beside.iter() {
                let taken = class.1.entry(*operand).or_default();
                taken.extend(values.iter().copied());
                taken.sort_unstable();
                taken.dedup();
            }
            return;
        };
        let stage = self.stages[index];
        for between in [
            Stage::Selector,
            Stage::Placement,
            Stage::Condition,
            Stage::Flags,
            Stage::Field,
            Stage::Predicate,
            Stage::Data,
            Stage::Control,
        ] {
            if last < between && between < stage || (between == last && last < stage) {
                known = self.learn(known, between, chosen, assignment);
            }
        }
        match self.takes(index, chosen, &known) {
            Takes::Every(values) => {
                for value in values {
                    walk.chosen[index] = value;
                    self.descend(depth + 1, stage, known, assignment, walk);
                }
            }
            Takes::EachOnce(values) => {
                walk.chosen[index] = values[0];
                walk.beside.push((index, values));
                self.descend(depth + 1, stage, known, assignment, walk);
                walk.beside.pop();
            }
        }
    }

    /// The class of each generated state, by the same rules, and what each class holds.
    fn classify(&self, states: &[Vec<OperandValue>]) -> Classes {
        let mut classes = Classes::new();
        for state in states {
            let position = |index: usize| {
                self.values[index]
                    .iter()
                    .position(|value| *value == state[index])
            };
            let Some(assignment) = self.assignments.iter().position(|assignment| {
                assignment
                    .iter()
                    .all(|(index, value)| position(*index) == Some(*value))
            }) else {
                classes.entry(vec![None; 1]).or_default().0 += 1;
                continue;
            };
            let mut chosen = vec![0; self.types.len()];
            for (index, value) in &self.assignments[assignment] {
                chosen[*index] = *value;
            }
            let mut known = Known {
                held: u64::MAX,
                word: 0,
                undefined: false,
                moved: false,
                partial_store: false,
                holds: None,
                first_of_path: true,
                nonfinite: false,
                subnormal: false,
                first_control: true,
                own_registers: true,
                partial_predicate: false,
            };
            known = self.learn(known, Stage::Register, &chosen, assignment);
            let mut last = Stage::Register;
            let mut profile: Vec<Option<usize>> = chosen.iter().map(|value| Some(*value)).collect();
            let mut taken: Vec<(usize, usize)> = Vec::new();
            for &index in self
                .order
                .iter()
                .skip_while(|index| self.stages[**index] == Stage::Register)
            {
                let stage = self.stages[index];
                for between in [
                    Stage::Selector,
                    Stage::Placement,
                    Stage::Condition,
                    Stage::Flags,
                    Stage::Field,
                    Stage::Predicate,
                    Stage::Data,
                    Stage::Control,
                ] {
                    if last < between && between < stage || (between == last && last < stage) {
                        known = self.learn(known, between, &chosen, assignment);
                    }
                }
                last = stage;
                // A value the operand's list does not hold is a class of its own, which the rules never give.
                let value = position(index).unwrap_or(usize::MAX);
                match self.takes(index, &chosen, &known) {
                    Takes::Every(values) if values.contains(&value) => chosen[index] = value,
                    Takes::Every(values) => {
                        profile[index] = Some(usize::MAX - 1);
                        chosen[index] = values[0];
                    }
                    Takes::EachOnce(values) => {
                        profile[index] = None;
                        chosen[index] = values[0];
                        taken.push((index, value));
                    }
                }
            }
            for index in 0..profile.len() {
                if profile[index].is_some() && profile[index] != Some(usize::MAX - 1) {
                    profile[index] = Some(chosen[index]);
                }
            }
            let class = classes.entry(profile).or_default();
            class.0 += 1;
            for (index, value) in taken {
                let values = class.1.entry(index).or_default();
                if !values.contains(&value) {
                    values.push(value);
                    values.sort_unstable();
                }
            }
        }
        classes
    }
}

/// Each choice of register numbers the module documentation gives: first every operand names a register of its own
/// (the next ordinary number of its kind), then each names each special register of its kind while the others keep
/// theirs, then each two of a kind name one register, an ordinary one and each special one; operands that encode one
/// field name one register.
fn to_documented_assignments(
    types: &[OperandType],
    values: &[Vec<OperandValue>],
) -> Vec<Vec<(usize, usize)>> {
    let field_of = |t: OperandType| match t {
        OperandType::RegisterNumber(field)
        | OperandType::VectorRegisterNumber(field)
        | OperandType::PredicateRegisterNumber(field)
        | OperandType::ScalableVectorNumber { field, .. }
        | OperandType::PredicateNumber(field)
        | OperandType::VectorListNumber(field) => Some(field),
        _ => None,
    };
    let mut named: Vec<usize> = Vec::new();
    for index in 0..types.len() {
        if let Some(field) = field_of(types[index])
            && !named
                .iter()
                .any(|other| field_of(types[*other]) == Some(field))
        {
            named.push(index);
        }
    }
    if named.is_empty() {
        return vec![Vec::new()];
    }
    let ordinary = |index: usize| -> Vec<OperandValue> {
        Arm64InputDomain
            .generate_distinct_register_numbers(types[index])
            .collect()
    };
    let special = |index: usize| -> Vec<OperandValue> {
        values[index]
            .iter()
            .copied()
            .filter(|value| !ordinary(index).contains(value))
            .collect()
    };
    let mut next = [0_usize; 3];
    let base: Vec<OperandValue> = named
        .iter()
        .map(|index| {
            let kind = usize::from(to_register_kind(types[*index]).unwrap_or(0));
            next[kind] += 1;
            ordinary(*index)[next[kind] - 1]
        })
        .collect();
    let mut choices = vec![base.clone()];
    for (place, index) in named.iter().enumerate() {
        for number in special(*index) {
            let mut choice = base.clone();
            choice[place] = number;
            choices.push(choice);
        }
    }
    for (first, index) in named.iter().enumerate() {
        for (second, other) in named.iter().enumerate().skip(first + 1) {
            if to_register_kind(types[*index]) == to_register_kind(types[*other]) {
                for number in [base[first]].into_iter().chain(special(*index)) {
                    let mut choice = base.clone();
                    choice[first] = number;
                    choice[second] = number;
                    choices.push(choice);
                }
            }
        }
    }
    let mut unique: Vec<Vec<OperandValue>> = Vec::new();
    for choice in choices {
        if !unique.contains(&choice) {
            unique.push(choice);
        }
    }
    unique
        .into_iter()
        .map(|choice| {
            (0..types.len())
                .filter_map(|index| {
                    let field = field_of(types[index])?;
                    let place = named
                        .iter()
                        .position(|other| field_of(types[*other]) == Some(field))?;
                    Some((
                        index,
                        values[index]
                            .iter()
                            .position(|value| *value == choice[place])?,
                    ))
                })
                .collect()
        })
        .collect()
}

/// The name of an operand's kind: its type's, and for an Advanced SIMD or SVE operand its form and lanes.
fn kind_name(operand_type: OperandType) -> String {
    let text = format!("{operand_type:?}");
    let head = |text: &str| text.split(['(', ' ', '{']).next().unwrap_or("").to_string();
    match operand_type {
        OperandType::AdvancedSimd(SimdOperand::Lanes { kind, .. }) => {
            format!("AdvancedSimd::Lanes:{kind:?}")
        }
        OperandType::AdvancedSimd(SimdOperand::Element { kind, .. }) => {
            format!("AdvancedSimd::Element:{kind:?}")
        }
        OperandType::AdvancedSimd(_) => "AdvancedSimd".into(),
        OperandType::Remaining(RemainingOperand::IndexedElement { values, .. }) => {
            format!("Remaining::IndexedElement:{values:?}")
        }
        OperandType::Remaining(operand) => format!("Remaining::{}", head(&format!("{operand:?}"))),
        OperandType::FloatingPointControl(_) | OperandType::DataPagePermission(_) => text,
        _ => head(&text),
    }
}

/// The name of an operand's type.
fn type_name(operand_type: OperandType) -> String {
    format!("{operand_type:?}")
        .split(['(', ' ', '{'])
        .next()
        .unwrap_or("")
        .to_string()
        + match operand_type {
            OperandType::DataPagePermission(DataPage::Lower) => "(Lower)",
            OperandType::DataPagePermission(DataPage::Upper) => "(Upper)",
            _ => "",
        }
}

/// The name of a field's kind, as a fact's witness gives it.
fn field_kind_name(operand_type: OperandType) -> String {
    match operand_type {
        OperandType::AdvancedSimd(_) => "AdvancedSimd(Field)".into(),
        OperandType::Remaining(_) => "Remaining(Field)".into(),
        _ => kind_name(operand_type),
    }
}

/// The lanes of an SVE indexed element, as Arm's encodings place its register and index: Zm at bits 18:16 with i3h
/// (22) and i3l (20:19), or i2 (20:19); Zm at bits 19:16 with i1 (20); and the long forms' Zm at 18:16 with i3h
/// (20:19) and i3l (11), or at 19:16 with i2h (20) and i2l (11). The index chooses `group` lanes of `bits` bits.
fn to_indexed_lanes(
    layout: wcontainers_processor_architecture_arm64::sve_remaining::IndexLayout,
    bits: u32,
    group: u32,
    word: u32,
    vectors: &[u128],
) -> Vec<u64> {
    use wcontainers_processor_architecture_arm64::sve_remaining::IndexLayout as L;
    let (register, index) = match layout {
        L::HighThree => (
            read(word, 16, 3),
            (read(word, 22, 1) << 2) | read(word, 19, 2),
        ),
        L::Two => (read(word, 16, 3), read(word, 19, 2)),
        L::One => (read(word, 16, 4), read(word, 20, 1)),
        L::LongThree => (
            read(word, 16, 3),
            (read(word, 19, 2) << 1) | read(word, 11, 1),
        ),
        L::LongTwo => (
            read(word, 16, 4),
            (read(word, 20, 1) << 1) | read(word, 11, 1),
        ),
    };
    to_lanes(vectors[register as usize], bits)
        [(index * group) as usize..((index + 1) * group) as usize]
        .to_vec()
}

/// The lanes the state holds of a floating-point source whose lanes each give a rounded result of their own: the
/// scalar, Advanced SIMD and `sve_remaining` sources the module documentation names; none for any other operand.
fn to_documented_source_lanes(
    operand_type: OperandType,
    word: u32,
    state: &ExecutionState<'static, Arm64<User>>,
) -> Option<(Vec<u64>, Precision)> {
    match operand_type {
        OperandType::Remaining(RemainingOperand::IndexedElement {
            layout,
            bits,
            group,
            values: ElementValues::FloatingPoint,
        }) => Some((
            to_indexed_lanes(layout, bits, group, word, &state.processor.vector_registers),
            to_lane_precision(bits)?,
        )),
        _ => to_source_lanes(operand_type, word, state),
    }
}

/// For each fact the generator can learn and each operand kind that can set it, an instruction whose states it
/// changes: the smallest such instruction.
const FAMILIES: [(&str, &str, Instruction<Infallible>); 78] = [
    (
        "nonfinite_source",
        "FloatingPointValue",
        Instruction::FcvtDoubleToSingle,
    ),
    (
        "nonfinite_source",
        "ConvertedFloatingPoint",
        Instruction::FcvtasIntegerHalfTo32,
    ),
    (
        "nonfinite_source",
        "AdvancedSimd::Lanes:FloatingPoint",
        Instruction::FcvtxnScalar,
    ),
    (
        "nonfinite_source",
        "AdvancedSimd::Lanes:FloatingPointGrouped",
        Instruction::FmulZZZI64,
    ),
    (
        "nonfinite_source",
        "AdvancedSimd::Lanes:FloatingPointAddend",
        Instruction::FmlaZZZI64,
    ),
    (
        "nonfinite_source",
        "AdvancedSimd::Lanes:ConvertedFloatingPoint",
        Instruction::FcvtasScalarRegister16,
    ),
    (
        "nonfinite_source",
        "AdvancedSimd::Lanes:FloatingPointEstimate",
        Instruction::FrecpeScalarRegister16,
    ),
    (
        "nonfinite_source",
        "AdvancedSimd::Element:FloatingPoint",
        Instruction::FmulScalarRegisterElement16,
    ),
    (
        "nonfinite_source",
        "AdvancedSimd::Element:FloatingPointGrouped",
        Instruction::Fmlal2VectorElement,
    ),
    (
        "nonfinite_source",
        "Remaining::SizedFloatingPoint",
        Instruction::FlogbZPmZ,
    ),
    (
        "nonfinite_source",
        "Remaining::IndexedElement:FloatingPoint",
        Instruction::FmulZZZI64,
    ),
    (
        "subnormal_source",
        "FloatingPointValue",
        Instruction::FaddDouble,
    ),
    (
        "subnormal_source",
        "AdvancedSimd::Lanes:FloatingPoint",
        Instruction::FmulScalarRegisterElement16,
    ),
    (
        "subnormal_source",
        "AdvancedSimd::Lanes:FloatingPointGrouped",
        Instruction::FmulZZZI64,
    ),
    (
        "subnormal_source",
        "AdvancedSimd::Lanes:FloatingPointAddend",
        Instruction::FmlaZZZI64,
    ),
    (
        "subnormal_source",
        "AdvancedSimd::Element:FloatingPoint",
        Instruction::FmulScalarRegisterElement16,
    ),
    (
        "subnormal_source",
        "AdvancedSimd::Element:FloatingPointGrouped",
        Instruction::Fmlal2VectorElement,
    ),
    (
        "subnormal_source",
        "Remaining::IndexedElement:FloatingPoint",
        Instruction::FmulZZZI64,
    ),
    (
        "first_control",
        "FloatingPointControl(SingleOrDouble)",
        Instruction::ScvtfIntegerImmediate32ToDouble,
    ),
    (
        "first_control",
        "FloatingPointControl(Half)",
        Instruction::FcvtasIntegerHalfTo32,
    ),
    (
        "first_control",
        "FloatingPointControl(Conversion)",
        Instruction::FcvtHalfToDouble,
    ),
    (
        "partial_predicate",
        "ScalablePredicateValue",
        Instruction::ScvtfZPmZHtoH,
    ),
    (
        "register_representative",
        "RegisterNumber",
        Instruction::Asrv32,
    ),
    (
        "register_representative",
        "VectorRegisterNumber",
        Instruction::TbxVectorOne,
    ),
    (
        "register_representative",
        "PredicateRegisterNumber",
        Instruction::Wrffr,
    ),
    (
        "register_representative",
        "ScalableVectorNumber",
        Instruction::PmullbZZZ128,
    ),
    (
        "register_representative",
        "PredicateNumber",
        Instruction::ScvtfZPmZHtoH,
    ),
    (
        "register_representative",
        "VectorListNumber",
        Instruction::St1I64,
    ),
    ("held", "RegisterValue", Instruction::Fmov32ToHalf),
    ("held", "Address", Instruction::Autdza),
    ("held", "FloatingPointValue", Instruction::FcselHalf),
    (
        "held",
        "ConvertedInteger",
        Instruction::ScvtfIntegerImmediate32ToDouble,
    ),
    ("held", "Comparand", Instruction::Casp64),
    ("held", "VectorValue", Instruction::AddScalar),
    ("held", "PredicateValue", Instruction::Pfirst),
    ("held", "RegisterBound", Instruction::Whilerw),
    ("held", "RegisterNearSaturation", Instruction::SqdecpXP),
    ("held", "ScalableVectorValue", Instruction::PmullbZZZ128),
    ("held", "AdvancedSimd", Instruction::TbxVectorFour),
    ("moved", "AccessPlacement", Instruction::Ld1I64),
    (
        "moved",
        "ScalableStructurePlacement",
        Instruction::St2bImmediate,
    ),
    ("moved", "ElementPlacement", Instruction::Ldnt1hZZR32),
    ("moved", "AddressTag", Instruction::Ld1I64),
    ("moved", "DataPagePermission(Lower)", Instruction::Ld1I64),
    ("moved", "CodePlacement", Instruction::Blr),
    ("partial_store", "AccessPlacement", Instruction::Stllr32),
    (
        "partial_store",
        "ScalableStructurePlacement",
        Instruction::St2bImmediate,
    ),
    ("partial_store", "ElementPlacement", Instruction::Stnt1hZZR),
    (
        "partial_store",
        "DataPagePermission(Lower)",
        Instruction::Stllr32,
    ),
    (
        "partial_store",
        "DataPagePermission(Upper)",
        Instruction::Stllr32,
    ),
    (
        "partial_store",
        "store: Transfer::Store",
        Instruction::Stllr32,
    ),
    (
        "partial_store",
        "store: Transfer::StoreExclusive",
        Instruction::Stlxr32,
    ),
    (
        "partial_store",
        "store: Transfer::Atomic(_)",
        Instruction::Ldadd32,
    ),
    (
        "partial_store",
        "store: Transfer::CompareAndSwapPair",
        Instruction::Casp64,
    ),
    ("partial_store", "store: scalable", Instruction::StrPXI),
    ("partial_store", "store: element", Instruction::Stnt1bZZR),
    ("partial_store", "store: structure", Instruction::St1I64),
    ("partial_store", "store: tag", Instruction::Stz2gImmediate64),
    (
        "word",
        "UnsignedImmediate",
        Instruction::Rev64VectorRegister,
    ),
    ("word", "ShiftAmount", Instruction::AddShiftedRegister32),
    ("word", "BitmaskImmediate", Instruction::AndImmediate32),
    ("word", "SplitImmediate", Instruction::AsrZZI),
    ("word", "EveryValue", Instruction::Sqxtnb),
    (
        "word",
        "AdvancedSimd(Field)",
        Instruction::SqshlScalarImmediate,
    ),
    ("word", "Remaining(Field)", Instruction::Fexpa),
    (
        "undefined",
        "reserved register pattern",
        Instruction::Casp64,
    ),
    (
        "undefined",
        "reserved field pattern",
        Instruction::Rev64VectorRegister,
    ),
    ("undefined", "unallocated", Instruction::FaddZZZ),
    ("undefined", "Sys encoding", Instruction::Sys),
    (
        "undefined",
        "MsrRegister encoding",
        Instruction::MsrRegister,
    ),
    ("undefined", "Mrs encoding", Instruction::Mrs),
    (
        "condition_holds",
        "Condition and ConditionFlags",
        Instruction::CcmnImmediate32,
    ),
    (
        "path_representative",
        "Condition",
        Instruction::CcmnImmediate32,
    ),
    (
        "path_representative",
        "ConditionFlags",
        Instruction::CcmnImmediate32,
    ),
    ("path_representative", "selection", Instruction::BCond),
    // And an instruction of each rule that reads these facts with more: the PSTATE control an MSR (immediate)
    // writes, FPCR where a compare compares nothing, and FFR as the offset of a first-fault load.
    ("word", "UnsignedImmediate", Instruction::MsrImmediate),
    (
        "condition_holds",
        "Condition and ConditionFlags",
        Instruction::FccmpSingle,
    ),
    (
        "moved",
        "AccessPlacement",
        Instruction::Ldff1bGatherImmediate32,
    ),
];

/// Every fact the generator learns, from every operand kind that can set it, decides the states: for one instruction
/// of each (fact, kind) pair, the classes of states the module documentation gives (worked out here from the domain's
/// values and the documented rules, without the generator), how many states each holds and the values each operand
/// that takes each of its values once takes in it, equal those the generator makes; and the pair is set somewhere in
/// them. The generator is asked for at most the documented number of states, so one that makes more fails here
/// without making the rest; for the first instruction it is asked for one fewer, and gives none.
#[test]
fn every_fact_from_every_operand_kind_gives_the_documented_states() {
    let mut failures = Vec::new();
    let mut done: BTreeMap<String, (usize, std::collections::BTreeSet<String>)> = BTreeMap::new();
    for (fact, kind, instruction) in FAMILIES {
        let name = format!("{instruction:?}");
        if !done.contains_key(&name) {
            let reference = Reference::new(instruction);
            let expected = reference.to_classes();
            let states: usize = expected.values().map(|(rows, _)| rows).sum();
            if states == 0 {
                failures.push(format!("{name}: documents no states"));
            }
            // Under the documented count the walk stops at the state after its bound, having made only that many.
            for bound in [0, states / 2, states.saturating_sub(1)] {
                let given =
                    CriticalValueCut::default().generate_operands_within(instruction, bound);
                if given != Err(BeyondBound { made: bound + 1 }) {
                    failures.push(format!(
                        "{name} ({states} documented states): asked for at most {bound}, gave {:?}",
                        given.map(|operands| operands.len())
                    ));
                }
            }
            let Ok(operands) =
                CriticalValueCut::default().generate_operands_within(instruction, states)
            else {
                failures.push(format!("{name}: more than the documented {states} states"));
                done.insert(name.clone(), (states, reference.witnessed.take()));
                continue;
            };
            // Over the documented count the bound changes nothing.
            if CriticalValueCut::default().generate_operands_within(instruction, states + 1)
                != Ok(operands.clone())
            {
                failures.push(format!(
                    "{name}: asked for at most {} states, gave other states than at most {states}",
                    states + 1
                ));
            }
            let actual = reference.classify(&operands);
            if expected != actual {
                let missing: Vec<_> = expected
                    .iter()
                    .filter(|(k, v)| actual.get(*k) != Some(v))
                    .take(3)
                    .collect();
                let extra: Vec<_> = actual
                    .iter()
                    .filter(|(k, v)| expected.get(*k) != Some(v))
                    .take(3)
                    .collect();
                failures.push(format!(
                    "{name}: documented {states} states in {} classes, generated {} in {}; documented, not \
                     generated: {missing:?}; generated, not documented: {extra:?}",
                    expected.len(),
                    operands.len(),
                    actual.len()
                ));
            }
            println!("FAMILY {name} {states} {}", operands.len());
            done.insert(name.clone(), (states, reference.witnessed.take()));
        }
        let pair = format!("{fact} | {kind}");
        if !done[&name].1.contains(&pair) {
            failures.push(format!("{name} never sets {pair}: {:?}", done[&name].1));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
