//! The descriptions of `statement/compose.rs`: what the translator emits is described by its blocks.
//!
//! - [`describe`] finds, word by word from a piece's first, the blocks `compose.rs`'s `described` asks for, with the
//!   same shapes (its `shape_ok`); where it finds none the piece is not covered.
//! - Each pin of that file is, byte for byte, what the translator emits for the guest code this file names, with the
//!   description `describe` finds (the pin's text is made here and compared whole). `compute` then checks there that the
//!   description is one `described` accepts, and `described_is_confined` proves every such piece confined.
//! - Over every form of the instruction list, the pieces of look-ahead none are counted described or not, by form.

mod one_bit;

use std::collections::{BTreeMap, BTreeSet};

use one_bit::one_bit_apart;

use wcontainers_arm64::way::{Kept, SLOT_BITS};
use wcontainers_arm64::{Arm64, Way, forms};
use wcontainers_translator::{LookAhead, NativeRequest, translate_instructions};
use wcontainers_translator_confinement::{
    Access, Base, Extend, Made, Moved, Offset, Reg, Source, Step, decode,
};

const COMPOSE: &str = include_str!("../statement/compose.rs");
const GUEST: u64 = 0x40_1000;
const SLOT: u16 = 3;
const FLOOR_PAGE: u64 = (1 << 45) + (1 << 32);

fn translated(code: &[u32], look_ahead: LookAhead, displaced: bool) -> Option<Vec<u32>> {
    let request = NativeRequest {
        look_ahead,
        exact_replay: true,
        stop: false,
        step: false,
    };
    let way = Way::InProcess {
        slot: SLOT,
        displaced,
        kept: Kept::USUAL,
    };
    let bytes: Vec<u8> = code.iter().flat_map(|w| w.to_le_bytes()).collect();
    let out = translate_instructions::<Arm64>(&bytes, GUEST, &request, &way, &())?;
    Some(
        out.bytes()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|w| u32::from_le_bytes(*w))
            .collect(),
    )
}

/// compose.rs `Desc`, its `FrameAccess` inline; 31 for no register.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Desc {
    Register {
        j: i64,
        rd: i64,
        sp: bool,
        bb: i64,
        cut: i64,
    },
    Cut {
        j: i64,
        n: i64,
        c: i64,
        bb: i64,
    },
    Either {
        j: i64,
        by: i64,
        bb: i64,
        cut: i64,
    },
    Branch {
        j: i64,
        by: i64,
        bb: i64,
        cut: i64,
    },
    Through {
        j: i64,
        rt: i64,
        rt2: i64,
        back: bool,
        off: i64,
        bytes: i64,
        bb: i64,
        cut: i64,
    },
    Own {
        j: i64,
        n: i64,
        rt: i64,
        rt2: i64,
        bytes: i64,
        bb: i64,
    },
    Mark {
        j: i64,
        bb: i64,
        c: i64,
    },
    Probes {
        j: i64,
        c: i64,
        from: i64,
        off: i64,
        bytes: i64,
        store: bool,
        bb: i64,
    },
    Exit {
        j: i64,
        guest: i64,
    },
    Call {
        j: i64,
        code: i64,
    },
    Resume {
        j: i64,
        code: i64,
        bb: i64,
        cut: i64,
    },
    Frame {
        j: i64,
        word: u32,
        rt: i64,
        off: i64,
        moves: bool,
        bb: i64,
        bb2: i64,
        cut: i64,
    },
    Stop {
        j: i64,
    },
    StackCut {
        j: i64,
        n: i64,
        bb: i64,
        cut: i64,
    },
    StackMove {
        j: i64,
        bb: i64,
        cut: i64,
    },
    StackStep {
        j: i64,
        k: i64,
        off: i64,
        bb: i64,
        cut: i64,
    },
    StackAccess {
        j: i64,
        rt: i64,
        rt2: i64,
        off: i64,
        moves: i64,
        bytes: i64,
        bb: i64,
    },
    StackVia {
        j: i64,
        rt: i64,
        rt2: i64,
        bytes: i64,
        bb: i64,
        cut: i64,
    },
    StackProbes {
        j: i64,
        c: i64,
        bytes: i64,
        store: bool,
        bb: i64,
    },
    StackAt {
        j: i64,
        off: i64,
        rt: i64,
        rt2: i64,
        bytes: i64,
        bb: i64,
        cut: i64,
    },
    TableJump {
        j: i64,
        link: bool,
    },
    DisplacedTableJump {
        j: i64,
        n: i64,
        link: bool,
    },
    ShiftThrough {
        j: i64,
        k: i64,
        rt: i64,
        rt2: i64,
        bytes: i64,
        bb: i64,
        cut: i64,
    },
    ByteSwitch {
        j: i64,
        n: i64,
        t: i64,
        k: i64,
        bb: i64,
    },
}

/// compose.rs `needs_cut`.
fn needs_cut(need: i64, cut: i64) -> bool {
    need == 31 || need == cut
}

/// compose.rs `after_cut`.
fn after_cut(cut: i64, r: i64) -> i64 {
    if r == cut { 31 } else { cut }
}

impl Desc {
    /// compose.rs `iface_ok`.
    fn takes(&self, base: i64, cut: i64) -> bool {
        match *self {
            Desc::Register { bb, cut: c, .. }
            | Desc::Either { bb, cut: c, .. }
            | Desc::Branch { bb, cut: c, .. }
            | Desc::Frame { bb, cut: c, .. }
            | Desc::StackCut { bb, cut: c, .. }
            | Desc::StackStep { bb, cut: c, .. }
            | Desc::StackVia { bb, cut: c, .. }
            | Desc::StackAt { bb, cut: c, .. }
            | Desc::Probes { bb, from: c, .. }
            | Desc::Resume { bb, cut: c, .. } => bb == base && needs_cut(c, cut),
            Desc::Through { bb, cut: c, .. }
            | Desc::StackMove { bb, cut: c, .. }
            | Desc::ShiftThrough { bb, cut: c, .. } => bb == base && c == cut,
            Desc::TableJump { .. } => base == 24 && cut == 23,
            Desc::Cut { bb, .. }
            | Desc::Own { bb, .. }
            | Desc::Mark { bb, .. }
            | Desc::StackAccess { bb, .. }
            | Desc::StackProbes { bb, .. }
            | Desc::ByteSwitch { bb, .. } => bb == base,
            Desc::Exit { .. } | Desc::DisplacedTableJump { .. } => base == 24,
            Desc::Call { .. } | Desc::Stop { .. } => true,
        }
    }

    fn entry(&self) -> i64 {
        match *self {
            Desc::Register { j, .. }
            | Desc::Cut { j, .. }
            | Desc::Either { j, .. }
            | Desc::Branch { j, .. }
            | Desc::Through { j, .. }
            | Desc::Own { j, .. }
            | Desc::Mark { j, .. }
            | Desc::Probes { j, .. }
            | Desc::Exit { j, .. }
            | Desc::Call { j, .. }
            | Desc::Resume { j, .. }
            | Desc::Frame { j, .. }
            | Desc::Stop { j }
            | Desc::StackCut { j, .. }
            | Desc::StackMove { j, .. }
            | Desc::StackStep { j, .. }
            | Desc::StackAccess { j, .. }
            | Desc::StackVia { j, .. }
            | Desc::StackProbes { j, .. }
            | Desc::StackAt { j, .. }
            | Desc::TableJump { j, .. }
            | Desc::DisplacedTableJump { j, .. }
            | Desc::ShiftThrough { j, .. }
            | Desc::ByteSwitch { j, .. } => j,
        }
    }

    /// The Verus expression.
    fn verus(&self) -> String {
        match *self {
            Desc::Register { j, rd, sp, bb, cut } => {
                format!("Desc::Register {{ j: {j}, rd: {rd}, sp: {sp}, bb: {bb}, cut: {cut} }}")
            }
            Desc::Cut { j, n, c, bb } => {
                format!("Desc::Cut {{ j: {j}, n: {n}, c: {c}, bb: {bb} }}")
            }
            Desc::Either { j, by, bb, cut } => {
                format!("Desc::Either {{ j: {j}, by: {by}, bb: {bb}, cut: {cut} }}")
            }
            Desc::Branch { j, by, bb, cut } => {
                format!("Desc::Branch {{ j: {j}, by: {by}, bb: {bb}, cut: {cut} }}")
            }
            Desc::Through {
                j,
                rt,
                rt2,
                back,
                off,
                bytes,
                bb,
                cut,
            } => format!(
                "Desc::Through {{ j: {j}, rt: {rt}, rt2: {rt2}, back: {back}, off: {off}, bytes: {bytes}, bb: {bb}, cut: {cut} }}"
            ),
            Desc::Own {
                j,
                n,
                rt,
                rt2,
                bytes,
                bb,
            } => format!(
                "Desc::Own {{ j: {j}, n: {n}, rt: {rt}, rt2: {rt2}, bytes: {bytes}, bb: {bb} }}"
            ),
            Desc::Mark { j, bb, c } => format!("Desc::Mark {{ j: {j}, bb: {bb}, c: {c} }}"),
            Desc::Probes {
                j,
                c,
                from,
                off,
                bytes,
                store,
                bb,
            } => format!(
                "Desc::Probes {{ j: {j}, c: {c}, from: {from}, off: {off}, bytes: {bytes}, store: {store}, bb: {bb} }}"
            ),
            Desc::Exit { j, guest } => format!("Desc::Exit {{ j: {j}, guest: {guest:#x} }}"),
            Desc::Call { j, code } => format!("Desc::Call {{ j: {j}, code: {code} }}"),
            Desc::Resume { j, code, bb, cut } => {
                format!("Desc::Resume {{ j: {j}, code: {code}, bb: {bb}, cut: {cut} }}")
            }
            Desc::Frame {
                j,
                word,
                rt,
                off,
                moves,
                bb,
                bb2,
                cut,
            } => format!(
                "Desc::Frame {{ j: {j}, f: FrameAccess {{ word: {word:#010x}u32, rt: {rt}, off: {off}, moves: {moves} }}, bb: {bb}, bb2: {bb2}, cut: {cut} }}"
            ),
            Desc::Stop { j } => format!("Desc::Stop {{ j: {j} }}"),
            Desc::StackCut { j, n, bb, cut } => {
                format!("Desc::StackCut {{ j: {j}, n: {n}, bb: {bb}, cut: {cut} }}")
            }
            Desc::StackMove { j, bb, cut } => {
                format!("Desc::StackMove {{ j: {j}, bb: {bb}, cut: {cut} }}")
            }
            Desc::StackStep { j, k, off, bb, cut } => {
                format!("Desc::StackStep {{ j: {j}, k: {k}, off: {off}, bb: {bb}, cut: {cut} }}")
            }
            Desc::StackAccess {
                j,
                rt,
                rt2,
                off,
                moves,
                bytes,
                bb,
            } => format!(
                "Desc::StackAccess {{ j: {j}, rt: {rt}, rt2: {rt2}, off: {off}, moves: {moves}, bytes: {bytes}, bb: {bb} }}"
            ),
            Desc::StackVia {
                j,
                rt,
                rt2,
                bytes,
                bb,
                cut,
            } => format!(
                "Desc::StackVia {{ j: {j}, rt: {rt}, rt2: {rt2}, bytes: {bytes}, bb: {bb}, cut: {cut} }}"
            ),
            Desc::StackProbes {
                j,
                c,
                bytes,
                store,
                bb,
            } => format!(
                "Desc::StackProbes {{ j: {j}, c: {c}, bytes: {bytes}, store: {store}, bb: {bb} }}"
            ),
            Desc::StackAt {
                j,
                off,
                rt,
                rt2,
                bytes,
                bb,
                cut,
            } => format!(
                "Desc::StackAt {{ j: {j}, off: {off}, rt: {rt}, rt2: {rt2}, bytes: {bytes}, bb: {bb}, cut: {cut} }}"
            ),
            Desc::TableJump { j, link } => format!("Desc::TableJump {{ j: {j}, link: {link} }}"),
            Desc::DisplacedTableJump { j, n, link } => {
                format!("Desc::DisplacedTableJump {{ j: {j}, n: {n}, link: {link} }}")
            }
            Desc::ShiftThrough {
                j,
                k,
                rt,
                rt2,
                bytes,
                bb,
                cut,
            } => format!(
                "Desc::ShiftThrough {{ j: {j}, k: {k}, rt: {rt}, rt2: {rt2}, bytes: {bytes}, bb: {bb}, cut: {cut} }}"
            ),
            Desc::ByteSwitch { j, n, t, k, bb } => {
                format!("Desc::ByteSwitch {{ j: {j}, n: {n}, t: {t}, k: {k}, bb: {bb} }}")
            }
        }
    }
}

/// compose.rs `base_ok`.
fn base_ok(bb: i64) -> bool {
    (0..31).contains(&bb) && bb != 23 && bb != 28
}

/// compose.rs `reg_ok`.
fn reg_ok(r: i64, bb: i64) -> bool {
    (0..32).contains(&r) && r != bb && r != 28
}

/// compose.rs `base_ok` (`0 <= bb < 31`, not x23, not the frame's x28) and `reg_ok` (`0 <= r < 32`, not the base, not
/// x28) at each bound and each excluded register.
#[test]
fn base_ok_and_reg_ok_are_compose_rs() {
    for bb in [0, 22, 24, 27, 29, 30] {
        assert!(base_ok(bb), "{bb}");
    }
    for bb in [-1, 23, 28, 31] {
        assert!(!base_ok(bb), "{bb}");
    }
    for r in [0, 23, 30, 31] {
        assert!(reg_ok(r, 24), "{r}");
    }
    for (r, bb) in [(-1, 24), (32, 24), (24, 24), (0, 0), (28, 24)] {
        assert!(!reg_ok(r, bb), "{r} {bb}");
    }
}

fn table(displaced: bool) -> u64 {
    if displaced {
        1 << 46
    } else {
        (1 << 46) + (u64::from(SLOT) << SLOT_BITS) * 4
    }
}

fn exit_words(slot: u64) -> [u32; 4] {
    let half = |k: u32| (((slot >> (16 * k)) & 0xffff) as u32) << 5;
    [
        0xd280_0000 + half(0) + 23,
        0xf280_0000 + (1 << 21) + half(1) + 23,
        0xf280_0000 + (2 << 21) + half(2) + 23,
        0xd61f_02e0,
    ]
}

fn b_by(by: i64) -> u32 {
    (0x1400_0000 + if by >= 0 { by / 4 } else { 0x400_0000 + by / 4 }) as u32
}

/// compose.rs `add_cut_into`: `add xc, xbb, wN, uxtw` (c 31: `add sp, ...`, compose.rs `add_sp_cut`).
fn add_cut_into(n: i64, bb: i64, c: i64) -> u32 {
    0x8b20_4000 + ((n as u32) << 16) + ((bb as u32) << 5) + c as u32
}

/// compose.rs `mov_sp_from`, `STACK_TO_X23`.
fn mov_sp_from(c: i64) -> u32 {
    0x9100_001f + ((c as u32) << 5)
}

const STACK_TO_X23: u32 = 0x9100_03f7;

/// branch.rs `UBFIZ_X23`, `BFXIL_X23`, `EOR_X23_TABLE`, copy.rs `BR_X23`.
const UBFIZ_X23: u32 = 0xd37e_aef7;
const BFXIL_X23: u32 = 0xb342_0ef7;
const EOR_X23_TABLE: u32 = 0xd252_02f7;
const BR_X23: u32 = 0xd61f_02e0;
/// compose.rs `ADR_X23_12` and `add_x23_index`: `adr x23, #12`, `add x23, x23, xT, uxtx #2`.
const ADR_X23_12: u32 = 0x1000_0077;

fn add_x23_index(t: i64) -> u32 {
    0x8b20_6af7 + ((t as u32) << 16)
}

/// branch.rs `ubfiz_x23`: `ubfiz x23, xN, #2, #32` (31: the zero register).
fn ubfiz_x23(n: i64) -> u32 {
    0xd37e_7c17 + ((n as u32) << 5)
}

/// compose.rs `shift_word`: `add xc, xc, #k`, or `sub xc, xc, #-k`.
fn shift_word(c: i64, k: i64) -> u32 {
    let c = c as u32;
    if k >= 0 {
        0x9100_0000 | ((k as u32) << 10) | (c << 5) | c
    } else {
        0xd100_0000 | (((-k) as u32) << 10) | (c << 5) | c
    }
}

/// branch.rs `jump`'s words without the count and its way to the floor: the `cbnz` going `by` bytes.
fn jump_words(n: u32, by: i64) -> [u32; 7] {
    [
        0xd360_dc17 + (n << 5),
        0xb500_0017 + (((by / 4) as u32) << 5),
        0x8b20_4317 + (n << 16),
        0xd37e_aef7,
        0xb342_0ef7,
        0xd252_02f7,
        0xd61f_02e0,
    ]
}

/// branch.rs `displaced_jump`'s words without the count and its way to the floor: the `cbnz` going `by` bytes.
fn displaced_jump_words(n: u32, by: i64) -> [u32; 6] {
    [
        0xd360_dc17 + (n << 5),
        0xb500_0017 + (((by / 4) as u32) << 5),
        0xd37e_7c17 + (n << 5),
        0xb342_0ef7,
        0xd252_02f7,
        0xd61f_02e0,
    ]
}

/// The fields of an instruction word, at the bits Arm's encoding diagrams give them: Rd or Rt (4 to 0), Rn (9 to 5),
/// Rm (20 to 16), imm12 (21 to 10), imm16 (20 to 5).
fn rd_of(w: u32) -> i64 {
    i64::from(w & 31)
}
fn rn_of(w: u32) -> i64 {
    i64::from((w >> 5) & 31)
}
fn rm_of(w: u32) -> i64 {
    i64::from((w >> 16) & 31)
}
fn imm12_of(w: u32) -> i64 {
    i64::from((w >> 10) & 0xfff)
}
fn imm16_of(w: u32) -> u64 {
    u64::from((w >> 5) & 0xffff)
}

/// Each field is read whole from its bits and from nothing else: a word holding all ones in the field alone reads all
/// ones, and a word holding all ones but there reads 0.
#[test]
fn the_fields_are_the_encoding_s_bits() {
    let field = |low: u32, width: u32| ((1u32 << width) - 1) << low;
    for (read, low, width) in [
        (rd_of as fn(u32) -> i64, 0, 5),
        (rn_of, 5, 5),
        (rm_of, 16, 5),
        (imm12_of, 10, 12),
    ] {
        assert_eq!(read(field(low, width)), (1 << width) - 1, "bits {low} on");
        assert_eq!(read(!field(low, width)), 0, "bits {low} off");
    }
    assert_eq!(imm16_of(field(5, 16)), 0xffff);
    assert_eq!(imm16_of(!field(5, 16)), 0);
}

/// compose.rs `movx_c`: `movz xc, #off`, or `movn xc, #-off-1`; the offset it writes, if it is one.
fn movx_c(c: i64, off: i64) -> u32 {
    if off >= 0 {
        0xd280_0000 + ((off as u32) << 5) + c as u32
    } else {
        0x9280_0000 + (((-off - 1) as u32) << 5) + c as u32
    }
}

fn movx_off(word: u32) -> Option<i64> {
    let k = imm16_of(word) as i64;
    match word & 0xffe0_0000 {
        0xd280_0000 => Some(k),
        0x9280_0000 => Some(-k - 1),
        _ => None,
    }
}

/// The offset a move writes (MOVZ and MOVN, 64 bits, C6.2.239 and C6.2.237: sf, opc, 100101 and hw 00 in bits 31 to
/// 21): `movz x23, #8` (0xd280_0117) writes 8 and `movn x23, #8` (0x9280_0117) -9; with bit 30 changed each is the
/// other, and with any other of bits 31 to 21 changed neither is a move of an offset.
#[test]
fn a_move_s_offset_is_read_from_movz_and_movn_alone() {
    assert_eq!(movx_off(0xd280_0117), Some(8));
    assert_eq!(movx_off(0x9280_0117), Some(-9));
    for word in [0xd280_0117u32, 0x9280_0117] {
        for w in [one_bit_apart(word, 21, 29), one_bit_apart(word, 31, 31)].concat() {
            assert_eq!(movx_off(w), None, "{w:#x}");
        }
    }
}

/// compose.rs `add_from_c`: `add xc, xfrom, xc` (31: the stack pointer).
fn add_from_c(c: i64, from: i64) -> u32 {
    0x8b20_6000 + ((c as u32) << 16) + ((from as u32) << 5) + c as u32
}

/// compose.rs `stack_probes_words`: `mov xc, sp`, then the probes.
fn stack_probes_words(c: i64, bytes: i64, store: bool) -> Vec<u32> {
    [vec![0x9100_03e0 + c as u32], probe_words(c, bytes, store)].concat()
}

/// compose.rs `through_cut`.
fn through_cut(cut: i64, rt: i64, rt2: i64, back: bool) -> i64 {
    if back {
        31
    } else {
        after_cut(after_cut(cut, rt), rt2)
    }
}

/// branch.rs `resumes`: FloatBefore, FloatAfter and LastTarget, as the floor's entries number them.
fn resumes(code: i64) -> bool {
    code == 3 || code == 4 || code == 8
}

/// branch.rs `floor_call` of `floor_entry(code)`.
fn floor_call(code: u64) -> [u32; 5] {
    floor_call_at(FLOOR_PAGE + 16 * code)
}

/// branch.rs `floor_call`.
fn floor_call_at(entry: u64) -> [u32; 5] {
    let half = |k: u32| (((entry >> (16 * k)) & 0xffff) as u32) << 5;
    [
        0xf900_2f9e,
        0xd280_001e + half(0),
        0xf280_001e + (1 << 21) + half(1),
        0xf280_001e + (2 << 21) + half(2),
        0xd63f_03c0,
    ]
}

/// compose.rs `probes_words`.
fn probes_words(c: i64, from: i64, off: i64, bytes: i64, store: bool) -> Vec<u32> {
    [
        vec![movx_c(c, off), add_from_c(c, from)],
        probe_words(c, bytes, store),
    ]
    .concat()
}

/// The probes both of compose.rs `probes_words` and `stack_probes_words` end with: `strb wzr, [xc]`, `add xc, xc,
/// #bytes-1`, `strb wzr, [xc]`; or `ldrb wzr, [xc]`, `ldrb wzr, [xc, #bytes-1]`.
fn probe_words(c: i64, bytes: i64, store: bool) -> Vec<u32> {
    let k = ((bytes - 1) as u32) << 10;
    let c = c as u32;
    if store {
        vec![
            0x383f_001f + (c << 5),
            0x9100_0000 + k + (c << 5) + c,
            0x383f_001f + (c << 5),
        ]
    } else {
        vec![0x3940_001f + (c << 5), 0x3940_001f + k + (c << 5)]
    }
}

