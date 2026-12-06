//! Stops, run: a piece is run on a chip model that shares no code with the translator (the processor-architecture
//! crate's ARM64, written from Arm's pseudocode), and before every word it runs the run is stopped there, as an
//! interrupt of the machine way or a fault stops it, and the stop is resolved by the piece's position map alone
//! (guest-cpu `position.rs`, written again here from its documentation):
//!
//! - the span holding the word gives the guest instruction and its side of the commit point: before it the guest is at
//!   that instruction, after it the guest goes on where the span's `Resume` says, at an address, at the address held in
//!   a host register or a word of the register page (untagged as the guest's branches untag it), or at the guest
//!   address of the entry slot whose address is held there;
//! - the span's fix-ups are made first (a constant or address built in a host register, a register moved, an
//!   exclusive store's status), then each guest register is read where the span's relocations say it is, a withheld
//!   one, not relocated, from its word of the register page (thread_state.rs `RegisterPage`: x18, x23 and x28 at bytes
//!   0, 8 and 16; in process u's and the base's guest values at 128 and 136, the words after the page);
//! - the count is the count register (x18) less the span's lead, and the exclusive monitor the register page's (its
//!   bytes, 0 when nothing is remembered, and address), a remembering or forgetting fix-up made.
//!
//! The guest's own words, run on the same model at their guest addresses as a chip of the CPU we present runs them,
//! give the states the guest goes through, a reference that shares no code with the translator: an instruction of a
//! feature we present with each behavior the model lists for a chip with it, never as a chip without it; a word of a
//! feature we do not present, by the model's list and by Arm's forms and decode checks, raising an undefined
//! instruction, a hint excepted; a word no listed instruction has raising one too; the system instructions the model
//! knows no behavior of as EL0 has them under Linux. Each stop must resolve to one of them, never to an earlier one
//! than the stop before it resolved to: its program counter, every general register, the stack pointer, the
//! condition flags, the vector registers, the exclusive monitor's address, the count of the guest's events (each call, return and jump through a register, and each direct
//! branch to its own address or back, taken or not: guest-cpu `counted`, docs/native.md section 4) and the guest's
//! data and stack. Where the piece leaves to an exit's slot, the state then must be the guest's at the slot's guest
//! address. A floor call the inside answers by going on (the float status calls and a jump's last target) goes on at
//! the word after it.
//!
//! Each word the piece runs must do the same on every chip the model lists that Linux may run on (every behavior of a
//! case Arm leaves open, the stack pointer's alignment checked): only a fault address's top four bits may differ. So no
//! translated word is CONSTRAINED UNPREDICTABLE, such as a load pair naming one register twice, whichever way it ran.

use std::borrow::Cow;
use std::cmp::Reverse;

use wcontainers_arm64::way::{Kept, SLOT_BITS};
use wcontainers_arm64::{Arm64 as Translating, Way};
use wcontainers_guest_cpu::Translation;
use wcontainers_guest_cpu::position::{Fixup, Held, Resume, Side, Span, Stopping};
use wcontainers_processor_architecture::{
    MemoryDelta, MemorySnapshot, ProcessorArchitecture, Simulator,
};
use wcontainers_processor_architecture_arm64::{
    Arm64, ConditionFlags, DataAccess, Exception, ExclusiveMonitor, InstructionFetch,
    MisalignedExclusive, MisalignedStackPointer, PagePermission, PreciseInstruction, Processor,
    StoreAcrossFault, User, ZERO_PROCESSOR,
};
use wcontainers_translator::{LookAhead, NativeRequest, translate_instructions};

const GUEST: u64 = 0x40_1000;
const SLOT: u16 = 3;
/// The window of slot 3 (way.rs `SLOT_BITS`).
const WINDOW: u64 = (SLOT as u64) << SLOT_BITS;
/// Where the model holds the translated words and the register page x28 names.
const CODE: u64 = 0x7000_0000;
const PAGE_X28: u64 = 0x7100_0000;
const PAGE_BYTES: u64 = 4096;
/// Two pages of guest data, and two of stack, the stack pointer between them.
const DATA: u64 = 0x3000;
const STACK: u64 = 0x8000;
const SP: u64 = 0x9000;
/// What the count register starts with.
const COUNT_AT_START: u64 = 1000;
/// The floor's entries (way.rs `PROCESS_ENTRIES`, `IN_PROCESS_ENTRIES`, `PROCESS_ENTRY_BYTES`).
const PROCESS_ENTRIES: u64 = (1 << 45) + 16;
const IN_PROCESS_ENTRIES: u64 = (1 << 45) + (1 << 32) + 16;
/// The calls into the inside (guest-cpu `InsideCall`, by code).
const EXIT: u16 = 0;
const ANSWER: u16 = 1;
const FLOAT_BEFORE: u16 = 2;
const FLOAT_AFTER: u16 = 3;
const TRAP: u16 = 4;
const MISALIGNED: u16 = 5;
const UNREACHABLE: u16 = 6;
const LAST_TARGET: u16 = 7;
/// `svc #0`, and the result the inside gives every system call here.
const SVC: u32 = 0xd400_0001;

/// The most words a piece's run is followed for, and so the most instructions the guest's own run is.
const PIECE_WORDS: usize = 100_000;

/// Whether `word` is a system call: `svc #imm`, any immediate (Arm ARM SVC: 0xd4000001 with imm16 in bits 5 to 20;
/// Linux takes the call whatever the immediate).
fn is_system_call(word: u32) -> bool {
    word & 0xffe0_001f == SVC
}

const SYSTEM_CALL_RESULT: u64 = 0x05ca_11ed;

/// Whether the inside answers the word: a system call, or `ic ivau` (Arm ARM: SYS op1 3, CRn 7, CRm 5, op2 1), after
/// which it drops what it translated from that line.
fn is_answered(word: u32) -> bool {
    is_system_call(word) || word & 0xffff_ffe0 == 0xd50b_7520
}
/// The bits of FPCR the CPU we present has (thread_state.rs `FPCR_BITS`): a write of every bit keeps these.
const FPCR_BITS: u64 = 0x07c0_0000;
/// The value of CTR_EL0 the CPU we present has (arm64 lib.rs `CACHE_TYPE`).
const CACHE_TYPE: u64 = 0x8444_c004;

const WINDOW_WAY: Way = Way::InProcess {
    slot: SLOT,
    displaced: false,
    kept: Kept::USUAL,
};
const DISPLACED_WAY: Way = Way::InProcess {
    slot: SLOT,
    displaced: true,
    kept: Kept::USUAL,
};
const ALL_WAYS: [Way; 4] = [Way::Machine, Way::Process, WINDOW_WAY, DISPLACED_WAY];

/// The slot table each way's exits branch into (way.rs `slot_table`: the mirror above 2^47 in the machine way, 2^46
/// in the others, with the window's slot above it in process unless displaced).
fn table(way: &Way) -> u64 {
    match way {
        Way::Machine => u64::MAX << 47,
        Way::InProcess {
            displaced: false, ..
        } => (1 << 46) | WINDOW << 2,
        _ => 1 << 46,
    }
}

/// Where a guest address is in memory: its window's in process.
fn host(way: &Way, guest: u64) -> u64 {
    match way {
        Way::InProcess { .. } => WINDOW + guest,
        _ => guest,
    }
}

/// The host stack pointer less the guest's: the window's base in process, unless displaced (way.rs `stack_base`).
fn stack_base(way: &Way) -> u64 {
    match way {
        Way::InProcess {
            displaced: false, ..
        } => WINDOW,
        _ => 0,
    }
}

/// The word of the register page that keeps a withheld register's guest value, if the way withholds it.
fn withheld_at(way: &Way, register: usize) -> Option<u64> {
    match (register, way) {
        (18, _) => Some(0),
        (23, _) => Some(8),
        (28, _) => Some(16),
        (15, Way::InProcess { .. }) => Some(128),
        (24, Way::InProcess { .. }) => Some(136),
        _ => None,
    }
}

/// The register page's exclusive monitor: its bytes (0: nothing remembered), address, low and high words
/// (thread_state.rs `RegisterPage`).
const EXCLUSIVE_BYTES: u64 = 96;
const EXCLUSIVE_ADDRESS: u64 = 104;
const EXCLUSIVE_LOW: u64 = 112;
const EXCLUSIVE_HIGH: u64 = 120;

/// A guest address as the guest's branches use it: the top byte cleared unless bit 55 is set (Arm ARM, TBI).
fn untagged(address: u64) -> u64 {
    if address >> 55 & 1 == 0 {
        address & ((1 << 56) - 1)
    } else {
        address
    }
}

/// A model chip: each listed instruction's fixed bits, those that fix most bits first, and its first known behavior.
type Chip = Vec<(
    u32,
    u32,
    Option<<Arm64<User> as ProcessorArchitecture>::PreciseInstruction>,
)>;

type Behavior = <Arm64<User> as ProcessorArchitecture>::PreciseInstruction;

/// The optional features the CPU we present has, by Arm's names: those whose `AT_HWCAP` bits the kernel reports (FP,
/// ASIMD, CRC32, ATOMICS: abi `HWCAP`, which the translator's `forms::OFFERED_FEATURES` must match).
const PRESENTED: [&str; 4] = ["FEAT_FP", "FEAT_AdvSIMD", "FEAT_CRC32", "FEAT_LSE"];

/// A condition over feature names and a word's fields, read as Arm writes its form conditions (`!`, `&&`, `||`,
/// brackets, `true`, `FEAT_` names, `Field=='bits'`, `Field!='bits'` and `FieldIN{'bits',...}`, `x` any bit) and as
/// the model's list writes its feature column (`base`, `&`, `|`, brackets): a feature holds where the CPU we present
/// has it ([`PRESENTED`]).
struct Holds<'a> {
    fields: &'a [(String, u32, u32)],
    word: u32,
}

impl Holds<'_> {
    fn of(&self, condition: &str) -> bool {
        let mut rest = condition;
        let value = self.any(&mut rest);
        assert_eq!(rest.trim(), "", "the whole condition {condition:?} is read");
        value
    }

    fn any(&self, rest: &mut &str) -> bool {
        let mut value = self.all(rest);
        loop {
            let trimmed = rest.trim_start();
            let Some(after) = trimmed.strip_prefix("||").or(trimmed.strip_prefix('|')) else {
                return value;
            };
            *rest = after;
            value |= self.all(rest);
        }
    }

    fn all(&self, rest: &mut &str) -> bool {
        let mut value = self.one(rest);
        loop {
            let trimmed = rest.trim_start();
            let Some(after) = trimmed.strip_prefix("&&").or(trimmed.strip_prefix('&')) else {
                return value;
            };
            *rest = after;
            value &= self.one(rest);
        }
    }

    fn one(&self, rest: &mut &str) -> bool {
        let trimmed = rest.trim_start();
        if let Some(after) = trimmed.strip_prefix('!') {
            *rest = after;
            return !self.one(rest);
        }
        if let Some(after) = trimmed.strip_prefix('(') {
            *rest = after;
            let value = self.any(rest);
            *rest = rest
                .trim_start()
                .strip_prefix(')')
                .unwrap_or_else(|| panic!("a closing bracket in {rest:?}"));
            return value;
        }
        let end = trimmed
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '{'))
            .unwrap_or(trimmed.len());
        let (name, after) = trimmed.split_at(end);
        *rest = after;
        if name == "true" || name == "base" {
            return true;
        }
        if name.starts_with("FEAT_") {
            return PRESENTED.contains(&name);
        }
        let set = name.strip_suffix("IN{");
        let field_name = set.unwrap_or(name);
        let &(_, low, width) = self
            .fields
            .iter()
            .find(|(f, ..)| f == field_name)
            .unwrap_or_else(|| panic!("a field {field_name}"));
        let field = self.word >> low & ((1u64 << width) - 1) as u32;
        // One quoted pattern, most significant bit first, after `rest`'s start.
        let pattern = |rest: &mut &str| {
            let inner = rest.strip_prefix('\'').expect("a quoted pattern");
            let close = inner.find('\'').expect("a closing quote");
            *rest = &inner[close + 1..];
            let bits = &inner[..close];
            bits.chars()
                .rev()
                .enumerate()
                .all(|(bit, c)| c == 'x' || u32::from(c == '1') == field >> bit & 1)
        };
        if set.is_some() {
            let mut any = false;
            loop {
                any |= pattern(rest);
                match rest.strip_prefix(',') {
                    Some(after) => *rest = after,
                    None => break,
                }
            }
            *rest = rest.strip_prefix('}').expect("a closing brace");
            any
        } else if let Some(after) = rest.strip_prefix("==") {
            *rest = after;
            pattern(rest)
        } else if let Some(after) = rest.strip_prefix("!=") {
            *rest = after;
            !pattern(rest)
        } else {
            panic!("a comparison after {name}")
        }
    }
}

/// Whether a chip of the CPU we present has an instruction of the model's list: its feature column holds.
fn presented(feature: &str) -> bool {
    Holds {
        fields: &[],
        word: 0,
    }
    .of(feature)
}

/// One of Arm's forms (crates/arm64/arm/a64-forms.txt, taken from Arm's machine readable specification): its fixed
/// bits, the condition under which it exists, and its fields.
struct ArmForm {
    name: String,
    mask: u32,
    value: u32,
    condition: String,
    fields: Vec<(String, u32, u32)>,
}

/// Arm's forms, and for each value of a word's bits 31 to 21 the forms whose fixed bits there agree with it.
fn arm_forms() -> &'static (Vec<ArmForm>, Vec<Vec<usize>>) {
    static FORMS: std::sync::OnceLock<(Vec<ArmForm>, Vec<Vec<usize>>)> = std::sync::OnceLock::new();
    FORMS.get_or_init(|| {
        let forms: Vec<ArmForm> = include_str!("../../arm64/arm/a64-forms.txt")
            .lines()
            .filter(|line| !line.starts_with('#') && !line.is_empty())
            .map(|line| {
                let parts: Vec<&str> = line.split(' ').collect();
                let hex = |s: &str| u32::from_str_radix(&s[2..], 16).expect("hexadecimal");
                ArmForm {
                    name: parts[0].to_string(),
                    condition: parts[2].to_string(),
                    mask: hex(parts[3]),
                    value: hex(parts[4]),
                    fields: parts[7..]
                        .iter()
                        .map(|field| {
                            let f: Vec<&str> = field.split(':').collect();
                            (
                                f[0].to_string(),
                                f[1].parse().expect("a low bit"),
                                f[2].parse().expect("a width"),
                            )
                        })
                        .collect(),
                }
            })
            .collect();
        let top = u32::MAX << 21;
        let index = (0..1u32 << 11)
            .map(|key| {
                (forms.iter().enumerate())
                    .filter(|(_, f)| (key << 21 ^ f.value) & f.mask & top == 0)
                    .map(|(k, _)| k)
                    .collect()
            })
            .collect();
        (forms, index)
    })
}

/// The features Arm's decode pseudocode checks within a form, beyond its condition, by form (Arm ARM: PMULL, `if size
/// == '11' && !IsFeatureImplemented(FEAT_PMULL) then UNDEFINED`; SCVTF, UCVTF, FCVTZS and FCVTZU (vector and scalar,
/// fixed-point), `if immh == '001x' && !IsFeatureImplemented(FEAT_FP16) then UNDEFINED`); and for MRS and MSR
/// (register), the feature each system register EL0 may reach exists with (Arm's register index: DIT FEAT_DIT, SSBS
/// FEAT_SSBS, TCO FEAT_MTE, RNDR and RNDRRS FEAT_RNG, CNTPCTSS_EL0 and CNTVCTSS_EL0 FEAT_ECV, SVCR FEAT_SME, TPIDR2_EL0
/// FEAT_SME): an access to one without it is UNDEFINED.
const DECODE_CHECKS: [(&str, &str); 25] = [
    ("PMULL_asimddiff_L", "(size!='11'||FEAT_PMULL)"),
    ("SCVTF_asimdshf_C", FP16_FIXED_POINT),
    ("UCVTF_asimdshf_C", FP16_FIXED_POINT),
    ("FCVTZS_asimdshf_C", FP16_FIXED_POINT),
    ("FCVTZU_asimdshf_C", FP16_FIXED_POINT),
    ("SCVTF_asisdshf_C", FP16_FIXED_POINT),
    ("UCVTF_asisdshf_C", FP16_FIXED_POINT),
    ("FCVTZS_asisdshf_C", FP16_FIXED_POINT),
    ("FCVTZU_asisdshf_C", FP16_FIXED_POINT),
    (
        "MRS_RS_systemmove",
        "(!(o0=='1'&&op1=='011'&&CRn=='0100'&&CRm=='0010'&&op2=='101')||FEAT_DIT)",
    ),
    (
        "MSR_SR_systemmove",
        "(!(o0=='1'&&op1=='011'&&CRn=='0100'&&CRm=='0010'&&op2=='101')||FEAT_DIT)",
    ),
    (
        "MRS_RS_systemmove",
        "(!(o0=='1'&&op1=='011'&&CRn=='0100'&&CRm=='0010'&&op2=='110')||FEAT_SSBS)",
    ),
    (
        "MSR_SR_systemmove",
        "(!(o0=='1'&&op1=='011'&&CRn=='0100'&&CRm=='0010'&&op2=='110')||FEAT_SSBS)",
    ),
    (
        "MRS_RS_systemmove",
        "(!(o0=='1'&&op1=='011'&&CRn=='0100'&&CRm=='0010'&&op2=='111')||FEAT_MTE)",
    ),
    (
        "MSR_SR_systemmove",
        "(!(o0=='1'&&op1=='011'&&CRn=='0100'&&CRm=='0010'&&op2=='111')||FEAT_MTE)",
    ),
    (
        "MRS_RS_systemmove",
        "(!(o0=='1'&&op1=='011'&&CRn=='0010'&&CRm=='0100'&&op2=='00x')||FEAT_RNG)",
    ),
    (
        "MSR_SR_systemmove",
        "(!(o0=='1'&&op1=='011'&&CRn=='0010'&&CRm=='0100'&&op2=='00x')||FEAT_RNG)",
    ),
    (
        "MRS_RS_systemmove",
        "(!(o0=='1'&&op1=='011'&&CRn=='1110'&&CRm=='0000'&&op2=='101')||FEAT_ECV)",
    ),
    (
        "MSR_SR_systemmove",
        "(!(o0=='1'&&op1=='011'&&CRn=='1110'&&CRm=='0000'&&op2=='101')||FEAT_ECV)",
    ),
    (
        "MRS_RS_systemmove",
        "(!(o0=='1'&&op1=='011'&&CRn=='1110'&&CRm=='0000'&&op2=='110')||FEAT_ECV)",
    ),
    (
        "MSR_SR_systemmove",
        "(!(o0=='1'&&op1=='011'&&CRn=='1110'&&CRm=='0000'&&op2=='110')||FEAT_ECV)",
    ),
    (
        "MRS_RS_systemmove",
        "(!(o0=='1'&&op1=='011'&&CRn=='0100'&&CRm=='0010'&&op2=='010')||FEAT_SME)",
    ),
    (
        "MSR_SR_systemmove",
        "(!(o0=='1'&&op1=='011'&&CRn=='0100'&&CRm=='0010'&&op2=='010')||FEAT_SME)",
    ),
    (
        "MRS_RS_systemmove",
        "(!(o0=='1'&&op1=='011'&&CRn=='1101'&&CRm=='0000'&&op2=='101')||FEAT_SME)",
    ),
    (
        "MSR_SR_systemmove",
        "(!(o0=='1'&&op1=='011'&&CRn=='1101'&&CRm=='0000'&&op2=='101')||FEAT_SME)",
    ),
];

