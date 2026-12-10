//! The descriptions of `statement/process_compose.rs`: what the translator emits in the host-process way
//! (`Way::Process`) is described by its blocks.
//!
//! - [`describe`] finds, word by word from a piece's first, the blocks `process_compose.rs`'s `process_described` asks
//!   for, with the same shapes (its `process_shape_ok`); where it finds none the piece is not covered.
//! - Each pin of that file is, byte for byte, what the translator emits for the guest code this file names, with the
//!   description `describe` finds; `compute` checks there that the description is one `process_described` accepts, and
//!   `process_described_is_confined` proves every such piece confined as the process way can be.
//! - Over every form of the instruction list, the pieces are counted described or not, at look-ahead none and full.

use std::collections::{BTreeMap, BTreeSet};

use wcontainers_arm64::{Arm64, Way, forms};
use wcontainers_translator::{LookAhead, NativeRequest, translate_instructions};
use wcontainers_translator_confinement::{Made, Reg, Step, decode};

const PROCESS_COMPOSE: &str = include_str!("../statement/process_compose.rs");
const PROCESS_LOOKS: &str = include_str!("../statement/process_looks.rs");
const GUEST: u64 = 0x40_1000;
/// process.rs `PROCESS_ENTRIES` less one entry, and the process way's slot table and its bytes.
const ENTRIES_PAGE: u64 = 1 << 45;
const SLOTS: u64 = 1 << 46;
const SLOT_TABLE_BYTES: u64 = 1 << 46;

fn translated(code: &[u32], look_ahead: LookAhead) -> Option<Vec<u32>> {
    let request = NativeRequest {
        look_ahead,
        exact_replay: true,
        stop: false,
        step: false,
    };
    let bytes: Vec<u8> = code.iter().flat_map(|w| w.to_le_bytes()).collect();
    let out = translate_instructions::<Arm64>(&bytes, GUEST, &request, &Way::Process, &())?;
    Some(
        out.bytes()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|w| u32::from_le_bytes(*w))
            .collect(),
    )
}

/// process_compose.rs `ProcessDesc`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Desc {
    Straight { j: i64 },
    Either { j: i64, by: i64 },
    Branch { j: i64, by: i64 },
    Stop { j: i64 },
    Exit { j: i64, slot: u64 },
    Call { j: i64, e: i64 },
    Resume { j: i64, e: i64 },
    Jump { j: i64, n: i64, link: bool },
    Switch { j: i64, t: i64, k: i64 },
}

impl Desc {
    fn entry(&self) -> i64 {
        match *self {
            Desc::Straight { j }
            | Desc::Either { j, .. }
            | Desc::Branch { j, .. }
            | Desc::Stop { j }
            | Desc::Exit { j, .. }
            | Desc::Call { j, .. }
            | Desc::Resume { j, .. }
            | Desc::Jump { j, .. }
            | Desc::Switch { j, .. } => j,
        }
    }

    /// The Verus expression.
    fn verus(&self) -> String {
        match *self {
            Desc::Straight { j } => format!("ProcessDesc::Straight {{ j: {j} }}"),
            Desc::Either { j, by } => format!("ProcessDesc::Either {{ j: {j}, by: {by} }}"),
            Desc::Branch { j, by } => format!("ProcessDesc::Branch {{ j: {j}, by: {by} }}"),
            Desc::Stop { j } => format!("ProcessDesc::Stop {{ j: {j} }}"),
            Desc::Exit { j, slot } => format!("ProcessDesc::Exit {{ j: {j}, slot: {slot:#x} }}"),
            Desc::Call { j, e } => format!("ProcessDesc::Call {{ j: {j}, e: {e} }}"),
            Desc::Resume { j, e } => format!("ProcessDesc::Resume {{ j: {j}, e: {e} }}"),
            Desc::Jump { j, n, link } => {
                format!("ProcessDesc::Jump {{ j: {j}, n: {n}, link: {link} }}")
            }
            Desc::Switch { j, t, k } => {
                format!("ProcessDesc::Switch {{ j: {j}, t: {t}, k: {k} }}")
            }
        }
    }
}

/// copy.rs `exit_words`: `movz x23, #h0`, `movk x23, #h1, lsl #16`, `movk x23, #h2, lsl #32`, `br x23`.
fn exit_words(slot: u64) -> [u32; 4] {
    let half = |k: u32| (((slot >> (16 * k)) & 0xffff) as u32) << 5;
    [
        0xd280_0000 + half(0) + 23,
        0xf280_0000 + (1 << 21) + half(1) + 23,
        0xf280_0000 + (2 << 21) + half(2) + 23,
        BR_X23,
    ]
}

/// branch.rs `floor_call`: `str x30, [x28, #88]`, `movz/movk/movk x30, entry`, `blr x30`.
fn floor_call(entry: u64) -> [u32; 5] {
    let half = |k: u32| (((entry >> (16 * k)) & 0xffff) as u32) << 5;
    [
        0xf900_2f9e,
        0xd280_001e + half(0),
        0xf280_001e + (1 << 21) + half(1),
        0xf280_001e + (2 << 21) + half(2),
        0xd63f_03c0,
    ]
}

/// branch.rs `resumes`: FloatBefore, FloatAfter and LastTarget, as the floor's entries number them.
fn resumes(e: i64) -> bool {
    e == 3 || e == 4 || e == 8
}

/// process_compose.rs `process_entry`: entry `e` of the floor in a host process.
fn process_entry(e: i64) -> u64 {
    ENTRIES_PAGE + 16 * e as u64
}

/// process_compose.rs `ubfiz44`: `ubfiz x23, xN, #2, #44` (31: the zero register).
fn ubfiz44(n: i64) -> u32 {
    0xd37e_ac17 + ((n as u32) << 5)
}

/// compose.rs `BFXIL_X23`, `EOR_X23_TABLE`, `ADR_X23_12`, `add_x23_index`; copy.rs `BR_X23`.
const BFXIL_X23: u32 = 0xb342_0ef7;
const EOR_X23_TABLE: u32 = 0xd252_02f7;
const BR_X23: u32 = 0xd61f_02e0;
/// branch.rs `floor_call`'s last word, `blr x30`.
const BLR_X30: u32 = 0xd63f_03c0;
const ADR_X23_12: u32 = 0x1000_0077;

fn add_x23_index(t: i64) -> u32 {
    0x8b20_6af7 + ((t as u32) << 16)
}

/// The frame's register, x28 (statement.rs `frame_register`).
const FRAME: u8 = 28;

/// The word goes on to the next word or ends the run, and keeps x28 and xT (process_compose.rs `goes_on`; xT is x28
/// itself where only the frame must be kept): a word decode.rs gives as writing registers or as an access, none of
/// them x28 or xT (an access writing back x28 too).
fn goes_on(step: &Step, t: u8) -> bool {
    let kept = |writes: &[(Reg, Made)]| {
        writes
            .iter()
            .all(|(r, _)| *r != Reg::X(FRAME) && *r != Reg::X(t))
    };
    match step {
        Step::Plain(writes) => kept(writes),
        Step::Access(access) => {
            let back = matches!(
                access.base,
                wcontainers_translator_confinement::Base::Reg(
                    wcontainers_translator_confinement::Source::Reg(Reg::X(b))
                ) if access.moved.is_some() && (b == FRAME || b == t)
            );
            kept(&access.loads) && !back
        }
        _ => false,
    }
}

/// A word of a jump's call, between its `eor` and its `br x23`: a word decode.rs gives as writing x30 and no other
/// register and accessing nothing (compose.rs `table_tail_means`: `keeps_but` x30, which this asks a little more of).
fn writes_x30_alone(step: &Step) -> bool {
    matches!(step, Step::Plain(w) if matches!(w.as_slice(), [(Reg::X(30), _)]))
}

/// Finds the description of `words` (process_compose.rs `process_described`): the blocks entered from the first word,
/// each place a block goes on to described in turn. `Err` names the first word no block kind describes.
fn describe(words: &[u32]) -> Result<Vec<Desc>, String> {
    let mut descs: Vec<Desc> = Vec::new();
    let mut todo: Vec<i64> = vec![0];
    let mut seen = BTreeSet::new();
    while let Some(j) = todo.pop() {
        if !seen.insert(j) {
            continue;
        }
        let (d, goes) = block(words, j)?;
        descs.push(d);
        todo.extend(goes);
    }
    // process_compose.rs asks the first block to be entered at the first word.
    descs.sort_by_key(Desc::entry);
    Ok(descs)
}

