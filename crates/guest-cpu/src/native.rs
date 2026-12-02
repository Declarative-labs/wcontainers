//! What the native output needs of a guest that can also be the host: how each decoded instruction is
//! carried over to host code of the same architecture. It never says what an instruction computes; the
//! hardware computes it, and the meanings stay the definition the routes are proven against.

use std::collections::{BTreeMap, BTreeSet};
use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::position::{
    AddressPlace, BranchTable, DirectExit, Fixup, Held, InsideCall, NativeReason, Relocated,
    Resume, Side, Span, Stopping,
};
use crate::{Flow, FlowKind, Guest};

/// How one decoded instruction is carried over (docs/native.md section 3.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Route {
    /// The bytes as they are.
    Copy,
    /// A load or store whose access may cross a page: the page test and probes, then the bytes as they are.
    Split,
    /// A copy whose register fields collide where the architecture leaves the result open (a load or store
    /// writing back to its own transfer register, a load pair into one register): the colliding transfer
    /// register is replaced by the scratch register, and a pair into one register loads its first element alone,
    /// either way the meaning's result.
    Collision,
    /// Nothing: the meaning only goes on to the next instruction.
    Nothing,
    /// A copy with an alignment test in front.
    Aligned,
    /// A pc-relative instruction rebuilt on the guest address.
    Rebase,
    /// A branch, call or return.
    Transfer,
    /// A call into the inside, which answers as the meaning does.
    Kernel,
    /// A register read answered with the presented value.
    Constant,
    /// A read or write of the float status or mode, between two calls into the inside.
    FloatStatus,
    /// A trap with the meaning's kind.
    Trap,
    /// The exclusive monitor kept as the meaning keeps it.
    Exclusive,
    /// An operand or base instruction of the segment that holds the thread area, rebuilt on the guest's base.
    Area,
}

/// What the native output does with a hook or a control a meaning uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NativeClass {
    /// The hardware holds it as presented.
    Hardware,
    /// The WebAssembly output's own bookkeeping, with nothing to keep natively.
    Bookkeeping,
    /// Kept by the native output or answered by the inside: a form touching it takes this route.
    Routed(Route),
}

