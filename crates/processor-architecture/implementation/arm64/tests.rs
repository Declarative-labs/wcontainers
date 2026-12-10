//! Each formula against cases worked out by hand from the manual.

use alloc::borrow::Cow;
use alloc::vec;
use alloc::vec::Vec;
use core::convert::Infallible;

use wcontainers_processor_architecture::{
    ExecutionState, MemoryDelta, ProcessorArchitecture, Simulator,
};

use crate::encoding::{
    COND, Field, FixedBits, IMM7, IMM9, IMM12, IMM16, RD, RDVL_IMM6, RM, RN, RT, RT2, SHIFT,
    SHIFT_IMM6,
};
use crate::*;

/// A 4 KiB page.
const PAGE: u64 = 1 << 12;
const CODE: u64 = PAGE;
const DATA: u64 = 2 * PAGE;
const UPPER_DATA: u64 = 3 * PAGE;
const SIGN_BIT: u64 = 1 << 63;
/// The memory of a step that reads none: no change, so every byte zero and unmapped.
const NO_MEMORY: &[MemoryDelta<'static, Arm64<User>>] = &[];

/// No choice for any case the manual leaves open.
const NO_CHOICES: LoadStoreChoices = LoadStoreChoices {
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
};

const fn to_load_store(
    instruction: Instruction<Infallible>,
    choices: LoadStoreChoices,
) -> PreciseInstruction<Infallible> {
    match LoadStoreInstruction::new(instruction) {
        Some(instruction) => PreciseInstruction::LoadStore {
            instruction,
            choices,
        },
        None => panic!("a load or store"),
    }
}

const LOAD: PreciseInstruction<Infallible> = to_load_store(
    Instruction::LdrImmediateUnsignedOffset64,
    LoadStoreChoices {
        misaligned_stack_pointer: Some(MisalignedStackPointer::Faults),
        ..NO_CHOICES
    },
);
const STORE: PreciseInstruction<Infallible> = to_load_store(
    Instruction::StrImmediateUnsignedOffset64,
    LoadStoreChoices {
        misaligned_stack_pointer: Some(MisalignedStackPointer::Faults),
        across_fault: Some(StoreAcrossFault::WritesNothing),
        ..NO_CHOICES
    },
);

const fn to_store_pair(across_fault: StoreAcrossFault) -> PreciseInstruction<Infallible> {
    to_load_store(
        Instruction::StpSignedOffset64,
        LoadStoreChoices {
            misaligned_stack_pointer: Some(MisalignedStackPointer::Faults),
            across_fault: Some(across_fault),
            ..NO_CHOICES
        },
    )
}

const fn to_post_index_load(
    into_base: LoadIntoBaseWithWriteback,
) -> PreciseInstruction<Infallible> {
    to_load_store(
        Instruction::LdrImmediatePostIndex64,
        LoadStoreChoices {
            misaligned_stack_pointer: Some(MisalignedStackPointer::Faults),
            load_into_base: Some(into_base),
            ..NO_CHOICES
        },
    )
}

const READ_WRITE: PagePermission = PagePermission::Mapped {
    data_access: DataAccess::ReadWrite,
    instruction_fetch: InstructionFetch::Forbidden,
};
const READ_ONLY: PagePermission = PagePermission::Mapped {
    data_access: DataAccess::ReadOnly,
    instruction_fetch: InstructionFetch::Forbidden,
};
const FORBIDDEN: PagePermission = PagePermission::Mapped {
    data_access: DataAccess::Forbidden,
    instruction_fetch: InstructionFetch::Forbidden,
};

fn to_documented(instruction: Instruction<Infallible>) -> PreciseInstruction<Infallible> {
    match DocumentedInstruction::new(instruction) {
        Some(documented) => PreciseInstruction::Documented(documented),
        None => panic!("{instruction:?} has one documented behavior"),
    }
}

fn encode(instruction: Instruction<Infallible>, fields: &[(Field, u32)]) -> u32 {
    fields
        .iter()
        .fold(instruction.to_fixed_bits().value, |word, (field, value)| {
            word | field.to_bits(*value)
        })
}

/// The state about to run the word, with every register zero and the data pages as given.
fn to_state(
    word: u32,
    lower: PagePermission,
    upper: PagePermission,
) -> ExecutionState<'static, Arm64<User>> {
    let readable_and_executable = PagePermission::Mapped {
        data_access: DataAccess::ReadOnly,
        instruction_fetch: InstructionFetch::Allowed,
    };
    let data: Vec<u8> = (0..2 * PAGE).map(|offset| offset as u8).collect();
    ExecutionState {
        processor: Processor {
            program_counter: CODE,
            ..ZERO_PROCESSOR
        },
        memory_mutations: vec![
            MemoryDelta::PermissionAssignment {
                addresses: CODE..CODE + PAGE,
                permission: readable_and_executable,
            },
            MemoryDelta::ValueAssignment {
                start: CODE,
                bytes: Cow::Owned(word.to_le_bytes().to_vec()),
            },
            MemoryDelta::ValueAssignment {
                start: DATA,
                bytes: Cow::Owned(data),
            },
            MemoryDelta::PermissionAssignment {
                addresses: DATA..UPPER_DATA,
                permission: lower,
            },
            MemoryDelta::PermissionAssignment {
                addresses: UPPER_DATA..UPPER_DATA + PAGE,
                permission: upper,
            },
        ],
    }
}

/// The value the data pages hold at an address: each byte is the low byte of its offset.
fn to_loaded(address: u64) -> u64 {
    u64::from_le_bytes(core::array::from_fn(|byte| {
        (address - DATA + byte as u64) as u8
    }))
}

/// Simulates and returns the state after and the memory mutations the instruction made.
fn run(
    precise: PreciseInstruction<Infallible>,
    before: ExecutionState<'static, Arm64<User>>,
) -> (Processor<()>, Vec<MemoryDelta<'static, Arm64<User>>>) {
    let given = before.memory_mutations.len();
    let Ok(mut after) = precise.simulate_state(before);
    let made = after.memory_mutations.split_off(given);
    (after.processor.processor, made)
}

fn assert_completed(before: &Processor<()>, after: &Processor<()>) {
    assert_eq!(after.program_counter, before.program_counter + 4);
    assert_eq!(after.exception, None);
}

fn assert_raised(after: &Processor<()>, exception: Exception) {
    assert_eq!(after.program_counter, CODE);
    assert_eq!(after.exception, Some(exception));
}

const fn to_data_abort(status: FaultStatus, access: AccessDirection, address: u64) -> Exception {
    Exception::DataAbort {
        status,
        access,
        address,
    }
}

#[test]
fn every_encoding_is_its_fixed_bits_and_its_fields() {
    let operands: [(Instruction<Infallible>, &[Field]); 10] = [
        (
            Instruction::AddShiftedRegister64,
            &[RD, RN, RM, SHIFT, SHIFT_IMM6],
        ),
        (
            Instruction::AddsShiftedRegister64,
            &[RD, RN, RM, SHIFT, SHIFT_IMM6],
        ),
        (Instruction::Csel64, &[RD, RN, RM, COND]),
        (Instruction::LdrImmediateUnsignedOffset64, &[RT, RN, IMM12]),
        (Instruction::StrImmediateUnsignedOffset64, &[RT, RN, IMM12]),
        (Instruction::StpSignedOffset64, &[RT, RN, RT2, IMM7]),
        (Instruction::LdrImmediatePostIndex64, &[RT, RN, IMM9]),
        (Instruction::Brk, &[IMM16]),
        (Instruction::Rdvl, &[RD, RDVL_IMM6]),
        (Instruction::MrsCtrEl0, &[RT]),
    ];
    for (instruction, _) in operands {
        assert!(
            Arm64::<User>::list_instructions().any(|listed| listed == instruction),
            "{instruction:?} is listed"
        );
    }
    for (instruction, fields) in operands {
        let fixed = instruction.to_fixed_bits();
        assert_eq!(fixed.value & !fixed.mask, 0, "{instruction:?}");
        let covered = fields.iter().try_fold(fixed.mask, |covered, field| {
            (covered & field.to_mask() == 0).then_some(covered | field.to_mask())
        });
        assert_eq!(covered, Some(u32::MAX), "{instruction:?}");
    }
}

#[test]
fn signed_fields_extend_their_sign() {
    assert_eq!(IMM9.read_signed(IMM9.to_bits(0x1FF)), -1);
    assert_eq!(IMM9.read_signed(IMM9.to_bits(0x100)), -256);
    assert_eq!(IMM9.read_signed(IMM9.to_bits(0xFF)), 255);
}

#[test]
fn add_shifts_its_second_operand() {
    let word = encode(
        Instruction::AddShiftedRegister64,
        &[(RD, 0), (RN, 1), (RM, 2), (SHIFT, 0), (SHIFT_IMM6, 2)],
    );
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.general_purpose_registers[1] = 5;
    before.processor.general_purpose_registers[2] = 3;
    let processor = before.processor.clone();
    let (after, written) = run(to_documented(Instruction::AddShiftedRegister64), before);
    assert_completed(&processor, &after);
    assert_eq!(after.general_purpose_registers[0], 17);
    assert!(written.is_empty());
}

#[test]
fn add_shifts_arithmetically_wraps_and_keeps_the_flags() {
    let word = encode(
        Instruction::AddShiftedRegister64,
        &[(RD, 0), (RN, 1), (RM, 2), (SHIFT, 2), (SHIFT_IMM6, 63)],
    );
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.general_purpose_registers[1] = 1;
    before.processor.general_purpose_registers[2] = SIGN_BIT;
    before.processor.condition_flags = Nzcv::from(ConditionFlags::CARRY);
    let (after, _) = run(to_documented(Instruction::AddShiftedRegister64), before);
    assert_eq!(after.general_purpose_registers[0], 0);
    assert_eq!(
        ConditionFlags::from(after.condition_flags),
        ConditionFlags::CARRY
    );
}

#[test]
fn add_with_the_reserved_shift_is_undefined() {
    let word = encode(
        Instruction::AddShiftedRegister64,
        &[(RD, 0), (RN, 1), (RM, 2), (SHIFT, 3)],
    );
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.general_purpose_registers[1] = 1;
    let (after, _) = run(to_documented(Instruction::AddShiftedRegister64), before);
    assert_raised(&after, Exception::UndefinedInstruction);
    assert_eq!(after.general_purpose_registers[0], 0);
}

#[test]
fn add_reads_and_discards_the_zero_register() {
    let word = encode(
        Instruction::AddShiftedRegister64,
        &[(RD, 31), (RN, 31), (RM, 1)],
    );
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.general_purpose_registers[1] = 7;
    before.processor.stack_pointer = 9;
    let processor = before.processor.clone();
    let (after, _) = run(to_documented(Instruction::AddShiftedRegister64), before);
    assert_eq!(
        after.general_purpose_registers,
        processor.general_purpose_registers
    );
    assert_eq!(after.stack_pointer, 9);
}

#[test]
fn adds_sets_overflow_and_negative() {
    let word = encode(
        Instruction::AddsShiftedRegister64,
        &[(RD, 0), (RN, 1), (RM, 2)],
    );
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.general_purpose_registers[1] = i64::MAX as u64;
    before.processor.general_purpose_registers[2] = 1;
    let (after, _) = run(to_documented(Instruction::AddsShiftedRegister64), before);
    assert_eq!(after.general_purpose_registers[0], SIGN_BIT);
    assert_eq!(
        ConditionFlags::from(after.condition_flags),
        ConditionFlags::NEGATIVE | ConditionFlags::OVERFLOW
    );
}

#[test]
fn adds_sets_zero_and_carry() {
    let word = encode(
        Instruction::AddsShiftedRegister64,
        &[(RD, 0), (RN, 1), (RM, 2)],
    );
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.general_purpose_registers[1] = u64::MAX;
    before.processor.general_purpose_registers[2] = 1;
    before.processor.condition_flags = Nzcv::from(ConditionFlags::NEGATIVE);
    let (after, _) = run(to_documented(Instruction::AddsShiftedRegister64), before);
    assert_eq!(after.general_purpose_registers[0], 0);
    assert_eq!(
        ConditionFlags::from(after.condition_flags),
        ConditionFlags::ZERO | ConditionFlags::CARRY
    );
}

#[test]
fn csel_selects_by_its_condition() {
    // EQ is 0, NE is 1, GT is 12 and NV is 15.
    for (condition, flags, selected) in [
        (0, ConditionFlags::ZERO, 11),
        (1, ConditionFlags::ZERO, 22),
        (12, ConditionFlags::empty(), 11),
        (12, ConditionFlags::NEGATIVE, 22),
        (15, ConditionFlags::empty(), 11),
    ] {
        let word = encode(
            Instruction::Csel64,
            &[(RD, 0), (RN, 1), (RM, 2), (COND, condition)],
        );
        let mut before = to_state(word, READ_WRITE, READ_WRITE);
        before.processor.general_purpose_registers[1] = 11;
        before.processor.general_purpose_registers[2] = 22;
        before.processor.condition_flags = Nzcv::from(flags);
        let (after, _) = run(to_documented(Instruction::Csel64), before);
        assert_eq!(
            after.general_purpose_registers[0], selected,
            "condition {condition}"
        );
        assert_eq!(ConditionFlags::from(after.condition_flags), flags);
    }
}

#[test]
fn ldr_loads_at_its_scaled_offset() {
    let word = encode(
        Instruction::LdrImmediateUnsignedOffset64,
        &[(RT, 0), (RN, 1), (IMM12, 2)],
    );
    let mut before = to_state(word, READ_ONLY, READ_ONLY);
    before.processor.general_purpose_registers[1] = DATA;
    let processor = before.processor.clone();
    let (after, written) = run(LOAD, before);
    assert_completed(&processor, &after);
    assert_eq!(after.general_purpose_registers[0], to_loaded(DATA + 16));
    assert!(written.is_empty());
}

/// A tag in the top byte of a lower-half address, which TBI0 leaves out of translation.
const TAG: u64 = 0xA5 << 56;

#[test]
fn ldr_and_str_leave_a_tag_out_and_keep_it_in_the_fault_address_as_chosen() {
    let load = encode(
        Instruction::LdrImmediateUnsignedOffset64,
        &[(RT, 0), (RN, 1), (IMM12, 2)],
    );
    let mut before = to_state(load, READ_ONLY, READ_ONLY);
    before.processor.general_purpose_registers[1] = DATA | TAG;
    let (after, _) = run(LOAD, before);
    assert_eq!(after.general_purpose_registers[0], to_loaded(DATA + 16));
    let store = encode(
        Instruction::StrImmediateUnsignedOffset64,
        &[(RT, 0), (RN, 1)],
    );
    let mut before = to_state(store, READ_WRITE, READ_WRITE);
    before.processor.general_purpose_registers[1] = DATA | TAG;
    before.processor.general_purpose_registers[0] = 7;
    let (_, written) = run(STORE, before);
    assert!(
        written
            == [MemoryDelta::ValueAssignment {
                start: DATA,
                bytes: Cow::Owned(7_u64.to_le_bytes().to_vec())
            }]
    );
    for (tag, kept) in [
        (FaultAddressTag::KeepsTopByte, TAG),
        (FaultAddressTag::ClearsTopNibble, 0x05 << 56),
    ] {
        let choices = LoadStoreChoices {
            fault_address_tag: Some(tag),
            ..NO_CHOICES
        };
        let mut before = to_state(load, PagePermission::Unmapped, READ_ONLY);
        before.processor.general_purpose_registers[1] = DATA | TAG;
        let (after, _) = run(
            to_load_store(Instruction::LdrImmediateUnsignedOffset64, choices),
            before,
        );
        assert_raised(
            &after,
            to_data_abort(
                FaultStatus::TranslationFaultLevel3,
                AccessDirection::Read,
                (DATA + 16) | kept,
            ),
        );
    }
}

#[test]
fn an_exclusive_load_inside_16_bytes_faults_as_its_behavior_says() {
    let word = encode(Instruction::Ldxr64, &[(RT, 0), (RN, 1)]);
    for (choice, faults) in [
        (MisalignedExclusive::AlignmentFault, true),
        (MisalignedExclusive::WithinSixteenBytes, false),
    ] {
        let choices = LoadStoreChoices {
            misaligned_exclusive: Some(choice),
            ..NO_CHOICES
        };
        let mut before = to_state(word, READ_ONLY, READ_ONLY);
        before.processor.general_purpose_registers[1] = DATA + 4;
        let (after, _) = run(to_load_store(Instruction::Ldxr64, choices), before);
        let fault = to_data_abort(FaultStatus::AlignmentFault, AccessDirection::Read, DATA + 4);
        assert_eq!(after.exception, faults.then_some(fault));
        // Across 16 bytes every behavior faults.
        let mut before = to_state(word, READ_ONLY, READ_ONLY);
        before.processor.general_purpose_registers[1] = DATA + 12;
        let (after, _) = run(to_load_store(Instruction::Ldxr64, choices), before);
        assert_eq!(
            after.exception,
            Some(to_data_abort(
                FaultStatus::AlignmentFault,
                AccessDirection::Read,
                DATA + 12
            ))
        );
    }
}

#[test]
fn a_load_acquire_inside_16_bytes_faults_as_its_behavior_says() {
    let word = encode(Instruction::Ldar64, &[(RT, 0), (RN, 1)]);
    for (choice, faults) in [
        (MisalignedOrderedOrAtomic::AlignmentFault, true),
        (MisalignedOrderedOrAtomic::WithinSixteenBytes, false),
    ] {
        let choices = LoadStoreChoices {
            misaligned_ordered_or_atomic: Some(choice),
            ..NO_CHOICES
        };
        let mut before = to_state(word, READ_ONLY, READ_ONLY);
        before.processor.general_purpose_registers[1] = DATA + 4;
        let (after, _) = run(to_load_store(Instruction::Ldar64, choices), before);
        let fault = to_data_abort(FaultStatus::AlignmentFault, AccessDirection::Read, DATA + 4);
        assert_eq!(after.exception, faults.then_some(fault));
    }
    // A byte and a pair of doublewords leave nothing to choose.
    let open = |instruction| {
        LoadStoreInstruction::new(instruction)
            .is_some_and(|access| access.to_open_cases().misaligned_ordered_or_atomic)
    };
    assert!(open(Instruction::Ldar64) && open(Instruction::Casp32) && open(Instruction::Ldaddh));
    assert!(!open(Instruction::Ldarb) && !open(Instruction::Casp64) && !open(Instruction::Ldxr64));
}

#[test]
fn an_optional_encoding_is_undefined_without_its_feature() {
    const SIZE: Field = Field::new(22, 2);
    const IMMH: Field = Field::new(19, 4);
    let without = |instruction| {
        PreciseInstruction::WithoutOptionalEncodings(
            DocumentedInstruction::new(instruction).expect("a documented instruction"),
        )
    };
    let behaviors = |instruction| -> Vec<PreciseInstruction<Infallible>> {
        Arm64::<User>::list_known_behaviors(instruction).collect()
    };
    let pmull = behaviors(Instruction::PmullAsimddiffL);
    assert!(pmull.contains(&to_documented(Instruction::PmullAsimddiffL)));
    assert!(pmull.contains(&without(Instruction::PmullAsimddiffL)));
    assert!(
        !behaviors(Instruction::AddShiftedRegister64)
            .contains(&without(Instruction::AddShiftedRegister64))
    );
    for (instruction, optional, other) in [
        (Instruction::PmullAsimddiffL, (SIZE, 0b11), (SIZE, 0b00)),
        (
            Instruction::ScvtfVectorImmediateImmediate,
            (IMMH, 0b0011),
            (IMMH, 0b0100),
        ),
        (
            Instruction::FcvtzuScalarImmediate,
            (IMMH, 0b0010),
            (IMMH, 0b1000),
        ),
    ] {
        for (field, undefined) in [(optional, true), (other, false)] {
            let word = encode(instruction, &[field]);
            let state = || to_state(word, READ_WRITE, READ_WRITE);
            let (after, _) = run(without(instruction), state());
            assert_eq!(
                after.exception == Some(Exception::UndefinedInstruction),
                undefined,
                "{instruction:?} {word:#010x}"
            );
            let (documented, _) = run(to_documented(instruction), state());
            assert_eq!(documented.exception, None, "{instruction:?} {word:#010x}");
            if !undefined {
                assert_eq!(after, documented);
            }
        }
    }
}

#[test]
fn ldr_faults_on_an_unmapped_or_unreadable_page() {
    let word = encode(
        Instruction::LdrImmediateUnsignedOffset64,
        &[(RT, 0), (RN, 1), (IMM12, 1)],
    );
    for (permission, status) in [
        (
            PagePermission::Unmapped,
            FaultStatus::TranslationFaultLevel3,
        ),
        (FORBIDDEN, FaultStatus::PermissionFaultLevel3),
    ] {
        let mut before = to_state(word, permission, READ_WRITE);
        before.processor.general_purpose_registers[1] = DATA;
        before.processor.general_purpose_registers[0] = 5;
        let (after, _) = run(LOAD, before);
        assert_raised(
            &after,
            to_data_abort(status, AccessDirection::Read, DATA + 8),
        );
        assert_eq!(after.general_purpose_registers[0], 5);
    }
}

#[test]
fn ldr_from_a_misaligned_stack_pointer_faults() {
    let word = encode(
        Instruction::LdrImmediateUnsignedOffset64,
        &[(RT, 0), (RN, 31)],
    );
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.stack_pointer = DATA + 8;
    let (after, _) = run(LOAD, before);
    assert_raised(&after, Exception::StackPointerAlignmentFault);
}

#[test]
fn ldr_from_a_misaligned_stack_pointer_accesses_where_its_behavior_says() {
    let word = encode(
        Instruction::LdrImmediateUnsignedOffset64,
        &[(RT, 0), (RN, 31)],
    );
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.stack_pointer = DATA + 8;
    let (after, _) = run(
        to_load_store(
            Instruction::LdrImmediateUnsignedOffset64,
            LoadStoreChoices {
                misaligned_stack_pointer: Some(MisalignedStackPointer::Accesses),
                ..NO_CHOICES
            },
        ),
        before,
    );
    assert_eq!(after.exception, None);
    assert_eq!(after.general_purpose_registers[0], to_loaded(DATA + 8));
}

#[test]
fn str_across_a_fault_writes_what_its_behavior_says() {
    let word = encode(
        Instruction::StrImmediateUnsignedOffset64,
        &[(RT, 2), (RN, 1)],
    );
    let mut before = to_state(word, READ_WRITE, READ_ONLY);
    before.processor.general_purpose_registers[1] = UPPER_DATA - 4;
    before.processor.general_purpose_registers[2] = u64::MAX;
    let (after, written) = run(STORE, before.clone());
    assert_raised(
        &after,
        to_data_abort(
            FaultStatus::PermissionFaultLevel3,
            AccessDirection::Write,
            UPPER_DATA,
        ),
    );
    assert!(written.is_empty());
    let (after, written) = run(
        to_load_store(
            Instruction::StrImmediateUnsignedOffset64,
            LoadStoreChoices {
                misaligned_stack_pointer: Some(MisalignedStackPointer::Faults),
                across_fault: Some(StoreAcrossFault::WritesBytesBelowFault),
                ..NO_CHOICES
            },
        ),
        before,
    );
    assert_raised(
        &after,
        to_data_abort(
            FaultStatus::PermissionFaultLevel3,
            AccessDirection::Write,
            UPPER_DATA,
        ),
    );
    assert!(
        written
            == [MemoryDelta::ValueAssignment {
                start: UPPER_DATA - 4,
                bytes: Cow::Owned([u8::MAX; 4].to_vec())
            }]
    );
}

#[test]
fn str_stores_and_faults_on_a_read_only_page() {
    let word = encode(
        Instruction::StrImmediateUnsignedOffset64,
        &[(RT, 2), (RN, 1), (IMM12, 1)],
    );
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.general_purpose_registers[1] = DATA;
    before.processor.general_purpose_registers[2] = u64::MAX;
    let (_, written) = run(STORE, before.clone());
    assert!(
        written
            == [MemoryDelta::ValueAssignment {
                start: DATA + 8,
                bytes: Cow::Owned(u64::MAX.to_le_bytes().to_vec())
            }]
    );
    before
        .memory_mutations
        .push(MemoryDelta::PermissionAssignment {
            addresses: DATA..UPPER_DATA,
            permission: READ_ONLY,
        });
    let (after, written) = run(STORE, before);
    assert_raised(
        &after,
        to_data_abort(
            FaultStatus::PermissionFaultLevel3,
            AccessDirection::Write,
            DATA + 8,
        ),
    );
    assert!(written.is_empty());
}

#[test]
fn stp_across_a_fault_writes_what_its_behavior_says() {
    let word = encode(
        Instruction::StpSignedOffset64,
        &[(RT, 1), (RT2, 2), (RN, 3), (IMM7, 0x7F)],
    );
    let mut before = to_state(word, READ_WRITE, PagePermission::Unmapped);
    before.processor.general_purpose_registers[1] = 11;
    before.processor.general_purpose_registers[2] = 22;
    // An offset of -8 puts the second register at the first byte of the unmapped page.
    before.processor.general_purpose_registers[3] = UPPER_DATA;
    let (after, written) = run(
        to_store_pair(StoreAcrossFault::WritesNothing),
        before.clone(),
    );
    assert_raised(
        &after,
        to_data_abort(
            FaultStatus::TranslationFaultLevel3,
            AccessDirection::Write,
            UPPER_DATA,
        ),
    );
    assert!(written.is_empty());
    let (after, written) = run(
        to_store_pair(StoreAcrossFault::WritesBytesBelowFault),
        before,
    );
    assert_raised(
        &after,
        to_data_abort(
            FaultStatus::TranslationFaultLevel3,
            AccessDirection::Write,
            UPPER_DATA,
        ),
    );
    assert!(
        written
            == [MemoryDelta::ValueAssignment {
                start: UPPER_DATA - 8,
                bytes: Cow::Owned(11_u64.to_le_bytes().to_vec())
            }]
    );
}

#[test]
fn stp_stores_both_registers_in_order() {
    let word = encode(
        Instruction::StpSignedOffset64,
        &[(RT, 1), (RT2, 31), (RN, 3), (IMM7, 1)],
    );
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.general_purpose_registers[1] = 11;
    before.processor.general_purpose_registers[3] = DATA;
    let (_, written) = run(to_store_pair(StoreAcrossFault::WritesNothing), before);
    let mut expected = 11_u64.to_le_bytes().to_vec();
    expected.extend_from_slice(&0_u64.to_le_bytes());
    assert!(
        written
            == [MemoryDelta::ValueAssignment {
                start: DATA + 8,
                bytes: Cow::Owned(expected)
            }]
    );
}

#[test]
fn ldr_post_index_loads_then_writes_back() {
    let word = encode(
        Instruction::LdrImmediatePostIndex64,
        &[(RT, 0), (RN, 1), (IMM9, 0x1F8)],
    );
    let mut before = to_state(word, READ_ONLY, READ_ONLY);
    before.processor.general_purpose_registers[1] = DATA + 8;
    let (after, _) = run(
        to_post_index_load(LoadIntoBaseWithWriteback::Undefined),
        before,
    );
    assert_eq!(after.general_purpose_registers[0], to_loaded(DATA + 8));
    assert_eq!(after.general_purpose_registers[1], DATA);
}

#[test]
fn ldr_post_index_into_its_base_takes_each_choice() {
    let word = encode(
        Instruction::LdrImmediatePostIndex64,
        &[(RT, 1), (RN, 1), (IMM9, 8)],
    );
    let mut before = to_state(word, READ_ONLY, READ_ONLY);
    before.processor.general_purpose_registers[1] = DATA;
    let base = |choice| run(to_post_index_load(choice), before.clone()).0;
    assert_eq!(
        base(LoadIntoBaseWithWriteback::WritebackSuppressed).general_purpose_registers[1],
        to_loaded(DATA)
    );
    assert_eq!(
        base(LoadIntoBaseWithWriteback::WritebackOverwritesLoad).general_purpose_registers[1],
        DATA + 8
    );
    assert_raised(
        &base(LoadIntoBaseWithWriteback::Undefined),
        Exception::UndefinedInstruction,
    );
    let skipped = base(LoadIntoBaseWithWriteback::NoOperation);
    assert_completed(&before.processor, &skipped);
    assert_eq!(skipped.general_purpose_registers[1], DATA);
}

#[test]
fn brk_raises_a_breakpoint_with_its_comment() {
    let word = encode(Instruction::Brk, &[(IMM16, 0x1234)]);
    let (after, _) = run(
        PreciseInstruction::Brk,
        to_state(word, READ_WRITE, READ_WRITE),
    );
    assert_raised(&after, Exception::Breakpoint { comment: 0x1234 });
}

#[test]
fn rdvl_reads_a_multiple_of_the_vector_length_or_raises_its_exception() {
    let word = encode(Instruction::Rdvl, &[(RD, 4), (RDVL_IMM6, 0x3E)]);
    let reading = VectorLengthReading::Reads(VectorLength::Bits128);
    let (after, _) = run(
        PreciseInstruction::Rdvl(reading),
        to_state(word, READ_WRITE, READ_WRITE),
    );
    assert_eq!(after.general_purpose_registers[4], (-32_i64) as u64);
    let (after, _) = run(
        PreciseInstruction::Rdvl(VectorLengthReading::Undefined),
        to_state(word, READ_WRITE, READ_WRITE),
    );
    assert_raised(&after, Exception::UndefinedInstruction);
    let (after, _) = run(
        PreciseInstruction::Rdvl(VectorLengthReading::SmeTrapped(SmeTrapCode::Disabled)),
        to_state(word, READ_WRITE, READ_WRITE),
    );
    assert_raised(&after, Exception::SmeTrap(SmeTrapCode::Disabled));
}

#[test]
fn an_instruction_on_a_page_without_instruction_fetch_faults_before_it_runs() {
    let word = encode(Instruction::Brk, &[]);
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before
        .memory_mutations
        .push(MemoryDelta::PermissionAssignment {
            addresses: CODE..CODE + PAGE,
            permission: READ_ONLY,
        });
    let (after, _) = run(PreciseInstruction::Brk, before);
    assert_raised(
        &after,
        Exception::InstructionAbort {
            status: FaultStatus::PermissionFaultLevel3,
            address: CODE,
        },
    );
}

/// The state about to run the words from `CODE` on, every register zero.
fn to_program(words: &[u32]) -> ExecutionState<'static, Arm64<User>> {
    let mut state = to_state(words[0], READ_WRITE, READ_WRITE);
    state.memory_mutations.push(MemoryDelta::ValueAssignment {
        start: CODE,
        bytes: Cow::Owned(words.iter().flat_map(|word| word.to_le_bytes()).collect()),
    });
    state
}

/// ADD X1, X1, #1; SVC #0x1234; BR X1, as the manual encodes them.
const ADD_X1_ONE: u32 = 0x9100_0421;
const SVC_0X1234: u32 = 0xD402_4681;
const BR_X1: u32 = 0xD61F_0020;
const ADD_SVC_BR: [Instruction<Infallible>; 3] = [
    Instruction::AddImmediate64,
    Instruction::Svc,
    Instruction::Br,
];

#[test]
fn reference_steps_complete_an_add_at_the_next_word_and_return_from_svc_after_it() {
    let mut state = to_program(&[ADD_X1_ONE, SVC_0X1234, BR_X1]);
    // ADD goes on at the next word; SVC's preferred return address is the instruction after it, and its immediate is
    // the syndrome's.
    for _ in 0..2 {
        assert!(crate::step::step_reference(
            &crate::step::ChipChoices {
                lacking: &[],
                decided: &[],
                system: None,
            },
            &mut state.processor,
            &state.memory_mutations,
            &ADD_SVC_BR,
            &mut Vec::new(),
        ));
    }
    assert_eq!(state.processor.general_purpose_registers[1], 1);
    assert_eq!(state.processor.program_counter, CODE + 8);
    assert_eq!(
        state.processor.exception,
        Some(Exception::SupervisorCall { immediate: 0x1234 })
    );
}

/// `exception` is none when the last instruction completed, whatever the state before held.
#[test]
fn a_completed_instruction_holds_no_exception_after_one_that_raised() {
    let mut state = to_program(&[ADD_X1_ONE, SVC_0X1234, BR_X1]);
    // ADD, then SVC, which raises; then BR X1 completes at X1, which ADD made 1.
    for _ in 0..3 {
        assert!(crate::step::step_reference(
            &crate::step::ChipChoices {
                lacking: &[],
                decided: &[],
                system: None,
            },
            &mut state.processor,
            &state.memory_mutations,
            &ADD_SVC_BR,
            &mut Vec::new(),
        ));
    }
    assert_eq!(state.processor.program_counter, 1);
    assert_eq!(state.processor.exception, None);
    // The Simulator agrees from a state whose processor already holds an exception.
    let mut held = to_program(&[ADD_X1_ONE]);
    held.processor.exception = Some(Exception::SupervisorCall { immediate: 0x1234 });
    let after = run(to_documented(Instruction::AddImmediate64), held).0;
    assert_eq!(after.program_counter, CODE + 4);
    assert_eq!(after.exception, None);
}

#[test]
fn the_simulator_returns_from_svc_after_it() {
    let after = run(to_documented(Instruction::Svc), to_program(&[SVC_0X1234])).0;
    assert_eq!(after.program_counter, CODE + 4);
    assert_eq!(
        after.exception,
        Some(Exception::SupervisorCall { immediate: 0x1234 })
    );
}

/// A misaligned address in the upper half: bit 55 is set, so TBI1, which is off, would decide its top byte.
const UPPER_MISALIGNED: u64 = 0xFFFF_0000_0000_0002;

/// Arm's prioritization of synchronous exceptions puts the PC alignment fault above the Instruction Abort: the
/// fetch checks the program counter's alignment (`AArch64.CheckPCAlignment`) before it translates its address.
#[test]
fn a_branch_to_a_misaligned_upper_address_raises_a_pc_alignment_fault_not_an_instruction_abort() {
    let mut state = to_program(&[BR_X1]);
    state.processor.general_purpose_registers[1] = UPPER_MISALIGNED;
    // BR completes at its target; the next fetch faults there and returns to it.
    for _ in 0..2 {
        assert!(crate::step::step_reference(
            &crate::step::ChipChoices {
                lacking: &[],
                decided: &[],
                system: None,
            },
            &mut state.processor,
            &state.memory_mutations,
            &ADD_SVC_BR,
            &mut Vec::new(),
        ));
    }
    assert_eq!(state.processor.program_counter, UPPER_MISALIGNED);
    assert_eq!(
        state.processor.exception,
        Some(Exception::ProgramCounterAlignmentFault {
            address: UPPER_MISALIGNED
        })
    );
    // The Simulator's fetch at that address agrees.
    let mut there = to_program(&[BR_X1]);
    there.processor.program_counter = UPPER_MISALIGNED;
    let after = run(PreciseInstruction::Brk, there).0;
    assert_eq!(after.program_counter, UPPER_MISALIGNED);
    assert_eq!(
        after.exception,
        Some(Exception::ProgramCounterAlignmentFault {
            address: UPPER_MISALIGNED
        })
    );
    // Aligned, the same upper address is an Instruction Abort: with E0PD1, an EL0 access to the upper half is a level 0
    // translation fault.
    let aligned = UPPER_MISALIGNED - 2;
    assert_eq!(
        crate::step::fetch(&to_program(&[BR_X1]).memory_mutations, aligned),
        Err(Exception::InstructionAbort {
            status: FaultStatus::TranslationFaultLevel0,
            address: aligned
        })
    );
}

