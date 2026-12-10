//! The formula of every behavior.

use core::convert::Infallible;

use wcontainers_privilege_level::PrivilegeLevel;
use wcontainers_processor_architecture::{
    MemoryDelta, MemorySink, MemorySnapshot, ProcessorArchitecture, Simulator,
};

use crate::encoding::{IMM16, RD, RDVL_IMM6, RT};
use crate::load_store::scalable_access::{simulate_scalable_access, to_scalable_access};
use crate::load_store::scalable_element_access::{
    simulate_element_access, to_element_access, to_suppressible_load,
};
use crate::operand::RegisterThirtyOne;
use crate::registers::write_register;
use crate::step::{ChipChoices, apply_listed, complete, fetch, raise, step_word};
use crate::sve::simulate_scalable;
use crate::system_instruction::{PROCESS_STATE_TABLE, SystemInstructionBehavior};
use crate::system_register::to_undecided_registers;
use crate::{
    AccessDirection, Arm64, ConditionFlags, Exception, Instruction, PagePermission,
    PreciseInstruction, Processor, ProcessorExpectation, User, VectorLengthReading,
    WaitForInterruptBehavior, WaitInstruction,
};

impl<Level: PrivilegeLevel> Simulator<Arm64<Level>>
    for PreciseInstruction<Level::PrecisePrivilegedInstruction>
where
    Level::PrecisePrivilegedInstruction: Simulator<Arm64<Level>, Error = Infallible>,
{
    type Error = Infallible;

    /// Fetches the word at the program counter and applies this behavior to it, reading its operands from it.
    fn simulate(
        &self,
        processor: &Processor<Level::PrivilegedProcessorSubset>,
        memory: MemorySnapshot<'_, '_, Arm64<Level>>,
        mutation_hook: &mut impl MemorySink<Arm64<Level>>,
    ) -> Result<ProcessorExpectation<Level::PrivilegedProcessorSubset>, Infallible> {
        if let Self::LevelSpecific(precise) = self {
            return precise.simulate(processor, memory, mutation_hook);
        }
        let mut after = processor.clone();
        let undecided = self.apply(&mut after, memory.mutations, mutation_hook);
        let completed = after.exception.is_none();
        let mut expectation = ProcessorExpectation::new(after);
        if let Self::ElementAccess {
            instruction,
            choices,
        } = *self
            && completed
            && let Ok(word) = fetch(memory.mutations, processor.program_counter)
        {
            expectation.suppressible_load =
                to_suppressible_load(instruction, choices, processor, memory.mutations, word);
        }
        if let Some((register, condition_flags)) = undecided {
            if let Some(uncompared) = expectation
                .uncompared
                .general_purpose_registers
                .get_mut(register as usize)
            {
                *uncompared = u64::MAX;
            }
            if condition_flags {
                expectation.uncompared.condition_flags = ConditionFlags::all();
            }
        }
        Ok(expectation)
    }
}

