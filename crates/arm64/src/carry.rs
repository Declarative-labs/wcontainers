//! The host code of every route (docs/native.md sections 3.2 to 3.4 and 4): the withheld registers and their
//! stand-ins, [`access`] as the one place a guest access is emitted, and each route's sequence with its
//! position map.

use std::mem::offset_of;
use std::ops::Range;

use wcontainers_abi::PAGE_SIZE;
use wcontainers_guest_cpu::{
    AddressPlace, BranchTable, Fixup, Guest, Held, Holds, HostCode, InsideCall, Native,
    NativeReason, PIECE_BYTES_MOST, Registers, Resume, Route, Snapshot, effects,
};

use crate::encode::{self, Register, ZERO, field, form};
use crate::instruction::{
    Address, BranchRegister, Instruction as I, MemoryAccess, Operand, Reg, Shift, SystemRegister,
    Width,
};
use crate::meaning::Host;
use crate::mirror::{
    LAST_TARGET_BRANCH, LAST_TARGET_CALL, LAST_TARGET_MISSED, LAST_TARGET_TEST, SLOT_MOVES,
    SLOT_SHIFT,
};
pub use crate::thread_state::{
    BORROWED, COUNT, PAGE, RegisterPage, SCRATCH, STACK_ALIGNMENT, TAG_LOW, WITHHELD,
};
use crate::way::{
    BASE, CHECK, IN_PROCESS_ENTRIES, IN_PROCESS_WITHHELD_AT, Kept, LOOK_AT, MARK_OFFSET, OUTSIDE,
    PROCESS_ENTRIES, PROCESS_ENTRY_BYTES, PROCESS_REACH_BITS, PROCESS_SLOTS, WINDOW_BITS, Way,
};
use crate::{Arm64, FPCR_BITS, decode};
use crate::{forms, habits};

/// The bytes of a 64-bit, a 32-bit and a 128-bit register.
const X_BYTES: u8 = size_of::<u64>() as u8;
const W_BYTES: u8 = size_of::<u32>() as u8;
use crate::simd::Q_BYTES;
/// The bytes of a half-word access.
const H_BYTES: u8 = size_of::<u16>() as u8;

/// The bytes of one instruction.
const INSTRUCTION: u64 = Arm64::MAX_LENGTH;

/// The longest code in which `cbz`, `cbnz` and `b.cond` reach from any word to any other: 2^20 bytes (Arm ARM: imm19
/// words, from 2^20 bytes back to 2^20 - 4 on); `b` (imm26) spans more. No piece's code is longer than five times its
/// cap ([`PIECE_BYTES_MOST`]), so only `tbz` and `tbnz` (2^15) may not reach inside a piece.
const CONDITIONAL_SPAN: usize = 1 << 20;
const _: () = assert!(5 * PIECE_BYTES_MOST <= CONDITIONAL_SPAN);

/// A call into the inside: `brk` with the call's code.
pub fn call_word(call: InsideCall) -> u32 {
    encode::exception(form::BRK, call.code())
}

/// A call into a host process's floor (docs/native-without-virtual-machine.md section 3.2): one branch in line,
/// as the machine way's `brk` is one word, to code out of line that keeps the guest's x30 in the register page,
/// calls the call's entry, and where the floor goes on after the call, takes x30 back and branches back. The
/// entry's return address names the call, as the machine way's exception address does: the floor reports the call
/// at the `blr`, and going on after it is going on at the next word.
fn process_call(code: &mut HostCode, call: InsideCall, entries: u64) {
    let from = code.offset();
    code.push(&encode::branch(false, 0).expect("a branch").to_le_bytes());
    let state = code.snapshot();
    let back = code.offset();
    code.defer(move |code| {
        let after = code.snapshot();
        code.restore(state.clone());
        land(code, from);
        code.push(&store_page(LINK, LINK_SLOT).to_le_bytes());
        // What x30 holds is the page's word now: the guest's x30, or the register x30 stands in for; but where a stop
        // gives the guest's x30 its whole value by a fix-up, it takes that over whatever the call leaves in x30.
        let relocated = &state.0.relocated;
        let link_fixed = state.0.fixups.iter().any(|f| {
            matches!(*f, Fixup::Constant { register, .. } | Fixup::Address { register, .. }
                | Fixup::Move { register, .. } if register == LINK)
        });
        if !link_fixed && !relocated.iter().any(|r| r.guest == LINK) {
            code.relocate(LINK, held_page(LINK_SLOT));
        }
        // No other guest value is held in x30 here: a stand-in or a borrowed register is the lowest one free (`free`,
        // `free_pair`), and a piece keeps u and the base in no x30 (way.rs `NEVER_KEPT`).
        assert!(
            relocated.iter().all(|r| r.held != Held::Register(LINK)),
            "no guest value is held in x30 across a call"
        );
        // A target the guest goes on at that x30 held is the page's word too (a slot's address is held in t alone).
        let mut now = code.snapshot();
        if now.0.resume == Resume::Through(Held::Register(LINK)) {
            now.0.resume = Resume::Through(held_page(LINK_SLOT));
        }
        code.restore(now);
        let entry = entries + u64::from(call.code()) * PROCESS_ENTRY_BYTES;
        for word in encode::move_address(LINK, entry) {
            code.push(&word.to_le_bytes());
        }
        code.push(&encode::branch_register(form::BLR, LINK).to_le_bytes());
        code.push(&load_page(LINK, LINK_SLOT).to_le_bytes());
        code.restore(state);
        let to_back = back as i64 - code.offset() as i64;
        // Reaches: no piece's code is longer than five times PIECE_BYTES_MOST (HostCode::push), 960 KiB.
        let word = encode::branch(false, to_back)
            .expect("a piece spans at most 1 MiB, which a `b` reaches");
        code.push(&word.to_le_bytes());
        code.restore(after);
    });
}

/// A call into the inside, as the way makes it.
pub(crate) fn call(way: Way, code: &mut HostCode, call: InsideCall) {
    match way {
        Way::Machine => code.push(&call_word(call).to_le_bytes()),
        Way::Process => process_call(code, call, PROCESS_ENTRIES),
        Way::InProcess { .. } => process_call(code, call, IN_PROCESS_ENTRIES),
    }
}

/// The register page's word that keeps the guest's x30 during a call of the process way.
const LINK_SLOT: u64 = offset_of!(RegisterPage, link) as u64;

/// The route of an instruction, which is the same in every way of running.
fn route_of(i: &I) -> Route {
    Arm64::route(&Way::Machine, i, &())
}
/// The low bits of a branch target that an aligned one has clear.
const ALIGNMENT_BITS: u32 = INSTRUCTION.trailing_zeros();
/// `adrp`'s pages, which are 4 KiB whatever the translation granule (Arm ARM, ADRP).
const ADRP_PAGE: u64 = 1 << 12;
/// What the hardware computes for the float meanings: fused multiply-adds and Arm's not-a-numbers.
const HARDWARE: Host = Host {
    fused_multiply_add: true,
    arm_nans: true,
};

/// The byte offset of a register page word.
fn page_word(offset: usize, index: usize) -> u64 {
    (offset + index * size_of::<u64>()) as u64
}

fn withheld_slot(way: Way, register: Register) -> u64 {
    let index = way.withheld().iter().position(|&w| w == register);
    match index.expect("a withheld register") {
        k if k < WITHHELD.len() => page_word(offset_of!(RegisterPage, withheld), k),
        k => kept_slot(k - WITHHELD.len(), register),
    }
}

/// The word after the page keeping the guest value of `register`, kept in process in place of u (`k` 0) or the
/// base (`k` 1): the first two words for [`CHECK`] and [`BASE`], the next two for the registers a piece keeps
/// instead.
fn kept_slot(k: usize, register: Register) -> u64 {
    let usual = [CHECK, BASE][k];
    page_word(
        IN_PROCESS_WITHHELD_AT,
        if register == usual { k } else { k + 2 },
    )
}

/// The general registers `instructions` name, as bits by register number.
fn named_registers(instructions: &[I]) -> u32 {
    let named = instructions.iter().fold(Registers::NONE, |n, i| {
        let (uses, defs) = touched(i);
        n.union(uses).union(defs)
    });
    // Each register's bit once, so their sum is their union.
    (0..ZERO)
        .filter(|&r| named.has_bit(bit(r)))
        .map(|r| 1u32 << r)
        .sum()
}

/// The way of each part of a piece (in process, [`Way::for_parts`]).
pub(crate) fn part_ways(way: Way, parts: &[&[I]], loops: &[Range<usize>]) -> Vec<Way> {
    let named: Vec<u32> = parts.iter().map(|p| named_registers(p)).collect();
    way.for_parts(&named, loops)
}

/// Notes where a part of `way` keeps the guest values of the registers u and the base are kept in, and of
/// [`CHECK`] and [`BASE`], as [`enter`] leaves them.
pub(crate) fn entered(way: Way, code: &mut HostCode) {
    let moved = moved_kept(way);
    for (k, &(_, to)) in moved
        .iter()
        .enumerate()
        .filter_map(|(k, m)| Some((k, m.as_ref()?)))
    {
        code.keep(to, held_page(kept_slot(k, to)));
    }
    for &(usual, _) in moved.iter().flatten() {
        code.keep(usual, Held::Register(usual));
    }
}

/// [`enter`] and a branch to `to`, for a part of `way` entered through another part's exit; false where `way`
/// keeps u and the base where they are between pieces.
pub(crate) fn enter_at(way: Way, code: &mut HostCode, to: usize) -> bool {
    if !way.moves_kept() {
        return false;
    }
    enter(way, code);
    let back = to as i64 - code.offset() as i64;
    // Reaches: no piece's code is longer than five times PIECE_BYTES_MOST (HostCode::push), 960 KiB.
    let word =
        encode::branch(false, back).expect("a piece spans at most 1 MiB, which a `b` reaches");
    code.push(&word.to_le_bytes());
    true
}

/// The usual registers and the ones `way` keeps u and the base in instead, each pair once where they differ.
fn moved_kept(way: Way) -> [Option<(Register, Register)>; 2] {
    let Kept { check, base } = Kept::USUAL;
    [
        (way.check() != check).then_some((check, way.check())),
        (way.base() != base).then_some((base, way.base())),
    ]
}

/// The code a piece that keeps u or the base elsewhere starts with, entered from outside it: the guest values of
/// the registers it keeps them in to the words after the page, the base moved, and the guest values of [`CHECK`]
/// and [`BASE`] loaded, as kept from here on.
pub(crate) fn enter(way: Way, code: &mut HostCode) {
    let moved = moved_kept(way);
    for (k, &(_, to)) in moved
        .iter()
        .enumerate()
        .filter_map(|(k, m)| Some((k, m.as_ref()?)))
    {
        code.push(&store_page(to, kept_slot(k, to)).to_le_bytes());
    }
    if let [_, Some((usual, to))] = moved {
        code.push(&encode::move_register(to, usual).to_le_bytes());
    }
    for (k, &(_, to)) in moved
        .iter()
        .enumerate()
        .filter_map(|(k, m)| Some((k, m.as_ref()?)))
    {
        code.keep(to, held_page(kept_slot(k, to)));
    }
    for (k, &(usual, _)) in moved
        .iter()
        .enumerate()
        .filter_map(|(k, m)| Some((k, m.as_ref()?)))
    {
        code.push(&load_page(usual, kept_slot(k, usual)).to_le_bytes());
    }
    for &(usual, _) in moved.iter().flatten() {
        code.keep(usual, Held::Register(usual));
    }
}

