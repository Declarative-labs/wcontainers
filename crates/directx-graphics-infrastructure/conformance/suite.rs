//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The conformance suite of directx-graphics-infrastructure, written against the traits alone (src/glue_hostile.rs): an object of every kind
//! the implementation makes, every method of every kind and every export called on them, each answer checked as the
//! interface promises.

#![allow(
    unused_variables,
    unused_imports,
    dead_code,
    unreachable_code,
    clippy::let_unit_value,
    clippy::unit_arg,
    clippy::redundant_closure_call,
    clippy::too_many_lines,
    clippy::unnecessary_lazy_evaluations,
    clippy::option_map_unit_fn,
    clippy::bool_assert_comparison,
    clippy::eq_op,
    clippy::format_in_format_args,
    clippy::to_string_in_format_args,
    reason = "generated: every call has the same shape"
)]

use wcontainers_component_object_model as component_object_model;
use wcontainers_directx_graphics_infrastructure as directx_graphics_infrastructure;

// The checks every suite makes on its own results, one source for every suite (component-object-model's conformance
// crate).
use wcontainers_component_object_model_conformance as checks;

use checks::{
    Change, Driven, NO_PLACE, Placement, answers_changed, changed, compare_limits,
    compare_received, equals_its_clone, every_not_called_line, failure_is_negative, limit_label,
    limit_line_place, made, needless, place_of, placement, received_line, without_extra,
};

use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;

/// The caller's bytes: a buffer of ours, read and written in full.
#[derive(Debug, Default)]
struct SuiteBytes(std::sync::Mutex<Vec<u8>>);

/// How many bytes the suite lends where a method writes bytes of the caller's.
const LENT_BYTES: usize = 256;

fn bytes() -> SuiteBytes {
    SuiteBytes(std::sync::Mutex::new(vec![0; LENT_BYTES]))
}

impl wcontainers_volatile_bytes::VolatileBytes for SuiteBytes {
    type MemoryWriter = MemoryWriter;

    fn len(&self) -> u64 {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len() as u64
    }

    fn read_array_at<const LENGTH: usize>(
        &self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
    ) -> [u8; LENGTH] {
        let mut bytes = [u8::MIN; LENGTH];
        wcontainers_volatile_bytes::VolatileBytes::read_at(self, memory_writer, offset, &mut bytes);
        bytes
    }

    /// A read past the end, which the owner's requirement rules out, takes only the bytes inside.
    fn read_at(&self, _memory_writer: &mut MemoryWriter, offset: u64, into: &mut [u8]) {
        let held = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let from = usize::try_from(offset)
            .ok()
            .and_then(|offset| held.get(offset..))
            .unwrap_or_default();
        let count = into.len().min(from.len());
        into[..count].copy_from_slice(&from[..count]);
    }
}

/// A write or a copy past the end keeps only the bytes that land inside.
impl wcontainers_volatile_bytes::VolatileBytesMut for SuiteBytes {
    fn write_array_at<const LENGTH: usize>(
        &mut self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
        bytes: [u8; LENGTH],
    ) {
        wcontainers_volatile_bytes::VolatileBytesMut::write_at(self, memory_writer, offset, &bytes);
    }

    fn write_at(&mut self, _memory_writer: &mut MemoryWriter, offset: u64, bytes: &[u8]) {
        let mut held = self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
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
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .iter()
            .skip(usize::try_from(source_offset).unwrap_or(usize::MAX))
            .take(length)
            .copied()
            .collect();
        wcontainers_volatile_bytes::VolatileBytesMut::write_at(self, memory_writer, offset, &moved);
    }
}

/// An answer the interface promises nothing more of than its type.
fn answered<T>(answer: T) -> bool {
    drop(answer);
    true
}

/// What an answer's summary writes for an object: its identity is no value to compare.
const AN_OBJECT: &str = "an object";

/// What an answer's summary writes for no value.
const NONE: &str = "None";

/// The summary of a success holding `value`'s summary.
fn ok(value: String) -> String {
    format!("Ok({value})")
}

/// The summary of a failure: its code in hexadecimal.
fn err(code: impl core::fmt::LowerHex) -> String {
    format!("Err({code:#x})")
}

/// The summary of a value given.
fn some(value: String) -> String {
    format!("Some({value})")
}

/// The summary of a list, each element's summary in order.
fn list(each: Vec<String>) -> String {
    format!("[{}]", each.join(", "))
}

/// The summary of a tuple, each part's summary in order.
fn tuple(parts: Vec<String>) -> String {
    format!("({})", parts.join(", "))
}

/// The summary of a mapping: its pitches (its memory is compared by what the caller reads and writes).
fn mapped(row_pitch: impl core::fmt::Display, depth_pitch: impl core::fmt::Display) -> String {
    format!("MappedSubresource {{ row_pitch: {row_pitch}, depth_pitch: {depth_pitch} }}")
}

/// What each method both glues carry to the implementation answered, in the order called: the place and the answer's
/// every field (`Debug`), an object in it named only as one (its identity is no value); and the caller's bytes after a
/// method that writes them. The same drive made on an implementation directly and through both glues must give the same.
/// Apart, every call's answer, compared or not, under its place and kind (`every_answer_of`).
//
// The last three fields: every call the implementation logged as another method's (`Answers::misplaced_since`), how many
// calls of the method its log of calls held before the call, and every call that check held.
#[derive(Debug, Default)]
struct Answers(
    std::sync::Mutex<Vec<String>>,
    Option<Received>,
    std::sync::atomic::AtomicUsize,
    std::sync::Mutex<Vec<(String, u64)>>,
    std::sync::Mutex<Vec<String>>,
    std::sync::Mutex<Vec<(String, String)>>,
    std::sync::atomic::AtomicUsize,
    std::sync::Mutex<Vec<String>>,
);

/// The implementation's own logs, read by the drive: of the arguments it received, and of its calls by place.
///
/// How many arguments' lines so far, and those after the first n; and, where the implementation keeps one, its log of
/// calls of a place (`Interface::Method`, or an export).
type Received = (
    fn() -> usize,
    fn(usize) -> Vec<String>,
    Option<fn(&str) -> Vec<String>>,
);

impl Answers {
    fn with_received(received: Received) -> Answers {
        Answers(
            std::sync::Mutex::default(),
            Some(received),
            std::sync::atomic::AtomicUsize::new(0),
            std::sync::Mutex::default(),
            std::sync::Mutex::default(),
            std::sync::Mutex::default(),
            std::sync::atomic::AtomicUsize::new(0),
            std::sync::Mutex::default(),
        )
    }

    /// Marks where the implementation's logs stand before the drive's call labeled `label`.
    ///
    /// A label is `Interface::Method on Kind`, or the export.
    fn start_call(&self, label: &str) {
        self.start();
        if let Some((_, _, Some(calls))) = self.1 {
            self.6.store(
                calls(place_of(label)).len(),
                std::sync::atomic::Ordering::SeqCst,
            );
        }
    }

    /// Notes the call labeled `label` as misplaced when the implementation logged it as another method's.
    ///
    /// A call is misplaced when the implementation logged arguments during it, but no line of the method's own place
    /// among them, or no new call of it in its log of calls.
    fn misplaced_since(&self, label: &str) {
        let Some((_, since, Some(calls))) = self.1 else {
            return;
        };
        let received = since(self.2.load(std::sync::atomic::Ordering::SeqCst));
        let place = place_of(label);
        let before = self.6.load(std::sync::atomic::Ordering::SeqCst);
        let found = placement(place, &received, before, calls(place).len());
        if found != Placement::NotHeld {
            self.7
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(label.to_string());
        }
        if let Placement::Misplaced(logged) = found {
            self.5
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push((label.to_string(), logged));
        }
    }