/// A guest whose instructions the native output carries over to the same architecture.
pub trait Native: Guest {
    /// How translated code reaches guest memory, the thread area and the inside; part of the cache key.
    type Way: Copy + Eq + core::hash::Hash;
    /// What the code is made for besides the way: what the probe found of the host and the features the process
    /// was told of; part of the cache key.
    type Target;
    /// The route of one decoded instruction.
    fn route(way: &Self::Way, i: &Self::Instruction, target: &Self::Target) -> Route;
    /// The class of a hook, given the constant its meaning passes as the first argument where it passes one
    /// (the float hook's operation).
    fn hook_class(hook: Self::Hook, first: Option<i64>) -> NativeClass;
    /// The class of a control, read or written.
    fn control_class(control: Self::Control, write: bool) -> NativeClass;
    /// What a test made once before a loop settles for every turn of it; the default settles nothing.
    type LoopInvariant: Default;
    /// What one test before a straight-line part that loops to its own start (`part`, with its guest addresses)
    /// can settle for every turn, because no instruction of the part changes it.
    fn loop_invariant(part: &[(u64, Self::Instruction)]) -> Self::LoopInvariant;
    /// Writes the test of `invariant` for `way`, ending in a branch taken when it holds and pointed later by
    /// [`Self::link`]; gives that branch's offset, or none when it settles nothing.
    fn test_loop_invariant(
        way: &Self::Way,
        code: &mut HostCode,
        invariant: &Self::LoopInvariant,
    ) -> Option<usize>;
    /// Writes the host code of one decoded instruction, `bytes` at guest `address`, as its route says, given the
    /// instructions of its straight-line part before it (`before`, oldest first, with their guest addresses)
    /// and what a test before its loop settled (`invariant`). Its spans start at the instruction, before its
    /// commit point, with the count already placed.
    #[allow(clippy::too_many_arguments)]
    fn carry(
        way: &Self::Way,
        target: &Self::Target,
        before: &[(u64, Self::Instruction)],
        i: &Self::Instruction,
        bytes: &[u8],
        address: u64,
        invariant: &Self::LoopInvariant,
        code: &mut HostCode,
    );
    /// Writes the count's add of `events` counted events.
    fn count(code: &mut HostCode, events: u32);
    /// Writes a call into the inside.
    fn call(way: &Self::Way, code: &mut HostCode, call: InsideCall);
    /// Writes the exit to the direct guest `target` after the current instruction's commit point.
    fn exit(way: &Self::Way, code: &mut HostCode, target: u64);
    /// Points a direct exit of `code` at host offset `to` of the same code, as a loader links one; false where
    /// its branch cannot reach.
    fn link(code: &mut HostCode, exit: &DirectExit, to: usize) -> bool;
    /// What a stop in one decoded instruction at guest `address` needs to know of it.
    fn stopping(i: &Self::Instruction, address: u64) -> Stopping;
    /// The guest pages between which translated code moves by its address places alone: from any of them, every
    /// address the code names stays in reach and builds in as many words.
    fn movable() -> Range<u64>;
    /// Writes the word of `code` at `place` for the place's address.
    fn write_place(code: &mut [u8], place: &AddressPlace);
    /// Whether `way` runs a guest's single step on stepping pieces ([`HostCode::stepping`]); where it does not,
    /// the hardware's own single step runs it and no stepping piece is made.
    fn steps(_: &Self::Way) -> bool {
        false
    }
    /// Writes the replay check before the instruction at a stop point (docs/native.md 5.7): a call of kind
    /// [`InsideCall::Stop`] where the thread's stop word equals its count, the guest's flags kept. False, with
    /// nothing written, for a guest that has none yet.
    fn stop_check(_: &Self::Way, _: &mut HostCode) -> bool {
        false
    }
    /// The way each straight-line part of one piece is written for, given each part's instructions and the piece's
    /// loops as ranges of parts; the default is `way` for every part.
    fn part_ways(
        way: &Self::Way,
        parts: &[&[Self::Instruction]],
        _loops: &[Range<usize>],
    ) -> Vec<Self::Way> {
        vec![*way; parts.len()]
    }
    /// Writes what a part of `way` does first when it is entered from outside the piece; the default writes nothing.
    fn enter(_: &Self::Way, _: &mut HostCode) {}
    /// Notes, writing nothing, where a part of `way` holds guest values once [`Self::enter`] has run.
    fn entered(_: &Self::Way, _: &mut HostCode) {}
    /// Writes [`Self::enter`] and then a branch to host offset `to`, for a part of `way` entered from a part of
    /// another way through its exit; false, with nothing written, where entering it needs no code.
    fn enter_at(_: &Self::Way, _: &mut HostCode, _to: usize) -> bool {
        false
    }
    /// Writes the look at the interrupt flag that starts every part a branch inside the piece goes back to, so that
    /// each turn of a loop looks once: where the flag is set, the code leaves the piece for the part's own guest
    /// address through an exit that only leaves ([`HostCode::only_leaves`]); the default writes nothing, for a way
    /// whose code needs no look of its own.
    fn look(_: &Self::Way, _: &mut HostCode) {}
}

/// THE CAP on a piece's code, 192 KiB: a piece whose code grows past it is noted too long ([`HostCode::reaches`])
/// and made again shorter. The translator writes no more of a piece's main line or of its code out of line once it
/// is too long, so these end within one instruction or one placement past the cap; its loop copies are no longer
/// than its main line, and the entries of its exits into parts of another way (six words, for a part of at least
/// three) no longer than twice it. So no piece's code is ever longer than five times the cap, which
/// [`HostCode::push`] enforces: 960 KiB, within the 1 MiB that ARM64's `cbz`, `cbnz` and `b.cond` span (2^20 bytes
/// back, 2^20 - 4 on), so these and `b` (2^27) reach from any word of a piece to any other.
pub const PIECE_BYTES_MOST: usize = 3 << 16;