/// The general registers `writes` writes (x0 to x30), and whether it writes the stack pointer: of a register-only
/// word, which may (a stack step, a stack cut), or of an access's loads, which decode.rs never gives it.
fn general(writes: &[(Reg, Made)]) -> (Vec<i64>, bool) {
    let mut regs = Vec::new();
    let mut sp = false;
    for (reg, _) in writes {
        match reg {
            Reg::X(r) => regs.push(i64::from(*r)),
            Reg::Sp => sp = true,
        }
    }
    (regs, sp)
}

/// The one or two general registers an access loads (31 for none).
fn loaded(loads: &[(Reg, Made)]) -> Option<(i64, i64)> {
    match general(loads) {
        (regs, false) => match regs.as_slice() {
            [] => Some((31, 31)),
            [r] => Some((*r, 31)),
            [r, s] => Some((*r, *s)),
            _ => None,
        },
        (_, true) => None,
    }
}

/// Finds the description of `words` (compose.rs `described`): the blocks entered from the first word with the base in
/// x24 and no cut, each place a block goes on to described in turn. `Err` names the first word no block kind describes.
fn describe(words: &[u32], displaced: bool) -> Result<Vec<Desc>, String> {
    describe_with(words, displaced, &decode)
}

/// [`describe`] with what each word does taken from `decode`, so that a test can hand it a meaning no word has today.
fn describe_with(
    words: &[u32],
    displaced: bool,
    decode: &dyn Fn(u32) -> Step,
) -> Result<Vec<Desc>, String> {
    let len = words.len() as i64;
    let mut descs: Vec<Desc> = Vec::new();
    let mut todo: Vec<(i64, i64, i64)> = vec![(0, 24, 31)];
    let mut seen = BTreeSet::new();
    let at = |i: i64| -> Option<u32> { (0..len).contains(&i).then(|| words[i as usize]) };
    let holds =
        |j: i64, w: &[u32]| -> bool { (0..w.len()).all(|k| at(j + k as i64) == Some(w[k])) };
    while let Some((j, bb, cut)) = todo.pop() {
        if !seen.insert((j, bb, cut)) || descs.iter().any(|d| d.entry() == j && d.takes(bb, cut)) {
            continue;
        }
        let Some(word) = at(j) else {
            return Err(format!("word {j} outside the piece"));
        };
        let mut next = |d: Desc, goes: &[(i64, i64, i64)]| {
            descs.push(d);
            todo.extend_from_slice(goes);
        };
        // The exit, which hands on the base in x24: the guest address its first three words' halves name, then its
        // four words checked whole.
        let t = table(displaced);
        if let (Some(w1), Some(w2)) = (at(j + 1), at(j + 2))
            && let Some(guest) = (imm16_of(word) + (imm16_of(w1) << 16) + (imm16_of(w2) << 32))
                .checked_sub(t)
                .map(|o| (o / 4) as i64 - 4)
            && (0..(1 << 32) - 4).contains(&guest)
            && holds(j, &exit_words(t + 4 * (guest as u64 + 4)))
        {
            if bb != 24 {
                return Err(format!("word {j}: an exit with the base in x{bb}"));
            }
            next(Desc::Exit { j, guest }, &[]);
            continue;
        }
        // The mark.
        let c = rd_of(word);
        if base_ok(bb)
            && c != bb
            && c != 28
            && c < 31
            && holds(
                j,
                &[
                    0xd260_0000 + ((bb as u32) << 5) + c as u32,
                    0x397f_fc1f + ((c as u32) << 5),
                    0,
                ],
            )
        {
            next(Desc::Mark { j, bb, c }, &[]);
            continue;
        }
        // The floor call: the code its entry's low half names (the floor page's is zero), then its five words checked
        // whole.
        if let Some(code) = at(j + 1).map(|w1| imm16_of(w1) / 16)
            && code < 256
            && holds(j, &floor_call(code))
        {
            let code = code as i64;
            // The executor goes on from these in the middle of the piece (branch.rs `resumes`): the call returns to
            // its next word, the base and the cut kept but x30 (a call at the piece's end has no next word, which the
            // walk then refuses).
            if resumes(code) {
                if !(base_ok(bb) && bb != 30) {
                    return Err(format!(
                        "word {j}: a call the floor returns from, the base in x{bb}"
                    ));
                }
                next(
                    Desc::Resume { j, code, bb, cut },
                    &[(j + 5, bb, after_cut(cut, 30))],
                );
            } else {
                next(Desc::Call { j, code }, &[]);
            }
            continue;
        }
        if !base_ok(bb) {
            return Err(format!("word {j}: base in x{bb}"));
        }
        // The probes, through the cut or the stack pointer.
        let c = rd_of(word);
        if let Some(off) = movx_off(word)
            && (0..31).contains(&c)
            && c != bb
            && c != 28
            && off >= -0x400
            && let (Some(w1), Some(w3)) = (at(j + 1), at(j + 3))
        {
            // The base is the second word's; the probes' size is in the fourth word of either kind; the words that
            // hold tell a store's five from a load's four.
            let from = rn_of(w1);
            let bytes = imm12_of(w3) + 1;
            let store = holds(j, &probes_words(c, from, off, bytes, true));
            let length = if store { 5 } else { 4 };
            if c != from
                && needs_cut(from, cut)
                && (from != 31 || !displaced)
                && off + bytes <= 0x1_0000
                && (store || holds(j, &probes_words(c, from, off, bytes, false)))
            {
                next(
                    Desc::Probes {
                        j,
                        c,
                        from,
                        off,
                        bytes,
                        store,
                        bb,
                    },
                    &[(j + length, bb, from)],
                );
                continue;
            }
        }
        // A cut, of a register or of the stack pointer.
        let (n, rn, rd) = (rm_of(word), rn_of(word), rd_of(word));
        // (A block that goes on past the piece's last word is refused where it goes on: `at` finds no word there.)
        if rn == bb && word == add_cut_into(n, bb, rd) {
            if rd == 31 {
                if n < 31 {
                    next(Desc::StackCut { j, n, bb, cut }, &[(j + 1, bb, cut)]);
                    continue;
                }
            } else if rd != bb && rd != 28 {
                next(Desc::Cut { j, n, c: rd, bb }, &[(j + 1, bb, rd)]);
                continue;
            }
        }
        // The jump's last words, through the slot table: from the cut in x23, or displaced from xN's low word.
        // With a `blr`, three words writing x30 alone come before the `br x23`.
        let link = (3..6).all(|k| {
            matches!(at(j + k).map(decode), Some(Step::Plain(w)) if matches!(w.as_slice(), [(Reg::X(30), _)]))
        }) && at(j + 6) == Some(BR_X23);
        let tail = |first: u32| -> Option<bool> {
            if !holds(j, &[first, BFXIL_X23, EOR_X23_TABLE]) {
                None
            } else if at(j + 3) == Some(BR_X23) {
                Some(false)
            } else if link {
                Some(true)
            } else {
                None
            }
        };
        if bb == 24
            && cut == 23
            && !displaced
            && let Some(link) = tail(UBFIZ_X23)
        {
            next(Desc::TableJump { j, link }, &[]);
            continue;
        }
        if bb == 24
            && displaced
            && word & 0xffff_fc1f == ubfiz_x23(0)
            && let Some(link) = tail(word)
        {
            let n = rn_of(word);
            next(Desc::DisplacedTableJump { j, n, link }, &[]);
            continue;
        }
        // An access through the cut moved by a constant. compose.rs's `cut != frame_register()` needs no test here: no
        // block hands x28 on as the cut (Cut refuses it, and every other block hands on 31, the cut it was given or a
        // `from` that `needs_cut` allows only as 31 or the cut). The word is `shift_word`'s, so it adds to the cut itself.
        if cut != bb
            && let Step::Plain(writes) = decode(word)
            && let [(Reg::X(_), Made::AddConstant(Source::Reg(Reg::X(_)), k))] = writes.as_slice()
            && word == shift_word(cut, *k)
            && let Some(Step::Access(access)) = at(j + 1).map(decode)
            && access.base == Base::Reg(Source::Reg(Reg::X(cut as u8)))
            && access.offset == Offset::Constant(0, 0)
            && access.moved.is_none()
            && let Some((rt, rt2)) = loaded(&access.loads)
            && reg_ok(rt, bb)
            && reg_ok(rt2, bb)
            // -0x1_0000 <= k (compose.rs): the word is `shift_word`'s, whose immediate is at most 4095.
            && access.bytes >= 1
            && *k + access.bytes as i64 <= 0x1_0000
        {
            next(
                Desc::ShiftThrough {
                    j,
                    k: *k,
                    rt,
                    rt2,
                    bytes: access.bytes as i64,
                    bb,
                    cut,
                },
                &[(j + 2, bb, 31)],
            );
            continue;
        }
        // The stack pointer moved from the cut.
        if cut < 31 && word == mov_sp_from(cut) {
            next(Desc::StackMove { j, bb, cut }, &[(j + 1, bb, cut)]);
            continue;
        }
        // The probes of the first and last byte at the stack pointer.
        if !displaced
            && c < 31
            && c != bb
            && c != 28
            && let Some(w2) = at(j + 2)
        {
            // The probes' size is in the third word of either kind; the words that hold tell a store's four from a
            // load's three.
            let bytes = imm12_of(w2) + 1;
            let store = holds(j, &stack_probes_words(c, bytes, true));
            let length = if store { 4 } else { 3 };
            if store || holds(j, &stack_probes_words(c, bytes, false)) {
                next(
                    Desc::StackProbes {
                        j,
                        c,
                        bytes,
                        store,
                        bb,
                    },
                    &[(j + length, bb, 31)],
                );
                continue;
            }
        }
        // An access at the stack pointer plus an offset made in x23.
        if !displaced
            && cut != 23
            && let Some(off) = movx_off(word)
            && c == 23
            && off >= -0x400
            && at(j + 1) == Some(add_from_c(23, 31))
            && let Some(Step::Access(access)) = at(j + 2).map(decode)
            && access.base == Base::Reg(Source::Reg(Reg::X(23)))
            && access.offset == Offset::Constant(0, 0)
            && access.moved.is_none()
            && let Some((rt, rt2)) = loaded(&access.loads)
            && reg_ok(rt, bb)
            && reg_ok(rt2, bb)
            && (cut == 31 || (rt != cut && rt2 != cut))
            && access.bytes >= 1
            && off + access.bytes as i64 <= 0x1_0000
        {
            next(
                Desc::StackAt {
                    j,
                    off,
                    rt,
                    rt2,
                    bytes: access.bytes as i64,
                    bb,
                    cut,
                },
                &[(j + 3, bb, cut)],
            );
            continue;
        }
        // An access through a copy of the stack pointer.
        if !displaced
            && word == STACK_TO_X23
            && cut != 23
            && let Some(Step::Access(access)) = at(j + 1).map(decode)
            && access.base == Base::Reg(Source::Reg(Reg::X(23)))
            && access.offset == Offset::Constant(0, 0)
            && let Some((rt, rt2)) = loaded(&access.loads)
            && reg_ok(rt, bb)
            && reg_ok(rt2, bb)
            && (cut == 31 || (rt != cut && rt2 != cut))
            && (1..=0x1_0000).contains(&(access.bytes as i64))
        {
            next(
                Desc::StackVia {
                    j,
                    rt,
                    rt2,
                    bytes: access.bytes as i64,
                    bb,
                    cut,
                },
                &[(j + 2, bb, cut)],
            );
            continue;
        }
        let step = decode(word);
        // A move of the base, or a frame access.
        if word & 0xffe0_ffe0 == 0xaa00_03e0 {
            let (t, from) = (rd_of(word), rm_of(word));
            if from == bb && base_ok(t) {
                let d = Desc::Frame {
                    j,
                    word,
                    rt: t,
                    off: from,
                    moves: true,
                    bb,
                    bb2: t,
                    cut,
                };
                next(d, &[(j + 1, t, after_cut(cut, t))]);
                continue;
            }
        }
        if let Step::Access(access) = &step
            && access.base == Base::Reg(Source::Reg(Reg::X(28)))
            && access.bytes == 8
            && access.moved.is_none()
            && let Offset::Constant(off, high) = access.offset
            && off == high
            && (0..=248).contains(&off)
            && let Some((rt, 31)) = loaded(&access.loads)
            && rt != 28
            && rt != bb
        {
            let rt = if access.write { 31 } else { rt };
            next(
                Desc::Frame {
                    j,
                    word,
                    rt,
                    off,
                    moves: false,
                    bb,
                    bb2: bb,
                    cut,
                },
                &[(j + 1, bb, after_cut(cut, rt))],
            );
            continue;
        }
        match step {
            Step::Plain(writes) => {
                let (regs, sp) = general(&writes);
                let rd = match regs.as_slice() {
                    [] => 31,
                    [r] => *r,
                    _ => return Err(format!("word {j} {word:#010x}: writes {writes:?}")),
                };
                if sp && !displaced {
                    // In the window the stack pointer moves only by a stack step and its probe, or by a cut.
                    if let [(Reg::Sp, Made::AddConstant(Source::Reg(Reg::Sp), k))] =
                        writes.as_slice()
                        && *k != 0
                        && (-0xf000..=0xf000).contains(k)
                        && let Some(Step::Access(probe)) = at(j + 1).map(decode)
                        && probe.base == Base::Reg(Source::Reg(Reg::Sp))
                        && let Offset::Constant(off, high) = probe.offset
                        && off == high
                        && (-0x400..=0x400).contains(&off)
                        && probe.bytes == 4
                        && probe.loads.is_empty()
                        && probe.moved.is_none()
                    {
                        next(
                            Desc::StackStep {
                                j,
                                k: *k,
                                off,
                                bb,
                                cut,
                            },
                            &[(j + 2, bb, cut)],
                        );
                        continue;
                    }
                    return Err(format!("word {j} {word:#010x}: writes sp {writes:?}"));
                }
                if !reg_ok(rd, bb) {
                    return Err(format!("word {j} {word:#010x}: writes x{rd}"));
                }
                next(
                    Desc::Register { j, rd, sp, bb, cut },
                    &[(j + 1, bb, after_cut(cut, rd))],
                );
            }
            Step::Branch {
                by,
                conditional: false,
                link: false,
            } => {
                next(Desc::Branch { j, by, bb, cut }, &[(j + by / 4, bb, cut)]);
            }
            Step::Branch {
                by, link: false, ..
            } => {
                next(
                    Desc::Either { j, by, bb, cut },
                    &[(j + 1, bb, cut), (j + by / 4, bb, cut)],
                );
            }
            Step::Leaves => next(Desc::Stop { j }, &[]),
            Step::Access(access) => {
                let Some((rt, rt2)) = loaded(&access.loads) else {
                    return Err(format!("word {j} {word:#010x}: loads {:?}", access.loads));
                };
                if !reg_ok(rt, bb) || !reg_ok(rt2, bb) {
                    return Err(format!("word {j} {word:#010x}: loads x{rt}, x{rt2}"));
                }
                let bytes = access.bytes as i64;
                // An index of the zero register adds nothing.
                let offset = match access.offset {
                    Offset::Index {
                        rm: Source::Zero, ..
                    } => Offset::Constant(0, 0),
                    other => other,
                };
                match (access.base, offset, access.moved) {
                    (Base::Reg(Source::Reg(Reg::X(b))), Offset::Constant(off, high), moved)
                        // As for the moved cut above, no block hands x28 on as the cut.
                        if i64::from(b) == cut
                            && cut != bb
                            && off == high
                            && off >= -0x1_0000
                            && bytes >= 1
                            && off + bytes <= 0x1_0000 =>
                    {
                        let back = moved.is_some();
                        next(
                            Desc::Through {
                                j,
                                rt,
                                rt2,
                                back,
                                off,
                                bytes,
                                bb,
                                cut,
                            },
                            &[(j + 1, bb, through_cut(cut, rt, rt2, back))],
                        );
                    }
                    (
                        Base::Reg(Source::Reg(Reg::X(b))),
                        Offset::Index {
                            rm: Source::Reg(Reg::X(n)),
                            extend: Extend::Unsigned(32),
                            shift: 0,
                        },
                        None,
                    ) if i64::from(b) == bb && (1..=16).contains(&bytes) => {
                        // A switch on the byte loaded: register-only words keeping it, the base and the frame, then
                        // `adr x23, #12`, `add x23, x23, xT, uxtx #2`, `br x23` and the table's 256 words.
                        let keeps = |w: u32| {
                            w != ADR_X23_12
                                && matches!(decode(w), Step::Plain(w) if {
                                    let (regs, sp) = general(&w);
                                    !sp && regs.iter().all(|&r| r != rt && r != bb && r != 28)
                                })
                        };
                        let k = words.iter().skip(j as usize + 1).take_while(|&&w| keeps(w)).count() as i64;
                        let p = j + k + 1;
                        if access.loads.as_slice() == [(Reg::X(rt as u8), Made::Range(0, 255))]
                            && rt != 23
                            && at(p) == Some(ADR_X23_12)
                            && at(p + 1) == Some(add_x23_index(rt))
                            && at(p + 2) == Some(BR_X23)
                        {
                            // compose.rs's `j + k + 4 + 256 <= len` needs no test: a table word past the piece is
                            // refused where it is entered.
                            let table: Vec<_> = (0..256).map(|v| (p + 3 + v, bb, 31)).collect();
                            let n = i64::from(n);
                            next(Desc::ByteSwitch { j, n, t: rt, k, bb }, &table);
                            continue;
                        }
                        next(
                            Desc::Own {
                                j,
                                n: i64::from(n),
                                rt,
                                rt2,
                                bytes,
                                bb,
                            },
                            &[(j + 1, bb, 31)],
                        );
                    }
                    (Base::Reg(Source::Reg(Reg::Sp)), Offset::Constant(off, high), moved)
                        if !displaced
                            && off == high
                            && off >= -0x400
                            && bytes >= 1
                            && off + bytes <= 0x1_0000 =>
                    {
                        let moves = match moved {
                            None => 0,
                            Some(Moved::By(v))
                                if (-0x400..=0x400).contains(&v) && (off == 0 || off == v) =>
                            {
                                v
                            }
                            other => {
                                return Err(format!(
                                    "word {j} {word:#010x}: the stack moved {other:?}"
                                ));
                            }
                        };
                        next(
                            Desc::StackAccess {
                                j,
                                rt,
                                rt2,
                                off,
                                moves,
                                bytes,
                                bb,
                            },
                            &[(j + 1, bb, 31)],
                        );
                    }
                    other => {
                        return Err(format!("word {j} {word:#010x}: access {other:?} cut {cut}"));
                    }
                }
            }
            other => return Err(format!("word {j} {word:#010x}: {other:?}")),
        }
    }
    // compose.rs asks the first block to be entered at the first word.
    descs.sort_by_key(|d| (d.entry() != 0, d.entry()));
    Ok(descs)
}

/// A pin line of compose.rs.
fn pin(name: &str, words: &[u32], descs: &[Desc], displaced: bool) -> String {
    let words: Vec<String> = words.iter().map(|w| format!("{w:#010x}u32")).collect();
    let descs: Vec<String> = descs.iter().map(Desc::verus).collect();
    format!(
        "proof fn pin_{name}() {{ assert(described(seq![{}], pin_at({displaced}), seq![{}])) by (compute); }}",
        words.join(", "),
        descs.join(", ")
    )
}

/// The guest code of each pin: `str x2, [x1]` in a tested loop; `ldr x2, [x1], #8` and `str x2, [x1], #8` in a loop;
/// a line ending in `br x30`; stand-ins for x24 in a line; offsets of 4096 and more; and one word for each block kind
/// the stack, the pairs and the displaced jump add (`sub sp, sp, #16`, `add sp, sp, #16`, `ldp x29, x30, [sp], #16`,
/// `stp x29, x30, [sp, #-16]!`, `mov sp, x0`, `ld4 {..}, [sp]`, `st4 {..}, [sp], x3`, `ldnp s12, s12, [sp, #-208]`,
/// `st1 {..}, [sp], #24`, `casp x8, x9, ..., [x25]`, `stxp w15, w9, w13, [x5]`, `stnp w6, w2, [x7, #-100]`, displaced
/// `ldp d1, d1, [x20], #-280`, `br x7` and `mov sp, x0`); and for the table jump and the moved cut, `br x28`, `blr x30`,
/// `ret xzr`, displaced `br xzr` and `blr x28`, `ldnp d1, d1, [x13, #-312]` and displaced `ldp d22, d22, [x7, #-328]`.
fn pinned() -> Vec<(&'static str, Vec<u32>, LookAhead, bool)> {
    let tested = |a: u32| vec![a, 0xf100_0400, 0x54ff_ffc1, 0xd61f_03c0];
    let line = |a: u32| vec![a, 0xd61f_03c0];
    vec![
        ("self_branch", vec![0x1400_0000], LookAhead::None, false),
        (
            "self_branch_displaced",
            vec![0x1400_0000],
            LookAhead::None,
            true,
        ),
        // look_ahead.rs's loops before the look in the code: `add x1, x1, #1; subs x0, x0, #1; b.ne .-8; br x30` and
        // `ldr x2, [x1]; subs x0, x0, #1; b.ne .-8; br x30`.
        (
            "counted_loop",
            vec![0x9100_0421, 0xf100_0400, 0x54ff_ffc1, 0xd61f_03c0],
            LookAhead::Full,
            false,
        ),
        (
            "counted_loop_displaced",
            vec![0x9100_0421, 0xf100_0400, 0x54ff_ffc1, 0xd61f_03c0],
            LookAhead::Full,
            true,
        ),
        (
            "tested_loop",
            vec![0xf940_0022, 0xf100_0400, 0x54ff_ffc1, 0xd61f_03c0],
            LookAhead::Full,
            false,
        ),
        (
            "tested_loop_displaced",
            vec![0xf940_0022, 0xf100_0400, 0x54ff_ffc1, 0xd61f_03c0],
            LookAhead::Full,
            true,
        ),
        (
            "store_tested_loop",
            tested(0xf900_0022),
            LookAhead::Full,
            false,
        ),
        (
            "post_load_loop",
            tested(0xf840_8422),
            LookAhead::Full,
            false,
        ),
        (
            "post_store_loop",
            tested(0xf800_8422),
            LookAhead::Full,
            false,
        ),
        (
            "post_load_line",
            tested(0xf840_8422),
            LookAhead::Bounded(2),
            false,
        ),
        (
            "line_to_jump",
            vec![0x9100_0400, 0xd61f_03c0],
            LookAhead::Bounded(2),
            false,
        ),
        (
            "stand_in_add_line",
            vec![0x9100_0718, 0x9100_0400, 0xd61f_03c0],
            LookAhead::Bounded(2),
            false,
        ),
        (
            "stand_in_load_line",
            vec![0xf940_0302, 0x9100_0442, 0xd61f_03c0],
            LookAhead::Bounded(2),
            false,
        ),
        (
            "load_4096",
            vec![0xf948_0022, 0xd61f_03c0],
            LookAhead::None,
            false,
        ),
        (
            "store_4096",
            vec![0xf908_0022, 0xd61f_03c0],
            LookAhead::None,
            false,
        ),
        (
            "load_32760",
            vec![0xf97f_fc22, 0xd61f_03c0],
            LookAhead::None,
            false,
        ),
        (
            "load_word_4096",
            vec![0xb950_0022, 0xd61f_03c0],
            LookAhead::None,
            false,
        ),
        (
            "load_byte_4095",
            vec![0x397f_fc22, 0xd61f_03c0],
            LookAhead::None,
            false,
        ),
        (
            "load_4096_to_jump",
            vec![0xf948_0022, 0xd61f_03c0],
            LookAhead::Bounded(2),
            false,
        ),
        (
            "store_tested_loop_displaced",
            tested(0xf900_0022),
            LookAhead::Full,
            true,
        ),
        ("stack_step", line(0xd100_43ff), LookAhead::None, false),
        ("stack_step_up", line(0x9100_43ff), LookAhead::None, false),
        ("stack_pair_post", line(0xa8c1_7bfd), LookAhead::None, false),
        ("stack_pair_pre", line(0xa9bf_7bfd), LookAhead::None, false),
        ("stack_cut", line(0x9100_001f), LookAhead::None, false),
        ("stack_structure", line(0x4c40_03ec), LookAhead::None, false),
        (
            "stack_post_register",
            line(0x4c83_0bf3),
            LookAhead::None,
            false,
        ),
        ("stack_at", line(0x2c66_33ec), LookAhead::None, false),
        (
            "stack_short_probes",
            line(0x0c9f_67ff),
            LookAhead::None,
            false,
        ),
        (
            "pair_through_cut",
            line(0x4828_7f20),
            LookAhead::None,
            false,
        ),
        ("cut_into_x29", line(0x882f_34a9), LookAhead::None, false),
        ("negative_probes", line(0x2833_88e6), LookAhead::None, false),
        ("same_displaced", line(0x6cee_8681), LookAhead::None, true),
        ("jump_displaced", line(0xd61f_00e0), LookAhead::None, true),
        (
            "stack_cut_displaced",
            line(0x9100_001f),
            LookAhead::None,
            true,
        ),
        ("jump_frame", vec![0xd61f_0380], LookAhead::None, false),
        ("call_link", vec![0xd63f_03c0], LookAhead::None, false),
        ("return_zero", vec![0xd65f_03e0], LookAhead::None, false),
        (
            "jump_zero_displaced",
            vec![0xd61f_03e0],
            LookAhead::None,
            true,
        ),
        (
            "call_frame_displaced",
            vec![0xd63f_0380],
            LookAhead::None,
            true,
        ),
        ("shift_through", vec![0x6c6c_85a1], LookAhead::None, false),
        (
            "shift_through_displaced",
            vec![0x6d6b_d8f6],
            LookAhead::None,
            true,
        ),
    ]
}