impl<LevelSpecific> PreciseInstruction<LevelSpecific> {
    /// Applies this behavior to the processor in place, the level's own instructions aside; gives the register the
    /// state before does not decide, and whether NZCV is undecided too, where the instruction completes so.
    fn apply<Architecture: ProcessorArchitecture<PagePermission = PagePermission>>(
        &self,
        processor: &mut Processor<impl Sized>,
        memory: &[MemoryDelta<'_, Architecture>],
        mutation_hook: &mut impl MemorySink<Architecture>,
    ) -> Option<(u32, bool)> {
        let mut branch_target = None;
        let mut undecided = None;
        let fetched = fetch(memory, processor.program_counter);
        // A behavior's model decodes its instruction's word without the checks the list's fixed bits make, so a word
        // of any other instruction is refused here.
        if let (Ok(word), Some(instruction)) = (fetched, self.to_implemented_instruction())
            && let Some(record) = instruction.to_record()
        {
            assert!(
                record.fixed_bits.is_matching(word),
                "a behavior of {instruction:?} is applied to {word:#010x}, which is no encoding of its instruction"
            );
        }
        // Where the step relation states this instruction's step on the word, its own step is the simulation: it raised
        // or completed the instruction. A behavior of a chip without the instruction is the relation's step on a chip
        // that lacks its encoding; a load or store's, on one that decides its open cases with the behavior's choices; an
        // MRS's or MSR (register)'s, on one that decides the system registers with the behavior's choices; an MSR
        // (immediate)'s, on one with the behavior's features; a structure load or store's, on one that decides its open
        // cases with the behavior's choices; a behavior without an
        // instruction's optional encodings, on one that lacks those; every other behavior's, on one that lacks none and
        // decides no load or store and no system register.
        if let Ok(word) = fetched {
            let stepped = match *self {
                Self::Unimplemented(instruction) => instruction.to_record().is_some_and(|record| {
                    apply_listed(
                        &ChipChoices {
                            lacking: &[record.fixed_bits],
                            decided: &[],
                            system: None,
                        },
                        instruction,
                        processor,
                        memory,
                        word,
                        mutation_hook,
                    )
                }),
                Self::LoadStore {
                    instruction,
                    choices,
                } => {
                    let instruction = instruction.instruction();
                    instruction.to_record().is_some_and(|record| {
                        apply_listed(
                            &ChipChoices {
                                lacking: &[],
                                decided: &[(record.fixed_bits, choices)],
                                system: None,
                            },
                            instruction,
                            processor,
                            memory,
                            word,
                            mutation_hook,
                        )
                    })
                }
                // A structure load or store: on a chip that decides its open cases with the behavior's choices.
                Self::Structure {
                    instruction,
                    choices,
                } => {
                    let instruction = instruction.instruction();
                    instruction.to_record().is_some_and(|record| {
                        apply_listed(
                            &ChipChoices {
                                lacking: &[],
                                decided: &[(record.fixed_bits, choices.to_load_store_choices())],
                                system: None,
                            },
                            instruction,
                            processor,
                            memory,
                            word,
                            mutation_hook,
                        )
                    })
                }
                Self::SystemRegisterMove { direction, choices } => apply_listed(
                    &ChipChoices {
                        lacking: &[],
                        decided: &[],
                        system: Some(choices),
                    },
                    match direction {
                        AccessDirection::Read => Instruction::Mrs,
                        AccessDirection::Write => Instruction::MsrRegister,
                    },
                    processor,
                    memory,
                    word,
                    mutation_hook,
                ),
                // MSR (immediate): the step of the first of CFINV, XAFLAG, AXFLAG and MSR (immediate) the word decodes
                // as, on a chip that lacks the flag instructions whose features the behavior lacks and has its PSTATE
                // controls.
                Self::SystemInstruction(SystemInstructionBehavior::PstateWrite(features)) => {
                    step_word(
                        &ChipChoices {
                            lacking: &features.to_lacked_flag_encodings(),
                            decided: &[],
                            system: Some(features.to_process_state_choices()),
                        },
                        processor,
                        memory,
                        word,
                        &PROCESS_STATE_TABLE,
                        mutation_hook,
                    )
                }
                Self::WithoutOptionalEncodings(documented) => {
                    let instruction = documented.instruction();
                    crate::advanced_simd::to_optional_fixed_bits(instruction).is_some_and(
                        |optional| {
                            apply_listed(
                                &ChipChoices {
                                    lacking: &[optional],
                                    decided: &[],
                                    system: None,
                                },
                                instruction,
                                processor,
                                memory,
                                word,
                                mutation_hook,
                            )
                        },
                    )
                }
                _ => self
                    .to_implemented_instruction()
                    .is_some_and(|instruction| {
                        apply_listed(
                            &ChipChoices {
                                lacking: &[],
                                decided: &[],
                                system: None,
                            },
                            instruction,
                            processor,
                            memory,
                            word,
                            mutation_hook,
                        )
                    }),
            };
            if stepped {
                return None;
            }
        }
        let outcome = match fetched {
            Err(exception) => Err(exception),
            Ok(word) => match *self {
                // An optional encoding of a behavior without them never comes here: the step relation raises it, as a
                // chip that lacks it does.
                Self::Documented(documented) | Self::WithoutOptionalEncodings(documented) => {
                    documented
                        .simulate(processor, word)
                        .map(|target| branch_target = target)
                }
                Self::LoadStore { .. } => {
                    unreachable!(
                        "the step relation steps every load or store on a chip that decides it with its choices"
                    )
                }
                Self::Brk => Err(Exception::Breakpoint {
                    comment: IMM16
                        .read(word)
                        .wrapping_shr(u32::from(crate::planted::is(31)))
                        as u16,
                }),
                Self::WaitForInterrupt(WaitForInterruptBehavior::Traps) => {
                    Err(Exception::WaitTrapped(if crate::planted::is(256) {
                        WaitInstruction::WaitForEvent
                    } else {
                        WaitInstruction::WaitForInterrupt
                    }))
                }
                Self::WaitForInterrupt(WaitForInterruptBehavior::Completes) => Ok(()),
                // The step relation states every MSR (register) and every MRS but one of a random number register the chip
                // has, whose value and NZCV are undecided: the expectation compares neither, so the processor keeps them.
                Self::SystemRegisterMove { direction, choices } => {
                    undecided = to_undecided_registers(word, direction, choices);
                    Ok(())
                }
                Self::Rdvl(VectorLengthReading::Undefined) => Err(Exception::UndefinedInstruction),
                Self::Rdvl(VectorLengthReading::SmeTrapped(code)) => Err(Exception::SmeTrap(code)),
                Self::Rdvl(VectorLengthReading::Reads(length)) => {
                    let value = RDVL_IMM6.read_signed(word).wrapping_mul(length.to_bytes());
                    write_register(
                        processor,
                        RD.read(word),
                        value as u64,
                        RegisterThirtyOne::ZeroRegister,
                    );
                    Ok(())
                }
                Self::ScalableAccess {
                    instruction,
                    choices,
                } => match to_scalable_access(instruction) {
                    Some(access) => simulate_scalable_access(
                        access,
                        choices,
                        processor,
                        memory,
                        word,
                        mutation_hook,
                    ),
                    None => unreachable!("an SVE access behavior is listed only for an SVE access"),
                },
                Self::Structure { .. } => unreachable!(
                    "the step relation steps every structure load and store with the behavior's choices"
                ),
                Self::ElementAccess {
                    instruction,
                    choices,
                } => match to_element_access(instruction) {
                    Some(access) => simulate_element_access(
                        access,
                        choices,
                        processor,
                        memory,
                        word,
                        mutation_hook,
                    ),
                    None => unreachable!("an element access behavior is listed only for one"),
                },
                Self::TagAccess {
                    instruction,
                    choices,
                } => instruction.simulate(choices, processor, memory, word, mutation_hook),
                Self::SystemInstruction(behavior) => {
                    behavior.simulate(processor, memory, word, mutation_hook)
                }
                Self::MrsCtrEl0 { cache_type } => {
                    write_register(
                        processor,
                        RT.read(word),
                        cache_type,
                        RegisterThirtyOne::ZeroRegister,
                    );
                    Ok(())
                }
                Self::Scalable {
                    trapped: Some(code),
                    ..
                } => Err(Exception::SmeTrap(code)),
                Self::Scalable {
                    operation,
                    trapped: None,
                    ..
                } => simulate_scalable(processor, word, operation),
                Self::Unimplemented(_) => {
                    unreachable!(
                        "the step relation steps every listed instruction on a chip that lacks it"
                    )
                }
                Self::LevelSpecific(_) => {
                    unreachable!("`simulate` runs the level's own instructions")
                }
            },
        };
        // The proven ends of a guest step, so that where the step relation puts the program counter and the exception
        // is what every conformance suite checks.
        match outcome {
            Ok(()) => complete(processor, branch_target),
            Err(exception) => {
                raise(processor, exception);
                undecided = None;
            }
        }
        undecided
    }
}

vstd::prelude::verus! {

impl<LevelSpecific> PreciseInstruction<LevelSpecific> {
    /// The listed instruction a behavior is of, where the chip implements it: the one its listing names. None for an
    /// instruction the chip lacks, whose step `apply` takes on a chip that lacks its encoding, and for MRS of CTR_EL0
    /// and the level's own instructions, which the list does not hold.
    pub(crate) open spec fn implemented_instruction(self) -> Option<Instruction<Infallible>> {
        match self {
            Self::Documented(documented) => Some(documented.listed()),
            Self::WithoutOptionalEncodings(documented) => Some(documented.listed()),
            Self::LoadStore { instruction, .. } => Some(instruction.listed()),
            Self::Brk => Some(Instruction::Brk),
            Self::Rdvl(_) => Some(Instruction::Rdvl),
            Self::WaitForInterrupt(_) => Some(Instruction::Wfi),
            Self::SystemRegisterMove { direction: AccessDirection::Read, .. } => Some(Instruction::Mrs),
            Self::SystemRegisterMove { direction: AccessDirection::Write, .. } => Some(Instruction::MsrRegister),
            Self::Scalable { instruction, .. } => Some(instruction),
            Self::ScalableAccess { instruction, .. } => Some(instruction),
            Self::ElementAccess { instruction, .. } => Some(instruction),
            Self::Structure { instruction, .. } => Some(instruction.listed()),
            Self::TagAccess { instruction, .. } => Some(instruction.listed()),
            Self::SystemInstruction(crate::system_instruction::SystemInstructionBehavior::Hint(..)) => Some(Instruction::Hint),
            Self::SystemInstruction(crate::system_instruction::SystemInstructionBehavior::PstateWrite(_)) => Some(Instruction::MsrImmediate),
            Self::SystemInstruction(crate::system_instruction::SystemInstructionBehavior::System(..)) => Some(Instruction::Sys),
            Self::SystemInstruction(crate::system_instruction::SystemInstructionBehavior::SystemWithResult(_)) => Some(Instruction::Sysl),
            Self::Unimplemented(_) => None,
            Self::MrsCtrEl0 { .. } => None,
            Self::LevelSpecific(_) => None,
        }
    }

    /// Returns the listed instruction this behavior is of, where the chip implements it.
    pub(crate) fn to_implemented_instruction(&self) -> (instruction: Option<Instruction<Infallible>>)
        ensures
            instruction == self.implemented_instruction(),
    {
        match *self {
            Self::Documented(documented) | Self::WithoutOptionalEncodings(documented) => {
                Some(documented.instruction())
            },
            Self::LoadStore { instruction, .. } => Some(instruction.instruction()),
            Self::Brk => Some(Instruction::Brk),
            Self::Rdvl(_) => Some(Instruction::Rdvl),
            Self::WaitForInterrupt(_) => Some(Instruction::Wfi),
            Self::SystemRegisterMove { direction: AccessDirection::Read, .. } => Some(Instruction::Mrs),
            Self::SystemRegisterMove { .. } => Some(Instruction::MsrRegister),
            Self::Scalable { instruction, .. }
            | Self::ScalableAccess { instruction, .. }
            | Self::ElementAccess { instruction, .. } => Some(instruction),
            Self::Structure { instruction, .. } => Some(instruction.instruction()),
            Self::TagAccess { instruction, .. } => Some(instruction.instruction()),
            Self::SystemInstruction(behavior) => Some(behavior.to_instruction()),
            Self::Unimplemented(_) | Self::MrsCtrEl0 { .. } | Self::LevelSpecific(_) => None,
        }
    }
}

} // verus!

/// The user level adds no instruction, so it has none to simulate.
impl Simulator<Arm64<User>> for Infallible {
    type Error = Infallible;

    fn simulate(
        &self,
        _: &Processor<()>,
        _: MemorySnapshot<'_, '_, Arm64<User>>,
        _: &mut impl MemorySink<Arm64<User>>,
    ) -> Result<ProcessorExpectation<()>, Infallible> {
        match *self {}
    }
}