/// The code that gives u and the base back the registers they are kept in between pieces, as leaving a piece
/// that keeps them elsewhere makes it: the guest values of [`CHECK`] and [`BASE`] stored (`stores`), then, once
/// they are released, the base moved back and the registers the piece kept them in loaded (`rest`).
fn leave_words(way: Way) -> (Vec<u32>, Vec<u32>) {
    let moved = moved_kept(way);
    let at = |k: usize, r: Register| kept_slot(k, r);
    let stores = (moved.iter().enumerate())
        .filter_map(|(k, m)| m.map(|(usual, _)| store_page(usual, at(k, usual))))
        .collect();
    let mut rest = Vec::new();
    if let [_, Some((usual, to))] = moved {
        rest.push(encode::move_register(usual, to));
    }
    rest.extend(
        (moved.iter().enumerate()).filter_map(|(k, m)| m.map(|(_, to)| load_page(to, at(k, to)))),
    );
    (stores, rest)
}

/// Releases the kept guest values of [`CHECK`] and [`BASE`] for the rest of the instruction, once stored.
fn release_kept(way: Way, code: &mut HostCode) {
    for &(usual, _) in moved_kept(way).iter().flatten() {
        code.release(usual);
    }
}

/// [`leave_words`] written, the way between pieces from then on.
fn leave(out: &mut Out) {
    let (stores, rest) = leave_words(out.way);
    out.put_all(&stores);
    release_kept(out.way, out.code);
    out.put_all(&rest);
    out.way = out.way.usual();
}

fn saved_slot(index: usize) -> u64 {
    page_word(offset_of!(RegisterPage, saved), index)
}

fn held_page(offset: u64) -> Held {
    Held::Page(u16::try_from(offset).expect("the register page is small"))
}

fn load_page(rt: Register, offset: u64) -> u32 {
    encode::load_store(form::LDR, rt, PAGE, offset, size_of::<u64>() as u64)
        .expect("register page words are in reach")
}

fn store_page(rt: Register, offset: u64) -> u32 {
    encode::load_store(form::STR, rt, PAGE, offset, size_of::<u64>() as u64)
        .expect("register page words are in reach")
}

fn number(r: Reg) -> Register {
    match r {
        Reg::X(n) => n,
        Reg::Zero | Reg::Sp => ZERO,
    }
}

fn bit(n: Register) -> u32 {
    Arm64::reg_bit(Reg::X(n)).expect("a general register has a bit")
}

fn only(n: Register) -> Registers {
    Registers::of_bits(&[bit(n)])
}

/// What an instruction's meaning reads and writes.
fn touched(i: &I) -> (Registers, Registers) {
    let e = effects::<Arm64>(i, HARDWARE, ());
    (e.uses, e.defs)
}

/// A guest register the instruction does not touch and that is not withheld.
fn free(way: Way, avoid: Registers) -> Register {
    (0..ZERO)
        .find(|&n| !way.withheld().contains(&n) && !avoid.has_bit(bit(n)))
        .expect("an instruction touches few registers")
}

/// An even guest register that, with the next one, the instruction does not touch.
fn free_pair(way: Way, avoid: Registers) -> Register {
    (0..ZERO)
        .step_by(2)
        .find(|&n| {
            [n, n + 1]
                .iter()
                .all(|&r| !way.withheld().contains(&r) && !avoid.has_bit(bit(r)))
        })
        .expect("an instruction touches few registers")
}

/// Host code written for one guest instruction.
struct Out<'a> {
    way: Way,
    code: &'a mut HostCode,
    address: u64,
    /// The bases a test before the instruction's loop found aligned.
    aligned: &'a AlignedBases,
}

/// Base registers of a loop's accesses, each with the size it was found aligned to by one test before the loop;
/// no instruction of the loop writes them, so the test holds for every turn.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AlignedBases(Vec<(Register, u32)>);

impl AlignedBases {
    fn holds(&self, base: Reg, bytes: u32) -> bool {
        matches!(base, Reg::X(n) if self.0.iter().any(|&(r, b)| r == n && b >= bytes))
    }
}

/// The bases whose page test an access in `part` makes as a test of the base's alignment alone (an access of one
/// element at its base's alignment), that no instruction of `part` writes, with the largest size tested.
pub(crate) fn aligned_bases(part: &[(u64, I)]) -> AlignedBases {
    let written = part
        .iter()
        .fold(Registers::NONE, |w, (_, i)| w.union(touched(i).1));
    let mut bases: Vec<(Register, u32)> = Vec::new();
    for (_, i) in part {
        if !matches!(route_of(i), Route::Copy | Route::Split) || !one_element(i) {
            continue;
        }
        let Some(m) = i.memory_access() else {
            continue;
        };
        let Some(Reg::X(base)) = base_of(&m.address) else {
            continue;
        };
        if m.bytes > 1
            && may_cross_page(&m)
            && aligned_with_base(&m.address, m.bytes)
            && !WITHHELD.contains(&base)
            && !written.has_bit(bit(base))
        {
            match bases.iter_mut().find(|(r, _)| *r == base) {
                Some((_, bytes)) => *bytes = (*bytes).max(m.bytes),
                None => bases.push((base, m.bytes)),
            }
        }
    }
    AlignedBases(bases)
}

/// The test of `aligned`'s bases in t, ending in a branch taken when every one is aligned (pointed later), whose
/// offset it gives; when one is not, the code goes on after it.
pub(crate) fn test_aligned_bases(
    way: Way,
    code: &mut HostCode,
    aligned: &AlignedBases,
) -> Option<usize> {
    // A base the way withholds is named through a stand-in, which no test before the loop holds for.
    let bases: Vec<(Register, u32)> = (aligned.0.iter().copied())
        .filter(|(base, _)| !way.withheld().contains(base))
        .collect();
    let (&(last, last_bytes), rest) = bases.split_last()?;
    let test = |base: Register, bytes: u32| {
        encode::and_immediate(SCRATCH, base, u64::from(bytes) - 1)
            .expect("a power of two less one is a logical immediate")
    };
    // Each earlier base's branch skips to the word after the last branch.
    let words_left = |k: usize| ((rest.len() - k) * 2 + 1) as i64;
    for (k, &(base, bytes)) in rest.iter().enumerate() {
        code.push(&test(base, bytes).to_le_bytes());
        let skip = encode::compare_branch(true, SCRATCH, words_left(k) * INSTRUCTION as i64)
            .expect("fits");
        code.push(&skip.to_le_bytes());
    }
    code.push(&test(last, last_bytes).to_le_bytes());
    let at = code.offset();
    code.push(
        &encode::compare_branch(false, SCRATCH, 0)
            .expect("fits")
            .to_le_bytes(),
    );
    Some(at)
}

/// Code out of line: a test's other way, entered from the branch at `from` in the state it had there.
struct Tail {
    way: Way,
    state: Snapshot,
    from: usize,
    words: Vec<u32>,
    /// What a stop in it means, when it differs from the branch's state.
    resume: Option<Resume>,
    fixups: Vec<Fixup>,
    call: Option<InsideCall>,
    /// Where it goes back to in the main line.
    back: Option<usize>,
    /// The words that are branches to [`Self::back`], placed with offset 0.
    back_from: Vec<usize>,
}

/// Points the branch at `from` at the next byte.
fn land(code: &mut HostCode, from: usize) {
    let here = code.offset();
    let bytes = &code.bytes[from..from + INSTRUCTION as usize];
    let word = u32::from_le_bytes(bytes.try_into().expect("a word"));
    let moved = reaching(code, encode::retarget(word, here as i64 - from as i64));
    code.patch(from, &moved.to_le_bytes());
}

/// The branch word that reaches its place, or, where it does not, a word that faults (`udf #0`), with the piece
/// noted too long ([`HostCode::too_far`]): the translator then makes it again shorter, so no such word is returned.
/// Only [`land`] needs it, for a test's `tbz` or `tbnz` (2^15 bytes): every other branch reaches inside a piece
/// ([`CONDITIONAL_SPAN`]).
fn reaching(code: &mut HostCode, word: Result<u32, encode::DoesNotFit>) -> u32 {
    word.unwrap_or_else(|_| {
        code.too_far();
        0
    })
}

impl Tail {
    fn place(self, code: &mut HostCode) {
        let after = code.snapshot();
        code.restore(self.state);
        land(code, self.from);
        if let Some(resume) = self.resume {
            code.after(resume);
        }
        for f in self.fixups {
            code.fixup(f);
        }
        for (k, w) in self.words.into_iter().enumerate() {
            let w = if self.back_from.contains(&k) {
                let back = self.back.expect("a branch back has a place to go");
                let to_back = back as i64 - code.offset() as i64;
                // A `b` (`back_from`), which reaches: no piece's code is longer than five times
                // PIECE_BYTES_MOST (HostCode::push), 960 KiB.
                encode::retarget(w, to_back)
                    .expect("a piece spans at most 1 MiB, which a `b` reaches")
            } else {
                w
            };
            code.push(&w.to_le_bytes());
        }
        if let Some(call) = self.call {
            Arm64::call(&self.way, code, call);
        }
        if let Some(back) = self.back {
            let here = code.offset() as i64;
            // Reaches: no piece's code is longer than five times PIECE_BYTES_MOST (HostCode::push), 960 KiB.
            let word = encode::branch(false, back as i64 - here)
                .expect("a piece spans at most 1 MiB, which a `b` reaches");
            code.push(&word.to_le_bytes());
        }
        code.restore(after);
    }
}

impl Out<'_> {
    fn put(&mut self, word: u32) {
        self.code.push(&word.to_le_bytes());
    }

    fn put_all(&mut self, words: &[u32]) {
        for &w in words {
            self.put(w);
        }
    }

    fn commit(&mut self, word: u32, resume: Resume) {
        self.code.commit(&word.to_le_bytes(), resume);
    }

    fn next(&self) -> Resume {
        Resume::At(self.address.wrapping_add(INSTRUCTION))
    }

    fn call(&mut self, call: InsideCall) {
        Arm64::call(&self.way, self.code, call);
    }

    /// A branch to be pointed at code placed later: written with offset 0, patched by [`Self::land`].
    fn branch(&mut self, word: u32) -> usize {
        let at = self.code.offset();
        self.put(encode::retarget(word, 0).expect("a branch"));
        at
    }

    fn land(&mut self, from: usize) {
        land(self.code, from);
    }

    /// A test's branch to code placed out of line after the piece.
    fn tail(&mut self, test: u32, tail: impl FnOnce(&mut Tail)) {
        let state = self.code.snapshot();
        let from = self.branch(test);
        let mut t = Tail {
            way: self.way,
            state,
            from,
            words: Vec::new(),
            resume: None,
            fixups: Vec::new(),
            call: None,
            back: None,
            back_from: Vec::new(),
        };
        tail(&mut t);
        self.code.defer(move |code| t.place(code));
    }

    /// `rd` built from `value` in place; the first move is the commit point.
    fn build(&mut self, rd: Reg, value: u64, resume: Resume) {
        if rd == Reg::Zero {
            self.code.after(resume);
            return;
        }
        let rd = number(rd);
        let moves = encode::move_constant(rd, value);
        self.commit(moves[0], resume);
        self.code.fixup(Fixup::Constant {
            register: rd,
            value,
        });
        self.put_all(&moves[1..]);
        self.code.fixed();
    }

    /// `rd` built from guest `address` in place, each word an address place; the first is the commit point.
    fn build_address(&mut self, rd: Reg, address: u64, resume: Resume) {
        if rd == Reg::Zero {
            self.code.after(resume);
            return;
        }
        let rd = number(rd);
        for (part, word) in address_words(rd, address, Holds::Address)
            .into_iter()
            .enumerate()
        {
            note_place(self.code, rd, address, Holds::Address, part);
            if part == 0 {
                self.commit(word, resume);
                self.code.fixup(Fixup::Address {
                    register: rd,
                    value: address,
                });
            } else {
                self.put(word);
            }
        }
        self.code.fixed();
    }
}