/// A fetch reads all four bytes of the word, so each byte's page must allow fetching it; on a chip the four share a
/// page, and where permissions change inside a word, the first byte that may not be fetched is the faulting address.
#[test]
fn a_fetch_faults_at_the_first_byte_of_the_word_whose_page_forbids_fetching_it() {
    let with = |changes: &[(u64, PagePermission)]| {
        let mut state = to_program(&[BR_X1]);
        for &(address, permission) in changes {
            state
                .memory_mutations
                .push(MemoryDelta::PermissionAssignment {
                    addresses: address..address + 1,
                    permission,
                });
        }
        crate::step::fetch(&state.memory_mutations, CODE)
    };
    assert_eq!(with(&[]), Ok(BR_X1));
    assert_eq!(
        with(&[(CODE + 2, READ_ONLY)]),
        Err(Exception::InstructionAbort {
            status: FaultStatus::PermissionFaultLevel3,
            address: CODE + 2
        })
    );
    assert_eq!(
        with(&[(CODE + 3, PagePermission::Unmapped)]),
        Err(Exception::InstructionAbort {
            status: FaultStatus::TranslationFaultLevel3,
            address: CODE + 3
        })
    );
    assert_eq!(
        with(&[(CODE + 3, PagePermission::Unmapped), (CODE + 1, READ_ONLY)]),
        Err(Exception::InstructionAbort {
            status: FaultStatus::PermissionFaultLevel3,
            address: CODE + 1
        })
    );
}

/// LDR (register, SIMD&FP) decodes `if option<1> == '0' then UNDEFINED;`: the word is undefined before any access.
#[test]
fn an_ldr_whose_register_offset_option_is_unallocated_is_undefined() {
    let word = encode(Instruction::LdrQLdstRegoff, &[(RM, 2), (RN, 1)]);
    let (after, _) = run(
        to_load_store(Instruction::LdrQLdstRegoff, NO_CHOICES),
        to_state(word, READ_WRITE, READ_WRITE),
    );
    assert_raised(&after, Exception::UndefinedInstruction);
}

#[test]
fn mrs_reads_the_cache_type_the_chip_fixes() {
    let word = encode(Instruction::MrsCtrEl0, &[(RT, 3)]);
    let before = to_state(word, READ_WRITE, READ_WRITE);
    let processor = before.processor.clone();
    let (after, _) = run(
        PreciseInstruction::MrsCtrEl0 {
            cache_type: 0x8444_C004,
        },
        before,
    );
    assert_completed(&processor, &after);
    assert_eq!(after.general_purpose_registers[3], 0x8444_C004);
}

/// Runs a documented instruction with the given fields and registers, from the given flags.
fn run_documented(
    instruction: Instruction<Infallible>,
    fields: &[(Field, u32)],
    registers: &[(usize, u64)],
    flags: ConditionFlags,
) -> Processor<()> {
    let mut before = to_state(encode(instruction, fields), READ_WRITE, READ_WRITE);
    for &(number, value) in registers {
        before.processor.general_purpose_registers[number] = value;
    }
    before.processor.condition_flags = Nzcv::from(flags);
    run(to_documented(instruction), before).0
}

/// The fields of the integer instructions below, at their places in the manual's encodings.
const EXTEND_TYPE: Field = Field::new(13, 3);
const EXTEND_AMOUNT: Field = Field::new(10, 3);
const IMMEDIATE_SHIFT_BIT: Field = Field::new(22, 1);
const IMMR: Field = Field::new(16, 6);
const IMMS: Field = Field::new(10, 6);
const HW: Field = Field::new(21, 2);
const IMM16_WIDE: Field = Field::new(5, 16);
const NZCV: Field = Field::new(0, 4);
const RA: Field = Field::new(10, 5);

#[test]
fn every_modeled_instruction_has_its_operands_in_fields_beside_its_fixed_bits() {
    for instruction in Arm64::<User>::list_instructions().filter(|instruction| {
        Arm64::<User>::list_known_behaviors(*instruction)
            .next()
            .is_some()
    }) {
        let Some(record) = instruction.to_record() else {
            continue;
        };
        // An Advanced SIMD instruction of `advanced_simd` reads its fields from the word by its encoding class.
        if (DocumentedInstruction::new(instruction).is_none()
            && LoadStoreInstruction::new(instruction).is_none())
            || crate::advanced_simd::to_advanced_simd_operation(instruction).is_some()
        {
            continue;
        }
        // An SVE instruction's operands are named by `scalable`, since the list leaves them unmodeled.
        if crate::scalable::list_scalable_operands(instruction).is_some() {
            continue;
        }
        // So are those of `sve_remaining`, by the fields its domain lists.
        if crate::sve_remaining::to_remaining_operation(instruction).is_some() {
            continue;
        }
        let mut covered = record.fixed_bits.mask | record.should_be.mask;
        for operand in record.operands {
            let fields: Vec<Field> = match *operand {
                operand::Operand::GeneralPurposeRegister { number, .. }
                | operand::Operand::GeneralPurposeRegisterPair { number, .. }
                | operand::Operand::FloatingPointRegister { number, .. }
                | operand::Operand::VectorRegister { number, .. }
                | operand::Operand::Ignored(number) => vec![number],
                operand::Operand::SplitImmediate(fields) => fields.to_vec(),
                operand::Operand::ShiftedRegister {
                    number,
                    shift_type,
                    amount,
                    ..
                } => vec![number, shift_type, amount],
                operand::Operand::ExtendedRegister {
                    number,
                    extend_type,
                    amount,
                    ..
                } => vec![number, extend_type, amount],
                operand::Operand::ArithmeticImmediate { value, shift } => vec![value, shift],
                operand::Operand::BitmaskImmediate { field, .. }
                | operand::Operand::WideImmediateShift { field, .. }
                | operand::Operand::UnsignedImmediate(field)
                | operand::Operand::SignedImmediate(field)
                | operand::Operand::Condition(field) => vec![field],
                operand::Operand::ProgramCounterOffset { fields, .. } => fields.to_vec(),
                operand::Operand::AddressBase { number, .. } => vec![number],
                operand::Operand::AddressOffset { field, .. } => vec![field],
                operand::Operand::SplitAddressOffset { fields, .. } => fields.to_vec(),
                operand::Operand::RegisterOffset {
                    number,
                    signed,
                    doubleword,
                    shift,
                } => [Some(number), signed, doubleword, Some(shift)]
                    .into_iter()
                    .flatten()
                    .collect(),
                operand::Operand::Unmodeled => panic!("{instruction:?} has an unmodeled operand"),
            };
            for field in fields {
                assert_eq!(covered & field.to_mask(), 0, "{instruction:?}");
                covered |= field.to_mask();
            }
        }
        assert_eq!(covered, u32::MAX, "{instruction:?}");
    }
}

#[test]
fn add_extends_and_shifts_its_register_and_may_write_the_stack_pointer() {
    // add x0, x1, w2, sxtw #2
    let after = run_documented(
        Instruction::AddExtendedRegister64,
        &[
            (RD, 0),
            (RN, 1),
            (RM, 2),
            (EXTEND_TYPE, 0b110),
            (EXTEND_AMOUNT, 2),
        ],
        &[(1, 100), (2, 0x1234_5678_FFFF_FFFF)],
        ConditionFlags::empty(),
    );
    assert_eq!(after.general_purpose_registers[0], 96);
    // add sp, x1, #1, lsl #12
    let after = run_documented(
        Instruction::AddImmediate64,
        &[(RD, 31), (RN, 1), (IMM12, 1), (IMMEDIATE_SHIFT_BIT, 1)],
        &[(1, 5)],
        ConditionFlags::empty(),
    );
    assert_eq!(after.stack_pointer, 5 + 4096);
    // An extend shift above four is unallocated.
    let after = run_documented(
        Instruction::AddExtendedRegister64,
        &[(RD, 0), (RN, 1), (RM, 2), (EXTEND_AMOUNT, 5)],
        &[],
        ConditionFlags::empty(),
    );
    assert_eq!(after.exception, Some(Exception::UndefinedInstruction));
}

#[test]
fn a_32_bit_result_clears_the_upper_half() {
    let after = run_documented(
        Instruction::AddShiftedRegister32,
        &[(RD, 0), (RN, 1), (RM, 2)],
        &[(0, u64::MAX), (1, u64::MAX), (2, 1)],
        ConditionFlags::empty(),
    );
    assert_eq!(after.general_purpose_registers[0], 0);
    // A 32-bit shift of 32 or more is unallocated.
    let after = run_documented(
        Instruction::AddShiftedRegister32,
        &[(RD, 0), (RN, 1), (RM, 2), (SHIFT_IMM6, 32)],
        &[],
        ConditionFlags::empty(),
    );
    assert_eq!(after.exception, Some(Exception::UndefinedInstruction));
}

#[test]
fn logical_immediates_decode_their_bitmask() {
    // and x0, x1, #0x5555555555555555: N 0, immr 0, imms 0b111100.
    let after = run_documented(
        Instruction::AndImmediate64,
        &[(RD, 0), (RN, 1), (IMMS, 0b11_1100)],
        &[(1, u64::MAX)],
        ConditionFlags::empty(),
    );
    assert_eq!(after.general_purpose_registers[0], 0x5555_5555_5555_5555);
    // imms 0b111110 with N 0 gives no element size.
    let after = run_documented(
        Instruction::AndImmediate64,
        &[(RD, 0), (RN, 1), (IMMS, 0b11_1110)],
        &[],
        ConditionFlags::empty(),
    );
    assert_eq!(after.exception, Some(Exception::UndefinedInstruction));
}

#[test]
fn bitfield_moves_extract_insert_and_extend() {
    let value = 0x0123_4567_89AB_CDEF;
    // ubfx x0, x1, #8, #4 is UBFM with immr 8 and imms 11.
    let ubfx = run_documented(
        Instruction::UbfmImmediate64,
        &[(RD, 0), (RN, 1), (IMMR, 8), (IMMS, 11)],
        &[(1, value)],
        ConditionFlags::empty(),
    );
    assert_eq!(ubfx.general_purpose_registers[0], 0xD);
    // lsl x0, x1, #4 is UBFM with immr 60 and imms 59.
    let lsl = run_documented(
        Instruction::UbfmImmediate64,
        &[(RD, 0), (RN, 1), (IMMR, 60), (IMMS, 59)],
        &[(1, value)],
        ConditionFlags::empty(),
    );
    assert_eq!(lsl.general_purpose_registers[0], value << 4);
    // sxtb w0, w1 is SBFM with immr 0 and imms 7.
    let sxtb = run_documented(
        Instruction::SbfmImmediate32,
        &[
            (RD, 0),
            (RN, 1),
            (Field::new(16, 5), 0),
            (Field::new(10, 5), 7),
        ],
        &[(1, 0x80)],
        ConditionFlags::empty(),
    );
    assert_eq!(sxtb.general_purpose_registers[0], 0xFFFF_FF80);
    // bfi x0, x1, #8, #4 is BFM with immr 56 and imms 3.
    let bfi = run_documented(
        Instruction::BfmImmediate64,
        &[(RD, 0), (RN, 1), (IMMR, 56), (IMMS, 3)],
        &[(0, u64::MAX), (1, 0x5)],
        ConditionFlags::empty(),
    );
    assert_eq!(bfi.general_purpose_registers[0], 0xFFFF_FFFF_FFFF_F5FF);
}

#[test]
fn extract_takes_bits_across_two_registers() {
    let after = run_documented(
        Instruction::Extr64,
        &[(RD, 0), (RN, 1), (RM, 2), (IMMS, 8)],
        &[(1, 0x11), (2, 0x2233_4455_6677_8899)],
        ConditionFlags::empty(),
    );
    assert_eq!(after.general_purpose_registers[0], 0x1122_3344_5566_7788);
}

#[test]
fn move_wide_keeps_or_replaces_and_reserves_upper_halves_of_32_bits() {
    let movk = run_documented(
        Instruction::MovkImmediate64,
        &[(RD, 0), (IMM16_WIDE, 0x1234), (HW, 1)],
        &[(0, u64::MAX)],
        ConditionFlags::empty(),
    );
    assert_eq!(movk.general_purpose_registers[0], 0xFFFF_FFFF_1234_FFFF);
    // Arm's encoding of the 32-bit MOVN fixes hw<1> to zero: a word with hw 1x is no MOVN, but unallocated.
    let fixed = Instruction::MovnImmediate32.to_fixed_bits();
    let reserved_shift = encode(Instruction::MovnImmediate32, &[(RD, 0), (HW, 2)]);
    assert_ne!(reserved_shift & fixed.mask, fixed.value);
}

#[test]
fn count_divide_and_multiply_at_their_edges() {
    let cls = run_documented(
        Instruction::Cls32,
        &[(RD, 0), (RN, 1)],
        &[(1, 0xFFFF_FFFF)],
        ConditionFlags::empty(),
    );
    assert_eq!(cls.general_purpose_registers[0], 31);
    let sdiv = run_documented(
        Instruction::Sdiv64,
        &[(RD, 0), (RN, 1), (RM, 2)],
        &[(1, SIGN_BIT), (2, u64::MAX)],
        ConditionFlags::empty(),
    );
    assert_eq!(sdiv.general_purpose_registers[0], SIGN_BIT);
    let udiv = run_documented(
        Instruction::Udiv32,
        &[(RD, 0), (RN, 1), (RM, 2)],
        &[(1, 7), (2, 0)],
        ConditionFlags::empty(),
    );
    assert_eq!(udiv.general_purpose_registers[0], 0);
    let smulh = run_documented(
        Instruction::Smulh64,
        &[(RD, 0), (RN, 1), (RM, 2), (RA, 31)],
        &[(1, SIGN_BIT), (2, 2)],
        ConditionFlags::empty(),
    );
    assert_eq!(smulh.general_purpose_registers[0], u64::MAX);
    let smsubl = run_documented(
        Instruction::Smsubl,
        &[(RD, 0), (RN, 1), (RM, 2), (RA, 3)],
        &[(1, 0xFFFF_FFFF), (2, 3), (3, 10)],
        ConditionFlags::empty(),
    );
    assert_eq!(smsubl.general_purpose_registers[0], 13);
    let rev16 = run_documented(
        Instruction::Rev16Register64,
        &[(RD, 0), (RN, 1)],
        &[(1, 0x0102_0304_0506_0708)],
        ConditionFlags::empty(),
    );
    assert_eq!(rev16.general_purpose_registers[0], 0x0201_0403_0605_0807);
}

#[test]
fn crc32_accumulates_without_inverting() {
    // CRC-32 of "a" is 0xE8B7BE43 and CRC-32C's is 0xC1D04330, each from all ones and inverted at the end.
    let crc = run_documented(
        Instruction::Crc32b,
        &[(RD, 0), (RN, 1), (RM, 2)],
        &[(1, 0xFFFF_FFFF), (2, u64::from(b'a'))],
        ConditionFlags::empty(),
    );
    assert_eq!(
        crc.general_purpose_registers[0],
        u64::from(!0xE8B7_BE43_u32)
    );
    let crc = run_documented(
        Instruction::Crc32cb,
        &[(RD, 0), (RN, 1), (RM, 2)],
        &[(1, 0xFFFF_FFFF), (2, u64::from(b'a'))],
        ConditionFlags::empty(),
    );
    assert_eq!(
        crc.general_purpose_registers[0],
        u64::from(!0xC1D0_4330_u32)
    );
}

#[test]
fn flag_instructions_compare_or_insert() {
    // ccmp x1, x2, #0b0010, eq
    let unequal = run_documented(
        Instruction::Ccmp64,
        &[(RN, 1), (RM, 2), (NZCV, 0b0010), (COND, 0)],
        &[(1, 5), (2, 5)],
        ConditionFlags::empty(),
    );
    assert_eq!(
        ConditionFlags::from(unequal.condition_flags),
        ConditionFlags::CARRY
    );
    let equal = run_documented(
        Instruction::Ccmp64,
        &[(RN, 1), (RM, 2), (NZCV, 0b0010), (COND, 0)],
        &[(1, 5), (2, 5)],
        ConditionFlags::ZERO,
    );
    assert_eq!(
        ConditionFlags::from(equal.condition_flags),
        ConditionFlags::ZERO | ConditionFlags::CARRY
    );
    // rmif x1, #4, #0b1000
    let rmif = run_documented(
        Instruction::Rmif,
        &[(RN, 1), (Field::new(15, 6), 4), (NZCV, 0b1000)],
        &[(1, 0x80)],
        ConditionFlags::CARRY,
    );
    assert_eq!(
        ConditionFlags::from(rmif.condition_flags),
        ConditionFlags::NEGATIVE | ConditionFlags::CARRY
    );
    let setf8 = run_documented(
        Instruction::Setf8,
        &[(RN, 1)],
        &[(1, 0x80)],
        ConditionFlags::CARRY,
    );
    assert_eq!(
        ConditionFlags::from(setf8.condition_flags),
        ConditionFlags::NEGATIVE | ConditionFlags::CARRY | ConditionFlags::OVERFLOW
    );
}

#[test]
fn branches_go_to_their_label_or_register_and_link() {
    // b . - 4 is imm26 all ones.
    let b = run_documented(
        Instruction::B,
        &[(Field::new(0, 26), 0x3FF_FFFF)],
        &[],
        ConditionFlags::empty(),
    );
    assert_eq!(b.program_counter, CODE - 4);
    let bl = run_documented(
        Instruction::Bl,
        &[(Field::new(0, 26), 2)],
        &[],
        ConditionFlags::empty(),
    );
    assert_eq!(
        (bl.program_counter, bl.general_purpose_registers[30]),
        (CODE + 8, CODE + 4)
    );
    // blr x30 branches to the link register's value before it is overwritten.
    let blr = run_documented(
        Instruction::Blr,
        &[(RN, 30)],
        &[(30, 0x8000)],
        ConditionFlags::empty(),
    );
    assert_eq!(
        (blr.program_counter, blr.general_purpose_registers[30]),
        (0x8000, CODE + 4)
    );
    // TBI0 leaves out the top byte of an address whose bit 55 is clear, and TBI1 is off.
    let tagged = run_documented(
        Instruction::Br,
        &[(RN, 1)],
        &[(1, 0xFF00_0000_0000_1000)],
        ConditionFlags::empty(),
    );
    assert_eq!(tagged.program_counter, 0x1000);
    let upper = run_documented(
        Instruction::Ret,
        &[(RN, 1)],
        &[(1, u64::MAX)],
        ConditionFlags::empty(),
    );
    assert_eq!(upper.program_counter, u64::MAX);
}

#[test]
fn conditional_branches_fall_through_when_not_taken() {
    let label = Field::new(5, 19);
    let not_taken = run_documented(
        Instruction::BCond,
        &[(label, 4), (Field::new(0, 4), 0)],
        &[],
        ConditionFlags::empty(),
    );
    assert_eq!(not_taken.program_counter, CODE + 4);
    let taken = run_documented(
        Instruction::BCond,
        &[(label, 4), (Field::new(0, 4), 0)],
        &[],
        ConditionFlags::ZERO,
    );
    assert_eq!(taken.program_counter, CODE + 16);
    // cbz w1 tests only the low word.
    let cbz = run_documented(
        Instruction::Cbz32,
        &[(label, 4), (RT, 1)],
        &[(1, 1 << 32)],
        ConditionFlags::empty(),
    );
    assert_eq!(cbz.program_counter, CODE + 16);
    // tbnz x1, #63 has b5 one and b40 all ones.
    let tbnz = run_documented(
        Instruction::Tbnz,
        &[
            (Field::new(5, 14), 4),
            (Field::new(19, 5), 31),
            (Field::new(31, 1), 1),
            (RT, 1),
        ],
        &[(1, SIGN_BIT)],
        ConditionFlags::empty(),
    );
    assert_eq!(tbnz.program_counter, CODE + 16);
}

#[test]
fn address_forms_add_their_label_to_the_instruction_or_its_page() {
    // adr x0, . + 5 has immlo 1 and immhi 1.
    let adr = run_documented(
        Instruction::Adr64,
        &[(RD, 0), (Field::new(29, 2), 1), (Field::new(5, 19), 1)],
        &[],
        ConditionFlags::empty(),
    );
    assert_eq!(adr.general_purpose_registers[0], CODE + 5);
    // adrp x0, . - 4096 has every label bit set.
    let adrp = run_documented(
        Instruction::Adrp,
        &[
            (RD, 0),
            (Field::new(29, 2), 3),
            (Field::new(5, 19), 0x7_FFFF),
        ],
        &[],
        ConditionFlags::empty(),
    );
    assert_eq!(adrp.general_purpose_registers[0], CODE - PAGE);
}

#[test]
fn loads_extend_index_and_write_back() {
    let run_load = |instruction, fields: &[(Field, u32)], registers: &[(usize, u64)]| {
        let precise = Arm64::<User>::list_known_behaviors(instruction)
            .next()
            .expect("a load has a behavior");
        let mut before = to_state(encode(instruction, fields), READ_ONLY, READ_ONLY);
        for &(number, value) in registers {
            before.processor.general_purpose_registers[number] = value;
        }
        run(precise, before).0
    };
    // ldrsb w0, [x1, #1]! loads the byte at DATA + 1, sign-extends it to 32 bits and writes DATA + 1 back.
    let pre = run_load(
        Instruction::LdrsbImmediatePreIndex32,
        &[(RT, 0), (RN, 1), (IMM9, 1)],
        &[(1, DATA + 0x7F)],
    );
    assert_eq!(pre.general_purpose_registers[0], 0xFFFF_FF80);
    assert_eq!(pre.general_purpose_registers[1], DATA + 0x80);
    // ldrh w0, [x1, w2, sxtw #1] with w2 = -1 loads the halfword at DATA + 0x10 - 2.
    let register = run_load(
        Instruction::LdrhRegister32,
        &[
            (RT, 0),
            (RN, 1),
            (RM, 2),
            (Field::new(15, 1), 1),
            (Field::new(12, 1), 1),
        ],
        &[(1, DATA + 0x10), (2, 0xFFFF_FFFF)],
    );
    assert_eq!(register.general_purpose_registers[0], 0x0F0E);
    // ldpsw x0, x2, [x1], #8 loads two sign-extended words at the base, then adds 8 to it.
    let pair = run_load(
        Instruction::LdpswPostIndex64,
        &[(RT, 0), (RT2, 2), (RN, 1), (IMM7, 2)],
        &[(1, DATA + 0xFC)],
    );
    assert_eq!(pair.general_purpose_registers[0], 0xFFFF_FFFF_FFFE_FDFC);
    assert_eq!(pair.general_purpose_registers[2], 0x0302_0100);
    assert_eq!(pair.general_purpose_registers[1], DATA + 0xFC + 8);
}

#[test]
fn flag_conversions_follow_the_manual() {
    let flags = |instruction, before| {
        ConditionFlags::from(run_documented(instruction, &[], &[], before).condition_flags)
    };
    assert_eq!(
        flags(Instruction::Cfinv, ConditionFlags::CARRY),
        ConditionFlags::empty()
    );
    // AXFLAG of unordered (C and V set) gives Z set.
    assert_eq!(
        flags(
            Instruction::Axflag,
            ConditionFlags::CARRY | ConditionFlags::OVERFLOW
        ),
        ConditionFlags::ZERO
    );
    // XAFLAG of external less than (all clear) gives N set.
    assert_eq!(
        flags(Instruction::Xaflag, ConditionFlags::empty()),
        ConditionFlags::NEGATIVE
    );
    let udf = run_documented(Instruction::Udf, &[], &[], ConditionFlags::empty());
    assert_eq!(udf.exception, Some(Exception::UndefinedInstruction));
}

#[test]
fn an_exclusive_load_marks_its_granule_and_a_store_exclusive_there_stores() {
    let load = encode(Instruction::Ldxr64, &[(RT, 0), (RN, 1)]);
    let mut before = to_state(load, READ_WRITE, READ_WRITE);
    before.processor.general_purpose_registers[1] = DATA + 8;
    let (loaded, _) = run(to_load_store(Instruction::Ldxr64, NO_CHOICES), before);
    assert_eq!(
        loaded.exclusive_monitor,
        ExclusiveMonitor::Exclusive { address: DATA + 8 }
    );
    let choices = LoadStoreChoices {
        failed_store_exclusive: Some(FailedStoreExclusive::ChecksAccess),
        store_exclusive_overlap: Some(StoreExclusiveOverlap::Runs),
        reservation_granule_bytes: Some(64),
        ..NO_CHOICES
    };
    let store = encode(Instruction::Stxr64, &[(RM, 2), (RT, 3), (RN, 1)]);
    let at = |address: u64, monitor: ExclusiveMonitor| {
        let mut before = to_state(store, READ_WRITE, READ_WRITE);
        before.processor.general_purpose_registers[1] = address;
        before.processor.general_purpose_registers[3] = 0x1122_3344_5566_7788;
        before.processor.exclusive_monitor = monitor;
        run(to_load_store(Instruction::Stxr64, choices), before)
    };
    // In the marked 64 bytes the store happens and gives status 0; outside them, or with the monitor open, it fails.
    let (stored, made) = at(DATA + 0x38, loaded.exclusive_monitor);
    assert_eq!(stored.general_purpose_registers[2], 0);
    assert_eq!(stored.exclusive_monitor, ExclusiveMonitor::Open);
    assert!(
        made == [MemoryDelta::ValueAssignment {
            start: DATA + 0x38,
            bytes: Cow::Owned(0x1122_3344_5566_7788_u64.to_le_bytes().to_vec()),
        }]
    );
    for (address, monitor) in [
        (DATA + 0x40, loaded.exclusive_monitor),
        (DATA + 8, ExclusiveMonitor::Open),
    ] {
        let (failed, made) = at(address, monitor);
        assert_eq!(failed.general_purpose_registers[2], 1);
        assert_eq!(failed.exclusive_monitor, ExclusiveMonitor::Open);
        assert!(made.is_empty());
    }
    let mut before = to_state(encode(Instruction::Clrex, &[]), READ_WRITE, READ_WRITE);
    before.processor.exclusive_monitor = loaded.exclusive_monitor;
    let (cleared, _) = run(to_documented(Instruction::Clrex), before);
    assert_eq!(cleared.exclusive_monitor, ExclusiveMonitor::Open);
}

#[test]
fn a_random_number_read_leaves_its_register_and_nzcv_undecided() {
    // RNDR, (3, 3, 2, 4, 0): o0<14> 1 (op0 3), op1<13:11> 3, CRn<10:7> 2, CRm<6:3> 4, op2<2:0> 0.
    let rndr = (1 << 14) | (3 << 11) | (2 << 7) | (4 << 3);
    let word = encode(
        Instruction::Mrs,
        &[(RT, 5), (system_register::SYSTEM_REGISTER, rndr)],
    );
    for (choices, undecided) in [
        (system_register::NEOVERSE_V2_SYSTEM_REGISTERS, true),
        (system_register::OTHER_SYSTEM_REGISTERS, false),
    ] {
        let read = PreciseInstruction::<Infallible>::SystemRegisterMove {
            direction: AccessDirection::Read,
            choices,
        };
        let Ok(after) = read.simulate_state(to_state(word, READ_WRITE, READ_WRITE));
        let expected = &after.processor;
        assert_eq!(
            expected.uncompared.general_purpose_registers[5] == u64::MAX,
            undecided
        );
        assert_eq!(
            expected.uncompared.condition_flags == ConditionFlags::all(),
            undecided
        );
        assert_eq!(
            expected.processor.exception,
            (!undecided).then_some(Exception::UndefinedInstruction)
        );
        let mut observed = expected.processor.clone();
        observed.general_purpose_registers[5] = 0x1234;
        observed.condition_flags = Nzcv::from(ConditionFlags::ZERO);
        assert_eq!(
            Arm64::<User>::meets_expectations(&observed, expected),
            undecided
        );
    }
}

#[test]
fn an_optional_instruction_has_the_behavior_of_a_chip_without_its_feature() {
    let behaviors = |instruction| -> Vec<PreciseInstruction<Infallible>> {
        Arm64::<User>::list_known_behaviors(instruction).collect()
    };
    let unimplemented = |instruction| PreciseInstruction::Unimplemented(instruction);
    // Mandatory and modeled, optional and modeled, optional and unmodeled, the LS64 family, and a mandatory one no
    // behavior models yet.
    assert!(
        !behaviors(Instruction::AddShiftedRegister64)
            .contains(&unimplemented(Instruction::AddShiftedRegister64))
    );
    assert!(behaviors(Instruction::Ldadd64).contains(&unimplemented(Instruction::Ldadd64)));
    assert_eq!(
        behaviors(Instruction::Ld1b2Z),
        [unimplemented(Instruction::Ld1b2Z)]
    );
    assert_eq!(
        behaviors(Instruction::St64bv),
        [unimplemented(Instruction::St64bv)]
    );
    // A modeled hint that changes nothing already is what a chip without it does.
    assert!(!behaviors(Instruction::Bti).contains(&unimplemented(Instruction::Bti)));
    assert!(!behaviors(Instruction::Pacm).contains(&unimplemented(Instruction::Pacm)));
    let hint = to_state(encode(Instruction::Pacm, &[]), READ_WRITE, READ_WRITE);
    let (after, _) = run(unimplemented(Instruction::Pacm), hint);
    assert_eq!(after.exception, None);
    let other = to_state(encode(Instruction::St64bv, &[]), READ_WRITE, READ_WRITE);
    let (after, _) = run(unimplemented(Instruction::St64bv), other);
    assert_eq!(after.exception, Some(Exception::UndefinedInstruction));
}

/// The step relation on a chip that lacks encodings, as Arm's decode has it: a chip without an instruction's feature
/// runs a word of the hint space, and RPRFM, a PRFM of an operation PRFM leaves unallocated, as a hint that changes
/// nothing, and any other as undefined; it has every encoding the lacking ones leave out.
/// https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/HINT--Hint-instruction-
#[test]
fn a_chip_that_lacks_an_encoding_runs_a_hint_as_nop_and_any_other_as_undefined() {
    use Instruction as I;
    let fixed =
        |instruction: Instruction<Infallible>| instruction.to_record().expect("listed").fixed_bits;
    let mut before = Processor {
        program_counter: CODE,
        ..ZERO_PROCESSOR
    };
    before.general_purpose_registers[1] = 5;
    before.general_purpose_registers[2] = 7;
    before.general_purpose_registers[30] = 0x1234_5678;
    let step = |lacking: &[FixedBits], instruction, fields: &[(Field, u32)]| {
        let mut processor = before.clone();
        let word = encode(instruction, fields);
        let stepped = crate::step::step_word(
            &crate::step::ChipChoices {
                lacking,
                decided: &[],
                system: None,
            },
            &mut processor,
            NO_MEMORY,
            word,
            &[instruction],
            &mut Vec::new(),
        );
        (stepped, processor)
    };
    let completed = Processor {
        program_counter: CODE + 4,
        ..before.clone()
    };
    let undefined = Processor {
        exception: Some(Exception::UndefinedInstruction),
        ..before.clone()
    };
    // PACIASP is in the hint space: without FEAT_PAuth, X30 keeps its value. RPRFM is a PRFM.
    assert_eq!(
        step(&[fixed(I::Paciasp)], I::Paciasp, &[]),
        (true, completed.clone())
    );
    assert_eq!(
        step(&[fixed(I::Rprfm)], I::Rprfm, &[]),
        (true, completed.clone())
    );
    // ADD of 5 and 7: undefined without its encoding; 12 with every encoding, or without only another one.
    let add: &[(Field, u32)] = &[(RD, 0), (RN, 1), (RM, 2)];
    let mut added = completed.clone();
    added.general_purpose_registers[0] = 12;
    assert_eq!(
        step(
            &[fixed(I::AddShiftedRegister64)],
            I::AddShiftedRegister64,
            add
        ),
        (true, undefined.clone())
    );
    assert_eq!(
        step(&[], I::AddShiftedRegister64, add),
        (true, added.clone())
    );
    assert_eq!(
        step(
            &[fixed(I::SubShiftedRegister64)],
            I::AddShiftedRegister64,
            add
        ),
        (true, added)
    );
    // An encoding lacked anywhere in the list.
    assert_eq!(
        step(
            &[
                fixed(I::SubShiftedRegister64),
                fixed(I::AddShiftedRegister64)
            ],
            I::AddShiftedRegister64,
            add
        ),
        (true, undefined.clone())
    );
    // An encoding is lacked where a lacking entry is it, or a form inside it (its fixed bits and more) that the word
    // holds: Rd<0> clear, as in ADD X0; not where the entry is a form the word does not hold (Rd<0> set), nor where
    // its value has a bit its mask does not fix.
    let add_bits = fixed(I::AddShiftedRegister64);
    let inside = FixedBits {
        mask: add_bits.mask | 1,
        ..add_bits
    };
    assert_eq!(
        step(&[inside], I::AddShiftedRegister64, add),
        (true, undefined.clone())
    );
    let near = [
        FixedBits {
            mask: add_bits.mask | 1,
            value: add_bits.value | 1,
        },
        FixedBits {
            value: add_bits.value ^ 1,
            ..add_bits
        },
    ];
    assert_eq!(
        step(&near, I::AddShiftedRegister64, add)
            .1
            .general_purpose_registers[0],
        12
    );
    // The guest step from memory takes the lacking encodings too.
    let mut state = to_state(encode(I::AddShiftedRegister64, add), READ_WRITE, READ_WRITE);
    state.processor = before.clone();
    assert!(crate::step::step_reference(
        &crate::step::ChipChoices {
            lacking: &[add_bits],
            decided: &[],
            system: None,
        },
        &mut state.processor,
        &state.memory_mutations,
        &[I::AddShiftedRegister64],
        &mut Vec::new(),
    ));
    assert_eq!(state.processor, undefined);
    // A hint encoding's fixed bits must cover the whole hint space: a value inside it alone is no hint.
    let nop = fixed(I::Nop);
    assert!(!crate::step::runs_as_hint_without_feature(
        I::Nop,
        FixedBits { mask: 0, ..nop }
    ));
    assert!(crate::step::runs_as_hint_without_feature(I::Nop, nop));
    // LD64B, whose step the relation does not state on a chip that has it, is undefined on one that lacks it.
    assert_eq!(
        step(&[fixed(I::Ld64b)], I::Ld64b, &[]),
        (true, undefined.clone())
    );
    assert_eq!(step(&[], I::Ld64b, &[]), (false, before.clone()));
    for instruction in LISTED_INSTRUCTIONS {
        let record = instruction.to_record().expect("listed");
        // The relation's hint test is the list's.
        assert_eq!(
            crate::step::runs_as_hint_without_feature(instruction, record.fixed_bits),
            instruction.is_executed_as_hint_without_feature(),
            "{instruction:?}"
        );
        // No encoding a chip without it runs as a hint has an operand value the list marks unallocated, so whether a
        // lacking encoding or an unallocated value is tested first changes no step.
        if instruction.is_executed_as_hint_without_feature() {
            assert!(record.reserved.is_empty(), "{instruction:?}");
        }
    }
}

