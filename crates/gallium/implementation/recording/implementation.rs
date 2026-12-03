// Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit.
//! A Gallium implementation that records every call: each method writes its name and its arguments as it
//! received them into the shared `Log`, and every object asked for is a plain `Object` with a number of its own.
//! For the serving glue's tests, which read the log to see what reached the implementation.

use std::fmt;
use std::sync::atomic::{AtomicIsize, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use wcontainers_gallium::*;

/// The bytes of every mapping the recording implementation lends.
const MAPPED_BYTES: usize = 64;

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
    /// How many of the screen, the contexts and the objects of this log live.
    alive: AtomicIsize,
    /// How many drops of this log's values panicked.
    panicked_drops: AtomicUsize,
    /// What died, in order: `screen`, `context`, or an object's kind.
    deaths: Mutex<Vec<&'static str>>,
    /// What the methods answer.
    answers: Answers,
    /// The handles of counted objects the implementation was given and keeps (where its answers say it keeps them).
    kept: Mutex<Vec<Arc<Object>>>,
}

/// What the recording's methods answer.
///
/// Every number and declared value one number, every flag one flag, and the bytes of every method answering bytes.
#[derive(Clone, Debug)]
pub struct Answers {
    /// The number (0 by default): a number or a declared value of a type it does not fit is 0.
    pub number: u64,
    /// The flag (true by default).
    pub truth: bool,
    /// The bytes; none (the default): each method's own name.
    pub bytes: Option<Vec<u8>>,
    /// Whether the objects asked for are made (true by default); else each is refused (None).
    pub objects: bool,
    /// The kinds of object refused although the others are made (none by default).
    pub refused: Vec<&'static str>,
    /// Whether the implementation keeps a handle of every counted object it is given (false by default).
    ///
    /// As an implementation may, until `Log::let_go_kept`.
    pub keeps: bool,
}

impl Default for Answers {
    fn default() -> Answers {
        Answers { number: 0, truth: true, bytes: None, objects: true, refused: Vec::new(), keeps: false }
    }
}

impl Log {
    /// Makes a log whose calls numbered from `first` to before `past` panic once recorded.
    ///
    /// Its values' drops behave as `drops` says.
    pub fn panicking(first: usize, past: usize, drops: Drops) -> Log {
        Log { calls: Mutex::default(), made: AtomicUsize::default(), panicking_calls: (first, past), drops, alive: AtomicIsize::default(), panicked_drops: AtomicUsize::default(), deaths: Mutex::default(), answers: Answers::default(), kept: Mutex::default() }
    }

    /// Records one call; then panics if it is one of the panicking calls.
    pub fn record(&self, call: String) {
        let number = {
            let mut calls = self.calls.lock().unwrap_or_else(PoisonError::into_inner);
            calls.push(call);
            calls.len()
        };
        if number > self.panicking_calls.0 && number <= self.panicking_calls.1 {
            panic!("the recording's call {} panics", number - 1);
        }
    }

    /// Every call recorded so far.
    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// A new object of a kind.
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

    /// A new object of a kind asked for, or None where the answers refuse objects, or objects of that kind.
    pub fn object(self: &Arc<Self>, kind: &'static str) -> Option<Object> {
        (self.answers.objects && !self.answers.refused.contains(&kind)).then(|| self.made(kind))
    }

    /// How many of the screen, the contexts and the objects of this log live.
    pub fn alive(&self) -> isize {
        self.alive.load(Ordering::SeqCst)
    }

    /// How many drops of this log's values panicked.
    pub fn panicked_drops(&self) -> usize {
        self.panicked_drops.load(Ordering::SeqCst)
    }

    /// The number every method answering a number or a declared value gives, in its type (0 where it does not fit).
    pub fn number<T: TryFrom<u64> + Default>(&self) -> T {
        T::try_from(self.answers.number).unwrap_or_default()
    }

    /// The flag every method answering a flag gives.
    pub fn truth(&self) -> bool {
        self.answers.truth
    }

    /// The bytes `method` answers: the answers' bytes, or the method's own name.
    pub fn bytes(&self, method: &str) -> Vec<u8> {
        self.answers.bytes.clone().unwrap_or_else(|| method.as_bytes().to_vec())
    }

    /// What died, in order: `screen`, `context`, or an object's kind.
    pub fn deaths(&self) -> Vec<&'static str> {
        self.deaths.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// One more value of this log lives.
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
    /// An object of a kind and number, of no log.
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
    /// A screen recording into `log`, which counts it alive.
    fn with(log: Log, caps_seed: Option<usize>, refuses_contexts: bool) -> Recording {
        let log = Arc::new(log);
        log.born();
        Recording { log, caps_seed, refuses_contexts }
    }

    /// A screen recording into a new log, keeping Mesa's default capabilities.
    pub fn new() -> Recording {
        Recording::default()
    }

    /// A screen recording into a new log, setting every field of every capability to the seed's own value.
    pub fn filling_caps(seed: usize) -> Recording {
        Recording::with(Log::default(), Some(seed), false)
    }

    /// A screen recording into a new log whose methods answer as `answers` say.
    pub fn answering(answers: Answers) -> Recording {
        Recording::with(Log { answers, ..Log::default() }, None, false)
    }

    /// A screen recording into a new log that refuses every context asked of it.
    pub fn refusing_contexts() -> Recording {
        Recording::with(Log::default(), None, true)
    }

    /// A hostile screen (`Log::panicking`).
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
}

impl RecordingContext {
    /// A context recording into `log`, which counts it alive.
    pub fn new(log: &Arc<Log>) -> RecordingContext {
        log.born();
        RecordingContext { log: Arc::clone(log) }
    }
}

impl Drop for RecordingContext {
    fn drop(&mut self) {
        self.log.died("context");
    }
}

impl Gallium for Recording {
    type Compiler = wcontainers_mesa_compiler_direct::Bridge;
    type Context = RecordingContext;
    type Resource = Object;
    type Fence = Object;
    type Blend = Object;
    type DepthStencilAlpha = Object;
    type Rasterizer = Object;
    type Sampler = Object;
    type VertexElements = Object;
    type VertexShader = Object;
    type FragmentShader = Object;
    type GeometryShader = Object;
    type TessControlShader = Object;
    type TessEvaluationShader = Object;
    type ComputeShader = Object;
    type SamplerView = Object;
    type StreamOutputTarget = Object;
    type Query = Object;
    type ActiveQuery = Object;
    type EndOnlyQuery = Object;
    type Mapping = Object;

    fn context_create(&self, priv_: u64, flags: u32) -> Option<Self::Context> {
        self.log.record(format!("context_create priv_ {priv_:?} flags {flags:?}"));
        (!self.refuses_contexts).then(|| RecordingContext::new(&self.log))
    }

    fn destroy(&self) {
        self.log.record("destroy".to_string());
    }

    fn fence_finish(&self, ctx: Option<&Self::Context>, fence: &Arc<Self::Fence>, timeout: u64) -> bool {
        self.log.record(format!("fence_finish ctx {ctx:?} fence {fence:?} timeout {timeout:?}"));
        self.log.keep(fence);
        self.log.truth()
    }

    fn flush_frontbuffer(&self, ctx: Option<&Self::Context>, resource: &Arc<Self::Resource>, level: u32, layer: u32, winsys_drawable_handle: u64, subbox: Option<&PipeBox>) {
        self.log.record(format!("flush_frontbuffer ctx {ctx:?} resource {resource:?} level {level:?} layer {layer:?} winsys_drawable_handle {winsys_drawable_handle:?} subbox {subbox:?}"));
        self.log.keep(resource);
    }

    fn get_device_vendor(&self) -> Vec<u8> {
        self.log.record("get_device_vendor".to_string());
        self.log.bytes("get_device_vendor")
    }

    fn get_name(&self) -> Vec<u8> {
        self.log.record("get_name".to_string());
        self.log.bytes("get_name")
    }

    fn get_vendor(&self) -> Vec<u8> {
        self.log.record("get_vendor".to_string());
        self.log.bytes("get_vendor")
    }

    fn is_format_supported(&self, format: values::Format, target: values::TextureTarget, sample_count: u32, storage_sample_count: u32, bindings: u32) -> bool {
        self.log.record(format!("is_format_supported format {format:?} target {target:?} sample_count {sample_count:?} storage_sample_count {storage_sample_count:?} bindings {bindings:?}"));
        self.log.truth()
    }

    fn resource_create(&self, templat: &ResourceTemplate) -> Option<Self::Resource> {
        self.log.record(format!("resource_create templat {templat:?}"));
        self.log.object("Resource")
    }

    fn caps(&self, caps: &mut Caps) {
        self.log.record(format!("caps caps {caps:?}"));
        if let Some(seed) = self.caps_seed {
            *caps = filled_caps(seed);
        }
    }

    fn shader_caps(&self, stage: values::MesaShaderStage, caps: &mut ShaderCaps) {
        self.log.record(format!("shader_caps stage {stage:?} caps {caps:?}"));
        if let Some(seed) = self.caps_seed {
            *caps = filled_shader_caps(seed, usize::try_from(stage.0).unwrap_or(usize::MAX));
        }
    }

