use std::path::PathBuf;
use std::sync::LazyLock;

use wcontainers_behavior_source_recording::{Recording, WrittenStates};
use wcontainers_processor_architecture::ExecutionState;
use wcontainers_processor_architecture_arm64::system_register::NEOVERSE_V2_SYSTEM_REGISTERS;
use wcontainers_processor_architecture_arm64::{Arm64, InstructionClass, User};

mod step_relation;

/// What a Neoverse V2 under KVM did with the states that tell apart the known behaviors of every listed instruction,
/// written by `record -- <folder> deciding`.
const COMMITTED: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/recordings/neoverse-v2-deciding"
);

/// The recording every test reads: made now from this host's chip where it has one, else the committed one.
static FOLDER: LazyLock<PathBuf> =
    LazyLock::new(|| record_chip().unwrap_or_else(|| PathBuf::from(COMMITTED)));

/// Records the deciding states of every listed instruction on this host's chip into a folder of the test's own.
#[cfg(all(target_arch = "aarch64", target_os = "linux"))]
fn record_chip() -> Option<PathBuf> {
    use std::path::Path;

    use wcontainers_behavior_source_kvm_single_step::KvmSingleStepMachine;
    use wcontainers_distinguishing_state_generator_arm64::CriticalValueCut;
    use wcontainers_processor_architecture::ProcessorArchitecture;

    let mut chip = KvmSingleStepMachine::new().ok()?;
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join("recording-chip-deciding");
    if let Err(error) = std::fs::remove_dir_all(&folder)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        panic!("emptying {}: {error}", folder.display());
    }
    if let Err(error) = std::fs::create_dir_all(&folder) {
        panic!("making {}: {error}", folder.display());
    }
    let recorded = Recording::record_deciding(
        &mut chip,
        &CriticalValueCut::default(),
        Arm64::<User>::list_instructions(),
    );
    let recording = match recorded {
        Ok(recording) => recording,
        Err(refusal) => panic!("the chip did not run a generated state: {refusal:?}"),
    };
    if let Err(error) = recording.write(&folder) {
        panic!("writing into {}: {error}", folder.display());
    }
    eprintln!(
        "recorded {} states of this host's chip into {}",
        recording.count_cases(),
        folder.display()
    );
    Some(folder)
}

#[cfg(not(all(target_arch = "aarch64", target_os = "linux")))]
fn record_chip() -> Option<PathBuf> {
    None
}

fn recording() -> Recording {
    match Recording::read(&FOLDER) {
        Ok(recording) => recording,
        Err(error) => panic!("reading {}: {error}", FOLDER.display()),
    }
}

/// Returns a state the recording holds no case of: its first state before, with another stack pointer.
fn to_unrecorded() -> Vec<ExecutionState<'static, Arm64<User>>> {
    recording()
        .cases()
        .take(1)
        .map(|(_, before, _)| {
            let mut unrecorded = before.clone();
            unrecorded.processor.stack_pointer ^= 1;
            unrecorded
        })
        .collect()
}

wcontainers_behavior_source_conformance::tests!(
    recording(),
    WrittenStates::new(&recording()),
    to_unrecorded()
);

