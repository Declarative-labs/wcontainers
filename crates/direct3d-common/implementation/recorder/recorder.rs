//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! A recording implementation of direct3d-common's traits, for tests only: every call is logged by its place, with the values
//! passed by value; an object asked for is made; a structure, a bound object or a list asked for is not (E_NOTIMPL).

#![allow(
    unused_variables,
    unused_imports,
    clippy::let_unit_value,
    clippy::unit_arg,
    clippy::new_without_default,
    reason = "generated: every method has the same shape"
)]

use wcontainers_component_object_model as component_object_model;
use wcontainers_direct3d_common as direct3d_common;

use core::hash::{Hash, Hasher};
use core::marker::PhantomData;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use wcontainers_component_object_model::constants::{E_NOINTERFACE, E_NOTIMPL};

/// Every call any object of this crate received, oldest first: the place, and the values passed by value.
static LOG: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// The next object's identity.
static NEXT: AtomicU64 = AtomicU64::new(1);
/// Objects alive now.
static LIVE: AtomicI64 = AtomicI64::new(0);

/// Every call's arguments as the recorder received them, oldest first: the place and each argument of plain data
/// (`Debug`, every field), an object named only as one.
static ARGUMENTS: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Logs one call.
fn record(call: String) {
    LOG.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(call);
}

/// Logs one call's arguments.
fn record_arguments(call: String) {
    ARGUMENTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .push(call);
}

/// An object's kind and identity as the log of arguments shows them: `#`, the kind, `@`, the identity.
#[allow(
    dead_code,
    reason = "a recorder whose methods take no object names none"
)]
fn named(kind: &str, identity: u64) -> String {
    let mut name = String::from('#');
    name.push_str(kind);
    name.push('@');
    name.push_str(&identity.to_string());
    name
}

/// Returns how many calls' arguments were logged so far.
pub fn arguments_logged() -> usize {
    ARGUMENTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .len()
}

/// Returns the arguments of every call logged after the first `from`, oldest first.
pub fn arguments_since(from: usize) -> Vec<String> {
    ARGUMENTS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(from..)
        .map(<[String]>::to_vec)
        .unwrap_or_default()
}

/// Returns every call logged so far whose text starts with `place` (a method's `Interface::Method`, or an export).
pub fn calls(place: &str) -> Vec<String> {
    LOG.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .iter()
        .filter(|call| call.starts_with(place) && call[place.len()..].starts_with('('))
        .cloned()
        .collect()
}

/// Returns how many calls were logged so far.
pub fn logged() -> usize {
    LOG.lock().unwrap_or_else(PoisonError::into_inner).len()
}

/// Returns how many objects of this crate are alive.
pub fn live() -> i64 {
    LIVE.load(Ordering::SeqCst)
}

/// The known bytes the recorder writes into the caller's bytes (a recorder writing none uses none of it).
#[allow(dead_code, reason = "a recorder writing no caller's bytes writes none")]
mod known {
    /// Each known byte is one of `KNOWN_SPAN` values from 1: never zero.
    const KNOWN_SPAN: usize = 126;
    /// What a known byte moves by from one byte to the next, so that neighboring bytes differ.
    const KNOWN_STRIDE: usize = 29;
    /// The most bytes the recorder writes into the caller's bytes.
    const KNOWN_MOST: usize = 1 << 16;

    /// The known byte at `at` of an answer of salt `salt`.
    fn known_byte(salt: usize, at: usize) -> u8 {
        u8::try_from(1 + (salt + at * KNOWN_STRIDE) % KNOWN_SPAN).unwrap_or(1)
    }

    /// Writes known bytes over all of the caller's bytes (the first `KNOWN_MOST` of them), as the system writes what it
    /// is told of; the conformance suite compares what reaches the caller through both glues with the same call made
    /// directly.
    pub(super) fn known_fill<Bytes: wcontainers_volatile_bytes::VolatileBytesMut>(
        bytes: &mut Bytes,
        salt: usize,
    ) {
        let length = usize::try_from(bytes.len())
            .unwrap_or(KNOWN_MOST)
            .min(KNOWN_MOST);
        let known: Vec<u8> = (0..length).map(|at| known_byte(salt, at)).collect();
        let _ = bytes.write(&known);
    }
}

use known::known_fill;

/// One object alive, counted until its last clone drops.
#[derive(Debug)]
struct Live(u64);

impl Live {
    fn new() -> Arc<Live> {
        LIVE.fetch_add(1, Ordering::SeqCst);
        Arc::new(Live(NEXT.fetch_add(1, Ordering::SeqCst)))
    }
}

std::thread_local! {
    /// The objects the next makings of each kind on this thread answer, by kind, oldest first (`answer_next`).
    static ANSWER_NEXT: std::cell::RefCell<std::collections::BTreeMap<&'static str, std::collections::VecDeque<Arc<Live>>>> = std::cell::RefCell::default();
}

/// The object a making of `kind` answers: the oldest set by `answer_next` on this thread, else a new one.
#[allow(dead_code, reason = "a recorder of no kinds makes none")]
fn live_for(kind: &'static str) -> Arc<Live> {
    ANSWER_NEXT
        .with(|next| {
            next.borrow_mut()
                .get_mut(kind)
                .and_then(std::collections::VecDeque::pop_front)
        })
        .unwrap_or_else(Live::new)
}