/// A chip has an instruction where its features meet the list's feature column, `&` needing all of, `|` any of, and
/// a group the whole of what it holds; it has every instruction the list marks base, and MRS of CTR_EL0.
#[test]
fn a_chip_has_an_instruction_where_its_features_meet_the_lists_feature_column() {
    use Instruction as I;
    let cases: [(Instruction<Infallible>, &[&str], bool); 24] = [
        // base
        (I::Udf, &[], true),
        (I::MrsCtrEl0, &[], true),
        // FEAT_SVE | FEAT_SME
        (I::AddZPmZ, &[], false),
        (I::AddZPmZ, &["FEAT_SVE"], true),
        (I::AddZPmZ, &["FEAT_SME"], true),
        (I::AddZPmZ, &["FEAT_SVE2"], false),
        // FEAT_SVE2: a feature is met only by its own name.
        (I::Match, &["FEAT_SVE"], false),
        (I::Match, &["FEAT_SVE2"], true),
        // FEAT_AdvSIMD & FEAT_FP16
        (I::FmulxScalar16, &["FEAT_AdvSIMD"], false),
        (I::FmulxScalar16, &["FEAT_FP16"], false),
        (I::FmulxScalar16, &["FEAT_FP16", "FEAT_AdvSIMD"], true),
        // (FEAT_SVE2 | FEAT_SME2) & FEAT_FP8
        (I::F1cvtZZBtoH, &["FEAT_SVE2"], false),
        (I::F1cvtZZBtoH, &["FEAT_FP8"], false),
        (I::F1cvtZZBtoH, &["FEAT_SVE2", "FEAT_FP8"], true),
        (I::F1cvtZZBtoH, &["FEAT_SME2", "FEAT_FP8"], true),
        (I::F1cvtZZBtoH, &["FEAT_SME2", "FEAT_SVE2"], false),
        // (FEAT_SVE2 & FEAT_FP8FMA) | FEAT_SSVE_FP8FMA
        (I::FmlalbZZZI, &["FEAT_SVE2"], false),
        (I::FmlalbZZZI, &["FEAT_FP8FMA"], false),
        (I::FmlalbZZZI, &["FEAT_SVE2", "FEAT_FP8FMA"], true),
        (I::FmlalbZZZI, &["FEAT_SSVE_FP8FMA"], true),
        // (FEAT_SVE2p3 | FEAT_SME2p3) & FEAT_FPv2
        (I::FmaxinmZPZz, &["FEAT_SVE2p3"], false),
        (I::FmaxinmZPZz, &["FEAT_SME2p3", "FEAT_FPv2"], true),
        (I::FmaxinmZPZz, &["FEAT_SVE2p3", "FEAT_FPv2"], true),
        (I::FmaxinmZPZz, &["FEAT_FPv2"], false),
    ];
    for (instruction, features, implemented) in cases {
        assert_eq!(
            instruction.is_implemented_with(features),
            implemented,
            "{instruction:?} with {features:?}"
        );
    }
    let fixed =
        |instruction: Instruction<Infallible>| instruction.to_record().expect("listed").fixed_bits;
    assert_eq!(
        (
            I::AddZPmZ.to_record().expect("listed").feature,
            I::F1cvtZZBtoH.to_record().expect("listed").feature,
            I::FmlalbZZZI.to_record().expect("listed").feature,
        ),
        (
            "FEAT_SVE | FEAT_SME",
            "(FEAT_SVE2 | FEAT_SME2) & FEAT_FP8",
            "(FEAT_SVE2 & FEAT_FP8FMA) | FEAT_SSVE_FP8FMA"
        )
    );
    // With no feature, a chip lacks each of the 4429 listed encodings but the 301 the list marks base, in its order.
    let lacking = to_lacking_encodings(&[]);
    assert_eq!(lacking.len(), 4128);
    let optional: Vec<FixedBits> = LISTED_INSTRUCTIONS
        .into_iter()
        .filter(|instruction| instruction.to_record().expect("listed").feature != "base")
        .map(fixed)
        .collect();
    assert_eq!(lacking, optional);
    assert!(!lacking.contains(&fixed(I::Udf)));
    // With every feature the list names, it lacks none.
    let mut every: Vec<&str> = LISTED_INSTRUCTIONS
        .into_iter()
        .flat_map(|instruction| {
            instruction
                .to_record()
                .expect("listed")
                .feature
                .split(|character: char| !character.is_alphanumeric() && character != '_')
        })
        .filter(|name| name.starts_with("FEAT_"))
        .collect();
    every.sort_unstable();
    every.dedup();
    assert_eq!(every.len(), 118);
    // FEAT_PMULL, which only PMULL's doubleword form needs, is in no row's feature column: without it, that form alone
    // is lacked.
    let pmull = FixedBits {
        mask: fixed(I::PmullAsimddiffL).mask | (0b11 << 22),
        value: fixed(I::PmullAsimddiffL).value | (0b11 << 22),
    };
    assert_eq!(to_lacking_encodings(&every), [pmull]);
    every.push("FEAT_PMULL");
    assert_eq!(to_lacking_encodings(&every), Vec::new());
    // With SVE alone, it lacks an SVE2 encoding but not one SVE or SME gives.
    let sve = to_lacking_encodings(&["FEAT_SVE"]);
    assert!(sve.contains(&fixed(I::Match)) && !sve.contains(&fixed(I::AddZPmZ)));
}

/// The two laws a proof takes on trust for this architecture, `equality_is_identity` and `clone_is_identity`, on
/// processors that differ from the zero processor in one field each, on every permission and on every instruction:
/// `==` holds exactly when every field is the same, and a clone is equal to what it was cloned from.
#[test]
fn equality_and_clone_of_processors_permissions_and_instructions_are_identity() {
    let mut processors = vec![ZERO_PROCESSOR];
    for register in 0..GENERAL_PURPOSE_REGISTERS {
        let mut processor = ZERO_PROCESSOR;
        processor.general_purpose_registers[register] = u64::MAX;
        processors.push(processor);
    }
    for register in 0..VECTOR_REGISTERS {
        let mut processor = ZERO_PROCESSOR;
        processor.vector_registers[register] = u128::MAX;
        processors.push(processor);
    }
    let one_field: [fn(&mut Processor<()>); 7] = [
        |processor| processor.stack_pointer = u64::MAX,
        |processor| processor.program_counter = u64::MAX,
        |processor| processor.condition_flags = Nzcv::from(ConditionFlags::all()),
        |processor| processor.floating_point_control = u64::MAX,
        |processor| processor.floating_point_status = u64::MAX,
        |processor| processor.software_thread_id = u64::MAX,
        |processor| processor.exception = Some(Exception::UndefinedInstruction),
    ];
    for change in one_field {
        let mut processor = ZERO_PROCESSOR;
        change(&mut processor);
        processors.push(processor);
    }
    for first in &processors {
        assert!(*first == first.clone());
        for second in &processors {
            assert_eq!(
                *first == *second,
                alloc::format!("{first:?}") == alloc::format!("{second:?}")
            );
        }
    }
    let mut permissions = vec![PagePermission::Unmapped];
    for data_access in [
        DataAccess::Forbidden,
        DataAccess::ReadOnly,
        DataAccess::ReadWrite,
    ] {
        for instruction_fetch in [InstructionFetch::Forbidden, InstructionFetch::Allowed] {
            permissions.push(PagePermission::Mapped {
                data_access,
                instruction_fetch,
            });
        }
    }
    for first in &permissions {
        for second in &permissions {
            assert_eq!(
                *first == *second,
                alloc::format!("{first:?}") == alloc::format!("{second:?}")
            );
        }
    }
    let instructions: Vec<_> = Arm64::<User>::list_instructions().collect();
    for first in &instructions {
        for second in &instructions {
            assert_eq!(
                *first == *second,
                alloc::format!("{first:?}") == alloc::format!("{second:?}")
            );
        }
    }
}

/// The conversion between the verified code's flags and PSTATE's, which Verus cannot read, on all sixteen values, and
/// the immediate's bits in PSTATE's order: an nzcv<3:0> immediate (CCMP, FCCMP) holds N<3>, Z<2>, C<1> and V<0>, written
/// out here from Arm's encodings rather than taken from the model:
/// https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/CCMP--immediate---Conditional-compare--immediate--
#[test]
fn every_flag_value_converts_to_its_bit_and_back() {
    use crate::condition_flags::{
        IMMEDIATE_CARRY, IMMEDIATE_NEGATIVE, IMMEDIATE_OVERFLOW, IMMEDIATE_ZERO, Nzcv,
    };
    assert_eq!(
        (
            IMMEDIATE_NEGATIVE,
            IMMEDIATE_ZERO,
            IMMEDIATE_CARRY,
            IMMEDIATE_OVERFLOW
        ),
        (0b1000, 0b0100, 0b0010, 0b0001)
    );
    let (negative, zero, carry, overflow) = (0b1000_u64, 0b0100_u64, 0b0010_u64, 0b0001_u64);
    let position = ConditionFlags::OVERFLOW.bits().trailing_zeros();
    for (immediate, flag) in [
        (negative, ConditionFlags::NEGATIVE),
        (zero, ConditionFlags::ZERO),
        (carry, ConditionFlags::CARRY),
        (overflow, ConditionFlags::OVERFLOW),
    ] {
        assert_eq!(u64::from(flag.bits() >> position), immediate);
    }
    for bits in 0..=ConditionFlags::all().bits() >> position {
        let immediate = u64::from(bits);
        let nzcv = Nzcv {
            negative: immediate & negative != 0,
            zero: immediate & zero != 0,
            carry: immediate & carry != 0,
            overflow: immediate & overflow != 0,
        };
        let flags = ConditionFlags::from(nzcv);
        assert_eq!(flags.bits(), bits << position);
        assert_eq!(Nzcv::from(flags), nzcv);
        assert_eq!(ConditionFlags::from(Nzcv::from(flags)), flags);
    }
}

/// The proven integer instructions refuse, as UNDEFINED, an operand list that gives other values than their operation
/// reads, which Verus cannot rule out from tables it does not read: every listed integer instruction's list gives the
/// values its operation reads, each in the range the operation takes, so that no listed word meets that refusal.
#[test]
fn every_integer_operand_list_gives_the_values_its_operation_reads() {
    use crate::integer::{IntegerOperation as O, MAXIMUM_SOURCES, to_integer_operation};
    use crate::operand::{Operand, OperandAccess, RegisterWidth};
    let mut checked = 0;
    for instruction in LISTED_INSTRUCTIONS {
        let Some(operation) = to_integer_operation(instruction) else {
            continue;
        };
        let operands = instruction
            .to_record()
            .expect("a listed instruction")
            .operands;
        assert!(
            operands.iter().all(Operand::is_well_formed),
            "{instruction:?}"
        );
        let values: Vec<Operand> = operands
            .iter()
            .copied()
            .filter(|operand| {
                !matches!(
                    operand,
                    Operand::GeneralPurposeRegister {
                        access: OperandAccess::Written,
                        ..
                    }
                )
            })
            .collect();
        let width = operands.iter().find_map(|operand| match operand {
            Operand::GeneralPurposeRegister { width, .. } => Some(*width),
            _ => None,
        });
        let bits = width.map_or(u64::BITS, RegisterWidth::to_bits);
        // A register read at the instruction's width gives a value below 2^bits.
        let register = |operand: &Operand| matches!(operand, Operand::GeneralPurposeRegister { width: read, .. } if Some(*read) == width);
        let immediate = |operand: &Operand, most: u32| matches!(operand, Operand::UnsignedImmediate(field) | Operand::Condition(field) if field.width <= most);
        let arity = match operation {
            O::InvertCarry
            | O::ConvertFlagsToExternalFormat
            | O::ConvertFlagsFromExternalFormat => 0,
            O::ReverseBits
            | O::ReverseBytes { .. }
            | O::CountLeadingZeros
            | O::CountLeadingSignBits
            | O::SetFlags { .. } => 1,
            O::Bitfield(_)
            | O::Extract
            | O::ConditionalSelect(_)
            | O::MultiplyAdd
            | O::MultiplySubtract
            | O::MultiplyAddLong(_)
            | O::MultiplySubtractLong(_)
            | O::RotateMaskInsertFlags => 3,
            O::ConditionalCompare(_) => 4,
            _ => 2,
        };
        assert_eq!(values.len(), arity, "{instruction:?}");
        assert!(arity <= MAXIMUM_SOURCES);
        let fits = match operation {
            O::MoveWideNot | O::MoveWideZero | O::MoveWideKeep => {
                immediate(&values[0], 16) && matches!(values[1], Operand::WideImmediateShift { .. })
            }
            O::Bitfield(_) => immediate(&values[1], 6) && immediate(&values[2], 6),
            O::Extract => register(&values[0]) && register(&values[1]) && immediate(&values[2], 6),
            O::ConditionalSelect(_) => {
                matches!(values[2], Operand::Condition(field) if field.width <= 4)
            }
            O::ConditionalCompare(_) => {
                matches!(values[3], Operand::Condition(field) if field.width <= 4)
            }
            O::ReverseBytes { container_bits } => {
                [16, 32, 64].contains(&container_bits) && container_bits <= bits
            }
            O::CountLeadingZeros
            | O::CountLeadingSignBits
            | O::ShiftLeftVariable
            | O::ShiftRightLogicalVariable
            | O::ShiftRightArithmeticVariable
            | O::RotateRightVariable => register(&values[0]),
            O::Divide(_) => register(&values[0]) && register(&values[1]),
            O::Crc32 { bytes, .. } => [1, 2, 4, 8].contains(&bytes),
            O::RotateMaskInsertFlags => {
                bits == u64::BITS && immediate(&values[1], 6) && immediate(&values[2], 4)
            }
            O::SetFlags { bits } => [8, 16].contains(&bits),
            _ => true,
        };
        assert!(fits, "{instruction:?}: {values:?}");
        checked += 1;
    }
    assert_eq!(checked, 133, "integer instructions");
}

/// The proven read of a load or store's operands, and the proven load or store, refuse, as UNDEFINED, an operand list
/// they cannot take, which Verus cannot rule out from tables it does not read: every listed load or store names only
/// registers of five bits, a base and offsets, each fitting its encoding, and a register offset only with a size it
/// can scale by; a load or store one or two registers of 1 to 8 bytes, or 16 for SIMD and floating-point registers,
/// sign-extended from at most 8; a prefetch none; a store exclusive a status register and one or two general-purpose
/// registers of up to 8 bytes; an atomic two; and a compare and swap pair four of 4 or 8 bytes.
#[test]
fn every_load_store_operand_list_is_one_the_proven_read_takes() {
    use crate::load_store::{
        LoadStoreInstruction, MAXIMUM_REGISTERS, Transfer, to_load_store_operation,
    };
    use crate::operand::{Operand, Signedness};
    let mut checked = 0;
    for instruction in LISTED_INSTRUCTIONS {
        let (Some(_), Some(operation)) = (
            LoadStoreInstruction::new(instruction),
            to_load_store_operation(instruction),
        ) else {
            continue;
        };
        let operands = instruction
            .to_record()
            .expect("a listed instruction")
            .operands;
        let mut registers = 0;
        let mut vector = false;
        for operand in operands {
            assert!(operand.is_well_formed(), "{instruction:?}: {operand:?}");
            match operand {
                Operand::GeneralPurposeRegister { number, .. }
                | Operand::VectorRegister { number, .. }
                | Operand::GeneralPurposeRegisterPair { number, .. } => {
                    assert!(number.width <= 5, "{instruction:?}");
                }
                _ => {}
            }
            vector |= matches!(operand, Operand::VectorRegister { .. });
            registers += match operand {
                Operand::GeneralPurposeRegister { .. } | Operand::VectorRegister { .. } => 1,
                Operand::GeneralPurposeRegisterPair { .. } => 2,
                Operand::RegisterOffset { .. } => {
                    assert!(
                        [1, 2, 4, 8, 16].contains(&operation.bytes),
                        "{instruction:?}"
                    );
                    0
                }
                Operand::AddressBase { .. }
                | Operand::AddressOffset { .. }
                | Operand::SplitAddressOffset { .. }
                | Operand::ProgramCounterOffset { .. }
                | Operand::UnsignedImmediate(_) => 0,
                _ => panic!("{instruction:?} names {operand:?}"),
            };
        }
        assert!(registers <= MAXIMUM_REGISTERS, "{instruction:?}");
        let bytes = operation.bytes;
        let size = [1, 2, 4, 8].contains(&bytes);
        let shaped = match operation.transfer {
            Transfer::Load(signedness) => {
                registers <= 2
                    && (size || (vector && bytes == 16))
                    && (signedness == Signedness::Unsigned || bytes <= 8)
            }
            Transfer::Store => registers <= 2 && (size || (vector && bytes == 16)),
            Transfer::Prefetch => registers == 0,
            Transfer::StoreExclusive => (2..=3).contains(&registers) && !vector && size,
            Transfer::Atomic(_) => registers == 2 && !vector && size,
            Transfer::CompareAndSwapPair => registers == 4 && !vector && [4, 8].contains(&bytes),
        };
        assert!(
            shaped,
            "{instruction:?}: {registers} registers of {bytes} bytes"
        );
        checked += 1;
    }
    assert!(checked > 100, "{checked} loads and stores");
}

#[test]
fn only_b_cond_reads_the_flags_and_only_bl_and_blr_write_x30() {
    use Instruction as I;
    for instruction in LISTED_INSTRUCTIONS {
        let Some(operation) = branch::to_branch_operation(instruction) else {
            continue;
        };
        // ConditionHolds reads PSTATE.NZCV only in B.cond; BranchType_DIRCALL and BranchType_INDCALL write X30.
        assert_eq!(
            operation.reads_condition_flags(),
            instruction == I::BCond,
            "{instruction:?}"
        );
        assert_eq!(
            operation.links(),
            matches!(
                instruction,
                I::Bl | I::Blr | I::Blraaz | I::Blrabz | I::Blraa | I::Blrab
            ),
            "{instruction:?}"
        );
    }
}

#[test]
fn integer_instructions_read_the_flags_and_their_register_as_the_manual_says() {
    for instruction in LISTED_INSTRUCTIONS {
        let Some(operation) = integer::to_integer_operation(instruction) else {
            continue;
        };
        let mnemonic = instruction.to_record().expect("listed").mnemonic;
        let inputs = operation.to_implicit_inputs();
        // PSTATE.NZCV is read by the forms with carry, the conditional selects and compares, and the instructions that
        // change only some flags or convert them; X[d] by MOVK and BFM, which keep part of it.
        let reads_flags = [
            "adc", "adcs", "sbc", "sbcs", "csel", "csinc", "csinv", "csneg", "ccmn", "ccmp",
            "rmif", "setf8", "setf16", "cfinv", "axflag", "xaflag",
        ]
        .contains(&mnemonic);
        assert_eq!(inputs.condition_flags, reads_flags, "{instruction:?}");
        assert_eq!(
            inputs.destination,
            ["movk", "bfm"].contains(&mnemonic),
            "{instruction:?}"
        );
        assert!(
            !inputs.program_counter && !inputs.floating_point_control,
            "{instruction:?}"
        );
    }
}

/// The mnemonics of every A64 encoding whose Execute pseudocode in Arm's ISA XML (2026-09) writes PSTATE.N, Z, C or V,
/// where an assignment under `if setflags then` counts only for an encoding whose Decode sets setflags TRUE. No mnemonic
/// has encodings on both sides.
/// https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions/CTERMEQ--CTERMNE--Compare-and-terminate-loop-
/// https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/RMIF--Rotate--mask-insert-flags-
const WRITES_CONDITION_FLAGS: &[&str] = &[
    "adcs",
    "adds",
    "ands",
    "axflag",
    "bics",
    "brkas",
    "brkbs",
    "brkns",
    "brkpas",
    "brkpbs",
    "ccmn",
    "ccmp",
    "cfinv",
    "cmpeq",
    "cmpge",
    "cmpgt",
    "cmphi",
    "cmphs",
    "cmple",
    "cmplo",
    "cmpls",
    "cmplt",
    "cmpne",
    "cpye",
    "cpyen",
    "cpyern",
    "cpyert",
    "cpyertn",
    "cpyertrn",
    "cpyertwn",
    "cpyet",
    "cpyetn",
    "cpyetrn",
    "cpyetwn",
    "cpyewn",
    "cpyewt",
    "cpyewtn",
    "cpyewtrn",
    "cpyewtwn",
    "cpyfe",
    "cpyfen",
    "cpyfern",
    "cpyfert",
    "cpyfertn",
    "cpyfertrn",
    "cpyfertwn",
    "cpyfet",
    "cpyfetn",
    "cpyfetrn",
    "cpyfetwn",
    "cpyfewn",
    "cpyfewt",
    "cpyfewtn",
    "cpyfewtrn",
    "cpyfewtwn",
    "cpyfm",
    "cpyfmn",
    "cpyfmrn",
    "cpyfmrt",
    "cpyfmrtn",
    "cpyfmrtrn",
    "cpyfmrtwn",
    "cpyfmt",
    "cpyfmtn",
    "cpyfmtrn",
    "cpyfmtwn",
    "cpyfmwn",
    "cpyfmwt",
    "cpyfmwtn",
    "cpyfmwtrn",
    "cpyfmwtwn",
    "cpyfp",
    "cpyfpn",
    "cpyfprn",
    "cpyfprt",
    "cpyfprtn",
    "cpyfprtrn",
    "cpyfprtwn",
    "cpyfpt",
    "cpyfptn",
    "cpyfptrn",
    "cpyfptwn",
    "cpyfpwn",
    "cpyfpwt",
    "cpyfpwtn",
    "cpyfpwtrn",
    "cpyfpwtwn",
    "cpym",
    "cpymn",
    "cpymrn",
    "cpymrt",
    "cpymrtn",
    "cpymrtrn",
    "cpymrtwn",
    "cpymt",
    "cpymtn",
    "cpymtrn",
    "cpymtwn",
    "cpymwn",
    "cpymwt",
    "cpymwtn",
    "cpymwtrn",
    "cpymwtwn",
    "cpyp",
    "cpypn",
    "cpyprn",
    "cpyprt",
    "cpyprtn",
    "cpyprtrn",
    "cpyprtwn",
    "cpypt",
    "cpyptn",
    "cpyptrn",
    "cpyptwn",
    "cpypwn",
    "cpypwt",
    "cpypwtn",
    "cpypwtrn",
    "cpypwtwn",
    "ctermeq",
    "ctermne",
    "eors",
    "fccmp",
    "fccmpe",
    "fcmp",
    "fcmpe",
    "fjcvtzs",
    "match",
    "nands",
    "nmatch",
    "nors",
    "orns",
    "orrs",
    "pfirst",
    "pnext",
    "ptest",
    "ptrues",
    "rcwcas",
    "rcwcasa",
    "rcwcasal",
    "rcwcasl",
    "rcwcasp",
    "rcwcaspa",
    "rcwcaspal",
    "rcwcaspl",
    "rcwclr",
    "rcwclra",
    "rcwclral",
    "rcwclrl",
    "rcwclrp",
    "rcwclrpa",
    "rcwclrpal",
    "rcwclrpl",
    "rcwscas",
    "rcwscasa",
    "rcwscasal",
    "rcwscasl",
    "rcwscasp",
    "rcwscaspa",
    "rcwscaspal",
    "rcwscaspl",
    "rcwsclr",
    "rcwsclra",
    "rcwsclral",
    "rcwsclrl",
    "rcwsclrp",
    "rcwsclrpa",
    "rcwsclrpal",
    "rcwsclrpl",
    "rcwset",
    "rcwseta",
    "rcwsetal",
    "rcwsetl",
    "rcwsetp",
    "rcwsetpa",
    "rcwsetpal",
    "rcwsetpl",
    "rcwsset",
    "rcwsseta",
    "rcwssetal",
    "rcwssetl",
    "rcwssetp",
    "rcwssetpa",
    "rcwssetpal",
    "rcwssetpl",
    "rcwsswp",
    "rcwsswpa",
    "rcwsswpal",
    "rcwsswpl",
    "rcwsswpp",
    "rcwsswppa",
    "rcwsswppal",
    "rcwsswppl",
    "rcwswp",
    "rcwswpa",
    "rcwswpal",
    "rcwswpl",
    "rcwswpp",
    "rcwswppa",
    "rcwswppal",
    "rcwswppl",
    "rdffrs",
    "rmif",
    "sbcs",
    "sete",
    "seten",
    "setet",
    "setetn",
    "setf16",
    "setf8",
    "setge",
    "setgen",
    "setget",
    "setgetn",
    "setgm",
    "setgmn",
    "setgmt",
    "setgmtn",
    "setgp",
    "setgpn",
    "setgpt",
    "setgptn",
    "setm",
    "setmn",
    "setmt",
    "setmtn",
    "setp",
    "setpn",
    "setpt",
    "setptn",
    "subps",
    "subs",
    "whilege",
    "whilegt",
    "whilehi",
    "whilehs",
    "whilele",
    "whilelo",
    "whilels",
    "whilelt",
    "whilerw",
    "whilewr",
    "xaflag",
];

/// The modeled instructions, documented ones and SVE ones of `sve`, write NZCV exactly where Arm's pseudocode does; an SVE
/// one's operands hold the flags it writes, read only by CTERMEQ and CTERMNE, which keep C and Z.
#[test]
fn the_modeled_instructions_that_write_the_flags_are_arms() {
    use crate::sve::{ScalableOperand, to_scalable_instruction};
    let (mut documented_writing, mut scalable_writing) = (0, 0);
    for instruction in LISTED_INSTRUCTIONS {
        let mnemonic = instruction.to_record().expect("listed").mnemonic;
        let arm = WRITES_CONDITION_FLAGS.contains(&mnemonic);
        let scalable = to_scalable_instruction(instruction);
        let documented = crate::documented::to_documented_operation(instruction).is_some();
        assert_eq!(
            writes_condition_flags(instruction),
            arm && (documented || scalable.is_some()),
            "{instruction:?}"
        );
        if let Some(scalable) = scalable {
            let has = |operand: ScalableOperand| scalable.operands.contains(&operand);
            let reads = mnemonic.starts_with("cterm");
            assert_eq!(
                has(ScalableOperand::ConditionFlags),
                reads,
                "{instruction:?}"
            );
            assert_eq!(
                has(ScalableOperand::WrittenConditionFlags),
                arm && !reads,
                "{instruction:?}"
            );
            scalable_writing += usize::from(arm);
        } else if documented {
            documented_writing += usize::from(arm);
        }
    }
    assert!(documented_writing > 0 && scalable_writing > 0);
}

#[test]
fn the_architecture_addresses_the_lower_48_bits_and_has_one_value() {
    // A 4 KiB granule without FEAT_LVA gives EL0 the virtual addresses below 2^48.
    assert_eq!(
        Arm64::<User>::ADDRESSABLE,
        0..0x0001_0000_0000_0000,
        "the lower half's 48 bits"
    );
    // The architecture holds no state, so every value of it is every other.
    let architecture = Arm64::<User>::default();
    assert!(architecture == Arm64::<User>::default());
    assert!(architecture.clone() == architecture);
}

/// No case left open.
const CLOSED: load_store::OpenCases = load_store::OpenCases {
    misaligned_stack_pointer: false,
    across_fault: false,
    load_into_base: false,
    store_of_base: false,
    load_pair_into_one_register: false,
    failed_store_exclusive: false,
    store_exclusive_overlap: false,
    misaligned_exclusive: false,
    misaligned_ordered_or_atomic: false,
    fault_address_tag: false,
    reservation_granule: false,
};

#[test]
fn each_load_and_store_has_the_cases_the_manual_leaves_open() {
    use Instruction as I;
    // Every access through a base register checks the stack pointer's alignment and may fault on a tagged address;
    // a prefetch does neither, and a literal's address is the instruction's own.
    let based = load_store::OpenCases {
        misaligned_stack_pointer: true,
        fault_address_tag: true,
        ..CLOSED
    };
    // A store exclusive may fail, may overlap its status register, and marks a reservation granule.
    let exclusive_store = load_store::OpenCases {
        failed_store_exclusive: true,
        store_exclusive_overlap: true,
        reservation_granule: true,
        ..based
    };
    let cases = [
        // A store of more than one byte with no alignment check may cross a page and fault part way.
        (I::StrbImmediateUnsignedOffset32, based),
        (
            I::StrhImmediateUnsignedOffset32,
            load_store::OpenCases {
                across_fault: true,
                ..based
            },
        ),
        (
            I::StpSignedOffset32,
            load_store::OpenCases {
                across_fault: true,
                ..based
            },
        ),
        (I::StrSimdFpImmediateUnsignedOffset8, based),
        (
            I::StrSimdFpImmediateUnsignedOffset128,
            load_store::OpenCases {
                across_fault: true,
                ..based
            },
        ),
        // An ordered access lies inside 16 aligned bytes, so it never crosses a page, but one of more than a byte may be
        // misaligned.
        (
            I::Stlr32,
            load_store::OpenCases {
                misaligned_ordered_or_atomic: true,
                ..based
            },
        ),
        (I::LdrImmediateUnsignedOffset64, based),
        (I::LdrLiteral64, CLOSED),
        (I::PrfmImmediateUnsignedOffset64, CLOSED),
        // A load or store with writeback whose register may be the base.
        (
            I::LdrImmediatePreIndex64,
            load_store::OpenCases {
                load_into_base: true,
                ..based
            },
        ),
        (I::LdrSimdFpImmediatePreIndex64, based),
        (
            I::LdpPostIndex64,
            load_store::OpenCases {
                load_into_base: true,
                load_pair_into_one_register: true,
                ..based
            },
        ),
        (
            I::LdpSignedOffset64,
            load_store::OpenCases {
                load_pair_into_one_register: true,
                ..based
            },
        ),
        (
            I::StrImmediatePreIndex64,
            load_store::OpenCases {
                across_fault: true,
                store_of_base: true,
                ..based
            },
        ),
        (
            I::StrSimdFpImmediatePreIndex64,
            load_store::OpenCases {
                across_fault: true,
                ..based
            },
        ),
        // An exclusive access of 2 to 8 bytes may be misaligned; a byte never is, and a pair of doublewords fills its
        // 16 bytes.
        (
            I::Stxr32,
            load_store::OpenCases {
                misaligned_exclusive: true,
                ..exclusive_store
            },
        ),
        (I::Stxrb, exclusive_store),
        (I::Stxp64, exclusive_store),
        (
            I::Stxp32,
            load_store::OpenCases {
                misaligned_exclusive: true,
                ..exclusive_store
            },
        ),
        (
            I::Ldxr64,
            load_store::OpenCases {
                misaligned_exclusive: true,
                ..based
            },
        ),
        (I::Ldxrb, based),
        (
            I::Ldxrh,
            load_store::OpenCases {
                misaligned_exclusive: true,
                ..based
            },
        ),
        (
            I::Ldxp64,
            load_store::OpenCases {
                load_pair_into_one_register: true,
                ..based
            },
        ),
        (
            I::Ldxp32,
            load_store::OpenCases {
                load_pair_into_one_register: true,
                misaligned_exclusive: true,
                ..based
            },
        ),
        // An ordered or atomic access of 2 to 8 bytes may be misaligned; a compare and swap pair of doublewords fills
        // its 16 bytes.
        (I::Casp64, based),
        (
            I::Casp32,
            load_store::OpenCases {
                misaligned_ordered_or_atomic: true,
                ..based
            },
        ),
        (I::Ldarb, based),
        (
            I::Ldarh,
            load_store::OpenCases {
                misaligned_ordered_or_atomic: true,
                ..based
            },
        ),
        (
            I::Ldar64,
            load_store::OpenCases {
                misaligned_ordered_or_atomic: true,
                ..based
            },
        ),
        (I::Ldaddb, based),
        (
            I::Swp64,
            load_store::OpenCases {
                misaligned_ordered_or_atomic: true,
                ..based
            },
        ),
    ];
    for (instruction, open) in cases {
        let modeled = LoadStoreInstruction::new(instruction).expect("a modeled load or store");
        assert_eq!(modeled.to_open_cases(), open, "{instruction:?}");
    }
}

/// A chip's choices for a load or store keep each choice exactly where the instruction has the case of that name open,
/// and drop it everywhere else: for every modeled load and store, from choices that make every one, each field of the
/// restricted choices is the choice made where the instruction's open case of the same name is, and none where it is
/// closed. Both are taken apart field by field, so a case added to either is not built until it is paired here.
#[test]
fn a_load_or_store_keeps_each_choice_exactly_where_its_case_is_open() {
    let every = LoadStoreChoices {
        misaligned_stack_pointer: Some(MisalignedStackPointer::Faults),
        across_fault: Some(StoreAcrossFault::WritesBytesBelowFault),
        load_into_base: Some(LoadIntoBaseWithWriteback::WritebackOverwritesLoad),
        store_of_base: Some(StoreOfBaseWithWriteback::StoresOriginalValue),
        load_pair_into_one_register: Some(LoadPairIntoOneRegister::KeepsSecondValue),
        failed_store_exclusive: Some(FailedStoreExclusive::ChecksAccess),
        store_exclusive_overlap: Some(StoreExclusiveOverlap::Runs),
        misaligned_exclusive: Some(MisalignedExclusive::WithinSixteenBytes),
        misaligned_ordered_or_atomic: Some(MisalignedOrderedOrAtomic::AlignmentFault),
        fault_address_tag: Some(FaultAddressTag::ClearsTopNibble),
        reservation_granule_bytes: Some(64),
    };
    let mut modeled = 0;
    // How often each case is open, in the order of the fields.
    let mut open_count = [0_usize; 11];
    for instruction in LISTED_INSTRUCTIONS {
        let Some(load_store) = LoadStoreInstruction::new(instruction) else {
            continue;
        };
        modeled += 1;
        let load_store::OpenCases {
            misaligned_stack_pointer,
            across_fault,
            load_into_base,
            store_of_base,
            load_pair_into_one_register,
            failed_store_exclusive,
            store_exclusive_overlap,
            misaligned_exclusive,
            misaligned_ordered_or_atomic,
            fault_address_tag,
            reservation_granule,
        } = load_store.to_open_cases();
        let LoadStoreChoices {
            misaligned_stack_pointer: kept_stack_pointer,
            across_fault: kept_across_fault,
            load_into_base: kept_load_into_base,
            store_of_base: kept_store_of_base,
            load_pair_into_one_register: kept_load_pair,
            failed_store_exclusive: kept_failed_store,
            store_exclusive_overlap: kept_overlap,
            misaligned_exclusive: kept_misaligned_exclusive,
            misaligned_ordered_or_atomic: kept_misaligned_ordered,
            fault_address_tag: kept_fault_tag,
            reservation_granule_bytes: kept_granule,
        } = every.restrict_to(load_store);
        let at = alloc::format!("{instruction:?}");
        assert_eq!(
            kept_stack_pointer,
            every
                .misaligned_stack_pointer
                .filter(|_| misaligned_stack_pointer),
            "{at}"
        );
        assert_eq!(
            kept_across_fault,
            every.across_fault.filter(|_| across_fault),
            "{at}"
        );
        assert_eq!(
            kept_load_into_base,
            every.load_into_base.filter(|_| load_into_base),
            "{at}"
        );
        assert_eq!(
            kept_store_of_base,
            every.store_of_base.filter(|_| store_of_base),
            "{at}"
        );
        assert_eq!(
            kept_load_pair,
            every
                .load_pair_into_one_register
                .filter(|_| load_pair_into_one_register),
            "{at}"
        );
        assert_eq!(
            kept_failed_store,
            every
                .failed_store_exclusive
                .filter(|_| failed_store_exclusive),
            "{at}"
        );
        assert_eq!(
            kept_overlap,
            every
                .store_exclusive_overlap
                .filter(|_| store_exclusive_overlap),
            "{at}"
        );
        assert_eq!(
            kept_misaligned_exclusive,
            every.misaligned_exclusive.filter(|_| misaligned_exclusive),
            "{at}"
        );
        assert_eq!(
            kept_misaligned_ordered,
            every
                .misaligned_ordered_or_atomic
                .filter(|_| misaligned_ordered_or_atomic),
            "{at}"
        );
        assert_eq!(
            kept_fault_tag,
            every.fault_address_tag.filter(|_| fault_address_tag),
            "{at}"
        );
        assert_eq!(
            kept_granule,
            every
                .reservation_granule_bytes
                .filter(|_| reservation_granule),
            "{at}"
        );
        for (count, open) in open_count.iter_mut().zip([
            misaligned_stack_pointer,
            across_fault,
            load_into_base,
            store_of_base,
            load_pair_into_one_register,
            failed_store_exclusive,
            store_exclusive_overlap,
            misaligned_exclusive,
            misaligned_ordered_or_atomic,
            fault_address_tag,
            reservation_granule,
        ]) {
            *count += usize::from(open);
        }
    }
    // Each case is open for some modeled load or store and closed for another, so each pairing is tried both ways.
    assert!(
        open_count.iter().all(|&count| count > 0 && count < modeled),
        "{open_count:?} of {modeled}"
    );
}