/// The deciding states the step relation states the step of, by their instruction's class: those of the integer,
/// branch and pointer authentication instructions, the hints, barriers and SVC, the instructions undefined at EL0, the
/// words of any instruction the list marks unallocated, the one state of each of the 22 cryptography instructions
/// (247 in all, as on a chip that lacks no encoding), of each instruction of the vector table (`VECTOR_CASES`), of
/// each floating-point move (`MOVE_CASES`), of each Advanced SIMD copy and modified immediate (`COPY_CASES`), of
/// each Advanced SIMD instruction that takes its bytes one by one (`BYTE_CASES`) and of each Advanced SIMD
/// floating-point instruction whose lanes take a scalar one's formula (`LANEWISE_CASES`), of FMULX, FABD and the
/// compares (`LANE_ONLY_CASES`), of the pairwise and across-the-lanes ones (`PAIRWISE_CASES`), of FCVTL and FCVTN
/// (`CONVERSION_CASES`), and PMULL's (`POLYNOMIAL_CASES`); MRS's two states (`MRS_CASES`), MSR (register)'s
/// (`MSR_CASES`) and MSR (immediate)'s (`MSR_IMMEDIATE_CASES`), with the Neoverse V2's system register choices; and
/// the one state of each instruction the Neoverse V2 lacks
/// (`LACKED_CASES`), but the 10 hints among them, stated already.
const STEPPED: [(InstructionClass, usize); 11] = [
    (InstructionClass::DataProcessingImmediate, 32 + 8),
    (InstructionClass::DataProcessingRegister, 100 + 18),
    (InstructionClass::LoadsAndStores, 1 + 406 - 1),
    (
        InstructionClass::BranchesExceptionsAndSystem,
        49 + 85 - 8 + MRS_CASES + MSR_CASES + MSR_IMMEDIATE_CASES,
    ),
    (
        InstructionClass::FloatingPoint,
        72 + MOVE_CASES + UNROUNDED_CASES + ROUNDED_CASES,
    ),
    (
        InstructionClass::AdvancedSimd,
        38 + VECTOR_CASES
            + COPY_CASES
            + BYTE_CASES
            + SHIFT_CASES
            + LANEWISE_CASES
            + LANE_ONLY_CASES
            + PAIRWISE_CASES
            + CONVERSION_CASES
            + POLYNOMIAL_CASES
            + SATURATING_SHIFT_CASES
            + INTEGER_CONVERSION_CASES
            + ESTIMATE_CASES
            + FIXED_POINT_CASES
            + WIDENING_CASES,
    ),
    (InstructionClass::Sve, 313),
    (InstructionClass::Sme, 842),
    (InstructionClass::Cryptography, 22 + 9),
    (InstructionClass::PointerAuthentication, 43 + 17 - 1),
    (InstructionClass::MemoryTagging, 27),
];

/// The states the whole list steps: since a word decodes only as a listed instruction no other one takes precedence
/// over, the first in the list's order is the one Arm's decode gives, so these are the states of `STEPPED_BY_DECODE`.
/// And the listed instructions other than its own that a recorded word decodes as and whose step the relation states:
/// MRS for the state of MRS of CTR_EL0, a level's own instruction, among them.
const STEPPED_BY_LIST: usize = STEPPED_BY_DECODE;
const OTHER_DECODINGS: usize = 3 + 1;
/// The states whose one instruction Arm's decode gives the word, the inner one of those it decodes as, is stated: the
/// recorded one's 247 less those of HINT whose hint number names an instruction of its own, plus those of that
/// instruction (XPACLRI); and among them the words MSR (immediate), RETAASPPCR, RETABSPPCR and PRFM (register) hold but
/// CFINV, XAFLAG, AXFLAG, RETAA, RETAB and RPRFM take (250 on a chip that lacks no encoding); the states of the vector
/// table's instructions, of the floating-point moves, of those that round nothing and of those that round, of the
/// Advanced SIMD copies and modified immediates, of the bytewise ones, of the shifts by an immediate and of the
/// lanewise floating-point ones, of FMULX, FABD, the compares, the pairwise and across-the-lanes ones, FCVTL and FCVTN,
/// PMULL's two, the saturating shifts by an immediate and the conversions to and from integers, the estimates, steps,
/// FRECPX and FCVTXN, the conversions to and from fixed point by an immediate, the adds and subtracts long and wide,
/// MRS's two, MSR (register)'s and MSR (immediate)'s,
/// and that of MRS of CTR_EL0, whose word Arm's decode gives as MRS, stated with the chip's choices; and the states of
/// the instructions the Neoverse V2 lacks but the 10 hints among them.
const STEPPED_BY_DECODE: usize = 250
    + MRS_CASES
    + MSR_CASES
    + MSR_IMMEDIATE_CASES
    + 1
    + VECTOR_CASES
    + MOVE_CASES
    + UNROUNDED_CASES
    + ROUNDED_CASES
    + COPY_CASES
    + BYTE_CASES
    + SHIFT_CASES
    + LANEWISE_CASES
    + LANE_ONLY_CASES
    + PAIRWISE_CASES
    + CONVERSION_CASES
    + POLYNOMIAL_CASES
    + SATURATING_SHIFT_CASES
    + INTEGER_CONVERSION_CASES
    + ESTIMATE_CASES
    + FIXED_POINT_CASES
    + WIDENING_CASES
    + LACKED_CASES
    - 10;

