//! A Gallium implementation that records every call: each method writes its name and its arguments as it
//! received them into the shared `Log`, and every object asked for is a plain `Object` with a number of its own.
//! For the serving glue's tests, which read the log to see what reached the implementation.

use std::fmt;
use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use wcontainers_gallium::*;

/// The bytes of every mapping the recording implementation lends.
pub const MAPPED_BYTES: usize = 64;

/// Returns the mapping the recording implementation lends for `mapping`.
///
/// Its strides are values of the mapping's own number (`mapped_strides`), and its bytes the answers' where they say some, else `mapped_bytes`.
fn mapped(mapping: Object, log: &Log) -> Mapped<Object> {
    let (stride, layer_stride) = mapped_strides(mapping.number);
    let bytes = log.answers.bytes.clone().unwrap_or_else(|| mapped_bytes(mapping.number));
    Mapped { bytes, stride, layer_stride, mapping }
}

/// Returns the bytes of the mapping numbered `number`: MAPPED_BYTES of them, each its own value and none zero.
pub fn mapped_bytes(number: usize) -> Vec<u8> {
    (0..MAPPED_BYTES).map(|at| u8::try_from((number * 67 + at) % 255 + 1).unwrap_or(u8::MAX)).collect()
}

/// Returns the strides of the mapping numbered `number`: each past 16 bits (the layer's past 32), with its top bit set.
pub fn mapped_strides(number: usize) -> (u32, u64) {
    let number = u32::try_from(number).unwrap_or(u32::MAX) & 0xffff;
    (0x8001_0000 | number, 0x8000_0001_0000_0000 | u64::from(number))
}

/// How the drops of a log's values behave.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Drops {
    /// None panics.
    #[default]
    Quiet,
    /// Each panics, but one while another panic unwinds (where a second panic would abort the process).
    PanicAlone,
}

/// The record of what the implementation received, in order, and of the objects it made.
///
/// It also holds how a hostile recording misbehaves (its calls' and its drops' panics) and how many of its values live.
#[derive(Debug, Default)]
pub struct Log {
    calls: Mutex<Vec<String>>,
    made: AtomicUsize,
    /// The calls that panic once recorded: those numbered (from 0, in the order received) from `.0` to before `.1`.
    panicking_calls: (usize, usize),
    /// How each drop of the screen, a context or an object behaves.
    drops: Drops,
    /// Returns how many of the screen, the contexts and the objects of this log live.
    alive: AtomicIsize,
    /// Returns how many drops of this log's values panicked.
    panicked_drops: AtomicUsize,
    /// Returns the numbers of its calls that panicked (of the `panicking_calls` numbers), in order.
    panicked: Mutex<Vec<usize>>,
    /// Returns what died, in order: `screen`, `context`, or an object's kind.
    deaths: Mutex<Vec<&'static str>>,
    /// How many contexts it made: each is numbered by those made before it.
    contexts: AtomicUsize,
    /// What the methods answer.
    answers: Answers,
    /// The methods that answered a flag or a number of their own, one entry an answer.
    asked: Mutex<Vec<&'static str>>,
    /// The handles of counted objects the implementation was given and keeps (where its answers say it keeps them).
    kept: Mutex<Vec<Arc<Object>>>,
}

/// What the recording's methods answer: by default each its own, so that one read in another's place is seen.
#[derive(Clone, Debug)]
pub struct Answers {
    /// The number of every method answering one, 0 in a type it does not fit; none, the default, for each its own (`own_number`).
    pub number: Option<u64>,
    /// The flag of every method answering one; none (the default): each its own (`own_flag`).
    pub truth: Option<bool>,
    /// The bytes; none (the default): each method's own name.
    pub bytes: Option<Vec<u8>>,
    /// Whether the objects asked for are made (true by default); else each is refused (None).
    pub objects: bool,
    /// The kinds of object refused although the others are made, and the methods whose turns are refused.
    ///
    /// A turn refused hands its object back. None by default.
    pub refused: Vec<&'static str>,
    /// Whether the implementation keeps a handle of every counted object it is given (false by default).
    ///
    /// As an implementation may, until `Log::let_go_kept`.
    pub keeps: bool,
    /// A function called as each method lent a copy of memory Mesa's side may change begins; none by default.
    ///
    /// The memory is client bytes, or a list whose copy has Mesa's own layout. It is given the number of calls recorded before that method's. A hostile implementation calling back into its caller: a test changes client memory while a call is served.
    pub during: Option<fn(usize)>,
}

impl Default for Answers {
    fn default() -> Answers {
        Answers { number: None, truth: None, bytes: None, objects: true, refused: Vec::new(), keeps: false, during: None }
    }
}

/// How many questions in turn tell every two methods answering a flag apart.
pub const FLAG_ROUNDS: usize = (FLAG_METHODS.len() + 2).next_power_of_two().ilog2() as usize;