/// Host code with its position map, written one guest instruction after another.
#[derive(Debug, Default)]
pub struct HostCode {
    pub bytes: Vec<u8>,
    /// In order of their starts, the first at 0.
    pub spans: Vec<Span>,
    now: Option<Span>,
    /// Whether the current instruction is a counted event whose add is still ahead of its commit point.
    owed: bool,
    /// Code placed out of line, written after the piece.
    deferred: Deferred,
    /// Sites of each slow path, by [`NativeReason`] in the order of `NativeReason::ALL`, for the loader to count
    /// and warn.
    pub sites: [u64; NativeReason::ALL.len()],
    /// The exits to direct targets, in the order they were written.
    pub exits: Vec<DirectExit>,
    /// The words that build guest addresses, in the order they were written.
    pub places: Vec<AddressPlace>,
    /// The branch tables of jumps whose targets are known, in the order they were written.
    pub tables: Vec<BranchTable>,
    /// Exits written while the count was ahead, by start: the bytes of their first words, which settle the
    /// count, or none for a branch only the code's own linking may point elsewhere.
    settling: BTreeMap<u32, Option<u32>>,
    /// Of those exits, the ones whose settling ends in code that only leaving the piece runs: the bytes before it.
    within: BTreeMap<u32, u32>,
    /// Branches only linking within the code may point elsewhere, by start.
    local: BTreeSet<u32>,
    /// Exits that only leave the piece, by start: linking within the code leaves them as they are.
    leaving_only: BTreeSet<u32>,
    /// Guest values held elsewhere throughout the piece once it is entered, unless released.
    kept: Vec<Relocated>,
    /// Kept values the current instruction has released.
    released: Vec<u8>,
    /// The current instruction's first host byte.
    begun: u32,
    /// Whether this is a stepping piece: one instruction whose every way on goes into the inside with
    /// [`InsideCall::Step`], none linked.
    pub stepping: bool,
    /// Whether a branch inside the piece could not reach its place or its code grew past [`PIECE_BYTES_MOST`]: the
    /// piece is too long, and is made again shorter.
    too_far: bool,
    /// Where an execution of a guest instruction begins, by host offset, in the order they were written: each
    /// instruction's first word, in the main line and in a loop's copy, but at its look where its code starts with
    /// one (the words before only enter its part).
    pub begins: Vec<u32>,
}

/// A state of [`HostCode`] to come back to: the current instruction's span, whether its event is owed, and the
/// guest values the piece keeps elsewhere there.
#[derive(Clone, Debug)]
pub struct Snapshot(pub Span, bool, Vec<Relocated>);

/// Code placed out of line, in the order it was deferred.
#[derive(Default)]
struct Deferred(Vec<Placement>);

impl std::fmt::Debug for Deferred {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} to place", self.0.len())
    }
}

/// Code to place out of line once the piece is written.
type Placement = Box<dyn FnOnce(&mut HostCode)>;

impl HostCode {
    pub fn new() -> Self {
        Self::default()
    }

    /// Notes that a branch inside the piece could not reach its place.
    pub fn too_far(&mut self) {
        self.too_far = true;
    }

    /// Whether every branch inside the piece reached its place and its code is at most [`PIECE_BYTES_MOST`]
    /// bytes. Once false, the translator writes no more of the piece.
    pub fn reaches(&self) -> bool {
        !self.too_far
    }

    /// Starts the guest instruction at `address`, `counted` when it is one of the count's events, with what a
    /// stop in it needs to know of it. The count's lead carries over from what came before: an add placed
    /// earlier in the run may be this one's.
    pub fn start(&mut self, address: u64, counted: bool, stopping: Stopping) {
        let lead = self.now.as_ref().map_or(0, |s| s.lead);
        self.released.clear();
        self.now = Some(Span {
            start: 0,
            guest: address,
            side: Side::Before,
            lead,
            resume: Resume::At(address),
            relocated: self.kept.clone(),
            fixups: Vec::new(),
            stopping,
        });
        self.owed = counted;
        self.begun = u32::try_from(self.bytes.len()).expect("host code fits in u32 offsets");
        self.begins.push(self.begun);
    }