/// SCVTF, UCVTF, FCVTZS and FCVTZU with a fixed point: half precision where immh is 001x.
const FP16_FIXED_POINT: &str = "(immh!='001x'||FEAT_FP16)";

/// Whether the word is an instruction of the CPU we present by Arm's forms: one of them has its fixed bits, and its
/// condition, and any feature its decode checks ([`DECODE_CHECKS`]), hold with the features we present.
fn arm_presented(word: u32) -> bool {
    let (forms, index) = arm_forms();
    index[(word >> 21) as usize].iter().any(|&k| {
        let form = &forms[k];
        let holds = Holds {
            fields: &form.fields,
            word,
        };
        word & form.mask == form.value
            && holds.of(&form.condition)
            && (DECODE_CHECKS.iter())
                .filter(|(name, _)| *name == form.name)
                .all(|(_, check)| holds.of(check))
    })
}

/// The model's listed instructions with their fixed bits, those that fix most bits first, so that a word's first match
/// is its instruction.
type Listing = Vec<(
    u32,
    u32,
    <Arm64<User> as ProcessorArchitecture>::Instruction,
)>;

fn listing() -> &'static Listing {
    static LISTING: std::sync::OnceLock<Listing> = std::sync::OnceLock::new();
    LISTING.get_or_init(|| {
        let mut listing: Listing = Arm64::<User>::list_instructions()
            .map(|i| {
                let fixed = i.to_fixed_bits();
                (fixed.mask, fixed.value, i)
            })
            .collect();
        listing.sort_by_key(|(mask, ..)| Reverse(mask.count_ones()));
        listing
    })
}

/// The model's listed instruction of a word ([`listing`]).
fn listed(word: u32) -> Option<<Arm64<User> as ProcessorArchitecture>::Instruction> {
    (listing().iter())
        .find(|(mask, value, _)| word & mask == *value)
        .map(|&(.., i)| i)
}

/// Whether a guest word raises an undefined instruction on a chip of the CPU we present before it does anything (Arm
/// ARM: an unallocated encoding, or one of a feature the chip lacks, is UNDEFINED): no instruction of the model's list
/// has it (the list holds every A64 encoding of Arm's release, the operand values its conditions exclude left out), or
/// no form of Arm's that exists on the CPU we present has it, and the model's instruction of it is not a hint, which a
/// chip without its feature runs as that hint.
fn raises_undefined(word: u32) -> bool {
    match listed(word) {
        None => true,
        Some(i) => {
            !arm_presented(word)
                && !i
                    .to_every_level()
                    .is_some_and(|i| i.is_executed_as_hint_without_feature())
        }
    }
}

/// Every behavior a chip of the CPU we present may have for the instruction (the model lists each chip's, those of a
/// chip without the instruction's feature too): where the CPU we present has the feature, every one but a chip's
/// without it; where it has not, a chip's without it, or all the model lists where it lists none such (a hint, which a
/// chip without its feature runs as that hint). A word of it the CPU we present lacks by Arm's forms raises at once
/// ([`raises_undefined`]).
fn presented_behaviors(
    instruction: <Arm64<User> as ProcessorArchitecture>::Instruction,
) -> Vec<Behavior> {
    let all: Vec<Behavior> = Arm64::<User>::list_known_behaviors(instruction).collect();
    let lacking = |b: &Behavior| matches!(b, PreciseInstruction::Unimplemented(_));
    let feature = instruction
        .to_every_level()
        .and_then(|i| i.to_record())
        .map(|record| record.feature);
    match feature {
        Some(feature) if !presented(feature) && all.iter().any(lacking) => {
            all.into_iter().filter(lacking).collect()
        }
        Some(feature) if !presented(feature) => all,
        _ => all.into_iter().filter(|b| !lacking(b)).collect(),
    }
}

/// The name of a behavior's kind in the model, to count agreements by: a documented instruction, a load or store, a
/// chip's without the feature, or another.
fn kind_of_behavior(behavior: &Behavior) -> &'static str {
    match behavior {
        PreciseInstruction::Documented(_) => "Documented",
        PreciseInstruction::LoadStore { .. } => "LoadStore",
        PreciseInstruction::Unimplemented(_) => "Unimplemented",
        _ => "other",
    }
}

/// The chip of the CPU we present: each instruction of the [`listing`], in its order, with its first behavior a chip of
/// it may have ([`presented_behaviors`]).
fn chip() -> Chip {
    (listing().iter())
        .map(|&(mask, value, instruction)| {
            (
                mask,
                value,
                presented_behaviors(instruction).into_iter().next(),
            )
        })
        .collect()
}

/// The host's chip: where the manual leaves a load's or store's behavior open, or chips differ, the behavior least like
/// the guest's that a chip running Linux may have: a store that faults part-way writes the bytes below the fault, an
/// exclusive or acquire access within sixteen bytes runs unaligned, and the rest of the choices are the last the model
/// lists; but the stack pointer's alignment is always checked, as Linux has every chip check it (SA0). Every other
/// instruction behaves as [`chip`]'s.
fn host_chip() -> Chip {
    let hardware = |b: &<Arm64<User> as ProcessorArchitecture>::PreciseInstruction| match b {
        PreciseInstruction::LoadStore { choices, .. } => (choices.misaligned_stack_pointer
            != Some(MisalignedStackPointer::Accesses))
        .then_some((
            choices.across_fault == Some(StoreAcrossFault::WritesBytesBelowFault),
            choices.misaligned_exclusive == Some(MisalignedExclusive::WithinSixteenBytes),
        )),
        PreciseInstruction::Structure { choices, .. } => {
            (choices.misaligned_stack_pointer == MisalignedStackPointer::Faults).then_some((
                choices.across_fault == Some(StoreAcrossFault::WritesBytesBelowFault),
                false,
            ))
        }
        _ => None,
    };
    let mut chip: Chip = Arm64::<User>::list_instructions()
        .map(|instruction| {
            let fixed = instruction.to_fixed_bits();
            let behaviors: Vec<_> = Arm64::<User>::list_known_behaviors(instruction).collect();
            let open = (behaviors.iter().enumerate())
                .filter_map(|(k, b)| hardware(b).map(|(across, unaligned)| (across, unaligned, k)))
                .max()
                .map(|(.., k)| behaviors[k]);
            (fixed.mask, fixed.value, open.or(behaviors.first().copied()))
        })
        .collect();
    chip.sort_by_key(|(mask, ..)| Reverse(mask.count_ones()));
    chip
}

/// [`chip`], [`host_chip`] and [`host_choices`], made once for every run.
fn chips() -> &'static (Chip, Chip, Choices) {
    static CHIPS: std::sync::OnceLock<(Chip, Chip, Choices)> = std::sync::OnceLock::new();
    CHIPS.get_or_init(|| (chip(), host_chip(), host_choices()))
}

/// Every behavior a chip running Linux may have for each listed load and store: each the model lists for a case Arm
/// leaves open, but with the stack pointer's alignment checked (SA0); every other instruction its first behavior alone.
/// Those that fix most bits first.
type Choices = Vec<(
    u32,
    u32,
    Vec<<Arm64<User> as ProcessorArchitecture>::PreciseInstruction>,
)>;

fn host_choices() -> Choices {
    let linux = |b: &<Arm64<User> as ProcessorArchitecture>::PreciseInstruction| match b {
        PreciseInstruction::LoadStore { choices, .. } => {
            choices.misaligned_stack_pointer != Some(MisalignedStackPointer::Accesses)
        }
        PreciseInstruction::Structure { choices, .. } => {
            choices.misaligned_stack_pointer == MisalignedStackPointer::Faults
        }
        _ => false,
    };
    let mut choices: Choices = Arm64::<User>::list_instructions()
        .map(|instruction| {
            let fixed = instruction.to_fixed_bits();
            let all: Vec<_> = Arm64::<User>::list_known_behaviors(instruction).collect();
            let behaviors = if all.iter().any(linux) {
                all.into_iter().filter(linux).collect()
            } else {
                all.into_iter().take(1).collect()
            };
            (fixed.mask, fixed.value, behaviors)
        })
        .collect();
    choices.sort_by_key(|(mask, ..)| Reverse(mask.count_ones()));
    choices
}

/// What one behavior of `word` does from `processor`: the processor after it and the memory it writes.
fn outcome(
    behavior: &<Arm64<User> as ProcessorArchitecture>::PreciseInstruction,
    processor: &Processor<()>,
    memory: &Memory,
) -> (Processor<()>, Memory) {
    let mut changes: Vec<MemoryDelta<'_, Arm64<User>>> = Vec::new();
    let snapshot = MemorySnapshot {
        mutations: memory.as_slice(),
    };
    let Ok(after) = behavior.simulate(processor, snapshot, &mut changes);
    (
        after.processor,
        changes.into_iter().map(MemoryDelta::into_owned).collect(),
    )
}

/// Whether every behavior a chip running Linux may have for the host word `word` ([`host_choices`]) does the same from
/// `processor`: where Arm leaves a case open (CONSTRAINED UNPREDICTABLE, IMPLEMENTATION DEFINED), a translated word
/// must not be in it. The first behavior that differs from the first, by its index, if any.
fn differs(
    choices: &Choices,
    word: u32,
    processor: &Processor<()>,
    memory: &Memory,
) -> Option<usize> {
    let (.., behaviors) = choices
        .iter()
        .find(|(mask, value, _)| word & mask == *value)?;
    let first = outcome(behaviors.first()?, processor, memory);
    (1..behaviors.len()).find(|&k| outcome(&behaviors[k], processor, memory) != first)
}

type Memory = Vec<MemoryDelta<'static, Arm64<User>>>;

fn page(
    at: u64,
    data_access: DataAccess,
    fetch: InstructionFetch,
    bytes: Vec<u8>,
) -> [MemoryDelta<'static, Arm64<User>>; 2] {
    let first = at & !(PAGE_BYTES - 1);
    let end = (at + bytes.len() as u64).div_ceil(PAGE_BYTES) * PAGE_BYTES;
    [
        MemoryDelta::PermissionAssignment {
            addresses: first..end,
            permission: PagePermission::Mapped {
                data_access,
                instruction_fetch: fetch,
            },
        },
        MemoryDelta::ValueAssignment {
            start: at,
            bytes: Cow::Owned(bytes),
        },
    ]
}

/// The bytes the memory holds at `at`: the last value written to each.
fn bytes_at<const N: usize>(memory: &[MemoryDelta<'static, Arm64<User>>], at: u64) -> [u8; N] {
    let mut bytes = [0u8; N];
    for delta in memory {
        if let MemoryDelta::ValueAssignment {
            start,
            bytes: value,
        } = delta
        {
            let end = *start + value.len() as u64;
            if end <= at || at + N as u64 <= *start {
                continue;
            }
            for (k, byte) in bytes.iter_mut().enumerate() {
                let address = at + k as u64;
                if (*start..end).contains(&address) {
                    *byte = value[(address - start) as usize];
                }
            }
        }
    }
    bytes
}

fn word_at(memory: &Memory, at: u64) -> u64 {
    u64::from_le_bytes(bytes_at::<8>(memory, at))
}

/// Runs the word `word` as its first known behavior simulates it on `processor`; the exception it raised, if any.
fn simulate(
    chip: &Chip,
    word: u32,
    processor: &mut Processor<()>,
    memory: &mut Memory,
) -> Option<Exception> {
    let Some(precise) = chip
        .iter()
        .find(|(mask, value, _)| word & mask == *value)
        .and_then(|(.., first)| *first)
    else {
        return at_el0(word, processor, memory);
    };
    let mut changes: Vec<MemoryDelta<'_, Arm64<User>>> = Vec::new();
    let snapshot = MemorySnapshot {
        mutations: memory.as_slice(),
    };
    let at = processor.program_counter;
    let Ok(after) = precise.simulate(processor, snapshot, &mut changes);
    *processor = after.processor;
    memory.extend(changes.into_iter().map(MemoryDelta::into_owned));
    // A read EL1 traps that Linux answers: the register gets the answer, the run goes on after the word.
    if let Some(Exception::SystemAccessTrapped(access)) = processor.exception
        && let Some(value) = linux_emulates(&access)
    {
        processor.exception = None;
        if let Some(x) = processor
            .general_purpose_registers
            .get_mut(usize::from(access.rt))
        {
            *x = value;
        }
        processor.program_counter = at + 4;
    }
    processor.exception.take()
}

/// What Linux answers for a read at EL0 of a register EL1 traps, for the CPU we present; `None` where it answers
/// none (SIGILL). From Linux's documentation (arch/arm64/cpu-feature-registers): it emulates `mrs` of op0 3, op1 0,
/// CRn 0, CRm 0 or 2 to 7. Of CRm 0 it answers MIDR_EL1 (op2 0, the one we present: Arm, part 0xd08, r0p3), MPIDR_EL1
/// (op2 5, bit 31 only) and REVIDR_EL1 (op2 6, 0), and no other. In the rest, a field of a feature we present
/// (FEAT_FP, FEAT_AdvSIMD, FEAT_CRC32, FEAT_LSE) holds that feature's value from the Arm ARM, and every other field
/// the value that says a feature is not there, which for some fields is not 0. Linux 7.0 on the ARM64 machine shows
/// those (MEASURED, run 21): ID_AA64PFR0_EL1 EL0 and EL1 1 (64-bit only), ID_AA64DFR0_EL1 DebugVer 6 (Armv8 debug),
/// ID_AA64MMFR0_EL1 TGran4 and TGran64 0xf (not supported), TGran16_2, TGran64_2 and TGran4_2 1 (as stage 1).
/// The model traps only reads of op0 3, and of op1 0 only those of CRn 0 (MEASURED in run 21 over every `mrs` and
/// `msr` word), so op1 and CRm are all that tell Linux's space here.
fn linux_emulates(access: &wcontainers_processor_architecture_arm64::SystemAccess) -> Option<u64> {
    if access.op1 != 0 || access.crm == 1 {
        return None;
    }
    Some(match (access.crm, access.op2) {
        (0, 0) => 0x41 << 24 | 0xf << 16 | 0xd08 << 4 | 3,
        (0, 5) => 1 << 31,
        (0, 6) => 0,
        (0, _) => return None,
        // ID_AA64PFR0_EL1: EL0 [3:0] and EL1 [7:4] 1; FP [19:16] and AdvSIMD [23:20] 0, implemented.
        (4, 0) => 1 | 1 << 4,
        // ID_AA64DFR0_EL1: DebugVer [3:0] 6.
        (5, 0) => 6,
        // ID_AA64ISAR0_EL1: CRC32 [19:16] 1, Atomic [23:20] 2.
        (6, 0) => 1 << 16 | 2 << 20,
        // ID_AA64MMFR0_EL1: TGran64 [27:24] and TGran4 [31:28] 0xf; TGran16_2 [35:32], TGran64_2 [39:36] and
        // TGran4_2 [43:40] 1.
        (7, 0) => 0xf << 24 | 0xf << 28 | 1 << 32 | 1 << 36 | 1 << 40,
        _ => 0,
    })
}

/// What an instruction the model lists but knows no behavior of does at EL0 on the CPU we present, as Linux sets up
/// EL0: the exception it raises, if any. These are HINT, MSR (immediate), SYSL and SYS
/// ([`the_model_knows_no_behavior_of_four_system_instructions`]); Arm ARM, with SCTLR_EL1.UCI and DZE set, UMA clear:
///
/// - A hint no instruction of its own takes runs as NOP.
/// - `msr` of a PSTATE field raises an undefined instruction: SPSel, DAIFSet, DAIFClr, UAO, PAN, ALLINT and PM are
///   EL1's, and SSBS, DIT, TCO and SVCR need features we do not present.
/// - Every `sysl` raises one (the ones EL0 may use need FEAT_GCS).
/// - `sys` (op1 3, CRn 7) `dc cvac`, `dc cvau`, `dc civac` (CRm 10, 11, 14) and `ic ivau` (CRm 5), op2 1, change no
///   register and no byte, but are checked as reads of the address in Xt: one whose page is not readable faults there;
///   `dc zva` (CRm 4, op2 1) writes zeros over the 64 bytes (DCZID_EL0 4) that hold the address, as a write is checked.
///   The block is aligned, so it lies in the page of the address. A fault is reported at the address in Xt, as Linux
///   reports it (si_addr): a translation fault where nothing is mapped, a permission fault where the page is mapped.
///   Every other `sys` raises an undefined instruction: EL1's operations, and DC CVAP, DC CVADP and the tag operations
///   need features we do not present.
fn at_el0(word: u32, processor: &mut Processor<()>, memory: &mut Memory) -> Option<Exception> {
    use wcontainers_processor_architecture_arm64::{AccessDirection, FaultStatus};
    let undefined = Some(Exception::UndefinedInstruction);
    // Which of the four the model's list says the word is.
    let mnemonic = listed(word)
        .and_then(|i| i.to_every_level())
        .and_then(|i| i.to_record())
        .map(|r| r.mnemonic);
    if mnemonic == Some("hint") {
        processor.program_counter += 4;
        return None;
    }
    let sys = mnemonic == Some("sys");
    let (op1, crn, crm, op2) = (
        word >> 16 & 7,
        word >> 12 & 15,
        word >> 8 & 15,
        word >> 5 & 7,
    );
    let rt = (word & 31) as usize;
    let address = processor
        .general_purpose_registers
        .get(rt)
        .copied()
        .unwrap_or(0);
    let write = match (sys, op1, crn, crm, op2) {
        (true, 3, 7, 10 | 11 | 14 | 5, 1) => false,
        (true, 3, 7, 4, 1) => true,
        _ => return undefined,
    };
    let status =
        match wcontainers_processor_architecture_arm64::memory::read_permission(memory, address) {
            PagePermission::Mapped { data_access, .. }
                if data_access == DataAccess::ReadWrite
                    || !write && data_access == DataAccess::ReadOnly =>
            {
                None
            }
            PagePermission::Mapped { .. } => Some(FaultStatus::PermissionFaultLevel3),
            PagePermission::Unmapped => Some(FaultStatus::TranslationFaultLevel3),
        };
    if let Some(status) = status {
        return Some(Exception::DataAbort {
            status,
            access: if write {
                AccessDirection::Write
            } else {
                AccessDirection::Read
            },
            address,
        });
    }
    if write {
        memory.push(MemoryDelta::ValueAssignment {
            start: address & !63,
            bytes: Cow::Owned(vec![0; 64]),
        });
    }
    processor.program_counter += 4;
    None
}

/// What a stop says of the guest, or what the guest's own run is at: everything a guest program can read back.
#[derive(Clone, Debug, PartialEq, Eq)]
struct State {
    pc: u64,
    x: [u64; 31],
    sp: u64,
    flags: u32,
    /// The vector registers.
    v: [u128; 32],
    /// The address the exclusive monitor holds, if any.
    monitor: Option<u64>,
    /// The guest's events completed.
    events: u64,
    data: [u8; 64],
    crossing: [u8; 16],
    /// The last bytes of the data, before an unmapped page.
    end: [u8; 16],
    stack: [u8; 64],
}

/// Whether the guest word at `at` is an event the count counts, from the Arm ARM's encodings: `bl`, `blr`, `br`, `ret`,
/// and `b`, `b.cond`, `cbz`, `cbnz`, `tbz` and `tbnz` whose target is at or below `at`.
fn is_event(word: u32, at: u64) -> bool {
    let signed =
        |field: u32, bits: u32| i64::from(((field << (32 - bits)) as i32) >> (32 - bits)) * 4;
    let back = |by: i64| at.wrapping_add_signed(by) <= at;
    match word {
        w if w & 0xfc00_0000 == 0x9400_0000 => true,
        w if w & 0xffff_fc1f == 0xd63f_0000 || w & 0xffff_fc1f == 0xd61f_0000 => true,
        w if w & 0xffff_fc1f == 0xd65f_0000 => true,
        w if w & 0xfc00_0000 == 0x1400_0000 => back(signed(w & 0x03ff_ffff, 26)),
        w if w & 0xff00_0010 == 0x5400_0000 || w & 0x7e00_0000 == 0x3400_0000 => {
            back(signed(w >> 5 & 0x7_ffff, 19))
        }
        w if w & 0x7e00_0000 == 0x3600_0000 => back(signed(w >> 5 & 0x3fff, 14)),
        _ => false,
    }
}

/// One guest program and the state it starts from.
#[derive(Clone)]
struct Program {
    name: &'static str,
    code: Vec<u32>,
    /// The guest address of its first word.
    at: u64,
    look_ahead: LookAhead,
    x: [u64; 31],
    sp: u64,
    flags: ConditionFlags,
    /// Bytes of guest data, at guest addresses.
    data: Vec<(u64, Vec<u8>)>,
    /// Instructions whose value is the CPU we present's, not the model's: at this guest address, this register gets
    /// this value.
    answered: Vec<(u64, usize, u64)>,
    /// Whether the interrupt flag word (way.rs `LOOK_AT`, byte 248 of the register page) is set from the start.
    flag: bool,
    /// Instructions that raise their exception on the CPU we present, where the model's need not: at this guest
    /// address the guest's run ends.
    raises: Vec<u64>,
    /// The CPU we present's choice where Arm leaves an instruction's result open (CONSTRAINED UNPREDICTABLE), which the
    /// model's need not make: after the instruction at this guest address, this register holds this value.
    chosen: Vec<(u64, usize, u64)>,
}

/// The registers a program starts with: each its own value, x1 and x3 naming the data, x30 a return address.
fn registers() -> [u64; 31] {
    let mut x: [u64; 31] = core::array::from_fn(|r| 0x5000_0000 + 0x111 * r as u64);
    x[1] = DATA;
    x[3] = DATA;
    x[30] = GUEST + 0x400;
    x
}

fn program(name: &'static str, code: &[u32]) -> Program {
    let mut data: Vec<u8> = (0..128u8).map(|b| b.wrapping_mul(37) ^ 0x5a).collect();
    data[0] = 7;
    Program {
        name,
        code: code.to_vec(),
        at: GUEST,
        look_ahead: LookAhead::Bounded(16),
        x: registers(),
        sp: SP,
        flags: ConditionFlags::empty(),
        data: vec![(DATA, data)],
        answered: Vec::new(),
        flag: false,
        raises: Vec::new(),
        chosen: Vec::new(),
    }
}

impl Program {
    fn with(mut self, r: usize, value: u64) -> Self {
        self.x[r] = value;
        self
    }
}

/// The states the guest's own words go through, from the first, until they leave their words, raise an exception, or
/// have run [`PIECE_WORDS`] instructions.
fn guest_run(chip: &Chip, p: &Program) -> Vec<State> {
    guest_ending(chip, p).0
}

/// How the guest's own run ended: it raised this exception (`None`: one the program says the CPU we present raises,
/// [`Program::raises`]), or it did not raise one.
type Ending = Option<Option<Exception>>;

/// What the span of a trap must tell the inside for a guest's run that ended so: an illegal instruction for an
/// undefined one or a system register access Linux does not emulate (both SIGILL), the breakpoint of its comment for a
/// `brk` (SIGTRAP); nothing for any other ending, where a trap is a difference.
fn trap_kind(ending: &Ending) -> Option<Stopping> {
    match ending {
        Some(Some(Exception::UndefinedInstruction | Exception::SystemAccessTrapped(_))) => {
            Some(Stopping::Illegal)
        }
        Some(Some(Exception::Breakpoint { comment })) => Some(Stopping::Breakpoint(*comment)),
        _ => None,
    }
}

/// [`guest_run`], with how it ended.
fn guest_ending(chip: &Chip, p: &Program) -> (Vec<State>, Ending) {
    let bytes: Vec<u8> = p.code.iter().flat_map(|w| w.to_le_bytes()).collect();
    let end = p.at + bytes.len() as u64;
    let mut memory: Memory = Vec::new();
    memory.extend(page(
        p.at,
        DataAccess::ReadOnly,
        InstructionFetch::Allowed,
        bytes,
    ));
    memory.extend(page(
        DATA,
        DataAccess::ReadWrite,
        InstructionFetch::Forbidden,
        vec![0; 2 * PAGE_BYTES as usize],
    ));
    memory.extend(page(
        STACK,
        DataAccess::ReadWrite,
        InstructionFetch::Forbidden,
        vec![0; 2 * PAGE_BYTES as usize],
    ));
    for (at, bytes) in &p.data {
        memory.push(MemoryDelta::ValueAssignment {
            start: *at,
            bytes: Cow::Owned(bytes.clone()),
        });
    }
    let mut processor = Processor {
        program_counter: p.at,
        stack_pointer: p.sp,
        condition_flags: p.flags,
        ..ZERO_PROCESSOR
    };
    processor.general_purpose_registers = p.x;
    let mut events = 0;
    let mut states = Vec::new();
    for _ in 0..PIECE_WORDS {
        let state = State {
            pc: processor.program_counter,
            x: processor.general_purpose_registers,
            sp: processor.stack_pointer,
            flags: processor.condition_flags.bits(),
            v: processor.vector_registers,
            monitor: match processor.exclusive_monitor {
                ExclusiveMonitor::Open => None,
                ExclusiveMonitor::Exclusive { address } => Some(address),
            },
            events,
            data: bytes_at(&memory, DATA),
            crossing: bytes_at(&memory, DATA + PAGE_BYTES - 8),
            end: bytes_at(&memory, DATA + 2 * PAGE_BYTES - 16),
            stack: bytes_at(&memory, SP - 32),
        };
        states.push(state);
        let at = processor.program_counter;
        if !(p.at..end).contains(&at) {
            return (states, None);
        }
        let word = u32::from_le_bytes(bytes_at::<4>(&memory, at));
        if is_event(word, at) {
            events += 1;
        }
        if let Some(&(_, r, value)) = p.answered.iter().find(|(a, ..)| *a == at) {
            // Register 31 is the zero register here: nothing is written.
            if let Some(x) = processor.general_purpose_registers.get_mut(r) {
                *x = value;
            }
            processor.program_counter += 4;
            continue;
        }
        if p.raises.contains(&at) {
            return (states, Some(None));
        }
        // A system call, answered as the inside answers it here: x0 gets the result.
        if is_system_call(word) {
            processor.general_purpose_registers[0] = SYSTEM_CALL_RESULT;
            processor.program_counter += 4;
            continue;
        }
        // The state before an instruction that raises an exception is the last: one the CPU we present lacks
        // raises an undefined instruction.
        if raises_undefined(word) {
            return (states, Some(Some(Exception::UndefinedInstruction)));
        }
        if let Some(exception) = simulate(chip, word, &mut processor, &mut memory) {
            return (states, Some(Some(exception)));
        }
        for &(_, r, value) in p.chosen.iter().filter(|(a, ..)| *a == at) {
            processor.general_purpose_registers[r] = value;
        }
    }
    // A guest that loops (a system call answered and branched back to) is followed as far as a piece is run: each
    // guest instruction a piece carries out takes at least one of its words.
    (states, None)
}

/// How a run of a piece ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Left {
    /// At the entry slot of this guest address.
    Exit(u64),
    /// At a call into the inside the inside does not go on from, by its code.
    Call(u16),
    /// At a fault of a data access at this host address.
    Fault(u64),
}

