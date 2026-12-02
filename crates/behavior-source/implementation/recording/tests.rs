use std::borrow::Cow;
use std::convert::Infallible;
use std::path::Path;

use wcontainers_behavior_source::{BehaviorSource, MeasureInstructionError};
use wcontainers_distinguishing_state_generator::DistinguishingStateGenerator;
use wcontainers_processor_architecture::{ExecutionState, MemoryDelta, ProcessorArchitecture};
use wcontainers_processor_architecture_arm64::{
    AccessDirection, Arm64, DataAccess, Exception, FaultStatus, Instruction, InstructionFetch,
    PagePermission, PreciseInstruction, User, ZERO_PROCESSOR,
};

use crate::generated::{GeneratedCases, UnreadableGeneratedCases};
use crate::text::{MalformedRecording, from_text, to_file_name, to_text};
use crate::{Cases, NotRecorded, Recording, WrittenStates};

/// The folders of the committed recordings, one for each chip.
const RECORDINGS: [&str; 2] = [
    concat!(env!("CARGO_MANIFEST_DIR"), "/recordings/neoverse-v2"),
    concat!(env!("CARGO_MANIFEST_DIR"), "/recordings/apple-m5"),
];

/// The instructions each committed recording holds: the ten of the first slice.
const RECORDED_INSTRUCTIONS: usize = 10;

const READ_WRITE: PagePermission = PagePermission::Mapped {
    data_access: DataAccess::ReadWrite,
    instruction_fetch: InstructionFetch::Forbidden,
};

const NO_CHANGES: [MemoryDelta<'static, Arm64<User>>; 0] = [];

fn to_value_assignment(start: u64, bytes: &[u8]) -> MemoryDelta<'_, Arm64<User>> {
    MemoryDelta::ValueAssignment {
        start,
        bytes: Cow::Borrowed(bytes),
    }
}

/// The state that holds the memory and then the changes, with every register zero.
fn to_state<'memory>(
    memory: &[MemoryDelta<'memory, Arm64<User>>],
    changes: &[MemoryDelta<'memory, Arm64<User>>],
) -> ExecutionState<'memory, Arm64<User>> {
    ExecutionState {
        processor: ZERO_PROCESSOR,
        memory_mutations: [memory, changes].concat(),
    }
}

#[test]
fn every_committed_recording_reads_and_writes_back_byte_for_byte() {
    for folder in RECORDINGS {
        let Ok(recording) = Recording::read(Path::new(folder)) else {
            panic!("reading {folder}");
        };
        assert_eq!(recording.instructions().count(), RECORDED_INSTRUCTIONS);
        for instruction in recording.instructions() {
            let path = Path::new(folder).join(to_file_name(instruction));
            let Ok(committed) = std::fs::read_to_string(&path) else {
                panic!("reading {}", path.display());
            };
            let Ok((named, cases)) = from_text(&committed) else {
                panic!("{} does not read", path.display());
            };
            assert!(named == instruction);
            assert!(
                to_text(instruction, &cases) == committed,
                "{}",
                path.display()
            );
        }
    }
}

#[test]
fn text_written_by_hand_plays_back_the_state_it_names() {
    let text = "instruction StrImmediateUnsignedOffset64
processor x0=0x1122334455667788 x1=0x2000 pc=0x1000 exception=none
before | permission 0x1000..0x2000 read-only+execute; value 0x1000 200000f9; permission 0x2000..0x3000 read-write
after pc=0x1004 | value 0x2000 8877665544332211
";
    let Ok((instruction, cases)) = from_text(text) else {
        panic!("the text does not read");
    };
    let [(before, after)] = &cases[..] else {
        panic!("one case is written");
    };
    assert_eq!(before.processor.general_purpose_registers[1], 0x2000);
    assert_eq!(after.processor.program_counter, 0x1004);
    assert!(
        after.memory_mutations[before.memory_mutations.len()..]
            == [to_value_assignment(
                0x2000,
                &0x1122_3344_5566_7788_u64.to_le_bytes()
            )]
    );
    let (before, after) = (before.clone(), after.clone());
    let mut recording = Recording::new(vec![(instruction, Cases::Written(cases))]);
    assert!(matches!(recording.execute_single_instruction(before), Ok(played) if played == after));
}