    fn misplaced(&self) -> Vec<(String, String)> {
        self.5
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Returns the label of every call `misplaced_since` held.
    fn held(&self) -> Vec<String> {
        self.7
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Notes a call's answer among every call's (`every_answer_of`).
    fn every(&self, line: String) {
        self.4
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(line);
    }

    /// How many of every call's answers are noted.
    fn every_len(&self) -> usize {
        self.4
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len()
    }

    /// Notes among every call's answers a call that panicked, or that noted none since `noted` (skipped for want of an
    /// object: the implementation makes none of an argument's kind).
    fn every_not_called_since(&self, noted: usize, place: &str, panicked: bool) {
        if let Some(line) = every_not_called_line(place, panicked, noted, self.every_len()) {
            self.every(line);
        }
        self.misplaced_since(place);
    }

    fn every_lines(self) -> Vec<String> {
        self.4
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Marks where the implementation's log of arguments stands before a compared call.
    fn start(&self) {
        if let Some((logged, _, _)) = self.1 {
            self.2.store(logged(), std::sync::atomic::Ordering::SeqCst);
        }
    }

    fn push(&self, line: String) {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(line);
    }

    /// The caller's bytes after the method.
    fn bytes(&self, place: &str, bytes: &SuiteBytes) {
        let held = bytes
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone();
        self.push(format!("{place} wrote {held:?}"));
    }

    fn len(&self) -> usize {
        self.0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len()
    }

    /// Notes what the implementation received during the call of `place`, when the drive reads its log of arguments.
    fn not_called_since(&self, noted: usize, place: &str) {
        // What the implementation received during the call, every argument (`received_line`).
        if let Some((_, since, _)) = self.1 {
            let logged = since(self.2.load(std::sync::atomic::Ordering::SeqCst));
            let line = received_line(
                place,
                &mut self
                    .3
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner),
                &logged,
            );
            self.push(line);
        }
    }

    fn lines(self) -> Vec<String> {
        self.0
            .into_inner()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// A source of the known values of this file's calls, drawn one after another from one seed.
///
/// Each value is the one after the last, from 1 to `i8::MAX` and then from 1 again, so never zero and within every
/// integer type. Each call draws from a source of its own, so that the same call draws the same values, directly and
/// through both glues, and the values of one call differ.
#[allow(dead_code, reason = "a file of no known value draws none")]
struct KnownValues {
    last: u8,
    /// Whether each value is nothing: zero, and false.
    nothing: bool,
}

#[allow(dead_code, reason = "a file of no known value draws none")]
impl KnownValues {
    /// A source at its seed: its first value is 1.
    fn new() -> KnownValues {
        KnownValues::answering(false)
    }

    /// A source at its seed, or, where `nothing`, one of zeros and false alone.
    fn answering(nothing: bool) -> KnownValues {
        KnownValues {
            last: u8::MIN,
            nothing,
        }
    }

    /// The next value, as an integer type (every one holds 1 to `i8::MAX`, so none takes the default instead).
    fn draw<T: TryFrom<u8> + Default>(&mut self) -> T {
        if self.nothing {
            return T::default();
        }
        self.last = self.last % i8::MAX.unsigned_abs() + 1;
        T::try_from(self.last).unwrap_or_default()
    }

    /// The next value and a half, as a floating-point type, so that a glue dropping a fraction is seen.
    fn draw_half<T: From<f32>>(&mut self) -> T {
        let whole = f32::from(self.draw::<u8>());
        T::from(if self.nothing {
            whole
        } else {
            (whole * 2.0 + 1.0) / 2.0
        })
    }

    /// True, or false where the source's values are nothing.
    fn truth(&self) -> bool {
        !self.nothing
    }
}

#[cfg(test)]
mod known_values_tests {
    use super::KnownValues;

    /// A source's values are 1, 2 and on to `i8::MAX`, then 1 again, each as the type asked, as `KnownValues` says.
    #[test]
    fn a_source_counts_from_one_to_the_largest_i8_then_from_one_again() {
        let mut drawn = KnownValues::new();
        let first: Vec<u8> = (0..i8::MAX).map(|_| drawn.draw::<u8>()).collect();
        assert_eq!(first, (1..=127).collect::<Vec<u8>>());
        assert_eq!(drawn.draw::<i8>(), 1);
        assert_eq!(drawn.draw::<u64>(), 2);
        assert_eq!(drawn.draw_half::<f32>(), 3.5);
        assert_eq!(drawn.draw_half::<f64>(), 4.5);
        let mut again = KnownValues::new();
        assert_eq!(again.draw::<i32>(), 1, "a new source starts at its seed");
        assert!(again.truth());
    }

    /// A source of nothing draws zeros and false, whatever it drew before.
    #[test]
    fn a_source_of_nothing_is_zeros_and_false() {
        let mut drawn = KnownValues::answering(true);
        assert_eq!(
            (
                drawn.draw::<u64>(),
                drawn.draw_half::<f32>(),
                drawn.draw::<i32>(),
                drawn.truth()
            ),
            (0, 0.0, 0, false)
        );
        let mut known = KnownValues::answering(false);
        assert_eq!(
            (known.draw::<u64>(), known.draw_half::<f32>(), known.truth()),
            (1, 2.5, true)
        );
    }
}

/// One object of each kind the suite made, by kind (`k`), and a second of each kind a creation makes (`s`), so that a
/// glue passing one object of a kind for another is seen.
struct Objects<A: directx_graphics_infrastructure::DirectXGraphicsInfrastructure> {
    api: A,
    k61: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Adapter>,
    s61: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Adapter>,
    k62: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Debug>,
    s62: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Debug>,
    k63: Option<
        <A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::DecodeSwapChain,
    >,
    s63: Option<
        <A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::DecodeSwapChain,
    >,
    k64: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Device>,
    s64: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Device>,
    k65: Option<
        <A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::DisplayControl,
    >,
    s65: Option<
        <A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::DisplayControl,
    >,
    k66: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Factory>,
    s66: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Factory>,
    k67:
        Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::FactoryMedia>,
    s67:
        Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::FactoryMedia>,
    k68: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::InfoQueue>,
    s68: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::InfoQueue>,
    k69: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::KeyedMutex>,
    s69: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::KeyedMutex>,
    k70: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output>,
    s70: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Output>,
    k71: Option<
        <A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::OutputDuplication,
    >,
    s71: Option<
        <A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::OutputDuplication,
    >,
    k72: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource>,
    s72: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Resource>,
    k73: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface>,
    s73: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::Surface>,
    k74: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChain>,
    s74: Option<<A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChain>,
    k75: Option<
        <A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChainMedia,
    >,
    s75: Option<
        <A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::SwapChainMedia,
    >,
    k76: Option<
        <A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::GraphicsAnalysis,
    >,
    s76: Option<
        <A as directx_graphics_infrastructure::DirectXGraphicsInfrastructure>::GraphicsAnalysis,
    >,
    /// The method each second object was made by, by its kind's name.
    seconds: Vec<(&'static str, &'static str)>,
    /// No other drive runs in the process while these objects live (`checks::alone`).
    alone: std::sync::MutexGuard<'static, ()>,
}

impl<A: directx_graphics_infrastructure::DirectXGraphicsInfrastructure> Objects<A> {
    fn new(api: A) -> Objects<A> {
        Objects {
            api,
            k61: None,
            s61: None,
            k62: None,
            s62: None,
            k63: None,
            s63: None,
            k64: None,
            s64: None,
            k65: None,
            s65: None,
            k66: None,
            s66: None,
            k67: None,
            s67: None,
            k68: None,
            s68: None,
            k69: None,
            s69: None,
            k70: None,
            s70: None,
            k71: None,
            s71: None,
            k72: None,
            s72: None,
            k73: None,
            s73: None,
            k74: None,
            s74: None,
            k75: None,
            s75: None,
            k76: None,
            s76: None,
            seconds: Vec::new(),
            alone: checks::alone(),
        }
    }

    fn kinds_held(&self) -> usize {
        [
            self.k61.is_some(),
            self.k62.is_some(),
            self.k63.is_some(),
            self.k64.is_some(),
            self.k65.is_some(),
            self.k66.is_some(),
            self.k67.is_some(),
            self.k68.is_some(),
            self.k69.is_some(),
            self.k70.is_some(),
            self.k71.is_some(),
            self.k72.is_some(),
            self.k73.is_some(),
            self.k74.is_some(),
            self.k75.is_some(),
            self.k76.is_some(),
        ]
        .iter()
        .filter(|held| **held)
        .count()
    }
}

/// Makes an object of every kind it can, by every method that hands one out, in rounds until none is new: first by
/// the methods that hand out an object of their own kind, then by those too that hand out an interface by id.
fn make_all<A: directx_graphics_infrastructure::DirectXGraphicsInfrastructure>(
    o: &mut Objects<A>,
) -> usize {
    for by_id in [false, true] {
        for _ in 0..6 {
            let before = o.kinds_held();
            // IDXGIAdapter::EnumOutputs
            if o.k70.is_none() {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k61.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Adapter::enum_outputs(
                            this,
                            drawn.draw::<u32>(),
                        );
                        answer.ok()
                    })
                };
                if let Some(p0) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k61.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k61.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k61.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(this, &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k61.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k61.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k61.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k61.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k61.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k61.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k61.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k61.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(this, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k61.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k61.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k61.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k61.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k61.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            // IDXGIDevice::GetAdapter
            if o.k61.is_none() {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k64.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Device::get_adapter(this);
                        answer.ok()
                    })
                };
                if let Some(p0) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k64.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k64.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k64.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(this, &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k64.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k64.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k64.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k64.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k64.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k64.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k64.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k64.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(this, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k64.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k64.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k64.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k64.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k64.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            // IDXGIFactory6::EnumAdapterByGpuPreference for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGIFactory6::EnumAdapterByGpuPreference for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // IDXGIFactory6::EnumAdapterByGpuPreference for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // IDXGIFactory6::EnumAdapterByGpuPreference for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // IDXGIFactory6::EnumAdapterByGpuPreference for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // IDXGIFactory6::EnumAdapterByGpuPreference for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // IDXGIFactory6::EnumAdapterByGpuPreference for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // IDXGIFactory6::EnumAdapterByGpuPreference for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // IDXGIFactory6::EnumAdapterByGpuPreference for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // IDXGIFactory6::EnumAdapterByGpuPreference for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // IDXGIFactory6::EnumAdapterByGpuPreference for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // IDXGIFactory6::EnumAdapterByGpuPreference for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // IDXGIFactory6::EnumAdapterByGpuPreference for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // IDXGIFactory6::EnumAdapterByGpuPreference for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIFactory6::EnumAdapterByGpuPreference for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // IDXGIFactory6::EnumAdapterByGpuPreference for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            // IDXGIFactory4::EnumWarpAdapter for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGIFactory4::EnumWarpAdapter for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // IDXGIFactory4::EnumWarpAdapter for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(this, &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // IDXGIFactory4::EnumWarpAdapter for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // IDXGIFactory4::EnumWarpAdapter for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // IDXGIFactory4::EnumWarpAdapter for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // IDXGIFactory4::EnumWarpAdapter for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // IDXGIFactory4::EnumWarpAdapter for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // IDXGIFactory4::EnumWarpAdapter for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // IDXGIFactory4::EnumWarpAdapter for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // IDXGIFactory4::EnumWarpAdapter for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(this, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // IDXGIFactory4::EnumWarpAdapter for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // IDXGIFactory4::EnumWarpAdapter for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // IDXGIFactory4::EnumWarpAdapter for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIFactory4::EnumWarpAdapter for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // IDXGIFactory4::EnumWarpAdapter for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            // IDXGIFactory2::CreateSwapChainForHwnd
            if o.k74.is_none() {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let Some(v1) = (if let Some(x) = o.k61.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
                        } else if let Some(x) = o.k62.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
                        } else if let Some(x) = o.k63.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
                        } else if let Some(x) = o.k64.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Device(x))
                        } else if let Some(x) = o.k65.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                                x,
                            ))
                        } else if let Some(x) = o.k66.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
                        } else if let Some(x) = o.k67.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
                        } else if let Some(x) = o.k68.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
                        } else if let Some(x) = o.k69.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
                        } else if let Some(x) = o.k70.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Output(x))
                        } else if let Some(x) = o.k71.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
                        } else if let Some(x) = o.k72.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
                        } else if let Some(x) = o.k73.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
                        } else if let Some(x) = o.k74.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
                        } else if let Some(x) = o.k75.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                                x,
                            ))
                        } else if let Some(x) = o.k76.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
                        } else {
                            None
                        }) else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory2::create_swap_chain_for_hwnd(this, v1, component_object_model::structures::Hwnd(drawn.draw()), &directx_graphics_infrastructure::structures::SwapChainDesc1 { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, stereo: true, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, buffer_usage: directx_graphics_infrastructure::enumerations::DXGI_USAGE_SHADER_INPUT, buffer_count: drawn.draw::<u32>(), scaling: directx_graphics_infrastructure::enumerations::DXGI_SCALING_NONE, swap_effect: directx_graphics_infrastructure::enumerations::DXGI_SWAP_EFFECT_SEQUENTIAL, alpha_mode: directx_graphics_infrastructure::enumerations::DXGI_ALPHA_MODE_PREMULTIPLIED, flags: drawn.draw::<u32>() }, Some(&directx_graphics_infrastructure::structures::SwapChainFullscreenDesc { refresh_rate: directx_graphics_infrastructure::structures::Rational { numerator: drawn.draw::<u32>(), denominator: drawn.draw::<u32>() }, scanline_ordering: directx_graphics_infrastructure::enumerations::DXGI_MODE_SCANLINE_ORDER_PROGRESSIVE, scaling: directx_graphics_infrastructure::enumerations::DXGI_MODE_SCALING_CENTERED, windowed: true }), o.k70.as_ref());
                        answer.ok()
                    })
                };
                if let Some(p0) = answer {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIFactory2::CreateSwapChainForCoreWindow
            if o.k74.is_none() {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let Some(v1) = (if let Some(x) = o.k61.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
                        } else if let Some(x) = o.k62.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
                        } else if let Some(x) = o.k63.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
                        } else if let Some(x) = o.k64.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Device(x))
                        } else if let Some(x) = o.k65.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                                x,
                            ))
                        } else if let Some(x) = o.k66.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
                        } else if let Some(x) = o.k67.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
                        } else if let Some(x) = o.k68.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
                        } else if let Some(x) = o.k69.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
                        } else if let Some(x) = o.k70.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Output(x))
                        } else if let Some(x) = o.k71.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
                        } else if let Some(x) = o.k72.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
                        } else if let Some(x) = o.k73.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
                        } else if let Some(x) = o.k74.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
                        } else if let Some(x) = o.k75.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                                x,
                            ))
                        } else if let Some(x) = o.k76.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
                        } else {
                            None
                        }) else {
                            return Default::default();
                        };
                        let Some(v2) = (if let Some(x) = o.k61.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
                        } else if let Some(x) = o.k62.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
                        } else if let Some(x) = o.k63.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
                        } else if let Some(x) = o.k64.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Device(x))
                        } else if let Some(x) = o.k65.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                                x,
                            ))
                        } else if let Some(x) = o.k66.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
                        } else if let Some(x) = o.k67.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
                        } else if let Some(x) = o.k68.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
                        } else if let Some(x) = o.k69.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
                        } else if let Some(x) = o.k70.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Output(x))
                        } else if let Some(x) = o.k71.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
                        } else if let Some(x) = o.k72.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
                        } else if let Some(x) = o.k73.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
                        } else if let Some(x) = o.k74.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
                        } else if let Some(x) = o.k75.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                                x,
                            ))
                        } else if let Some(x) = o.k76.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
                        } else {
                            None
                        }) else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory2::create_swap_chain_for_core_window(this, v1, v2, &directx_graphics_infrastructure::structures::SwapChainDesc1 { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, stereo: true, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, buffer_usage: directx_graphics_infrastructure::enumerations::DXGI_USAGE_SHADER_INPUT, buffer_count: drawn.draw::<u32>(), scaling: directx_graphics_infrastructure::enumerations::DXGI_SCALING_NONE, swap_effect: directx_graphics_infrastructure::enumerations::DXGI_SWAP_EFFECT_SEQUENTIAL, alpha_mode: directx_graphics_infrastructure::enumerations::DXGI_ALPHA_MODE_PREMULTIPLIED, flags: drawn.draw::<u32>() }, o.k70.as_ref());
                        answer.ok()
                    })
                };
                if let Some(p0) = answer {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIFactory2::CreateSwapChainForComposition
            if o.k74.is_none() {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let Some(v1) = (if let Some(x) = o.k61.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
                        } else if let Some(x) = o.k62.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
                        } else if let Some(x) = o.k63.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
                        } else if let Some(x) = o.k64.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Device(x))
                        } else if let Some(x) = o.k65.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                                x,
                            ))
                        } else if let Some(x) = o.k66.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
                        } else if let Some(x) = o.k67.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
                        } else if let Some(x) = o.k68.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
                        } else if let Some(x) = o.k69.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
                        } else if let Some(x) = o.k70.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Output(x))
                        } else if let Some(x) = o.k71.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
                        } else if let Some(x) = o.k72.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
                        } else if let Some(x) = o.k73.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
                        } else if let Some(x) = o.k74.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
                        } else if let Some(x) = o.k75.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                                x,
                            ))
                        } else if let Some(x) = o.k76.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
                        } else {
                            None
                        }) else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory2::create_swap_chain_for_composition(this, v1, &directx_graphics_infrastructure::structures::SwapChainDesc1 { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, stereo: true, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, buffer_usage: directx_graphics_infrastructure::enumerations::DXGI_USAGE_SHADER_INPUT, buffer_count: drawn.draw::<u32>(), scaling: directx_graphics_infrastructure::enumerations::DXGI_SCALING_NONE, swap_effect: directx_graphics_infrastructure::enumerations::DXGI_SWAP_EFFECT_SEQUENTIAL, alpha_mode: directx_graphics_infrastructure::enumerations::DXGI_ALPHA_MODE_PREMULTIPLIED, flags: drawn.draw::<u32>() }, o.k70.as_ref());
                        answer.ok()
                    })
                };
                if let Some(p0) = answer {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIFactory1::EnumAdapters1
            if o.k61.is_none() {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory1::enum_adapters1(
                            this,
                            drawn.draw::<u32>(),
                        );
                        answer.ok()
                    })
                };
                if let Some(p0) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGIFactory::EnumAdapters
            if o.k61.is_none() {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory::enum_adapters(
                            this,
                            drawn.draw::<u32>(),
                        );
                        answer.ok()
                    })
                };
                if let Some(p0) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGIFactory::CreateSwapChain
            if o.k74.is_none() {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let Some(v1) = (if let Some(x) = o.k61.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
                        } else if let Some(x) = o.k62.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
                        } else if let Some(x) = o.k63.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
                        } else if let Some(x) = o.k64.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Device(x))
                        } else if let Some(x) = o.k65.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                                x,
                            ))
                        } else if let Some(x) = o.k66.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
                        } else if let Some(x) = o.k67.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
                        } else if let Some(x) = o.k68.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
                        } else if let Some(x) = o.k69.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
                        } else if let Some(x) = o.k70.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Output(x))
                        } else if let Some(x) = o.k71.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
                        } else if let Some(x) = o.k72.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
                        } else if let Some(x) = o.k73.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
                        } else if let Some(x) = o.k74.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
                        } else if let Some(x) = o.k75.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                                x,
                            ))
                        } else if let Some(x) = o.k76.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
                        } else {
                            None
                        }) else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Factory::create_swap_chain(this, v1, &directx_graphics_infrastructure::structures::SwapChainDesc { buffer_desc: directx_graphics_infrastructure::structures::ModeDesc { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), refresh_rate: directx_graphics_infrastructure::structures::Rational { numerator: drawn.draw::<u32>(), denominator: drawn.draw::<u32>() }, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, scanline_ordering: directx_graphics_infrastructure::enumerations::DXGI_MODE_SCANLINE_ORDER_PROGRESSIVE, scaling: directx_graphics_infrastructure::enumerations::DXGI_MODE_SCALING_CENTERED }, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, buffer_usage: directx_graphics_infrastructure::enumerations::DXGI_USAGE_SHADER_INPUT, buffer_count: drawn.draw::<u32>(), output_window: component_object_model::structures::Hwnd(drawn.draw()), windowed: true, swap_effect: directx_graphics_infrastructure::enumerations::DXGI_SWAP_EFFECT_SEQUENTIAL, flags: drawn.draw::<u32>() });
                        answer.ok()
                    })
                };
                if let Some(p0) = answer {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIFactory::CreateSoftwareAdapter
            if o.k61.is_none() {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer =
                            directx_graphics_infrastructure::Factory::create_software_adapter(
                                this,
                                component_object_model::structures::Hmodule(0),
                            );
                        answer.ok()
                    })
                };
                if let Some(p0) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(this, &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(this, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k66.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            // IDXGIFactoryMedia::CreateSwapChainForCompositionSurfaceHandle
            if o.k74.is_none() {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k67.as_ref() else {
                            return Default::default();
                        };
                        let Some(v1) = (if let Some(x) = o.k61.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
                        } else if let Some(x) = o.k62.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
                        } else if let Some(x) = o.k63.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
                        } else if let Some(x) = o.k64.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Device(x))
                        } else if let Some(x) = o.k65.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                                x,
                            ))
                        } else if let Some(x) = o.k66.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
                        } else if let Some(x) = o.k67.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
                        } else if let Some(x) = o.k68.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
                        } else if let Some(x) = o.k69.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
                        } else if let Some(x) = o.k70.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Output(x))
                        } else if let Some(x) = o.k71.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
                        } else if let Some(x) = o.k72.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
                        } else if let Some(x) = o.k73.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
                        } else if let Some(x) = o.k74.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
                        } else if let Some(x) = o.k75.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                                x,
                            ))
                        } else if let Some(x) = o.k76.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
                        } else {
                            None
                        }) else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::FactoryMedia::create_swap_chain_for_composition_surface_handle(this, v1, component_object_model::structures::Handle(drawn.draw()), &directx_graphics_infrastructure::structures::SwapChainDesc1 { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, stereo: true, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, buffer_usage: directx_graphics_infrastructure::enumerations::DXGI_USAGE_SHADER_INPUT, buffer_count: drawn.draw::<u32>(), scaling: directx_graphics_infrastructure::enumerations::DXGI_SCALING_NONE, swap_effect: directx_graphics_infrastructure::enumerations::DXGI_SWAP_EFFECT_SEQUENTIAL, alpha_mode: directx_graphics_infrastructure::enumerations::DXGI_ALPHA_MODE_PREMULTIPLIED, flags: drawn.draw::<u32>() }, o.k70.as_ref());
                        answer.ok()
                    })
                };
                if let Some(p0) = answer {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIFactoryMedia::CreateDecodeSwapChainForCompositionSurfaceHandle
            if o.k63.is_none() {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k67.as_ref() else {
                            return Default::default();
                        };
                        let Some(v1) = (if let Some(x) = o.k61.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
                        } else if let Some(x) = o.k62.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
                        } else if let Some(x) = o.k63.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
                        } else if let Some(x) = o.k64.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Device(x))
                        } else if let Some(x) = o.k65.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                                x,
                            ))
                        } else if let Some(x) = o.k66.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
                        } else if let Some(x) = o.k67.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
                        } else if let Some(x) = o.k68.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
                        } else if let Some(x) = o.k69.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
                        } else if let Some(x) = o.k70.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Output(x))
                        } else if let Some(x) = o.k71.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
                        } else if let Some(x) = o.k72.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
                        } else if let Some(x) = o.k73.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
                        } else if let Some(x) = o.k74.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
                        } else if let Some(x) = o.k75.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                                x,
                            ))
                        } else if let Some(x) = o.k76.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
                        } else {
                            None
                        }) else {
                            return Default::default();
                        };
                        let Some(v2) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::FactoryMedia::create_decode_swap_chain_for_composition_surface_handle(this, v1, component_object_model::structures::Handle(drawn.draw()), &directx_graphics_infrastructure::structures::DecodeSwapChainDesc { flags: drawn.draw::<u32>() }, v2, o.k70.as_ref());
                        answer.ok()
                    })
                };
                if let Some(p0) = answer {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(this, &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(this, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(this, &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(this, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k69.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            // IDXGIOutput5::DuplicateOutput1
            if o.k71.is_none() {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k70.as_ref() else {
                            return Default::default();
                        };
                        let Some(v1) = (if let Some(x) = o.k61.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
                        } else if let Some(x) = o.k62.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
                        } else if let Some(x) = o.k63.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
                        } else if let Some(x) = o.k64.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Device(x))
                        } else if let Some(x) = o.k65.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                                x,
                            ))
                        } else if let Some(x) = o.k66.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
                        } else if let Some(x) = o.k67.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
                        } else if let Some(x) = o.k68.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
                        } else if let Some(x) = o.k69.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
                        } else if let Some(x) = o.k70.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Output(x))
                        } else if let Some(x) = o.k71.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
                        } else if let Some(x) = o.k72.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
                        } else if let Some(x) = o.k73.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
                        } else if let Some(x) = o.k74.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
                        } else if let Some(x) = o.k75.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                                x,
                            ))
                        } else if let Some(x) = o.k76.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
                        } else {
                            None
                        }) else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Output5::duplicate_output1(this, v1, drawn.draw::<u32>(), &[directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS]);
                        answer.ok()
                    })
                };
                if let Some(p0) = answer {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // IDXGIOutput1::DuplicateOutput
            if o.k71.is_none() {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k70.as_ref() else {
                            return Default::default();
                        };
                        let Some(v1) = (if let Some(x) = o.k61.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
                        } else if let Some(x) = o.k62.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
                        } else if let Some(x) = o.k63.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
                        } else if let Some(x) = o.k64.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Device(x))
                        } else if let Some(x) = o.k65.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                                x,
                            ))
                        } else if let Some(x) = o.k66.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
                        } else if let Some(x) = o.k67.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
                        } else if let Some(x) = o.k68.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
                        } else if let Some(x) = o.k69.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
                        } else if let Some(x) = o.k70.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Output(x))
                        } else if let Some(x) = o.k71.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
                        } else if let Some(x) = o.k72.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
                        } else if let Some(x) = o.k73.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
                        } else if let Some(x) = o.k74.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
                        } else if let Some(x) = o.k75.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                                x,
                            ))
                        } else if let Some(x) = o.k76.as_ref() {
                            Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
                        } else {
                            None
                        }) else {
                            return Default::default();
                        };
                        let answer =
                            directx_graphics_infrastructure::Output1::duplicate_output(this, v1);
                        answer.ok()
                    })
                };
                if let Some(p0) = answer {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k70.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k70.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k70.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(this, &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k70.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k70.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k70.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k70.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k70.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k70.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k70.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k70.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(this, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k70.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k70.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k70.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k70.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k70.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            // IDXGIOutputDuplication::AcquireNextFrame
            if o.k72.is_none() {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k71.as_ref() else {
                            return Default::default();
                        };
                        let answer =
                            directx_graphics_infrastructure::OutputDuplication::acquire_next_frame(
                                this,
                                drawn.draw::<u32>(),
                            );
                        answer.ok()
                    })
                };
                if let Some((p0, p1)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p1);
                    }
                }
            }
            // IDXGIObject::GetParent for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k71.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k71.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k71.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(this, &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k71.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k71.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k71.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k71.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k71.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k71.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k71.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k71.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(this, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k71.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k71.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k71.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k71.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k71.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            // IDXGIResource1::CreateSubresourceSurface
            if o.k73.is_none() {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer =
                            directx_graphics_infrastructure::Resource1::create_subresource_surface(
                                this,
                                drawn.draw::<u32>(),
                            );
                        answer.ok()
                    })
                };
                if let Some(p0) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(this, &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(this, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(this, &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(this, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k72.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(this, &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(this, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(this, &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(this, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k73.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            // IDXGISwapChain1::GetCoreWindow for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::SwapChain1::get_core_window(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGISwapChain1::GetCoreWindow for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::SwapChain1::get_core_window(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // IDXGISwapChain1::GetCoreWindow for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::SwapChain1::get_core_window(this, &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // IDXGISwapChain1::GetCoreWindow for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::SwapChain1::get_core_window(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // IDXGISwapChain1::GetCoreWindow for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::SwapChain1::get_core_window(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // IDXGISwapChain1::GetCoreWindow for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::SwapChain1::get_core_window(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // IDXGISwapChain1::GetCoreWindow for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::SwapChain1::get_core_window(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // IDXGISwapChain1::GetCoreWindow for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::SwapChain1::get_core_window(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // IDXGISwapChain1::GetCoreWindow for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::SwapChain1::get_core_window(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // IDXGISwapChain1::GetCoreWindow for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::SwapChain1::get_core_window(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // IDXGISwapChain1::GetCoreWindow for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::SwapChain1::get_core_window(this, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // IDXGISwapChain1::GetCoreWindow for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::SwapChain1::get_core_window(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // IDXGISwapChain1::GetCoreWindow for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::SwapChain1::get_core_window(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // IDXGISwapChain1::GetCoreWindow for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::SwapChain1::get_core_window(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGISwapChain1::GetCoreWindow for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::SwapChain1::get_core_window(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // IDXGISwapChain1::GetCoreWindow for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::SwapChain1::get_core_window(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            // IDXGISwapChain::GetFullscreenState
            if o.k70.is_none() {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer =
                            directx_graphics_infrastructure::SwapChain::get_fullscreen_state(this);
                        answer.ok()
                    })
                };
                if let Some((p0, p1)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p1);
                    }
                }
            }
            // IDXGISwapChain::GetContainingOutput
            if o.k70.is_none() {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer =
                            directx_graphics_infrastructure::SwapChain::get_containing_output(this);
                        answer.ok()
                    })
                };
                if let Some(p0) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(this, &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(this, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // IDXGIDeviceSubObject::GetDevice for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(this, &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(this, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // IDXGIObject::GetParent for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k74.as_ref() else {
                            return Default::default();
                        };
                        let answer = directx_graphics_infrastructure::Object::get_parent(
                            this,
                            &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS,
                        );
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory1 for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory1 for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory1 for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory1 for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory1 for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory1 for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory1 for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory1 for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory1 for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory1 for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory1 for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory1 for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory1 for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory1 for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory1 for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory1 for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory2 for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory2 for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory2 for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory2 for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory2 for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory2 for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory2 for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory2 for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory2 for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory2 for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory2 for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory2 for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory2 for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory2 for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory2 for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // CreateDXGIFactory2 for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            // DXGIGetDebugInterface1 for Adapter
            if by_id && (o.k61.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::dxgi_get_debug_interface1(&o.api, drawn.draw::<u32>(), &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Adapter(p0)) = answer {
                    if o.k61.is_none() {
                        o.k61 = Some(p0);
                    }
                }
            }
            // DXGIGetDebugInterface1 for Debug
            if by_id && (o.k62.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::dxgi_get_debug_interface1(&o.api, drawn.draw::<u32>(), &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
                    if o.k62.is_none() {
                        o.k62 = Some(p0);
                    }
                }
            }
            // DXGIGetDebugInterface1 for DecodeSwapChain
            if by_id && (o.k63.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::dxgi_get_debug_interface1(&o.api, drawn.draw::<u32>(), &directx_graphics_infrastructure::constants::IID_IDXGI_DECODE_SWAP_CHAIN);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DecodeSwapChain(p0)) =
                    answer
                {
                    if o.k63.is_none() {
                        o.k63 = Some(p0);
                    }
                }
            }
            // DXGIGetDebugInterface1 for Device
            if by_id && (o.k64.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::dxgi_get_debug_interface1(&o.api, drawn.draw::<u32>(), &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
                    if o.k64.is_none() {
                        o.k64 = Some(p0);
                    }
                }
            }
            // DXGIGetDebugInterface1 for DisplayControl
            if by_id && (o.k65.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::dxgi_get_debug_interface1(&o.api, drawn.draw::<u32>(), &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) =
                    answer
                {
                    if o.k65.is_none() {
                        o.k65 = Some(p0);
                    }
                }
            }
            // DXGIGetDebugInterface1 for Factory
            if by_id && (o.k66.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::dxgi_get_debug_interface1(&o.api, drawn.draw::<u32>(), &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
                    if o.k66.is_none() {
                        o.k66 = Some(p0);
                    }
                }
            }
            // DXGIGetDebugInterface1 for FactoryMedia
            if by_id && (o.k67.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::dxgi_get_debug_interface1(&o.api, drawn.draw::<u32>(), &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) =
                    answer
                {
                    if o.k67.is_none() {
                        o.k67 = Some(p0);
                    }
                }
            }
            // DXGIGetDebugInterface1 for InfoQueue
            if by_id && (o.k68.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::dxgi_get_debug_interface1(&o.api, drawn.draw::<u32>(), &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer
                {
                    if o.k68.is_none() {
                        o.k68 = Some(p0);
                    }
                }
            }
            // DXGIGetDebugInterface1 for KeyedMutex
            if by_id && (o.k69.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::dxgi_get_debug_interface1(&o.api, drawn.draw::<u32>(), &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer
                {
                    if o.k69.is_none() {
                        o.k69 = Some(p0);
                    }
                }
            }
            // DXGIGetDebugInterface1 for Output
            if by_id && (o.k70.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::dxgi_get_debug_interface1(&o.api, drawn.draw::<u32>(), &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT6);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Output(p0)) = answer {
                    if o.k70.is_none() {
                        o.k70 = Some(p0);
                    }
                }
            }
            // DXGIGetDebugInterface1 for OutputDuplication
            if by_id && (o.k71.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::dxgi_get_debug_interface1(&o.api, drawn.draw::<u32>(), &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) =
                    answer
                {
                    if o.k71.is_none() {
                        o.k71 = Some(p0);
                    }
                }
            }
            // DXGIGetDebugInterface1 for Resource
            if by_id && (o.k72.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::dxgi_get_debug_interface1(&o.api, drawn.draw::<u32>(), &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
                    if o.k72.is_none() {
                        o.k72 = Some(p0);
                    }
                }
            }
            // DXGIGetDebugInterface1 for Surface
            if by_id && (o.k73.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::dxgi_get_debug_interface1(&o.api, drawn.draw::<u32>(), &directx_graphics_infrastructure::constants::IID_IDXGI_SURFACE2);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::Surface(p0)) = answer {
                    if o.k73.is_none() {
                        o.k73 = Some(p0);
                    }
                }
            }
            // DXGIGetDebugInterface1 for SwapChain
            if by_id && (o.k74.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::dxgi_get_debug_interface1(&o.api, drawn.draw::<u32>(), &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN4);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChain(p0)) = answer
                {
                    if o.k74.is_none() {
                        o.k74 = Some(p0);
                    }
                }
            }
            // DXGIGetDebugInterface1 for SwapChainMedia
            if by_id && (o.k75.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::dxgi_get_debug_interface1(&o.api, drawn.draw::<u32>(), &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) =
                    answer
                {
                    if o.k75.is_none() {
                        o.k75 = Some(p0);
                    }
                }
            }
            // DXGIGetDebugInterface1 for GraphicsAnalysis
            if by_id && (o.k76.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::dxgi_get_debug_interface1(&o.api, drawn.draw::<u32>(), &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS);
                        answer.ok()
                    })
                };
                if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) =
                    answer
                {
                    if o.k76.is_none() {
                        o.k76 = Some(p0);
                    }
                }
            }
            if o.kinds_held() == before {
                break;
            }
        }
    }

    // IDXGIAdapter::EnumOutputs, a second time
    if o.s70.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k61.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Adapter::enum_outputs(
                    this,
                    drawn.draw::<u32>(),
                );
                answer.ok()
            })
        };
        if let Some(p0) = answer {
            o.s70 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::OUTPUT_KIND,
                "IDXGIAdapter::EnumOutputs",
            ));
        }
    }
    // IDXGIFactory6::EnumAdapterByGpuPreference for Debug, a second time
    if o.s62.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
            o.s62 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::DEBUG_KIND,
                "IDXGIFactory6::EnumAdapterByGpuPreference for Debug",
            ));
        }
    }
    // IDXGIFactory6::EnumAdapterByGpuPreference for Device, a second time
    if o.s64.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
            o.s64 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::DEVICE_KIND,
                "IDXGIFactory6::EnumAdapterByGpuPreference for Device",
            ));
        }
    }
    // IDXGIFactory6::EnumAdapterByGpuPreference for DisplayControl, a second time
    if o.s65.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) = answer {
            o.s65 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                "IDXGIFactory6::EnumAdapterByGpuPreference for DisplayControl",
            ));
        }
    }
    // IDXGIFactory6::EnumAdapterByGpuPreference for Factory, a second time
    if o.s66.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
            o.s66 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::FACTORY_KIND,
                "IDXGIFactory6::EnumAdapterByGpuPreference for Factory",
            ));
        }
    }
    // IDXGIFactory6::EnumAdapterByGpuPreference for FactoryMedia, a second time
    if o.s67.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) = answer {
            o.s67 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                "IDXGIFactory6::EnumAdapterByGpuPreference for FactoryMedia",
            ));
        }
    }
    // IDXGIFactory6::EnumAdapterByGpuPreference for InfoQueue, a second time
    if o.s68.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer {
            o.s68 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                "IDXGIFactory6::EnumAdapterByGpuPreference for InfoQueue",
            ));
        }
    }
    // IDXGIFactory6::EnumAdapterByGpuPreference for KeyedMutex, a second time
    if o.s69.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer {
            o.s69 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                "IDXGIFactory6::EnumAdapterByGpuPreference for KeyedMutex",
            ));
        }
    }
    // IDXGIFactory6::EnumAdapterByGpuPreference for OutputDuplication, a second time
    if o.s71.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) = answer
        {
            o.s71 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                "IDXGIFactory6::EnumAdapterByGpuPreference for OutputDuplication",
            ));
        }
    }
    // IDXGIFactory6::EnumAdapterByGpuPreference for Resource, a second time
    if o.s72.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
            o.s72 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::RESOURCE_KIND,
                "IDXGIFactory6::EnumAdapterByGpuPreference for Resource",
            ));
        }
    }
    // IDXGIFactory6::EnumAdapterByGpuPreference for SwapChainMedia, a second time
    if o.s75.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) = answer {
            o.s75 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                "IDXGIFactory6::EnumAdapterByGpuPreference for SwapChainMedia",
            ));
        }
    }
    // IDXGIFactory6::EnumAdapterByGpuPreference for GraphicsAnalysis, a second time
    if o.s76.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) = answer {
            o.s76 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                "IDXGIFactory6::EnumAdapterByGpuPreference for GraphicsAnalysis",
            ));
        }
    }
    // IDXGIFactory4::EnumWarpAdapter for Debug, a second time
    if o.s62.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                    this,
                    &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1,
                );
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
            o.s62 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::DEBUG_KIND,
                "IDXGIFactory4::EnumWarpAdapter for Debug",
            ));
        }
    }
    // IDXGIFactory4::EnumWarpAdapter for Device, a second time
    if o.s64.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                    this,
                    &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4,
                );
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
            o.s64 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::DEVICE_KIND,
                "IDXGIFactory4::EnumWarpAdapter for Device",
            ));
        }
    }
    // IDXGIFactory4::EnumWarpAdapter for DisplayControl, a second time
    if o.s65.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                    this,
                    &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL,
                );
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) = answer {
            o.s65 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                "IDXGIFactory4::EnumWarpAdapter for DisplayControl",
            ));
        }
    }
    // IDXGIFactory4::EnumWarpAdapter for Factory, a second time
    if o.s66.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                    this,
                    &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7,
                );
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
            o.s66 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::FACTORY_KIND,
                "IDXGIFactory4::EnumWarpAdapter for Factory",
            ));
        }
    }
    // IDXGIFactory4::EnumWarpAdapter for FactoryMedia, a second time
    if o.s67.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                    this,
                    &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA,
                );
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) = answer {
            o.s67 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                "IDXGIFactory4::EnumWarpAdapter for FactoryMedia",
            ));
        }
    }
    // IDXGIFactory4::EnumWarpAdapter for InfoQueue, a second time
    if o.s68.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                    this,
                    &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer {
            o.s68 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                "IDXGIFactory4::EnumWarpAdapter for InfoQueue",
            ));
        }
    }
    // IDXGIFactory4::EnumWarpAdapter for KeyedMutex, a second time
    if o.s69.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                    this,
                    &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX,
                );
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer {
            o.s69 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                "IDXGIFactory4::EnumWarpAdapter for KeyedMutex",
            ));
        }
    }
    // IDXGIFactory4::EnumWarpAdapter for OutputDuplication, a second time
    if o.s71.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                    this,
                    &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION,
                );
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) = answer
        {
            o.s71 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                "IDXGIFactory4::EnumWarpAdapter for OutputDuplication",
            ));
        }
    }
    // IDXGIFactory4::EnumWarpAdapter for Resource, a second time
    if o.s72.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                    this,
                    &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1,
                );
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
            o.s72 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::RESOURCE_KIND,
                "IDXGIFactory4::EnumWarpAdapter for Resource",
            ));
        }
    }
    // IDXGIFactory4::EnumWarpAdapter for SwapChainMedia, a second time
    if o.s75.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                    this,
                    &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA,
                );
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) = answer {
            o.s75 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                "IDXGIFactory4::EnumWarpAdapter for SwapChainMedia",
            ));
        }
    }
    // IDXGIFactory4::EnumWarpAdapter for GraphicsAnalysis, a second time
    if o.s76.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                    this,
                    &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS,
                );
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) = answer {
            o.s76 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                "IDXGIFactory4::EnumWarpAdapter for GraphicsAnalysis",
            ));
        }
    }
    // IDXGIFactory2::CreateSwapChainForHwnd, a second time
    if o.s74.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = (if let Some(x) = o.k61.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
                } else if let Some(x) = o.k62.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
                } else if let Some(x) = o.k63.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
                } else if let Some(x) = o.k64.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Device(x))
                } else if let Some(x) = o.k65.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                        x,
                    ))
                } else if let Some(x) = o.k66.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
                } else if let Some(x) = o.k67.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
                } else if let Some(x) = o.k68.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
                } else if let Some(x) = o.k69.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
                } else if let Some(x) = o.k70.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Output(x))
                } else if let Some(x) = o.k71.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
                } else if let Some(x) = o.k72.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
                } else if let Some(x) = o.k73.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
                } else if let Some(x) = o.k74.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
                } else if let Some(x) = o.k75.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                        x,
                    ))
                } else if let Some(x) = o.k76.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
                } else {
                    None
                }) else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory2::create_swap_chain_for_hwnd(this, v1, component_object_model::structures::Hwnd(drawn.draw()), &directx_graphics_infrastructure::structures::SwapChainDesc1 { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, stereo: true, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, buffer_usage: directx_graphics_infrastructure::enumerations::DXGI_USAGE_SHADER_INPUT, buffer_count: drawn.draw::<u32>(), scaling: directx_graphics_infrastructure::enumerations::DXGI_SCALING_NONE, swap_effect: directx_graphics_infrastructure::enumerations::DXGI_SWAP_EFFECT_SEQUENTIAL, alpha_mode: directx_graphics_infrastructure::enumerations::DXGI_ALPHA_MODE_PREMULTIPLIED, flags: drawn.draw::<u32>() }, Some(&directx_graphics_infrastructure::structures::SwapChainFullscreenDesc { refresh_rate: directx_graphics_infrastructure::structures::Rational { numerator: drawn.draw::<u32>(), denominator: drawn.draw::<u32>() }, scanline_ordering: directx_graphics_infrastructure::enumerations::DXGI_MODE_SCANLINE_ORDER_PROGRESSIVE, scaling: directx_graphics_infrastructure::enumerations::DXGI_MODE_SCALING_CENTERED, windowed: true }), o.k70.as_ref());
                answer.ok()
            })
        };
        if let Some(p0) = answer {
            o.s74 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                "IDXGIFactory2::CreateSwapChainForHwnd",
            ));
        }
    }
    // IDXGIFactory2::CreateSwapChainForCoreWindow, a second time
    if o.s74.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = (if let Some(x) = o.k61.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
                } else if let Some(x) = o.k62.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
                } else if let Some(x) = o.k63.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
                } else if let Some(x) = o.k64.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Device(x))
                } else if let Some(x) = o.k65.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                        x,
                    ))
                } else if let Some(x) = o.k66.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
                } else if let Some(x) = o.k67.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
                } else if let Some(x) = o.k68.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
                } else if let Some(x) = o.k69.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
                } else if let Some(x) = o.k70.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Output(x))
                } else if let Some(x) = o.k71.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
                } else if let Some(x) = o.k72.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
                } else if let Some(x) = o.k73.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
                } else if let Some(x) = o.k74.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
                } else if let Some(x) = o.k75.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                        x,
                    ))
                } else if let Some(x) = o.k76.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
                } else {
                    None
                }) else {
                    return Default::default();
                };
                let Some(v2) = (if let Some(x) = o.k61.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
                } else if let Some(x) = o.k62.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
                } else if let Some(x) = o.k63.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
                } else if let Some(x) = o.k64.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Device(x))
                } else if let Some(x) = o.k65.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                        x,
                    ))
                } else if let Some(x) = o.k66.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
                } else if let Some(x) = o.k67.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
                } else if let Some(x) = o.k68.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
                } else if let Some(x) = o.k69.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
                } else if let Some(x) = o.k70.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Output(x))
                } else if let Some(x) = o.k71.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
                } else if let Some(x) = o.k72.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
                } else if let Some(x) = o.k73.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
                } else if let Some(x) = o.k74.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
                } else if let Some(x) = o.k75.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                        x,
                    ))
                } else if let Some(x) = o.k76.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
                } else {
                    None
                }) else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory2::create_swap_chain_for_core_window(this, v1, v2, &directx_graphics_infrastructure::structures::SwapChainDesc1 { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, stereo: true, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, buffer_usage: directx_graphics_infrastructure::enumerations::DXGI_USAGE_SHADER_INPUT, buffer_count: drawn.draw::<u32>(), scaling: directx_graphics_infrastructure::enumerations::DXGI_SCALING_NONE, swap_effect: directx_graphics_infrastructure::enumerations::DXGI_SWAP_EFFECT_SEQUENTIAL, alpha_mode: directx_graphics_infrastructure::enumerations::DXGI_ALPHA_MODE_PREMULTIPLIED, flags: drawn.draw::<u32>() }, o.k70.as_ref());
                answer.ok()
            })
        };
        if let Some(p0) = answer {
            o.s74 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                "IDXGIFactory2::CreateSwapChainForCoreWindow",
            ));
        }
    }
    // IDXGIFactory2::CreateSwapChainForComposition, a second time
    if o.s74.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = (if let Some(x) = o.k61.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
                } else if let Some(x) = o.k62.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
                } else if let Some(x) = o.k63.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
                } else if let Some(x) = o.k64.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Device(x))
                } else if let Some(x) = o.k65.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                        x,
                    ))
                } else if let Some(x) = o.k66.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
                } else if let Some(x) = o.k67.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
                } else if let Some(x) = o.k68.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
                } else if let Some(x) = o.k69.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
                } else if let Some(x) = o.k70.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Output(x))
                } else if let Some(x) = o.k71.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
                } else if let Some(x) = o.k72.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
                } else if let Some(x) = o.k73.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
                } else if let Some(x) = o.k74.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
                } else if let Some(x) = o.k75.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                        x,
                    ))
                } else if let Some(x) = o.k76.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
                } else {
                    None
                }) else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory2::create_swap_chain_for_composition(this, v1, &directx_graphics_infrastructure::structures::SwapChainDesc1 { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, stereo: true, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, buffer_usage: directx_graphics_infrastructure::enumerations::DXGI_USAGE_SHADER_INPUT, buffer_count: drawn.draw::<u32>(), scaling: directx_graphics_infrastructure::enumerations::DXGI_SCALING_NONE, swap_effect: directx_graphics_infrastructure::enumerations::DXGI_SWAP_EFFECT_SEQUENTIAL, alpha_mode: directx_graphics_infrastructure::enumerations::DXGI_ALPHA_MODE_PREMULTIPLIED, flags: drawn.draw::<u32>() }, o.k70.as_ref());
                answer.ok()
            })
        };
        if let Some(p0) = answer {
            o.s74 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                "IDXGIFactory2::CreateSwapChainForComposition",
            ));
        }
    }
    // IDXGIFactory1::EnumAdapters1, a second time
    if o.s61.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory1::enum_adapters1(
                    this,
                    drawn.draw::<u32>(),
                );
                answer.ok()
            })
        };
        if let Some(p0) = answer {
            o.s61 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::ADAPTER_KIND,
                "IDXGIFactory1::EnumAdapters1",
            ));
        }
    }
    // IDXGIFactory::EnumAdapters, a second time
    if o.s61.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory::enum_adapters(
                    this,
                    drawn.draw::<u32>(),
                );
                answer.ok()
            })
        };
        if let Some(p0) = answer {
            o.s61 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::ADAPTER_KIND,
                "IDXGIFactory::EnumAdapters",
            ));
        }
    }
    // IDXGIFactory::CreateSwapChain, a second time
    if o.s74.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k66.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = (if let Some(x) = o.k61.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
                } else if let Some(x) = o.k62.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
                } else if let Some(x) = o.k63.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
                } else if let Some(x) = o.k64.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Device(x))
                } else if let Some(x) = o.k65.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                        x,
                    ))
                } else if let Some(x) = o.k66.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
                } else if let Some(x) = o.k67.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
                } else if let Some(x) = o.k68.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
                } else if let Some(x) = o.k69.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
                } else if let Some(x) = o.k70.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Output(x))
                } else if let Some(x) = o.k71.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
                } else if let Some(x) = o.k72.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
                } else if let Some(x) = o.k73.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
                } else if let Some(x) = o.k74.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
                } else if let Some(x) = o.k75.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                        x,
                    ))
                } else if let Some(x) = o.k76.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
                } else {
                    None
                }) else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Factory::create_swap_chain(this, v1, &directx_graphics_infrastructure::structures::SwapChainDesc { buffer_desc: directx_graphics_infrastructure::structures::ModeDesc { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), refresh_rate: directx_graphics_infrastructure::structures::Rational { numerator: drawn.draw::<u32>(), denominator: drawn.draw::<u32>() }, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, scanline_ordering: directx_graphics_infrastructure::enumerations::DXGI_MODE_SCANLINE_ORDER_PROGRESSIVE, scaling: directx_graphics_infrastructure::enumerations::DXGI_MODE_SCALING_CENTERED }, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, buffer_usage: directx_graphics_infrastructure::enumerations::DXGI_USAGE_SHADER_INPUT, buffer_count: drawn.draw::<u32>(), output_window: component_object_model::structures::Hwnd(drawn.draw()), windowed: true, swap_effect: directx_graphics_infrastructure::enumerations::DXGI_SWAP_EFFECT_SEQUENTIAL, flags: drawn.draw::<u32>() });
                answer.ok()
            })
        };
        if let Some(p0) = answer {
            o.s74 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                "IDXGIFactory::CreateSwapChain",
            ));
        }
    }
    // IDXGIFactoryMedia::CreateSwapChainForCompositionSurfaceHandle, a second time
    if o.s74.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k67.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = (if let Some(x) = o.k61.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
                } else if let Some(x) = o.k62.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
                } else if let Some(x) = o.k63.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
                } else if let Some(x) = o.k64.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Device(x))
                } else if let Some(x) = o.k65.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                        x,
                    ))
                } else if let Some(x) = o.k66.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
                } else if let Some(x) = o.k67.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
                } else if let Some(x) = o.k68.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
                } else if let Some(x) = o.k69.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
                } else if let Some(x) = o.k70.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Output(x))
                } else if let Some(x) = o.k71.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
                } else if let Some(x) = o.k72.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
                } else if let Some(x) = o.k73.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
                } else if let Some(x) = o.k74.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
                } else if let Some(x) = o.k75.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                        x,
                    ))
                } else if let Some(x) = o.k76.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
                } else {
                    None
                }) else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::FactoryMedia::create_swap_chain_for_composition_surface_handle(this, v1, component_object_model::structures::Handle(drawn.draw()), &directx_graphics_infrastructure::structures::SwapChainDesc1 { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, stereo: true, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, buffer_usage: directx_graphics_infrastructure::enumerations::DXGI_USAGE_SHADER_INPUT, buffer_count: drawn.draw::<u32>(), scaling: directx_graphics_infrastructure::enumerations::DXGI_SCALING_NONE, swap_effect: directx_graphics_infrastructure::enumerations::DXGI_SWAP_EFFECT_SEQUENTIAL, alpha_mode: directx_graphics_infrastructure::enumerations::DXGI_ALPHA_MODE_PREMULTIPLIED, flags: drawn.draw::<u32>() }, o.k70.as_ref());
                answer.ok()
            })
        };
        if let Some(p0) = answer {
            o.s74 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
                "IDXGIFactoryMedia::CreateSwapChainForCompositionSurfaceHandle",
            ));
        }
    }
    // IDXGIFactoryMedia::CreateDecodeSwapChainForCompositionSurfaceHandle, a second time
    if o.s63.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k67.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = (if let Some(x) = o.k61.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
                } else if let Some(x) = o.k62.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
                } else if let Some(x) = o.k63.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
                } else if let Some(x) = o.k64.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Device(x))
                } else if let Some(x) = o.k65.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                        x,
                    ))
                } else if let Some(x) = o.k66.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
                } else if let Some(x) = o.k67.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
                } else if let Some(x) = o.k68.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
                } else if let Some(x) = o.k69.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
                } else if let Some(x) = o.k70.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Output(x))
                } else if let Some(x) = o.k71.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
                } else if let Some(x) = o.k72.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
                } else if let Some(x) = o.k73.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
                } else if let Some(x) = o.k74.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
                } else if let Some(x) = o.k75.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                        x,
                    ))
                } else if let Some(x) = o.k76.as_ref() {
                    Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
                } else {
                    None
                }) else {
                    return Default::default();
                };
                let Some(v2) = o.k72.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::FactoryMedia::create_decode_swap_chain_for_composition_surface_handle(this, v1, component_object_model::structures::Handle(drawn.draw()), &directx_graphics_infrastructure::structures::DecodeSwapChainDesc { flags: drawn.draw::<u32>() }, v2, o.k70.as_ref());
                answer.ok()
            })
        };
        if let Some(p0) = answer {
            o.s63 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
                "IDXGIFactoryMedia::CreateDecodeSwapChainForCompositionSurfaceHandle",
            ));
        }
    }
    // IDXGIResource1::CreateSubresourceSurface, a second time
    if o.s73.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k72.as_ref() else {
                    return Default::default();
                };
                let answer = directx_graphics_infrastructure::Resource1::create_subresource_surface(
                    this,
                    drawn.draw::<u32>(),
                );
                answer.ok()
            })
        };
        if let Some(p0) = answer {
            o.s73 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::SURFACE_KIND,
                "IDXGIResource1::CreateSubresourceSurface",
            ));
        }
    }
    // CreateDXGIFactory for Debug, a second time
    if o.s62.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
            o.s62 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::DEBUG_KIND,
                "CreateDXGIFactory for Debug",
            ));
        }
    }
    // CreateDXGIFactory for Device, a second time
    if o.s64.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
            o.s64 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::DEVICE_KIND,
                "CreateDXGIFactory for Device",
            ));
        }
    }
    // CreateDXGIFactory for DisplayControl, a second time
    if o.s65.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) = answer {
            o.s65 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                "CreateDXGIFactory for DisplayControl",
            ));
        }
    }
    // CreateDXGIFactory for Factory, a second time
    if o.s66.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
            o.s66 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::FACTORY_KIND,
                "CreateDXGIFactory for Factory",
            ));
        }
    }
    // CreateDXGIFactory for FactoryMedia, a second time
    if o.s67.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) = answer {
            o.s67 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                "CreateDXGIFactory for FactoryMedia",
            ));
        }
    }
    // CreateDXGIFactory for InfoQueue, a second time
    if o.s68.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer {
            o.s68 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                "CreateDXGIFactory for InfoQueue",
            ));
        }
    }
    // CreateDXGIFactory for KeyedMutex, a second time
    if o.s69.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer {
            o.s69 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                "CreateDXGIFactory for KeyedMutex",
            ));
        }
    }
    // CreateDXGIFactory for OutputDuplication, a second time
    if o.s71.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) = answer
        {
            o.s71 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                "CreateDXGIFactory for OutputDuplication",
            ));
        }
    }
    // CreateDXGIFactory for Resource, a second time
    if o.s72.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
            o.s72 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::RESOURCE_KIND,
                "CreateDXGIFactory for Resource",
            ));
        }
    }
    // CreateDXGIFactory for SwapChainMedia, a second time
    if o.s75.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) = answer {
            o.s75 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                "CreateDXGIFactory for SwapChainMedia",
            ));
        }
    }
    // CreateDXGIFactory for GraphicsAnalysis, a second time
    if o.s76.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) = answer {
            o.s76 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                "CreateDXGIFactory for GraphicsAnalysis",
            ));
        }
    }
    // CreateDXGIFactory1 for Debug, a second time
    if o.s62.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
            o.s62 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::DEBUG_KIND,
                "CreateDXGIFactory1 for Debug",
            ));
        }
    }
    // CreateDXGIFactory1 for Device, a second time
    if o.s64.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
            o.s64 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::DEVICE_KIND,
                "CreateDXGIFactory1 for Device",
            ));
        }
    }
    // CreateDXGIFactory1 for DisplayControl, a second time
    if o.s65.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) = answer {
            o.s65 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                "CreateDXGIFactory1 for DisplayControl",
            ));
        }
    }
    // CreateDXGIFactory1 for Factory, a second time
    if o.s66.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
            o.s66 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::FACTORY_KIND,
                "CreateDXGIFactory1 for Factory",
            ));
        }
    }
    // CreateDXGIFactory1 for FactoryMedia, a second time
    if o.s67.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) = answer {
            o.s67 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                "CreateDXGIFactory1 for FactoryMedia",
            ));
        }
    }
    // CreateDXGIFactory1 for InfoQueue, a second time
    if o.s68.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer {
            o.s68 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                "CreateDXGIFactory1 for InfoQueue",
            ));
        }
    }
    // CreateDXGIFactory1 for KeyedMutex, a second time
    if o.s69.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer {
            o.s69 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                "CreateDXGIFactory1 for KeyedMutex",
            ));
        }
    }
    // CreateDXGIFactory1 for OutputDuplication, a second time
    if o.s71.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) = answer
        {
            o.s71 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                "CreateDXGIFactory1 for OutputDuplication",
            ));
        }
    }
    // CreateDXGIFactory1 for Resource, a second time
    if o.s72.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
            o.s72 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::RESOURCE_KIND,
                "CreateDXGIFactory1 for Resource",
            ));
        }
    }
    // CreateDXGIFactory1 for SwapChainMedia, a second time
    if o.s75.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) = answer {
            o.s75 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                "CreateDXGIFactory1 for SwapChainMedia",
            ));
        }
    }
    // CreateDXGIFactory1 for GraphicsAnalysis, a second time
    if o.s76.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) = answer {
            o.s76 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                "CreateDXGIFactory1 for GraphicsAnalysis",
            ));
        }
    }
    // CreateDXGIFactory2 for Debug, a second time
    if o.s62.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_DEBUG1);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Debug(p0)) = answer {
            o.s62 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::DEBUG_KIND,
                "CreateDXGIFactory2 for Debug",
            ));
        }
    }
    // CreateDXGIFactory2 for Device, a second time
    if o.s64.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_DEVICE4);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Device(p0)) = answer {
            o.s64 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::DEVICE_KIND,
                "CreateDXGIFactory2 for Device",
            ));
        }
    }
    // CreateDXGIFactory2 for DisplayControl, a second time
    if o.s65.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_DISPLAY_CONTROL);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::DisplayControl(p0)) = answer {
            o.s65 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
                "CreateDXGIFactory2 for DisplayControl",
            ));
        }
    }
    // CreateDXGIFactory2 for Factory, a second time
    if o.s66.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY7);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Factory(p0)) = answer {
            o.s66 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::FACTORY_KIND,
                "CreateDXGIFactory2 for Factory",
            ));
        }
    }
    // CreateDXGIFactory2 for FactoryMedia, a second time
    if o.s67.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_FACTORY_MEDIA);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::FactoryMedia(p0)) = answer {
            o.s67 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
                "CreateDXGIFactory2 for FactoryMedia",
            ));
        }
    }
    // CreateDXGIFactory2 for InfoQueue, a second time
    if o.s68.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_INFO_QUEUE);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::InfoQueue(p0)) = answer {
            o.s68 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
                "CreateDXGIFactory2 for InfoQueue",
            ));
        }
    }
    // CreateDXGIFactory2 for KeyedMutex, a second time
    if o.s69.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_KEYED_MUTEX);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::KeyedMutex(p0)) = answer {
            o.s69 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
                "CreateDXGIFactory2 for KeyedMutex",
            ));
        }
    }
    // CreateDXGIFactory2 for OutputDuplication, a second time
    if o.s71.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_OUTPUT_DUPLICATION);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::OutputDuplication(p0)) = answer
        {
            o.s71 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
                "CreateDXGIFactory2 for OutputDuplication",
            ));
        }
    }
    // CreateDXGIFactory2 for Resource, a second time
    if o.s72.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_RESOURCE1);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::Resource(p0)) = answer {
            o.s72 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::RESOURCE_KIND,
                "CreateDXGIFactory2 for Resource",
            ));
        }
    }
    // CreateDXGIFactory2 for SwapChainMedia, a second time
    if o.s75.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_SWAP_CHAIN_MEDIA);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::SwapChainMedia(p0)) = answer {
            o.s75 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
                "CreateDXGIFactory2 for SwapChainMedia",
            ));
        }
    }
    // CreateDXGIFactory2 for GraphicsAnalysis, a second time
    if o.s76.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDX_GRAPHICS_ANALYSIS);
                answer.ok()
            })
        };
        if let Some(directx_graphics_infrastructure::UnknownObject::GraphicsAnalysis(p0)) = answer {
            o.s76 = Some(p0);
            o.seconds.push((
                directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
                "CreateDXGIFactory2 for GraphicsAnalysis",
            ));
        }
    }
    o.kinds_held()
}