/// The block [`describe`] finds at word `j` (process_compose.rs `process_shape_ok`, the shape of each kind), with the
/// places it goes on to. Every word a block's shape names must be inside the piece: a block cut short at the piece's
/// end is not that block. `Err` names word `j` when no block kind describes it.
fn block(words: &[u32], j: i64) -> Result<(Desc, Vec<i64>), String> {
    let len = words.len() as i64;
    let at = |i: i64| -> Option<u32> { (0..len).contains(&i).then(|| words[i as usize]) };
    let Some(word) = at(j) else {
        return Err(format!("word {j} outside the piece"));
    };
    // Each kind's last word is read first, through `at`, which reads nothing past the piece; the words before it are
    // then inside the piece and read whole.
    let run = |from: i64, n: i64| &words[from as usize..(from + n) as usize];
    // The value three moves build from words `i` to `i + 2`, each giving 16 bits.
    let built = |i: i64| -> u64 {
        run(i, 3)
            .iter()
            .enumerate()
            .map(|(k, w)| u64::from((w >> 5) & 0xffff) << (16 * k))
            .sum()
    };
    // The exit: `br x23`, the slot its three moves build, in the slot table, and the moves that build it.
    if at(j + 3) == Some(BR_X23) {
        let slot = built(j);
        if (SLOTS..SLOTS + SLOT_TABLE_BYTES).contains(&slot) && run(j, 3) == &exit_words(slot)[..3]
        {
            return Ok((Desc::Exit { j, slot }, vec![]));
        }
    }
    // The floor call: `blr x30`, the entry its moves build (from the second word), and its first four words, which
    // name that entry exactly. The floor goes on at the word after it from FloatBefore, FloatAfter and LastTarget
    // alone (branch.rs `resumes`), so that word must be inside the piece.
    if at(j + 4) == Some(BLR_X30) {
        let e = (built(j + 1).wrapping_sub(ENTRIES_PAGE) / 16) as i64;
        if (1..=256).contains(&e) && run(j, 4) == &floor_call(process_entry(e))[..4] {
            if !resumes(e) {
                return Ok((Desc::Call { j, e }, vec![]));
            }
            if j + 5 < len {
                return Ok((Desc::Resume { j, e }, vec![j + 5]));
            }
        }
    }
    // The jump: `br x23` after its three words, or with a `blr` after three words writing x30 alone; its three words
    // the slot of xN's guest address (x31: the zero register's).
    let link =
        at(j + 6) == Some(BR_X23) && run(j + 3, 3).iter().all(|&w| writes_x30_alone(&decode(w)));
    if at(j + 3) == Some(BR_X23) || link {
        let n = i64::from((word >> 5) & 31);
        if run(j, 3) == [ubfiz44(n), BFXIL_X23, EOR_X23_TABLE] {
            return Ok((Desc::Jump { j, n, link }, vec![]));
        }
    }
    let step = decode(word);
    // A switch on a byte loaded into xT: words keeping xT and x28, then `adr x23, #12`, `add x23, x23, xT, uxtx
    // #2`, `br x23` and the table's 256 words, all inside the piece.
    if let Step::Access(access) = &step
        && let [(Reg::X(t), Made::Range(0, 255))] = access.loads.as_slice()
        && *t != 23
        // A byte loaded into x28 is refused here, as a load of x28.
        && goes_on(&step, FRAME)
    {
        let t = *t;
        let k = words
            .iter()
            .skip(j as usize + 1)
            .take_while(|&&w| w != ADR_X23_12 && goes_on(&decode(w), t))
            .count() as i64;
        let p = j + k + 1;
        if p + 3 + 256 <= len && run(p, 3) == [ADR_X23_12, add_x23_index(i64::from(t)), BR_X23] {
            let table: Vec<i64> = (0..256).map(|v| p + 3 + v).collect();
            return Ok((
                Desc::Switch {
                    j,
                    t: i64::from(t),
                    k,
                },
                table,
            ));
        }
    }
    match step {
        ref s if goes_on(s, FRAME) => Ok((Desc::Straight { j }, vec![j + 1])),
        Step::Branch {
            by,
            conditional: false,
            link: false,
        } => Ok((Desc::Branch { j, by }, vec![j + by / 4])),
        Step::Branch {
            by, link: false, ..
        } => Ok((Desc::Either { j, by }, vec![j + 1, j + by / 4])),
        Step::Leaves => Ok((Desc::Stop { j }, vec![])),
        other => Err(format!("word {j} {word:#010x}: {other:?}")),
    }
}

/// A pin line of process_compose.rs.
fn pin(name: &str, words: &[u32], descs: &[Desc]) -> String {
    let words: Vec<String> = words.iter().map(|w| format!("{w:#010x}u32")).collect();
    let descs: Vec<String> = descs.iter().map(Desc::verus).collect();
    format!(
        "proof fn pin_{name}() {{ assert(process_described(seq![{}], seq![{}])) by (compute); }}",
        words.join(", "),
        descs.join(", ")
    )
}

/// The guest code of each pin, one for each block kind: an add and a load copied (Straight) with their exit; a `b`
/// (Branch); a counted loop at full look-ahead (Either, and the look); `svc #0` (Call); `br x5`, `blr x5`, `ret` (Resume, LastTarget's) and
/// `br x18` and `ret xzr` (Jump, the last target's compare, the withheld source, the zero register); `st1 {v19.16b-v21.16b}, [sp]`
/// at full look-ahead, whose stack pointer's alignment test raises a signal (Stop); and a jump through a table of a
/// loaded byte (Switch: `adr x1, .+16; ldrb w2, [x0]; add x1, x1, x2, lsl #2; br x1`).
fn pinned() -> Vec<(&'static str, Vec<u32>, LookAhead)> {
    vec![
        ("add", vec![0x9100_0420], LookAhead::None),
        ("load", vec![0xf940_0022], LookAhead::None),
        ("branch", vec![0x1400_0002], LookAhead::None),
        (
            "counted_loop",
            vec![0x9100_0421, 0xf100_0400, 0x54ff_ffc1, 0xd61f_03c0],
            LookAhead::Full,
        ),
        ("system_call", vec![0xd400_0001], LookAhead::None),
        ("jump", vec![0xd61f_00a0], LookAhead::None),
        ("call", vec![0xd63f_00a0], LookAhead::None),
        ("return", vec![0xd65f_03c0], LookAhead::None),
        ("jump_withheld", vec![0xd61f_0240], LookAhead::None),
        ("return_zero", vec![0xd65f_03e0], LookAhead::None),
        ("stack_alignment", vec![0x4c00_63f3], LookAhead::Full),
        (
            "switch",
            vec![0x1000_0081, 0x3940_0002, 0x8b02_0821, 0xd61f_0020],
            LookAhead::Full,
        ),
    ]
}

#[test]
fn every_pin_of_the_process_composition_is_what_the_translator_emits_described() {
    let lines: Vec<&str> = PROCESS_COMPOSE
        .lines()
        .filter(|l| l.starts_with("proof fn pin_"))
        .collect();
    let made: Vec<String> = pinned()
        .iter()
        .map(|(name, code, look_ahead)| {
            let words =
                translated(code, *look_ahead).unwrap_or_else(|| panic!("{name} translates"));
            let descs = describe(&words).unwrap_or_else(|e| panic!("{name}: {e}"));
            pin(name, &words, &descs)
        })
        .collect();
    if lines != made {
        for line in &made {
            println!("{line}");
        }
    }
    assert_eq!(
        lines, made,
        "each pin is the translator's words for its guest code, with their description"
    );
}

/// Each pin names the block kind it is there for.
#[test]
fn the_pins_hold_every_block_kind() {
    let mut kinds = BTreeSet::new();
    for (name, code, look_ahead) in pinned() {
        let words = translated(&code, look_ahead).unwrap_or_else(|| panic!("{name} translates"));
        for d in describe(&words).unwrap_or_else(|e| panic!("{name}: {e}")) {
            kinds.insert(format!("{d:?}").split(' ').next().unwrap_or("").to_string());
        }
    }
    let all: BTreeSet<String> = [
        "Straight", "Either", "Branch", "Stop", "Exit", "Call", "Resume", "Jump", "Switch",
    ]
    .into_iter()
    .map(String::from)
    .collect();
    assert_eq!(kinds, all);
}