    /// The current guest instruction begins at the next word instead: its code starts there with a look.
    pub fn begin_here(&mut self) {
        let here = u32::try_from(self.bytes.len()).expect("host code fits in u32 offsets");
        *self.begins.last_mut().expect("an instruction was started") = here;
    }

    fn state(&mut self) -> &mut Span {
        self.now.as_mut().expect("an instruction was started")
    }

    /// The current state, to come back to for code placed out of line.
    pub fn snapshot(&self) -> Snapshot {
        Snapshot(
            self.now.clone().expect("an instruction was started"),
            self.owed,
            self.kept.clone(),
        )
    }

    /// Goes back to a state taken with [`Self::snapshot`].
    pub fn restore(&mut self, Snapshot(span, owed, kept): Snapshot) {
        self.released.clear();
        self.now = Some(span);
        self.owed = owed;
        self.kept = kept;
    }

    /// Counts one site of a slow path.
    pub fn slow(&mut self, reason: NativeReason) {
        self.sites[reason.index()] += 1;
    }

    /// The sites of one slow path.
    pub fn sites_of(&self, reason: NativeReason) -> u64 {
        self.sites[reason.index()]
    }

    /// The offset the next byte is written at.
    pub fn offset(&self) -> usize {
        self.bytes.len()
    }

    /// Writes host bytes under the current state.
    pub fn push(&mut self, bytes: &[u8]) {
        let start = u32::try_from(self.bytes.len()).expect("host code fits in u32 offsets");
        let mut now = self.now.clone().expect("an instruction was started");
        now.start = start;
        let same = self.spans.last().is_some_and(|last| {
            Span {
                start,
                ..last.clone()
            } == now
        });
        if !same {
            if self.spans.last().is_some_and(|last| last.start == start) {
                self.spans.pop();
            }
            self.spans.push(now);
        }
        self.bytes.extend_from_slice(bytes);
        if self.bytes.len() > PIECE_BYTES_MOST {
            self.too_far();
        }
        assert!(
            self.bytes.len() <= 5 * PIECE_BYTES_MOST,
            "the translator writes no more of a piece once it is too long"
        );
    }

    /// Writes the first bytes of an exit to the direct guest `target`, which a loader may link; with `commit`,
    /// they are the current instruction's commit point and the guest goes on there.
    pub fn exit(&mut self, bytes: &[u8], target: u64, commit: Option<Resume>) {
        let start = u32::try_from(self.offset()).expect("host code fits in u32 offsets");
        self.exits.push(DirectExit {
            start,
            target,
            retarget: None,
            condition: None,
        });
        self.push(bytes);
        if let Some(resume) = commit {
            self.after(resume);
        }
    }

    /// Writes the first bytes of an exit to the direct guest `target` that brings the count, ahead here once
    /// any `commit` is made, back to the guest's: a loader links the exit after them, and linking within the code
    /// before them.
    pub fn settling_exit(&mut self, settle: &[u8], target: u64, commit: Option<Resume>) {
        let start = u32::try_from(self.offset()).expect("host code fits in u32 offsets");
        let length = u32::try_from(settle.len()).expect("a word fits u32");
        self.exit(settle, target, commit);
        self.state().lead = 0;
        self.settling.insert(start, Some(length));
    }

    /// Records the branch table about to be written here.
    pub fn branch_table(&mut self, table: BranchTable) {
        let start = u32::try_from(self.offset()).expect("host code fits in u32 offsets");
        self.tables.push(BranchTable { start, ..table });
    }

    /// Records the branch written at `at` as one more exit to the direct guest `target`, taken under `condition`
    /// where it has one, which a loader may point at the target's piece through the offset bits `field`, unless
    /// the count is ahead here.
    pub fn branch_exit(&mut self, at: usize, target: u64, field: u32, condition: Option<u8>) {
        let start = u32::try_from(at).expect("host code fits in u32 offsets");
        self.exits.push(DirectExit {
            start,
            target,
            retarget: Some(field),
            condition,
        });
        if self.lead() > 0 {
            self.settling.insert(start, None);
        }
    }

