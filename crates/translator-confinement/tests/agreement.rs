//! The checker's decoder against the translator's, over words drawn from every A64 form: every access the translator's
//! decoder finds is one access to the checker, at the same base, offset and size, and every general register an
//! instruction's meaning writes is one the checker lets it write. Two decoders written apart, each the other's check.

use wcontainers_arm64::way::{self, Kept};
use wcontainers_arm64::{
    Address, Arm64, Host, Reg as TheirReg, decode as theirs, forms, mirror, thread_state,
};
use wcontainers_guest_cpu::effects;
use wcontainers_translator_confinement::{
    Access, BASE, Base, Extend, FLOOR_ENTRY_BYTES, FLOOR_PAGE, FRAME, FRAME_BYTES, Moved, Offset,
    PROCESS_SLOTS, Reg, SLOT_BYTES, SLOT_SHIFT, Source, Step, WINDOW_BITS, decode,
};

/// The hardware's own answer to what the meanings leave open.
const HARDWARE: Host = Host {
    fused_multiply_add: true,
    arm_nans: true,
};

const WORDS_PER_FORM: usize = 24;

fn source(r: TheirReg) -> Source {
    match r {
        TheirReg::X(n) => Source::Reg(Reg::X(n)),
        TheirReg::Sp => Source::Reg(Reg::Sp),
        TheirReg::Zero => Source::Zero,
    }
}

/// The access the translator's decoder finds, as the checker writes one, its loads and size aside.
fn expected(address: Address) -> (Base, Offset, Option<Moved>) {
    match address {
        Address::Offset { base, offset } => (
            Base::Reg(source(base)),
            Offset::Constant(offset, offset),
            None,
        ),
        Address::PreIndex { base, offset } => (
            Base::Reg(source(base)),
            Offset::Constant(offset, offset),
            Some(Moved::By(offset)),
        ),
        Address::PostIndex { base, offset } => (
            Base::Reg(source(base)),
            Offset::Constant(0, 0),
            Some(Moved::By(offset)),
        ),
        Address::Indexed {
            base,
            index,
            extend,
            shift,
        } => (
            Base::Reg(source(base)),
            Offset::Index {
                rm: source(index),
                extend: if extend.signed {
                    Extend::Signed(extend.from_bits.into())
                } else {
                    Extend::Unsigned(extend.from_bits.into())
                },
                shift: shift.into(),
            },
            None,
        ),
        Address::Literal { offset } => (Base::Here, Offset::Constant(offset, offset), None),
    }
}

/// The general registers (31 the stack pointer) a step may write, as bits.
fn written(step: &Step) -> Option<u32> {
    let bit = |r: &Reg| match r {
        Reg::X(n) => 1u32 << n,
        Reg::Sp => 1 << 31,
    };
    match step {
        Step::Plain(writes) => Some(writes.iter().fold(0, |b, (r, _)| b | bit(r))),
        Step::Access(Access {
            loads, moved, base, ..
        }) => {
            let mut bits = loads.iter().fold(0, |b, (r, _)| b | bit(r));
            if let (Some(_), Base::Reg(Source::Reg(r))) = (moved, base) {
                bits |= bit(r);
            }
            Some(bits)
        }
        Step::Branch { link, .. } | Step::Jump { link, .. } => {
            Some(if *link { 1 << 30 } else { 0 })
        }
        // The checker refuses these, or the run ends at them.
        Step::Leaves | Step::SystemCall | Step::ForbiddenRegister | Step::Unknown => None,
    }
}

