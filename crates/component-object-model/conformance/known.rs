//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The known values a suite passes and an implementation for tests answers, no two of one type and one call alike.
//!
//! A type of many values gives each draw its own. One of few (a Boolean, an enumeration) cannot, so a call is made in rounds
//! (`in_rounds`), and any two draws of the type differ in one of them: a glue passing one for the other is seen.

use std::cell::Cell;
use std::collections::BTreeMap;
use std::ffi::CString;

thread_local! {
    /// The round of this thread's draws, and how many rounds the draws since `in_rounds` began need.
    static ROUND: Cell<u32> = const { Cell::new(0) };
    static ROUNDS: Cell<u32> = const { Cell::new(1) };
}

/// The first number drawn: a count of it counts more than one, and it is never a Boolean's.
pub(crate) const FIRST_NUMBER: usize = 2;

/// The most numbers a type takes, each type the first it can hold, and how many each gives before one comes again.
const MOST: &[usize] = &[i32::MAX as usize, i16::MAX as usize, i8::MAX as usize];

/// How many values a Boolean has.
const TRUTHS: usize = 2;

/// Makes `call` once in each round the values drawn on this thread during it need, the first round first.
pub fn in_rounds(mut call: impl FnMut()) {
    ROUNDS.set(1);
    let mut round = 0;
    while round < ROUNDS.get() {
        ROUND.set(round);
        call();
        round += 1;
    }
    ROUND.set(0);
}

/// Returns the round of this thread's draws, from 0.
pub fn round() -> u32 {
    ROUND.get()
}

/// Has the call under way made in at least `rounds` rounds.
fn need(rounds: u32) {
    ROUNDS.set(ROUNDS.get().max(rounds));
}

/// Returns the code of the draw `at` of one of `count` values, and how many rounds tell it from every one before it.
///
/// The value of a round is that digit of the code, in base `count`. Of two values, no code is the same digit in every round: each
/// draw is both.
fn coded(at: usize, count: usize) -> (usize, u32) {
    let (code, last) = if count == TRUTHS {
        (at + 1, at + 2)
    } else {
        (at, at)
    };
    // (As many as `last` has digits in that base.)
    (code, last.checked_ilog(count).unwrap_or_default() + 1)
}

/// A source of the known values of one call, or of one method's answer, drawn one after another.
#[derive(Debug, Default)]
pub struct KnownValues {
    /// How many numbers were drawn, and how many of the choices of each count of values.
    numbers: usize,
    choices: BTreeMap<usize, usize>,
    /// Whether each value is nothing: zero, false and an empty text.
    nothing: bool,
}

impl KnownValues {
    /// Returns a source that has drawn nothing yet.
    pub fn new() -> KnownValues {
        KnownValues::default()
    }

    /// Returns a new source, or, where `nothing`, one of zeros, false and empty texts alone.
    pub fn answering(nothing: bool) -> KnownValues {
        KnownValues {
            nothing,
            ..KnownValues::default()
        }
    }

    /// Returns whether the source's values are known ones, not nothing.
    pub fn is_known(&self) -> bool {
        !self.nothing
    }

    /// Returns the next number of a type that holds no more than `most`.
    ///
    /// It counts on from `FIRST_NUMBER`. Where a small type's come round again, two that are one in the first round differ in the second.
    fn number(&mut self, most: usize) -> usize {
        let (at, span) = (self.numbers, most - 1);
        self.numbers += 1;
        if at < span {
            return FIRST_NUMBER + at;
        }
        need(2);
        let turned = if round() == 0 { at / span } else { 0 };
        FIRST_NUMBER + (at + turned) % span
    }

    /// Returns the next number, as an integer type.
    pub fn draw<T: TryFrom<usize> + Default>(&mut self) -> T {
        if self.nothing {
            return T::default();
        }
        let most = MOST
            .iter()
            .copied()
            .find(|most| T::try_from(*most).is_ok())
            .unwrap_or(FIRST_NUMBER);
        T::try_from(self.number(most)).unwrap_or_default()
    }