/// Makes the next making of `kind` on this thread answer `live`'s object.
#[allow(dead_code, reason = "a recorder of no kinds makes none")]
fn answer_next_as(kind: &'static str, live: &Arc<Live>) {
    ANSWER_NEXT.with(|next| {
        next.borrow_mut()
            .entry(kind)
            .or_default()
            .push_back(Arc::clone(live))
    });
}

impl Drop for Live {
    fn drop(&mut self) {
        LIVE.fetch_sub(1, Ordering::SeqCst);
    }
}

/// A recorded object of the kind `Blob`.
pub struct RecordedBlob<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedBlob<A> {
    /// The object every making of the kind answers: a new one, of an identity of its own, or the one `answer_next` set.
    pub fn new() -> RecordedBlob<A> {
        RecordedBlob {
            live: live_for("Blob"),
            api: PhantomData,
        }
    }

    /// Makes the next making of this kind on this thread (a method's answer, as a real system's getter answers the
    /// object that was set) answer this very object.
    pub fn answer_next(&self) {
        answer_next_as("Blob", &self.live);
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedBlob<A> {
    fn clone(&self) -> RecordedBlob<A> {
        RecordedBlob {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedBlob<A> {
    fn eq(&self, other: &RecordedBlob<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedBlob<A> {}

impl<A> Hash for RecordedBlob<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedBlob<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedBlob")
            .field(&self.live.0)
            .finish()
    }
}

/// A recorded object of the kind `DestructionNotifier`.
pub struct RecordedDestructionNotifier<A> {
    live: Arc<Live>,
    api: PhantomData<fn() -> A>,
}

impl<A> RecordedDestructionNotifier<A> {
    /// The object every making of the kind answers: a new one, of an identity of its own, or the one `answer_next` set.
    pub fn new() -> RecordedDestructionNotifier<A> {
        RecordedDestructionNotifier {
            live: live_for("DestructionNotifier"),
            api: PhantomData,
        }
    }

    /// Makes the next making of this kind on this thread (a method's answer, as a real system's getter answers the
    /// object that was set) answer this very object.
    pub fn answer_next(&self) {
        answer_next_as("DestructionNotifier", &self.live);
    }

    /// The object's identity.
    pub fn identity(&self) -> u64 {
        self.live.0
    }
}

impl<A> Clone for RecordedDestructionNotifier<A> {
    fn clone(&self) -> RecordedDestructionNotifier<A> {
        RecordedDestructionNotifier {
            live: Arc::clone(&self.live),
            api: PhantomData,
        }
    }
}

impl<A> PartialEq for RecordedDestructionNotifier<A> {
    fn eq(&self, other: &RecordedDestructionNotifier<A>) -> bool {
        self.live.0 == other.live.0
    }
}

impl<A> Eq for RecordedDestructionNotifier<A> {}

impl<A> Hash for RecordedDestructionNotifier<A> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.live.0.hash(state);
    }
}

impl<A> core::fmt::Debug for RecordedDestructionNotifier<A> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_tuple("RecordedDestructionNotifier")
            .field(&self.live.0)
            .finish()
    }
}

/// An API value whose objects are this recorder's.
pub trait Recorded:
    direct3d_common::Direct3DCommon<
        Blob = RecordedBlob<Self>,
        DestructionNotifier = RecordedDestructionNotifier<Self>,
    >
{
}

impl<A: Recorded> direct3d_common::Blob for RecordedBlob<A> {
    fn get_buffer_pointer(&self) -> u8 {
        record("ID3DBlob::GetBufferPointer()".to_string());
        record_arguments("ID3DBlob::GetBufferPointer()".to_string());
        Default::default()
    }
    fn get_buffer_size(&self) -> usize {
        record("ID3DBlob::GetBufferSize()".to_string());
        record_arguments("ID3DBlob::GetBufferSize()".to_string());
        28_usize
    }
}

impl<A: Recorded> direct3d_common::DestructionNotifier for RecordedDestructionNotifier<A> {
    fn register_destruction_callback(
        &self,
        callback_fn: usize,
        data: &mut impl wcontainers_volatile_bytes::VolatileBytesMut,
    ) -> Result<u32, component_object_model::structures::HResult> {
        let _ = &callback_fn;
        let _ = &data;
        record("ID3DDestructionNotifier::RegisterDestructionCallback()".to_string());
        record_arguments(format!(
            "ID3DDestructionNotifier::RegisterDestructionCallback(callback_fn={:?}, data=an object or the caller's bytes)",
            callback_fn
        ));
        Err(E_NOTIMPL)
    }
    fn unregister_destruction_callback(
        &self,
        callback_id: u32,
    ) -> Result<(), component_object_model::structures::HResult> {
        let _ = &callback_id;
        record(format!(
            "ID3DDestructionNotifier::UnregisterDestructionCallback(callback_id={:?})",
            callback_id
        ));
        record_arguments(format!(
            "ID3DDestructionNotifier::UnregisterDestructionCallback(callback_id={:?})",
            callback_id
        ));
        Ok(())
    }
}

/// The recorder's library: `Direct3DCommon` and every API it extends.
#[derive(Clone, Copy, Debug, Default)]
pub struct Recorder;

impl direct3d_common::Direct3DCommon for Recorder {
    type Blob = RecordedBlob<Self>;
    type DestructionNotifier = RecordedDestructionNotifier<Self>;
}

impl Recorded for Recorder {}
