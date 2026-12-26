//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The known values a suite passes and an implementation for tests answers, no two of one call alike.
//!
//! A type of many values gives each draw its own. One of few (a Boolean, an enumeration) cannot, so a call is made in rounds
//! (`in_rounds`), and any two draws differ in one of them as C passes them, a number, a Boolean and a value of each enumeration
//! alike: a glue passing one for the other is seen.

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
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

/// A draw of one of few values: the number C passes for each of them, and the code that says which it is in each round.
///
/// The value of a round is that digit of the code, in base of their count; past the code's last digit it is the first value.
#[derive(Clone, Debug)]
struct Choice {
    numbers: Vec<i128>,
    code: usize,
}

impl Choice {
    /// Returns the place of its value in the round `round`.
    fn place(&self, round: u32) -> usize {
        let count = self.numbers.len();
        count
            .checked_pow(round)
            .map_or(usize::MIN, |power| self.code / power % count)
    }

    fn number(&self, round: u32) -> i128 {
        self.numbers[self.place(round)]
    }

    /// Returns what it is in each of the first `rounds` rounds.
    fn first(&self, rounds: u32) -> Vec<i128> {
        (0..rounds).map(|round| self.number(round)).collect()
    }

    /// Returns what it is in each round up to the last in which it is not its first value, which it is ever after.
    fn always(&self) -> Vec<i128> {
        let mut always = self.first(
            self.code
                .checked_ilog(self.numbers.len())
                .map_or(0, |last| last + 1),
        );
        let after = self.numbers[0];
        while always.last() == Some(&after) {
            always.pop();
        }
        always.push(after);
        always
    }
}

/// A source of the known values of one call, or of one method's answer, drawn one after another.
#[derive(Debug, Default)]
pub struct KnownValues {
    /// How many numbers were drawn or passed over, every choice, and the next code of a choice of each count of values.
    numbers: usize,
    choices: Vec<Choice>,
    codes: BTreeMap<usize, usize>,
    /// How many rounds tell every two draws apart; what each choice is in those, and what it is in every round (`Choice::always`).
    rounds: u32,
    told: BTreeSet<Vec<i128>>,
    always: BTreeSet<Vec<i128>>,
    /// Whether each value is nothing: zero, false and an empty text.
    nothing: bool,
}

impl KnownValues {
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

    pub fn is_known(&self) -> bool {
        !self.nothing
    }

    /// Returns the next number of a type that holds no more than `most`.
    ///
    /// It counts on from `FIRST_NUMBER`, over each that a choice is in every round. Where a small type's come round again, two that are
    /// one in the first round differ in the second.
    fn number(&mut self, most: usize) -> usize {
        let span = most - 1;
        let next = |values: &KnownValues| {
            vec![i128::try_from(FIRST_NUMBER + values.numbers).unwrap_or_default()]
        };
        while self.numbers < span && self.always.contains(&next(self)) {
            self.numbers += 1;
        }
        while self.numbers < span
            && self
                .told
                .contains(&next(self).repeat(usize::try_from(self.rounds).unwrap_or_default()))
        {
            self.add_a_round();
        }
        let at = self.numbers;
        self.numbers += 1;
        if at < span {
            return FIRST_NUMBER + at;
        }
        need(2);
        let turned = if round() == 0 { at / span } else { 0 };
        FIRST_NUMBER + (at + turned) % span
    }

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

    /// Has every two draws told apart by one round more.
    fn add_a_round(&mut self) {
        self.rounds += 1;
        self.told = self
            .choices
            .iter()
            .map(|choice| choice.first(self.rounds))
            .collect();
        need(self.rounds);
    }

    /// Returns whether `choice`, of two values or of a number drawn in the first round, is the same in each of the first `rounds` rounds.
    fn is_one_drawn(&self, choice: &Choice, rounds: u32) -> bool {
        let first = choice.number(0);
        let is_a_number = usize::try_from(first)
            .is_ok_and(|first| (FIRST_NUMBER..FIRST_NUMBER + self.numbers).contains(&first));
        (is_a_number || choice.numbers.len() == TRUTHS)
            && choice.first(rounds).iter().all(|number| *number == first)
    }

    /// Returns the place of the value drawn next among those C passes `numbers` for, of which two or more differ.
    fn choose(&mut self, numbers: Vec<i128>) -> usize {
        let count = numbers.len();
        let mut choice = Choice {
            numbers,
            code: self.codes.get(&count).copied().unwrap_or_default(),
        };
        // The first that no choice before it is in every round, nor a number; and one of two values is both.
        while self.always.contains(&choice.always())
            || choice.always().len() == 1 && self.is_one_drawn(&choice, 1)
        {
            choice.code += 1;
        }
        while self.is_one_drawn(&choice, self.rounds)
            || self.told.contains(&choice.first(self.rounds))
        {
            self.add_a_round();
        }
        self.codes.insert(count, choice.code + 1);
        self.told.insert(choice.first(self.rounds));
        self.always.insert(choice.always());
        let place = choice.place(round());
        self.choices.push(choice);
        place
    }

    /// Returns the next Boolean: true in one round and false in another.
    pub fn truth(&mut self) -> bool {
        self.is_known() && self.choose(vec![0, 1]) == 1
    }

    /// Returns the next of `values`, of which two or more differ in the `number` C passes for each; of two, each in one round.
    pub fn one_of<T: Copy, N: Into<i128>>(&mut self, values: &[T], number: impl Fn(T) -> N) -> T {
        values[self.choose(values.iter().map(|value| number(*value).into()).collect())]
    }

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
