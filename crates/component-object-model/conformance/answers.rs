//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! What the drives of every suite note of each call: its answer, the caller's bytes it wrote and what the implementation received.

use std::cell::{Cell, RefCell};
use std::fmt::{Display, LowerHex};
use std::sync::{Mutex, PoisonError};

use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

use super::documented::NAMES_BETWEEN;
use super::known::{in_rounds, round};
use super::whole::WROTE;
use super::{Driven, Met, Placement, every_not_called_line, place_of, placement, received_line};

/// The caller's bytes: a buffer of ours, read and written in full.
#[derive(Debug, Default)]
pub struct SuiteBytes(Mutex<Vec<u8>>);

/// How many bytes the suite lends where a method writes bytes of the caller's: no method takes two of them.
const LENT_BYTES: usize = 256;

/// Returns as many bytes as a method that writes the caller's is lent, each zero.
pub fn bytes() -> SuiteBytes {
    SuiteBytes(Mutex::new(vec![u8::MIN; LENT_BYTES]))
}

impl VolatileBytes for SuiteBytes {
    type MemoryWriter = MemoryWriter;

    fn len(&self) -> u64 {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).len() as u64
    }

    fn read_array_at<const LENGTH: usize>(
        &self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
    ) -> [u8; LENGTH] {
        let mut bytes = [u8::MIN; LENGTH];
        self.read_at(memory_writer, offset, &mut bytes);
        bytes
    }

    /// Reads the bytes inside alone, though the owner's requirement rules a read past the end out.
    fn read_at(&self, _memory_writer: &mut MemoryWriter, offset: u64, into: &mut [u8]) {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let from = usize::try_from(offset)
            .ok()
            .and_then(|offset| held.get(offset..))
            .unwrap_or_default();
        let count = into.len().min(from.len());
        into[..count].copy_from_slice(&from[..count]);
    }
}

/// A write or a copy past the end keeps only the bytes that land inside.
impl VolatileBytesMut for SuiteBytes {
    fn write_array_at<const LENGTH: usize>(
        &mut self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
        bytes: [u8; LENGTH],
    ) {
        self.write_at(memory_writer, offset, &bytes);
    }

    fn write_at(&mut self, _memory_writer: &mut MemoryWriter, offset: u64, bytes: &[u8]) {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let to = usize::try_from(offset)
            .ok()
            .and_then(|offset| held.get_mut(offset..))
            .unwrap_or_default();
        let count = bytes.len().min(to.len());
        to[..count].copy_from_slice(&bytes[..count]);
    }

    fn copy_from(
        &mut self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    ) {
        let moved: Vec<u8> = source
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .iter()
            .skip(usize::try_from(source_offset).unwrap_or(usize::MAX))
            .take(length)
            .copied()
            .collect();
        self.write_at(memory_writer, offset, &moved);
    }
}

/// Accepts an answer the interface promises nothing more of than its type.
pub fn answered<T>(_answer: T) -> bool {
    true
}

/// What an answer's summary writes for an object: its identity is no value to compare.
pub const AN_OBJECT: &str = "an object";

/// What an answer's summary writes for no value.
pub const NONE: &str = "None";

/// Returns the summary of a success holding `value`'s summary.
pub fn ok(value: String) -> String {
    format!("Ok({value})")
}

/// Returns the summary of a failure: its code in hexadecimal.
pub fn err(code: impl LowerHex) -> String {
    format!("Err({code:#x})")
}

/// Returns the summary of a value given.
pub fn some(value: String) -> String {
    format!("Some({value})")
}

/// Returns the summary of a list, each element's summary in order.
pub fn list(each: Vec<String>) -> String {
    format!("[{}]", each.join(NAMES_BETWEEN))
}

/// Returns the summary of a tuple, each part's summary in order.
pub fn tuple(parts: Vec<String>) -> String {
    format!("({})", parts.join(NAMES_BETWEEN))
}

/// Returns the summary of a mapping: its pitches (its memory is compared by what the caller reads and writes).
pub fn mapped(row_pitch: impl Display, depth_pitch: impl Display) -> String {
    format!("MappedSubresource {{ row_pitch: {row_pitch}, depth_pitch: {depth_pitch} }}")
}

/// The logs an implementation for tests keeps, which a drive reads.
#[derive(Clone, Copy, Debug)]
pub struct Logs {
    /// How many lines of the arguments it received it logged so far, and those after the first n.
    pub logged: fn() -> usize,
    pub since: fn(usize) -> Vec<String>,
    /// Its calls of a place (`Interface::Method`, or an export).
    pub calls: fn(&str) -> Vec<String>,
    /// Sets how many elements each list asked how many of first holds; none for its own number.
    pub lists: fn(Option<u32>),
}

/// What each call of a drive answered and gave the implementation, in the order called.
///
/// The same drive made on an implementation directly and through both glues must note the same.
#[derive(Debug, Default)]
pub struct Answers {
    /// The lines of the methods the suite compares: each answer, the caller's bytes written, and what the implementation received.
    lines: RefCell<Vec<String>>,
    /// The implementation's logs, none where the drive reads none.
    logs: Option<Logs>,
    /// How many lines of arguments, and how many calls of the call's place, the implementation had logged before the call.
    logged: Cell<usize>,
    calls: Cell<usize>,
    /// The objects the drive holds and met (`Met`).
    met: RefCell<Met>,
    /// The answer of each call, compared or not, under its place and kind.
    every: RefCell<Vec<String>>,
    /// Each call the implementation logged arguments during, and those of them it logged as another method's, with what it logged.
    held: RefCell<Vec<String>>,
    misplaced: RefCell<Vec<(String, String)>>,
}