/// Every route but these takes stand-ins for the withheld registers its instruction names: a transfer reads
/// them itself, and the inside reads and writes them where they are.
const OWN_WAY: [Route; 4] = [Route::Transfer, Route::Kernel, Route::Trap, Route::Nothing];

/// Routes whose sequence needs t, which then cannot be a stand-in: in process, every route's may.
fn uses_scratch(way: Way, route: Route) -> bool {
    matches!(way, Way::InProcess { .. }) || !matches!(route, Route::Copy | Route::Constant)
}

/// `word` with registers `from` named `to` instead (a pair moves by its first register's field, and any other
/// field naming one of the pair moves with it): the register fields that name them as general registers are
/// found by trying them against the meaning's effects.
fn substitute(word: u32, from: &[Register], to: &[Register]) -> u32 {
    let form = forms::form(word).expect("a decoded word has a form");
    let fields: Vec<(encode::FieldName, Register)> = form
        .fields
        .iter()
        .zip(encode::field_names(form))
        .filter(|((name, _, width), _)| {
            name.starts_with(field::REGISTER) && *width == encode::REGISTER_BITS
        })
        .filter_map(|((name, ..), field)| {
            let named = form.field(word, name)?;
            let k = from.iter().position(|&f| u32::from(f) == named)?;
            Some((field, to[k]))
        })
        .collect();
    let original = decode(word);
    let (uses, defs) = touched(&original);
    let swap = |r: Registers| {
        from.iter().zip(to).fold(r, |r, (&f, &t)| {
            if r.has_bit(bit(f)) {
                r.minus(only(f)).union(only(t))
            } else {
                r
            }
        })
    };
    (1..1u32 << fields.len())
        .rev()
        .map(|subset| {
            fields
                .iter()
                .enumerate()
                .filter(|(k, _)| subset >> k & 1 != 0)
                .fold(word, |w, (_, &(f, r))| {
                    encode::replace(w, f, r.into()).expect("a register fits")
                })
        })
        .find(|&w| {
            let i = decode(w);
            route_of(&i) == route_of(&original) && touched(&i) == (swap(uses), swap(defs))
        })
        .unwrap_or_else(|| panic!("no stand-in for x{from:?} in {word:#010x}"))
}

/// A guest register moved to a stand-in around one instruction, and the saved slot of the stand-in's own value.
struct StandIn {
    from: Register,
    to: Register,
    slot: usize,
}

/// The host code of one guest instruction (docs/native.md section 3.4), after the instructions before it in its
/// straight-line part (`before`): a jump whose targets those show through its table ([`known_jump`]), any other
/// instruction by its route.
pub(crate) fn carry(
    way: Way,
    before: &[(u64, I)],
    i: &I,
    word: u32,
    address: u64,
    aligned: &AlignedBases,
    code: &mut HostCode,
) {
    let route = route_of(i);
    let (uses, defs) = touched(i);
    let named = |r: Register| uses.union(defs).has_bit(bit(r));
    let mut out = Out {
        way,
        code,
        address,
        aligned,
    };
    if known_jump(&mut out, before, i) {
        return;
    }
    let withheld = way.withheld();
    if !withheld.iter().any(|&w| named(w)) || OWN_WAY.contains(&route) {
        carry_route(&mut out, route, i, word);
        return;
    }
    // What moves together: a register pair `casp` names by its first, else each withheld register named.
    let mut groups: Vec<Vec<Register>> = Vec::new();
    if let I::CompareSwap {
        pair: true, rs, rt, ..
    } = *i
    {
        for first in [number(rs), number(rt)] {
            let pair = vec![first, first + 1];
            if pair.iter().any(|r| withheld.contains(r)) && !groups.contains(&pair) {
                groups.push(pair);
            }
        }
    }
    // Each other withheld register named moves alone (a `casp`'s base among them).
    for &w in withheld.iter() {
        if named(w) && !groups.iter().any(|g| g.contains(&w)) {
            groups.push(vec![w]);
        }
    }
    let mut avoid = uses.union(defs);
    let mut scratch_free = !uses_scratch(way, route);
    let mut stand_ins = Vec::new();
    let mut changed = word;
    for group in groups {
        let to: Vec<Register> = if group.len() > 1 {
            let first = free_pair(way, avoid);
            vec![first, first + 1]
        // t stands in for the guest's own t, or, where the instruction names no t, for the first register alone.
        } else if scratch_free && (group[0] == SCRATCH || !named(SCRATCH)) {
            scratch_free = false;
            vec![SCRATCH]
        } else {
            vec![free(way, avoid)]
        };
        for &r in &to {
            avoid = avoid.union(only(r));
        }
        if group != to {
            changed = substitute(changed, &group, &to);
        }
        for (&from, &to) in group.iter().zip(&to) {
            let slot = stand_ins.len();
            stand_ins.push(StandIn { from, to, slot });
        }
    }
    out.code.slow(NativeReason::WithheldRegisterNamed);
    for s in &stand_ins {
        if s.to != SCRATCH {
            out.put(store_page(s.to, saved_slot(s.slot)));
            out.code.relocate(s.to, held_page(saved_slot(s.slot)));
        }
    }
    for s in &stand_ins {
        out.put(if withheld.contains(&s.from) {
            load_page(s.to, withheld_slot(way, s.from))
        } else {
            encode::move_register(s.to, s.from)
        });
        out.code.relocate(s.from, Held::Register(s.to));
    }
    // A stand-in's alignment is not what a test before the loop found.
    let untested = AlignedBases(
        (out.aligned.0.iter().copied())
            .filter(|&(r, _)| !stand_ins.iter().any(|s| s.to == r))
            .collect(),
    );
    out.aligned = &untested;
    carry_route(&mut out, route, &decode(changed), changed);
    for s in &stand_ins {
        if defs.has_bit(bit(s.from)) {
            out.put(if withheld.contains(&s.from) {
                store_page(s.to, withheld_slot(way, s.from))
            } else {
                encode::move_register(s.from, s.to)
            });
        }
        out.code.home(s.from);
    }
    for s in &stand_ins {
        if s.to != SCRATCH {
            out.put(load_page(s.to, saved_slot(s.slot)));
            out.code.home(s.to);
        }
    }
}

fn carry_route(out: &mut Out, route: Route, i: &I, word: u32) {
    let next = out.next();
    if let Way::InProcess { .. } = out.way {
        match (route, *i) {
            (Route::Copy | Route::Split | Route::Aligned | Route::Collision, _)
                if i.memory_access().is_some() =>
            {
                return access_in_process(out, route, i, word);
            }
            (Route::Copy, I::ZeroBlock { rn } | I::CleanCache { rn }) => {
                return by_address_in_process(out, rn, word);
            }
            (Route::Copy, _) if stack_pointer_in_process(out, i, word) => return,
            _ => {}
        }
    }
    match route {
        Route::Copy => match i.memory_access() {
            Some(m) => access(out, &m, one_element(i), None, &[], word),
            None => out.commit(word, next),
        },
        Route::Split => access(
            out,
            &i.memory_access().expect("a load or store"),
            one_element(i),
            None,
            &[],
            word,
        ),
        Route::Aligned => {
            let m = i.memory_access().expect("an access");
            access(out, &m, false, Some(m.bytes), &[], word);
        }
        Route::Collision => collision(out, i, word),
        Route::Nothing => out.code.after(next),
        Route::Rebase => rebase(out, i),
        Route::Transfer => transfer(out, i, word),
        Route::Kernel => {
            out.call(InsideCall::Answer);
            out.code.after(next);
        }
        Route::Constant => match *i {
            I::ReadSystem {
                rt,
                register: SystemRegister::Fixed(value),
            } => out.build(rt, value, next),
            _ => unreachable!("only fixed registers are answered with a constant"),
        },
        Route::FloatStatus => float_status(out, i, word),
        Route::Trap => out.call(InsideCall::Trap),
        Route::Exclusive => exclusive(out, i),
        Route::Area => unreachable!("ARM64 keeps no thread area on a segment"),
    }
}

/// The address an access's first byte is at, built in `into`.
fn first_byte(address: &Address, into: Register) -> Vec<u32> {
    match *address {
        Address::Offset { base, offset } | Address::PreIndex { base, offset } => {
            let mut words = encode::move_constant(into, offset as u64);
            words.push(
                encode::add_extended(false, into, number(base), into, false, u64::BITS, 0)
                    .expect("registers fit"),
            );
            words
        }
        Address::PostIndex { base, .. } => {
            vec![encode::add_immediate(into, number(base), 0).expect("zero fits")]
        }
        Address::Indexed {
            base,
            index,
            extend,
            shift,
        } => vec![
            encode::add_extended(
                false,
                into,
                number(base),
                number(index),
                extend.signed,
                extend.from_bits.into(),
                shift.into(),
            )
            .expect("a load's extend fits an add's"),
        ],
        Address::Literal { .. } => unreachable!("a literal access is rebased"),
    }
}

/// The first byte's offset in its page, built in `into`.
fn page_offset(address: &Address, into: Register) -> u32 {
    let page = PAGE_SIZE as i64;
    match *address {
        Address::Offset { base, offset } | Address::PreIndex { base, offset } => {
            encode::add_immediate(into, number(base), offset.rem_euclid(page))
                .expect("an offset within a page fits")
        }
        _ => first_byte(address, into)[0],
    }
}

/// The page test in front of an access of `bytes` at `address`, built in t, its last word the branch to the
/// probes (offset 0) taken when the access may cross a page. An immediate offset of a power-of-two size takes
/// three words: the access crosses when its first byte's page offset plus `bytes - 1` reaches the page, that is
/// when the last byte's page offset is below `bytes - 1`, so the branch is taken when it is below `bytes` (a
/// first byte at a page's start is probed too, harmlessly).
fn page_test_words(address: &Address, bytes: u32, into: Register) -> Vec<u32> {
    let last = i64::from(bytes) - 1;
    let page = PAGE_SIZE as i64;
    let offset = match *address {
        Address::Offset { offset, .. } | Address::PreIndex { offset, .. } => Some(offset),
        Address::PostIndex { .. } => Some(0),
        _ => None,
    };
    match (offset, base_of(address)) {
        (Some(offset), Some(base)) if bytes.is_power_of_two() => vec![
            encode::add_immediate(into, number(base), (offset + last).rem_euclid(page))
                .expect("an offset within a page fits"),
            encode::and_immediate(into, into, (PAGE_SIZE - 1) & !(u64::from(bytes) - 1))
                .expect("the page offset's bits above the access's are contiguous"),
            encode::compare_branch(false, into, 0).expect("fits"),
        ],
        _ => vec![
            page_offset(address, into),
            encode::and_immediate(into, into, PAGE_SIZE - 1).expect("a page mask"),
            encode::add_immediate(into, into, last).expect("an access is short"),
            encode::test_branch_nonzero(into, PAGE_SIZE.trailing_zeros(), 0).expect("fits"),
        ],
    }
}

/// The base register of an access with one.
fn base_of(address: &Address) -> Option<Reg> {
    match *address {
        Address::Offset { base, .. }
        | Address::PreIndex { base, .. }
        | Address::PostIndex { base, .. }
        | Address::Indexed { base, .. } => Some(base),
        Address::Literal { .. } => None,
    }
}

