//! What the module documentation promises of the states, checked on every listed instruction's states: the FPCR bits a
//! chip holds, register numbers chosen together, an access that only moves, FPSR beside FPCR, a system register
//! encoding that decides the outcome alone, and a condition that only chooses a path.

use std::collections::BTreeMap;
use std::convert::Infallible;

use wcontainers_distinguishing_state_generator_arm64::CriticalValueCut;
use wcontainers_instruction_input_domain::InstructionInputDomain;
use wcontainers_instruction_input_domain_arm64::{
    AccessPlacement, Arm64InputDomain, CodePlacement, DataPage, OperandType, OperandValue,
    advanced_simd, sve_remaining,
};
use wcontainers_processor_architecture::{MemoryDelta, ProcessorArchitecture};
use wcontainers_processor_architecture_arm64::floating_point::Precision;
use wcontainers_processor_architecture_arm64::load_store::Transfer;
use wcontainers_processor_architecture_arm64::operand::{Operand, RegisterThirtyOne};
use wcontainers_processor_architecture_arm64::scalable::is_unallocated;
use wcontainers_processor_architecture_arm64::system_instruction::to_system_instruction_bytes;
use wcontainers_processor_architecture_arm64::system_register::{
    SystemRegisterAccess, to_system_register_access,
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

/// The word each state of the instruction holds at its program counter, little-endian, keyed by its operands; none
/// where memory does not hold all four bytes.
fn to_words(instruction: Instruction<Infallible>) -> BTreeMap<String, Option<u32>> {
    CriticalValueCut::default()
        .generate_states_with_operands(instruction)
        .map(|(operands, state)| {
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
            let word = (0..4).try_fold(0, |word, offset: u64| {
                Some(word | u32::from(byte(program_counter.wrapping_add(offset))?) << (8 * offset))
            });
            (format!("{operands:?}"), word)
        })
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

/// Whether every register number operand of the state names a register of its own: an ordinary one, another than any
/// other field's. Only under this first choice do the other operands take every combination.
fn is_first_register_choice(types: &[OperandType], state: &[OperandValue]) -> bool {
    let numbers: Vec<usize> = (0..types.len())
        .filter(|index| {
            matches!(
                types[*index],
                OperandType::RegisterNumber(_)
                    | OperandType::VectorRegisterNumber(_)
                    | OperandType::PredicateRegisterNumber(_)
                    | OperandType::ScalableVectorNumber { .. }
                    | OperandType::PredicateNumber(_)
                    | OperandType::VectorListNumber(_)
            )
        })
        .collect();
    numbers.iter().all(|index| {
        Arm64InputDomain
            .generate_distinct_register_numbers(types[*index])
            .any(|number| number == state[*index])
    }) && numbers.iter().all(|first| {
        numbers
            .iter()
            .all(|second| types[*first] == types[*second] || state[*first] != state[*second])
    })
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
    let (mut other_control, mut alone) = (0, 0);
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
    }
    assert!(other_control > 0 && alone > 0, "{other_control} {alone}");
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
                    SystemRegisterAccess::Undefined | SystemRegisterAccess::Trapped => true,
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
/// sources; every other condition and flags take one value of each source.
#[test]
fn only_the_first_condition_and_flags_of_each_path_vary_the_sources() {
    let domain = Arm64InputDomain;
    let (mut first, mut other) = (0, 0);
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
            } else {
                other += 1;
                for index in &sources {
                    assert_eq!(
                        count_values(states, *index),
                        1,
                        "{instruction:?}: {:?}",
                        types[*index]
                    );
                }
            }
        }
    }
    assert!(first > 0 && other > 0, "{first} {other}");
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