/// The deciding state of each Advanced SIMD instruction of `simd.rs`'s vector table: ADD, SUB, MUL, PMUL, AND, BIC,
/// ORR, ORN, EOR, CMEQ, CMGT, CMHI, CMGE, CMHS, CMTST, SMAX, UMAX, SMIN, UMIN, SABD, UABD, SHADD, UHADD, SHSUB, UHSUB,
/// SRHADD, URHADD, SSHL, USHL, ADDP, SMAXP, UMAXP, SMINP, UMINP, UZP1, UZP2, TRN1, TRN2, ZIP1 and ZIP2 of vectors (40);
/// CMGT, CMEQ, CMGE, CMLT and CMLE with zero, ABS, NEG, SRSHL and URSHL, each of vectors and scalar (18); and ADD, SUB,
/// CMEQ, CMGT, CMHI, CMGE, CMHS, CMTST, SSHL and USHL scalar (10).
const VECTOR_CASES: usize = 40 + 18 + 10;

/// The deciding state of each FMOV: of a register, half, single and double precision (3); between a general-purpose and
/// a floating-point register, W and S, W and H, X and D, X and H, each way (8); to and from a vector's upper doubleword
/// (2); and of an immediate, half, single and double precision (3).
const MOVE_CASES: usize = 3 + 8 + 2 + 3;

/// The deciding state of each scalar floating-point instruction that rounds nothing, in half, single and double
/// precision: FABS, FNEG and FCSEL (9), FCMP and FCMPE of a register and with zero (12), and FCCMP and FCCMPE (6).
const UNROUNDED_CASES: usize = 3 + 3 + 3 + 12 + 6;

/// The deciding state of each scalar floating-point instruction that rounds, in half, single and double precision:
/// FMUL and FNMUL (6), SCVTF and UCVTF of a 32-bit and a 64-bit register, as an integer and as a fixed-point value
/// (24), FADD and FSUB (6), FMADD, FMSUB, FNMADD and FNMSUB (12), FDIV (3) and FSQRT (3); FMAX, FMIN, FMAXNM and
/// FMINNM (12); FCVT from each precision to each other one (6); and FCVTNS, FCVTNU, FCVTPS, FCVTPU, FCVTMS, FCVTMU, FCVTZS, FCVTZU, FCVTAS and FCVTAU into a W
/// and an X register (60) and FCVTZS and FCVTZU into a fixed-point value in either (12).
const ROUNDED_CASES: usize =
    3 + 3 + 2 * 2 * 2 * 3 + 3 + 3 + 4 * 3 + 3 + 3 + 4 * 3 + 6 + 5 * 2 * 2 * 3 + 2 * 2 * 3;

/// The deciding states of MRS: of CTR_EL0, whose value the Neoverse V2's choices fix, and of MIDR_EL1, which EL1 traps
/// with FEAT_IDST, as the Neoverse V2's choices say, and which is undefined without it.
const MRS_CASES: usize = 2;

/// The deciding state of each Advanced SIMD copy: DUP of an element, of a general-purpose register and to a scalar,
/// INS of a general-purpose register and of an element, UMOV to W and to X and SMOV to W and to X (9); and of each
/// modified immediate: MOVI of a shifted word, a shifted halfword, a word with ones shifted in, bytes, a doubleword of
/// bytes and a scalar doubleword, MVNI of a shifted word, a shifted halfword and a word with ones shifted in, ORR and BIC
/// of a shifted word and a shifted halfword, and FMOV of a half, single and double precision immediate (16).
const COPY_CASES: usize = 9 + 16;

/// The deciding state of each Advanced SIMD instruction that takes each byte of its result from one byte of its
/// operands: EXT, TBL and TBX of one to four registers, REV16, REV32, REV64, NOT, RBIT and CNT (15).
const BYTE_CASES: usize = 1 + 4 + 4 + 3 + 3;

/// The deciding state of each Advanced SIMD shift by an immediate that neither saturates nor converts: SSHR, USHR,
/// SRSHR, URSHR, SSRA, USRA, SRSRA, URSRA, SHL, SRI and SLI of vectors (11) and of a doubleword scalar (11), SHRN and
/// RSHRN (2), SSHLL and USHLL (2).
const SHIFT_CASES: usize = 11 + 11 + 2 + 2;

/// The deciding state of each Advanced SIMD floating-point instruction whose lanes take a scalar one's formula, of
/// half precision and of single or double: FADD, FSUB, FMUL, FDIV, FMAX, FMIN, FMAXNM, FMINNM, FMLA and FMLS of vectors
/// (20), FSQRT of a vector (2), and FMLA, FMLS and FMUL by element, of vectors and scalar (12).
const LANEWISE_CASES: usize = 10 * 2 + 2 + 3 * 2 * 2;