/// Whether an access may cross a page. A stack pointer base is aligned to [`STACK_ALIGNMENT`] wherever an access
/// is made through it (the hardware checks it, SA0, before any byte is touched), so an immediate offset from it
/// stays in one page when it stays in one aligned run of that many bytes.
fn may_cross_page(m: &MemoryAccess) -> bool {
    let offset = match m.address {
        Address::Offset {
            base: Reg::Sp,
            offset,
        }
        | Address::PreIndex {
            base: Reg::Sp,
            offset,
        } => Some(offset),
        Address::PostIndex { base: Reg::Sp, .. } => Some(0),
        _ => None,
    };
    let run = STACK_ALIGNMENT as i64;
    offset.is_none_or(|offset| offset.rem_euclid(run) + i64::from(m.bytes) > run)
}

/// The slow path a page test in front of an access of `bytes` is.
fn page_test(bytes: u32) -> NativeReason {
    if bytes > u32::from(Q_BYTES) {
        NativeReason::AccessMayCrossPage
    } else {
        NativeReason::HostModelResultRouted
    }
}

/// Whether an access of `bytes` at `address` is at the address its base has modulo `bytes`, so that a base aligned
/// to `bytes` keeps an access of one element in one aligned run of that many bytes, which no page boundary splits.
fn aligned_with_base(address: &Address, bytes: u32) -> bool {
    let run = i64::from(bytes);
    bytes.is_power_of_two()
        && match *address {
            Address::Offset { base, offset } | Address::PreIndex { base, offset } => {
                base != Reg::Sp && offset.rem_euclid(run) == 0
            }
            Address::PostIndex { base, .. } => base != Reg::Sp,
            Address::Indexed { base, shift, .. } => {
                base != Reg::Sp && u32::from(shift) >= bytes.trailing_zeros()
            }
            Address::Literal { .. } => false,
        }
}

/// Whether an instruction accesses one element, not a pair.
fn one_element(i: &I) -> bool {
    matches!(
        i,
        I::Load { .. } | I::Store { .. } | I::LoadVector { .. } | I::StoreVector { .. }
    )
}

/// The one place a guest access is emitted (section 3.1): the alignment test when the form must be aligned
/// (`align` bytes), the page test and probes when it may cross a page, then `prefix` and the copied instruction
/// `word`, the commit point. An access of one element (`one_element`) at its base's alignment tests only that
/// the base is aligned to its size, and the exact page test runs out of line when it is not.
fn access(
    out: &mut Out,
    m: &MemoryAccess,
    one_element: bool,
    align: Option<u32>,
    prefix: &[u32],
    word: u32,
) {
    let base = base_of(&m.address).expect("a literal access is rebased");
    // The stack pointer's alignment is the hardware's to check (SA0).
    if let Some(align) = align.filter(|&a| a > 1 && base != Reg::Sp) {
        out.put(
            encode::and_immediate(SCRATCH, number(base), u64::from(align) - 1)
                .expect("a power of two less one is a logical immediate"),
        );
        out.tail(
            encode::compare_branch(true, SCRATCH, 0).expect("fits"),
            |t| t.call = Some(InsideCall::Misaligned),
        );
    }
    // A base tested once before the loop needs no test here.
    let tested_before =
        one_element && aligned_with_base(&m.address, m.bytes) && out.aligned.holds(base, m.bytes);
    if align.is_none() && m.bytes > 1 && may_cross_page(m) && !tested_before {
        page_crossing(out, m, one_element, &m.address, SCRATCH);
    }
    out.put_all(prefix);
    let next = out.next();
    out.commit(word, next);
}

/// `add rd, base, wA, uxtw`: guest address `a` cut to the window, as its host address (in process).
fn window_address(way: Way, rd: Register, a: Register) -> u32 {
    encode::add_extended(false, rd, way.base(), a, false, u32::BITS, 0).expect("registers fit")
}

/// The mark read out of line where a guest address is outside its window (in process, [`MARK`](crate::way::MARK)), then a word
/// never reached.
fn outside_words(way: Way) -> Vec<u32> {
    vec![
        encode::eor_immediate(way.check(), way.base(), OUTSIDE)
            .expect("one bit is a logical immediate"),
        encode::load_store(form::LDRB, ZERO, way.check(), MARK_OFFSET, 1).expect("fits"),
        encode::exception(form::UDF, 0),
    ]
}

/// The window check of guest address `a` (in process, section 3.2): any bit of it from the window's top up to its
/// top byte, which Linux's Top Byte Ignore leaves out, sends it to the mark. No flags are touched.
fn window_check(out: &mut Out, a: Register) {
    let way = out.way;
    out.put(encode::ubfx(
        way.check(),
        a,
        WINDOW_BITS,
        TAG_LOW - WINDOW_BITS,
    ));
    out.tail(
        encode::compare_branch(true, way.check(), 0).expect("fits"),
        |t| t.words = outside_words(way),
    );
}

/// The check of a new stack pointer's guest value in u (rule d of section 3.2): every bit above the window,
/// the top byte's too, sends it to the mark, where the floor takes it outside its window.
fn stack_check(out: &mut Out) {
    let way = out.way;
    out.put(encode::ubfx(
        SCRATCH,
        way.check(),
        WINDOW_BITS,
        u64::BITS - WINDOW_BITS,
    ));
    out.tail(
        encode::compare_branch(true, SCRATCH, 0).expect("fits"),
        |t| t.words = outside_words(way),
    );
}

/// `sub rd, sp, base`: the guest's stack pointer (in process); displaced, `mov rd, sp`, which holds it.
fn guest_stack(way: Way, rd: Register) -> u32 {
    if displaced(way) {
        encode::add_immediate(rd, ZERO, 0).expect("zero fits")
    } else {
        encode::add_extended(true, rd, ZERO, way.base(), false, u64::BITS, 0)
            .expect("registers fit")
    }
}

/// Whether the way is the in-process way's displaced code (rule e of section 3.2): the stack pointer holds the
/// guest's own, outside the window, and every access through it is checked and cut as through any other register.
fn displaced(way: Way) -> bool {
    matches!(
        way,
        Way::InProcess {
            displaced: true,
            ..
        }
    )
}

/// `mov` of `from` into a written back base register, the stack pointer's write being an `add`.
fn write_back(base: Reg, from: Register) -> u32 {
    match base {
        Reg::Sp => encode::add_immediate(ZERO, from, 0).expect("zero fits"),
        _ => encode::move_register(number(base), from),
    }
}

/// The test of the stack pointer's alignment that SA0 makes of an access through it, where the access goes
/// through another register.
fn stack_alignment(out: &mut Out) {
    out.put(encode::add_immediate(SCRATCH, ZERO, 0).expect("zero fits"));
    out.put(
        encode::and_immediate(SCRATCH, SCRATCH, STACK_ALIGNMENT - 1)
            .expect("a power of two less one is a logical immediate"),
    );
    out.tail(
        encode::compare_branch(true, SCRATCH, 0).expect("fits"),
        |t| t.call = Some(InsideCall::Misaligned),
    );
}

/// A guest access in process (section 3.2 item 1). An immediate or no offset from the stack pointer is the
/// instruction itself (rules a and b); any other is checked and cut to the window.
fn access_in_process(out: &mut Out, route: Route, i: &I, word: u32) {
    let m = i.memory_access().expect("an access");
    // Displaced, every access through the stack pointer is checked and cut as through any other register.
    let stack_kept = !displaced(out.way);
    let align = (route == Route::Aligned).then_some(m.bytes);
    let post = match *i {
        I::SimdMemory {
            post: Some(Reg::X(n)),
            ..
        } => Some(n),
        _ => None,
    };
    let rebuilt = |t: Register| -> (Vec<u32>, u32) {
        let w = encode::replace(word, field::RN, t.into()).expect("a register fits");
        match m.address {
            Address::Indexed { .. } => (
                Vec::new(),
                encode::replace(w, field::RM, ZERO.into()).expect("fits"),
            ),
            _ => (Vec::new(), w),
        }
    };
    let stack_immediate = matches!(
        m.address,
        Address::Offset { base: Reg::Sp, .. }
            | Address::PreIndex { base: Reg::Sp, .. }
            | Address::PostIndex { base: Reg::Sp, .. }
    );
    let through_kept_stack = base_of(&m.address) == Some(Reg::Sp) && stack_kept;
    if let Some((name, rt)) = into_one(i) {
        if through_kept_stack {
            pair_into_one(out, &m, name, rt);
        } else {
            let at = match m.address {
                Address::Offset { offset, .. } | Address::PreIndex { offset, .. } => offset,
                _ => 0,
            };
            access_in_window(out, &m, false, None, None, None, |t| {
                let first = encode::add_immediate(t, t, at).expect("a pair's offset fits");
                let load = encode::load_store(name, rt, t, 0, 1).expect("fits");
                (vec![first], load)
            });
        }
    } else if stack_immediate && post.is_none() && stack_kept {
        access(out, &m, one_element(i), align, &[], word);
    } else if through_kept_stack && post.is_some() {
        stack_post_register(out, &m, post.expect("a register"), word);
    } else {
        let cuttable = match m.address {
            Address::Indexed { .. } => Some(word),
            // A form with no register offset of its own (a pair, a structure) is not cut: see below.
            Address::Offset { offset: 0, .. } => Some(word),
            _ => None,
        };
        access_in_window(out, &m, one_element(i), align, post, cuttable, rebuilt);
    }
}

/// A pair loaded into one register, which Arm leaves open (CONSTRAINED UNPREDICTABLE) and the meaning gives the
/// first element: the single load of the first element that writes it, and the register, else none.
fn into_one(i: &I) -> Option<(encode::Form, Register)> {
    match *i {
        I::LoadPair {
            bytes,
            signed,
            rt,
            rt2,
            ..
        } if rt == rt2 => {
            let name = match (bytes, signed) {
                (X_BYTES, _) => form::LDR,
                (_, true) => form::LDRSW,
                _ => form::LDR_32,
            };
            Some((name, number(rt)))
        }
        I::LoadVectorPair { bytes, rt, rt2, .. } if rt == rt2 => {
            let name = match bytes {
                Q_BYTES => form::LDR_Q,
                X_BYTES => form::LDR_D,
                _ => form::LDR_S,
            };
            Some((name, rt))
        }
        _ => None,
    }
}

