//! A Gallium implementation that records every call: each method writes its name and its arguments as it
//! received them into the shared `Log`, and every object asked for is a plain `Object` with a number of its own.
//! For the serving glue's tests, which read the log to see what reached the implementation.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use wcontainers_gallium::*;

/// The bytes of every mapping the recording implementation lends.
const MAPPED_BYTES: u8 = 64;

/// What the implementation received, in order, and the numbers of the objects it made.
#[derive(Debug, Default)]
pub struct Log {
    calls: Mutex<Vec<String>>,
    made: AtomicUsize,
    numbers: AtomicU32,
}

impl Log {
    /// Records one call.
    pub fn record(&self, call: String) {
        self.calls.lock().unwrap_or_else(PoisonError::into_inner).push(call);
    }

    /// Every call recorded so far.
    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Returns the next number of an answer, unlike every one before it and never zero.
    pub fn number(&self) -> u32 {
        self.numbers.fetch_add(1, Ordering::Relaxed) + 1
    }

    /// Returns the bytes of a mapping, each unlike the others and none zero.
    pub fn bytes(&self) -> Vec<u8> {
        (1..=MAPPED_BYTES).collect()
    }

    /// A new object of a kind.
    pub fn made(&self, kind: &'static str) -> Object {
        Object { kind, number: self.made.fetch_add(1, Ordering::Relaxed) }
    }
}

/// Every object the recording implementation makes, of any kind but the context.
#[derive(Debug, PartialEq, Eq)]
pub struct Object {
    /// Its kind, as the trait names it.
    pub kind: &'static str,
    /// Its number, in the order made.
    pub number: usize,
}

/// The recording screen.
#[derive(Debug, Default)]
pub struct Recording {
    /// What every call received.
    pub log: Arc<Log>,
}

impl Recording {
    /// A screen recording into a new log.
    pub fn new() -> Recording {
        Recording::default()
    }
}

/// A recording context, recording into its screen's log.
#[derive(Debug)]
pub struct RecordingContext {
    /// The screen's log.
    pub log: Arc<Log>,
}

