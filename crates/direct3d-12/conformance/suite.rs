//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The conformance suite of direct3d-12, written against the traits alone (src/glue_hostile.rs): an object of every kind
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
use wcontainers_direct3d_12 as direct3d_12;
use wcontainers_direct3d_common as direct3d_common;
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
struct KnownValues(u8);

#[allow(dead_code, reason = "a file of no known value draws none")]
impl KnownValues {
    /// A source at its seed: its first value is 1.
    fn new() -> KnownValues {
        KnownValues(u8::MIN)
    }

    /// The next value, as an integer type (every one holds 1 to `i8::MAX`, so none takes the default instead).
    fn draw<T: TryFrom<u8> + Default>(&mut self) -> T {
        self.0 = self.0 % i8::MAX.unsigned_abs() + 1;
        T::try_from(self.0).unwrap_or_default()
    }

    /// The next value and a half, as a floating-point type, so that a glue dropping a fraction is seen.
    fn draw_half<T: From<f32>>(&mut self) -> T {
        let whole = f32::from(self.draw::<u8>());
        T::from((whole * 2.0 + 1.0) / 2.0)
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
    }
}

/// One object of each kind the suite made, by kind (`k`), and a second of each kind a creation makes (`s`), so that a
/// glue passing one object of a kind for another is seen.
struct Objects<A: direct3d_12::Direct3D12> {
    api: A,
    k0: Option<<A as direct3d_common::Direct3DCommon>::Blob>,
    s0: Option<<A as direct3d_common::Direct3DCommon>::Blob>,
    k1: Option<<A as direct3d_common::Direct3DCommon>::DestructionNotifier>,
    s1: Option<<A as direct3d_common::Direct3DCommon>::DestructionNotifier>,
    k51: Option<<A as direct3d_12::Direct3D12>::CommandAllocator>,
    s51: Option<<A as direct3d_12::Direct3D12>::CommandAllocator>,
    k52: Option<<A as direct3d_12::Direct3D12>::CommandQueue>,
    s52: Option<<A as direct3d_12::Direct3D12>::CommandQueue>,
    k53: Option<<A as direct3d_12::Direct3D12>::DescriptorHeap>,
    s53: Option<<A as direct3d_12::Direct3D12>::DescriptorHeap>,
    k54: Option<<A as direct3d_12::Direct3D12>::Device>,
    s54: Option<<A as direct3d_12::Direct3D12>::Device>,
    k55: Option<<A as direct3d_12::Direct3D12>::Fence>,
    s55: Option<<A as direct3d_12::Direct3D12>::Fence>,
    k56: Option<<A as direct3d_12::Direct3D12>::GraphicsCommandList>,
    s56: Option<<A as direct3d_12::Direct3D12>::GraphicsCommandList>,
    k57: Option<<A as direct3d_12::Direct3D12>::PipelineState>,
    s57: Option<<A as direct3d_12::Direct3D12>::PipelineState>,
    k58: Option<<A as direct3d_12::Direct3D12>::QueryHeap>,
    s58: Option<<A as direct3d_12::Direct3D12>::QueryHeap>,
    k59: Option<<A as direct3d_12::Direct3D12>::Resource>,
    s59: Option<<A as direct3d_12::Direct3D12>::Resource>,
    k60: Option<<A as direct3d_12::Direct3D12>::RootSignature>,
    s60: Option<<A as direct3d_12::Direct3D12>::RootSignature>,
    /// A descriptor heap of type 0, for the descriptors of that type the methods take.
    d0: Option<<A as direct3d_12::Direct3D12>::DescriptorHeap>,
    /// A descriptor heap of type 0 (shader visible: a GPU descriptor's), for the descriptors of that type the methods take.
    pub g0: Option<<A as direct3d_12::Direct3D12>::DescriptorHeap>,
    /// A descriptor heap of type 2, for the descriptors of that type the methods take.
    d2: Option<<A as direct3d_12::Direct3D12>::DescriptorHeap>,
    /// A descriptor heap of type 3, for the descriptors of that type the methods take.
    d3: Option<<A as direct3d_12::Direct3D12>::DescriptorHeap>,
    /// A buffer (src/api.rs `SUITE_BUFFER`), whose GPU addresses the methods taking them are passed.
    b0: Option<<A as direct3d_12::Direct3D12>::Resource>,
    /// The method each second object was made by, by its kind's name.
    seconds: Vec<(&'static str, &'static str)>,
    /// No other drive runs in the process while these objects live (`checks::alone`).
    alone: std::sync::MutexGuard<'static, ()>,
}

impl<A: direct3d_12::Direct3D12> Objects<A> {
    fn new(api: A) -> Objects<A> {
        Objects {
            api,
            k0: None,
            s0: None,
            k1: None,
            s1: None,
            k51: None,
            s51: None,
            k52: None,
            s52: None,
            k53: None,
            s53: None,
            k54: None,
            s54: None,
            k55: None,
            s55: None,
            k56: None,
            s56: None,
            k57: None,
            s57: None,
            k58: None,
            s58: None,
            k59: None,
            s59: None,
            k60: None,
            s60: None,
            d0: None,
            g0: None,
            d2: None,
            d3: None,
            b0: None,
            seconds: Vec::new(),
            alone: checks::alone(),
        }
    }

    fn kinds_held(&self) -> usize {
        [
            self.k0.is_some(),
            self.k1.is_some(),
            self.k51.is_some(),
            self.k52.is_some(),
            self.k53.is_some(),
            self.k54.is_some(),
            self.k55.is_some(),
            self.k56.is_some(),
            self.k57.is_some(),
            self.k58.is_some(),
            self.k59.is_some(),
            self.k60.is_some(),
        ]
        .iter()
        .filter(|held| **held)
        .count()
    }
}