/// A run of a piece: how it ended, and each stop taken, by its word's index, its span and the guest state it
/// resolved to (an index into the guest's states).
struct Ran {
    left: Left,
    stops: Vec<(usize, Span, usize)>,
    guest: Vec<State>,
    words: Vec<u32>,
}

/// The span holding the host byte at `offset`: the last that starts at or before it.
fn span_at(spans: &[Span], offset: u32) -> &Span {
    spans
        .iter()
        .rev()
        .find(|s| s.start <= offset)
        .expect("a span holds every word")
}

/// A host register's value by number, as an instruction that reads the zero register by number 31 reads it.
fn read(registers: &[u64; 31], r: u8) -> u64 {
    registers.get(usize::from(r)).copied().unwrap_or(0)
}

/// A host register written by number: number 31, the zero register, keeps nothing (a status written to `wzr`).
fn write(registers: &mut [u64; 31], r: u8, value: u64) {
    if let Some(register) = registers.get_mut(usize::from(r)) {
        *register = value;
    }
}

/// The guest state a stop before the word at the program counter means, by its span.
fn resolve(way: &Way, span: &Span, processor: &Processor<()>, memory: &Memory) -> State {
    let page = |memory: &Memory, offset: u64| word_at(memory, PAGE_X28 + offset);
    // Where the guest goes on is read from the registers as the stop found them, before the fix-ups, which give
    // the guest registers the rest of the sequence would have given them (a call's x30 among them).
    let found = processor.general_purpose_registers;
    let held_value = |held: Held| match held {
        Held::Register(r) => read(&found, r),
        Held::Page(offset) => page(memory, offset.into()),
        Held::Rebased(_) => panic!("ARM64 rebases nothing"),
    };
    let pc = match (span.side, span.resume) {
        (Side::Before, _) => span.guest,
        (Side::After, Resume::At(address)) => address,
        (Side::After, Resume::Through(held)) => untagged(held_value(held)),
        (Side::After, Resume::Slot(held)) => (held_value(held) & !table(way)) >> 2,
    };
    let mut h = processor.general_purpose_registers;
    let mut sp = processor.stack_pointer;
    let mut monitor = (page(memory, EXCLUSIVE_BYTES) != 0).then(|| page(memory, EXCLUSIVE_ADDRESS));
    for fixup in &span.fixups {
        match *fixup {
            Fixup::Constant { register, value } | Fixup::Address { register, value } => {
                write(&mut h, register, value);
            }
            Fixup::Move { register: 31, from } => sp = read(&found, from),
            Fixup::Move { register, from } => write(&mut h, register, read(&found, from)),
            Fixup::Forget { status, read: held } => {
                let value = |held: Held| match held {
                    Held::Register(r) => read(&found, r),
                    Held::Page(offset) => page(memory, offset.into()),
                    Held::Rebased(_) => panic!("ARM64 rebases nothing"),
                };
                let same = match held {
                    [Some(low), high] => {
                        value(low) == page(memory, EXCLUSIVE_LOW)
                            && high.is_none_or(|high| value(high) == page(memory, EXCLUSIVE_HIGH))
                    }
                    _ => false,
                };
                write(&mut h, status, u64::from(!same));
                monitor = None;
            }
            Fixup::Remember { address, .. } => monitor = Some(held_value(address)),
            // The float status is the inside's, which no general register shows.
            Fixup::FloatStatus => {}
            Fixup::X87Pointer(_) | Fixup::Offset { .. } => panic!("an x86 fix-up"),
        }
    }
    let value = |held: Held| match held {
        Held::Register(r) => read(&h, r),
        Held::Page(offset) => page(memory, offset.into()),
        Held::Rebased(_) => panic!("ARM64 rebases nothing"),
    };
    let x =
        core::array::from_fn(
            |g| match span.relocated.iter().find(|r| usize::from(r.guest) == g) {
                Some(r) => value(r.held),
                None => match withheld_at(way, g) {
                    Some(offset) => page(memory, offset),
                    None => h[g],
                },
            },
        );
    State {
        pc,
        x,
        sp: sp.wrapping_sub(stack_base(way)),
        flags: processor.condition_flags.bits(),
        v: processor.vector_registers,
        monitor,
        events: h[18] - u64::from(span.lead) - COUNT_AT_START,
        data: bytes_at(memory, host(way, DATA)),
        crossing: bytes_at(memory, host(way, DATA + PAGE_BYTES - 8)),
        end: bytes_at(memory, host(way, DATA + 2 * PAGE_BYTES - 16)),
        stack: bytes_at(memory, host(way, SP - 32)),
    }
}

/// The guest state where the piece leaves to the slot of `to`: every register where it is between pieces.
fn between_pieces(way: &Way, to: u64, processor: &Processor<()>, memory: &Memory) -> State {
    let h = processor.general_purpose_registers;
    State {
        pc: to,
        x: core::array::from_fn(|g| match withheld_at(way, g) {
            Some(offset) => word_at(memory, PAGE_X28 + offset),
            None => h[g],
        }),
        sp: processor.stack_pointer.wrapping_sub(stack_base(way)),
        flags: processor.condition_flags.bits(),
        v: processor.vector_registers,
        monitor: (word_at(memory, PAGE_X28 + EXCLUSIVE_BYTES) != 0)
            .then(|| word_at(memory, PAGE_X28 + EXCLUSIVE_ADDRESS)),
        events: h[18] - COUNT_AT_START,
        data: bytes_at(memory, host(way, DATA)),
        crossing: bytes_at(memory, host(way, DATA + PAGE_BYTES - 8)),
        end: bytes_at(memory, host(way, DATA + 2 * PAGE_BYTES - 16)),
        stack: bytes_at(memory, host(way, SP - 32)),
    }
}

fn translation(p: &Program, way: &Way) -> Translation {
    let request = NativeRequest {
        look_ahead: p.look_ahead,
        exact_replay: true,
        stop: false,
        step: false,
    };
    let bytes: Vec<u8> = p.code.iter().flat_map(|w| w.to_le_bytes()).collect();
    let out = translate_instructions::<Translating>(&bytes, p.at, &request, way, &())
        .unwrap_or_else(|| panic!("{} translates", p.name));
    let code = out.code();
    Translation {
        bytes: out.bytes().to_vec(),
        spans: code.spans.clone(),
        exits: code.exits.clone(),
        places: code.places.clone(),
        sites: code.sites,
        tables: code.tables.clone(),
    }
}

/// Finds the first guest state at or after `from` equal to `state`, and, where `done` names a guest instruction, the
/// state that instruction has just left: the one before it is at that instruction.
fn matched(guest: &[State], from: usize, state: &State, done: Option<u64>) -> Option<usize> {
    (from..guest.len())
        .find(|&j| guest[j] == *state && done.is_none_or(|at| j > 0 && guest[j - 1].pc == at))
}

/// Runs the piece `way` makes of `p` on the model, stopping before each word and resolving the stop, as the module
/// says; panics where a stop resolves to no state of the guest's own run at or after the last one's.
fn run(p: &Program, way: &Way) -> Ran {
    run_translated(p, way, &translation(p, way))
}

/// [`run`] of a piece already translated.
fn run_translated(p: &Program, way: &Way, translated: &Translation) -> Ran {
    run_against(p, way, translated, &chips().0)
}

/// [`run_translated`], the guest's own run made on `guest_chip`.
fn run_against(p: &Program, way: &Way, translated: &Translation, guest_chip: &Chip) -> Ran {
    let (_, chip, choices) = chips();
    let (guest, ending) = guest_ending(guest_chip, p);
    let words: Vec<u32> = (translated.bytes.as_chunks::<4>().0.iter())
        .map(|w| u32::from_le_bytes(*w))
        .collect();
    let spans = &translated.spans;
    let what = |at: usize| {
        format!(
            "{} {way:?} word {at} {:#010x}: {:08x?}",
            p.name, words[at], words
        )
    };
    let code: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let end = CODE + code.len() as u64;
    let mut memory: Memory = Vec::new();
    memory.extend(page(
        CODE,
        DataAccess::ReadOnly,
        InstructionFetch::Allowed,
        code,
    ));
    let mut register_page = vec![0u8; PAGE_BYTES as usize];
    register_page[248] = u8::from(p.flag);
    for g in 0..31 {
        if let Some(offset) = withheld_at(way, g) {
            let offset = offset as usize;
            register_page[offset..offset + 8].copy_from_slice(&p.x[g].to_le_bytes());
        }
    }
    memory.extend(page(
        PAGE_X28,
        DataAccess::ReadWrite,
        InstructionFetch::Forbidden,
        register_page,
    ));
    let guest_code: Vec<u8> = p.code.iter().flat_map(|w| w.to_le_bytes()).collect();
    memory.extend(page(
        host(way, p.at),
        DataAccess::ReadOnly,
        InstructionFetch::Forbidden,
        guest_code,
    ));
    memory.extend(page(
        host(way, DATA),
        DataAccess::ReadWrite,
        InstructionFetch::Forbidden,
        vec![0; 2 * PAGE_BYTES as usize],
    ));
    memory.extend(page(
        host(way, STACK),
        DataAccess::ReadWrite,
        InstructionFetch::Forbidden,
        vec![0; 2 * PAGE_BYTES as usize],
    ));
    for (at, bytes) in &p.data {
        memory.push(MemoryDelta::ValueAssignment {
            start: host(way, *at),
            bytes: Cow::Owned(bytes.clone()),
        });
    }
    let mut processor = Processor {
        program_counter: CODE,
        stack_pointer: p.sp + stack_base(way),
        condition_flags: p.flags,
        ..ZERO_PROCESSOR
    };
    processor.general_purpose_registers = p.x;
    processor.general_purpose_registers[18] = COUNT_AT_START;
    processor.general_purpose_registers[23] = 0x2323;
    processor.general_purpose_registers[28] = PAGE_X28;
    if let Way::InProcess { .. } = way {
        processor.general_purpose_registers[15] = 0x1515;
        processor.general_purpose_registers[24] = WINDOW;
    }
    let entries = match way {
        Way::InProcess { .. } => IN_PROCESS_ENTRIES,
        _ => PROCESS_ENTRIES,
    };
    // The floor goes on after the float status calls and a jump's last target (statement branch.rs `resumes_at`); the
    // machine way's inside goes on after its answer to a system call too, at the word after the `brk`.
    let goes_on = |call: u16| {
        [FLOAT_BEFORE, FLOAT_AFTER, LAST_TARGET].contains(&call)
            || (call == ANSWER && *way == Way::Machine)
    };
    // A call the run ends at is the guest's last state: where the guest's own run raised its exception, or, for an
    // Exit or an Unreachable call, went where no piece is; an Answer call is at the system call.
    let ended = |call: u16, stops: &[(usize, Span, usize)]| {
        let (at, span, j) = stops.last().expect("a stop before a call");
        let what = format!("{} {way:?}: the call {call} at word {at}, {span:?}", p.name);
        if call == ANSWER {
            let word = p.code[((guest[*j].pc - p.at) / 4) as usize];
            assert!(
                is_answered(word),
                "{what} is not at a system call or an `ic ivau`: {word:#010x}"
            );
        } else {
            assert_eq!(
                *j,
                guest.len() - 1,
                "{what} is not where the guest's run ends: {:x?}",
                guest.last()
            );
        }
        // A trap is the exception the guest's run raised there, as the span tells the inside: an illegal instruction
        // (an undefined one, or a system register access Linux does not emulate) or the breakpoint of its comment.
        if call == TRAP {
            let raised = trap_kind(&ending)
                .unwrap_or_else(|| panic!("{what}: a trap where the guest's run ends {ending:?}"));
            assert_eq!(span.stopping, raised, "{what}");
        }
    };
    let mut stops = Vec::new();
    let mut last = 0;
    for _ in 0..PIECE_WORDS {
        let at = processor.program_counter;
        let word = if (CODE..end).contains(&at) {
            let index = ((at - CODE) / 4) as usize;
            let span = span_at(spans, (at - CODE) as u32);
            let state = resolve(way, span, &processor, &memory);
            // After its commit point the span's instruction is done: the guest has just left it.
            let done = (span.side == Side::After).then_some(span.guest);
            let Some(j) = matched(&guest, last, &state, done) else {
                let near = guest.iter().position(|s| s.pc == state.pc);
                panic!(
                    "{}: a stop there, {span:?}, means\n{state:x?}\nwhich is no state of the guest's run from \
                     {last} on (one at that address: {:x?})",
                    what(index),
                    near.map(|j| &guest[j])
                );
            };
            last = j;
            stops.push((index, span.clone(), j));
            if let Some(k) = differs(choices, words[index], &processor, &memory) {
                panic!(
                    "{}: on a chip of the model's behavior {k} the word does what it does not on its first",
                    what(index)
                );
            }
            words[index]
        } else {
            // A fetch outside the words, which the model faults at its first instruction's fetch.
            0xd420_0000
        };
        match simulate(chip, word, &mut processor, &mut memory) {
            None => {}
            // A fetch at a slot faults, or, for a misaligned guest target, its slot's misaligned address faults as the
            // guest's own fetch there does (the jump's `ubfiz` keeps the target's low bits in the slot's).
            Some(
                Exception::InstructionAbort { address, .. }
                | Exception::ProgramCounterAlignmentFault { address },
            ) => {
                let call = address
                    .checked_sub(entries)
                    .filter(|by| by % 16 == 0 && by / 16 < 16);
                if let Some(call) = call.map(|by| (by / 16) as u16) {
                    if goes_on(call) {
                        processor.program_counter = processor.general_purpose_registers[30];
                        continue;
                    }
                    ended(call, &stops);
                    return Ran {
                        left: Left::Call(call),
                        stops,
                        guest,
                        words,
                    };
                }
                let tab = table(way);
                assert_eq!(
                    address & tab,
                    tab,
                    "{} {way:?}: left at {address:#x}",
                    p.name
                );
                let to = (address & !tab) >> 2;
                // Between pieces x28 names the register page and, in process, x24 holds the window's base (way.rs
                // `Kept::USUAL`).
                let h = &processor.general_purpose_registers;
                assert_eq!(h[28], PAGE_X28, "{} {way:?}: x28 between pieces", p.name);
                if let Way::InProcess { .. } = way {
                    assert_eq!(h[24], WINDOW, "{} {way:?}: x24 between pieces", p.name);
                }
                let state = between_pieces(way, to, &processor, &memory);
                assert!(
                    matched(&guest, last, &state, None).is_some(),
                    "{} {way:?}: leaving to the slot of {to:#x} with\n{state:x?}\nwhich is no state of the guest's \
                     run from {last} on",
                    p.name
                );
                return Ran {
                    left: Left::Exit(to),
                    stops,
                    guest,
                    words,
                };
            }
            // A call of the machine way, and a `brk` any way writes in line (the Misaligned call of a check SA0
            // would make): the call its comment names.
            Some(Exception::Breakpoint { comment }) => {
                // The inside answers as the guest's instruction does: a system call's result in x0; `ic ivau`
                // writes no register; where the guest's run raised there, the run ends there.
                let answered = stops.last().map(|&(_, _, j)| j);
                let raised = comment == ANSWER && answered == Some(guest.len() - 1);
                if goes_on(comment) && !raised {
                    if comment == ANSWER {
                        let j = answered.expect("a stop before a call");
                        let word = p.code[((guest[j].pc - p.at) / 4) as usize];
                        if is_system_call(word) {
                            processor.general_purpose_registers[0] = SYSTEM_CALL_RESULT;
                        }
                    }
                    processor.program_counter = at + 4;
                    continue;
                }
                ended(comment, &stops);
                return Ran {
                    left: Left::Call(comment),
                    stops,
                    guest,
                    words,
                };
            }
            // A data access faulted: the stop there, with the memory as the fault left it, is where the guest's run
            // raised its fault, nothing of the access written.
            Some(Exception::DataAbort { address, .. }) if (CODE..end).contains(&at) => {
                let index = ((at - CODE) / 4) as usize;
                let span = span_at(spans, (at - CODE) as u32);
                processor.program_counter = at;
                let state = resolve(way, span, &processor, &memory);
                assert_eq!(
                    Some(&state),
                    guest.last(),
                    "{}: faulted at {address:#x}, {span:?}",
                    what(index)
                );
                return Ran {
                    left: Left::Fault(address),
                    stops,
                    guest,
                    words,
                };
            }
            Some(other) if (CODE..end).contains(&at) => {
                panic!("{}: raised {other:?}", what(((at - CODE) / 4) as usize))
            }
            Some(other) => panic!("{} {way:?}: raised {other:?} at {at:#x}", p.name),
        }
    }
    panic!(
        "{} {way:?}: the piece leaves within {PIECE_WORDS} words",
        p.name
    );
}