/// An access checked and cut to the window: its address before its immediate (`a`) checked, then made the host's in
/// t, from which `words` makes the access (its last word, the commit point). An access by a register offset or at
/// its base with no offset, the copied `cuttable`, is cut by its own addressing (`[base, wA, uxtw]`) where no page
/// probe needs the host address and its form has one. A written back base gets its new value from u after the
/// access, which a fix-up gives it at a stop between the two.
fn access_in_window(
    out: &mut Out,
    m: &MemoryAccess,
    one_element: bool,
    align: Option<u32>,
    post: Option<Register>,
    cuttable: Option<u32>,
    words: impl FnOnce(Register) -> (Vec<u32>, u32),
) {
    let base = base_of(&m.address).expect("a literal access is rebased");
    if base == Reg::Sp {
        stack_alignment(out);
    }
    let (a, offset) = match m.address {
        Address::Indexed {
            base,
            index,
            extend,
            shift,
        } => {
            let from = if base == Reg::Sp {
                out.put(guest_stack(out.way, SCRATCH));
                SCRATCH
            } else {
                number(base)
            };
            out.put(
                encode::add_extended(
                    false,
                    SCRATCH,
                    from,
                    number(index),
                    extend.signed,
                    extend.from_bits.into(),
                    shift.into(),
                )
                .expect("a load's extend fits an add's"),
            );
            (SCRATCH, 0)
        }
        Address::Offset { offset, .. } | Address::PreIndex { offset, .. } if base == Reg::Sp => {
            out.put(guest_stack(out.way, SCRATCH));
            (SCRATCH, offset)
        }
        Address::PostIndex { .. } if base == Reg::Sp => {
            out.put(guest_stack(out.way, SCRATCH));
            (SCRATCH, 0)
        }
        Address::Offset { offset, .. } | Address::PreIndex { offset, .. } => (number(base), offset),
        Address::PostIndex { .. } => (number(base), 0),
        Address::Literal { .. } => unreachable!("a literal access is rebased"),
    };
    if let Some(align) = align.filter(|&a| a > 1) {
        out.put(
            encode::and_immediate(out.way.check(), a, u64::from(align) - 1)
                .expect("a power of two less one is a logical immediate"),
        );
        out.tail(
            encode::compare_branch(true, out.way.check(), 0).expect("fits"),
            |t| t.call = Some(InsideCall::Misaligned),
        );
    }
    window_check(out, a);
    let tested_before =
        one_element && aligned_with_base(&m.address, m.bytes) && out.aligned.holds(base, m.bytes);
    let page_test = align.is_none() && m.bytes > 1 && may_cross_page(m) && !tested_before;
    let cut = cuttable
        .filter(|_| !page_test)
        .and_then(|word| match m.address {
            Address::Indexed { .. } => Some(
                encode::register_offset_uxtw(word, out.way.base(), a)
                    .expect("a register-offset access"),
            ),
            _ => encode::register_offset_at_base(word, out.way.base(), a).ok(),
        });
    if cut.is_none() {
        out.put(window_address(out.way, SCRATCH, a));
    }
    if page_test {
        let at = Address::Offset {
            base: Reg::X(SCRATCH),
            offset,
        };
        page_crossing(out, m, one_element, &at, out.way.check());
    }
    let written_back = match (m.address, post) {
        (_, Some(n)) => Some(
            encode::add_extended(false, out.way.check(), number(base), n, false, u64::BITS, 0)
                .expect("registers fit"),
        ),
        (Address::PreIndex { offset, .. } | Address::PostIndex { offset, .. }, None) => {
            Some(encode::add_immediate(out.way.check(), number(base), offset).expect("a step fits"))
        }
        _ => None,
    };
    if let Some(w) = written_back {
        out.put(w);
    }
    let (prefix, access) = match cut {
        Some(access) => (Vec::new(), access),
        None => words(SCRATCH),
    };
    out.put_all(&prefix);
    let next = out.next();
    out.commit(access, next);
    if written_back.is_some() {
        out.code.fixup(Fixup::Move {
            register: number(base),
            from: out.way.check(),
        });
        out.put(write_back(base, out.way.check()));
        out.code.fixed();
    }
}

/// A structure access through the stack pointer post-indexed by register `n` (in process): the access at the stack
/// pointer (rule a), and the stack pointer's write by rule d, made in u and given to it after the access.
fn stack_post_register(out: &mut Out, m: &MemoryAccess, n: Register, word: u32) {
    stack_alignment(out);
    if m.bytes > 1 {
        page_crossing(out, m, false, &m.address, out.way.check());
    }
    out.put(guest_stack(out.way, out.way.check()));
    out.put(
        encode::add_extended(
            false,
            out.way.check(),
            out.way.check(),
            n,
            false,
            u64::BITS,
            0,
        )
        .expect("registers fit"),
    );
    stack_check(out);
    out.put(window_address(out.way, out.way.check(), out.way.check()));
    out.put(encode::add_immediate(SCRATCH, ZERO, 0).expect("zero fits"));
    let next = out.next();
    out.commit(
        encode::replace(word, field::RN, SCRATCH.into()).expect("a register fits"),
        next,
    );
    out.code.fixup(Fixup::Move {
        register: ZERO,
        from: out.way.check(),
    });
    out.put(encode::add_immediate(ZERO, out.way.check(), 0).expect("zero fits"));
    out.code.fixed();
}

/// The most an `add` or `sub` of the stack pointer by an immediate moves it with only a probe after it (rule c): the
/// unmapped bytes below a window less the probe's page.
const STACK_STEP: u64 = wcontainers_abi::LOWEST_ADDRESS - PAGE_SIZE;

/// An instruction that reads or writes the stack pointer as a value, in process (section 3.2 item 1, rules c and
/// d, and the read of the guest's stack pointer); false, with nothing written, for any other.
fn stack_pointer_in_process(out: &mut Out, i: &I, word: u32) -> bool {
    // Displaced, the stack pointer is the guest's own, read and written as it is.
    if displaced(out.way) {
        return false;
    }
    let next = out.next();
    let (rd, rn, operand, width) = match *i {
        I::AddSub {
            rd,
            rn,
            operand,
            width,
            ..
        } => (rd, rn, Some(operand), width),
        I::Logical {
            rd: Reg::Sp, width, ..
        } => (Reg::Sp, Reg::Zero, None, width),
        _ => return false,
    };
    if rd != Reg::Sp && rn != Reg::Sp {
        return false;
    }
    let reads = |out: &mut Out, w: u32| {
        if rn == Reg::Sp {
            out.put(guest_stack(out.way, SCRATCH));
            encode::replace(w, field::RN, SCRATCH.into()).expect("a register fits")
        } else {
            w
        }
    };
    if rd != Reg::Sp {
        let w = reads(out, word);
        out.commit(w, next);
        return true;
    }
    if let (Reg::Sp, Some(Operand::Imm(step)), Width::X64) = (rn, operand, width)
        && step <= STACK_STEP
    {
        let I::AddSub { subtract, .. } = *i else {
            unreachable!("only an add or sub moves the stack pointer by an immediate");
        };
        out.commit(word, next);
        // The probe: the new frame's lowest word after a sub, the freed frame's last after an add.
        out.put(if subtract {
            encode::load_store(form::LDR_32, ZERO, ZERO, 0, 1).expect("fits")
        } else {
            let word_bytes = i64::from(W_BYTES);
            encode::load_unscaled_32(ZERO, ZERO, -word_bytes).expect("fits")
        });
        return true;
    }
    let w = reads(out, word);
    out.put(encode::replace(w, field::RD, out.way.check().into()).expect("a register fits"));
    stack_check(out);
    out.commit(
        encode::add_extended(
            false,
            ZERO,
            out.way.base(),
            out.way.check(),
            false,
            u32::BITS,
            0,
        )
        .expect("registers fit"),
        next,
    );
    true
}

/// A cache or zeroing operation by guest address in process: checked and cut to the window as an access is.
fn by_address_in_process(out: &mut Out, rn: Reg, word: u32) {
    let a = number(rn);
    window_check(out, a);
    out.put(window_address(out.way, SCRATCH, a));
    let next = out.next();
    out.commit(
        encode::replace(word, field::RT, SCRATCH.into()).expect("a register fits"),
        next,
    );
}

/// The page test in front of an access that may cross a page, built in `into`, and out of line the probes of its
/// first and last bytes, which run before the access when it crosses (section 3.1). `at` is where the probes find
/// the access: the guest's address in the other ways, the host's in the window in process.
fn page_crossing(out: &mut Out, m: &MemoryAccess, one_element: bool, at: &Address, into: Register) {
    let base = base_of(&m.address).expect("a literal access is rebased");
    out.code.slow(page_test(m.bytes));
    let test = page_test_words(at, m.bytes, into);
    let (crossing, before) = test.split_last().expect("a test ends in its branch");
    let mut probes = Vec::new();
    // The probes go through t, so the check SA0 makes of a stack pointer base comes before them.
    if base == Reg::Sp {
        let skip = 2 * INSTRUCTION as i64;
        probes.extend([
            encode::add_immediate(into, number(base), 0).expect("zero fits"),
            encode::and_immediate(into, into, STACK_ALIGNMENT - 1)
                .expect("a power of two less one is a logical immediate"),
            encode::compare_branch(false, into, skip).expect("fits"),
            call_word(InsideCall::Misaligned),
        ]);
    }
    probes.extend(first_byte(at, into));
    let last = i64::from(m.bytes) - 1;
    if m.write {
        probes.push(encode::load_add(form::LDADDB, ZERO, ZERO, into));
        probes.push(encode::add_immediate(into, into, last).expect("an access is short"));
        probes.push(encode::load_add(form::LDADDB, ZERO, ZERO, into));
    } else {
        probes.push(encode::load_store(form::LDRB, ZERO, into, 0, 1).expect("fits"));
        probes.push(
            encode::load_store(form::LDRB, ZERO, into, last as u64, 1).expect("an access is short"),
        );
    }
    if one_element && aligned_with_base(&m.address, m.bytes) {
        out.put(
            encode::and_immediate(into, number(base), u64::from(m.bytes) - 1)
                .expect("a power of two less one is a logical immediate"),
        );
        let resume_at = out.code.offset() + INSTRUCTION as usize;
        // Out of line: the exact test, whose branch skips the way back when the access crosses.
        let skip = encode::retarget(*crossing, 2 * INSTRUCTION as i64).expect("fits");
        out.tail(encode::compare_branch(true, into, 0).expect("fits"), |t| {
            t.words.extend_from_slice(before);
            t.words.push(skip);
            t.back_from.push(t.words.len());
            t.words.push(encode::branch(false, 0).expect("fits"));
            t.words.extend(probes);
            t.back = Some(resume_at);
        });
    } else {
        out.put_all(before);
        let resume_at = out.code.offset() + INSTRUCTION as usize;
        out.tail(*crossing, |t| {
            t.words = probes;
            t.back = Some(resume_at);
        });
    }
}

/// A load or store whose register fields collide where Arm leaves the result open: the colliding transfer
/// register becomes t, and a pair into one register loads its first element alone, either way the meaning's result
/// (section 3.4).
fn collision(out: &mut Out, i: &I, word: u32) {
    let m = i.memory_access().expect("a load or store");
    let base = match m.address {
        Address::PreIndex { base, .. } | Address::PostIndex { base, .. } => Some(base),
        _ => None,
    };
    let replace = |w: u32, f: encode::FieldName, r: Register| {
        encode::replace(w, f, r.into()).expect("a register fits")
    };
    if let Some((name, rt)) = into_one(i) {
        return pair_into_one(out, &m, name, rt);
    }
    match *i {
        I::Load { .. } => access(out, &m, true, None, &[], replace(word, field::RT, SCRATCH)),
        I::Store { rt, .. } => {
            let save = encode::move_register(SCRATCH, number(rt));
            access(
                out,
                &m,
                true,
                None,
                &[save],
                replace(word, field::RT, SCRATCH),
            );
        }
        // The meaning writes rt2, then rt, then the base: the base wins, so the one register it shares goes to t.
        I::LoadPair { rt, rt2, .. } => {
            let pick = |r: Reg| if base == Some(r) { SCRATCH } else { number(r) };
            let changed = replace(replace(word, field::RT, pick(rt)), field::RT2, pick(rt2));
            access(out, &m, false, None, &[], changed);
        }
        I::StorePair { rt, rt2, .. } => {
            let base = base.expect("a store pair collides only with its written back base");
            let save = encode::move_register(SCRATCH, number(base));
            let pick = |r: Reg| if r == base { SCRATCH } else { number(r) };
            let changed = replace(replace(word, field::RT, pick(rt)), field::RT2, pick(rt2));
            access(out, &m, false, None, &[save], changed);
        }
        _ => unreachable!("only loads and stores collide"),
    }
}