#[derive(Default)]
struct Count {
    pieces: u64,
    described: u64,
    /// Of those, the pieces whose every loop passes a look (process_looks.rs `process_ranked_looking`).
    ranked: u64,
    forms: u64,
    forms_described: u64,
    /// Why pieces are not described, by the kind of the word that stops them, and an example.
    why: BTreeMap<String, (u64, String)>,
}

#[test]
fn the_process_composition_covers_this_much_of_the_instruction_list() {
    let all = forms::all();
    let mut rng = fastrand::Rng::with_seed(0x2545_f491_4f6c_dd1d);
    let mut counts = [Count::default(), Count::default()];
    for form in all {
        for (look_ahead, count) in [LookAhead::None, LookAhead::Full]
            .into_iter()
            .zip(counts.iter_mut())
        {
            let mut every = true;
            let mut any = false;
            for _ in 0..8 {
                let word = form.word(rng.u32(..));
                let Some(words) = translated(&[word], look_ahead) else {
                    continue;
                };
                any = true;
                count.pieces += 1;
                match describe(&words) {
                    Ok(descs) => {
                        count.described += 1;
                        count.ranked +=
                            u64::from(rank_looking(&descs, words.len(), &looks(&words)).is_ok());
                    }
                    Err(e) => {
                        every = false;
                        let kind: String = e
                            .split(": ")
                            .nth(1)
                            .unwrap_or(&e)
                            .chars()
                            .take(24)
                            .collect();
                        let entry = count.why.entry(kind).or_insert((0, String::new()));
                        entry.0 += 1;
                        if entry.1.is_empty() {
                            entry.1 = format!("{} {word:#010x}: {e}", form.name);
                        }
                    }
                }
            }
            if any {
                count.forms += 1;
                count.forms_described += u64::from(every);
            }
        }
    }
    for (name, count) in ["none", "full"].into_iter().zip(&counts) {
        println!(
            "look-ahead {name}: forms {} of which every piece described {}; pieces {} described {} ranked {}",
            count.forms, count.forms_described, count.pieces, count.described, count.ranked
        );
        let mut why: Vec<_> = count.why.iter().collect();
        why.sort_by_key(|(_, (n, _))| std::cmp::Reverse(*n));
        for (kind, (n, example)) in why.iter().take(25) {
            println!("    {n} {kind}: e.g. {example}");
        }
    }
    let measured = counts.map(|c| (c.forms, c.forms_described, c.pieces, c.described, c.ranked));
    // Measured 2026-12-02 (seventeenth run): every piece is described at either look-ahead, and every loop of every
    // piece passes a look. Each figure rests on the meaning of each word, which is a hypothesis taken from decode.rs
    // (process_compose.rs `process_all_meant`).
    assert_eq!(
        measured,
        [
            (4429, 4429, 35432, 35432, 35432),
            (4429, 4429, 35432, 35432, 35432)
        ]
    );
}

/// The executable sections of an ELF file: their addresses and bytes.
fn text_of(path: &str) -> Vec<(u64, Vec<u8>)> {
    use object::{Object, ObjectSection, SectionKind};
    let data = std::fs::read(path).unwrap_or_else(|e| panic!("{path}: {e}"));
    let file = object::File::parse(&*data).unwrap_or_else(|e| panic!("{path}: {e}"));
    file.sections()
        .filter(|s| s.kind() == SectionKind::Text)
        .filter_map(|s| Some((s.address(), s.data().ok()?.to_vec())))
        .collect()
}

/// Every piece the translator makes in the process way from the test programs (crates/translator-test/programs, built
/// for aarch64 Linux and named, space apart, in `ELVES`) is described, and every loop in it passes a look: from each
/// word at look-ahead none, and from every eighth word at full. It needs the built programs, so it runs only when
/// asked: `ELVES="..." cargo test --release --test process_compose -- --ignored`.
#[test]
#[ignore = "needs the test programs built, named in ELVES"]
fn the_process_composition_covers_every_piece_of_the_test_programs() {
    let elves: Vec<String> = std::env::var("ELVES")
        .expect("ELVES names the built test programs")
        .split_whitespace()
        .map(String::from)
        .collect();
    assert!(!elves.is_empty(), "ELVES names at least one program");
    let mut counts = [Count::default(), Count::default()];
    for path in &elves {
        for (address, text) in text_of(path) {
            for at in (0..text.len().saturating_sub(3)).step_by(4) {
                for (look_ahead, count) in [LookAhead::None, LookAhead::Full]
                    .into_iter()
                    .zip(counts.iter_mut())
                {
                    if look_ahead == LookAhead::Full && at % 32 != 0 {
                        continue;
                    }
                    let request = NativeRequest {
                        look_ahead,
                        exact_replay: true,
                        stop: false,
                        step: false,
                    };
                    let guest = address + at as u64;
                    let Some(out) = translate_instructions::<Arm64>(
                        &text[at..],
                        guest,
                        &request,
                        &Way::Process,
                        &(),
                    ) else {
                        continue;
                    };
                    let words: Vec<u32> = out
                        .bytes()
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .map(|w| u32::from_le_bytes(*w))
                        .collect();
                    count.pieces += 1;
                    match describe(&words) {
                        Ok(descs) => {
                            count.described += 1;
                            count.ranked += u64::from(
                                rank_looking(&descs, words.len(), &looks(&words)).is_ok(),
                            );
                        }
                        Err(e) => {
                            let entry = count.why.entry(e).or_insert((0, String::new()));
                            entry.0 += 1;
                            entry.1 = format!("{path} {guest:#x}");
                        }
                    }
                }
            }
        }
    }
    for (name, count) in ["none", "full"].into_iter().zip(&counts) {
        println!(
            "programs {}: look-ahead {name}: pieces {} described {} ranked {}",
            elves.len(),
            count.pieces,
            count.described,
            count.ranked
        );
        for (e, (n, example)) in count.why.iter().take(12) {
            println!("    {n} {e}: e.g. {example}");
        }
    }
    for count in &counts {
        assert!(count.pieces > 0, "the programs hold pieces");
        assert_eq!(
            (count.described, count.ranked),
            (count.pieces, count.pieces),
            "every piece described and ranked"
        );
    }
}

/// The words this file builds are Arm's encodings (Arm ARM: MOVZ, MOVK, BR, STR and BLR, UBFIZ, BFXIL, EOR, ADR, ADD
/// (extended register); checked against GNU as 2.44 by hand).
#[test]
fn the_word_builders_are_the_arm_encodings() {
    // movz x23, #0x4010; movk x23, #0x4000, lsl #16; movk x23, #0x4000, lsl #32; br x23.
    assert_eq!(
        exit_words(0x4000_4000_4010),
        [0xd288_0217, 0xf2a8_0017, 0xf2c8_0017, 0xd61f_02e0]
    );
    // str x30, [x28, #88]; movz x30, #0x20; movk x30, #0, lsl #16; movk x30, #0x2000, lsl #32; blr x30.
    assert_eq!(
        floor_call(process_entry(2)),
        [
            0xf900_2f9e,
            0xd280_041e,
            0xf2a0_001e,
            0xf2c4_001e,
            0xd63f_03c0
        ]
    );
    // ubfiz x23, x5, #2, #44 and ubfiz x23, xzr, #2, #44.
    assert_eq!(ubfiz44(5), 0xd37e_acb7);
    assert_eq!(ubfiz44(31), 0xd37e_aff7);
    // add x23, x23, x2, uxtx #2.
    assert_eq!(add_x23_index(2), 0x8b22_6af7);
}