/// Returns the flag `method` answers when it was asked `asked` times before, where the answers give none.
///
/// It is a binary digit of the method's place among FLAG_METHODS, counted from 1, the lowest first: of any FLAG_ROUNDS questions
/// in turn no two methods answer all alike, and each answers both true and false.
pub fn own_flag(method: &str, asked: usize) -> bool {
    let place = FLAG_METHODS.iter().take_while(|flag| **flag != method).count() + 1;
    (place >> (asked % FLAG_ROUNDS)) & 1 == 1
}

/// Returns the number `method` answers when it was asked `asked` times before, where the answers give none.
///
/// No two methods of NUMBER_METHODS and no two questions are answered alike, and none 0.
pub fn own_number(method: &str, asked: usize) -> u64 {
    let place = NUMBER_METHODS.iter().take_while(|number| **number != method).count() + 1;
    u64::try_from(asked * NUMBER_METHODS.len() + place).unwrap_or(u64::MAX)
}

impl Log {
    /// Makes a log whose calls numbered from `first` to before `past` panic once recorded.
    ///
    /// Its values' drops behave as `drops` says.
    pub fn panicking(first: usize, past: usize, drops: Drops) -> Log {
        Log { calls: Mutex::default(), made: AtomicUsize::default(), panicking_calls: (first, past), drops, alive: AtomicIsize::default(), panicked_drops: AtomicUsize::default(), panicked: Mutex::default(), deaths: Mutex::default(), contexts: AtomicUsize::default(), answers: Answers::default(), asked: Mutex::default(), kept: Mutex::default() }
    }

    /// Records one call; then panics if it is one of the panicking calls.
    pub fn record(&self, call: String) {
        let number = {
            let mut calls = self.calls.lock().unwrap_or_else(PoisonError::into_inner);
            calls.push(call);
            calls.len()
        };
        if number > self.panicking_calls.0 && number <= self.panicking_calls.1 {
            self.panicked.lock().unwrap_or_else(PoisonError::into_inner).push(number - 1);
            panic!("the recording's call {} panics", number - 1);
        }
    }

    /// Every call recorded so far.
    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Makes an object of a kind.
    pub fn made(self: &Arc<Self>, kind: &'static str) -> Object {
        self.born();
        Object { kind, number: self.made.fetch_add(1, Ordering::Relaxed), log: Some(Arc::clone(self)) }
    }

    /// Keeps a handle of a counted object the implementation was given, where the answers say it keeps them.
    pub fn keep(&self, handle: &Arc<Object>) {
        if self.answers.keeps {
            self.kept.lock().unwrap_or_else(PoisonError::into_inner).push(Arc::clone(handle));
        }
    }

    /// Lets go of every handle kept: each object ends where that was its last (outside the lock).
    pub fn let_go_kept(&self) {
        let kept = std::mem::take(&mut *self.kept.lock().unwrap_or_else(PoisonError::into_inner));
        drop(kept);
    }

    /// Makes an object of a kind asked for, or None where the answers refuse objects, or objects of that kind.
    pub fn object(self: &Arc<Self>, kind: &'static str) -> Option<Object> {
        (self.answers.objects && !self.answers.refused.contains(&kind)).then(|| self.made(kind))
    }

    /// Calls the answers' `during`, where they have one, with the number of calls recorded so far.
    pub fn during(&self) {
        if let Some(during) = self.answers.during {
            let recorded = self.calls.lock().unwrap_or_else(PoisonError::into_inner).len();
            during(recorded);
        }
    }

    /// Returns whether the answers refuse a turn of `method` (it hands its object back).
    pub fn refuses(&self, method: &str) -> bool {
        self.answers.refused.contains(&method)
    }

    /// Returns how many of the screen, the contexts and the objects of this log live.
    pub fn alive(&self) -> isize {
        self.alive.load(Ordering::SeqCst)
    }

    /// Returns how many drops of this log's values panicked.
    pub fn panicked_drops(&self) -> usize {
        self.panicked_drops.load(Ordering::SeqCst)
    }

    /// Returns how many of its calls panicked.
    pub fn panicked_calls(&self) -> usize {
        self.panicked.lock().unwrap_or_else(PoisonError::into_inner).len()
    }