/// How a program's run must end: at an exit to the slot of this guest address, at any exit (where the guest goes on
/// is the run's own check), at this call, or at any exit in the machine way and this call in the others.
#[derive(Clone, Copy, Debug)]
enum Ends {
    At(u64),
    AnyExit,
    Call(u16),
    MachineGoesOn(u16),
    Fault,
}

type Case = (Program, &'static [Way], fn(&Program) -> Ends);

/// Runs each program in each way, every stop checked; each must end as its case says.
fn each(programs: &[Case]) {
    for (p, ways, ends) in programs {
        for way in *ways {
            let ran = run(p, way);
            let what = format!("{} {way:?}: {:08x?}", p.name, ran.words);
            match (ends(p), ran.left) {
                (Ends::At(to), left) => assert_eq!(left, Left::Exit(to), "{what}"),
                (Ends::AnyExit, left) => assert!(matches!(left, Left::Exit(_)), "{what}: {left:?}"),
                (Ends::Call(call), left) => assert_eq!(left, Left::Call(call), "{what}"),
                (Ends::MachineGoesOn(_), left) if *way == Way::Machine => {
                    assert!(matches!(left, Left::Exit(_)), "{what}: {left:?}")
                }
                (Ends::MachineGoesOn(call), left) => assert_eq!(left, Left::Call(call), "{what}"),
                (Ends::Fault, left) => assert!(matches!(left, Left::Fault(_)), "{what}: {left:?}"),
            }
        }
    }
}

fn any_exit(_: &Program) -> Ends {
    Ends::AnyExit
}

/// The cases, and for each that ends at any exit each of its programs' first instructions alone, so that every
/// instruction is also the last before the piece's exit, whose words run in its span after its commit point.
fn with_prefixes(cases: Vec<Case>) -> Vec<Case> {
    let mut all = Vec::new();
    for (p, ways, ends) in cases {
        if matches!(ends(&p), Ends::AnyExit) {
            for k in 1..p.code.len() {
                let mut prefix = p.clone();
                prefix.code.truncate(k);
                all.push((prefix, ways, ends));
            }
        }
        all.push((p, ways, ends));
    }
    all
}

const fn add_imm(rd: u32, rn: u32, imm: u32) -> u32 {
    0x9100_0000 | imm << 10 | rn << 5 | rd
}

/// The jump through a table of known targets of branches_land.rs: `adr x1, .+0x100; ldrb w2, [x3]; add x4, x1, x2,
/// lsl #2; br x4` (carry.rs `known_jump`), the byte at x3 7, so the guest goes on at `GUEST + 0x100 + 7 * 4`.
const JUMP_TABLE: [u32; 4] = [0x1000_0801, 0x3940_0062, 0x8b02_0824, 0xd61f_0080];

/// A stop at the word of the jump table the run goes through, past the `br` into the table, the jump's commit point:
/// the guest has made its jump and is at the target x4 holds, `GUEST + 0x100 + 7 * 4` (x1 the `adr`'s address, x2 the
/// byte 7, shifted by two), not at the byte's value x2 holds; its registers are the guest's after its `br`. Every
/// other stop of the run resolves to a state of the guest's run too, and the piece leaves at the target's slot.
#[test]
fn a_stop_in_a_jump_table_goes_on_at_the_target_its_register_holds() {
    let target = GUEST + 0x100 + 7 * 4;
    for way in [Way::Machine, Way::Process, WINDOW_WAY, DISPLACED_WAY] {
        let ran = run(&program("jump table", &JUMP_TABLE), &way);
        let what = format!("{way:?}: {:08x?}", ran.words);
        assert_eq!(ran.left, Left::Exit(target), "{what}");
        let after_br = ran.guest.len() - 1;
        assert_eq!(ran.guest[after_br].pc, target, "{what}");
        // The `br x23` into the table (Arm ARM: BR, Rn 23), then the stop at the table's entry it went to, a `b`.
        let into = (ran.stops.iter())
            .position(|(at, ..)| ran.words[*at] == 0xd61f_02e0)
            .expect("a stop at the br into the table");
        let (at, span, j) = &ran.stops[into + 1];
        assert_eq!(
            ran.words[*at] & 0xfc00_0000,
            0x1400_0000,
            "{what}: word {at} is the table's `b`"
        );
        assert_eq!(span.side, Side::After, "{what}: word {at}");
        assert_eq!(
            span.resume,
            Resume::Through(Held::Register(4)),
            "{what}: word {at}"
        );
        assert_eq!(*j, after_br, "{what}: word {at}");
        assert_eq!(ran.guest[*j].x[4], target, "{what}");
        assert_eq!(ran.guest[*j].x[2], 7, "{what}");
        // Every stop from there to the jump's own `br` is at the target too.
        for (at, _, j) in &ran.stops[into + 1..] {
            assert_eq!(ran.guest[*j].pc, target, "{what}: word {at}");
        }
    }
}

/// Jumps through a register (carry.rs `jump`, `last_target`): `br`, `blr` and `ret` through an ordinary register,
/// x30 and a withheld one, to a target with a slot, and to one beyond the way's reach, which goes to the inside's
/// Unreachable call. Before each, `add x0, x0, #1`.
#[test]
fn a_stop_anywhere_in_a_jump_goes_on_as_the_guest_s_jump() {
    let near = GUEST + 0x200;
    let far = 1u64 << 50;
    let jumps: [(&str, u32, usize); 7] = [
        ("br x5", 0xd61f_00a0, 5),
        ("blr x5", 0xd63f_00a0, 5),
        ("ret", 0xd65f_03c0, 30),
        ("blr x30", 0xd63f_03c0, 30),
        ("blr x15", 0xd63f_01e0, 15),
        ("br x18", 0xd61f_0240, 18),
        ("ret x15", 0xd65f_01e0, 15),
    ];
    let mut programs: Vec<Case> = Vec::new();
    for (name, jump, r) in jumps {
        // The register the jump names (Arm ARM: Rn, bits 5 to 9) holds its target.
        programs.push((
            program(name, &[add_imm(0, 0, 1), jump]).with(r, near),
            &ALL_WAYS,
            |p| Ends::At(p.x[(p.code[1] >> 5 & 31) as usize]),
        ));
        programs.push((
            program(name, &[add_imm(0, 0, 1), jump]).with(r, far),
            &ALL_WAYS,
            |_| Ends::Call(UNREACHABLE),
        ));
    }
    // From a piece that names u's and the base's registers, so that it keeps them in others (way.rs `for_piece`): the
    // jump gives them back their usual registers first (carry.rs `jump`, `leave`).
    for (name, jump) in [
        ("kept elsewhere, br x5", 0xd61f_00a0u32),
        ("kept elsewhere, blr x5", 0xd63f_00a0),
    ] {
        programs.push((
            program(name, &[add_imm(15, 15, 1), add_imm(24, 24, 1), jump]).with(5, near),
            &ALL_WAYS,
            |_| Ends::At(GUEST + 0x200),
        ));
    }
    each(&with_prefixes(programs));
}

/// A stop at the last word a jump or a taken branch runs, the `br x23` to its target's slot, goes on at the target and
/// does not run the guest's jump or branch again (carry.rs `jump`: the jump is done once t holds the slot; `exit`: a
/// branch's exit is done from its first word): its cost is paid once. So the run's last stop resolves to the guest's
/// last state, the one at the target, in every way: `br`, `ret`, `blr` (whose x30 is built before) through an ordinary
/// register and a withheld one, and `b`, `bl`, `cbz` and `b.eq` taken.
#[test]
fn a_stop_at_the_last_word_of_a_jump_or_a_branch_goes_on_at_its_target() {
    let near = GUEST + 0x200;
    let add = add_imm(1, 1, 1);
    let mut programs = vec![
        program("br x5", &[add, 0xd61f_00a0]).with(5, near),
        program("ret", &[add, 0xd65f_03c0]).with(30, near),
        program("blr x5", &[add, 0xd63f_00a0]).with(5, near),
        program("blr x30", &[add, 0xd63f_03c0]).with(30, near),
        program("br x18", &[add, 0xd61f_0240]).with(18, near),
        program("b", &[add, 0x1400_0010]),
        program("bl", &[add, 0x9400_0010]),
        program("cbz x0", &[0xb400_0200, add, add]).with(0, 0),
    ];
    let mut equal = program("b.eq", &[0x5400_0200, add, add]);
    equal.flags = ConditionFlags::ZERO;
    programs.push(equal);
    for p in &programs {
        for way in ALL_WAYS {
            let ran = run(p, &way);
            let what = format!("{} {way:?}: {:08x?}", p.name, ran.words);
            let (at, span, j) = ran.stops.last().expect("a stop");
            assert_eq!(
                ran.words[*at], 0xd61f_02e0,
                "{what}: the last word is `br x23`"
            );
            assert_eq!(*j, ran.guest.len() - 1, "{what}: word {at}, {span:?}");
            assert!(
                matches!(ran.left, Left::Exit(to) if to == ran.guest[*j].pc),
                "{what}"
            );
        }
    }
}

/// Direct branches and calls (carry.rs `transfer`, `exit`): `b` and `bl` to a target with a slot, and in the window way
/// from just under its top to one beyond its reach, which goes to the inside's Exit call; conditional branches taken
/// and not, to their own piece's words and out of it, through an ordinary register and a withheld one.
#[test]
fn a_stop_anywhere_in_a_branch_goes_on_as_the_guest_s_branch() {
    let add = add_imm(1, 1, 1);
    let mut programs: Vec<Case> = vec![
        (program("b", &[add, 0x1400_0010]), &ALL_WAYS, |p| {
            Ends::At(p.at + 4 + 0x40)
        }),
        (program("bl", &[add, 0x9400_0010]), &ALL_WAYS, |p| {
            Ends::At(p.at + 4 + 0x40)
        }),
    ];
    let high = |name, code: &[u32]| Program {
        at: (1 << 32) - 0x100,
        ..program(name, code)
    };
    for (name, code) in [
        ("b beyond", [add, 0x1400_0080]),
        ("bl beyond", [add, 0x9400_0080]),
        ("cbz beyond", [0xb400_1000, add]),
    ] {
        programs.push((high(name, &code).with(0, 0), &[WINDOW_WAY], |_| {
            Ends::Call(EXIT)
        }));
    }
    let after = any_exit;
    let taken = |p: &Program| Ends::At(p.at + 0x40);
    for (name, word, r, take, skip) in [
        ("cbz x0", 0xb400_0200u32, 0, 0u64, 1u64),
        ("cbnz x0", 0xb500_0200, 0, 1, 0),
        ("tbz x1, #0", 0x3600_0201, 1, 2, 3),
        ("tbnz x1, #0", 0x3700_0201, 1, 3, 2),
        ("cbz x15", 0xb400_020f, 15, 0, 1),
        ("cbnz x18", 0xb500_0212, 18, 1, 0),
    ] {
        programs.push((
            program(name, &[word, add, add]).with(r, take),
            &ALL_WAYS,
            taken,
        ));
        programs.push((
            program(name, &[word, add, add]).with(r, skip),
            &ALL_WAYS,
            after,
        ));
    }
    let mut equal = program("b.eq", &[0x5400_0200, add, add]);
    equal.flags = ConditionFlags::ZERO;
    programs.push((equal.clone(), &ALL_WAYS, taken));
    equal.flags = ConditionFlags::empty();
    programs.push((equal, &ALL_WAYS, after));
    // A loop: subs x0, x0, #1; b.ne back; add x1, x1, #1, from x0 3.
    programs.push((
        program("loop", &[0xf100_0400, 0x54ff_ffe1, add]).with(0, 3),
        &ALL_WAYS,
        after,
    ));
    // The same loop with the interrupt flag set: it leaves at its look, through the look's exit (carry.rs `look`).
    programs.push((
        Program {
            flag: true,
            ..program("loop, flag set", &[0xf100_0400, 0x54ff_ffe1, add]).with(0, 3)
        },
        &ALL_WAYS,
        after,
    ));
    each(&with_prefixes(programs));
}

/// Loads and stores (carry.rs `access`, `access_in_window`, `collision`, `page_crossing`, `stack_post_register`,
/// `pair_into_one`): immediate, pre- and post-indexed, by register, pairs, through the stack pointer, and
/// across a page, in each way. Forms whose register fields collide where Arm leaves the result open (CONSTRAINED
/// UNPREDICTABLE) are not here: the model's first behavior need not be the one the meanings choose; a vector pair
/// into one register is, as no general register of it is open.
#[test]
fn a_stop_anywhere_in_an_access_goes_on_as_the_guest_s_access() {
    let after = any_exit;
    let programs: Vec<Case> = vec![
        (
            program(
                "loads and stores",
                &[
                    0xf940_0420, // ldr x0, [x1, #8]
                    0xf900_0822, // str x2, [x1, #16]
                    0xa940_1023, // ldp x3, x4, [x1]
                    0xa902_1023, // stp x3, x4, [x1, #32]
                    0xf840_8c25, // ldr x5, [x1, #8]!
                    0xf840_8426, // ldr x6, [x1], #8
                    0x3862_6827, // ldrb w7, [x1, x2]
                    0xf821_6848, // str x8, [x2, x1]
                    0x4cc2_7020, // ld1 {v0.16b}, [x1], x2
                ],
            )
            .with(2, 4),
            &ALL_WAYS,
            after,
        ),
        (
            program(
                "stack",
                &[
                    0xf900_07e0, // str x0, [sp, #8]
                    0xf841_07e9, // ldr x9, [sp], #16
                    0xa9bf_7bfd, // stp x29, x30, [sp, #-16]!
                    0xa8c1_7bfd, // ldp x29, x30, [sp], #16
                    0xd100_43ff, // sub sp, sp, #16
                    0x9100_43ff, // add sp, sp, #16
                    0x9100_03e0, // add x0, sp, #0
                    0x9100_015f, // add sp, x10, #0
                    0x8b22_63ff, // add sp, sp, x2
                    0x927c_ed5f, // and sp, x10, #~15
                    0x4cc2_73e0, // ld1 {v0.16b}, [sp], x2
                ],
            )
            .with(10, SP - 0x40)
            .with(2, 16),
            &ALL_WAYS,
            after,
        ),
        (
            program("across a page", &[0xf85f_c020, 0xf81f_c022]).with(1, DATA + PAGE_BYTES),
            &ALL_WAYS,
            after,
        ),
        (
            program(
                "at its base's alignment, across",
                &[0xf940_0020, 0xf900_0022],
            )
            .with(1, DATA + PAGE_BYTES - 4),
            &ALL_WAYS,
            after,
        ),
        (
            program(
                "a vector pair into one",
                &[
                    0xad40_0020, // ldp q0, q0, [x1]
                    0xacc1_0020, // ldp q0, q0, [x1], #32
                    0xadff_03e0, // ldp q0, q0, [sp, #-32]!
                    0xacc1_03e0, // ldp q0, q0, [sp], #32
                ],
            ),
            &ALL_WAYS,
            after,
        ),
    ];
    each(&with_prefixes(programs));
}

/// A vector pair loaded into one register through the stack pointer, pre-indexed, where the stack pointer is not a
/// multiple of 16: the access faults before any byte is touched (Arm ARM, SP alignment checking, SA0), which the
/// piece makes the inside's Misaligned call, stopped at the instruction. The pair (0x9108 less 32 to 0x9108) is inside
/// one page, so no page test's probes make the check instead.
#[test]
fn a_vector_pair_into_one_through_a_misaligned_stack_pointer_is_misaligned() {
    let mut p = program("ldp q0, q0, [sp, #-32]!", &[0xadff_03e0]);
    p.sp = SP + 0x108;
    for way in ALL_WAYS {
        let ran = run(&p, &way);
        assert_eq!(
            ran.left,
            Left::Call(MISALIGNED),
            "{way:?}: {:08x?}",
            ran.words
        );
        let (.., j) = ran.stops.last().expect("a stop");
        assert_eq!(ran.guest[*j].pc, GUEST, "{way:?}");
    }
}

/// pc-relative instructions (carry.rs `rebase`, `Out::build_address`): `adr`, `adrp` and literal loads, into an
/// ordinary register and a withheld one.
#[test]
fn a_stop_anywhere_in_a_pc_relative_instruction_goes_on_as_the_guest_s() {
    let after = any_exit;
    let programs: Vec<Case> = vec![(
        program(
            "pc-relative",
            &[
                0x1000_0040, // adr x0, .+8
                0xb000_0002, // adrp x2, .+0x1000
                0x5800_0043, // ldr x3, .+8
                0x1800_0024, // ldr w4, .+4
                0x1000_004f, // adr x15, .+8
                0x5800_0057, // ldr x23, .+8
                0x9800_0025, // ldrsw x5, .+4, a word with its top bit set
                0x9cff_ff86, // ldr q6, .-16
                0x5cff_ffc7, // ldr d7, .-8
                0x1c00_0028, // ldr s8, .+4
                0xd503_201f, // nop
            ],
        ),
        &ALL_WAYS,
        after,
    )];
    each(&with_prefixes(programs));
}

/// Instructions that name a withheld register (carry.rs `carry`, its stand-ins), the constant route (`Out::build`),
/// the float status calls (`float_status`), and the calls into the inside that end a run.
#[test]
fn a_stop_anywhere_around_a_stand_in_or_a_call_goes_on_as_the_guest_s_code() {
    let after = any_exit;
    let mut constant = program(
        "mrs ctr_el0",
        &[0xd53b_0020, 0xd53b_002f, 0xd53b_0037], // mrs x0, x15, x23, ctr_el0
    );
    constant.answered = vec![
        (GUEST, 0, CACHE_TYPE),
        (GUEST + 4, 15, CACHE_TYPE),
        (GUEST + 8, 23, CACHE_TYPE),
    ];
    let mut zero = program(
        "into the zero register",
        &[0xd53b_003f, 0x1000_001f], // mrs xzr, ctr_el0; adr xzr, .
    );
    zero.answered = vec![(GUEST, 31, CACHE_TYPE)];
    let programs: Vec<Case> = vec![
        (zero, &ALL_WAYS, after),
        (
            program(
                "the stack pointer through a stand-in",
                &[
                    0x9100_03ef, // add x15, sp, #0
                    0x9100_41ff, // add sp, x15, #16
                ],
            ),
            &ALL_WAYS,
            after,
        ),
        (
            program(
                "a vector load through a withheld register",
                &[
                    0x3dc0_0252, // ldr q18, [x18]
                    0x3dc0_01ef, // ldr q15, [x15]
                ],
            )
            .with(18, DATA)
            .with(15, DATA),
            &ALL_WAYS,
            after,
        ),
        (
            Program {
                raises: vec![GUEST],
                ..program("dc cvau outside the window", &[0xd50b_7b21]).with(1, 1 << 40)
            },
            &[WINDOW_WAY, DISPLACED_WAY],
            |_| Ends::Fault,
        ),
        (
            Program {
                answered: vec![(GUEST + 4, 2, FPCR_BITS)],
                ..program(
                    "msr fpcr, every bit",
                    &[
                        0xd51b_4401, // msr fpcr, x1
                        0xd53b_4402, // mrs x2, fpcr
                    ],
                )
                .with(1, u64::MAX)
            },
            &ALL_WAYS,
            after,
        ),
        (
            program(
                "dc cvau",
                &[
                    0xd50b_7b21, // dc cvau, x1
                    0xd50b_7b2f, // dc cvau, x15
                ],
            )
            .with(15, DATA),
            &ALL_WAYS,
            after,
        ),
        (
            program(
                "stand-ins",
                &[
                    add_imm(18, 18, 1),
                    0xf940_0037, // ldr x23, [x1]
                    0xaa1c_03e0, // mov x0, x28
                    add_imm(15, 15, 1),
                    0xf900_0438, // str x24, [x1, #8]
                    0x8b18_01e5, // add x5, x15, x24
                    0xa940_5c38, // ldp x24, x23, [x1]
                    0x8b17_0240, // add x0, x18, x23
                    0x8b12_02f7, // add x23, x23, x18
                ],
            ),
            &ALL_WAYS,
            after,
        ),
        (constant, &ALL_WAYS, after),
        (
            program(
                "float status",
                &[
                    0xd53b_4420, // mrs x0, fpsr
                    0xd51b_4401, // msr fpcr, x1
                    0xd53b_4402, // mrs x2, fpcr
                ],
            )
            .with(1, 0),
            &ALL_WAYS,
            after,
        ),
        (
            program("svc", &[0xd503_201f, add_imm(0, 0, 1), SVC]),
            &ALL_WAYS,
            |_| Ends::MachineGoesOn(ANSWER),
        ),
        (
            program("brk", &[add_imm(0, 0, 1), 0xd420_0020]),
            &ALL_WAYS,
            |_| Ends::Call(TRAP),
        ),
    ];
    each(&with_prefixes(programs));
}

/// `word` through x1 one word off its alignment: on the CPU we present an exclusive, a load-acquire and a
/// store-release fault on an unaligned address before touching memory (Arm ARM: alignment checking of exclusive and
/// acquire-release accesses; the CPU has no FEAT_LSE2), where the model's chip may load.
fn misaligned_at(name: &'static str, word: u32) -> Program {
    Program {
        raises: vec![GUEST],
        ..program(name, &[word]).with(1, DATA + 4)
    }
}

/// The exclusive forms (carry.rs `exclusive`): a load and a store of one register and of a pair, the store succeeding
/// (status 0) after its load and failing (status 1) with nothing remembered, `clrex`, a load-acquire, and each through
/// a misaligned address, which goes to the inside's Misaligned call.
#[test]
fn a_stop_anywhere_in_an_exclusive_goes_on_as_the_guest_s() {
    let after = any_exit;
    let misaligned = |_: &Program| Ends::Call(MISALIGNED);
    let programs: Vec<Case> = vec![
        (
            program(
                "ldxr, stxr",
                &[
                    0xc85f_7c20, // ldxr x0, [x1]
                    add_imm(0, 0, 1),
                    0xc804_7c20, // stxr w4, x0, [x1]
                ],
            ),
            &ALL_WAYS,
            after,
        ),
        (
            program(
                "ldxp, stxp",
                &[
                    0xc87f_0c22, // ldxp x2, x3, [x1]
                    0xc824_0c22, // stxp w4, x2, x3, [x1]
                    0x887f_0c22, // ldxp w2, w3, [x1]
                    0x8824_0c22, // stxp w4, w2, w3, [x1]
                ],
            ),
            &ALL_WAYS,
            after,
        ),
        (program("stxr alone", &[0xc804_7c20]), &ALL_WAYS, after),
        (
            program(
                "bytes, halves and words",
                &[
                    0x085f_7c20, // ldxrb w0, [x1]
                    0x0804_7c20, // stxrb w4, w0, [x1]
                    0x485f_7c20, // ldxrh w0, [x1]
                    0x4804_7c20, // stxrh w4, w0, [x1]
                    0x885f_7c20, // ldxr w0, [x1]
                    0x8804_7c20, // stxr w4, w0, [x1]
                ],
            ),
            &ALL_WAYS,
            after,
        ),
        (
            program("clrex", &[0xc85f_7c20, 0xd503_305f, 0xc804_7c20]),
            &ALL_WAYS,
            after,
        ),
        (
            program("ldar", &[0xc8df_fc20, 0x08df_fc20]),
            &ALL_WAYS,
            after,
        ), // ldar x0, ldarb w0, [x1]
        (
            program("ldxr through sp", &[0xc85f_7fe0, 0xc804_7fe0]),
            &ALL_WAYS,
            after,
        ),
        (
            misaligned_at("ldar misaligned", 0xc8df_fc20),
            &ALL_WAYS,
            misaligned,
        ),
        (
            misaligned_at("ldxr misaligned", 0xc85f_7c20),
            &ALL_WAYS,
            misaligned,
        ),
        (
            misaligned_at("stxr misaligned", 0xc804_7c20),
            &ALL_WAYS,
            misaligned,
        ),
    ];
    each(&with_prefixes(programs));
}

/// The loops of looks_run.rs whose branches are linked within the piece (translator `translate`, linking within: a
/// part of the same way entered with the guest's count, and a part of another way entered through words of its own):
/// `TWO_LOOPS` alone, and behind `cbz x2` and an add of each register from x7 up but x18, x23 and x28, so that the loops
/// are parts of another way in process.
fn linked_loops() -> Vec<(&'static str, Vec<u32>)> {
    let two_loops = vec![
        add_imm(1, 1, 1), // T
        add_imm(3, 3, 1),
        add_imm(4, 4, 1),
        add_imm(6, 6, 1),
        0xf100_0400, // P: subs x0, x0, #1
        0x54ff_ff60, // b.eq T
        0xf100_04a5, // Q: subs x5, x5, #1
        0x54ff_ffa1, // b.ne P
        add_imm(2, 2, 1),
    ];
    let named: Vec<u32> = (7..31).filter(|r| ![18, 23, 28].contains(r)).collect();
    let mut behind = vec![0xb400_0002 | ((1 + named.len() as u32) << 5)]; // cbz x2, T
    behind.extend(named.iter().map(|&r| add_imm(r, r, 1)));
    behind.extend(&two_loops);
    vec![("two loops", two_loops), ("two loops behind", behind)]
}

/// Code moved to another guest address by its address places alone (guest-cpu `Translation::moved`, which rewrites each
/// place's word for its new address: "what translating it there gives") still runs as the guest's own words there, and
/// takes the branches it took before it moved: the branches linking within the piece are no address places, so moving
/// the code leaves them as they are. From x0 2 and x5 5 (P goes back to T once) and x2 zero and not, every stop of the
/// moved code's run resolves to a state of the guest's run at the new address, and the run stops before as many words
/// and leaves where the run before moving left, moved too.
#[test]
fn code_moved_with_its_links_runs_as_the_guest_s_words_at_its_new_address() {
    const BY: u64 = 0x10_0000;
    for (name, code) in linked_loops() {
        for x2 in [0, 1] {
            let p = Program {
                look_ahead: LookAhead::Full,
                ..program(name, &code).with(0, 2).with(5, 5).with(2, x2)
            };
            let moved = Program {
                at: GUEST + BY,
                ..p.clone()
            };
            for way in [Way::Machine, Way::Process, WINDOW_WAY] {
                let mut t = translation(&p, &way);
                t.moved::<Translating>(BY);
                let ran = run_translated(&moved, &way, &t);
                let before = run(&p, &way);
                let what = format!("{name} x2 {x2} {way:?}");
                let Left::Exit(left) = before.left else {
                    panic!("{what}: {:?}", before.left);
                };
                assert_eq!(ran.left, Left::Exit(left + BY), "{what}");
                assert_eq!(ran.stops.len(), before.stops.len(), "{what}");
            }
        }
    }
}

/// The first doubleword of a program's data.
fn first_doubleword(p: &Program) -> u64 {
    u64::from_le_bytes(p.data[0].1[..8].try_into().expect("eight bytes"))
}

/// Loads and stores whose register fields collide where Arm leaves the result open (carry.rs `collision`), with the
/// meanings' choice stated (memory.rs: a load writes rt2, then rt, then the written back base, so the base wins and one
/// register loaded twice keeps the first element; a store writes its registers' values from before the access): the
/// host's chip is given its last listed choice, and every stop must still resolve to the guest's run.
#[test]
fn a_stop_anywhere_in_a_colliding_access_goes_on_as_the_meaning_s() {
    let mut cases: Vec<Case> = Vec::new();
    let mut add =
        |name: &'static str, word: u32, chosen: &dyn Fn(&Program) -> Vec<(u64, usize, u64)>| {
            let mut p = program(name, &[word]);
            p.chosen = chosen(&p);
            cases.push((p, &ALL_WAYS, any_exit));
        };
    add("ldr x1, [x1, #8]!", 0xf840_8c21, &|_| {
        vec![(GUEST, 1, DATA + 8)]
    });
    add("ldr x1, [x1], #8", 0xf840_8421, &|_| {
        vec![(GUEST, 1, DATA + 8)]
    });
    add("ldp x3, x4, [x3], #16", 0xa8c1_1063, &|_| {
        vec![(GUEST, 3, DATA + 16)]
    });
    add("ldp x5, x5, [x1]", 0xa940_1425, &|p| {
        vec![(GUEST, 5, first_doubleword(p))]
    });
    add("str x3, [x3, #8]!", 0xf800_8c63, &|_| Vec::new());
    add("stp x1, x2, [x1, #16]!", 0xa981_0821, &|_| Vec::new());
    each(&cases);
}