/// Calls every method on every object held, and the exports, each answer checked, and notes in `answers` what each
/// method both glues carry to the implementation answered.
fn drive<A: directx_graphics_infrastructure::DirectXGraphicsInfrastructure>(
    o: &Objects<A>,
    answers: &Answers,
) -> Driven {
    let mut driven = Driven::default();
    // IDXGIAdapter4::GetDesc3 on directx_graphics_infrastructure::Adapter
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_ADAPTER4_GET_DESC3,
            directx_graphics_infrastructure::names::ADAPTER_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k61.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Adapter4::get_desc3(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_ADAPTER4_GET_DESC3,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIAdapter3::RegisterHardwareContentProtectionTeardownStatusEvent on directx_graphics_infrastructure::Adapter
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_ADAPTER3_REGISTER_HARDWARE_CONTENT_PROTECTION_TEARDOWN_STATUS_EVENT, directx_graphics_infrastructure::names::ADAPTER_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k61.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Adapter3::register_hardware_content_protection_teardown_status_event(this, component_object_model::structures::Handle(drawn.draw())); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_ADAPTER3_REGISTER_HARDWARE_CONTENT_PROTECTION_TEARDOWN_STATUS_EVENT, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIAdapter3::UnregisterHardwareContentProtectionTeardownStatus on directx_graphics_infrastructure::Adapter
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_ADAPTER3_UNREGISTER_HARDWARE_CONTENT_PROTECTION_TEARDOWN_STATUS, directx_graphics_infrastructure::names::ADAPTER_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k61.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::Adapter3::unregister_hardware_content_protection_teardown_status(this, drawn.draw::<u32>()); answers.every(format!("{call_label} -> nothing")); answer }; answers.push(format!("{} -> nothing", directx_graphics_infrastructure::names::IDXGI_ADAPTER3_UNREGISTER_HARDWARE_CONTENT_PROTECTION_TEARDOWN_STATUS)); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIAdapter3::QueryVideoMemoryInfo on directx_graphics_infrastructure::Adapter
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_ADAPTER3_QUERY_VIDEO_MEMORY_INFO,
            directx_graphics_infrastructure::names::ADAPTER_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k61.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Adapter3::query_video_memory_info(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_ADAPTER3_QUERY_VIDEO_MEMORY_INFO, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIAdapter3::SetVideoMemoryReservation on directx_graphics_infrastructure::Adapter
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_ADAPTER3_SET_VIDEO_MEMORY_RESERVATION,
            directx_graphics_infrastructure::names::ADAPTER_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k61.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Adapter3::set_video_memory_reservation(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_MEMORY_SEGMENT_GROUP_NON_LOCAL, drawn.draw::<u64>()); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_ADAPTER3_SET_VIDEO_MEMORY_RESERVATION, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIAdapter3::RegisterVideoMemoryBudgetChangeNotificationEvent on directx_graphics_infrastructure::Adapter
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_ADAPTER3_REGISTER_VIDEO_MEMORY_BUDGET_CHANGE_NOTIFICATION_EVENT, directx_graphics_infrastructure::names::ADAPTER_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k61.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Adapter3::register_video_memory_budget_change_notification_event(this, component_object_model::structures::Handle(drawn.draw())); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_ADAPTER3_REGISTER_VIDEO_MEMORY_BUDGET_CHANGE_NOTIFICATION_EVENT, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIAdapter3::UnregisterVideoMemoryBudgetChangeNotification on directx_graphics_infrastructure::Adapter
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_ADAPTER3_UNREGISTER_VIDEO_MEMORY_BUDGET_CHANGE_NOTIFICATION, directx_graphics_infrastructure::names::ADAPTER_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k61.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::Adapter3::unregister_video_memory_budget_change_notification(this, drawn.draw::<u32>()); answers.every(format!("{call_label} -> nothing")); answer }; answers.push(format!("{} -> nothing", directx_graphics_infrastructure::names::IDXGI_ADAPTER3_UNREGISTER_VIDEO_MEMORY_BUDGET_CHANGE_NOTIFICATION)); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIAdapter2::GetDesc2 on directx_graphics_infrastructure::Adapter
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_ADAPTER2_GET_DESC2,
            directx_graphics_infrastructure::names::ADAPTER_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k61.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Adapter2::get_desc2(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_ADAPTER2_GET_DESC2,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIAdapter1::GetDesc1 on directx_graphics_infrastructure::Adapter
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_ADAPTER1_GET_DESC1,
            directx_graphics_infrastructure::names::ADAPTER_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k61.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Adapter1::get_desc1(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_ADAPTER1_GET_DESC1,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIAdapter::EnumOutputs on directx_graphics_infrastructure::Adapter
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_ADAPTER_ENUM_OUTPUTS,
            directx_graphics_infrastructure::names::ADAPTER_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k61.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Adapter::enum_outputs(
                        this,
                        drawn.draw::<u32>(),
                    );
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_ADAPTER_ENUM_OUTPUTS,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIAdapter::GetDesc on directx_graphics_infrastructure::Adapter
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_ADAPTER_GET_DESC,
            directx_graphics_infrastructure::names::ADAPTER_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k61.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Adapter::get_desc(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_ADAPTER_GET_DESC,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIAdapter::CheckInterfaceSupport on directx_graphics_infrastructure::Adapter
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_ADAPTER_CHECK_INTERFACE_SUPPORT,
            directx_graphics_infrastructure::names::ADAPTER_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k61.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Adapter::check_interface_support(
                        this,
                        &component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_ADAPTER_CHECK_INTERFACE_SUPPORT,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::SetPrivateData on directx_graphics_infrastructure::Adapter
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
            directx_graphics_infrastructure::names::ADAPTER_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k61.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Object::set_private_data(
                        this,
                        &component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                        &[drawn.draw::<u8>()],
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::SetPrivateDataInterface on directx_graphics_infrastructure::Adapter
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
            directx_graphics_infrastructure::names::ADAPTER_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k61.as_ref() else {
                return Default::default();
            };
            let v1 = if let Some(x) = o.k61.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
            } else if let Some(x) = o.k62.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
            } else if let Some(x) = o.k63.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
            } else if let Some(x) = o.k64.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Device(x))
            } else if let Some(x) = o.k65.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                    x,
                ))
            } else if let Some(x) = o.k66.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
            } else if let Some(x) = o.k67.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
            } else if let Some(x) = o.k68.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
            } else if let Some(x) = o.k69.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
            } else if let Some(x) = o.k70.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Output(x))
            } else if let Some(x) = o.k71.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
            } else if let Some(x) = o.k72.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
            } else if let Some(x) = o.k73.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
            } else if let Some(x) = o.k74.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
            } else if let Some(x) = o.k75.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                    x,
                ))
            } else if let Some(x) = o.k76.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
            } else {
                None
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Object::set_private_data_interface(
                            this,
                            &component_object_model::structures::Guid {
                                data1: drawn.draw::<u32>(),
                                data2: drawn.draw::<u16>(),
                                data3: drawn.draw::<u16>(),
                                data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                            },
                            v1,
                        );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::GetPrivateData on directx_graphics_infrastructure::Adapter
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
            directx_graphics_infrastructure::names::ADAPTER_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k61.as_ref() else {
                return Default::default();
            };
            let mut lent1 = bytes();
            let mut lent1_writer = MemoryWriter::new();
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Object::get_private_data(
                    this,
                    &component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    Some(component_object_model::structures::HeldBytesMut {
                        bytes: &mut lent1,
                        memory_writer: &mut lent1_writer,
                    }),
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::GetParent on directx_graphics_infrastructure::Adapter
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
            directx_graphics_infrastructure::names::ADAPTER_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k61.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Object::get_parent(
                        this,
                        &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                    );
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDebug1::EnableLeakTrackingForThread on directx_graphics_infrastructure::Debug
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEBUG1_ENABLE_LEAK_TRACKING_FOR_THREAD,
            directx_graphics_infrastructure::names::DEBUG_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k62.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::Debug1::enable_leak_tracking_for_thread(this); answers.every(format!("{call_label} -> nothing")); answer }; answers.push(format!("{} -> nothing", directx_graphics_infrastructure::names::IDXGI_DEBUG1_ENABLE_LEAK_TRACKING_FOR_THREAD)); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDebug1::DisableLeakTrackingForThread on directx_graphics_infrastructure::Debug
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEBUG1_DISABLE_LEAK_TRACKING_FOR_THREAD,
            directx_graphics_infrastructure::names::DEBUG_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k62.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::Debug1::disable_leak_tracking_for_thread(this); answers.every(format!("{call_label} -> nothing")); answer }; answers.push(format!("{} -> nothing", directx_graphics_infrastructure::names::IDXGI_DEBUG1_DISABLE_LEAK_TRACKING_FOR_THREAD)); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDebug1::IsLeakTrackingEnabledForThread on directx_graphics_infrastructure::Debug
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_DEBUG1_IS_LEAK_TRACKING_ENABLED_FOR_THREAD, directx_graphics_infrastructure::names::DEBUG_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k62.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::Debug1::is_leak_tracking_enabled_for_thread(this); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_DEBUG1_IS_LEAK_TRACKING_ENABLED_FOR_THREAD, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDebug::ReportLiveObjects on directx_graphics_infrastructure::Debug
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEBUG_REPORT_LIVE_OBJECTS,
            directx_graphics_infrastructure::names::DEBUG_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k62.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Debug::report_live_objects(
                        this,
                        component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                        directx_graphics_infrastructure::enumerations::DXGI_DEBUG_RLO_SUMMARY,
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DEBUG_REPORT_LIVE_OBJECTS,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDecodeSwapChain::PresentBuffer on directx_graphics_infrastructure::DecodeSwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_PRESENT_BUFFER,
            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k63.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::DecodeSwapChain::present_buffer(
                        this,
                        drawn.draw::<u32>(),
                        drawn.draw::<u32>(),
                        directx_graphics_infrastructure::enumerations::DXGI_PRESENT_TEST,
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_PRESENT_BUFFER,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDecodeSwapChain::SetSourceRect on directx_graphics_infrastructure::DecodeSwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_SOURCE_RECT,
            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k63.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::DecodeSwapChain::set_source_rect(
                        this,
                        &component_object_model::structures::Rect {
                            left: drawn.draw::<i32>(),
                            top: drawn.draw::<i32>(),
                            right: drawn.draw::<i32>(),
                            bottom: drawn.draw::<i32>(),
                        },
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_SOURCE_RECT,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDecodeSwapChain::SetTargetRect on directx_graphics_infrastructure::DecodeSwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_TARGET_RECT,
            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k63.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::DecodeSwapChain::set_target_rect(
                        this,
                        &component_object_model::structures::Rect {
                            left: drawn.draw::<i32>(),
                            top: drawn.draw::<i32>(),
                            right: drawn.draw::<i32>(),
                            bottom: drawn.draw::<i32>(),
                        },
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_TARGET_RECT,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDecodeSwapChain::SetDestSize on directx_graphics_infrastructure::DecodeSwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_DEST_SIZE,
            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k63.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::DecodeSwapChain::set_dest_size(
                        this,
                        drawn.draw::<u32>(),
                        drawn.draw::<u32>(),
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_DEST_SIZE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDecodeSwapChain::GetSourceRect on directx_graphics_infrastructure::DecodeSwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_GET_SOURCE_RECT,
            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k63.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::DecodeSwapChain::get_source_rect(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_GET_SOURCE_RECT,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDecodeSwapChain::GetTargetRect on directx_graphics_infrastructure::DecodeSwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_GET_TARGET_RECT,
            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k63.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::DecodeSwapChain::get_target_rect(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_GET_TARGET_RECT,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDecodeSwapChain::GetDestSize on directx_graphics_infrastructure::DecodeSwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_GET_DEST_SIZE,
            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k63.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::DecodeSwapChain::get_dest_size(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_GET_DEST_SIZE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDecodeSwapChain::SetColorSpace on directx_graphics_infrastructure::DecodeSwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_COLOR_SPACE,
            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k63.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::DecodeSwapChain::set_color_space(this, directx_graphics_infrastructure::enumerations::DXGI_MULTIPLANE_OVERLAY_YCBCR_FLAG_NOMINAL_RANGE); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_SET_COLOR_SPACE, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDecodeSwapChain::GetColorSpace on directx_graphics_infrastructure::DecodeSwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_GET_COLOR_SPACE,
            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k63.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::DecodeSwapChain::get_color_space(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DECODE_SWAP_CHAIN_GET_COLOR_SPACE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDevice4::OfferResources1 on directx_graphics_infrastructure::Device
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEVICE4_OFFER_RESOURCES1,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Device4::offer_resources1(
                    this,
                    &[o.k72.as_ref()],
                    directx_graphics_infrastructure::enumerations::DXGI_OFFER_RESOURCE_PRIORITY_LOW,
                    drawn.draw::<u32>(),
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDevice4::OfferResources1 on directx_graphics_infrastructure::Device with every object element and optional list none
    {
        let call_label = format!(
            "{} on {} with every object element and optional list none",
            directx_graphics_infrastructure::names::IDXGI_DEVICE4_OFFER_RESOURCES1,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Device4::offer_resources1(
                    this,
                    &[None],
                    directx_graphics_infrastructure::enumerations::DXGI_OFFER_RESOURCE_PRIORITY_LOW,
                    drawn.draw::<u32>(),
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDevice4::ReclaimResources1 on directx_graphics_infrastructure::Device
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEVICE4_RECLAIM_RESOURCES1,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Device4::reclaim_resources1(
                    this,
                    &[o.k72.as_ref()],
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDevice4::ReclaimResources1 on directx_graphics_infrastructure::Device with every object element and optional list none
    {
        let call_label = format!(
            "{} on {} with every object element and optional list none",
            directx_graphics_infrastructure::names::IDXGI_DEVICE4_RECLAIM_RESOURCES1,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer =
                    directx_graphics_infrastructure::Device4::reclaim_resources1(this, &[None]);
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDevice3::Trim on directx_graphics_infrastructure::Device
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEVICE3_TRIM,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = directx_graphics_infrastructure::Device3::trim(this);
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    directx_graphics_infrastructure::names::IDXGI_DEVICE3_TRIM
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDevice2::OfferResources on directx_graphics_infrastructure::Device
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEVICE2_OFFER_RESOURCES,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Device2::offer_resources(
                    this,
                    &[o.k72.as_ref()],
                    directx_graphics_infrastructure::enumerations::DXGI_OFFER_RESOURCE_PRIORITY_LOW,
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDevice2::OfferResources on directx_graphics_infrastructure::Device with every object element and optional list none
    {
        let call_label = format!(
            "{} on {} with every object element and optional list none",
            directx_graphics_infrastructure::names::IDXGI_DEVICE2_OFFER_RESOURCES,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Device2::offer_resources(
                    this,
                    &[None],
                    directx_graphics_infrastructure::enumerations::DXGI_OFFER_RESOURCE_PRIORITY_LOW,
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDevice2::ReclaimResources on directx_graphics_infrastructure::Device
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEVICE2_RECLAIM_RESOURCES,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Device2::reclaim_resources(
                    this,
                    &[o.k72.as_ref()],
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDevice2::ReclaimResources on directx_graphics_infrastructure::Device with every object element and optional list none
    {
        let call_label = format!(
            "{} on {} with every object element and optional list none",
            directx_graphics_infrastructure::names::IDXGI_DEVICE2_RECLAIM_RESOURCES,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer =
                    directx_graphics_infrastructure::Device2::reclaim_resources(this, &[None]);
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDevice2::EnqueueSetEvent on directx_graphics_infrastructure::Device
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEVICE2_ENQUEUE_SET_EVENT,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Device2::enqueue_set_event(
                        this,
                        component_object_model::structures::Handle(drawn.draw()),
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DEVICE2_ENQUEUE_SET_EVENT,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDevice1::SetMaximumFrameLatency on directx_graphics_infrastructure::Device
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEVICE1_SET_MAXIMUM_FRAME_LATENCY,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Device1::set_maximum_frame_latency(
                            this,
                            drawn.draw::<u32>(),
                        );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DEVICE1_SET_MAXIMUM_FRAME_LATENCY,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDevice1::GetMaximumFrameLatency on directx_graphics_infrastructure::Device
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEVICE1_GET_MAXIMUM_FRAME_LATENCY,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Device1::get_maximum_frame_latency(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DEVICE1_GET_MAXIMUM_FRAME_LATENCY,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDevice::GetAdapter on directx_graphics_infrastructure::Device
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEVICE_GET_ADAPTER,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Device::get_adapter(this);
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DEVICE_GET_ADAPTER,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDevice::CreateSurface on directx_graphics_infrastructure::Device
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEVICE_CREATE_SURFACE,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k64.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Device::create_surface(this, &directx_graphics_infrastructure::structures::SurfaceDesc { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() } }, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_USAGE_SHADER_INPUT, Some(&directx_graphics_infrastructure::structures::SharedResource { handle: component_object_model::structures::Handle(drawn.draw()) })); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok(list(v0.iter().map(|v00| match v00 { Some(v000) => some(AN_OBJECT.to_string()), None => NONE.to_string() }).collect())), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_DEVICE_CREATE_SURFACE, match &answer { Ok(v0) => ok(list(v0.iter().map(|v00| match v00 { Some(v000) => some(AN_OBJECT.to_string()), None => NONE.to_string() }).collect())), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDevice::QueryResourceResidency on directx_graphics_infrastructure::Device
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEVICE_QUERY_RESOURCE_RESIDENCY,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Device::query_resource_residency(
                    this,
                    &[if let Some(x) = o.k61.as_ref() {
                        Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
                    } else if let Some(x) = o.k62.as_ref() {
                        Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
                    } else if let Some(x) = o.k63.as_ref() {
                        Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
                    } else if let Some(x) = o.k64.as_ref() {
                        Some(directx_graphics_infrastructure::UnknownRef::Device(x))
                    } else if let Some(x) = o.k65.as_ref() {
                        Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                            x,
                        ))
                    } else if let Some(x) = o.k66.as_ref() {
                        Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
                    } else if let Some(x) = o.k67.as_ref() {
                        Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
                    } else if let Some(x) = o.k68.as_ref() {
                        Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
                    } else if let Some(x) = o.k69.as_ref() {
                        Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
                    } else if let Some(x) = o.k70.as_ref() {
                        Some(directx_graphics_infrastructure::UnknownRef::Output(x))
                    } else if let Some(x) = o.k71.as_ref() {
                        Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
                    } else if let Some(x) = o.k72.as_ref() {
                        Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
                    } else if let Some(x) = o.k73.as_ref() {
                        Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
                    } else if let Some(x) = o.k74.as_ref() {
                        Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
                    } else if let Some(x) = o.k75.as_ref() {
                        Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                            x,
                        ))
                    } else if let Some(x) = o.k76.as_ref() {
                        Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
                    } else {
                        None
                    }],
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDevice::SetGPUThreadPriority on directx_graphics_infrastructure::Device
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEVICE_SET_GPU_THREAD_PRIORITY,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Device::set_gpu_thread_priority(
                        this,
                        drawn.draw::<i32>(),
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DEVICE_SET_GPU_THREAD_PRIORITY,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDevice::GetGPUThreadPriority on directx_graphics_infrastructure::Device
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEVICE_GET_GPU_THREAD_PRIORITY,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Device::get_gpu_thread_priority(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DEVICE_GET_GPU_THREAD_PRIORITY,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::SetPrivateData on directx_graphics_infrastructure::Device
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Object::set_private_data(
                        this,
                        &component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                        &[drawn.draw::<u8>()],
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::SetPrivateDataInterface on directx_graphics_infrastructure::Device
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            let v1 = if let Some(x) = o.k61.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
            } else if let Some(x) = o.k62.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
            } else if let Some(x) = o.k63.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
            } else if let Some(x) = o.k64.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Device(x))
            } else if let Some(x) = o.k65.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                    x,
                ))
            } else if let Some(x) = o.k66.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
            } else if let Some(x) = o.k67.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
            } else if let Some(x) = o.k68.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
            } else if let Some(x) = o.k69.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
            } else if let Some(x) = o.k70.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Output(x))
            } else if let Some(x) = o.k71.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
            } else if let Some(x) = o.k72.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
            } else if let Some(x) = o.k73.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
            } else if let Some(x) = o.k74.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
            } else if let Some(x) = o.k75.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                    x,
                ))
            } else if let Some(x) = o.k76.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
            } else {
                None
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Object::set_private_data_interface(
                            this,
                            &component_object_model::structures::Guid {
                                data1: drawn.draw::<u32>(),
                                data2: drawn.draw::<u16>(),
                                data3: drawn.draw::<u16>(),
                                data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                            },
                            v1,
                        );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::GetPrivateData on directx_graphics_infrastructure::Device
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            let mut lent1 = bytes();
            let mut lent1_writer = MemoryWriter::new();
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Object::get_private_data(
                    this,
                    &component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    Some(component_object_model::structures::HeldBytesMut {
                        bytes: &mut lent1,
                        memory_writer: &mut lent1_writer,
                    }),
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::GetParent on directx_graphics_infrastructure::Device
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
            directx_graphics_infrastructure::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Object::get_parent(
                        this,
                        &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                    );
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDisplayControl::IsStereoEnabled on directx_graphics_infrastructure::DisplayControl
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DISPLAY_CONTROL_IS_STEREO_ENABLED,
            directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k65.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::DisplayControl::is_stereo_enabled(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DISPLAY_CONTROL_IS_STEREO_ENABLED,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDisplayControl::SetStereoEnabled on directx_graphics_infrastructure::DisplayControl
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DISPLAY_CONTROL_SET_STEREO_ENABLED,
            directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k65.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::DisplayControl::set_stereo_enabled(this, true); answers.every(format!("{call_label} -> nothing")); answer }; answers.push(format!("{} -> nothing", directx_graphics_infrastructure::names::IDXGI_DISPLAY_CONTROL_SET_STEREO_ENABLED)); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory7::RegisterAdaptersChangedEvent on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY7_REGISTER_ADAPTERS_CHANGED_EVENT,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k66.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Factory7::register_adapters_changed_event(this, component_object_model::structures::Handle(drawn.draw())); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_FACTORY7_REGISTER_ADAPTERS_CHANGED_EVENT, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory7::UnregisterAdaptersChangedEvent on directx_graphics_infrastructure::Factory
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_FACTORY7_UNREGISTER_ADAPTERS_CHANGED_EVENT, directx_graphics_infrastructure::names::FACTORY_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k66.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Factory7::unregister_adapters_changed_event(this, drawn.draw::<u32>()); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_FACTORY7_UNREGISTER_ADAPTERS_CHANGED_EVENT, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory6::EnumAdapterByGpuPreference on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY6_ENUM_ADAPTER_BY_GPU_PREFERENCE,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k66.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Factory6::enum_adapter_by_gpu_preference(this, drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_GPU_PREFERENCE_MINIMUM_POWER, &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_FACTORY6_ENUM_ADAPTER_BY_GPU_PREFERENCE, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory5::CheckFeatureSupport on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY5_CHECK_FEATURE_SUPPORT,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k66.as_ref() else {
                return Default::default();
            };
            let mut lent1 = bytes();
            let mut lent1_writer = MemoryWriter::new();
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Factory5::check_feature_support(
                        this,
                        directx_graphics_infrastructure::enumerations::Feature(1),
                        component_object_model::structures::HeldBytesMut {
                            bytes: &mut lent1,
                            memory_writer: &mut lent1_writer,
                        },
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_FACTORY5_CHECK_FEATURE_SUPPORT,
                    format!("{:?}", &answer)
                ));
                answers.bytes(
                    directx_graphics_infrastructure::names::IDXGI_FACTORY5_CHECK_FEATURE_SUPPORT,
                    &lent1,
                );
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory4::EnumAdapterByLuid on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY4_ENUM_ADAPTER_BY_LUID,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k66.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Factory4::enum_adapter_by_luid(
                    this,
                    component_object_model::structures::Luid {
                        low_part: drawn.draw::<u32>(),
                        high_part: drawn.draw::<i32>(),
                    },
                    &component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                );
                answers.every(format!(
                    "{call_label} -> {}",
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory4::EnumWarpAdapter on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY4_ENUM_WARP_ADAPTER,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k66.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Factory4::enum_warp_adapter(
                        this,
                        &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                    );
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_FACTORY4_ENUM_WARP_ADAPTER,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory3::GetCreationFlags on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY3_GET_CREATION_FLAGS,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k66.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Factory3::get_creation_flags(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_FACTORY3_GET_CREATION_FLAGS,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory2::IsWindowedStereoEnabled on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY2_IS_WINDOWED_STEREO_ENABLED,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k66.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::Factory2::is_windowed_stereo_enabled(this); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_FACTORY2_IS_WINDOWED_STEREO_ENABLED, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory2::CreateSwapChainForHwnd on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_HWND,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k66.as_ref() else { return Default::default(); };
        let Some(v1) = (if let Some(x) = o.k61.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Adapter(x)) } else if let Some(x) = o.k62.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Debug(x)) } else if let Some(x) = o.k63.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x)) } else if let Some(x) = o.k64.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Device(x)) } else if let Some(x) = o.k65.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(x)) } else if let Some(x) = o.k66.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Factory(x)) } else if let Some(x) = o.k67.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x)) } else if let Some(x) = o.k68.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x)) } else if let Some(x) = o.k69.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x)) } else if let Some(x) = o.k70.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Output(x)) } else if let Some(x) = o.k71.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x)) } else if let Some(x) = o.k72.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Resource(x)) } else if let Some(x) = o.k73.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Surface(x)) } else if let Some(x) = o.k74.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x)) } else if let Some(x) = o.k75.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x)) } else if let Some(x) = o.k76.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x)) } else { None }) else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Factory2::create_swap_chain_for_hwnd(this, v1, component_object_model::structures::Hwnd(drawn.draw()), &directx_graphics_infrastructure::structures::SwapChainDesc1 { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, stereo: true, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, buffer_usage: directx_graphics_infrastructure::enumerations::DXGI_USAGE_SHADER_INPUT, buffer_count: drawn.draw::<u32>(), scaling: directx_graphics_infrastructure::enumerations::DXGI_SCALING_NONE, swap_effect: directx_graphics_infrastructure::enumerations::DXGI_SWAP_EFFECT_SEQUENTIAL, alpha_mode: directx_graphics_infrastructure::enumerations::DXGI_ALPHA_MODE_PREMULTIPLIED, flags: drawn.draw::<u32>() }, Some(&directx_graphics_infrastructure::structures::SwapChainFullscreenDesc { refresh_rate: directx_graphics_infrastructure::structures::Rational { numerator: drawn.draw::<u32>(), denominator: drawn.draw::<u32>() }, scanline_ordering: directx_graphics_infrastructure::enumerations::DXGI_MODE_SCANLINE_ORDER_PROGRESSIVE, scaling: directx_graphics_infrastructure::enumerations::DXGI_MODE_SCALING_CENTERED, windowed: true }), o.s70.as_ref().or(o.k70.as_ref())); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_HWND, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory2::CreateSwapChainForCoreWindow on directx_graphics_infrastructure::Factory
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_CORE_WINDOW, directx_graphics_infrastructure::names::FACTORY_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k66.as_ref() else { return Default::default(); };
        let Some(v1) = (if let Some(x) = o.k61.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Adapter(x)) } else if let Some(x) = o.k62.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Debug(x)) } else if let Some(x) = o.k63.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x)) } else if let Some(x) = o.k64.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Device(x)) } else if let Some(x) = o.k65.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(x)) } else if let Some(x) = o.k66.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Factory(x)) } else if let Some(x) = o.k67.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x)) } else if let Some(x) = o.k68.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x)) } else if let Some(x) = o.k69.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x)) } else if let Some(x) = o.k70.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Output(x)) } else if let Some(x) = o.k71.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x)) } else if let Some(x) = o.k72.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Resource(x)) } else if let Some(x) = o.k73.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Surface(x)) } else if let Some(x) = o.k74.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x)) } else if let Some(x) = o.k75.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x)) } else if let Some(x) = o.k76.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x)) } else { None }) else { return Default::default(); };
        let Some(v2) = (if let Some(x) = o.s61.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Adapter(x)) } else if let Some(x) = o.s62.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Debug(x)) } else if let Some(x) = o.s63.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x)) } else if let Some(x) = o.s64.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Device(x)) } else if let Some(x) = o.s65.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(x)) } else if let Some(x) = o.s66.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Factory(x)) } else if let Some(x) = o.s67.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x)) } else if let Some(x) = o.s68.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x)) } else if let Some(x) = o.s69.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x)) } else if let Some(x) = o.s70.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Output(x)) } else if let Some(x) = o.s71.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x)) } else if let Some(x) = o.s72.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Resource(x)) } else if let Some(x) = o.s73.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Surface(x)) } else if let Some(x) = o.s74.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x)) } else if let Some(x) = o.s75.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x)) } else if let Some(x) = o.s76.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x)) } else if let Some(x) = o.k62.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Debug(x)) } else if let Some(x) = o.k63.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x)) } else if let Some(x) = o.k64.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Device(x)) } else if let Some(x) = o.k65.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(x)) } else if let Some(x) = o.k66.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Factory(x)) } else if let Some(x) = o.k67.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x)) } else if let Some(x) = o.k68.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x)) } else if let Some(x) = o.k69.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x)) } else if let Some(x) = o.k70.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Output(x)) } else if let Some(x) = o.k71.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x)) } else if let Some(x) = o.k72.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Resource(x)) } else if let Some(x) = o.k73.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Surface(x)) } else if let Some(x) = o.k74.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x)) } else if let Some(x) = o.k75.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x)) } else if let Some(x) = o.k76.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x)) } else if let Some(x) = o.k61.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Adapter(x)) } else { None }) else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Factory2::create_swap_chain_for_core_window(this, v1, v2, &directx_graphics_infrastructure::structures::SwapChainDesc1 { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, stereo: true, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, buffer_usage: directx_graphics_infrastructure::enumerations::DXGI_USAGE_SHADER_INPUT, buffer_count: drawn.draw::<u32>(), scaling: directx_graphics_infrastructure::enumerations::DXGI_SCALING_NONE, swap_effect: directx_graphics_infrastructure::enumerations::DXGI_SWAP_EFFECT_SEQUENTIAL, alpha_mode: directx_graphics_infrastructure::enumerations::DXGI_ALPHA_MODE_PREMULTIPLIED, flags: drawn.draw::<u32>() }, o.s70.as_ref().or(o.k70.as_ref())); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_CORE_WINDOW, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory2::GetSharedResourceAdapterLuid on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY2_GET_SHARED_RESOURCE_ADAPTER_LUID,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k66.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Factory2::get_shared_resource_adapter_luid(this, component_object_model::structures::Handle(drawn.draw())); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_FACTORY2_GET_SHARED_RESOURCE_ADAPTER_LUID, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory2::RegisterStereoStatusWindow on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_STEREO_STATUS_WINDOW,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k66.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Factory2::register_stereo_status_window(this, component_object_model::structures::Hwnd(drawn.draw()), drawn.draw::<u32>()); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_STEREO_STATUS_WINDOW, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory2::RegisterStereoStatusEvent on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_STEREO_STATUS_EVENT,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k66.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Factory2::register_stereo_status_event(this, component_object_model::structures::Handle(drawn.draw())); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_STEREO_STATUS_EVENT, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory2::UnregisterStereoStatus on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY2_UNREGISTER_STEREO_STATUS,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k66.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Factory2::unregister_stereo_status(
                            this,
                            drawn.draw::<u32>(),
                        );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    directx_graphics_infrastructure::names::IDXGI_FACTORY2_UNREGISTER_STEREO_STATUS
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory2::RegisterOcclusionStatusWindow on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_OCCLUSION_STATUS_WINDOW,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k66.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Factory2::register_occlusion_status_window(this, component_object_model::structures::Hwnd(drawn.draw()), drawn.draw::<u32>()); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_OCCLUSION_STATUS_WINDOW, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory2::RegisterOcclusionStatusEvent on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_OCCLUSION_STATUS_EVENT,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k66.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Factory2::register_occlusion_status_event(this, component_object_model::structures::Handle(drawn.draw())); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_FACTORY2_REGISTER_OCCLUSION_STATUS_EVENT, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory2::UnregisterOcclusionStatus on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY2_UNREGISTER_OCCLUSION_STATUS,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k66.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::Factory2::unregister_occlusion_status(this, drawn.draw::<u32>()); answers.every(format!("{call_label} -> nothing")); answer }; answers.push(format!("{} -> nothing", directx_graphics_infrastructure::names::IDXGI_FACTORY2_UNREGISTER_OCCLUSION_STATUS)); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory2::CreateSwapChainForComposition on directx_graphics_infrastructure::Factory
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_COMPOSITION, directx_graphics_infrastructure::names::FACTORY_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k66.as_ref() else { return Default::default(); };
        let Some(v1) = (if let Some(x) = o.k61.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Adapter(x)) } else if let Some(x) = o.k62.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Debug(x)) } else if let Some(x) = o.k63.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x)) } else if let Some(x) = o.k64.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Device(x)) } else if let Some(x) = o.k65.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(x)) } else if let Some(x) = o.k66.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Factory(x)) } else if let Some(x) = o.k67.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x)) } else if let Some(x) = o.k68.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x)) } else if let Some(x) = o.k69.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x)) } else if let Some(x) = o.k70.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Output(x)) } else if let Some(x) = o.k71.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x)) } else if let Some(x) = o.k72.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Resource(x)) } else if let Some(x) = o.k73.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Surface(x)) } else if let Some(x) = o.k74.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x)) } else if let Some(x) = o.k75.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x)) } else if let Some(x) = o.k76.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x)) } else { None }) else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Factory2::create_swap_chain_for_composition(this, v1, &directx_graphics_infrastructure::structures::SwapChainDesc1 { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, stereo: true, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, buffer_usage: directx_graphics_infrastructure::enumerations::DXGI_USAGE_SHADER_INPUT, buffer_count: drawn.draw::<u32>(), scaling: directx_graphics_infrastructure::enumerations::DXGI_SCALING_NONE, swap_effect: directx_graphics_infrastructure::enumerations::DXGI_SWAP_EFFECT_SEQUENTIAL, alpha_mode: directx_graphics_infrastructure::enumerations::DXGI_ALPHA_MODE_PREMULTIPLIED, flags: drawn.draw::<u32>() }, o.s70.as_ref().or(o.k70.as_ref())); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_FACTORY2_CREATE_SWAP_CHAIN_FOR_COMPOSITION, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory1::EnumAdapters1 on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY1_ENUM_ADAPTERS1,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k66.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Factory1::enum_adapters1(
                        this,
                        drawn.draw::<u32>(),
                    );
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_FACTORY1_ENUM_ADAPTERS1,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory1::IsCurrent on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY1_IS_CURRENT,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k66.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = directx_graphics_infrastructure::Factory1::is_current(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_FACTORY1_IS_CURRENT,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory::EnumAdapters on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY_ENUM_ADAPTERS,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k66.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Factory::enum_adapters(
                        this,
                        drawn.draw::<u32>(),
                    );
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_FACTORY_ENUM_ADAPTERS,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory::MakeWindowAssociation on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY_MAKE_WINDOW_ASSOCIATION,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k66.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Factory::make_window_association(
                        this,
                        component_object_model::structures::Hwnd(drawn.draw()),
                        directx_graphics_infrastructure::enumerations::DXGI_MWA_NO_WINDOW_CHANGES,
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_FACTORY_MAKE_WINDOW_ASSOCIATION,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory::GetWindowAssociation on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY_GET_WINDOW_ASSOCIATION,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k66.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Factory::get_window_association(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_FACTORY_GET_WINDOW_ASSOCIATION,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory::CreateSwapChain on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY_CREATE_SWAP_CHAIN,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k66.as_ref() else { return Default::default(); };
        let Some(v1) = (if let Some(x) = o.k61.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Adapter(x)) } else if let Some(x) = o.k62.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Debug(x)) } else if let Some(x) = o.k63.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x)) } else if let Some(x) = o.k64.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Device(x)) } else if let Some(x) = o.k65.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(x)) } else if let Some(x) = o.k66.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Factory(x)) } else if let Some(x) = o.k67.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x)) } else if let Some(x) = o.k68.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x)) } else if let Some(x) = o.k69.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x)) } else if let Some(x) = o.k70.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Output(x)) } else if let Some(x) = o.k71.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x)) } else if let Some(x) = o.k72.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Resource(x)) } else if let Some(x) = o.k73.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Surface(x)) } else if let Some(x) = o.k74.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x)) } else if let Some(x) = o.k75.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x)) } else if let Some(x) = o.k76.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x)) } else { None }) else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Factory::create_swap_chain(this, v1, &directx_graphics_infrastructure::structures::SwapChainDesc { buffer_desc: directx_graphics_infrastructure::structures::ModeDesc { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), refresh_rate: directx_graphics_infrastructure::structures::Rational { numerator: drawn.draw::<u32>(), denominator: drawn.draw::<u32>() }, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, scanline_ordering: directx_graphics_infrastructure::enumerations::DXGI_MODE_SCANLINE_ORDER_PROGRESSIVE, scaling: directx_graphics_infrastructure::enumerations::DXGI_MODE_SCALING_CENTERED }, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, buffer_usage: directx_graphics_infrastructure::enumerations::DXGI_USAGE_SHADER_INPUT, buffer_count: drawn.draw::<u32>(), output_window: component_object_model::structures::Hwnd(drawn.draw()), windowed: true, swap_effect: directx_graphics_infrastructure::enumerations::DXGI_SWAP_EFFECT_SEQUENTIAL, flags: drawn.draw::<u32>() }); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_FACTORY_CREATE_SWAP_CHAIN, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactory::CreateSoftwareAdapter on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_FACTORY_CREATE_SOFTWARE_ADAPTER,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k66.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Factory::create_software_adapter(
                    this,
                    component_object_model::structures::Hmodule(0),
                );
                answers.every(format!(
                    "{call_label} -> {}",
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::SetPrivateData on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k66.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Object::set_private_data(
                        this,
                        &component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                        &[drawn.draw::<u8>()],
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::SetPrivateDataInterface on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k66.as_ref() else {
                return Default::default();
            };
            let v1 = if let Some(x) = o.k61.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
            } else if let Some(x) = o.k62.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
            } else if let Some(x) = o.k63.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
            } else if let Some(x) = o.k64.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Device(x))
            } else if let Some(x) = o.k65.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                    x,
                ))
            } else if let Some(x) = o.k66.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
            } else if let Some(x) = o.k67.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
            } else if let Some(x) = o.k68.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
            } else if let Some(x) = o.k69.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
            } else if let Some(x) = o.k70.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Output(x))
            } else if let Some(x) = o.k71.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
            } else if let Some(x) = o.k72.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
            } else if let Some(x) = o.k73.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
            } else if let Some(x) = o.k74.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
            } else if let Some(x) = o.k75.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                    x,
                ))
            } else if let Some(x) = o.k76.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
            } else {
                None
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Object::set_private_data_interface(
                            this,
                            &component_object_model::structures::Guid {
                                data1: drawn.draw::<u32>(),
                                data2: drawn.draw::<u16>(),
                                data3: drawn.draw::<u16>(),
                                data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                            },
                            v1,
                        );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::GetPrivateData on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k66.as_ref() else {
                return Default::default();
            };
            let mut lent1 = bytes();
            let mut lent1_writer = MemoryWriter::new();
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Object::get_private_data(
                    this,
                    &component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    Some(component_object_model::structures::HeldBytesMut {
                        bytes: &mut lent1,
                        memory_writer: &mut lent1_writer,
                    }),
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::GetParent on directx_graphics_infrastructure::Factory
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
            directx_graphics_infrastructure::names::FACTORY_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k66.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Object::get_parent(
                        this,
                        &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                    );
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactoryMedia::CreateSwapChainForCompositionSurfaceHandle on directx_graphics_infrastructure::FactoryMedia
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_FACTORY_MEDIA_CREATE_SWAP_CHAIN_FOR_COMPOSITION_SURFACE_HANDLE, directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k67.as_ref() else { return Default::default(); };
        let Some(v1) = (if let Some(x) = o.k61.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Adapter(x)) } else if let Some(x) = o.k62.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Debug(x)) } else if let Some(x) = o.k63.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x)) } else if let Some(x) = o.k64.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Device(x)) } else if let Some(x) = o.k65.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(x)) } else if let Some(x) = o.k66.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Factory(x)) } else if let Some(x) = o.k67.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x)) } else if let Some(x) = o.k68.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x)) } else if let Some(x) = o.k69.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x)) } else if let Some(x) = o.k70.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Output(x)) } else if let Some(x) = o.k71.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x)) } else if let Some(x) = o.k72.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Resource(x)) } else if let Some(x) = o.k73.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Surface(x)) } else if let Some(x) = o.k74.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x)) } else if let Some(x) = o.k75.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x)) } else if let Some(x) = o.k76.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x)) } else { None }) else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::FactoryMedia::create_swap_chain_for_composition_surface_handle(this, v1, component_object_model::structures::Handle(drawn.draw()), &directx_graphics_infrastructure::structures::SwapChainDesc1 { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, stereo: true, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, buffer_usage: directx_graphics_infrastructure::enumerations::DXGI_USAGE_SHADER_INPUT, buffer_count: drawn.draw::<u32>(), scaling: directx_graphics_infrastructure::enumerations::DXGI_SCALING_NONE, swap_effect: directx_graphics_infrastructure::enumerations::DXGI_SWAP_EFFECT_SEQUENTIAL, alpha_mode: directx_graphics_infrastructure::enumerations::DXGI_ALPHA_MODE_PREMULTIPLIED, flags: drawn.draw::<u32>() }, o.s70.as_ref().or(o.k70.as_ref())); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_FACTORY_MEDIA_CREATE_SWAP_CHAIN_FOR_COMPOSITION_SURFACE_HANDLE, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIFactoryMedia::CreateDecodeSwapChainForCompositionSurfaceHandle on directx_graphics_infrastructure::FactoryMedia
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_FACTORY_MEDIA_CREATE_DECODE_SWAP_CHAIN_FOR_COMPOSITION_SURFACE_HANDLE, directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k67.as_ref() else { return Default::default(); };
        let Some(v1) = (if let Some(x) = o.k61.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Adapter(x)) } else if let Some(x) = o.k62.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Debug(x)) } else if let Some(x) = o.k63.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x)) } else if let Some(x) = o.k64.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Device(x)) } else if let Some(x) = o.k65.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(x)) } else if let Some(x) = o.k66.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Factory(x)) } else if let Some(x) = o.k67.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x)) } else if let Some(x) = o.k68.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x)) } else if let Some(x) = o.k69.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x)) } else if let Some(x) = o.k70.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Output(x)) } else if let Some(x) = o.k71.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x)) } else if let Some(x) = o.k72.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Resource(x)) } else if let Some(x) = o.k73.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Surface(x)) } else if let Some(x) = o.k74.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x)) } else if let Some(x) = o.k75.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x)) } else if let Some(x) = o.k76.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x)) } else { None }) else { return Default::default(); };
        let Some(v2) = o.s72.as_ref().or(o.k72.as_ref()) else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::FactoryMedia::create_decode_swap_chain_for_composition_surface_handle(this, v1, component_object_model::structures::Handle(drawn.draw()), &directx_graphics_infrastructure::structures::DecodeSwapChainDesc { flags: drawn.draw::<u32>() }, v2, o.s70.as_ref().or(o.k70.as_ref())); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_FACTORY_MEDIA_CREATE_DECODE_SWAP_CHAIN_FOR_COMPOSITION_SURFACE_HANDLE, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::SetMessageCountLimit on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_MESSAGE_COUNT_LIMIT,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::set_message_count_limit(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }, drawn.draw::<u64>()); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_MESSAGE_COUNT_LIMIT, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::ClearStoredMessages on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_CLEAR_STORED_MESSAGES,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k68.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = directx_graphics_infrastructure::InfoQueue::clear_stored_messages(
                        this,
                        component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_CLEAR_STORED_MESSAGES
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::GetMessage on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_MESSAGE,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k68.as_ref() else {
                return Default::default();
            };
            let mut lent1 = bytes();
            let mut lent1_writer = MemoryWriter::new();
            failure_is_negative({
                let answer = directx_graphics_infrastructure::InfoQueue::get_message(
                    this,
                    component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    drawn.draw::<u64>(),
                    Some(component_object_model::structures::HeldBytesMut {
                        bytes: &mut lent1,
                        memory_writer: &mut lent1_writer,
                    }),
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::GetNumStoredMessagesAllowedByRetrievalFilters on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_STORED_MESSAGES_ALLOWED_BY_RETRIEVAL_FILTERS, directx_graphics_infrastructure::names::INFO_QUEUE_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::get_num_stored_messages_allowed_by_retrieval_filters(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_STORED_MESSAGES_ALLOWED_BY_RETRIEVAL_FILTERS, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::GetNumStoredMessages on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_STORED_MESSAGES,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::get_num_stored_messages(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_STORED_MESSAGES, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::GetNumMessagesDiscardedByMessageCountLimit on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_MESSAGES_DISCARDED_BY_MESSAGE_COUNT_LIMIT, directx_graphics_infrastructure::names::INFO_QUEUE_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::get_num_messages_discarded_by_message_count_limit(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_MESSAGES_DISCARDED_BY_MESSAGE_COUNT_LIMIT, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::GetMessageCountLimit on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_MESSAGE_COUNT_LIMIT,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::get_message_count_limit(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_MESSAGE_COUNT_LIMIT, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::GetNumMessagesAllowedByStorageFilter on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_MESSAGES_ALLOWED_BY_STORAGE_FILTER, directx_graphics_infrastructure::names::INFO_QUEUE_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::get_num_messages_allowed_by_storage_filter(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_MESSAGES_ALLOWED_BY_STORAGE_FILTER, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::GetNumMessagesDeniedByStorageFilter on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_MESSAGES_DENIED_BY_STORAGE_FILTER, directx_graphics_infrastructure::names::INFO_QUEUE_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::get_num_messages_denied_by_storage_filter(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_NUM_MESSAGES_DENIED_BY_STORAGE_FILTER, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::AddStorageFilterEntries on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_STORAGE_FILTER_ENTRIES,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = directx_graphics_infrastructure::InfoQueue::add_storage_filter_entries(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }, &directx_graphics_infrastructure::structures::InfoQueueFilter { allow_list: directx_graphics_infrastructure::structures::InfoQueueFilterDesc { num_categories: drawn.draw::<u32>(), category_list: vec![directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_CATEGORY_MISCELLANEOUS], num_severities: drawn.draw::<u32>(), severity_list: vec![directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_SEVERITY_ERROR], num_i_ds: drawn.draw::<u32>(), id_list: vec![drawn.draw::<i32>()] }, deny_list: directx_graphics_infrastructure::structures::InfoQueueFilterDesc { num_categories: drawn.draw::<u32>(), category_list: vec![directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_CATEGORY_MISCELLANEOUS], num_severities: drawn.draw::<u32>(), severity_list: vec![directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_SEVERITY_ERROR], num_i_ds: drawn.draw::<u32>(), id_list: vec![drawn.draw::<i32>()] } }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer })
    });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::GetStorageFilter on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_STORAGE_FILTER,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k68.as_ref() else {
                return Default::default();
            };
            let mut lent1 = bytes();
            let mut lent1_writer = MemoryWriter::new();
            failure_is_negative({
                let answer = directx_graphics_infrastructure::InfoQueue::get_storage_filter(
                    this,
                    component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    Some(component_object_model::structures::HeldBytesMut {
                        bytes: &mut lent1,
                        memory_writer: &mut lent1_writer,
                    }),
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::ClearStorageFilter on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_CLEAR_STORAGE_FILTER,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k68.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = directx_graphics_infrastructure::InfoQueue::clear_storage_filter(
                        this,
                        component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_CLEAR_STORAGE_FILTER
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::PushEmptyStorageFilter on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_EMPTY_STORAGE_FILTER,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::push_empty_storage_filter(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_EMPTY_STORAGE_FILTER, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::PushDenyAllStorageFilter on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_DENY_ALL_STORAGE_FILTER,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::push_deny_all_storage_filter(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_DENY_ALL_STORAGE_FILTER, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::PushCopyOfStorageFilter on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_COPY_OF_STORAGE_FILTER,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::push_copy_of_storage_filter(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_COPY_OF_STORAGE_FILTER, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::PushStorageFilter on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_STORAGE_FILTER,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = directx_graphics_infrastructure::InfoQueue::push_storage_filter(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }, &directx_graphics_infrastructure::structures::InfoQueueFilter { allow_list: directx_graphics_infrastructure::structures::InfoQueueFilterDesc { num_categories: drawn.draw::<u32>(), category_list: vec![directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_CATEGORY_MISCELLANEOUS], num_severities: drawn.draw::<u32>(), severity_list: vec![directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_SEVERITY_ERROR], num_i_ds: drawn.draw::<u32>(), id_list: vec![drawn.draw::<i32>()] }, deny_list: directx_graphics_infrastructure::structures::InfoQueueFilterDesc { num_categories: drawn.draw::<u32>(), category_list: vec![directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_CATEGORY_MISCELLANEOUS], num_severities: drawn.draw::<u32>(), severity_list: vec![directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_SEVERITY_ERROR], num_i_ds: drawn.draw::<u32>(), id_list: vec![drawn.draw::<i32>()] } }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer })
    });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::PopStorageFilter on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_POP_STORAGE_FILTER,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k68.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = directx_graphics_infrastructure::InfoQueue::pop_storage_filter(
                        this,
                        component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_POP_STORAGE_FILTER
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::GetStorageFilterStackSize on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_STORAGE_FILTER_STACK_SIZE,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::get_storage_filter_stack_size(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_STORAGE_FILTER_STACK_SIZE, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::AddRetrievalFilterEntries on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_RETRIEVAL_FILTER_ENTRIES,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = directx_graphics_infrastructure::InfoQueue::add_retrieval_filter_entries(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }, &directx_graphics_infrastructure::structures::InfoQueueFilter { allow_list: directx_graphics_infrastructure::structures::InfoQueueFilterDesc { num_categories: drawn.draw::<u32>(), category_list: vec![directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_CATEGORY_MISCELLANEOUS], num_severities: drawn.draw::<u32>(), severity_list: vec![directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_SEVERITY_ERROR], num_i_ds: drawn.draw::<u32>(), id_list: vec![drawn.draw::<i32>()] }, deny_list: directx_graphics_infrastructure::structures::InfoQueueFilterDesc { num_categories: drawn.draw::<u32>(), category_list: vec![directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_CATEGORY_MISCELLANEOUS], num_severities: drawn.draw::<u32>(), severity_list: vec![directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_SEVERITY_ERROR], num_i_ds: drawn.draw::<u32>(), id_list: vec![drawn.draw::<i32>()] } }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer })
    });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::GetRetrievalFilter on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_RETRIEVAL_FILTER,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k68.as_ref() else {
                return Default::default();
            };
            let mut lent1 = bytes();
            let mut lent1_writer = MemoryWriter::new();
            failure_is_negative({
                let answer = directx_graphics_infrastructure::InfoQueue::get_retrieval_filter(
                    this,
                    component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    Some(component_object_model::structures::HeldBytesMut {
                        bytes: &mut lent1,
                        memory_writer: &mut lent1_writer,
                    }),
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::ClearRetrievalFilter on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_CLEAR_RETRIEVAL_FILTER,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k68.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = directx_graphics_infrastructure::InfoQueue::clear_retrieval_filter(
                        this,
                        component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_CLEAR_RETRIEVAL_FILTER
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::PushEmptyRetrievalFilter on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_EMPTY_RETRIEVAL_FILTER,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::push_empty_retrieval_filter(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_EMPTY_RETRIEVAL_FILTER, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::PushDenyAllRetrievalFilter on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_DENY_ALL_RETRIEVAL_FILTER,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::push_deny_all_retrieval_filter(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_DENY_ALL_RETRIEVAL_FILTER, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::PushCopyOfRetrievalFilter on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_COPY_OF_RETRIEVAL_FILTER,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::push_copy_of_retrieval_filter(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_COPY_OF_RETRIEVAL_FILTER, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::PushRetrievalFilter on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_PUSH_RETRIEVAL_FILTER,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = directx_graphics_infrastructure::InfoQueue::push_retrieval_filter(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }, &directx_graphics_infrastructure::structures::InfoQueueFilter { allow_list: directx_graphics_infrastructure::structures::InfoQueueFilterDesc { num_categories: drawn.draw::<u32>(), category_list: vec![directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_CATEGORY_MISCELLANEOUS], num_severities: drawn.draw::<u32>(), severity_list: vec![directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_SEVERITY_ERROR], num_i_ds: drawn.draw::<u32>(), id_list: vec![drawn.draw::<i32>()] }, deny_list: directx_graphics_infrastructure::structures::InfoQueueFilterDesc { num_categories: drawn.draw::<u32>(), category_list: vec![directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_CATEGORY_MISCELLANEOUS], num_severities: drawn.draw::<u32>(), severity_list: vec![directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_SEVERITY_ERROR], num_i_ds: drawn.draw::<u32>(), id_list: vec![drawn.draw::<i32>()] } }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer })
    });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::PopRetrievalFilter on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_POP_RETRIEVAL_FILTER,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k68.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = directx_graphics_infrastructure::InfoQueue::pop_retrieval_filter(
                        this,
                        component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_POP_RETRIEVAL_FILTER
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::GetRetrievalFilterStackSize on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_RETRIEVAL_FILTER_STACK_SIZE, directx_graphics_infrastructure::names::INFO_QUEUE_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::get_retrieval_filter_stack_size(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_RETRIEVAL_FILTER_STACK_SIZE, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::AddMessage on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_MESSAGE,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::add_message(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }, directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_CATEGORY_MISCELLANEOUS, directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_SEVERITY_ERROR, drawn.draw::<i32>(), c"known"); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_MESSAGE, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::AddApplicationMessage on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_APPLICATION_MESSAGE,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::add_application_message(this, directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_SEVERITY_ERROR, c"known"); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_ADD_APPLICATION_MESSAGE, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::SetBreakOnCategory on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_BREAK_ON_CATEGORY,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::set_break_on_category(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }, directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_CATEGORY_MISCELLANEOUS, false); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_BREAK_ON_CATEGORY, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::SetBreakOnSeverity on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_BREAK_ON_SEVERITY,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::set_break_on_severity(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }, directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_SEVERITY_ERROR, false); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_BREAK_ON_SEVERITY, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::SetBreakOnID on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_BREAK_ON_ID,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k68.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::InfoQueue::set_break_on_id(
                        this,
                        component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                        drawn.draw::<i32>(),
                        false,
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_BREAK_ON_ID,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::GetBreakOnCategory on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_BREAK_ON_CATEGORY,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::get_break_on_category(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }, directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_CATEGORY_MISCELLANEOUS); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_BREAK_ON_CATEGORY, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::GetBreakOnSeverity on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_BREAK_ON_SEVERITY,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k68.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::InfoQueue::get_break_on_severity(this, component_object_model::structures::Guid { data1: drawn.draw::<u32>(), data2: drawn.draw::<u16>(), data3: drawn.draw::<u16>(), data4: core::array::from_fn(|_| drawn.draw::<u8>()) }, directx_graphics_infrastructure::enumerations::DXGI_INFO_QUEUE_MESSAGE_SEVERITY_ERROR); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_BREAK_ON_SEVERITY, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::GetBreakOnID on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_BREAK_ON_ID,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k68.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = directx_graphics_infrastructure::InfoQueue::get_break_on_id(
                        this,
                        component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                        drawn.draw::<i32>(),
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_BREAK_ON_ID,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::SetMuteDebugOutput on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_MUTE_DEBUG_OUTPUT,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k68.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = directx_graphics_infrastructure::InfoQueue::set_mute_debug_output(
                        this,
                        component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                        true,
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_SET_MUTE_DEBUG_OUTPUT
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIInfoQueue::GetMuteDebugOutput on directx_graphics_infrastructure::InfoQueue
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_MUTE_DEBUG_OUTPUT,
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k68.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = directx_graphics_infrastructure::InfoQueue::get_mute_debug_output(
                        this,
                        component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_INFO_QUEUE_GET_MUTE_DEBUG_OUTPUT,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIKeyedMutex::AcquireSync on directx_graphics_infrastructure::KeyedMutex
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_KEYED_MUTEX_ACQUIRE_SYNC,
            directx_graphics_infrastructure::names::KEYED_MUTEX_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k69.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::KeyedMutex::acquire_sync(
                        this,
                        drawn.draw::<u64>(),
                        drawn.draw::<u32>(),
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_KEYED_MUTEX_ACQUIRE_SYNC,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIKeyedMutex::ReleaseSync on directx_graphics_infrastructure::KeyedMutex
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_KEYED_MUTEX_RELEASE_SYNC,
            directx_graphics_infrastructure::names::KEYED_MUTEX_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k69.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::KeyedMutex::release_sync(
                        this,
                        drawn.draw::<u64>(),
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_KEYED_MUTEX_RELEASE_SYNC,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDeviceSubObject::GetDevice on directx_graphics_infrastructure::KeyedMutex
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
            directx_graphics_infrastructure::names::KEYED_MUTEX_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k69.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                        this,
                        &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                    );
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::SetPrivateData on directx_graphics_infrastructure::KeyedMutex
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
            directx_graphics_infrastructure::names::KEYED_MUTEX_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k69.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Object::set_private_data(
                        this,
                        &component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                        &[drawn.draw::<u8>()],
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::SetPrivateDataInterface on directx_graphics_infrastructure::KeyedMutex
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
            directx_graphics_infrastructure::names::KEYED_MUTEX_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k69.as_ref() else {
                return Default::default();
            };
            let v1 = if let Some(x) = o.k61.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
            } else if let Some(x) = o.k62.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
            } else if let Some(x) = o.k63.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
            } else if let Some(x) = o.k64.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Device(x))
            } else if let Some(x) = o.k65.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                    x,
                ))
            } else if let Some(x) = o.k66.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
            } else if let Some(x) = o.k67.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
            } else if let Some(x) = o.k68.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
            } else if let Some(x) = o.k69.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
            } else if let Some(x) = o.k70.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Output(x))
            } else if let Some(x) = o.k71.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
            } else if let Some(x) = o.k72.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
            } else if let Some(x) = o.k73.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
            } else if let Some(x) = o.k74.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
            } else if let Some(x) = o.k75.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                    x,
                ))
            } else if let Some(x) = o.k76.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
            } else {
                None
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Object::set_private_data_interface(
                            this,
                            &component_object_model::structures::Guid {
                                data1: drawn.draw::<u32>(),
                                data2: drawn.draw::<u16>(),
                                data3: drawn.draw::<u16>(),
                                data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                            },
                            v1,
                        );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::GetPrivateData on directx_graphics_infrastructure::KeyedMutex
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
            directx_graphics_infrastructure::names::KEYED_MUTEX_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k69.as_ref() else {
                return Default::default();
            };
            let mut lent1 = bytes();
            let mut lent1_writer = MemoryWriter::new();
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Object::get_private_data(
                    this,
                    &component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    Some(component_object_model::structures::HeldBytesMut {
                        bytes: &mut lent1,
                        memory_writer: &mut lent1_writer,
                    }),
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::GetParent on directx_graphics_infrastructure::KeyedMutex
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
            directx_graphics_infrastructure::names::KEYED_MUTEX_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k69.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Object::get_parent(
                        this,
                        &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                    );
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput6::GetDesc1 on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT6_GET_DESC1,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k70.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Output6::get_desc1(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OUTPUT6_GET_DESC1,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput6::CheckHardwareCompositionSupport on directx_graphics_infrastructure::Output
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_OUTPUT6_CHECK_HARDWARE_COMPOSITION_SUPPORT, directx_graphics_infrastructure::names::OUTPUT_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k70.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Output6::check_hardware_composition_support(this); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_OUTPUT6_CHECK_HARDWARE_COMPOSITION_SUPPORT, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput5::DuplicateOutput1 on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT5_DUPLICATE_OUTPUT1,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k70.as_ref() else { return Default::default(); };
        let Some(v1) = (if let Some(x) = o.k61.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Adapter(x)) } else if let Some(x) = o.k62.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Debug(x)) } else if let Some(x) = o.k63.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x)) } else if let Some(x) = o.k64.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Device(x)) } else if let Some(x) = o.k65.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(x)) } else if let Some(x) = o.k66.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Factory(x)) } else if let Some(x) = o.k67.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x)) } else if let Some(x) = o.k68.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x)) } else if let Some(x) = o.k69.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x)) } else if let Some(x) = o.k70.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Output(x)) } else if let Some(x) = o.k71.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x)) } else if let Some(x) = o.k72.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Resource(x)) } else if let Some(x) = o.k73.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Surface(x)) } else if let Some(x) = o.k74.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x)) } else if let Some(x) = o.k75.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x)) } else if let Some(x) = o.k76.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x)) } else { None }) else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Output5::duplicate_output1(this, v1, drawn.draw::<u32>(), &[directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS]); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_OUTPUT5_DUPLICATE_OUTPUT1, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput4::CheckOverlayColorSpaceSupport on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT4_CHECK_OVERLAY_COLOR_SPACE_SUPPORT,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k70.as_ref() else { return Default::default(); };
        let Some(v1) = (if let Some(x) = o.k61.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Adapter(x)) } else if let Some(x) = o.k62.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Debug(x)) } else if let Some(x) = o.k63.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x)) } else if let Some(x) = o.k64.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Device(x)) } else if let Some(x) = o.k65.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(x)) } else if let Some(x) = o.k66.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Factory(x)) } else if let Some(x) = o.k67.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x)) } else if let Some(x) = o.k68.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x)) } else if let Some(x) = o.k69.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x)) } else if let Some(x) = o.k70.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Output(x)) } else if let Some(x) = o.k71.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x)) } else if let Some(x) = o.k72.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Resource(x)) } else if let Some(x) = o.k73.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Surface(x)) } else if let Some(x) = o.k74.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x)) } else if let Some(x) = o.k75.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x)) } else if let Some(x) = o.k76.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x)) } else { None }) else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Output4::check_overlay_color_space_support(this, directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, directx_graphics_infrastructure::enumerations::DXGI_COLOR_SPACE_RGB_FULL_G10_NONE_P709, v1); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_OUTPUT4_CHECK_OVERLAY_COLOR_SPACE_SUPPORT, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput3::CheckOverlaySupport on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT3_CHECK_OVERLAY_SUPPORT,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k70.as_ref() else { return Default::default(); };
        let Some(v1) = (if let Some(x) = o.k61.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Adapter(x)) } else if let Some(x) = o.k62.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Debug(x)) } else if let Some(x) = o.k63.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x)) } else if let Some(x) = o.k64.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Device(x)) } else if let Some(x) = o.k65.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(x)) } else if let Some(x) = o.k66.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Factory(x)) } else if let Some(x) = o.k67.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x)) } else if let Some(x) = o.k68.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x)) } else if let Some(x) = o.k69.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x)) } else if let Some(x) = o.k70.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Output(x)) } else if let Some(x) = o.k71.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x)) } else if let Some(x) = o.k72.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Resource(x)) } else if let Some(x) = o.k73.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Surface(x)) } else if let Some(x) = o.k74.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x)) } else if let Some(x) = o.k75.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x)) } else if let Some(x) = o.k76.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x)) } else { None }) else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Output3::check_overlay_support(this, directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, v1); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_OUTPUT3_CHECK_OVERLAY_SUPPORT, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput2::SupportsOverlays on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT2_SUPPORTS_OVERLAYS,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k70.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = directx_graphics_infrastructure::Output2::supports_overlays(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OUTPUT2_SUPPORTS_OVERLAYS,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput1::GetDisplayModeList1 on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT1_GET_DISPLAY_MODE_LIST1,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k70.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Output1::get_display_mode_list1(this, directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, directx_graphics_infrastructure::enumerations::DXGI_ENUM_MODES_INTERLACED); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_OUTPUT1_GET_DISPLAY_MODE_LIST1, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput1::FindClosestMatchingMode1 on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT1_FIND_CLOSEST_MATCHING_MODE1,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k70.as_ref() else { return Default::default(); };
        let v1 = if let Some(x) = o.k61.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Adapter(x)) } else if let Some(x) = o.k62.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Debug(x)) } else if let Some(x) = o.k63.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x)) } else if let Some(x) = o.k64.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Device(x)) } else if let Some(x) = o.k65.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(x)) } else if let Some(x) = o.k66.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Factory(x)) } else if let Some(x) = o.k67.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x)) } else if let Some(x) = o.k68.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x)) } else if let Some(x) = o.k69.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x)) } else if let Some(x) = o.k70.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Output(x)) } else if let Some(x) = o.k71.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x)) } else if let Some(x) = o.k72.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Resource(x)) } else if let Some(x) = o.k73.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Surface(x)) } else if let Some(x) = o.k74.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x)) } else if let Some(x) = o.k75.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x)) } else if let Some(x) = o.k76.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x)) } else { None };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Output1::find_closest_matching_mode1(this, &directx_graphics_infrastructure::structures::ModeDesc1 { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), refresh_rate: directx_graphics_infrastructure::structures::Rational { numerator: drawn.draw::<u32>(), denominator: drawn.draw::<u32>() }, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, scanline_ordering: directx_graphics_infrastructure::enumerations::DXGI_MODE_SCANLINE_ORDER_PROGRESSIVE, scaling: directx_graphics_infrastructure::enumerations::DXGI_MODE_SCALING_CENTERED, stereo: true }, v1); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_OUTPUT1_FIND_CLOSEST_MATCHING_MODE1, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput1::GetDisplaySurfaceData1 on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT1_GET_DISPLAY_SURFACE_DATA1,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k70.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.k72.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Output1::get_display_surface_data1(
                            this, v1,
                        );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OUTPUT1_GET_DISPLAY_SURFACE_DATA1,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput1::DuplicateOutput on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT1_DUPLICATE_OUTPUT,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k70.as_ref() else {
                return Default::default();
            };
            let Some(v1) = (if let Some(x) = o.k61.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
            } else if let Some(x) = o.k62.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
            } else if let Some(x) = o.k63.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
            } else if let Some(x) = o.k64.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Device(x))
            } else if let Some(x) = o.k65.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                    x,
                ))
            } else if let Some(x) = o.k66.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
            } else if let Some(x) = o.k67.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
            } else if let Some(x) = o.k68.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
            } else if let Some(x) = o.k69.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
            } else if let Some(x) = o.k70.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Output(x))
            } else if let Some(x) = o.k71.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
            } else if let Some(x) = o.k72.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
            } else if let Some(x) = o.k73.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
            } else if let Some(x) = o.k74.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
            } else if let Some(x) = o.k75.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                    x,
                ))
            } else if let Some(x) = o.k76.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
            } else {
                None
            }) else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Output1::duplicate_output(this, v1);
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OUTPUT1_DUPLICATE_OUTPUT,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput::GetDesc on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_DESC,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k70.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Output::get_desc(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_DESC,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput::GetDisplayModeList on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_DISPLAY_MODE_LIST,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k70.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Output::get_display_mode_list(this, directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, directx_graphics_infrastructure::enumerations::DXGI_ENUM_MODES_INTERLACED); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_DISPLAY_MODE_LIST, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput::FindClosestMatchingMode on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_FIND_CLOSEST_MATCHING_MODE,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k70.as_ref() else { return Default::default(); };
        let v1 = if let Some(x) = o.k61.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Adapter(x)) } else if let Some(x) = o.k62.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Debug(x)) } else if let Some(x) = o.k63.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x)) } else if let Some(x) = o.k64.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Device(x)) } else if let Some(x) = o.k65.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(x)) } else if let Some(x) = o.k66.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Factory(x)) } else if let Some(x) = o.k67.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x)) } else if let Some(x) = o.k68.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x)) } else if let Some(x) = o.k69.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x)) } else if let Some(x) = o.k70.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Output(x)) } else if let Some(x) = o.k71.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x)) } else if let Some(x) = o.k72.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Resource(x)) } else if let Some(x) = o.k73.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Surface(x)) } else if let Some(x) = o.k74.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x)) } else if let Some(x) = o.k75.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x)) } else if let Some(x) = o.k76.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x)) } else { None };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Output::find_closest_matching_mode(this, &directx_graphics_infrastructure::structures::ModeDesc { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), refresh_rate: directx_graphics_infrastructure::structures::Rational { numerator: drawn.draw::<u32>(), denominator: drawn.draw::<u32>() }, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, scanline_ordering: directx_graphics_infrastructure::enumerations::DXGI_MODE_SCANLINE_ORDER_PROGRESSIVE, scaling: directx_graphics_infrastructure::enumerations::DXGI_MODE_SCALING_CENTERED }, v1); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_OUTPUT_FIND_CLOSEST_MATCHING_MODE, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput::WaitForVBlank on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_WAIT_FOR_V_BLANK,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k70.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Output::wait_for_v_blank(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OUTPUT_WAIT_FOR_V_BLANK,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput::TakeOwnership on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_TAKE_OWNERSHIP,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k70.as_ref() else {
                return Default::default();
            };
            let Some(v1) = (if let Some(x) = o.k61.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
            } else if let Some(x) = o.k62.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
            } else if let Some(x) = o.k63.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
            } else if let Some(x) = o.k64.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Device(x))
            } else if let Some(x) = o.k65.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                    x,
                ))
            } else if let Some(x) = o.k66.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
            } else if let Some(x) = o.k67.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
            } else if let Some(x) = o.k68.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
            } else if let Some(x) = o.k69.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
            } else if let Some(x) = o.k70.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Output(x))
            } else if let Some(x) = o.k71.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
            } else if let Some(x) = o.k72.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
            } else if let Some(x) = o.k73.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
            } else if let Some(x) = o.k74.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
            } else if let Some(x) = o.k75.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                    x,
                ))
            } else if let Some(x) = o.k76.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
            } else {
                None
            }) else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Output::take_ownership(this, v1, true);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OUTPUT_TAKE_OWNERSHIP,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput::ReleaseOwnership on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_RELEASE_OWNERSHIP,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k70.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = directx_graphics_infrastructure::Output::release_ownership(this);
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    directx_graphics_infrastructure::names::IDXGI_OUTPUT_RELEASE_OWNERSHIP
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput::GetGammaControlCapabilities on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_GAMMA_CONTROL_CAPABILITIES,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k70.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Output::get_gamma_control_capabilities(this); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_GAMMA_CONTROL_CAPABILITIES, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput::SetGammaControl on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_SET_GAMMA_CONTROL,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k70.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Output::set_gamma_control(
                        this,
                        &directx_graphics_infrastructure::structures::GammaControl {
                            scale: directx_graphics_infrastructure::structures::Rgb {
                                red: drawn.draw_half::<f32>(),
                                green: drawn.draw_half::<f32>(),
                                blue: drawn.draw_half::<f32>(),
                            },
                            offset: directx_graphics_infrastructure::structures::Rgb {
                                red: drawn.draw_half::<f32>(),
                                green: drawn.draw_half::<f32>(),
                                blue: drawn.draw_half::<f32>(),
                            },
                            gamma_curve: core::array::from_fn(|_| {
                                directx_graphics_infrastructure::structures::Rgb {
                                    red: drawn.draw_half::<f32>(),
                                    green: drawn.draw_half::<f32>(),
                                    blue: drawn.draw_half::<f32>(),
                                }
                            }),
                        },
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OUTPUT_SET_GAMMA_CONTROL,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput::GetGammaControl on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_GAMMA_CONTROL,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k70.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Output::get_gamma_control(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_GAMMA_CONTROL,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput::SetDisplaySurface on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_SET_DISPLAY_SURFACE,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k70.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.k73.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Output::set_display_surface(this, v1);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OUTPUT_SET_DISPLAY_SURFACE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput::GetDisplaySurfaceData on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_DISPLAY_SURFACE_DATA,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k70.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.k73.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Output::get_display_surface_data(this, v1);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_DISPLAY_SURFACE_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutput::GetFrameStatistics on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_FRAME_STATISTICS,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k70.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Output::get_frame_statistics(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_FRAME_STATISTICS,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::SetPrivateData on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k70.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Object::set_private_data(
                        this,
                        &component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                        &[drawn.draw::<u8>()],
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::SetPrivateDataInterface on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k70.as_ref() else {
                return Default::default();
            };
            let v1 = if let Some(x) = o.k61.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
            } else if let Some(x) = o.k62.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
            } else if let Some(x) = o.k63.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
            } else if let Some(x) = o.k64.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Device(x))
            } else if let Some(x) = o.k65.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                    x,
                ))
            } else if let Some(x) = o.k66.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
            } else if let Some(x) = o.k67.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
            } else if let Some(x) = o.k68.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
            } else if let Some(x) = o.k69.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
            } else if let Some(x) = o.k70.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Output(x))
            } else if let Some(x) = o.k71.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
            } else if let Some(x) = o.k72.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
            } else if let Some(x) = o.k73.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
            } else if let Some(x) = o.k74.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
            } else if let Some(x) = o.k75.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                    x,
                ))
            } else if let Some(x) = o.k76.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
            } else {
                None
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Object::set_private_data_interface(
                            this,
                            &component_object_model::structures::Guid {
                                data1: drawn.draw::<u32>(),
                                data2: drawn.draw::<u16>(),
                                data3: drawn.draw::<u16>(),
                                data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                            },
                            v1,
                        );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::GetPrivateData on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k70.as_ref() else {
                return Default::default();
            };
            let mut lent1 = bytes();
            let mut lent1_writer = MemoryWriter::new();
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Object::get_private_data(
                    this,
                    &component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    Some(component_object_model::structures::HeldBytesMut {
                        bytes: &mut lent1,
                        memory_writer: &mut lent1_writer,
                    }),
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::GetParent on directx_graphics_infrastructure::Output
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
            directx_graphics_infrastructure::names::OUTPUT_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k70.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Object::get_parent(
                        this,
                        &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                    );
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutputDuplication::GetDesc on directx_graphics_infrastructure::OutputDuplication
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_DESC,
            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k71.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = directx_graphics_infrastructure::OutputDuplication::get_desc(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_DESC,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutputDuplication::AcquireNextFrame on directx_graphics_infrastructure::OutputDuplication
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_ACQUIRE_NEXT_FRAME,
            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k71.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::OutputDuplication::acquire_next_frame(this, drawn.draw::<u32>()); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok({ let (v0t0, v0t1) = v0; tuple(vec![format!("{:?}", v0t0), AN_OBJECT.to_string()]) }), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_ACQUIRE_NEXT_FRAME, match &answer { Ok(v0) => ok({ let (v0t0, v0t1) = v0; tuple(vec![format!("{:?}", v0t0), AN_OBJECT.to_string()]) }), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutputDuplication::GetFrameDirtyRects on directx_graphics_infrastructure::OutputDuplication
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_FRAME_DIRTY_RECTS,
            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k71.as_ref() else { return Default::default(); };
        let mut lent1 = bytes();
        let mut lent1_writer = MemoryWriter::new();
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::OutputDuplication::get_frame_dirty_rects(this, component_object_model::structures::HeldBytesMut { bytes: &mut lent1, memory_writer: &mut lent1_writer }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_FRAME_DIRTY_RECTS, format!("{:?}", &answer))); answers.bytes(directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_FRAME_DIRTY_RECTS, &lent1); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutputDuplication::GetFrameMoveRects on directx_graphics_infrastructure::OutputDuplication
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_FRAME_MOVE_RECTS,
            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k71.as_ref() else { return Default::default(); };
        let mut lent1 = bytes();
        let mut lent1_writer = MemoryWriter::new();
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::OutputDuplication::get_frame_move_rects(this, component_object_model::structures::HeldBytesMut { bytes: &mut lent1, memory_writer: &mut lent1_writer }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_FRAME_MOVE_RECTS, format!("{:?}", &answer))); answers.bytes(directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_FRAME_MOVE_RECTS, &lent1); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutputDuplication::GetFramePointerShape on directx_graphics_infrastructure::OutputDuplication
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_FRAME_POINTER_SHAPE, directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k71.as_ref() else { return Default::default(); };
        let mut lent1 = bytes();
        let mut lent1_writer = MemoryWriter::new();
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::OutputDuplication::get_frame_pointer_shape(this, component_object_model::structures::HeldBytesMut { bytes: &mut lent1, memory_writer: &mut lent1_writer }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_FRAME_POINTER_SHAPE, format!("{:?}", &answer))); answers.bytes(directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_GET_FRAME_POINTER_SHAPE, &lent1); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutputDuplication::MapDesktopSurface on directx_graphics_infrastructure::OutputDuplication
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_MAP_DESKTOP_SURFACE,
            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k71.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer =
                    directx_graphics_infrastructure::OutputDuplication::map_desktop_surface(this);
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutputDuplication::UnMapDesktopSurface on directx_graphics_infrastructure::OutputDuplication
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_UN_MAP_DESKTOP_SURFACE,
            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k71.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer =
                    directx_graphics_infrastructure::OutputDuplication::un_map_desktop_surface(
                        this,
                    );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIOutputDuplication::ReleaseFrame on directx_graphics_infrastructure::OutputDuplication
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_RELEASE_FRAME,
            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k71.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::OutputDuplication::release_frame(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OUTPUT_DUPLICATION_RELEASE_FRAME,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::SetPrivateData on directx_graphics_infrastructure::OutputDuplication
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k71.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Object::set_private_data(
                        this,
                        &component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                        &[drawn.draw::<u8>()],
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::SetPrivateDataInterface on directx_graphics_infrastructure::OutputDuplication
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k71.as_ref() else {
                return Default::default();
            };
            let v1 = if let Some(x) = o.k61.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
            } else if let Some(x) = o.k62.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
            } else if let Some(x) = o.k63.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
            } else if let Some(x) = o.k64.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Device(x))
            } else if let Some(x) = o.k65.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                    x,
                ))
            } else if let Some(x) = o.k66.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
            } else if let Some(x) = o.k67.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
            } else if let Some(x) = o.k68.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
            } else if let Some(x) = o.k69.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
            } else if let Some(x) = o.k70.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Output(x))
            } else if let Some(x) = o.k71.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
            } else if let Some(x) = o.k72.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
            } else if let Some(x) = o.k73.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
            } else if let Some(x) = o.k74.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
            } else if let Some(x) = o.k75.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                    x,
                ))
            } else if let Some(x) = o.k76.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
            } else {
                None
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Object::set_private_data_interface(
                            this,
                            &component_object_model::structures::Guid {
                                data1: drawn.draw::<u32>(),
                                data2: drawn.draw::<u16>(),
                                data3: drawn.draw::<u16>(),
                                data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                            },
                            v1,
                        );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::GetPrivateData on directx_graphics_infrastructure::OutputDuplication
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k71.as_ref() else {
                return Default::default();
            };
            let mut lent1 = bytes();
            let mut lent1_writer = MemoryWriter::new();
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Object::get_private_data(
                    this,
                    &component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    Some(component_object_model::structures::HeldBytesMut {
                        bytes: &mut lent1,
                        memory_writer: &mut lent1_writer,
                    }),
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::GetParent on directx_graphics_infrastructure::OutputDuplication
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k71.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Object::get_parent(
                        this,
                        &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                    );
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIResource1::CreateSubresourceSurface on directx_graphics_infrastructure::Resource
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_RESOURCE1_CREATE_SUBRESOURCE_SURFACE,
            directx_graphics_infrastructure::names::RESOURCE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k72.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Resource1::create_subresource_surface(this, drawn.draw::<u32>()); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_RESOURCE1_CREATE_SUBRESOURCE_SURFACE, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIResource1::CreateSharedHandle on directx_graphics_infrastructure::Resource
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_RESOURCE1_CREATE_SHARED_HANDLE,
            directx_graphics_infrastructure::names::RESOURCE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k72.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Resource1::create_shared_handle(
                    this,
                    Some(&component_object_model::structures::SecurityAttributes {
                        n_length: drawn.draw::<u32>(),
                        lp_security_descriptor: vec![drawn.draw::<u8>()],
                        b_inherit_handle: true,
                    }),
                    drawn.draw::<u32>(),
                    Some(&[drawn.draw::<u16>()]),
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIResource::GetSharedHandle on directx_graphics_infrastructure::Resource
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_RESOURCE_GET_SHARED_HANDLE,
            directx_graphics_infrastructure::names::RESOURCE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k72.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Resource::get_shared_handle(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_RESOURCE_GET_SHARED_HANDLE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIResource::GetUsage on directx_graphics_infrastructure::Resource
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_RESOURCE_GET_USAGE,
            directx_graphics_infrastructure::names::RESOURCE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k72.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Resource::get_usage(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_RESOURCE_GET_USAGE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIResource::SetEvictionPriority on directx_graphics_infrastructure::Resource
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_RESOURCE_SET_EVICTION_PRIORITY,
            directx_graphics_infrastructure::names::RESOURCE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k72.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::Resource::set_eviction_priority(this, directx_graphics_infrastructure::enumerations::DXGI_RESOURCE_PRIORITY_MINIMUM); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_RESOURCE_SET_EVICTION_PRIORITY, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIResource::GetEvictionPriority on directx_graphics_infrastructure::Resource
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_RESOURCE_GET_EVICTION_PRIORITY,
            directx_graphics_infrastructure::names::RESOURCE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k72.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Resource::get_eviction_priority(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_RESOURCE_GET_EVICTION_PRIORITY,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDeviceSubObject::GetDevice on directx_graphics_infrastructure::Resource
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
            directx_graphics_infrastructure::names::RESOURCE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k72.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                        this,
                        &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                    );
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::SetPrivateData on directx_graphics_infrastructure::Resource
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
            directx_graphics_infrastructure::names::RESOURCE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k72.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Object::set_private_data(
                        this,
                        &component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                        &[drawn.draw::<u8>()],
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::SetPrivateDataInterface on directx_graphics_infrastructure::Resource
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
            directx_graphics_infrastructure::names::RESOURCE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k72.as_ref() else {
                return Default::default();
            };
            let v1 = if let Some(x) = o.k61.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
            } else if let Some(x) = o.k62.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
            } else if let Some(x) = o.k63.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
            } else if let Some(x) = o.k64.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Device(x))
            } else if let Some(x) = o.k65.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                    x,
                ))
            } else if let Some(x) = o.k66.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
            } else if let Some(x) = o.k67.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
            } else if let Some(x) = o.k68.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
            } else if let Some(x) = o.k69.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
            } else if let Some(x) = o.k70.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Output(x))
            } else if let Some(x) = o.k71.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
            } else if let Some(x) = o.k72.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
            } else if let Some(x) = o.k73.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
            } else if let Some(x) = o.k74.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
            } else if let Some(x) = o.k75.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                    x,
                ))
            } else if let Some(x) = o.k76.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
            } else {
                None
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Object::set_private_data_interface(
                            this,
                            &component_object_model::structures::Guid {
                                data1: drawn.draw::<u32>(),
                                data2: drawn.draw::<u16>(),
                                data3: drawn.draw::<u16>(),
                                data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                            },
                            v1,
                        );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::GetPrivateData on directx_graphics_infrastructure::Resource
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
            directx_graphics_infrastructure::names::RESOURCE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k72.as_ref() else {
                return Default::default();
            };
            let mut lent1 = bytes();
            let mut lent1_writer = MemoryWriter::new();
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Object::get_private_data(
                    this,
                    &component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    Some(component_object_model::structures::HeldBytesMut {
                        bytes: &mut lent1,
                        memory_writer: &mut lent1_writer,
                    }),
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::GetParent on directx_graphics_infrastructure::Resource
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
            directx_graphics_infrastructure::names::RESOURCE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k72.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Object::get_parent(
                        this,
                        &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                    );
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISurface2::GetResource on directx_graphics_infrastructure::Surface
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SURFACE2_GET_RESOURCE,
            directx_graphics_infrastructure::names::SURFACE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k73.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Surface2::get_resource(
                        this,
                        &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                    );
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok({
                                let (v0t0, v0t1) = v0;
                                tuple(vec![AN_OBJECT.to_string(), format!("{:?}", v0t1)])
                            }),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SURFACE2_GET_RESOURCE,
                    match &answer {
                        Ok(v0) => ok({
                            let (v0t0, v0t1) = v0;
                            tuple(vec![AN_OBJECT.to_string(), format!("{:?}", v0t1)])
                        }),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISurface1::GetDC on directx_graphics_infrastructure::Surface
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SURFACE1_GET_DC,
            directx_graphics_infrastructure::names::SURFACE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k73.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Surface1::get_dc(this, true);
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISurface1::ReleaseDC on directx_graphics_infrastructure::Surface
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SURFACE1_RELEASE_DC,
            directx_graphics_infrastructure::names::SURFACE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k73.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Surface1::release_dc(
                    this,
                    Some(&component_object_model::structures::Rect {
                        left: drawn.draw::<i32>(),
                        top: drawn.draw::<i32>(),
                        right: drawn.draw::<i32>(),
                        bottom: drawn.draw::<i32>(),
                    }),
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISurface::GetDesc on directx_graphics_infrastructure::Surface
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SURFACE_GET_DESC,
            directx_graphics_infrastructure::names::SURFACE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k73.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Surface::get_desc(this);
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISurface::Map on directx_graphics_infrastructure::Surface
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SURFACE_MAP,
            directx_graphics_infrastructure::names::SURFACE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k73.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Surface::map(
                    this,
                    directx_graphics_infrastructure::enumerations::DXGI_MAP_READ,
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISurface::Unmap on directx_graphics_infrastructure::Surface
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SURFACE_UNMAP,
            directx_graphics_infrastructure::names::SURFACE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k73.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Surface::unmap(this);
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDeviceSubObject::GetDevice on directx_graphics_infrastructure::Surface
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
            directx_graphics_infrastructure::names::SURFACE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k73.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                        this,
                        &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                    );
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::SetPrivateData on directx_graphics_infrastructure::Surface
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
            directx_graphics_infrastructure::names::SURFACE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k73.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Object::set_private_data(
                        this,
                        &component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                        &[drawn.draw::<u8>()],
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::SetPrivateDataInterface on directx_graphics_infrastructure::Surface
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
            directx_graphics_infrastructure::names::SURFACE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k73.as_ref() else {
                return Default::default();
            };
            let v1 = if let Some(x) = o.k61.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
            } else if let Some(x) = o.k62.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
            } else if let Some(x) = o.k63.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
            } else if let Some(x) = o.k64.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Device(x))
            } else if let Some(x) = o.k65.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                    x,
                ))
            } else if let Some(x) = o.k66.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
            } else if let Some(x) = o.k67.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
            } else if let Some(x) = o.k68.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
            } else if let Some(x) = o.k69.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
            } else if let Some(x) = o.k70.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Output(x))
            } else if let Some(x) = o.k71.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
            } else if let Some(x) = o.k72.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
            } else if let Some(x) = o.k73.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
            } else if let Some(x) = o.k74.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
            } else if let Some(x) = o.k75.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                    x,
                ))
            } else if let Some(x) = o.k76.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
            } else {
                None
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Object::set_private_data_interface(
                            this,
                            &component_object_model::structures::Guid {
                                data1: drawn.draw::<u32>(),
                                data2: drawn.draw::<u16>(),
                                data3: drawn.draw::<u16>(),
                                data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                            },
                            v1,
                        );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::GetPrivateData on directx_graphics_infrastructure::Surface
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
            directx_graphics_infrastructure::names::SURFACE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k73.as_ref() else {
                return Default::default();
            };
            let mut lent1 = bytes();
            let mut lent1_writer = MemoryWriter::new();
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Object::get_private_data(
                    this,
                    &component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    Some(component_object_model::structures::HeldBytesMut {
                        bytes: &mut lent1,
                        memory_writer: &mut lent1_writer,
                    }),
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::GetParent on directx_graphics_infrastructure::Surface
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
            directx_graphics_infrastructure::names::SURFACE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k73.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Object::get_parent(
                        this,
                        &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                    );
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain4::SetHDRMetaData on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN4_SET_HDR_META_DATA,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::SwapChain4::set_hdr_meta_data(
                        this,
                        directx_graphics_infrastructure::enumerations::DXGI_HDR_METADATA_TYPE_HDR10,
                        Some(&[drawn.draw::<u8>()]),
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN4_SET_HDR_META_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain4::SetHDRMetaData on directx_graphics_infrastructure::SwapChain with every object element and optional list none
    {
        let call_label = format!(
            "{} on {} with every object element and optional list none",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN4_SET_HDR_META_DATA,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::SwapChain4::set_hdr_meta_data(
                        this,
                        directx_graphics_infrastructure::enumerations::DXGI_HDR_METADATA_TYPE_HDR10,
                        None,
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN4_SET_HDR_META_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain3::GetCurrentBackBufferIndex on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_GET_CURRENT_BACK_BUFFER_INDEX,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k74.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::SwapChain3::get_current_back_buffer_index(this); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_GET_CURRENT_BACK_BUFFER_INDEX, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain3::CheckColorSpaceSupport on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_CHECK_COLOR_SPACE_SUPPORT,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k74.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::SwapChain3::check_color_space_support(this, directx_graphics_infrastructure::enumerations::DXGI_COLOR_SPACE_RGB_FULL_G10_NONE_P709); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_CHECK_COLOR_SPACE_SUPPORT, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain3::SetColorSpace1 on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_SET_COLOR_SPACE1,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k74.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::SwapChain3::set_color_space1(this, directx_graphics_infrastructure::enumerations::DXGI_COLOR_SPACE_RGB_FULL_G10_NONE_P709); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_SET_COLOR_SPACE1, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain3::ResizeBuffers1 on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN3_RESIZE_BUFFERS1,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k74.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = directx_graphics_infrastructure::SwapChain3::resize_buffers1(this, drawn.draw::<u32>(), drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, drawn.draw::<u32>(), &[drawn.draw::<u32>()], &[if let Some(x) = o.k61.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Adapter(x)) } else if let Some(x) = o.k62.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Debug(x)) } else if let Some(x) = o.k63.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x)) } else if let Some(x) = o.k64.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Device(x)) } else if let Some(x) = o.k65.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(x)) } else if let Some(x) = o.k66.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Factory(x)) } else if let Some(x) = o.k67.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x)) } else if let Some(x) = o.k68.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x)) } else if let Some(x) = o.k69.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x)) } else if let Some(x) = o.k70.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Output(x)) } else if let Some(x) = o.k71.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x)) } else if let Some(x) = o.k72.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Resource(x)) } else if let Some(x) = o.k73.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Surface(x)) } else if let Some(x) = o.k74.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x)) } else if let Some(x) = o.k75.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x)) } else if let Some(x) = o.k76.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x)) } else { None }]); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer })
    });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain2::SetSourceSize on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_SET_SOURCE_SIZE,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::SwapChain2::set_source_size(
                        this,
                        drawn.draw::<u32>(),
                        drawn.draw::<u32>(),
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_SET_SOURCE_SIZE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain2::GetSourceSize on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_GET_SOURCE_SIZE,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::SwapChain2::get_source_size(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_GET_SOURCE_SIZE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain2::SetMaximumFrameLatency on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_SET_MAXIMUM_FRAME_LATENCY,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k74.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::SwapChain2::set_maximum_frame_latency(this, drawn.draw::<u32>()); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_SET_MAXIMUM_FRAME_LATENCY, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain2::GetMaximumFrameLatency on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_GET_MAXIMUM_FRAME_LATENCY,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k74.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::SwapChain2::get_maximum_frame_latency(this); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_GET_MAXIMUM_FRAME_LATENCY, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain2::GetFrameLatencyWaitableObject on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_GET_FRAME_LATENCY_WAITABLE_OBJECT, directx_graphics_infrastructure::names::SWAP_CHAIN_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k74.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::SwapChain2::get_frame_latency_waitable_object(this); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_GET_FRAME_LATENCY_WAITABLE_OBJECT, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain2::SetMatrixTransform on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_SET_MATRIX_TRANSFORM,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::SwapChain2::set_matrix_transform(
                        this,
                        &directx_graphics_infrastructure::structures::Matrix3x2F {
                            _11: drawn.draw_half::<f32>(),
                            _12: drawn.draw_half::<f32>(),
                            _21: drawn.draw_half::<f32>(),
                            _22: drawn.draw_half::<f32>(),
                            _31: drawn.draw_half::<f32>(),
                            _32: drawn.draw_half::<f32>(),
                        },
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_SET_MATRIX_TRANSFORM,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain2::GetMatrixTransform on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_GET_MATRIX_TRANSFORM,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::SwapChain2::get_matrix_transform(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN2_GET_MATRIX_TRANSFORM,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain1::GetDesc1 on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_DESC1,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::SwapChain1::get_desc1(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_DESC1,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain1::GetFullscreenDesc on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_FULLSCREEN_DESC,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::SwapChain1::get_fullscreen_desc(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_FULLSCREEN_DESC,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain1::GetHwnd on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_HWND,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::SwapChain1::get_hwnd(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_HWND,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain1::GetCoreWindow on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_CORE_WINDOW,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::SwapChain1::get_core_window(
                        this,
                        &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                    );
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_CORE_WINDOW,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain1::Present1 on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_PRESENT1,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = directx_graphics_infrastructure::SwapChain1::present1(
                    this,
                    drawn.draw::<u32>(),
                    directx_graphics_infrastructure::enumerations::DXGI_PRESENT_TEST,
                    &directx_graphics_infrastructure::structures::PresentParameters {
                        dirty_rects_count: drawn.draw::<u32>(),
                        dirty_rects: vec![component_object_model::structures::Rect {
                            left: drawn.draw::<i32>(),
                            top: drawn.draw::<i32>(),
                            right: drawn.draw::<i32>(),
                            bottom: drawn.draw::<i32>(),
                        }],
                        scroll_rect: vec![component_object_model::structures::Rect {
                            left: drawn.draw::<i32>(),
                            top: drawn.draw::<i32>(),
                            right: drawn.draw::<i32>(),
                            bottom: drawn.draw::<i32>(),
                        }],
                        scroll_offset: vec![component_object_model::structures::Point {
                            x: drawn.draw::<i32>(),
                            y: drawn.draw::<i32>(),
                        }],
                    },
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain1::IsTemporaryMonoSupported on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_IS_TEMPORARY_MONO_SUPPORTED,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k74.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = directx_graphics_infrastructure::SwapChain1::is_temporary_mono_supported(this); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_IS_TEMPORARY_MONO_SUPPORTED, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain1::GetRestrictToOutput on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_RESTRICT_TO_OUTPUT,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k74.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::SwapChain1::get_restrict_to_output(this); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok(match v0 { Some(v00) => some(AN_OBJECT.to_string()), None => NONE.to_string() }), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_RESTRICT_TO_OUTPUT, match &answer { Ok(v0) => ok(match v0 { Some(v00) => some(AN_OBJECT.to_string()), None => NONE.to_string() }), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain1::SetBackgroundColor on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_SET_BACKGROUND_COLOR,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::SwapChain1::set_background_color(
                        this,
                        &directx_graphics_infrastructure::structures::Rgba {
                            r: drawn.draw_half::<f32>(),
                            g: drawn.draw_half::<f32>(),
                            b: drawn.draw_half::<f32>(),
                            a: drawn.draw_half::<f32>(),
                        },
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_SET_BACKGROUND_COLOR,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain1::GetBackgroundColor on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_BACKGROUND_COLOR,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::SwapChain1::get_background_color(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_BACKGROUND_COLOR,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain1::SetRotation on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_SET_ROTATION,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::SwapChain1::set_rotation(
                        this,
                        directx_graphics_infrastructure::enumerations::DXGI_MODE_ROTATION_IDENTITY,
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_SET_ROTATION,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain1::GetRotation on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_ROTATION,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::SwapChain1::get_rotation(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN1_GET_ROTATION,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain::Present on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_PRESENT,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::SwapChain::present(
                        this,
                        drawn.draw::<u32>(),
                        directx_graphics_infrastructure::enumerations::DXGI_PRESENT_TEST,
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_PRESENT,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain::GetBuffer on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_BUFFER,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::SwapChain::get_buffer(this, 1_u32);
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_BUFFER,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain::SetFullscreenState on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_SET_FULLSCREEN_STATE,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::SwapChain::set_fullscreen_state(
                        this,
                        true,
                        o.k70.as_ref(),
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_SET_FULLSCREEN_STATE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain::GetFullscreenState on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_FULLSCREEN_STATE,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::SwapChain::get_fullscreen_state(this);
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok({
                                let (v0t0, v0t1) = v0;
                                tuple(vec![format!("{:?}", v0t0), AN_OBJECT.to_string()])
                            }),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_FULLSCREEN_STATE,
                    match &answer {
                        Ok(v0) => ok({
                            let (v0t0, v0t1) = v0;
                            tuple(vec![format!("{:?}", v0t0), AN_OBJECT.to_string()])
                        }),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain::GetDesc on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_DESC,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = directx_graphics_infrastructure::SwapChain::get_desc(this);
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain::ResizeBuffers on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_RESIZE_BUFFERS,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k74.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::SwapChain::resize_buffers(this, drawn.draw::<u32>(), drawn.draw::<u32>(), drawn.draw::<u32>(), directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, drawn.draw::<u32>()); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_RESIZE_BUFFERS, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain::ResizeTarget on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_RESIZE_TARGET,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k74.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::SwapChain::resize_target(this, &directx_graphics_infrastructure::structures::ModeDesc { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), refresh_rate: directx_graphics_infrastructure::structures::Rational { numerator: drawn.draw::<u32>(), denominator: drawn.draw::<u32>() }, format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, scanline_ordering: directx_graphics_infrastructure::enumerations::DXGI_MODE_SCANLINE_ORDER_PROGRESSIVE, scaling: directx_graphics_infrastructure::enumerations::DXGI_MODE_SCALING_CENTERED }); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_RESIZE_TARGET, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain::GetContainingOutput on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_CONTAINING_OUTPUT,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::SwapChain::get_containing_output(this);
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_CONTAINING_OUTPUT,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain::GetFrameStatistics on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_FRAME_STATISTICS,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::SwapChain::get_frame_statistics(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_FRAME_STATISTICS,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChain::GetLastPresentCount on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_LAST_PRESENT_COUNT,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::SwapChain::get_last_present_count(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_GET_LAST_PRESENT_COUNT,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIDeviceSubObject::GetDevice on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::DeviceSubObject::get_device(
                        this,
                        &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                    );
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_DEVICE_SUB_OBJECT_GET_DEVICE,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::SetPrivateData on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Object::set_private_data(
                        this,
                        &component_object_model::structures::Guid {
                            data1: drawn.draw::<u32>(),
                            data2: drawn.draw::<u16>(),
                            data3: drawn.draw::<u16>(),
                            data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                        },
                        &[drawn.draw::<u8>()],
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::SetPrivateDataInterface on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            let v1 = if let Some(x) = o.k61.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Adapter(x))
            } else if let Some(x) = o.k62.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Debug(x))
            } else if let Some(x) = o.k63.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x))
            } else if let Some(x) = o.k64.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Device(x))
            } else if let Some(x) = o.k65.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(
                    x,
                ))
            } else if let Some(x) = o.k66.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Factory(x))
            } else if let Some(x) = o.k67.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x))
            } else if let Some(x) = o.k68.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x))
            } else if let Some(x) = o.k69.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x))
            } else if let Some(x) = o.k70.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Output(x))
            } else if let Some(x) = o.k71.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x))
            } else if let Some(x) = o.k72.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Resource(x))
            } else if let Some(x) = o.k73.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::Surface(x))
            } else if let Some(x) = o.k74.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x))
            } else if let Some(x) = o.k75.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(
                    x,
                ))
            } else if let Some(x) = o.k76.as_ref() {
                Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x))
            } else {
                None
            };
            failure_is_negative({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::Object::set_private_data_interface(
                            this,
                            &component_object_model::structures::Guid {
                                data1: drawn.draw::<u32>(),
                                data2: drawn.draw::<u16>(),
                                data3: drawn.draw::<u16>(),
                                data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                            },
                            v1,
                        );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA_INTERFACE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::GetPrivateData on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PRIVATE_DATA,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            let mut lent1 = bytes();
            let mut lent1_writer = MemoryWriter::new();
            failure_is_negative({
                let answer = directx_graphics_infrastructure::Object::get_private_data(
                    this,
                    &component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    Some(component_object_model::structures::HeldBytesMut {
                        bytes: &mut lent1,
                        memory_writer: &mut lent1_writer,
                    }),
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGIObject::GetParent on directx_graphics_infrastructure::SwapChain
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = directx_graphics_infrastructure::Object::get_parent(
                        this,
                        &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4,
                    );
                    answers.every(format!(
                        "{call_label} -> {}",
                        match &answer {
                            Ok(v0) => ok(AN_OBJECT.to_string()),
                            Err(v0) => err(v0.0),
                        }
                    ));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_GET_PARENT,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChainMedia::GetFrameStatisticsMedia on directx_graphics_infrastructure::SwapChainMedia
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_MEDIA_GET_FRAME_STATISTICS_MEDIA, directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k75.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::SwapChainMedia::get_frame_statistics_media(this); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_MEDIA_GET_FRAME_STATISTICS_MEDIA, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChainMedia::SetPresentDuration on directx_graphics_infrastructure::SwapChainMedia
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_MEDIA_SET_PRESENT_DURATION,
            directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k75.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::SwapChainMedia::set_present_duration(this, drawn.draw::<u32>()); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_MEDIA_SET_PRESENT_DURATION, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGISwapChainMedia::CheckPresentDurationSupport on directx_graphics_infrastructure::SwapChainMedia
    {
        let call_label = format!("{} on {}", directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_MEDIA_CHECK_PRESENT_DURATION_SUPPORT, directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND);
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k75.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::SwapChainMedia::check_present_duration_support(this, drawn.draw::<u32>()); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN_MEDIA_CHECK_PRESENT_DURATION_SUPPORT, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGraphicsAnalysis::BeginCapture on directx_graphics_infrastructure::GraphicsAnalysis
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDX_GRAPHICS_ANALYSIS_BEGIN_CAPTURE,
            directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k76.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::GraphicsAnalysis::begin_capture(this);
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    directx_graphics_infrastructure::names::IDX_GRAPHICS_ANALYSIS_BEGIN_CAPTURE
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // IDXGraphicsAnalysis::EndCapture on directx_graphics_infrastructure::GraphicsAnalysis
    {
        let call_label = format!(
            "{} on {}",
            directx_graphics_infrastructure::names::IDX_GRAPHICS_ANALYSIS_END_CAPTURE,
            directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k76.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer =
                        directx_graphics_infrastructure::GraphicsAnalysis::end_capture(this);
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    directx_graphics_infrastructure::names::IDX_GRAPHICS_ANALYSIS_END_CAPTURE
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // CreateDXGIFactory
    {
        let call_label = directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY.to_string();
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // CreateDXGIFactory1
    {
        let call_label = directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY1.to_string();
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory1(&o.api, &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY1, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // CreateDXGIFactory2
    {
        let call_label = directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY2.to_string();
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::create_dxgi_factory2(&o.api, directx_graphics_infrastructure::enumerations::CreateFactoryFlags(0), &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::CREATE_DXGI_FACTORY2, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // DXGIDeclareAdapterRemovalSupport
    {
        let call_label =
            directx_graphics_infrastructure::names::DXGI_DECLARE_ADAPTER_REMOVAL_SUPPORT
                .to_string();
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::dxgi_declare_adapter_removal_support(&o.api); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::DXGI_DECLARE_ADAPTER_REMOVAL_SUPPORT, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // DXGIDisableVBlankVirtualization
    {
        let call_label =
            directx_graphics_infrastructure::names::DXGI_DISABLE_V_BLANK_VIRTUALIZATION.to_string();
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::dxgi_disable_v_blank_virtualization(&o.api); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::DXGI_DISABLE_V_BLANK_VIRTUALIZATION, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // DXGIGetDebugInterface1
    {
        let call_label =
            directx_graphics_infrastructure::names::DXGI_GET_DEBUG_INTERFACE1.to_string();
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        failure_is_negative({ let answer = { let answer = directx_graphics_infrastructure::DirectXGraphicsInfrastructure::dxgi_get_debug_interface1(&o.api, drawn.draw::<u32>(), &directx_graphics_infrastructure::constants::IID_IDXGI_ADAPTER4); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::DXGI_GET_DEBUG_INTERFACE1, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    driven
}

/// The limit drive: every method both glues carry whose arrays a glue limits by a count (src/glue.rs `count_limit`), on
/// the objects held, each such count's arrays (or the count itself, of arrays out) at the limit, or one past it (`past`);
/// notes in `answers` what each call answered and what the implementation received.
fn drive_limits<A: directx_graphics_infrastructure::DirectXGraphicsInfrastructure>(
    o: &Objects<A>,
    answers: &Answers,
    past: bool,
    lists: fn(Option<u32>),
) -> Driven {
    let mut driven = Driven::default();
    // IDXGIObject::SetPrivateData count DataSize
    {
        let at: usize = (1 << 24) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k61.as_ref() else {
                return Default::default();
            };
            let _ = {
                let answer = directx_graphics_infrastructure::Object::set_private_data(
                    this,
                    &component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    &(0..at).map(|_| drawn.draw::<u8>()).collect::<Vec<_>>()[..],
                );
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            };
            true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                "count DataSize",
            ),
        );
    }
    // IDXGIDevice::CreateSurface count NumSurfaces
    {
        let at: usize = (1 << 16) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k64.as_ref() else { return Default::default(); };
        let _ = { let answer = directx_graphics_infrastructure::Device::create_surface(this, &directx_graphics_infrastructure::structures::SurfaceDesc { width: drawn.draw::<u32>(), height: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() } }, at_u32, directx_graphics_infrastructure::enumerations::DXGI_USAGE_SHADER_INPUT, Some(&directx_graphics_infrastructure::structures::SharedResource { handle: component_object_model::structures::Handle(drawn.draw()) })); answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_DEVICE_CREATE_SURFACE, match &answer { Ok(v0) => ok(list(v0.iter().map(|v00| match v00 { Some(v000) => some(AN_OBJECT.to_string()), None => NONE.to_string() }).collect())), Err(v0) => err(v0.0) })); answer };
        true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                directx_graphics_infrastructure::names::IDXGI_DEVICE_CREATE_SURFACE,
                "count NumSurfaces",
            ),
        );
    }
    // IDXGIObject::SetPrivateData count DataSize
    {
        let at: usize = (1 << 24) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k64.as_ref() else {
                return Default::default();
            };
            let _ = {
                let answer = directx_graphics_infrastructure::Object::set_private_data(
                    this,
                    &component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    &(0..at).map(|_| drawn.draw::<u8>()).collect::<Vec<_>>()[..],
                );
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            };
            true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                "count DataSize",
            ),
        );
    }
    // IDXGIObject::SetPrivateData count DataSize
    {
        let at: usize = (1 << 24) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k66.as_ref() else {
                return Default::default();
            };
            let _ = {
                let answer = directx_graphics_infrastructure::Object::set_private_data(
                    this,
                    &component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    &(0..at).map(|_| drawn.draw::<u8>()).collect::<Vec<_>>()[..],
                );
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            };
            true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                "count DataSize",
            ),
        );
    }
    // IDXGIObject::SetPrivateData count DataSize
    {
        let at: usize = (1 << 24) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k69.as_ref() else {
                return Default::default();
            };
            let _ = {
                let answer = directx_graphics_infrastructure::Object::set_private_data(
                    this,
                    &component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    &(0..at).map(|_| drawn.draw::<u8>()).collect::<Vec<_>>()[..],
                );
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            };
            true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                "count DataSize",
            ),
        );
    }
    // IDXGIOutput5::DuplicateOutput1 count SupportedFormatsCount
    {
        let at: usize = (1 << 16) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k70.as_ref() else { return Default::default(); };
        let Some(v1) = (if let Some(x) = o.k61.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Adapter(x)) } else if let Some(x) = o.k62.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Debug(x)) } else if let Some(x) = o.k63.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DecodeSwapChain(x)) } else if let Some(x) = o.k64.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Device(x)) } else if let Some(x) = o.k65.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::DisplayControl(x)) } else if let Some(x) = o.k66.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Factory(x)) } else if let Some(x) = o.k67.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::FactoryMedia(x)) } else if let Some(x) = o.k68.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::InfoQueue(x)) } else if let Some(x) = o.k69.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::KeyedMutex(x)) } else if let Some(x) = o.k70.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Output(x)) } else if let Some(x) = o.k71.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::OutputDuplication(x)) } else if let Some(x) = o.k72.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Resource(x)) } else if let Some(x) = o.k73.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::Surface(x)) } else if let Some(x) = o.k74.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChain(x)) } else if let Some(x) = o.k75.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::SwapChainMedia(x)) } else if let Some(x) = o.k76.as_ref() { Some(directx_graphics_infrastructure::UnknownRef::GraphicsAnalysis(x)) } else { None }) else { return Default::default(); };
        let _ = { let answer = directx_graphics_infrastructure::Output5::duplicate_output1(this, v1, drawn.draw::<u32>(), &(0..at).map(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS).collect::<Vec<_>>()[..]); answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_OUTPUT5_DUPLICATE_OUTPUT1, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer };
        true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT5_DUPLICATE_OUTPUT1,
                "count SupportedFormatsCount",
            ),
        );
    }
    // IDXGIOutput1::GetDisplayModeList1 count pNumModes
    {
        let at: usize = (1 << 16) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        lists(Some(at_u32));
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
        let Some(this) = o.k70.as_ref() else { return Default::default(); };
        let _ = { let answer = directx_graphics_infrastructure::Output1::get_display_mode_list1(this, directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, directx_graphics_infrastructure::enumerations::DXGI_ENUM_MODES_INTERLACED); answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_OUTPUT1_GET_DISPLAY_MODE_LIST1, format!("{:?}", &answer))); answer };
        true
        });
        lists(None);
        answers.not_called_since(
            noted,
            &limit_label(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT1_GET_DISPLAY_MODE_LIST1,
                "count pNumModes",
            ),
        );
    }
    // IDXGIOutput::GetDisplayModeList count pNumModes
    {
        let at: usize = (1 << 16) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        lists(Some(at_u32));
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
        let Some(this) = o.k70.as_ref() else { return Default::default(); };
        let _ = { let answer = directx_graphics_infrastructure::Output::get_display_mode_list(this, directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, directx_graphics_infrastructure::enumerations::DXGI_ENUM_MODES_INTERLACED); answers.push(format!("{} -> {}", directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_DISPLAY_MODE_LIST, format!("{:?}", &answer))); answer };
        true
        });
        lists(None);
        answers.not_called_since(
            noted,
            &limit_label(
                directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_DISPLAY_MODE_LIST,
                "count pNumModes",
            ),
        );
    }
    // IDXGIObject::SetPrivateData count DataSize
    {
        let at: usize = (1 << 24) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k70.as_ref() else {
                return Default::default();
            };
            let _ = {
                let answer = directx_graphics_infrastructure::Object::set_private_data(
                    this,
                    &component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    &(0..at).map(|_| drawn.draw::<u8>()).collect::<Vec<_>>()[..],
                );
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            };
            true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                "count DataSize",
            ),
        );
    }
    // IDXGIObject::SetPrivateData count DataSize
    {
        let at: usize = (1 << 24) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k71.as_ref() else {
                return Default::default();
            };
            let _ = {
                let answer = directx_graphics_infrastructure::Object::set_private_data(
                    this,
                    &component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    &(0..at).map(|_| drawn.draw::<u8>()).collect::<Vec<_>>()[..],
                );
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            };
            true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                "count DataSize",
            ),
        );
    }
    // IDXGIObject::SetPrivateData count DataSize
    {
        let at: usize = (1 << 24) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k72.as_ref() else {
                return Default::default();
            };
            let _ = {
                let answer = directx_graphics_infrastructure::Object::set_private_data(
                    this,
                    &component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    &(0..at).map(|_| drawn.draw::<u8>()).collect::<Vec<_>>()[..],
                );
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            };
            true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                "count DataSize",
            ),
        );
    }
    // IDXGIObject::SetPrivateData count DataSize
    {
        let at: usize = (1 << 24) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k73.as_ref() else {
                return Default::default();
            };
            let _ = {
                let answer = directx_graphics_infrastructure::Object::set_private_data(
                    this,
                    &component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    &(0..at).map(|_| drawn.draw::<u8>()).collect::<Vec<_>>()[..],
                );
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            };
            true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                "count DataSize",
            ),
        );
    }
    // IDXGISwapChain4::SetHDRMetaData count Size
    {
        let at: usize = (1 << 24) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            let _ = {
                let answer = directx_graphics_infrastructure::SwapChain4::set_hdr_meta_data(
                    this,
                    directx_graphics_infrastructure::enumerations::DXGI_HDR_METADATA_TYPE_HDR10,
                    Some(&(0..at).map(|_| drawn.draw::<u8>()).collect::<Vec<_>>()[..]),
                );
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN4_SET_HDR_META_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            };
            true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN4_SET_HDR_META_DATA,
                "count Size",
            ),
        );
    }
    // IDXGIObject::SetPrivateData count DataSize
    {
        let at: usize = (1 << 24) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k74.as_ref() else {
                return Default::default();
            };
            let _ = {
                let answer = directx_graphics_infrastructure::Object::set_private_data(
                    this,
                    &component_object_model::structures::Guid {
                        data1: drawn.draw::<u32>(),
                        data2: drawn.draw::<u16>(),
                        data3: drawn.draw::<u16>(),
                        data4: core::array::from_fn(|_| drawn.draw::<u8>()),
                    },
                    &(0..at).map(|_| drawn.draw::<u8>()).collect::<Vec<_>>()[..],
                );
                answers.push(format!(
                    "{} -> {}",
                    directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                    format!("{:?}", &answer)
                ));
                answer
            };
            true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
                "count DataSize",
            ),
        );
    }
    driven
}