    /// Returns the numbers of its calls that panicked (from 0, in the order received), in the order they panicked.
    pub fn panicked(&self) -> Vec<usize> {
        self.panicked.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Returns how many times `method` was asked before, and counts this time from now on.
    fn asked(&self, method: &'static str) -> usize {
        let mut asked = self.asked.lock().unwrap_or_else(PoisonError::into_inner);
        let before = asked.iter().filter(|earlier| **earlier == method).count();
        asked.push(method);
        before
    }

    /// Returns the number or declared value `method` answers, in its type (0 where it does not fit).
    pub fn number<T: TryFrom<u64> + Default>(&self, method: &'static str) -> T {
        T::try_from(self.answers.number.unwrap_or_else(|| own_number(method, self.asked(method)))).unwrap_or_default()
    }

    /// Returns the flag `method` answers.
    pub fn truth(&self, method: &'static str) -> bool {
        self.answers.truth.unwrap_or_else(|| own_flag(method, self.asked(method)))
    }

    /// Returns the bytes `method` answers: the answers' bytes, or the method's own name.
    pub fn bytes(&self, method: &str) -> Vec<u8> {
        self.answers.bytes.clone().unwrap_or_else(|| method.as_bytes().to_vec())
    }

    /// Returns what died, in order: `screen`, `context`, or an object's kind.
    pub fn deaths(&self) -> Vec<&'static str> {
        self.deaths.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Counts one more value of this log as living.
    fn born(&self) {
        self.alive.fetch_add(1, Ordering::SeqCst);
    }

    /// Records that one value of this log died (`what`: `screen`, `context`, or an object's kind).
    ///
    /// Its drop panics where the log's drops panic.
    fn died(&self, what: &'static str) {
        self.deaths.lock().unwrap_or_else(PoisonError::into_inner).push(what);
        self.alive.fetch_sub(1, Ordering::SeqCst);
        if self.drops == Drops::PanicAlone && !std::thread::panicking() {
            self.panicked_drops.fetch_add(1, Ordering::SeqCst);
            panic!("a drop of the recording panics");
        }
    }
}

/// Every object the recording implementation makes, of any kind but the context.
pub struct Object {
    /// Its kind, as the trait names it.
    pub kind: &'static str,
    /// Its number, in the order made.
    pub number: usize,
    /// The log that made it, which its drop tells (none for an object made by `Object::new`).
    log: Option<Arc<Log>>,
}

impl Object {
    /// Makes an object of a kind and number, of no log.
    pub fn new(kind: &'static str, number: usize) -> Object {
        Object { kind, number, log: None }
    }
}

impl fmt::Debug for Object {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("Object").field("kind", &self.kind).field("number", &self.number).finish()
    }
}

impl PartialEq for Object {
    fn eq(&self, other: &Object) -> bool {
        self.kind == other.kind && self.number == other.number
    }
}

impl Eq for Object {}

impl Drop for Object {
    fn drop(&mut self) {
        if let Some(log) = &self.log {
            log.died(self.kind);
        }
    }
}

/// The recording screen.
#[derive(Debug)]
pub struct Recording {
    /// What every call received.
    pub log: Arc<Log>,
    /// The seed of the capabilities it sets (`filled_caps` and the others), or none: Mesa's defaults kept.
    pub caps_seed: Option<usize>,
    /// Whether it refuses every context asked of it (`context_create` answers None).
    pub refuses_contexts: bool,
}

impl Default for Recording {
    fn default() -> Self {
        Recording::with(Log::default(), None, false)
    }
}

impl Drop for Recording {
    fn drop(&mut self) {
        self.log.died("screen");
    }
}

impl Recording {
    /// Makes a screen recording into `log`, which counts it alive.
    fn with(log: Log, caps_seed: Option<usize>, refuses_contexts: bool) -> Recording {
        let log = Arc::new(log);
        log.born();
        Recording { log, caps_seed, refuses_contexts }
    }

    /// Makes a screen recording into a new log, keeping Mesa's default capabilities.
    pub fn new() -> Recording {
        Recording::default()
    }

    /// Makes a screen recording into a new log, setting every field of every capability to the seed's own value.
    pub fn filling_caps(seed: usize) -> Recording {
        Recording::with(Log::default(), Some(seed), false)
    }

    /// Makes a screen recording into a new log whose methods answer as `answers` say.
    pub fn answering(answers: Answers) -> Recording {
        Recording::with(Log { answers, ..Log::default() }, None, false)
    }

    /// Makes a screen recording into a new log that refuses every context asked of it.
    pub fn refusing_contexts() -> Recording {
        Recording::with(Log::default(), None, true)
    }

    /// Makes a hostile screen (`Log::panicking`).
    ///
    /// Its calls numbered from `first` to before `past` panic once recorded, and its values' drops behave as `drops`
    /// says.
    pub fn panicking(first: usize, past: usize, drops: Drops) -> Recording {
        Recording::with(Log::panicking(first, past, drops), None, false)
    }
}

/// A recording context, recording into its screen's log.
#[derive(Debug)]
pub struct RecordingContext {
    /// The screen's log.
    pub log: Arc<Log>,
    /// Its number: the contexts of its screen made before it.
    pub number: usize,
}

impl RecordingContext {
    /// Makes a context recording into `log`, which counts it alive.
    pub fn new(log: &Arc<Log>) -> RecordingContext {
        log.born();
        RecordingContext { log: Arc::clone(log), number: log.contexts.fetch_add(1, Ordering::SeqCst) }
    }
}

impl Drop for RecordingContext {
    fn drop(&mut self) {
        self.log.died("context");
    }
}