    fn compute_caps(&self, caps: &mut ComputeCaps) {
        self.log.record(format!("compute_caps caps {caps:?}"));
        if let Some(seed) = self.caps_seed {
            *caps = filled_compute_caps(seed);
        }
    }

}

impl GalliumContext for RecordingContext {
    type Screen = Recording;

    fn begin_query(&self, q: <Self::Screen as Gallium>::Query) -> Result<<Self::Screen as Gallium>::ActiveQuery, <Self::Screen as Gallium>::Query> {
        self.log.record(format!("begin_query q {q:?}"));
        Ok(q)
    }

    fn bind_blend_state(&self, arg1: Option<&<Self::Screen as Gallium>::Blend>) {
        self.log.record(format!("bind_blend_state arg1 {arg1:?}"));
    }

    fn bind_compute_state(&self, arg1: Option<&<Self::Screen as Gallium>::ComputeShader>) {
        self.log.record(format!("bind_compute_state arg1 {arg1:?}"));
    }

    fn bind_depth_stencil_alpha_state(&self, arg1: Option<&<Self::Screen as Gallium>::DepthStencilAlpha>) {
        self.log.record(format!("bind_depth_stencil_alpha_state arg1 {arg1:?}"));
    }

    fn bind_fs_state(&self, arg1: Option<&<Self::Screen as Gallium>::FragmentShader>) {
        self.log.record(format!("bind_fs_state arg1 {arg1:?}"));
    }

    fn bind_gs_state(&self, arg1: Option<&<Self::Screen as Gallium>::GeometryShader>) {
        self.log.record(format!("bind_gs_state arg1 {arg1:?}"));
    }

    fn bind_rasterizer_state(&self, arg1: Option<&<Self::Screen as Gallium>::Rasterizer>) {
        self.log.record(format!("bind_rasterizer_state arg1 {arg1:?}"));
    }

    fn bind_sampler_states(&self, shader: values::MesaShaderStage, start_slot: u32, samplers: &[Option<&<Self::Screen as Gallium>::Sampler>]) {
        self.log.record(format!("bind_sampler_states shader {shader:?} start_slot {start_slot:?} samplers {samplers:?}"));
    }

    fn bind_tcs_state(&self, arg1: Option<&<Self::Screen as Gallium>::TessControlShader>) {
        self.log.record(format!("bind_tcs_state arg1 {arg1:?}"));
    }

    fn bind_tes_state(&self, arg1: Option<&<Self::Screen as Gallium>::TessEvaluationShader>) {
        self.log.record(format!("bind_tes_state arg1 {arg1:?}"));
    }

    fn bind_vertex_elements_state(&self, arg1: Option<&<Self::Screen as Gallium>::VertexElements>) {
        self.log.record(format!("bind_vertex_elements_state arg1 {arg1:?}"));
    }

    fn bind_vs_state(&self, arg1: Option<&<Self::Screen as Gallium>::VertexShader>) {
        self.log.record(format!("bind_vs_state arg1 {arg1:?}"));
    }

    fn blit(&self, info: &BlitInfo<'_, <Self::Screen as Gallium>::Resource>) {
        self.log.record(format!("blit info {info:?}"));
    }

    fn buffer_map(&self, resource: &Arc<<Self::Screen as Gallium>::Resource>, level: u32, usage: values::MapFlags, arg4: &PipeBox) -> Option<Mapped<<Self::Screen as Gallium>::Mapping>> {
        self.log.record(format!("buffer_map resource {resource:?} level {level:?} usage {usage:?} arg4 {arg4:?}"));
        self.log.keep(resource);
        Some(Mapped { mapping: self.log.made("Mapping"), bytes: vec![0; MAPPED_BYTES], stride: 0, layer_stride: 0 })
    }

    fn buffer_subdata(&self, arg1: &Arc<<Self::Screen as Gallium>::Resource>, usage: values::MapFlags, offset: u32, data: &[u8]) {
        self.log.record(format!("buffer_subdata arg1 {arg1:?} usage {usage:?} offset {offset:?} data {data:?}"));
        self.log.keep(arg1);
    }

    fn buffer_unmap(&self, transfer: <Self::Screen as Gallium>::Mapping, written: &[u8]) {
        self.log.record(format!("buffer_unmap transfer {transfer:?} written {written:?}"));
    }

    fn clear(&self, buffers: u32, color_clear_mask: u32, stencil_clear_mask: u8, scissor_state: Option<&ScissorState>, color: &[u32; 4], depth: f64, stencil: u32) {
        self.log.record(format!("clear buffers {buffers:?} color_clear_mask {color_clear_mask:?} stencil_clear_mask {stencil_clear_mask:?} scissor_state {scissor_state:?} color {color:?} depth {depth:?} stencil {stencil:?}"));
    }

    fn clear_depth_stencil(&self, dst: &Surface<'_, <Self::Screen as Gallium>::Resource>, clear_flags: u32, depth: f64, stencil: u32, dstx: u32, dsty: u32, width: u32, height: u32, render_condition_enabled: bool) {
        self.log.record(format!("clear_depth_stencil dst {dst:?} clear_flags {clear_flags:?} depth {depth:?} stencil {stencil:?} dstx {dstx:?} dsty {dsty:?} width {width:?} height {height:?} render_condition_enabled {render_condition_enabled:?}"));
    }

    fn clear_render_target(&self, dst: &Surface<'_, <Self::Screen as Gallium>::Resource>, color: &[u32; 4], dstx: u32, dsty: u32, width: u32, height: u32, render_condition_enabled: bool) {
        self.log.record(format!("clear_render_target dst {dst:?} color {color:?} dstx {dstx:?} dsty {dsty:?} width {width:?} height {height:?} render_condition_enabled {render_condition_enabled:?}"));
    }

    fn create_blend_state(&self, arg1: &BlendState) -> Option<<Self::Screen as Gallium>::Blend> {
        self.log.record(format!("create_blend_state arg1 {arg1:?}"));
        self.log.object("Blend")
    }

    fn create_compute_state(&self, program: <<Self::Screen as Gallium>::Compiler as wcontainers_mesa_compiler::MesaCompiler>::ReceivedCompute, arg1: &ComputeState) -> Option<<Self::Screen as Gallium>::ComputeShader> {
        self.log.record(format!("create_compute_state program {program:?} arg1 {arg1:?}"));
        self.log.object("ComputeShader")
    }

    fn create_depth_stencil_alpha_state(&self, arg1: &DepthStencilAlphaState) -> Option<<Self::Screen as Gallium>::DepthStencilAlpha> {
        self.log.record(format!("create_depth_stencil_alpha_state arg1 {arg1:?}"));
        self.log.object("DepthStencilAlpha")
    }

    fn create_fs_state(&self, program: <<Self::Screen as Gallium>::Compiler as wcontainers_mesa_compiler::MesaCompiler>::ReceivedFragment, arg1: &ShaderState) -> Option<<Self::Screen as Gallium>::FragmentShader> {
        self.log.record(format!("create_fs_state program {program:?} arg1 {arg1:?}"));
        self.log.object("FragmentShader")
    }

    fn create_gs_state(&self, program: <<Self::Screen as Gallium>::Compiler as wcontainers_mesa_compiler::MesaCompiler>::ReceivedGeometry, arg1: &ShaderState) -> Option<<Self::Screen as Gallium>::GeometryShader> {
        self.log.record(format!("create_gs_state program {program:?} arg1 {arg1:?}"));
        self.log.object("GeometryShader")
    }

    fn create_query(&self, query_type: values::QueryType, index: u32) -> Option<<Self::Screen as Gallium>::Query> {
        self.log.record(format!("create_query query_type {query_type:?} index {index:?}"));
        self.log.object("Query")
    }

    fn create_query_end_only_query(&self, query_type: values::QueryType, index: u32) -> Option<<Self::Screen as Gallium>::EndOnlyQuery> {
        self.log.record(format!("create_query_end_only_query query_type {query_type:?} index {index:?}"));
        self.log.object("EndOnlyQuery")
    }

    fn create_rasterizer_state(&self, arg1: &RasterizerState) -> Option<<Self::Screen as Gallium>::Rasterizer> {
        self.log.record(format!("create_rasterizer_state arg1 {arg1:?}"));
        self.log.object("Rasterizer")
    }

    fn create_sampler_state(&self, arg1: &SamplerState) -> Option<<Self::Screen as Gallium>::Sampler> {
        self.log.record(format!("create_sampler_state arg1 {arg1:?}"));
        self.log.object("Sampler")
    }

    fn create_sampler_view(&self, texture: &Arc<<Self::Screen as Gallium>::Resource>, templat: &SamplerViewTemplate) -> Option<<Self::Screen as Gallium>::SamplerView> {
        self.log.record(format!("create_sampler_view texture {texture:?} templat {templat:?}"));
        self.log.keep(texture);
        self.log.object("SamplerView")
    }

    fn create_stream_output_target(&self, arg1: &Arc<<Self::Screen as Gallium>::Resource>, buffer_offset: u32, buffer_size: u32) -> Option<<Self::Screen as Gallium>::StreamOutputTarget> {
        self.log.record(format!("create_stream_output_target arg1 {arg1:?} buffer_offset {buffer_offset:?} buffer_size {buffer_size:?}"));
        self.log.keep(arg1);
        self.log.object("StreamOutputTarget")
    }