/// The limit drive's calls, in its order: the method and what is limited (its label is the two, `limit_label`), and
/// the answer the call gives when a glue refuses it (none where the suite notes no answer), and whether the implementation
/// is asked how many first (a count by pointer: one past the limit it is asked that, and no more).
const LIMITS: [checks::Limit<'static>; 14] = [
    (
        directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
        "count DataSize",
        Some("Err(HResult(-2147024809))"),
        false,
    ),
    (
        directx_graphics_infrastructure::names::IDXGI_DEVICE_CREATE_SURFACE,
        "count NumSurfaces",
        Some("Err(0x80070057)"),
        false,
    ),
    (
        directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
        "count DataSize",
        Some("Err(HResult(-2147024809))"),
        false,
    ),
    (
        directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
        "count DataSize",
        Some("Err(HResult(-2147024809))"),
        false,
    ),
    (
        directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
        "count DataSize",
        Some("Err(HResult(-2147024809))"),
        false,
    ),
    (
        directx_graphics_infrastructure::names::IDXGI_OUTPUT5_DUPLICATE_OUTPUT1,
        "count SupportedFormatsCount",
        Some("Err(0x80070057)"),
        false,
    ),
    (
        directx_graphics_infrastructure::names::IDXGI_OUTPUT1_GET_DISPLAY_MODE_LIST1,
        "count pNumModes",
        Some("Err(HResult(-2147024809))"),
        true,
    ),
    (
        directx_graphics_infrastructure::names::IDXGI_OUTPUT_GET_DISPLAY_MODE_LIST,
        "count pNumModes",
        Some("Err(HResult(-2147024809))"),
        true,
    ),
    (
        directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
        "count DataSize",
        Some("Err(HResult(-2147024809))"),
        false,
    ),
    (
        directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
        "count DataSize",
        Some("Err(HResult(-2147024809))"),
        false,
    ),
    (
        directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
        "count DataSize",
        Some("Err(HResult(-2147024809))"),
        false,
    ),
    (
        directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
        "count DataSize",
        Some("Err(HResult(-2147024809))"),
        false,
    ),
    (
        directx_graphics_infrastructure::names::IDXGI_SWAP_CHAIN4_SET_HDR_META_DATA,
        "count Size",
        Some("Err(HResult(-2147024809))"),
        false,
    ),
    (
        directx_graphics_infrastructure::names::IDXGI_OBJECT_SET_PRIVATE_DATA,
        "count DataSize",
        Some("Err(HResult(-2147024809))"),
        false,
    ),
];