/// Each guard of [`describe`] (and so of process_compose.rs `process_shape_ok`), by hand-written words: the piece with
/// the guard met is described as stated, and with it broken is refused at the word stated.
#[test]
fn describe_refuses_what_the_process_composition_refuses() {
    let slot = SLOTS + 4 * GUEST;
    let exit = exit_words(slot);
    let joined = |parts: &[&[u32]]| parts.concat();
    let ok = |words: &[u32], descs: &[Desc]| {
        assert_eq!(describe(words), Ok(descs.to_vec()), "{words:x?}");
    };
    let refused = |words: &[u32], at: &str| {
        let e = describe(words).expect_err("refused");
        assert!(e.starts_with(at), "{words:x?}: {e}");
    };
    // An exit into the table, at its first and last slot; one below it or past it is no exit, and its `br x23` is a
    // jump through a register.
    ok(&exit, &[Desc::Exit { j: 0, slot }]);
    ok(&exit_words(SLOTS), &[Desc::Exit { j: 0, slot: SLOTS }]);
    let last = SLOTS + SLOT_TABLE_BYTES - 4;
    ok(&exit_words(last), &[Desc::Exit { j: 0, slot: last }]);
    refused(&exit_words(SLOTS - 4), "word 3 0xd61f02e0: Jump");
    refused(
        &exit_words(SLOTS + SLOT_TABLE_BYTES),
        "word 3 0xd61f02e0: Jump",
    );
    // A floor call to entries 1, 7 and 256 ends the run there, so the words after it are not described; one to
    // entries 3, 4 and 8 the floor goes on from, at `ldr x30, [x28, #88]`, then an exit. Entry 0, entry 257 and an
    // address between two entries are no call, and their `blr x30` is a call through a register. A call the floor
    // goes on from at the piece's end goes on to no word.
    let back = 0xf940_2f9e;
    for e in [1, 7, 256] {
        ok(
            &joined(&[&floor_call(process_entry(e)), &[back], &exit]),
            &[Desc::Call { j: 0, e }],
        );
    }
    for e in [3, 4, 8] {
        ok(
            &joined(&[&floor_call(process_entry(e)), &[back], &exit]),
            &[
                Desc::Resume { j: 0, e },
                Desc::Straight { j: 5 },
                Desc::Exit { j: 6, slot },
            ],
        );
    }
    for entry in [process_entry(0), process_entry(257), process_entry(1) + 8] {
        refused(
            &joined(&[&floor_call(entry), &[back], &exit]),
            "word 4 0xd63f03c0: Jump",
        );
    }
    // A call the floor goes on from with no word after it is no call: its words go on, and its `blr x30` is a call
    // through a register.
    refused(&floor_call(process_entry(8)), "word 4 0xd63f03c0: Jump");
    // Nor is one whose first word is `str x30, [x28, #80]`: its words go on, and its `blr x30` is a call through a
    // register.
    let call = floor_call(process_entry(1));
    refused(
        &joined(&[&[0xf900_2b9e], &call[1..], &[back], &exit]),
        "word 4 0xd63f03c0: Jump",
    );
    // Nor is one whose last word is `br x30`.
    refused(
        &joined(&[&call[..4], &[0xd61f_03c0, back], &exit]),
        "word 4 0xd61f03c0: Jump",
    );
    // The jump: from x5 and from the zero register, and with a call's three words writing x30; a `ubfiz` of 45 bits,
    // a missing `bfxil`, or a word writing x29 among the call's three is no jump.
    let jump = |n: i64| [ubfiz44(n), BFXIL_X23, EOR_X23_TABLE, BR_X23];
    ok(
        &jump(5),
        &[Desc::Jump {
            j: 0,
            n: 5,
            link: false,
        }],
    );
    ok(
        &jump(31),
        &[Desc::Jump {
            j: 0,
            n: 31,
            link: false,
        }],
    );
    let link = [0xd280_003e, 0xf2a0_081e, 0xf2c0_001e];
    ok(
        &joined(&[&jump(5)[..3], &link, &[BR_X23]]),
        &[Desc::Jump {
            j: 0,
            n: 5,
            link: true,
        }],
    );
    refused(
        &[0xd37e_b0b7, BFXIL_X23, EOR_X23_TABLE, BR_X23],
        "word 3 0xd61f02e0: Jump",
    );
    refused(
        &[ubfiz44(5), EOR_X23_TABLE, BR_X23],
        "word 2 0xd61f02e0: Jump",
    );
    refused(
        &joined(&[&jump(5)[..3], &[0xd280_003d, link[1], link[2]], &[BR_X23]]),
        "word 6 0xd61f02e0: Jump",
    );
    // Nor is one with `eor` in place of `bfxil`, with x29 the third of the call's words, or with `br x30` after them.
    refused(
        &[ubfiz44(5), EOR_X23_TABLE, EOR_X23_TABLE, BR_X23],
        "word 3 0xd61f02e0: Jump",
    );
    // Nor one with a second `bfxil` in place of `eor`, or whose `ubfiz` writes x22 (`ubfiz x22, x5, #2, #44`).
    refused(
        &[ubfiz44(5), BFXIL_X23, BFXIL_X23, BR_X23],
        "word 3 0xd61f02e0: Jump",
    );
    refused(
        &[0xd37e_acb6, BFXIL_X23, EOR_X23_TABLE, BR_X23],
        "word 3 0xd61f02e0: Jump",
    );
    refused(
        &joined(&[&jump(5)[..3], &[link[0], link[1], 0xf2c0_001d], &[BR_X23]]),
        "word 6 0xd61f02e0: Jump",
    );
    refused(
        &joined(&[&jump(5)[..3], &link, &[0xd61f_03c0]]),
        "word 6 0xd61f03c0: Jump",
    );
    // The switch on `ldrb w2, [x0]` past `add x1, x1, x2, lsl #2`, into a table of `udf`s; with x2 written between,
    // the byte loaded into x23, or a table one word short, it is no switch.
    let table = [0u32; 256];
    let switch = |load: u32, between: u32, t: i64, table: &[u32]| {
        joined(&[
            &[load, between, ADR_X23_12, add_x23_index(t), BR_X23],
            table,
        ])
    };
    let mut descs = vec![Desc::Switch { j: 0, t: 2, k: 1 }];
    descs.extend((5..261).map(|j| Desc::Stop { j }));
    ok(&switch(0x3940_0002, 0x8b02_0821, 2, &table), &descs);
    // Nor is a byte loaded into x28 (a write of x28), a half-word loaded (`ldrh`), an index of x3, `br x30` in place
    // of `br x23`, or x2 written where the `adr` would be.
    refused(
        &switch(0x3940_001c, 0x8b1c_0821, 28, &table),
        "word 0 0x3940001c: Access",
    );
    refused(
        &switch(0x7940_0002, 0x8b02_0821, 2, &table),
        "word 4 0xd61f02e0: Jump",
    );
    refused(
        &joined(&[
            &[
                0x3940_0002,
                0x8b02_0821,
                ADR_X23_12,
                add_x23_index(3),
                BR_X23,
            ],
            &table,
        ]),
        "word 4 0xd61f02e0: Jump",
    );
    refused(
        &joined(&[
            &[
                0x3940_0002,
                0x8b02_0821,
                ADR_X23_12,
                add_x23_index(2),
                0xd61f_03c0,
            ],
            &table,
        ]),
        "word 4 0xd61f03c0: Jump",
    );
    refused(
        &joined(&[
            &[0x3940_0002, 0x9100_0442, add_x23_index(2), BR_X23],
            &table,
        ]),
        "word 3 0xd61f02e0: Jump",
    );
    refused(
        &switch(0x3940_0002, 0x9100_0442, 2, &table),
        "word 4 0xd61f02e0: Jump",
    );
    refused(
        &switch(0x3940_0017, 0x8b17_0821, 23, &table),
        "word 4 0xd61f02e0: Jump",
    );
    refused(
        &switch(0x3940_0002, 0x8b02_0821, 2, &table[..255]),
        "word 4 0xd61f02e0: Jump",
    );
    // Any number of words between the load and the `adr`: three (`add x1, x1, x2, lsl #2`, `add x3, x3, #1`, `add x4,
    // x4, #1`); with the second writing x2 (`add x2, x2, #1`) it is no switch.
    let between = |words: &[u32]| {
        joined(&[
            &[0x3940_0002],
            words,
            &[ADR_X23_12, add_x23_index(2), BR_X23],
            &table,
        ])
    };
    let mut descs = vec![Desc::Switch { j: 0, t: 2, k: 3 }];
    descs.extend((7..263).map(|j| Desc::Stop { j }));
    ok(&between(&[0x8b02_0821, 0x9100_0463, 0x9100_0484]), &descs);
    refused(
        &between(&[0x8b02_0821, 0x9100_0442]),
        "word 5 0xd61f02e0: Jump",
    );
    // A word that writes x28, loads it, or writes back a base in it; a system call; a jump through x5 not by its slot;
    // a call `bl`; and a branch past the piece's end.
    refused(
        &joined(&[&[0xaa00_03fc], &exit]),
        "word 0 0xaa0003fc: Plain",
    );
    refused(
        &joined(&[&[0xf940_001c], &exit]),
        "word 0 0xf940001c: Access",
    );
    refused(
        &joined(&[&[0xf840_8780], &exit]),
        "word 0 0xf8408780: Access",
    );
    refused(
        &joined(&[&[0xd400_0001], &exit]),
        "word 0 0xd4000001: SystemCall",
    );
    refused(&[0xd61f_00a0], "word 0 0xd61f00a0: Jump");
    refused(
        &joined(&[&[0x9400_0002], &exit]),
        "word 0 0x94000002: Branch",
    );
    refused(
        &joined(&[&[0x1400_0006], &exit]),
        "word 6 outside the piece",
    );
    // And a branch to the word before the piece's first (`b .-4`).
    refused(
        &joined(&[&[0x17ff_ffff], &exit]),
        "word -1 outside the piece",
    );
    // A branch and a conditional branch inside the piece; `brk #5` ends the run.
    ok(
        &joined(&[&[0x1400_0001], &exit]),
        &[Desc::Branch { j: 0, by: 4 }, Desc::Exit { j: 1, slot }],
    );
    ok(
        &joined(&[&[0xb400_0045, 0xd420_00a0], &exit]),
        &[
            Desc::Either { j: 0, by: 8 },
            Desc::Stop { j: 1 },
            Desc::Exit { j: 2, slot },
        ],
    );
}