#[test]
fn every_pin_of_the_composition_is_what_the_translator_emits_described() {
    let lines: Vec<&str> = COMPOSE
        .lines()
        .filter(|l| l.starts_with("proof fn pin_"))
        .collect();
    let made: Vec<String> = pinned()
        .iter()
        .map(|(name, code, look_ahead, displaced)| {
            let words = translated(code, *look_ahead, *displaced)
                .unwrap_or_else(|| panic!("{name} translates"));
            let descs = describe(&words, *displaced).unwrap_or_else(|e| panic!("{name}: {e}"));
            pin(name, &words, &descs, *displaced)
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

/// What an access loads, as the blocks name it: none, one or a pair of general registers; a load of the stack pointer
/// (which decode.rs never gives, but `Reg` can hold) or of more than two registers is refused, by hand-written input.
#[test]
fn loaded_takes_up_to_a_pair_of_general_registers() {
    let x = |r: u8| (Reg::X(r), Made::Unknown);
    assert_eq!(loaded(&[]), Some((31, 31)));
    assert_eq!(loaded(&[x(3)]), Some((3, 31)));
    assert_eq!(loaded(&[x(3), x(30)]), Some((3, 30)));
    assert_eq!(loaded(&[x(0), x(1), x(2)]), None);
    assert_eq!(loaded(&[(Reg::Sp, Made::Unknown)]), None);
    assert_eq!(loaded(&[x(0), (Reg::Sp, Made::Unknown)]), None);
}

/// The words this file builds are Arm's encodings (GNU as 2.44 for aarch64, by hand; the translator's own forms where
/// it picks another: `add x15, x23, x15` extended, `mov x23, x23` as `add #0`).
#[test]
fn the_word_builders_are_the_arm_encodings() {
    assert_eq!(
        exit_words(0x2_0003_0004),
        [0xd280_0097, 0xf2a0_0077, 0xf2c0_0057, 0xd61f_02e0]
    );
    assert_eq!([b_by(64), b_by(-8)], [0x1400_0010, 0x17ff_fffe]);
    assert_eq!(
        [
            add_cut_into(1, 24, 23),
            add_cut_into(15, 24, 31),
            add_cut_into(31, 29, 22)
        ],
        [0x8b21_4317, 0x8b2f_431f, 0x8b3f_43b6]
    );
    assert_eq!(mov_sp_from(23), 0x9100_02ff);
    assert_eq!([ubfiz_x23(5), ubfiz_x23(31)], [0xd37e_7cb7, 0xd37e_7ff7]);
    assert_eq!(
        [
            shift_word(23, 312),
            shift_word(23, -312),
            shift_word(5, 4095)
        ],
        [0x9104_e2f7, 0xd104_e2f7, 0x913f_fca5]
    );
    // add x0, x0, #0; sub x0, x0, #1; sub x0, x0, #2: each bit of the registers and of imm12 clear somewhere.
    assert_eq!(
        [shift_word(0, 0), shift_word(0, -1), shift_word(0, -2)],
        [0x9100_0000, 0xd100_0400, 0xd100_0800]
    );
    // str x30, [x28, #88]; the moves of x30 for an entry of all ones, and of a 1 in each half; blr x30.
    assert_eq!(
        floor_call_at(0xffff_ffff_ffff),
        [
            0xf900_2f9e,
            0xd29f_fffe,
            0xf2bf_fffe,
            0xf2df_fffe,
            0xd63f_03c0
        ]
    );
    assert_eq!(
        floor_call_at(0x0001_0001_0001),
        [
            0xf900_2f9e,
            0xd280_003e,
            0xf2a0_003e,
            0xf2c0_003e,
            0xd63f_03c0
        ]
    );
    assert_eq!(
        jump_words(1, 24),
        [
            0xd360_dc37,
            0xb500_00d7,
            0x8b21_4317,
            0xd37e_aef7,
            0xb342_0ef7,
            0xd252_02f7,
            0xd61f_02e0
        ]
    );
    assert_eq!(
        displaced_jump_words(1, 20),
        [
            0xd360_dc37,
            0xb500_00b7,
            0xd37e_7c37,
            0xb342_0ef7,
            0xd252_02f7,
            0xd61f_02e0
        ]
    );
    assert_eq!(
        [movx_c(23, 8), movx_c(23, -1025), movx_c(15, -312)],
        [0xd280_0117, 0x9280_8017, 0x9280_26ef]
    );
    assert_eq!(
        [
            0xd280_0117,
            0x9280_8017,
            0xd29f_ff17,
            0x5280_0117,
            0xf2a0_2017,
            0x9100_0400
        ]
        .map(movx_off),
        [Some(8), Some(-1025), Some(0xfff8), None, None, None]
    );
    assert_eq!(
        [add_from_c(23, 31), add_from_c(15, 23)],
        [0x8b37_63f7, 0x8b2f_62ef]
    );
    assert_eq!(
        stack_probes_words(22, 8, false),
        [0x9100_03f6, 0x3940_02df, 0x3940_1edf]
    );
    assert_eq!(
        stack_probes_words(22, 8, true),
        [0x9100_03f6, 0x383f_02df, 0x9100_1ed6, 0x383f_02df]
    );
    assert_eq!(
        probes_words(15, 23, -312, 16, false),
        [0x9280_26ef, 0x8b2f_62ef, 0x3940_01ff, 0x3940_3dff]
    );
    assert_eq!(
        floor_call_at(0x2_0003_0004),
        [
            0xf900_2f9e,
            0xd280_009e,
            0xf2a0_007e,
            0xf2c0_005e,
            0xd63f_03c0
        ]
    );
    assert_eq!(
        floor_call(7),
        [
            0xf900_2f9e,
            0xd280_0e1e,
            0xf2a0_001e,
            0xf2c4_003e,
            0xd63f_03c0
        ]
    );
    // The exit to the entry of GUEST + 4 builds 0x4018_0100_4010 in the window, 0x4000_0100_4010 displaced.
    assert_eq!(
        [table(false), table(true)],
        [0x4018_0000_0000, 0x4000_0000_0000]
    );
    assert_eq!(
        [
            through_cut(23, 0, 31, true),
            through_cut(23, 0, 31, false),
            through_cut(23, 23, 31, false),
            through_cut(23, 0, 23, false)
        ],
        [31, 23, 31, 31]
    );
}

/// Hand-written pieces and whether they are described: each block kind's refusal.
/// The executor goes on from the floor's entries 3, 4 and 8 (FloatBefore, FloatAfter, LastTarget: IN_PROCESS_ENTRIES
/// is the floor page plus 16), so exactly those calls are a Resume that goes on to the next word; every other is a
/// Call that leaves the piece, so the exit after it is never reached.
#[test]
fn a_floor_call_is_resumed_exactly_at_entries_3_4_and_8() {
    let exit = exit_words(table(false) + (GUEST + 4) * 4);
    for code in 0..256i64 {
        let words = [&floor_call(code as u64)[..], &exit[..]].concat();
        let want = if [3, 4, 8].contains(&code) {
            vec![
                Desc::Resume {
                    j: 0,
                    code,
                    bb: 24,
                    cut: 31,
                },
                Desc::Exit {
                    j: 5,
                    guest: GUEST as i64,
                },
            ]
        } else {
            vec![Desc::Call { j: 0, code }]
        };
        assert_eq!(describe(&words, false), Ok(want), "entry {code}");
    }
}

#[test]
fn describe_refuses_what_compose_refuses() {
    let exit = exit_words(table(false) + (GUEST + 4) * 4);
    let with_exit = |w: &[u32]| [w, &exit[..]].concat();
    // An add then the exit: described.
    assert!(describe(&with_exit(&[0x9100_0400]), false).is_ok());
    // An add writing x24 (the base), or x28 (the frame): not.
    assert!(describe(&with_exit(&[0x9100_0718]), false).is_err());
    assert!(describe(&with_exit(&[0x9100_079c]), false).is_err());
    // A system call, a load through x1, a load through x23 before any cut: not.
    assert!(describe(&with_exit(&[0xd400_0001]), false).is_err());
    assert!(describe(&with_exit(&[0xf940_0020]), false).is_err());
    assert!(describe(&with_exit(&[0xf940_02e0]), false).is_err());
    // `mov sp, x0` copied as it is: not in the window, where the stack pointer moves only by a step and its probe or
    // a cut (compose.rs `part`); displaced, where it is the guest's own: described.
    assert!(describe(&with_exit(&[0x9100_001f]), false).is_err());
    let exit_displaced = exit_words(table(true) + (GUEST + 4) * 4);
    assert!(describe(&[&[0x9100_001f][..], &exit_displaced[..]].concat(), true).is_ok());
    // A stack step and its probe, which may look either way: described; with no probe, or one 64 KiB away: not.
    assert!(describe(&with_exit(&[0xd100_43ff, 0xb940_03ff]), false).is_ok());
    assert!(describe(&with_exit(&[0x9100_43ff, 0xb85f_c3ff]), false).is_ok());
    assert!(describe(&with_exit(&[0xd100_43ff, 0xb85f_c3ff]), false).is_ok());
    assert!(describe(&with_exit(&[0xd100_43ff]), false).is_err());
    assert!(describe(&with_exit(&[0xd100_43ff, 0xb97f_ffff]), false).is_err());
    // The stack pointer cut into the window: described; added to an unchecked register: not.
    assert!(describe(&with_exit(&[add_cut_into(15, 24, 31)]), false).is_ok());
    assert!(describe(&with_exit(&[0x8b2f_403f]), false).is_err());
    // Accesses through the stack pointer: `ldr x0, [sp, #8]`, `stp x29, x30, [sp, #-16]!`, `ldp x29, x30, [sp], #16`
    // described; one indexed by a register, or loading the frame register: not.
    assert!(describe(&with_exit(&[0xf940_07e0]), false).is_ok());
    assert!(describe(&with_exit(&[0xa9bf_7bfd]), false).is_ok());
    assert!(describe(&with_exit(&[0xa8c1_7bfd]), false).is_ok());
    assert!(describe(&with_exit(&[0xf861_6be0]), false).is_err());
    assert!(describe(&with_exit(&[0xf940_07fc]), false).is_err());
    // A pair through the cut: described; one loading the base: not. A negative offset through the cut: described.
    assert!(describe(&with_exit(&[add_cut_into(1, 24, 23), 0xa940_06e0]), false).is_ok());
    assert!(describe(&with_exit(&[add_cut_into(1, 24, 23), 0xa940_62e0]), false).is_err());
    assert!(describe(&with_exit(&[add_cut_into(1, 24, 23), 0xf85f_02e0]), false).is_ok());
    // A cut into x29 and an access through it: described; through x29 with no cut: not.
    assert!(describe(&with_exit(&[add_cut_into(1, 24, 29), 0xf940_03a0]), false).is_ok());
    assert!(describe(&with_exit(&[0xf940_03a0]), false).is_err());
    // `brk #5`: a stop, described.
    assert!(describe(&[0xd420_00a0], false).is_ok());
    // An exit while x24 is the guest's (the base moved to x29): not.
    assert!(describe(&with_exit(&[0xaa18_03fd]), false).is_err());
    // The cut, then a load through x23: described; a byte at 4095, the largest offset of a byte load: described.
    assert!(describe(&with_exit(&[add_cut_into(1, 24, 23), 0xf940_02e0]), false).is_ok());
    assert!(
        describe(
            &with_exit(&[add_cut_into(1, 24, 23), 0x3940_02e0 | 0xfff << 10]),
            false
        )
        .is_ok()
    );
    // A branch out of the piece: not.
    assert!(describe(&with_exit(&[b_by(64)]), false).is_err());
    // An exit to a slot outside the slot table: not.
    assert!(describe(&exit_words(table(false) - 16), false).is_err());
    // The frame: a store of x29 and a load at 248 are described; past the frame's words not.
    assert!(describe(&with_exit(&[0xf900_4f9d, 0xf940_7f80]), false).is_ok());
    assert!(describe(&with_exit(&[0xf940_8380]), false).is_err());
}

/// A word no real word is: [`each_condition_of_compose_is_refused`] gives it a meaning decode.rs never gives.
const MADE_UP: u32 = 0xffff_0001;

/// One condition of compose.rs `shape_ok` or `iface_ok`, a hand-written piece that breaks it (or meets it at its
/// edge), and compose.rs's answer: whether the piece is described.
struct Condition {
    clause: &'static str,
    words: Vec<u32>,
    displaced: bool,
    described: bool,
    /// What [`MADE_UP`] does, for a bound no word decode.rs knows reaches.
    made_up: Option<Step>,
}

/// An access at `base` plus `off` (one place), loading the registers in `loads`.
fn access(base: Reg, off: i64, bytes: u64, loads: &[u8], moved: Option<Moved>) -> Step {
    Step::Access(Access {
        base: Base::Reg(Source::Reg(base)),
        offset: Offset::Constant(off, off),
        bytes,
        write: loads.is_empty(),
        loads: loads.iter().map(|r| (Reg::X(*r), Made::Unknown)).collect(),
        moved,
    })
}

/// Every condition of compose.rs `shape_ok` and `iface_ok`, kind by kind, each with a hand-written piece compose.rs
/// refuses for that condition alone: `describe` must refuse it too, or it would count as described a piece that
/// `described` refuses. An `iface_ok` condition is broken where one word is reached twice, first with what its block
/// needs and then without (the branch's target is described first): the second time must be described anew.
#[test]
fn each_condition_of_compose_is_refused() {
    const ADD: u32 = 0x9100_0400; // add x0, x0, #1
    const CUT: u32 = 0x8b21_4317; // add x23, x24, w1, uxtw
    const CUT29: u32 = 0x8b21_431d; // add x29, x24, w1, uxtw
    const SPOIL: u32 = 0x9100_0417; // add x23, x0, #1
    const SPOIL29: u32 = 0x9100_07bd; // add x29, x29, #1
    const LOAD: u32 = 0xf940_02e0; // ldr x0, [x23]
    const LOAD29: u32 = 0xf940_03a0; // ldr x0, [x29]
    const AWAY: u32 = 0xaa18_03fd; // mov x29, x24
    const BACK: u32 = 0xaa1d_03f8; // mov x24, x29
    const OWN: u32 = 0xf861_4b00; // ldr x0, [x24, w1, uxtw]
    const FRAME: u32 = 0xf940_0780; // ldr x0, [x28, #8]
    const SP_CUT: u32 = 0x8b2f_431f; // add sp, x24, w15, uxtw
    const SP_FROM_CUT: u32 = 0x9100_02ff; // mov sp, x23
    const STEP: u32 = 0xd100_43ff; // sub sp, sp, #16
    const PROBE: u32 = 0xb900_03ff; // str wzr, [sp]
    const STACK: u32 = 0xf940_07e0; // ldr x0, [sp, #8]
    const SAME: u32 = 0x9100_02f7; // mov x23, x23
    let exit = exit_words(table(false) + (GUEST + 4) * 4);
    let exit_displaced = exit_words(table(true) + (GUEST + 4) * 4);
    let cat = |parts: &[&[u32]]| parts.concat();
    let bne = |by: i64| 0x5400_0001 | (((by / 4) as u32) & 0x7_ffff) << 5;
    let mark = |c: u32, bb: u32| vec![0xd260_0000 | bb << 5 | c, 0x397f_fc1f | c << 5, 0];
    let at = |off: i64, word: u32| vec![movx_c(23, off), add_from_c(23, 31), word];
    let mut all: Vec<Condition> = Vec::new();
    let mut case = |clause, words: Vec<u32>, displaced, described, made_up: Option<Step>| {
        all.push(Condition {
            clause,
            words,
            displaced,
            described,
            made_up,
        });
    };
    // In the window, then the exit.
    let mut w = |clause, words: &[u32], described| {
        case(clause, cat(&[words, &exit]), false, described, None);
    };
    w(
        "Register: reg_ok(rd, bb): not the base",
        &[0x9100_0718],
        false,
    );
    w(
        "Register: reg_ok(rd, bb): not the frame",
        &[0x9100_079c],
        false,
    );
    w(
        "Register: reg_ok(rd, bb), the base moved",
        &[AWAY, SPOIL29, BACK],
        false,
    );
    w(
        "Register: reg_ok(rd, bb), the base moved: x24 free",
        &[AWAY, 0x9100_0718, BACK],
        true,
    );
    w("Register: sp ==> a.displaced", &[0x9100_001f], false);
    w(
        "Register: after_cut(cut, rd): lost",
        &[CUT, SPOIL, LOAD],
        false,
    );
    w(
        "Register: after_cut(cut, rd): kept",
        &[CUT, ADD, LOAD],
        true,
    );
    w(
        "Cut: 0 <= n <= 31, the zero register adds nothing",
        &[add_cut_into(31, 24, 23), LOAD],
        true,
    );
    w("Cut: c != bb", &[add_cut_into(1, 24, 24)], false);
    w(
        "Cut: c != frame_register()",
        &[add_cut_into(1, 24, 28)],
        false,
    );
    w(
        "Cut: the word adds to the base",
        &[add_cut_into(1, 0, 23), LOAD],
        false,
    );
    w(
        "Cut: the word adds wN unshifted",
        &[0x8b21_4b17, LOAD],
        false,
    );
    w(
        "Cut: the word adds to the base, moved",
        &[AWAY, add_cut_into(1, 29, 23), LOAD, BACK],
        true,
    );
    w(
        "Cut: the word adds to the base, moved: not x24",
        &[AWAY, CUT, LOAD, BACK],
        false,
    );
    w("Cut: accepts(j + 1, bb, c)", &[CUT29, LOAD], false);
    w("Cut: accepts(j + 1, bb, c): c", &[CUT29, LOAD29], true);
    w("Either: j + by / 4 < len", &[bne(64)], false);
    w("Either: 0 <= j + by / 4", &[bne(-4)], false);
    w(
        "Either: accepts(j + 1, bb, cut)",
        &[CUT, bne(8), LOAD, ADD],
        true,
    );
    w(
        "Either: accepts(j + 1, bb, cut): both ways",
        &[CUT, bne(8), SPOIL, LOAD],
        false,
    );
    w(
        "Either: accepts(j + by / 4, bb, cut)",
        &[CUT, bne(8), ADD, LOAD],
        true,
    );
    w(
        "Either: accepts(j + by / 4, bb, cut): no cut there",
        &[bne(8), CUT, LOAD],
        false,
    );
    w("Either: no link (bl)", &[0x9400_0002, ADD], false);
    w("Branch: j + by / 4 < len", &[b_by(64)], false);
    w("Branch: 0 <= j + by / 4", &[b_by(-4)], false);
    w(
        "Branch: accepts(j + by / 4, bb, cut)",
        &[CUT, b_by(8), SPOIL, LOAD],
        true,
    );
    w(
        "Branch: accepts(j + by / 4, bb, cut): no cut there",
        &[b_by(8), CUT, LOAD],
        false,
    );
    w("Through: 0 <= cut < 31", &[LOAD], false);
    w(
        "Through: cut != bb (the base moved onto the cut)",
        &[CUT29, AWAY, LOAD29, BACK],
        false,
    );
    w(
        "Through: reg_ok(rt, bb): not the base",
        &[CUT, 0xf940_02f8],
        false,
    );
    w(
        "Through: reg_ok(rt, bb): not the frame",
        &[CUT, 0xf940_02fc],
        false,
    );
    w(
        "Through: reg_ok(rt2, bb): not the base",
        &[CUT, 0xa940_62e0],
        false,
    );
    w(
        "Through: reg_ok(rt2, bb): not the frame",
        &[CUT, 0xa940_72e0],
        false,
    );
    w(
        "Through: reg_ok(rt, bb), the base moved",
        &[AWAY, add_cut_into(1, 29, 23), 0xf940_02fd, BACK],
        false,
    );
    w(
        "Through: reg_ok(rt, bb), the base moved: x24 free",
        &[AWAY, add_cut_into(1, 29, 23), 0xf940_02f8, BACK],
        true,
    );
    w("Through: one place (dc zva)", &[CUT, 0xd50b_7437], false);
    w(
        "Through: off + bytes <= 0x1_0000, at the edge",
        &[CUT, 0x3dff_fee0],
        true,
    );
    w(
        "Through: through_cut, written back",
        &[CUT, 0xf840_86e0, LOAD],
        false,
    );
    w(
        "Through: through_cut, rt over the cut",
        &[CUT, 0xf940_02f7, LOAD],
        false,
    );
    w(
        "Through: through_cut, rt2 over the cut",
        &[CUT, 0xa940_5ee0, LOAD],
        false,
    );
    w(
        "Through: through_cut, kept",
        &[CUT, LOAD, 0xf940_06e1],
        true,
    );
    w("Through: a constant offset", &[CUT, 0xf861_6ae0], false);
    w(
        "Through: a constant offset: xzr adds nothing",
        &[CUT, 0xf87f_6ae0],
        true,
    );
    w("Through: the base is the cut", &[CUT29, LOAD], false);
    w("Own: described", &[OWN], true);
    w("Own: the base is bb", &[0xf861_4800], false);
    w(
        "Own: the base is bb, moved",
        &[AWAY, 0xf861_4ba0, BACK],
        true,
    );
    w(
        "Own: the base is bb, moved: not x24",
        &[AWAY, OWN, BACK],
        false,
    );
    w("Own: 0 <= n < 31", &[0xf87f_4b00], false);
    w("Own: wN uxtw (sxtw)", &[0xf861_cb00], false);
    w("Own: wN uxtw (x1)", &[0xf861_6b00], false);
    w("Own: wN uxtw unshifted", &[0xf861_5b00], false);
    w("Own: reg_ok(rt, bb): not the base", &[0xf861_4b18], false);
    w("Own: reg_ok(rt, bb): not the frame", &[0xf861_4b1c], false);
    w("Own: accepts(j + 1, bb, 31)", &[CUT, OWN, LOAD], false);
    w(
        "Probes: described",
        &cat(&[&[CUT], &probes_words(22, 23, 8, 8, false)]),
        true,
    );
    w(
        "Probes: described, a store",
        &cat(&[&[CUT], &probes_words(22, 23, 8, 8, true)]),
        true,
    );
    w(
        "Probes: described, from sp",
        &probes_words(22, 31, 8, 8, false),
        true,
    );
    w(
        "Probes: 0 <= c < 31",
        &cat(&[&[CUT], &probes_words(31, 23, 8, 8, false)]),
        false,
    );
    w(
        "Probes: 0 <= c < 31, at the edge",
        &cat(&[&[CUT], &probes_words(30, 23, 8, 8, false)]),
        true,
    );
    w(
        "Probes: c != bb",
        &cat(&[&[CUT], &probes_words(24, 23, 8, 8, false)]),
        false,
    );
    w(
        "Probes: c != from",
        &cat(&[&[CUT], &probes_words(23, 23, 8, 8, false)]),
        false,
    );
    w(
        "Probes: c != frame_register()",
        &cat(&[&[CUT], &probes_words(28, 23, 8, 8, false)]),
        false,
    );
    w(
        "Probes: needs_cut(from, cut): not the cut",
        &cat(&[&[CUT], &probes_words(22, 0, 8, 8, false)]),
        false,
    );
    w(
        "Probes: needs_cut(from, cut): no cut",
        &probes_words(22, 23, 8, 8, false),
        false,
    );
    w(
        "Probes: -0x400 <= off",
        &cat(&[&[CUT], &probes_words(22, 23, -0x401, 8, false)]),
        false,
    );
    w(
        "Probes: -0x400 <= off, at the edge",
        &cat(&[&[CUT], &probes_words(22, 23, -0x400, 8, false)]),
        true,
    );
    w(
        "Probes: off + bytes <= 0x1_0000",
        &cat(&[&[CUT], &probes_words(22, 23, 0xfff9, 8, false)]),
        false,
    );
    w(
        "Probes: off + bytes <= 0x1_0000, at the edge",
        &cat(&[&[CUT], &probes_words(22, 23, 0xfff8, 8, false)]),
        true,
    );
    w(
        "Probes: the store's words",
        &{
            let mut p = probes_words(22, 23, 8, 8, true);
            p[4] = 0x383f_001f | 21 << 5;
            cat(&[&[CUT], &p])
        },
        false,
    );
    w(
        "Probes: accepts(j + length, bb, from): from sp, no cut after",
        &cat(&[&[CUT], &probes_words(22, 31, 8, 8, false), &[LOAD]]),
        false,
    );
    w(
        "Probes: accepts(j + length, bb, from): the cut after",
        &cat(&[&[CUT], &probes_words(22, 23, 8, 8, false), &[LOAD]]),
        true,
    );
    w("Exit: iface bb == 24", &[AWAY], false);
    w(
        "Call: iface true, any base",
        &cat(&[&[AWAY], &floor_call(0)]),
        true,
    );
    w("Resume: described, LastTarget", &floor_call(8), true);
    w("Resume: resumes(code), FloatBefore", &floor_call(3), true);
    w("Resume: resumes(code), FloatAfter", &floor_call(4), true);
    w(
        "Resume: accepts(j + 5, bb, after_cut(cut, 30)): the next word described",
        &cat(&[&floor_call(8), &[LOAD]]),
        false,
    );
    w(
        "Resume: accepts(j + 5, bb, after_cut(cut, 30)): the cut kept",
        &cat(&[&[CUT], &floor_call(8), &[LOAD]]),
        true,
    );
    w(
        "Resume: accepts(j + 5, bb, after_cut(cut, 30)): the base kept",
        &cat(&[&[AWAY], &floor_call(8), &[BACK]]),
        true,
    );
    w(
        "Resume: accepts(j + 5, bb, after_cut(cut, 30)): a cut in x30, no call",
        &[0x8b21_431e, 0xf940_03c0],
        true,
    );
    w(
        "Resume: accepts(j + 5, bb, after_cut(cut, 30)): a cut in x30 lost",
        &cat(&[&[0x8b21_431e], &floor_call(8), &[0xf940_03c0]]),
        false,
    );
    w(
        "Resume: bb != 30",
        &cat(&[&[0xaa18_03fe], &floor_call(8), &[0xaa1e_03f8]]),
        false,
    );

    w("Frame: base_ok(bb2): not the frame", &[0xaa18_03fc], false);
    w(
        "Frame: base_ok(bb2): x23 is not a base, so a register",
        &[0xaa18_03f7],
        true,
    );
    w("Frame: a move from bb only", &[0xaa00_03fd], true);
    w("Frame: the move and back", &[AWAY, BACK], true);
    w("Frame: f.rt != bb", &[0xf940_0798], false);
    w("Frame: f.rt != frame", &[0xf940_079c], false);
    w("Frame: a load", &[FRAME], true);
    w("Frame: a store", &[0xf900_0780], true);
    w("Frame: a store of the base", &[0xf900_0798], true);
    w("Frame: the last word", &[0xf940_7f80], true);
    w("Frame: past the last word", &[0xf940_8380], false);
    w("Frame: 8 bytes", &[0xb940_0b80], false);
    w("Frame: no negative offset", &[0xf85f_8380], false);
    w("Frame: not moved", &[0xf840_8780], false);
    w("Frame: one register", &[0xa940_0780], false);
    w(
        "Frame: after_cut(cut, f.rt)",
        &[CUT, 0xf940_0797, LOAD],
        false,
    );
    w(
        "Frame: after_cut(cut, f.rt): kept",
        &[CUT, FRAME, LOAD],
        true,
    );
    w(
        "Frame: the move keeps the cut",
        &[CUT, AWAY, LOAD, BACK],
        true,
    );
    w("StackCut: described", &[SP_CUT], true);
    w("StackCut: 0 <= n < 31", &[add_cut_into(31, 24, 31)], false);
    w(
        "StackCut: 0 <= n < 31, at the edge",
        &[add_cut_into(30, 24, 31)],
        true,
    );
    w("StackCut: the base", &[0x8b2f_403f], false);
    w(
        "StackCut: the base, moved",
        &[AWAY, add_cut_into(15, 29, 31), BACK],
        true,
    );
    w(
        "StackCut: the base, moved: not x24",
        &[AWAY, SP_CUT, BACK],
        false,
    );
    w(
        "StackCut: accepts(j + 1, bb, cut): kept",
        &[CUT, SP_CUT, LOAD],
        true,
    );
    w(
        "StackCut: accepts(j + 1, bb, cut): sp is no cut",
        &[SP_CUT, LOAD],
        false,
    );
    w("StackMove: described", &[CUT, SP_FROM_CUT, LOAD], true);
    w("StackMove: 0 <= cut < 31", &[SP_FROM_CUT], false);
    // add x30, x24, w1, uxtw; mov sp, x30; ldr x0, [x30].
    w(
        "StackMove: 0 <= cut < 31, at the edge",
        &[add_cut_into(1, 24, 30), mov_sp_from(30), 0xf940_03c0],
        true,
    );
    w("StackMove: from the cut", &[CUT, 0x9100_001f], false);
    w("StackStep: described", &[STEP, PROBE], true);
    w("StackStep: k != 0", &[0x9100_03ff, PROBE], false);
    w("StackStep: -0xf000 <= k", &[0xd140_3fff, PROBE], true);
    w(
        "StackStep: -0xf000 <= k, past",
        &[0xd140_43ff, PROBE],
        false,
    );
    w("StackStep: k <= 0xf000", &[0x9140_3fff, PROBE], true);
    w("StackStep: k <= 0xf000, past", &[0x9140_43ff, PROBE], false);
    w("StackStep: off <= 0x400", &[STEP, 0xb904_03ff], true);
    w("StackStep: off <= 0x400, past", &[STEP, 0xb904_07ff], false);
    w(
        "StackStep: -0x400 <= off (stur -256)",
        &[STEP, 0xb810_03ff],
        true,
    );
    w(
        "StackStep: the probe is 4 bytes",
        &[STEP, 0xf900_03ff],
        false,
    );
    w(
        "StackStep: the probe loads nothing",
        &[STEP, 0xb940_03e0],
        false,
    );
    w(
        "StackStep: the probe is not moved",
        &[STEP, 0xb800_47ff],
        false,
    );
    w("StackStep: a probe", &[STEP], false);
    // str wzr, [x1]: not at the stack pointer.
    w("StackStep: the probe at sp", &[STEP, 0xb900_003f], false);
    w(
        "StackStep: accepts(j + 2, bb, cut)",
        &[CUT, STEP, PROBE, LOAD],
        true,
    );
    w("StackAccess: described", &[STACK], true);
    w(
        "StackAccess: reg_ok(rt, bb): not the base",
        &[0xf940_03f8],
        false,
    );
    w(
        "StackAccess: reg_ok(rt, bb): not the frame",
        &[0xf940_07fc],
        false,
    );
    w(
        "StackAccess: reg_ok(rt2, bb): not the base",
        &[0xa940_63e0],
        false,
    );
    w(
        "StackAccess: reg_ok(rt, bb) of a pair: not the base",
        &[0xa940_03f8],
        false,
    );
    w(
        "StackAccess: -0x400 <= off, at the edge",
        &[0xad60_07e0],
        true,
    );
    w(
        "StackAccess: off + bytes <= 0x1_0000, at the edge",
        &[0x3dff_ffe0],
        true,
    );
    w("StackAccess: moves, pre-index", &[0xade0_07e0], true);
    w("StackAccess: moves, post-index", &[0xacdf_87e0], true);
    w("StackAccess: a constant offset", &[0xf861_6be0], false);
    w(
        "StackAccess: accepts(j + 1, bb, 31)",
        &[CUT, STACK, LOAD],
        false,
    );
    w("StackVia: described", &[STACK_TO_X23, LOAD], true);
    w(
        "StackVia: described, the cut kept",
        &[CUT29, STACK_TO_X23, LOAD, LOAD29],
        true,
    );
    w("StackVia: cut != 23", &[CUT, STACK_TO_X23, LOAD], false);
    // ldr x0, [x22]: not through x23.
    w("StackVia: through x23", &[STACK_TO_X23, 0xf940_02c0], false);
    w(
        "StackVia: reg_ok(rt, bb): not the base",
        &[STACK_TO_X23, 0xf940_02f8],
        false,
    );
    w(
        "StackVia: reg_ok(rt, bb): not the frame",
        &[STACK_TO_X23, 0xf940_02fc],
        false,
    );
    w(
        "StackVia: reg_ok(rt2, bb): not the frame",
        &[STACK_TO_X23, 0xa940_72e0],
        false,
    );
    w(
        "StackVia: rt != cut",
        &[CUT29, STACK_TO_X23, 0xf940_02fd],
        false,
    );
    w(
        "StackVia: rt2 != cut",
        &[CUT29, STACK_TO_X23, 0xa940_76e0],
        false,
    );
    w(
        "StackVia: at x23 itself",
        &[STACK_TO_X23, 0xf940_06e0],
        false,
    );
    w(
        "StackVia: accepts(j + 2, bb, cut): x23 no cut after",
        &[STACK_TO_X23, LOAD, LOAD],
        false,
    );
    w(
        "StackProbes: described",
        &stack_probes_words(22, 8, false),
        true,
    );
    w(
        "StackProbes: described, a store",
        &stack_probes_words(22, 8, true),
        true,
    );
    w(
        "StackProbes: c != bb",
        &stack_probes_words(24, 8, false),
        false,
    );
    w(
        "StackProbes: c != frame_register()",
        &stack_probes_words(28, 8, false),
        false,
    );
    w(
        "StackProbes: the words",
        &{
            let mut p = stack_probes_words(22, 8, false);
            p[2] = 0x3940_1ebf;
            p
        },
        false,
    );
    w(
        "StackProbes: accepts(j + length, bb, 31)",
        &cat(&[&[CUT], &stack_probes_words(22, 8, false), &[LOAD]]),
        false,
    );
    w(
        "ShiftThrough by 0, mov xc, xc: described",
        &[CUT, SAME, LOAD],
        true,
    );
    w(
        "ShiftThrough by 0, mov xc, xc: 0 <= cut < 31",
        &[SAME, LOAD],
        false,
    );
    w(
        "ShiftThrough by 0, mov xc, xc: of the cut",
        &[CUT29, SAME, LOAD],
        false,
    );
    w(
        "ShiftThrough by 0, mov xc, xc: another register's is a register",
        &[CUT, 0x9100_02d6, LOAD],
        true,
    );
    w("StackAt: described", &at(8, LOAD), true);
    w("StackAt: cut != 23", &cat(&[&[CUT], &at(8, LOAD)]), false);
    w("StackAt: reg_ok(rt, bb)", &at(8, 0xf940_02f8), false);
    w("StackAt: reg_ok(rt2, bb)", &at(8, 0xa940_72e0), false);
    w(
        "StackAt: rt != cut",
        &cat(&[&[CUT29], &at(8, 0xf940_02fd)]),
        false,
    );
    w(
        "StackAt: rt2 != cut",
        &cat(&[&[CUT29], &at(8, 0xa940_76e0)]),
        false,
    );
    w("StackAt: -0x400 <= off", &at(-0x401, LOAD), false);
    // movz x22, #8: the offset made in another register than x23.
    w(
        "StackAt: the offset in x23",
        &[movx_c(22, 8), add_from_c(23, 31), LOAD],
        false,
    );
    // ldr x0, [x22]: not through x23.
    w("StackAt: through x23", &at(8, 0xf940_02c0), false);
    // ldrb w0, [x23]: one byte.
    w(
        "StackAt: 1 <= bytes, at the edge",
        &at(8, 0x3940_02e0),
        true,
    );
    w(
        "StackAt: -0x400 <= off, at the edge",
        &at(-0x400, LOAD),
        true,
    );
    w("StackAt: off + bytes <= 0x1_0000", &at(0xfff9, LOAD), false);
    w(
        "StackAt: off + bytes <= 0x1_0000, at the edge",
        &at(0xfff8, LOAD),
        true,
    );
    w("StackAt: at x23 itself", &at(8, 0xf940_06e0), false);
    w("StackAt: not moved", &at(8, 0xf840_86e0), false);
    w(
        "StackAt: the words (add x23, sp, x23)",
        &[movx_c(23, 8), add_from_c(23, 0), LOAD],
        false,
    );
    w(
        "StackAt: accepts(j + 3, bb, cut): kept",
        &cat(&[&[CUT29], &at(8, LOAD), &[LOAD29]]),
        true,
    );
    w(
        "StackAt: accepts(j + 3, bb, cut): x23 no cut after",
        &[at(8, LOAD), vec![LOAD]].concat(),
        false,
    );
    const LINK: [u32; 3] = [0xd282_009e, 0xf2a0_081e, 0xf2c0_001e]; // mov x30, #0x401004
    let tail = |first: u32| vec![first, BFXIL_X23, EOR_X23_TABLE, BR_X23];
    let linked = |first: u32| cat(&[&[first, BFXIL_X23, EOR_X23_TABLE], &LINK, &[BR_X23]]);
    w(
        "StackMove: 0 <= cut < 31, mov sp, sp",
        &[0x9100_03ff],
        false,
    );
    w(
        "StackProbes: 0 <= c < 31",
        &[0x9100_03ff, 0x3940_03ff, 0x3940_1fff],
        false,
    );
    w(
        "StackProbes: 0 <= c < 31, at the edge",
        &stack_probes_words(30, 8, false),
        true,
    );
    w(
        "StackProbes: 0 <= c < 31, at the edge, a store",
        &stack_probes_words(30, 8, true),
        true,
    );
    w(
        "ShiftThrough: described, sub",
        &[CUT, shift_word(23, -312), 0xfd40_02e1],
        true,
    );
    w(
        "ShiftThrough: described, add",
        &[CUT, shift_word(23, 496), LOAD],
        true,
    );
    // ldrb w0, [x23]: one byte.
    w(
        "ShiftThrough: 1 <= bytes, at the edge",
        &[CUT, shift_word(23, 8), 0x3940_02e0],
        true,
    );
    w(
        "ShiftThrough: a 12-bit immediate (#1, lsl #12 is not shift_word's)",
        &[CUT, 0x9140_06f7, LOAD],
        false,
    );
    w(
        "ShiftThrough: 0 <= cut < 31",
        &[shift_word(23, 8), LOAD],
        false,
    );
    w(
        "ShiftThrough: the cut moved, not another",
        &[CUT, shift_word(22, 8), 0xf940_02c0],
        false,
    );
    w(
        "ShiftThrough: the cut moved, from itself",
        &[CUT, 0x9100_22d7, LOAD],
        false,
    );
    w(
        "ShiftThrough: reg_ok(rt, bb)",
        &[CUT, shift_word(23, 8), 0xf940_02f8],
        false,
    );
    w(
        "ShiftThrough: reg_ok(rt2, bb)",
        &[CUT, shift_word(23, 8), 0xa940_72e0],
        false,
    );
    // ldr x0, [x22]: not through the cut.
    w(
        "ShiftThrough: through the cut",
        &[CUT, shift_word(23, 8), 0xf940_02c0],
        false,
    );
    w(
        "ShiftThrough: at offset 0",
        &[CUT, shift_word(23, 8), 0xf940_06e1],
        false,
    );
    w(
        "ShiftThrough: not moved",
        &[CUT, shift_word(23, 8), 0xf840_86e0],
        false,
    );
    w(
        "ShiftThrough: accepts(j + 2, bb, 31)",
        &[CUT, shift_word(23, 8), LOAD, LOAD],
        false,
    );
    w(
        "ShiftThrough: the next word is the access",
        &[CUT, shift_word(23, 8), ADD, LOAD],
        false,
    );
    w(
        "Cut: the zero register, then the table jump",
        &cat(&[&[add_cut_into(31, 24, 23)], &tail(UBFIZ_X23)]),
        true,
    );
    // The byte switch: `ldrb w11, [x24, w1, uxtw]`, words between, `adr x23, #12`, `add x23, x23, x11, uxtx #2`,
    // `br x23`, then a table of `b`s to the exit after it (`entries` of them; the exit's first word is the table's 256th when there are 255).
    const LDRB: u32 = 0x3861_4b0b;
    let switch = |load: u32, between: &[u32], adr: u32, add: u32, br: u32, entries: i64| {
        let table: Vec<u32> = (0..entries).map(|v| b_by(4 * (entries - v))).collect();
        cat(&[&[load], between, &[adr, add, br], &table])
    };
    let usual = |between: &[u32]| switch(LDRB, between, ADR_X23_12, add_x23_index(11), BR_X23, 255);
    w("ByteSwitch: described", &usual(&[]), true);
    w(
        "ByteSwitch: described, a word between",
        &usual(&[0x8b0b_094a]),
        true,
    );
    w(
        "ByteSwitch: described, a word between writing x23",
        &usual(&[0x9100_0417]),
        true,
    );
    w(
        "ByteSwitch: keeps_regs, xT kept between",
        &usual(&[0x9100_056b]),
        false,
    );
    // add x28, x28, #1 between; and the words one bit from writing x28 (x29, x30, x20, x12) are kept.
    w(
        "ByteSwitch: keeps_regs, the frame kept between",
        &usual(&[0x9100_079c]),
        false,
    );
    for rd in [29, 30, 20, 12] {
        w(
            "ByteSwitch: keeps_regs, a word between writing a register one bit from x28",
            &usual(&[0x9100_0780 + rd]),
            true,
        );
    }
    w(
        "ByteSwitch: keeps_regs, a word between is register-only",
        &usual(&[0xf940_0780]),
        false,
    );
    w(
        "ByteSwitch: t != 23",
        &switch(0x3861_4b17, &[], ADR_X23_12, add_x23_index(23), BR_X23, 255),
        false,
    );
    w(
        "ByteSwitch: t != bb",
        &switch(0x3861_4b18, &[], ADR_X23_12, add_x23_index(24), BR_X23, 255),
        false,
    );
    w(
        "ByteSwitch: t != frame_register()",
        &switch(0x3861_4b1c, &[], ADR_X23_12, add_x23_index(28), BR_X23, 255),
        false,
    );
    w(
        "ByteSwitch: loads_byte, one byte",
        &switch(0x7861_4b0b, &[], ADR_X23_12, add_x23_index(11), BR_X23, 255),
        false,
    );
    w(
        "ByteSwitch: loads_byte, zero-extended",
        &switch(0x38a1_4b0b, &[], ADR_X23_12, add_x23_index(11), BR_X23, 255),
        false,
    );
    w(
        "ByteSwitch: the load is an own access",
        &switch(0x3940_02eb, &[], ADR_X23_12, add_x23_index(11), BR_X23, 255),
        false,
    );
    w(
        "ByteSwitch: instructions[j + k + 1] == ADR_X23_12",
        &switch(LDRB, &[], 0x1000_0097, add_x23_index(11), BR_X23, 255),
        false,
    );
    w(
        "ByteSwitch: instructions[j + k + 2] == add_x23_index(t)",
        &switch(LDRB, &[], ADR_X23_12, add_x23_index(12), BR_X23, 255),
        false,
    );
    w(
        "ByteSwitch: instructions[j + k + 3] == BR_X23",
        &switch(LDRB, &[], ADR_X23_12, add_x23_index(11), 0xd61f_02c0, 255),
        false,
    );
    w(
        "ByteSwitch: accepts_run, the table's 256th word",
        &switch(LDRB, &[], ADR_X23_12, add_x23_index(11), BR_X23, 254),
        false,
    );
    let mut spoiled = usual(&[]);
    spoiled[4 + 200] = LOAD;
    w(
        "ByteSwitch: accepts_run(j + k + 4, 256, bb)",
        &spoiled,
        false,
    );
    // The piece's last words, with no exit after them: a block that goes on must have a word to go on to.
    let mut last = |clause, words: &[u32]| case(clause, words.to_vec(), false, false, None);
    last(
        "ByteSwitch: j + k + 4 + 256 <= len",
        &switch(LDRB, &[], ADR_X23_12, add_x23_index(11), BR_X23, 200),
    );
    last("Register: j + 1 < len", &[ADD]);
    last("Cut: j + 1 < len", &[CUT]);
    last("Either: j + 1 < len", &[ADD, bne(-4)]);
    last("Through: j + 1 < len", &[CUT, LOAD]);
    last("Own: j + 1 < len", &[OWN]);
    last(
        "Probes: j + length < len",
        &cat(&[&[CUT], &probes_words(22, 23, 8, 8, false)]),
    );
    last(
        "Probes: j + length < len, a store",
        &cat(&[&[CUT], &probes_words(22, 23, 8, 8, true)]),
    );
    last("Frame: j + 1 < len", &[FRAME]);
    last("Frame: j + 1 < len, a move", &[AWAY]);
    last("StackCut: j + 1 < len", &[SP_CUT]);
    last("StackMove: j + 1 < len", &[CUT, SP_FROM_CUT]);
    last("StackStep: j + 2 < len", &[STEP, PROBE]);
    last("StackAccess: j + 1 < len", &[STACK]);
    last("StackVia: j + 2 < len", &[STACK_TO_X23, LOAD]);
    last(
        "StackProbes: j + length < len",
        &stack_probes_words(22, 8, false),
    );
    last(
        "StackProbes: j + length < len, a store",
        &stack_probes_words(22, 8, true),
    );
    last("ShiftThrough by 0, mov xc, xc: j + 1 < len", &[CUT, SAME]);
    last("StackAt: j + 3 < len", &at(8, LOAD));
    last("ShiftThrough: j + 2 < len", &[CUT, shift_word(23, 8), LOAD]);
    // Whole pieces: the mark, the stop, the exits, the jumps and the floor calls, which go on to no word of theirs.
    let mut whole = |clause, words: Vec<u32>, displaced, described| {
        case(clause, words, displaced, described, None)
    };
    whole("Mark: described", mark(23, 24), false, true);
    whole("Mark: c != bb", mark(24, 24), false, false);
    whole("Mark: 0 <= c < 31", mark(31, 24), false, false);
    whole("Mark: 0 <= c < 31, at the edge", mark(30, 24), false, true);
    whole("Mark: c != frame_register()", mark(28, 24), false, false);
    whole(
        "Mark: the load's offset",
        vec![0xd260_0017 | 24 << 5, 0x397f_f81f | 23 << 5, 0],
        false,
        false,
    );
    whole("Mark: from the base", mark(23, 0), false, false);
    whole(
        "Mark: from the base, moved",
        cat(&[&[AWAY], &mark(23, 29)]),
        false,
        true,
    );
    whole(
        "Mark: from the base, moved: not x24",
        cat(&[&[AWAY], &mark(23, 24)]),
        false,
        false,
    );
    whole("Mark: the udf", mark(23, 24)[..2].to_vec(), false, false);
    whole(
        "Mark: 0 <= c < 31",
        vec![0xd260_031f, 0x397f_ffff, 0],
        false,
        false,
    );
    whole("Stop: described", vec![0xd420_00a0], false, true);
    whole("Exit: described", exit.to_vec(), false, true);
    whole(
        "Exit: a slot of the table",
        exit_words(table(false) - 16).to_vec(),
        false,
        false,
    );
    whole(
        "Exit: 0 <= guest",
        exit_words(table(false) + 3 * 4).to_vec(),
        false,
        false,
    );
    whole(
        "Exit: a slot is 4 bytes",
        exit_words(table(false) + (GUEST + 4) * 4 + 2).to_vec(),
        false,
        false,
    );
    whole(
        "Exit: guest + 4 < 2^32",
        exit_words(table(false) + (0xffff_fffc + 4) * 4).to_vec(),
        false,
        false,
    );
    whole(
        "Exit: guest + 4 < 2^32, at the edge",
        exit_words(table(false) + (0xffff_fffb + 4) * 4).to_vec(),
        false,
        true,
    );
    whole(
        "Exit: the table of the way, window",
        exit.to_vec(),
        true,
        false,
    );
    whole(
        "Exit: the table of the way, displaced",
        exit_displaced.to_vec(),
        false,
        false,
    );
    whole("Call: described", floor_call(0).to_vec(), false, true);
    whole("Resume: j + 5 < len", floor_call(8).to_vec(), false, false);
    whole("Call: !resumes(code)", floor_call(3).to_vec(), false, false);
    whole(
        "Call: !resumes(code), FloatAfter",
        floor_call(4).to_vec(),
        false,
        false,
    );
    whole(
        "Call: code < 256, at the edge",
        floor_call(255).to_vec(),
        false,
        true,
    );
    whole("Call: code < 256", floor_call(256).to_vec(), false, false);
    whole(
        "Call: floor_entry(code)",
        floor_call_at(FLOOR_PAGE + 8).to_vec(),
        false,
        false,
    );
    // The translator's whole jumps: described as a register word, the branch, the cut (or none displaced) and the
    // table jump.
    whole(
        "Jump: described",
        cat(&[&jump_words(1, 24), &exit]),
        false,
        true,
    );
    whole(
        "Jump: the zero register",
        cat(&[&jump_words(31, 24), &exit]),
        false,
        true,
    );
    whole(
        "Jump: a cbnz to the next word",
        cat(&[&jump_words(1, 0), &exit]),
        false,
        true,
    );
    whole(
        "Jump: the cut of another register",
        {
            let mut j = jump_words(1, 24);
            j[2] = 0x8b22_4317;
            cat(&[&j, &exit])
        },
        false,
        true,
    );
    whole(
        "Jump: in displaced code",
        cat(&[&jump_words(1, 24), &exit_displaced]),
        true,
        false,
    );
    whole(
        "Jump: the cbnz out of the piece",
        cat(&[&jump_words(1, 40), &exit]),
        false,
        false,
    );
    whole(
        "Jump: the cbnz's target without the cut",
        cat(&[&[CUT], &jump_words(1, 24), &[LOAD], &exit]),
        false,
        false,
    );
    whole(
        "Jump: the base moved",
        cat(&[&[AWAY], &jump_words(1, 24), &[BACK], &exit]),
        false,
        false,
    );
    whole(
        "DisplacedJump: described",
        cat(&[&displaced_jump_words(1, 20), &exit_displaced]),
        true,
        true,
    );
    whole(
        "DisplacedJump: the zero register",
        cat(&[&displaced_jump_words(31, 20), &exit_displaced]),
        true,
        true,
    );
    whole(
        "DisplacedJump: a cbnz to the next word",
        cat(&[&displaced_jump_words(1, 0), &exit_displaced]),
        true,
        true,
    );
    whole(
        "DisplacedJump: in the window",
        cat(&[&displaced_jump_words(1, 20), &exit]),
        false,
        false,
    );
    whole(
        "DisplacedJump: the cbnz out of the piece",
        cat(&[&displaced_jump_words(1, 36), &exit_displaced]),
        true,
        false,
    );
    whole(
        "DisplacedJump: the cbnz's target without the cut",
        cat(&[
            &[CUT],
            &displaced_jump_words(1, 20),
            &[LOAD],
            &exit_displaced,
        ]),
        true,
        false,
    );
    whole(
        "DisplacedJump: the base moved",
        cat(&[
            &[AWAY],
            &displaced_jump_words(1, 20),
            &[BACK],
            &exit_displaced,
        ]),
        true,
        false,
    );
    whole(
        "TableJump: described",
        cat(&[&[CUT], &tail(UBFIZ_X23)]),
        false,
        true,
    );
    whole(
        "TableJump: described, link",
        cat(&[&[CUT], &linked(UBFIZ_X23)]),
        false,
        true,
    );
    whole(
        "TableJump: described, after a frame load and its cut",
        cat(&[&[0xf940_0b97, add_cut_into(23, 24, 23)], &tail(UBFIZ_X23)]),
        false,
        true,
    );
    whole(
        "TableJump: !a.displaced",
        cat(&[&[CUT], &tail(UBFIZ_X23)]),
        true,
        false,
    );
    whole("TableJump: iface cut == 23", tail(UBFIZ_X23), false, false);
    whole(
        "TableJump: iface cut == 23, not x29",
        cat(&[&[CUT29], &tail(UBFIZ_X23)]),
        false,
        false,
    );
    whole(
        "TableJump: iface bb == 24",
        cat(&[&[AWAY, add_cut_into(1, 29, 23)], &tail(UBFIZ_X23)]),
        false,
        false,
    );
    whole(
        "TableJump: the words",
        vec![CUT, UBFIZ_X23, EOR_X23_TABLE, BFXIL_X23, BR_X23],
        false,
        false,
    );
    whole(
        "TableJump: br x23",
        vec![CUT, UBFIZ_X23, BFXIL_X23, EOR_X23_TABLE, 0xd61f_0040],
        false,
        false,
    );
    whole(
        "TableJump: j + 3 + link < len",
        vec![CUT, UBFIZ_X23, BFXIL_X23, EOR_X23_TABLE],
        false,
        false,
    );
    whole(
        "TableJump: the link words write x30 alone",
        vec![
            CUT,
            UBFIZ_X23,
            BFXIL_X23,
            EOR_X23_TABLE,
            LINK[0],
            LINK[1],
            ADD,
            BR_X23,
        ],
        false,
        false,
    );
    whole(
        "TableJump: three link words",
        vec![
            CUT,
            UBFIZ_X23,
            BFXIL_X23,
            EOR_X23_TABLE,
            LINK[0],
            LINK[1],
            BR_X23,
        ],
        false,
        false,
    );
    whole(
        "TableJump: br x23 after the link words",
        vec![
            CUT,
            UBFIZ_X23,
            BFXIL_X23,
            EOR_X23_TABLE,
            LINK[0],
            LINK[1],
            LINK[2],
            0xd61f_0040,
        ],
        false,
        false,
    );
    whole(
        "DisplacedTableJump: described",
        tail(ubfiz_x23(1)),
        true,
        true,
    );
    whole(
        "DisplacedTableJump: described, the zero register",
        tail(ubfiz_x23(31)),
        true,
        true,
    );
    whole(
        "DisplacedTableJump: described, link",
        linked(ubfiz_x23(1)),
        true,
        true,
    );
    whole(
        "DisplacedTableJump: a.displaced",
        tail(ubfiz_x23(1)),
        false,
        false,
    );
    whole(
        "DisplacedTableJump: iface bb == 24",
        cat(&[&[AWAY], &tail(ubfiz_x23(1))]),
        true,
        false,
    );
    whole(
        "DisplacedTableJump: the words",
        vec![ubfiz_x23(1), EOR_X23_TABLE, BFXIL_X23, BR_X23],
        true,
        false,
    );
    whole(
        "DisplacedTableJump: the ubfiz",
        tail(0xd37e_7c37 ^ 0x400),
        true,
        false,
    );
    whole(
        "DisplacedTableJump: j + 3 + link < len",
        vec![ubfiz_x23(1), BFXIL_X23, EOR_X23_TABLE],
        true,
        false,
    );
    whole(
        "DisplacedTableJump: br x23",
        vec![ubfiz_x23(1), BFXIL_X23, EOR_X23_TABLE, 0xd61f_0040],
        true,
        false,
    );
    whole(
        "DisplacedTableJump: the link words write x30 alone",
        vec![
            ubfiz_x23(1),
            BFXIL_X23,
            EOR_X23_TABLE,
            LINK[0],
            ADD,
            LINK[2],
            BR_X23,
        ],
        true,
        false,
    );
    whole(
        "ShiftThrough: described, displaced",
        cat(&[&[CUT, shift_word(23, -328), 0xfd40_02f6], &exit_displaced]),
        true,
        true,
    );
    // Displaced: what only the window allows.
    let d = |words: &[u32]| cat(&[words, &exit_displaced]);
    whole(
        "Register: sp ==> a.displaced: displaced",
        d(&[0x9100_001f]),
        true,
        true,
    );
    whole("StackCut: described, displaced", d(&[SP_CUT]), true, true);
    whole(
        "Probes: from == 31 ==> !a.displaced",
        d(&probes_words(22, 31, 8, 8, false)),
        true,
        false,
    );
    whole("StackStep: !a.displaced", d(&[STEP, PROBE]), true, false);
    whole("StackAccess: !a.displaced", d(&[STACK]), true, false);
    whole(
        "StackVia: !a.displaced",
        d(&[STACK_TO_X23, LOAD]),
        true,
        false,
    );
    whole(
        "StackProbes: !a.displaced",
        d(&stack_probes_words(22, 8, false)),
        true,
        false,
    );
    whole("StackAt: !a.displaced", d(&at(8, LOAD)), true, false);
    // iface_ok: the word reached first with what its block needs (the branch's target), then without.
    let mut twice = |clause, before: &[u32], spoil: u32, block: &[u32]| {
        let words = cat(&[before, &[bne(8)], &[spoil], block, &exit]);
        case(clause, words, false, false, None);
    };
    twice("Register: iface b == bb", &[], AWAY, &[ADD]);
    twice(
        "Register: iface needs_cut(c, cut)",
        &[CUT],
        SPOIL,
        &[ADD, LOAD],
    );
    twice("Cut: iface b == bb", &[], AWAY, &[CUT]);
    twice("Either: iface b == bb", &[], AWAY, &[bne(4)]);
    twice(
        "Either: iface needs_cut(c, cut)",
        &[CUT],
        SPOIL,
        &[bne(4), LOAD],
    );
    twice("Branch: iface b == bb", &[], AWAY, &[b_by(4)]);
    twice(
        "Branch: iface needs_cut(c, cut)",
        &[CUT],
        SPOIL,
        &[b_by(4), LOAD],
    );
    twice("Through: iface b == bb", &[CUT], AWAY, &[LOAD]);
    twice("Through: iface c == cut", &[CUT], SPOIL, &[LOAD]);
    twice("Own: iface b == bb", &[], AWAY, &[OWN]);
    twice("Mark: iface b == bb", &[], AWAY, &mark(23, 24));
    twice(
        "Probes: iface b == bb",
        &[CUT],
        AWAY,
        &probes_words(22, 23, 8, 8, false),
    );
    twice(
        "Probes: iface needs_cut(from, cut)",
        &[CUT],
        SPOIL,
        &probes_words(22, 23, 8, 8, false),
    );
    twice("Exit: iface bb == 24, reached twice", &[], AWAY, &[]);
    twice(
        "Jump: iface bb == 24, reached twice",
        &[],
        AWAY,
        &jump_words(1, 24),
    );
    twice("Frame: iface b == bb", &[], AWAY, &[FRAME]);
    twice(
        "Frame: iface needs_cut(c, cut)",
        &[CUT],
        SPOIL,
        &[FRAME, LOAD],
    );
    twice("StackCut: iface b == bb", &[], AWAY, &[SP_CUT]);
    twice(
        "StackCut: iface needs_cut(c, cut)",
        &[CUT],
        SPOIL,
        &[SP_CUT, LOAD],
    );
    twice("StackMove: iface b == bb", &[CUT], AWAY, &[SP_FROM_CUT]);
    twice("StackMove: iface c == cut", &[CUT], SPOIL, &[SP_FROM_CUT]);
    twice("StackStep: iface b == bb", &[], AWAY, &[STEP, PROBE]);
    twice(
        "StackStep: iface needs_cut(c, cut)",
        &[CUT],
        SPOIL,
        &[STEP, PROBE, LOAD],
    );
    twice("StackAccess: iface b == bb", &[], AWAY, &[STACK]);
    twice("StackVia: iface b == bb", &[], AWAY, &[STACK_TO_X23, LOAD]);
    twice(
        "StackVia: iface needs_cut(c, cut)",
        &[CUT29],
        SPOIL29,
        &[STACK_TO_X23, LOAD, LOAD29],
    );
    twice(
        "StackProbes: iface b == bb",
        &[],
        AWAY,
        &stack_probes_words(22, 8, false),
    );
    twice(
        "ShiftThrough by 0, mov xc, xc: iface b == bb",
        &[CUT],
        AWAY,
        &[SAME],
    );
    twice(
        "ShiftThrough by 0, mov xc, xc: iface c == cut",
        &[CUT],
        SPOIL,
        &[SAME, LOAD],
    );
    twice("StackAt: iface b == bb", &[], AWAY, &at(8, LOAD));
    twice(
        "StackAt: iface needs_cut(c, cut)",
        &[CUT29],
        SPOIL29,
        &[at(8, LOAD), vec![LOAD29]].concat(),
    );
    twice(
        "TableJump: iface cut == 23, reached twice",
        &[CUT],
        SPOIL,
        &tail(UBFIZ_X23),
    );
    twice(
        "ShiftThrough: iface c == cut",
        &[CUT],
        SPOIL,
        &[shift_word(23, 8), LOAD],
    );
    twice(
        "TableJump: iface bb == 24, reached twice",
        &[CUT],
        AWAY,
        &tail(UBFIZ_X23),
    );
    twice(
        "ShiftThrough: iface b == bb",
        &[CUT],
        AWAY,
        &[shift_word(23, 8), LOAD],
    );
    let words = cat(&[&[bne(8)], &[AWAY], &tail(ubfiz_x23(1))]);
    case(
        "DisplacedTableJump: iface bb == 24, reached twice",
        words,
        true,
        false,
        None,
    );
    // The displaced jump reached twice, displaced.
    let words = cat(&[
        &[bne(8)],
        &[AWAY],
        &displaced_jump_words(1, 20),
        &exit_displaced,
    ]);
    case(
        "DisplacedJump: iface bb == 24, reached twice",
        words,
        true,
        false,
        None,
    );
    // The stack step's size and its probe's offset, one past each bound no word decode.rs gives reaches (it gives only
    // multiples of 4 or of 4096 there).
    for k in [0xf001, -0xf001] {
        case(
            "StackStep: -0xf000 <= k <= 0xf000, past (made up)",
            cat(&[&[MADE_UP, PROBE], &exit]),
            false,
            false,
            Some(Step::Plain(vec![(
                Reg::Sp,
                Made::AddConstant(Source::Reg(Reg::Sp), k),
            )])),
        );
    }
    for off in [0x401, -0x401] {
        case(
            "StackStep: -0x400 <= off <= 0x400, past (made up)",
            cat(&[&[STEP, MADE_UP], &exit]),
            false,
            false,
            Some(access(Reg::Sp, off, 4, &[], None)),
        );
    }
    // Bounds no word decode.rs knows reaches: [`MADE_UP`] is given that meaning.
    let mut made_up = |clause, before: &[u32], step: Step, described| {
        case(
            clause,
            cat(&[before, &[MADE_UP], &exit]),
            false,
            described,
            Some(step),
        );
    };
    let x = Reg::X;
    made_up(
        "Register: one register (rd)",
        &[],
        Step::Plain(vec![(x(0), Made::Unknown), (x(1), Made::Unknown)]),
        false,
    );
    let frame_at = |off: i64| {
        Step::Access(Access {
            base: Base::Reg(Source::Reg(x(28))),
            offset: Offset::Constant(off, off),
            bytes: 8,
            write: false,
            loads: vec![(x(0), Made::Unknown)],
            moved: None,
        })
    };
    made_up(
        "Frame: off + 8 <= 256, at the edge",
        &[],
        frame_at(248),
        true,
    );
    made_up("Frame: off + 8 <= 256, past", &[], frame_at(249), false);
    made_up("Frame: 0 <= off, at the edge", &[], frame_at(0), true);
    made_up("Frame: 0 <= off, past", &[], frame_at(-1), false);
    // A stack access's offset and move, one past each bound no word decode.rs gives reaches (it gives only multiples
    // of 16 there).
    made_up(
        "StackAccess: -0x400 <= off, at the edge (made up)",
        &[],
        access(Reg::Sp, -0x400, 8, &[0], None),
        true,
    );
    made_up(
        "StackAccess: -0x400 <= off, past (made up)",
        &[],
        access(Reg::Sp, -0x401, 8, &[0], None),
        false,
    );
    for (v, described) in [
        (0x400, true),
        (0x401, false),
        (-0x400, true),
        (-0x401, false),
    ] {
        made_up(
            "StackAccess: -0x400 <= moved <= 0x400 (made up)",
            &[],
            access(Reg::Sp, 0, 8, &[0], Some(Moved::By(v))),
            described,
        );
    }
    made_up(
        "Frame: one offset",
        &[],
        Step::Access(Access {
            base: Base::Reg(Source::Reg(x(28))),
            offset: Offset::Constant(8, 16),
            bytes: 8,
            write: false,
            loads: vec![(x(0), Made::Unknown)],
            moved: None,
        }),
        false,
    );
    made_up(
        "Through: -0x1_0000 <= off",
        &[CUT],
        access(x(23), -0x1_0001, 1, &[], None),
        false,
    );
    made_up(
        "Through: -0x1_0000 <= off, at the edge",
        &[CUT],
        access(x(23), -0x1_0000, 1, &[], None),
        true,
    );
    made_up(
        "Through: 1 <= bytes",
        &[CUT],
        access(x(23), 0, 0, &[], None),
        false,
    );
    made_up(
        "Through: off + bytes <= 0x1_0000",
        &[CUT],
        access(x(23), 0xfff1, 16, &[], None),
        false,
    );
    made_up(
        "Own: 1 <= bytes <= 16",
        &[],
        Step::Access(Access {
            bytes: 17,
            ..own_access()
        }),
        false,
    );
    made_up(
        "Own: 1 <= bytes <= 16, at the edge",
        &[],
        Step::Access(Access {
            bytes: 16,
            ..own_access()
        }),
        true,
    );
    made_up(
        "Own: 1 <= bytes",
        &[],
        Step::Access(Access {
            bytes: 0,
            ..own_access()
        }),
        false,
    );
    made_up(
        "Own: reg_ok(rt2, bb)",
        &[],
        Step::Access(Access {
            loads: vec![(x(0), Made::Unknown), (x(24), Made::Unknown)],
            ..own_access()
        }),
        false,
    );
    made_up(
        "Own: not written back",
        &[],
        Step::Access(Access {
            moved: Some(Moved::By(8)),
            ..own_access()
        }),
        false,
    );
    made_up(
        "Probes (StackStep's probe): -0x400 <= off",
        &[STEP],
        access(Reg::Sp, -0x404, 4, &[], None),
        false,
    );
    made_up(
        "Probes (StackStep's probe): -0x400 <= off, at the edge",
        &[STEP],
        access(Reg::Sp, -0x400, 4, &[], None),
        true,
    );
    made_up(
        "StackStep: the probe at one place",
        &[STEP],
        Step::Access(Access {
            offset: Offset::Constant(0, 4),
            ..match access(Reg::Sp, 0, 4, &[], None) {
                Step::Access(a) => a,
                _ => unreachable!(),
            }
        }),
        false,
    );
    made_up(
        "StackAccess: -0x400 <= off",
        &[],
        access(Reg::Sp, -0x410, 16, &[], None),
        false,
    );
    made_up(
        "StackAccess: 1 <= bytes",
        &[],
        access(Reg::Sp, 0, 0, &[], None),
        false,
    );
    made_up(
        "StackAccess: off + bytes <= 0x1_0000",
        &[],
        access(Reg::Sp, 0xfff1, 16, &[], None),
        false,
    );
    made_up(
        "StackAccess: -0x400 <= moves",
        &[],
        access(Reg::Sp, 0, 16, &[], Some(Moved::By(-0x410))),
        false,
    );
    made_up(
        "StackAccess: moves <= 0x400",
        &[],
        access(Reg::Sp, 0, 16, &[], Some(Moved::By(0x410))),
        false,
    );
    made_up(
        "StackAccess: moves <= 0x400, at the edge",
        &[],
        access(Reg::Sp, 0, 16, &[], Some(Moved::By(0x400))),
        true,
    );
    made_up(
        "StackAccess: moves != 0 ==> off == 0 || off == moves",
        &[],
        access(Reg::Sp, 8, 8, &[], Some(Moved::By(16))),
        false,
    );
    made_up(
        "StackAccess: moved by a register",
        &[],
        access(
            Reg::Sp,
            0,
            16,
            &[],
            Some(Moved::ByRegister(Source::Reg(x(3)))),
        ),
        false,
    );
    made_up(
        "StackAccess: one place",
        &[],
        Step::Access(Access {
            offset: Offset::Constant(0, 8),
            ..match access(Reg::Sp, 0, 8, &[], None) {
                Step::Access(a) => a,
                _ => unreachable!(),
            }
        }),
        false,
    );
    made_up(
        "StackVia: 1 <= bytes <= 0x1_0000",
        &[STACK_TO_X23],
        access(x(23), 0, 0x1_0001, &[], None),
        false,
    );
    made_up(
        "StackVia: 1 <= bytes <= 0x1_0000, at the edge",
        &[STACK_TO_X23],
        access(x(23), 0, 0x1_0000, &[], None),
        true,
    );
    made_up(
        "StackVia: 1 <= bytes",
        &[STACK_TO_X23],
        access(x(23), 0, 0, &[], None),
        false,
    );
    made_up(
        "StackAt: 1 <= bytes",
        &[movx_c(23, 8), add_from_c(23, 31)],
        access(x(23), 0, 0, &[], None),
        false,
    );
    made_up(
        "ShiftThrough: k + bytes <= 0x1_0000",
        &[CUT, shift_word(23, 8)],
        access(x(23), 0, 0xfff9, &[], None),
        false,
    );
    made_up(
        "ShiftThrough: k + bytes <= 0x1_0000, at the edge",
        &[CUT, shift_word(23, 8)],
        access(x(23), 0, 0xfff8, &[], None),
        true,
    );
    made_up(
        "ShiftThrough: 1 <= bytes",
        &[CUT, shift_word(23, 8)],
        access(x(23), 0, 0, &[], None),
        false,
    );
    made_up(
        "ShiftThrough: loads two registers at most",
        &[CUT, shift_word(23, 8)],
        Step::Access(Access {
            loads: vec![
                (x(0), Made::Unknown),
                (x(1), Made::Unknown),
                (x(2), Made::Unknown),
            ],
            ..match access(x(23), 0, 8, &[], None) {
                Step::Access(a) => a,
                _ => unreachable!(),
            }
        }),
        false,
    );
    case(
        "TableJump: a link word writing x30 and sp",
        vec![
            CUT,
            UBFIZ_X23,
            BFXIL_X23,
            EOR_X23_TABLE,
            LINK[0],
            LINK[1],
            MADE_UP,
            BR_X23,
        ],
        false,
        false,
        Some(Step::Plain(vec![
            (x(30), Made::Unknown),
            (Reg::Sp, Made::Unknown),
        ])),
    );
    let mut wrong = Vec::new();
    for c in &all {
        let made_up = c.made_up.clone();
        let decode_word = move |word: u32| match &made_up {
            Some(step) if word == MADE_UP => step.clone(),
            _ => decode(word),
        };
        let got = describe_with(&c.words, c.displaced, &decode_word);
        if got.is_ok() != c.described {
            wrong.push(format!("{}: {got:?}", c.clause));
        }
    }
    assert!(
        wrong.is_empty(),
        "described where compose.rs says otherwise:\n{}",
        wrong.join("\n")
    );
    println!("conditions: {}", all.len());
}

/// `ldr x0, [x24, w1, uxtw]` as decode.rs gives it.
fn own_access() -> Access {
    match decode(0xf861_4b00) {
        Step::Access(a) => a,
        other => panic!("{other:?}"),
    }
}

#[derive(Default)]
struct Count {
    pieces: u64,
    described: u64,
    forms: u64,
    forms_described: u64,
    /// Why pieces are not described, by the kind of the word that stops them, and an example.
    why: BTreeMap<String, (u64, String)>,
}

#[test]
fn the_composition_covers_this_much_of_the_instruction_list() {
    let all = forms::all();
    let mut rng = fastrand::Rng::with_seed(0x2545_f491_4f6c_dd1d);
    let mut counts = [Count::default(), Count::default()];
    for form in all {
        for (displaced, count) in [false, true].into_iter().zip(counts.iter_mut()) {
            let mut every = true;
            let mut any = false;
            for _ in 0..8 {
                let word = form.word(rng.u32(..));
                let Some(words) = translated(&[word], LookAhead::None, displaced) else {
                    continue;
                };
                any = true;
                count.pieces += 1;
                match describe(&words, displaced) {
                    Ok(_) => count.described += 1,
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
    for (displaced, count) in [false, true].into_iter().zip(&counts) {
        println!(
            "displaced {displaced}: forms {} of which every piece described {}; pieces {} described {}",
            count.forms, count.forms_described, count.pieces, count.described
        );
        let mut why: Vec<_> = count.why.iter().collect();
        why.sort_by_key(|(_, (n, _))| std::cmp::Reverse(*n));
        for (kind, (n, example)) in why.iter().take(25) {
            println!("    {n} {kind}: e.g. {example}");
        }
    }
    // Measured 2026-11-28 (seventh run): every piece is described. Each figure rests on the meaning of each word, which
    // is a hypothesis taken from decode.rs (compose.rs `all_meant`): `step` is still free.
    let measured = counts.map(|c| (c.forms, c.forms_described, c.pieces, c.described));
    assert_eq!(
        measured,
        [(4429, 4429, 35432, 35432), (4429, 4429, 35432, 35432)]
    );
}

// ---- The interrupt bound (statement/interrupt.rs).

const INTERRUPT: &str = include_str!("../statement/interrupt.rs");

/// interrupt.rs `goes_to`: each word a block owns, with the words it can go on to inside the piece.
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
        Desc::Either { j, by, .. } => vec![(j, vec![j + 1, j + by / 4])],
        Desc::Branch { j, by, .. } => vec![(j, vec![j + by / 4])],
        Desc::Stop { j } => vec![(j, vec![])],
        Desc::Mark { j, .. } => line(j, 3, true),
        Desc::Probes { j, store, .. } => line(j, if store { 5 } else { 4 }, false),
        Desc::Exit { j, .. } => line(j, 4, true),
        Desc::Call { j, .. } => line(j, 5, true),
        Desc::Resume { j, .. } => line(j, 5, false),
        Desc::StackStep { j, .. } | Desc::StackVia { j, .. } | Desc::ShiftThrough { j, .. } => {
            line(j, 2, false)
        }
        Desc::StackProbes { j, store, .. } => line(j, if store { 4 } else { 3 }, false),
        Desc::StackAt { j, .. } => line(j, 3, false),
        Desc::TableJump { j, link } | Desc::DisplacedTableJump { j, link, .. } => {
            line(j, 4 + if link { 3 } else { 0 }, true)
        }
        Desc::ByteSwitch { j, k, .. } => {
            let mut v = line(j, k + 3, false);
            v.push((j + k + 3, (j + k + 4..j + k + 260).collect()));
            v
        }
        Desc::Register { j, .. }
        | Desc::Cut { j, .. }
        | Desc::Through { j, .. }
        | Desc::Own { j, .. }
        | Desc::Frame { j, .. }
        | Desc::StackCut { j, .. }
        | Desc::StackMove { j, .. }
        | Desc::StackAccess { j, .. } => line(j, 1, false),
    }
}

/// interrupt.rs `ranked`: a rank below `len` for each word that every move inside the piece raises (the order in
/// which a depth-first walk leaves the words, reversed); else a word of a loop.
fn rank(descs: &[Desc], len: usize) -> Result<Vec<i64>, usize> {
    rank_looking(descs, len, &[])
}

/// statement.rs `look_load`: `ldr x23, [x28, #248]`.
const LOOK: u32 = 0xf940_7f97;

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

/// interrupt.rs `ranked_looking`: [`rank`] where a move onto a word of `looks` need not raise the rank, and those
/// words rank -1.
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

/// interrupt.rs `goes_to` of each block kind: a branch where it goes, and also to the next where conditional; a stop
/// nowhere; a mark's three words, an exit's four, a call's five and a jump's four (seven with a call) each to the
/// next but the last, which leaves; a probe's four (five storing), a stack probe's three (four storing), a stack
/// step's two, a stack access through x23's three and a resuming call's five each to the next; every other block's
/// one word to the next.
#[test]
fn each_block_goes_where_interrupt_rs_says() {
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
    let (bb, cut) = (24, 31);
    assert_eq!(
        goes(&Desc::Either {
            j: 2,
            by: 12,
            bb,
            cut
        }),
        vec![(2, vec![3, 5])]
    );
    assert_eq!(
        goes(&Desc::Branch {
            j: 2,
            by: -8,
            bb,
            cut
        }),
        vec![(2, vec![0])]
    );
    assert_eq!(goes(&Desc::Stop { j: 2 }), vec![(2, vec![])]);
    assert_eq!(goes(&Desc::Mark { j: 1, bb, c: 22 }), on(1, 3, true));
    let probes = |store: bool| Desc::Probes {
        j: 1,
        c: 22,
        from: 31,
        off: 8,
        bytes: 8,
        store,
        bb,
    };
    assert_eq!(goes(&probes(false)), on(1, 4, false));
    assert_eq!(goes(&probes(true)), on(1, 5, false));
    assert_eq!(goes(&Desc::Exit { j: 1, guest: 0 }), on(1, 4, true));
    assert_eq!(goes(&Desc::Call { j: 1, code: 1 }), on(1, 5, true));
    assert_eq!(
        goes(&Desc::Resume {
            j: 1,
            code: 3,
            bb,
            cut
        }),
        on(1, 5, false)
    );
    assert_eq!(
        goes(&Desc::StackStep {
            j: 1,
            k: 16,
            off: 0,
            bb,
            cut
        }),
        on(1, 2, false)
    );
    let stack_probes = |store: bool| Desc::StackProbes {
        j: 1,
        c: 22,
        bytes: 8,
        store,
        bb,
    };
    assert_eq!(goes(&stack_probes(false)), on(1, 3, false));
    assert_eq!(goes(&stack_probes(true)), on(1, 4, false));
    let at = Desc::StackAt {
        j: 1,
        off: 8,
        rt: 0,
        rt2: 31,
        bytes: 8,
        bb,
        cut,
    };
    assert_eq!(goes(&at), on(1, 3, false));
    assert_eq!(goes(&Desc::TableJump { j: 1, link: false }), on(1, 4, true));
    assert_eq!(goes(&Desc::TableJump { j: 1, link: true }), on(1, 7, true));
    assert_eq!(
        goes(&Desc::StackMove { j: 1, bb, cut: 23 }),
        on(1, 1, false)
    );
}

/// statement.rs `looks_at` by the fields it fixes, as [`looks`] reads them: the load `ldr x23, [x28, #248]`
/// (0xf940_7f97) whole, and of `cbnz x23` (C6.2.47: bits 31 to 24 and Rt in 4 to 0) all but imm19.
#[test]
fn a_look_refuses_each_fixed_field_changed() {
    let (load, cbnz) = (0xf940_7f97u32, 0xb500_00d7u32);
    assert_eq!(looks(&[load, cbnz]), vec![true, false]);
    for w in one_bit_apart(load, 0, 31) {
        assert_eq!(looks(&[w, cbnz]), vec![false, false], "{w:#x}");
    }
    for w in [one_bit_apart(cbnz, 24, 31), one_bit_apart(cbnz, 0, 4)].concat() {
        assert_eq!(looks(&[load, w]), vec![false, false], "{w:#x}");
    }
    for w in one_bit_apart(cbnz, 5, 23) {
        assert_eq!(looks(&[load, w]), vec![true, false], "{w:#x}");
    }
}

/// A loop that does not pass the first word is found where it closes, at the word it goes back to; and a word two
/// words go to ranks above both (`b.eq` over one word, then that word, then the joined word).
#[test]
fn the_walk_finds_a_loop_past_the_first_word_and_ranks_a_joined_word_once() {
    let (bb, cut) = (24, 31);
    let one = |j: i64| Desc::Register {
        j,
        rd: 0,
        sp: false,
        bb,
        cut,
    };
    let looped = [
        one(0),
        one(1),
        Desc::Branch {
            j: 2,
            by: -4,
            bb,
            cut,
        },
    ];
    assert_eq!(rank(&looped, 3), Err(1));
    let joined = [
        Desc::Either {
            j: 0,
            by: 8,
            bb,
            cut,
        },
        one(1),
        one(2),
    ];
    assert_eq!(rank(&joined, 3), Ok(vec![0, 1, 2]));
}

/// The most words a run of the piece makes from its first: the longest path of moves from word 0.
fn longest(descs: &[Desc], len: usize, ranks: &[i64]) -> usize {
    let mut order: Vec<usize> = (0..len).collect();
    order.sort_by_key(|&i| ranks[i]);
    let mut far = vec![0usize; len];
    far[0] = 1;
    let moves: Vec<(i64, Vec<i64>)> = descs.iter().flat_map(goes).collect();
    for &i in &order {
        if far[i] == 0 {
            continue;
        }
        for (_, ts) in moves.iter().filter(|(from, _)| *from == i as i64) {
            for &t in ts.iter().filter(|&&t| (0..len as i64).contains(&t)) {
                far[t as usize] = far[t as usize].max(far[i] + 1);
            }
        }
    }
    far.into_iter().max().unwrap_or(0)
}

/// A pin line of interrupt.rs: `ranked`, or `ranked_looking` where a look in the code ranks -1.
fn rank_pin(name: &str, descs: &[Desc], ranks: &[i64]) -> String {
    let looking = ranks.iter().any(|&r| r < 0);
    let descs: Vec<String> = descs.iter().map(Desc::verus).collect();
    let ranks: Vec<String> = ranks.iter().map(i64::to_string).collect();
    format!(
        "proof fn pin_ranked_{name}() {{ assert({}(seq![{}], seq![{}], {})) by (compute); }}",
        if looking { "ranked_looking" } else { "ranked" },
        descs.join(", "),
        ranks.join(", "),
        ranks.len()
    )
}

/// Hand-written moves: a line, a branch forward, a branch back to the word before (a loop), a branch to itself, and
/// an out-of-line path that comes back to the main line (no loop).
#[test]
fn a_rank_exists_exactly_where_the_moves_make_no_loop() {
    let reg = |j: i64| Desc::Register {
        j,
        rd: 0,
        sp: false,
        bb: 24,
        cut: 31,
    };
    let branch = |j: i64, by: i64| Desc::Branch {
        j,
        by,
        bb: 24,
        cut: 31,
    };
    let either = |j: i64, by: i64| Desc::Either {
        j,
        by,
        bb: 24,
        cut: 31,
    };
    let stop = |j: i64| Desc::Stop { j };
    // The rank found raises every move (interrupt.rs `rank_step`) and is below the length (`ranks_below`).
    let raises = |descs: &[Desc], len: usize| {
        let ranks = rank(descs, len).expect("no loop");
        let below = ranks.iter().all(|&r| (0..len as i64).contains(&r));
        let up = descs.iter().flat_map(goes).all(|(i, ts)| {
            ts.iter()
                .filter(|&&t| (0..len as i64).contains(&t))
                .all(|&t| ranks[i as usize] < ranks[t as usize])
        });
        below && up
    };
    assert!(raises(&[reg(0), reg(1), stop(2)], 3));
    assert!(raises(&[branch(0, 8), stop(1), stop(2)], 3));
    assert!(raises(&[either(0, 8), reg(1), stop(2)], 3));
    assert_eq!(rank(&[reg(0), branch(1, -4), stop(2)], 3), Err(0));
    assert_eq!(rank(&[branch(0, 0)], 1), Err(0));
    assert_eq!(rank(&[either(0, 0), stop(1)], 2), Err(0));
    // 0 goes out of line to 2, which comes back to 1.
    assert_eq!(
        rank(&[branch(0, 8), stop(1), branch(2, -4)], 3),
        Ok(vec![0, 2, 1])
    );
    // A move out of the piece is no move inside it.
    assert_eq!(rank(&[branch(0, 400)], 1), Ok(vec![0]));
    // Nor is a move to the word just past the piece.
    assert_eq!(rank(&[reg(0)], 1), Ok(vec![0]));
    assert_eq!(
        longest(&[branch(0, 8), stop(1), branch(2, -4)], 3, &[0, 2, 1]),
        3
    );
    assert_eq!(longest(&[reg(0), reg(1), stop(2)], 3, &[0, 1, 2]), 3);
    // The words a multi-word block owns go on to the next, but the last of an exit, a mark and a floor call leaves.
    let exit = Desc::Exit { j: 0, guest: 0 };
    assert_eq!(
        goes(&exit),
        vec![(0, vec![1]), (1, vec![2]), (2, vec![3]), (3, vec![])]
    );
    let call = Desc::Call { j: 1, code: 0 };
    assert_eq!(goes(&call).last(), Some(&(5, vec![])));
    // A floor call the executor goes on from returns to its next word.
    let resume = Desc::Resume {
        j: 1,
        code: 8,
        bb: 24,
        cut: 31,
    };
    assert_eq!(
        goes(&resume),
        vec![
            (1, vec![2]),
            (2, vec![3]),
            (3, vec![4]),
            (4, vec![5]),
            (5, vec![6])
        ]
    );
    let switch = Desc::ByteSwitch {
        j: 2,
        n: 1,
        t: 11,
        k: 3,
        bb: 24,
    };
    let mut moves: Vec<(i64, Vec<i64>)> = (2..8).map(|i| (i, vec![i + 1])).collect();
    moves.push((8, (9..265).collect()));
    assert_eq!(goes(&switch), moves);
    let table = Desc::TableJump { j: 0, link: true };
    assert_eq!(goes(&table).len(), 7);
    assert_eq!(goes(&table).last(), Some(&(6, vec![])));
}

/// statement.rs `looks_at`, by hand-written words: the look's load `ldr x23, [x28, #248]` then `cbnz x23` starts a
/// look; the load before `cbnz x0` or `cbz x23`, another frame word's load, or the load last in the piece, does not.
#[test]
fn a_look_is_the_load_of_the_flag_then_cbnz_x23() {
    const ADD: u32 = 0x9100_0400; // add x0, x0, #1
    assert_eq!(looks(&[LOOK, 0xb500_00d7, ADD]), vec![true, false, false]);
    assert_eq!(looks(&[ADD, LOOK, 0xb5ff_ffd7]), vec![false, true, false]);
    assert_eq!(looks(&[LOOK, 0xb500_00c0]), vec![false, false]);
    assert_eq!(looks(&[LOOK, 0xb400_00d7]), vec![false, false]);
    assert_eq!(looks(&[LOOK, 0x3500_00d7]), vec![false, false]);
    assert_eq!(looks(&[0xf940_7b97, 0xb500_00d7]), vec![false, false]);
    assert_eq!(looks(&[ADD, LOOK]), vec![false, false]);
}

/// The guest branches to themselves are loops inside one piece even with no look-ahead, and so is a countdown with
/// look-ahead: each is a part a branch inside the piece goes back to, which starts with the look in the code (native.rs
/// `heads`), so the loop has no rank but passes the look, and has a rank looking (interrupt.rs `ranked_looking`).
#[test]
fn every_loop_passes_a_look() {
    for (name, code, looped) in [
        ("b .", vec![0x1400_0000u32], true),
        ("cbnz x0, .", vec![0xb500_0000], true),
        ("tbz x0, #0, .", vec![0x3600_0000], true),
        ("b.ne .", vec![0x5400_0001], true),
        ("b .+4", vec![0x1400_0001], false),
        (
            "subs x0, x0, #1; b.ne .-4",
            vec![0xf100_0400, 0x54ff_ffe1],
            false,
        ),
        ("ret", vec![0xd65f_03c0], false),
        ("svc #0", vec![0xd400_0001], false),
    ] {
        for displaced in [false, true] {
            let words = translated(&code, LookAhead::None, displaced).expect(name);
            let descs = describe(&words, displaced).expect(name);
            let at = looks(&words);
            assert_eq!(rank(&descs, words.len()).is_err(), looped, "{name}");
            // The look starts the piece, where the loop's part starts; a piece with no loop has none.
            let want: Vec<usize> = if looped { vec![0] } else { vec![] };
            let got: Vec<usize> = (0..words.len()).filter(|&i| at[i]).collect();
            assert_eq!(got, want, "{name}");
            let ranks = rank_looking(&descs, words.len(), &at).expect(name);
            assert_eq!(
                ranks.iter().filter(|&&r| r < 0).count(),
                want.len(),
                "{name}"
            );
        }
    }
    // With full look-ahead: a branch forward inside the piece makes no loop and no look; a call to itself goes back
    // onto the look that starts the piece.
    for displaced in [false, true] {
        let forward = [0x1400_0002, 0x9100_0400, 0x9100_0400, 0xd65f_03c0];
        let words = translated(&forward, LookAhead::Full, displaced).expect("forward");
        assert!(looks(&words).iter().all(|&l| !l));
        let words = translated(&[0x9400_0000], LookAhead::Full, displaced).expect("call itself");
        let descs = describe(&words, displaced).expect("call itself");
        let at = looks(&words);
        assert_eq!(
            (0..words.len()).filter(|&i| at[i]).collect::<Vec<_>>(),
            vec![0]
        );
        assert!(rank(&descs, words.len()).is_err());
        assert!(rank_looking(&descs, words.len(), &at).is_ok());
    }
    // A call back into the middle of a part has no entry there: its exit leaves the piece, which holds no loop and
    // no look.
    for displaced in [false, true] {
        let words = translated(
            &[0x9100_0400, 0x9100_0400, 0x97ff_ffff],
            LookAhead::Full,
            displaced,
        )
        .expect("call back mid-part");
        assert!(looks(&words).iter().all(|&l| !l), "{words:08x?}");
        let descs = describe(&words, displaced).expect("call back mid-part");
        assert!(rank(&descs, words.len()).is_ok());
    }
    // With look-ahead, the countdown's loop is inside one piece too, and passes its look.
    for displaced in [false, true] {
        let words = translated(
            &[0xf100_0400, 0x54ff_ffe1],
            LookAhead::Bounded(16),
            displaced,
        )
        .expect("countdown");
        let descs = describe(&words, displaced).expect("countdown");
        assert!(rank(&descs, words.len()).is_err());
        let at = looks(&words);
        assert_eq!(at.iter().filter(|&&l| l).count(), 1);
        assert!(at[0]);
        assert!(rank_looking(&descs, words.len(), &at).is_ok());
    }
}

/// interrupt.rs `begins` marks words, so each guest instruction begins at a word of its own (`HostCode::begins`): `nop`,
/// which needs no code, gets a host `nop`; a piece of `nop; nop; add x0, x0, #1; ret` begins its four instructions at
/// four words, in order, the first at word 0, the two `nop`s as two host `nop`s.
#[test]
fn every_guest_instruction_begins_at_a_word_of_its_own() {
    const NOP: u32 = 0xd503_201f;
    let request = |look_ahead| NativeRequest {
        look_ahead,
        exact_replay: true,
        stop: false,
        step: false,
    };
    for displaced in [false, true] {
        let way = Way::InProcess {
            slot: SLOT,
            displaced,
            kept: Kept::USUAL,
        };
        let one = translate_instructions::<Arm64>(
            &NOP.to_le_bytes(),
            GUEST,
            &request(LookAhead::None),
            &way,
            &(),
        )
        .expect("nop");
        assert_eq!(one.code().begins, vec![0]);
        assert_eq!(one.bytes()[..4], NOP.to_le_bytes());
        let code = [NOP, NOP, 0x9100_0400, 0xd65f_03c0];
        let bytes: Vec<u8> = code.iter().flat_map(|w| w.to_le_bytes()).collect();
        let four = translate_instructions::<Arm64>(
            &bytes,
            GUEST,
            &request(LookAhead::Bounded(16)),
            &way,
            &(),
        )
        .expect("four");
        let begins = &four.code().begins;
        assert_eq!(begins.len(), 4, "{begins:?}");
        assert_eq!(begins[0], 0);
        assert!(begins.windows(2).all(|w| w[0] < w[1]), "{begins:?}");
        // The two `nop`s are two host `nop`s (the first after the count's add, which begins the piece).
        let nops = four
            .bytes()
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|w| u32::from_le_bytes(**w) == NOP)
            .count();
        assert_eq!(nops, 2);
    }
}

/// A loop head whose part is entered with words before its look (the window way keeps u and the base elsewhere here,
/// float_status.c's loop at 0x10135ec, with look-ahead 16) begins at its look, not at those words: the first guest
/// instruction's begin is the look's word, and no begin is before it.
#[test]
fn a_loop_head_entered_with_words_before_its_look_begins_at_the_look() {
    let code: [u32; 10] = [
        0x9bcf_7d4b,
        0xf100_255f,
        0xd100_0529,
        0xd343_fd6b,
        0x1b0d_a96c,
        0xaa0b_03ea,
        0x321c_058c,
        0x381f_ff8c,
        0x54ff_ff08,
        0x1400_0003,
    ];
    let words = translated(&code, LookAhead::Bounded(16), false).expect("the loop");
    let at: Vec<usize> = looks(&words)
        .iter()
        .enumerate()
        .filter_map(|(i, &l)| l.then_some(i))
        .collect();
    assert_eq!(at.len(), 1, "{words:08x?}");
    assert!(at[0] > 0, "words enter the part before its look");
    let bytes: Vec<u8> = code.iter().flat_map(|w| w.to_le_bytes()).collect();
    let request = NativeRequest {
        look_ahead: LookAhead::Bounded(16),
        exact_replay: true,
        stop: false,
        step: false,
    };
    let way = Way::InProcess {
        slot: SLOT,
        displaced: false,
        kept: Kept::USUAL,
    };
    let out =
        translate_instructions::<Arm64>(&bytes, GUEST, &request, &way, &()).expect("the loop");
    assert_eq!(out.code().begins.first(), Some(&(4 * at[0] as u32)));
}

/// interrupt.rs `looks_ranked` asks of each word ranked below 0 that it is a look and begins a guest instruction: for
/// every pin, the words its rank line ranks -1 are the looks in its words, and each is one where the translator's
/// position map begins a guest instruction (`HostCode::begins`, interrupt.rs `begins_at`).
#[test]
fn every_look_of_a_pin_is_ranked_below_0_and_begins_a_guest_instruction() {
    let mut looked = 0;
    for (name, code, look_ahead, displaced) in pinned() {
        let request = NativeRequest {
            look_ahead,
            exact_replay: true,
            stop: false,
            step: false,
        };
        let way = Way::InProcess {
            slot: SLOT,
            displaced,
            kept: Kept::USUAL,
        };
        let bytes: Vec<u8> = code.iter().flat_map(|w| w.to_le_bytes()).collect();
        let out = translate_instructions::<Arm64>(&bytes, GUEST, &request, &way, &()).expect(name);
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
        let Some(line) = INTERRUPT
            .lines()
            .find(|l| l.starts_with(&format!("proof fn pin_ranked_{name}()")))
        else {
            continue;
        };
        let ranks = &line[line.rfind("seq![").expect("a rank") + 5..];
        let ranks: Vec<i64> = ranks[..ranks.find(']').expect("a rank's end")]
            .split(", ")
            .map(|r| r.parse().expect("a rank"))
            .collect();
        let below: Vec<usize> = (0..ranks.len()).filter(|&i| ranks[i] < 0).collect();
        assert_eq!(below, at, "{name}");
        looked += at.len();
    }
    // The loop pins: the self branches 1 each, the counted loops 1 each, the tested loops 2 each (the loop and its
    // copy), the post-load and post-store loops 1 each.
    assert_eq!(looked, 2 + 2 + 2 * 4 + 2);
}

#[test]
fn every_rank_pin_of_the_interrupt_bound_is_what_the_translator_emits_ranked() {
    let lines: Vec<&str> = INTERRUPT
        .lines()
        .filter(|l| l.starts_with("proof fn pin_ranked_"))
        .collect();
    let made: Vec<String> = pinned()
        .iter()
        .filter_map(|(name, code, look_ahead, displaced)| {
            let words = translated(code, *look_ahead, *displaced)?;
            let descs = describe(&words, *displaced).ok()?;
            let ranks = rank_looking(&descs, words.len(), &looks(&words)).ok()?;
            Some(rank_pin(name, &descs, &ranks))
        })
        .collect();
    if lines != made {
        for line in &made {
            println!("{line}");
        }
    }
    assert_eq!(
        lines, made,
        "each rank pin is the rank of a pin of compose.rs"
    );
}

#[test]
fn no_piece_of_the_instruction_list_holds_a_loop() {
    let all = forms::all();
    let mut rng = fastrand::Rng::with_seed(0x2545_f491_4f6c_dd1d);
    // Per way: pieces, ranked, the most words a run makes from a piece's first, the most words of a piece.
    let mut counts = [(0u64, 0u64, 0usize, 0usize); 2];
    for form in all {
        for (displaced, count) in [false, true].into_iter().zip(counts.iter_mut()) {
            for _ in 0..8 {
                let word = form.word(rng.u32(..));
                let Some(words) = translated(&[word], LookAhead::None, displaced) else {
                    continue;
                };
                let Ok(descs) = describe(&words, displaced) else {
                    continue;
                };
                count.0 += 1;
                if let Ok(ranks) = rank(&descs, words.len()) {
                    count.1 += 1;
                    count.2 = count.2.max(longest(&descs, words.len(), &ranks));
                    count.3 = count.3.max(words.len());
                }
            }
        }
    }
    println!("ranked (pieces, ranked, longest run, most words): {counts:?}");
    // Measured 2026-11-28 (eighth run), the same draws as the coverage test.
    assert_eq!(counts, [(35432, 35432, 47, 62), (35432, 35432, 44, 59)]);
}

/// interrupt.rs's pin of a byte switch: a hand-written switch (`ldrb w11, [x24, w1, uxtw]`, one word between, then the
/// jump into a table of 255 `b`s to the exit), described and ranked as `describe` and `rank` find it.
#[test]
fn the_switch_pin_is_a_described_and_ranked_switch() {
    let entries: Vec<u32> = (0..255).map(|v| b_by(4 * (255 - v))).collect();
    let exit = exit_words(table(false) + (GUEST + 4) * 4);
    let words = [
        &[
            0x3861_4b0b,
            0x8b0b_094a,
            ADR_X23_12,
            add_x23_index(11),
            BR_X23,
        ][..],
        &entries,
        &exit,
    ]
    .concat();
    let descs = describe(&words, false).expect("described");
    assert!(descs.contains(&Desc::ByteSwitch {
        j: 0,
        n: 1,
        t: 11,
        k: 1,
        bb: 24
    }));
    let ranks = rank(&descs, words.len()).expect("no loop");
    let words: Vec<String> = words.iter().map(|w| format!("{w:#010x}u32")).collect();
    let descs: Vec<String> = descs.iter().map(Desc::verus).collect();
    let ranks: Vec<String> = ranks.iter().map(i64::to_string).collect();
    let line = format!(
        "proof fn pin_switch() {{ assert(described(seq![{}], pin_at(false), seq![{}]) && ranked(seq![{}], seq![{}], {})) by (compute); }}",
        words.join(", "),
        descs.join(", "),
        descs.join(", "),
        ranks.join(", "),
        ranks.len()
    );
    let pinned: Vec<&str> = INTERRUPT
        .lines()
        .filter(|l| l.starts_with("proof fn pin_switch("))
        .collect();
    if pinned != [line.as_str()] {
        println!("{line}");
    }
    assert_eq!(pinned, [line.as_str()]);
}

/// The guest instructions a piece translates, by the translator's own position map: the guest addresses its spans
/// name, and the words other than its first where the span's guest instruction changes (where interrupt.rs's `begins`
/// marks one beginning). `None` where the translator makes no piece.
fn guest_of(
    code: &[u32],
    look_ahead: LookAhead,
    displaced: bool,
) -> Option<(BTreeSet<u64>, usize)> {
    let request = NativeRequest {
        look_ahead,
        exact_replay: true,
        stop: false,
        step: false,
    };
    let way = Way::InProcess {
        slot: SLOT,
        displaced,
        kept: Kept::USUAL,
    };
    let bytes: Vec<u8> = code.iter().flat_map(|w| w.to_le_bytes()).collect();
    let out = translate_instructions::<Arm64>(&bytes, GUEST, &request, &way, &())?;
    // A span holds up to the next one's start: the guest instruction changes where two spans in a row differ.
    let spans = &out.code().spans;
    let changes = spans
        .windows(2)
        .filter(|w| w[0].guest != w[1].guest)
        .count();
    Some((spans.iter().map(|s| s.guest).collect(), changes))
}

/// interrupt.rs's `one_guest_instruction_between_looks` asks each piece for `guest == 1` and no word but its first
/// marked: a piece of look-ahead none (the in-process executor's) translates its one guest instruction, and its
/// position map names that address alone; with look-ahead, the map names each instruction the piece holds.
#[test]
fn a_piece_of_look_ahead_none_translates_one_guest_instruction() {
    for (name, code, look_ahead, guests) in [
        ("add x0, x0, #1", vec![0x9100_0400u32], LookAhead::None, 1),
        ("b .", vec![0x1400_0000], LookAhead::None, 1),
        ("cbnz x0, .", vec![0xb500_0000], LookAhead::None, 1),
        ("ret", vec![0xd65f_03c0], LookAhead::None, 1),
        (
            "add x0, x0, #1; ret",
            vec![0x9100_0400, 0xd65f_03c0],
            LookAhead::None,
            1,
        ),
        (
            "add x0, x0, #1; ret",
            vec![0x9100_0400, 0xd65f_03c0],
            LookAhead::Bounded(16),
            2,
        ),
    ] {
        for displaced in [false, true] {
            let (named, changes) = guest_of(&code, look_ahead, displaced).expect(name);
            let want: BTreeSet<u64> = (0..guests).map(|k| GUEST + 4 * k).collect();
            assert_eq!(named, want, "{name}");
            assert_eq!(changes, guests as usize - 1, "{name}");
        }
    }
    let all = forms::all();
    let mut rng = fastrand::Rng::with_seed(0x2545_f491_4f6c_dd1d);
    // Per way: pieces, pieces whose map names the one guest address alone and changes nowhere.
    let mut counts = [(0u64, 0u64); 2];
    for form in all {
        for (displaced, count) in [false, true].into_iter().zip(counts.iter_mut()) {
            for _ in 0..8 {
                let word = form.word(rng.u32(..));
                let Some((named, changes)) = guest_of(&[word], LookAhead::None, displaced) else {
                    continue;
                };
                count.0 += 1;
                if named == BTreeSet::from([GUEST]) && changes == 0 {
                    count.1 += 1;
                }
            }
        }
    }
    println!("one guest instruction (pieces, one): {counts:?}");
    assert_eq!(counts, [(35432, 35432), (35432, 35432)]);
}

/// The statement's row tables, read from their text: (mask, value, kind), kind 0 an integer row, 1 a branch row
/// (arm_rows.rs `row_patterns`, `row_is_branch`), 2 a load and store row (arm_access_rows.rs `access_patterns`), 3 a
/// vector entry (arm_vector.rs `vector_patterns`).
fn census_rows() -> Vec<(u32, u32, u8)> {
    fn patterns(text: &str, function: &str) -> Vec<(u32, u32)> {
        let start = text.find(function).expect("the table's function");
        let body = &text[start..];
        let end = body.find("]\n}").expect("the table's end");
        body[..end]
            .lines()
            .filter_map(|line| {
                let line = line.trim();
                let rest = line.strip_prefix("FixedBits { mask: 0x")?;
                let (mask, rest) = rest.split_once(", value: 0x")?;
                let value = rest.strip_suffix(" },")?;
                Some((
                    u32::from_str_radix(mask, 16).ok()?,
                    u32::from_str_radix(value, 16).ok()?,
                ))
            })
            .collect()
    }
    let rows = include_str!("../statement/arm_rows.rs");
    let access = include_str!("../statement/arm_access_rows.rs");
    let vector = include_str!("../statement/arm_vector.rs");
    let branch_line = rows
        .split("pub open spec fn row_is_branch(j: int) -> bool {\n")
        .nth(1)
        .and_then(|rest| rest.lines().next())
        .expect("row_is_branch's body");
    let branches: BTreeSet<usize> = branch_line
        .split("||")
        .filter_map(|part| part.trim().strip_prefix("j == ")?.parse().ok())
        .collect();
    let mut table: Vec<(u32, u32, u8)> = patterns(rows, "pub open spec fn row_patterns()")
        .into_iter()
        .enumerate()
        .map(|(j, (mask, value))| (mask, value, u8::from(branches.contains(&j))))
        .collect();
    table.extend(
        patterns(access, "pub open spec fn access_patterns()")
            .into_iter()
            .map(|(mask, value)| (mask, value, 2)),
    );
    table.extend(
        patterns(vector, "pub open spec fn vector_patterns()")
            .into_iter()
            .map(|(mask, value)| (mask, value, 3)),
    );
    table
}

/// The tables as read: 142 integer and branch rows of which 12 are branches, 173 load and store rows, and 90 vector
/// entries. Among them, by Arm's encodings of the 64-bit forms: STR (immediate, unsigned offset; C6.2.360: 11 111 0 01 00 imm12 Rn Rt), and
/// one of each other class: LDUR (11 111 0 00 01 0 imm9 00 Rn Rt), LDR (immediate) post-indexed (... 01) and pre-indexed
/// (... 11), LDTR (... 10), LDR (register) (11 111 0 00 01 1 Rm option S 10 Rn Rt, option<1> set), LDP (signed offset;
/// 10 101 0 010 1 imm7 Rt2 Rn Rt) and STP (pre-indexed; 10 101 0 011 0 ...); and B among the branches (C6.2.26: 000101
/// imm26).
#[test]
fn census_rows_are_the_tables() {
    let table = census_rows();
    assert_eq!(table.len(), 405);
    assert_eq!(table.iter().filter(|r| r.2 == 1).count(), 12);
    assert_eq!(table.iter().filter(|r| r.2 == 2).count(), 173);
    assert_eq!(table.iter().filter(|r| r.2 == 3).count(), 90);
    // ADD (vector) (C7.2.2: 0 Q 0 01110 size 1 Rm 10000 1 Rn Rd), EOR (vector) (0 Q 1 01110 00 1 Rm 00011 1 Rn Rd)
    // and AESE (C7.2.4: 01001110 00 10100 00100 10 Rn Rd).
    for vector in [
        (0xbf20_fc00, 0x0e20_8400),
        (0xbfe0_fc00, 0x2e20_1c00),
        (0xffff_fc00, 0x4e28_4800),
    ] {
        assert!(table.contains(&(vector.0, vector.1, 3)), "{vector:x?}");
    }
    for access in [
        (0xffc0_0000, 0xf900_0000),
        (0xffe0_0c00, 0xf840_0000),
        (0xffe0_0c00, 0xf840_0400),
        (0xffe0_0c00, 0xf840_0c00),
        (0xffe0_0c00, 0xf840_0800),
        (0xffe0_4c00, 0xf860_4800),
        (0xffc0_0000, 0xa940_0000),
        (0xffc0_0000, 0xa980_0000),
    ] {
        assert!(table.contains(&(access.0, access.1, 2)), "{access:x?}");
    }
    assert!(table.contains(&(0xfc00_0000, 0x1400_0000, 1)));
}

fn census_kind_of(table: &[(u32, u32, u8)], w: u32) -> Option<u8> {
    table
        .iter()
        .find(|&&(m, v, _)| w & m == v)
        .map(|&(_, _, k)| k)
}

/// A `b` whose offset is `by` bytes (C6.2.26: imm26 words, signed).
fn census_b(w: u32, by: i64) -> bool {
    let imm = i64::from(w & 0x03ff_ffff);
    let words = if imm & 0x0200_0000 != 0 {
        imm - 0x0400_0000
    } else {
        imm
    };
    w & 0xfc00_0000 == 0x1400_0000 && words * 4 == by
}

/// The exit: `movz x23, #a`, `movk x23, #b, lsl 16`, `movk x23, #c, lsl 32`, `br x23`.
fn census_exit(words: &[u32]) -> bool {
    words.len() == 4
        && words[0] & 0xff80_001f == 0xd280_0017
        && (words[0] >> 21) & 3 == 0
        && words[1] & 0xff80_001f == 0xf280_0017
        && (words[1] >> 21) & 3 == 1
        && words[2] & 0xff80_001f == 0xf280_0017
        && (words[2] >> 21) & 3 == 2
        && words[3] == 0xd61f_02e0
}

/// An exit to a guest instruction's slot (copy.rs `exit_slot(a, guest + 4)` for any guest in reach, `in_reach`: the
/// slot table, slot 0's for displaced code, then four bytes per guest byte, of an address from 4 up to 2^32), as the
/// exit's moves build it.
fn census_exit_to_slot(words: &[u32], displaced: bool) -> bool {
    let table = (1u64 << 46)
        + if displaced {
            0
        } else {
            (u64::from(SLOT) << 33) * 4
        };
    let built = words.iter().take(3).enumerate().fold(0u64, |v, (k, w)| {
        v | (u64::from((w >> 5) & 0xffff) << (16 * k))
    });
    census_exit(words)
        && built
            .checked_sub(table)
            .is_some_and(|d| d.is_multiple_of(4) && (4..1 << 32).contains(&(d / 4)))
}

/// The exits to a slot by Arm's MOVZ and MOVK encodings (C6.2.239, C6.2.238: sf 1, opc, hw, imm16, Rd 23): the next
/// instruction's in the window of slot 3 (2^46 + 3 * 2^33 * 4 + (0x40_1000 + 4) * 4 = 0x4018_0100_4010) and in slot 0's
/// table (0x4000_0100_4010), and a branch target's (0x4018_0000_0010, guest 4); not a slot of guest 0 (the table's
/// first byte, 0x4018_0000_0000), one between two slots (0x4018_0100_4012), nor the window's slot in slot 0's table.
#[test]
fn census_exit_to_slot_is_the_slot() {
    assert!(census_exit_to_slot(
        &[0xd288_0217, 0xf2a0_2017, 0xf2c8_0317, 0xd61f_02e0],
        false
    ));
    assert!(census_exit_to_slot(
        &[0xd288_0217, 0xf2a0_2017, 0xf2c8_0017, 0xd61f_02e0],
        true
    ));
    assert!(census_exit_to_slot(
        &[0xd280_0217, 0xf2a0_0017, 0xf2c8_0317, 0xd61f_02e0],
        false
    ));
    assert!(!census_exit_to_slot(
        &[0xd280_0017, 0xf2a0_0017, 0xf2c8_0317, 0xd61f_02e0],
        false
    ));
    assert!(!census_exit_to_slot(
        &[0xd288_0257, 0xf2a0_2017, 0xf2c8_0317, 0xd61f_02e0],
        false
    ));
    assert!(!census_exit_to_slot(
        &[0xd288_0217, 0xf2a0_2017, 0xf2c8_0317, 0xd61f_02e0],
        true
    ));
}

/// A frame load or store (arm_frame.rs `is_frame_access_word`; Arm ARM, LDR and STR (immediate, unsigned offset), 64
/// bits: 11 111 0 01 0x imm12 Rn Rt): through x28, its 8 bytes in the frame's 256, a load not into x28.
fn census_frame_access(w: u32) -> bool {
    // Bits 31 to 23 fixed, bit 22 a load or a store; Rn 28; imm12's bits 5 to 11 clear (an offset below 256); a
    // store (bit 22 clear), or a load not into x28.
    w & 0xff80_0000 == 0xf900_0000
        && (w >> 5) & 31 == 28
        && (w >> 15) & 0x7f == 0
        && ((w >> 22) & 1 == 0 || w & 31 != 28)
}

/// The frame access words by their documented encodings: `str x29, [x28, #144]` (0xf9004b9d), `ldr x15, [x28, #128]`
/// (0xf940438f) and `ldr x23, [x28, #248]` (the look, 0xf9407f97) are; a load into x28 (`ldr x28, [x28]`, 0xf940039c),
/// one past the frame (`ldr x1, [x28, #256]`, 0xf9408381), one through x27 (`ldr x1, [x27]`, 0xf9400361) and a 32-bit
/// load (`ldr w1, [x28]`, 0xb9400381) are not; a store of x28 (`str x28, [x28, #8]`, 0xf900079c) is.
#[test]
fn census_frame_access_is_the_encodings() {
    for w in [0xf900_4b9d, 0xf940_438f, 0xf940_7f97, 0xf900_079c] {
        assert!(census_frame_access(w), "{w:#x}");
    }
    for w in [0xf940_039c, 0xf940_8381, 0xf940_0361, 0xb940_0381] {
        assert!(!census_frame_access(w), "{w:#x}");
    }
}

/// A piece of arm_frame.rs `frame_pieces_are_confined_under_arm`'s shape: integer row words that do not write x28
/// (Rd<4:0>), frame loads and stores and vector words, then an exit to a guest instruction's slot.
fn census_frame_piece(table: &[(u32, u32, u8)], words: &[u32], displaced: bool) -> bool {
    let Some((body, exit)) = words.split_at_checked(words.len().wrapping_sub(4)) else {
        return false;
    };
    census_exit_to_slot(exit, displaced)
        && body.iter().all(|&w| {
            (census_kind_of(table, w) == Some(0) && w & 31 != 28)
                || census_frame_access(w)
                || census_kind_of(table, w) == Some(3)
        })
}

/// Frame pieces by Arm's encodings: withheld.rs's pin `stand_in_add_x15` (`str x29, [x28, #144]`, `ldr x15, [x28,
/// #128]`, `add x0, x15, x1`, `str x15, [x28, #128]`, `ldr x29, [x28, #144]`, the exit to the next slot), an exit
/// alone, and `add x0, x1, x2` (0x8b020020) then the exit are; `add x28, x28, #1` (0x9100079c, Rd 28) then the exit,
/// `b .+4` (0x14000001) then the exit, a frame load then the moves of an exit without its `br`, and the stand-in piece
/// with its exit to slot 0's table (displaced) are not.
#[test]
fn census_frame_piece_is_the_theorems_shape() {
    let table = census_rows();
    let exit = [0xd288_0217, 0xf2a0_2017, 0xf2c8_0317, 0xd61f_02e0];
    let stand_in = [
        0xf900_4b9d,
        0xf940_438f,
        0x8b01_01e0,
        0xf900_438f,
        0xf940_4b9d,
        exit[0],
        exit[1],
        exit[2],
        exit[3],
    ];
    assert!(census_frame_piece(&table, &stand_in, false));
    assert!(!census_frame_piece(&table, &stand_in, true));
    assert!(census_frame_piece(&table, &exit, false));
    assert!(census_frame_piece(
        &table,
        &[0x8b02_0020, exit[0], exit[1], exit[2], exit[3]],
        false
    ));
    assert!(!census_frame_piece(
        &table,
        &[0x9100_079c, exit[0], exit[1], exit[2], exit[3]],
        false
    ));
    assert!(!census_frame_piece(
        &table,
        &[0x1400_0001, exit[0], exit[1], exit[2], exit[3]],
        false
    ));
    assert!(!census_frame_piece(
        &table,
        &[0xf940_438f, exit[0], exit[1], exit[2]],
        false
    ));
    // `add v0.16b, v1.16b, v2.16b` (0x4e228420) and `aese v0.16b, v1.16b` (0x4e284820) are vector words; `fadd v0.4s,
    // v1.4s, v2.4s` (0x4e22d420) is in no table.
    for (word, frame) in [
        (0x4e22_8420, true),
        (0x4e28_4820, true),
        (0x4e22_d420, false),
    ] {
        assert_eq!(
            census_frame_piece(&table, &[word, exit[0], exit[1], exit[2], exit[3]], false),
            frame,
            "{word:#x}"
        );
    }
}

/// The exit's slot at each bound of copy.rs `in_reach` (`0 <= guest`, `guest + 4 < 2^32`: slot index `guest + 4` from 4
/// up to 2^32 - 1) by Arm's MOVZ and MOVK encodings, both ways: index 4 (0x4018_0000_0010; displaced 0x4000_0000_0010) and
/// 2^32 - 1 (0x401b_ffff_fffc; 0x4003_ffff_fffc) are slots; index 3 (0x4018_0000_000c; 0x4000_0000_000c), index 2^32
/// (0x401c_0000_0000; 0x4004_0000_0000) and the byte below the table (0x4017_ffff_fffc) are not.
#[test]
fn census_exit_to_slot_holds_exactly_in_reach() {
    assert!(census_exit_to_slot(
        &[0xd280_0217, 0xf2a0_0017, 0xf2c8_0317, 0xd61f_02e0],
        false
    ));
    assert!(census_exit_to_slot(
        &[0xd29f_ff97, 0xf2bf_fff7, 0xf2c8_0377, 0xd61f_02e0],
        false
    ));
    assert!(census_exit_to_slot(
        &[0xd280_0217, 0xf2a0_0017, 0xf2c8_0017, 0xd61f_02e0],
        true
    ));
    assert!(census_exit_to_slot(
        &[0xd29f_ff97, 0xf2bf_fff7, 0xf2c8_0077, 0xd61f_02e0],
        true
    ));
    assert!(!census_exit_to_slot(
        &[0xd280_0197, 0xf2a0_0017, 0xf2c8_0317, 0xd61f_02e0],
        false
    ));
    assert!(!census_exit_to_slot(
        &[0xd280_0017, 0xf2a0_0017, 0xf2c8_0397, 0xd61f_02e0],
        false
    ));
    assert!(!census_exit_to_slot(
        &[0xd280_0197, 0xf2a0_0017, 0xf2c8_0017, 0xd61f_02e0],
        true
    ));
    assert!(!census_exit_to_slot(
        &[0xd280_0017, 0xf2a0_0017, 0xf2c8_0097, 0xd61f_02e0],
        true
    ));
    assert!(!census_exit_to_slot(
        &[0xd29f_ff97, 0xf2bf_fff7, 0xf2c8_02f7, 0xd61f_02e0],
        false
    ));
}

/// The exit to a slot, by Arm's MOVZ and MOVK encodings (sf 1, hw in bits 22 and 21, imm16 in 20 to 5, Rd 23).
fn exit_to(slot: u64) -> [u32; 4] {
    let half = |k: u32| ((slot >> (16 * k)) & 0xffff) as u32;
    [
        0xd280_0017 | half(0) << 5,
        0xf2a0_0017 | half(1) << 5,
        0xf2c0_0017 | half(2) << 5,
        0xd61f_02e0,
    ]
}

/// Each bit of the slot the exit's halves build counts (copy.rs `in_reach`: slot index `guest + 4` from 4 up to 2^32 -
/// 1, the table 2^46 + (3 << 33) * 4): the slot of index 2^k is an exit to a slot for each k from 2 to 31, as each is
/// the only bit of the index; a slot one or two bytes past index 4's, and that of index 2^32 + 4, are not.
#[test]
fn census_exit_to_slot_reads_every_bit_of_the_halves() {
    let table: u64 = (1 << 46) + (3 << 33) * 4;
    for k in 2..32 {
        let slot = table + 4 * (1u64 << k);
        assert!(census_exit_to_slot(&exit_to(slot), false), "index 2^{k}");
    }
    for slot in [table + 17, table + 18, table + 4 * ((1 << 32) + 4)] {
        assert!(!census_exit_to_slot(&exit_to(slot), false), "{slot:#x}");
    }
}

/// The exit's shape (copy.rs `exit_words`: MOVZ x23 hw 0, MOVK x23 hw 1, MOVK x23 hw 2, `br x23`), each part broken
/// alone: `movz x22` (0xd280_0216), `movz` at hw 1 (0xd2a0_0217), `movn x23` (0x9280_0217), the second word at hw 0
/// (0xf280_0017) and as `movz` (0xd2a0_0017), the third at hw 3 (0xf2e8_0317) and into x22 (0xf2c8_0316), `br x22`
/// (0xd61f_02c0), `blr x23` (0xd63f_02e0), and three or five words, are not exits.
#[test]
fn census_exit_is_the_exit_words() {
    let exit = [0xd280_0217u32, 0xf2a0_0017, 0xf2c8_0317, 0xd61f_02e0];
    assert!(census_exit(&exit));
    for (k, w) in [
        (0, 0xd280_0216),
        (0, 0xd2a0_0217),
        (0, 0x9280_0217),
        (1, 0xf280_0017),
        (1, 0xd2a0_0017),
        (2, 0xf2e8_0317),
        (2, 0xf2c8_0316),
        (3, 0xd61f_02c0),
        (3, 0xd63f_02e0),
    ] {
        let mut words = exit;
        words[k] = w;
        assert!(!census_exit(&words), "{k} {w:#x}");
    }
    assert!(!census_exit(&exit[..3]));
    assert!(!census_exit(&[exit[0], exit[1], exit[2], exit[3], exit[3]]));
}

/// arm_frame.rs `is_frame_access_word` at each bound and each excluded form, by Arm's encodings (LDR and STR (immediate,
/// unsigned offset), 64 bits: 11 111 0 01 0x imm12 Rn Rt): imm12 31 (`ldr x1, [x28, #248]` 0xf940_7f81, `str x1, [x28,
/// #248]` 0xf900_7f81) is in the frame, 32 is not (`str x1, [x28, #256]` 0xf900_8381), nor an imm12 of 0x800 or 0xfff
/// (0xf960_0381, 0xf97f_ff81); a load into x28 is refused at every imm12 (0 0xf940_039c, 1 0xf940_079c, 31 0xf940_7f9c);
/// Rn 29 (`ldr x1, [x29]` 0xf940_03a1) is not x28; and these other forms through x28 are not frame words: LDRSW
/// (immediate) (`ldrsw x1, [x28]` 0xb980_0381), STR 32 bits (`str w1, [x28]` 0xb900_0381), LDUR (`ldur x1, [x28]`
/// 0xf840_0381), PRFM (immediate) (`prfm pldl1keep, [x28]` 0xf980_0380).
#[test]
fn census_frame_access_holds_exactly_at_its_bounds() {
    for w in [0xf940_7f81, 0xf900_7f81] {
        assert!(census_frame_access(w), "{w:#x}");
    }
    for w in [
        0xf900_8381,
        0xf960_0381,
        0xf97f_ff81,
        0xf940_039c,
        0xf940_079c,
        0xf940_7f9c,
        0xf940_03a1,
        0xb980_0381,
        0xb900_0381,
        0xf840_0381,
        0xf980_0380,
    ] {
        assert!(!census_frame_access(w), "{w:#x}");
    }
}

/// arm_branch.rs `is_bound_branch_call_or_exit`'s `b` (C6.2.26: 000101 imm26; model.rs `offset_in`: imm26 sign
/// extended, times 4) at the sign's bound: imm26 0x1ff_ffff goes 0x7ff_fffc bytes, 0x200_0000 goes -0x800_0000, and
/// imm26 1 goes 4, not 8 or -4; `bl` (100101, 0x9400_0001) is not a `b`.
#[test]
fn census_b_is_the_bound_b() {
    assert!(census_b(0x15ff_ffff, 0x7ff_fffc));
    assert!(census_b(0x1600_0000, -0x800_0000));
    assert!(census_b(0x1400_0001, 4));
    assert!(!census_b(0x1400_0001, 8));
    assert!(!census_b(0x1400_0001, -4));
    assert!(!census_b(0x15ff_ffff, -4));
    assert!(!census_b(0x9400_0001, 4));
}

/// The exit by the fields its words fix (copy.rs `exit_words`; MOVZ and MOVK (C6.2.239, C6.2.238): sf, opc, 100101 and
/// hw in bits 31 to 21, imm16 in 20 to 5, Rd in 4 to 0; BR (C6.2.37), all 32 bits fixed for `br x23`): the exit with
/// one bit of a move's bits 31 to 21 or of its Rd changed (the 32-bit `movz w23` 0x5280_0217 and `movk w23` among them,
/// `movz x22` too), or any one bit of the `br` changed, is not an exit; with one bit of an imm16 changed it is.
#[test]
fn census_exit_refuses_each_fixed_field_changed() {
    let exit = [0xd280_0217u32, 0xf2a0_0017, 0xf2c8_0317, 0xd61f_02e0];
    let with = |k: usize, w: u32| {
        let mut words = exit;
        words[k] = w;
        words
    };
    for (k, &word) in exit.iter().enumerate().take(3) {
        for w in [one_bit_apart(word, 21, 31), one_bit_apart(word, 0, 4)].concat() {
            assert!(!census_exit(&with(k, w)), "{k} {w:#x}");
        }
        for w in one_bit_apart(word, 5, 20) {
            assert!(census_exit(&with(k, w)), "{k} {w:#x}");
        }
    }
    assert!(!census_exit(&with(0, 0x5280_0217)));
    assert!(!census_exit(&with(1, 0x72a0_0017)));
    for w in one_bit_apart(exit[3], 0, 31) {
        assert!(!census_exit(&with(3, w)), "{w:#x}");
    }
}

/// arm_frame.rs `is_frame_access_word` by the fields it fixes (LDR and STR (immediate, unsigned offset), 64 bits: size,
/// 111, V, 01 and opc's high bit in bits 31 to 23, opc's low bit (load or store) in 22, imm12 in 21 to 10, Rn in 9 to
/// 5, Rt in 4 to 0): from `ldr x1, [x28, #8]` (0xf940_0781) and `str x1, [x28, #8]` (0xf900_0781), one bit changed in
/// bits 31 to 23 or in Rn is not a frame access, nor in imm12's bits 5 to 11 (an offset of 256 or more); in bit 22, or
/// in imm12's bits 0 to 4, it is. A load into x28 (0xf940_079c) is not; a load into any register one bit from 28 is.
#[test]
fn census_frame_access_refuses_each_fixed_field_changed() {
    for word in [0xf940_0781u32, 0xf900_0781] {
        assert!(census_frame_access(word), "{word:#x}");
        for w in [
            one_bit_apart(word, 23, 31),
            one_bit_apart(word, 15, 21),
            one_bit_apart(word, 5, 9),
        ]
        .concat()
        {
            assert!(!census_frame_access(w), "{w:#x}");
        }
        for w in [one_bit_apart(word, 22, 22), one_bit_apart(word, 10, 14)].concat() {
            assert!(census_frame_access(w), "{w:#x}");
        }
    }
    assert!(!census_frame_access(0xf940_079c));
    for w in one_bit_apart(0xf940_079c, 0, 4) {
        assert!(census_frame_access(w), "{w:#x}");
    }
}

/// arm_frame.rs `frame_pieces_are_confined_under_arm`'s integer words write no x28 (model.rs `rd_of`: bits 4 to 0, of
/// either width): `add x28, x28, #1` (0x9100_079c) and `add w28, w28, #1` (0x1100_079c) then the exit are not frame
/// pieces; the same words with Rd one bit from 28 are.
#[test]
fn census_frame_piece_refuses_rd_28_of_either_width() {
    let table = census_rows();
    let exit = [0xd288_0217u32, 0xf2a0_2017, 0xf2c8_0317, 0xd61f_02e0];
    let piece = |w: u32| [w, exit[0], exit[1], exit[2], exit[3]];
    for word in [0x9100_079cu32, 0x1100_079c] {
        assert!(
            !census_frame_piece(&table, &piece(word), false),
            "{word:#x}"
        );
        for w in one_bit_apart(word, 0, 4) {
            assert!(census_frame_piece(&table, &piece(w), false), "{w:#x}");
        }
    }
}

/// arm_branch.rs's `b` (C6.2.26: 000101 in bits 31 to 26): `b .+4` (0x1400_0001) with one of those bits changed is not
/// a `b` going 4 bytes.
#[test]
fn census_b_refuses_each_opcode_bit_changed() {
    for w in one_bit_apart(0x1400_0001, 26, 31) {
        assert!(!census_b(w, 4), "{w:#x}");
    }
}

/// A stack access hands on no cut (compose.rs `shape_ok`: `accepts(descs, j + 1, bb, 31)`): `ldr x0, [sp, #8]` then
/// `add x0, x0, #1` and the exit are the access, the word with no cut, and the exit.
#[test]
fn a_stack_access_hands_on_no_cut() {
    let exit = exit_words(table(false) + (GUEST + 4) * 4);
    assert_eq!(
        describe(&[&[0xf940_07e0, 0x9100_0400][..], &exit].concat(), false),
        Ok(vec![
            Desc::StackAccess {
                j: 0,
                rt: 0,
                rt2: 31,
                off: 8,
                moves: 0,
                bytes: 8,
                bb: 24
            },
            Desc::Register {
                j: 1,
                rd: 0,
                sp: false,
                bb: 24,
                cut: 31
            },
            Desc::Exit {
                j: 2,
                guest: GUEST as i64
            },
        ])
    );
}

/// compose.rs's displaced table jump starts with `ubfiz x23, xN, #2, #32` (`ubfiz_x23`; UBFM, 64 bits, C6.2.396: bits
/// 31 to 10 fixed, Rn free, Rd 23): `ubfiz x23, x5` (0xd37e_7cb7), `bfxil`, `eor` and `br x23` is one, displaced; with
/// one bit changed in bits 31 to 10 or in Rd the piece is not described.
#[test]
fn a_displaced_table_jump_refuses_each_fixed_field_changed() {
    let piece = |w: u32| describe(&[w, BFXIL_X23, EOR_X23_TABLE, BR_X23], true);
    assert_eq!(
        piece(0xd37e_7cb7),
        Ok(vec![Desc::DisplacedTableJump {
            j: 0,
            n: 5,
            link: false
        }])
    );
    for w in [
        one_bit_apart(0xd37e_7cb7, 10, 31),
        one_bit_apart(0xd37e_7cb7, 0, 4),
    ]
    .concat()
    {
        assert!(piece(w).is_err(), "{w:#x}");
    }
}

/// compose.rs's move of the base (`Frame` with `moves`; withheld.rs `move_word`: ORR (shifted register), 64 bits,
/// C6.2.255, bits 31 to 21 fixed, Rm in 20 to 16, imm6 in 15 to 10, Rn 31 in 9 to 5, Rd in 4 to 0): `mov x29, x24`
/// (0xaa18_03fd), `mov x24, x29` and the exit are described; with one bit of the first move's bits 31 to 21 or 15 to
/// 5 changed, it moves no base and the second move then writes the base, so the piece is not described.
#[test]
fn a_move_of_the_base_refuses_each_fixed_field_changed() {
    let exit = exit_words(table(false) + (GUEST + 4) * 4);
    let piece = |w: u32| describe(&[&[w, 0xaa1d_03f8][..], &exit].concat(), false);
    assert!(piece(0xaa18_03fd).is_ok());
    for w in [
        one_bit_apart(0xaa18_03fd, 21, 31),
        one_bit_apart(0xaa18_03fd, 5, 15),
    ]
    .concat()
    {
        assert!(piece(w).is_err(), "{w:#x}");
    }
}

/// THE SHARE OF EMITTED PIECES CONFINED UNDER ARM'S MODEL WITH NO HYPOTHESIS ON WHAT THEIR WORDS DO. Over every form,
/// 64 drawn words, both ways, look-ahead none, a piece counts where a theorem proves it confined under `arm_step`:
/// arm_frame.rs `frame_pieces_are_confined_under_arm` (integer row words not writing x28, frame loads and stores and
/// vector words, then an exit: [`census_frame_piece`]; arm_step.rs `copied_register_only_is_confined_under_arm` proves the pieces of
/// one integer word among them) or arm_branch.rs `branch_call_pieces_are_confined_under_arm` (every block a `b` whose
/// word is B with the block's offset, a floor call, or an exit). Every host word is also classed by the rows. Slow: run
/// with `--ignored` in release.
#[test]
#[ignore]
fn census_confined_with_no_hypothesis() {
    let table = census_rows();
    let mut rng = fastrand::Rng::with_seed(0x2545_f491_4f6c_dd1d);
    let (mut pieces, mut undescribed, mut branch_call, mut frame, mut host) =
        (0u64, 0u64, 0u64, 0u64, [0u64; 5]);
    for form in forms::all() {
        for _ in 0..64 {
            let word = form.word(rng.u32(..));
            for displaced in [false, true] {
                let Some(words) = translated(&[word], LookAhead::None, displaced) else {
                    continue;
                };
                pieces += 1;
                for &w in &words {
                    host[census_kind_of(&table, w).map_or(4, usize::from)] += 1;
                }
                if census_frame_piece(&table, &words, displaced) {
                    frame += 1;
                    continue;
                }
                let Ok(descs) = describe(&words, displaced) else {
                    undescribed += 1;
                    continue;
                };
                if descs.iter().all(|d| match d {
                    Desc::Branch { j, by, .. } => census_b(words[*j as usize], *by),
                    Desc::Call { .. } | Desc::Exit { .. } => true,
                    _ => false,
                }) {
                    branch_call += 1;
                }
            }
        }
    }
    println!("census: pieces {pieces} undescribed {undescribed}");
    println!(
        "census: frame pieces {frame}; branch, call and exit pieces {branch_call}; confined with no hypothesis {} of {pieces}",
        frame + branch_call
    );
    println!(
        "census: host words integer row {}, branch row {}, load or store row {}, vector {}, in no row {}",
        host[0], host[1], host[2], host[3], host[4]
    );
    assert_eq!(pieces, 566_912);
    assert_eq!(frame, 22_667);
    assert_eq!(branch_call, 424_048);
    assert_eq!(frame + branch_call, 446_715);
    assert_eq!(undescribed, 1);
    assert_eq!(host, [2_225_692, 1_651_341, 1_132_793, 7_654, 192_543]);
}