    /// The exit as a loader may link it, once linking within the code has left it an exit: none when only
    /// linking within the code may.
    pub fn for_loader(&self, exit: DirectExit) -> Option<DirectExit> {
        if self.local.contains(&exit.start) {
            return None;
        }
        match self.settling.get(&exit.start) {
            None => Some(exit),
            Some(None) => None,
            Some(&Some(length)) => Some(DirectExit {
                start: exit.start + length,
                ..exit
            }),
        }
    }

    /// The exit as linking within the code links it where the part it goes to is entered with the guest's count:
    /// past its settling but before code only leaving the piece runs; none when only an exit taken with the count
    /// ahead may be linked.
    pub fn for_within(&self, exit: DirectExit) -> Option<DirectExit> {
        match self.settling.get(&exit.start) {
            None => Some(exit),
            Some(None) => None,
            Some(&Some(length)) => Some(DirectExit {
                start: exit.start + self.within.get(&exit.start).copied().unwrap_or(length),
                ..exit
            }),
        }
    }

    /// Notes that the exit started at `start` runs `length` more bytes, here, before its loader's word, which only
    /// leaving the piece needs.
    pub fn leaving(&mut self, start: usize, length: usize) {
        let start = u32::try_from(start).expect("host code fits in u32 offsets");
        let length = u32::try_from(length).expect("host code fits in u32 offsets");
        let settled = self.settling.get(&start).copied().flatten().unwrap_or(0);
        self.settling.insert(start, Some(settled + length));
        self.within.insert(start, settled);
    }

    /// Notes that only linking within the code may point the branch at `at` elsewhere.
    pub fn local(&mut self, at: usize) {
        self.local
            .insert(u32::try_from(at).expect("host code fits in u32 offsets"));
    }

    /// Notes that the exits written since there were `written` exits only leave the piece.
    pub fn only_leaves(&mut self, written: usize) {
        let starts: Vec<u32> = self.exits[written..].iter().map(|e| e.start).collect();
        self.leaving_only.extend(starts);
    }

    /// Whether `exit` only leaves the piece ([`Self::only_leaves`]).
    pub fn leaves_only(&self, exit: &DirectExit) -> bool {
        self.leaving_only.contains(&exit.start)
    }

    /// From here on, and in every instruction after, a guest register's value is held elsewhere.
    pub fn keep(&mut self, guest: u8, held: Held) {
        self.kept.retain(|r| r.guest != guest);
        self.kept.push(Relocated { guest, held });
        self.relocate(guest, held);
    }

    /// From here on, and in every instruction after, no guest value is kept elsewhere until kept again.
    pub fn unkeep(&mut self) {
        let kept = std::mem::take(&mut self.kept);
        self.state().relocated.retain(|r| !kept.contains(r));
    }

    /// For the rest of the current instruction, a kept guest register's value is in its own place again.
    pub fn release(&mut self, guest: u8) {
        self.released.push(guest);
        self.state().relocated.retain(|r| r.guest != guest);
    }

    /// How far the count is ahead of the guest's here.
    pub fn lead(&self) -> u32 {
        self.now.as_ref().map_or(0, |s| s.lead)
    }

    /// How far the count will be ahead of the guest's once the current instruction is committed.
    pub fn lead_after_commit(&self) -> u32 {
        self.lead() - u32::from(self.owed)
    }

    /// Notes that the code written next runs before the current instruction begins, so that none of its events is
    /// owed there (an exit taken before it leaves the count where the part was entered).
    pub fn before_instruction(&mut self) {
        self.owed = false;
    }

    /// Enters a straight-line part whose events an add before it already counted, `lead` of them still to come.
    pub fn enter_ahead(&mut self, lead: u32) {
        self.state().lead = lead;
    }