/// The words of each block kind's shape (process_compose.rs `process_shape_ok`): a piece holding the block at its first
/// word, the piece's description, and the words of the block the shape names exactly. The others (the switch's load
/// and the words before its `adr`, a jump's call) are judged by their meaning from decode.rs, as are the one-word
/// blocks; [`describe_refuses_what_the_process_composition_refuses`] holds their cases.
fn near_bases() -> Vec<(&'static str, Vec<u32>, Vec<Desc>, Vec<usize>)> {
    let slot = SLOTS + 4 * GUEST;
    let exit = exit_words(slot);
    let back = 0xf940_2f9e;
    let link = [0xd280_003e, 0xf2a0_081e, 0xf2c0_001e];
    let mut switch = vec![Desc::Switch { j: 0, t: 2, k: 1 }];
    switch.extend((5..261).map(|j| Desc::Stop { j }));
    // Two words between the load and the `adr` (`add x1, x1, x2, lsl #2`, `add x3, x3, #1`).
    let mut switch_two = vec![Desc::Switch { j: 0, t: 2, k: 2 }];
    switch_two.extend((6..262).map(|j| Desc::Stop { j }));
    vec![
        (
            "exit",
            exit.to_vec(),
            vec![Desc::Exit { j: 0, slot }],
            vec![0, 1, 2, 3],
        ),
        (
            "call",
            [&floor_call(process_entry(1))[..], &[back], &exit].concat(),
            vec![Desc::Call { j: 0, e: 1 }],
            vec![0, 1, 2, 3, 4],
        ),
        (
            "resume",
            [&floor_call(process_entry(8))[..], &[back], &exit].concat(),
            vec![
                Desc::Resume { j: 0, e: 8 },
                Desc::Straight { j: 5 },
                Desc::Exit { j: 6, slot },
            ],
            vec![0, 1, 2, 3, 4],
        ),
        (
            "jump",
            vec![ubfiz44(5), BFXIL_X23, EOR_X23_TABLE, BR_X23],
            vec![Desc::Jump {
                j: 0,
                n: 5,
                link: false,
            }],
            vec![0, 1, 2, 3],
        ),
        (
            "linked_jump",
            [
                &[ubfiz44(5), BFXIL_X23, EOR_X23_TABLE][..],
                &link,
                &[BR_X23],
            ]
            .concat(),
            vec![Desc::Jump {
                j: 0,
                n: 5,
                link: true,
            }],
            vec![0, 1, 2, 6],
        ),
        (
            "switch",
            [
                &[
                    0x3940_0002,
                    0x8b02_0821,
                    ADR_X23_12,
                    add_x23_index(2),
                    BR_X23,
                ][..],
                &[0u32; 256],
            ]
            .concat(),
            switch,
            vec![2, 3, 4],
        ),
        (
            "switch_two",
            [
                &[
                    0x3940_0002,
                    0x8b02_0821,
                    0x9100_0463,
                    ADR_X23_12,
                    add_x23_index(2),
                    BR_X23,
                ][..],
                &[0u32; 256],
            ]
            .concat(),
            switch_two,
            vec![3, 4, 5],
        ),
    ]
}

/// The near misses of word `i`: the word with each one of its 32 bits flipped (another register, another offset,
/// another size or opcode of the same family, another immediate).
fn near_misses(word: u32) -> impl Iterator<Item = (u32, u32)> {
    (0..32).map(move |b| (b, word ^ (1 << b)))
}

fn verus_words(words: &[u32]) -> String {
    let words: Vec<String> = words.iter().map(|w| format!("{w:#010x}u32")).collect();
    format!("seq![{}]", words.join(", "))
}

/// The lines of process_compose.rs that state the shape's verdict on each near miss: each base piece described, and
/// with any one bit of a word its block names exactly flipped, the block refused there.
fn near_lines() -> Vec<String> {
    let mut lines = Vec::new();
    for (name, words, descs, at) in near_bases() {
        let descs: Vec<String> = descs.iter().map(Desc::verus).collect();
        lines.push(format!(
            "spec fn near_{name}() -> Seq<u32> {{ {} }}",
            verus_words(&words)
        ));
        lines.push(format!(
            "spec fn near_{name}_descs() -> Seq<ProcessDesc> {{ seq![{}] }}",
            descs.join(", ")
        ));
        lines.push(format!(
            "proof fn near_{name}_described() {{ assert(process_described(near_{name}(), near_{name}_descs())) by (compute); }}"
        ));
        for i in at {
            let refused: Vec<String> = near_misses(words[i])
                .map(|(_, w)| {
                    format!(
                        "!process_shape_ok(near_{name}().update({i}, {w:#010x}u32), near_{name}_descs(), near_{name}_descs()[0])"
                    )
                })
                .collect();
            lines.push(format!(
                "proof fn near_{name}_word_{i}() {{ assert({}) by (compute); }}",
                refused.join(" && ")
            ));
        }
    }
    lines
}

/// EVERY WORD OF EVERY BLOCK KIND: for each word a block's shape names exactly, every near miss of it is refused by
/// [`describe`] as process_compose.rs refuses it (the verdict is the statement's: its lines are proven by `compute`,
/// and this test holds them to the words it tries).
#[test]
fn every_near_miss_of_a_shape_word_is_refused_as_the_statement_refuses_it() {
    let lines: Vec<&str> = PROCESS_COMPOSE
        .lines()
        .filter(|l| l.starts_with("spec fn near_") || l.starts_with("proof fn near_"))
        .collect();
    let made = near_lines();
    if lines != made {
        for line in &made {
            println!("{line}");
        }
    }
    assert_eq!(
        lines, made,
        "process_compose.rs states the verdict on each near miss this test tries"
    );
    let mut tried = 0;
    for (name, words, descs, at) in near_bases() {
        assert_eq!(describe(&words), Ok(descs.clone()), "{name}");
        let block = descs[0];
        for i in at {
            for (b, w) in near_misses(words[i]) {
                let mut near = words.clone();
                near[i] = w;
                let found = describe(&near);
                assert!(
                    !found.as_ref().is_ok_and(|ds| ds.contains(&block)),
                    "{name}: word {i} bit {b} ({w:#010x}): {block:?} refused, found {found:?}"
                );
                tried += 1;
            }
        }
    }
    // 28 words of 7 pieces of 6 block kinds, 32 near misses each.
    assert_eq!(tried, 896);
}

/// How many words from its first the shape of block `d` reads (process_compose.rs `process_shape_ok`): an exit's four;
/// a floor call's five, and the word after it when the floor goes on; a jump's four, and three more with a call; a
/// switch's load, its `k` words, its three, and its table's 256.
fn reach(d: &Desc) -> i64 {
    match *d {
        Desc::Exit { .. } => 4,
        Desc::Call { .. } => 5,
        Desc::Resume { .. } => 6,
        Desc::Jump { link: false, .. } => 4,
        Desc::Jump { link: true, .. } => 7,
        Desc::Switch { k, .. } => k + 4 + 256,
        _ => panic!("a base piece starts with an exit, a floor call, a jump or a switch"),
    }
}