/// Makes an object of every kind it can, by every method that hands one out, in rounds until none is new: first by
/// the methods that hand out an object of their own kind, then by those too that hand out an interface by id.
fn make_all<A: direct3d_12::Direct3D12>(o: &mut Objects<A>) -> usize {
    for by_id in [false, true] {
        for _ in 0..6 {
            let before = o.kinds_held();
            // ID3D12Device::CreateCommandQueue for CommandAllocator
            if by_id && (o.k51.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
                    if o.k51.is_none() {
                        o.k51 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandQueue for CommandQueue
            if by_id && (o.k52.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
                    if o.k52.is_none() {
                        o.k52 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandQueue for DescriptorHeap
            if by_id && (o.k53.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
                    if o.k53.is_none() {
                        o.k53 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandQueue for Device
            if by_id && (o.k54.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_DEVICE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
                    if o.k54.is_none() {
                        o.k54 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandQueue for Fence
            if by_id && (o.k55.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_FENCE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
                    if o.k55.is_none() {
                        o.k55 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandQueue for GraphicsCommandList
            if by_id && (o.k56.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
                    if o.k56.is_none() {
                        o.k56 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandQueue for PipelineState
            if by_id && (o.k57.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
                    if o.k57.is_none() {
                        o.k57 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandQueue for QueryHeap
            if by_id && (o.k58.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_QUERY_HEAP);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
                    if o.k58.is_none() {
                        o.k58 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandQueue for Resource
            if by_id && (o.k59.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_RESOURCE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
                    if o.k59.is_none() {
                        o.k59 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandQueue for RootSignature
            if by_id && (o.k60.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
                    if o.k60.is_none() {
                        o.k60 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandAllocator for CommandAllocator
            if by_id && (o.k51.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_allocator(
                            this,
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
                    if o.k51.is_none() {
                        o.k51 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandAllocator for CommandQueue
            if by_id && (o.k52.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_allocator(
                            this,
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
                    if o.k52.is_none() {
                        o.k52 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandAllocator for DescriptorHeap
            if by_id && (o.k53.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_allocator(
                            this,
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
                    if o.k53.is_none() {
                        o.k53 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandAllocator for Device
            if by_id && (o.k54.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_allocator(
                            this,
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            &direct3d_12::constants::IID_ID3D12_DEVICE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
                    if o.k54.is_none() {
                        o.k54 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandAllocator for Fence
            if by_id && (o.k55.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_allocator(
                            this,
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            &direct3d_12::constants::IID_ID3D12_FENCE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
                    if o.k55.is_none() {
                        o.k55 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandAllocator for GraphicsCommandList
            if by_id && (o.k56.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_allocator(
                            this,
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
                    if o.k56.is_none() {
                        o.k56 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandAllocator for PipelineState
            if by_id && (o.k57.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_allocator(
                            this,
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
                    if o.k57.is_none() {
                        o.k57 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandAllocator for QueryHeap
            if by_id && (o.k58.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_allocator(
                            this,
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
                    if o.k58.is_none() {
                        o.k58 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandAllocator for Resource
            if by_id && (o.k59.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_allocator(
                            this,
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            &direct3d_12::constants::IID_ID3D12_RESOURCE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
                    if o.k59.is_none() {
                        o.k59 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandAllocator for RootSignature
            if by_id && (o.k60.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_allocator(
                            this,
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
                    if o.k60.is_none() {
                        o.k60 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateGraphicsPipelineState for CommandAllocator
            if by_id && (o.k51.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
                    if o.k51.is_none() {
                        o.k51 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateGraphicsPipelineState for CommandQueue
            if by_id && (o.k52.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
                    if o.k52.is_none() {
                        o.k52 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateGraphicsPipelineState for DescriptorHeap
            if by_id && (o.k53.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
                    if o.k53.is_none() {
                        o.k53 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateGraphicsPipelineState for Device
            if by_id && (o.k54.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_DEVICE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
                    if o.k54.is_none() {
                        o.k54 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateGraphicsPipelineState for Fence
            if by_id && (o.k55.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_FENCE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
                    if o.k55.is_none() {
                        o.k55 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateGraphicsPipelineState for GraphicsCommandList
            if by_id && (o.k56.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
                    if o.k56.is_none() {
                        o.k56 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateGraphicsPipelineState for PipelineState
            if by_id && (o.k57.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
                    if o.k57.is_none() {
                        o.k57 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateGraphicsPipelineState for QueryHeap
            if by_id && (o.k58.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_QUERY_HEAP);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
                    if o.k58.is_none() {
                        o.k58 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateGraphicsPipelineState for Resource
            if by_id && (o.k59.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_RESOURCE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
                    if o.k59.is_none() {
                        o.k59 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateGraphicsPipelineState for RootSignature
            if by_id && (o.k60.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
                    if o.k60.is_none() {
                        o.k60 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateComputePipelineState for CommandAllocator
            if by_id && (o.k51.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_compute_pipeline_state(
                            this,
                            &direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: o.k60.as_ref(),
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            },
                            &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
                    if o.k51.is_none() {
                        o.k51 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateComputePipelineState for CommandQueue
            if by_id && (o.k52.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_compute_pipeline_state(
                            this,
                            &direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: o.k60.as_ref(),
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            },
                            &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
                    if o.k52.is_none() {
                        o.k52 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateComputePipelineState for DescriptorHeap
            if by_id && (o.k53.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_compute_pipeline_state(
                            this,
                            &direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: o.k60.as_ref(),
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            },
                            &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
                    if o.k53.is_none() {
                        o.k53 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateComputePipelineState for Device
            if by_id && (o.k54.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_compute_pipeline_state(
                            this,
                            &direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: o.k60.as_ref(),
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            },
                            &direct3d_12::constants::IID_ID3D12_DEVICE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
                    if o.k54.is_none() {
                        o.k54 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateComputePipelineState for Fence
            if by_id && (o.k55.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_compute_pipeline_state(
                            this,
                            &direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: o.k60.as_ref(),
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            },
                            &direct3d_12::constants::IID_ID3D12_FENCE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
                    if o.k55.is_none() {
                        o.k55 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateComputePipelineState for GraphicsCommandList
            if by_id && (o.k56.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_compute_pipeline_state(
                            this,
                            &direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: o.k60.as_ref(),
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            },
                            &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
                    if o.k56.is_none() {
                        o.k56 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateComputePipelineState for PipelineState
            if by_id && (o.k57.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_compute_pipeline_state(
                            this,
                            &direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: o.k60.as_ref(),
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            },
                            &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
                    if o.k57.is_none() {
                        o.k57 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateComputePipelineState for QueryHeap
            if by_id && (o.k58.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_compute_pipeline_state(
                            this,
                            &direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: o.k60.as_ref(),
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            },
                            &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
                    if o.k58.is_none() {
                        o.k58 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateComputePipelineState for Resource
            if by_id && (o.k59.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_compute_pipeline_state(
                            this,
                            &direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: o.k60.as_ref(),
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            },
                            &direct3d_12::constants::IID_ID3D12_RESOURCE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
                    if o.k59.is_none() {
                        o.k59 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateComputePipelineState for RootSignature
            if by_id && (o.k60.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_compute_pipeline_state(
                            this,
                            &direct3d_12::structures::ComputePipelineStateDesc {
                                root_signature: o.k60.as_ref(),
                                cs: direct3d_12::structures::ShaderBytecode {
                                    shader_bytecode: vec![drawn.draw::<u8>()],
                                },
                                node_mask: drawn.draw::<u32>(),
                                cached_pso: direct3d_12::structures::CachedPipelineState {
                                    cached_blob: vec![drawn.draw::<u8>()],
                                },
                                flags:
                                    direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                            },
                            &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
                    if o.k60.is_none() {
                        o.k60 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandList for CommandAllocator
            if by_id && (o.k51.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let Some(v1) = o.k51.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_list(
                            this,
                            drawn.draw::<u32>(),
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            v1,
                            o.k57.as_ref(),
                            &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
                    if o.k51.is_none() {
                        o.k51 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandList for CommandQueue
            if by_id && (o.k52.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let Some(v1) = o.k51.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_list(
                            this,
                            drawn.draw::<u32>(),
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            v1,
                            o.k57.as_ref(),
                            &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
                    if o.k52.is_none() {
                        o.k52 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandList for DescriptorHeap
            if by_id && (o.k53.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let Some(v1) = o.k51.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_list(
                            this,
                            drawn.draw::<u32>(),
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            v1,
                            o.k57.as_ref(),
                            &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
                    if o.k53.is_none() {
                        o.k53 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandList for Device
            if by_id && (o.k54.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let Some(v1) = o.k51.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_list(
                            this,
                            drawn.draw::<u32>(),
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            v1,
                            o.k57.as_ref(),
                            &direct3d_12::constants::IID_ID3D12_DEVICE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
                    if o.k54.is_none() {
                        o.k54 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandList for Fence
            if by_id && (o.k55.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let Some(v1) = o.k51.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_list(
                            this,
                            drawn.draw::<u32>(),
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            v1,
                            o.k57.as_ref(),
                            &direct3d_12::constants::IID_ID3D12_FENCE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
                    if o.k55.is_none() {
                        o.k55 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandList for GraphicsCommandList
            if by_id && (o.k56.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let Some(v1) = o.k51.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_list(
                            this,
                            drawn.draw::<u32>(),
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            v1,
                            o.k57.as_ref(),
                            &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
                    if o.k56.is_none() {
                        o.k56 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandList for PipelineState
            if by_id && (o.k57.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let Some(v1) = o.k51.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_list(
                            this,
                            drawn.draw::<u32>(),
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            v1,
                            o.k57.as_ref(),
                            &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
                    if o.k57.is_none() {
                        o.k57 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandList for QueryHeap
            if by_id && (o.k58.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let Some(v1) = o.k51.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_list(
                            this,
                            drawn.draw::<u32>(),
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            v1,
                            o.k57.as_ref(),
                            &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
                    if o.k58.is_none() {
                        o.k58 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandList for Resource
            if by_id && (o.k59.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let Some(v1) = o.k51.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_list(
                            this,
                            drawn.draw::<u32>(),
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            v1,
                            o.k57.as_ref(),
                            &direct3d_12::constants::IID_ID3D12_RESOURCE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
                    if o.k59.is_none() {
                        o.k59 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommandList for RootSignature
            if by_id && (o.k60.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let Some(v1) = o.k51.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_command_list(
                            this,
                            drawn.draw::<u32>(),
                            direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                            v1,
                            o.k57.as_ref(),
                            &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
                    if o.k60.is_none() {
                        o.k60 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateDescriptorHeap for CommandAllocator
            if by_id && (o.k51.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_descriptor_heap(this, &direct3d_12::structures::DescriptorHeapDesc { type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER, num_descriptors: drawn.draw::<u32>(), flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
                    if o.k51.is_none() {
                        o.k51 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateDescriptorHeap for CommandQueue
            if by_id && (o.k52.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_descriptor_heap(this, &direct3d_12::structures::DescriptorHeapDesc { type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER, num_descriptors: drawn.draw::<u32>(), flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
                    if o.k52.is_none() {
                        o.k52 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateDescriptorHeap for DescriptorHeap
            if by_id && (o.k53.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_descriptor_heap(this, &direct3d_12::structures::DescriptorHeapDesc { type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER, num_descriptors: drawn.draw::<u32>(), flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
                    if o.k53.is_none() {
                        o.k53 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateDescriptorHeap for Device
            if by_id && (o.k54.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_descriptor_heap(this, &direct3d_12::structures::DescriptorHeapDesc { type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER, num_descriptors: drawn.draw::<u32>(), flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_DEVICE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
                    if o.k54.is_none() {
                        o.k54 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateDescriptorHeap for Fence
            if by_id && (o.k55.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_descriptor_heap(this, &direct3d_12::structures::DescriptorHeapDesc { type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER, num_descriptors: drawn.draw::<u32>(), flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_FENCE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
                    if o.k55.is_none() {
                        o.k55 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateDescriptorHeap for GraphicsCommandList
            if by_id && (o.k56.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_descriptor_heap(this, &direct3d_12::structures::DescriptorHeapDesc { type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER, num_descriptors: drawn.draw::<u32>(), flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
                    if o.k56.is_none() {
                        o.k56 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateDescriptorHeap for PipelineState
            if by_id && (o.k57.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_descriptor_heap(this, &direct3d_12::structures::DescriptorHeapDesc { type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER, num_descriptors: drawn.draw::<u32>(), flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
                    if o.k57.is_none() {
                        o.k57 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateDescriptorHeap for QueryHeap
            if by_id && (o.k58.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_descriptor_heap(this, &direct3d_12::structures::DescriptorHeapDesc { type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER, num_descriptors: drawn.draw::<u32>(), flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_QUERY_HEAP);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
                    if o.k58.is_none() {
                        o.k58 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateDescriptorHeap for Resource
            if by_id && (o.k59.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_descriptor_heap(this, &direct3d_12::structures::DescriptorHeapDesc { type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER, num_descriptors: drawn.draw::<u32>(), flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_RESOURCE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
                    if o.k59.is_none() {
                        o.k59 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateDescriptorHeap for RootSignature
            if by_id && (o.k60.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_descriptor_heap(this, &direct3d_12::structures::DescriptorHeapDesc { type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER, num_descriptors: drawn.draw::<u32>(), flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
                    if o.k60.is_none() {
                        o.k60 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateRootSignature for CommandAllocator
            if by_id && (o.k51.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_root_signature(
                            this,
                            drawn.draw::<u32>(),
                            &[drawn.draw::<u8>()],
                            &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
                    if o.k51.is_none() {
                        o.k51 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateRootSignature for CommandQueue
            if by_id && (o.k52.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_root_signature(
                            this,
                            drawn.draw::<u32>(),
                            &[drawn.draw::<u8>()],
                            &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
                    if o.k52.is_none() {
                        o.k52 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateRootSignature for DescriptorHeap
            if by_id && (o.k53.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_root_signature(
                            this,
                            drawn.draw::<u32>(),
                            &[drawn.draw::<u8>()],
                            &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
                    if o.k53.is_none() {
                        o.k53 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateRootSignature for Device
            if by_id && (o.k54.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_root_signature(
                            this,
                            drawn.draw::<u32>(),
                            &[drawn.draw::<u8>()],
                            &direct3d_12::constants::IID_ID3D12_DEVICE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
                    if o.k54.is_none() {
                        o.k54 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateRootSignature for Fence
            if by_id && (o.k55.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_root_signature(
                            this,
                            drawn.draw::<u32>(),
                            &[drawn.draw::<u8>()],
                            &direct3d_12::constants::IID_ID3D12_FENCE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
                    if o.k55.is_none() {
                        o.k55 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateRootSignature for GraphicsCommandList
            if by_id && (o.k56.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_root_signature(
                            this,
                            drawn.draw::<u32>(),
                            &[drawn.draw::<u8>()],
                            &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
                    if o.k56.is_none() {
                        o.k56 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateRootSignature for PipelineState
            if by_id && (o.k57.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_root_signature(
                            this,
                            drawn.draw::<u32>(),
                            &[drawn.draw::<u8>()],
                            &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
                    if o.k57.is_none() {
                        o.k57 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateRootSignature for QueryHeap
            if by_id && (o.k58.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_root_signature(
                            this,
                            drawn.draw::<u32>(),
                            &[drawn.draw::<u8>()],
                            &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
                    if o.k58.is_none() {
                        o.k58 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateRootSignature for Resource
            if by_id && (o.k59.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_root_signature(
                            this,
                            drawn.draw::<u32>(),
                            &[drawn.draw::<u8>()],
                            &direct3d_12::constants::IID_ID3D12_RESOURCE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
                    if o.k59.is_none() {
                        o.k59 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateRootSignature for RootSignature
            if by_id && (o.k60.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_root_signature(
                            this,
                            drawn.draw::<u32>(),
                            &[drawn.draw::<u8>()],
                            &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
                    if o.k60.is_none() {
                        o.k60 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommittedResource for CommandAllocator
            if by_id && (o.k51.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
                    if o.k51.is_none() {
                        o.k51 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommittedResource for CommandQueue
            if by_id && (o.k52.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
                    if o.k52.is_none() {
                        o.k52 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommittedResource for DescriptorHeap
            if by_id && (o.k53.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
                    if o.k53.is_none() {
                        o.k53 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommittedResource for Device
            if by_id && (o.k54.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_DEVICE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
                    if o.k54.is_none() {
                        o.k54 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommittedResource for Fence
            if by_id && (o.k55.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_FENCE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
                    if o.k55.is_none() {
                        o.k55 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommittedResource for GraphicsCommandList
            if by_id && (o.k56.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
                    if o.k56.is_none() {
                        o.k56 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommittedResource for PipelineState
            if by_id && (o.k57.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
                    if o.k57.is_none() {
                        o.k57 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommittedResource for QueryHeap
            if by_id && (o.k58.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_QUERY_HEAP);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
                    if o.k58.is_none() {
                        o.k58 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommittedResource for Resource
            if by_id && (o.k59.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_RESOURCE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
                    if o.k59.is_none() {
                        o.k59 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateCommittedResource for RootSignature
            if by_id && (o.k60.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE);
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
                    if o.k60.is_none() {
                        o.k60 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateFence for CommandAllocator
            if by_id && (o.k51.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_fence(
                            this,
                            drawn.draw::<u64>(),
                            direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                            &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
                    if o.k51.is_none() {
                        o.k51 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateFence for CommandQueue
            if by_id && (o.k52.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_fence(
                            this,
                            drawn.draw::<u64>(),
                            direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                            &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
                    if o.k52.is_none() {
                        o.k52 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateFence for DescriptorHeap
            if by_id && (o.k53.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_fence(
                            this,
                            drawn.draw::<u64>(),
                            direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                            &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
                    if o.k53.is_none() {
                        o.k53 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateFence for Device
            if by_id && (o.k54.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_fence(
                            this,
                            drawn.draw::<u64>(),
                            direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                            &direct3d_12::constants::IID_ID3D12_DEVICE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
                    if o.k54.is_none() {
                        o.k54 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateFence for Fence
            if by_id && (o.k55.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_fence(
                            this,
                            drawn.draw::<u64>(),
                            direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                            &direct3d_12::constants::IID_ID3D12_FENCE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
                    if o.k55.is_none() {
                        o.k55 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateFence for GraphicsCommandList
            if by_id && (o.k56.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_fence(
                            this,
                            drawn.draw::<u64>(),
                            direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                            &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
                    if o.k56.is_none() {
                        o.k56 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateFence for PipelineState
            if by_id && (o.k57.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_fence(
                            this,
                            drawn.draw::<u64>(),
                            direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                            &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
                    if o.k57.is_none() {
                        o.k57 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateFence for QueryHeap
            if by_id && (o.k58.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_fence(
                            this,
                            drawn.draw::<u64>(),
                            direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                            &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
                    if o.k58.is_none() {
                        o.k58 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateFence for Resource
            if by_id && (o.k59.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_fence(
                            this,
                            drawn.draw::<u64>(),
                            direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                            &direct3d_12::constants::IID_ID3D12_RESOURCE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
                    if o.k59.is_none() {
                        o.k59 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateFence for RootSignature
            if by_id && (o.k60.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_fence(
                            this,
                            drawn.draw::<u64>(),
                            direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                            &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
                    if o.k60.is_none() {
                        o.k60 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateQueryHeap for CommandAllocator
            if by_id && (o.k51.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_query_heap(
                            this,
                            &direct3d_12::structures::QueryHeapDesc {
                                type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                                count: drawn.draw::<u32>(),
                                node_mask: drawn.draw::<u32>(),
                            },
                            &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
                    if o.k51.is_none() {
                        o.k51 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateQueryHeap for CommandQueue
            if by_id && (o.k52.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_query_heap(
                            this,
                            &direct3d_12::structures::QueryHeapDesc {
                                type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                                count: drawn.draw::<u32>(),
                                node_mask: drawn.draw::<u32>(),
                            },
                            &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
                    if o.k52.is_none() {
                        o.k52 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateQueryHeap for DescriptorHeap
            if by_id && (o.k53.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_query_heap(
                            this,
                            &direct3d_12::structures::QueryHeapDesc {
                                type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                                count: drawn.draw::<u32>(),
                                node_mask: drawn.draw::<u32>(),
                            },
                            &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
                    if o.k53.is_none() {
                        o.k53 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateQueryHeap for Device
            if by_id && (o.k54.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_query_heap(
                            this,
                            &direct3d_12::structures::QueryHeapDesc {
                                type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                                count: drawn.draw::<u32>(),
                                node_mask: drawn.draw::<u32>(),
                            },
                            &direct3d_12::constants::IID_ID3D12_DEVICE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
                    if o.k54.is_none() {
                        o.k54 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateQueryHeap for Fence
            if by_id && (o.k55.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_query_heap(
                            this,
                            &direct3d_12::structures::QueryHeapDesc {
                                type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                                count: drawn.draw::<u32>(),
                                node_mask: drawn.draw::<u32>(),
                            },
                            &direct3d_12::constants::IID_ID3D12_FENCE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
                    if o.k55.is_none() {
                        o.k55 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateQueryHeap for GraphicsCommandList
            if by_id && (o.k56.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_query_heap(
                            this,
                            &direct3d_12::structures::QueryHeapDesc {
                                type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                                count: drawn.draw::<u32>(),
                                node_mask: drawn.draw::<u32>(),
                            },
                            &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
                    if o.k56.is_none() {
                        o.k56 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateQueryHeap for PipelineState
            if by_id && (o.k57.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_query_heap(
                            this,
                            &direct3d_12::structures::QueryHeapDesc {
                                type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                                count: drawn.draw::<u32>(),
                                node_mask: drawn.draw::<u32>(),
                            },
                            &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
                    if o.k57.is_none() {
                        o.k57 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateQueryHeap for QueryHeap
            if by_id && (o.k58.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_query_heap(
                            this,
                            &direct3d_12::structures::QueryHeapDesc {
                                type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                                count: drawn.draw::<u32>(),
                                node_mask: drawn.draw::<u32>(),
                            },
                            &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
                    if o.k58.is_none() {
                        o.k58 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateQueryHeap for Resource
            if by_id && (o.k59.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_query_heap(
                            this,
                            &direct3d_12::structures::QueryHeapDesc {
                                type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                                count: drawn.draw::<u32>(),
                                node_mask: drawn.draw::<u32>(),
                            },
                            &direct3d_12::constants::IID_ID3D12_RESOURCE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
                    if o.k59.is_none() {
                        o.k59 = Some(p0);
                    }
                }
            }
            // ID3D12Device::CreateQueryHeap for RootSignature
            if by_id && (o.k60.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let mut drawn = KnownValues::new();
                        let Some(this) = o.k54.as_ref() else {
                            return Default::default();
                        };
                        let answer = direct3d_12::Device::create_query_heap(
                            this,
                            &direct3d_12::structures::QueryHeapDesc {
                                type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                                count: drawn.draw::<u32>(),
                                node_mask: drawn.draw::<u32>(),
                            },
                            &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
                    if o.k60.is_none() {
                        o.k60 = Some(p0);
                    }
                }
            }
            // D3D12CreateDevice for CommandAllocator
            if by_id && (o.k51.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let v1 = if let Some(x) = o.k51.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandAllocator(x))
                        } else if let Some(x) = o.k52.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandQueue(x))
                        } else if let Some(x) = o.k53.as_ref() {
                            Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                        } else if let Some(x) = o.k54.as_ref() {
                            Some(direct3d_12::UnknownRef::Device(x))
                        } else if let Some(x) = o.k55.as_ref() {
                            Some(direct3d_12::UnknownRef::Fence(x))
                        } else if let Some(x) = o.k56.as_ref() {
                            Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                        } else if let Some(x) = o.k57.as_ref() {
                            Some(direct3d_12::UnknownRef::PipelineState(x))
                        } else if let Some(x) = o.k58.as_ref() {
                            Some(direct3d_12::UnknownRef::QueryHeap(x))
                        } else if let Some(x) = o.k59.as_ref() {
                            Some(direct3d_12::UnknownRef::Resource(x))
                        } else if let Some(x) = o.k60.as_ref() {
                            Some(direct3d_12::UnknownRef::RootSignature(x))
                        } else {
                            None
                        };
                        let answer = direct3d_12::Direct3D12::create_device(
                            &o.api,
                            v1,
                            direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                            &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
                    if o.k51.is_none() {
                        o.k51 = Some(p0);
                    }
                }
            }
            // D3D12CreateDevice for CommandQueue
            if by_id && (o.k52.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let v1 = if let Some(x) = o.k51.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandAllocator(x))
                        } else if let Some(x) = o.k52.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandQueue(x))
                        } else if let Some(x) = o.k53.as_ref() {
                            Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                        } else if let Some(x) = o.k54.as_ref() {
                            Some(direct3d_12::UnknownRef::Device(x))
                        } else if let Some(x) = o.k55.as_ref() {
                            Some(direct3d_12::UnknownRef::Fence(x))
                        } else if let Some(x) = o.k56.as_ref() {
                            Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                        } else if let Some(x) = o.k57.as_ref() {
                            Some(direct3d_12::UnknownRef::PipelineState(x))
                        } else if let Some(x) = o.k58.as_ref() {
                            Some(direct3d_12::UnknownRef::QueryHeap(x))
                        } else if let Some(x) = o.k59.as_ref() {
                            Some(direct3d_12::UnknownRef::Resource(x))
                        } else if let Some(x) = o.k60.as_ref() {
                            Some(direct3d_12::UnknownRef::RootSignature(x))
                        } else {
                            None
                        };
                        let answer = direct3d_12::Direct3D12::create_device(
                            &o.api,
                            v1,
                            direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                            &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
                    if o.k52.is_none() {
                        o.k52 = Some(p0);
                    }
                }
            }
            // D3D12CreateDevice for DescriptorHeap
            if by_id && (o.k53.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let v1 = if let Some(x) = o.k51.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandAllocator(x))
                        } else if let Some(x) = o.k52.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandQueue(x))
                        } else if let Some(x) = o.k53.as_ref() {
                            Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                        } else if let Some(x) = o.k54.as_ref() {
                            Some(direct3d_12::UnknownRef::Device(x))
                        } else if let Some(x) = o.k55.as_ref() {
                            Some(direct3d_12::UnknownRef::Fence(x))
                        } else if let Some(x) = o.k56.as_ref() {
                            Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                        } else if let Some(x) = o.k57.as_ref() {
                            Some(direct3d_12::UnknownRef::PipelineState(x))
                        } else if let Some(x) = o.k58.as_ref() {
                            Some(direct3d_12::UnknownRef::QueryHeap(x))
                        } else if let Some(x) = o.k59.as_ref() {
                            Some(direct3d_12::UnknownRef::Resource(x))
                        } else if let Some(x) = o.k60.as_ref() {
                            Some(direct3d_12::UnknownRef::RootSignature(x))
                        } else {
                            None
                        };
                        let answer = direct3d_12::Direct3D12::create_device(
                            &o.api,
                            v1,
                            direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                            &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
                    if o.k53.is_none() {
                        o.k53 = Some(p0);
                    }
                }
            }
            // D3D12CreateDevice for Device
            if by_id && (o.k54.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let v1 = if let Some(x) = o.k51.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandAllocator(x))
                        } else if let Some(x) = o.k52.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandQueue(x))
                        } else if let Some(x) = o.k53.as_ref() {
                            Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                        } else if let Some(x) = o.k54.as_ref() {
                            Some(direct3d_12::UnknownRef::Device(x))
                        } else if let Some(x) = o.k55.as_ref() {
                            Some(direct3d_12::UnknownRef::Fence(x))
                        } else if let Some(x) = o.k56.as_ref() {
                            Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                        } else if let Some(x) = o.k57.as_ref() {
                            Some(direct3d_12::UnknownRef::PipelineState(x))
                        } else if let Some(x) = o.k58.as_ref() {
                            Some(direct3d_12::UnknownRef::QueryHeap(x))
                        } else if let Some(x) = o.k59.as_ref() {
                            Some(direct3d_12::UnknownRef::Resource(x))
                        } else if let Some(x) = o.k60.as_ref() {
                            Some(direct3d_12::UnknownRef::RootSignature(x))
                        } else {
                            None
                        };
                        let answer = direct3d_12::Direct3D12::create_device(
                            &o.api,
                            v1,
                            direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                            &direct3d_12::constants::IID_ID3D12_DEVICE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
                    if o.k54.is_none() {
                        o.k54 = Some(p0);
                    }
                }
            }
            // D3D12CreateDevice for Fence
            if by_id && (o.k55.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let v1 = if let Some(x) = o.k51.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandAllocator(x))
                        } else if let Some(x) = o.k52.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandQueue(x))
                        } else if let Some(x) = o.k53.as_ref() {
                            Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                        } else if let Some(x) = o.k54.as_ref() {
                            Some(direct3d_12::UnknownRef::Device(x))
                        } else if let Some(x) = o.k55.as_ref() {
                            Some(direct3d_12::UnknownRef::Fence(x))
                        } else if let Some(x) = o.k56.as_ref() {
                            Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                        } else if let Some(x) = o.k57.as_ref() {
                            Some(direct3d_12::UnknownRef::PipelineState(x))
                        } else if let Some(x) = o.k58.as_ref() {
                            Some(direct3d_12::UnknownRef::QueryHeap(x))
                        } else if let Some(x) = o.k59.as_ref() {
                            Some(direct3d_12::UnknownRef::Resource(x))
                        } else if let Some(x) = o.k60.as_ref() {
                            Some(direct3d_12::UnknownRef::RootSignature(x))
                        } else {
                            None
                        };
                        let answer = direct3d_12::Direct3D12::create_device(
                            &o.api,
                            v1,
                            direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                            &direct3d_12::constants::IID_ID3D12_FENCE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
                    if o.k55.is_none() {
                        o.k55 = Some(p0);
                    }
                }
            }
            // D3D12CreateDevice for GraphicsCommandList
            if by_id && (o.k56.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let v1 = if let Some(x) = o.k51.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandAllocator(x))
                        } else if let Some(x) = o.k52.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandQueue(x))
                        } else if let Some(x) = o.k53.as_ref() {
                            Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                        } else if let Some(x) = o.k54.as_ref() {
                            Some(direct3d_12::UnknownRef::Device(x))
                        } else if let Some(x) = o.k55.as_ref() {
                            Some(direct3d_12::UnknownRef::Fence(x))
                        } else if let Some(x) = o.k56.as_ref() {
                            Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                        } else if let Some(x) = o.k57.as_ref() {
                            Some(direct3d_12::UnknownRef::PipelineState(x))
                        } else if let Some(x) = o.k58.as_ref() {
                            Some(direct3d_12::UnknownRef::QueryHeap(x))
                        } else if let Some(x) = o.k59.as_ref() {
                            Some(direct3d_12::UnknownRef::Resource(x))
                        } else if let Some(x) = o.k60.as_ref() {
                            Some(direct3d_12::UnknownRef::RootSignature(x))
                        } else {
                            None
                        };
                        let answer = direct3d_12::Direct3D12::create_device(
                            &o.api,
                            v1,
                            direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                            &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
                    if o.k56.is_none() {
                        o.k56 = Some(p0);
                    }
                }
            }
            // D3D12CreateDevice for PipelineState
            if by_id && (o.k57.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let v1 = if let Some(x) = o.k51.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandAllocator(x))
                        } else if let Some(x) = o.k52.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandQueue(x))
                        } else if let Some(x) = o.k53.as_ref() {
                            Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                        } else if let Some(x) = o.k54.as_ref() {
                            Some(direct3d_12::UnknownRef::Device(x))
                        } else if let Some(x) = o.k55.as_ref() {
                            Some(direct3d_12::UnknownRef::Fence(x))
                        } else if let Some(x) = o.k56.as_ref() {
                            Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                        } else if let Some(x) = o.k57.as_ref() {
                            Some(direct3d_12::UnknownRef::PipelineState(x))
                        } else if let Some(x) = o.k58.as_ref() {
                            Some(direct3d_12::UnknownRef::QueryHeap(x))
                        } else if let Some(x) = o.k59.as_ref() {
                            Some(direct3d_12::UnknownRef::Resource(x))
                        } else if let Some(x) = o.k60.as_ref() {
                            Some(direct3d_12::UnknownRef::RootSignature(x))
                        } else {
                            None
                        };
                        let answer = direct3d_12::Direct3D12::create_device(
                            &o.api,
                            v1,
                            direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                            &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
                    if o.k57.is_none() {
                        o.k57 = Some(p0);
                    }
                }
            }
            // D3D12CreateDevice for QueryHeap
            if by_id && (o.k58.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let v1 = if let Some(x) = o.k51.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandAllocator(x))
                        } else if let Some(x) = o.k52.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandQueue(x))
                        } else if let Some(x) = o.k53.as_ref() {
                            Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                        } else if let Some(x) = o.k54.as_ref() {
                            Some(direct3d_12::UnknownRef::Device(x))
                        } else if let Some(x) = o.k55.as_ref() {
                            Some(direct3d_12::UnknownRef::Fence(x))
                        } else if let Some(x) = o.k56.as_ref() {
                            Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                        } else if let Some(x) = o.k57.as_ref() {
                            Some(direct3d_12::UnknownRef::PipelineState(x))
                        } else if let Some(x) = o.k58.as_ref() {
                            Some(direct3d_12::UnknownRef::QueryHeap(x))
                        } else if let Some(x) = o.k59.as_ref() {
                            Some(direct3d_12::UnknownRef::Resource(x))
                        } else if let Some(x) = o.k60.as_ref() {
                            Some(direct3d_12::UnknownRef::RootSignature(x))
                        } else {
                            None
                        };
                        let answer = direct3d_12::Direct3D12::create_device(
                            &o.api,
                            v1,
                            direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                            &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
                    if o.k58.is_none() {
                        o.k58 = Some(p0);
                    }
                }
            }
            // D3D12CreateDevice for Resource
            if by_id && (o.k59.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let v1 = if let Some(x) = o.k51.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandAllocator(x))
                        } else if let Some(x) = o.k52.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandQueue(x))
                        } else if let Some(x) = o.k53.as_ref() {
                            Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                        } else if let Some(x) = o.k54.as_ref() {
                            Some(direct3d_12::UnknownRef::Device(x))
                        } else if let Some(x) = o.k55.as_ref() {
                            Some(direct3d_12::UnknownRef::Fence(x))
                        } else if let Some(x) = o.k56.as_ref() {
                            Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                        } else if let Some(x) = o.k57.as_ref() {
                            Some(direct3d_12::UnknownRef::PipelineState(x))
                        } else if let Some(x) = o.k58.as_ref() {
                            Some(direct3d_12::UnknownRef::QueryHeap(x))
                        } else if let Some(x) = o.k59.as_ref() {
                            Some(direct3d_12::UnknownRef::Resource(x))
                        } else if let Some(x) = o.k60.as_ref() {
                            Some(direct3d_12::UnknownRef::RootSignature(x))
                        } else {
                            None
                        };
                        let answer = direct3d_12::Direct3D12::create_device(
                            &o.api,
                            v1,
                            direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                            &direct3d_12::constants::IID_ID3D12_RESOURCE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
                    if o.k59.is_none() {
                        o.k59 = Some(p0);
                    }
                }
            }
            // D3D12CreateDevice for RootSignature
            if by_id && (o.k60.is_none()) {
                let answer = {
                    let o = &*o;
                    made(|| {
                        let v1 = if let Some(x) = o.k51.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandAllocator(x))
                        } else if let Some(x) = o.k52.as_ref() {
                            Some(direct3d_12::UnknownRef::CommandQueue(x))
                        } else if let Some(x) = o.k53.as_ref() {
                            Some(direct3d_12::UnknownRef::DescriptorHeap(x))
                        } else if let Some(x) = o.k54.as_ref() {
                            Some(direct3d_12::UnknownRef::Device(x))
                        } else if let Some(x) = o.k55.as_ref() {
                            Some(direct3d_12::UnknownRef::Fence(x))
                        } else if let Some(x) = o.k56.as_ref() {
                            Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
                        } else if let Some(x) = o.k57.as_ref() {
                            Some(direct3d_12::UnknownRef::PipelineState(x))
                        } else if let Some(x) = o.k58.as_ref() {
                            Some(direct3d_12::UnknownRef::QueryHeap(x))
                        } else if let Some(x) = o.k59.as_ref() {
                            Some(direct3d_12::UnknownRef::Resource(x))
                        } else if let Some(x) = o.k60.as_ref() {
                            Some(direct3d_12::UnknownRef::RootSignature(x))
                        } else {
                            None
                        };
                        let answer = direct3d_12::Direct3D12::create_device(
                            &o.api,
                            v1,
                            direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                            &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                        );
                        answer.ok()
                    })
                };
                if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
                    if o.k60.is_none() {
                        o.k60 = Some(p0);
                    }
                }
            }
            if o.kinds_held() == before {
                break;
            }
        }
    }

    // ID3D12Device::CreateCommandQueue for CommandAllocator, a second time
    if o.s51.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.s51 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_ALLOCATOR_KIND,
                "ID3D12Device::CreateCommandQueue for CommandAllocator",
            ));
        }
    }
    // ID3D12Device::CreateCommandQueue for CommandQueue, a second time
    if o.s52.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.s52 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_QUEUE_KIND,
                "ID3D12Device::CreateCommandQueue for CommandQueue",
            ));
        }
    }
    // ID3D12Device::CreateCommandQueue for DescriptorHeap, a second time
    if o.s53.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
            o.s53 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DESCRIPTOR_HEAP_KIND,
                "ID3D12Device::CreateCommandQueue for DescriptorHeap",
            ));
        }
    }
    // ID3D12Device::CreateCommandQueue for Device, a second time
    if o.s54.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_DEVICE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
            o.s54 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DEVICE_KIND,
                "ID3D12Device::CreateCommandQueue for Device",
            ));
        }
    }
    // ID3D12Device::CreateCommandQueue for Fence, a second time
    if o.s55.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.s55 = Some(p0);
            o.seconds.push((
                direct3d_12::names::FENCE_KIND,
                "ID3D12Device::CreateCommandQueue for Fence",
            ));
        }
    }
    // ID3D12Device::CreateCommandQueue for GraphicsCommandList, a second time
    if o.s56.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.s56 = Some(p0);
            o.seconds.push((
                direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                "ID3D12Device::CreateCommandQueue for GraphicsCommandList",
            ));
        }
    }
    // ID3D12Device::CreateCommandQueue for PipelineState, a second time
    if o.s57.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.s57 = Some(p0);
            o.seconds.push((
                direct3d_12::names::PIPELINE_STATE_KIND,
                "ID3D12Device::CreateCommandQueue for PipelineState",
            ));
        }
    }
    // ID3D12Device::CreateCommandQueue for QueryHeap, a second time
    if o.s58.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.s58 = Some(p0);
            o.seconds.push((
                direct3d_12::names::QUERY_HEAP_KIND,
                "ID3D12Device::CreateCommandQueue for QueryHeap",
            ));
        }
    }
    // ID3D12Device::CreateCommandQueue for Resource, a second time
    if o.s59.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.s59 = Some(p0);
            o.seconds.push((
                direct3d_12::names::RESOURCE_KIND,
                "ID3D12Device::CreateCommandQueue for Resource",
            ));
        }
    }
    // ID3D12Device::CreateCommandQueue for RootSignature, a second time
    if o.s60.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.s60 = Some(p0);
            o.seconds.push((
                direct3d_12::names::ROOT_SIGNATURE_KIND,
                "ID3D12Device::CreateCommandQueue for RootSignature",
            ));
        }
    }
    // ID3D12Device::CreateCommandAllocator for CommandAllocator, a second time
    if o.s51.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.s51 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_ALLOCATOR_KIND,
                "ID3D12Device::CreateCommandAllocator for CommandAllocator",
            ));
        }
    }
    // ID3D12Device::CreateCommandAllocator for CommandQueue, a second time
    if o.s52.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.s52 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_QUEUE_KIND,
                "ID3D12Device::CreateCommandAllocator for CommandQueue",
            ));
        }
    }
    // ID3D12Device::CreateCommandAllocator for DescriptorHeap, a second time
    if o.s53.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
            o.s53 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DESCRIPTOR_HEAP_KIND,
                "ID3D12Device::CreateCommandAllocator for DescriptorHeap",
            ));
        }
    }
    // ID3D12Device::CreateCommandAllocator for Device, a second time
    if o.s54.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_DEVICE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
            o.s54 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DEVICE_KIND,
                "ID3D12Device::CreateCommandAllocator for Device",
            ));
        }
    }
    // ID3D12Device::CreateCommandAllocator for Fence, a second time
    if o.s55.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.s55 = Some(p0);
            o.seconds.push((
                direct3d_12::names::FENCE_KIND,
                "ID3D12Device::CreateCommandAllocator for Fence",
            ));
        }
    }
    // ID3D12Device::CreateCommandAllocator for GraphicsCommandList, a second time
    if o.s56.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.s56 = Some(p0);
            o.seconds.push((
                direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                "ID3D12Device::CreateCommandAllocator for GraphicsCommandList",
            ));
        }
    }
    // ID3D12Device::CreateCommandAllocator for PipelineState, a second time
    if o.s57.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.s57 = Some(p0);
            o.seconds.push((
                direct3d_12::names::PIPELINE_STATE_KIND,
                "ID3D12Device::CreateCommandAllocator for PipelineState",
            ));
        }
    }
    // ID3D12Device::CreateCommandAllocator for QueryHeap, a second time
    if o.s58.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.s58 = Some(p0);
            o.seconds.push((
                direct3d_12::names::QUERY_HEAP_KIND,
                "ID3D12Device::CreateCommandAllocator for QueryHeap",
            ));
        }
    }
    // ID3D12Device::CreateCommandAllocator for Resource, a second time
    if o.s59.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.s59 = Some(p0);
            o.seconds.push((
                direct3d_12::names::RESOURCE_KIND,
                "ID3D12Device::CreateCommandAllocator for Resource",
            ));
        }
    }
    // ID3D12Device::CreateCommandAllocator for RootSignature, a second time
    if o.s60.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.s60 = Some(p0);
            o.seconds.push((
                direct3d_12::names::ROOT_SIGNATURE_KIND,
                "ID3D12Device::CreateCommandAllocator for RootSignature",
            ));
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for CommandAllocator, a second time
    if o.s51.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.s51 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_ALLOCATOR_KIND,
                "ID3D12Device::CreateGraphicsPipelineState for CommandAllocator",
            ));
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for CommandQueue, a second time
    if o.s52.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.s52 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_QUEUE_KIND,
                "ID3D12Device::CreateGraphicsPipelineState for CommandQueue",
            ));
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for DescriptorHeap, a second time
    if o.s53.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
            o.s53 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DESCRIPTOR_HEAP_KIND,
                "ID3D12Device::CreateGraphicsPipelineState for DescriptorHeap",
            ));
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for Device, a second time
    if o.s54.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_DEVICE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
            o.s54 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DEVICE_KIND,
                "ID3D12Device::CreateGraphicsPipelineState for Device",
            ));
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for Fence, a second time
    if o.s55.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_FENCE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.s55 = Some(p0);
            o.seconds.push((
                direct3d_12::names::FENCE_KIND,
                "ID3D12Device::CreateGraphicsPipelineState for Fence",
            ));
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for GraphicsCommandList, a second time
    if o.s56.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.s56 = Some(p0);
            o.seconds.push((
                direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                "ID3D12Device::CreateGraphicsPipelineState for GraphicsCommandList",
            ));
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for PipelineState, a second time
    if o.s57.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.s57 = Some(p0);
            o.seconds.push((
                direct3d_12::names::PIPELINE_STATE_KIND,
                "ID3D12Device::CreateGraphicsPipelineState for PipelineState",
            ));
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for QueryHeap, a second time
    if o.s58.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_QUERY_HEAP);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.s58 = Some(p0);
            o.seconds.push((
                direct3d_12::names::QUERY_HEAP_KIND,
                "ID3D12Device::CreateGraphicsPipelineState for QueryHeap",
            ));
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for Resource, a second time
    if o.s59.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_RESOURCE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.s59 = Some(p0);
            o.seconds.push((
                direct3d_12::names::RESOURCE_KIND,
                "ID3D12Device::CreateGraphicsPipelineState for Resource",
            ));
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for RootSignature, a second time
    if o.s60.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.s60 = Some(p0);
            o.seconds.push((
                direct3d_12::names::ROOT_SIGNATURE_KIND,
                "ID3D12Device::CreateGraphicsPipelineState for RootSignature",
            ));
        }
    }
    // ID3D12Device::CreateComputePipelineState for CommandAllocator, a second time
    if o.s51.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &direct3d_12::structures::ComputePipelineStateDesc {
                        root_signature: o.k60.as_ref(),
                        cs: direct3d_12::structures::ShaderBytecode {
                            shader_bytecode: vec![drawn.draw::<u8>()],
                        },
                        node_mask: drawn.draw::<u32>(),
                        cached_pso: direct3d_12::structures::CachedPipelineState {
                            cached_blob: vec![drawn.draw::<u8>()],
                        },
                        flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.s51 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_ALLOCATOR_KIND,
                "ID3D12Device::CreateComputePipelineState for CommandAllocator",
            ));
        }
    }
    // ID3D12Device::CreateComputePipelineState for CommandQueue, a second time
    if o.s52.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &direct3d_12::structures::ComputePipelineStateDesc {
                        root_signature: o.k60.as_ref(),
                        cs: direct3d_12::structures::ShaderBytecode {
                            shader_bytecode: vec![drawn.draw::<u8>()],
                        },
                        node_mask: drawn.draw::<u32>(),
                        cached_pso: direct3d_12::structures::CachedPipelineState {
                            cached_blob: vec![drawn.draw::<u8>()],
                        },
                        flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.s52 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_QUEUE_KIND,
                "ID3D12Device::CreateComputePipelineState for CommandQueue",
            ));
        }
    }
    // ID3D12Device::CreateComputePipelineState for DescriptorHeap, a second time
    if o.s53.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &direct3d_12::structures::ComputePipelineStateDesc {
                        root_signature: o.k60.as_ref(),
                        cs: direct3d_12::structures::ShaderBytecode {
                            shader_bytecode: vec![drawn.draw::<u8>()],
                        },
                        node_mask: drawn.draw::<u32>(),
                        cached_pso: direct3d_12::structures::CachedPipelineState {
                            cached_blob: vec![drawn.draw::<u8>()],
                        },
                        flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                    },
                    &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
            o.s53 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DESCRIPTOR_HEAP_KIND,
                "ID3D12Device::CreateComputePipelineState for DescriptorHeap",
            ));
        }
    }
    // ID3D12Device::CreateComputePipelineState for Device, a second time
    if o.s54.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &direct3d_12::structures::ComputePipelineStateDesc {
                        root_signature: o.k60.as_ref(),
                        cs: direct3d_12::structures::ShaderBytecode {
                            shader_bytecode: vec![drawn.draw::<u8>()],
                        },
                        node_mask: drawn.draw::<u32>(),
                        cached_pso: direct3d_12::structures::CachedPipelineState {
                            cached_blob: vec![drawn.draw::<u8>()],
                        },
                        flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                    },
                    &direct3d_12::constants::IID_ID3D12_DEVICE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
            o.s54 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DEVICE_KIND,
                "ID3D12Device::CreateComputePipelineState for Device",
            ));
        }
    }
    // ID3D12Device::CreateComputePipelineState for Fence, a second time
    if o.s55.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &direct3d_12::structures::ComputePipelineStateDesc {
                        root_signature: o.k60.as_ref(),
                        cs: direct3d_12::structures::ShaderBytecode {
                            shader_bytecode: vec![drawn.draw::<u8>()],
                        },
                        node_mask: drawn.draw::<u32>(),
                        cached_pso: direct3d_12::structures::CachedPipelineState {
                            cached_blob: vec![drawn.draw::<u8>()],
                        },
                        flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                    },
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.s55 = Some(p0);
            o.seconds.push((
                direct3d_12::names::FENCE_KIND,
                "ID3D12Device::CreateComputePipelineState for Fence",
            ));
        }
    }
    // ID3D12Device::CreateComputePipelineState for GraphicsCommandList, a second time
    if o.s56.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &direct3d_12::structures::ComputePipelineStateDesc {
                        root_signature: o.k60.as_ref(),
                        cs: direct3d_12::structures::ShaderBytecode {
                            shader_bytecode: vec![drawn.draw::<u8>()],
                        },
                        node_mask: drawn.draw::<u32>(),
                        cached_pso: direct3d_12::structures::CachedPipelineState {
                            cached_blob: vec![drawn.draw::<u8>()],
                        },
                        flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                    },
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.s56 = Some(p0);
            o.seconds.push((
                direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                "ID3D12Device::CreateComputePipelineState for GraphicsCommandList",
            ));
        }
    }
    // ID3D12Device::CreateComputePipelineState for PipelineState, a second time
    if o.s57.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &direct3d_12::structures::ComputePipelineStateDesc {
                        root_signature: o.k60.as_ref(),
                        cs: direct3d_12::structures::ShaderBytecode {
                            shader_bytecode: vec![drawn.draw::<u8>()],
                        },
                        node_mask: drawn.draw::<u32>(),
                        cached_pso: direct3d_12::structures::CachedPipelineState {
                            cached_blob: vec![drawn.draw::<u8>()],
                        },
                        flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                    },
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.s57 = Some(p0);
            o.seconds.push((
                direct3d_12::names::PIPELINE_STATE_KIND,
                "ID3D12Device::CreateComputePipelineState for PipelineState",
            ));
        }
    }
    // ID3D12Device::CreateComputePipelineState for QueryHeap, a second time
    if o.s58.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &direct3d_12::structures::ComputePipelineStateDesc {
                        root_signature: o.k60.as_ref(),
                        cs: direct3d_12::structures::ShaderBytecode {
                            shader_bytecode: vec![drawn.draw::<u8>()],
                        },
                        node_mask: drawn.draw::<u32>(),
                        cached_pso: direct3d_12::structures::CachedPipelineState {
                            cached_blob: vec![drawn.draw::<u8>()],
                        },
                        flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                    },
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.s58 = Some(p0);
            o.seconds.push((
                direct3d_12::names::QUERY_HEAP_KIND,
                "ID3D12Device::CreateComputePipelineState for QueryHeap",
            ));
        }
    }
    // ID3D12Device::CreateComputePipelineState for Resource, a second time
    if o.s59.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &direct3d_12::structures::ComputePipelineStateDesc {
                        root_signature: o.k60.as_ref(),
                        cs: direct3d_12::structures::ShaderBytecode {
                            shader_bytecode: vec![drawn.draw::<u8>()],
                        },
                        node_mask: drawn.draw::<u32>(),
                        cached_pso: direct3d_12::structures::CachedPipelineState {
                            cached_blob: vec![drawn.draw::<u8>()],
                        },
                        flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                    },
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.s59 = Some(p0);
            o.seconds.push((
                direct3d_12::names::RESOURCE_KIND,
                "ID3D12Device::CreateComputePipelineState for Resource",
            ));
        }
    }
    // ID3D12Device::CreateComputePipelineState for RootSignature, a second time
    if o.s60.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &direct3d_12::structures::ComputePipelineStateDesc {
                        root_signature: o.k60.as_ref(),
                        cs: direct3d_12::structures::ShaderBytecode {
                            shader_bytecode: vec![drawn.draw::<u8>()],
                        },
                        node_mask: drawn.draw::<u32>(),
                        cached_pso: direct3d_12::structures::CachedPipelineState {
                            cached_blob: vec![drawn.draw::<u8>()],
                        },
                        flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                    },
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.s60 = Some(p0);
            o.seconds.push((
                direct3d_12::names::ROOT_SIGNATURE_KIND,
                "ID3D12Device::CreateComputePipelineState for RootSignature",
            ));
        }
    }
    // ID3D12Device::CreateCommandList for CommandAllocator, a second time
    if o.s51.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.s51 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_ALLOCATOR_KIND,
                "ID3D12Device::CreateCommandList for CommandAllocator",
            ));
        }
    }
    // ID3D12Device::CreateCommandList for CommandQueue, a second time
    if o.s52.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.s52 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_QUEUE_KIND,
                "ID3D12Device::CreateCommandList for CommandQueue",
            ));
        }
    }
    // ID3D12Device::CreateCommandList for DescriptorHeap, a second time
    if o.s53.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
            o.s53 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DESCRIPTOR_HEAP_KIND,
                "ID3D12Device::CreateCommandList for DescriptorHeap",
            ));
        }
    }
    // ID3D12Device::CreateCommandList for Device, a second time
    if o.s54.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_DEVICE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
            o.s54 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DEVICE_KIND,
                "ID3D12Device::CreateCommandList for Device",
            ));
        }
    }
    // ID3D12Device::CreateCommandList for Fence, a second time
    if o.s55.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.s55 = Some(p0);
            o.seconds.push((
                direct3d_12::names::FENCE_KIND,
                "ID3D12Device::CreateCommandList for Fence",
            ));
        }
    }
    // ID3D12Device::CreateCommandList for GraphicsCommandList, a second time
    if o.s56.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.s56 = Some(p0);
            o.seconds.push((
                direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                "ID3D12Device::CreateCommandList for GraphicsCommandList",
            ));
        }
    }
    // ID3D12Device::CreateCommandList for PipelineState, a second time
    if o.s57.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.s57 = Some(p0);
            o.seconds.push((
                direct3d_12::names::PIPELINE_STATE_KIND,
                "ID3D12Device::CreateCommandList for PipelineState",
            ));
        }
    }
    // ID3D12Device::CreateCommandList for QueryHeap, a second time
    if o.s58.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.s58 = Some(p0);
            o.seconds.push((
                direct3d_12::names::QUERY_HEAP_KIND,
                "ID3D12Device::CreateCommandList for QueryHeap",
            ));
        }
    }
    // ID3D12Device::CreateCommandList for Resource, a second time
    if o.s59.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.s59 = Some(p0);
            o.seconds.push((
                direct3d_12::names::RESOURCE_KIND,
                "ID3D12Device::CreateCommandList for Resource",
            ));
        }
    }
    // ID3D12Device::CreateCommandList for RootSignature, a second time
    if o.s60.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.s60 = Some(p0);
            o.seconds.push((
                direct3d_12::names::ROOT_SIGNATURE_KIND,
                "ID3D12Device::CreateCommandList for RootSignature",
            ));
        }
    }
    // ID3D12Device::CreateDescriptorHeap for CommandAllocator, a second time
    if o.s51.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.s51 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_ALLOCATOR_KIND,
                "ID3D12Device::CreateDescriptorHeap for CommandAllocator",
            ));
        }
    }
    // ID3D12Device::CreateDescriptorHeap for CommandQueue, a second time
    if o.s52.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.s52 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_QUEUE_KIND,
                "ID3D12Device::CreateDescriptorHeap for CommandQueue",
            ));
        }
    }
    // ID3D12Device::CreateDescriptorHeap for DescriptorHeap, a second time
    if o.s53.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
            o.s53 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DESCRIPTOR_HEAP_KIND,
                "ID3D12Device::CreateDescriptorHeap for DescriptorHeap",
            ));
        }
    }
    // ID3D12Device::CreateDescriptorHeap for Device, a second time
    if o.s54.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_DEVICE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
            o.s54 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DEVICE_KIND,
                "ID3D12Device::CreateDescriptorHeap for Device",
            ));
        }
    }
    // ID3D12Device::CreateDescriptorHeap for Fence, a second time
    if o.s55.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.s55 = Some(p0);
            o.seconds.push((
                direct3d_12::names::FENCE_KIND,
                "ID3D12Device::CreateDescriptorHeap for Fence",
            ));
        }
    }
    // ID3D12Device::CreateDescriptorHeap for GraphicsCommandList, a second time
    if o.s56.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.s56 = Some(p0);
            o.seconds.push((
                direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                "ID3D12Device::CreateDescriptorHeap for GraphicsCommandList",
            ));
        }
    }
    // ID3D12Device::CreateDescriptorHeap for PipelineState, a second time
    if o.s57.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.s57 = Some(p0);
            o.seconds.push((
                direct3d_12::names::PIPELINE_STATE_KIND,
                "ID3D12Device::CreateDescriptorHeap for PipelineState",
            ));
        }
    }
    // ID3D12Device::CreateDescriptorHeap for QueryHeap, a second time
    if o.s58.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.s58 = Some(p0);
            o.seconds.push((
                direct3d_12::names::QUERY_HEAP_KIND,
                "ID3D12Device::CreateDescriptorHeap for QueryHeap",
            ));
        }
    }
    // ID3D12Device::CreateDescriptorHeap for Resource, a second time
    if o.s59.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.s59 = Some(p0);
            o.seconds.push((
                direct3d_12::names::RESOURCE_KIND,
                "ID3D12Device::CreateDescriptorHeap for Resource",
            ));
        }
    }
    // ID3D12Device::CreateDescriptorHeap for RootSignature, a second time
    if o.s60.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.s60 = Some(p0);
            o.seconds.push((
                direct3d_12::names::ROOT_SIGNATURE_KIND,
                "ID3D12Device::CreateDescriptorHeap for RootSignature",
            ));
        }
    }
    // ID3D12Device::CreateRootSignature for CommandAllocator, a second time
    if o.s51.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.s51 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_ALLOCATOR_KIND,
                "ID3D12Device::CreateRootSignature for CommandAllocator",
            ));
        }
    }
    // ID3D12Device::CreateRootSignature for CommandQueue, a second time
    if o.s52.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.s52 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_QUEUE_KIND,
                "ID3D12Device::CreateRootSignature for CommandQueue",
            ));
        }
    }
    // ID3D12Device::CreateRootSignature for DescriptorHeap, a second time
    if o.s53.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
            o.s53 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DESCRIPTOR_HEAP_KIND,
                "ID3D12Device::CreateRootSignature for DescriptorHeap",
            ));
        }
    }
    // ID3D12Device::CreateRootSignature for Device, a second time
    if o.s54.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_DEVICE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
            o.s54 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DEVICE_KIND,
                "ID3D12Device::CreateRootSignature for Device",
            ));
        }
    }
    // ID3D12Device::CreateRootSignature for Fence, a second time
    if o.s55.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.s55 = Some(p0);
            o.seconds.push((
                direct3d_12::names::FENCE_KIND,
                "ID3D12Device::CreateRootSignature for Fence",
            ));
        }
    }
    // ID3D12Device::CreateRootSignature for GraphicsCommandList, a second time
    if o.s56.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.s56 = Some(p0);
            o.seconds.push((
                direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                "ID3D12Device::CreateRootSignature for GraphicsCommandList",
            ));
        }
    }
    // ID3D12Device::CreateRootSignature for PipelineState, a second time
    if o.s57.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.s57 = Some(p0);
            o.seconds.push((
                direct3d_12::names::PIPELINE_STATE_KIND,
                "ID3D12Device::CreateRootSignature for PipelineState",
            ));
        }
    }
    // ID3D12Device::CreateRootSignature for QueryHeap, a second time
    if o.s58.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.s58 = Some(p0);
            o.seconds.push((
                direct3d_12::names::QUERY_HEAP_KIND,
                "ID3D12Device::CreateRootSignature for QueryHeap",
            ));
        }
    }
    // ID3D12Device::CreateRootSignature for Resource, a second time
    if o.s59.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.s59 = Some(p0);
            o.seconds.push((
                direct3d_12::names::RESOURCE_KIND,
                "ID3D12Device::CreateRootSignature for Resource",
            ));
        }
    }
    // ID3D12Device::CreateRootSignature for RootSignature, a second time
    if o.s60.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.s60 = Some(p0);
            o.seconds.push((
                direct3d_12::names::ROOT_SIGNATURE_KIND,
                "ID3D12Device::CreateRootSignature for RootSignature",
            ));
        }
    }
    // ID3D12Device::CreateCommittedResource for CommandAllocator, a second time
    if o.s51.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.s51 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_ALLOCATOR_KIND,
                "ID3D12Device::CreateCommittedResource for CommandAllocator",
            ));
        }
    }
    // ID3D12Device::CreateCommittedResource for CommandQueue, a second time
    if o.s52.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.s52 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_QUEUE_KIND,
                "ID3D12Device::CreateCommittedResource for CommandQueue",
            ));
        }
    }
    // ID3D12Device::CreateCommittedResource for DescriptorHeap, a second time
    if o.s53.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
            o.s53 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DESCRIPTOR_HEAP_KIND,
                "ID3D12Device::CreateCommittedResource for DescriptorHeap",
            ));
        }
    }
    // ID3D12Device::CreateCommittedResource for Device, a second time
    if o.s54.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_DEVICE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
            o.s54 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DEVICE_KIND,
                "ID3D12Device::CreateCommittedResource for Device",
            ));
        }
    }
    // ID3D12Device::CreateCommittedResource for Fence, a second time
    if o.s55.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_FENCE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.s55 = Some(p0);
            o.seconds.push((
                direct3d_12::names::FENCE_KIND,
                "ID3D12Device::CreateCommittedResource for Fence",
            ));
        }
    }
    // ID3D12Device::CreateCommittedResource for GraphicsCommandList, a second time
    if o.s56.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.s56 = Some(p0);
            o.seconds.push((
                direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                "ID3D12Device::CreateCommittedResource for GraphicsCommandList",
            ));
        }
    }
    // ID3D12Device::CreateCommittedResource for PipelineState, a second time
    if o.s57.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.s57 = Some(p0);
            o.seconds.push((
                direct3d_12::names::PIPELINE_STATE_KIND,
                "ID3D12Device::CreateCommittedResource for PipelineState",
            ));
        }
    }
    // ID3D12Device::CreateCommittedResource for QueryHeap, a second time
    if o.s58.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_QUERY_HEAP);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.s58 = Some(p0);
            o.seconds.push((
                direct3d_12::names::QUERY_HEAP_KIND,
                "ID3D12Device::CreateCommittedResource for QueryHeap",
            ));
        }
    }
    // ID3D12Device::CreateCommittedResource for Resource, a second time
    if o.s59.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_RESOURCE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.s59 = Some(p0);
            o.seconds.push((
                direct3d_12::names::RESOURCE_KIND,
                "ID3D12Device::CreateCommittedResource for Resource",
            ));
        }
    }
    // ID3D12Device::CreateCommittedResource for RootSignature, a second time
    if o.s60.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.s60 = Some(p0);
            o.seconds.push((
                direct3d_12::names::ROOT_SIGNATURE_KIND,
                "ID3D12Device::CreateCommittedResource for RootSignature",
            ));
        }
    }
    // ID3D12Device::CreateFence for CommandAllocator, a second time
    if o.s51.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.s51 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_ALLOCATOR_KIND,
                "ID3D12Device::CreateFence for CommandAllocator",
            ));
        }
    }
    // ID3D12Device::CreateFence for CommandQueue, a second time
    if o.s52.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.s52 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_QUEUE_KIND,
                "ID3D12Device::CreateFence for CommandQueue",
            ));
        }
    }
    // ID3D12Device::CreateFence for DescriptorHeap, a second time
    if o.s53.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
            o.s53 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DESCRIPTOR_HEAP_KIND,
                "ID3D12Device::CreateFence for DescriptorHeap",
            ));
        }
    }
    // ID3D12Device::CreateFence for Device, a second time
    if o.s54.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_DEVICE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
            o.s54 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DEVICE_KIND,
                "ID3D12Device::CreateFence for Device",
            ));
        }
    }
    // ID3D12Device::CreateFence for Fence, a second time
    if o.s55.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.s55 = Some(p0);
            o.seconds.push((
                direct3d_12::names::FENCE_KIND,
                "ID3D12Device::CreateFence for Fence",
            ));
        }
    }
    // ID3D12Device::CreateFence for GraphicsCommandList, a second time
    if o.s56.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.s56 = Some(p0);
            o.seconds.push((
                direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                "ID3D12Device::CreateFence for GraphicsCommandList",
            ));
        }
    }
    // ID3D12Device::CreateFence for PipelineState, a second time
    if o.s57.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.s57 = Some(p0);
            o.seconds.push((
                direct3d_12::names::PIPELINE_STATE_KIND,
                "ID3D12Device::CreateFence for PipelineState",
            ));
        }
    }
    // ID3D12Device::CreateFence for QueryHeap, a second time
    if o.s58.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.s58 = Some(p0);
            o.seconds.push((
                direct3d_12::names::QUERY_HEAP_KIND,
                "ID3D12Device::CreateFence for QueryHeap",
            ));
        }
    }
    // ID3D12Device::CreateFence for Resource, a second time
    if o.s59.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.s59 = Some(p0);
            o.seconds.push((
                direct3d_12::names::RESOURCE_KIND,
                "ID3D12Device::CreateFence for Resource",
            ));
        }
    }
    // ID3D12Device::CreateFence for RootSignature, a second time
    if o.s60.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.s60 = Some(p0);
            o.seconds.push((
                direct3d_12::names::ROOT_SIGNATURE_KIND,
                "ID3D12Device::CreateFence for RootSignature",
            ));
        }
    }
    // ID3D12Device::CreateQueryHeap for CommandAllocator, a second time
    if o.s51.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.s51 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_ALLOCATOR_KIND,
                "ID3D12Device::CreateQueryHeap for CommandAllocator",
            ));
        }
    }
    // ID3D12Device::CreateQueryHeap for CommandQueue, a second time
    if o.s52.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.s52 = Some(p0);
            o.seconds.push((
                direct3d_12::names::COMMAND_QUEUE_KIND,
                "ID3D12Device::CreateQueryHeap for CommandQueue",
            ));
        }
    }
    // ID3D12Device::CreateQueryHeap for DescriptorHeap, a second time
    if o.s53.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::DescriptorHeap(p0)) = answer {
            o.s53 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DESCRIPTOR_HEAP_KIND,
                "ID3D12Device::CreateQueryHeap for DescriptorHeap",
            ));
        }
    }
    // ID3D12Device::CreateQueryHeap for Device, a second time
    if o.s54.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_DEVICE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Device(p0)) = answer {
            o.s54 = Some(p0);
            o.seconds.push((
                direct3d_12::names::DEVICE_KIND,
                "ID3D12Device::CreateQueryHeap for Device",
            ));
        }
    }
    // ID3D12Device::CreateQueryHeap for Fence, a second time
    if o.s55.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.s55 = Some(p0);
            o.seconds.push((
                direct3d_12::names::FENCE_KIND,
                "ID3D12Device::CreateQueryHeap for Fence",
            ));
        }
    }
    // ID3D12Device::CreateQueryHeap for GraphicsCommandList, a second time
    if o.s56.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.s56 = Some(p0);
            o.seconds.push((
                direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
                "ID3D12Device::CreateQueryHeap for GraphicsCommandList",
            ));
        }
    }
    // ID3D12Device::CreateQueryHeap for PipelineState, a second time
    if o.s57.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.s57 = Some(p0);
            o.seconds.push((
                direct3d_12::names::PIPELINE_STATE_KIND,
                "ID3D12Device::CreateQueryHeap for PipelineState",
            ));
        }
    }
    // ID3D12Device::CreateQueryHeap for QueryHeap, a second time
    if o.s58.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.s58 = Some(p0);
            o.seconds.push((
                direct3d_12::names::QUERY_HEAP_KIND,
                "ID3D12Device::CreateQueryHeap for QueryHeap",
            ));
        }
    }
    // ID3D12Device::CreateQueryHeap for Resource, a second time
    if o.s59.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.s59 = Some(p0);
            o.seconds.push((
                direct3d_12::names::RESOURCE_KIND,
                "ID3D12Device::CreateQueryHeap for Resource",
            ));
        }
    }
    // ID3D12Device::CreateQueryHeap for RootSignature, a second time
    if o.s60.is_none() {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.s60 = Some(p0);
            o.seconds.push((
                direct3d_12::names::ROOT_SIGNATURE_KIND,
                "ID3D12Device::CreateQueryHeap for RootSignature",
            ));
        }
    }
    // A CommandAllocator made by the device (the descriptor line): the first of the device's makers that answers one.
    let mut remade = false;
    // ID3D12Device::CreateCommandQueue for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandAllocator for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateComputePipelineState for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &direct3d_12::structures::ComputePipelineStateDesc {
                        root_signature: o.k60.as_ref(),
                        cs: direct3d_12::structures::ShaderBytecode {
                            shader_bytecode: vec![drawn.draw::<u8>()],
                        },
                        node_mask: drawn.draw::<u32>(),
                        cached_pso: direct3d_12::structures::CachedPipelineState {
                            cached_blob: vec![drawn.draw::<u8>()],
                        },
                        flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandList for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateDescriptorHeap for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateRootSignature for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommittedResource for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateFence for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateQueryHeap for CommandAllocator
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandAllocator(p0)) = answer {
            o.k51 = Some(p0);
            remade = true;
        }
    }
    let _ = remade;
    // A CommandQueue made by the device (the descriptor line): the first of the device's makers that answers one.
    let mut remade = false;
    // ID3D12Device::CreateCommandQueue for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandAllocator for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateComputePipelineState for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &direct3d_12::structures::ComputePipelineStateDesc {
                        root_signature: o.k60.as_ref(),
                        cs: direct3d_12::structures::ShaderBytecode {
                            shader_bytecode: vec![drawn.draw::<u8>()],
                        },
                        node_mask: drawn.draw::<u32>(),
                        cached_pso: direct3d_12::structures::CachedPipelineState {
                            cached_blob: vec![drawn.draw::<u8>()],
                        },
                        flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandList for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateDescriptorHeap for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateRootSignature for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommittedResource for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateFence for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateQueryHeap for CommandQueue
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_QUEUE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::CommandQueue(p0)) = answer {
            o.k52 = Some(p0);
            remade = true;
        }
    }
    let _ = remade;
    // A Fence made by the device (the descriptor line): the first of the device's makers that answers one.
    let mut remade = false;
    // ID3D12Device::CreateCommandQueue for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandAllocator for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_FENCE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateComputePipelineState for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &direct3d_12::structures::ComputePipelineStateDesc {
                        root_signature: o.k60.as_ref(),
                        cs: direct3d_12::structures::ShaderBytecode {
                            shader_bytecode: vec![drawn.draw::<u8>()],
                        },
                        node_mask: drawn.draw::<u32>(),
                        cached_pso: direct3d_12::structures::CachedPipelineState {
                            cached_blob: vec![drawn.draw::<u8>()],
                        },
                        flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                    },
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandList for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateDescriptorHeap for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateRootSignature for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommittedResource for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_FENCE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateFence for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateQueryHeap for Fence
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_FENCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Fence(p0)) = answer {
            o.k55 = Some(p0);
            remade = true;
        }
    }
    let _ = remade;
    // A GraphicsCommandList made by the device (the descriptor line): the first of the device's makers that answers one.
    let mut remade = false;
    // ID3D12Device::CreateCommandQueue for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandAllocator for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateComputePipelineState for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &direct3d_12::structures::ComputePipelineStateDesc {
                        root_signature: o.k60.as_ref(),
                        cs: direct3d_12::structures::ShaderBytecode {
                            shader_bytecode: vec![drawn.draw::<u8>()],
                        },
                        node_mask: drawn.draw::<u32>(),
                        cached_pso: direct3d_12::structures::CachedPipelineState {
                            cached_blob: vec![drawn.draw::<u8>()],
                        },
                        flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                    },
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandList for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateDescriptorHeap for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateRootSignature for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommittedResource for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateFence for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateQueryHeap for GraphicsCommandList
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_GRAPHICS_COMMAND_LIST,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::GraphicsCommandList(p0)) = answer {
            o.k56 = Some(p0);
            remade = true;
        }
    }
    let _ = remade;
    // A PipelineState made by the device (the descriptor line): the first of the device's makers that answers one.
    let mut remade = false;
    // ID3D12Device::CreateCommandQueue for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandAllocator for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateComputePipelineState for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &direct3d_12::structures::ComputePipelineStateDesc {
                        root_signature: o.k60.as_ref(),
                        cs: direct3d_12::structures::ShaderBytecode {
                            shader_bytecode: vec![drawn.draw::<u8>()],
                        },
                        node_mask: drawn.draw::<u32>(),
                        cached_pso: direct3d_12::structures::CachedPipelineState {
                            cached_blob: vec![drawn.draw::<u8>()],
                        },
                        flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                    },
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandList for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateDescriptorHeap for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateRootSignature for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommittedResource for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateFence for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateQueryHeap for PipelineState
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_PIPELINE_STATE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::PipelineState(p0)) = answer {
            o.k57 = Some(p0);
            remade = true;
        }
    }
    let _ = remade;
    // A QueryHeap made by the device (the descriptor line): the first of the device's makers that answers one.
    let mut remade = false;
    // ID3D12Device::CreateCommandQueue for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandAllocator for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_QUERY_HEAP);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateComputePipelineState for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &direct3d_12::structures::ComputePipelineStateDesc {
                        root_signature: o.k60.as_ref(),
                        cs: direct3d_12::structures::ShaderBytecode {
                            shader_bytecode: vec![drawn.draw::<u8>()],
                        },
                        node_mask: drawn.draw::<u32>(),
                        cached_pso: direct3d_12::structures::CachedPipelineState {
                            cached_blob: vec![drawn.draw::<u8>()],
                        },
                        flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                    },
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandList for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateDescriptorHeap for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateRootSignature for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommittedResource for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_QUERY_HEAP);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateFence for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateQueryHeap for QueryHeap
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_QUERY_HEAP,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::QueryHeap(p0)) = answer {
            o.k58 = Some(p0);
            remade = true;
        }
    }
    let _ = remade;
    // A Resource made by the device (the descriptor line): the first of the device's makers that answers one.
    let mut remade = false;
    // ID3D12Device::CreateCommandQueue for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandAllocator for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_RESOURCE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateComputePipelineState for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &direct3d_12::structures::ComputePipelineStateDesc {
                        root_signature: o.k60.as_ref(),
                        cs: direct3d_12::structures::ShaderBytecode {
                            shader_bytecode: vec![drawn.draw::<u8>()],
                        },
                        node_mask: drawn.draw::<u32>(),
                        cached_pso: direct3d_12::structures::CachedPipelineState {
                            cached_blob: vec![drawn.draw::<u8>()],
                        },
                        flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                    },
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandList for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateDescriptorHeap for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateRootSignature for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommittedResource for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_RESOURCE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateFence for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateQueryHeap for Resource
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_RESOURCE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::Resource(p0)) = answer {
            o.k59 = Some(p0);
            remade = true;
        }
    }
    let _ = remade;
    // A RootSignature made by the device (the descriptor line): the first of the device's makers that answers one.
    let mut remade = false;
    // ID3D12Device::CreateCommandQueue for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_queue(
                    this,
                    &direct3d_12::structures::CommandQueueDesc {
                        type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        priority: drawn.draw::<i32>(),
                        flags:
                            direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandAllocator for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_allocator(
                    this,
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateGraphicsPipelineState for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateComputePipelineState for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &direct3d_12::structures::ComputePipelineStateDesc {
                        root_signature: o.k60.as_ref(),
                        cs: direct3d_12::structures::ShaderBytecode {
                            shader_bytecode: vec![drawn.draw::<u8>()],
                        },
                        node_mask: drawn.draw::<u32>(),
                        cached_pso: direct3d_12::structures::CachedPipelineState {
                            cached_blob: vec![drawn.draw::<u8>()],
                        },
                        flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                    },
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommandList for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let Some(v1) = o.k51.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_command_list(
                    this,
                    drawn.draw::<u32>(),
                    direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                    v1,
                    o.k57.as_ref(),
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateDescriptorHeap for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_descriptor_heap(
                    this,
                    &direct3d_12::structures::DescriptorHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER,
                        num_descriptors: drawn.draw::<u32>(),
                        flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateRootSignature for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &[drawn.draw::<u8>()],
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateCommittedResource for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE);
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateFence for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_fence(
                    this,
                    drawn.draw::<u64>(),
                    direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    // ID3D12Device::CreateQueryHeap for RootSignature
    if !remade {
        let answer = {
            let o = &*o;
            made(|| {
                let mut drawn = KnownValues::new();
                let Some(this) = o.k54.as_ref() else {
                    return Default::default();
                };
                let answer = direct3d_12::Device::create_query_heap(
                    this,
                    &direct3d_12::structures::QueryHeapDesc {
                        type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                        count: drawn.draw::<u32>(),
                        node_mask: drawn.draw::<u32>(),
                    },
                    &direct3d_12::constants::IID_ID3D12_ROOT_SIGNATURE,
                );
                answer.ok()
            })
        };
        if let Some(direct3d_12::UnknownObject::RootSignature(p0)) = answer {
            o.k60 = Some(p0);
            remade = true;
        }
    }
    let _ = remade;
    // The descriptor line's heaps (src/api.rs): one of each type its methods take.
    if o.d0.is_none()
        && let Some(device) = o.k54.as_ref()
    {
        let made = made(|| {
            direct3d_12::Device::create_descriptor_heap(
                device,
                &direct3d_12::structures::DescriptorHeapDesc {
                    type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                    num_descriptors: 2_u32,
                    flags: direct3d_12::enumerations::DescriptorHeapFlags(0),
                    node_mask: 1_u32,
                },
                &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
            )
            .ok()
        });
        o.d0 = match made {
            Some(direct3d_12::UnknownObject::DescriptorHeap(heap)) => Some(heap),
            _ => None,
        };
    }
    if o.g0.is_none()
        && let Some(device) = o.k54.as_ref()
    {
        let made = made(|| {
            direct3d_12::Device::create_descriptor_heap(
                device,
                &direct3d_12::structures::DescriptorHeapDesc {
                    type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                    num_descriptors: 2_u32,
                    flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                    node_mask: 1_u32,
                },
                &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
            )
            .ok()
        });
        o.g0 = match made {
            Some(direct3d_12::UnknownObject::DescriptorHeap(heap)) => Some(heap),
            _ => None,
        };
    }
    if o.d2.is_none()
        && let Some(device) = o.k54.as_ref()
    {
        let made = made(|| {
            direct3d_12::Device::create_descriptor_heap(
                device,
                &direct3d_12::structures::DescriptorHeapDesc {
                    type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_RTV,
                    num_descriptors: 2_u32,
                    flags: direct3d_12::enumerations::DescriptorHeapFlags(0),
                    node_mask: 1_u32,
                },
                &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
            )
            .ok()
        });
        o.d2 = match made {
            Some(direct3d_12::UnknownObject::DescriptorHeap(heap)) => Some(heap),
            _ => None,
        };
    }
    if o.d3.is_none()
        && let Some(device) = o.k54.as_ref()
    {
        let made = made(|| {
            direct3d_12::Device::create_descriptor_heap(
                device,
                &direct3d_12::structures::DescriptorHeapDesc {
                    type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_DSV,
                    num_descriptors: 2_u32,
                    flags: direct3d_12::enumerations::DescriptorHeapFlags(0),
                    node_mask: 1_u32,
                },
                &direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP,
            )
            .ok()
        });
        o.d3 = match made {
            Some(direct3d_12::UnknownObject::DescriptorHeap(heap)) => Some(heap),
            _ => None,
        };
    }
    // The GPU address line's buffer (src/api.rs `SUITE_BUFFER`).
    if o.b0.is_none()
        && let Some(device) = o.k54.as_ref()
    {
        let made = made(|| {
            direct3d_12::Device::create_committed_resource(
                device,
                &direct3d_12::structures::HeapProperties {
                    type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_UPLOAD,
                    cpu_page_property: direct3d_12::enumerations::CpuPageProperty(0),
                    memory_pool_preference: direct3d_12::enumerations::MemoryPool(0),
                    creation_node_mask: 1_u32,
                    visible_node_mask: 1_u32,
                },
                direct3d_12::enumerations::HeapFlags(0),
                &direct3d_12::structures::ResourceDesc {
                    dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER,
                    alignment: 0_u64,
                    width: 256_u64,
                    height: 1_u32,
                    depth_or_array_size: 1_u16,
                    mip_levels: 1_u16,
                    format: directx_graphics_infrastructure::enumerations::Format(0),
                    sample_desc: directx_graphics_infrastructure::structures::SampleDesc {
                        count: 1_u32,
                        quality: 0_u32,
                    },
                    layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
                    flags: direct3d_12::enumerations::ResourceFlags(0),
                },
                direct3d_12::enumerations::D3D12_RESOURCE_STATE_GENERIC_READ,
                None,
                &direct3d_12::constants::IID_ID3D12_RESOURCE,
            )
            .ok()
        });
        o.b0 = match made {
            Some(direct3d_12::UnknownObject::Resource(buffer)) => Some(buffer),
            _ => None,
        };
    }
    o.kinds_held()
}

/// Calls every method on every object held, and the exports, each answer checked, and notes in `answers` what each
/// method both glues carry to the implementation answered.
fn drive<A: direct3d_12::Direct3D12>(o: &Objects<A>, answers: &Answers) -> Driven {
    let mut driven = Driven::default();
    // ID3DBlob::GetBufferPointer on direct3d_common::Blob
    {
        let call_label = format!(
            "{} on {}",
            direct3d_common::names::ID3D_BLOB_GET_BUFFER_POINTER,
            direct3d_common::names::BLOB_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k0.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = direct3d_common::Blob::get_buffer_pointer(this);
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3DBlob::GetBufferSize on direct3d_common::Blob
    {
        let call_label = format!(
            "{} on {}",
            direct3d_common::names::ID3D_BLOB_GET_BUFFER_SIZE,
            direct3d_common::names::BLOB_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k0.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_common::Blob::get_buffer_size(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    direct3d_common::names::ID3D_BLOB_GET_BUFFER_SIZE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3DDestructionNotifier::RegisterDestructionCallback on direct3d_common::DestructionNotifier
    {
        let call_label = format!(
            "{} on {}",
            direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_REGISTER_DESTRUCTION_CALLBACK,
            direct3d_common::names::DESTRUCTION_NOTIFIER_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k1.as_ref() else {
                return Default::default();
            };
            let mut lent1 = bytes();
            let mut lent1_writer = MemoryWriter::new();
            failure_is_negative({
                let answer = direct3d_common::DestructionNotifier::register_destruction_callback(
                    this,
                    drawn.draw::<usize>(),
                    component_object_model::structures::HeldBytesMut {
                        bytes: &mut lent1,
                        memory_writer: &mut lent1_writer,
                    },
                );
                answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3DDestructionNotifier::UnregisterDestructionCallback on direct3d_common::DestructionNotifier
    {
        let call_label = format!(
            "{} on {}",
            direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_UNREGISTER_DESTRUCTION_CALLBACK,
            direct3d_common::names::DESTRUCTION_NOTIFIER_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k1.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = direct3d_common::DestructionNotifier::unregister_destruction_callback(this, drawn.draw::<u32>()); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_UNREGISTER_DESTRUCTION_CALLBACK, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12CommandAllocator::Reset on direct3d_12::CommandAllocator
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_COMMAND_ALLOCATOR_RESET,
            direct3d_12::names::COMMAND_ALLOCATOR_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k51.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = direct3d_12::CommandAllocator::reset(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    direct3d_12::names::ID3D12_COMMAND_ALLOCATOR_RESET,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12CommandQueue::ExecuteCommandLists on direct3d_12::CommandQueue
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
            direct3d_12::names::COMMAND_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k52.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::CommandQueue::execute_command_lists(
                        this,
                        &[if let Some(x) = o.k56.as_ref() {
                            Some(direct3d_12::CommandListRef::GraphicsCommandList(x))
                        } else {
                            None
                        }],
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12CommandQueue::ExecuteCommandLists on direct3d_12::CommandQueue with every object element and optional list none
    {
        let call_label = format!(
            "{} on {} with every object element and optional list none",
            direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
            direct3d_12::names::COMMAND_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k52.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::CommandQueue::execute_command_lists(this, &[None]);
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12CommandQueue::Signal on direct3d_12::CommandQueue
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_COMMAND_QUEUE_SIGNAL,
            direct3d_12::names::COMMAND_QUEUE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k52.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.k55.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = direct3d_12::CommandQueue::signal(this, v1, drawn.draw::<u64>());
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    direct3d_12::names::ID3D12_COMMAND_QUEUE_SIGNAL,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12DescriptorHeap::GetDesc on direct3d_12::DescriptorHeap
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_DESCRIPTOR_HEAP_GET_DESC,
            direct3d_12::names::DESCRIPTOR_HEAP_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k53.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::DescriptorHeap::get_desc(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    direct3d_12::names::ID3D12_DESCRIPTOR_HEAP_GET_DESC,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12Device::CreateCommandQueue on direct3d_12::Device
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE,
            direct3d_12::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = direct3d_12::Device::create_command_queue(this, &direct3d_12::structures::CommandQueueDesc { type_: direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE, priority: drawn.draw::<i32>(), flags: direct3d_12::enumerations::D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_QUEUE, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12Device::CreateCommandAllocator on direct3d_12::Device
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
            direct3d_12::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k54.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = direct3d_12::Device::create_command_allocator(
                        this,
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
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
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_ALLOCATOR,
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
    // ID3D12Device::CreateGraphicsPipelineState on direct3d_12::Device
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
            direct3d_12::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }, &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12Device::CreateComputePipelineState on direct3d_12::Device
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
            direct3d_12::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k54.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = direct3d_12::Device::create_compute_pipeline_state(
                        this,
                        &direct3d_12::structures::ComputePipelineStateDesc {
                            root_signature: o.k60.as_ref(),
                            cs: direct3d_12::structures::ShaderBytecode {
                                shader_bytecode: vec![drawn.draw::<u8>()],
                            },
                            node_mask: drawn.draw::<u32>(),
                            cached_pso: direct3d_12::structures::CachedPipelineState {
                                cached_blob: vec![drawn.draw::<u8>()],
                            },
                            flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                        },
                        &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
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
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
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
    // ID3D12Device::CreateCommandList on direct3d_12::Device
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
            direct3d_12::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k54.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.k51.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = direct3d_12::Device::create_command_list(
                        this,
                        drawn.draw::<u32>(),
                        direct3d_12::enumerations::D3D12_COMMAND_LIST_TYPE_BUNDLE,
                        v1,
                        o.k57.as_ref(),
                        &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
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
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMMAND_LIST,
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
    // ID3D12Device::CreateDescriptorHeap on direct3d_12::Device
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP,
            direct3d_12::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = direct3d_12::Device::create_descriptor_heap(this, &direct3d_12::structures::DescriptorHeapDesc { type_: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER, num_descriptors: drawn.draw::<u32>(), flags: direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE, node_mask: drawn.draw::<u32>() }, &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", direct3d_12::names::ID3D12_DEVICE_CREATE_DESCRIPTOR_HEAP, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12Device::CreateRootSignature on direct3d_12::Device
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
            direct3d_12::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k54.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = direct3d_12::Device::create_root_signature(
                        this,
                        drawn.draw::<u32>(),
                        &[drawn.draw::<u8>()],
                        &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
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
                    direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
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
    // ID3D12Device::CreateShaderResourceView on direct3d_12::Device
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW,
            direct3d_12::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        let Some(v1) = o.d0.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = direct3d_12::Device::create_shader_resource_view(this, o.k59.as_ref(), Some(&direct3d_12::structures::ShaderResourceViewDesc { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, view_dimension: direct3d_12::enumerations::D3D12_SRV_DIMENSION_BUFFER, shader4_component_mapping: drawn.draw::<u32>(), anonymous: direct3d_12::structures::ShaderResourceViewDescAnonymous { buffer: direct3d_12::structures::BufferSrv { first_element: 0x565554535251504f_u64, num_elements: 0x5a595857_u32, structure_byte_stride: 0x5e5d5c5b_u32, flags: direct3d_12::enumerations::BufferSrvFlags(0x6261605f_i32) }, texture_1d: direct3d_12::structures::Tex1DSrv { most_detailed_mip: 0x5251504f_u32, mip_levels: 0x56555453_u32, resource_min_lod_clamp: f32::from_bits(0x5a595857) }, texture_1d_array: direct3d_12::structures::Tex1DArraySrv { most_detailed_mip: 0x5251504f_u32, mip_levels: 0x56555453_u32, first_array_slice: 0x5a595857_u32, array_size: 0x5e5d5c5b_u32, resource_min_lod_clamp: f32::from_bits(0x6261605f) }, texture_2d: direct3d_12::structures::Tex2DSrv { most_detailed_mip: 0x5251504f_u32, mip_levels: 0x56555453_u32, plane_slice: 0x5a595857_u32, resource_min_lod_clamp: f32::from_bits(0x5e5d5c5b) }, texture_2d_array: direct3d_12::structures::Tex2DArraySrv { most_detailed_mip: 0x5251504f_u32, mip_levels: 0x56555453_u32, first_array_slice: 0x5a595857_u32, array_size: 0x5e5d5c5b_u32, plane_slice: 0x6261605f_u32, resource_min_lod_clamp: f32::from_bits(0x66656463) }, texture_2dms: direct3d_12::structures::Tex2DmsSrv { unused_field_nothing_to_define: 0x5251504f_u32 }, texture_2dms_array: direct3d_12::structures::Tex2DmsArraySrv { first_array_slice: 0x5251504f_u32, array_size: 0x56555453_u32 }, texture_3d: direct3d_12::structures::Tex3DSrv { most_detailed_mip: 0x5251504f_u32, mip_levels: 0x56555453_u32, resource_min_lod_clamp: f32::from_bits(0x5a595857) }, texture_cube: direct3d_12::structures::TexcubeSrv { most_detailed_mip: 0x5251504f_u32, mip_levels: 0x56555453_u32, resource_min_lod_clamp: f32::from_bits(0x5a595857) }, texture_cube_array: direct3d_12::structures::TexcubeArraySrv { most_detailed_mip: 0x5251504f_u32, mip_levels: 0x56555453_u32, first_2d_array_face: 0x5a595857_u32, num_cubes: 0x5e5d5c5b_u32, resource_min_lod_clamp: f32::from_bits(0x6261605f) }, raytracing_acceleration_structure: direct3d_12::structures::RaytracingAccelerationStructureSrv { location: 0x565554535251504f_u64 } } }), direct3d_12::Descriptor { heap: v1, index: 1 }); answers.every(format!("{call_label} -> nothing")); answer }; answers.push(format!("{} -> nothing", direct3d_12::names::ID3D12_DEVICE_CREATE_SHADER_RESOURCE_VIEW)); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12Device::CreateRenderTargetView on direct3d_12::Device
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW,
            direct3d_12::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        let Some(v1) = o.d2.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = direct3d_12::Device::create_render_target_view(this, o.k59.as_ref(), Some(&direct3d_12::structures::RenderTargetViewDesc { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, view_dimension: direct3d_12::enumerations::D3D12_RTV_DIMENSION_BUFFER, anonymous: direct3d_12::structures::RenderTargetViewDescAnonymous { buffer: direct3d_12::structures::BufferRtv { first_element: 0x4f4e4d4c4b4a4948_u64, num_elements: 0x53525150_u32 }, texture_1d: direct3d_12::structures::Tex1DRtv { mip_slice: 0x4b4a4948_u32 }, texture_1d_array: direct3d_12::structures::Tex1DArrayRtv { mip_slice: 0x4b4a4948_u32, first_array_slice: 0x4f4e4d4c_u32, array_size: 0x53525150_u32 }, texture_2d: direct3d_12::structures::Tex2DRtv { mip_slice: 0x4b4a4948_u32, plane_slice: 0x4f4e4d4c_u32 }, texture_2d_array: direct3d_12::structures::Tex2DArrayRtv { mip_slice: 0x4b4a4948_u32, first_array_slice: 0x4f4e4d4c_u32, array_size: 0x53525150_u32, plane_slice: 0x57565554_u32 }, texture_2dms: direct3d_12::structures::Tex2DmsRtv { unused_field_nothing_to_define: 0x4b4a4948_u32 }, texture_2dms_array: direct3d_12::structures::Tex2DmsArrayRtv { first_array_slice: 0x4b4a4948_u32, array_size: 0x4f4e4d4c_u32 }, texture_3d: direct3d_12::structures::Tex3DRtv { mip_slice: 0x4b4a4948_u32, first_w_slice: 0x4f4e4d4c_u32, w_size: 0x53525150_u32 } } }), direct3d_12::Descriptor { heap: v1, index: 1 }); answers.every(format!("{call_label} -> nothing")); answer }; answers.push(format!("{} -> nothing", direct3d_12::names::ID3D12_DEVICE_CREATE_RENDER_TARGET_VIEW)); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12Device::CreateCommittedResource on direct3d_12::Device
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE,
            direct3d_12::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        failure_is_negative({ let answer = { let answer = direct3d_12::Device::create_committed_resource(this, &direct3d_12::structures::HeapProperties { type_: direct3d_12::enumerations::D3D12_HEAP_TYPE_DEFAULT, cpu_page_property: direct3d_12::enumerations::D3D12_CPU_PAGE_PROPERTY_NOT_AVAILABLE, memory_pool_preference: direct3d_12::enumerations::D3D12_MEMORY_POOL_L0, creation_node_mask: drawn.draw::<u32>(), visible_node_mask: drawn.draw::<u32>() }, direct3d_12::enumerations::D3D12_HEAP_FLAG_SHARED, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, Some(&direct3d_12::structures::ClearValue { format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, anonymous: direct3d_12::structures::ClearValueAnonymous { color: [f32::from_bits(0x9080706), f32::from_bits(0xd0c0b0a), f32::from_bits(0x11100f0e), f32::from_bits(0x15141312)], depth_stencil: direct3d_12::structures::DepthStencilValue { depth: f32::from_bits(0x9080706), stencil: 0xa_u8 } } }), &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR); answers.every(format!("{call_label} -> {}", match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer }; answers.push(format!("{} -> {}", direct3d_12::names::ID3D12_DEVICE_CREATE_COMMITTED_RESOURCE, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12Device::CreateFence on direct3d_12::Device
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
            direct3d_12::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k54.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = direct3d_12::Device::create_fence(
                        this,
                        drawn.draw::<u64>(),
                        direct3d_12::enumerations::D3D12_FENCE_FLAG_SHARED,
                        &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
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
                    direct3d_12::names::ID3D12_DEVICE_CREATE_FENCE,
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
    // ID3D12Device::GetCopyableFootprints on direct3d_12::Device
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
            direct3d_12::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = direct3d_12::Device::get_copyable_footprints(this, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, drawn.draw::<u32>(), drawn.draw::<u32>(), drawn.draw::<u64>()); answers.every(format!("{call_label} -> {}", format!("{:?}", &answer))); answer }; answers.push(format!("{} -> {}", direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS, format!("{:?}", &answer))); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12Device::CreateQueryHeap on direct3d_12::Device
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
            direct3d_12::names::DEVICE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k54.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = direct3d_12::Device::create_query_heap(
                        this,
                        &direct3d_12::structures::QueryHeapDesc {
                            type_: direct3d_12::enumerations::D3D12_QUERY_HEAP_TYPE_TIMESTAMP,
                            count: drawn.draw::<u32>(),
                            node_mask: drawn.draw::<u32>(),
                        },
                        &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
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
                    direct3d_12::names::ID3D12_DEVICE_CREATE_QUERY_HEAP,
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
    // ID3D12Fence::GetCompletedValue on direct3d_12::Fence
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_FENCE_GET_COMPLETED_VALUE,
            direct3d_12::names::FENCE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k55.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::Fence::get_completed_value(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    direct3d_12::names::ID3D12_FENCE_GET_COMPLETED_VALUE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12Fence::SetEventOnCompletion on direct3d_12::Fence
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_FENCE_SET_EVENT_ON_COMPLETION,
            direct3d_12::names::FENCE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k55.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = direct3d_12::Fence::set_event_on_completion(
                        this,
                        drawn.draw::<u64>(),
                        component_object_model::structures::Handle(drawn.draw()),
                    );
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    direct3d_12::names::ID3D12_FENCE_SET_EVENT_ON_COMPLETION,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::Close on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLOSE,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = direct3d_12::GraphicsCommandList::close(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLOSE,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::Reset on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESET,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.k51.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = {
                    let answer = direct3d_12::GraphicsCommandList::reset(this, v1, o.k57.as_ref());
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESET,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::DrawInstanced on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INSTANCED,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::GraphicsCommandList::draw_instanced(
                        this,
                        drawn.draw::<u32>(),
                        drawn.draw::<u32>(),
                        drawn.draw::<u32>(),
                        drawn.draw::<u32>(),
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INSTANCED
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::DrawIndexedInstanced on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INDEXED_INSTANCED,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::GraphicsCommandList::draw_indexed_instanced(
                        this,
                        drawn.draw::<u32>(),
                        drawn.draw::<u32>(),
                        drawn.draw::<u32>(),
                        drawn.draw::<i32>(),
                        drawn.draw::<u32>(),
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DRAW_INDEXED_INSTANCED
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::Dispatch on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DISPATCH,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::GraphicsCommandList::dispatch(
                        this,
                        drawn.draw::<u32>(),
                        drawn.draw::<u32>(),
                        drawn.draw::<u32>(),
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_DISPATCH
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::CopyBufferRegion on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_BUFFER_REGION,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.k59.as_ref() else {
                return Default::default();
            };
            let Some(v2) = o.s59.as_ref().or(o.k59.as_ref()) else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::GraphicsCommandList::copy_buffer_region(
                        this,
                        v1,
                        drawn.draw::<u64>(),
                        v2,
                        drawn.draw::<u64>(),
                        drawn.draw::<u64>(),
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_BUFFER_REGION
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::CopyTextureRegion on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k56.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = direct3d_12::GraphicsCommandList::copy_texture_region(this, &direct3d_12::structures::TextureCopyLocation { resource: o.k59.as_ref(), type_: direct3d_12::enumerations::D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT, anonymous: direct3d_12::structures::TextureCopyLocationAnonymous { placed_footprint: direct3d_12::structures::PlacedSubresourceFootprint { offset: 0x2c2b2a2928272625_u64, footprint: direct3d_12::structures::SubresourceFootprint { format: directx_graphics_infrastructure::enumerations::Format(0x302f2e2d_i32), width: 0x34333231_u32, height: 0x38373635_u32, depth: 0x3c3b3a39_u32, row_pitch: 0x403f3e3d_u32 } }, subresource_index: 0x28272625_u32 } }, drawn.draw::<u32>(), drawn.draw::<u32>(), drawn.draw::<u32>(), &direct3d_12::structures::TextureCopyLocation { resource: o.s59.as_ref().or(o.k59.as_ref()), type_: direct3d_12::enumerations::D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT, anonymous: direct3d_12::structures::TextureCopyLocationAnonymous { placed_footprint: direct3d_12::structures::PlacedSubresourceFootprint { offset: 0x4e4d4c4b4a494847_u64, footprint: direct3d_12::structures::SubresourceFootprint { format: directx_graphics_infrastructure::enumerations::Format(0x5251504f_i32), width: 0x56555453_u32, height: 0x5a595857_u32, depth: 0x5e5d5c5b_u32, row_pitch: 0x6261605f_u32 } }, subresource_index: 0x4a494847_u32 } }, Some(&direct3d_12::structures::Box { left: drawn.draw::<u32>(), top: drawn.draw::<u32>(), front: drawn.draw::<u32>(), right: drawn.draw::<u32>(), bottom: drawn.draw::<u32>(), back: drawn.draw::<u32>() })); answers.every(format!("{call_label} -> nothing")); answer }; answers.push(format!("{} -> nothing", direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_COPY_TEXTURE_REGION)); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::IASetPrimitiveTopology on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_PRIMITIVE_TOPOLOGY,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::GraphicsCommandList::ia_set_primitive_topology(
                        this,
                        direct3d_common::enumerations::D3D_PRIMITIVE_TOPOLOGY_POINTLIST,
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_PRIMITIVE_TOPOLOGY
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::SetPipelineState on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_PIPELINE_STATE,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.k57.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::GraphicsCommandList::set_pipeline_state(this, v1);
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_PIPELINE_STATE
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::ResourceBarrier on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k56.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = direct3d_12::GraphicsCommandList::resource_barrier(this, &[direct3d_12::structures::ResourceBarrier { flags: direct3d_12::enumerations::D3D12_RESOURCE_BARRIER_FLAG_BEGIN_ONLY, anonymous: direct3d_12::structures::ResourceBarrierAnonymous::Transition(direct3d_12::structures::ResourceTransitionBarrier { resource: o.k59.as_ref(), subresource: drawn.draw::<u32>(), state_before: direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, state_after: direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER }) }]); answers.every(format!("{call_label} -> nothing")); answer }; answers.push(format!("{} -> nothing", direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER)); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::SetDescriptorHeaps on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::GraphicsCommandList::set_descriptor_heaps(
                        this,
                        &[o.k53.as_ref()],
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::SetDescriptorHeaps on direct3d_12::GraphicsCommandList with every object element and optional list none
    {
        let call_label = format!(
            "{} on {} with every object element and optional list none",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer =
                        direct3d_12::GraphicsCommandList::set_descriptor_heaps(this, &[None]);
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::SetComputeRootSignature on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_SIGNATURE,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::GraphicsCommandList::set_compute_root_signature(
                        this,
                        o.k60.as_ref(),
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_SIGNATURE
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::SetGraphicsRootSignature on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_SIGNATURE,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::GraphicsCommandList::set_graphics_root_signature(
                        this,
                        o.k60.as_ref(),
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_SIGNATURE
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::SetGraphicsRootDescriptorTable on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_DESCRIPTOR_TABLE,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k56.as_ref() else { return Default::default(); };
        let Some(v1) = o.g0.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = direct3d_12::GraphicsCommandList::set_graphics_root_descriptor_table(this, drawn.draw::<u32>(), direct3d_12::Descriptor { heap: v1, index: 1 }); answers.every(format!("{call_label} -> nothing")); answer }; answers.push(format!("{} -> nothing", direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_DESCRIPTOR_TABLE)); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::SetComputeRootConstantBufferView on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_CONSTANT_BUFFER_VIEW,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k56.as_ref() else { return Default::default(); };
        let Some(v1) = o.b0.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = direct3d_12::GraphicsCommandList::set_compute_root_constant_buffer_view(this, drawn.draw::<u32>(), direct3d_12::GpuAddress { resource: v1, offset: 16_u64 }); answers.every(format!("{call_label} -> nothing")); answer }; answers.push(format!("{} -> nothing", direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_CONSTANT_BUFFER_VIEW)); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::SetGraphicsRootConstantBufferView on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_CONSTANT_BUFFER_VIEW,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k56.as_ref() else { return Default::default(); };
        let Some(v1) = o.b0.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = direct3d_12::GraphicsCommandList::set_graphics_root_constant_buffer_view(this, drawn.draw::<u32>(), direct3d_12::GpuAddress { resource: v1, offset: 16_u64 }); answers.every(format!("{call_label} -> nothing")); answer }; answers.push(format!("{} -> nothing", direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_GRAPHICS_ROOT_CONSTANT_BUFFER_VIEW)); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::SetComputeRootUnorderedAccessView on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_UNORDERED_ACCESS_VIEW,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k56.as_ref() else { return Default::default(); };
        let Some(v1) = o.b0.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = direct3d_12::GraphicsCommandList::set_compute_root_unordered_access_view(this, drawn.draw::<u32>(), direct3d_12::GpuAddress { resource: v1, offset: 16_u64 }); answers.every(format!("{call_label} -> nothing")); answer }; answers.push(format!("{} -> nothing", direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_COMPUTE_ROOT_UNORDERED_ACCESS_VIEW)); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::IASetIndexBuffer on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k56.as_ref() else { return Default::default(); };
        let Some(v1) = o.b0.as_ref() else { return Default::default(); };
        answered({ let answer = { let answer = direct3d_12::GraphicsCommandList::ia_set_index_buffer(this, Some(&direct3d_12::structures::IndexBufferView { buffer_location: direct3d_12::GpuAddress { resource: v1, offset: 16_u64 }, size_in_bytes: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS })); answers.every(format!("{call_label} -> nothing")); answer }; answers.push(format!("{} -> nothing", direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_INDEX_BUFFER)); answer })
    });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::IASetVertexBuffers on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.b0.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::GraphicsCommandList::ia_set_vertex_buffers(
                        this,
                        drawn.draw::<u32>(),
                        &[direct3d_12::structures::VertexBufferView {
                            buffer_location: direct3d_12::GpuAddress {
                                resource: v1,
                                offset: 16_u64,
                            },
                            size_in_bytes: drawn.draw::<u32>(),
                            stride_in_bytes: drawn.draw::<u32>(),
                        }],
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::SOSetTargets on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.b0.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::GraphicsCommandList::so_set_targets(
                        this,
                        drawn.draw::<u32>(),
                        &[direct3d_12::structures::StreamOutputBufferView {
                            buffer_location: Some(direct3d_12::GpuAddress {
                                resource: v1,
                                offset: 16_u64,
                            }),
                            size_in_bytes: drawn.draw::<u64>(),
                            buffer_filled_size_location: Some(direct3d_12::GpuAddress {
                                resource: v1,
                                offset: 80_u64,
                            }),
                        }],
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::OMSetRenderTargets on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.d2.as_ref() else {
                return Default::default();
            };
            let Some(v2) = o.d3.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::GraphicsCommandList::om_set_render_targets(
                        this,
                        &[direct3d_12::Descriptor { heap: v1, index: 1 }],
                        Some(direct3d_12::Descriptor { heap: v2, index: 1 }),
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::ClearRenderTargetView on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.d2.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::GraphicsCommandList::clear_render_target_view(
                        this,
                        direct3d_12::Descriptor { heap: v1, index: 1 },
                        &core::array::from_fn(|_| drawn.draw_half::<f32>()),
                        &[component_object_model::structures::Rect {
                            left: drawn.draw::<i32>(),
                            top: drawn.draw::<i32>(),
                            right: drawn.draw::<i32>(),
                            bottom: drawn.draw::<i32>(),
                        }],
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::BeginQuery on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_BEGIN_QUERY,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.k58.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::GraphicsCommandList::begin_query(
                        this,
                        v1,
                        direct3d_12::enumerations::D3D12_QUERY_TYPE_BINARY_OCCLUSION,
                        drawn.draw::<u32>(),
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_BEGIN_QUERY
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::EndQuery on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_END_QUERY,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.k58.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::GraphicsCommandList::end_query(
                        this,
                        v1,
                        direct3d_12::enumerations::D3D12_QUERY_TYPE_BINARY_OCCLUSION,
                        drawn.draw::<u32>(),
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_END_QUERY
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12GraphicsCommandList::ResolveQueryData on direct3d_12::GraphicsCommandList
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOLVE_QUERY_DATA,
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.k58.as_ref() else {
                return Default::default();
            };
            let Some(v2) = o.k59.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::GraphicsCommandList::resolve_query_data(
                        this,
                        v1,
                        direct3d_12::enumerations::D3D12_QUERY_TYPE_BINARY_OCCLUSION,
                        drawn.draw::<u32>(),
                        drawn.draw::<u32>(),
                        v2,
                        drawn.draw::<u64>(),
                    );
                    answers.every(format!("{call_label} -> nothing"));
                    answer
                };
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOLVE_QUERY_DATA
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12Resource::Map on direct3d_12::Resource
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_RESOURCE_MAP,
            direct3d_12::names::RESOURCE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k59.as_ref() else {
                return Default::default();
            };
            failure_is_negative({
                let answer = direct3d_12::Resource::map(
                    this,
                    drawn.draw::<u32>(),
                    Some(&direct3d_12::structures::Range {
                        begin: drawn.draw::<usize>(),
                        end: drawn.draw::<usize>(),
                    }),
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
    // ID3D12Resource::Unmap on direct3d_12::Resource
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_RESOURCE_UNMAP,
            direct3d_12::names::RESOURCE_KIND
        );
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k59.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = direct3d_12::Resource::unmap(
                    this,
                    drawn.draw::<u32>(),
                    Some(&direct3d_12::structures::Range {
                        begin: drawn.draw::<usize>(),
                        end: drawn.draw::<usize>(),
                    }),
                );
                answers.every(format!("{call_label} -> nothing"));
                answer
            })
        });
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // ID3D12Resource::GetDesc on direct3d_12::Resource
    {
        let call_label = format!(
            "{} on {}",
            direct3d_12::names::ID3D12_RESOURCE_GET_DESC,
            direct3d_12::names::RESOURCE_KIND
        );
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let Some(this) = o.k59.as_ref() else {
                return Default::default();
            };
            answered({
                let answer = {
                    let answer = direct3d_12::Resource::get_desc(this);
                    answers.every(format!("{call_label} -> {}", format!("{:?}", &answer)));
                    answer
                };
                answers.push(format!(
                    "{} -> {}",
                    direct3d_12::names::ID3D12_RESOURCE_GET_DESC,
                    format!("{:?}", &answer)
                ));
                answer
            })
        });
        answers.not_called_since(noted, &call_label);
        answers.every_not_called_since(every, &call_label, driven.panicked > panics);
    }
    // D3D12CreateDevice
    {
        let call_label = direct3d_12::names::D3D12_CREATE_DEVICE.to_string();
        let noted = answers.len();
        let every = answers.every_len();
        let panics = driven.panicked;
        answers.start_call(&call_label);
        driven.attempt(|| {
            let v1 = if let Some(x) = o.k51.as_ref() {
                Some(direct3d_12::UnknownRef::CommandAllocator(x))
            } else if let Some(x) = o.k52.as_ref() {
                Some(direct3d_12::UnknownRef::CommandQueue(x))
            } else if let Some(x) = o.k53.as_ref() {
                Some(direct3d_12::UnknownRef::DescriptorHeap(x))
            } else if let Some(x) = o.k54.as_ref() {
                Some(direct3d_12::UnknownRef::Device(x))
            } else if let Some(x) = o.k55.as_ref() {
                Some(direct3d_12::UnknownRef::Fence(x))
            } else if let Some(x) = o.k56.as_ref() {
                Some(direct3d_12::UnknownRef::GraphicsCommandList(x))
            } else if let Some(x) = o.k57.as_ref() {
                Some(direct3d_12::UnknownRef::PipelineState(x))
            } else if let Some(x) = o.k58.as_ref() {
                Some(direct3d_12::UnknownRef::QueryHeap(x))
            } else if let Some(x) = o.k59.as_ref() {
                Some(direct3d_12::UnknownRef::Resource(x))
            } else if let Some(x) = o.k60.as_ref() {
                Some(direct3d_12::UnknownRef::RootSignature(x))
            } else {
                None
            };
            failure_is_negative({
                let answer = {
                    let answer = direct3d_12::Direct3D12::create_device(
                        &o.api,
                        v1,
                        direct3d_common::enumerations::D3D_FEATURE_LEVEL_1_0_GENERIC,
                        &direct3d_12::constants::IID_ID3D12_DEVICE,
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
                    direct3d_12::names::D3D12_CREATE_DEVICE,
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
    driven
}

/// The limit drive: every method both glues carry whose arrays a glue limits by a count (src/glue.rs `count_limit`), on
/// the objects held, each such count's arrays (or the count itself, of arrays out) at the limit, or one past it (`past`);
/// notes in `answers` what each call answered and what the implementation received.
fn drive_limits<A: direct3d_12::Direct3D12>(
    o: &Objects<A>,
    answers: &Answers,
    past: bool,
    lists: fn(Option<u32>),
) -> Driven {
    let mut driven = Driven::default();
    // ID3D12CommandQueue::ExecuteCommandLists count NumCommandLists
    {
        let at: usize = (1 << 16) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
            let Some(this) = o.k52.as_ref() else {
                return Default::default();
            };
            let _ = {
                let answer = direct3d_12::CommandQueue::execute_command_lists(
                    this,
                    &(0..at)
                        .map(|_| {
                            if let Some(x) = o.k56.as_ref() {
                                Some(direct3d_12::CommandListRef::GraphicsCommandList(x))
                            } else {
                                None
                            }
                        })
                        .collect::<Vec<_>>()[..],
                );
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS
                ));
                answer
            };
            true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
                "count NumCommandLists",
            ),
        );
    }
    // ID3D12Device::CreateGraphicsPipelineState field desc.vs.shader_bytecode
    {
        let at: usize = (1 << 24) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        let _ = { let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &{ let mut limited = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }; limited.vs.shader_bytecode = limited.vs.shader_bytecode.iter().cycle().take(at).cloned().collect(); limited }, &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR); answers.push(format!("{} -> {}", direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer };
        true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "field desc.vs.shader_bytecode",
            ),
        );
    }
    // ID3D12Device::CreateGraphicsPipelineState field desc.ps.shader_bytecode
    {
        let at: usize = (1 << 24) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        let _ = { let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &{ let mut limited = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }; limited.ps.shader_bytecode = limited.ps.shader_bytecode.iter().cycle().take(at).cloned().collect(); limited }, &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR); answers.push(format!("{} -> {}", direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer };
        true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "field desc.ps.shader_bytecode",
            ),
        );
    }
    // ID3D12Device::CreateGraphicsPipelineState field desc.ds.shader_bytecode
    {
        let at: usize = (1 << 24) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        let _ = { let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &{ let mut limited = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }; limited.ds.shader_bytecode = limited.ds.shader_bytecode.iter().cycle().take(at).cloned().collect(); limited }, &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR); answers.push(format!("{} -> {}", direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer };
        true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "field desc.ds.shader_bytecode",
            ),
        );
    }
    // ID3D12Device::CreateGraphicsPipelineState field desc.hs.shader_bytecode
    {
        let at: usize = (1 << 24) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        let _ = { let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &{ let mut limited = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }; limited.hs.shader_bytecode = limited.hs.shader_bytecode.iter().cycle().take(at).cloned().collect(); limited }, &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR); answers.push(format!("{} -> {}", direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer };
        true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "field desc.hs.shader_bytecode",
            ),
        );
    }
    // ID3D12Device::CreateGraphicsPipelineState field desc.gs.shader_bytecode
    {
        let at: usize = (1 << 24) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        let _ = { let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &{ let mut limited = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }; limited.gs.shader_bytecode = limited.gs.shader_bytecode.iter().cycle().take(at).cloned().collect(); limited }, &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR); answers.push(format!("{} -> {}", direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer };
        true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "field desc.gs.shader_bytecode",
            ),
        );
    }
    // ID3D12Device::CreateGraphicsPipelineState field desc.stream_output.so_declaration
    {
        let at: usize = (1 << 16) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        let _ = { let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &{ let mut limited = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }; limited.stream_output.so_declaration = limited.stream_output.so_declaration.iter().cycle().take(at).cloned().collect(); limited }, &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR); answers.push(format!("{} -> {}", direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer };
        true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "field desc.stream_output.so_declaration",
            ),
        );
    }
    // ID3D12Device::CreateGraphicsPipelineState field desc.stream_output.buffer_strides
    {
        let at: usize = (1 << 16) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        let _ = { let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &{ let mut limited = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }; limited.stream_output.buffer_strides = limited.stream_output.buffer_strides.iter().cycle().take(at).cloned().collect(); limited }, &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR); answers.push(format!("{} -> {}", direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer };
        true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "field desc.stream_output.buffer_strides",
            ),
        );
    }
    // ID3D12Device::CreateGraphicsPipelineState field desc.input_layout.input_element_descs
    {
        let at: usize = (1 << 16) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        let _ = { let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &{ let mut limited = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }; limited.input_layout.input_element_descs = limited.input_layout.input_element_descs.iter().cycle().take(at).cloned().collect(); limited }, &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR); answers.push(format!("{} -> {}", direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer };
        true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "field desc.input_layout.input_element_descs",
            ),
        );
    }
    // ID3D12Device::CreateGraphicsPipelineState field desc.cached_pso.cached_blob
    {
        let at: usize = (1 << 24) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        let _ = { let answer = direct3d_12::Device::create_graphics_pipeline_state(this, &{ let mut limited = direct3d_12::structures::GraphicsPipelineStateDesc { root_signature: o.k60.as_ref(), vs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ps: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, ds: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, hs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, gs: direct3d_12::structures::ShaderBytecode { shader_bytecode: vec![drawn.draw::<u8>()] }, stream_output: direct3d_12::structures::StreamOutputDesc { so_declaration: vec![direct3d_12::structures::SoDeclarationEntry { stream: drawn.draw::<u32>(), semantic_name: Some(std::ffi::CString::from(c"known")), semantic_index: drawn.draw::<u32>(), start_component: drawn.draw::<u8>(), component_count: drawn.draw::<u8>(), output_slot: drawn.draw::<u8>() }], buffer_strides: vec![drawn.draw::<u32>()], rasterized_stream: drawn.draw::<u32>() }, blend_state: direct3d_12::structures::BlendDesc { alpha_to_coverage_enable: true, independent_blend_enable: true, render_target: core::array::from_fn(|_| direct3d_12::structures::RenderTargetBlendDesc { blend_enable: true, logic_op_enable: true, src_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, src_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, dest_blend_alpha: direct3d_12::enumerations::D3D12_BLEND_ZERO, blend_op_alpha: direct3d_12::enumerations::D3D12_BLEND_OP_ADD, logic_op: direct3d_12::enumerations::D3D12_LOGIC_OP_SET, render_target_write_mask: drawn.draw::<u8>() }) }, sample_mask: drawn.draw::<u32>(), rasterizer_state: direct3d_12::structures::RasterizerDesc { fill_mode: direct3d_12::enumerations::D3D12_FILL_MODE_WIREFRAME, cull_mode: direct3d_12::enumerations::D3D12_CULL_MODE_NONE, front_counter_clockwise: true, depth_bias: drawn.draw::<i32>(), depth_bias_clamp: drawn.draw_half::<f32>(), slope_scaled_depth_bias: drawn.draw_half::<f32>(), depth_clip_enable: true, multisample_enable: true, antialiased_line_enable: true, forced_sample_count: drawn.draw::<u32>(), conservative_raster: direct3d_12::enumerations::D3D12_CONSERVATIVE_RASTERIZATION_MODE_ON }, depth_stencil_state: direct3d_12::structures::DepthStencilDesc { depth_enable: true, depth_write_mask: direct3d_12::enumerations::D3D12_DEPTH_WRITE_MASK_ALL, depth_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER, stencil_enable: true, stencil_read_mask: drawn.draw::<u8>(), stencil_write_mask: drawn.draw::<u8>(), front_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER }, back_face: direct3d_12::structures::DepthStencilopDesc { stencil_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_depth_fail_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_pass_op: direct3d_12::enumerations::D3D12_STENCIL_OP_KEEP, stencil_func: direct3d_12::enumerations::D3D12_COMPARISON_FUNC_NEVER } }, input_layout: direct3d_12::structures::InputLayoutDesc { input_element_descs: vec![direct3d_12::structures::InputElementDesc { semantic_name: std::ffi::CString::from(c"known"), semantic_index: drawn.draw::<u32>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, input_slot: drawn.draw::<u32>(), aligned_byte_offset: drawn.draw::<u32>(), input_slot_class: direct3d_12::enumerations::D3D12_INPUT_CLASSIFICATION_PER_INSTANCE_DATA, instance_data_step_rate: drawn.draw::<u32>() }] }, ib_strip_cut_value: direct3d_12::enumerations::D3D12_INDEX_BUFFER_STRIP_CUT_VALUE_0XFFFF, primitive_topology_type: direct3d_12::enumerations::D3D12_PRIMITIVE_TOPOLOGY_TYPE_POINT, num_render_targets: drawn.draw::<u32>(), rtv_formats: core::array::from_fn(|_| directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS), dsv_format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, node_mask: drawn.draw::<u32>(), cached_pso: direct3d_12::structures::CachedPipelineState { cached_blob: vec![drawn.draw::<u8>()] }, flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG }; limited.cached_pso.cached_blob = limited.cached_pso.cached_blob.iter().cycle().take(at).cloned().collect(); limited }, &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR); answers.push(format!("{} -> {}", direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE, match &answer { Ok(v0) => ok(AN_OBJECT.to_string()), Err(v0) => err(v0.0) })); answer };
        true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
                "field desc.cached_pso.cached_blob",
            ),
        );
    }
    // ID3D12Device::CreateComputePipelineState field desc.cs.shader_bytecode
    {
        let at: usize = (1 << 24) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k54.as_ref() else {
                return Default::default();
            };
            let _ = {
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &{
                        let mut limited = direct3d_12::structures::ComputePipelineStateDesc {
                            root_signature: o.k60.as_ref(),
                            cs: direct3d_12::structures::ShaderBytecode {
                                shader_bytecode: vec![drawn.draw::<u8>()],
                            },
                            node_mask: drawn.draw::<u32>(),
                            cached_pso: direct3d_12::structures::CachedPipelineState {
                                cached_blob: vec![drawn.draw::<u8>()],
                            },
                            flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                        };
                        limited.cs.shader_bytecode = limited
                            .cs
                            .shader_bytecode
                            .iter()
                            .cycle()
                            .take(at)
                            .cloned()
                            .collect();
                        limited
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answers.push(format!(
                    "{} -> {}",
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            };
            true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                "field desc.cs.shader_bytecode",
            ),
        );
    }
    // ID3D12Device::CreateComputePipelineState field desc.cached_pso.cached_blob
    {
        let at: usize = (1 << 24) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k54.as_ref() else {
                return Default::default();
            };
            let _ = {
                let answer = direct3d_12::Device::create_compute_pipeline_state(
                    this,
                    &{
                        let mut limited = direct3d_12::structures::ComputePipelineStateDesc {
                            root_signature: o.k60.as_ref(),
                            cs: direct3d_12::structures::ShaderBytecode {
                                shader_bytecode: vec![drawn.draw::<u8>()],
                            },
                            node_mask: drawn.draw::<u32>(),
                            cached_pso: direct3d_12::structures::CachedPipelineState {
                                cached_blob: vec![drawn.draw::<u8>()],
                            },
                            flags: direct3d_12::enumerations::D3D12_PIPELINE_STATE_FLAG_TOOL_DEBUG,
                        };
                        limited.cached_pso.cached_blob = limited
                            .cached_pso
                            .cached_blob
                            .iter()
                            .cycle()
                            .take(at)
                            .cloned()
                            .collect();
                        limited
                    },
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answers.push(format!(
                    "{} -> {}",
                    direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            };
            true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
                "field desc.cached_pso.cached_blob",
            ),
        );
    }
    // ID3D12Device::CreateRootSignature count blobLengthInBytes
    {
        let at: usize = (1 << 24) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k54.as_ref() else {
                return Default::default();
            };
            let _ = {
                let answer = direct3d_12::Device::create_root_signature(
                    this,
                    drawn.draw::<u32>(),
                    &(0..at).map(|_| drawn.draw::<u8>()).collect::<Vec<_>>()[..],
                    &direct3d_12::constants::IID_ID3D12_COMMAND_ALLOCATOR,
                );
                answers.push(format!(
                    "{} -> {}",
                    direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
                    match &answer {
                        Ok(v0) => ok(AN_OBJECT.to_string()),
                        Err(v0) => err(v0.0),
                    }
                ));
                answer
            };
            true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
                "count blobLengthInBytes",
            ),
        );
    }
    // ID3D12Device::GetCopyableFootprints count NumSubresources
    {
        let at: usize = (1 << 16) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k54.as_ref() else { return Default::default(); };
        let _ = { let answer = direct3d_12::Device::get_copyable_footprints(this, &direct3d_12::structures::ResourceDesc { dimension: direct3d_12::enumerations::D3D12_RESOURCE_DIMENSION_BUFFER, alignment: drawn.draw::<u64>(), width: drawn.draw::<u64>(), height: drawn.draw::<u32>(), depth_or_array_size: drawn.draw::<u16>(), mip_levels: drawn.draw::<u16>(), format: directx_graphics_infrastructure::enumerations::DXGI_FORMAT_R32G32B32A32_TYPELESS, sample_desc: directx_graphics_infrastructure::structures::SampleDesc { count: drawn.draw::<u32>(), quality: drawn.draw::<u32>() }, layout: direct3d_12::enumerations::D3D12_TEXTURE_LAYOUT_ROW_MAJOR, flags: direct3d_12::enumerations::D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET }, drawn.draw::<u32>(), at_u32, drawn.draw::<u64>()); answers.push(format!("{} -> {}", direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS, format!("{:?}", &answer))); answer };
        true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
                "count NumSubresources",
            ),
        );
    }
    // ID3D12GraphicsCommandList::ResourceBarrier count NumBarriers
    {
        let at: usize = (1 << 16) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
        let mut drawn = KnownValues::new();
        let Some(this) = o.k56.as_ref() else { return Default::default(); };
        let _ = { let answer = direct3d_12::GraphicsCommandList::resource_barrier(this, &(0..at).map(|_| direct3d_12::structures::ResourceBarrier { flags: direct3d_12::enumerations::D3D12_RESOURCE_BARRIER_FLAG_BEGIN_ONLY, anonymous: direct3d_12::structures::ResourceBarrierAnonymous::Transition(direct3d_12::structures::ResourceTransitionBarrier { resource: o.k59.as_ref(), subresource: drawn.draw::<u32>(), state_before: direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER, state_after: direct3d_12::enumerations::D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER }) }).collect::<Vec<_>>()[..]); answers.push(format!("{} -> nothing", direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER)); answer };
        true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
                "count NumBarriers",
            ),
        );
    }
    // ID3D12GraphicsCommandList::SetDescriptorHeaps count NumDescriptorHeaps
    {
        let at: usize = (1 << 16) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let _ = {
                let answer = direct3d_12::GraphicsCommandList::set_descriptor_heaps(
                    this,
                    &(0..at).map(|_| o.k53.as_ref()).collect::<Vec<_>>()[..],
                );
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS
                ));
                answer
            };
            true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
                "count NumDescriptorHeaps",
            ),
        );
    }
    // ID3D12GraphicsCommandList::IASetVertexBuffers count NumViews
    {
        let at: usize = (1 << 16) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.b0.as_ref() else {
                return Default::default();
            };
            let _ = {
                let answer = direct3d_12::GraphicsCommandList::ia_set_vertex_buffers(
                    this,
                    drawn.draw::<u32>(),
                    &(0..at)
                        .map(|_| direct3d_12::structures::VertexBufferView {
                            buffer_location: direct3d_12::GpuAddress {
                                resource: v1,
                                offset: 16_u64,
                            },
                            size_in_bytes: drawn.draw::<u32>(),
                            stride_in_bytes: drawn.draw::<u32>(),
                        })
                        .collect::<Vec<_>>()[..],
                );
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS
                ));
                answer
            };
            true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
                "count NumViews",
            ),
        );
    }
    // ID3D12GraphicsCommandList::SOSetTargets count NumViews
    {
        let at: usize = (1 << 16) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.b0.as_ref() else {
                return Default::default();
            };
            let _ = {
                let answer = direct3d_12::GraphicsCommandList::so_set_targets(
                    this,
                    drawn.draw::<u32>(),
                    &(0..at)
                        .map(|_| direct3d_12::structures::StreamOutputBufferView {
                            buffer_location: Some(direct3d_12::GpuAddress {
                                resource: v1,
                                offset: 16_u64,
                            }),
                            size_in_bytes: drawn.draw::<u64>(),
                            buffer_filled_size_location: Some(direct3d_12::GpuAddress {
                                resource: v1,
                                offset: 80_u64,
                            }),
                        })
                        .collect::<Vec<_>>()[..],
                );
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS
                ));
                answer
            };
            true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
                "count NumViews",
            ),
        );
    }
    // ID3D12GraphicsCommandList::OMSetRenderTargets count NumRenderTargetDescriptors
    {
        let at: usize =
            (usize::try_from(direct3d_12::constants::D3D12_SIMULTANEOUS_RENDER_TARGET_COUNT)
                .unwrap_or(usize::MAX))
                + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.d2.as_ref() else {
                return Default::default();
            };
            let Some(v2) = o.d3.as_ref() else {
                return Default::default();
            };
            let _ = {
                let answer = direct3d_12::GraphicsCommandList::om_set_render_targets(
                    this,
                    &(0..at)
                        .map(|_| direct3d_12::Descriptor { heap: v1, index: 1 })
                        .collect::<Vec<_>>()[..],
                    Some(direct3d_12::Descriptor { heap: v2, index: 1 }),
                );
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS
                ));
                answer
            };
            true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
                "count NumRenderTargetDescriptors",
            ),
        );
    }
    // ID3D12GraphicsCommandList::ClearRenderTargetView count NumRects
    {
        let at: usize = (1 << 16) + usize::from(past);
        let at_u32 = u32::try_from(at).unwrap_or(u32::MAX);
        let noted = answers.len();
        answers.start();
        driven.attempt(|| {
            let mut drawn = KnownValues::new();
            let Some(this) = o.k56.as_ref() else {
                return Default::default();
            };
            let Some(v1) = o.d2.as_ref() else {
                return Default::default();
            };
            let _ = {
                let answer = direct3d_12::GraphicsCommandList::clear_render_target_view(
                    this,
                    direct3d_12::Descriptor { heap: v1, index: 1 },
                    &core::array::from_fn(|_| drawn.draw_half::<f32>()),
                    &(0..at)
                        .map(|_| component_object_model::structures::Rect {
                            left: drawn.draw::<i32>(),
                            top: drawn.draw::<i32>(),
                            right: drawn.draw::<i32>(),
                            bottom: drawn.draw::<i32>(),
                        })
                        .collect::<Vec<_>>()[..],
                );
                answers.push(format!(
                    "{} -> nothing",
                    direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW
                ));
                answer
            };
            true
        });
        answers.not_called_since(
            noted,
            &limit_label(
                direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
                "count NumRects",
            ),
        );
    }
    driven
}