    /// Notes that the next word written is `place`'s, its start being where it is written.
    pub fn place(&mut self, place: AddressPlace) {
        let start = u32::try_from(self.offset()).expect("host code fits in u32 offsets");
        self.places.push(AddressPlace { start, ..place });
    }

    /// The code once written, as a loader takes it.
    pub fn translation(self) -> Translation {
        Translation {
            bytes: self.bytes,
            spans: self.spans,
            exits: self.exits,
            places: self.places,
            sites: self.sites,
            tables: self.tables,
        }
    }

    /// Writes bytes over earlier ones (a branch whose target is now known).
    pub fn patch(&mut self, at: usize, bytes: &[u8]) {
        self.bytes[at..at + bytes.len()].copy_from_slice(bytes);
    }

    /// Writes the count's add for `events` events at or after the current instruction in the same
    /// straight-line run: from here the count register is that far ahead, one less at each event's commit point.
    pub fn count(&mut self, bytes: &[u8], events: u32) {
        self.push(bytes);
        self.state().lead += events;
    }

    /// Writes the commit point; after it the guest goes on at `resume`.
    pub fn commit(&mut self, bytes: &[u8], resume: Resume) {
        self.push(bytes);
        self.after(resume);
    }

    /// From here on the instruction is done (or a stop finishes it) and the guest goes on at `resume`.
    pub fn after(&mut self, resume: Resume) {
        let owed = std::mem::take(&mut self.owed);
        let now = self.state();
        now.side = Side::After;
        now.resume = resume;
        now.lead -= u32::from(owed);
    }

    /// From here on a guest register's value is held elsewhere.
    pub fn relocate(&mut self, guest: u8, held: Held) {
        let now = self.state();
        now.relocated.retain(|r| r.guest != guest);
        now.relocated.push(Relocated { guest, held });
    }

    /// Throughout the current instruction, from its first byte (an add written before it included), a guest
    /// register's value is held elsewhere.
    pub fn relocate_throughout(&mut self, guest: u8, held: Held) {
        let begun = self.begun;
        for span in self.spans.iter_mut().rev().take_while(|s| s.start >= begun) {
            span.relocated.retain(|r| r.guest != guest);
            span.relocated.push(Relocated { guest, held });
        }
        self.relocate(guest, held);
    }

    /// From here on a guest register's value is in its own place again, or where the piece keeps it.
    pub fn home(&mut self, guest: u8) {
        let kept = (!self.released.contains(&guest))
            .then(|| self.kept.iter().find(|r| r.guest == guest).copied())
            .flatten();
        let now = self.state();
        now.relocated.retain(|r| r.guest != guest);
        now.relocated.extend(kept);
    }

    /// From here on a stop also makes this fix-up.
    pub fn fixup(&mut self, fixup: Fixup) {
        self.state().fixups.push(fixup);
    }

    /// From here on a stop makes no fix-up.
    pub fn fixed(&mut self) {
        self.state().fixups.clear();
    }

    /// Places code out of line once the piece is written: a test's other way, entered by a branch it patches.
    pub fn defer(&mut self, place: impl FnOnce(&mut HostCode) + 'static) {
        self.deferred.0.push(Box::new(place));
    }

    /// Writes the code placed out of line, after the piece's last exit; none once the piece is too long
    /// ([`Self::reaches`]), so its code ends within one placement past [`PIECE_BYTES_MOST`].
    pub fn finish(&mut self) {
        while !self.deferred.0.is_empty() {
            for place in std::mem::take(&mut self.deferred.0) {
                if self.reaches() {
                    place(self);
                }
            }
        }
    }

    /// The span holding the host byte at `offset`.
    pub fn span(&self, offset: u32) -> Option<&Span> {
        crate::position::span_at(&self.spans, self.bytes.len(), offset)
    }
}

/// The most bytes a patch changes: one word, which a store or the `int3` protocol writes whole.
pub const PATCH_BYTES: usize = size_of::<u64>();