/// The calling glue's limit drive (`drive_limits`) on `api`, each count at its limit or one past it (`past`): what each call
/// answered and what the implementation received, in the order called.
pub fn limits_received_of<A: directx_graphics_infrastructure::DirectXGraphicsInfrastructure>(
    api: A,
    past: bool,
    logged: fn() -> usize,
    since: fn(usize) -> Vec<String>,
    lists: fn(Option<u32>),
) -> Vec<String> {
    let mut o = Objects::new(api);
    make_all(&mut o);
    let answers = Answers::with_received((logged, since, None));
    let driven = drive_limits(&o, &answers, past, lists);
    assert_eq!(driven.panicked, 0, "a call of the limit drive panicked");
    answers.lines()
}

/// Every array a glue limits by a count, through both glues (`api` gives `reference` served and called through both glues):
/// at the limit each call reaches the implementation, and every answer and every element the implementation received is
/// what the same call made directly gives (no method src/api.rs `SUITE_DIFFERENT` names has a count a glue limits); one
/// past the limit the implementation receives nothing and the call answers as a glue's refusal does.
pub fn every_limit_holds_through_both_glues<
    A: directx_graphics_infrastructure::DirectXGraphicsInfrastructure,
    R: directx_graphics_infrastructure::DirectXGraphicsInfrastructure,