    /// Returns the next number and a half, as a floating-point type, so that a fraction dropped is seen.
    pub fn draw_half<T: From<f32>>(&mut self) -> T {
        if self.nothing {
            return T::from(f32::default());
        }
        let whole = i16::try_from(self.number(MOST[1])).unwrap_or_default();
        T::from(f32::from(whole) + 0.5)
    }

    /// Returns which of `count` values is drawn next.
    fn choose(&mut self, count: usize) -> usize {
        let drawn = self.choices.entry(count).or_default();
        let (code, rounds) = coded(*drawn, count);
        *drawn += 1;
        need(rounds);
        code / count.pow(round()) % count
    }

    /// Returns the next Boolean: true in one round and false in another.
    pub fn truth(&mut self) -> bool {
        self.is_known() && self.choose(TRUTHS) == 1
    }

    /// Returns the next of `values`, of which there are three or more.
    pub fn one_of<T: Copy>(&mut self, values: &[T]) -> T {
        values[self.choose(values.len())]
    }

    /// Returns the first of `values` where the next Boolean is true, else the second.
    pub fn either<T>(&mut self, [first, second]: [T; TRUTHS]) -> T {
        if self.truth() { first } else { second }
    }

    /// Returns the next text.
    pub fn text(&mut self) -> CString {
        let text = if self.nothing {
            String::new()
        } else {
            format!("known{}", self.draw::<usize>())
        };
        CString::new(text).unwrap_or_default()
    }

    /// Returns the next bytes to read numbers from: a number of its own in each place that is `read`, and zero in each other.
    pub fn laid<const LENGTH: usize>(&mut self, read: [bool; LENGTH]) -> Laid<LENGTH> {
        Laid {
            bytes: read.map(|read| if read { self.draw() } else { u8::MIN }),
            next: usize::MIN,
        }
    }

    /// Returns the value of this round among `values`, one for each round of the call.
    pub fn in_turn<T, const ROUNDS: usize>(&mut self, values: [T; ROUNDS]) -> T {
        need(u32::try_from(ROUNDS).unwrap_or_default());
        let at = usize::try_from(round()).unwrap_or_default().min(ROUNDS - 1);
        values
            .into_iter()
            .nth(at)
            .unwrap_or_else(|| unreachable!("a round past the last has the last value"))
    }

    /// Returns `value` in every round but the first, so that a list holds none before it in one round and beside it in another.
    pub fn later<T>(&mut self, value: Option<T>) -> Option<T> {
        need(2);
        value.filter(|_| round() > 0)
    }
}

/// The bytes of a C union, whose numbers are read one after another.
#[derive(Clone, Debug)]
pub struct Laid<const LENGTH: usize> {
    bytes: [u8; LENGTH],
    next: usize,
}

impl<const LENGTH: usize> Laid<LENGTH> {
    /// Returns the number at the next place aligned for its type, as C lays the fields of a structure out.
    pub fn number<N: Number>(&mut self) -> N {
        let at = self.next.next_multiple_of(size_of::<N>());
        self.next = at + size_of::<N>();
        N::of(&self.bytes[at..self.next])
    }
}

/// A type of number, as its bytes hold one.
pub trait Number {
    /// Returns the number whose bytes, the lowest first, are `bytes`.
    fn of(bytes: &[u8]) -> Self;
}

macro_rules! numbers {
    ($($number:ty)*) => {$(
        impl Number for $number {
            fn of(bytes: &[u8]) -> $number {
                <$number>::from_le_bytes(bytes.try_into().unwrap_or_default())
            }
        }
    )*};
}
numbers!(u8 u16 u32 u64 usize i8 i16 i32 i64 isize f32 f64);

#[cfg(test)]
#[path = "known_tests.rs"]
mod known_tests;