/// The lines of process_compose.rs that state the shape's verdict on each base piece cut short: cut before any word
/// its first block's shape reads, the block is refused there.
fn cut_lines() -> Vec<String> {
    near_bases()
        .into_iter()
        .map(|(name, _, descs, _)| {
            let refused: Vec<String> = (1..reach(&descs[0]))
                .map(|c| {
                    format!(
                        "!process_shape_ok(near_{name}().take({c}), near_{name}_descs(), near_{name}_descs()[0])"
                    )
                })
                .collect();
            format!(
                "proof fn cut_{name}() {{ assert({}) by (compute); }}",
                refused.join(" && ")
            )
        })
        .collect()
}

/// EVERY BLOCK KIND CUT SHORT: a piece that ends before any word a block's shape reads (its last word, a resuming
/// call's next word, a switch's table) holds no such block, as process_compose.rs refuses it (its lines are proven by
/// `compute`, and this test holds them to the cuts it tries). The first word of each is then taken alone, as a word
/// that goes on (a move, a store to the frame, a `ubfiz`, a byte load: none writes x28).
#[test]
fn every_block_cut_short_is_refused_as_the_statement_refuses_it() {
    let lines: Vec<&str> = PROCESS_COMPOSE
        .lines()
        .filter(|l| l.starts_with("proof fn cut_"))
        .collect();
    let made = cut_lines();
    if lines != made {
        for line in &made {
            println!("{line}");
        }
    }
    assert_eq!(
        lines, made,
        "process_compose.rs states the verdict on each cut this test tries"
    );
    let mut tried = 0;
    for (name, words, descs, _) in near_bases() {
        assert_eq!(
            block(&words, 0),
            Ok((descs[0], goes_of(&descs[0]))),
            "{name}"
        );
        for c in 1..reach(&descs[0]) as usize {
            assert_eq!(
                block(&words[..c], 0),
                Ok((Desc::Straight { j: 0 }, vec![1])),
                "{name} cut to {c} words"
            );
            tried += 1;
        }
    }
    // Exit 3, call 4, resume 5, jump 3, linked jump 6, switch 260, switch with two words between 261.
    assert_eq!(tried, 542);
}

/// Where each base piece's first block goes on (process_compose.rs `process_shape_ok`'s `process_accepts`): a
/// resuming call to its next word, a switch to its table's 256 words, the others nowhere.
fn goes_of(d: &Desc) -> Vec<i64> {
    match *d {
        Desc::Resume { j, .. } => vec![j + 5],
        Desc::Switch { j, k, .. } => (0..256).map(|v| j + k + 4 + v).collect(),
        _ => vec![],
    }
}

/// statement.rs `look_load` and `is_look_test` (CBNZ: sf 1 (bit 31), op 1 (bit 24), Rt 23 (bits 0 to 4), its offset in
/// bits 5 to 23), and the line of process_looks.rs that states them for each near miss of the look's two words.
fn near_look_line() -> String {
    let mut held = vec![
        format!("look_load() == {LOOK:#010x}u32"),
        format!("is_look_test({CBNZ_X23:#010x}u32)"),
    ];
    held.extend(near_misses(LOOK).map(|(_, w)| format!("look_load() != {w:#010x}u32")));
    held.extend(near_misses(CBNZ_X23).map(|(b, w)| {
        let not = if (5..24).contains(&b) { "" } else { "!" };
        format!("{not}is_look_test({w:#010x}u32)")
    }));
    format!(
        "proof fn near_look() {{ assert({}) by (compute); }}",
        held.join(" && ")
    )
}

/// EVERY WORD OF THE LOOK: a near miss of its load is no look, and one of its `cbnz x23` is one exactly when the flip
/// is in the offset (the verdicts are statement.rs's, proven by `compute` in the line this test holds them to).
#[test]
fn every_near_miss_of_a_look_word_is_judged_as_the_statement_judges_it() {
    let lines: Vec<&str> = PROCESS_LOOKS
        .lines()
        .filter(|l| l.starts_with("proof fn near_look"))
        .collect();
    let made = near_look_line();
    if lines != [made.as_str()] {
        println!("{made}");
    }
    assert_eq!(lines, [made.as_str()]);
    assert_eq!(looks(&[LOOK, CBNZ_X23]), vec![true, false]);
    for (b, w) in near_misses(LOOK) {
        assert_eq!(looks(&[w, CBNZ_X23]), vec![false, false], "load bit {b}");
    }
    for (b, w) in near_misses(CBNZ_X23) {
        let look = (5..24).contains(&b);
        assert_eq!(looks(&[LOOK, w]), vec![look, false], "cbnz bit {b}");
    }
}

/// [`writes_x30_alone`]: a word writing x30 alone; not one writing x30 and another register, another register alone,
/// nothing, or a load of x30.
#[test]
fn a_jump_s_call_word_writes_x30_alone() {
    let x30 = (Reg::X(30), Made::Unknown);
    let x29 = (Reg::X(29), Made::Unknown);
    assert!(writes_x30_alone(&Step::Plain(vec![x30])));
    assert!(!writes_x30_alone(&Step::Plain(vec![x30, x29])));
    assert!(!writes_x30_alone(&Step::Plain(vec![x29, x30])));
    assert!(!writes_x30_alone(&Step::Plain(vec![x29])));
    assert!(!writes_x30_alone(&Step::Plain(vec![])));
    // ldr x30, [x0].
    assert!(!writes_x30_alone(&decode(0xf940_001e)));
    // movz x30, #1.
    assert!(writes_x30_alone(&decode(0xd280_003e)));
}

/// [`goes_on`] keeps x28 and xT: a register write or a load of either, or a base of either written back, is refused;
/// a write or a load of another register, and a base written back elsewhere, are not.
#[test]
fn goes_on_keeps_the_frame_and_the_named_register() {
    let on = |word: u32, t: u8| goes_on(&decode(word), t);
    // add x5, x5, #1; mov x28, x0.
    assert!(on(0x9100_04a5, 28));
    assert!(!on(0x9100_04a5, 5));
    assert!(!on(0xaa00_03fc, 28));
    // ldr x0, [x1]; ldr x28, [x0]; ldr x0, [x28], #8; ldr x0, [x5], #8.
    assert!(on(0xf940_0020, 28));
    assert!(!on(0xf940_0020, 0));
    // ldr x0, [x5]: a base read, not written.
    assert!(on(0xf940_00a0, 5));
    assert!(!on(0xf940_001c, 28));
    assert!(!on(0xf840_8780, 28));
    // x28 is kept whatever xT is: mov x28, x0; ldr x28, [x0]; ldr x0, [x28], #8, each with xT another register.
    assert!(!on(0xaa00_03fc, 5));
    assert!(!on(0xf940_001c, 0));
    assert!(!on(0xf840_8780, 5));
    assert!(on(0xf840_84a0, 28));
    assert!(!on(0xf840_84a0, 5));
    // b .+8 and svc #0 do not go on.
    assert!(!on(0x1400_0002, 28));
    assert!(!on(0xd400_0001, 28));
}

// ---- The look bound inside a piece (statement/process_looks.rs).

/// interrupt.rs `goes_to` of process_looks.rs `as_desc`: each word a block owns, with the words it can go on to inside
/// the piece (none from a word that leaves the piece or ends the run).
fn goes(d: &Desc) -> Vec<(i64, Vec<i64>)> {
    let line = |j: i64, n: i64, last_leaves: bool| {
        (j..j + n)
            .map(|i| {
                let leaves = last_leaves && i == j + n - 1;
                (i, if leaves { vec![] } else { vec![i + 1] })
            })
            .collect::<Vec<_>>()
    };
    match *d {
        Desc::Straight { j } => line(j, 1, false),
        Desc::Either { j, by } => vec![(j, vec![j + 1, j + by / 4])],
        Desc::Branch { j, by } => vec![(j, vec![j + by / 4])],
        Desc::Stop { j } => vec![(j, vec![])],
        Desc::Exit { j, .. } => line(j, 4, true),
        Desc::Call { j, .. } => line(j, 5, true),
        Desc::Resume { j, .. } => line(j, 5, false),
        Desc::Jump { j, link, .. } => line(j, 4 + if link { 3 } else { 0 }, true),
        Desc::Switch { j, k, .. } => {
            let mut v = line(j, k + 3, false);
            v.push((j + k + 3, (j + k + 4..j + k + 260).collect()));
            v
        }
    }
}