    fn create_tcs_state(&self, program: <<Self::Screen as Gallium>::Compiler as wcontainers_mesa_compiler::MesaCompiler>::ReceivedTessControl, arg1: &ShaderState) -> Option<<Self::Screen as Gallium>::TessControlShader> {
        self.log.record(format!("create_tcs_state program {program:?} arg1 {arg1:?}"));
        self.log.object("TessControlShader")
    }

    fn create_tes_state(&self, program: <<Self::Screen as Gallium>::Compiler as wcontainers_mesa_compiler::MesaCompiler>::ReceivedTessEvaluation, arg1: &ShaderState) -> Option<<Self::Screen as Gallium>::TessEvaluationShader> {
        self.log.record(format!("create_tes_state program {program:?} arg1 {arg1:?}"));
        self.log.object("TessEvaluationShader")
    }

    fn create_vertex_elements_state(&self, arg2: &[VertexElement]) -> Option<<Self::Screen as Gallium>::VertexElements> {
        self.log.record(format!("create_vertex_elements_state arg2 {arg2:?}"));
        self.log.object("VertexElements")
    }

    fn create_vs_state(&self, program: <<Self::Screen as Gallium>::Compiler as wcontainers_mesa_compiler::MesaCompiler>::ReceivedVertex, arg1: &ShaderState) -> Option<<Self::Screen as Gallium>::VertexShader> {
        self.log.record(format!("create_vs_state program {program:?} arg1 {arg1:?}"));
        self.log.object("VertexShader")
    }

    fn delete_blend_state(&self, arg1: <Self::Screen as Gallium>::Blend) {
        self.log.record(format!("delete_blend_state arg1 {arg1:?}"));
    }

    fn delete_compute_state(&self, arg1: <Self::Screen as Gallium>::ComputeShader) {
        self.log.record(format!("delete_compute_state arg1 {arg1:?}"));
    }

    fn delete_depth_stencil_alpha_state(&self, arg1: <Self::Screen as Gallium>::DepthStencilAlpha) {
        self.log.record(format!("delete_depth_stencil_alpha_state arg1 {arg1:?}"));
    }

    fn delete_fs_state(&self, arg1: <Self::Screen as Gallium>::FragmentShader) {
        self.log.record(format!("delete_fs_state arg1 {arg1:?}"));
    }

    fn delete_gs_state(&self, arg1: <Self::Screen as Gallium>::GeometryShader) {
        self.log.record(format!("delete_gs_state arg1 {arg1:?}"));
    }

    fn delete_rasterizer_state(&self, arg1: <Self::Screen as Gallium>::Rasterizer) {
        self.log.record(format!("delete_rasterizer_state arg1 {arg1:?}"));
    }

    fn delete_sampler_state(&self, arg1: <Self::Screen as Gallium>::Sampler) {
        self.log.record(format!("delete_sampler_state arg1 {arg1:?}"));
    }

    fn delete_tcs_state(&self, arg1: <Self::Screen as Gallium>::TessControlShader) {
        self.log.record(format!("delete_tcs_state arg1 {arg1:?}"));
    }

    fn delete_tes_state(&self, arg1: <Self::Screen as Gallium>::TessEvaluationShader) {
        self.log.record(format!("delete_tes_state arg1 {arg1:?}"));
    }

    fn delete_vertex_elements_state(&self, arg1: <Self::Screen as Gallium>::VertexElements) {
        self.log.record(format!("delete_vertex_elements_state arg1 {arg1:?}"));
    }

    fn delete_vs_state(&self, arg1: <Self::Screen as Gallium>::VertexShader) {
        self.log.record(format!("delete_vs_state arg1 {arg1:?}"));
    }

    fn destroy(&self) {
        self.log.record("destroy".to_string());
    }

    fn destroy_query(&self, q: <Self::Screen as Gallium>::Query) {
        self.log.record(format!("destroy_query q {q:?}"));
    }

    fn destroy_query_end_only_query(&self, q: <Self::Screen as Gallium>::EndOnlyQuery) {
        self.log.record(format!("destroy_query_end_only_query q {q:?}"));
    }

    fn destroy_query_active_query(&self, q: <Self::Screen as Gallium>::ActiveQuery) {
        self.log.record(format!("destroy_query_active_query q {q:?}"));
    }

    fn draw_vbo(&self, info: &DrawInfo<'_, <Self::Screen as Gallium>::Resource>, drawid_offset: u32, indirect: Option<&DrawIndirectInfo<'_, <Self::Screen as Gallium>::Resource, <Self::Screen as Gallium>::StreamOutputTarget>>, draws: &[DrawStartCountBias]) {
        self.log.record(format!("draw_vbo info {info:?} drawid_offset {drawid_offset:?} indirect {indirect:?} draws {draws:?}"));
    }

    fn end_query(&self, q: <Self::Screen as Gallium>::ActiveQuery) -> Result<<Self::Screen as Gallium>::Query, <Self::Screen as Gallium>::ActiveQuery> {
        self.log.record(format!("end_query q {q:?}"));
        Ok(q)
    }

    fn end_query_end_only_query(&self, q: &<Self::Screen as Gallium>::EndOnlyQuery) -> bool {
        self.log.record(format!("end_query_end_only_query q {q:?}"));
        self.log.truth()
    }

    fn flush(&self, flags: values::FlushFlags) -> Option<<Self::Screen as Gallium>::Fence> {
        self.log.record(format!("flush flags {flags:?}"));
        self.log.object("Fence")
    }

    fn flush_resource(&self, resource: &Arc<<Self::Screen as Gallium>::Resource>) {
        self.log.record(format!("flush_resource resource {resource:?}"));
        self.log.keep(resource);
    }

    fn generate_mipmap(&self, resource: &Arc<<Self::Screen as Gallium>::Resource>, format: values::Format, base_level: u32, last_level: u32, first_layer: u32, last_layer: u32) -> bool {
        self.log.record(format!("generate_mipmap resource {resource:?} format {format:?} base_level {base_level:?} last_level {last_level:?} first_layer {first_layer:?} last_layer {last_layer:?}"));
        self.log.keep(resource);
        self.log.truth()
    }

    fn get_device_reset_status(&self) -> values::ResetStatus {
        self.log.record("get_device_reset_status".to_string());
        values::ResetStatus(self.log.number())
    }

    fn get_query_result(&self, q: &<Self::Screen as Gallium>::Query, wait: bool, result: &mut [u8]) -> bool {
        self.log.record(format!("get_query_result q {q:?} wait {wait:?} result {result:?}"));
        self.log.truth()
    }

    fn get_query_result_end_only_query(&self, q: &<Self::Screen as Gallium>::EndOnlyQuery, wait: bool, result: &mut [u8]) -> bool {
        self.log.record(format!("get_query_result_end_only_query q {q:?} wait {wait:?} result {result:?}"));
        self.log.truth()
    }

    fn get_timestamp(&self) -> u64 {
        self.log.record("get_timestamp".to_string());
        self.log.number()
    }

    fn launch_grid(&self, info: &GridInfo<'_, <Self::Screen as Gallium>::Resource>) {
        self.log.record(format!("launch_grid info {info:?}"));
    }

    fn memory_barrier(&self, flags: u32) {
        self.log.record(format!("memory_barrier flags {flags:?}"));
    }

    fn render_condition(&self, query: Option<&<Self::Screen as Gallium>::Query>, condition: bool, mode: values::RenderCondFlag) {
        self.log.record(format!("render_condition query {query:?} condition {condition:?} mode {mode:?}"));
    }

    fn render_condition_end_only_query(&self, query: &<Self::Screen as Gallium>::EndOnlyQuery, condition: bool, mode: values::RenderCondFlag) {
        self.log.record(format!("render_condition_end_only_query query {query:?} condition {condition:?} mode {mode:?}"));
    }

    fn resource_copy_region(&self, dst: &Arc<<Self::Screen as Gallium>::Resource>, dst_level: u32, dstx: u32, dsty: u32, dstz: u32, src: &Arc<<Self::Screen as Gallium>::Resource>, src_level: u32, src_box: &PipeBox) {
        self.log.record(format!("resource_copy_region dst {dst:?} dst_level {dst_level:?} dstx {dstx:?} dsty {dsty:?} dstz {dstz:?} src {src:?} src_level {src_level:?} src_box {src_box:?}"));
        self.log.keep(dst);
        self.log.keep(src);
    }

    fn set_active_query_state(&self, enable: bool) {
        self.log.record(format!("set_active_query_state enable {enable:?}"));
    }

    fn set_blend_color(&self, arg1: &BlendColor) {
        self.log.record(format!("set_blend_color arg1 {arg1:?}"));
    }

    fn set_clip_state(&self, arg1: &ClipState) {
        self.log.record(format!("set_clip_state arg1 {arg1:?}"));
    }

    fn set_constant_buffer(&self, shader: values::MesaShaderStage, index: u32, buf: Option<&ConstantBuffer<'_, <Self::Screen as Gallium>::Resource>>) {
        self.log.record(format!("set_constant_buffer shader {shader:?} index {index:?} buf {buf:?}"));
    }