>(
    api: impl Fn() -> A,
    reference: impl Fn() -> R,
    logged: fn() -> usize,
    since: fn(usize) -> Vec<String>,
    lists: fn(Option<u32>),
    extra: &[(&str, &str)],
) {
    let wanted = limits_received_of(reference(), false, logged, since, lists);
    let [got, past] =
        [false, true].map(|past| limits_through(api(), past, (logged, since), lists, extra));
    let report = compare_limits(&wanted, &got, &past, &LIMITS);
    println!(
        "LIMITS directx-graphics-infrastructure: {} counts a glue limits driven through both glues ({} lines); differing at the limit {}, never reaching the implementation at it {}, wrong one past it {}",
        LIMITS.len(),
        report.lengths.0,
        report.differing.len(),
        report.unreached.len(),
        report.wrong_past.len()
    );
    for line in report.differing.iter().chain(&report.wrong_past) {
        println!("LIMIT DIFFERS {line}");
    }
    for label in &report.unreached {
        println!("LIMIT UNREACHED {label}");
    }
    assert_limits_hold(&report);
    // (An API whose suite drives no limit has no comparison to check.)
    if !LIMITS.is_empty() {
        a_changed_argument_at_the_limit_is_reported(
            &api,
            [&wanted, &got, &past],
            logged,
            since,
            lists,
            extra,
        );
        a_changed_line_of_the_limit_drive_is_reported(&wanted, &got, &past);
    }
}