/// A floating-point source that is a NaN or an infinity (every lane of it, at the lanes the word gives) rounds no
/// result, so the rounding mode takes one value; with no subnormal source nothing is flushed, so the flush controls
/// take one value too; otherwise each takes every value the domain gives it. Under the first register choice, with
/// every element active and no condition, where the values take every combination, in a word the list does not mark
/// unallocated. Only the scalar floating-point instructions: the register numbers of the others are fields of their
/// own operands, which this test does not read as a register choice.
#[test]
fn a_nonfinite_source_leaves_the_rounding_mode_one_value() {
    let domain = Arm64InputDomain;
    let (mut nonfinite, mut finite) = (0, 0);
    for instruction in Arm64::<User>::list_instructions() {
        let Some(record) = instruction.to_record() else {
            continue;
        };
        let conditional = record
            .operands
            .iter()
            .any(|operand| matches!(operand, Operand::Condition(_)));
        let (types, operands) = to_cases(instruction);
        let Some(control) = types
            .iter()
            .position(|t| matches!(t, OperandType::FloatingPointControl(_)))
        else {
            continue;
        };
        let scalable = types.iter().any(|t| {
            matches!(
                t,
                OperandType::ScalablePredicateValue(_)
                    | OperandType::SystemRegister(_)
                    | OperandType::ScalableVectorValue { .. }
            )
        });
        if conditional || scalable || record.class != InstructionClass::FloatingPoint {
            continue;
        }
        let words = to_words(instruction);
        let reserved = record.reserved;
        // The values of FPCR's bits under the mask that the domain gives the word's FPCR operand.
        let distinct = |mask: u64, word: u32| {
            let mut seen: Vec<u64> = Vec::new();
            for value in domain.generate_critical_values(types[control]) {
                if let OperandValue::Bits(bits) = value
                    && domain.is_value_of_word(instruction, types[control], value, word)
                    && !seen.contains(&(bits & mask))
                {
                    seen.push(bits & mask);
                }
            }
            seen.len()
        };
        // FPSR takes each flag alone only beside FPCR's first value, so the groups leave it out too.
        for states in group(&operands, |index| {
            index != control && types[index] != OperandType::StatusFlags
        })
        .values()
        {
            let state = states[0];
            let Some(word) = words[&format!("{state:?}")] else {
                continue;
            };
            if !is_first_register_choice(&types, state)
                || reserved.iter().any(|pattern| pattern.is_matching(word))
                || is_unallocated(instruction, word)
            {
                continue;
            }
            let (mut any_nonfinite, mut any_subnormal) = (false, false);
            for (index, operand_type) in types.iter().enumerate() {
                let value = state[index];
                match (*operand_type, value) {
                    (
                        OperandType::FloatingPointValue { precision, .. }
                        | OperandType::ConvertedFloatingPoint { precision, .. },
                        OperandValue::Bits(bits),
                    ) => {
                        let (exponent, fraction) = to_exponent_and_fraction(bits, precision);
                        any_nonfinite |= exponent == (1 << precision.to_exponent_bits()) - 1;
                        any_subnormal |= exponent == 0 && fraction != 0;
                    }
                    (OperandType::AdvancedSimd(operand), _) => {
                        any_nonfinite |= advanced_simd::is_nonfinite(operand, value, word);
                        any_subnormal |= advanced_simd::is_subnormal(operand, value, word);
                    }
                    (OperandType::Remaining(operand), _) => {
                        any_nonfinite |= sve_remaining::is_nonfinite(operand, value, word);
                        any_subnormal |= sve_remaining::is_subnormal(operand, value, word);
                    }
                    _ => {}
                }
            }
            let count = |mask: u64| {
                let mut seen: Vec<u64> = Vec::new();
                for state in states {
                    if let OperandValue::Bits(bits) = state[control]
                        && !seen.contains(&(bits & mask))
                    {
                        seen.push(bits & mask);
                    }
                }
                seen.len()
            };
            if any_nonfinite {
                nonfinite += 1;
                assert_eq!(count(ROUNDING), 1, "{instruction:?}");
                let flush = if any_subnormal {
                    distinct(FLUSH, word)
                } else {
                    1
                };
                assert_eq!(count(FLUSH), flush, "{instruction:?}");
            } else {
                finite += 1;
                assert_eq!(count(ROUNDING), distinct(ROUNDING, word), "{instruction:?}");
            }
        }
    }
    assert!(nonfinite > 0 && finite > 0, "{nonfinite} {finite}");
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