    fn set_framebuffer_state(&self, arg1: &FramebufferState<'_, <Self::Screen as Gallium>::Resource>) {
        self.log.record(format!("set_framebuffer_state arg1 {arg1:?}"));
    }

    fn set_patch_vertices(&self, patch_vertices: u8) {
        self.log.record(format!("set_patch_vertices patch_vertices {patch_vertices:?}"));
    }

    fn set_polygon_stipple(&self, arg1: &PolyStipple) {
        self.log.record(format!("set_polygon_stipple arg1 {arg1:?}"));
    }

    fn set_sample_mask(&self, sample_mask: u32) {
        self.log.record(format!("set_sample_mask sample_mask {sample_mask:?}"));
    }

    fn set_sampler_views(&self, shader: values::MesaShaderStage, start_slot: u32, num_views: u32, unbind_num_trailing_slots: u32, views: Option<&[Option<&Arc<<Self::Screen as Gallium>::SamplerView>>]>) {
        self.log.record(format!("set_sampler_views shader {shader:?} start_slot {start_slot:?} num_views {num_views:?} unbind_num_trailing_slots {unbind_num_trailing_slots:?} views {views:?}"));
        for handle in views.into_iter().flatten().flatten() {
            self.log.keep(handle);
        }
    }

    fn set_scissor_states(&self, start_slot: u32, arg3: &[ScissorState]) {
        self.log.record(format!("set_scissor_states start_slot {start_slot:?} arg3 {arg3:?}"));
    }