/// The deciding state of each Advanced SIMD floating-point instruction whose lanes only the Advanced SIMD forms have, of
/// half precision and of single or double: FMULX of vectors, scalar and by element of each (8), FABD of vectors and
/// scalar (4), FCMEQ, FCMGE, FCMGT, FACGE and FACGT of two registers, vector and scalar (20), and FCMEQ, FCMGE, FCMGT,
/// FCMLE and FCMLT with zero, vector and scalar (20).
const LANE_ONLY_CASES: usize = 4 * 2 + 2 * 2 + 5 * 2 * 2 + 5 * 2 * 2;

/// The deciding state of each pairwise floating-point instruction, of half precision and of single or double: FADDP,
/// FMAXP, FMINP, FMAXNMP and FMINNMP of vectors and scalar (20); and of each across the lanes, FMAXV, FMINV, FMAXNMV and
/// FMINNMV (8).
const PAIRWISE_CASES: usize = 5 * 2 * 2 + 4 * 2;

/// The deciding state of FCVTL and of FCVTN.
const CONVERSION_CASES: usize = 2;

/// The deciding states of PMULL: of bytes (size 00) and of doublewords (size 11, which the Neoverse V2's FEAT_PMULL
/// gives).
const POLYNOMIAL_CASES: usize = 2;

/// The deciding state of each saturating shift by an immediate, of vectors and scalar: SQSHL, SQSHLU, UQSHL, SQSHRN,
/// SQRSHRN, SQSHRUN, SQRSHRUN, UQSHRN and UQRSHRN (18).
const SATURATING_SHIFT_CASES: usize = 9 * 2;

/// The deciding state of each conversion to an integer as wide as the lane (FCVTNS, FCVTNU, FCVTPS, FCVTPU, FCVTMS,
/// FCVTMU, FCVTZS, FCVTZU, FCVTAS, FCVTAU) and from one (SCVTF, UCVTF), of vectors and scalar, of half precision and of
/// single or double (48).
const INTEGER_CONVERSION_CASES: usize = 12 * 2 * 2;

/// The deciding state of FRECPE, FRSQRTE, FRECPS and FRSQRTS, of vectors and scalar, of half precision and of single or
/// double (16), of FRECPX of half precision and of single or double (2), and of FCVTXN, vector and scalar (2).
const ESTIMATE_CASES: usize = 4 * 2 * 2 + 2 + 2;

/// The deciding state of each conversion to fixed point (FCVTZS, FCVTZU) and from it (SCVTF, UCVTF) by an immediate, of
/// vectors and scalar (8).
const FIXED_POINT_CASES: usize = 4 * 2;

/// The deciding state of SADDL, UADDL, SSUBL, USUBL, SADDW, UADDW, SSUBW and USUBW (8).
const WIDENING_CASES: usize = 8;

/// The deciding states of MSR (register), stated with the Neoverse V2's choices: one of a register the state holds,
/// and one of SVCR, a register of FEAT_SME, which the Neoverse V2 lacks (undefined).
const MSR_CASES: usize = 2;

/// The deciding states of MSR (immediate) whose word is its own (its states of CFINV's and XAFLAG's words are among the
/// 250): a write of SSBS, one of DIT and two of TCO, stated with the Neoverse V2's choices.
const MSR_IMMEDIATE_CASES: usize = 4;

/// The deciding state of each of the 1835 listed instructions the Neoverse V2 lacks: 1825 undefined, and 10 hints that
/// change nothing.
const LACKED_CASES: usize = 1835;

#[test]
fn every_deciding_state_steps_through_the_step_relation_as_the_chip_did() {
    let stepped = step_relation::check_recording(
        &recording(),
        &step_relation::NEOVERSE_V2_FEATURES,
        &[],
        Some(NEOVERSE_V2_SYSTEM_REGISTERS),
    );
    eprintln!("{stepped:?}");
    assert_eq!(stepped.cases, recording().count_cases());
    assert_eq!(stepped.lacked, LACKED_CASES);
    assert_eq!(stepped.fetch_faults, 0);
    assert_eq!(
        stepped.stepped(),
        STEPPED.iter().map(|(_, cases)| cases).sum()
    );
    assert!(stepped.by_class.into_iter().collect::<Vec<_>>() == STEPPED);
    assert_eq!(
        (stepped.by_list, stepped.other_decodings),
        (STEPPED_BY_LIST, OTHER_DECODINGS)
    );
    assert_eq!(stepped.by_decode, STEPPED_BY_DECODE);
}