/// Asserts that the limit drive's comparison found nothing (`compare_limits`).
fn assert_limits_hold(report: &checks::LimitReport) {
    assert_eq!(
        report.lengths.0, report.lengths.1,
        "through both glues, a different number of lines"
    );
    assert_eq!(
        report.differing,
        Vec::<String>::new(),
        "at the limit, an answer or an argument differs through both glues"
    );
    assert_eq!(
        report.unreached,
        Vec::<String>::new(),
        "at the limit, a call never reached the implementation"
    );
    assert_eq!(
        report.wrong_past,
        Vec::<String>::new(),
        "one past the limit, a call reached the implementation or answered otherwise"
    );
}

/// Checks that `assert_limits_hold` fails on `report`, which a change made: `what` names the change.
fn assert_limits_fail(report: &checks::LimitReport, what: &str) {
    let held = std::panic::catch_unwind(|| assert_limits_hold(report)).is_ok();
    assert!(!held, "with {what}, the limit drive's assertion passes");
}

/// Returns the label of every call of the limit drive, in its order (`LIMITS`).
fn limit_labels() -> Vec<String> {
    LIMITS
        .iter()
        .map(|(place, what, _, _)| limit_label(place, what))
        .collect()
}

/// Returns the lines of the limit drive through both glues (`api`), at each limit or one past it (`past`), less the calls the
/// calling glue makes of its own (`extra`).
fn limits_through<A: directx_graphics_infrastructure::DirectXGraphicsInfrastructure>(
    api: A,
    past: bool,
    (logged, since): (fn() -> usize, fn(usize) -> Vec<String>),
    lists: fn(Option<u32>),
    extra: &[(&str, &str)],
) -> Vec<String> {
    limits_received_of(api, past, logged, since, lists)
        .iter()
        .map(|line| without_extra(line, limit_line_place(line), extra))
        .collect()
}

