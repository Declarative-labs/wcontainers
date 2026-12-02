//! What the module documentation promises of the states, checked on every listed instruction's states: the FPCR bits a
//! chip holds, register numbers chosen together, an access that only moves, FPSR beside FPCR, a system register
//! encoding that decides the outcome alone, a condition that only chooses a path, a source that rounds nothing, a
//! predicate that leaves an element inactive, the one PSTATE control an MSR (immediate) writes, a moved SVE load, and
//! a page an access does not reach.

use std::collections::BTreeMap;
use std::convert::Infallible;

use wcontainers_distinguishing_state_generator_arm64::CriticalValueCut;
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