#[test]
fn malformed_line_is_named() {
    let text = "instruction Brk\nprocessor x0=0x0\nbefore x0=zero |\n";
    assert_eq!(
        from_text(text).err(),
        Some(MalformedRecording::UnreadableLine(3))
    );
    assert_eq!(
        from_text("instruction Brk\nprocessor pc=0x0\nbefore |\n").err(),
        Some(MalformedRecording::UnfinishedCase)
    );
}

#[test]
fn byte_rewritten_with_its_value_is_no_change() {
    let memory = [
        MemoryDelta::PermissionAssignment {
            addresses: 0x2000..0x3000,
            permission: READ_WRITE,
        },
        to_value_assignment(0x2000, &[1, 2, 3, 4]),
    ];
    let whole = [to_value_assignment(0x2000, &[1, 9, 3, 4])];
    let changed_only = [to_value_assignment(0x2001, &[9])];
    let other = [to_value_assignment(0x2001, &[8])];
    assert!(to_state(&memory, &whole) == to_state(&memory, &changed_only));
    assert!(to_state(&memory, &whole) != to_state(&memory, &other));
    assert!(to_state(&memory, &whole) != to_state(&memory, &NO_CHANGES));
}

#[test]
fn permission_changed_inside_a_range_is_seen() {
    let memory = [MemoryDelta::PermissionAssignment {
        addresses: 0x2000..0x4000,
        permission: READ_WRITE,
    }];
    let upper_unmapped = [MemoryDelta::PermissionAssignment {
        addresses: 0x3000..0x4000,
        permission: PagePermission::Unmapped,
    }];
    let whole_rewritten = [MemoryDelta::PermissionAssignment {
        addresses: 0x2000..0x4000,
        permission: READ_WRITE,
    }];
    assert!(to_state(&memory, &whole_rewritten) == to_state(&memory, &NO_CHANGES));
    assert!(to_state(&memory, &whole_rewritten) != to_state(&memory, &upper_unmapped));
}

/// Checks that a state the recording holds no case of is an error that writes neither the processor nor the hook.
///
/// The states after it play as on a fresh recording.
#[test]
fn recording_plays_only_its_states() {
    let read = || match Recording::read(Path::new(RECORDINGS[0])) {
        Ok(recording) => recording,
        Err(error) => panic!("reading {}: {error}", RECORDINGS[0]),
    };
    let (mut recording, mut fresh) = (read(), read());
    let cases: Vec<_> = fresh
        .cases()
        .take(3)
        .map(|(_, before, _)| before.clone())
        .collect();
    let mut unrecorded = cases[1].clone();
    unrecorded.processor.stack_pointer ^= 1;
    let mut processor = unrecorded.processor.clone();
    let mut mutations: Vec<MemoryDelta<'static, Arm64<User>>> = Vec::new();
    let played = recording.execute_single_instruction(cases[0].clone());
    let refused = recording.execute_single_instruction_in_place(
        &mut processor,
        unrecorded.memory(),
        &mut mutations,
    );
    assert!(matches!(refused, Err(NotRecorded)));
    assert!(processor == unrecorded.processor && mutations.is_empty());
    assert!(
        matches!((played, fresh.execute_single_instruction(cases[0].clone())), (Ok(first), Ok(second)) if first == second)
    );
    for before in &cases[1..] {
        let after = recording.execute_single_instruction(before.clone());
        let expected = fresh.execute_single_instruction(before.clone());
        assert!(matches!((after, expected), (Ok(after), Ok(expected)) if after == expected));
    }
}