/// How `changed_since` changes the lines it reads now.
static CHANGE: std::sync::Mutex<Change> = std::sync::Mutex::new(Change::Unchanged);

/// Sets how `changed_since` changes the lines it reads from now on.
fn change_to(change: Change) {
    *CHANGE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = change;
}

/// The implementation's own log of arguments, which `changed_since` reads.
static UNCHANGED_SINCE: std::sync::Mutex<Option<fn(usize) -> Vec<String>>> =
    std::sync::Mutex::new(None);

/// Returns the implementation's log of arguments after the first `from`, changed as `CHANGE` says (`changed`).
///
/// It is what the implementation would have received from a glue that passed an argument otherwise.
fn changed_since(from: usize) -> Vec<String> {
    let since = *UNCHANGED_SINCE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let change = *CHANGE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    changed(change, since.map(|since| since(from)).unwrap_or_default())
}

/// Checks that the limit comparison reports each change of what the implementation received through both glues.
///
/// `wanted`, `got` and `past` are the lines the glues held: made directly, through both glues at each limit and one past it.
/// Every line changed at the limit (a digit, then a character added) makes every call differ and nothing else; every
/// line under no method's place, or under a longer method's name, also leaves every call unreached; a line added one
/// past the limit makes every call not asked how many first reach the implementation. Each change fails the assertion.
fn a_changed_argument_at_the_limit_is_reported<
    A: directx_graphics_infrastructure::DirectXGraphicsInfrastructure,
>(
    api: impl Fn() -> A,
    [wanted, got, past]: [&[String]; 3],
    logged: fn() -> usize,
    since: fn(usize) -> Vec<String>,
    lists: fn(Option<u32>),
    extra: &[(&str, &str)],
) {
    *UNCHANGED_SINCE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(since);
    let every = limit_labels();
    let unasked: Vec<String> = LIMITS
        .iter()
        .filter(|(_, _, _, asked_first)| !asked_first)
        .map(|(place, what, _, _)| {
            format!(
                "{}: the implementation received something",
                limit_label(place, what)
            )
        })
        .collect();
    let none = Vec::<String>::new();
    assert!(!every.is_empty(), "the limit drive makes no call");
    // Each case: the change, whether it is made one past the limit, and the labels differing, unreached and wrong past it.
    let cases = [
        (Change::DigitChanged, false, &every, &none, &none),
        (Change::CharacterAdded, false, &every, &none, &none),
        (Change::PlaceRenamed, false, &every, &every, &none),
        (Change::PlaceLengthened, false, &every, &every, &none),
        (Change::LineAdded, true, &none, &none, &unasked),
    ];
    for (change, one_past, differing, unreached, wrong_past) in cases {
        change_to(change);
        let lines = limits_through(api(), one_past, (logged, changed_since), lists, extra);
        change_to(Change::Unchanged);
        let report = if one_past {
            compare_limits(wanted, got, &lines, &LIMITS)
        } else {
            compare_limits(wanted, &lines, past, &LIMITS)
        };
        println!(
            "LIMIT CHANGE {change:?}, one past the limit {one_past}: {} calls, {} differing, {} unreached, {} wrong past the limit",
            every.len(),
            report.differing_labels.len(),
            report.unreached.len(),
            report.wrong_past.len()
        );
        assert_eq!(
            &report.differing_labels, differing,
            "changed {change:?}, the calls reported differing"
        );
        assert_eq!(
            &report.unreached, unreached,
            "changed {change:?}, the calls reported unreached"
        );
        assert_eq!(
            &report.wrong_past, wrong_past,
            "changed {change:?}, the calls reported wrong past the limit"
        );
        assert_limits_fail(
            &report,
            &format!("{change:?}, one past the limit {one_past}"),
        );
    }
    *UNCHANGED_SINCE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}

/// Checks that the limit comparison reports each change of the drive's own lines, made to the lines `wanted`, `got`
/// and `past` that the glues held: a line through both glues dropped at the end, or one added, changes only the counts
/// of lines; the first line each call's implementation received named under no method's place in both drives makes only
/// every call unreached; each refused answer one past the limit changed makes each call of one reported wrong. Each
/// fails the assertion.
fn a_changed_line_of_the_limit_drive_is_reported(
    wanted: &[String],
    got: &[String],
    past: &[String],
) {
    let dropped = compare_limits(wanted, &got[..got.len().saturating_sub(1)], past, &LIMITS);
    assert_eq!(
        dropped.lengths,
        (got.len().saturating_sub(1), wanted.len()),
        "a line dropped, the counts of lines"
    );
    assert_limits_fail(&dropped, "a line dropped at the limit");
    let mut longer = got.to_vec();
    longer.push(NO_PLACE.to_string());
    let added = compare_limits(wanted, &longer, past, &LIMITS);
    assert_eq!(
        added,
        checks::LimitReport {
            lengths: (got.len() + 1, wanted.len()),
            ..checks::LimitReport::default()
        },
        "a line added, the report"
    );
    assert_limits_fail(&added, "a line added at the limit");
    // The first line each call's implementation received named under no method's place, alike in both drives.
    let elsewhere = |lines: &[String]| -> Vec<String> {
        lines
            .iter()
            .map(|line| {
                line.replacen(
                    &format!("{}[\"", checks::RECEIVED),
                    &format!("{}[\"{NO_PLACE}", checks::RECEIVED),
                    1,
                )
            })
            .collect()
    };
    let unreached = compare_limits(&elsewhere(wanted), &elsewhere(got), past, &LIMITS);
    assert_eq!(
        unreached,
        checks::LimitReport {
            lengths: (got.len(), wanted.len()),
            unreached: limit_labels(),
            ..checks::LimitReport::default()
        },
        "every call reaching another method alike in both drives, the report"
    );
    assert_limits_fail(
        &unreached,
        "every call reaching another method at the limit",
    );
    let answered: Vec<String> = LIMITS
        .iter()
        .filter_map(|(place, what, answer, _)| {
            answer.map(|answer| {
                format!(
                    "{}: answered {place} -> {answer}{NO_PLACE}, not {answer}",
                    limit_label(place, what)
                )
            })
        })
        .collect();
    let changed_answers = compare_limits(wanted, got, &answers_changed(past, &LIMITS), &LIMITS);
    println!(
        "LIMIT LINES CHANGED: {} lines dropped to {}, added to {}; {} answers changed past the limit, {} reported",
        got.len(),
        dropped.lengths.0,
        added.lengths.0,
        answered.len(),
        changed_answers.wrong_past.len()
    );
    assert!(
        !answered.is_empty(),
        "no call of the limit drive has a refused answer"
    );
    assert_eq!(
        changed_answers.wrong_past, answered,
        "the answers changed past the limit, the calls reported wrong"
    );
    assert_limits_fail(
        &changed_answers,
        "every refused answer changed past the limit",
    );
}

/// Asserts that the drive through both glues noted what the drive made directly did (`compare_received`): no line differs
/// and as many lines were noted (`got` and `wanted` of them).
fn assert_answers_hold(differing: &[String], got: usize, wanted: usize) {
    assert_eq!(
        differing,
        &[] as &[String],
        "answers or arguments differ through both glues"
    );
    assert_eq!(
        got, wanted,
        "through both glues, a different number of answers"
    );
}

/// Checks that the comparison of every answer and argument reports each change of the lines `got` that the glues held:
/// every answer line changed (`NO_PLACE` added) makes each such line differ, and nothing else; the last line dropped
/// changes only the count of lines. Each fails the assertion.
fn an_answer_changed_through_both_glues_is_reported(
    got: &[String],
    wanted: &[String],
    refused: &[&str],
    extra: &[(&str, &str)],
) {
    let changed: Vec<String> = got
        .iter()
        .map(|line| {
            if line.contains(" -> ") {
                format!("{line}{NO_PLACE}")
            } else {
                line.clone()
            }
        })
        .collect();
    let expected: Vec<String> = changed
        .iter()
        .zip(wanted)
        .enumerate()
        .filter(|(_, (line, _))| line.contains(" -> "))
        .map(|(at, (line, wanted_line))| {
            format!("{at}: through both glues {line}, directly {wanted_line}")
        })
        .collect();
    let (differing, _) = compare_received(&changed, wanted, refused, extra);
    println!(
        "ANSWER CHANGE: {} answer lines changed, {} reported differing",
        expected.len(),
        differing.len()
    );
    assert!(!expected.is_empty(), "the drive noted no answer");
    assert_eq!(
        differing, expected,
        "every answer changed, the lines reported differing"
    );
    assert!(
        std::panic::catch_unwind(|| assert_answers_hold(&differing, changed.len(), wanted.len()))
            .is_err(),
        "every answer changed, the assertion passes"
    );
    let dropped = &got[..got.len().saturating_sub(1)];
    let (differing, _) = compare_received(dropped, wanted, refused, extra);
    assert_eq!(
        differing,
        Vec::<String>::new(),
        "the last line dropped, the lines reported differing"
    );
    assert!(
        std::panic::catch_unwind(|| assert_answers_hold(&differing, dropped.len(), wanted.len()))
            .is_err(),
        "the last line dropped, the assertion passes"
    );
}
/// Asserts that no call is misplaced: each was logged under its own method (`Answers::misplaced_since`).
fn assert_placed(misplaced: &[(String, String)]) {
    assert_eq!(
        misplaced,
        &[] as &[(String, String)],
        "directly, a call was logged under another method than its own"
    );
}

/// Returns one call of a place, whatever was called: a log of calls in which no call is ever new.
fn the_same_calls(place: &str) -> Vec<String> {
    vec![format!("{place}()")]
}

/// Checks that the drive reports misplaced every call the implementation logs as another method's.
///
/// With every line of the log of arguments under no method's place, then under a longer method's name that starts with
/// the call's own, and then with no call ever new in the log of calls, every call the check holds is reported, the
/// check holds at least one, and the assertion fails.
fn a_misplaced_call_is_reported<
    R: directx_graphics_infrastructure::DirectXGraphicsInfrastructure,
>(
    reference: impl Fn() -> R,
    logged: fn() -> usize,
    since: fn(usize) -> Vec<String>,
    calls: fn(&str) -> Vec<String>,
) {
    *UNCHANGED_SINCE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(since);
    let cases: [(&str, Change, fn(&str) -> Vec<String>); 3] = [
        ("arguments logged as another's", Change::PlaceRenamed, calls),
        (
            "arguments logged under a longer method's name",
            Change::PlaceLengthened,
            calls,
        ),
        ("no new call logged", Change::Unchanged, the_same_calls),
    ];
    for (what, change, calls) in cases {
        change_to(change);
        let (_, misplaced, held) =
            drive_received(reference(), (logged, changed_since, Some(calls)));
        change_to(Change::Unchanged);
        let reported: Vec<String> = misplaced.iter().map(|(label, _)| label.clone()).collect();
        println!(
            "MISPLACED CHECK, {what}: {} calls held, {} reported",
            held.len(),
            reported.len()
        );
        assert!(!held.is_empty(), "the check held no call");
        assert_eq!(
            reported, held,
            "with {what}, the calls reported misplaced are not every call held"
        );
        assert!(
            std::panic::catch_unwind(|| assert_placed(&misplaced)).is_err(),
            "with {what}, no call is refused as misplaced"
        );
    }
    *UNCHANGED_SINCE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = None;
}
/// The number of counts a glue limits, of methods the suite calls, that its limit drive drives.
pub const LIMITS_DRIVEN: usize = 14;

/// The number of methods and exports the suite calls where it holds the objects and can make the arguments.
const CALLS: usize = 237;

/// Makes an object of every kind the implementation makes and calls every method of every kind and every export on
/// them: no method panics, a failure is negative, an object handed out equals its clone.
pub fn every_method_answers<A: directx_graphics_infrastructure::DirectXGraphicsInfrastructure>(
    api: A,
) {
    let mut o = Objects::new(api);
    let kinds = make_all(&mut o);
    let driven = drive(&o, &Answers::default());
    println!(
        "SUITE directx-graphics-infrastructure: kinds made {kinds}, calls {CALLS}: called {}, skipped {}, panicked {}",
        driven.called, driven.skipped, driven.panicked
    );
    assert_eq!(driven.panicked, 0, "a method panicked");
    assert_eq!(
        driven.called + driven.skipped,
        CALLS,
        "a call was neither made nor skipped"
    );
}

/// Makes an object of every kind and drives every method as `every_method_answers` does, and returns what each
/// method both glues carry to the implementation answered, in the order called.
pub fn answers_of<A: directx_graphics_infrastructure::DirectXGraphicsInfrastructure>(
    api: A,
) -> Vec<String> {
    let mut o = Objects::new(api);
    make_all(&mut o);
    let answers = Answers::default();
    drive(&o, &answers);
    answers.lines()
}

/// Makes an object of every kind and drives every method as `every_method_answers` does, and returns every call's
/// answer, compared or not, each under its method and the kind of object it was called on (`Interface::Method on Kind`, or
/// the export's name), in the order called; a call that panicked, or was skipped for want of an object, is noted as such.
pub fn every_answer_of<A: directx_graphics_infrastructure::DirectXGraphicsInfrastructure>(
    api: A,
) -> Vec<String> {
    let mut o = Objects::new(api);
    make_all(&mut o);
    let answers = Answers::default();
    drive(&o, &answers);
    answers.every_lines()
}

/// Returns how many objects of each kind the drives above hold of `api`'s, by the kind's name, and the method that made the
/// second (empty where there is none), which is passed where a call names two of one kind.
pub fn objects_made_of<A: directx_graphics_infrastructure::DirectXGraphicsInfrastructure>(
    api: A,
) -> Vec<(&'static str, usize, &'static str)> {
    let mut o = Objects::new(api);
    make_all(&mut o);
    let made_by = |kind: &str| {
        o.seconds
            .iter()
            .find(|(of, _)| *of == kind)
            .map_or("", |(_, method)| *method)
    };
    vec![
        (
            directx_graphics_infrastructure::names::ADAPTER_KIND,
            usize::from(o.k61.is_some()) + usize::from(o.s61.is_some()),
            made_by(directx_graphics_infrastructure::names::ADAPTER_KIND),
        ),
        (
            directx_graphics_infrastructure::names::DEBUG_KIND,
            usize::from(o.k62.is_some()) + usize::from(o.s62.is_some()),
            made_by(directx_graphics_infrastructure::names::DEBUG_KIND),
        ),
        (
            directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND,
            usize::from(o.k63.is_some()) + usize::from(o.s63.is_some()),
            made_by(directx_graphics_infrastructure::names::DECODE_SWAP_CHAIN_KIND),
        ),
        (
            directx_graphics_infrastructure::names::DEVICE_KIND,
            usize::from(o.k64.is_some()) + usize::from(o.s64.is_some()),
            made_by(directx_graphics_infrastructure::names::DEVICE_KIND),
        ),
        (
            directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND,
            usize::from(o.k65.is_some()) + usize::from(o.s65.is_some()),
            made_by(directx_graphics_infrastructure::names::DISPLAY_CONTROL_KIND),
        ),
        (
            directx_graphics_infrastructure::names::FACTORY_KIND,
            usize::from(o.k66.is_some()) + usize::from(o.s66.is_some()),
            made_by(directx_graphics_infrastructure::names::FACTORY_KIND),
        ),
        (
            directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND,
            usize::from(o.k67.is_some()) + usize::from(o.s67.is_some()),
            made_by(directx_graphics_infrastructure::names::FACTORY_MEDIA_KIND),
        ),
        (
            directx_graphics_infrastructure::names::INFO_QUEUE_KIND,
            usize::from(o.k68.is_some()) + usize::from(o.s68.is_some()),
            made_by(directx_graphics_infrastructure::names::INFO_QUEUE_KIND),
        ),
        (
            directx_graphics_infrastructure::names::KEYED_MUTEX_KIND,
            usize::from(o.k69.is_some()) + usize::from(o.s69.is_some()),
            made_by(directx_graphics_infrastructure::names::KEYED_MUTEX_KIND),
        ),
        (
            directx_graphics_infrastructure::names::OUTPUT_KIND,
            usize::from(o.k70.is_some()) + usize::from(o.s70.is_some()),
            made_by(directx_graphics_infrastructure::names::OUTPUT_KIND),
        ),
        (
            directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND,
            usize::from(o.k71.is_some()) + usize::from(o.s71.is_some()),
            made_by(directx_graphics_infrastructure::names::OUTPUT_DUPLICATION_KIND),
        ),
        (
            directx_graphics_infrastructure::names::RESOURCE_KIND,
            usize::from(o.k72.is_some()) + usize::from(o.s72.is_some()),
            made_by(directx_graphics_infrastructure::names::RESOURCE_KIND),
        ),
        (
            directx_graphics_infrastructure::names::SURFACE_KIND,
            usize::from(o.k73.is_some()) + usize::from(o.s73.is_some()),
            made_by(directx_graphics_infrastructure::names::SURFACE_KIND),
        ),
        (
            directx_graphics_infrastructure::names::SWAP_CHAIN_KIND,
            usize::from(o.k74.is_some()) + usize::from(o.s74.is_some()),
            made_by(directx_graphics_infrastructure::names::SWAP_CHAIN_KIND),
        ),
        (
            directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND,
            usize::from(o.k75.is_some()) + usize::from(o.s75.is_some()),
            made_by(directx_graphics_infrastructure::names::SWAP_CHAIN_MEDIA_KIND),
        ),
        (
            directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND,
            usize::from(o.k76.is_some()) + usize::from(o.s76.is_some()),
            made_by(directx_graphics_infrastructure::names::GRAPHICS_ANALYSIS_KIND),
        ),
    ]
}

/// As `every_answer_of`, with each call checked against the implementation's own logs (`Answers::misplaced_since`).
///
/// `logged`, `since` and `calls` read its logs of arguments and of calls. Returns every call's answer, the label of each
/// call the check held, and each call it found misplaced.
pub fn every_answer_and_call_of<
    A: directx_graphics_infrastructure::DirectXGraphicsInfrastructure,
>(
    api: A,
    logged: fn() -> usize,
    since: fn(usize) -> Vec<String>,
    calls: fn(&str) -> Vec<String>,
) -> (Vec<String>, Vec<String>, Vec<(String, String)>) {
    let mut o = Objects::new(api);
    make_all(&mut o);
    let answers = Answers::with_received((logged, since, Some(calls)));
    drive(&o, &answers);
    let held = answers.held();
    let misplaced = answers.misplaced();
    (answers.every_lines(), held, misplaced)
}

/// As `answers_of`, with what the implementation received during each compared call after its answer (`logged` and
/// `since`: the implementation's own log of the arguments it received).
pub fn answers_received_of<A: directx_graphics_infrastructure::DirectXGraphicsInfrastructure>(
    api: A,
    logged: fn() -> usize,
    since: fn(usize) -> Vec<String>,
) -> Vec<String> {
    drive_received(api, (logged, since, None)).0
}

/// Returns the drive's lines made with `received`, every call logged as another method's, and every call held.
///
/// The lines are what each compared call answered and what the implementation received; a call is held and found
/// misplaced as `Answers::misplaced_since` says.
fn drive_received<A: directx_graphics_infrastructure::DirectXGraphicsInfrastructure>(
    api: A,
    received: Received,
) -> (Vec<String>, Vec<(String, String)>, Vec<String>) {
    let mut o = Objects::new(api);
    make_all(&mut o);
    let answers = Answers::with_received(received);
    drive(&o, &answers);
    let misplaced = answers.misplaced();
    let held = answers.held();
    (answers.lines(), misplaced, held)
}

/// Drives `api` and `reference` alike and compares, in the order called, every answer noted (field by field: `api` is
/// `reference` served and called through both glues, so each answer must be what the implementation gave) and every
/// argument the implementation received through both glues with what it received from the same call made directly: nothing the caller passed is dropped, zeroed or mixed up on the
/// way. A method whose call through both glues differs by design (a check of the glue's on an argument the suite
/// passes, an answer the glue gives from its own record, a bit a row clears) must be one of `refused` (src/api.rs
/// `SUITE_DIFFERENT`, each with the reason). A call the calling glue makes of its own for a method (`extra`: the method and
/// the line, src/api.rs `SUITE_EXTRA_CALLS`) is taken out of what the implementation received before the comparison.
//
// Made directly, every call is logged under its own method in both of the implementation's logs (`calls`: of calls).
pub fn every_answer_and_argument_equals_the_reference<
    A: directx_graphics_infrastructure::DirectXGraphicsInfrastructure,
    R: directx_graphics_infrastructure::DirectXGraphicsInfrastructure,
>(
    api: A,
    reference: impl Fn() -> R,
    logged: fn() -> usize,
    since: fn(usize) -> Vec<String>,
    calls: fn(&str) -> Vec<String>,
    refused: &[&str],
    extra: &[(&str, &str)],
) {
    let (wanted, misplaced, _) = drive_received(reference(), (logged, since, Some(calls)));
    let got = answers_received_of(api, logged, since);
    let (differing, accepted) = compare_received(&got, &wanted, refused, extra);
    println!(
        "ANSWERS AND ARGUMENTS directx-graphics-infrastructure: {} lines directly, {} through both glues; {} methods differing as src/api.rs SUITE_DIFFERENT states: {accepted:?}",
        wanted.len(),
        got.len(),
        accepted.len()
    );
    for line in &differing {
        println!("DIFFERS {line}");
    }
    for (label, logged) in &misplaced {
        println!("MISPLACED {label}: {logged}");
    }
    assert_answers_hold(&differing, got.len(), wanted.len());
    assert_eq!(
        needless(&got, &wanted, &accepted, refused, extra),
        Vec::<String>::new(),
        "src/api.rs names a difference there is not"
    );
    an_answer_changed_through_both_glues_is_reported(&got, &wanted, refused, extra);
    assert_placed(&misplaced);
    a_misplaced_call_is_reported(reference, logged, since, calls);
}

/// As `answers_received_of`, the implementation answering otherwise during the drive: `set` sets that, and unsets it.
pub fn answers_received_while<A: directx_graphics_infrastructure::DirectXGraphicsInfrastructure>(
    api: A,
    set: fn(bool),
    logged: fn() -> usize,
    since: fn(usize) -> Vec<String>,
) -> Vec<String> {
    let mut o = Objects::new(api);
    make_all(&mut o);
    let answers = Answers::with_received((logged, since, None));
    set(true);
    drive(&o, &answers);
    set(false);
    answers.lines()
}

/// Drives `api` and `reference` alike while the implementation answers otherwise than known values, in each way of `others`,
/// and compares every answer and argument as `every_answer_and_argument_equals_the_reference` does.
///
/// The methods `others` names differ there by design: src/api.rs `SUITE_ANSWERS`, each with the reason.
pub fn every_other_answer_equals_the_reference<
    A: directx_graphics_infrastructure::DirectXGraphicsInfrastructure,
    R: directx_graphics_infrastructure::DirectXGraphicsInfrastructure,
>(
    api: impl Fn() -> A,
    reference: impl Fn() -> R,
    logged: fn() -> usize,
    since: fn(usize) -> Vec<String>,
    others: &[checks::OtherAnswers<'_>],
    extra: &[(&str, &str)],
) {
    for (what, through, directly, refused) in others {
        let wanted = answers_received_while(reference(), *directly, logged, since);
        let got = answers_received_while(api(), *through, logged, since);
        let (differing, accepted) = checks::compare_otherwise(&got, &wanted, refused, extra);
        println!(
            "ANSWERS AND ARGUMENTS directx-graphics-infrastructure, {what}: {} lines directly, {} through both glues; {} methods differing as src/api.rs SUITE_ANSWERS states: {accepted:?}",
            wanted.len(),
            got.len(),
            accepted.len()
        );
        for line in &differing {
            println!("DIFFERS {line}");
        }
        assert_answers_hold(&differing, got.len(), wanted.len());
        assert_eq!(
            checks::needless(&got, &wanted, &accepted, refused, &[]),
            Vec::<String>::new(),
            "src/api.rs names a difference there is not"
        );
    }
}
/// Runs each suite function above as its own test on the value an implementation gives; given a reference and the
/// implementation's logs, also compares every answer and argument of the value with the reference's.
#[macro_export]
macro_rules! tests {
    ($value:expr) => {
        #[test]
        fn every_method_answers() {
            $crate::every_method_answers($value);
        }
    };
    ($value:expr, $reference:expr, $logged:expr, $since:expr, $calls:expr, $refused:expr, $extra:expr, $lists:expr, $others:expr) => {
        // One test, so that no other drive adds to the implementation's log of arguments while it is read.
        #[test]
        fn every_method_answers_and_every_answer_and_argument_equals_the_reference() {
            $crate::every_method_answers($value);
            $crate::every_answer_and_argument_equals_the_reference(
                $value,
                || $reference,
                $logged,
                $since,
                $calls,
                $refused,
                $extra,
            );
            $crate::every_other_answer_equals_the_reference(
                || $value,
                || $reference,
                $logged,
                $since,
                $others,
                $extra,
            );
            $crate::every_limit_holds_through_both_glues(
                || $value,
                || $reference,
                $logged,
                $since,
                $lists,
                $extra,
            );
        }
    };
}

#[cfg(test)]
#[path = "bytes_tests.rs"]
mod bytes_tests;