/// A load pair into one register ([`into_one`]), which no host instruction does without naming one register twice:
/// the first element alone is loaded into `rt` by the load `name`, from t, after the pair's page test, and a written
/// back base gets its new value from t after it (a fix-up).
fn pair_into_one(out: &mut Out, m: &MemoryAccess, name: encode::Form, rt: Register) {
    let (base, offset, post) = match m.address {
        Address::Offset { base, offset } => (base, offset, None),
        Address::PreIndex { base, offset } => (base, offset, Some(false)),
        Address::PostIndex { base, offset } => (base, offset, Some(true)),
        _ => unreachable!("a pair has an immediate offset"),
    };
    let mut prefix = Vec::new();
    // The load goes through t unless the base is written back after it, so a stack pointer base gets the check
    // SA0 would make.
    if base == Reg::Sp && post != Some(true) {
        let skip = 2 * INSTRUCTION as i64;
        prefix.extend([
            encode::add_immediate(SCRATCH, ZERO, 0).expect("zero fits"),
            encode::and_immediate(SCRATCH, SCRATCH, STACK_ALIGNMENT - 1)
                .expect("a power of two less one is a logical immediate"),
            encode::compare_branch(false, SCRATCH, skip).expect("fits"),
            call_word(InsideCall::Misaligned),
        ]);
    }
    prefix.extend(first_byte(&Address::Offset { base, offset }, SCRATCH));
    let from = if post == Some(true) {
        number(base)
    } else {
        SCRATCH
    };
    let load = encode::load_store(name, rt, from, 0, 1).expect("fits");
    access(out, m, false, None, &prefix, load);
    if post.is_some() {
        let base = number(base);
        out.code.fixup(Fixup::Move {
            register: base,
            from: SCRATCH,
        });
        out.put(encode::add_immediate(base, SCRATCH, 0).expect("zero fits"));
        out.code.fixed();
    }
}

/// A pc-relative instruction rebuilt on its guest address.
fn rebase(out: &mut Out, i: &I) {
    let at = out.address;
    let next = out.next();
    let (rt, bytes, offset, name) = match *i {
        I::PcRelative { rd, page, offset } => {
            let from = if page { at & !(ADRP_PAGE - 1) } else { at };
            return out.build_address(rd, from.wrapping_add_signed(offset), next);
        }
        I::Load {
            bytes,
            signed,
            rt,
            address: Address::Literal { offset },
        } => {
            let name = match (bytes, signed) {
                (_, Some(_)) => form::LDRSW,
                (X_BYTES, None) => form::LDR,
                _ => form::LDR_32,
            };
            (number(rt), bytes, offset, name)
        }
        I::LoadVector {
            bytes,
            rt,
            address: Address::Literal { offset },
        } => {
            let name = match bytes {
                Q_BYTES => form::LDR_Q,
                X_BYTES => form::LDR_D,
                _ => form::LDR_S,
            };
            (rt, bytes, offset, name)
        }
        _ => unreachable!("only pc-relative forms are rebased"),
    };
    let target = at.wrapping_add_signed(offset);
    let in_process = matches!(out.way, Way::InProcess { .. });
    // In process a literal outside the window faults as the guest's load would; this is known here.
    if in_process && target >> WINDOW_BITS != 0 {
        out.put_all(&outside_words(out.way));
        return;
    }
    for (part, word) in address_words(SCRATCH, target, Holds::Address)
        .into_iter()
        .enumerate()
    {
        note_place(out.code, SCRATCH, target, Holds::Address, part);
        out.put(word);
    }
    if in_process {
        out.put(window_address(out.way, SCRATCH, SCRATCH));
    }
    // Whether the access crosses a page is known here, from the guest address.
    let last = u64::from(bytes) - 1;
    if target % PAGE_SIZE + last >= PAGE_SIZE {
        out.code.slow(page_test(bytes.into()));
        out.put(encode::load_store(form::LDRB, ZERO, SCRATCH, 0, 1).expect("fits"));
        out.put(encode::load_store(form::LDRB, ZERO, SCRATCH, last, 1).expect("fits"));
    }
    let load = encode::load_store(name, rt, SCRATCH, 0, 1).expect("fits");
    out.commit(load, next);
}

/// The exit to the direct guest `target` (section 3.2): its entry slot's address built in t and a jump there,
/// the first word being the one a loader links. With `commit` the current instruction is done from that word on, as
/// a conditional branch's taken side is (`transfer`), so that a stop anywhere in the exit, or at the branch linked over
/// its first word, goes on where `commit` says. A target beyond the mirror goes to the inside, which reports it as its
/// jump's would be.
pub(crate) fn exit(way: Way, code: &mut HostCode, target: u64, commit: Option<Resume>) {
    if let Some(resume) = commit {
        code.after(resume);
    }
    if target >> way.reach_bits() != 0 {
        Arm64::call(&way, code, InsideCall::Exit);
        return;
    }
    let slot = Holds::EntrySlot {
        table: way.slot_table(),
    };
    let moves = address_words(SCRATCH, target, slot);
    let lead = code.lead_after_commit();
    let start = code.offset();
    // The exit's first word, which a loader or linking within the code links, is still to be written.
    let mut first = true;
    let word = |code: &mut HostCode, first: &mut bool, w: u32| {
        if std::mem::take(first) {
            code.exit(&w.to_le_bytes(), target, None);
        } else {
            code.push(&w.to_le_bytes());
        }
    };
    if lead > 0 {
        let settle = encode::add_immediate(COUNT, COUNT, -i64::from(lead)).expect("a lead fits");
        code.settling_exit(&settle.to_le_bytes(), target, None);
        first = false;
    }
    // Leaving a piece that keeps u or the base elsewhere gives them back their usual registers first.
    let settled = code.offset();
    let (stores, rest) = leave_words(way);
    for w in stores {
        word(code, &mut first, w);
    }
    release_kept(way, code);
    for w in rest {
        code.push(&w.to_le_bytes());
    }
    // Linking within the piece links before these words, however many (none where the way keeps u and the base in
    // their usual registers).
    code.leaving(start, code.offset() - settled);
    note_place(code, SCRATCH, target, slot, 0);
    word(code, &mut first, moves[0]);
    for (part, w) in moves.iter().enumerate().skip(1) {
        note_place(code, SCRATCH, target, slot, part);
        code.push(&w.to_le_bytes());
    }
    code.push(&encode::branch_register(form::BR, SCRATCH).to_le_bytes());
}

/// The look at the interrupt flag (way.rs [`LOOK_AT`]) at the start of a part a branch inside the piece goes back to:
/// `ldr x23, [x28, #LOOK_AT]`, then `cbnz x23` to an exit to the part's own guest address, out of line, which only
/// leaves the piece, so that the executor takes the interrupt before anything of the part has run. The machine way
/// writes none: its interrupts stop the virtual machine.
pub(crate) fn look(way: Way, code: &mut HostCode) {
    if way == Way::Machine {
        return;
    }
    code.begin_here();
    code.push(&load_page(SCRATCH, LOOK_AT).to_le_bytes());
    let from = code.offset();
    let test = encode::compare_branch(true, SCRATCH, 0).expect("a branch");
    code.push(&test.to_le_bytes());
    let state = code.snapshot();
    let target = state.0.guest;
    code.defer(move |code| {
        let after = code.snapshot();
        code.restore(state);
        code.before_instruction();
        land(code, from);
        let written = code.exits.len();
        exit(way, code, target, None);
        code.only_leaves(written);
        code.restore(after);
    });
}

/// The words that build guest `address`, or its entry slot's address, in `rd`: as many for every address of a
/// movable page.
fn address_words(rd: Register, address: u64, holds: Holds) -> Vec<u32> {
    encode::move_address(rd, held(address, holds))
}

/// The value the words of an address place build.
fn held(address: u64, holds: Holds) -> u64 {
    match holds {
        Holds::Address => address,
        // The table's bits are all above a reachable address's slot offset, so the sum is the union.
        Holds::EntrySlot { table } => table + (address << SLOT_SHIFT),
    }
}

/// Notes that the next word written is word `part` of those building `address` in `rd`.
fn note_place(code: &mut HostCode, rd: Register, address: u64, holds: Holds, part: usize) {
    code.place(AddressPlace {
        start: 0,
        register: rd,
        part: u8::try_from(part).expect("a value builds in few words"),
        address,
        holds,
    });
}

/// The guest pages between which translated code moves by its address places alone (section 3.2): from one of
/// them `adrp`'s furthest page is still at or above zero, and a direct branch's furthest target from anywhere on
/// it is still under the mirror's reach, so no address the code names wraps or leaves the mirror, and each builds
/// in as many words. The trait's `movable` is the machine way's; a process way's translation moves only between
/// pages of its own.
pub fn movable(way: Way) -> Range<u64> {
    encode::page_reach(ADRP_PAGE)..(1 << way.reach_bits()) - encode::branch_reach() - PAGE_SIZE
}

/// Writes the word at `place` for its address.
pub(crate) fn write_place(code: &mut [u8], place: &AddressPlace) {
    let word = encode::move_address_word(
        place.register,
        held(place.address, place.holds),
        usize::from(place.part),
    );
    let start = usize::try_from(place.start).expect("a host offset fits usize");
    code[start..start + size_of::<u32>()].copy_from_slice(&word.to_le_bytes());
}

/// The words a loader fills: a slot's moves and jump, and a direct branch (section 3.2).
pub struct LinkWords {
    /// Each move of a slot, from the lowest part up: the word with its immediate clear, and its immediate's bits.
    pub moves: [(u32, u32); SLOT_MOVES],
    /// The slot's jump through t.
    pub jump: u32,
    /// A direct branch with no offset, and its offset's bits.
    pub branch: (u32, u32),
    /// An empty slot's first word.
    pub empty: u32,
    /// The first move of a jump's last target, as `moves`; the others are a slot's.
    pub last_target_first: (u32, u32),
    /// A jump's test once its last target is made: it goes past the call.
    pub last_target_test: u32,
    /// A jump's direct branch to its last target's piece before it is linked.
    pub last_target_branch: u32,
}

/// The words a loader fills, from the encoder.
pub fn link_words() -> LinkWords {
    let moves = std::array::from_fn(|k| {
        let half = k as u32;
        let clear = encode::movk(SCRATCH, 0, half);
        (clear, clear ^ encode::movk(SCRATCH, u16::MAX, half))
    });
    let clear = encode::branch(false, 0).expect("a branch");
    let back = encode::branch(false, -(INSTRUCTION as i64)).expect("a branch");
    LinkWords {
        moves,
        jump: encode::branch_register(form::BR, SCRATCH),
        branch: (clear, clear ^ back),
        empty: encode::exception(form::UDF, 0),
        last_target_first: {
            let clear = last_target_move(0, 0);
            (clear, clear ^ last_target_move(0, u16::MAX))
        },
        last_target_test: encode::compare_branch(
            true,
            SCRATCH,
            between(LAST_TARGET_TEST, LAST_TARGET_MISSED),
        )
        .expect("in reach"),
        last_target_branch: encode::branch(false, between(LAST_TARGET_BRANCH, LAST_TARGET_MISSED))
            .expect("in reach"),
    }
}