/// The doubleword of a program's data at byte `at`, and its word there, zero- and sign-extended.
fn doubleword_at(p: &Program, at: usize) -> u64 {
    u64::from_le_bytes(p.data[0].1[at..at + 8].try_into().expect("eight bytes"))
}

fn word_at_data(p: &Program, at: usize) -> u64 {
    doubleword_at(p, at) & 0xffff_ffff
}

fn signed_word_at_data(p: &Program, at: usize) -> u64 {
    word_at_data(p, at) as u32 as i32 as i64 as u64
}

/// Every load pair whose registers the translator could write into one (carry.rs `into_one`, `pair_into_one`,
/// `collision`, `access_in_process`): a pair into one register, the zero register too, of each size, signed, not
/// temporal, at an offset, pre- and post-indexed, through x1 and the stack pointer; and a pair one of whose registers is
/// its written back base. Arm leaves each open (LDP, LDPSW, LDNP: CONSTRAINED UNPREDICTABLE where t == t2, or where a
/// written back base is t or t2), and the meaning chooses (memory.rs): one register loaded twice keeps the first element,
/// the base wins over a register loaded. Each runs in every way, every word of the piece on every chip behavior the
/// model lists (the module's check), and every stop resolves to the guest's run with the meaning's choice. The access is
/// stated too: from x1 4 bytes under the end of the data, and from the end itself, the pair reaches an unmapped page, and
/// every run faults there with nothing loaded and no base written back, as the guest's does; the x29 pair loads from
/// stack bytes the program sets. A pair of the zero register and another is not open, and loads the other.
#[test]
fn a_load_pair_into_one_register_loads_its_first_element_and_faults_as_the_guest_s() {
    let mut cases: Vec<Case> = Vec::new();
    let mut add =
        |name: &'static str, word: u32, chosen: &dyn Fn(&Program) -> Vec<(u64, usize, u64)>| {
            let mut p = program(name, &[word]);
            p.data
                .push((SP - 16, (0..16u8).map(|b| 0xc0 ^ b).collect()));
            p.chosen = chosen(&p);
            cases.push((p.clone(), &ALL_WAYS, any_exit));
            if name.contains("x1") {
                let end = DATA + 2 * PAGE_BYTES;
                for x1 in [end - 4, end] {
                    let mut faulting = p.clone().with(1, x1);
                    faulting.chosen = Vec::new();
                    cases.push((faulting, &ALL_WAYS, |_| Ends::Fault));
                }
            }
        };
    let none = |_: &Program| Vec::new();
    add("ldp xzr, xzr, [x1], #16", 0xa8c1_7c3f, &none);
    add("ldp xzr, xzr, [x1, #16]!", 0xa9c1_7c3f, &none);
    add("ldp xzr, xzr, [x1]", 0xa940_7c3f, &none);
    add("ldp wzr, wzr, [x1], #8", 0x28c1_7c3f, &none);
    add("ldpsw xzr, xzr, [x1], #8", 0x68c1_7c3f, &none);
    add("ldnp xzr, xzr, [x1, #16]", 0xa841_7c3f, &none);
    add("ldp xzr, xzr, [sp], #16", 0xa8c1_7fff, &none);
    add("ldp x5, x5, [x1], #16", 0xa8c1_1425, &|p| {
        vec![(GUEST, 5, doubleword_at(p, 0))]
    });
    add("ldp x5, x5, [x1, #16]!", 0xa9c1_1425, &|p| {
        vec![(GUEST, 5, doubleword_at(p, 16))]
    });
    add("ldnp x5, x5, [x1]", 0xa840_1425, &|p| {
        vec![(GUEST, 5, doubleword_at(p, 0))]
    });
    add("ldp w5, w5, [x1, #8]", 0x2941_1425, &|p| {
        vec![(GUEST, 5, word_at_data(p, 8))]
    });
    add("ldpsw x5, x5, [x1, #8]", 0x6941_1425, &|p| {
        vec![(GUEST, 5, signed_word_at_data(p, 8))]
    });
    add("ldp x1, x1, [x1], #16", 0xa8c1_0421, &|_| {
        vec![(GUEST, 1, DATA + 16)]
    });
    add("ldp x2, x1, [x1], #16", 0xa8c1_0422, &|_| {
        vec![(GUEST, 1, DATA + 16)]
    });
    // Not open: the zero register and another (Arm ARM, LDP: t == t2 only is open), each loaded.
    add("ldp xzr, x5, [x1], #16", 0xa8c1_143f, &none);
    add("ldp x5, xzr, [x1, #16]!", 0xa9c1_7c25, &none);
    add("ldp x29, x29, [sp, #-16]!", 0xa9ff_77fd, &|_| {
        vec![(
            GUEST,
            29,
            u64::from_le_bytes(core::array::from_fn(|b| 0xc0 ^ b as u8)),
        )]
    });
    each(&cases);
}

/// Stores and loads across the end of the data into an unmapped page (carry.rs `page_crossing`): the probes run before
/// the access, so the run faults with nothing of the access written, as the guest's does, though the host's chip writes
/// the bytes below a fault.
#[test]
fn an_access_into_an_unmapped_page_faults_with_nothing_written() {
    let end = DATA + 2 * PAGE_BYTES;
    let mut cases: Vec<Case> = Vec::new();
    for (name, word) in [
        ("stur x2, [x1, #-4]", 0xf81f_c022u32),
        ("stp x2, x3, [x1, #-8]", 0xa93f_8c22),
        ("stur q0, [x1, #-8]", 0x3c9f_8020),
        ("ldur x0, [x1, #-4]", 0xf85f_c020),
        ("str x2, [x1, x4]", 0xf824_6822),
        ("st1 {v0.16b-v2.16b}, [x5]", 0x4c00_60a0),
    ] {
        // First `ld1 {v0.16b-v2.16b}, [x6]` from the data, so that the vector stores write bytes the data does not hold.
        let p = program(name, &[0x4c40_60c0, word])
            .with(1, end)
            .with(4, -4i64 as u64)
            .with(5, end - 40)
            .with(6, DATA);
        cases.push((p, &ALL_WAYS, |_| Ends::Fault));
    }
    // In a loop whose copy runs once x1 is found aligned: `str x3, [x18, x0, lsl #3]` names x18, which every way
    // withholds; in process the lowest free register, x1, stands in for it. x1's test before the loop says nothing of
    // x18, so the store still has its page test, and across the end of the data it faults with nothing written.
    let mut looped = program(
        "a stand-in for a base tested before the loop",
        &[
            0xf860_7822, // ldr x2, [x1, x0, lsl #3]
            0xf820_7a43, // str x3, [x18, x0, lsl #3]
            0xf100_0400, // subs x0, x0, #1
            0x54ff_ffa1, // b.ne the ldr
        ],
    )
    .with(0, 1)
    .with(18, end - 12);
    looped.look_ahead = LookAhead::Full;
    cases.push((looped, &ALL_WAYS, |_| Ends::Fault));
    each(&cases);
}