/// The limit drive's calls, in its order: the method and what is limited (its label is the two, `limit_label`), and
/// the answer the call gives when a glue refuses it (none where the suite notes no answer), and whether the implementation
/// is asked how many first (a count by pointer: one past the limit it is asked that, and no more).
const LIMITS: [checks::Limit<'static>; 20] = [
    (
        direct3d_12::names::ID3D12_COMMAND_QUEUE_EXECUTE_COMMAND_LISTS,
        "count NumCommandLists",
        Some("nothing"),
        false,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "field desc.vs.shader_bytecode",
        Some("Err(0x80070057)"),
        false,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "field desc.ps.shader_bytecode",
        Some("Err(0x80070057)"),
        false,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "field desc.ds.shader_bytecode",
        Some("Err(0x80070057)"),
        false,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "field desc.hs.shader_bytecode",
        Some("Err(0x80070057)"),
        false,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "field desc.gs.shader_bytecode",
        Some("Err(0x80070057)"),
        false,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "field desc.stream_output.so_declaration",
        Some("Err(0x80070057)"),
        false,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "field desc.stream_output.buffer_strides",
        Some("Err(0x80070057)"),
        false,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "field desc.input_layout.input_element_descs",
        Some("Err(0x80070057)"),
        false,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_GRAPHICS_PIPELINE_STATE,
        "field desc.cached_pso.cached_blob",
        Some("Err(0x80070057)"),
        false,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        "field desc.cs.shader_bytecode",
        Some("Err(0x80070057)"),
        false,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_COMPUTE_PIPELINE_STATE,
        "field desc.cached_pso.cached_blob",
        Some("Err(0x80070057)"),
        false,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_CREATE_ROOT_SIGNATURE,
        "count blobLengthInBytes",
        Some("Err(0x80070057)"),
        false,
    ),
    (
        direct3d_12::names::ID3D12_DEVICE_GET_COPYABLE_FOOTPRINTS,
        "count NumSubresources",
        Some("([], [], [], 0)"),
        false,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_RESOURCE_BARRIER,
        "count NumBarriers",
        Some("nothing"),
        false,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SET_DESCRIPTOR_HEAPS,
        "count NumDescriptorHeaps",
        Some("nothing"),
        false,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_IA_SET_VERTEX_BUFFERS,
        "count NumViews",
        Some("nothing"),
        false,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_SO_SET_TARGETS,
        "count NumViews",
        Some("nothing"),
        false,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_OM_SET_RENDER_TARGETS,
        "count NumRenderTargetDescriptors",
        Some("nothing"),
        false,
    ),
    (
        direct3d_12::names::ID3D12_GRAPHICS_COMMAND_LIST_CLEAR_RENDER_TARGET_VIEW,
        "count NumRects",
        Some("nothing"),
        false,
    ),
];