    fn set_shader_buffers(&self, shader: values::MesaShaderStage, start_slot: u32, count: u32, buffers: Option<&[ShaderBuffer<'_, <Self::Screen as Gallium>::Resource>]>, writable_bitmask: u32) {
        self.log.record(format!("set_shader_buffers shader {shader:?} start_slot {start_slot:?} count {count:?} buffers {buffers:?} writable_bitmask {writable_bitmask:?}"));
    }

    fn set_shader_images(&self, shader: values::MesaShaderStage, start_slot: u32, count: u32, unbind_num_trailing_slots: u32, images: Option<&[ImageView<'_, <Self::Screen as Gallium>::Resource>]>) {
        self.log.record(format!("set_shader_images shader {shader:?} start_slot {start_slot:?} count {count:?} unbind_num_trailing_slots {unbind_num_trailing_slots:?} images {images:?}"));
    }

    fn set_stencil_ref(&self, ref_: StencilRef) {
        self.log.record(format!("set_stencil_ref ref_ {ref_:?}"));
    }

    fn set_stream_output_targets(&self, targets: &[Option<&Arc<<Self::Screen as Gallium>::StreamOutputTarget>>], offsets: &[u32], output_prim: values::MesaPrim) {
        self.log.record(format!("set_stream_output_targets targets {targets:?} offsets {offsets:?} output_prim {output_prim:?}"));
        for handle in targets.iter().flatten() {
            self.log.keep(handle);
        }
    }

    fn set_vertex_buffers(&self, arg2: &[VertexBuffer<'_, <Self::Screen as Gallium>::Resource>]) {
        self.log.record(format!("set_vertex_buffers arg2 {arg2:?}"));
    }

    fn set_viewport_states(&self, start_slot: u32, arg3: &[ViewportState]) {
        self.log.record(format!("set_viewport_states start_slot {start_slot:?} arg3 {arg3:?}"));
    }

    fn texture_barrier(&self, flags: u32) {
        self.log.record(format!("texture_barrier flags {flags:?}"));
    }

    fn texture_subdata(&self, arg1: &Arc<<Self::Screen as Gallium>::Resource>, level: u32, usage: values::MapFlags, arg4: &PipeBox, data: &[u8], stride: u32, layer_stride: u64) {
        self.log.record(format!("texture_subdata arg1 {arg1:?} level {level:?} usage {usage:?} arg4 {arg4:?} data {data:?} stride {stride:?} layer_stride {layer_stride:?}"));
        self.log.keep(arg1);
    }

    fn helper_transfer_map(&self, prsc: &Arc<<Self::Screen as Gallium>::Resource>, level: u32, usage: values::MapFlags, box_: &PipeBox) -> Option<Mapped<<Self::Screen as Gallium>::Mapping>> {
        self.log.record(format!("helper_transfer_map prsc {prsc:?} level {level:?} usage {usage:?} box_ {box_:?}"));
        self.log.keep(prsc);
        Some(Mapped { mapping: self.log.made("Mapping"), bytes: vec![0; MAPPED_BYTES], stride: 0, layer_stride: 0 })
    }

    fn helper_transfer_unmap(&self, ptrans: <Self::Screen as Gallium>::Mapping, written: &[u8]) {
        self.log.record(format!("helper_transfer_unmap ptrans {ptrans:?} written {written:?}"));
    }

    fn helper_transfer_flush_region(&self, ptrans: &<Self::Screen as Gallium>::Mapping, written: &[u8], box_: &PipeBox) {
        self.log.record(format!("helper_transfer_flush_region ptrans {ptrans:?} written {written:?} box_ {box_:?}"));
    }

}

/// The seeds `filling_caps` takes.
pub const CAPS_SEEDS: usize = 2;

/// Every field of a stage's `ShaderCaps` set to a value of its own, by seed (the direct crate's caller.c holds Mesa's
/// screen to the same values); Mesa's defaults past the seeds and the stages.
pub fn filled_shader_caps(seed: usize, stage: usize) -> ShaderCaps {
    match (seed, stage) {
        (0, 0) => ShaderCaps { max_instructions: 65537, max_alu_instructions: 65538, max_tex_instructions: 65539, max_tex_indirections: 65540, max_control_flow_depth: 65541, max_inputs: 65542, max_outputs: 65543, max_const_buffer0_size: 65544, max_const_buffers: 65545, max_temps: 65546, max_texture_samplers: 65547, max_sampler_views: 65548, max_shader_buffers: 65549, max_shader_images: 65550, max_hw_atomic_counters: 65551, max_hw_atomic_counter_buffers: 65552, supported_irs: 65553, cont_supported: true, indirect_temp_addr: true, indirect_const_addr: false, subroutines: false, integers: true, int64_atomics: true, fp16: false, fp16_derivatives: false, fp16_const_buffers: true, fp16_no_denorms: true, int16: false, glsl_16bit_consts: false, glsl_16bit_load_dst: true, tgsi_sqrt_supported: true, tgsi_any_inout_decl_range: false },
        (0, 1) => ShaderCaps { max_instructions: 65569, max_alu_instructions: 65570, max_tex_instructions: 65571, max_tex_indirections: 65572, max_control_flow_depth: 65573, max_inputs: 65574, max_outputs: 65575, max_const_buffer0_size: 65576, max_const_buffers: 65577, max_temps: 65578, max_texture_samplers: 65579, max_sampler_views: 65580, max_shader_buffers: 65581, max_shader_images: 65582, max_hw_atomic_counters: 65583, max_hw_atomic_counter_buffers: 65584, supported_irs: 65585, cont_supported: true, indirect_temp_addr: true, indirect_const_addr: false, subroutines: false, integers: true, int64_atomics: true, fp16: false, fp16_derivatives: false, fp16_const_buffers: true, fp16_no_denorms: true, int16: false, glsl_16bit_consts: false, glsl_16bit_load_dst: true, tgsi_sqrt_supported: true, tgsi_any_inout_decl_range: false },
        (0, 2) => ShaderCaps { max_instructions: 65601, max_alu_instructions: 65602, max_tex_instructions: 65603, max_tex_indirections: 65604, max_control_flow_depth: 65605, max_inputs: 65606, max_outputs: 65607, max_const_buffer0_size: 65608, max_const_buffers: 65609, max_temps: 65610, max_texture_samplers: 65611, max_sampler_views: 65612, max_shader_buffers: 65613, max_shader_images: 65614, max_hw_atomic_counters: 65615, max_hw_atomic_counter_buffers: 65616, supported_irs: 65617, cont_supported: true, indirect_temp_addr: true, indirect_const_addr: false, subroutines: false, integers: true, int64_atomics: true, fp16: false, fp16_derivatives: false, fp16_const_buffers: true, fp16_no_denorms: true, int16: false, glsl_16bit_consts: false, glsl_16bit_load_dst: true, tgsi_sqrt_supported: true, tgsi_any_inout_decl_range: false },
        (0, 3) => ShaderCaps { max_instructions: 65633, max_alu_instructions: 65634, max_tex_instructions: 65635, max_tex_indirections: 65636, max_control_flow_depth: 65637, max_inputs: 65638, max_outputs: 65639, max_const_buffer0_size: 65640, max_const_buffers: 65641, max_temps: 65642, max_texture_samplers: 65643, max_sampler_views: 65644, max_shader_buffers: 65645, max_shader_images: 65646, max_hw_atomic_counters: 65647, max_hw_atomic_counter_buffers: 65648, supported_irs: 65649, cont_supported: true, indirect_temp_addr: true, indirect_const_addr: false, subroutines: false, integers: true, int64_atomics: true, fp16: false, fp16_derivatives: false, fp16_const_buffers: true, fp16_no_denorms: true, int16: false, glsl_16bit_consts: false, glsl_16bit_load_dst: true, tgsi_sqrt_supported: true, tgsi_any_inout_decl_range: false },
        (0, 4) => ShaderCaps { max_instructions: 65665, max_alu_instructions: 65666, max_tex_instructions: 65667, max_tex_indirections: 65668, max_control_flow_depth: 65669, max_inputs: 65670, max_outputs: 65671, max_const_buffer0_size: 65672, max_const_buffers: 65673, max_temps: 65674, max_texture_samplers: 65675, max_sampler_views: 65676, max_shader_buffers: 65677, max_shader_images: 65678, max_hw_atomic_counters: 65679, max_hw_atomic_counter_buffers: 65680, supported_irs: 65681, cont_supported: true, indirect_temp_addr: true, indirect_const_addr: false, subroutines: false, integers: true, int64_atomics: true, fp16: false, fp16_derivatives: false, fp16_const_buffers: true, fp16_no_denorms: true, int16: false, glsl_16bit_consts: false, glsl_16bit_load_dst: true, tgsi_sqrt_supported: true, tgsi_any_inout_decl_range: false },
        (0, 5) => ShaderCaps { max_instructions: 65697, max_alu_instructions: 65698, max_tex_instructions: 65699, max_tex_indirections: 65700, max_control_flow_depth: 65701, max_inputs: 65702, max_outputs: 65703, max_const_buffer0_size: 65704, max_const_buffers: 65705, max_temps: 65706, max_texture_samplers: 65707, max_sampler_views: 65708, max_shader_buffers: 65709, max_shader_images: 65710, max_hw_atomic_counters: 65711, max_hw_atomic_counter_buffers: 65712, supported_irs: 65713, cont_supported: true, indirect_temp_addr: true, indirect_const_addr: false, subroutines: false, integers: true, int64_atomics: true, fp16: false, fp16_derivatives: false, fp16_const_buffers: true, fp16_no_denorms: true, int16: false, glsl_16bit_consts: false, glsl_16bit_load_dst: true, tgsi_sqrt_supported: true, tgsi_any_inout_decl_range: false },
        (0, 6) => ShaderCaps { max_instructions: 65729, max_alu_instructions: 65730, max_tex_instructions: 65731, max_tex_indirections: 65732, max_control_flow_depth: 65733, max_inputs: 65734, max_outputs: 65735, max_const_buffer0_size: 65736, max_const_buffers: 65737, max_temps: 65738, max_texture_samplers: 65739, max_sampler_views: 65740, max_shader_buffers: 65741, max_shader_images: 65742, max_hw_atomic_counters: 65743, max_hw_atomic_counter_buffers: 65744, supported_irs: 65745, cont_supported: true, indirect_temp_addr: true, indirect_const_addr: false, subroutines: false, integers: true, int64_atomics: true, fp16: false, fp16_derivatives: false, fp16_const_buffers: true, fp16_no_denorms: true, int16: false, glsl_16bit_consts: false, glsl_16bit_load_dst: true, tgsi_sqrt_supported: true, tgsi_any_inout_decl_range: false },
        (0, 7) => ShaderCaps { max_instructions: 65761, max_alu_instructions: 65762, max_tex_instructions: 65763, max_tex_indirections: 65764, max_control_flow_depth: 65765, max_inputs: 65766, max_outputs: 65767, max_const_buffer0_size: 65768, max_const_buffers: 65769, max_temps: 65770, max_texture_samplers: 65771, max_sampler_views: 65772, max_shader_buffers: 65773, max_shader_images: 65774, max_hw_atomic_counters: 65775, max_hw_atomic_counter_buffers: 65776, supported_irs: 65777, cont_supported: true, indirect_temp_addr: true, indirect_const_addr: false, subroutines: false, integers: true, int64_atomics: true, fp16: false, fp16_derivatives: false, fp16_const_buffers: true, fp16_no_denorms: true, int16: false, glsl_16bit_consts: false, glsl_16bit_load_dst: true, tgsi_sqrt_supported: true, tgsi_any_inout_decl_range: false },
        (1, 0) => ShaderCaps { max_instructions: 65539, max_alu_instructions: 65540, max_tex_instructions: 65541, max_tex_indirections: 65542, max_control_flow_depth: 65543, max_inputs: 65544, max_outputs: 65545, max_const_buffer0_size: 65546, max_const_buffers: 65547, max_temps: 65548, max_texture_samplers: 65549, max_sampler_views: 65550, max_shader_buffers: 65551, max_shader_images: 65552, max_hw_atomic_counters: 65553, max_hw_atomic_counter_buffers: 65554, supported_irs: 65555, cont_supported: false, indirect_temp_addr: false, indirect_const_addr: true, subroutines: true, integers: false, int64_atomics: false, fp16: true, fp16_derivatives: true, fp16_const_buffers: false, fp16_no_denorms: false, int16: true, glsl_16bit_consts: true, glsl_16bit_load_dst: false, tgsi_sqrt_supported: false, tgsi_any_inout_decl_range: true },
        (1, 1) => ShaderCaps { max_instructions: 65571, max_alu_instructions: 65572, max_tex_instructions: 65573, max_tex_indirections: 65574, max_control_flow_depth: 65575, max_inputs: 65576, max_outputs: 65577, max_const_buffer0_size: 65578, max_const_buffers: 65579, max_temps: 65580, max_texture_samplers: 65581, max_sampler_views: 65582, max_shader_buffers: 65583, max_shader_images: 65584, max_hw_atomic_counters: 65585, max_hw_atomic_counter_buffers: 65586, supported_irs: 65587, cont_supported: false, indirect_temp_addr: false, indirect_const_addr: true, subroutines: true, integers: false, int64_atomics: false, fp16: true, fp16_derivatives: true, fp16_const_buffers: false, fp16_no_denorms: false, int16: true, glsl_16bit_consts: true, glsl_16bit_load_dst: false, tgsi_sqrt_supported: false, tgsi_any_inout_decl_range: true },
        (1, 2) => ShaderCaps { max_instructions: 65603, max_alu_instructions: 65604, max_tex_instructions: 65605, max_tex_indirections: 65606, max_control_flow_depth: 65607, max_inputs: 65608, max_outputs: 65609, max_const_buffer0_size: 65610, max_const_buffers: 65611, max_temps: 65612, max_texture_samplers: 65613, max_sampler_views: 65614, max_shader_buffers: 65615, max_shader_images: 65616, max_hw_atomic_counters: 65617, max_hw_atomic_counter_buffers: 65618, supported_irs: 65619, cont_supported: false, indirect_temp_addr: false, indirect_const_addr: true, subroutines: true, integers: false, int64_atomics: false, fp16: true, fp16_derivatives: true, fp16_const_buffers: false, fp16_no_denorms: false, int16: true, glsl_16bit_consts: true, glsl_16bit_load_dst: false, tgsi_sqrt_supported: false, tgsi_any_inout_decl_range: true },
        (1, 3) => ShaderCaps { max_instructions: 65635, max_alu_instructions: 65636, max_tex_instructions: 65637, max_tex_indirections: 65638, max_control_flow_depth: 65639, max_inputs: 65640, max_outputs: 65641, max_const_buffer0_size: 65642, max_const_buffers: 65643, max_temps: 65644, max_texture_samplers: 65645, max_sampler_views: 65646, max_shader_buffers: 65647, max_shader_images: 65648, max_hw_atomic_counters: 65649, max_hw_atomic_counter_buffers: 65650, supported_irs: 65651, cont_supported: false, indirect_temp_addr: false, indirect_const_addr: true, subroutines: true, integers: false, int64_atomics: false, fp16: true, fp16_derivatives: true, fp16_const_buffers: false, fp16_no_denorms: false, int16: true, glsl_16bit_consts: true, glsl_16bit_load_dst: false, tgsi_sqrt_supported: false, tgsi_any_inout_decl_range: true },
        (1, 4) => ShaderCaps { max_instructions: 65667, max_alu_instructions: 65668, max_tex_instructions: 65669, max_tex_indirections: 65670, max_control_flow_depth: 65671, max_inputs: 65672, max_outputs: 65673, max_const_buffer0_size: 65674, max_const_buffers: 65675, max_temps: 65676, max_texture_samplers: 65677, max_sampler_views: 65678, max_shader_buffers: 65679, max_shader_images: 65680, max_hw_atomic_counters: 65681, max_hw_atomic_counter_buffers: 65682, supported_irs: 65683, cont_supported: false, indirect_temp_addr: false, indirect_const_addr: true, subroutines: true, integers: false, int64_atomics: false, fp16: true, fp16_derivatives: true, fp16_const_buffers: false, fp16_no_denorms: false, int16: true, glsl_16bit_consts: true, glsl_16bit_load_dst: false, tgsi_sqrt_supported: false, tgsi_any_inout_decl_range: true },
        (1, 5) => ShaderCaps { max_instructions: 65699, max_alu_instructions: 65700, max_tex_instructions: 65701, max_tex_indirections: 65702, max_control_flow_depth: 65703, max_inputs: 65704, max_outputs: 65705, max_const_buffer0_size: 65706, max_const_buffers: 65707, max_temps: 65708, max_texture_samplers: 65709, max_sampler_views: 65710, max_shader_buffers: 65711, max_shader_images: 65712, max_hw_atomic_counters: 65713, max_hw_atomic_counter_buffers: 65714, supported_irs: 65715, cont_supported: false, indirect_temp_addr: false, indirect_const_addr: true, subroutines: true, integers: false, int64_atomics: false, fp16: true, fp16_derivatives: true, fp16_const_buffers: false, fp16_no_denorms: false, int16: true, glsl_16bit_consts: true, glsl_16bit_load_dst: false, tgsi_sqrt_supported: false, tgsi_any_inout_decl_range: true },
        (1, 6) => ShaderCaps { max_instructions: 65731, max_alu_instructions: 65732, max_tex_instructions: 65733, max_tex_indirections: 65734, max_control_flow_depth: 65735, max_inputs: 65736, max_outputs: 65737, max_const_buffer0_size: 65738, max_const_buffers: 65739, max_temps: 65740, max_texture_samplers: 65741, max_sampler_views: 65742, max_shader_buffers: 65743, max_shader_images: 65744, max_hw_atomic_counters: 65745, max_hw_atomic_counter_buffers: 65746, supported_irs: 65747, cont_supported: false, indirect_temp_addr: false, indirect_const_addr: true, subroutines: true, integers: false, int64_atomics: false, fp16: true, fp16_derivatives: true, fp16_const_buffers: false, fp16_no_denorms: false, int16: true, glsl_16bit_consts: true, glsl_16bit_load_dst: false, tgsi_sqrt_supported: false, tgsi_any_inout_decl_range: true },
        (1, 7) => ShaderCaps { max_instructions: 65763, max_alu_instructions: 65764, max_tex_instructions: 65765, max_tex_indirections: 65766, max_control_flow_depth: 65767, max_inputs: 65768, max_outputs: 65769, max_const_buffer0_size: 65770, max_const_buffers: 65771, max_temps: 65772, max_texture_samplers: 65773, max_sampler_views: 65774, max_shader_buffers: 65775, max_shader_images: 65776, max_hw_atomic_counters: 65777, max_hw_atomic_counter_buffers: 65778, supported_irs: 65779, cont_supported: false, indirect_temp_addr: false, indirect_const_addr: true, subroutines: true, integers: false, int64_atomics: false, fp16: true, fp16_derivatives: true, fp16_const_buffers: false, fp16_no_denorms: false, int16: true, glsl_16bit_consts: true, glsl_16bit_load_dst: false, tgsi_sqrt_supported: false, tgsi_any_inout_decl_range: true },
        _ => ShaderCaps::default(),
    }
}

/// Every field of `Caps` set to a value of its own, by seed; Mesa's defaults past the seeds.
pub fn filled_caps(seed: usize) -> Caps {
    match seed {
        0 => Caps { graphics: false, npot_textures: true, anisotropic_filter: true, occlusion_query: false, query_time_elapsed: false, texture_shadow_map: true, texture_swizzle: true, texture_mirror_clamp: false, blend_equation_separate: false, primitive_restart: true, primitive_restart_fixed_index: true, indep_blend_enable: false, indep_blend_func: false, fs_coord_origin_upper_left: true, fs_coord_origin_lower_left: true, fs_coord_pixel_center_half_integer: false, fs_coord_pixel_center_integer: false, depth_clip_disable: true, depth_clip_disable_separate: true, depth_clamp_enable: false, shader_stencil_export: false, vs_instanceid: true, vertex_element_instance_divisor: true, fragment_color_clamped: false, mixed_colorbuffer_formats: false, seamless_cube_map: true, seamless_cube_map_per_texture: true, conditional_render: false, texture_barrier: false, stream_output_pause_resume: true, tgsi_can_compact_constants: true, vertex_color_unclamped: false, vertex_color_clamped: false, quads_follow_provoking_vertex_convention: true, user_vertex_buffers: true, compute: false, start_instance: false, query_timestamp: true, texture_multisample: true, cube_map_array: false, texture_buffer_objects: false, buffer_sampler_view_rgba_only: true, tgsi_texcoord: true, query_pipeline_statistics: false, mixed_framebuffer_sizes: false, vs_layer_viewport: true, texture_gather_sm5: true, buffer_map_persistent_coherent: false, fake_sw_msaa: false, texture_query_lod: true, sample_shading: true, texture_gather_offsets: false, vs_window_space_position: false, draw_indirect: true, fs_fine_derivative: true, uma: false, conditional_render_inverted: false, sampler_view_target: true, clip_halfz: true, polygon_offset_clamp: false, multisample_z_resolve: false, resource_from_user_memory: true, resource_from_user_memory_compute_only: true, device_reset_status_query: false, texture_float_linear: false, texture_half_float_linear: true, depth_bounds_test: true, native_fp32_depth: false, texture_query_samples: false, force_persample_interp: true, shareable_shaders: true, copy_between_compressed_and_plain_formats: false, clear_scissored: false, clear_masked: true, draw_parameters: true, shader_pack_half_float: false, multi_draw_indirect: false, multi_draw_indirect_params: true, multi_draw_indirect_partial_stride: true, fs_position_is_sysval: false, fs_point_is_sysval: false, fs_face_is_integer_sysval: true, invalidate_buffer: true, generate_mipmap: false, string_marker: false, surface_no_compress: true, surface_reinterpret_blocks: true, compressed_surface_reinterpret_blocks_layered: false, query_buffer_object: false, query_memory_info: true, framebuffer_no_attachment: true, robust_buffer_access_behavior: false, cull_distance: false, shader_group_vote: true, shader_array_components: true, stream_output_interleave_buffers: false, native_fence_fd: false, glsl_tess_levels_as_inputs: true, legacy_math_rules: true, fp16: false, doubles: false, int64: true, shader_clock: true, shader_realtime_clock: false, polygon_mode_fill_rectangle: false, shader_ballot: true, tes_layer_viewport: true, can_bind_const_buffer_as_vertex: false, allow_mapped_buffers_during_execution: false, post_depth_coverage: true, bindless_texture: true, nir_samplers_as_deref: false, query_so_overflow: false, memobj: true, load_constbuf: true, tile_raster_order: false, signed_vertex_buffer_offset: false, fence_signal: true, packed_uniforms: true, conservative_raster_post_snap_triangles: false, conservative_raster_post_snap_points_lines: false, conservative_raster_pre_snap_triangles: true, conservative_raster_pre_snap_points_lines: true, conservative_raster_post_depth_coverage: false, conservative_raster_inner_coverage: false, programmable_sample_locations: true, texture_mirror_clamp_to_edge: true, surface_sample_count: false, image_atomic_float_add: false, query_pipeline_statistics_single: true, dest_surface_srgb_control: true, compute_grid_info_last_block: false, compute_shader_derivatives: false, image_load_formatted: true, image_store_formatted: true, throttle: false, cl_gl_sharing: false, prefer_compute_for_multimedia: true, fragment_shader_interlock: true, fbfetch_coherent: false, atomic_float_minmax: false, fragment_shader_texture_lod: true, fragment_shader_derivatives: true, fragment_shader_depth: false, texture_shadow_lod: false, shader_samples_identical: true, image_atomic_inc_wrap: true, prefer_imm_arrays_as_constbuf: false, gl_spirv: false, gl_spirv_variable_pointers: true, demote_to_helper_invocation: true, tgsi_tg4_component_in_swizzle: false, flatshade: false, alpha_test: true, two_sided_color: true, opencl_integer_functions: false, integer_multiply_32x16: false, frontend_noop: true, nir_images_as_deref: true, packed_stream_output: false, viewport_transform_lowered: false, psiz_clamped: true, viewport_swizzle: true, system_svm: false, viewport_mask: false, alpha_to_coverage_dither_control: true, map_unsynchronized_thread_safe: true, nir_atomics_as_deref: false, no_clip_on_copy_tex: false, shader_atomic_int64: true, device_protected_surface: true, prefer_real_buffer_in_constbuf0: false, gl_clamp: false, texrect: true, sampler_reduction_minmax: true, sampler_reduction_minmax_arb: false, allow_dynamic_vao_fastpath: false, emulate_nonfixed_primitive_restart: true, prefer_back_buffer_reuse: true, draw_vertex_state: false, prefer_pot_aligned_varyings: false, sparse_texture_full_array_cube_mipmaps: true, query_sparse_texture_residency: true, clamp_sparse_texture_lod: false, allow_draw_out_of_order: false, hardware_gl_select: true, dithering: true, fbfetch_zs: false, timeline_semaphore_import: false, device_protected_context: true, allow_glthread_buffer_subdata_opt: true, null_textures: false, astc_void_extents_need_denorm_flush: false, validate_all_dirty_states: true, has_const_bw: true, performance_monitor: false, texture_sampler_independent: false, astc_decode_mode: true, shader_subgroup_quad_all_stages: true, call_finalize_nir_in_linker: false, mesh_shader: false, representative_fragment_test: true, prefer_persp: true, blit_3d: false, glsl_bindless_handles_are_32bit: false, polygon_stipple: true, disable_custom_border_color_caching: true, needs_split_planar_samplers: false, accelerated: 66001, min_texel_offset: 66002, max_texel_offset: 66003, min_texture_gather_offset: 66004, max_texture_gather_offset: 66005, max_dual_source_render_targets: 66006, max_render_targets: 66007, max_texture_2d_size: 66008, max_texture_3d_levels: 66009, max_texture_cube_levels: 66010, max_stream_output_buffers: 66011, max_texture_array_layers: 66012, max_stream_output_separate_components: 66013, max_stream_output_interleaved_components: 66014, glsl_feature_level: 66015, glsl_feature_level_compatibility: 66016, essl_feature_level: 66017, constant_buffer_offset_alignment: 66018, timer_resolution: 66019, min_map_buffer_alignment: 66020, texture_buffer_offset_alignment: 66021, linear_image_pitch_alignment: 66022, linear_image_base_address_alignment: 66023, texture_transfer_modes: 66024, texture_border_color_quirk: 66025, max_texel_buffer_elements: 66026, max_viewports: 66027, max_geometry_output_vertices: 66028, max_geometry_total_output_components: 66029, max_texture_gather_components: 66030, max_vertex_streams: 66031, vendor_id: 66032, device_id: 66033, video_memory: 66034, max_vertex_attrib_stride: 66035, max_shader_patch_varyings: 66036, shader_buffer_offset_alignment: 66037, pci_group: 66038, pci_bus: 66039, pci_device: 66040, pci_function: 66041, max_window_rectangles: 66042, viewport_subpixel_bits: 66043, rasterizer_subpixel_bits: 66044, mixed_color_depth_bits: 66045, fbfetch: 66046, blend_equation_advanced: 66047, sparse_buffer_page_size: 66048, max_combined_shader_output_resources: 66049, framebuffer_msaa_constraints: 66050, context_priority_mask: 66051, constbuf0_flags: 66052, max_conservative_raster_subpixel_precision_bias: 66053, max_gs_invocations: 66054, max_shader_buffer_size: 66055, max_combined_shader_buffers: 66056, max_combined_image_uniforms: 66057, max_combined_hw_atomic_counters: 66058, max_combined_hw_atomic_counter_buffers: 66059, max_texture_upload_memory_budget: 66060, max_vertex_element_src_offset: 66061, max_varyings: 66062, ignored_output_varyings: [4294967823, 4294967824, 4294967825, 4294967826, 4294967827, 4294967828, 4294967829, 4294967830], dmabuf: 66071, clip_planes: 66072, max_vertex_buffers: 66073, gl_begin_end_buffer_size: 66074, glsl_zero_init: 66075, max_texture_mb: 66076, supported_prim_modes: 66077, supported_prim_modes_with_restart: 66078, max_sparse_texture_size: 66079, max_sparse_3d_texture_size: 66080, max_sparse_array_texture_layers: 66081, max_constant_buffer_size: 66082, query_timestamp_bits: 66083, shader_subgroup_size: 66084, shader_subgroup_supported_stages: 66085, shader_subgroup_supported_features: 66086, shader_pixel_local_storage_size: 66087, shader_pixel_local_storage_fast_size: 66088, multiview: 66089, max_label_length: 66090, max_timeline_semaphore_difference: 4294967851, map_client_pointer: 66092, min_vma: 4294967853, max_vma: 4294967854, hw_clear_buffer_sizes: 815, device_type: values::DeviceType(66096), vertex_input_alignment: values::VertexInputAlignment(66097), endianness: values::Endian(66098), point_size_fixed: values::PointSizeLowerMode(66099), min_line_width: 1564.25, min_line_width_aa: 1565.25, max_line_width: 1566.25, max_line_width_aa: 1567.25, line_width_granularity: 1568.25, min_point_size: 1569.25, min_point_size_aa: 1570.25, max_point_size: 1571.25, max_point_size_aa: 1572.25, point_size_granularity: 1573.25, max_texture_anisotropy: 1574.25, max_texture_lod_bias: 1575.25, min_conservative_raster_dilate: 1576.25, max_conservative_raster_dilate: 1577.25, conservative_raster_dilate_granularity: 1578.25, mesh: MeshCaps { max_task_work_group_total_count: 66115, max_mesh_work_group_total_count: 66116, max_mesh_work_group_invocations: 66117, max_task_work_group_invocations: 66118, max_task_payload_size: 66119, max_task_shared_memory_size: 66120, max_mesh_shared_memory_size: 66121, max_task_payload_and_shared_memory_size: 66122, max_mesh_payload_and_shared_memory_size: 66123, max_mesh_output_memory_size: 66124, max_mesh_payload_and_output_memory_size: 66125, max_mesh_output_vertices: 66126, max_mesh_output_primitives: 66127, max_mesh_output_components: 66128, max_mesh_output_layers: 66129, max_mesh_multiview_view_count: 66130, mesh_output_per_vertex_granularity: 66131, mesh_output_per_primitive_granularity: 66132, max_preferred_task_work_group_invocations: 66133, max_preferred_mesh_work_group_invocations: 66134, mesh_prefers_local_invocation_vertex_output: true, mesh_prefers_local_invocation_primitive_output: false, mesh_prefers_compact_vertex_output: false, mesh_prefers_compact_primitive_output: true, max_task_work_group_count: [66139, 66140, 66141], max_mesh_work_group_count: [66142, 66143, 66144], max_task_work_group_size: [66145, 66146, 66147], max_mesh_work_group_size: [66148, 66149, 66150], pipeline_statistic_queries: true } },
        1 => Caps { graphics: true, npot_textures: false, anisotropic_filter: false, occlusion_query: true, query_time_elapsed: true, texture_shadow_map: false, texture_swizzle: false, texture_mirror_clamp: true, blend_equation_separate: true, primitive_restart: false, primitive_restart_fixed_index: false, indep_blend_enable: true, indep_blend_func: true, fs_coord_origin_upper_left: false, fs_coord_origin_lower_left: false, fs_coord_pixel_center_half_integer: true, fs_coord_pixel_center_integer: true, depth_clip_disable: false, depth_clip_disable_separate: false, depth_clamp_enable: true, shader_stencil_export: true, vs_instanceid: false, vertex_element_instance_divisor: false, fragment_color_clamped: true, mixed_colorbuffer_formats: true, seamless_cube_map: false, seamless_cube_map_per_texture: false, conditional_render: true, texture_barrier: true, stream_output_pause_resume: false, tgsi_can_compact_constants: false, vertex_color_unclamped: true, vertex_color_clamped: true, quads_follow_provoking_vertex_convention: false, user_vertex_buffers: false, compute: true, start_instance: true, query_timestamp: false, texture_multisample: false, cube_map_array: true, texture_buffer_objects: true, buffer_sampler_view_rgba_only: false, tgsi_texcoord: false, query_pipeline_statistics: true, mixed_framebuffer_sizes: true, vs_layer_viewport: false, texture_gather_sm5: false, buffer_map_persistent_coherent: true, fake_sw_msaa: true, texture_query_lod: false, sample_shading: false, texture_gather_offsets: true, vs_window_space_position: true, draw_indirect: false, fs_fine_derivative: false, uma: true, conditional_render_inverted: true, sampler_view_target: false, clip_halfz: false, polygon_offset_clamp: true, multisample_z_resolve: true, resource_from_user_memory: false, resource_from_user_memory_compute_only: false, device_reset_status_query: true, texture_float_linear: true, texture_half_float_linear: false, depth_bounds_test: false, native_fp32_depth: true, texture_query_samples: true, force_persample_interp: false, shareable_shaders: false, copy_between_compressed_and_plain_formats: true, clear_scissored: true, clear_masked: false, draw_parameters: false, shader_pack_half_float: true, multi_draw_indirect: true, multi_draw_indirect_params: false, multi_draw_indirect_partial_stride: false, fs_position_is_sysval: true, fs_point_is_sysval: true, fs_face_is_integer_sysval: false, invalidate_buffer: false, generate_mipmap: true, string_marker: true, surface_no_compress: false, surface_reinterpret_blocks: false, compressed_surface_reinterpret_blocks_layered: true, query_buffer_object: true, query_memory_info: false, framebuffer_no_attachment: false, robust_buffer_access_behavior: true, cull_distance: true, shader_group_vote: false, shader_array_components: false, stream_output_interleave_buffers: true, native_fence_fd: true, glsl_tess_levels_as_inputs: false, legacy_math_rules: false, fp16: true, doubles: true, int64: false, shader_clock: false, shader_realtime_clock: true, polygon_mode_fill_rectangle: true, shader_ballot: false, tes_layer_viewport: false, can_bind_const_buffer_as_vertex: true, allow_mapped_buffers_during_execution: true, post_depth_coverage: false, bindless_texture: false, nir_samplers_as_deref: true, query_so_overflow: true, memobj: false, load_constbuf: false, tile_raster_order: true, signed_vertex_buffer_offset: true, fence_signal: false, packed_uniforms: false, conservative_raster_post_snap_triangles: true, conservative_raster_post_snap_points_lines: true, conservative_raster_pre_snap_triangles: false, conservative_raster_pre_snap_points_lines: false, conservative_raster_post_depth_coverage: true, conservative_raster_inner_coverage: true, programmable_sample_locations: false, texture_mirror_clamp_to_edge: false, surface_sample_count: true, image_atomic_float_add: true, query_pipeline_statistics_single: false, dest_surface_srgb_control: false, compute_grid_info_last_block: true, compute_shader_derivatives: true, image_load_formatted: false, image_store_formatted: false, throttle: true, cl_gl_sharing: true, prefer_compute_for_multimedia: false, fragment_shader_interlock: false, fbfetch_coherent: true, atomic_float_minmax: true, fragment_shader_texture_lod: false, fragment_shader_derivatives: false, fragment_shader_depth: true, texture_shadow_lod: true, shader_samples_identical: false, image_atomic_inc_wrap: false, prefer_imm_arrays_as_constbuf: true, gl_spirv: true, gl_spirv_variable_pointers: false, demote_to_helper_invocation: false, tgsi_tg4_component_in_swizzle: true, flatshade: true, alpha_test: false, two_sided_color: false, opencl_integer_functions: true, integer_multiply_32x16: true, frontend_noop: false, nir_images_as_deref: false, packed_stream_output: true, viewport_transform_lowered: true, psiz_clamped: false, viewport_swizzle: false, system_svm: true, viewport_mask: true, alpha_to_coverage_dither_control: false, map_unsynchronized_thread_safe: false, nir_atomics_as_deref: true, no_clip_on_copy_tex: true, shader_atomic_int64: false, device_protected_surface: false, prefer_real_buffer_in_constbuf0: true, gl_clamp: true, texrect: false, sampler_reduction_minmax: false, sampler_reduction_minmax_arb: true, allow_dynamic_vao_fastpath: true, emulate_nonfixed_primitive_restart: false, prefer_back_buffer_reuse: false, draw_vertex_state: true, prefer_pot_aligned_varyings: true, sparse_texture_full_array_cube_mipmaps: false, query_sparse_texture_residency: false, clamp_sparse_texture_lod: true, allow_draw_out_of_order: true, hardware_gl_select: false, dithering: false, fbfetch_zs: true, timeline_semaphore_import: true, device_protected_context: false, allow_glthread_buffer_subdata_opt: false, null_textures: true, astc_void_extents_need_denorm_flush: true, validate_all_dirty_states: false, has_const_bw: false, performance_monitor: true, texture_sampler_independent: true, astc_decode_mode: false, shader_subgroup_quad_all_stages: false, call_finalize_nir_in_linker: true, mesh_shader: true, representative_fragment_test: false, prefer_persp: false, blit_3d: true, glsl_bindless_handles_are_32bit: true, polygon_stipple: false, disable_custom_border_color_caching: false, needs_split_planar_samplers: true, accelerated: 66003, min_texel_offset: 66004, max_texel_offset: 66005, min_texture_gather_offset: 66006, max_texture_gather_offset: 66007, max_dual_source_render_targets: 66008, max_render_targets: 66009, max_texture_2d_size: 66010, max_texture_3d_levels: 66011, max_texture_cube_levels: 66012, max_stream_output_buffers: 66013, max_texture_array_layers: 66014, max_stream_output_separate_components: 66015, max_stream_output_interleaved_components: 66016, glsl_feature_level: 66017, glsl_feature_level_compatibility: 66018, essl_feature_level: 66019, constant_buffer_offset_alignment: 66020, timer_resolution: 66021, min_map_buffer_alignment: 66022, texture_buffer_offset_alignment: 66023, linear_image_pitch_alignment: 66024, linear_image_base_address_alignment: 66025, texture_transfer_modes: 66026, texture_border_color_quirk: 66027, max_texel_buffer_elements: 66028, max_viewports: 66029, max_geometry_output_vertices: 66030, max_geometry_total_output_components: 66031, max_texture_gather_components: 66032, max_vertex_streams: 66033, vendor_id: 66034, device_id: 66035, video_memory: 66036, max_vertex_attrib_stride: 66037, max_shader_patch_varyings: 66038, shader_buffer_offset_alignment: 66039, pci_group: 66040, pci_bus: 66041, pci_device: 66042, pci_function: 66043, max_window_rectangles: 66044, viewport_subpixel_bits: 66045, rasterizer_subpixel_bits: 66046, mixed_color_depth_bits: 66047, fbfetch: 66048, blend_equation_advanced: 66049, sparse_buffer_page_size: 66050, max_combined_shader_output_resources: 66051, framebuffer_msaa_constraints: 66052, context_priority_mask: 66053, constbuf0_flags: 66054, max_conservative_raster_subpixel_precision_bias: 66055, max_gs_invocations: 66056, max_shader_buffer_size: 66057, max_combined_shader_buffers: 66058, max_combined_image_uniforms: 66059, max_combined_hw_atomic_counters: 66060, max_combined_hw_atomic_counter_buffers: 66061, max_texture_upload_memory_budget: 66062, max_vertex_element_src_offset: 66063, max_varyings: 66064, ignored_output_varyings: [4294967825, 4294967826, 4294967827, 4294967828, 4294967829, 4294967830, 4294967831, 4294967832], dmabuf: 66073, clip_planes: 66074, max_vertex_buffers: 66075, gl_begin_end_buffer_size: 66076, glsl_zero_init: 66077, max_texture_mb: 66078, supported_prim_modes: 66079, supported_prim_modes_with_restart: 66080, max_sparse_texture_size: 66081, max_sparse_3d_texture_size: 66082, max_sparse_array_texture_layers: 66083, max_constant_buffer_size: 66084, query_timestamp_bits: 66085, shader_subgroup_size: 66086, shader_subgroup_supported_stages: 66087, shader_subgroup_supported_features: 66088, shader_pixel_local_storage_size: 66089, shader_pixel_local_storage_fast_size: 66090, multiview: 66091, max_label_length: 66092, max_timeline_semaphore_difference: 4294967853, map_client_pointer: 66094, min_vma: 4294967855, max_vma: 4294967856, hw_clear_buffer_sizes: 817, device_type: values::DeviceType(66098), vertex_input_alignment: values::VertexInputAlignment(66099), endianness: values::Endian(66100), point_size_fixed: values::PointSizeLowerMode(66101), min_line_width: 1566.25, min_line_width_aa: 1567.25, max_line_width: 1568.25, max_line_width_aa: 1569.25, line_width_granularity: 1570.25, min_point_size: 1571.25, min_point_size_aa: 1572.25, max_point_size: 1573.25, max_point_size_aa: 1574.25, point_size_granularity: 1575.25, max_texture_anisotropy: 1576.25, max_texture_lod_bias: 1577.25, min_conservative_raster_dilate: 1578.25, max_conservative_raster_dilate: 1579.25, conservative_raster_dilate_granularity: 1580.25, mesh: MeshCaps { max_task_work_group_total_count: 66117, max_mesh_work_group_total_count: 66118, max_mesh_work_group_invocations: 66119, max_task_work_group_invocations: 66120, max_task_payload_size: 66121, max_task_shared_memory_size: 66122, max_mesh_shared_memory_size: 66123, max_task_payload_and_shared_memory_size: 66124, max_mesh_payload_and_shared_memory_size: 66125, max_mesh_output_memory_size: 66126, max_mesh_payload_and_output_memory_size: 66127, max_mesh_output_vertices: 66128, max_mesh_output_primitives: 66129, max_mesh_output_components: 66130, max_mesh_output_layers: 66131, max_mesh_multiview_view_count: 66132, mesh_output_per_vertex_granularity: 66133, mesh_output_per_primitive_granularity: 66134, max_preferred_task_work_group_invocations: 66135, max_preferred_mesh_work_group_invocations: 66136, mesh_prefers_local_invocation_vertex_output: false, mesh_prefers_local_invocation_primitive_output: true, mesh_prefers_compact_vertex_output: true, mesh_prefers_compact_primitive_output: false, max_task_work_group_count: [66141, 66142, 66143], max_mesh_work_group_count: [66144, 66145, 66146], max_task_work_group_size: [66147, 66148, 66149], max_mesh_work_group_size: [66150, 66151, 66152], pipeline_statistic_queries: false } },
        _ => Caps::default(),
    }
}

/// Every field of `ComputeCaps` set to a value of its own, by seed; Mesa's defaults past the seeds.
pub fn filled_compute_caps(seed: usize) -> ComputeCaps {
    match seed {
        0 => ComputeCaps { address_bits: 66152, grid_dimension: 66153, max_grid_size: [66154, 66155, 66156], max_block_size: [66157, 66158, 66159], max_threads_per_block: 66160, max_local_size: 66161, max_clock_frequency: 66162, max_compute_units: 66163, max_subgroups: 66164, subgroup_sizes: 66165, max_variable_threads_per_block: 66166, max_mem_alloc_size: 4294967927, max_global_size: 4294967928 },
        1 => ComputeCaps { address_bits: 66154, grid_dimension: 66155, max_grid_size: [66156, 66157, 66158], max_block_size: [66159, 66160, 66161], max_threads_per_block: 66162, max_local_size: 66163, max_clock_frequency: 66164, max_compute_units: 66165, max_subgroups: 66166, subgroup_sizes: 66167, max_variable_threads_per_block: 66168, max_mem_alloc_size: 4294967929, max_global_size: 4294967930 },
        _ => ComputeCaps::default(),
    }
}