/// [`written`] by Arm's encodings: `add x1, x2, #1` (0x91000441) writes x1; `add sp, sp, #16` (0x910043ff) the stack
/// pointer; `bl .+8` (0x94000002) and `blr x5` (0xd63f00a0) x30; `b .+8` (0x14000002) and `str x1, [x2]` (0xf9000041)
/// nothing; `ldp x1, x2, [x3]` (0xa9400861) x1 and x2; `ldr x3, [x4], #8` (0xf8408483) x3 and the base x4 it moves;
/// `svc #0` (0xd4000001) is none the checker lets run.
#[test]
fn written_is_the_registers_each_word_writes() {
    for (word, bits) in [
        (0x9100_0441, Some(1 << 1)),
        (0x9100_43ff, Some(1 << 31)),
        (0x9400_0002, Some(1 << 30)),
        (0xd63f_00a0, Some(1 << 30)),
        (0x1400_0002, Some(0)),
        (0xf900_0041, Some(0)),
        (0xa940_0861, Some(1 << 1 | 1 << 2)),
        (0xf840_8483, Some(1 << 3 | 1 << 4)),
        (0xd400_0001, None),
    ] {
        assert_eq!(written(&decode(word)), bits, "{word:#010x}");
    }
}

fn words() -> Vec<u32> {
    let mut rng = fastrand::Rng::with_seed(0x5eed_c0f1);
    forms::all()
        .iter()
        .flat_map(|form| {
            (0..WORDS_PER_FORM)
                .map(|_| form.word(rng.u32(..)))
                .collect::<Vec<_>>()
        })
        .collect()
}

#[test]
fn every_access_the_translator_finds_is_the_checker_s() {
    let mut differences = Vec::new();
    for word in words() {
        let Some(m) = theirs(word).memory_access() else {
            continue;
        };
        let (base, offset, moved) = expected(m.address);
        match decode(word) {
            Step::Access(a)
                if a.base == base
                    && a.offset == offset
                    && a.bytes == u64::from(m.bytes)
                    && a.write == m.write
                    && (moved.is_none() || a.moved == moved) => {}
            other => differences.push(format!("{word:#010x}: translator {m:?}, checker {other:?}")),
        }
    }
    assert!(
        differences.is_empty(),
        "{} differ: {:#?}",
        differences.len(),
        &differences[..differences.len().min(20)]
    );
}

#[test]
fn every_register_a_meaning_writes_the_checker_lets_it_write() {
    let mut differences = Vec::new();
    for word in words() {
        let step = decode(word);
        let Some(mine) = written(&step) else {
            continue;
        };
        let defs = effects::<Arm64>(&theirs(word), HARDWARE, ()).defs.0;
        let general = (0..32).fold(0u32, |b, n| b | (((defs >> n) & 1) as u32) << n);
        if general & !mine != 0 {
            differences.push(format!(
                "{word:#010x}: meaning writes {general:#x}, checker {mine:#x} ({step:?})"
            ));
        }
    }
    assert!(
        differences.is_empty(),
        "{} differ: {:#?}",
        differences.len(),
        &differences[..differences.len().min(20)]
    );
}

#[test]
fn the_checker_s_constants_are_the_translator_s_and_the_executor_s() {
    assert_eq!(PROCESS_SLOTS, way::PROCESS_SLOTS);
    assert_eq!(SLOT_BYTES, 1 << way::SLOT_BITS);
    assert_eq!(WINDOW_BITS, way::WINDOW_BITS);
    assert_eq!(SLOT_SHIFT, mirror::SLOT_SHIFT);
    assert_eq!(FLOOR_PAGE, way::IN_PROCESS_ENTRIES & !0xfff);
    assert_eq!(FLOOR_ENTRY_BYTES, way::PROCESS_ENTRY_BYTES);
    assert_eq!(FRAME, thread_state::PAGE);
    assert_eq!(BASE, Kept::USUAL.base);
    // The frame's own words: 32 of them (linux-process RUN_FRAME_WORDS), the page and the words after it inside.
    assert_eq!(FRAME_BYTES, 32 * 8);
    assert!((way::IN_PROCESS_WITHHELD_AT + 8 * way::AFTER_PAGE_WORDS) as u64 <= FRAME_BYTES);
}