/// What one run of the sweep found: the piece ran as the guest's own words did at every stop, or did so with the guest's
/// word run as another behavior the model lists, or the harness found a difference (its message).
#[derive(Debug)]
enum Agreement {
    /// Every stop resolved to a state of the guest's own run, made with the behavior of this index among those a chip
    /// of the CPU we present may have for the guest's word in a program of one word (0 the first; another where Arm
    /// leaves a case open), with the first of each in a longer one; and the kind of the first word's behavior.
    Agrees(usize, &'static str),
    Differs(String),
}

/// The message of a caught panic: the harness formats its own; a panic with a fixed message (an arithmetic overflow in
/// the model, say) carries the text alone.
fn message_of(payload: Box<dyn std::any::Any + Send>) -> String {
    match payload.downcast::<String>() {
        Ok(message) => *message,
        Err(payload) => payload
            .downcast::<&'static str>()
            .map(|message| (*message).to_string())
            .expect("a panic carries a message"),
    }
}

/// The presented chip with the instruction of `word` running each behavior a chip of the CPU we present may have for it
/// ([`presented_behaviors`]), in the model's order; the chip alone where there is none (a run then says the model knows
/// no behavior of the word).
fn chips_for(word: u32) -> Vec<Chip> {
    let first = &chips().0;
    let behaviors: Vec<Chip> = first
        .iter()
        .position(|(mask, value, _)| word & *mask == *value)
        .map(|at| {
            let instruction = listed(word).expect("each entry of the chip is a listed instruction");
            presented_behaviors(instruction)
                .into_iter()
                .map(|behavior| {
                    let mut chip = first.clone();
                    chip[at].2 = Some(behavior);
                    chip
                })
                .collect()
        })
        .unwrap_or_default();
    if behaviors.is_empty() {
        vec![first.clone()]
    } else {
        behaviors
    }
}

/// The guest chips a program is judged against: for a program of one word each behavior a chip of the CPU we present
/// may have for it ([`chips_for`]), for a longer one the presented chip's first behaviors.
fn guests_of(p: &Program) -> Vec<Chip> {
    match p.code[..] {
        [word] => chips_for(word),
        _ => vec![chips().0.clone()],
    }
}

/// [`run`] of `p` in `way`, its panic caught as a difference, against each chip of [`guests_of`] in turn.
fn agreement(p: &Program, way: &Way) -> Agreement {
    let guests = guests_of(p);
    let translated = translation(p, way);
    let mut message = String::new();
    for (k, guest) in guests.iter().enumerate() {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_against(p, way, &translated, guest)
        })) {
            Ok(_) => {
                let kind = if raises_undefined(p.code[0]) {
                    "Undefined"
                } else {
                    guest
                        .iter()
                        .find(|(mask, value, _)| p.code[0] & mask == *value)
                        .and_then(|(.., behavior)| behavior.as_ref())
                        .map_or("at EL0", kind_of_behavior)
                };
                return Agreement::Agrees(k, kind);
            }
            Err(payload) => message = message_of(payload),
        }
    }
    // In the window, a stack pointer the guest moves out of its 32 bits faults where it is written (carry.rs
    // `stack_pointer_in_process`, `stack_check`), where the guest's own run need not.
    let leaves =
        std::panic::catch_unwind(|| guest_run(&chips().0, p).iter().any(|s| s.sp >= 1 << 32));
    if leaves.unwrap_or(false) {
        return Agreement::Differs(format!("the stack pointer leaves the window: {message}"));
    }
    Agreement::Differs(message)
}

/// The kinds of a difference [`explained`] judges, each from the harness's message: a stack pointer moved out of
/// the window ([`agreement`]); a loop the harness stopped following ([`run_translated`]'s limit); a fault at a rule c
/// probe, the `ldr wzr, [sp]` after a `sub` or the `ldur wzr, [sp, #-4]` after an `add` (carry.rs
/// `stack_pointer_in_process`), at an unmapped page or on a misaligned stack pointer. Any other is "unexplained".
fn kind_of(message: &str) -> &'static str {
    let probe = message.contains("0xb94003ff:") || message.contains("0xb85fc3ff:");
    if message.starts_with("the stack pointer leaves the window") {
        "the stack pointer leaves the window"
    } else if message.contains("the piece leaves within") {
        "a loop followed to the limit, every stop agreeing"
    } else if probe && message.contains("raised StackPointerAlignmentFault") {
        "a rule c probe raises a stack pointer alignment fault"
    } else if probe && message.contains("faulted at") {
        "a rule c probe faults where the guest's step does not"
    } else {
        "unexplained"
    }
}