#[test]
fn every_level_has_the_listed_instructions_and_the_mrs_of_ctr_el0_but_no_level_s_own() {
    assert_eq!(
        Instruction::<u8>::MrsCtrEl0.to_every_level(),
        Some(Instruction::MrsCtrEl0)
    );
    assert_eq!(
        Instruction::<u8>::Adr64.to_every_level(),
        Some(Instruction::Adr64)
    );
    assert_eq!(Instruction::<u8>::LevelSpecific(0).to_every_level(), None);
}

#[test]
fn only_hints_and_rprfm_run_as_nop_on_a_chip_without_their_feature() {
    use Instruction as I;
    // BTI, PACIASP, CHKFEAT and NOP are in the hint space; RPRFM is a PRFM of an operation PRFM leaves unallocated.
    for instruction in [I::Bti, I::Paciasp, I::Chkfeat, I::Nop, I::Rprfm] {
        assert!(
            instruction.is_executed_as_hint_without_feature(),
            "{instruction:?}"
        );
    }
    // CFINV fixes every bit of its encoding, the hint space's among them, but is no hint.
    for instruction in [I::Ldaddb, I::Casp64, I::Adr64, I::MrsCtrEl0, I::Cfinv] {
        assert!(
            !instruction.is_executed_as_hint_without_feature(),
            "{instruction:?}"
        );
    }
}

#[test]
fn only_retaa_retab_and_xpaclri_read_x30_without_naming_it() {
    use Instruction as I;
    // RETAA and RETAB return to X30 and XPACLRI strips it; RET names its register, and BR, BLR and XPACI theirs.
    for instruction in [I::Retaa, I::Retab, I::Xpaclri] {
        assert!(
            pointer_authentication::reads_link_register(instruction),
            "{instruction:?}"
        );
    }
    for instruction in [
        I::Ret,
        I::Br,
        I::Blr,
        I::Braa,
        I::Xpaci,
        I::Paciasp,
        I::Adr64,
    ] {
        assert!(
            !pointer_authentication::reads_link_register(instruction),
            "{instruction:?}"
        );
    }
}

#[test]
fn mrs_of_ctr_el0_has_the_encoding_the_manual_gives() {
    // MRS <Xt>, CTR_EL0 is op0 3, op1 3, CRn 0, CRm 0, op2 1 and Rt<4:0>, so D53B0020 plus t:
    // https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/CTR-EL0--Cache-Type-Register#:~:text=Accessing%20CTR_EL0
    let fixed = Instruction::MrsCtrEl0.to_fixed_bits();
    for t in 0..32 {
        assert!(fixed.is_matching(0xD53B_0020 | t), "X{t}");
    }
    // DCZID_EL0 is op2 7, and op1 2 names no register of EL0.
    assert!(!fixed.is_matching(0xD53B_00E0));
    assert!(!fixed.is_matching(0xD53A_0020));
}

#[test]
fn an_exclusive_atomic_or_pair_access_moves_the_bytes_of_its_data_registers_alone() {
    use Instruction as I;
    // Rs<20:16>: the status register of a store exclusive, the value an atomic stores, the first pair of a CASP.
    let rs = Field::new(16, 5);
    // STXR stores Wt or Xt alone, not its status Ws; STXP its two registers; LDXP loads two; SWP moves one register's
    // bytes each way; CASP compares and swaps a pair of doublewords, 16 bytes.
    let cases = [
        (I::Stxr32, 4),
        (I::Stxr64, 8),
        (I::Stxp32, 8),
        (I::Stxp64, 16),
        (I::Ldxp64, 16),
        (I::Swp64, 8),
        (I::Casp64, 16),
    ];
    for (instruction, bytes) in cases {
        let word = encode(instruction, &[(rs, 4), (RT, 6), (RT2, 3), (RN, 2)]);
        let modeled = LoadStoreInstruction::new(instruction).expect("a modeled load or store");
        let layout = modeled
            .to_access_layout(word, &ZERO_PROCESSOR)
            .expect("the access has a base");
        assert_eq!(layout.bytes, bytes, "{instruction:?}");
        assert_eq!(layout.offset, 0, "{instruction:?}");
    }
}

/// Four singles in a vector register, the first in the lowest bits.
fn to_singles(values: [f32; 4]) -> u128 {
    values.iter().enumerate().fold(0, |vector, (lane, value)| {
        vector | u128::from(value.to_bits()) << (32 * lane)
    })
}

/// Q<30> = 1 and size<23:22> = 10: four singles.
const FOUR_SINGLES: [(Field, u32); 2] = [(Field::new(30, 1), 1), (Field::new(22, 2), 0b10)];

#[test]
fn fcmla_by_0_degrees_adds_the_first_real_part_times_each_part_of_the_second() {
    // FCMLA with rot 0: Vd.re += Vn.re * Vm.re and Vd.im += Vn.re * Vm.im, pair by pair:
    // https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCMLA--Floating-point-complex-multiply-accumulate-
    let word = encode(
        Instruction::FcmlaAsimdsame2C,
        &[
            (RD, 0),
            (RN, 1),
            (RM, 2),
            (Field::new(11, 2), 0),
            FOUR_SINGLES[0],
            FOUR_SINGLES[1],
        ],
    );
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.vector_registers[0] = to_singles([10.0, 20.0, 30.0, 40.0]);
    before.processor.vector_registers[1] = to_singles([1.0, 2.0, 3.0, 4.0]);
    before.processor.vector_registers[2] = to_singles([5.0, 6.0, 7.0, 8.0]);
    let processor = before.processor.clone();
    let (after, _) = run(to_documented(Instruction::FcmlaAsimdsame2C), before);
    assert_completed(&processor, &after);
    assert_eq!(
        after.vector_registers[0],
        to_singles([15.0, 26.0, 51.0, 64.0])
    );
}

#[test]
fn fcadd_by_90_degrees_adds_the_second_turned_a_quarter() {
    // FCADD with rot 90: Vd.re = Vn.re - Vm.im and Vd.im = Vn.im + Vm.re, pair by pair:
    // https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCADD--Floating-point-complex-add-
    let word = encode(
        Instruction::FcaddAsimdsame2C,
        &[
            (RD, 0),
            (RN, 1),
            (RM, 2),
            (Field::new(12, 1), 0),
            FOUR_SINGLES[0],
            FOUR_SINGLES[1],
        ],
    );
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.vector_registers[1] = to_singles([1.0, 2.0, 3.0, 4.0]);
    before.processor.vector_registers[2] = to_singles([5.0, 6.0, 7.0, 8.0]);
    let processor = before.processor.clone();
    let (after, _) = run(to_documented(Instruction::FcaddAsimdsame2C), before);
    assert_completed(&processor, &after);
    assert_eq!(
        after.vector_registers[0],
        to_singles([-5.0, 7.0, -5.0, 11.0])
    );
}

#[test]
fn fcmla_by_90_degrees_adds_the_imaginary_part_times_the_second_turned_a_quarter() {
    // FCMLA with rot 90: Vd.re += Vn.im * -Vm.im and Vd.im += Vn.im * Vm.re, pair by pair, from Arm's pseudocode:
    // https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCMLA--Floating-point-complex-multiply-accumulate-
    let word = encode(
        Instruction::FcmlaAsimdsame2C,
        &[
            (RD, 0),
            (RN, 1),
            (RM, 2),
            (Field::new(11, 2), 1),
            FOUR_SINGLES[0],
            FOUR_SINGLES[1],
        ],
    );
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.vector_registers[0] = to_singles([10.0, 20.0, 30.0, 40.0]);
    before.processor.vector_registers[1] = to_singles([1.0, 2.0, 3.0, 4.0]);
    before.processor.vector_registers[2] = to_singles([5.0, 6.0, 7.0, 8.0]);
    let processor = before.processor.clone();
    let (after, _) = run(to_documented(Instruction::FcmlaAsimdsame2C), before);
    assert_completed(&processor, &after);
    assert_eq!(
        after.vector_registers[0],
        to_singles([-2.0, 30.0, -2.0, 68.0])
    );
}

/// Across four singles, as Arm's pseudocode reduces them (`Reduce`: the operation of the lower half's result and the
/// upper half's, so op(op(e0, e1), op(e2, e3))), into S0 with the rest of V0 cleared: the largest or the smallest
/// wherever it lies, every lane read; the NM forms take a number over a quiet NaN, which lies in the lane after it:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FMAXV--Floating-point-maximum-across-vector-
#[test]
fn floating_point_across_four_singles_reduces_the_four_lanes() {
    let cases = [
        (Instruction::FmaxvScalarRegisterV32, 7.5_f32, false),
        (Instruction::FminvScalarRegisterV32, -3.0, false),
        (Instruction::FmaxnmvScalarRegisterV32, 7.5, true),
        (Instruction::FminnmvScalarRegisterV32, -3.0, true),
    ];
    for (instruction, extreme, with_nan) in cases {
        for lane in 0..4 {
            let mut lanes = [1.0, 2.0, 1.5, 0.5];
            lanes[lane] = extreme;
            if with_nan {
                lanes[(lane + 1) % 4] = f32::NAN;
            }
            let word = encode(instruction, &[(RD, 0), (RN, 1)]);
            let mut before = to_state(word, READ_WRITE, READ_WRITE);
            before.processor.vector_registers[0] = u128::MAX;
            before.processor.vector_registers[1] = to_singles(lanes);
            let processor = before.processor.clone();
            let (after, _) = run(to_documented(instruction), before);
            assert_completed(&processor, &after);
            assert_eq!(
                after.vector_registers[0],
                u128::from(extreme.to_bits()),
                "{instruction:?} {lanes:?}"
            );
        }
    }
}

/// Halves in a vector register, the first in the lowest 16 bits, each given by its IEEE 754 binary16 bits.
fn to_halves(values: [u16; 8]) -> u128 {
    values
        .iter()
        .rev()
        .fold(0, |vector, half| vector << 16 | u128::from(*half))
}

/// Across four halves (Q clear, the lower 64 bits) and eight (Q set), as for singles above, into H0 with the rest of V0
/// cleared: the largest or the smallest wherever it lies among the vector's lanes. In the four-half form the upper four
/// lanes hold a value beyond the extreme, which Arm's pseudocode never reads (`Vec[n, datasize]` with datasize 64):
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FMAXV--Floating-point-maximum-across-vector-
#[test]
fn floating_point_across_halves_reduces_the_vectors_lanes() {
    // IEEE 754 binary16: 1.0, 2.0, 1.5, 0.5, 7.5, -3.0, 100.0, -100.0 and the default quiet NaN.
    let (one, two, one_and_half, half) = (0x3C00, 0x4000, 0x3E00, 0x3800);
    let (seven_and_half, minus_three) = (0x4780, 0xC200);
    let (hundred, minus_hundred, nan) = (0x5640, 0xD640, 0x7E00);
    let cases = [
        (
            Instruction::FmaxvScalarRegisterV16,
            seven_and_half,
            hundred,
            false,
        ),
        (
            Instruction::FminvScalarRegisterV16,
            minus_three,
            minus_hundred,
            false,
        ),
        (
            Instruction::FmaxnmvScalarRegisterV16,
            seven_and_half,
            hundred,
            true,
        ),
        (
            Instruction::FminnmvScalarRegisterV16,
            minus_three,
            minus_hundred,
            true,
        ),
    ];
    for (instruction, extreme, beyond, with_nan) in cases {
        for (q, count) in [(0, 4), (1, 8)] {
            for lane in 0..count {
                let mut lanes = [one, two, one_and_half, half, one, two, one_and_half, half];
                if count == 4 {
                    lanes[4..].fill(beyond);
                }
                lanes[lane] = extreme;
                if with_nan {
                    lanes[(lane + 1) % count] = nan;
                }
                let word = encode(instruction, &[(RD, 0), (RN, 1), (Q, q)]);
                let mut before = to_state(word, READ_WRITE, READ_WRITE);
                before.processor.vector_registers[0] = u128::MAX;
                before.processor.vector_registers[1] = to_halves(lanes);
                let processor = before.processor.clone();
                let (after, _) = run(to_documented(instruction), before);
                assert_completed(&processor, &after);
                assert_eq!(
                    after.vector_registers[0],
                    u128::from(extreme),
                    "{instruction:?} Q={q} {lanes:04x?}"
                );
            }
        }
    }
}

/// FCMEQ (zero) compares each lane with +0.0, so +0.0 and -0.0 are equal to it: all ones there, zero elsewhere. It
/// names no second register; bits 20:16 of its word are fixed, and the register they would name holds the same lanes:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCMEQ--zero---Floating-point-compare-equal-to-zero--vector--
#[test]
fn a_compare_with_zero_reads_no_second_register() {
    let instruction = Instruction::FcmeqVectorRegisterZero;
    let word = encode(instruction, &[(RD, 0), (RN, 1), (Q, 1)]);
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.vector_registers = [to_singles([1.0, 0.0, -0.0, 2.0]); 32];
    let processor = before.processor.clone();
    let (after, _) = run(to_documented(instruction), before);
    assert_completed(&processor, &after);
    assert_eq!(
        after.vector_registers[0],
        0x0000_0000_FFFF_FFFF_FFFF_FFFF_0000_0000
    );
}

/// An element is `esize` bits from bit index * esize, and one past the vector is zero: replacing it changes nothing.
#[test]
fn an_element_lies_at_its_index_and_one_past_the_vector_is_zero() {
    use crate::advanced_simd::{element, with_element};
    let vector = 0x0F0E_0D0C_0B0A_0908_0706_0504_0302_0100_u128;
    for (index, esize, expected) in [
        (0, 8, 0x00),
        (15, 8, 0x0F),
        (3, 32, 0x0F0E_0D0C),
        (1, 64, 0x0F0E_0D0C_0B0A_0908),
        (0, 128, vector),
        (16, 8, 0),
        (4, 32, 0),
        (2, 64, 0),
        (1, 128, 0),
    ] {
        assert_eq!(element(vector, index, esize), expected, "{index} {esize}");
    }
    assert_eq!(with_element(vector, 1, 64, 0xAA), 0xAA_0706_0504_0302_0100);
    assert_eq!(with_element(vector, 0, 8, 0x1FF), vector | 0xFF);
    for (index, esize) in [(16, 8), (4, 32), (2, 64)] {
        assert_eq!(
            with_element(vector, index, esize, u128::MAX),
            vector,
            "{index} {esize}"
        );
    }
}

/// Two doubles in a vector register, the first in the lower half.
fn to_doubles(values: [f64; 2]) -> u128 {
    u128::from(values[0].to_bits()) | u128::from(values[1].to_bits()) << 64
}

/// Q<30>, sz<22>, and the H<11> and L<21> bits of a by-element index.
const Q: Field = Field::new(30, 1);
const SZ: Field = Field::new(22, 1);
const ELEMENT_H: Field = Field::new(11, 1);
const ELEMENT_L: Field = Field::new(21, 1);

/// Runs the instruction with the fields on V0 (destination), V1 (first source) and V2 (second source) holding the
/// values, and gives what it leaves in V0, or the exception it raises.
fn run_vectors(
    instruction: Instruction<Infallible>,
    fields: &[(Field, u32)],
    vectors: [u128; 3],
) -> Result<u128, Option<Exception>> {
    let mut all = vec![(RD, 0), (RN, 1)];
    all.extend_from_slice(fields);
    let word = encode(instruction, &all);
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.vector_registers[..3].copy_from_slice(&vectors);
    let processor = before.processor.clone();
    let (after, _) = run(to_documented(instruction), before);
    if after.exception.is_some() {
        assert_eq!(
            after.program_counter, processor.program_counter,
            "{instruction:?}"
        );
        return Err(after.exception);
    }
    assert_completed(&processor, &after);
    Ok(after.vector_registers[0])
}

/// The floating-point lane shapes, worked out by hand from Arm's pseudocode for each instruction:
/// FADDP (scalar) adds the two lowest elements of Vn; FADDP (vector) adds the adjacent pairs of Vn then of Vm
/// (`Vm:Vn`); FADD and FMLA work lane by lane, FMLA adding the product to Vd; FABS clears each sign; FMUL and FMLA by
/// element take one element of Vm, at H:L for singles and H for doubles, where L set with doubles is reserved; a
/// vector of one double (Q clear, sz set) is reserved for the vector forms. A result narrower than the register clears
/// the rest of it.
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FADDP--scalar---Floating-point-add-pair-of-elements--scalar--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FADDP--vector---Floating-point-add-pairwise--vector--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FMUL--by-element---Floating-point-multiply--by-element--
#[test]
fn floating_point_lane_shapes_read_and_write_the_lanes_arm_gives() {
    use Instruction as I;
    let undefined = Err(Some(Exception::UndefinedInstruction));
    let four = |values| to_singles(values);
    let two = |values: [f32; 2]| to_singles([values[0], values[1], 0.0, 0.0]);
    let n4 = four([1.0, 2.0, 3.0, 4.0]);
    let m4 = four([10.0, 20.0, 30.0, 40.0]);
    let quad = [(Q, 1)];
    let cases: [(
        I<Infallible>,
        &[(Field, u32)],
        [u128; 3],
        Result<u128, Option<Exception>>,
    ); 20] = [
        // FADDP (scalar): singles, then doubles.
        (
            I::FaddpScalarRegisterP,
            &[],
            [u128::MAX, four([1.0, 2.0, 100.0, 200.0]), 0],
            Ok(u128::from(3.0_f32.to_bits())),
        ),
        (
            I::FaddpScalarRegisterP,
            &[(SZ, 1)],
            [u128::MAX, to_doubles([1.0, 2.0]), 0],
            Ok(u128::from(3.0_f64.to_bits())),
        ),
        // FADDP (vector): 4S, 2S, 2D, and the reserved 1D.
        (
            I::FaddpVectorRegister,
            &[(Q, 1), (RM, 2)],
            [u128::MAX, n4, m4],
            Ok(four([3.0, 7.0, 30.0, 70.0])),
        ),
        (
            I::FaddpVectorRegister,
            &[(RM, 2)],
            [u128::MAX, n4, m4],
            Ok(two([3.0, 30.0])),
        ),
        (
            I::FaddpVectorRegister,
            &[(Q, 1), (SZ, 1), (RM, 2)],
            [u128::MAX, to_doubles([1.0, 2.0]), to_doubles([10.0, 20.0])],
            Ok(to_doubles([3.0, 30.0])),
        ),
        (
            I::FaddpVectorRegister,
            &[(SZ, 1), (RM, 2)],
            [0, 0, 0],
            undefined,
        ),
        // FADD: 4S, 2S, 2D, and the reserved 1D.
        (
            I::FaddVectorRegister,
            &[(Q, 1), (RM, 2)],
            [u128::MAX, n4, m4],
            Ok(four([11.0, 22.0, 33.0, 44.0])),
        ),
        (
            I::FaddVectorRegister,
            &[(RM, 2)],
            [u128::MAX, n4, m4],
            Ok(two([11.0, 22.0])),
        ),
        (
            I::FaddVectorRegister,
            &[(Q, 1), (SZ, 1), (RM, 2)],
            [u128::MAX, to_doubles([1.0, 2.0]), to_doubles([10.0, 20.0])],
            Ok(to_doubles([11.0, 22.0])),
        ),
        (
            I::FaddVectorRegister,
            &[(SZ, 1), (RM, 2)],
            [0, 0, 0],
            undefined,
        ),
        // FMLA (vector): Vd + Vn * Vm.
        (
            I::FmlaVectorRegister,
            &[(Q, 1), (RM, 2)],
            [four([1.0; 4]), n4, m4],
            Ok(four([11.0, 41.0, 91.0, 161.0])),
        ),
        // FABS (vector).
        (
            I::FabsVectorRegister,
            &quad,
            [u128::MAX, four([-1.0, 2.0, -3.5, -0.0]), 0],
            Ok(four([1.0, 2.0, 3.5, 0.0])),
        ),
        // FMUL by element: 4S at index 3, 1 and 2, 2S at index 1, 2D at index 1, scalar double at index 1, and 2D
        // with L set.
        (
            I::FmulVectorRegisterElement,
            &[(Q, 1), (RM, 2), (ELEMENT_H, 1), (ELEMENT_L, 1)],
            [u128::MAX, n4, four([5.0, 6.0, 7.0, 8.0])],
            Ok(four([8.0, 16.0, 24.0, 32.0])),
        ),
        (
            I::FmulVectorRegisterElement,
            &[(Q, 1), (RM, 2), (ELEMENT_L, 1)],
            [u128::MAX, n4, four([5.0, 6.0, 7.0, 8.0])],
            Ok(four([6.0, 12.0, 18.0, 24.0])),
        ),
        (
            I::FmulVectorRegisterElement,
            &[(RM, 2), (ELEMENT_L, 1)],
            [u128::MAX, n4, four([5.0, 6.0, 7.0, 8.0])],
            Ok(two([6.0, 12.0])),
        ),
        (
            I::FmulVectorRegisterElement,
            &[(Q, 1), (SZ, 1), (RM, 2), (ELEMENT_H, 1)],
            [u128::MAX, to_doubles([1.0, 2.0]), to_doubles([5.0, 6.0])],
            Ok(to_doubles([6.0, 12.0])),
        ),
        (
            I::FmulScalarRegisterElement,
            &[(SZ, 1), (RM, 2), (ELEMENT_H, 1)],
            [u128::MAX, to_doubles([3.0, 100.0]), to_doubles([5.0, 6.0])],
            Ok(u128::from(18.0_f64.to_bits())),
        ),
        (
            I::FmulVectorRegisterElement,
            &[(Q, 1), (SZ, 1), (RM, 2), (ELEMENT_L, 1)],
            [0, 0, 0],
            undefined,
        ),
        // FMLA by element: Vd + Vn * Vm[2].
        (
            I::FmlaVectorRegisterElement,
            &[(Q, 1), (RM, 2), (ELEMENT_H, 1)],
            [four([1.0; 4]), n4, four([5.0, 6.0, 7.0, 8.0])],
            Ok(four([8.0, 15.0, 22.0, 29.0])),
        ),
        // FADD (vector) of 2S leaves no trace of the upper half of its sources.
        (
            I::FaddVectorRegister,
            &[(RM, 2)],
            [
                u128::MAX,
                four([1.0, 2.0, 50.0, 60.0]),
                four([10.0, 20.0, 70.0, 80.0]),
            ],
            Ok(two([11.0, 22.0])),
        ),
    ];
    for (instruction, fields, vectors, expected) in cases {
        assert_eq!(
            run_vectors(instruction, fields, vectors),
            expected,
            "{instruction:?} {fields:?}"
        );
    }
}

/// Scalar FADD, FSUB and FMUL write IEEE 754's exact sums and products to the low bits of Vd and zero above them, as Rust's
/// own `f64` and `f32` arithmetic gives them: a reference that shares no code with the model.
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FADD--scalar---Floating-point-add--scalar--
#[test]
fn scalar_floating_point_instructions_give_the_ieee_754_result() {
    let double = |value: f64| u128::from(value.to_bits());
    let single = |value: f32| u128::from(value.to_bits());
    let cases = [
        (
            Instruction::FaddDouble,
            double(1.5),
            double(2.25),
            double(1.5 + 2.25),
        ),
        (
            Instruction::FsubDouble,
            double(1.0),
            double(3.0),
            double(1.0 - 3.0),
        ),
        (
            Instruction::FmulSingle,
            single(3.0),
            single(0.5),
            single(3.0 * 0.5),
        ),
    ];
    for (instruction, n, m, expected) in cases {
        let mut before = to_state(
            encode(instruction, &[(RD, 0), (RN, 1), (RM, 2)]),
            READ_WRITE,
            READ_WRITE,
        );
        before.processor.vector_registers[0] = u128::MAX;
        before.processor.vector_registers[1] = n;
        before.processor.vector_registers[2] = m;
        let processor = before.processor.clone();
        let (after, _) = run(to_documented(instruction), before);
        assert_completed(&processor, &after);
        assert_eq!(after.vector_registers[0], expected, "{instruction:?}");
        assert_eq!(after.floating_point_status, processor.floating_point_status);
    }
}

#[test]
fn fcmla_by_180_degrees_subtracts_the_first_real_part_times_each_part_of_the_second() {
    // FCMLA with rot 180: Vd.re += Vn.re * -Vm.re and Vd.im += Vn.re * -Vm.im, pair by pair, from Arm's pseudocode:
    // https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCMLA--Floating-point-complex-multiply-accumulate-
    let word = encode(
        Instruction::FcmlaAsimdsame2C,
        &[
            (RD, 0),
            (RN, 1),
            (RM, 2),
            (Field::new(11, 2), 2),
            FOUR_SINGLES[0],
            FOUR_SINGLES[1],
        ],
    );
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.vector_registers[0] = to_singles([10.0, 20.0, 30.0, 40.0]);
    before.processor.vector_registers[1] = to_singles([1.0, 2.0, 3.0, 4.0]);
    before.processor.vector_registers[2] = to_singles([5.0, 6.0, 7.0, 8.0]);
    let processor = before.processor.clone();
    let (after, _) = run(to_documented(Instruction::FcmlaAsimdsame2C), before);
    assert_completed(&processor, &after);
    assert_eq!(
        after.vector_registers[0],
        to_singles([5.0, 14.0, 9.0, 16.0])
    );
}

#[test]
fn fcmla_by_270_degrees_adds_the_imaginary_part_times_the_second_turned_three_quarters() {
    // FCMLA with rot 270: Vd.re += Vn.im * Vm.im and Vd.im += Vn.im * -Vm.re, pair by pair, from Arm's pseudocode:
    // https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCMLA--Floating-point-complex-multiply-accumulate-
    let word = encode(
        Instruction::FcmlaAsimdsame2C,
        &[
            (RD, 0),
            (RN, 1),
            (RM, 2),
            (Field::new(11, 2), 3),
            FOUR_SINGLES[0],
            FOUR_SINGLES[1],
        ],
    );
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.vector_registers[0] = to_singles([10.0, 20.0, 30.0, 40.0]);
    before.processor.vector_registers[1] = to_singles([1.0, 2.0, 3.0, 4.0]);
    before.processor.vector_registers[2] = to_singles([5.0, 6.0, 7.0, 8.0]);
    let processor = before.processor.clone();
    let (after, _) = run(to_documented(Instruction::FcmlaAsimdsame2C), before);
    assert_completed(&processor, &after);
    assert_eq!(
        after.vector_registers[0],
        to_singles([22.0, 10.0, 62.0, 12.0])
    );
}

#[test]
fn fcadd_by_270_degrees_adds_the_second_turned_three_quarters() {
    // FCADD with rot 270: Vd.re = Vn.re + Vm.im and Vd.im = Vn.im - Vm.re, pair by pair:
    // https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCADD--Floating-point-complex-add-
    let word = encode(
        Instruction::FcaddAsimdsame2C,
        &[
            (RD, 0),
            (RN, 1),
            (RM, 2),
            (Field::new(12, 1), 1),
            FOUR_SINGLES[0],
            FOUR_SINGLES[1],
        ],
    );
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.vector_registers[1] = to_singles([1.0, 2.0, 3.0, 4.0]);
    before.processor.vector_registers[2] = to_singles([5.0, 6.0, 7.0, 8.0]);
    let processor = before.processor.clone();
    let (after, _) = run(to_documented(Instruction::FcaddAsimdsame2C), before);
    assert_completed(&processor, &after);
    assert_eq!(
        after.vector_registers[0],
        to_singles([7.0, -3.0, 11.0, -3.0])
    );
}

/// FCADD and FCMLA on doubles (size 11, Q set): one complex number of two doubles, its real part in element 0 and
/// its imaginary part in element 1. With Vn = 1 + 2i, Vm = 5 + 6i and Vd = 10 + 20i, Arm's pseudocode gives:
/// FCADD rot 90 (n.re - m.im, n.im + m.re) = (-5, 7), rot 270 (n.re + m.im, n.im - m.re) = (7, -3);
/// FCMLA rot 0 (d.re + n.re * m.re, d.im + n.re * m.im) = (15, 26), rot 90 (d.re - n.im * m.im,
/// d.im + n.im * m.re) = (-2, 30), rot 180 (d.re - n.re * m.re, d.im - n.re * m.im) = (5, 14), and rot 270
/// (d.re + n.im * m.im, d.im - n.im * m.re) = (22, 10):
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCADD--Floating-point-complex-add-
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCMLA--Floating-point-complex-multiply-accumulate-
#[test]
fn complex_forms_on_doubles_take_one_pair_of_doubles() {
    let fcadd_rot = Field::new(12, 1);
    let fcmla_rot = Field::new(11, 2);
    for (instruction, rot, value, expected) in [
        (Instruction::FcaddAsimdsame2C, fcadd_rot, 0, [-5.0, 7.0]),
        (Instruction::FcaddAsimdsame2C, fcadd_rot, 1, [7.0, -3.0]),
        (Instruction::FcmlaAsimdsame2C, fcmla_rot, 0, [15.0, 26.0]),
        (Instruction::FcmlaAsimdsame2C, fcmla_rot, 1, [-2.0, 30.0]),
        (Instruction::FcmlaAsimdsame2C, fcmla_rot, 2, [5.0, 14.0]),
        (Instruction::FcmlaAsimdsame2C, fcmla_rot, 3, [22.0, 10.0]),
    ] {
        assert_eq!(
            run_vectors(
                instruction,
                &[(RM, 2), (rot, value), (Q, 1), (ELEMENT_SIZE, 0b11)],
                [
                    to_doubles([10.0, 20.0]),
                    to_doubles([1.0, 2.0]),
                    to_doubles([5.0, 6.0])
                ],
            ),
            Ok(to_doubles(expected)),
            "{instruction:?} rot {value}"
        );
    }
}

#[test]
fn sve_fcadd_by_90_degrees_adds_the_second_turned_a_quarter_to_each_active_pair() {
    // FCADD (SVE) with rot 90: Zdn.re = Zdn.re - Zm.im and Zdn.im = Zdn.im + Zm.re, pair by pair where Pg is active:
    // https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions/FCADD--Floating-point-complex-add-with-rotate--predicated--
    let word = encode(
        Instruction::FcaddZPmZ,
        &[
            (Field::new(0, 5), 0),
            (Field::new(5, 5), 1),
            (Field::new(10, 3), 0),
            (Field::new(16, 1), 0),
            (Field::new(22, 2), 0b10),
        ],
    );
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.vector_registers[0] = to_singles([1.0, 2.0, 3.0, 4.0]);
    before.processor.vector_registers[1] = to_singles([5.0, 6.0, 7.0, 8.0]);
    before.processor.predicate_registers[0] = u16::MAX;
    let processor = before.processor.clone();
    let (after, _) = run(to_documented(Instruction::FcaddZPmZ), before);
    assert_completed(&processor, &after);
    assert_eq!(
        after.vector_registers[0],
        to_singles([-5.0, 7.0, -5.0, 11.0])
    );
}

// The AES values below are FIPS 197 Appendix B's first round: the input block and the cipher key, the state after
// SubBytes and ShiftRows, and after MixColumns; https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.197-upd1.pdf. Byte 0 of a
// block is bits 7:0 of its register, as a load of 16 bytes places it.
const FIPS_197_INPUT: [u8; 16] = [
    0x32, 0x43, 0xf6, 0xa8, 0x88, 0x5a, 0x30, 0x8d, 0x31, 0x31, 0x98, 0xa2, 0xe0, 0x37, 0x07, 0x34,
];
const FIPS_197_KEY: [u8; 16] = [
    0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6, 0xab, 0xf7, 0x15, 0x88, 0x09, 0xcf, 0x4f, 0x3c,
];
const FIPS_197_ADDED_ROUND_KEY: [u8; 16] = [
    0x19, 0x3d, 0xe3, 0xbe, 0xa0, 0xf4, 0xe2, 0x2b, 0x9a, 0xc6, 0x8d, 0x2a, 0xe9, 0xf8, 0x48, 0x08,
];
const FIPS_197_SHIFTED_ROWS: [u8; 16] = [
    0xd4, 0xbf, 0x5d, 0x30, 0xe0, 0xb4, 0x52, 0xae, 0xb8, 0x41, 0x11, 0xf1, 0x1e, 0x27, 0x98, 0xe5,
];
const FIPS_197_MIXED_COLUMNS: [u8; 16] = [
    0x04, 0x66, 0x81, 0xe5, 0xe0, 0xcb, 0x19, 0x9a, 0x48, 0xf8, 0xd3, 0x7a, 0x28, 0x06, 0x26, 0x4c,
];

/// Runs the AES instruction with Vd V0 and Vn V1 holding the blocks, and gives V0 after it.
fn run_aes(instruction: Instruction<Infallible>, first: [u8; 16], second: [u8; 16]) -> [u8; 16] {
    let word = encode(instruction, &[(RD, 0), (RN, 1)]);
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.vector_registers[0] = u128::from_le_bytes(first);
    before.processor.vector_registers[1] = u128::from_le_bytes(second);
    let processor = before.processor.clone();
    let (after, _) = run(to_documented(instruction), before);
    assert_completed(&processor, &after);
    after.vector_registers[0].to_le_bytes()
}

#[test]
fn aese_of_the_fips_197_block_and_key_is_its_first_round_after_shift_rows() {
    // AESE: SubBytes and ShiftRows of Vd XOR Vn.
    assert_eq!(
        run_aes(Instruction::AeseVectorRr, FIPS_197_INPUT, FIPS_197_KEY),
        FIPS_197_SHIFTED_ROWS
    );
}

#[test]
fn aesd_with_a_zero_key_undoes_shift_rows_and_sub_bytes() {
    // AESD: InvSubBytes of InvShiftRows of Vd XOR Vn.
    assert_eq!(
        run_aes(Instruction::AesdVectorRr, FIPS_197_SHIFTED_ROWS, [0; 16]),
        FIPS_197_ADDED_ROUND_KEY
    );
}

#[test]
fn aesmc_of_the_fips_197_first_round_is_its_mix_columns() {
    // AESMC: MixColumns of Vn.
    assert_eq!(
        run_aes(Instruction::AesmcVectorRr, [0; 16], FIPS_197_SHIFTED_ROWS),
        FIPS_197_MIXED_COLUMNS
    );
}