/// A change to code other threads may be running, written by the way's protocol (x86 by the `int3` protocol,
/// ARM64 in one store).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Patch {
    /// Offset of the changed instruction's first byte in the code.
    pub at: u32,
    /// The instruction's bytes after the change, the first `length` of them.
    pub bytes: [u8; PATCH_BYTES],
    pub length: u8,
}

impl Patch {
    /// The bytes the patch writes.
    pub fn written(&self) -> &[u8] {
        &self.bytes[..usize::from(self.length)]
    }
}

/// Translated code as a loader takes and keeps it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Translation {
    pub bytes: Vec<u8>,
    pub spans: Vec<Span>,
    pub exits: Vec<DirectExit>,
    pub places: Vec<AddressPlace>,
    pub sites: [u64; NativeReason::ALL.len()],
    pub tables: Vec<BranchTable>,
}

impl Translation {
    /// Moves the code `by` bytes of guest address, a whole number of pages from one page of `G::movable()` to
    /// another: what translating it there gives.
    pub fn moved<G: Native>(&mut self, by: u64) {
        for place in &mut self.places {
            place.address = place.address.wrapping_add(by);
            G::write_place(&mut self.bytes, place);
        }
        let moved = |address: &mut u64| *address = address.wrapping_add(by);
        for span in &mut self.spans {
            moved(&mut span.guest);
            if let Resume::At(address) = &mut span.resume {
                moved(address);
            }
            for fixup in &mut span.fixups {
                if let Fixup::Address { value, .. } | Fixup::X87Pointer(value) = fixup {
                    moved(value);
                }
            }
        }
        for exit in &mut self.exits {
            moved(&mut exit.target);
        }
        for table in &mut self.tables {
            moved(&mut table.base);
        }
    }
}

/// Whether an executed instruction at `address` is one counted event of the progress count (definition E):
/// every instruction that can transfer backward, a direct branch whose target is at or below its own
/// address, taken or not, every call, every return, every jump through a register.
pub fn counted<R>(address: u64, flow: &Flow<R>) -> bool {
    match flow.kind {
        FlowKind::Call | FlowKind::CallThrough(_) | FlowKind::Return | FlowKind::JumpThrough(_) => {
            true
        }
        FlowKind::Plain => flow
            .target
            .is_some_and(|offset| address.wrapping_add_signed(offset) <= address),
    }
}

/// Where a straight-line run's count is added (docs/native.md section 4): one add of every counted event
/// of the run, before the run's instruction at the index given, or `None` when the run has no event. `events`
/// says, in order, whether each instruction of the run is one. The start of the run, measured cheapest.
pub fn count_placement(events: &[bool]) -> Option<(usize, u32)> {
    let total = events.iter().filter(|&&e| e).count();
    let total = u32::try_from(total).expect("a run's events fit in u32");
    (total > 0).then_some((0, total))
}

#[cfg(test)]
mod tests {
    use super::{count_placement, counted};
    use crate::{Flow, FlowKind, Through};

    fn direct(target: i64) -> Flow<u8> {
        Flow {
            falls_through: true,
            target: Some(target),
            kind: FlowKind::Plain,
        }
    }

    #[test]
    fn counts_what_can_go_backward() {
        let at = 0x40_1000;
        let step = 4;
        assert!(counted(at, &direct(-step)));
        assert!(counted(at, &direct(0)));
        assert!(!counted(at, &direct(step)));
        let plain = Flow::<u8> {
            falls_through: true,
            target: None,
            kind: FlowKind::Plain,
        };
        assert!(!counted(at, &plain));
        for kind in [
            FlowKind::Call,
            FlowKind::CallThrough(Through::Register(0)),
            FlowKind::Return,
            FlowKind::JumpThrough(Through::Memory),
        ] {
            let flow = Flow {
                falls_through: false,
                target: Some(step),
                kind,
            };
            assert!(counted(at, &flow));
        }
    }

    #[test]
    fn one_add_at_the_start_of_the_run() {
        assert_eq!(count_placement(&[false, false]), None);
        assert_eq!(count_placement(&[false, true]), Some((0, 1)));
        assert_eq!(count_placement(&[true, false, true]), Some((0, 2)));
    }
}