/// The sweep's counts, in each way: runs, pieces agreeing, no piece made, and each kind of difference with its count
/// and first example.
#[derive(Default)]
struct Sweep {
    runs: u64,
    agrees: u64,
    /// Agreements by the index of the behavior the guest's word ran as, and that behavior's kind.
    by_behavior: std::collections::BTreeMap<(usize, &'static str), u64>,
    /// The forms that agreed under a behavior other than the first, or as a chip without their feature.
    unusual:
        std::collections::BTreeMap<(usize, &'static str), std::collections::BTreeSet<&'static str>>,
    differs: std::collections::BTreeMap<String, (u64, String)>,
}

/// Runs every program in every way on `threads` threads, the harness's panics kept quiet, and prints the counts.
fn sweep(what: &str, programs: &[Program], threads: usize) -> Vec<Sweep> {
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let chunk = programs.len().div_ceil(threads.max(1)).max(1);
    let parts: Vec<Vec<Sweep>> = std::thread::scope(|scope| {
        let handles: Vec<_> = programs
            .chunks(chunk)
            .map(|part| {
                scope.spawn(move || {
                    let mut sweeps: Vec<Sweep> =
                        ALL_WAYS.iter().map(|_| Sweep::default()).collect();
                    for p in part {
                        for (way, s) in ALL_WAYS.iter().zip(sweeps.iter_mut()) {
                            s.runs += 1;
                            match agreement(p, way) {
                                Agreement::Agrees(k, kind) => {
                                    s.agrees += 1;
                                    *s.by_behavior.entry((k, kind)).or_default() += 1;
                                    if k > 0 || kind == "Unimplemented" {
                                        s.unusual.entry((k, kind)).or_default().insert(p.name);
                                    }
                                }
                                Agreement::Differs(message) => {
                                    let key = format!("{}: {}", p.name, kind_of(&message));
                                    let entry = s.differs.entry(key).or_insert((0, String::new()));
                                    entry.0 += 1;
                                    if entry.1.is_empty() {
                                        entry.1 = format!(
                                            "{:08x?} at {:#x}: {}",
                                            p.code.iter().take(4).collect::<Vec<_>>(),
                                            p.at,
                                            message.chars().take(1500).collect::<String>()
                                        );
                                    }
                                }
                            }
                        }
                    }
                    sweeps
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("a sweep thread"))
            .collect()
    });
    std::panic::set_hook(hook);
    let mut all: Vec<Sweep> = ALL_WAYS.iter().map(|_| Sweep::default()).collect();
    for part in parts {
        for (s, p) in all.iter_mut().zip(part) {
            s.runs += p.runs;
            s.agrees += p.agrees;
            for (k, n) in p.by_behavior {
                *s.by_behavior.entry(k).or_default() += n;
            }
            for (k, names) in p.unusual {
                s.unusual.entry(k).or_default().extend(names);
            }
            for (k, (n, example)) in p.differs {
                let entry = s.differs.entry(k).or_insert((0, example));
                entry.0 += n;
            }
        }
    }
    for (way, s) in ALL_WAYS.iter().zip(&all) {
        let differing: u64 = s.differs.values().map(|(n, _)| n).sum();
        println!(
            "{what} {way:?}: runs {} agree {} differ {differing}",
            s.runs, s.agrees
        );
        println!(
            "    agreeing by the presented behavior and its kind: {:?}",
            s.by_behavior
        );
        for ((k, kind), names) in &s.unusual {
            let names: Vec<&str> = names.iter().copied().collect();
            println!("    agreeing as behavior {k} ({kind}): {}", names.join(" "));
        }
        let mut kinds: std::collections::BTreeMap<&str, u64> = std::collections::BTreeMap::new();
        for (k, (n, _)) in &s.differs {
            *kinds.entry(k.rsplit(": ").next().unwrap_or(k)).or_default() += n;
        }
        for (kind, n) in &kinds {
            println!("    {n} {kind}");
        }
        for kind in kinds.keys() {
            let of_kind: Vec<_> = s
                .differs
                .iter()
                .filter(|(k, _)| k.ends_with(kind))
                .collect();
            let names: Vec<&str> = of_kind
                .iter()
                .map(|(k, _)| k.split(": ").next().unwrap_or(k))
                .collect();
            println!("    {kind}: forms {}: {}", names.len(), names.join(" "));
            for (k, (n, example)) in of_kind.iter().take(12) {
                println!("      {n} {k}: e.g. {example}");
            }
        }
    }
    all
}

fn threads() -> usize {
    std::env::var("RUST_TEST_THREADS")
        .ok()
        .and_then(|t| t.parse().ok())
        .unwrap_or(4)
}

/// THE TRANSLATIONS AGREE, OVER THE INSTRUCTION LIST: for each form of the list, eight words of it (its free bits
/// drawn from a fixed seed), each alone as a program, translated in each way and run with every stop resolved
/// ([`run`]): the piece runs as the guest's own word does, or ends in a kind [`explained`] accounts for.
#[test]
fn every_form_of_the_instruction_list_runs_as_the_guest_s_word_in_every_way() {
    let mut rng = fastrand::Rng::with_seed(0x51a7_e5a9_2ee0_0019);
    // Eight words of each form every time; more when asked (`WORDS`), as a measurement.
    let words: usize = std::env::var("WORDS")
        .ok()
        .and_then(|w| w.parse().ok())
        .unwrap_or(8);
    let mut programs = Vec::new();
    for form in wcontainers_arm64::forms::all() {
        let name: &'static str = Box::leak(form.name.clone().into_boxed_str());
        for _ in 0..words {
            programs.push(program(name, &[form.word(rng.u32(..))]));
        }
    }
    let sweeps = sweep("forms", &programs, threads());
    assert_eq!(unexplained(&sweeps), Vec::<String>::new());
}

/// The kinds a run may end in besides agreeing ([`Agreement::Agrees`], with a behavior a chip of the CPU we present may
/// have), each with why: a loop followed as far as the harness follows a piece, every stop agreeing; and in the window, not displaced, the stack rules of
/// carry.rs `stack_pointer_in_process`: a stack pointer moved out of the window faults where it is written, and a rule
/// c probe faults where the step reaches an unmapped page (the state after the step; status doc `Probed`).
fn explained(kind: &str, way: &Way) -> bool {
    let window = matches!(
        way,
        Way::InProcess {
            displaced: false,
            ..
        }
    );
    kind == "a loop followed to the limit, every stop agreeing"
        || window && kind == "the stack pointer leaves the window"
        || window && kind == "a rule c probe faults where the guest's step does not"
}

/// [`is_system_call`], [`kind_of`] and [`explained`] as their documentation states them.
#[test]
fn the_sweep_s_rules_are_the_documented_ones() {
    // `svc #0`, `svc #0x608`; not `hvc #0`, `brk #1` or `udf #1`.
    for (word, call) in [
        (0xd400_0001, true),
        (0xd400_c101, true),
        (0xd400_0002, false),
        (0xd420_0020, false),
        (0x0000_0001, false),
    ] {
        assert_eq!(is_system_call(word), call, "{word:#010x}");
    }
    // A system call and `ic ivau, x1`, x5 or xzr; not `dc cvau, x1`, `ic iallu`, `hvc #0`.
    for (word, answered) in [
        (0xd400_0001, true),
        (0xd50b_7521, true),
        (0xd50b_7525, true),
        (0xd50b_753f, true),
        (0xd50b_7b21, false),
        (0xd508_751f, false),
        (0xd400_0002, false),
    ] {
        assert_eq!(is_answered(word), answered, "{word:#010x}");
    }
    // Number 31 is the zero register: it reads as zero and keeps nothing.
    let mut registers: [u64; 31] = core::array::from_fn(|r| r as u64 + 100);
    assert_eq!(read(&registers, 30), 130);
    assert_eq!(read(&registers, 31), 0);
    write(&mut registers, 31, 7);
    write(&mut registers, 0, 9);
    let mut expected: [u64; 31] = core::array::from_fn(|r| r as u64 + 100);
    expected[0] = 9;
    assert_eq!(registers, expected);
    let loops = "a loop followed to the limit, every stop agreeing";
    let out = "the stack pointer leaves the window";
    let probe = "a rule c probe faults where the guest's step does not";
    let misaligned = "a rule c probe raises a stack pointer alignment fault";
    for (message, kind) in [
        (
            "the stack pointer leaves the window: p word 9 0x397ffdff: faulted at 0x700000fff",
            out,
        ),
        ("p Process: the piece leaves within 100000 words", loops),
        (
            "p W word 2 0xb94003ff: [d10023ff, b94003ff]: raised StackPointerAlignmentFault",
            misaligned,
        ),
        (
            "p W word 1 0xb94003ff: [d14007ff, b94003ff]: faulted at 0x600007140, Span",
            probe,
        ),
        (
            "p W word 1 0xb85fc3ff: [910043ff, b85fc3ff]: faulted at 0x600009ffc, Span",
            probe,
        ),
        (
            "p W word 0 0xf94003e0: [f94003e0, b94003ff]: faulted at 0x600007140, Span",
            "unexplained",
        ),
        (
            "p W word 1 0xb94003ff: [d14007ff, b94003ff]: a stop there means",
            "unexplained",
        ),
        (
            "p Machine: raised ProgramCounterAlignmentFault",
            "unexplained",
        ),
        (
            "p W word 0 0xf94003e0: [f94003e0, b94003ff]: raised StackPointerAlignmentFault",
            "unexplained",
        ),
    ] {
        assert_eq!(kind_of(message), kind, "{message}");
    }
    for way in ALL_WAYS {
        let window = way == WINDOW_WAY;
        assert!(explained(loops, &way));
        assert_eq!(explained(out, &way), window, "{way:?}");
        assert_eq!(explained(probe, &way), window, "{way:?}");
        assert!(!explained(misaligned, &way));
        assert!(!explained("unexplained", &way));
    }
}

/// The window's stack rule at its edge: `orr sp, xzr, #0x100000000` moves the stack pointer one past the window's 32
/// bits, which in the window faults where it is written and in every other way runs as the guest's word does; `orr
/// sp, xzr, #0xfffffff0`, inside them, runs as the guest's word does in every way.
#[test]
fn a_stack_pointer_moved_past_the_window_differs_in_the_window_alone() {
    let past = program("sp at 2^32", &[0xb260_03ff]);
    let inside = program("sp at 2^32 - 16", &[0xb27c_6fff]);
    for way in ALL_WAYS {
        let found = agreement(&past, &way);
        if way == WINDOW_WAY {
            assert!(
                matches!(&found, Agreement::Differs(m) if kind_of(m) == "the stack pointer leaves the window"),
                "{found:?}"
            );
        } else {
            assert!(
                matches!(found, Agreement::Agrees(0, "Documented")),
                "{way:?}: {found:?}"
            );
        }
        let found = agreement(&inside, &way);
        assert!(
            matches!(found, Agreement::Agrees(0, "Documented")),
            "{way:?}: {found:?}"
        );
    }
}

/// A WORD THE CPU WE PRESENT LACKS raises an undefined instruction before it does anything, alone and with a `nop` after
/// it, and the piece agrees in every way: one of a feature it lacks (`aese v1.16b, v29.16b`, FEAT_AES; `sdot v0.4s,
/// v1.16b, v2.16b`, FEAT_DotProd; `cpyfp [x0]!, [x1]!, x2!`, FEAT_MOPS), one whose field values need a feature it lacks
/// (Arm's conditions: `scvtf v10.4h, v29.4h, #6`, FEAT_FP16; `pmull v3.1q, v7.1d, v11.1d`, FEAT_PMULL), one of a
/// reserved field value no encoding has (`cnt v0.8h, v1.8h`, size 01; `ldr x0, [x1, w2, uxtb]`, option 000). A hint of
/// a feature it lacks runs as that hint (`bti c`, `paciasp`): nothing changes but the program counter.
#[test]
fn a_word_the_cpu_lacks_raises_at_once_and_a_hint_runs_as_one() {
    for (name, word) in [
        ("aese", 0x4e28_4ba1),
        ("sdot", 0x4e82_9420),
        ("cpyfp", 0x1901_0440),
        ("scvtf .4h", 0x0f1a_e7aa),
        ("pmull .1q", 0x0eeb_e0e3),
        ("cnt .8h", 0x4e60_5820),
        ("ldr uxtb", 0xf862_0820),
    ] {
        let alone = program(name, &[word]);
        let followed = program(name, &[word, 0xd503_201f]);
        for p in [&alone, &followed] {
            assert_eq!(guest_run(&chips().0, p).len(), 1, "{name}");
            for way in ALL_WAYS {
                let found = agreement(p, &way);
                assert!(
                    matches!(found, Agreement::Agrees(0, "Undefined")),
                    "{name} {way:?}: {found:?}"
                );
            }
        }
    }
    for (name, word) in [("bti c", 0xd503_245f), ("paciasp", 0xd503_233f)] {
        let p = program(name, &[word]);
        runs_to_its_end(
            &p,
            "Documented",
            &[(30, GUEST + 0x400), (0, registers()[0])],
        );
    }
}

/// SYSTEM INSTRUCTIONS AT EL0 ([`at_el0`]): `msr daifset, #2`, `sysl x0, #0, c0, c0, #0` and `ic iallu` raise an
/// undefined instruction before they do anything; `dc cvau, x1` and `ic ivau, x1` on the data change nothing, and on an
/// unmapped address (x5) fault there (`ic ivau` in the inside, which answers it); `dc zva, x1` from 16 bytes into the data zeroes its first 64 bytes and no more
/// (read back by `ldr x6, [x3]` and `ldr x7, [x3, #64]`); `hint #0x7f`, a hint of no instruction, runs as NOP.
#[test]
fn a_system_instruction_does_at_el0_what_the_cpu_we_present_does() {
    for (name, word) in [
        ("msr daifset", 0xd503_42df),
        ("sysl", 0xd528_0000),
        ("sysl x1, #3, c7, c5, #1", 0xd52b_7521),
        ("msr uao, #1", 0xd500_417f),
        ("ic iallu", 0xd508_751f),
    ] {
        let p = program(name, &[word]);
        assert_eq!(guest_run(&chips().0, &p).len(), 1, "{name}");
        for way in ALL_WAYS {
            let found = agreement(&p, &way);
            assert!(
                matches!(found, Agreement::Agrees(0, "at EL0")),
                "{name} {way:?}: {found:?}"
            );
        }
    }
    // `dc cvau`, `dc cvac`, `dc civac` on the data, and `dc cvau` on the read-only code page (x30), run.
    for (name, word) in [
        ("dc cvau", 0xd50b_7b21),
        ("dc cvac", 0xd50b_7a21),
        ("dc civac", 0xd50b_7e21),
        ("dc cvau x30", 0xd50b_7b3e),
    ] {
        runs_to_its_end(&program(name, &[word]), "at EL0", &[(1, DATA)]);
    }
    // On the zero register's address, 0, `dc cvau` faults; `dc zva` on the read-only code page (x30) faults.
    each(&[
        (program("dc cvau xzr", &[0xd50b_7b3f]), &ALL_WAYS, |_| {
            Ends::Fault
        }),
        (program("dc zva x30", &[0xd50b_743e]), &ALL_WAYS, |_| {
            Ends::Fault
        }),
    ]);
    // `ic ivau` is the inside's: the machine way's goes on after it, the others leave the piece at its call.
    each(&[(program("ic ivau", &[0xd50b_7521]), &ALL_WAYS, |_| {
        Ends::MachineGoesOn(ANSWER)
    })]);
    for (name, word) in [("dc cvau", 0xd50b_7b21), ("ic ivau", 0xd50b_7521)] {
        let found = agreement(&program(name, &[word]), &Way::Machine);
        assert!(
            matches!(found, Agreement::Agrees(0, "at EL0")),
            "{name}: {found:?}"
        );
        let unmapped = program(name, &[word & !31 | 5]);
        assert_eq!(guest_run(&chips().0, &unmapped).len(), 1, "{name}");
        for way in ALL_WAYS {
            let found = agreement(&unmapped, &way);
            assert!(
                matches!(found, Agreement::Agrees(0, "at EL0")),
                "{name} unmapped {way:?}: {found:?}"
            );
        }
    }
    // `dc cvau` faults in the piece itself; `ic ivau` is the inside's, which raises the guest's fault.
    each(&[(
        program("dc cvau unmapped", &[0xd50b_7b25]),
        &ALL_WAYS,
        |_| Ends::Fault,
    )]);
    each(&[(
        program("ic ivau unmapped", &[0xd50b_7525]),
        &ALL_WAYS,
        |_| Ends::Call(ANSWER),
    )]);
    let after: u64 = u64::from_le_bytes(core::array::from_fn(|k| {
        (64 + k as u8).wrapping_mul(37) ^ 0x5a
    }));
    let p = program(
        "dc zva, ldr, ldr, ldr",
        &[0xd50b_7421, 0xf940_0066, 0xf940_1c68, 0xf940_2067],
    )
    .with(1, DATA + 16);
    runs_to_its_end(&p, "at EL0", &[(6, 0), (8, 0), (7, after)]);
    runs_to_its_end(
        &program("hint #0x7f", &[0xd503_2fff]),
        "at EL0",
        &[(0, registers()[0])],
    );
}

/// `DC ZVA` AND THE CACHE OPERATIONS AT ADDRESSES THAT TELL THE DOCUMENTED NUMBERS FROM THEIR NEIGHBOURS ([`at_el0`]):
/// DCZID_EL0 4 is a block of 64 bytes (4-byte words, 2 to the 4th of them), aligned to 64. `dc zva` from DATA + 0x70
/// (bits 4, 5 and 6 set) zeroes DATA + 0x40 to DATA + 0x7f and no other byte: x6 (at + 0x38) and x9 (at + 0x80) keep
/// their bytes, x7 (at + 0x40) and x8 (at + 0x78) read 0. A fault is at the address in Xt (Linux's si_addr, measured
/// on the native track): `dc zva` from + 0x30 into the read-only code page is a permission fault of a write there,
/// `dc zva` and `dc cvau` at the unmapped address in x5 a translation fault of a write and of a read.
#[test]
fn dc_zva_zeroes_its_documented_block_and_a_fault_is_at_the_address_in_xt() {
    use wcontainers_processor_architecture_arm64::{AccessDirection, FaultStatus};
    let byte = |k: u64| (k as u8).wrapping_mul(37) ^ 0xa5;
    let old = |at: u64| u64::from_le_bytes(core::array::from_fn(|k| byte(at + k as u64)));
    let mut p = program(
        "dc zva, ldr, ldr, ldr, ldr",
        &[
            0xd50b_7421,
            0xf940_1c66,
            0xf940_2067,
            0xf940_3c68,
            0xf940_4069,
        ],
    )
    .with(1, DATA + 0x70);
    p.data = vec![(DATA, (0..256).map(byte).collect())];
    runs_to_its_end(
        &p,
        "at EL0",
        &[(6, old(0x38)), (7, 0), (8, 0), (9, old(0x80))],
    );
    let unmapped = registers()[5];
    for (name, word, x, status, access) in [
        (
            "dc zva read-only",
            0xd50b_743e,
            (30, GUEST + 0x430),
            FaultStatus::PermissionFaultLevel3,
            AccessDirection::Write,
        ),
        (
            "dc zva unmapped",
            0xd50b_7425,
            (5, unmapped),
            FaultStatus::TranslationFaultLevel3,
            AccessDirection::Write,
        ),
        (
            "dc cvau unmapped",
            0xd50b_7b25,
            (5, unmapped),
            FaultStatus::TranslationFaultLevel3,
            AccessDirection::Read,
        ),
    ] {
        let p = program(name, &[word]).with(x.0, x.1);
        assert_eq!(
            guest_ending(&chips().0, &p).1,
            Some(Some(Exception::DataAbort {
                status,
                access,
                address: x.1,
            })),
            "{name}"
        );
    }
    each(&[(
        program("dc zva unmapped", &[0xd50b_7425]),
        &ALL_WAYS,
        |_| Ends::Fault,
    )]);
}

/// `DC ZVA` AND `DC CVAU` AT A PAGE EDGE ARE CHECKED IN THE PAGE OF XT, NOT IN THE NEXT ONE ([`at_el0`]): the block is
/// aligned (64 bytes, DCZID_EL0 4), so it lies in the page of Xt, and a cache line too. Xt is the last byte of a page
/// whose next page has another permission, in both orders; Arm ARM pseudocode AArch64.DataMemZero and AArch64.DC
/// report a fault other than a debug one at the address in the register, Xt itself (Linux's si_addr agrees, measured
/// on the native track). The data's last page (read-write, DATA + 0x1fff) before an unmapped page, and before the
/// program's read-only page (the program at DATA + 0x2000): `dc zva` zeroes DATA + 0x1fc0 to DATA + 0x1fff and no
/// other byte (x6 at + 0x1fb8 keeps its bytes, x7 at + 0x1fc0 and x8 at + 0x1ff8 read 0), `dc cvau` runs. The
/// unmapped page before the data (DATA - 1): both fault there, a translation fault, of a write and of a read. The
/// program's read-only page before the data (the program at DATA - 0x1000, Xt DATA - 1): `dc zva` is a permission
/// fault of a write at DATA - 1, `dc cvau` runs.
#[test]
fn a_cache_operation_at_a_page_edge_is_checked_in_the_page_of_xt() {
    use wcontainers_processor_architecture_arm64::{AccessDirection, FaultStatus};
    let edge = DATA + 2 * PAGE_BYTES;
    let byte = |k: u64| (k as u8).wrapping_mul(37) ^ 0xa5;
    let old = |at: u64| u64::from_le_bytes(core::array::from_fn(|k| byte(at + k as u64)));
    let at = |mut p: Program, at: u64| {
        p.at = at;
        p
    };
    for (zva, cvau, next) in [
        (
            "dc zva and loads, unmapped next",
            "dc cvau, unmapped next",
            GUEST,
        ),
        (
            "dc zva and loads, read-only next",
            "dc cvau, read-only next",
            edge,
        ),
    ] {
        let mut p = at(
            program(zva, &[0xd50b_7421, 0xf940_0046, 0xf940_0447, 0xf940_2048]),
            next,
        )
        .with(1, edge - 1)
        .with(2, edge - 0x48);
        p.data = vec![(edge - 0x100, (0..0x100).map(byte).collect())];
        runs_to_its_end(&p, "at EL0", &[(6, old(0xb8)), (7, 0), (8, 0)]);
        let cvau = at(program(cvau, &[0xd50b_7b21]), next).with(1, edge - 1);
        runs_to_its_end(&cvau, "at EL0", &[(1, edge - 1)]);
    }
    for (name, word, start, status, access) in [
        (
            "dc zva unmapped before",
            0xd50b_7421,
            GUEST,
            FaultStatus::TranslationFaultLevel3,
            AccessDirection::Write,
        ),
        (
            "dc cvau unmapped before",
            0xd50b_7b21,
            GUEST,
            FaultStatus::TranslationFaultLevel3,
            AccessDirection::Read,
        ),
        (
            "dc zva read-only before",
            0xd50b_7421,
            DATA - PAGE_BYTES,
            FaultStatus::PermissionFaultLevel3,
            AccessDirection::Write,
        ),
    ] {
        let p = at(program(name, &[word]), start).with(1, DATA - 1);
        assert_eq!(
            guest_ending(&chips().0, &p).1,
            Some(Some(Exception::DataAbort {
                status,
                access,
                address: DATA - 1,
            })),
            "{name}"
        );
        each(&[(p, &ALL_WAYS, |_| Ends::Fault)]);
    }
    let cvau = at(
        program("dc cvau read-only before", &[0xd50b_7b21]),
        DATA - PAGE_BYTES,
    )
    .with(1, DATA - 1);
    runs_to_its_end(&cvau, "at EL0", &[(1, DATA - 1)]);
}

/// A `SYS` ONE FIELD AWAY FROM A CACHE OPERATION EL0 MAY USE raises an undefined instruction at EL0 (Arm ARM: no such
/// operation, one of EL1's, or one of a feature we do not present), in the guest's run ([`at_el0`]) and in every way:
/// each of op1, CRn, CRm and op2 of `dc zva` (3, 7, 4, 1) and of `dc cvau` (3, 7, 11, 1) changed, Xt x1 on the data.
#[test]
fn a_sys_one_field_from_a_cache_operation_raises_an_undefined_instruction() {
    for (name, word) in [
        ("sys #3, c7, c4, #5", 0xd50b_74a1),
        ("sys #3, c7, c4, #3 (dc gva)", 0xd50b_7461),
        ("sys #0, c7, c4, #1", 0xd508_7421),
        ("sys #7, c7, c4, #1", 0xd50f_7421),
        ("sys #3, c8, c4, #1", 0xd50b_8421),
        ("sys #3, c15, c4, #1", 0xd50b_f421),
        ("sys #3, c7, c12, #1 (dc cvap)", 0xd50b_7c21),
        ("sys #3, c7, c11, #2", 0xd50b_7b41),
        ("sys #0, c7, c11, #1", 0xd508_7b21),
        ("sys #3, c8, c11, #1", 0xd50b_8b21),
        ("sys #3, c2, c0, #0, xzr", 0xd50b_201f),
    ] {
        let p = program(name, &[word]);
        assert_eq!(
            guest_ending(&chips().0, &p).1,
            Some(Some(Exception::UndefinedInstruction)),
            "{name}"
        );
        for way in ALL_WAYS {
            let found = agreement(&p, &way);
            assert!(
                matches!(found, Agreement::Agrees(0, "at EL0")),
                "{name} {way:?}: {found:?}"
            );
        }
    }
}

/// AN ID REGISTER READS AS LINUX SHOWS IT FOR THE CPU WE PRESENT, `mrs x21` of each register of op0 3, op1 0, CRn 0,
/// in the guest's run and in every way. What Linux 7.0 on the ARM64 machine (Neoverse V2) gave, MEASURED in run 21,
/// is the value for every register that holds no field of a feature: MPIDR_EL1 0x80000000, REVIDR_EL1 0,
/// ID_AA64DFR0_EL1 6, ID_AA64MMFR0_EL1 0x00000111ff000000, 0 for each other register of CRm 2 to 7, SIGILL for CRm 1
/// and for CRm 0 op2 1 to 4 and 7. Where the machine's CPU has features we do not present, the value is the measured
/// one with those fields at "not implemented": ID_AA64PFR0_EL1 0x11 (measured 0x0001000100110011: FP and AdvSIMD 1
/// for FEAT_FP16, SVE and DIT 1), ID_AA64ISAR0_EL1 0x210000 (measured 0x1021100110212120: CRC32 1 and Atomic 2 kept),
/// ID_AA64PFR1_EL1, ID_AA64ISAR1_EL1, ID_AA64MMFR2_EL1 and ID_AA64ZFR0_EL1 0 (measured 0x101, 0x0011101101211052,
/// 0x0000000100000000, 0x0000100100110021: BTI, MTE, pointer authentication, LSE2, SVE and others). MIDR_EL1 is the
/// one we present, 0x410fd083. Outside that space Linux answers no read and no write (SIGILL): op1 1 (CCSIDR_EL1)
/// and CRn 1 (SCTLR_EL1) MEASURED, op0 2 (MDSCR_EL1) by the documentation, and `msr` of ID_AA64PFR0_EL1, a register
/// the Arm ARM makes read-only.
#[test]
fn an_id_register_reads_as_linux_shows_it_for_the_cpu_we_present() {
    for (name, word) in [
        ("mrs x21, ccsidr_el1", 0xd539_0015),
        ("mrs x21, sctlr_el1", 0xd538_1015),
        ("mrs x21, mdscr_el1", 0xd530_0255),
        ("msr id_aa64pfr0_el1, x21", 0xd518_0415),
    ] {
        let p = program(name, &[word]);
        let ending = guest_ending(&chips().0, &p).1;
        assert_eq!(trap_kind(&ending), Some(Stopping::Illegal), "{name}");
        each(&[(p, &ALL_WAYS, |_| Ends::Call(TRAP))]);
    }
    let shown = |crm: u32, op2: u32| -> Option<u64> {
        match (crm, op2) {
            (0, 0) => Some(0x410f_d083),
            (0, 5) => Some(0x8000_0000),
            (0, 6) => Some(0),
            (0, _) | (1, _) => None,
            (4, 0) => Some(0x11),
            (5, 0) => Some(6),
            (6, 0) => Some(0x0021_0000),
            (7, 0) => Some(0x0000_0111_ff00_0000),
            _ => Some(0),
        }
    };
    for crm in 0..8 {
        for op2 in 0..8 {
            let word = 0xd538_0015 | crm << 8 | op2 << 5;
            let p = program("mrs x21, an id register", &[word]);
            let what = format!("CRm {crm} op2 {op2}");
            let guests = guests_of(&p);
            let (states, ending) = guest_ending(&chips().0, &p);
            match shown(crm, op2) {
                Some(value) => {
                    assert_eq!(ending, None, "{what}");
                    assert_eq!(states.last().map(|s| s.x[21]), Some(value), "{what}");
                }
                None => assert_eq!(trap_kind(&ending), Some(Stopping::Illegal), "{what}"),
            }
            for way in ALL_WAYS {
                let k = match agreement(&p, &way) {
                    Agreement::Agrees(k, _) => k,
                    Agreement::Differs(message) => panic!("{what} {way:?}: {message}"),
                };
                let ran = run_against(&p, &way, &translation(&p, &way), &guests[k]);
                match shown(crm, op2) {
                    Some(value) => {
                        assert_eq!(ran.left, Left::Exit(GUEST + 4), "{what} {way:?}");
                        let last = ran.guest.last().map(|s| s.x[21]);
                        assert_eq!(last, Some(value), "{what} {way:?}");
                    }
                    None => assert_eq!(ran.left, Left::Call(TRAP), "{what} {way:?}"),
                }
            }
        }
    }
}

/// [`is_event`] at the targets that tell its rule from its neighbours: a branch to its own word counts, to the next
/// does not; `b` forward by 2 to the 24th words (bit 24 of imm26 set, bit 25 clear) from 0x10000000 does not; `b` back 2 words from
/// address 8 reaches address 0 and counts; `b.eq` and `tbz` back one word count, forward one do not.
#[test]
fn an_event_is_a_branch_to_its_own_word_or_below() {
    for (word, at, event) in [
        (0x1400_0000, GUEST, true),
        (0x1400_0001, GUEST, false),
        (0x1500_0000, 0x1000_0000, false),
        (0x17ff_ffff, GUEST, true),
        (0x17ff_fffe, 8, true),
        (0x54ff_ffe0, GUEST, true),
        (0x5400_0020, GUEST, false),
        (0x3607_ffe0, GUEST, true),
        (0x3600_0020, GUEST, false),
        (0x9400_0001, GUEST, true),
    ] {
        assert_eq!(is_event(word, at), event, "{word:#010x} at {at:#x}");
    }
}

/// THE ZERO REGISTER WHERE A STOP NAMES IT: `blr xzr` goes to address 0 with x30 the word after it; `stxr wzr, x2, [x1]`
/// after `ldxr x5, [x1]` stores x2 and writes its status nowhere (read back by `ldr x6, [x1]`).
#[test]
fn a_branch_through_or_a_status_into_the_zero_register_runs_as_the_guest_s() {
    let p = program("blr xzr", &[0xd63f_03e0]);
    for way in ALL_WAYS {
        let found = agreement(&p, &way);
        assert!(
            matches!(found, Agreement::Agrees(0, "Documented")),
            "{way:?}: {found:?}"
        );
        let ran = run(&p, &way);
        assert_eq!(ran.left, Left::Exit(0), "{way:?}");
        assert_eq!(
            ran.guest.last().map(|s| s.x[30]),
            Some(GUEST + 4),
            "{way:?}"
        );
    }
    let old: u64 = 0x1122_3344_5566_7788;
    let mut p = program(
        "ldxr, stxr wzr, ldr",
        &[0xc85f_7c25, 0xc81f_7c22, 0xf940_0026],
    )
    .with(2, 0xabcd);
    p.data = vec![(DATA, old.to_le_bytes().to_vec())];
    runs_to_its_end(&p, "LoadStore", &[(5, old), (6, 0xabcd)]);
}

/// The instructions the model lists but knows no behavior of are HINT, MSR (immediate), SYS and SYSL, which [`at_el0`]
/// takes; a chip of the CPU we present has a behavior for every other listed instruction or raises at once
/// ([`raises_undefined`]): each instruction one of its own words names (the listing's fixed bits) is one of them.
#[test]
fn the_model_knows_no_behavior_of_four_system_instructions() {
    let mut none: Vec<&str> = listing()
        .iter()
        .filter(|&&(.., i)| presented_behaviors(i).is_empty())
        .map(|&(.., i)| {
            i.to_every_level()
                .and_then(|i| i.to_record())
                .map_or("?", |r| r.mnemonic)
        })
        .collect();
    none.sort_unstable();
    assert_eq!(none, ["hint", "msr", "sys", "sysl"]);
}

/// A HINT OF A FEATURE WE DO NOT PRESENT runs as the hint a chip without the feature runs, never as the instruction:
/// `xpaclri`, which with FEAT_PAuth strips the authentication code from x30 (here bits 54 to 48 set), leaves x30 as it
/// is, alone and with a `nop` after it; and `prfm` of a register offset with Rt 11xxx (RPRFM, FEAT_RPRFM) is a prefetch
/// that changes nothing.
#[test]
fn a_hint_of_a_feature_we_do_not_present_does_nothing() {
    let x30 = 0x007f_0000_0040_1400;
    let alone = program("xpaclri", &[0xd503_20ff]).with(30, x30);
    for way in ALL_WAYS {
        let found = agreement(&alone, &way);
        assert!(
            matches!(found, Agreement::Agrees(0, "Unimplemented")),
            "{way:?}: {found:?}"
        );
    }
    runs_to_its_end(&alone, "Unimplemented", &[(30, x30)]);
    let followed = program("xpaclri, nop", &[0xd503_20ff, 0xd503_201f]).with(30, x30);
    runs_to_its_end(&followed, "Unimplemented", &[(30, x30)]);
    let rprfm = program("rprfm", &[0xf8a0_6838]);
    assert!(!raises_undefined(0xf8a0_6838));
    assert_eq!(guest_run(&chips().0, &rprfm).len(), 2);
    for way in ALL_WAYS {
        assert!(
            matches!(agreement(&rprfm, &way), Agreement::Agrees(0, _)),
            "{way:?}"
        );
    }
}

/// An instruction of a feature we present is judged against the behaviors of chips with it alone (each the model lists
/// but the last, a chip's without it): `crc32b`, `add v0.4s`, `fadd d0` documented, `ldadd` and `cas` loads and stores.
#[test]
fn an_offered_instruction_is_judged_as_chips_with_its_feature_run_it() {
    for (word, kind) in [
        (0x1ac2_4020u32, "Documented"),
        (0x4ea2_8420, "Documented"),
        (0x1e62_2820, "Documented"),
        (0xf822_0025, "LoadStore"),
        (0xc8a5_7c26, "LoadStore"),
    ] {
        let listed_count =
            Arm64::<User>::list_known_behaviors(listed(word).expect("listed")).count();
        let kinds: Vec<&str> = chips_for(word)
            .iter()
            .map(|chip| {
                let (.., behavior) = chip
                    .iter()
                    .find(|(mask, value, _)| word & mask == *value)
                    .expect("an entry");
                behavior.as_ref().map_or("none", kind_of_behavior)
            })
            .collect();
        assert_eq!(kinds, vec![kind; listed_count - 1], "{word:#010x}");
    }
}

/// A TRAP IS THE GUEST'S OWN EXCEPTION: [`trap_kind`] as documented; and a run whose trap tells the inside another
/// kind than the guest's raised is a difference: `brk #7` translated with its span saying an illegal instruction, and
/// `udf #1` with its span saying a breakpoint, while each as translated agrees. `mrs x0, daif`, which EL1 traps (SCTLR_EL1.UMA
/// clear) and Linux answers with SIGILL, agrees as an illegal instruction.
#[test]
fn a_trap_of_another_kind_than_the_guest_s_is_a_difference() {
    use wcontainers_processor_architecture_arm64::{AccessDirection, SystemAccess};
    let trapped = Exception::SystemAccessTrapped(SystemAccess {
        op0: 3,
        op1: 3,
        crn: 4,
        crm: 2,
        op2: 1,
        rt: 0,
        direction: AccessDirection::Read,
    });
    assert_eq!(
        trap_kind(&Some(Some(Exception::UndefinedInstruction))),
        Some(Stopping::Illegal)
    );
    assert_eq!(trap_kind(&Some(Some(trapped))), Some(Stopping::Illegal));
    assert_eq!(
        trap_kind(&Some(Some(Exception::Breakpoint { comment: 7 }))),
        Some(Stopping::Breakpoint(7))
    );
    assert_eq!(trap_kind(&Some(None)), None);
    assert_eq!(trap_kind(&None), None);
    // The run that must fail prints its panic.
    for (name, word, kind, told) in [
        (
            "brk #7",
            0xd420_00e0u32,
            Stopping::Breakpoint(7),
            Stopping::Illegal,
        ),
        (
            "udf #1",
            0x0000_0001,
            Stopping::Illegal,
            Stopping::Breakpoint(0),
        ),
    ] {
        let p = program(name, &[word]);
        for way in ALL_WAYS {
            let translated = translation(&p, &way);
            let ran = run_against(&p, &way, &translated, &chips().0);
            assert_eq!(ran.left, Left::Call(TRAP), "{name} {way:?}");
            let mut told_otherwise = translated.clone();
            for span in &mut told_otherwise.spans {
                if span.stopping == kind {
                    span.stopping = told;
                }
            }
            let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                run_against(&p, &way, &told_otherwise, &chips().0)
            }));
            let message = ran.err().map(message_of);
            assert!(
                message
                    .as_ref()
                    .is_some_and(|m| m.contains("assertion `left == right` failed")),
                "{name} {way:?}: {message:?}"
            );
        }
    }
    let daif = program("mrs x0, daif", &[0xd53b_4220]);
    for way in ALL_WAYS {
        let found = agreement(&daif, &way);
        assert!(
            matches!(found, Agreement::Agrees(0, "other")),
            "{way:?}: {found:?}"
        );
    }
}

/// [`presented`] as the list's feature column is documented (listing.rs `InstructionRecord::feature`: `&` all of, `|`
/// any of), with the features of the CPU we present, which are the translator's; and the number of the model's listed
/// instructions a chip of it has (counted from `a64-instructions.tsv`'s feature column: 369 `base` and 846 of FP,
/// AdvSIMD, CRC32 or LSE alone).
#[test]
fn the_presented_features_are_the_cpu_we_present_s() {
    assert_eq!(PRESENTED, wcontainers_arm64::forms::OFFERED_FEATURES);
    for (feature, has) in [
        ("base", true),
        ("FEAT_FP", true),
        ("FEAT_AdvSIMD", true),
        ("FEAT_CRC32", true),
        ("FEAT_LSE", true),
        ("FEAT_SVE", false),
        ("FEAT_MOPS", false),
        ("FEAT_SVE | FEAT_SME", false),
        ("FEAT_AdvSIMD & FEAT_FP16", false),
        ("FEAT_FP16 & FEAT_AdvSIMD", false),
        ("FEAT_SVE | FEAT_LSE", true),
        ("FEAT_LSE | FEAT_SVE", true),
        ("FEAT_FP & FEAT_AdvSIMD", true),
        ("(FEAT_SVE | FEAT_SME) & FEAT_BF16", false),
        ("(FEAT_SVE | FEAT_FP) & FEAT_CRC32", true),
        ("(FEAT_SVE | FEAT_FP) & FEAT_BF16", false),
        ("(FEAT_SVE2 & FEAT_FP8DOT4) | FEAT_SSVE_FP8DOT4", false),
        ("(FEAT_SVE2 & FEAT_FP8DOT4) | FEAT_LSE", true),
        ("FEAT_LSE & (FEAT_SVE | FEAT_SME)", false),
        ("FEAT_LSE & (FEAT_SVE | FEAT_AdvSIMD)", true),
    ] {
        assert_eq!(presented(feature), has, "{feature}");
    }
    let has = Arm64::<User>::list_instructions()
        .filter(|i| {
            i.to_every_level()
                .and_then(|i| i.to_record())
                .is_some_and(|record| presented(record.feature))
        })
        .count();
    assert_eq!(has, 1215);
    // A chip of the CPU we present has no behavior of a chip without an offered instruction's feature.
    let crc32b = Arm64::<User>::list_instructions()
        .find(|i| i.to_fixed_bits().value == 0x1ac0_4000)
        .expect("crc32b is listed");
    let kinds: Vec<_> = presented_behaviors(crc32b)
        .iter()
        .map(kind_of_behavior)
        .collect();
    assert_eq!(kinds, ["Documented"]);
    // Arm's forms: crc32b; pmull of bytes, and of doublewords (FEAT_PMULL); scvtf of words with a fixed point, and of
    // halves (FEAT_FP16); ldadd; `udf #0`, a form that is always undefined; a word of no form (op0 0001, unallocated).
    let (forms, _) = arm_forms();
    for (name, check) in DECODE_CHECKS {
        let form = forms
            .iter()
            .find(|f| f.name == name)
            .expect("a form of Arm's");
        // Every field a check names is the form's: the check reads.
        let word = form.value;
        Holds {
            fields: &form.fields,
            word,
        }
        .of(check);
    }
    // `msr ssbs, x29`, `mrs x0, dit`, `mrs x0, rndr`, `mrs x0, cntvctss_el0` need features we do not present; `mrs x0,
    // nzcv`, `mrs x0, tpidr_el0` do not.
    for (word, has) in [
        (0xd51b_42dd, false),
        (0xd53b_42a0, false),
        (0xd53b_2400, false),
        (0xd53b_e0c0, false),
        (0xd53b_4200, true),
        (0xd53b_d040, true),
    ] {
        assert_eq!(arm_presented(word), has, "{word:#010x}");
    }
    // Each register a feature we do not present brings, read and written: DIT, SSBS, TCO, RNDR, RNDRRS, CNTPCTSS_EL0,
    // CNTVCTSS_EL0, SVCR, TPIDR2_EL0.
    for word in [
        0xd53b_42a0u32,
        0xd51b_42a0,
        0xd53b_42c0,
        0xd51b_42c0,
        0xd53b_42e0,
        0xd51b_42e0,
        0xd53b_2400,
        0xd51b_2400,
        0xd53b_2420,
        0xd51b_2420,
        0xd53b_e0a0,
        0xd51b_e0a0,
        0xd53b_e0c0,
        0xd51b_e0c0,
        0xd53b_4240,
        0xd51b_4240,
        0xd53b_d0a0,
        0xd51b_d0a0,
    ] {
        assert!(!arm_presented(word), "{word:#010x}");
    }
    // Each fixed-point conversion, vector and scalar: of halves (immh 0010) not presented, of words (immh 0100) presented.
    for form in [
        0x0f00_e400u32,
        0x2f00_e400,
        0x0f00_fc00,
        0x2f00_fc00,
        0x5f00_e400,
        0x7f00_e400,
        0x5f00_fc00,
        0x7f00_fc00,
    ] {
        assert!(!arm_presented(form | 0b0010 << 19), "{form:#010x}");
        assert!(!arm_presented(form | 0b0011 << 19), "{form:#010x}");
        assert!(arm_presented(form | 0b0100 << 19), "{form:#010x}");
    }
    // The kinds behaviors are counted by: `aese`'s two (a chip with AES, one without), `ldadd`'s (each chip's with LSE,
    // then one's without), `brk`'s.
    let kinds = |word: u32| -> Vec<&str> {
        Arm64::<User>::list_known_behaviors(listed(word).expect("listed"))
            .map(|b| kind_of_behavior(&b))
            .collect()
    };
    assert_eq!(kinds(0x4e28_4ba1), ["Documented", "Unimplemented"]);
    let ldadd = kinds(0xf822_0025);
    assert_eq!(ldadd.last(), Some(&"Unimplemented"));
    assert!(ldadd[..ldadd.len() - 1].iter().all(|k| *k == "LoadStore"));
    assert_eq!(kinds(0xd420_0000), ["other"]);
    for (word, has) in [
        (0x1ac2_4020, true),
        (0x0e2b_e0e3, true),
        (0x0eeb_e0e3, false),
        (0x4f3a_e7aa, true),
        (0x0f1a_e7aa, false),
        (0xf822_0025, true),
        (0x0000_0000, true),
        (0x0200_0000, false),
        // `prfm` of a register offset: Rt 0 a prefetch, Rt 11000 RPRFM (Arm: `!(RtIN{'11xxx'})`).
        (0xf8a0_6820, true),
        (0xf8a0_6838, false),
        // `msr` of a PSTATE field: op1 000 with op2 001 or 010 are XAFLAG and AXFLAG (FEAT_FlagM2), 011 is UAO.
        (0xd500_403f, false),
        (0xd500_405f, false),
        (0xd500_407f, true),
    ] {
        assert_eq!(arm_presented(word), has, "{word:#010x}");
    }
}

/// Runs `p` in every way against the guest chips it is judged by ([`guests_of`]): the piece agrees with the guest's
/// run under a behavior of the kind `kind`, leaves at the exit of the word after its last, and the guest's state there
/// holds each register's value of `values`, stated from the instructions' documentation.
fn runs_to_its_end(p: &Program, kind: &str, values: &[(usize, u64)]) {
    let end = p.at + 4 * p.code.len() as u64;
    let guests = guests_of(p);
    for way in ALL_WAYS {
        let k = match agreement(p, &way) {
            Agreement::Agrees(k, found) => {
                assert_eq!(found, kind, "{} {way:?}", p.name);
                k
            }
            Agreement::Differs(message) => panic!("{} {way:?}: {message}", p.name),
        };
        let ran = run_against(p, &way, &translation(p, &way), &guests[k]);
        assert_eq!(ran.left, Left::Exit(end), "{} {way:?}", p.name);
        let last = ran.guest.last().expect("a state");
        assert_eq!(last.pc, end, "{} {way:?}", p.name);
        for &(r, value) in values {
            assert_eq!(last.x[r], value, "{} {way:?}: x{r}", p.name);
        }
    }
}

/// AN INSTRUCTION OF AN OFFERED FEATURE RUNS, with its documented effect, in every way (never refused as one the CPU
/// lacks): CRC32 (FEAT_CRC32), the CRC-32 and CRC-32C check values of "123456789" (0xcbf43926, 0xe3069283; the
/// instructions neither invert before nor after, so the state is their inverse from all ones) and of "a" (0xe8b7be43);
/// LSE (FEAT_LSE) `ldadd`, `swp` and `cas` on a doubleword the program sets; Advanced SIMD (FEAT_AdvSIMD) `dup`,
/// `add` and `umov`; floating point (FEAT_FP) `fmov` immediates, `fadd` and `fcvtzs`.
#[test]
fn an_instruction_of_an_offered_feature_runs_with_its_documented_effect() {
    let old: u64 = 0x1122_3344_5566_7788;
    let with_data = |name, code: &[u32]| {
        let mut p = program(name, code);
        p.data = vec![(DATA, old.to_le_bytes().to_vec())];
        p
    };
    // crc32b w0, w1, w2: "a" from all ones.
    let p = program("crc32b", &[0x1ac2_4020])
        .with(1, 0xffff_ffff)
        .with(2, 0x61);
    runs_to_its_end(&p, "Documented", &[(0, !0xe8b7_be43u32 as u64)]);
    // crc32x w0, w1, x2; crc32b w0, w0, w3: "12345678" then "9".
    let p = program("crc32x, crc32b", &[0x9ac2_4c20, 0x1ac3_4000])
        .with(1, 0xffff_ffff)
        .with(2, u64::from_le_bytes(*b"12345678"))
        .with(3, 0x39);
    runs_to_its_end(&p, "Documented", &[(0, !0xcbf4_3926u32 as u64)]);
    // crc32cx w0, w1, x2; crc32cb w0, w0, w3.
    let p = program("crc32cx, crc32cb", &[0x9ac2_5c20, 0x1ac3_5000])
        .with(1, 0xffff_ffff)
        .with(2, u64::from_le_bytes(*b"12345678"))
        .with(3, 0x39);
    runs_to_its_end(&p, "Documented", &[(0, !0xe306_9283u32 as u64)]);
    // ldadd x2, x5, [x1]: x5 the old doubleword; alone, and with ldr x6, [x1] after it, the sum stored.
    let p = with_data("ldadd", &[0xf822_0025]).with(2, 0x1111);
    runs_to_its_end(&p, "LoadStore", &[(5, old)]);
    let p = with_data("ldadd, ldr", &[0xf822_0025, 0xf940_0026]).with(2, 0x1111);
    runs_to_its_end(&p, "LoadStore", &[(5, old), (6, old + 0x1111)]);
    // swp x2, x5, [x1]; ldr x6, [x1].
    let p = with_data("swp, ldr", &[0xf822_8025, 0xf940_0026]).with(2, 0xabcd);
    runs_to_its_end(&p, "LoadStore", &[(5, old), (6, 0xabcd)]);
    // cas x5, x6, [x1] with x5 the doubleword: x6 stored; ldr x7, [x1].
    let p = with_data("cas, ldr", &[0xc8a5_7c26, 0xf940_0027])
        .with(5, old)
        .with(6, 0xabcd);
    runs_to_its_end(&p, "LoadStore", &[(5, old), (7, 0xabcd)]);
    // dup v1.4s, w1; dup v2.4s, w2; add v0.4s, v1.4s, v2.4s; umov w5, v0.s[3].
    let p = program(
        "dup, dup, add, umov",
        &[0x4e04_0c21, 0x4e04_0c42, 0x4ea2_8420, 0x0e1c_3c05],
    )
    .with(1, 0x1000_0001)
    .with(2, 0x2000_0002);
    runs_to_its_end(&p, "Documented", &[(5, 0x3000_0003)]);
    // fmov d1, #2.5; fmov d2, #0.5; fadd d0, d1, d2; fcvtzs x5, d0.
    let p = program(
        "fmov, fmov, fadd, fcvtzs",
        &[0x1e60_9001, 0x1e6c_1002, 0x1e62_2820, 0x9e78_0005],
    );
    runs_to_its_end(&p, "Documented", &[(5, 3)]);
}

/// The differences no kind of [`explained`] accounts for, as `way: program: kind`.
fn unexplained(sweeps: &[Sweep]) -> Vec<String> {
    let mut found = Vec::new();
    for (way, s) in ALL_WAYS.iter().zip(sweeps) {
        for key in s.differs.keys() {
            let kind = key.rsplit(": ").next().unwrap_or(key);
            if !explained(kind, way) {
                found.push(format!("{way:?}: {key}"));
            }
        }
    }
    found
}

/// The test programs' text sections (crates/translator-test/programs, built for aarch64 Linux, named in `ELVES`).
fn text_of(path: &str) -> Vec<(u64, Vec<u8>)> {
    use object::{Object, ObjectSection, SectionKind};
    let data = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let file = object::File::parse(&*data).unwrap_or_else(|e| panic!("{path}: {e}"));
    file.sections()
        .filter(|s| s.kind() == SectionKind::Text)
        .filter_map(|s| Some((s.address(), s.data().ok()?.to_vec())))
        .collect()
}

/// THE TRANSLATIONS AGREE, OVER THE TEST PROGRAMS: from every `STEP`th word (default 8) of each program's text, the
/// next 256 words as a program at their own address, translated in each way and run with every stop resolved
/// ([`run`]). Run when asked: `ELVES="..." cargo test --release --test stops_resume -- --ignored`.
#[test]
#[ignore = "a measurement: needs the test programs built, named in ELVES"]
fn every_piece_of_the_test_programs_runs_as_the_guest_s_words_in_every_way() {
    let elves: Vec<String> = std::env::var("ELVES")
        .expect("ELVES names the built test programs")
        .split_whitespace()
        .map(String::from)
        .collect();
    let step: usize = std::env::var("STEP")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8);
    let mut programs = Vec::new();
    for path in &elves {
        let name: &'static str = Box::leak(
            path.rsplit('/')
                .next()
                .unwrap_or(path)
                .to_string()
                .into_boxed_str(),
        );
        for (address, text) in text_of(path) {
            let words: Vec<u32> = text
                .as_chunks::<4>()
                .0
                .iter()
                .map(|w| u32::from_le_bytes(*w))
                .collect();
            for at in (0..words.len()).step_by(step) {
                let mut p = program(name, &words[at..words.len().min(at + 256)]);
                p.at = address + 4 * at as u64;
                programs.push(p);
            }
        }
    }
    let sweeps = sweep("programs", &programs, threads());
    // Known, open (a finding for the translator): in the window, the rule c probe after `sub sp, sp, #8` reads
    // through the stack pointer, which SA0 checks, so a callee that leaves the stack pointer misaligned faults at its
    // step, where the guest's own run faults only at the caller's next access through it.
    let window = format!("{WINDOW_WAY:?}");
    let known = format!(
        "{window}: arm64-callee_misaligns_sp.elf: a rule c probe raises a stack pointer alignment fault"
    );
    assert_eq!(unexplained(&sweeps), [known], "{} programs", elves.len());
}