#[test]
fn aesimc_undoes_the_fips_197_mix_columns() {
    // AESIMC: InvMixColumns of Vn.
    assert_eq!(
        run_aes(Instruction::AesimcVectorRr, [0; 16], FIPS_197_MIXED_COLUMNS),
        FIPS_197_SHIFTED_ROWS
    );
}

/// SVE's AESE takes Zdn EOR Zm and AESMC Zdn in each 128-bit segment, as the Advanced SIMD forms take Vd EOR Vn and
/// Vn: with a vector of one segment, FIPS 197's first round as for those forms.
/// https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions/AESE--AES-single-round-encryption-
/// https://developer.arm.com/documentation/ddi0602/latest/SVE-Instructions/AESMC--AES-mix-columns-
#[test]
fn sve_aese_and_aesmc_of_one_segment_are_the_fips_197_first_round() {
    assert_eq!(
        run_aes(Instruction::AeseZZZ8, FIPS_197_INPUT, FIPS_197_KEY),
        FIPS_197_SHIFTED_ROWS
    );
    let word = encode(Instruction::AesmcZZ8, &[(RD, 0)]);
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.vector_registers[0] = u128::from_le_bytes(FIPS_197_SHIFTED_ROWS);
    let processor = before.processor.clone();
    let (after, _) = run(to_documented(Instruction::AesmcZZ8), before);
    assert_completed(&processor, &after);
    assert_eq!(
        after.vector_registers[0].to_le_bytes(),
        FIPS_197_MIXED_COLUMNS
    );
}

// SHA-1, SHA-256 and SHA-512 of "abc", FIPS 180-4's examples, computed only through the instructions: the message
// schedule by the schedule updates, the rounds by the hash updates, and only additions besides. The constants are FIPS
// 180-4's (4.2.1 to 4.2.3, 5.3.1 to 5.3.5), and the digests its examples':
// https://csrc.nist.gov/CSRC/media/Projects/Cryptographic-Standards-and-Guidelines/documents/examples/SHA_All.pdf
const SHA1_K: [u32; 4] = [0x5a827999, 0x6ed9eba1, 0x8f1bbcdc, 0xca62c1d6];
const SHA1_H: [u32; 5] = [0x67452301, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];
const SHA256_H: [u32; 8] = [
    0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
];
const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];
const SHA512_H: [u64; 8] = [
    0x6a09e667f3bcc908,
    0xbb67ae8584caa73b,
    0x3c6ef372fe94f82b,
    0xa54ff53a5f1d36f1,
    0x510e527fade682d1,
    0x9b05688c2b3e6c1f,
    0x1f83d9abfb41bd6b,
    0x5be0cd19137e2179,
];
const SHA512_K: [u64; 80] = [
    0x428a2f98d728ae22,
    0x7137449123ef65cd,
    0xb5c0fbcfec4d3b2f,
    0xe9b5dba58189dbbc,
    0x3956c25bf348b538,
    0x59f111f1b605d019,
    0x923f82a4af194f9b,
    0xab1c5ed5da6d8118,
    0xd807aa98a3030242,
    0x12835b0145706fbe,
    0x243185be4ee4b28c,
    0x550c7dc3d5ffb4e2,
    0x72be5d74f27b896f,
    0x80deb1fe3b1696b1,
    0x9bdc06a725c71235,
    0xc19bf174cf692694,
    0xe49b69c19ef14ad2,
    0xefbe4786384f25e3,
    0x0fc19dc68b8cd5b5,
    0x240ca1cc77ac9c65,
    0x2de92c6f592b0275,
    0x4a7484aa6ea6e483,
    0x5cb0a9dcbd41fbd4,
    0x76f988da831153b5,
    0x983e5152ee66dfab,
    0xa831c66d2db43210,
    0xb00327c898fb213f,
    0xbf597fc7beef0ee4,
    0xc6e00bf33da88fc2,
    0xd5a79147930aa725,
    0x06ca6351e003826f,
    0x142929670a0e6e70,
    0x27b70a8546d22ffc,
    0x2e1b21385c26c926,
    0x4d2c6dfc5ac42aed,
    0x53380d139d95b3df,
    0x650a73548baf63de,
    0x766a0abb3c77b2a8,
    0x81c2c92e47edaee6,
    0x92722c851482353b,
    0xa2bfe8a14cf10364,
    0xa81a664bbc423001,
    0xc24b8b70d0f89791,
    0xc76c51a30654be30,
    0xd192e819d6ef5218,
    0xd69906245565a910,
    0xf40e35855771202a,
    0x106aa07032bbd1b8,
    0x19a4c116b8d2d0c8,
    0x1e376c085141ab53,
    0x2748774cdf8eeb99,
    0x34b0bcb5e19b48a8,
    0x391c0cb3c5c95a63,
    0x4ed8aa4ae3418acb,
    0x5b9cca4f7763e373,
    0x682e6ff3d6b2b8a3,
    0x748f82ee5defb2fc,
    0x78a5636f43172f60,
    0x84c87814a1f0ab72,
    0x8cc702081a6439ec,
    0x90befffa23631e28,
    0xa4506cebde82bde9,
    0xbef9a3f7b2c67915,
    0xc67178f2e372532b,
    0xca273eceea26619c,
    0xd186b8c721c0c207,
    0xeada7dd6cde0eb1e,
    0xf57d4f7fee6ed178,
    0x06f067aa72176fba,
    0x0a637dc5a2c898a6,
    0x113f9804bef90dae,
    0x1b710b35131c471b,
    0x28db77f523047d84,
    0x32caab7b40c72493,
    0x3c9ebe0a15c9bebc,
    0x431d67c49c100d4c,
    0x4cc5d4becb3e42b6,
    0x597f299cfc657e2a,
    0x5fcb6fab3ad6faec,
    0x6c44198c4a475817,
];

/// Runs the cryptography instruction with V0 (Vd) and V1 (Vn) holding the values, and V2 (Vm) where it has a third
/// register; gives V0 after it.
fn run_sha(instruction: Instruction<Infallible>, d: u128, n: u128, m: Option<u128>) -> u128 {
    let fields: &[(Field, u32)] = if m.is_some() { &[(RM, 2)] } else { &[] };
    run_on(instruction, fields, &[(0, d), (1, n), (2, m.unwrap_or(0))]).0
}

/// The vector register of four words, the first lowest.
fn to_words(values: [u32; 4]) -> u128 {
    values.iter().enumerate().fold(0, |vector, (index, value)| {
        vector | u128::from(*value) << (32 * index)
    })
}

fn to_word(vector: u128, index: usize) -> u32 {
    (vector >> (32 * index)) as u32
}

/// The vector register of two doublewords, the first lowest.
fn to_pair(low: u64, high: u64) -> u128 {
    u128::from(low) | u128::from(high) << 64
}

/// The padded block of "abc" as big-endian words: 0x61626380, zeros, and the length in bits, 24, last.
fn abc_block_words() -> [u32; 16] {
    let mut block = [0; 16];
    block[0] = 0x6162_6380;
    block[15] = 24;
    block
}

/// SHA1SU0 then SHA1SU1 make each four words of the schedule (W[t] = ROL(W[t-3] EOR W[t-8] EOR W[t-14] EOR
/// W[t-16], 1)); SHA1H of a gives the e four rounds on; SHA1C, SHA1P, SHA1M and SHA1P each take twenty rounds.
#[test]
fn sha1_instructions_hash_abc_to_its_fips_180_digest() {
    use Instruction as I;
    let mut w = [0_u32; 80];
    w[..16].copy_from_slice(&abc_block_words());
    let group = |w: &[u32; 80], at: usize| to_words([w[at], w[at + 1], w[at + 2], w[at + 3]]);
    for t in (16..80).step_by(4) {
        let partial = run_sha(
            I::Sha1su0,
            group(&w, t - 16),
            group(&w, t - 12),
            Some(group(&w, t - 8)),
        );
        let next = run_sha(I::Sha1su1, partial, group(&w, t - 4), None);
        for element in 0..4 {
            w[t + element] = to_word(next, element);
        }
    }
    let mut abcd = to_words([SHA1_H[0], SHA1_H[1], SHA1_H[2], SHA1_H[3]]);
    let mut e = SHA1_H[4];
    for round in (0..80).step_by(4) {
        let instruction = [I::Sha1c, I::Sha1p, I::Sha1m, I::Sha1p][round / 20];
        let wk = to_words(
            [0, 1, 2, 3].map(|element| w[round + element].wrapping_add(SHA1_K[round / 20])),
        );
        let next_e = to_word(run_sha(I::Sha1h, u128::MAX, abcd, None), 0);
        abcd = run_sha(instruction, abcd, u128::from(e), Some(wk));
        e = next_e;
    }
    let digest = [0, 1, 2, 3]
        .map(|index| SHA1_H[index].wrapping_add(to_word(abcd, index)))
        .into_iter()
        .chain([SHA1_H[4].wrapping_add(e)])
        .collect::<Vec<_>>();
    assert_eq!(
        digest,
        [
            0xa999_3e36,
            0x4706_816a,
            0xba3e_2571,
            0x7850_c26c,
            0x9cd0_d89d
        ]
    );
}

/// SHA256SU0 then SHA256SU1 make each four words of the schedule; SHA256H gives a to d and SHA256H2 e to h four
/// rounds on, each from both halves of the state and the four words with their constants added.
#[test]
fn sha256_instructions_hash_abc_to_its_fips_180_digest() {
    use Instruction as I;
    let mut w = [0_u32; 64];
    w[..16].copy_from_slice(&abc_block_words());
    let group = |w: &[u32; 64], at: usize| to_words([w[at], w[at + 1], w[at + 2], w[at + 3]]);
    for t in (16..64).step_by(4) {
        let partial = run_sha(I::Sha256su0, group(&w, t - 16), group(&w, t - 12), None);
        let next = run_sha(
            I::Sha256su1,
            partial,
            group(&w, t - 8),
            Some(group(&w, t - 4)),
        );
        for element in 0..4 {
            w[t + element] = to_word(next, element);
        }
    }
    let mut abcd = to_words([SHA256_H[0], SHA256_H[1], SHA256_H[2], SHA256_H[3]]);
    let mut efgh = to_words([SHA256_H[4], SHA256_H[5], SHA256_H[6], SHA256_H[7]]);
    for round in (0..64).step_by(4) {
        let wk = to_words(
            [0, 1, 2, 3].map(|element| w[round + element].wrapping_add(SHA256_K[round + element])),
        );
        let before = abcd;
        abcd = run_sha(I::Sha256h, abcd, efgh, Some(wk));
        efgh = run_sha(I::Sha256h2, efgh, before, Some(wk));
    }
    let digest = (0..8)
        .map(|index| {
            SHA256_H[index].wrapping_add(to_word(if index < 4 { abcd } else { efgh }, index % 4))
        })
        .collect::<Vec<_>>();
    assert_eq!(
        digest,
        [
            0xba78_16bf,
            0x8f01_cfea,
            0x4141_40de,
            0x5dae_2223,
            0xb003_61a3,
            0x9617_7a9c,
            0xb410_ff61,
            0xf200_15ad
        ]
    );
}

/// SHA512H2 reads only the low half of Vn (X), and SHA1H only the low word of Vn, writing zeros above it; the values are
/// Arm's Execute pseudocode run by a separate script on registers whose every half and word is nonzero.
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA512H2--SHA512-hash-update-part-2-
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SHA1H--SHA1-fixed-rotate-
#[test]
fn sha512h2_and_sha1h_read_only_the_low_part_of_vn() {
    use Instruction as I;
    let d = 0x0f1e_2d3c_4b5a_6978_8796_a5b4_c3d2_e1f0;
    let m = 0xfedc_ba98_7654_3210_1357_9bdf_0246_8ace;
    for n in [
        0x0000_0000_0000_0000_0123_4567_89ab_cdef,
        0x5555_aaaa_3333_cccc_0123_4567_89ab_cdef,
    ] {
        assert_eq!(
            run_sha(I::Sha512h2, d, n, Some(m)),
            0x7d73_4c62_7b2b_e876_ef70_6b39_daac_7fed,
            "{n:#x}"
        );
    }
    assert_eq!(
        run_sha(
            I::Sha1h,
            u128::MAX,
            0x89ab_cdef_7654_3210_fedc_ba98_8000_0001,
            None
        ),
        0x6000_0000
    );
}