/// The calling glue's limit drive (`drive_limits`) on `api`, each count at its limit or one past it (`past`): what each call
/// answered and what the implementation received, in the order called.
pub fn limits_received_of<A: direct3d_12::Direct3D12>(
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
    A: direct3d_12::Direct3D12,
    R: direct3d_12::Direct3D12,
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
        "LIMITS direct3d-12: {} counts a glue limits driven through both glues ({} lines); differing at the limit {}, never reaching the implementation at it {}, wrong one past it {}",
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
fn limits_through<A: direct3d_12::Direct3D12>(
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
fn a_changed_argument_at_the_limit_is_reported<A: direct3d_12::Direct3D12>(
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
fn a_misplaced_call_is_reported<R: direct3d_12::Direct3D12>(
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
pub const LIMITS_DRIVEN: usize = 20;

/// The number of methods and exports the suite calls where it holds the objects and can make the arguments.
const CALLS: usize = 54;

/// Makes an object of every kind the implementation makes and calls every method of every kind and every export on
/// them: no method panics, a failure is negative, an object handed out equals its clone.
pub fn every_method_answers<A: direct3d_12::Direct3D12>(api: A) {
    let mut o = Objects::new(api);
    let kinds = make_all(&mut o);
    let driven = drive(&o, &Answers::default());
    println!(
        "SUITE direct3d-12: kinds made {kinds}, calls {CALLS}: called {}, skipped {}, panicked {}",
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
pub fn answers_of<A: direct3d_12::Direct3D12>(api: A) -> Vec<String> {
    let mut o = Objects::new(api);
    make_all(&mut o);
    let answers = Answers::default();
    drive(&o, &answers);
    answers.lines()
}

/// Makes an object of every kind and drives every method as `every_method_answers` does, and returns every call's
/// answer, compared or not, each under its method and the kind of object it was called on (`Interface::Method on Kind`, or
/// the export's name), in the order called; a call that panicked, or was skipped for want of an object, is noted as such.
pub fn every_answer_of<A: direct3d_12::Direct3D12>(api: A) -> Vec<String> {
    let mut o = Objects::new(api);
    make_all(&mut o);
    let answers = Answers::default();
    drive(&o, &answers);
    answers.every_lines()
}

/// Returns how many objects of each kind the drives above hold of `api`'s, by the kind's name, and the method that made the
/// second (empty where there is none), which is passed where a call names two of one kind.
pub fn objects_made_of<A: direct3d_12::Direct3D12>(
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
            direct3d_common::names::BLOB_KIND,
            usize::from(o.k0.is_some()) + usize::from(o.s0.is_some()),
            made_by(direct3d_common::names::BLOB_KIND),
        ),
        (
            direct3d_common::names::DESTRUCTION_NOTIFIER_KIND,
            usize::from(o.k1.is_some()) + usize::from(o.s1.is_some()),
            made_by(direct3d_common::names::DESTRUCTION_NOTIFIER_KIND),
        ),
        (
            direct3d_12::names::COMMAND_ALLOCATOR_KIND,
            usize::from(o.k51.is_some()) + usize::from(o.s51.is_some()),
            made_by(direct3d_12::names::COMMAND_ALLOCATOR_KIND),
        ),
        (
            direct3d_12::names::COMMAND_QUEUE_KIND,
            usize::from(o.k52.is_some()) + usize::from(o.s52.is_some()),
            made_by(direct3d_12::names::COMMAND_QUEUE_KIND),
        ),
        (
            direct3d_12::names::DESCRIPTOR_HEAP_KIND,
            usize::from(o.k53.is_some()) + usize::from(o.s53.is_some()),
            made_by(direct3d_12::names::DESCRIPTOR_HEAP_KIND),
        ),
        (
            direct3d_12::names::DEVICE_KIND,
            usize::from(o.k54.is_some()) + usize::from(o.s54.is_some()),
            made_by(direct3d_12::names::DEVICE_KIND),
        ),
        (
            direct3d_12::names::FENCE_KIND,
            usize::from(o.k55.is_some()) + usize::from(o.s55.is_some()),
            made_by(direct3d_12::names::FENCE_KIND),
        ),
        (
            direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND,
            usize::from(o.k56.is_some()) + usize::from(o.s56.is_some()),
            made_by(direct3d_12::names::GRAPHICS_COMMAND_LIST_KIND),
        ),
        (
            direct3d_12::names::PIPELINE_STATE_KIND,
            usize::from(o.k57.is_some()) + usize::from(o.s57.is_some()),
            made_by(direct3d_12::names::PIPELINE_STATE_KIND),
        ),
        (
            direct3d_12::names::QUERY_HEAP_KIND,
            usize::from(o.k58.is_some()) + usize::from(o.s58.is_some()),
            made_by(direct3d_12::names::QUERY_HEAP_KIND),
        ),
        (
            direct3d_12::names::RESOURCE_KIND,
            usize::from(o.k59.is_some()) + usize::from(o.s59.is_some()),
            made_by(direct3d_12::names::RESOURCE_KIND),
        ),
        (
            direct3d_12::names::ROOT_SIGNATURE_KIND,
            usize::from(o.k60.is_some()) + usize::from(o.s60.is_some()),
            made_by(direct3d_12::names::ROOT_SIGNATURE_KIND),
        ),
    ]
}

/// As `every_answer_of`, with each call checked against the implementation's own logs (`Answers::misplaced_since`).
///
/// `logged`, `since` and `calls` read its logs of arguments and of calls. Returns every call's answer, the label of each
/// call the check held, and each call it found misplaced.
pub fn every_answer_and_call_of<A: direct3d_12::Direct3D12>(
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
pub fn answers_received_of<A: direct3d_12::Direct3D12>(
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
fn drive_received<A: direct3d_12::Direct3D12>(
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
    A: direct3d_12::Direct3D12,
    R: direct3d_12::Direct3D12,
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
        "ANSWERS AND ARGUMENTS direct3d-12: {} lines directly, {} through both glues; {} methods differing as src/api.rs SUITE_DIFFERENT states: {accepted:?}",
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
    ($value:expr, $reference:expr, $logged:expr, $since:expr, $calls:expr, $refused:expr, $extra:expr, $lists:expr) => {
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