impl Answers {
    /// Returns what notes the calls of an implementation that keeps `logs`.
    pub(crate) fn reading(logs: Logs) -> Answers {
        Answers {
            logs: Some(logs),
            ..Answers::default()
        }
    }

    /// Marks where the implementation's logs stand before the call labeled `label` (`Interface::Method on Kind`, or an export).
    fn start(&self, label: &str) {
        if let Some(Logs { logged, calls, .. }) = self.logs {
            self.logged.set(logged());
            self.calls.set(calls(place_of(label)).len());
        }
    }

    /// Notes the call labeled `label` as held where the implementation logged its arguments, or as another method's (`placement`).
    fn place(&self, label: &str) {
        let Some(Logs { since, calls, .. }) = self.logs else {
            return;
        };
        let place = place_of(label);
        let found = placement(
            place,
            &since(self.logged.get()),
            self.calls.get(),
            calls(place).len(),
        );
        if found != Placement::NotHeld {
            self.held.borrow_mut().push(label.to_string());
        }
        if let Placement::Misplaced(logged) = found {
            self.misplaced
                .borrow_mut()
                .push((label.to_string(), logged));
        }
    }

    /// Notes the answer of a call among every call's, of its first round: an implementation's own answer, the same in each.
    pub fn every(&self, line: String) {
        if round() == 0 {
            self.every.borrow_mut().push(line);
        }
    }

    /// Notes a compared call's answer.
    pub fn push(&self, line: String) {
        self.lines.borrow_mut().push(line);
    }

    /// Notes the caller's bytes after the method at `place`.
    pub fn bytes(&self, place: &str, bytes: &SuiteBytes) {
        let held = bytes
            .0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        self.push(format!("{place}{WROTE}{held:?}"));
    }

    /// Returns whether the drive reads the implementation's logs, so that each object answered is asked which it is.
    pub fn asks(&self) -> bool {
        self.logs.is_some()
    }

    /// Asks each object held which it is (`ask`), so that a line names it by its place among those of its kind.
    pub(crate) fn meet(&self, ask: impl FnOnce()) {
        let Some(Logs { logged, since, .. }) = self.logs else {
            return;
        };
        let from = logged();
        ask();
        self.met.borrow_mut().meet(&since(from));
    }

    /// Notes what the implementation received during the call labeled `label` (`received_line`), where the drive reads its log.
    fn receive(&self, label: &str) {
        if let Some(Logs { since, .. }) = self.logs {
            let line = received_line(label, &mut self.met.borrow_mut(), &since(self.logged.get()));
            self.push(line);
        }
    }

    /// Returns the lines of the compared calls.
    pub(crate) fn into_lines(self) -> Vec<String> {
        self.lines.into_inner()
    }

    /// Returns the lines of the compared calls, and every call's answer.
    pub(crate) fn into_lines_and_every(self) -> (Vec<String>, Vec<String>) {
        (self.lines.into_inner(), self.every.into_inner())
    }

    /// Returns every call's answer; the label of each call held; and each of those found misplaced, with what was logged.
    pub(crate) fn into_every(self) -> (Vec<String>, Vec<String>, Vec<(String, String)>) {
        (
            self.every.into_inner(),
            self.held.into_inner(),
            self.misplaced.into_inner(),
        )
    }

    /// Returns the compared calls' lines, and each call found misplaced.
    pub(crate) fn into_placed(self) -> (Vec<String>, Vec<(String, String)>) {
        (self.lines.into_inner(), self.misplaced.into_inner())
    }
}

/// Makes the call labeled `label` in each round its values need (`in_rounds`), and notes what each answered.
///
/// What the implementation received is noted too where the suite compares the method's answer (`compared`). A call skipped or panicked is noted too, so that the lines of two drives stand side by side.
pub fn one_call(
    driven: &mut Driven,
    answers: &Answers,
    label: &str,
    compared: bool,
    call: impl Fn(&str) -> bool,
) {
    in_rounds(|| {
        let (noted, panicked) = (answers.every.borrow().len(), driven.panicked);
        answers.start(label);
        driven.attempt(|| call(label));
        if compared {
            answers.receive(label);
        }
        let now = answers.every.borrow().len();
        if round() == 0
            && let Some(line) = every_not_called_line(label, driven.panicked > panicked, noted, now)
        {
            answers.every(line);
        }
        answers.place(label);
    });
}

/// Makes a call of the limit drive, and notes what the implementation received under `label`.
pub fn one_limit(driven: &mut Driven, answers: &Answers, label: &str, call: impl FnOnce()) {
    answers.start(label);
    driven.attempt(|| {
        call();
        true
    });
    answers.receive(label);
}

#[cfg(test)]
#[path = "answers_tests.rs"]
mod answers_tests;

#[cfg(test)]
#[path = "bytes_tests.rs"]
mod bytes_tests;