#[test]
fn a_level_0_fault_and_an_undecoded_exception_read_back_as_written() {
    let instruction = Instruction::StrImmediateUnsignedOffset64;
    let cases: Vec<_> = [
        Exception::DataAbort {
            status: FaultStatus::TranslationFaultLevel0,
            access: AccessDirection::Write,
            address: Arm64::<User>::ADDRESSABLE.end,
        },
        Exception::Undecoded {
            syndrome: 0x5600_0000,
            fault_address: u64::MAX,
        },
    ]
    .into_iter()
    .map(|exception| {
        let before = to_state(&NO_CHANGES, &NO_CHANGES);
        let mut after = before.clone();
        after.processor.exception = Some(exception);
        (before, after)
    })
    .collect();
    let text = to_text(instruction, &cases);
    let Ok((named, read)) = from_text(&text) else {
        panic!("the text does not read: {text}");
    };
    assert!(named == instruction);
    let exceptions = |cases: &[(_, ExecutionState<'_, Arm64<User>>)]| {
        cases
            .iter()
            .map(|(_, after)| after.processor.exception)
            .collect::<Vec<_>>()
    };
    assert_eq!(exceptions(&read), exceptions(&cases));
}

/// Returns the behaviors a measurement leaves: its one, or the several no state told apart.
fn to_remaining(
    measured: Result<
        PreciseInstruction<Infallible>,
        MeasureInstructionError<Arm64<User>, NotRecorded>,
    >,
) -> Vec<PreciseInstruction<Infallible>> {
    match measured {
        Ok(precise) => vec![precise],
        Err(MeasureInstructionError::IndistinguishableBehaviors { behaviors, .. }) => behaviors,
        Err(_) => panic!("a recorded state agrees with no behavior or did not play"),
    }
}

fn read_committed() -> Recording {
    match Recording::read(Path::new(RECORDINGS[0])) {
        Ok(recording) => recording,
        Err(error) => panic!("reading {}: {error}", RECORDINGS[0]),
    }
}

/// Checks that recording the committed recording's states from a generator writes a text that reads back byte for
/// byte, gives every case again and plays every state as the committed recording does.
#[test]
fn recording_made_from_a_generator_reads_back_and_plays_its_states() {
    let mut committed = read_committed();
    let states = WrittenStates::new(&committed);
    let instructions: Vec<_> = committed.instructions().collect();
    let Ok(mut generated) = Recording::record(&mut committed, &states, instructions.clone()) else {
        panic!("the committed recording plays each of its states");
    };
    for (instruction, cases) in &generated.instructions {
        let Cases::Generated(cases) = cases else {
            panic!("a recording made from a generator holds no state before");
        };
        let text = cases.to_text(*instruction);
        let Ok((named, read)) = GeneratedCases::from_text(&text, &states) else {
            panic!("{instruction:?}: the text does not read back");
        };
        assert!(named == *instruction);
        assert!(read.to_text(named) == text, "{instruction:?}");
    }
    let expected: Vec<_> = committed
        .cases()
        .map(|(instruction, before, after)| (instruction, before.clone(), after.clone()))
        .collect();
    let given: Vec<_> = generated.generate_cases(&states).collect();
    assert!(given == expected);
    for (instruction, before, after) in expected {
        let played = generated.execute_single_instruction(before);
        assert!(
            matches!(played, Ok(played) if played == after),
            "{instruction:?}"
        );
    }
}

/// Checks that a recording made from a generator plays no state the generator did not give and refuses a text whose
/// number of states is not the generator's.
#[test]
fn recording_made_from_a_generator_holds_only_its_generator_states() {
    let mut committed = read_committed();
    let states = WrittenStates::new(&committed);
    let Some(instruction) = committed.instructions().next() else {
        panic!("the committed recording holds an instruction");
    };
    let Ok(mut generated) = Recording::record(&mut committed, &states, [instruction]) else {
        panic!("the committed recording plays each of its states");
    };
    let Some(mut unrecorded) = states.generate_states(instruction).next() else {
        panic!("the instruction has a state");
    };
    unrecorded.processor.stack_pointer ^= 1;
    assert!(matches!(
        generated.execute_single_instruction(unrecorded),
        Err(NotRecorded)
    ));
    let Some((_, Cases::Generated(cases))) = generated.instructions.first() else {
        panic!("the recording holds the instruction");
    };
    let mut fewer = WrittenStates::new(&read_committed());
    for (_, of_instruction) in &mut fewer.0 {
        of_instruction.pop();
    }
    let written = cases.len();
    assert!(matches!(
        GeneratedCases::from_text(&cases.to_text(instruction), &fewer),
        Err(UnreadableGeneratedCases::OtherStateCount { written: count, generated })
            if count == written && generated + 1 == written
    ));
}

/// Checks that a recording of only the deciding states leaves every instruction the behaviors the whole recording
/// leaves, on fewer states, and plays each of them as the whole recording does.
#[test]
fn deciding_recording_measures_as_the_whole_recording() {
    let mut committed = read_committed();
    let states = WrittenStates::new(&committed);
    let instructions: Vec<_> = committed.instructions().collect();
    let Ok(mut deciding) =
        Recording::record_deciding(&mut committed, &states, instructions.clone())
    else {
        panic!("the committed recording plays each of its states");
    };
    assert!(deciding.count_cases() < committed.count_cases());
    let deciding_states = WrittenStates::new(&deciding);
    for instruction in instructions {
        let whole = committed.measure_instruction(instruction, &states);
        let kept = deciding.measure_instruction(instruction, &deciding_states);
        assert!(to_remaining(whole) == to_remaining(kept), "{instruction:?}");
    }
    for (instruction, before, after) in deciding.cases() {
        let played = committed.execute_single_instruction(before.clone());
        assert!(
            matches!(played, Ok(played) if played == *after),
            "{instruction:?}"
        );
    }
}

/// Checks that a recording whose files were written state by state reads the same through `read_generated`, which takes
/// such a file as written.
#[test]
fn read_generated_reads_a_written_recording_as_read_does() {
    let committed = read_committed();
    let states = WrittenStates::new(&committed);
    let Ok(generated) = Recording::read_generated(Path::new(RECORDINGS[0]), &states) else {
        panic!("reading {} with its own states", RECORDINGS[0]);
    };
    let cases = |recording: &Recording| {
        recording
            .cases()
            .map(|(instruction, before, after)| (instruction, before.clone(), after.clone()))
            .collect::<Vec<_>>()
    };
    assert!(cases(&generated) == cases(&committed));
}

/// Checks that only a missing file leaves its instruction out: a file that cannot be read is an error.
#[test]
fn an_instruction_file_that_cannot_be_read_is_an_error() {
    let folder = std::env::temp_dir().join(format!("recording-unreadable-{}", std::process::id()));
    let unreadable = folder.join(to_file_name(Instruction::Brk));
    if let Err(error) = std::fs::create_dir_all(&unreadable) {
        panic!("making {}: {error}", unreadable.display());
    }
    let read = Recording::read(&folder);
    if let Err(error) = std::fs::remove_dir_all(&folder) {
        panic!("removing {}: {error}", folder.display());
    }
    assert!(read.is_err_and(|error| error.kind() != std::io::ErrorKind::NotFound));
}

/// Checks that, playing the states in their recorded order, the next state is looked for first at the case after the one
/// played: the next case of its instruction, or the first case of the instruction after it.
#[test]
fn the_next_state_is_looked_for_after_the_one_played() {
    let mut recording = read_committed();
    let positions: Vec<(usize, usize)> = recording
        .instructions
        .iter()
        .enumerate()
        .flat_map(|(instruction, (_, cases))| (0..cases.len()).map(move |case| (instruction, case)))
        .collect();
    let befores: Vec<_> = recording
        .cases()
        .map(|(_, before, _)| before.clone())
        .collect();
    let end = (recording.instructions.len(), 0);
    for (index, before) in befores.into_iter().enumerate() {
        assert!(recording.execute_single_instruction(before).is_ok());
        let following = positions.get(index + 1).copied().unwrap_or(end);
        assert_eq!(
            (recording.played, recording.next),
            (Some(positions[index]), following)
        );
    }
}