/// SHA512SU0 then SHA512SU1 make each two doublewords of the schedule (Vn of SU0 W[t-14], Vn of SU1 W[t-2] and Vm
/// W[t-7]). Two rounds at a time: SHA512H takes W = (g + K[t+1] + W[t+1], h + K[t] + W[t]), X = (f, g) and Y = (d, e)
/// and gives each round's T1 (the second in the low half); SHA512H2 takes W = those, X = (c, -) and Y = (a, b) and
/// gives each round's new a; each new e is the old d or c plus T1.
#[test]
fn sha512_instructions_hash_abc_to_its_fips_180_digest() {
    use Instruction as I;
    // A block of 1024 bits as big-endian doublewords: "abc" and its padding first, the length in bits last.
    let mut w = [0_u64; 80];
    w[0] = 0x6162_6380_0000_0000;
    w[15] = 24;
    for t in (16..80).step_by(2) {
        let partial = run_sha(
            I::Sha512su0,
            to_pair(w[t - 16], w[t - 15]),
            to_pair(w[t - 14], w[t - 13]),
            None,
        );
        let next = run_sha(
            I::Sha512su1,
            partial,
            to_pair(w[t - 2], w[t - 1]),
            Some(to_pair(w[t - 7], w[t - 6])),
        );
        w[t] = next as u64;
        w[t + 1] = (next >> 64) as u64;
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = SHA512_H;
    for t in (0..80).step_by(2) {
        let first = h.wrapping_add(SHA512_K[t]).wrapping_add(w[t]);
        let second = g.wrapping_add(SHA512_K[t + 1]).wrapping_add(w[t + 1]);
        let t1 = run_sha(
            I::Sha512h,
            to_pair(second, first),
            to_pair(f, g),
            Some(to_pair(d, e)),
        );
        let (t1_first, t1_second) = ((t1 >> 64) as u64, t1 as u64);
        let new_a = run_sha(
            I::Sha512h2,
            to_pair(t1_second, t1_first),
            to_pair(c, 0),
            Some(to_pair(a, b)),
        );
        let (a_first, a_second) = ((new_a >> 64) as u64, new_a as u64);
        let (e_first, e_second) = (d.wrapping_add(t1_first), c.wrapping_add(t1_second));
        (a, b, c, d, e, f, g, h) = (a_second, a_first, a, b, e_second, e_first, e, f);
    }
    let digest = [a, b, c, d, e, f, g, h]
        .iter()
        .zip(SHA512_H)
        .map(|(value, initial)| initial.wrapping_add(*value))
        .collect::<Vec<_>>();
    assert_eq!(
        digest,
        [
            0xddaf_35a1_9361_7aba,
            0xcc41_7349_ae20_4131,
            0x12e6_fa4e_89a9_7ea2,
            0x0a9e_eee6_4b55_d39a,
            0x2192_992a_274f_c1a8,
            0x36ba_3c23_a3fe_ebbd,
            0x454d_4423_643c_e80e,
            0x2a9a_c94f_a54c_a49f
        ]
    );
}

/// Every known behavior of a listed instruction takes the step relation's own step as that instruction, so that the
/// relation and the Simulator have one meaning; a behavior of a chip without the instruction takes it on a chip that
/// lacks its encoding instead.
#[test]
fn every_known_behavior_takes_the_step_relations_own_step_as_its_instruction() {
    let mut behaviors = 0;
    for instruction in Arm64::<User>::list_instructions() {
        for precise in Arm64::<User>::list_known_behaviors(instruction) {
            behaviors += 1;
            let expected = match precise {
                PreciseInstruction::Unimplemented(_) | PreciseInstruction::MrsCtrEl0 { .. } => None,
                _ => Some(instruction),
            };
            assert_eq!(
                precise.to_implemented_instruction(),
                expected,
                "{precise:?}"
            );
        }
    }
    assert!(behaviors > 0);
}

/// The listed instructions with their fixed bits and the ones Arm's encodings put them inside, read from the list's
/// source rows, not from the records the build makes of them.
fn read_listed_rows() -> Vec<(&'static str, FixedBits, Vec<&'static str>)> {
    const NAME: usize = 1;
    const MASK: usize = 6;
    const VALUE: usize = 7;
    const PRECEDENCE_OVER: usize = 13;
    let hex = |text: &str| match u32::from_str_radix(text.trim_start_matches("0x"), 16) {
        Ok(value) => value,
        Err(error) => panic!("{text}: {error}"),
    };
    include_str!("list/a64-instructions.tsv")
        .lines()
        .filter(|line| line.starts_with("instruction\t"))
        .map(|line| {
            let columns: Vec<&str> = line.split('\t').collect();
            (
                columns[NAME],
                FixedBits {
                    mask: hex(columns[MASK]),
                    value: hex(columns[VALUE]),
                },
                columns[PRECEDENCE_OVER].split_whitespace().collect(),
            )
        })
        .collect()
}

/// [immh](https://developer.arm.com/documentation/ddi0602/latest/Index-by-Encoding/Data-Processing----Scalar-Floating-Point-and-Advanced-SIMD?lang=en#asimdshf),
/// which is never 0000 in an Advanced SIMD shift by immediate: those words are the modified immediate class's.
const IMMH: Field = Field::new(19, 4);

/// Which of two listed instructions a word both decode as is the word's, by Arm's decode: the one Arm's encodings put
/// inside the other takes precedence over it; where neither holds the other, the word's immh is 0000, which only an
/// Advanced SIMD modified immediate (MOVI, MVNI, ORR, BIC, FMOV) fixes, where a shift by immediate leaves some of it
/// free and requires it not to be 0000.
#[test]
fn every_two_listed_instructions_one_word_decodes_as_have_one_winner_by_arm_s_decode() {
    let rows = read_listed_rows();
    assert_eq!(rows.len(), LISTED_INSTRUCTIONS.len());
    let (mut nested, mut modified_immediate) = (0, 0);
    let immh = IMMH.to_bits(u32::MAX);
    for (first, row) in rows.iter().enumerate() {
        // The build's record of the row holds the row's own fixed bits.
        assert_eq!(
            LISTED_INSTRUCTIONS[first]
                .to_record()
                .map(|record| record.fixed_bits),
            Some(row.1),
            "{}",
            row.0
        );
        for other in &rows[first + 1..] {
            let common = row.1.mask & other.1.mask;
            if row.1.value & common != other.1.value & common {
                continue;
            }
            let inside = |inner: FixedBits, outer: FixedBits| inner.mask & outer.mask == outer.mask;
            let pair = if inside(row.1, other.1) {
                Some((row, other))
            } else if inside(other.1, row.1) {
                Some((other, row))
            } else {
                None
            };
            if let Some(((inner, _, inner_over), (outer, _, outer_over))) = pair {
                // Arm's encodings agree: the inner one takes precedence over the outer one, and not the other way.
                nested += 1;
                assert!(inner_over.contains(outer), "{inner} over {outer}");
                assert!(!outer_over.contains(inner), "{outer} over {inner}");
            } else {
                modified_immediate += 1;
                let (fixed, free) = if row.1.mask & immh == immh {
                    (row, other)
                } else {
                    (other, row)
                };
                assert!(
                    IMMH.read(fixed.1.value) == 0 && free.1.mask & immh != immh,
                    "{} and {}",
                    fixed.0,
                    free.0
                );
                assert!(
                    fixed.2.is_empty() && free.2.is_empty(),
                    "{} and {}",
                    fixed.0,
                    free.0
                );
            }
        }
    }
    // MEASURED on the list of 2026-09: 179 pairs one inside the other, 20 of a modified immediate and a shift.
    assert_eq!((nested, modified_immediate), (179, 20));
}

/// Arm's decode gives a word of two listed encodings, one inside the other, to the inner one (the list's
/// precedence_over column, read from its source rows): each listed encoding carries the fixed bits of the ones inside
/// it, and the step takes the inner instruction's example word as the inner instruction whichever comes first in the
/// table, and a table of the outer one alone takes no step on it.
#[test]
fn a_word_of_an_encoding_inside_another_steps_as_the_inner_one() {
    let rows = read_listed_rows();
    let find = |name: &str| {
        let index = rows.iter().position(|row| row.0 == name);
        LISTED_INSTRUCTIONS[index.unwrap_or_else(|| panic!("{name} is listed"))]
    };
    // X30 and X17 hold values a pointer authentication instruction changes, and FPCR a value MSR (immediate) keeps.
    let mut before = ZERO_PROCESSOR;
    before.general_purpose_registers[30] = 0x0000_0000_0040_1000;
    before.general_purpose_registers[17] = 0x0000_0000_0040_2000;
    before.general_purpose_registers[16] = 0x0000_0000_0000_0042;
    before.program_counter = CODE;
    let step = |word: u32, table: &[Instruction<Infallible>]| {
        let mut processor = before.clone();
        let stepped = crate::step::step_word(
            &crate::step::ChipChoices {
                lacking: &[],
                decided: &[],
                system: None,
            },
            &mut processor,
            NO_MEMORY,
            word,
            table,
            &mut Vec::new(),
        );
        (stepped, processor)
    };
    // Each listed encoding holds the fixed bits of exactly the rows that take precedence over it, in the list's order.
    for (index, (outer_name, _, _)) in rows.iter().enumerate() {
        let preceding: Vec<FixedBits> = rows
            .iter()
            .filter(|(_, _, over)| over.contains(outer_name))
            .map(|(_, fixed, _)| *fixed)
            .collect();
        let encoding = crate::listing::to_listed_encoding(LISTED_INSTRUCTIONS[index]);
        assert_eq!(
            encoding.map(|encoding| encoding.preceding.to_vec()),
            Some(preceding),
            "{outer_name}"
        );
    }
    let (mut pairs, mut stepped) = (0, 0);
    for (inner_name, _, over) in &rows {
        for outer_name in over {
            let (inner, outer) = (find(inner_name), find(outer_name));
            let Some(word) = inner.to_record().and_then(|record| record.example) else {
                continue;
            };
            let alone = step(word, &[inner]);
            assert_eq!(
                step(word, &[outer, inner]),
                alone,
                "{inner_name} inside {outer_name}"
            );
            assert_eq!(
                step(word, &[outer]),
                (false, before.clone()),
                "{inner_name} inside {outer_name}"
            );
            pairs += 1;
            stepped += usize::from(alone.0);
        }
    }
    // MEASURED on the list of 2026-09: of the 179 pairs, 177 whose inner instruction has an example word; the step
    // relation states the inner one of 74 of them. READ from the list: 4 of those are modified immediates, MOVI (bytes)
    // inside SCVTF (vector, fixed-point), FMOV (half precision) inside FCVTZS, and MOVI (scalar and 2D) inside UCVTF.
    assert_eq!((pairs, stepped), (177, 74));
}

/// size<23:22> of an Advanced SIMD integer encoding: 0 bytes, 1 halfwords, 2 words, 3 doublewords.
const ELEMENT_SIZE: Field = Field::new(22, 2);
/// FPSR.QC, the cumulative saturation bit.
const QC: u64 = 1 << 27;

/// Elements of `esize` bits in a vector register, the first in the lowest bits; each value's low `esize` bits.
fn to_lanes(values: &[i128], esize: u32) -> u128 {
    values.iter().enumerate().fold(0, |vector, (index, value)| {
        vector | ((*value as u128) & ((1_u128 << esize) - 1)) << (index as u32 * esize)
    })
}

/// Runs the instruction with the fields on V0 (destination), V1 (first source) and V2 (second source) holding the
/// values and FPSR clear; gives V0 and FPSR.QC after.
fn run_saturating(
    instruction: Instruction<Infallible>,
    fields: &[(Field, u32)],
    vectors: [u128; 3],
) -> (u128, u64) {
    let mut all = vec![(RD, 0), (RN, 1)];
    all.extend_from_slice(fields);
    let word = encode(instruction, &all);
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.vector_registers[..3].copy_from_slice(&vectors);
    let processor = before.processor.clone();
    let (after, _) = run(to_documented(instruction), before);
    assert_completed(&processor, &after);
    (after.vector_registers[0], after.floating_point_status & QC)
}

/// CNT and RBIT (vector) of every byte value: each byte of Vd is `BitCount` of Vn's byte, or its bits in the opposite
/// order, as Rust's own `u8::count_ones` and `u8::reverse_bits` give them, a reference that shares no code with the model:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/CNT--Population-count-per-byte-
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/RBIT--vector---Reverse-bit-order--vector--
#[test]
fn cnt_and_rbit_give_every_byte_value_its_count_and_reversal() {
    let bytes = |values: [u8; 16]| u128::from_le_bytes(values);
    for first in (0..=u8::MAX).step_by(16) {
        let source: [u8; 16] = core::array::from_fn(|index| first + index as u8);
        for (instruction, expected) in [
            (
                Instruction::CntVector,
                source.map(|byte| byte.count_ones() as u8),
            ),
            (Instruction::RbitVector, source.map(u8::reverse_bits)),
        ] {
            assert_eq!(
                run_saturating(instruction, &[(Q, 1)], [u128::MAX, bytes(source), 0]),
                (bytes(expected), 0),
                "{instruction:?} from {first}"
            );
        }
    }
}

/// SQADD, UQADD, SQSUB and UQSUB (vector): each element pair summed or subtracted as integers, signed or not, then
/// clamped to the element (`SatQ`), setting FPSR.QC where any element was clamped; Q clear keeps only the lower half:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SQADD--Signed-saturating-add-
#[test]
fn saturating_adds_and_subtracts_clamp_each_element_and_set_qc() {
    use Instruction as I;
    let cases: [(I<Infallible>, u32, u32, &[i128], &[i128], &[i128], u64); 7] = [
        // 127 + 1 and -128 + -1 clamp; 1 + 1 and -1 + -1 do not.
        (
            I::SqaddVector,
            1,
            0,
            &[0x7F, -0x80, 1, -1],
            &[1, -1, 1, -1],
            &[0x7F, -0x80, 2, -2],
            QC,
        ),
        (
            I::SqaddVector,
            1,
            0,
            &[0x10, -0x10],
            &[0x20, -0x10],
            &[0x30, -0x20],
            0,
        ),
        // 255 + 1 clamps to 255; 128 + 127 is 255.
        (
            I::UqaddVector,
            1,
            0,
            &[0xFF, 0x80],
            &[1, 0x7F],
            &[0xFF, 0xFF],
            QC,
        ),
        // 0 - 1 clamps to 0.
        (
            I::UqsubVector,
            1,
            0,
            &[0, 5, 0xFF],
            &[1, 3, 1],
            &[0, 2, 0xFE],
            QC,
        ),
        // Doublewords: the least - 1 clamps; 10 - 20 is -10.
        (
            I::SqsubVector,
            1,
            3,
            &[i64::MIN as i128, 10],
            &[1, 20],
            &[i64::MIN as i128, -10],
            QC,
        ),
        // Two words (Q clear): the greatest + 1 clamps, 5 + -6 is -1; the upper half of each source is not read and
        // the destination's is cleared.
        (
            I::SqaddVector,
            0,
            2,
            &[0x7FFF_FFFF, 5, 9, 9],
            &[1, -6, 9, 9],
            &[0x7FFF_FFFF, -1],
            QC,
        ),
        // Halfwords: -32768 + -32768 clamps to -32768.
        (I::SqaddVector, 1, 1, &[-0x8000], &[-0x8000], &[-0x8000], QC),
    ];
    for (instruction, q, size, n, m, expected, qc) in cases {
        let esize = 8 << size;
        let lanes = |values: &[i128]| to_lanes(values, esize);
        assert_eq!(
            run_saturating(
                instruction,
                &[(Q, q), (ELEMENT_SIZE, size), (RM, 2)],
                [u128::MAX, lanes(n), lanes(m)],
            ),
            (lanes(expected), qc),
            "{instruction:?} {n:?} {m:?}"
        );
    }
}

/// SQSHL, UQSHL, SRSHL and SQRSHL (register): each element shifted by the signed low byte of the second source's
/// element, left where it is positive and right (arithmetic for signed) where negative, the rounding forms adding half
/// of the last bit shifted out first; the saturating forms clamp the result to the element (`SatQ`, setting QC), the
/// others keep its low bits:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SQSHL--register---Signed-saturating-shift-left--register--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SRSHL--Signed-rounding-shift-left--register--
#[test]
fn shifts_by_register_shift_each_element_by_a_signed_byte() {
    use Instruction as I;
    let cases: [(I<Infallible>, u32, &[i128], &[i128], &[i128], u64); 9] = [
        // 1 << 3; 64 << 1 = 128 clamps to 127; -16 << 2; 5 >> 1; 1 << 64 clamps; 0 << 64 is 0; -16 >> 100 is -1.
        (
            I::SqshlVector,
            0,
            &[1, 0x40, -0x10, 5, 1, 0, -0x10],
            &[3, 1, 2, -1, 0x40, 0x40, -100],
            &[8, 0x7F, -0x40, 2, 0x7F, 0, -1],
            QC,
        ),
        // -1 << 64 clamps to the least.
        (I::SqshlVector, 0, &[-1], &[0x40], &[-0x80], QC),
        // 128 << 1 clamps to 255; 3 >> 1 is 1.
        (I::UqshlVector, 0, &[0x80, 3], &[1, -1], &[0xFF, 1], QC),
        // (5 + 1) >> 1; (-5 + 1) >> 1; (-16 + 2^99) >> 100 is 0; 1 << 1; 64 << 2 keeps its low byte, 0.
        (
            I::SrshlVector,
            0,
            &[5, -5, -0x10, 1, 0x40],
            &[-1, -1, -100, 1, 2],
            &[3, -2, 0, 2, 0],
            0,
        ),
        // (127 + 1) >> 1 is 64, no clamp.
        (I::SqrshlVector, 0, &[0x7F], &[-1], &[0x40], 0),
        // A shift of -128: -16 >> 128 is -1; rounded, (5 + 2^127) >> 128 is 0.
        (I::SqshlVector, 0, &[-0x10, 5], &[-0x80, -0x80], &[-1, 0], 0),
        (I::SrshlVector, 0, &[5, -0x10], &[-0x80, -0x80], &[0, 0], 0),
        // Doublewords: 1 << 64 clamps to the greatest, -1 << 64 to the least.
        (
            I::SqshlVector,
            3,
            &[1, -1],
            &[0x40, 0x40],
            &[i64::MAX as i128, i64::MIN as i128],
            QC,
        ),
        // Doublewords: (2^63 - 1 + 2^62) >> 63 is 1; (-1 + 2^64) >> 65 is 0.
        (
            I::SrshlVector,
            3,
            &[i64::MAX as i128, -1],
            &[-63, -65],
            &[1, 0],
            0,
        ),
    ];
    for (instruction, size, n, m, expected, qc) in cases {
        let esize = 8 << size;
        let lanes = |values: &[i128]| to_lanes(values, esize);
        // The shift is the low byte of each element of the second source.
        let shifts = to_lanes(
            &m.iter().map(|shift| shift & 0xFF).collect::<Vec<_>>(),
            esize,
        );
        assert_eq!(
            run_saturating(
                instruction,
                &[(Q, 1), (ELEMENT_SIZE, size), (RM, 2)],
                [u128::MAX, lanes(n), shifts],
            ),
            (lanes(expected), qc),
            "{instruction:?} {n:?} {m:?}"
        );
    }
}

/// One element of an Advanced SIMD integer instruction of `simd`, by Arm's pseudocode, written from Arm's pages apart from
/// the model: the elements as integers (`SInt` or `UInt`), the result's low `esize` bits. A shift is the signed low byte
/// of the second element, left where it is not negative; SRSHL and URSHL add `1 << (-shift - 1)` first. The compares
/// with zero and ABS and NEG have no second register, so `second` is zero.
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SSHL--Signed-shift-left--register--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SRSHL--Signed-rounding-shift-left--register--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/PMUL--Polynomial-multiply-
fn arm_vector_element(mnemonic: &str, first: u128, second: u128, esize: u32, unary: bool) -> i128 {
    let signed = |value: u128| {
        if value >> (esize - 1) == 1 {
            value as i128 - (1_i128 << esize)
        } else {
            value as i128
        }
    };
    let (a, b) = (signed(first), signed(second));
    let (x, y) = (first as i128, second as i128);
    let ones = |holds: bool| if holds { -1 } else { 0 };
    let shift = i32::from((second & 0xFF) as u8 as i8);
    let shifted = |value: i128, rounding: bool| {
        if shift >= 0 {
            if shift >= 64 { 0 } else { value << shift }
        } else {
            let right = shift.unsigned_abs();
            if !rounding {
                value >> right.min(127)
            } else if right > 66 {
                0
            } else {
                (value + (1_i128 << (right - 1))) >> right
            }
        }
    };
    match mnemonic {
        "add" => x + y,
        "sub" => x - y,
        "mul" => x.wrapping_mul(y),
        "pmul" => (0..8)
            .filter(|bit| (second >> bit) & 1 == 1)
            .fold(0, |product, bit| product ^ (x << bit)),
        "and" => x & y,
        "bic" => x & !y,
        "orr" => x | y,
        "orn" => x | !y,
        "eor" => x ^ y,
        "cmeq" => ones(x == y),
        "cmgt" => ones(a > b),
        "cmhi" => ones(x > y),
        "cmge" => ones(a >= b),
        "cmhs" => ones(x >= y),
        "cmlt" => ones(a < 0),
        "cmle" => ones(a <= 0),
        "cmtst" => ones(x & y != 0),
        "abs" => a.abs(),
        "neg" => -a,
        "smax" => a.max(b),
        "umax" => x.max(y),
        "smin" => a.min(b),
        "umin" => x.min(y),
        "sabd" => (a - b).abs(),
        "uabd" => (x - y).abs(),
        "shadd" => (a + b) >> 1,
        "uhadd" => (x + y) >> 1,
        "shsub" => (a - b) >> 1,
        "uhsub" => (x - y) >> 1,
        "srhadd" => (a + b + 1) >> 1,
        "urhadd" => (x + y + 1) >> 1,
        "sshl" => shifted(a, false),
        "ushl" => shifted(x, false),
        "srshl" => shifted(a, true),
        "urshl" => shifted(x, true),
        _ => panic!("{mnemonic} {unary}"),
    }
}

/// The result of an Advanced SIMD instruction of `simd` by Arm's pseudocode: the pairwise forms over the concatenation
/// of the second operand above the first; UZP1 and UZP2 its even or odd elements; TRN1 and TRN2 the even or odd elements
/// of each operand, interleaved; ZIP1 and ZIP2 the lower or upper halves interleaved; the rest element by element.
/// Elements past `datasize` are zero.
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/ADDP--vector---Add-pairwise--vector--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/UZP1--Unzip-vectors--primary--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/TRN1--Transpose-vectors--primary--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/ZIP1--Zip-vectors--primary--
fn arm_vector(mnemonic: &str, n: u128, m: u128, esize: u32, datasize: u32, unary: bool) -> u128 {
    let count = datasize / esize;
    let lane = |vector: u128, index: u32| (vector >> (index * esize)) & ((1 << esize) - 1);
    let joined = |index: u32| {
        if index < count {
            lane(n, index)
        } else {
            lane(m, index - count)
        }
    };
    let pair = |operation: &str, index: u32| {
        arm_vector_element(
            operation,
            joined(2 * index),
            joined(2 * index + 1),
            esize,
            false,
        )
    };
    let second = if unary { 0 } else { m };
    (0..count).fold(0, |result, index| {
        let (half, odd) = (index / 2, index % 2 == 1);
        let value = match mnemonic {
            "addp" => pair("add", index),
            "smaxp" => pair("smax", index),
            "umaxp" => pair("umax", index),
            "sminp" => pair("smin", index),
            "uminp" => pair("umin", index),
            "uzp1" => joined(2 * index) as i128,
            "uzp2" => joined(2 * index + 1) as i128,
            "trn1" => lane(if odd { m } else { n }, 2 * half) as i128,
            "trn2" => lane(if odd { m } else { n }, 2 * half + 1) as i128,
            "zip1" => lane(if odd { m } else { n }, half) as i128,
            "zip2" => lane(if odd { m } else { n }, count / 2 + half) as i128,
            _ => arm_vector_element(mnemonic, lane(n, index), lane(second, index), esize, unary),
        };
        result | ((value as u128) & ((1 << esize) - 1)) << (index * esize)
    })
}

/// Every instruction of `simd`, at each Q and size its encoding leaves free and allows, gives Arm's result on vectors of
/// mixed lanes (zeros, ones, the signed ends, small values and shifts, and random ones), writing all of V0: zeros above a
/// 64-bit result. The scalar forms take one doubleword of the low 64 bits; the logical forms and PMUL take bytes.
#[test]
fn every_vector_instruction_gives_arms_result_at_each_size() {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut random = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut checked = 0;
    let mut runs = 0;
    for instruction in LISTED_INSTRUCTIONS {
        if crate::simd::to_vector_operation(instruction).is_none() {
            continue;
        }
        let record = instruction.to_record().expect("listed");
        let fixed = record.fixed_bits;
        let free = |field: Field| fixed.mask & field.to_mask() == 0;
        let scalar = fixed.value >> 28 & 1 == 1;
        let unary = !free(RM);
        let bitwise = ["and", "bic", "orr", "orn", "eor", "pmul"].contains(&record.mnemonic);
        for q in if free(Q) { 0..2 } else { 1..2 } {
            for size in if free(ELEMENT_SIZE) { 0..4 } else { 3..4 } {
                let mut fields = vec![(Q, q), (ELEMENT_SIZE, size), (RM, 2)];
                fields.retain(|(field, _)| free(*field));
                let word = encode(instruction, &fields);
                if record
                    .reserved
                    .iter()
                    .any(|reserved| word & reserved.mask == reserved.value)
                {
                    continue;
                }
                let esize = if bitwise {
                    8
                } else if scalar {
                    64
                } else {
                    8 << size
                };
                let datasize = if q == 1 && !scalar { 128 } else { 64 };
                for _ in 0..24 {
                    let mut vector = || {
                        (0..128 / esize).fold(0_u128, |vector, index| {
                            let wide = u128::from(random()) << 64 | u128::from(random());
                            let lane = match random() % 8 {
                                0 => 0,
                                1 => u128::MAX,
                                2 => 1 << (esize - 1),
                                3 => (1 << (esize - 1)) - 1,
                                4 => u128::from(random() % 5),
                                // A shift byte of -esize - 2 to esize + 2.
                                5 => {
                                    (u128::from(random()) % u128::from(2 * esize + 5))
                                        .wrapping_sub(u128::from(esize + 2))
                                        & 0xFF
                                }
                                _ => wide,
                            };
                            vector | (lane & (u128::MAX >> (128 - esize))) << (index * esize)
                        })
                    };
                    let (n, m, before) = (vector(), vector(), vector());
                    let expected = arm_vector(
                        record.mnemonic,
                        n & (u128::MAX >> (128 - datasize)),
                        m & (u128::MAX >> (128 - datasize)),
                        esize,
                        datasize,
                        unary,
                    );
                    assert_eq!(
                        run_saturating(instruction, &fields, [before, n, m]),
                        (expected, 0),
                        "{instruction:?} Q {q} size {size}: {n:#x} {m:#x}"
                    );
                    runs += 1;
                }
            }
        }
        checked += 1;
    }
    assert_eq!((checked, runs), (68, 7560));
}

/// An unsigned rounding right shift of a doubleword by 64 adds the rounding constant 2^63 before it shifts
/// (`round_const = 1 << (shift - 1)`, `(UInt(element) + round_const) >> shift`), so it gives 1 where the top bit is set
/// and 0 where it is clear: URSHL and UQRSHL by a shift byte of -64 (QC clear, 1 fits), URSHR #64 (immh:immb is
/// 128 - 64), and URSRA #64, which adds that to each doubleword of Vd (5 + 1, and 2^64 - 1 + 1 wraps to 0):
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/URSHL--Unsigned-rounding-shift-left--register--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/URSHR--Unsigned-rounding-shift-right--immediate--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/URSRA--Unsigned-rounding-shift-right-and-accumulate--immediate--
#[test]
fn an_unsigned_rounding_shift_of_a_doubleword_right_by_64_rounds_the_top_bit_in() {
    use Instruction as I;
    let doublewords = |values: [u64; 2]| u128::from(values[0]) | u128::from(values[1]) << 64;
    let (top_set, top_clear) = (u64::MAX, 0x7FFF_FFFF_FFFF_FFFF);
    let minus_64 = doublewords([0xC0, 0xC0]);
    for instruction in [I::UrshlVector, I::UqrshlVector] {
        assert_eq!(
            run_saturating(
                instruction,
                &[(Q, 1), (ELEMENT_SIZE, 3), (RM, 2)],
                [u128::MAX, doublewords([top_set, top_clear]), minus_64],
            ),
            (doublewords([1, 0]), 0),
            "{instruction:?}"
        );
    }
    let right_64 = (IMMH_IMMB_FIELD, 64);
    assert_eq!(
        run_saturating(
            I::UrshrVectorImmediate,
            &[(Q, 1), right_64],
            [u128::MAX, doublewords([top_clear, 1 << 63]), 0],
        ),
        (doublewords([0, 1]), 0)
    );
    assert_eq!(
        run_saturating(
            I::UrsraVectorImmediate,
            &[(Q, 1), right_64],
            [
                doublewords([5, u64::MAX]),
                doublewords([top_set, top_set]),
                0
            ],
        ),
        (doublewords([6, 0]), 0)
    );
}

/// XTN keeps the low half of each element in the lower half of the destination, clearing the upper; XTN2 writes the
/// upper half and keeps the lower (`Vpart`). SADDW adds the sign-extended lower (SADDW2: upper) elements of the second
/// source to the wide elements of the first:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/XTN--XTN2--Extract-narrow-
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SADDW--SADDW2--Signed-add-wide-
#[test]
fn narrowing_writes_one_half_and_widening_reads_one_half() {
    let n = to_lanes(&[0x1111_1111_2222_2222, 0x3333_3333_4444_4444], 64);
    let d = 0xAAAA_AAAA_AAAA_AAAA_BBBB_BBBB_BBBB_BBBB;
    let narrowed = 0x4444_4444_2222_2222;
    for (q, expected) in [(0, narrowed), (1, (narrowed << 64) | 0xBBBB_BBBB_BBBB_BBBB)] {
        assert_eq!(
            run_saturating(Instruction::Xtn, &[(Q, q), (ELEMENT_SIZE, 2)], [d, n, 0]),
            (expected, 0),
            "Q={q}"
        );
    }
    let wide = to_lanes(&[10, -1], 64);
    let m = to_lanes(&[-2, 3, -1, 7], 32);
    for (q, expected) in [(0, [8, 2]), (1, [9, 6])] {
        assert_eq!(
            run_saturating(
                Instruction::Saddw,
                &[(Q, q), (ELEMENT_SIZE, 2), (RM, 2)],
                [u128::MAX, wide, m]
            ),
            (to_lanes(&expected, 64), 0),
            "Q={q}"
        );
    }
}

/// imm5<20:16> and imm4<14:11> of the copy and extract encodings.
const IMM5_FIELD: Field = Field::new(16, 5);
const IMM4_FIELD: Field = Field::new(11, 4);

/// The bytes of a vector register, the first the lowest.
fn to_bytes(values: [u8; 16]) -> u128 {
    u128::from_le_bytes(values)
}

/// Runs the instruction with the fields (Rd 0 and Rn 1 unless they say otherwise) on the vector registers given, X0
/// all ones; gives V0 and X0 after.
fn run_on(
    instruction: Instruction<Infallible>,
    fields: &[(Field, u32)],
    registers: &[(usize, u128)],
) -> (u128, u64) {
    let mut all = vec![(RD, 0), (RN, 1)];
    all.extend_from_slice(fields);
    let word = all
        .iter()
        .fold(instruction.to_fixed_bits().value, |word, (field, value)| {
            (word & !field.to_bits(u32::MAX)) | field.to_bits(*value)
        });
    let mut before = to_state(word, READ_WRITE, READ_WRITE);
    before.processor.general_purpose_registers[0] = u64::MAX;
    for (number, value) in registers {
        before.processor.vector_registers[*number] = *value;
    }
    let processor = before.processor.clone();
    let (after, _) = run(to_documented(instruction), before);
    assert_completed(&processor, &after);
    (
        after.vector_registers[0],
        after.general_purpose_registers[0],
    )
}

/// TBL looks each byte of Vm up in the table of one to four registers from Vn (V31 followed by V0), zero past it; TBX
/// keeps the destination's byte there instead. Q clear looks up eight bytes and clears the upper half:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/TBL--Table-vector-lookup-
#[test]
fn a_table_lookup_reads_each_index_from_its_register() {
    use Instruction as I;
    let first = to_bytes(core::array::from_fn(|byte| 0x20 + byte as u8));
    let second = to_bytes(core::array::from_fn(|byte| 0x30 + byte as u8));
    let indices = to_bytes([0, 15, 16, 31, 32, 255, 5, 17, 0, 0, 0, 0, 0, 0, 0, 0]);
    let mut looked_up = [0x20; 16];
    looked_up[..8].copy_from_slice(&[0x20, 0x2F, 0x30, 0x3F, 0, 0, 0x25, 0x31]);
    let mut one = [0x20; 16];
    one[..8].copy_from_slice(&[0x20, 0x2F, 0xAA, 0xAA, 0xAA, 0xAA, 0x25, 0xAA]);
    let cases: [(I<Infallible>, &[(Field, u32)], &[(usize, u128)], u128); 5] = [
        (
            I::TblVectorTwo,
            &[(Q, 1), (RM, 3)],
            &[(0, u128::MAX), (1, first), (2, second), (3, indices)],
            to_bytes(looked_up),
        ),
        // Eight bytes: the upper half cleared.
        (
            I::TblVectorTwo,
            &[(Q, 0), (RM, 3)],
            &[(0, u128::MAX), (1, first), (2, second), (3, indices)],
            to_bytes(looked_up) & u128::from(u64::MAX),
        ),
        // V31 and then V0: index 16 is V0's byte 0, read before V0 is written.
        (
            I::TblVectorTwo,
            &[(Q, 1), (RN, 31), (RM, 3)],
            &[(0, second), (31, first), (3, indices)],
            to_bytes(looked_up),
        ),
        (
            I::TbxVectorOne,
            &[(Q, 1), (RM, 3)],
            &[(0, to_bytes([0xAA; 16])), (1, first), (3, indices)],
            to_bytes(one),
        ),
        (
            I::TblVectorOne,
            &[(Q, 1), (RM, 3)],
            &[(0, u128::MAX), (1, first), (3, indices)],
            to_bytes(one)
                & !to_bytes([
                    0, 0, 0xFF, 0xFF, 0xFF, 0xFF, 0, 0xFF, 0, 0, 0, 0, 0, 0, 0, 0,
                ]),
        ),
    ];
    for (instruction, fields, registers, expected) in cases {
        assert_eq!(
            run_on(instruction, fields, registers).0,
            expected,
            "{instruction:?} {fields:?}"
        );
    }
}

/// EXT takes the bytes of Vm:Vn from byte imm4 on; with Q clear only the lower halves, and the upper half cleared:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/EXT--Extract-vector-from-pair-of-vectors-
#[test]
fn extract_takes_the_bytes_of_the_pair_from_the_position() {
    let low = to_bytes(core::array::from_fn(|byte| byte as u8));
    let high = to_bytes(core::array::from_fn(|byte| 0x10 + byte as u8));
    let registers = [(0, u128::MAX), (1, low), (2, high)];
    for (q, position, expected) in [
        (1, 3, core::array::from_fn(|byte| byte as u8 + 3)),
        (1, 0, core::array::from_fn(|byte| byte as u8)),
        (1, 15, core::array::from_fn(|byte| byte as u8 + 15)),
        (
            0,
            3,
            [3, 4, 5, 6, 7, 0x10, 0x11, 0x12, 0, 0, 0, 0, 0, 0, 0, 0],
        ),
    ] {
        assert_eq!(
            run_on(
                Instruction::ExtVector,
                &[(Q, q), (RM, 2), (IMM4_FIELD, position)],
                &registers
            )
            .0,
            to_bytes(expected),
            "Q={q} {position}"
        );
    }
}

/// DUP (element) copies element imm5 of Vn to every lane, INS (element) element imm4 of Vn to element imm5 of Vd; imm5's
/// lowest set bit names the size and the bits above it the index, imm4 the source's byte offset:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/DUP--element---Duplicate-vector-element-to-vector-or-scalar-
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/INS--element---Insert-vector-element-from-another-vector-element-
#[test]
fn copies_of_an_element_take_the_element_imm5_names() {
    let source = to_lanes(&[0x10, 0x11, 0x12, 0x13], 32);
    let bytes = to_bytes(core::array::from_fn(|byte| 0x40 + byte as u8));
    let doubles = to_lanes(&[0x1111, 0x2222], 64);
    let destination = to_lanes(&[0xA0, 0xA1, 0xA2, 0xA3], 32);
    let cases: [(Instruction<Infallible>, u32, u32, u32, u128, u128, u128); 7] = [
        // DUP: word 2 to four lanes, byte 5 to eight (upper half cleared), doubleword 1 to two.
        (
            Instruction::DupVectorElement,
            1,
            2 << 3 | 0b100,
            0,
            u128::MAX,
            source,
            to_lanes(&[0x12; 4], 32),
        ),
        (
            Instruction::DupVectorElement,
            0,
            5 << 1 | 1,
            0,
            u128::MAX,
            bytes,
            to_lanes(&[0x45; 8], 8),
        ),
        (
            Instruction::DupVectorElement,
            1,
            1 << 4 | 0b1000,
            0,
            u128::MAX,
            doubles,
            to_lanes(&[0x2222; 2], 64),
        ),
        // INS: word 3 into word 1; byte 0 into byte 15; doubleword 1 into doubleword 0; halfword 6 into halfword 2.
        (
            Instruction::InsVector,
            1,
            1 << 3 | 0b100,
            3 << 2,
            destination,
            source,
            to_lanes(&[0xA0, 0x13, 0xA2, 0xA3], 32),
        ),
        (
            Instruction::InsVector,
            1,
            15 << 1 | 1,
            0,
            destination,
            bytes,
            destination & !(0xFF << 120) | 0x40 << 120,
        ),
        (
            Instruction::InsVector,
            1,
            0b1000,
            1 << 3,
            destination,
            doubles,
            destination & !u128::from(u64::MAX) | 0x2222,
        ),
        (
            Instruction::InsVector,
            1,
            2 << 2 | 0b10,
            6 << 1,
            destination,
            bytes,
            destination & !(0xFFFF << 32) | 0x4D4C << 32,
        ),
    ];
    for (instruction, q, imm5, imm4, d, n, expected) in cases {
        assert_eq!(
            run_on(
                instruction,
                &[(Q, q), (IMM5_FIELD, imm5), (IMM4_FIELD, imm4)],
                &[(0, d), (1, n)]
            )
            .0,
            expected,
            "{instruction:?} {imm5:#b} {imm4:#b}"
        );
    }
}

/// SMOV sign-extends element imm5 of Vn into Wd or Xd; UMOV zero-extends it. A W destination clears the upper half of
/// X:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SMOV--Signed-move-vector-element-to-general-purpose-register-
#[test]
fn moves_to_a_general_register_extend_the_element() {
    let n = to_lanes(&[0x7F, 0x80_0001, 0x8000_0000, 0x1234_5678], 32) | 0x80 << 24;
    let cases: [(Instruction<Infallible>, u32, u64); 7] = [
        // Byte 3 is 0x80, halfword 1 0x8000, halfword 3 0x0080 and word 2 0x8000_0000.
        (Instruction::SmovScalar32, 3 << 1 | 1, 0xFFFF_FF80),
        (Instruction::SmovScalar32, 1 << 2 | 0b10, 0xFFFF_8000),
        (Instruction::SmovScalar32, 3 << 2 | 0b10, 0x80),
        (Instruction::SmovScalar64, 3 << 1 | 1, 0xFFFF_FFFF_FFFF_FF80),
        (
            Instruction::SmovScalar64,
            2 << 3 | 0b100,
            0xFFFF_FFFF_8000_0000,
        ),
        (Instruction::UmovScalar32, 3 << 1 | 1, 0x80),
        (Instruction::UmovScalar32, 2 << 3 | 0b100, 0x8000_0000),
    ];
    for (instruction, imm5, expected) in cases {
        assert_eq!(
            run_on(instruction, &[(IMM5_FIELD, imm5)], &[(1, n)]).1,
            expected,
            "{instruction:?} {imm5:#b}"
        );
    }
}

/// SDOT, UDOT and USDOT add to each word of Vd the four products of the bytes of the same word of Vn and of Vm, the
/// bytes signed or not as the instruction says (USDOT: Vn unsigned, Vm signed); the sum wraps at 32 bits:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SDOT--vector---Dot-product-signed-arithmetic--vector--
#[test]
fn dot_products_add_four_byte_products_to_each_word() {
    // Word 0: bytes 1, -2, 3, -4 and 5, 6, -7, 8; word 1: bytes 2 and 3 four times each, onto -1.
    let n = to_lanes(&[1, -2, 3, -4, 2, 2, 2, 2], 8);
    let m = to_lanes(&[5, 6, -7, 8, 3, 3, 3, 3], 8);
    let d = to_lanes(&[100, -1, 7, 9], 32);
    for (instruction, first) in [
        // 5 - 12 - 21 - 32 = -60.
        (Instruction::SdotVector, -60),
        // 5 + 254 * 6 + 3 * 249 + 252 * 8 = 4292.
        (Instruction::UdotVector, 4292),
        // 5 + 254 * 6 - 21 + 252 * 8 = 3524.
        (Instruction::UsdotVector, 3524),
    ] {
        assert_eq!(
            run_on(instruction, &[(Q, 1), (RM, 2)], &[(0, d), (1, n), (2, m)]).0,
            to_lanes(&[100 + first, 23, 7, 9], 32),
            "{instruction:?}"
        );
    }
    assert_eq!(
        run_on(
            Instruction::SdotVector,
            &[(Q, 0), (RM, 2)],
            &[(0, d), (1, n), (2, m)]
        )
        .0,
        to_lanes(&[40, 23], 32),
    );
}

/// SMMLA, UMMLA and USMMLA add to the 2x2 words of Vd the product of the 2x8 bytes of Vn by the transposed 2x8 bytes
/// of Vm: element (row, column) gains the sum over k of Vn[8 row + k] * Vm[8 column + k]:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SMMLA--vector---Signed-8-bit-integer-matrix-multiply-accumulate--vector--
#[test]
fn matrix_multiplies_add_row_by_column_products() {
    let n = to_lanes(&[1, 2, 3, 4, 5, 6, 7, 8, -1, -1, -1, -1, -1, -1, -1, -1], 8);
    let m = to_lanes(&[1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, -1], 8);
    let d = to_lanes(&[10, 20, 30, 40], 32);
    for (instruction, expected) in [
        (Instruction::SmmlaVector, [46, 12, 22, 41]),
        (Instruction::UmmlaVector, [46, 2060, 2070, 65065]),
        (Instruction::UsmmlaVector, [46, 12, 2070, -215]),
    ] {
        assert_eq!(
            run_on(instruction, &[(RM, 2)], &[(0, d), (1, n), (2, m)]).0,
            to_lanes(&expected, 32),
            "{instruction:?}"
        );
    }
}

/// Every word an Advanced SIMD variant decodes, over each value of every bit above Rn, runs to completion unless the
/// list reserves it: an allocated encoding executes. A word another variant also holds is left to that one, unless the
/// other's fixed bits are some of this one's (an outer encoding, over which this inner one takes precedence). DUP
/// (general) with imm5 x0000 has no element
/// size (`LowestSetBit(imm5) > 3`) and is UNDEFINED, which the list does not hold:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/DUP--general---Duplicate-general-purpose-register-to-vector-
#[test]
fn every_unreserved_word_of_an_advanced_simd_variant_completes() {
    let records: Vec<_> = LISTED_INSTRUCTIONS
        .iter()
        .filter_map(|instruction| Some((*instruction, instruction.to_record()?.fixed_bits)))
        .collect();
    let mut words = 0;
    for instruction in LISTED_INSTRUCTIONS {
        if crate::advanced_simd::to_advanced_simd_operation(instruction).is_none() {
            continue;
        }
        let (Some(documented), Some(record)) = (
            DocumentedInstruction::new(instruction),
            instruction.to_record(),
        ) else {
            continue;
        };
        let fixed = record.fixed_bits;
        let free = !fixed.mask & !(RN.to_mask() | RD.to_mask());
        let others: Vec<_> = records
            .iter()
            .filter(|(other, bits)| {
                let outer = bits.mask & fixed.mask == bits.mask && bits.mask != fixed.mask;
                *other != instruction
                    && !outer
                    && bits.value & fixed.mask == fixed.value & bits.mask
            })
            .collect();
        let mut part = 0_u32;
        loop {
            let word = fixed.value | part;
            let reserved = record
                .reserved
                .iter()
                .any(|pattern| pattern.is_matching(word));
            let taken = others.iter().any(|(_, bits)| bits.is_matching(word));
            if !reserved && !taken {
                words += 1;
                let mut processor = ZERO_PROCESSOR;
                let outcome = documented.simulate(&mut processor, word);
                let no_element = instruction == Instruction::DupVectorGeneral32
                    && IMM5_FIELD.read(word) & 0b1111 == 0;
                if no_element {
                    assert_eq!(
                        outcome,
                        Err(Exception::UndefinedInstruction),
                        "{instruction:?} {word:#010x}"
                    );
                } else {
                    assert!(outcome.is_ok(), "{instruction:?} {word:#010x} {outcome:?}");
                }
            }
            if part == free {
                break;
            }
            part = part.wrapping_sub(free) & free;
        }
    }
    // MEASURED on the list of 2026-09.
    assert_eq!(words, 41718);
}

/// One case of an integer instruction on V0 (destination), V1 and V2: Q, size, the three vectors, V0 after and QC.
type IntegerCase = (Instruction<Infallible>, u32, u32, [u128; 3], u128, u64);

fn assert_integer_cases(cases: &[IntegerCase]) {
    for (instruction, q, size, vectors, expected, qc) in cases {
        assert_eq!(
            run_saturating(
                *instruction,
                &[(Q, *q), (ELEMENT_SIZE, *size), (RM, 2)],
                *vectors
            ),
            (*expected, *qc),
            "{instruction:?} Q={q} size={size}"
        );
    }
}

/// The three-same integer forms, worked out from Arm's pseudocode for each: BSL, BIT and BIF select bits by Vd, by Vm,
/// and by Vm clear; SABA and UABA add |Vn - Vm| to Vd; MLA and MLS add and subtract the product, all wrapping to the
/// element; SQDMULH takes the high half of twice the product, SQRDMULH rounded first, saturated; SQRDMLAH and
/// SQRDMLSH add or subtract twice the product to Vd shifted up, round, take the high half and saturate:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/BSL--Bitwise-select-
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SQRDMLAH--vector---Signed-saturating-rounding-doubling-multiply-accumulate-returning-high-half--vector--
#[test]
fn three_same_integer_forms_give_what_arm_gives() {
    use Instruction as I;
    let repeat = |byte: u8| u128::from_le_bytes([byte; 16]);
    let (d, n, m) = (repeat(0xCC), repeat(0xAA), repeat(0xF0));
    let halves = |values: &[i128]| to_lanes(values, 16);
    let bytes = |values: &[i128]| to_lanes(values, 8);
    assert_integer_cases(&[
        // Vd 0xCC, Vn 0xAA, Vm 0xF0: BSL (0xCC & 0xAA) | (0x33 & 0xF0) = 0xB8, with Q clear the upper half cleared;
        // BIT (0xCC & 0x0F) | (0xAA & 0xF0) = 0xAC; BIF (0xCC & 0xF0) | (0xAA & 0x0F) = 0xCA.
        (I::BslVector, 1, 0, [d, n, m], repeat(0xB8), 0),
        (
            I::BslVector,
            0,
            0,
            [d, n, m],
            repeat(0xB8) & u128::from(u64::MAX),
            0,
        ),
        (I::Bit, 1, 0, [d, n, m], repeat(0xAC), 0),
        (I::Bif, 1, 0, [d, n, m], repeat(0xCA), 0),
        // |-128 - 127| = 255 onto 1 wraps to 0; |5 - 10| onto 2. Unsigned: |128 - 127| onto 1.
        (
            I::SabaVector,
            1,
            0,
            [bytes(&[1, 2]), bytes(&[-0x80, 5]), bytes(&[0x7F, 10])],
            bytes(&[0, 7]),
            0,
        ),
        (
            I::UabaVector,
            1,
            0,
            [bytes(&[1, 2]), bytes(&[0x80, 5]), bytes(&[0x7F, 10])],
            bytes(&[2, 7]),
            0,
        ),
        // 0x100 * 0x100 wraps to 0; 3 * -2 = -6: MLA 5 and 4, MLS 5 and 16.
        (
            I::MlaVector,
            1,
            1,
            [halves(&[5, 10]), halves(&[0x100, 3]), halves(&[0x100, -2])],
            halves(&[5, 4]),
            0,
        ),
        (
            I::MlsVector,
            1,
            1,
            [halves(&[5, 10]), halves(&[0x100, 3]), halves(&[0x100, -2])],
            halves(&[5, 16]),
            0,
        ),
        // 2 * -32768 * -32768 >> 16 = 32768 saturates; 2 * 16384 * 3 >> 16 = 1 (rounded 2); 2 * -1 * 1 >> 16 = -1
        // (rounded 0).
        (
            I::SqdmulhVector,
            1,
            1,
            [0, halves(&[-0x8000, 0x4000, -1]), halves(&[-0x8000, 3, 1])],
            halves(&[0x7FFF, 1, -1]),
            QC,
        ),
        (
            I::SqrdmulhVector,
            1,
            1,
            [0, halves(&[-0x8000, 0x4000, -1]), halves(&[-0x8000, 3, 1])],
            halves(&[0x7FFF, 2, 0]),
            QC,
        ),
        // (32767 << 16) + 2^29 + 2^15 >> 16 saturates, (100 << 16) + 2^16 + 2^15 >> 16 = 101; subtracting, 24575 and
        // 99.
        (
            I::SqrdmlahVector,
            1,
            1,
            [
                halves(&[0x7FFF, 100]),
                halves(&[0x4000, 0x4000]),
                halves(&[0x4000, 2]),
            ],
            halves(&[0x7FFF, 101]),
            QC,
        ),
        (
            I::SqrdmlshVector,
            1,
            1,
            [
                halves(&[0x7FFF, 100]),
                halves(&[0x4000, 0x4000]),
                halves(&[0x4000, 2]),
            ],
            halves(&[0x5FFF, 99]),
            0,
        ),
    ]);
}

/// The three-different forms, worked out from Arm's pseudocode for each: the long forms widen the lower (Q set: upper)
/// halves, signed or not, and add, subtract, take the absolute difference or multiply, the accumulating ones onto Vd;
/// SQDMULL doubles the product and saturates it, then SQDMLAL and SQDMLSL saturate the sum; the narrow forms keep the
/// high half of each sum or difference, rounded for RADDHN and RSUBHN, writing the lower half (Q set: the upper,
/// keeping the lower); PMULL multiplies carry-less:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SADDL--SADDL2--Signed-add-long-
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/ADDHN--ADDHN2--Add-returning-high-narrow-
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/PMULL--PMULL2--Polynomial-multiply-long-
#[test]
fn three_different_integer_forms_give_what_arm_gives() {
    use Instruction as I;
    let lanes = to_lanes;
    let (n8, m8) = (lanes(&[-0x80, 5], 8), lanes(&[-1, 3], 8));
    let upper = |values: &[i128], esize: u32| lanes(values, esize) << 64;
    let wide = lanes(&[10, -1], 64);
    let narrow_n = lanes(&[0x1234, 0xFF, 0xFF80, 0x1280], 16);
    let narrow_m = lanes(&[0x0101, 1, 0x80, 0], 16);
    let kept = 0xBBBB_BBBB_BBBB_BBBB;
    assert_integer_cases(&[
        // -128 + -1, 5 + 3; unsigned 128 + 255; differences -127 and 2, unsigned 128 - 255 wrapping.
        (I::Saddl, 0, 0, [0, n8, m8], lanes(&[-129, 8], 16), 0),
        (I::Uaddl, 0, 0, [0, n8, m8], lanes(&[383, 8], 16), 0),
        (I::Ssubl, 0, 0, [0, n8, m8], lanes(&[-127, 2], 16), 0),
        (I::Usubl, 0, 0, [0, n8, m8], lanes(&[-127, 2], 16), 0),
        // The upper halves: 7 + 1.
        (
            I::Saddl,
            1,
            0,
            [0, upper(&[7], 8), upper(&[1], 8)],
            lanes(&[8], 16),
            0,
        ),
        // Wide: 10 - -2, -1 - 3; unsigned 10 - 0xFFFF_FFFE.
        (
            I::Ssubw,
            0,
            2,
            [0, wide, lanes(&[-2, 3], 32)],
            lanes(&[12, -4], 64),
            0,
        ),
        (
            I::Usubw,
            0,
            2,
            [0, wide, lanes(&[-2, 3], 32)],
            lanes(&[10 - 0xFFFF_FFFE, -4], 64),
            0,
        ),
        // |-128 - 127| = 255, |5 - 10| = 5; unsigned 1 and 5; accumulated onto 1 and 2.
        (
            I::Sabdl,
            0,
            0,
            [0, lanes(&[-0x80, 5], 8), lanes(&[0x7F, 10], 8)],
            lanes(&[255, 5], 16),
            0,
        ),
        (
            I::Uabdl,
            0,
            0,
            [0, lanes(&[-0x80, 5], 8), lanes(&[0x7F, 10], 8)],
            lanes(&[1, 5], 16),
            0,
        ),
        (
            I::SabalVector,
            0,
            0,
            [
                lanes(&[1, 2], 16),
                lanes(&[-0x80, 5], 8),
                lanes(&[0x7F, 10], 8),
            ],
            lanes(&[256, 7], 16),
            0,
        ),
        (
            I::UabalVector,
            0,
            0,
            [
                lanes(&[1, 2], 16),
                lanes(&[-0x80, 5], 8),
                lanes(&[0x7F, 10], 8),
            ],
            lanes(&[2, 7], 16),
            0,
        ),
        // -2 * 3 and 300 * 300; unsigned 0xFFFE * 3; onto 10 and 20.
        (
            I::SmullVector,
            0,
            1,
            [0, lanes(&[-2, 300], 16), lanes(&[3, 300], 16)],
            lanes(&[-6, 90000], 32),
            0,
        ),
        (
            I::UmullVector,
            0,
            1,
            [0, lanes(&[-2, 300], 16), lanes(&[3, 300], 16)],
            lanes(&[196_602, 90000], 32),
            0,
        ),
        (
            I::SmlalVector,
            0,
            1,
            [
                lanes(&[10, 20], 32),
                lanes(&[-2, 300], 16),
                lanes(&[3, 300], 16),
            ],
            lanes(&[4, 90020], 32),
            0,
        ),
        (
            I::SmlslVector,
            0,
            1,
            [
                lanes(&[10, 20], 32),
                lanes(&[-2, 300], 16),
                lanes(&[3, 300], 16),
            ],
            lanes(&[16, -89980], 32),
            0,
        ),
        (
            I::UmlalVector,
            0,
            1,
            [
                lanes(&[10, 20], 32),
                lanes(&[-2, 300], 16),
                lanes(&[3, 300], 16),
            ],
            lanes(&[196_612, 90020], 32),
            0,
        ),
        (
            I::UmlslVector,
            0,
            1,
            [
                lanes(&[10, 20], 32),
                lanes(&[-2, 300], 16),
                lanes(&[3, 300], 16),
            ],
            lanes(&[10 - 196_602, -89980], 32),
            0,
        ),
        // 2 * -32768 * -32768 = 2^31 saturates, 2 * 3 * 4 = 24; onto 0 and 0x7FFF_FFF0 the second saturates too; from
        // 0 and -10.
        (
            I::SqdmullVector,
            0,
            1,
            [0, lanes(&[-0x8000, 3], 16), lanes(&[-0x8000, 4], 16)],
            lanes(&[0x7FFF_FFFF, 24], 32),
            QC,
        ),
        (
            I::SqdmlalVector,
            0,
            1,
            [
                lanes(&[0, 0x7FFF_FFF0], 32),
                lanes(&[-0x8000, 3], 16),
                lanes(&[-0x8000, 4], 16),
            ],
            lanes(&[0x7FFF_FFFF, 0x7FFF_FFFF], 32),
            QC,
        ),
        (
            I::SqdmlslVector,
            0,
            1,
            [
                lanes(&[0, -10], 32),
                lanes(&[-0x8000, 3], 16),
                lanes(&[-0x8000, 4], 16),
            ],
            lanes(&[-0x7FFF_FFFF, -34], 32),
            QC,
        ),
        // Sums 0x1335, 0x0100, 0x1_0000 and 0x1280; rounded 0x13B5, 0x0180, 0x1_0080 and 0x1300. Differences 0x1133,
        // 0x00FE, 0xFF00 and 0x1280; rounded 0x11B3, 0x017E, 0xFF80 and 0x1300.
        (
            I::Addhn,
            0,
            0,
            [u128::MAX, narrow_n, narrow_m],
            lanes(&[0x13, 1, 0, 0x12], 8),
            0,
        ),
        (
            I::Raddhn,
            0,
            0,
            [u128::MAX, narrow_n, narrow_m],
            lanes(&[0x13, 1, 0, 0x13], 8),
            0,
        ),
        (
            I::Subhn,
            0,
            0,
            [u128::MAX, narrow_n, narrow_m],
            lanes(&[0x11, 0, 0xFF, 0x12], 8),
            0,
        ),
        (
            I::Rsubhn,
            0,
            0,
            [u128::MAX, narrow_n, narrow_m],
            lanes(&[0x11, 1, 0xFF, 0x13], 8),
            0,
        ),
        (
            I::Addhn,
            1,
            0,
            [kept, narrow_n, narrow_m],
            upper(&[0x13, 1, 0, 0x12], 8) | kept,
            0,
        ),
        // Carry-less: 3 * 3 = 5, 0xFF * 2 = 0x1FE, 0x80 * 0x80 = 0x4000; the upper halves with Q set.
        (
            I::PmullAsimddiffL,
            1,
            0,
            [0, upper(&[3, 0xFF, 0x80], 8), upper(&[3, 2, 0x80], 8)],
            lanes(&[5, 0x1FE, 0x4000], 16),
            0,
        ),
        // (x^63 + 1)(x^63 + x + 1) = x^126 + x^64 + x + 1.
        (
            I::PmullAsimddiffL,
            0,
            3,
            [0, 0x8000_0000_0000_0001, 0x8000_0000_0000_0003],
            0x4000_0000_0000_0001_0000_0000_0000_0003,
            0,
        ),
    ]);
}

/// As [`assert_integer_cases`], for the forms of one source, which name no Vm (bits 20:16 are fixed).
fn assert_one_source_cases(cases: &[IntegerCase]) {
    for (instruction, q, size, vectors, expected, qc) in cases {
        assert_eq!(
            run_saturating(*instruction, &[(Q, *q), (ELEMENT_SIZE, *size)], *vectors),
            (*expected, *qc),
            "{instruction:?} Q={q} size={size}"
        );
    }
}

/// The two-register miscellaneous integer forms, worked out from Arm's pseudocode for each: REV16, REV32 and REV64
/// reverse the elements in each container; SADDLP and UADDLP add adjacent pairs to twice the size, SADALP and UADALP
/// onto Vd; SUQADD adds the unsigned source to the signed destination, USQADD the signed to the unsigned, saturating;
/// CLS counts the bits below the sign equal to it, CLZ the leading zeros, CNT the set bits of each byte; NOT and RBIT
/// invert and reverse each byte; SQABS and SQNEG saturate; SQXTN, UQXTN and SQXTUN narrow with saturation to the
/// lower half (Q set: the upper, keeping the lower); SHLL shifts each element left by its size to twice the size;
/// URECPE and URSQRTE give all ones below a half (a quarter) and else the 9-bit estimate of the top bits:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/CLS--vector---Count-leading-sign-bits--vector--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/URSQRTE--Unsigned-reciprocal-square-root-estimate-
#[test]
fn two_register_miscellaneous_integer_forms_give_what_arm_gives() {
    use Instruction as I;
    let lanes = to_lanes;
    let counting = to_bytes(core::array::from_fn(|byte| byte as u8));
    let reversed = |container: usize| {
        to_bytes(core::array::from_fn(|byte| {
            (byte - byte % container + container - 1 - byte % container) as u8
        }))
    };
    let words = lanes(&[0x10, 0x11, 0x12, 0x13], 32);
    let mut cls = [7; 16];
    cls[..6].copy_from_slice(&[7, 7, 6, 0, 1, 1]);
    let mut clz = [8; 16];
    clz[..4].copy_from_slice(&[8, 7, 0, 2]);
    let pattern = 0x0123_4567_89AB_CDEF_FEDC_BA98_7654_3210;
    let narrow = lanes(&[300, -300, 5, -5], 16);
    let kept = 0xBBBB_BBBB_BBBB_BBBB;
    assert_one_source_cases(&[
        (
            I::Rev64VectorRegister,
            1,
            0,
            [0, counting, 0],
            reversed(8),
            0,
        ),
        (
            I::Rev64VectorRegister,
            0,
            0,
            [0, counting, 0],
            reversed(8) & u128::from(u64::MAX),
            0,
        ),
        (
            I::Rev64VectorRegister,
            1,
            2,
            [0, words, 0],
            lanes(&[0x11, 0x10, 0x13, 0x12], 32),
            0,
        ),
        (
            I::Rev32Vector,
            1,
            1,
            [0, counting, 0],
            to_bytes([2, 3, 0, 1, 6, 7, 4, 5, 10, 11, 8, 9, 14, 15, 12, 13]),
            0,
        ),
        (I::Rev16Vector, 1, 0, [0, counting, 0], reversed(2), 0),
        // -1 + -2 and 100 + 100; unsigned 255 + 254; onto 10 and -5.
        (
            I::Saddlp,
            1,
            0,
            [0, lanes(&[-1, -2, 100, 100], 8), 0],
            lanes(&[-3, 200], 16),
            0,
        ),
        (
            I::Uaddlp,
            1,
            0,
            [0, lanes(&[-1, -2, 100, 100], 8), 0],
            lanes(&[509, 200], 16),
            0,
        ),
        (
            I::SadalpVector,
            1,
            0,
            [lanes(&[10, -5], 16), lanes(&[-1, -2, 100, 100], 8), 0],
            lanes(&[7, 195], 16),
            0,
        ),
        (
            I::UadalpVector,
            1,
            0,
            [lanes(&[10, -5], 16), lanes(&[-1, -2, 100, 100], 8), 0],
            lanes(&[519, 195], 16),
            0,
        ),
        // 100 + 100 and -100 + 255 saturate to 127, 1 + 2; unsigned 200 + 100 to 255, 5 - 10 to 0.
        (
            I::SuqaddVector,
            1,
            0,
            [lanes(&[100, -100, 1], 8), lanes(&[100, 0xFF, 2], 8), 0],
            lanes(&[127, 127, 3], 8),
            QC,
        ),
        (
            I::UsqaddVector,
            1,
            0,
            [lanes(&[200, 5, 1], 8), lanes(&[100, -10, 2], 8), 0],
            lanes(&[255, 0, 3], 8),
            QC,
        ),
        (
            I::ClsVector,
            1,
            0,
            [0, lanes(&[0, 0xFF, 1, 0x80, 0x3F, 0xC0], 8), 0],
            to_bytes(cls),
            0,
        ),
        (
            I::ClzVector,
            1,
            0,
            [0, lanes(&[0, 1, 0x80, 0x3F], 8), 0],
            to_bytes(clz),
            0,
        ),
        (
            I::ClzVector,
            1,
            1,
            [0, lanes(&[1, 0, 0x8000, 0xFF], 16), 0],
            lanes(&[15, 16, 0, 8, 16, 16, 16, 16], 16),
            0,
        ),
        (
            I::CntVector,
            1,
            0,
            [0, lanes(&[0xFF, 1, 0, 0xA5], 8), 0],
            lanes(&[8, 1, 0, 4], 8),
            0,
        ),
        (I::NotVector, 1, 0, [0, pattern, 0], !pattern, 0),
        (
            I::NotVector,
            0,
            0,
            [0, pattern, 0],
            !pattern & u128::from(u64::MAX),
            0,
        ),
        (
            I::RbitVector,
            1,
            0,
            [0, lanes(&[1, 0xA0, 0x12], 8), 0],
            lanes(&[0x80, 0x05, 0x48], 8),
            0,
        ),
        (
            I::SqabsVector,
            1,
            0,
            [0, lanes(&[-0x80, -5, 7], 8), 0],
            lanes(&[0x7F, 5, 7], 8),
            QC,
        ),
        (
            I::SqabsVector,
            1,
            0,
            [0, lanes(&[-5], 8), 0],
            lanes(&[5], 8),
            0,
        ),
        (
            I::SqnegVector,
            1,
            0,
            [0, lanes(&[-0x80, 5, -7], 8), 0],
            lanes(&[0x7F, -5, 7], 8),
            QC,
        ),
        // 300 and -300 saturate; unsigned 0xFED4 and 0xFFFB saturate to 255; to unsigned -300 and -5 give 0.
        (
            I::SqxtnVector,
            0,
            0,
            [u128::MAX, narrow, 0],
            lanes(&[0x7F, -0x80, 5, -5], 8),
            QC,
        ),
        (
            I::UqxtnVector,
            0,
            0,
            [u128::MAX, narrow, 0],
            lanes(&[0xFF, 0xFF, 5, 0xFF], 8),
            QC,
        ),
        (
            I::SqxtunVector,
            0,
            0,
            [u128::MAX, narrow, 0],
            lanes(&[0xFF, 0, 5, 0], 8),
            QC,
        ),
        (
            I::SqxtnVector,
            1,
            0,
            [kept, narrow, 0],
            lanes(&[0x7F, -0x80, 5, -5], 8) << 64 | kept,
            QC,
        ),
        (
            I::ShllAsimdmiscS,
            0,
            0,
            [0, lanes(&[1, 0xFF], 8), 0],
            lanes(&[0x100, 0xFF00], 16),
            0,
        ),
        (
            I::ShllAsimdmiscS,
            1,
            0,
            [0, lanes(&[2], 8) << 64, 0],
            lanes(&[0x200], 16),
            0,
        ),
        // Below a half: all ones; 0x8000_0000 (0.5) estimates 0x1FF, all ones (just under 1) 0x100.
        (
            I::UrecpeVector,
            1,
            0,
            [0, lanes(&[0x7FFF_FFFF, 0x8000_0000, 0xFFFF_FFFF, 0], 32), 0],
            lanes(&[0xFFFF_FFFF, 0xFF80_0000, 0x8000_0000, 0xFFFF_FFFF], 32),
            0,
        ),
        // Below a quarter: all ones; 0x4000_0000 (0.25) estimates 0x1FF, all ones 0x100.
        (
            I::UrsqrteVector,
            1,
            0,
            [0, lanes(&[0x3FFF_FFFF, 0x4000_0000, 0xFFFF_FFFF, 0], 32), 0],
            lanes(&[0xFFFF_FFFF, 0xFF80_0000, 0x8000_0000, 0xFFFF_FFFF], 32),
            0,
        ),
    ]);
}

/// The across-lanes integer forms into the lowest element of Vd, the rest cleared: ADDV wraps to the element,
/// SADDLV and UADDLV sum to twice its size, SMAXV, UMAXV, SMINV and UMINV compare signed or not:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SADDLV--Signed-add-long-across-vector-
#[test]
fn across_lanes_integer_forms_reduce_every_lane() {
    use Instruction as I;
    let mut values = [1; 16];
    values[..3].copy_from_slice(&[-0x80, 0x7F, 5]);
    let n = to_lanes(&values, 8);
    let halves = to_lanes(&[-0x8000; 4], 16) | 0x7777 << 96;
    assert_one_source_cases(&[
        // 128 + 127 + 5 + 13 = 273 wraps to 0x11; signed -128 + 127 + 5 + 13 = 17.
        (I::Addv, 1, 0, [u128::MAX, n, 0], 0x11, 0),
        (I::Saddlv, 1, 0, [u128::MAX, n, 0], 17, 0),
        (I::Uaddlv, 1, 0, [u128::MAX, n, 0], 0x111, 0),
        (I::SmaxvScalarV, 1, 0, [u128::MAX, n, 0], 0x7F, 0),
        (I::UmaxvScalarV, 1, 0, [u128::MAX, n, 0], 0x80, 0),
        (I::SminvScalarV, 1, 0, [u128::MAX, n, 0], 0x80, 0),
        (I::UminvScalarV, 1, 0, [u128::MAX, n, 0], 1, 0),
        // Four halves: 4 * -32768 = -131072 to 32 bits; unsigned 131072; the upper half not read.
        (I::Saddlv, 0, 1, [u128::MAX, halves, 0], 0xFFFE_0000, 0),
        (I::Uaddlv, 0, 1, [u128::MAX, halves, 0], 0x2_0000, 0),
    ]);
}

/// immh:immb<22:16> of the shifts by immediate: the highest set bit of immh names the element size, and the value
/// less the size is a left shift, twice the size less it a right shift.
const IMMH_IMMB_FIELD: Field = Field::new(16, 7);

/// The shifts by immediate on bytes (immh 0001) unless the case's immediate says otherwise, worked out from Arm's
/// pseudocode for each: SSHR, USHR and their rounding forms shift right (a shift by the element size leaves the sign or
/// zero), the accumulating forms add to Vd; SHL shifts left; SQSHL, UQSHL and SQSHLU saturate; SRI and SLI insert the
/// shifted value under the shifted mask; the narrowing forms shift each element of twice the size right and keep, or
/// saturate, its low half; SSHLL and USHLL extend then shift left; SCVTF, UCVTF, FCVTZS and FCVTZU convert with the
/// right shift as the number of fraction bits:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SRSHR--Signed-rounding-shift-right--immediate--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SRI--Shift-right-and-insert--immediate--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SQRSHRUN--SQRSHRUN2--Signed-saturating-rounded-shift-right-unsigned-narrow--immediate--
#[test]
fn shifts_by_immediate_give_what_arm_gives() {
    use Instruction as I;
    let bytes = |values: &[i128]| to_lanes(values, 8);
    let halves = |values: &[i128]| to_lanes(values, 16);
    let words = |values: &[i128]| to_lanes(values, 32);
    let singles = |values: [f32; 2]| to_singles([values[0], values[1], 0.0, 0.0]);
    // Right by 3 is 16 - 3, by 8 is 8; left by 3 is 8 + 3, by 1 is 9; on words right by 4 is 64 - 4.
    let (right_3, right_8, left_3, left_1, word_right_4) = (13, 8, 11, 9, 60);
    let cases: [(I<Infallible>, u32, u32, [u128; 3], u128, u64); 27] = [
        (
            I::SshrVectorImmediate,
            1,
            right_3,
            [0, bytes(&[-16, 0x40]), 0],
            bytes(&[-2, 8]),
            0,
        ),
        (
            I::SshrVectorImmediate,
            1,
            right_8,
            [0, bytes(&[-16, 0x40]), 0],
            bytes(&[-1, 0, 0]),
            0,
        ),
        (
            I::UshrVectorImmediate,
            1,
            right_3,
            [0, bytes(&[-16, 0x40]), 0],
            bytes(&[0x1E, 8]),
            0,
        ),
        (
            I::UshrVectorImmediate,
            1,
            right_8,
            [0, bytes(&[-16, 0x40]), 0],
            0,
            0,
        ),
        // (-16 + 4) >> 3 = -2, (68 + 4) >> 3 = 9; unsigned (240 + 4) >> 3 = 30.
        (
            I::SrshrVectorImmediate,
            1,
            right_3,
            [0, bytes(&[-16, 0x44]), 0],
            bytes(&[-2, 9]),
            0,
        ),
        (
            I::UrshrVectorImmediate,
            1,
            right_3,
            [0, bytes(&[-16, 0x44]), 0],
            bytes(&[0x1E, 9]),
            0,
        ),
        (
            I::SsraVectorImmediate,
            1,
            right_3,
            [bytes(&[1, 2]), bytes(&[-16, 0x40]), 0],
            bytes(&[-1, 10]),
            0,
        ),
        (
            I::UsraVectorImmediate,
            1,
            right_3,
            [bytes(&[1, 2]), bytes(&[-16, 0x40]), 0],
            bytes(&[0x1F, 10]),
            0,
        ),
        (
            I::SrsraVectorImmediate,
            1,
            right_3,
            [bytes(&[1, 2]), bytes(&[-16, 0x44]), 0],
            bytes(&[-1, 11]),
            0,
        ),
        (
            I::UrsraVectorImmediate,
            1,
            right_3,
            [bytes(&[1, 2]), bytes(&[-16, 0x44]), 0],
            bytes(&[0x1F, 11]),
            0,
        ),
        // 0x21 << 3 keeps its low byte.
        (
            I::ShlVectorImmediate,
            1,
            left_3,
            [0, bytes(&[0x21, 1]), 0],
            bytes(&[8, 8]),
            0,
        ),
        // Q clear: the upper half cleared.
        (
            I::ShlVectorImmediate,
            0,
            left_3,
            [0, bytes(&[1; 16]), 0],
            bytes(&[8; 8]),
            0,
        ),
        (
            I::SqshlVectorImmediate,
            1,
            left_1,
            [0, bytes(&[0x40, -0x41, 3]), 0],
            bytes(&[0x7F, -0x80, 6]),
            QC,
        ),
        (
            I::UqshlVectorImmediate,
            1,
            left_1,
            [0, bytes(&[0x80, 0x40]), 0],
            bytes(&[0xFF, 0x80]),
            QC,
        ),
        (
            I::SqshluVectorImmediate,
            1,
            left_1,
            [0, bytes(&[0x40, -1, 0x7F]), 0],
            bytes(&[0x80, 0, 0xFE]),
            QC,
        ),
        // SRI by 3 keeps the top 3 bits of Vd; by the element size Vd whole. SLI by 3 keeps its low 3 bits.
        (
            I::SriVectorImmediate,
            1,
            right_3,
            [bytes(&[0xFF, 0]), bytes(&[0xF0, 0xF8]), 0],
            bytes(&[0xFE, 0x1F]),
            0,
        ),
        (
            I::SriVectorImmediate,
            1,
            right_8,
            [bytes(&[0xAB]), bytes(&[0xF0]), 0],
            bytes(&[0xAB]),
            0,
        ),
        (
            I::SliVectorImmediate,
            1,
            left_3,
            [bytes(&[0xFF, 0]), bytes(&[0x21, 0xFF]), 0],
            bytes(&[0x0F, 0xF8]),
            0,
        ),
        // Halfwords 0x1234 and 0xFFF0 right by 3: 0x246 and 0x1FFE; rounded 0x247; signed 582 and -2.
        (
            I::Shrn,
            0,
            right_3,
            [u128::MAX, halves(&[0x1234, -16]), 0],
            bytes(&[0x46, 0xFE]),
            0,
        ),
        (
            I::Rshrn,
            0,
            right_3,
            [u128::MAX, halves(&[0x1234, -16]), 0],
            bytes(&[0x47, 0xFE]),
            0,
        ),
        (
            I::SqshrnVectorImmediate,
            0,
            right_3,
            [u128::MAX, halves(&[0x1234, -16]), 0],
            bytes(&[0x7F, -2]),
            QC,
        ),
        (
            I::UqshrnVectorImmediate,
            0,
            right_3,
            [u128::MAX, halves(&[0x1234, -16]), 0],
            bytes(&[0xFF, 0xFF]),
            QC,
        ),
        (
            I::SqshrunVectorImmediate,
            0,
            right_3,
            [u128::MAX, halves(&[0x1234, -16]), 0],
            bytes(&[0xFF, 0]),
            QC,
        ),
        // -1 and 3 extended and shifted left by 2; the upper half with Q set.
        (
            I::Sshll,
            0,
            10,
            [0, bytes(&[-1, 3]), 0],
            halves(&[-4, 12]),
            0,
        ),
        (
            I::Ushll,
            0,
            10,
            [0, bytes(&[-1, 3]), 0],
            halves(&[0x3FC, 12]),
            0,
        ),
        (
            I::Sshll,
            1,
            10,
            [0, bytes(&[-1, 3]) << 64, 0],
            halves(&[-4, 12]),
            0,
        ),
        // Words with 4 fraction bits: 16 and -32 are 1.0 and -2.0.
        (
            I::ScvtfVectorImmediateImmediate,
            0,
            word_right_4,
            [0, words(&[16, -32]), 0],
            singles([1.0, -2.0]),
            0,
        ),
    ];
    for (instruction, q, immediate, vectors, expected, qc) in cases {
        assert_eq!(
            run_saturating(
                instruction,
                &[(Q, q), (IMMH_IMMB_FIELD, immediate)],
                vectors
            ),
            (expected, qc),
            "{instruction:?} Q={q} {immediate}"
        );
    }
    // 1.5 and -2.75 with 4 fraction bits are 24 and -44; unsigned, -1.0 gives 0 and 3.0 gives 48. 0xFFFF_FFF0 / 16
    // rounds to 2^28.
    for (instruction, n, expected) in [
        (
            I::FcvtzsVectorImmediateImmediate,
            singles([1.5, -2.75]),
            words(&[24, -44]),
        ),
        (
            I::FcvtzuVectorImmediateImmediate,
            singles([-1.0, 3.0]),
            words(&[0, 48]),
        ),
        (
            I::UcvtfVectorImmediateImmediate,
            words(&[0xFFFF_FFF0, 32]),
            singles([268_435_456.0, 2.0]),
        ),
    ] {
        assert_eq!(
            run_saturating(
                instruction,
                &[(Q, 0), (IMMH_IMMB_FIELD, word_right_4)],
                [0, n, 0]
            )
            .0,
            expected,
            "{instruction:?}"
        );
    }
}

/// M<20> and the 4-bit Rm<19:16> of a by-element encoding.
const ELEMENT_M_FIELD: Field = Field::new(20, 1);
const ELEMENT_RM_FIELD: Field = Field::new(16, 4);

/// The integer forms by element, worked out from Arm's pseudocode for each: the second operand is one element of Vm,
/// halfwords at H:L:M of V0 to V15, words at H:L of M:Rm; MUL, MLA and MLS multiply it into each lane, SMULL, UMULL,
/// SMLAL and SQDMULL to twice the size from the lower half, SQDMULH doubles and keeps the high half saturated; SDOT
/// (by element) dots each word of Vn with the word H:L of Vm:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/MUL--by-element---Multiply--by-element--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SDOT--by-element---Dot-product-signed-arithmetic--by-element--
#[test]
fn integer_forms_by_element_take_the_element_index_names() {
    use Instruction as I;
    let halves = |values: &[i128]| to_lanes(values, 16);
    let words = |values: &[i128]| to_lanes(values, 32);
    // Halfword 5 (H 1, L 0, M 1) of V2; word 3 (H 1, L 1) of V2; halfword 2 (L 1) of V2.
    let halfword_5: &[(Field, u32)] = &[
        (ELEMENT_SIZE, 1),
        (ELEMENT_H, 1),
        (ELEMENT_M_FIELD, 1),
        (ELEMENT_RM_FIELD, 2),
    ];
    let word_3: &[(Field, u32)] = &[
        (ELEMENT_SIZE, 2),
        (ELEMENT_H, 1),
        (ELEMENT_L, 1),
        (ELEMENT_RM_FIELD, 2),
    ];
    let halfword_2: &[(Field, u32)] = &[(ELEMENT_SIZE, 1), (ELEMENT_L, 1), (ELEMENT_RM_FIELD, 2)];
    let m_halves = halves(&[10, 11, -5, 13, 14, 15, 16, 17]);
    let m_words = words(&[5, 6, 7, 8]);
    let cases: [(I<Infallible>, u32, &[(Field, u32)], [u128; 3], u128, u64); 9] = [
        (
            I::MulAsimdelemR,
            1,
            halfword_5,
            [0, halves(&[1, 2, 3, 4, 5, 6, 7, 8]), m_halves],
            halves(&[15, 30, 45, 60, 75, 90, 105, 120]),
            0,
        ),
        (
            I::MlaAsimdelemR,
            1,
            word_3,
            [words(&[1; 4]), words(&[1, 2, 3, 4]), m_words],
            words(&[9, 17, 25, 33]),
            0,
        ),
        (
            I::MlsAsimdelemR,
            1,
            word_3,
            [words(&[1; 4]), words(&[1, 2, 3, 4]), m_words],
            words(&[-7, -15, -23, -31]),
            0,
        ),
        // -2 * -5 and 3 * -5; unsigned 0xFFFE * 0xFFFB and 3 * 0xFFFB; onto 100 and 200.
        (
            I::SmullAsimdelemL,
            0,
            halfword_2,
            [0, halves(&[-2, 3]), m_halves],
            words(&[10, -15]),
            0,
        ),
        (
            I::UmullAsimdelemL,
            0,
            halfword_2,
            [0, halves(&[-2, 3]), m_halves],
            words(&[0xFFF9_000A, 196_593]),
            0,
        ),
        (
            I::SmlalAsimdelemL,
            0,
            halfword_2,
            [words(&[100, 200]), halves(&[-2, 3]), m_halves],
            words(&[110, 185]),
            0,
        ),
        // Element -32768: 2 * -32768 * -32768 saturates; 2 * 3 * -32768.
        (
            I::SqdmullAsimdelemL,
            0,
            halfword_2,
            [0, halves(&[-0x8000, 3]), halves(&[0, 0, -0x8000])],
            words(&[0x7FFF_FFFF, -196_608]),
            QC,
        ),
        (
            I::SqdmulhAsimdelemR,
            1,
            halfword_2,
            [0, halves(&[-0x8000, 0x4000]), halves(&[0, 0, -0x8000])],
            halves(&[0x7FFF, -0x4000]),
            QC,
        ),
        // Word 2 of V2 is bytes 5, 6, 7, 8: lane 0 [1, 2, 3, 4] gives 70, lane 1 [-1; 4] gives -26 onto 100.
        (
            I::SdotVectorElement,
            0,
            &[(ELEMENT_H, 1), (ELEMENT_RM_FIELD, 2)],
            [
                words(&[0, 100]),
                to_lanes(&[1, 2, 3, 4, -1, -1, -1, -1], 8),
                to_lanes(&[0, 0, 0, 0, 0, 0, 0, 0, 5, 6, 7, 8], 8),
            ],
            words(&[70, 74]),
            0,
        ),
    ];
    for (instruction, q, fields, vectors, expected, qc) in cases {
        let mut all = vec![(Q, q)];
        all.extend_from_slice(fields);
        assert_eq!(
            run_saturating(instruction, &all, vectors),
            (expected, qc),
            "{instruction:?}"
        );
    }
}

/// a:b:c<18:16>, d:e:f:g:h<9:5>, cmode<15:12> and the bits of cmode<2:0> a variant leaves free.
const IMMEDIATE_ABC: Field = Field::new(16, 3);
const IMMEDIATE_DEFGH: Field = Field::new(5, 5);
const CMODE_SHIFT_32: Field = Field::new(13, 2);
const CMODE_SHIFT_16: Field = Field::new(13, 1);
const CMODE_SHIFT_ONES: Field = Field::new(12, 1);

/// The modified immediates of `AdvSIMDExpandImm`, with imm8 0xAB (a:b:c 101, d:e:f:g:h 01011) or 0x70 and 0xF0 for
/// FMOV: MOVI and MVNI place it (inverted) at a shift of a word or a halfword, or with ones shifted in (MSL), or
/// repeat it in each byte, or set each byte of a doubleword to its bit; ORR and BIC set and clear those bits of Vd;
/// FMOV expands it to 1.0 or -1.0 of the lane's precision. Q clear writes only the lower half:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/aarch64-functions-vector#impl-aarch64.AdvSIMDExpandImm.3
#[test]
fn modified_immediates_expand_as_arm_gives() {
    use Instruction as I;
    let words = |word: i128| to_lanes(&[word; 4], 32);
    let halves = |half: i128| to_lanes(&[half; 8], 16);
    let doublewords = |value: i128| to_lanes(&[value; 2], 64);
    let d = 0x1111_2222_3333_4444_5555_6666_7777_8888;
    let imm8_ab: &[(Field, u32)] = &[(IMMEDIATE_ABC, 0b101), (IMMEDIATE_DEFGH, 0b01011)];
    let cases: [(I<Infallible>, u32, &[(Field, u32)], u128, u128); 19] = [
        (
            I::MoviVectorImmediate32,
            1,
            &[(CMODE_SHIFT_32, 1)],
            0,
            words(0xAB00),
        ),
        // Q clear: `V{64}(rd) = NOT(imm)` writes the two lower words and zeroes the upper half.
        (
            I::MvniVectorImmediate32,
            0,
            &[(CMODE_SHIFT_32, 0)],
            u128::MAX,
            to_lanes(&[0xFFFF_FF54; 2], 32),
        ),
        (
            I::MoviVectorImmediate32,
            0,
            &[(CMODE_SHIFT_32, 3)],
            0,
            to_lanes(&[0xAB00_0000; 2], 32),
        ),
        (
            I::MvniVectorImmediate32,
            1,
            &[(CMODE_SHIFT_32, 0)],
            0,
            words(0xFFFF_FF54),
        ),
        (
            I::OrrVectorImmediate32,
            1,
            &[(CMODE_SHIFT_32, 2)],
            d,
            d | words(0x00AB_0000),
        ),
        (
            I::BicVectorImmediate32,
            1,
            &[(CMODE_SHIFT_32, 3)],
            u128::MAX,
            words(0x54FF_FFFF),
        ),
        // On a destination with bits set and clear, BIC is AND NOT, not MVNI's NOT.
        (
            I::BicVectorImmediate32,
            1,
            &[(CMODE_SHIFT_32, 3)],
            d,
            d & words(0x54FF_FFFF),
        ),
        (
            I::MoviVectorImmediate16,
            1,
            &[(CMODE_SHIFT_16, 1)],
            0,
            halves(0xAB00),
        ),
        (
            I::MvniVectorImmediate16,
            1,
            &[(CMODE_SHIFT_16, 0)],
            0,
            halves(0xFF54),
        ),
        (
            I::OrrVectorImmediate16,
            1,
            &[(CMODE_SHIFT_16, 0)],
            d,
            d | halves(0x00AB),
        ),
        (
            I::BicVectorImmediate16,
            1,
            &[(CMODE_SHIFT_16, 1)],
            u128::MAX,
            halves(0x54FF),
        ),
        // cmode 1011 is ORR (op 0) and BIC (op 1) of a halfword shifted by 8: Q clear keeps the lower half of
        // 0x5555_6666_7777_8888 AND NOT 0xAB00 in each halfword.
        (
            I::BicVectorImmediate16,
            0,
            &[(CMODE_SHIFT_16, 1)],
            d,
            0x5455_4466_5477_0088,
        ),
        (
            I::OrrVectorImmediate16,
            1,
            &[(CMODE_SHIFT_16, 1)],
            d,
            0xBB11_AB22_BB33_EF44_FF55_EF66_FF77_AB88,
        ),
        (
            I::MoviVectorSMsl,
            1,
            &[(CMODE_SHIFT_ONES, 0)],
            0,
            words(0xABFF),
        ),
        (
            I::MoviVectorSMsl,
            1,
            &[(CMODE_SHIFT_ONES, 1)],
            0,
            words(0xAB_FFFF),
        ),
        (
            I::MvniVectorSMsl,
            1,
            &[(CMODE_SHIFT_ONES, 0)],
            0,
            words(0xFFFF_5400),
        ),
        (I::MoviVectorNs, 1, &[], 0, to_lanes(&[0xAB; 16], 8)),
        // Bits 0, 1, 3, 5 and 7 of 0xAB set: bytes 0, 1, 3, 5 and 7 all ones.
        (
            I::MoviVectorDNs,
            1,
            &[],
            0,
            doublewords(0xFF00_FF00_FF00_FFFF),
        ),
        (I::MoviScalar64, 0, &[], u128::MAX, 0xFF00_FF00_FF00_FFFF),
    ];
    for (instruction, q, fields, destination, expected) in cases {
        let mut all = vec![(Q, q)];
        all.extend_from_slice(imm8_ab);
        all.extend_from_slice(fields);
        assert_eq!(
            run_on(instruction, &all, &[(0, destination)]).0,
            expected,
            "{instruction:?} {fields:?}"
        );
    }
    // imm8 0x70 is 1.0, 0xF0 -1.0 (a:NOT(b):b...:c:d:e:f:g:h with b set and c, d set).
    for (instruction, q, abc, expected) in [
        (I::FmovVectorImmediateNs32, 1, 0b011, to_singles([1.0; 4])),
        (
            I::FmovVectorImmediateNs32,
            0,
            0b111,
            to_singles([-1.0, -1.0, 0.0, 0.0]),
        ),
        (
            I::FmovVectorImmediateNs64,
            1,
            0b011,
            doublewords(0x3FF0_0000_0000_0000),
        ),
        (I::FmovVectorImmediateNs16, 1, 0b011, halves(0x3C00)),
    ] {
        assert_eq!(
            run_on(
                instruction,
                &[(Q, q), (IMMEDIATE_ABC, abc), (IMMEDIATE_DEFGH, 0b10000)],
                &[(0, u128::MAX)]
            )
            .0,
            expected,
            "{instruction:?}"
        );
    }
}

/// FCVTL widens the lower (FCVTL2: upper) half's halves to singles or singles to doubles; FCVTN narrows to the lower
/// half (FCVTN2: the upper, keeping the lower); FCVTXN rounds to odd; BFCVTN rounds singles to BFloat16 to nearest,
/// ties to even:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCVTXN--FCVTXN2--Floating-point-convert-to-lower-precision-narrow--rounding-to-odd--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/BFCVTN--BFCVTN2--Floating-point-convert-from-single-precision-to-BFloat16-format--vector--
#[test]
fn conversions_between_precisions_take_and_write_the_halves_arm_gives() {
    use Instruction as I;
    let halves = |values: &[i128]| to_lanes(values, 16);
    let doubles = |values: [f64; 2]| to_doubles(values);
    let kept = 0xBBBB_BBBB_BBBB_BBBB;
    let one_half_values = halves(&[0x3C00, 0xC000, 0x3800, 0x7C00]);
    let cases: [(I<Infallible>, u32, u32, u128, u128, u128); 9] = [
        // 1.0, -2.0, 0.5 and infinity as halves.
        (
            I::FcvtlVector,
            0,
            0,
            u128::MAX,
            one_half_values,
            to_singles([1.0, -2.0, 0.5, f32::INFINITY]),
        ),
        (
            I::FcvtlVector,
            1,
            0,
            u128::MAX,
            one_half_values << 64,
            to_singles([1.0, -2.0, 0.5, f32::INFINITY]),
        ),
        (
            I::FcvtlVector,
            0,
            1,
            u128::MAX,
            to_singles([1.5, -0.25, 9.0, 9.0]),
            doubles([1.5, -0.25]),
        ),
        (
            I::FcvtnVectorRegister,
            0,
            0,
            u128::MAX,
            to_singles([1.0, -2.0, 0.5, 3.0]),
            halves(&[0x3C00, 0xC000, 0x3800, 0x4200]),
        ),
        (
            I::FcvtnVectorRegister,
            1,
            0,
            kept,
            to_singles([1.0, -2.0, 0.5, 3.0]),
            halves(&[0x3C00, 0xC000, 0x3800, 0x4200]) << 64 | kept,
        ),
        (
            I::FcvtnVectorRegister,
            0,
            1,
            u128::MAX,
            doubles([1.5, -0.25]),
            to_singles([1.5, -0.25, 0.0, 0.0]),
        ),
        // 1 + 2^-30 is between two singles: to odd, the one with the last bit set.
        (
            I::FcvtxnVector,
            0,
            1,
            u128::MAX,
            doubles([1.0, 1.0 + 1.0 / f64::from(1 << 30)]),
            to_lanes(&[0x3F80_0000, 0x3F80_0001], 32),
        ),
        // 0x3F80_8001 is above the half: up; 0x3F80_8000 and 0x3F81_8000 are ties: to the even one.
        (
            I::BfcvtnVector,
            0,
            0,
            u128::MAX,
            to_lanes(&[0x3F80_0000, 0x3F80_8001, 0x3F80_8000, 0x3F81_8000], 32),
            halves(&[0x3F80, 0x3F81, 0x3F80, 0x3F82]),
        ),
        (
            I::BfcvtnVector,
            1,
            0,
            kept,
            to_lanes(&[0x4000_0000, 0xBF80_0000, 0, 0], 32),
            halves(&[0x4000, 0xBF80]) << 64 | kept,
        ),
    ];
    for (instruction, q, sz, d, n, expected) in cases {
        assert_eq!(
            run_saturating(instruction, &[(Q, q), (SZ, sz)], [d, n, 0]).0,
            expected,
            "{instruction:?} Q={q} sz={sz}"
        );
    }
}

/// FMLAL and FMLSL add (subtract) the products of the halves of the lower half of each source's elements to the
/// singles of Vd; FMLAL2 takes the upper half's. BFDOT adds both products of each BFloat16 pair, BFMLALB and BFMLALT
/// the product of the even or odd BFloat16 lane, BFMMLA the 2x4 by 4x2 product; ADDP (scalar) adds the two
/// doublewords:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FMLAL--FMLAL2--vector---Floating-point-fused-multiply-add-long-to-accumulator--vector--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/BFMMLA--BFloat16-floating-point-matrix-multiply-accumulate-into-2x2-matrix-
#[test]
fn widening_and_brain_float_multiplies_take_the_lanes_arm_gives() {
    use Instruction as I;
    let halves = |values: &[i128]| to_lanes(values, 16);
    // 1.0 to 8.0 as halves; 2.0 in every lane.
    let n = halves(&[
        0x3C00, 0x4000, 0x4200, 0x4400, 0x4500, 0x4600, 0x4700, 0x4800,
    ]);
    let m = halves(&[0x4000; 8]);
    let ones = to_singles([1.0; 4]);
    let two_singles = |values: [f32; 2]| to_singles([values[0], values[1], 0.0, 0.0]);
    // BFloat16 1.0, 2.0, 3.0, 4.0, 0.5, -1.0.
    let (one, two, three, four, half, minus_one) = (0x3F80, 0x4000, 0x4040, 0x4080, 0x3F00, 0xBF80);
    let cases: [(I<Infallible>, u32, [u128; 3], u128); 11] = [
        (I::FmlalVector, 0, [ones, n, m], two_singles([3.0, 5.0])),
        (
            I::FmlalVector,
            1,
            [ones, n, m],
            to_singles([3.0, 5.0, 7.0, 9.0]),
        ),
        (I::Fmlal2Vector, 0, [ones, n, m], two_singles([7.0, 9.0])),
        (
            I::Fmlal2Vector,
            1,
            [ones, n, m],
            to_singles([11.0, 13.0, 15.0, 17.0]),
        ),
        (I::FmlslVector, 0, [ones, n, m], two_singles([-1.0, -3.0])),
        // Lane 0: 1 * 3 + 2 * 0.5 onto 1.0; lane 1: 3 * 1 + 4 * -1 onto 1.0.
        (
            I::BfdotVector,
            0,
            [
                ones,
                halves(&[one, two, three, four]),
                halves(&[three, half, one, minus_one]),
            ],
            two_singles([5.0, 0.0]),
        ),
        // Even lanes 1 * 3 and 3 * 1, odd lanes 2 * 0.5 and 4 * -1, onto 1.0.
        (
            I::BfmlalAsimdsame2F,
            0,
            [
                ones,
                halves(&[one, two, three, four]),
                halves(&[three, half, one, minus_one]),
            ],
            to_singles([4.0, 4.0, 1.0, 1.0]),
        ),
        (
            I::BfmlalAsimdsame2F,
            1,
            [
                ones,
                halves(&[one, two, three, four]),
                halves(&[three, half, one, minus_one]),
            ],
            to_singles([2.0, -3.0, 1.0, 1.0]),
        ),
        // Rows [1, 2, 3, 4] and [1, 1, 1, 1] by rows [1, 1, 1, 1] and [0.5, 0, 0, 2], onto 100, 200, 300 and 400.
        (
            I::BfmmlaVector,
            1,
            [
                to_singles([100.0, 200.0, 300.0, 400.0]),
                halves(&[one, two, three, four, one, one, one, one]),
                halves(&[one, one, one, one, half, 0, 0, two]),
            ],
            to_singles([110.0, 208.5, 304.0, 402.5]),
        ),
        (
            I::BfdotVector,
            1,
            [
                to_singles([0.0, 0.0, 1.0, -1.0]),
                halves(&[0, 0, 0, 0, one, one, two, two]),
                halves(&[0, 0, 0, 0, two, two, one, one]),
            ],
            to_singles([0.0, 0.0, 5.0, 3.0]),
        ),
        (
            I::FmlslVector,
            1,
            [ones, n, m],
            to_singles([-1.0, -3.0, -5.0, -7.0]),
        ),
    ];
    for (instruction, q, vectors, expected) in cases {
        assert_eq!(
            run_saturating(instruction, &[(Q, q), (RM, 2)], vectors).0,
            expected,
            "{instruction:?} Q={q}"
        );
    }
    // -1 + 2 wraps to 1.
    assert_eq!(
        run_saturating(I::AddpScalarP, &[], [u128::MAX, to_lanes(&[-1, 2], 64), 0]).0,
        1
    );
}

/// Which Advanced SIMD operations read FPCR (every floating-point one but FABS and FNEG, which only move bits) and which
/// may set FPSR.QC (the saturating ones), one instruction of each kind, from Arm's pseudocode for it.
#[test]
fn an_operation_reads_fpcr_or_sets_qc_as_its_pseudocode_does() {
    use crate::advanced_simd::to_advanced_simd_operation;
    use Instruction as I;
    for (instruction, reads_control, saturates) in [
        (I::FaddVectorRegister, true, false),
        (I::FabsVectorRegister, false, false),
        (I::FcvtzsVectorImmediateImmediate, true, false),
        (I::ScvtfVectorImmediateImmediate, true, false),
        (I::FcvtlVector, true, false),
        (I::FcvtnVectorRegister, true, false),
        (I::FcmlaAsimdsame2C, true, false),
        (I::FcaddAsimdsame2C, true, false),
        (I::FmlalVector, true, false),
        (I::BfcvtnVector, true, false),
        (I::BfmlalAsimdsame2F, true, false),
        (I::SqaddVector, false, true),
        (I::UqsubVector, false, true),
        (I::SqshlVector, false, true),
        (I::SqdmulhVector, false, true),
        (I::SqrdmlahVector, false, true),
        (I::MlaVector, false, false),
        (I::SqdmullVector, false, true),
        (I::Saddl, false, false),
        (I::SqabsVector, false, true),
        (I::SqnegVector, false, true),
        (I::SuqaddVector, false, true),
        (I::SqxtnVector, false, true),
        (I::SqxtunVector, false, true),
        (I::UqxtnVector, false, true),
        (I::Xtn, false, false),
        (I::ClsVector, false, false),
        (I::SqdmullAsimdelemL, false, true),
        (I::SqdmulhAsimdelemR, false, true),
        (I::SqrdmlahAsimdelemR, false, true),
        (I::MulAsimdelemR, false, false),
        (I::SqshlVectorImmediate, false, true),
        (I::SqshrnVectorImmediate, false, true),
        (I::SqshrunVectorImmediate, false, true),
        (I::UqshrnVectorImmediate, false, true),
        (I::Shrn, false, false),
        (I::SshrVectorImmediate, false, false),
        (I::TblVectorOne, false, false),
    ] {
        let Some(operation) = to_advanced_simd_operation(instruction) else {
            panic!("{instruction:?} is an Advanced SIMD instruction")
        };
        assert_eq!(
            (operation.reads_control(), operation.saturates()),
            (reads_control, saturates),
            "{instruction:?}"
        );
    }
}

/// DUP (general) copies the low element of Xn to every lane, INS (general) to element imm5 of Vd, keeping the rest;
/// MOV (scalar, DUP element) copies element imm5 of Vn to the lowest element of Vd, clearing the rest:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/DUP--general---Duplicate-general-purpose-register-to-vector-
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/INS--general---Insert-vector-element-from-general-purpose-register-
#[test]
fn copies_from_a_general_register_take_its_low_element() {
    let general = 0x1122_3344_5566_7788_u64;
    let destination = to_lanes(&[0xA0, 0xA1, 0xA2, 0xA3], 32);
    let run_general = |instruction: Instruction<Infallible>, q: u32, imm5: u32| {
        let word = encode(instruction, &[(RD, 0), (RN, 1), (Q, q), (IMM5_FIELD, imm5)]);
        let mut before = to_state(word, READ_WRITE, READ_WRITE);
        before.processor.general_purpose_registers[1] = general;
        before.processor.vector_registers[0] = destination;
        let processor = before.processor.clone();
        let (after, _) = run(to_documented(instruction), before);
        assert_completed(&processor, &after);
        after.vector_registers[0]
    };
    for (q, imm5, expected) in [
        (1, 0b00001, to_lanes(&[0x88; 16], 8)),
        (0, 0b00001, to_lanes(&[0x88; 8], 8)),
        (1, 0b00010, to_lanes(&[0x7788; 8], 16)),
        (1, 0b00100, to_lanes(&[0x5566_7788; 4], 32)),
        (1, 0b01000, to_lanes(&[i128::from(general); 2], 64)),
    ] {
        assert_eq!(
            run_general(Instruction::DupVectorGeneral32, q, imm5),
            expected,
            "DUP Q={q} {imm5:#b}"
        );
    }
    for (imm5, expected) in [
        // Halfword 3, word 1.
        (0b01110, destination & !(0xFFFF << 48) | 0x7788 << 48),
        (
            0b01100,
            destination & !(0xFFFF_FFFF << 32) | 0x5566_7788 << 32,
        ),
    ] {
        assert_eq!(
            run_general(Instruction::InsVector32, 1, imm5),
            expected,
            "INS {imm5:#b}"
        );
    }
    let halves = to_lanes(&[0x10, 0x11, 0x12, 0x7788, 0x14], 16);
    assert_eq!(
        run_on(
            Instruction::Mov,
            &[(IMM5_FIELD, 0b01110)],
            &[(0, u128::MAX), (1, halves)]
        )
        .0,
        0x7788
    );
}

/// A shift by immediate with immh 0000 is a modified immediate's word (`SEE(asimdimm)`), not the shift's: it is
/// UNDEFINED as a shift, whatever immb holds.
#[test]
fn a_shift_word_with_immh_zero_is_undefined() {
    for instruction in [
        Instruction::SshrVectorImmediate,
        Instruction::Shrn,
        Instruction::Sshll,
        Instruction::ScvtfVectorImmediateImmediate,
    ] {
        for immb in [0, 7] {
            let word = encode(
                instruction,
                &[(RD, 0), (RN, 1), (Q, 1), (IMMH_IMMB_FIELD, immb)],
            );
            let (after, _) = run(
                to_documented(instruction),
                to_state(word, READ_WRITE, READ_WRITE),
            );
            assert_raised(&after, Exception::UndefinedInstruction);
        }
    }
}

/// `elements_in` counts the elements of a size in a width.
#[test]
fn elements_are_counted_by_lane() {
    use crate::advanced_simd::elements_in;
    assert_eq!(elements_in(128, 32), 4);
    assert_eq!(elements_in(64, 8), 8);
    assert_eq!(elements_in(128, 128), 1);
}

/// BFMLALB and BFMLALT (by element) multiply the even (Q clear) or odd (Q set) BFloat16 lanes of Vn by element H:L:M of
/// V0 to V15 and add the products to the singles of Vd:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/BFMLALB--BFMLALT--by-element---BFloat16-floating-point-widening-multiply-add-long--by-element--
#[test]
fn brain_float_multiplies_by_element_take_the_element_h_l_m_names() {
    // BFloat16 1.0, 2.0, 3.0, 4.0, 0.5, -1.0; elements 5 (H 1, M 1) and 6 (H 1, L 1) of V2 are 2.0, element 1 is 3.0
    // and element 4 is zero.
    let (one, two, three, four, half, minus_one) = (0x3F80, 0x4000, 0x4040, 0x4080, 0x3F00, 0xBF80);
    let n = to_lanes(&[one, two, three, four, half, minus_one, one, one], 16);
    let m = to_lanes(&[one, three, 0, 0, 0, two, two, 0], 16);
    for index in [[1, 0, 1], [1, 1, 0]] {
        for (q, expected) in [(0, [3.0, 7.0, 2.0, 3.0]), (1, [5.0, 9.0, -1.0, 3.0])] {
            assert_eq!(
                run_saturating(
                    Instruction::BfmlalAsimdelemF,
                    &[
                        (Q, q),
                        (ELEMENT_H, index[0]),
                        (ELEMENT_L, index[1]),
                        (ELEMENT_M_FIELD, index[2]),
                        (ELEMENT_RM_FIELD, 2)
                    ],
                    [to_singles([1.0; 4]), n, m]
                )
                .0,
                to_singles(expected),
                "Q={q} {index:?}"
            );
        }
    }
}

/// More forms the cases above leave out, each from Arm's pseudocode: by-element words and doubles take their register
/// from M:Rm (V16 to V31 with M set); FMOV of imm8 0x95 (a 1, b 0, c:d:e:f:g:h 010101) is -5.25 in each precision;
/// SADDLP of halfwords adds every pair; SQXTN of halfwords beyond a byte's reach saturates; SQDMULL (scalar) doubles
/// one halfword product into a word; SQRDMLAH (by element) saturates and sets QC; SCVTF (fixed) of halves:
/// https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/shared-functions-float#impl-shared.VFPExpandImm.2
#[test]
fn more_advanced_simd_forms_give_what_arm_gives() {
    use Instruction as I;
    let words = |values: &[i128]| to_lanes(values, 32);
    let halves = |values: &[i128]| to_lanes(values, 16);
    // MLA by word 3 (H 1, L 1) of V18 (M 1, Rm 2); FMUL by double 1 (H 1) of V18.
    assert_eq!(
        run_on(
            I::MlaAsimdelemR,
            &[
                (Q, 1),
                (ELEMENT_SIZE, 2),
                (ELEMENT_H, 1),
                (ELEMENT_L, 1),
                (ELEMENT_M_FIELD, 1),
                (ELEMENT_RM_FIELD, 2)
            ],
            &[
                (0, words(&[1; 4])),
                (1, words(&[1, 2, 3, 4])),
                (2, words(&[100; 4])),
                (18, words(&[5, 6, 7, 8]))
            ]
        )
        .0,
        words(&[9, 17, 25, 33])
    );
    assert_eq!(
        run_on(
            I::FmulVectorRegisterElement,
            &[
                (Q, 1),
                (SZ, 1),
                (ELEMENT_H, 1),
                (ELEMENT_M_FIELD, 1),
                (ELEMENT_RM_FIELD, 2)
            ],
            &[
                (1, to_doubles([1.0, 2.0])),
                (2, to_doubles([100.0, 100.0])),
                (18, to_doubles([5.0, 6.0]))
            ]
        )
        .0,
        to_doubles([6.0, 12.0])
    );
    // imm8 0x95: -5.25 as a single, a double and a half.
    for (instruction, expected) in [
        (I::FmovVectorImmediateNs32, to_lanes(&[0xC0A8_0000; 4], 32)),
        (
            I::FmovVectorImmediateNs64,
            to_lanes(&[0xC015_0000_0000_0000; 2], 64),
        ),
        (I::FmovVectorImmediateNs16, halves(&[0xC540; 8])),
    ] {
        assert_eq!(
            run_on(
                instruction,
                &[(Q, 1), (IMMEDIATE_ABC, 0b100), (IMMEDIATE_DEFGH, 0b10101)],
                &[(0, 0)]
            )
            .0,
            expected,
            "{instruction:?}"
        );
    }
    assert_one_source_cases(&[
        // Halfword pairs: 1 + 2, -3 + -4, 30000 + 30000, -1 + 0x7FFF.
        (
            I::Saddlp,
            1,
            1,
            [0, halves(&[1, 2, -3, -4, 30000, 30000, -1, 0x7FFF]), 0],
            words(&[3, -7, 60000, 0x7FFE]),
            0,
        ),
        // 1000 and -1000 saturate to 127 and -128.
        (
            I::SqxtnVector,
            0,
            0,
            [0, halves(&[1000, -1000, 100]), 0],
            to_lanes(&[0x7F, -0x80, 100], 8),
            QC,
        ),
    ]);
    // 4 fraction bits of halves (immh:immb 32 - 4): 16 and -32 are 1.0 and -2.0.
    assert_eq!(
        run_saturating(
            I::ScvtfVectorImmediateImmediate,
            &[(Q, 0), (IMMH_IMMB_FIELD, 28)],
            [0, halves(&[16, -32]), 0]
        )
        .0,
        halves(&[0x3C00, 0xC000])
    );
    // SQDMULL (scalar) of halfwords -32768 and -32768 saturates; of 3 and 4 is 24.
    for (n, m, expected, qc) in [(-0x8000, -0x8000, 0x7FFF_FFFF, QC), (3, 4, 24, 0)] {
        assert_eq!(
            run_saturating(
                I::SqdmullScalar,
                &[(ELEMENT_SIZE, 1), (RM, 2)],
                [u128::MAX, halves(&[n, 7]), halves(&[m, 7])]
            ),
            (expected, qc),
            "{n} {m}"
        );
    }
    // SQRDMLAH by halfword 2 (L 1) of V2: (32767 << 16) + 2 * 16384 * 16384 + 2^15 >> 16 saturates.
    assert_eq!(
        run_saturating(
            I::SqrdmlahAsimdelemR,
            &[
                (Q, 1),
                (ELEMENT_SIZE, 1),
                (ELEMENT_L, 1),
                (ELEMENT_RM_FIELD, 2)
            ],
            [
                halves(&[0x7FFF]),
                halves(&[0x4000]),
                halves(&[0, 0, 0x4000])
            ]
        ),
        (halves(&[0x7FFF]), QC)
    );
}

/// FCMLA and FCADD on halves, by element (singles from V16 to V31 by M), and FMLAL and FMLSL by element, with negative
/// parts so a negation is told from a sign set; each from Arm's pseudocode: FCMLA by 0 degrees adds re * m.re and
/// re * m.im, by 180 re * -m.re and re * -m.im, by 270 im * m.im and im * -m.re; FCADD by 90 gives re - m.im and
/// im + m.re:
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FCMLA--by-element---Floating-point-complex-multiply-accumulate--by-element--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FMLAL--FMLAL2--by-element---Floating-point-fused-multiply-add-long-to-accumulator--by-element--
#[test]
fn complex_and_widening_forms_on_halves_and_by_element_give_what_arm_gives() {
    use Instruction as I;
    let halves = |values: &[i128]| to_lanes(values, 16);
    // Halves 1.0, 2.0, 3.0, 4.0; -1.0, 2.0, 0.5, -2.0; ones.
    let n = halves(&[0x3C00, 0x4000, 0x4200, 0x4400]);
    let m = halves(&[0xBC00, 0x4000, 0x3800, 0xC000]);
    let ones = halves(&[0x3C00; 8]);
    let rotation = Field::new(11, 2);
    for (degrees, expected) in [
        // re 1 + 1 * -1, im 1 + 1 * 2; re 1 + 3 * 0.5, im 1 + 3 * -2.
        (0, [0x0000, 0x4200, 0x4100, 0xC500]),
        // re 1 + 1 * 1, im 1 + 1 * -2; re 1 + 3 * -0.5, im 1 + 3 * 2.
        (2, [0x4000, 0xBC00, 0xB800, 0x4700]),
        // re 1 + 2 * 2, im 1 + 2 * 1; re 1 + 4 * -2, im 1 + 4 * -0.5.
        (3, [0x4500, 0x4200, 0xC700, 0xBC00]),
    ] {
        assert_eq!(
            run_saturating(
                I::FcmlaAsimdsame2C,
                &[(Q, 1), (ELEMENT_SIZE, 1), (RM, 2), (rotation, degrees)],
                [ones, n, m]
            )
            .0,
            halves(&[
                expected[0],
                expected[1],
                expected[2],
                expected[3],
                0x3C00,
                0x3C00,
                0x3C00,
                0x3C00
            ]),
            "FCMLA {degrees}"
        );
    }
    // re 1 - 2, im 2 + -1; re 3 - -2, im 4 + 0.5; zeros give zeros.
    assert_eq!(
        run_saturating(
            I::FcaddAsimdsame2C,
            &[(Q, 1), (ELEMENT_SIZE, 1), (RM, 2)],
            [0, n, m]
        )
        .0,
        halves(&[0xBC00, 0x3C00, 0x4500, 0x4480])
    );
    // Singles by pair 1 (H 1) of V18 (M 1, Rm 2), (7, 8): re += re * 7, im += re * 8.
    assert_eq!(
        run_on(
            I::FcmlaAdvsimdElt,
            &[
                (Q, 1),
                (ELEMENT_SIZE, 2),
                (ELEMENT_H, 1),
                (ELEMENT_M_FIELD, 1),
                (ELEMENT_RM_FIELD, 2)
            ],
            &[
                (0, to_singles([10.0, 20.0, 30.0, 40.0])),
                (1, to_singles([1.0, 2.0, 3.0, 4.0])),
                (2, to_singles([100.0; 4])),
                (18, to_singles([5.0, 6.0, 7.0, 8.0]))
            ]
        )
        .0,
        to_singles([17.0, 28.0, 51.0, 64.0])
    );
    // Halves by pair 3 (H 1, L 1) of V2, (2.0, -1.0): re 1 + 1 * 2, im 1 + 1 * -1; re 1 + 3 * 2, im 1 + 3 * -1.
    assert_eq!(
        run_saturating(
            I::FcmlaAdvsimdElt,
            &[
                (Q, 1),
                (ELEMENT_SIZE, 1),
                (ELEMENT_H, 1),
                (ELEMENT_L, 1),
                (ELEMENT_RM_FIELD, 2)
            ],
            [
                ones,
                n,
                halves(&[
                    0x4700, 0x4700, 0x4700, 0x4700, 0x4700, 0x4700, 0x4000, 0xBC00
                ])
            ]
        )
        .0,
        halves(&[
            0x4200, 0x0000, 0x4700, 0xC000, 0x3C00, 0x3C00, 0x3C00, 0x3C00
        ])
    );
    // By half 5 (H 1, L 0, M 1) of V2, 2.0, onto 1.0: FMLAL 1 + 1 * 2 and 1 + -2 * 2; FMLSL 1 - 2 and 1 + 4; FMLAL2
    // takes halves 2 and 3, 3.0 and 0.5.
    let n = halves(&[0x3C00, 0xC000, 0x4200, 0x3800]);
    let m = halves(&[
        0x4700, 0x4700, 0x4700, 0x4700, 0x4700, 0x4000, 0x4700, 0x4700,
    ]);
    for (instruction, expected) in [
        (I::FmlalVectorElement, [3.0, -3.0]),
        (I::FmlslVectorElement, [-1.0, 5.0]),
        (I::Fmlal2VectorElement, [7.0, 2.0]),
    ] {
        assert_eq!(
            run_saturating(
                instruction,
                &[
                    (Q, 0),
                    (ELEMENT_H, 1),
                    (ELEMENT_M_FIELD, 1),
                    (ELEMENT_RM_FIELD, 2)
                ],
                [to_singles([1.0; 4]), n, m]
            )
            .0,
            to_singles([expected[0], expected[1], 0.0, 0.0]),
            "{instruction:?}"
        );
    }
    // By half 6 (H 1, L 1, M 0) of V2, also 2.0; half 4 is 7.0.
    let m = halves(&[
        0x4700, 0x4700, 0x4700, 0x4700, 0x4700, 0x4700, 0x4000, 0x4700,
    ]);
    assert_eq!(
        run_saturating(
            I::FmlalVectorElement,
            &[
                (Q, 0),
                (ELEMENT_H, 1),
                (ELEMENT_L, 1),
                (ELEMENT_RM_FIELD, 2)
            ],
            [to_singles([1.0; 4]), n, m]
        )
        .0,
        to_singles([3.0, -3.0, 0.0, 0.0])
    );
    // Halves by pair 1 (L 1) of V18 (M 1, Rm 2), (2.0, -1.0), with V2 a decoy.
    assert_eq!(
        run_on(
            I::FcmlaAdvsimdElt,
            &[
                (Q, 1),
                (ELEMENT_SIZE, 1),
                (ELEMENT_L, 1),
                (ELEMENT_M_FIELD, 1),
                (ELEMENT_RM_FIELD, 2)
            ],
            &[
                (0, halves(&[0x3C00; 8])),
                (1, halves(&[0x3C00, 0x4000, 0x4200, 0x4400])),
                (2, halves(&[0x4700; 8])),
                (18, halves(&[0x4700, 0x4700, 0x4000, 0xBC00]))
            ]
        )
        .0,
        halves(&[
            0x4200, 0x0000, 0x4700, 0xC000, 0x3C00, 0x3C00, 0x3C00, 0x3C00
        ])
    );
}

/// Each UNDEFINED case of a copy's, modified immediate's or bytewise instruction's decode that the list already leaves
/// out of the instruction's words (by a fixed bit or a reserved pattern), given to the step relation's simulation
/// directly, ends as Arm's decode says: UNDEFINED, changing nothing. DUP (element) .1D; DUP (element, scalar), INS
/// (general) and INS (element) with no element size (`LowestSetBit(imm5) > 3`); SMOV W of a word and SMOV X with
/// imm5<2:0> clear; UMOV W of a doubleword, UMOV X of a byte and UMOV with no element size; FMOV (vector, immediate)
/// .2D with Q clear; MOVI with o2 set; EXT with Q clear and imm4<3> set; CNT of halfwords; REV64 of doublewords, REV32
/// of words and REV16 of halfwords (`UInt(o0:U) + UInt(size) >= 3`):
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/DUP--element---Duplicate-vector-element-to-vector-or-scalar-
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/INS--general---Insert-vector-element-from-general-purpose-register-
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/SMOV--Signed-move-vector-element-to-general-purpose-register-
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/UMOV--Unsigned-move-vector-element-to-general-purpose-register-
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/FMOV--vector--immediate---Floating-point-move-immediate--vector--
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/EXT--Extract-vector-from-pair-of-vectors-
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/CNT--Population-count-per-byte-
/// https://developer.arm.com/documentation/ddi0602/latest/SIMD-FP-Instructions/REV64--Reverse-elements-in-64-bit-doublewords--vector--
#[test]
fn decode_cases_the_list_leaves_out_end_as_undefined() {
    use Instruction as I;
    // Rd 0, Rn 1 and, for EXT, Rm 2.
    let cases: [(I<Infallible>, u32); 17] = [
        (I::DupVectorElement, 0x0E08_0420),
        (I::Mov, 0x5E10_0420),
        (I::InsVector32, 0x4E10_1C20),
        (I::InsVector, 0x6E00_0420),
        (I::SmovScalar32, 0x0E04_2C20),
        (I::SmovScalar64, 0x4E08_2C20),
        (I::UmovScalar32, 0x0E08_3C20),
        (I::UmovScalarVi64_64, 0x4E01_3C20),
        (I::UmovScalar32, 0x0E00_3C20),
        (I::FmovVectorImmediateNs64, 0x2F00_F400),
        (I::MoviVectorImmediate32, 0x4F00_0C00),
        (I::ExtVector, 0x2E02_4020),
        (I::CntVector, 0x0E60_5820),
        (I::CntVector, 0x4EA0_5820),
        (I::Rev64VectorRegister, 0x4EE0_0820),
        (I::Rev32Vector, 0x2EA0_0820),
        (I::Rev16Vector, 0x0E60_1820),
    ];
    for (instruction, word) in cases {
        let mut processor = ZERO_PROCESSOR;
        for (number, register) in processor.vector_registers.iter_mut().enumerate() {
            *register = 0x0123_4567_89AB_CDEF_FEDC_BA98_7654_3210 ^ number as u128;
        }
        processor.general_purpose_registers[1] = 0x1122_3344_5566_7788;
        let before = processor.clone();
        assert_eq!(
            crate::step::simulate_stated(instruction, &mut processor, word),
            Some(Err(Exception::UndefinedInstruction)),
            "{instruction:?} {word:#010x}"
        );
        assert_eq!(processor, before, "{instruction:?} {word:#010x}");
    }
}

/// The encoding fields the tests here build words with sit where Arm's encodings place them, each written out from the
/// manual: Rd<4:0> and Rt<4:0>, Rn<9:5>, Rm<20:16>, Rt2<14:10> of LDP and STP, imm16<20:5> of SVC and BRK, the shift
/// type<23:22> and imm6<15:10> of a shifted register, cond<15:12> of CSEL, imm12<21:10> of LDR (unsigned offset),
/// imm9<20:12> of LDR (post-index), imm7<21:15> of STP, and imm6<10:5> of RDVL; so a field moved in the model fails here
/// and not only on the chip:
/// https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions
#[test]
fn encoding_fields_sit_where_arm_places_them() {
    let places = [
        ("Rd", RD, (0, 5)),
        ("Rt", RT, (0, 5)),
        ("Rn", RN, (5, 5)),
        ("Rm", RM, (16, 5)),
        ("Rt2", RT2, (10, 5)),
        ("imm16", IMM16, (5, 16)),
        ("shift", SHIFT, (22, 2)),
        ("imm6", SHIFT_IMM6, (10, 6)),
        ("cond", COND, (12, 4)),
        ("imm12", IMM12, (10, 12)),
        ("imm9", IMM9, (12, 9)),
        ("imm7", IMM7, (15, 7)),
        ("RDVL imm6", RDVL_IMM6, (5, 6)),
    ];
    for (name, field, (lowest_bit, width)) in places {
        assert_eq!(
            (field.lowest_bit, field.width),
            (lowest_bit, width),
            "{name}"
        );
    }
}

/// Every behavior of MSR (immediate), through the Simulator, on the words of CFINV, XAFLAG and AXFLAG (with CRm 0 and
/// with CRm 0101, which those encodings leave free) from every mix of NZCV, and on a write of 1 to SSBS, DIT and TCO
/// from a start with every PSTATE control clear: each flag instruction is undefined without its feature (FEAT_FlagM for
/// CFINV, FEAT_FlagM2 for the others), else sets NZCV as Arm's pseudocode does (CFINV inverts C; XAFLAG gives N = !C &
/// !Z, Z = Z & C, C = C | Z, V = !C & Z; AXFLAG Z = Z | V, C = C & !V, N and V clear); each control is set where the
/// behavior has its feature (TCO only where its write reaches TCO), else undefined:
/// https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/XAFLAG--Convert-floating-point-condition-flags-from-external-format-to-Arm-format-
/// https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/AXFLAG--Convert-floating-point-condition-flags-from-Arm-format-to-external-format-
#[test]
fn every_msr_immediate_behavior_steps_the_flag_instructions_and_controls_by_its_features() {
    use crate::system_instruction::{SystemFeatures as F, SystemInstructionBehavior};
    // CFINV, XAFLAG, AXFLAG: MSR (immediate) with op1 0 and op2 0, 1, 2.
    const FLAG_WORDS: [u32; 3] = [0xD500_401F, 0xD500_403F, 0xD500_405F];
    // SSBS, DIT, TCO set: op1 3, CRm 0001, op2 1, 2, 4.
    let controls = [
        (
            0xD503_413F_u32,
            1_u64 << 12,
            F::SPECULATIVE_STORE_BYPASS_SAFE,
        ),
        (0xD503_415F, 1 << 24, F::DATA_INDEPENDENT_TIMING),
        (0xD503_419F, 1 << 25, F::MEMORY_TAGGING),
    ];
    let (mut behaviors, mut flag_steps, mut control_steps) = (0, 0, 0);
    for precise in Arm64::<User>::list_known_behaviors(Instruction::MsrImmediate) {
        let PreciseInstruction::SystemInstruction(SystemInstructionBehavior::PstateWrite(features)) =
            precise
        else {
            panic!("{precise:?} is no MSR (immediate) behavior");
        };
        behaviors += 1;
        for (index, word) in FLAG_WORDS.into_iter().enumerate() {
            for crm in [0, 0b0101] {
                for flags in 0..16_u32 {
                    let (n, z, c, v) = (
                        flags & 8 != 0,
                        flags & 4 != 0,
                        flags & 2 != 0,
                        flags & 1 != 0,
                    );
                    let mut before = to_state(word | (crm << 8), READ_WRITE, READ_WRITE);
                    before.processor.condition_flags = Nzcv {
                        negative: n,
                        zero: z,
                        carry: c,
                        overflow: v,
                    };
                    let after = run(precise, before).0;
                    let feature = if index == 0 {
                        F::FLAG_MANIPULATION
                    } else {
                        F::FLAG_MANIPULATION_2
                    };
                    if !features.contains(feature) {
                        assert_raised(&after, Exception::UndefinedInstruction);
                        continue;
                    }
                    let expected = match index {
                        0 => (n, z, !c, v),
                        1 => (!c && !z, z && c, c || z, !c && z),
                        _ => (false, z || v, c && !v, false),
                    };
                    assert_eq!(after.exception, None, "{word:#010x}");
                    assert_eq!(
                        after.condition_flags,
                        Nzcv {
                            negative: expected.0,
                            zero: expected.1,
                            carry: expected.2,
                            overflow: expected.3,
                        },
                        "{word:#010x} crm {crm} flags {flags:04b}"
                    );
                    flag_steps += 1;
                }
            }
        }
        for (word, bit, feature) in controls {
            let after = run(precise, to_state(word, READ_WRITE, READ_WRITE)).0;
            if !features.contains(feature) {
                assert_raised(&after, Exception::UndefinedInstruction);
                continue;
            }
            assert_eq!(after.exception, None, "{word:#010x}");
            let reaches = bit != 1 << 25 || !features.contains(F::IGNORED_TAG_CHECK_OVERRIDE);
            assert_eq!(
                after.process_state_controls,
                if reaches { bit } else { 0 },
                "{word:#010x} {features:?}"
            );
            control_steps += 1;
        }
    }
    // The behaviors are every set of FEAT_FlagM, FEAT_FlagM2 (which needs FEAT_FlagM), FEAT_SSBS, FEAT_DIT, FEAT_MTE
    // and an ignored TCO write (which needs FEAT_MTE): 3 * 2 * 2 * 3 = 36. Each flag instruction completes on the 24 with
    // FEAT_FlagM or the 12 with FEAT_FlagM2, 32 times; SSBS and DIT on 18 each, TCO on 24.
    assert_eq!(behaviors, 36);
    assert_eq!(flag_steps, 32 * (24 + 12 + 12));
    assert_eq!(control_steps, 18 + 18 + 24);
}

/// Through the Simulator, the system instruction behaviors whose steps the relation does not state: WFI (hint 3) traps
/// to EL1 where the behavior says SCTLR_EL1.nTWI is clear and completes where it says WFI completes, and SYSL of an
/// encoding that is no stack instruction of FEAT_GCS is undefined at EL0, with or without FEAT_GCS:
/// https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/SYSL--System-instruction-with-result-
#[test]
fn wfi_traps_or_completes_and_sysl_is_undefined_through_the_simulator() {
    use crate::system_instruction::{SystemFeatures, SystemInstructionBehavior};
    // WFI: HINT with CRm:op2 0000:011.
    const WFI: u32 = 0xD503_207F;
    // SYSL X0, #0, C7, C5, #0: 1101 0101 0010 1 op1 CRn CRm op2 Rt.
    const SYSL: u32 = 0xD528_7500;
    let trapped = run(
        PreciseInstruction::SystemInstruction(SystemInstructionBehavior::Hint(
            WaitForInterruptBehavior::Traps,
            SystemFeatures::NONE,
        )),
        to_state(WFI, READ_WRITE, READ_WRITE),
    )
    .0;
    assert_raised(
        &trapped,
        Exception::WaitTrapped(WaitInstruction::WaitForInterrupt),
    );
    let before = to_state(WFI, READ_WRITE, READ_WRITE).processor;
    let completed = run(
        PreciseInstruction::SystemInstruction(SystemInstructionBehavior::Hint(
            WaitForInterruptBehavior::Completes,
            SystemFeatures::NONE,
        )),
        to_state(WFI, READ_WRITE, READ_WRITE),
    )
    .0;
    assert_completed(&before, &completed);
    for features in [SystemFeatures::NONE, SystemFeatures::GUARDED_CONTROL_STACK] {
        let after = run(
            PreciseInstruction::SystemInstruction(SystemInstructionBehavior::SystemWithResult(
                features,
            )),
            to_state(SYSL, READ_WRITE, READ_WRITE),
        )
        .0;
        assert_raised(&after, Exception::UndefinedInstruction);
    }
}