/// A branch, call or return (section 3.2): a direct target is left through its exit, a jump through a register
/// through the target's entry slot.
fn transfer(out: &mut Out, i: &I, word: u32) {
    let at = out.address;
    let next = out.next();
    let return_address = at.wrapping_add(INSTRUCTION);
    match *i {
        I::Branch { link, offset } => {
            let target = at.wrapping_add_signed(offset);
            if link {
                out.build_address(Reg::X(LINK), return_address, Resume::At(target));
                exit(out.way, out.code, target, None);
            } else {
                exit(out.way, out.code, target, Some(Resume::At(target)));
            }
        }
        I::BranchCond { offset, .. }
        | I::CompareBranch { offset, .. }
        | I::TestBranch { offset, .. } => {
            let mut word = word;
            if let I::CompareBranch { rt, .. } | I::TestBranch { rt, .. } = *i
                && out.way.withheld().contains(&number(rt))
            {
                out.code.slow(NativeReason::WithheldRegisterNamed);
                out.put(load_page(SCRATCH, withheld_slot(out.way, number(rt))));
                word = encode::replace(word, field::RT, SCRATCH.into()).expect("a register fits");
            }
            let taken = out.code.offset();
            let unlinked = encode::retarget(word, 0).expect("a branch");
            out.put(unlinked);
            out.code.after(next);
            let target = at.wrapping_add_signed(offset);
            // The test's own branch goes straight to the target's piece once it is linked.
            if target >> out.way.reach_bits() == 0 {
                let back = encode::retarget(word, -(INSTRUCTION as i64)).expect("a branch");
                out.code.branch_exit(taken, target, unlinked ^ back, None);
                // Another piece is entered through the exit, which gives u and the base back their registers.
                if out.way.moves_kept() {
                    out.code.local(taken);
                }
            }
            // The taken side's exit goes out of line; the run goes on at the next instruction.
            let state = out.code.snapshot();
            let way = out.way;
            out.code.defer(move |code| {
                let after = code.snapshot();
                code.restore(state);
                land(code, taken);
                code.after(Resume::At(target));
                exit(way, code, target, None);
                code.restore(after);
            });
        }
        I::BranchRegister { op, rn } => jump(out, op, rn),
        _ => unreachable!("only transfers are routed as transfers"),
    }
}

/// The link register.
pub const LINK: Register = 30;

/// A jump through a register to the entry slot of its target (section 3.2).
fn jump(out: &mut Out, op: BranchRegister, rn: Reg) {
    // A jump through a register ends its straight-line part and goes on to no part of the piece, so no add before it
    // counted events past it (translator `counted_ahead`): once it is done, the count is the guest's.
    assert_eq!(
        out.code.lead_after_commit(),
        0,
        "a jump through a register leaves with the guest's count"
    );
    // Its last target's branch and its slot are entered as from outside a piece.
    if out.way.moves_kept() {
        leave(out);
    }
    let n = number(rn);
    let way = out.way;
    let withheld = way.withheld().contains(&n);
    let (source, held) = if withheld {
        (SCRATCH, held_page(withheld_slot(way, n)))
    } else {
        (n, Held::Register(n))
    };
    let return_address = out.address.wrapping_add(INSTRUCTION);
    // A call through any register but x30 builds x30 first, so that its last target's hit is one direct branch.
    let linked_first = op == BranchRegister::Blr && !withheld && n != LINK;
    if withheld {
        out.code.slow(NativeReason::WithheldRegisterNamed);
        out.put(load_page(SCRATCH, withheld_slot(way, n)));
    } else if op == BranchRegister::Ret {
        last_target(out, n);
    } else if linked_first {
        out.build_address(Reg::X(LINK), return_address, Resume::Through(held));
        last_target(out, n);
    }
    let reach = way.reach_bits();
    out.put(encode::ubfx(SCRATCH, source, reach, TAG_LOW - reach));
    out.tail(
        encode::compare_branch(true, SCRATCH, 0).expect("fits"),
        |t| {
            t.resume = Some(Resume::Through(held));
            if op == BranchRegister::Blr && !linked_first {
                t.fixups.push(Fixup::Address {
                    register: LINK,
                    value: return_address,
                });
            }
            t.call = Some(InsideCall::Unreachable);
        },
    );
    if withheld {
        out.put(load_page(SCRATCH, withheld_slot(way, n)));
    }
    // In process the slot is the host address's: the target cut to the window, plus the window's base.
    let (source, reach, table) = match way {
        Way::InProcess {
            displaced: false, ..
        } => {
            out.put(window_address(out.way, SCRATCH, source));
            (SCRATCH, PROCESS_REACH_BITS, PROCESS_SLOTS)
        }
        _ => (source, reach, way.slot_table()),
    };
    out.put(encode::ubfiz(SCRATCH, source, SLOT_SHIFT, reach));
    out.put(encode::bfxil(SCRATCH, SCRATCH, SLOT_SHIFT, ALIGNMENT_BITS));
    out.put(
        encode::eor_immediate(SCRATCH, SCRATCH, table)
            .expect("the slot table's base is a logical immediate"),
    );
    // Once t holds the slot, the jump is made: a stop goes on at the slot's guest address, x30 given its return
    // address by a call. A return goes by `br` too until calls push the return address's slot (the call stub): a
    // `ret` would be foreseen from a return-address stack that holds none of the guest's.
    let slot = Resume::Slot(Held::Register(SCRATCH));
    match op {
        BranchRegister::Blr if linked_first => {}
        BranchRegister::Blr => out.build_address(Reg::X(LINK), return_address, slot),
        BranchRegister::Br | BranchRegister::Ret => out.code.after(slot),
    }
    out.put(encode::branch_register(form::BR, SCRATCH));
}

/// The branch table a `br` goes through when the instructions before it in its straight-line part show its
/// target to be a constant base plus a byte (section 3.2, "A jump table's known targets"): `br xN` where xN was
/// last written by `add xN, xB, xE` (shifted left or extended), xB holding a constant guest address (`adr`, or
/// `adrp` and `add`), and xE, no other register, last written by a one-byte load into xE itself, with nothing
/// after the add writing xE. Gives xN, xE and the table, whose start is where it is written.
fn known_targets(
    way: Way,
    before: &[(u64, I)],
    i: &I,
) -> Option<(Register, Register, BranchTable)> {
    let I::BranchRegister {
        op: BranchRegister::Br,
        rn: Reg::X(n),
    } = *i
    else {
        return None;
    };
    let add = habits::last_def(before, Reg::X(n), before.len())?;
    let I::AddSub {
        width: Width::X64,
        subtract: false,
        set_flags: false,
        rn: base_register,
        operand,
        ..
    } = before[add].1
    else {
        return None;
    };
    let (index, shift, extend) = match operand {
        Operand::Shifted {
            rm,
            shift: Shift::Lsl,
            amount,
        } => (rm, amount, None),
        Operand::Extended { rm, extend, amount } => (rm, amount, Some(extend)),
        _ => return None,
    };
    let Reg::X(e) = index else {
        return None;
    };
    // Nothing from the add on writes xE: the add writes xN, so xE is no other register.
    let written_from = |from: usize, r: Register| {
        before[from..]
            .iter()
            .any(|(_, later)| touched(later).1.has_bit(bit(r)))
    };
    if [n, e].iter().any(|r| way.withheld().contains(r)) || written_from(add, e) {
        return None;
    }
    let load = habits::last_def(before, index, add)?;
    let I::Load {
        bytes,
        signed: None,
        rt,
        address,
    } = before[load].1
    else {
        return None;
    };
    // The value added must be the byte itself, not a base the load writes back.
    let writes_back_index = matches!(
        address,
        Address::PreIndex { base, .. } | Address::PostIndex { base, .. } if base == index
    );
    if rt != index || writes_back_index || usize::from(bytes) != size_of::<u8>() {
        return None;
    }
    let base = habits::constant(before, base_register, add)?;
    Some((
        n,
        e,
        BranchTable {
            start: 0,
            base,
            entries: 1 << u8::BITS,
            shift,
            // Only a sign extension from the byte's own bits gives it a sign.
            signed: extend.is_some_and(|x| x.signed && u32::from(x.from_bits) <= u8::BITS),
            retarget: {
                let clear = encode::branch(false, 0).expect("a branch");
                clear ^ encode::branch(false, -(INSTRUCTION as i64)).expect("a branch")
            },
        },
    ))
}

/// A jump whose targets are known (see [`known_targets`]): `adr t, table; add t, t, xE, lsl #2; br t`, the `br`
/// its commit point, then the table of one direct branch for each value of the byte, which the loader points at
/// the target's piece and which until then goes to the jump through the target's slot written after it. Nothing
/// is read from memory and only branches the translator wrote are taken. False, with nothing written, for any
/// other jump.
fn known_jump(out: &mut Out, before: &[(u64, I)], i: &I) -> bool {
    let way = out.way;
    let Some((n, e, table)) = known_targets(way, before, i) else {
        return false;
    };
    // The table's branches are exits, which leave with u and the base in their usual registers (and, as every jump's,
    // with the count the guest's: `jump`).
    if way.moves_kept() {
        return false;
    }
    let code = &mut *out.code;
    let word = INSTRUCTION as i64;
    let index = encode::add_extended(false, SCRATCH, SCRATCH, e, false, u64::BITS, ALIGNMENT_BITS)
        .expect("a shift by the alignment fits");
    let into_table = encode::branch_register(form::BR, SCRATCH);
    // The table starts after the adr, the add and the br.
    let lead_in = [index, into_table].len() as i64 + 1;
    code.push(
        &encode::adr(SCRATCH, lead_in * word)
            .expect("the table is near")
            .to_le_bytes(),
    );
    code.push(&index.to_le_bytes());
    // Past the commit point the guest is at the target, which xN still holds.
    code.commit(
        &into_table.to_le_bytes(),
        Resume::Through(Held::Register(n)),
    );
    code.branch_table(table);
    for k in 0..table.entries {
        let to_jump = i64::from(table.entries - k) * word;
        code.push(
            &encode::branch(false, to_jump)
                .expect("the jump after the table is near")
                .to_le_bytes(),
        );
    }
    jump(out, BranchRegister::Br, Reg::X(n));
    true
}

/// The bytes from word `from` of a return's start to word `to`.
fn between(from: usize, to: usize) -> i64 {
    ((to - from) as u64 * INSTRUCTION) as i64
}

/// Move `k` of a jump's last target into t, from the lowest part up, with immediate `imm16`: a `movz`, then a
/// slot's `movk`s.
fn last_target_move(k: usize, imm16: u16) -> u32 {
    let half = k as u32;
    if k == 0 {
        encode::movz(SCRATCH, imm16, half)
    } else {
        encode::movk(SCRATCH, imm16, half)
    }
}

/// The moves of a jump's last target, with their immediates clear.
fn last_target_moves() -> [u32; SLOT_MOVES] {
    std::array::from_fn(|k| last_target_move(k, 0))
}

/// A return's or call's last target compared in line (docs/native.md section 3.2): on a match a direct branch the
/// inside links to that target's piece, otherwise on to the jump through the target's slot, by way of a call that has
/// the inside make this target the last one while there is none.
fn last_target(out: &mut Out, n: Register) {
    out.put_all(&last_target_moves());
    out.put(encode::logical_register(
        form::EOR_SHIFTED,
        SCRATCH,
        SCRATCH,
        n,
    ));
    out.put(
        encode::compare_branch(true, SCRATCH, between(LAST_TARGET_TEST, LAST_TARGET_CALL))
            .expect("in reach"),
    );
    out.put(
        encode::branch(false, between(LAST_TARGET_BRANCH, LAST_TARGET_MISSED)).expect("in reach"),
    );
    out.call(InsideCall::LastTarget);
}