/// interrupt.rs `goes_to` of a byte switch at word 0 with one word between (`k` 1): words 0 to 3 go on to the next, and
/// word 4, its `br x23`, to each of the 256 `b`s from word 5 to word 260 and nowhere else.
#[test]
fn a_switch_goes_to_its_256_branches() {
    let goes = goes(&Desc::Switch { j: 0, t: 2, k: 1 });
    assert_eq!(goes.len(), 5);
    for (i, (w, ts)) in goes[..4].iter().enumerate() {
        assert_eq!((*w, ts.clone()), (i as i64, vec![i as i64 + 1]));
    }
    assert_eq!(goes[4].0, 4);
    assert_eq!(goes[4].1, (5..=260).collect::<Vec<i64>>());
}

/// A move past the piece's last word leaves it: a straight word at the end of a piece of one word ranks, and so does a
/// branch to the word past the end.
#[test]
fn a_move_past_the_last_word_leaves_the_piece() {
    assert_eq!(
        rank_looking(&[Desc::Straight { j: 0 }], 1, &[false]),
        Ok(vec![0])
    );
    assert_eq!(
        rank_looking(&[Desc::Branch { j: 0, by: 4 }], 1, &[false]),
        Ok(vec![0])
    );
}

/// interrupt.rs `goes_to` of each block kind: a straight word goes to the next; a branch where it goes, and also to the
/// next where conditional; a stop nowhere; an exit's and a call's words each to the next but the last, which leaves; a
/// resuming call's five words each to the next; a jump's four, or seven with a call, each to the next but the last.
#[test]
fn each_block_goes_where_interrupt_rs_says() {
    let line = |words: &[(i64, Vec<i64>)]| words.to_vec();
    assert_eq!(goes(&Desc::Straight { j: 2 }), line(&[(2, vec![3])]));
    assert_eq!(goes(&Desc::Branch { j: 2, by: -8 }), line(&[(2, vec![0])]));
    assert_eq!(
        goes(&Desc::Either { j: 2, by: 12 }),
        line(&[(2, vec![3, 5])])
    );
    assert_eq!(goes(&Desc::Stop { j: 2 }), line(&[(2, vec![])]));
    let on = |from: i64, n: i64, leaves: bool| -> Vec<(i64, Vec<i64>)> {
        (from..from + n)
            .map(|i| {
                if leaves && i == from + n - 1 {
                    (i, vec![])
                } else {
                    (i, vec![i + 1])
                }
            })
            .collect()
    };
    assert_eq!(goes(&Desc::Exit { j: 1, slot: SLOTS }), on(1, 4, true));
    assert_eq!(goes(&Desc::Call { j: 1, e: 1 }), on(1, 5, true));
    assert_eq!(goes(&Desc::Resume { j: 1, e: 8 }), on(1, 5, false));
    let jump = |link: bool| Desc::Jump { j: 1, n: 5, link };
    assert_eq!(goes(&jump(false)), on(1, 4, true));
    assert_eq!(goes(&jump(true)), on(1, 7, true));
}

/// A loop that does not pass the first word is found where it closes, at the word it goes back to; and a word two
/// words go to ranks above both (`b.eq` over one word, then that word, then the joined word).
#[test]
fn the_walk_finds_a_loop_past_the_first_word_and_ranks_a_joined_word_once() {
    let looped = [
        Desc::Straight { j: 0 },
        Desc::Straight { j: 1 },
        Desc::Branch { j: 2, by: -4 },
    ];
    assert_eq!(rank_looking(&looped, 3, &[]), Err(1));
    let joined = [
        Desc::Either { j: 0, by: 8 },
        Desc::Straight { j: 1 },
        Desc::Straight { j: 2 },
    ];
    assert_eq!(rank_looking(&joined, 3, &[]), Ok(vec![0, 1, 2]));
}

/// The exit's and the floor call's words for every bit of each half (C6.2.239, C6.2.238: imm16 in bits 20 to 5): an
/// address of all ones, and one of a 1 in each half.
#[test]
fn the_moves_carry_every_bit_of_each_half() {
    assert_eq!(
        exit_words(0xffff_ffff_ffff),
        [0xd29f_fff7, 0xf2bf_fff7, 0xf2df_fff7, BR_X23]
    );
    assert_eq!(
        exit_words(0x0001_0001_0001),
        [0xd280_0037, 0xf2a0_0037, 0xf2c0_0037, BR_X23]
    );
    assert_eq!(
        floor_call(0xffff_ffff_ffff),
        [
            0xf900_2f9e,
            0xd29f_fffe,
            0xf2bf_fffe,
            0xf2df_fffe,
            0xd63f_03c0
        ]
    );
    assert_eq!(
        floor_call(0x0001_0001_0001),
        [
            0xf900_2f9e,
            0xd280_003e,
            0xf2a0_003e,
            0xf2c0_003e,
            0xd63f_03c0
        ]
    );
}

/// An exit's slot lies in the slot table (process_compose.rs: `PROCESS_SLOTS <= slot < PROCESS_SLOTS +
/// PROCESS_SLOT_TABLE_BYTES`, 2^46 up to 2^47): exits to its first slot (0x4000_0000_0000) and its last
/// (0x7fff_ffff_fffc) are exits; ones to the word below it (0x3fff_ffff_fffc) and to 2^47 are not, their first word
/// then a word that goes on.
#[test]
fn an_exit_s_slot_lies_in_the_slot_table() {
    for slot in [0x4000_0000_0000, 0x7fff_ffff_fffc] {
        assert_eq!(
            block(&exit_words(slot), 0),
            Ok((Desc::Exit { j: 0, slot }, vec![])),
            "{slot:#x}"
        );
    }
    for slot in [0x3fff_ffff_fffc, 0x8000_0000_0000] {
        assert_eq!(
            block(&exit_words(slot), 0),
            Ok((Desc::Straight { j: 0 }, vec![1])),
            "{slot:#x}"
        );
    }
}

/// A floor call the floor goes on from is a resuming call only with a word after it (process_compose.rs
/// `process_shape_ok`): FloatAfter's call then one word is; the call alone is not, its first word then a word that
/// goes on.
#[test]
fn a_resuming_call_needs_the_word_after_it() {
    let call = floor_call(process_entry(8));
    let back = 0xf940_2f9e;
    assert_eq!(
        block(&[&call[..], &[back]].concat(), 0),
        Ok((Desc::Resume { j: 0, e: 8 }, vec![5]))
    );
    assert_eq!(block(&call, 0), Ok((Desc::Straight { j: 0 }, vec![1])));
}

/// A switch on a byte loaded into x28 is refused, as the load writes the frame's register (`ldrb w28, [x0]`
/// 0x3940_001c); one on a byte loaded into a register one bit from 28 is a switch. A word writing x28 (`add x28, x28,
/// #1`) goes on to no block.
#[test]
fn a_switch_and_a_straight_word_keep_x28() {
    let switch = |t: u32| {
        [
            &[
                0x3940_0000 + t,
                0x8b02_0821,
                ADR_X23_12,
                add_x23_index(i64::from(t)),
                BR_X23,
            ][..],
            &[0u32; 256],
        ]
        .concat()
    };
    assert!(block(&switch(28), 0).is_err());
    for t in [29, 30, 24, 20, 12] {
        let (desc, _) = block(&switch(t), 0).expect("a switch");
        assert_eq!(
            desc,
            Desc::Switch {
                j: 0,
                t: i64::from(t),
                k: 1
            },
            "x{t}"
        );
    }
    assert!(block(&[0x9100_079c, 0x9100_0400], 0).is_err());
}

/// statement.rs `look_load`: `ldr x23, [x28, #248]`.
const LOOK: u32 = 0xf940_7f97;
/// `cbnz x23, .+24`.
const CBNZ_X23: u32 = 0xb500_00d7;

/// statement.rs `looks_at`: the words where a look in the code starts, its load and then `cbnz x23`.
fn looks(words: &[u32]) -> Vec<bool> {
    (0..words.len())
        .map(|i| {
            words[i] == LOOK
                && words
                    .get(i + 1)
                    .is_some_and(|&w| w & 0xff00_001f == 0xb500_0017)
        })
        .collect()
}

/// process_looks.rs `process_ranked_looking`: a rank for each word that every move inside the piece raises, except a
/// move onto a word of `looks`, which ranks -1 (the order in which a depth-first walk leaves the words, reversed);
/// else a word of a loop that passes no look.
fn rank_looking(descs: &[Desc], len: usize, looks: &[bool]) -> Result<Vec<i64>, usize> {
    let look = |t: usize| looks.get(t).copied().unwrap_or(false);
    let mut next: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); len];
    for d in descs {
        for (i, ts) in goes(d) {
            for t in ts
                .into_iter()
                .filter_map(|t| usize::try_from(t).ok().filter(|&t| t < len && !look(t)))
            {
                next[usize::try_from(i).expect("a block's word is in the piece")].insert(t);
            }
        }
    }
    let mut state = vec![Walk::NotSeen; len];
    let mut left = Vec::with_capacity(len);
    for root in 0..len {
        if state[root] != Walk::NotSeen {
            continue;
        }
        let mut walk = vec![(root, next[root].iter().copied().collect::<Vec<_>>())];
        state[root] = Walk::On;
        while let Some((i, rest)) = walk.last_mut() {
            match rest.pop() {
                Some(t) if state[t] == Walk::On => return Err(t),
                Some(t) if state[t] == Walk::NotSeen => {
                    state[t] = Walk::On;
                    walk.push((t, next[t].iter().copied().collect()));
                }
                Some(_) => {}
                None => {
                    state[*i] = Walk::Left;
                    left.push(*i);
                    walk.pop();
                }
            }
        }
    }
    // Every word is left once: its rank is its place in the order reversed.
    let mut ranked: Vec<(usize, i64)> = left
        .iter()
        .rev()
        .enumerate()
        .map(|(r, &i)| (i, if look(i) { -1 } else { r as i64 }))
        .collect();
    ranked.sort_unstable();
    Ok(ranked.into_iter().map(|(_, rank)| rank).collect())
}

/// Where the walk of [`rank_looking`] is with a word.
#[derive(Clone, Copy, PartialEq)]
enum Walk {
    NotSeen,
    On,
    Left,
}

/// A rank pin line of process_looks.rs.
fn rank_pin(name: &str, descs: &[Desc], ranks: &[i64]) -> String {
    let descs: Vec<String> = descs.iter().map(Desc::verus).collect();
    let ranks: Vec<String> = ranks.iter().map(i64::to_string).collect();
    format!(
        "proof fn pin_ranked_{name}() {{ assert(process_ranked_looking(seq![{}], seq![{}], {})) by (compute); }}",
        descs.join(", "),
        ranks.join(", "),
        ranks.len()
    )
}

#[test]
fn every_rank_pin_of_the_process_bound_is_what_the_translator_emits_ranked() {
    let lines: Vec<&str> = PROCESS_LOOKS
        .lines()
        .filter(|l| l.starts_with("proof fn pin_ranked_"))
        .collect();
    let made: Vec<String> = pinned()
        .iter()
        .map(|(name, code, look_ahead)| {
            let words =
                translated(code, *look_ahead).unwrap_or_else(|| panic!("{name} translates"));
            let descs = describe(&words).unwrap_or_else(|e| panic!("{name}: {e}"));
            let ranks = rank_looking(&descs, words.len(), &looks(&words))
                .unwrap_or_else(|t| panic!("{name}: a loop at word {t} passes no look"));
            rank_pin(name, &descs, &ranks)
        })
        .collect();
    if lines != made {
        for line in &made {
            println!("{line}");
        }
    }
    assert_eq!(
        lines, made,
        "each rank pin is the rank of a pin of process_compose.rs"
    );
}

/// interrupt.rs `looks_ranked` of each pin: the words that rank below 0 are its looks in the code, and each begins a
/// guest instruction (the translator's position map, `HostCode::begins`).
#[test]
fn every_look_of_a_process_pin_ranks_below_0_and_begins_a_guest_instruction() {
    let mut looked = 0;
    for (name, code, look_ahead) in pinned() {
        let request = NativeRequest {
            look_ahead,
            exact_replay: true,
            stop: false,
            step: false,
        };
        let bytes: Vec<u8> = code.iter().flat_map(|w| w.to_le_bytes()).collect();
        let out = translate_instructions::<Arm64>(&bytes, GUEST, &request, &Way::Process, &())
            .expect(name);
        let words: Vec<u32> = out
            .bytes()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|w| u32::from_le_bytes(*w))
            .collect();
        let at: Vec<usize> = looks(&words)
            .iter()
            .enumerate()
            .filter_map(|(i, &l)| l.then_some(i))
            .collect();
        let begins: BTreeSet<usize> = out.code().begins.iter().map(|&b| b as usize / 4).collect();
        assert!(
            at.iter().all(|i| begins.contains(i)),
            "{name}: looks {at:?}, begins {begins:?}"
        );
        let descs = describe(&words).expect(name);
        let ranks = rank_looking(&descs, words.len(), &looks(&words)).expect(name);
        let below: Vec<usize> = (0..ranks.len()).filter(|&i| ranks[i] < 0).collect();
        assert_eq!(below, at, "{name}");
        looked += at.len();
    }
    // The counted loop's one look.
    assert_eq!(looked, 1);
}

/// A guest branch to itself, a `cbnz` to itself and a countdown at full look-ahead each make a loop inside one piece,
/// which starts with the look in the code: with no look the moves have no rank, with it they do. A branch forward and
/// a return make no loop and no look.
#[test]
fn every_loop_of_a_process_piece_passes_a_look() {
    for (name, code, look_ahead, looped) in [
        ("b .", vec![0x1400_0000u32], LookAhead::None, true),
        ("cbnz x0, .", vec![0xb500_0000], LookAhead::None, true),
        (
            "subs x0, x0, #1; b.ne .-4",
            vec![0xf100_0400, 0x54ff_ffe1],
            LookAhead::Full,
            true,
        ),
        ("b .+4", vec![0x1400_0001], LookAhead::None, false),
        ("ret", vec![0xd65f_03c0], LookAhead::None, false),
    ] {
        let words = translated(&code, look_ahead).expect(name);
        let descs = describe(&words).expect(name);
        let at = looks(&words);
        assert_eq!(
            rank_looking(&descs, words.len(), &[]).is_err(),
            looped,
            "{name}"
        );
        let want: Vec<usize> = if looped { vec![0] } else { vec![] };
        let got: Vec<usize> = (0..words.len()).filter(|&i| at[i]).collect();
        assert_eq!(got, want, "{name}");
        assert!(rank_looking(&descs, words.len(), &at).is_ok(), "{name}");
    }
}

/// statement.rs `looks_at`: the flag's load then `cbnz x23` is a look; the load before `cbnz x0` or `cbz x23`, another
/// frame word's load, or the load last in the piece, is not.
#[test]
fn a_process_look_is_the_load_of_the_flag_then_cbnz_x23() {
    const ADD: u32 = 0x9100_0400; // add x0, x0, #1
    assert_eq!(looks(&[LOOK, 0xb500_00d7, ADD]), vec![true, false, false]);
    assert_eq!(looks(&[ADD, LOOK, 0xb5ff_ffd7]), vec![false, true, false]);
    assert_eq!(looks(&[LOOK, 0xb500_00c0]), vec![false, false]);
    assert_eq!(looks(&[LOOK, 0xb400_00d7]), vec![false, false]);
    // cbnz w23: the 32-bit form.
    assert_eq!(looks(&[LOOK, 0x3500_00d7]), vec![false, false]);
    assert_eq!(looks(&[0xf940_7b97, 0xb500_00d7]), vec![false, false]);
    assert_eq!(looks(&[ADD, LOOK]), vec![false, false]);
}

/// The ranks of hand-written moves, each word ranked by where a run can go from it (interrupt.rs `goes_to`): a jump
/// with a call's three words writing x30 goes word by word to its `br x23`, which leaves; a floor call the floor goes
/// on from goes on to the word after it, one that ends the run does not.
#[test]
fn the_ranks_follow_each_block_s_moves() {
    let link = [0xd280_003e, 0xf2a0_081e, 0xf2c0_001e];
    let words = [
        &[ubfiz44(5), BFXIL_X23, EOR_X23_TABLE][..],
        &link,
        &[BR_X23],
    ]
    .concat();
    let descs = describe(&words).expect("a linked jump");
    assert_eq!(rank_looking(&descs, words.len(), &[]), Ok((0..7).collect()));
    let exit = exit_words(SLOTS + 4 * GUEST);
    let back = 0xf940_2f9e;
    let resumed = [&floor_call(process_entry(8))[..], &[back], &exit].concat();
    let descs = describe(&resumed).expect("a resumed call");
    assert_eq!(
        rank_looking(&descs, resumed.len(), &[]),
        Ok((0..10).collect())
    );
}