/// A read or write of the float status or mode between two calls into the inside.
fn float_status(out: &mut Out, i: &I, word: u32) {
    let next = out.next();
    out.call(InsideCall::FloatBefore);
    match *i {
        I::WriteSystem {
            register: SystemRegister::Fpcr,
            rt,
        } => {
            out.put(
                encode::and_immediate(SCRATCH, number(rt), FPCR_BITS.into())
                    .expect("the presented bits are a logical immediate"),
            );
            out.commit(
                encode::replace(word, field::RT, SCRATCH.into()).expect("a register fits"),
                next,
            );
        }
        _ => out.commit(word, next),
    }
    out.code.fixup(Fixup::FloatStatus);
    out.call(InsideCall::FloatAfter);
    out.code.fixed();
}

/// The forms that load or swap `bytes` at a bare register.
fn sized(bytes: u32) -> (encode::Form, encode::Form, encode::Form) {
    match u8::try_from(bytes) {
        Ok(1) => (form::LDRB, form::LDADDB, form::CASB),
        Ok(H_BYTES) => (form::LDRH, form::LDADDH, form::CASH),
        Ok(W_BYTES) => (form::LDR_32, form::LDADD_32, form::CAS_32),
        _ => (form::LDR, form::LDADD_64, form::CAS),
    }
}

fn monitor(field: usize) -> u64 {
    page_word(field, 0)
}

/// The exclusive monitor kept in the register page as the meanings keep it (section 3.4, Exclusive).
fn exclusive(out: &mut Out, i: &I) {
    let next = out.next();
    // In process the guest's addresses are kept and compared as they are, and the accesses go to their host
    // addresses in u.
    let in_process = matches!(out.way, Way::InProcess { .. });
    let bytes_at = monitor(offset_of!(RegisterPage, exclusive_bytes));
    let address_at = monitor(offset_of!(RegisterPage, exclusive_address));
    let low_at = monitor(offset_of!(RegisterPage, exclusive_low));
    let high_at = monitor(offset_of!(RegisterPage, exclusive_high));
    match *i {
        I::ClearExclusive => out.commit(store_page(ZERO, bytes_at), next),
        I::LoadExclusive {
            bytes,
            pair,
            rt,
            rt2,
            rn,
        } => {
            let total = u32::from(bytes) * if pair { 2 } else { 1 };
            let m = i.memory_access().expect("an access");
            // The access goes through t, so a stack pointer base gets the check SA0 would make, and `ubfx`,
            // which reads register 31 as zero, takes it from t.
            let untag = if rn == Reg::Sp {
                let copy = if in_process {
                    guest_stack(out.way, SCRATCH)
                } else {
                    encode::add_immediate(SCRATCH, number(rn), 0).expect("zero fits")
                };
                out.put(copy);
                out.put(
                    encode::and_immediate(SCRATCH, SCRATCH, STACK_ALIGNMENT - 1)
                        .expect("a power of two less one is a logical immediate"),
                );
                out.tail(
                    encode::compare_branch(true, SCRATCH, 0).expect("fits"),
                    |t| t.call = Some(InsideCall::Misaligned),
                );
                vec![copy, encode::ubfx(SCRATCH, SCRATCH, 0, TAG_LOW)]
            } else {
                vec![encode::ubfx(SCRATCH, number(rn), 0, TAG_LOW)]
            };
            // A pair into the zero register twice loads its first element alone: the whole pair is in one page
            // once aligned.
            let load = if pair && rt == rt2 && rt == Reg::Zero {
                encode::load_store(sized(bytes.into()).0, ZERO, SCRATCH, 0, 1).expect("fits")
            } else if pair {
                let name = if bytes == X_BYTES {
                    form::LDP_64
                } else {
                    form::LDP_32
                };
                let first = if rt == rt2 { ZERO } else { number(rt) };
                encode::load_pair(name, first, number(rt2), SCRATCH)
            } else {
                encode::load_store(sized(total).0, number(rt), SCRATCH, 0, 1).expect("fits")
            };
            if in_process {
                if rn != Reg::Sp && total > 1 {
                    out.put(
                        encode::and_immediate(out.way.check(), number(rn), u64::from(total) - 1)
                            .expect("a power of two less one"),
                    );
                    out.tail(
                        encode::compare_branch(true, out.way.check(), 0).expect("fits"),
                        |t| t.call = Some(InsideCall::Misaligned),
                    );
                }
                out.put_all(&untag);
                window_check(out, SCRATCH);
                out.put(window_address(out.way, out.way.check(), SCRATCH));
                let load = encode::replace(load, field::RN, out.way.check().into())
                    .expect("a register fits");
                out.commit(load, next);
            } else {
                access(out, &m, false, Some(total), &untag, load);
            }
            let host = if in_process { out.way.check() } else { SCRATCH };
            let remember = |address| Fixup::Remember {
                bytes,
                pair,
                address,
            };
            out.code.fixup(remember(Held::Register(SCRATCH)));
            out.put(store_page(SCRATCH, address_at));
            out.code.fixed();
            out.code.fixup(remember(held_page(address_at)));
            let whole = if pair && bytes == X_BYTES {
                u32::from(bytes)
            } else {
                total
            };
            let (load_name, ..) = sized(whole);
            out.put(encode::load_store(load_name, SCRATCH, host, 0, 1).expect("fits"));
            out.put(store_page(SCRATCH, low_at));
            if pair && bytes == X_BYTES {
                if !in_process {
                    out.put(load_page(SCRATCH, address_at));
                }
                out.put(
                    encode::load_store(form::LDR, SCRATCH, host, bytes.into(), bytes.into())
                        .expect("fits"),
                );
                out.put(store_page(SCRATCH, high_at));
            } else {
                out.put(store_page(ZERO, high_at));
            }
            out.put(encode::movz(SCRATCH, total as u16, 0));
            out.put(store_page(SCRATCH, bytes_at));
            out.code.fixed();
        }
        I::StoreExclusive {
            bytes,
            pair,
            rs,
            rt,
            rt2,
            rn,
        } => {
            let total = u32::from(bytes) * if pair { 2 } else { 1 };
            let status = number(rs);
            let (uses, defs) = touched(i);
            let mut avoid = uses.union(defs);
            if rn != Reg::Sp && total > 1 {
                out.put(
                    encode::and_immediate(SCRATCH, number(rn), u64::from(total) - 1)
                        .expect("a power of two less one"),
                );
                out.tail(
                    encode::compare_branch(true, SCRATCH, 0).expect("fits"),
                    |t| t.call = Some(InsideCall::Misaligned),
                );
            }
            // The base as the guest's address, compared with the remembered one, and as the host's, accessed.
            let (base, host) = match (in_process, rn) {
                (false, _) => (number(rn), number(rn)),
                // Displaced, the stack pointer is the guest's address, and its host address is made as any other's,
                // with the check SA0 would make of an access through it.
                (true, Reg::Sp) if displaced(out.way) => {
                    stack_alignment(out);
                    out.put(guest_stack(out.way, SCRATCH));
                    window_check(out, SCRATCH);
                    out.put(window_address(out.way, out.way.check(), SCRATCH));
                    (number(rn), out.way.check())
                }
                (true, Reg::Sp) => {
                    out.put(guest_stack(out.way, out.way.check()));
                    (out.way.check(), number(rn))
                }
                (true, _) => {
                    window_check(out, number(rn));
                    out.put(window_address(out.way, out.way.check(), number(rn)));
                    (number(rn), out.way.check())
                }
            };
            // Remembered for this size and address?
            out.put(load_page(SCRATCH, bytes_at));
            out.put(encode::eor_immediate(SCRATCH, SCRATCH, total.into()).expect("a power of two"));
            let wrong_size = out.branch(encode::compare_branch(true, SCRATCH, 0).expect("fits"));
            out.put(load_page(SCRATCH, address_at));
            out.put(
                encode::add_extended(true, SCRATCH, base, SCRATCH, false, u64::BITS, 0)
                    .expect("registers fit"),
            );
            out.put(
                encode::and_immediate(SCRATCH, SCRATCH, u64::MAX >> u8::BITS)
                    .expect("an address mask"),
            );
            let wrong_address = out.branch(encode::compare_branch(true, SCRATCH, 0).expect("fits"));
            let mismatch = out.code.snapshot();
            let first_borrowed = BORROWED;
            // The new value, in one register or an even pair; the expected one in t or an even pair.
            let mut borrowed = Vec::new();
            let mut borrow = |out: &mut Out, r: Register| {
                let slot = saved_slot(first_borrowed + borrowed.len());
                out.put(store_page(r, slot));
                out.code.relocate(r, held_page(slot));
                borrowed.push((r, slot));
            };
            let read = if pair && bytes == X_BYTES {
                let expected = free_pair(out.way, avoid);
                // A pair that holds expected + 1 starts at expected: avoiding that is avoiding both.
                avoid = avoid.union(only(expected));
                let new = free_pair(out.way, avoid);
                for r in [expected, expected + 1, new, new + 1] {
                    borrow(out, r);
                }
                out.put(load_page(expected, low_at));
                out.put(load_page(expected + 1, high_at));
                out.put(encode::move_register(new, number(rt)));
                out.put(encode::move_register(new + 1, number(rt2)));
                out.commit(
                    encode::compare_swap_of(form::CASP, expected, new, host),
                    next,
                );
                [
                    Some(Held::Register(expected)),
                    Some(Held::Register(expected + 1)),
                ]
            } else {
                let (.., cas) = sized(total);
                let new = if pair {
                    let s = free(out.way, avoid);
                    borrow(out, s);
                    out.put(encode::ubfx(s, number(rt), 0, u32::BITS));
                    out.put(encode::bfi(s, number(rt2), u32::BITS, u32::BITS));
                    s
                } else {
                    number(rt)
                };
                out.put(load_page(SCRATCH, low_at));
                out.commit(encode::compare_swap_of(cas, SCRATCH, new, host), next);
                [Some(Held::Register(SCRATCH)), None]
            };
            out.code.fixup(Fixup::Forget { status, read });
            out.put(store_page(ZERO, bytes_at));
            // The status: 0 if the swap read the remembered value.
            out.put(load_page(status, low_at));
            out.put(encode::logical_register(
                form::EOR_SHIFTED,
                status,
                status,
                match read[0] {
                    Some(Held::Register(r)) => r,
                    _ => SCRATCH,
                },
            ));
            let mut differ =
                vec![out.branch(encode::compare_branch(true, status, 0).expect("fits"))];
            if let [Some(_), Some(Held::Register(high))] = read {
                out.put(load_page(status, high_at));
                out.put(encode::logical_register(
                    form::EOR_SHIFTED,
                    status,
                    status,
                    high,
                ));
                differ.push(out.branch(encode::compare_branch(true, status, 0).expect("fits")));
            }
            let same = out.branch(encode::branch(false, 0).expect("fits"));
            for d in differ {
                out.land(d);
            }
            out.put(encode::movz(status, 1, 0));
            out.land(same);
            out.code.fixed();
            for &(r, slot) in borrowed.iter().rev() {
                out.put(load_page(r, slot));
                out.code.home(r);
            }
            let done = out.branch(encode::branch(false, 0).expect("fits"));
            // Not remembered: a write access that changes nothing, then status 1.
            out.code.restore(mismatch);
            out.land(wrong_size);
            out.land(wrong_address);
            let (_, add, _) = sized(total.min(X_BYTES.into()));
            out.commit(encode::load_add(add, ZERO, ZERO, host), next);
            out.code.fixup(Fixup::Forget {
                status,
                read: [None, None],
            });
            out.put(store_page(ZERO, bytes_at));
            out.put(encode::movz(status, 1, 0));
            out.code.fixed();
            out.land(done);
        }
        _ => unreachable!("only exclusive forms are routed as exclusive"),
    }
}
