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
    /// The kinds of object refused although the others are made, and the methods whose turns are refused.
    ///
    /// A turn refused hands its object back. None by default.
    pub refused: Vec<&'static str>,
    /// Whether the implementation keeps a handle of every counted object it is given (false by default).
    ///
    /// As an implementation may, until `Log::let_go_kept`.
    pub keeps: bool,
    /// A function called with each method's name as the method begins (none by default).
    ///
    /// A hostile implementation calling back into its caller: a test changes client memory while a call is served.
    pub during: Option<fn(&'static str)>,
}

impl Default for Answers {
    fn default() -> Answers {
        Answers { number: 0, truth: true, bytes: None, objects: true, refused: Vec::new(), keeps: false, during: None }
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

    /// Calls the answers' `during` with `method`, where they have one.
    pub fn during(&self, method: &'static str) {
        if let Some(during) = self.answers.during {
            during(method);
        }
    }

    /// Whether the answers refuse a turn of `method` (it hands its object back).
    pub fn refuses(&self, method: &str) -> bool {
        self.answers.refused.contains(&method)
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
        self.log.during("context_create");
        self.log.record(format!("context_create priv_ {priv_:?} flags {flags:?}"));
        (!self.refuses_contexts).then(|| RecordingContext::new(&self.log))
    }

    fn destroy(&self) {
        self.log.during("destroy");
        self.log.record("destroy".to_string());
    }

    fn fence_finish(&self, ctx: Option<&Self::Context>, fence: &Arc<Self::Fence>, timeout: u64) -> bool {
        self.log.during("fence_finish");
        let ctx_shown = ctx.map(|_| "context");
        self.log.record(format!("fence_finish ctx {ctx_shown:?} fence {fence:?} timeout {timeout:?}"));
        self.log.keep(fence);
        self.log.truth()
    }

    fn flush_frontbuffer(&self, ctx: Option<&Self::Context>, resource: &Arc<Self::Resource>, level: u32, layer: u32, winsys_drawable_handle: u64, subbox: Option<&PipeBox>) {
        self.log.during("flush_frontbuffer");
        let ctx_shown = ctx.map(|_| "context");
        self.log.record(format!("flush_frontbuffer ctx {ctx_shown:?} resource {resource:?} level {level:?} layer {layer:?} winsys_drawable_handle {winsys_drawable_handle:?} subbox {subbox:?}"));
        self.log.keep(resource);
    }

    fn get_device_vendor(&self) -> Vec<u8> {
        self.log.during("get_device_vendor");
        self.log.record("get_device_vendor".to_string());
        self.log.bytes("get_device_vendor")
    }

    fn get_name(&self) -> Vec<u8> {
        self.log.during("get_name");
        self.log.record("get_name".to_string());
        self.log.bytes("get_name")
    }

    fn get_vendor(&self) -> Vec<u8> {
        self.log.during("get_vendor");
        self.log.record("get_vendor".to_string());
        self.log.bytes("get_vendor")
    }

    fn is_format_supported(&self, format: values::Format, target: values::TextureTarget, sample_count: u32, storage_sample_count: u32, bindings: u32) -> bool {
        self.log.during("is_format_supported");
        self.log.record(format!("is_format_supported format {format:?} target {target:?} sample_count {sample_count:?} storage_sample_count {storage_sample_count:?} bindings {bindings:?}"));
        self.log.truth()
    }

    fn resource_create(&self, templat: &ResourceTemplate) -> Option<Self::Resource> {
        self.log.during("resource_create");
        self.log.record(format!("resource_create templat {templat:?}"));
        self.log.object("Resource")
    }

    fn caps(&self, caps: &mut Caps) {
        self.log.during("caps");
        self.log.record(format!("caps caps {caps:?}"));
        if let Some(seed) = self.caps_seed {
            *caps = filled_caps(seed);
        }
    }

    fn shader_caps(&self, stage: values::MesaShaderStage, caps: &mut ShaderCaps) {
        self.log.during("shader_caps");
        self.log.record(format!("shader_caps stage {stage:?} caps {caps:?}"));
        if let Some(seed) = self.caps_seed {
            *caps = filled_shader_caps(seed, usize::try_from(stage.0).unwrap_or(usize::MAX));
        }
    }

    fn compute_caps(&self, caps: &mut ComputeCaps) {
        self.log.during("compute_caps");
        self.log.record(format!("compute_caps caps {caps:?}"));
        if let Some(seed) = self.caps_seed {
            *caps = filled_compute_caps(seed);
        }
    }

}

impl GalliumContext for RecordingContext {
    type Screen = Recording;

    fn begin_query(&self, q: <Self::Screen as Gallium>::Query) -> Result<<Self::Screen as Gallium>::ActiveQuery, <Self::Screen as Gallium>::Query> {
        self.log.during("begin_query");
        self.log.record(format!("begin_query q {q:?}"));
        if self.log.refuses("begin_query") { Err(q) } else { Ok(q) }
    }

    fn bind_blend_state(&self, arg1: Option<&<Self::Screen as Gallium>::Blend>) {
        self.log.during("bind_blend_state");
        self.log.record(format!("bind_blend_state arg1 {arg1:?}"));
    }

    fn bind_compute_state(&self, arg1: Option<&<Self::Screen as Gallium>::ComputeShader>) {
        self.log.during("bind_compute_state");
        self.log.record(format!("bind_compute_state arg1 {arg1:?}"));
    }

    fn bind_depth_stencil_alpha_state(&self, arg1: Option<&<Self::Screen as Gallium>::DepthStencilAlpha>) {
        self.log.during("bind_depth_stencil_alpha_state");
        self.log.record(format!("bind_depth_stencil_alpha_state arg1 {arg1:?}"));
    }

    fn bind_fs_state(&self, arg1: Option<&<Self::Screen as Gallium>::FragmentShader>) {
        self.log.during("bind_fs_state");
        self.log.record(format!("bind_fs_state arg1 {arg1:?}"));
    }

    fn bind_gs_state(&self, arg1: Option<&<Self::Screen as Gallium>::GeometryShader>) {
        self.log.during("bind_gs_state");
        self.log.record(format!("bind_gs_state arg1 {arg1:?}"));
    }

    fn bind_rasterizer_state(&self, arg1: Option<&<Self::Screen as Gallium>::Rasterizer>) {
        self.log.during("bind_rasterizer_state");
        self.log.record(format!("bind_rasterizer_state arg1 {arg1:?}"));
    }

    fn bind_sampler_states(&self, shader: values::MesaShaderStage, start_slot: u32, samplers: &[Option<&<Self::Screen as Gallium>::Sampler>]) {
        self.log.during("bind_sampler_states");
        self.log.record(format!("bind_sampler_states shader {shader:?} start_slot {start_slot:?} samplers {samplers:?}"));
    }

    fn bind_tcs_state(&self, arg1: Option<&<Self::Screen as Gallium>::TessControlShader>) {
        self.log.during("bind_tcs_state");
        self.log.record(format!("bind_tcs_state arg1 {arg1:?}"));
    }

    fn bind_tes_state(&self, arg1: Option<&<Self::Screen as Gallium>::TessEvaluationShader>) {
        self.log.during("bind_tes_state");
        self.log.record(format!("bind_tes_state arg1 {arg1:?}"));
    }

    fn bind_vertex_elements_state(&self, arg1: Option<&<Self::Screen as Gallium>::VertexElements>) {
        self.log.during("bind_vertex_elements_state");
        self.log.record(format!("bind_vertex_elements_state arg1 {arg1:?}"));
    }

    fn bind_vs_state(&self, arg1: Option<&<Self::Screen as Gallium>::VertexShader>) {
        self.log.during("bind_vs_state");
        self.log.record(format!("bind_vs_state arg1 {arg1:?}"));
    }

    fn blit(&self, info: &BlitInfo<'_, <Self::Screen as Gallium>::Resource>) {
        self.log.during("blit");
        self.log.record(format!("blit info {info:?}"));
    }

    fn buffer_map(&self, resource: &Arc<<Self::Screen as Gallium>::Resource>, level: u32, usage: values::MapFlags, arg4: &PipeBox) -> Option<Mapped<<Self::Screen as Gallium>::Mapping>> {
        self.log.during("buffer_map");
        self.log.record(format!("buffer_map resource {resource:?} level {level:?} usage {usage:?} arg4 {arg4:?}"));
        self.log.keep(resource);
        Some(Mapped { mapping: self.log.made("Mapping"), bytes: vec![0; MAPPED_BYTES], stride: 0, layer_stride: 0 })
    }

    fn buffer_subdata(&self, arg1: &Arc<<Self::Screen as Gallium>::Resource>, usage: values::MapFlags, offset: u32, data: &[u8]) {
        self.log.during("buffer_subdata");
        self.log.record(format!("buffer_subdata arg1 {arg1:?} usage {usage:?} offset {offset:?} data {data:?}"));
        self.log.keep(arg1);
    }

    fn buffer_unmap(&self, transfer: <Self::Screen as Gallium>::Mapping, written: &[u8]) {
        self.log.during("buffer_unmap");
        self.log.record(format!("buffer_unmap transfer {transfer:?} written {written:?}"));
    }

    fn clear(&self, buffers: u32, color_clear_mask: u32, stencil_clear_mask: u8, scissor_state: Option<&ScissorState>, color: &[u32; 4], depth: f64, stencil: u32) {
        self.log.during("clear");
        self.log.record(format!("clear buffers {buffers:?} color_clear_mask {color_clear_mask:?} stencil_clear_mask {stencil_clear_mask:?} scissor_state {scissor_state:?} color {color:?} depth {depth:?} stencil {stencil:?}"));
    }

    fn clear_depth_stencil(&self, dst: &Surface<'_, <Self::Screen as Gallium>::Resource>, clear_flags: u32, depth: f64, stencil: u32, dstx: u32, dsty: u32, width: u32, height: u32, render_condition_enabled: bool) {
        self.log.during("clear_depth_stencil");
        self.log.record(format!("clear_depth_stencil dst {dst:?} clear_flags {clear_flags:?} depth {depth:?} stencil {stencil:?} dstx {dstx:?} dsty {dsty:?} width {width:?} height {height:?} render_condition_enabled {render_condition_enabled:?}"));
    }

    fn clear_render_target(&self, dst: &Surface<'_, <Self::Screen as Gallium>::Resource>, color: &[u32; 4], dstx: u32, dsty: u32, width: u32, height: u32, render_condition_enabled: bool) {
        self.log.during("clear_render_target");
        self.log.record(format!("clear_render_target dst {dst:?} color {color:?} dstx {dstx:?} dsty {dsty:?} width {width:?} height {height:?} render_condition_enabled {render_condition_enabled:?}"));
    }

    fn create_blend_state(&self, arg1: &BlendState) -> Option<<Self::Screen as Gallium>::Blend> {
        self.log.during("create_blend_state");
        self.log.record(format!("create_blend_state arg1 {arg1:?}"));
        self.log.object("Blend")
    }

    fn create_compute_state(&self, program: <<Self::Screen as Gallium>::Compiler as wcontainers_mesa_compiler::MesaCompiler>::ReceivedCompute, arg1: &ComputeState) -> Option<<Self::Screen as Gallium>::ComputeShader> {
        self.log.during("create_compute_state");
        self.log.record(format!("create_compute_state program {program:?} arg1 {arg1:?}"));
        self.log.object("ComputeShader")
    }

    fn create_depth_stencil_alpha_state(&self, arg1: &DepthStencilAlphaState) -> Option<<Self::Screen as Gallium>::DepthStencilAlpha> {
        self.log.during("create_depth_stencil_alpha_state");
        self.log.record(format!("create_depth_stencil_alpha_state arg1 {arg1:?}"));
        self.log.object("DepthStencilAlpha")
    }

    fn create_fs_state(&self, program: <<Self::Screen as Gallium>::Compiler as wcontainers_mesa_compiler::MesaCompiler>::ReceivedFragment, arg1: &ShaderState) -> Option<<Self::Screen as Gallium>::FragmentShader> {
        self.log.during("create_fs_state");
        self.log.record(format!("create_fs_state program {program:?} arg1 {arg1:?}"));
        self.log.object("FragmentShader")
    }

    fn create_gs_state(&self, program: <<Self::Screen as Gallium>::Compiler as wcontainers_mesa_compiler::MesaCompiler>::ReceivedGeometry, arg1: &ShaderState) -> Option<<Self::Screen as Gallium>::GeometryShader> {
        self.log.during("create_gs_state");
        self.log.record(format!("create_gs_state program {program:?} arg1 {arg1:?}"));
        self.log.object("GeometryShader")
    }

    fn create_query(&self, query_type: values::QueryType, index: u32) -> Option<<Self::Screen as Gallium>::Query> {
        self.log.during("create_query");
        self.log.record(format!("create_query query_type {query_type:?} index {index:?}"));
        self.log.object("Query")
    }

    fn create_query_end_only_query(&self, query_type: values::QueryType, index: u32) -> Option<<Self::Screen as Gallium>::EndOnlyQuery> {
        self.log.during("create_query_end_only_query");
        self.log.record(format!("create_query_end_only_query query_type {query_type:?} index {index:?}"));
        self.log.object("EndOnlyQuery")
    }

    fn create_rasterizer_state(&self, arg1: &RasterizerState) -> Option<<Self::Screen as Gallium>::Rasterizer> {
        self.log.during("create_rasterizer_state");
        self.log.record(format!("create_rasterizer_state arg1 {arg1:?}"));
        self.log.object("Rasterizer")
    }

    fn create_sampler_state(&self, arg1: &SamplerState) -> Option<<Self::Screen as Gallium>::Sampler> {
        self.log.during("create_sampler_state");
        self.log.record(format!("create_sampler_state arg1 {arg1:?}"));
        self.log.object("Sampler")
    }

    fn create_sampler_view(&self, texture: &Arc<<Self::Screen as Gallium>::Resource>, templat: &SamplerViewTemplate) -> Option<<Self::Screen as Gallium>::SamplerView> {
        self.log.during("create_sampler_view");
        self.log.record(format!("create_sampler_view texture {texture:?} templat {templat:?}"));
        self.log.keep(texture);
        self.log.object("SamplerView")
    }

    fn create_stream_output_target(&self, arg1: &Arc<<Self::Screen as Gallium>::Resource>, buffer_offset: u32, buffer_size: u32) -> Option<<Self::Screen as Gallium>::StreamOutputTarget> {
        self.log.during("create_stream_output_target");
        self.log.record(format!("create_stream_output_target arg1 {arg1:?} buffer_offset {buffer_offset:?} buffer_size {buffer_size:?}"));
        self.log.keep(arg1);
        self.log.object("StreamOutputTarget")
    }

    fn create_tcs_state(&self, program: <<Self::Screen as Gallium>::Compiler as wcontainers_mesa_compiler::MesaCompiler>::ReceivedTessControl, arg1: &ShaderState) -> Option<<Self::Screen as Gallium>::TessControlShader> {
        self.log.during("create_tcs_state");
        self.log.record(format!("create_tcs_state program {program:?} arg1 {arg1:?}"));
        self.log.object("TessControlShader")
    }

    fn create_tes_state(&self, program: <<Self::Screen as Gallium>::Compiler as wcontainers_mesa_compiler::MesaCompiler>::ReceivedTessEvaluation, arg1: &ShaderState) -> Option<<Self::Screen as Gallium>::TessEvaluationShader> {
        self.log.during("create_tes_state");
        self.log.record(format!("create_tes_state program {program:?} arg1 {arg1:?}"));
        self.log.object("TessEvaluationShader")
    }

    fn create_vertex_elements_state(&self, arg2: &[VertexElement]) -> Option<<Self::Screen as Gallium>::VertexElements> {
        self.log.during("create_vertex_elements_state");
        self.log.record(format!("create_vertex_elements_state arg2 {arg2:?}"));
        self.log.object("VertexElements")
    }

    fn create_vs_state(&self, program: <<Self::Screen as Gallium>::Compiler as wcontainers_mesa_compiler::MesaCompiler>::ReceivedVertex, arg1: &ShaderState) -> Option<<Self::Screen as Gallium>::VertexShader> {
        self.log.during("create_vs_state");
        self.log.record(format!("create_vs_state program {program:?} arg1 {arg1:?}"));
        self.log.object("VertexShader")
    }

    fn delete_blend_state(&self, arg1: <Self::Screen as Gallium>::Blend) {
        self.log.during("delete_blend_state");
        self.log.record(format!("delete_blend_state arg1 {arg1:?}"));
    }

    fn delete_compute_state(&self, arg1: <Self::Screen as Gallium>::ComputeShader) {
        self.log.during("delete_compute_state");
        self.log.record(format!("delete_compute_state arg1 {arg1:?}"));
    }

    fn delete_depth_stencil_alpha_state(&self, arg1: <Self::Screen as Gallium>::DepthStencilAlpha) {
        self.log.during("delete_depth_stencil_alpha_state");
        self.log.record(format!("delete_depth_stencil_alpha_state arg1 {arg1:?}"));
    }

    fn delete_fs_state(&self, arg1: <Self::Screen as Gallium>::FragmentShader) {
        self.log.during("delete_fs_state");
        self.log.record(format!("delete_fs_state arg1 {arg1:?}"));
    }

    fn delete_gs_state(&self, arg1: <Self::Screen as Gallium>::GeometryShader) {
        self.log.during("delete_gs_state");
        self.log.record(format!("delete_gs_state arg1 {arg1:?}"));
    }

    fn delete_rasterizer_state(&self, arg1: <Self::Screen as Gallium>::Rasterizer) {
        self.log.during("delete_rasterizer_state");
        self.log.record(format!("delete_rasterizer_state arg1 {arg1:?}"));
    }

    fn delete_sampler_state(&self, arg1: <Self::Screen as Gallium>::Sampler) {
        self.log.during("delete_sampler_state");
        self.log.record(format!("delete_sampler_state arg1 {arg1:?}"));
    }

    fn delete_tcs_state(&self, arg1: <Self::Screen as Gallium>::TessControlShader) {
        self.log.during("delete_tcs_state");
        self.log.record(format!("delete_tcs_state arg1 {arg1:?}"));
    }

    fn delete_tes_state(&self, arg1: <Self::Screen as Gallium>::TessEvaluationShader) {
        self.log.during("delete_tes_state");
        self.log.record(format!("delete_tes_state arg1 {arg1:?}"));
    }

    fn delete_vertex_elements_state(&self, arg1: <Self::Screen as Gallium>::VertexElements) {
        self.log.during("delete_vertex_elements_state");
        self.log.record(format!("delete_vertex_elements_state arg1 {arg1:?}"));
    }

    fn delete_vs_state(&self, arg1: <Self::Screen as Gallium>::VertexShader) {
        self.log.during("delete_vs_state");
        self.log.record(format!("delete_vs_state arg1 {arg1:?}"));
    }

    fn destroy(&self) {
        self.log.during("destroy");
        self.log.record("destroy".to_string());
    }

    fn destroy_query(&self, q: <Self::Screen as Gallium>::Query) {
        self.log.during("destroy_query");
        self.log.record(format!("destroy_query q {q:?}"));
    }

    fn destroy_query_end_only_query(&self, q: <Self::Screen as Gallium>::EndOnlyQuery) {
        self.log.during("destroy_query_end_only_query");
        self.log.record(format!("destroy_query_end_only_query q {q:?}"));
    }

    fn destroy_query_active_query(&self, q: <Self::Screen as Gallium>::ActiveQuery) {
        self.log.during("destroy_query_active_query");
        self.log.record(format!("destroy_query_active_query q {q:?}"));
    }

    fn draw_vbo(&self, info: &DrawInfo<'_, <Self::Screen as Gallium>::Resource>, drawid_offset: u32, indirect: Option<&DrawIndirectInfo<'_, <Self::Screen as Gallium>::Resource, <Self::Screen as Gallium>::StreamOutputTarget>>, draws: &[DrawStartCountBias]) {
        self.log.during("draw_vbo");
        self.log.record(format!("draw_vbo info {info:?} drawid_offset {drawid_offset:?} indirect {indirect:?} draws {draws:?}"));
    }

    fn end_query(&self, q: <Self::Screen as Gallium>::ActiveQuery) -> Result<<Self::Screen as Gallium>::Query, <Self::Screen as Gallium>::ActiveQuery> {
        self.log.during("end_query");
        self.log.record(format!("end_query q {q:?}"));
        if self.log.refuses("end_query") { Err(q) } else { Ok(q) }
    }

    fn end_query_end_only_query(&self, q: &<Self::Screen as Gallium>::EndOnlyQuery) -> bool {
        self.log.during("end_query_end_only_query");
        self.log.record(format!("end_query_end_only_query q {q:?}"));
        self.log.truth()
    }

    fn flush(&self, flags: values::FlushFlags) -> Option<<Self::Screen as Gallium>::Fence> {
        self.log.during("flush");
        self.log.record(format!("flush flags {flags:?}"));
        self.log.object("Fence")
    }

    fn flush_resource(&self, resource: &Arc<<Self::Screen as Gallium>::Resource>) {
        self.log.during("flush_resource");
        self.log.record(format!("flush_resource resource {resource:?}"));
        self.log.keep(resource);
    }

    fn generate_mipmap(&self, resource: &Arc<<Self::Screen as Gallium>::Resource>, format: values::Format, base_level: u32, last_level: u32, first_layer: u32, last_layer: u32) -> bool {
        self.log.during("generate_mipmap");
        self.log.record(format!("generate_mipmap resource {resource:?} format {format:?} base_level {base_level:?} last_level {last_level:?} first_layer {first_layer:?} last_layer {last_layer:?}"));
        self.log.keep(resource);
        self.log.truth()
    }

    fn get_device_reset_status(&self) -> values::ResetStatus {
        self.log.during("get_device_reset_status");
        self.log.record("get_device_reset_status".to_string());
        values::ResetStatus(self.log.number())
    }

    fn get_query_result(&self, q: &<Self::Screen as Gallium>::Query, wait: bool, result: &mut [u8]) -> bool {
        self.log.during("get_query_result");
        self.log.record(format!("get_query_result q {q:?} wait {wait:?} result {result:?}"));
        for (to, from) in result.iter_mut().zip(self.log.bytes("get_query_result")) {
            *to = from;
        }
        self.log.truth()
    }

    fn get_query_result_end_only_query(&self, q: &<Self::Screen as Gallium>::EndOnlyQuery, wait: bool, result: &mut [u8]) -> bool {
        self.log.during("get_query_result_end_only_query");
        self.log.record(format!("get_query_result_end_only_query q {q:?} wait {wait:?} result {result:?}"));
        for (to, from) in result.iter_mut().zip(self.log.bytes("get_query_result_end_only_query")) {
            *to = from;
        }
        self.log.truth()
    }

    fn get_timestamp(&self) -> u64 {
        self.log.during("get_timestamp");
        self.log.record("get_timestamp".to_string());
        self.log.number()
    }

    fn launch_grid(&self, info: &GridInfo<'_, <Self::Screen as Gallium>::Resource>) {
        self.log.during("launch_grid");
        self.log.record(format!("launch_grid info {info:?}"));
    }

    fn memory_barrier(&self, flags: u32) {
        self.log.during("memory_barrier");
        self.log.record(format!("memory_barrier flags {flags:?}"));
    }

    fn render_condition(&self, query: Option<&<Self::Screen as Gallium>::Query>, condition: bool, mode: values::RenderCondFlag) {
        self.log.during("render_condition");
        self.log.record(format!("render_condition query {query:?} condition {condition:?} mode {mode:?}"));
    }

    fn render_condition_end_only_query(&self, query: &<Self::Screen as Gallium>::EndOnlyQuery, condition: bool, mode: values::RenderCondFlag) {
        self.log.during("render_condition_end_only_query");
        self.log.record(format!("render_condition_end_only_query query {query:?} condition {condition:?} mode {mode:?}"));
    }

    fn resource_copy_region(&self, dst: &Arc<<Self::Screen as Gallium>::Resource>, dst_level: u32, dstx: u32, dsty: u32, dstz: u32, src: &Arc<<Self::Screen as Gallium>::Resource>, src_level: u32, src_box: &PipeBox) {
        self.log.during("resource_copy_region");
        self.log.record(format!("resource_copy_region dst {dst:?} dst_level {dst_level:?} dstx {dstx:?} dsty {dsty:?} dstz {dstz:?} src {src:?} src_level {src_level:?} src_box {src_box:?}"));
        self.log.keep(dst);
        self.log.keep(src);
    }

    fn set_active_query_state(&self, enable: bool) {
        self.log.during("set_active_query_state");
        self.log.record(format!("set_active_query_state enable {enable:?}"));
    }

    fn set_blend_color(&self, arg1: &BlendColor) {
        self.log.during("set_blend_color");
        self.log.record(format!("set_blend_color arg1 {arg1:?}"));
    }

    fn set_clip_state(&self, arg1: &ClipState) {
        self.log.during("set_clip_state");
        self.log.record(format!("set_clip_state arg1 {arg1:?}"));
    }

    fn set_constant_buffer(&self, shader: values::MesaShaderStage, index: u32, buf: Option<&ConstantBuffer<'_, <Self::Screen as Gallium>::Resource>>) {
        self.log.during("set_constant_buffer");
        self.log.record(format!("set_constant_buffer shader {shader:?} index {index:?} buf {buf:?}"));
    }

    fn set_framebuffer_state(&self, arg1: &FramebufferState<'_, <Self::Screen as Gallium>::Resource>) {
        self.log.during("set_framebuffer_state");
        self.log.record(format!("set_framebuffer_state arg1 {arg1:?}"));
    }

    fn set_patch_vertices(&self, patch_vertices: u8) {
        self.log.during("set_patch_vertices");
        self.log.record(format!("set_patch_vertices patch_vertices {patch_vertices:?}"));
    }

    fn set_polygon_stipple(&self, arg1: &PolyStipple) {
        self.log.during("set_polygon_stipple");
        self.log.record(format!("set_polygon_stipple arg1 {arg1:?}"));
    }

    fn set_sample_mask(&self, sample_mask: u32) {
        self.log.during("set_sample_mask");
        self.log.record(format!("set_sample_mask sample_mask {sample_mask:?}"));
    }

    fn set_sampler_views(&self, shader: values::MesaShaderStage, start_slot: u32, num_views: u32, unbind_num_trailing_slots: u32, views: Option<&[Option<&Arc<<Self::Screen as Gallium>::SamplerView>>]>) {
        self.log.during("set_sampler_views");
        self.log.record(format!("set_sampler_views shader {shader:?} start_slot {start_slot:?} num_views {num_views:?} unbind_num_trailing_slots {unbind_num_trailing_slots:?} views {views:?}"));
        for handle in views.into_iter().flatten().flatten() {
            self.log.keep(handle);
        }
    }

    fn set_scissor_states(&self, start_slot: u32, arg3: &[ScissorState]) {
        self.log.during("set_scissor_states");
        self.log.record(format!("set_scissor_states start_slot {start_slot:?} arg3 {arg3:?}"));
    }

    fn set_shader_buffers(&self, shader: values::MesaShaderStage, start_slot: u32, count: u32, buffers: Option<&[ShaderBuffer<'_, <Self::Screen as Gallium>::Resource>]>, writable_bitmask: u32) {
        self.log.during("set_shader_buffers");
        self.log.record(format!("set_shader_buffers shader {shader:?} start_slot {start_slot:?} count {count:?} buffers {buffers:?} writable_bitmask {writable_bitmask:?}"));
    }

    fn set_shader_images(&self, shader: values::MesaShaderStage, start_slot: u32, count: u32, unbind_num_trailing_slots: u32, images: Option<&[ImageView<'_, <Self::Screen as Gallium>::Resource>]>) {
        self.log.during("set_shader_images");
        self.log.record(format!("set_shader_images shader {shader:?} start_slot {start_slot:?} count {count:?} unbind_num_trailing_slots {unbind_num_trailing_slots:?} images {images:?}"));
    }

    fn set_stencil_ref(&self, ref_: StencilRef) {
        self.log.during("set_stencil_ref");
        self.log.record(format!("set_stencil_ref ref_ {ref_:?}"));
    }

    fn set_stream_output_targets(&self, targets: &[Option<&Arc<<Self::Screen as Gallium>::StreamOutputTarget>>], offsets: &[u32], output_prim: values::MesaPrim) {
        self.log.during("set_stream_output_targets");
        self.log.record(format!("set_stream_output_targets targets {targets:?} offsets {offsets:?} output_prim {output_prim:?}"));
        for handle in targets.iter().flatten() {
            self.log.keep(handle);
        }
    }

    fn set_vertex_buffers(&self, arg2: &[VertexBuffer<'_, <Self::Screen as Gallium>::Resource>]) {
        self.log.during("set_vertex_buffers");
        self.log.record(format!("set_vertex_buffers arg2 {arg2:?}"));
    }

    fn set_viewport_states(&self, start_slot: u32, arg3: &[ViewportState]) {
        self.log.during("set_viewport_states");
        self.log.record(format!("set_viewport_states start_slot {start_slot:?} arg3 {arg3:?}"));
    }

    fn texture_barrier(&self, flags: u32) {
        self.log.during("texture_barrier");
        self.log.record(format!("texture_barrier flags {flags:?}"));
    }

    fn texture_subdata(&self, arg1: &Arc<<Self::Screen as Gallium>::Resource>, level: u32, usage: values::MapFlags, arg4: &PipeBox, data: &[u8], stride: u32, layer_stride: u64) {
        self.log.during("texture_subdata");
        self.log.record(format!("texture_subdata arg1 {arg1:?} level {level:?} usage {usage:?} arg4 {arg4:?} data {data:?} stride {stride:?} layer_stride {layer_stride:?}"));
        self.log.keep(arg1);
    }

    fn helper_transfer_map(&self, prsc: &Arc<<Self::Screen as Gallium>::Resource>, level: u32, usage: values::MapFlags, box_: &PipeBox) -> Option<Mapped<<Self::Screen as Gallium>::Mapping>> {
        self.log.during("helper_transfer_map");
        self.log.record(format!("helper_transfer_map prsc {prsc:?} level {level:?} usage {usage:?} box_ {box_:?}"));
        self.log.keep(prsc);
        Some(Mapped { mapping: self.log.made("Mapping"), bytes: vec![0; MAPPED_BYTES], stride: 0, layer_stride: 0 })
    }

    fn helper_transfer_unmap(&self, ptrans: <Self::Screen as Gallium>::Mapping, written: &[u8]) {
        self.log.during("helper_transfer_unmap");
        self.log.record(format!("helper_transfer_unmap ptrans {ptrans:?} written {written:?}"));
    }

    fn helper_transfer_flush_region(&self, ptrans: &<Self::Screen as Gallium>::Mapping, written: &[u8], box_: &PipeBox) {
        self.log.during("helper_transfer_flush_region");
        self.log.record(format!("helper_transfer_flush_region ptrans {ptrans:?} written {written:?} box_ {box_:?}"));
    }

}

/// The seeds `filling_caps` takes.
pub const CAPS_SEEDS: usize = 2;

/// Every field of a stage's `ShaderCaps` set to a value of its own, by seed (the direct crate's caller.c holds Mesa's
/// screen to the same values); Mesa's defaults past the seeds and the stages.
pub fn filled_shader_caps(seed: usize, stage: usize) -> ShaderCaps {
    match (seed, stage) {
        (0, 0) => ShaderCaps { max_instructions: 2147549185, max_alu_instructions: 2147549186, max_tex_instructions: 2147549187, max_tex_indirections: 2147549188, max_control_flow_depth: 2147549189, max_inputs: 2147549190, max_outputs: 2147549191, max_const_buffer0_size: 2147549192, max_const_buffers: 2147549193, max_temps: 2147549194, max_texture_samplers: 2147549195, max_sampler_views: 2147549196, max_shader_buffers: 2147549197, max_shader_images: 2147549198, max_hw_atomic_counters: 2147549199, max_hw_atomic_counter_buffers: 2147549200, supported_irs: 2147549201, cont_supported: true, indirect_temp_addr: true, indirect_const_addr: false, subroutines: false, integers: true, int64_atomics: true, fp16: false, fp16_derivatives: false, fp16_const_buffers: true, fp16_no_denorms: true, int16: false, glsl_16bit_consts: false, glsl_16bit_load_dst: true, tgsi_sqrt_supported: true, tgsi_any_inout_decl_range: false },
        (0, 1) => ShaderCaps { max_instructions: 2147549217, max_alu_instructions: 2147549218, max_tex_instructions: 2147549219, max_tex_indirections: 2147549220, max_control_flow_depth: 2147549221, max_inputs: 2147549222, max_outputs: 2147549223, max_const_buffer0_size: 2147549224, max_const_buffers: 2147549225, max_temps: 2147549226, max_texture_samplers: 2147549227, max_sampler_views: 2147549228, max_shader_buffers: 2147549229, max_shader_images: 2147549230, max_hw_atomic_counters: 2147549231, max_hw_atomic_counter_buffers: 2147549232, supported_irs: 2147549233, cont_supported: true, indirect_temp_addr: true, indirect_const_addr: false, subroutines: false, integers: true, int64_atomics: true, fp16: false, fp16_derivatives: false, fp16_const_buffers: true, fp16_no_denorms: true, int16: false, glsl_16bit_consts: false, glsl_16bit_load_dst: true, tgsi_sqrt_supported: true, tgsi_any_inout_decl_range: false },
        (0, 2) => ShaderCaps { max_instructions: 2147549249, max_alu_instructions: 2147549250, max_tex_instructions: 2147549251, max_tex_indirections: 2147549252, max_control_flow_depth: 2147549253, max_inputs: 2147549254, max_outputs: 2147549255, max_const_buffer0_size: 2147549256, max_const_buffers: 2147549257, max_temps: 2147549258, max_texture_samplers: 2147549259, max_sampler_views: 2147549260, max_shader_buffers: 2147549261, max_shader_images: 2147549262, max_hw_atomic_counters: 2147549263, max_hw_atomic_counter_buffers: 2147549264, supported_irs: 2147549265, cont_supported: true, indirect_temp_addr: true, indirect_const_addr: false, subroutines: false, integers: true, int64_atomics: true, fp16: false, fp16_derivatives: false, fp16_const_buffers: true, fp16_no_denorms: true, int16: false, glsl_16bit_consts: false, glsl_16bit_load_dst: true, tgsi_sqrt_supported: true, tgsi_any_inout_decl_range: false },
        (0, 3) => ShaderCaps { max_instructions: 2147549281, max_alu_instructions: 2147549282, max_tex_instructions: 2147549283, max_tex_indirections: 2147549284, max_control_flow_depth: 2147549285, max_inputs: 2147549286, max_outputs: 2147549287, max_const_buffer0_size: 2147549288, max_const_buffers: 2147549289, max_temps: 2147549290, max_texture_samplers: 2147549291, max_sampler_views: 2147549292, max_shader_buffers: 2147549293, max_shader_images: 2147549294, max_hw_atomic_counters: 2147549295, max_hw_atomic_counter_buffers: 2147549296, supported_irs: 2147549297, cont_supported: true, indirect_temp_addr: true, indirect_const_addr: false, subroutines: false, integers: true, int64_atomics: true, fp16: false, fp16_derivatives: false, fp16_const_buffers: true, fp16_no_denorms: true, int16: false, glsl_16bit_consts: false, glsl_16bit_load_dst: true, tgsi_sqrt_supported: true, tgsi_any_inout_decl_range: false },
        (0, 4) => ShaderCaps { max_instructions: 2147549313, max_alu_instructions: 2147549314, max_tex_instructions: 2147549315, max_tex_indirections: 2147549316, max_control_flow_depth: 2147549317, max_inputs: 2147549318, max_outputs: 2147549319, max_const_buffer0_size: 2147549320, max_const_buffers: 2147549321, max_temps: 2147549322, max_texture_samplers: 2147549323, max_sampler_views: 2147549324, max_shader_buffers: 2147549325, max_shader_images: 2147549326, max_hw_atomic_counters: 2147549327, max_hw_atomic_counter_buffers: 2147549328, supported_irs: 2147549329, cont_supported: true, indirect_temp_addr: true, indirect_const_addr: false, subroutines: false, integers: true, int64_atomics: true, fp16: false, fp16_derivatives: false, fp16_const_buffers: true, fp16_no_denorms: true, int16: false, glsl_16bit_consts: false, glsl_16bit_load_dst: true, tgsi_sqrt_supported: true, tgsi_any_inout_decl_range: false },
        (0, 5) => ShaderCaps { max_instructions: 2147549345, max_alu_instructions: 2147549346, max_tex_instructions: 2147549347, max_tex_indirections: 2147549348, max_control_flow_depth: 2147549349, max_inputs: 2147549350, max_outputs: 2147549351, max_const_buffer0_size: 2147549352, max_const_buffers: 2147549353, max_temps: 2147549354, max_texture_samplers: 2147549355, max_sampler_views: 2147549356, max_shader_buffers: 2147549357, max_shader_images: 2147549358, max_hw_atomic_counters: 2147549359, max_hw_atomic_counter_buffers: 2147549360, supported_irs: 2147549361, cont_supported: true, indirect_temp_addr: true, indirect_const_addr: false, subroutines: false, integers: true, int64_atomics: true, fp16: false, fp16_derivatives: false, fp16_const_buffers: true, fp16_no_denorms: true, int16: false, glsl_16bit_consts: false, glsl_16bit_load_dst: true, tgsi_sqrt_supported: true, tgsi_any_inout_decl_range: false },
        (0, 6) => ShaderCaps { max_instructions: 2147549377, max_alu_instructions: 2147549378, max_tex_instructions: 2147549379, max_tex_indirections: 2147549380, max_control_flow_depth: 2147549381, max_inputs: 2147549382, max_outputs: 2147549383, max_const_buffer0_size: 2147549384, max_const_buffers: 2147549385, max_temps: 2147549386, max_texture_samplers: 2147549387, max_sampler_views: 2147549388, max_shader_buffers: 2147549389, max_shader_images: 2147549390, max_hw_atomic_counters: 2147549391, max_hw_atomic_counter_buffers: 2147549392, supported_irs: 2147549393, cont_supported: true, indirect_temp_addr: true, indirect_const_addr: false, subroutines: false, integers: true, int64_atomics: true, fp16: false, fp16_derivatives: false, fp16_const_buffers: true, fp16_no_denorms: true, int16: false, glsl_16bit_consts: false, glsl_16bit_load_dst: true, tgsi_sqrt_supported: true, tgsi_any_inout_decl_range: false },
        (0, 7) => ShaderCaps { max_instructions: 2147549409, max_alu_instructions: 2147549410, max_tex_instructions: 2147549411, max_tex_indirections: 2147549412, max_control_flow_depth: 2147549413, max_inputs: 2147549414, max_outputs: 2147549415, max_const_buffer0_size: 2147549416, max_const_buffers: 2147549417, max_temps: 2147549418, max_texture_samplers: 2147549419, max_sampler_views: 2147549420, max_shader_buffers: 2147549421, max_shader_images: 2147549422, max_hw_atomic_counters: 2147549423, max_hw_atomic_counter_buffers: 2147549424, supported_irs: 2147549425, cont_supported: true, indirect_temp_addr: true, indirect_const_addr: false, subroutines: false, integers: true, int64_atomics: true, fp16: false, fp16_derivatives: false, fp16_const_buffers: true, fp16_no_denorms: true, int16: false, glsl_16bit_consts: false, glsl_16bit_load_dst: true, tgsi_sqrt_supported: true, tgsi_any_inout_decl_range: false },
        (1, 0) => ShaderCaps { max_instructions: 2147549187, max_alu_instructions: 2147549188, max_tex_instructions: 2147549189, max_tex_indirections: 2147549190, max_control_flow_depth: 2147549191, max_inputs: 2147549192, max_outputs: 2147549193, max_const_buffer0_size: 2147549194, max_const_buffers: 2147549195, max_temps: 2147549196, max_texture_samplers: 2147549197, max_sampler_views: 2147549198, max_shader_buffers: 2147549199, max_shader_images: 2147549200, max_hw_atomic_counters: 2147549201, max_hw_atomic_counter_buffers: 2147549202, supported_irs: 2147549203, cont_supported: false, indirect_temp_addr: false, indirect_const_addr: true, subroutines: true, integers: false, int64_atomics: false, fp16: true, fp16_derivatives: true, fp16_const_buffers: false, fp16_no_denorms: false, int16: true, glsl_16bit_consts: true, glsl_16bit_load_dst: false, tgsi_sqrt_supported: false, tgsi_any_inout_decl_range: true },
        (1, 1) => ShaderCaps { max_instructions: 2147549219, max_alu_instructions: 2147549220, max_tex_instructions: 2147549221, max_tex_indirections: 2147549222, max_control_flow_depth: 2147549223, max_inputs: 2147549224, max_outputs: 2147549225, max_const_buffer0_size: 2147549226, max_const_buffers: 2147549227, max_temps: 2147549228, max_texture_samplers: 2147549229, max_sampler_views: 2147549230, max_shader_buffers: 2147549231, max_shader_images: 2147549232, max_hw_atomic_counters: 2147549233, max_hw_atomic_counter_buffers: 2147549234, supported_irs: 2147549235, cont_supported: false, indirect_temp_addr: false, indirect_const_addr: true, subroutines: true, integers: false, int64_atomics: false, fp16: true, fp16_derivatives: true, fp16_const_buffers: false, fp16_no_denorms: false, int16: true, glsl_16bit_consts: true, glsl_16bit_load_dst: false, tgsi_sqrt_supported: false, tgsi_any_inout_decl_range: true },
        (1, 2) => ShaderCaps { max_instructions: 2147549251, max_alu_instructions: 2147549252, max_tex_instructions: 2147549253, max_tex_indirections: 2147549254, max_control_flow_depth: 2147549255, max_inputs: 2147549256, max_outputs: 2147549257, max_const_buffer0_size: 2147549258, max_const_buffers: 2147549259, max_temps: 2147549260, max_texture_samplers: 2147549261, max_sampler_views: 2147549262, max_shader_buffers: 2147549263, max_shader_images: 2147549264, max_hw_atomic_counters: 2147549265, max_hw_atomic_counter_buffers: 2147549266, supported_irs: 2147549267, cont_supported: false, indirect_temp_addr: false, indirect_const_addr: true, subroutines: true, integers: false, int64_atomics: false, fp16: true, fp16_derivatives: true, fp16_const_buffers: false, fp16_no_denorms: false, int16: true, glsl_16bit_consts: true, glsl_16bit_load_dst: false, tgsi_sqrt_supported: false, tgsi_any_inout_decl_range: true },
        (1, 3) => ShaderCaps { max_instructions: 2147549283, max_alu_instructions: 2147549284, max_tex_instructions: 2147549285, max_tex_indirections: 2147549286, max_control_flow_depth: 2147549287, max_inputs: 2147549288, max_outputs: 2147549289, max_const_buffer0_size: 2147549290, max_const_buffers: 2147549291, max_temps: 2147549292, max_texture_samplers: 2147549293, max_sampler_views: 2147549294, max_shader_buffers: 2147549295, max_shader_images: 2147549296, max_hw_atomic_counters: 2147549297, max_hw_atomic_counter_buffers: 2147549298, supported_irs: 2147549299, cont_supported: false, indirect_temp_addr: false, indirect_const_addr: true, subroutines: true, integers: false, int64_atomics: false, fp16: true, fp16_derivatives: true, fp16_const_buffers: false, fp16_no_denorms: false, int16: true, glsl_16bit_consts: true, glsl_16bit_load_dst: false, tgsi_sqrt_supported: false, tgsi_any_inout_decl_range: true },
        (1, 4) => ShaderCaps { max_instructions: 2147549315, max_alu_instructions: 2147549316, max_tex_instructions: 2147549317, max_tex_indirections: 2147549318, max_control_flow_depth: 2147549319, max_inputs: 2147549320, max_outputs: 2147549321, max_const_buffer0_size: 2147549322, max_const_buffers: 2147549323, max_temps: 2147549324, max_texture_samplers: 2147549325, max_sampler_views: 2147549326, max_shader_buffers: 2147549327, max_shader_images: 2147549328, max_hw_atomic_counters: 2147549329, max_hw_atomic_counter_buffers: 2147549330, supported_irs: 2147549331, cont_supported: false, indirect_temp_addr: false, indirect_const_addr: true, subroutines: true, integers: false, int64_atomics: false, fp16: true, fp16_derivatives: true, fp16_const_buffers: false, fp16_no_denorms: false, int16: true, glsl_16bit_consts: true, glsl_16bit_load_dst: false, tgsi_sqrt_supported: false, tgsi_any_inout_decl_range: true },
        (1, 5) => ShaderCaps { max_instructions: 2147549347, max_alu_instructions: 2147549348, max_tex_instructions: 2147549349, max_tex_indirections: 2147549350, max_control_flow_depth: 2147549351, max_inputs: 2147549352, max_outputs: 2147549353, max_const_buffer0_size: 2147549354, max_const_buffers: 2147549355, max_temps: 2147549356, max_texture_samplers: 2147549357, max_sampler_views: 2147549358, max_shader_buffers: 2147549359, max_shader_images: 2147549360, max_hw_atomic_counters: 2147549361, max_hw_atomic_counter_buffers: 2147549362, supported_irs: 2147549363, cont_supported: false, indirect_temp_addr: false, indirect_const_addr: true, subroutines: true, integers: false, int64_atomics: false, fp16: true, fp16_derivatives: true, fp16_const_buffers: false, fp16_no_denorms: false, int16: true, glsl_16bit_consts: true, glsl_16bit_load_dst: false, tgsi_sqrt_supported: false, tgsi_any_inout_decl_range: true },
        (1, 6) => ShaderCaps { max_instructions: 2147549379, max_alu_instructions: 2147549380, max_tex_instructions: 2147549381, max_tex_indirections: 2147549382, max_control_flow_depth: 2147549383, max_inputs: 2147549384, max_outputs: 2147549385, max_const_buffer0_size: 2147549386, max_const_buffers: 2147549387, max_temps: 2147549388, max_texture_samplers: 2147549389, max_sampler_views: 2147549390, max_shader_buffers: 2147549391, max_shader_images: 2147549392, max_hw_atomic_counters: 2147549393, max_hw_atomic_counter_buffers: 2147549394, supported_irs: 2147549395, cont_supported: false, indirect_temp_addr: false, indirect_const_addr: true, subroutines: true, integers: false, int64_atomics: false, fp16: true, fp16_derivatives: true, fp16_const_buffers: false, fp16_no_denorms: false, int16: true, glsl_16bit_consts: true, glsl_16bit_load_dst: false, tgsi_sqrt_supported: false, tgsi_any_inout_decl_range: true },
        (1, 7) => ShaderCaps { max_instructions: 2147549411, max_alu_instructions: 2147549412, max_tex_instructions: 2147549413, max_tex_indirections: 2147549414, max_control_flow_depth: 2147549415, max_inputs: 2147549416, max_outputs: 2147549417, max_const_buffer0_size: 2147549418, max_const_buffers: 2147549419, max_temps: 2147549420, max_texture_samplers: 2147549421, max_sampler_views: 2147549422, max_shader_buffers: 2147549423, max_shader_images: 2147549424, max_hw_atomic_counters: 2147549425, max_hw_atomic_counter_buffers: 2147549426, supported_irs: 2147549427, cont_supported: false, indirect_temp_addr: false, indirect_const_addr: true, subroutines: true, integers: false, int64_atomics: false, fp16: true, fp16_derivatives: true, fp16_const_buffers: false, fp16_no_denorms: false, int16: true, glsl_16bit_consts: true, glsl_16bit_load_dst: false, tgsi_sqrt_supported: false, tgsi_any_inout_decl_range: true },
        _ => ShaderCaps::default(),
    }
}

/// Every field of `Caps` set to a value of its own, by seed; Mesa's defaults past the seeds.
pub fn filled_caps(seed: usize) -> Caps {
    match seed {
        0 => Caps { graphics: false, npot_textures: true, anisotropic_filter: true, occlusion_query: false, query_time_elapsed: false, texture_shadow_map: true, texture_swizzle: true, texture_mirror_clamp: false, blend_equation_separate: false, primitive_restart: true, primitive_restart_fixed_index: true, indep_blend_enable: false, indep_blend_func: false, fs_coord_origin_upper_left: true, fs_coord_origin_lower_left: true, fs_coord_pixel_center_half_integer: false, fs_coord_pixel_center_integer: false, depth_clip_disable: true, depth_clip_disable_separate: true, depth_clamp_enable: false, shader_stencil_export: false, vs_instanceid: true, vertex_element_instance_divisor: true, fragment_color_clamped: false, mixed_colorbuffer_formats: false, seamless_cube_map: true, seamless_cube_map_per_texture: true, conditional_render: false, texture_barrier: false, stream_output_pause_resume: true, tgsi_can_compact_constants: true, vertex_color_unclamped: false, vertex_color_clamped: false, quads_follow_provoking_vertex_convention: true, user_vertex_buffers: true, compute: false, start_instance: false, query_timestamp: true, texture_multisample: true, cube_map_array: false, texture_buffer_objects: false, buffer_sampler_view_rgba_only: true, tgsi_texcoord: true, query_pipeline_statistics: false, mixed_framebuffer_sizes: false, vs_layer_viewport: true, texture_gather_sm5: true, buffer_map_persistent_coherent: false, fake_sw_msaa: false, texture_query_lod: true, sample_shading: true, texture_gather_offsets: false, vs_window_space_position: false, draw_indirect: true, fs_fine_derivative: true, uma: false, conditional_render_inverted: false, sampler_view_target: true, clip_halfz: true, polygon_offset_clamp: false, multisample_z_resolve: false, resource_from_user_memory: true, resource_from_user_memory_compute_only: true, device_reset_status_query: false, texture_float_linear: false, texture_half_float_linear: true, depth_bounds_test: true, native_fp32_depth: false, texture_query_samples: false, force_persample_interp: true, shareable_shaders: true, copy_between_compressed_and_plain_formats: false, clear_scissored: false, clear_masked: true, draw_parameters: true, shader_pack_half_float: false, multi_draw_indirect: false, multi_draw_indirect_params: true, multi_draw_indirect_partial_stride: true, fs_position_is_sysval: false, fs_point_is_sysval: false, fs_face_is_integer_sysval: true, invalidate_buffer: true, generate_mipmap: false, string_marker: false, surface_no_compress: true, surface_reinterpret_blocks: true, compressed_surface_reinterpret_blocks_layered: false, query_buffer_object: false, query_memory_info: true, framebuffer_no_attachment: true, robust_buffer_access_behavior: false, cull_distance: false, shader_group_vote: true, shader_array_components: true, stream_output_interleave_buffers: false, native_fence_fd: false, glsl_tess_levels_as_inputs: true, legacy_math_rules: true, fp16: false, doubles: false, int64: true, shader_clock: true, shader_realtime_clock: false, polygon_mode_fill_rectangle: false, shader_ballot: true, tes_layer_viewport: true, can_bind_const_buffer_as_vertex: false, allow_mapped_buffers_during_execution: false, post_depth_coverage: true, bindless_texture: true, nir_samplers_as_deref: false, query_so_overflow: false, memobj: true, load_constbuf: true, tile_raster_order: false, signed_vertex_buffer_offset: false, fence_signal: true, packed_uniforms: true, conservative_raster_post_snap_triangles: false, conservative_raster_post_snap_points_lines: false, conservative_raster_pre_snap_triangles: true, conservative_raster_pre_snap_points_lines: true, conservative_raster_post_depth_coverage: false, conservative_raster_inner_coverage: false, programmable_sample_locations: true, texture_mirror_clamp_to_edge: true, surface_sample_count: false, image_atomic_float_add: false, query_pipeline_statistics_single: true, dest_surface_srgb_control: true, compute_grid_info_last_block: false, compute_shader_derivatives: false, image_load_formatted: true, image_store_formatted: true, throttle: false, cl_gl_sharing: false, prefer_compute_for_multimedia: true, fragment_shader_interlock: true, fbfetch_coherent: false, atomic_float_minmax: false, fragment_shader_texture_lod: true, fragment_shader_derivatives: true, fragment_shader_depth: false, texture_shadow_lod: false, shader_samples_identical: true, image_atomic_inc_wrap: true, prefer_imm_arrays_as_constbuf: false, gl_spirv: false, gl_spirv_variable_pointers: true, demote_to_helper_invocation: true, tgsi_tg4_component_in_swizzle: false, flatshade: false, alpha_test: true, two_sided_color: true, opencl_integer_functions: false, integer_multiply_32x16: false, frontend_noop: true, nir_images_as_deref: true, packed_stream_output: false, viewport_transform_lowered: false, psiz_clamped: true, viewport_swizzle: true, system_svm: false, viewport_mask: false, alpha_to_coverage_dither_control: true, map_unsynchronized_thread_safe: true, nir_atomics_as_deref: false, no_clip_on_copy_tex: false, shader_atomic_int64: true, device_protected_surface: true, prefer_real_buffer_in_constbuf0: false, gl_clamp: false, texrect: true, sampler_reduction_minmax: true, sampler_reduction_minmax_arb: false, allow_dynamic_vao_fastpath: false, emulate_nonfixed_primitive_restart: true, prefer_back_buffer_reuse: true, draw_vertex_state: false, prefer_pot_aligned_varyings: false, sparse_texture_full_array_cube_mipmaps: true, query_sparse_texture_residency: true, clamp_sparse_texture_lod: false, allow_draw_out_of_order: false, hardware_gl_select: true, dithering: true, fbfetch_zs: false, timeline_semaphore_import: false, device_protected_context: true, allow_glthread_buffer_subdata_opt: true, null_textures: false, astc_void_extents_need_denorm_flush: false, validate_all_dirty_states: true, has_const_bw: true, performance_monitor: false, texture_sampler_independent: false, astc_decode_mode: true, shader_subgroup_quad_all_stages: true, call_finalize_nir_in_linker: false, mesh_shader: false, representative_fragment_test: true, prefer_persp: true, blit_3d: false, glsl_bindless_handles_are_32bit: false, polygon_stipple: true, disable_custom_border_color_caching: true, needs_split_planar_samplers: false, accelerated: -66001, min_texel_offset: -66002, max_texel_offset: -66003, min_texture_gather_offset: -66004, max_texture_gather_offset: -66005, max_dual_source_render_targets: 2147549654, max_render_targets: 2147549655, max_texture_2d_size: 2147549656, max_texture_3d_levels: 2147549657, max_texture_cube_levels: 2147549658, max_stream_output_buffers: 2147549659, max_texture_array_layers: 2147549660, max_stream_output_separate_components: 2147549661, max_stream_output_interleaved_components: 2147549662, glsl_feature_level: 2147549663, glsl_feature_level_compatibility: 2147549664, essl_feature_level: 2147549665, constant_buffer_offset_alignment: 2147549666, timer_resolution: 2147549667, min_map_buffer_alignment: 2147549668, texture_buffer_offset_alignment: 2147549669, linear_image_pitch_alignment: 2147549670, linear_image_base_address_alignment: 2147549671, texture_transfer_modes: 2147549672, texture_border_color_quirk: 2147549673, max_texel_buffer_elements: 2147549674, max_viewports: 2147549675, max_geometry_output_vertices: 2147549676, max_geometry_total_output_components: 2147549677, max_texture_gather_components: 2147549678, max_vertex_streams: 2147549679, vendor_id: 2147549680, device_id: 2147549681, video_memory: 2147549682, max_vertex_attrib_stride: 2147549683, max_shader_patch_varyings: 2147549684, shader_buffer_offset_alignment: 2147549685, pci_group: 2147549686, pci_bus: 2147549687, pci_device: 2147549688, pci_function: 2147549689, max_window_rectangles: 2147549690, viewport_subpixel_bits: 2147549691, rasterizer_subpixel_bits: 2147549692, mixed_color_depth_bits: 2147549693, fbfetch: 2147549694, blend_equation_advanced: 2147549695, sparse_buffer_page_size: 2147549696, max_combined_shader_output_resources: 2147549697, framebuffer_msaa_constraints: 2147549698, context_priority_mask: 2147549699, constbuf0_flags: 2147549700, max_conservative_raster_subpixel_precision_bias: 2147549701, max_gs_invocations: 2147549702, max_shader_buffer_size: 2147549703, max_combined_shader_buffers: 2147549704, max_combined_image_uniforms: 2147549705, max_combined_hw_atomic_counters: 2147549706, max_combined_hw_atomic_counter_buffers: 2147549707, max_texture_upload_memory_budget: 2147549708, max_vertex_element_src_offset: 2147549709, max_varyings: 2147549710, ignored_output_varyings: [9223372041149743631, 9223372041149743632, 9223372041149743633, 9223372041149743634, 9223372041149743635, 9223372041149743636, 9223372041149743637, 9223372041149743638], dmabuf: 2147549719, clip_planes: 2147549720, max_vertex_buffers: 2147549721, gl_begin_end_buffer_size: 2147549722, glsl_zero_init: 2147549723, max_texture_mb: 2147549724, supported_prim_modes: 2147549725, supported_prim_modes_with_restart: 2147549726, max_sparse_texture_size: 2147549727, max_sparse_3d_texture_size: 2147549728, max_sparse_array_texture_layers: 2147549729, max_constant_buffer_size: 2147549730, query_timestamp_bits: 2147549731, shader_subgroup_size: 2147549732, shader_subgroup_supported_stages: 2147549733, shader_subgroup_supported_features: 2147549734, shader_pixel_local_storage_size: 2147549735, shader_pixel_local_storage_fast_size: 2147549736, multiview: 2147549737, max_label_length: 2147549738, max_timeline_semaphore_difference: 9223372041149743659, map_client_pointer: 2147549740, min_vma: 9223372041149743661, max_vma: 9223372041149743662, hw_clear_buffer_sizes: 33583, device_type: values::DeviceType(2147549744), vertex_input_alignment: values::VertexInputAlignment(2147549745), endianness: values::Endian(2147549746), point_size_fixed: values::PointSizeLowerMode(2147549747), min_line_width: 1564.25, min_line_width_aa: 1565.25, max_line_width: 1566.25, max_line_width_aa: 1567.25, line_width_granularity: 1568.25, min_point_size: 1569.25, min_point_size_aa: 1570.25, max_point_size: 1571.25, max_point_size_aa: 1572.25, point_size_granularity: 1573.25, max_texture_anisotropy: 1574.25, max_texture_lod_bias: 1575.25, min_conservative_raster_dilate: 1576.25, max_conservative_raster_dilate: 1577.25, conservative_raster_dilate_granularity: 1578.25, mesh: MeshCaps { max_task_work_group_total_count: 2147549763, max_mesh_work_group_total_count: 2147549764, max_mesh_work_group_invocations: 2147549765, max_task_work_group_invocations: 2147549766, max_task_payload_size: 2147549767, max_task_shared_memory_size: 2147549768, max_mesh_shared_memory_size: 2147549769, max_task_payload_and_shared_memory_size: 2147549770, max_mesh_payload_and_shared_memory_size: 2147549771, max_mesh_output_memory_size: 2147549772, max_mesh_payload_and_output_memory_size: 2147549773, max_mesh_output_vertices: 2147549774, max_mesh_output_primitives: 2147549775, max_mesh_output_components: 2147549776, max_mesh_output_layers: 2147549777, max_mesh_multiview_view_count: 2147549778, mesh_output_per_vertex_granularity: 2147549779, mesh_output_per_primitive_granularity: 2147549780, max_preferred_task_work_group_invocations: 2147549781, max_preferred_mesh_work_group_invocations: 2147549782, mesh_prefers_local_invocation_vertex_output: true, mesh_prefers_local_invocation_primitive_output: false, mesh_prefers_compact_vertex_output: false, mesh_prefers_compact_primitive_output: true, max_task_work_group_count: [2147549787, 2147549788, 2147549789], max_mesh_work_group_count: [2147549790, 2147549791, 2147549792], max_task_work_group_size: [2147549793, 2147549794, 2147549795], max_mesh_work_group_size: [2147549796, 2147549797, 2147549798], pipeline_statistic_queries: true } },
        1 => Caps { graphics: true, npot_textures: false, anisotropic_filter: false, occlusion_query: true, query_time_elapsed: true, texture_shadow_map: false, texture_swizzle: false, texture_mirror_clamp: true, blend_equation_separate: true, primitive_restart: false, primitive_restart_fixed_index: false, indep_blend_enable: true, indep_blend_func: true, fs_coord_origin_upper_left: false, fs_coord_origin_lower_left: false, fs_coord_pixel_center_half_integer: true, fs_coord_pixel_center_integer: true, depth_clip_disable: false, depth_clip_disable_separate: false, depth_clamp_enable: true, shader_stencil_export: true, vs_instanceid: false, vertex_element_instance_divisor: false, fragment_color_clamped: true, mixed_colorbuffer_formats: true, seamless_cube_map: false, seamless_cube_map_per_texture: false, conditional_render: true, texture_barrier: true, stream_output_pause_resume: false, tgsi_can_compact_constants: false, vertex_color_unclamped: true, vertex_color_clamped: true, quads_follow_provoking_vertex_convention: false, user_vertex_buffers: false, compute: true, start_instance: true, query_timestamp: false, texture_multisample: false, cube_map_array: true, texture_buffer_objects: true, buffer_sampler_view_rgba_only: false, tgsi_texcoord: false, query_pipeline_statistics: true, mixed_framebuffer_sizes: true, vs_layer_viewport: false, texture_gather_sm5: false, buffer_map_persistent_coherent: true, fake_sw_msaa: true, texture_query_lod: false, sample_shading: false, texture_gather_offsets: true, vs_window_space_position: true, draw_indirect: false, fs_fine_derivative: false, uma: true, conditional_render_inverted: true, sampler_view_target: false, clip_halfz: false, polygon_offset_clamp: true, multisample_z_resolve: true, resource_from_user_memory: false, resource_from_user_memory_compute_only: false, device_reset_status_query: true, texture_float_linear: true, texture_half_float_linear: false, depth_bounds_test: false, native_fp32_depth: true, texture_query_samples: true, force_persample_interp: false, shareable_shaders: false, copy_between_compressed_and_plain_formats: true, clear_scissored: true, clear_masked: false, draw_parameters: false, shader_pack_half_float: true, multi_draw_indirect: true, multi_draw_indirect_params: false, multi_draw_indirect_partial_stride: false, fs_position_is_sysval: true, fs_point_is_sysval: true, fs_face_is_integer_sysval: false, invalidate_buffer: false, generate_mipmap: true, string_marker: true, surface_no_compress: false, surface_reinterpret_blocks: false, compressed_surface_reinterpret_blocks_layered: true, query_buffer_object: true, query_memory_info: false, framebuffer_no_attachment: false, robust_buffer_access_behavior: true, cull_distance: true, shader_group_vote: false, shader_array_components: false, stream_output_interleave_buffers: true, native_fence_fd: true, glsl_tess_levels_as_inputs: false, legacy_math_rules: false, fp16: true, doubles: true, int64: false, shader_clock: false, shader_realtime_clock: true, polygon_mode_fill_rectangle: true, shader_ballot: false, tes_layer_viewport: false, can_bind_const_buffer_as_vertex: true, allow_mapped_buffers_during_execution: true, post_depth_coverage: false, bindless_texture: false, nir_samplers_as_deref: true, query_so_overflow: true, memobj: false, load_constbuf: false, tile_raster_order: true, signed_vertex_buffer_offset: true, fence_signal: false, packed_uniforms: false, conservative_raster_post_snap_triangles: true, conservative_raster_post_snap_points_lines: true, conservative_raster_pre_snap_triangles: false, conservative_raster_pre_snap_points_lines: false, conservative_raster_post_depth_coverage: true, conservative_raster_inner_coverage: true, programmable_sample_locations: false, texture_mirror_clamp_to_edge: false, surface_sample_count: true, image_atomic_float_add: true, query_pipeline_statistics_single: false, dest_surface_srgb_control: false, compute_grid_info_last_block: true, compute_shader_derivatives: true, image_load_formatted: false, image_store_formatted: false, throttle: true, cl_gl_sharing: true, prefer_compute_for_multimedia: false, fragment_shader_interlock: false, fbfetch_coherent: true, atomic_float_minmax: true, fragment_shader_texture_lod: false, fragment_shader_derivatives: false, fragment_shader_depth: true, texture_shadow_lod: true, shader_samples_identical: false, image_atomic_inc_wrap: false, prefer_imm_arrays_as_constbuf: true, gl_spirv: true, gl_spirv_variable_pointers: false, demote_to_helper_invocation: false, tgsi_tg4_component_in_swizzle: true, flatshade: true, alpha_test: false, two_sided_color: false, opencl_integer_functions: true, integer_multiply_32x16: true, frontend_noop: false, nir_images_as_deref: false, packed_stream_output: true, viewport_transform_lowered: true, psiz_clamped: false, viewport_swizzle: false, system_svm: true, viewport_mask: true, alpha_to_coverage_dither_control: false, map_unsynchronized_thread_safe: false, nir_atomics_as_deref: true, no_clip_on_copy_tex: true, shader_atomic_int64: false, device_protected_surface: false, prefer_real_buffer_in_constbuf0: true, gl_clamp: true, texrect: false, sampler_reduction_minmax: false, sampler_reduction_minmax_arb: true, allow_dynamic_vao_fastpath: true, emulate_nonfixed_primitive_restart: false, prefer_back_buffer_reuse: false, draw_vertex_state: true, prefer_pot_aligned_varyings: true, sparse_texture_full_array_cube_mipmaps: false, query_sparse_texture_residency: false, clamp_sparse_texture_lod: true, allow_draw_out_of_order: true, hardware_gl_select: false, dithering: false, fbfetch_zs: true, timeline_semaphore_import: true, device_protected_context: false, allow_glthread_buffer_subdata_opt: false, null_textures: true, astc_void_extents_need_denorm_flush: true, validate_all_dirty_states: false, has_const_bw: false, performance_monitor: true, texture_sampler_independent: true, astc_decode_mode: false, shader_subgroup_quad_all_stages: false, call_finalize_nir_in_linker: true, mesh_shader: true, representative_fragment_test: false, prefer_persp: false, blit_3d: true, glsl_bindless_handles_are_32bit: true, polygon_stipple: false, disable_custom_border_color_caching: false, needs_split_planar_samplers: true, accelerated: -66003, min_texel_offset: -66004, max_texel_offset: -66005, min_texture_gather_offset: -66006, max_texture_gather_offset: -66007, max_dual_source_render_targets: 2147549656, max_render_targets: 2147549657, max_texture_2d_size: 2147549658, max_texture_3d_levels: 2147549659, max_texture_cube_levels: 2147549660, max_stream_output_buffers: 2147549661, max_texture_array_layers: 2147549662, max_stream_output_separate_components: 2147549663, max_stream_output_interleaved_components: 2147549664, glsl_feature_level: 2147549665, glsl_feature_level_compatibility: 2147549666, essl_feature_level: 2147549667, constant_buffer_offset_alignment: 2147549668, timer_resolution: 2147549669, min_map_buffer_alignment: 2147549670, texture_buffer_offset_alignment: 2147549671, linear_image_pitch_alignment: 2147549672, linear_image_base_address_alignment: 2147549673, texture_transfer_modes: 2147549674, texture_border_color_quirk: 2147549675, max_texel_buffer_elements: 2147549676, max_viewports: 2147549677, max_geometry_output_vertices: 2147549678, max_geometry_total_output_components: 2147549679, max_texture_gather_components: 2147549680, max_vertex_streams: 2147549681, vendor_id: 2147549682, device_id: 2147549683, video_memory: 2147549684, max_vertex_attrib_stride: 2147549685, max_shader_patch_varyings: 2147549686, shader_buffer_offset_alignment: 2147549687, pci_group: 2147549688, pci_bus: 2147549689, pci_device: 2147549690, pci_function: 2147549691, max_window_rectangles: 2147549692, viewport_subpixel_bits: 2147549693, rasterizer_subpixel_bits: 2147549694, mixed_color_depth_bits: 2147549695, fbfetch: 2147549696, blend_equation_advanced: 2147549697, sparse_buffer_page_size: 2147549698, max_combined_shader_output_resources: 2147549699, framebuffer_msaa_constraints: 2147549700, context_priority_mask: 2147549701, constbuf0_flags: 2147549702, max_conservative_raster_subpixel_precision_bias: 2147549703, max_gs_invocations: 2147549704, max_shader_buffer_size: 2147549705, max_combined_shader_buffers: 2147549706, max_combined_image_uniforms: 2147549707, max_combined_hw_atomic_counters: 2147549708, max_combined_hw_atomic_counter_buffers: 2147549709, max_texture_upload_memory_budget: 2147549710, max_vertex_element_src_offset: 2147549711, max_varyings: 2147549712, ignored_output_varyings: [9223372041149743633, 9223372041149743634, 9223372041149743635, 9223372041149743636, 9223372041149743637, 9223372041149743638, 9223372041149743639, 9223372041149743640], dmabuf: 2147549721, clip_planes: 2147549722, max_vertex_buffers: 2147549723, gl_begin_end_buffer_size: 2147549724, glsl_zero_init: 2147549725, max_texture_mb: 2147549726, supported_prim_modes: 2147549727, supported_prim_modes_with_restart: 2147549728, max_sparse_texture_size: 2147549729, max_sparse_3d_texture_size: 2147549730, max_sparse_array_texture_layers: 2147549731, max_constant_buffer_size: 2147549732, query_timestamp_bits: 2147549733, shader_subgroup_size: 2147549734, shader_subgroup_supported_stages: 2147549735, shader_subgroup_supported_features: 2147549736, shader_pixel_local_storage_size: 2147549737, shader_pixel_local_storage_fast_size: 2147549738, multiview: 2147549739, max_label_length: 2147549740, max_timeline_semaphore_difference: 9223372041149743661, map_client_pointer: 2147549742, min_vma: 9223372041149743663, max_vma: 9223372041149743664, hw_clear_buffer_sizes: 33585, device_type: values::DeviceType(2147549746), vertex_input_alignment: values::VertexInputAlignment(2147549747), endianness: values::Endian(2147549748), point_size_fixed: values::PointSizeLowerMode(2147549749), min_line_width: 1566.25, min_line_width_aa: 1567.25, max_line_width: 1568.25, max_line_width_aa: 1569.25, line_width_granularity: 1570.25, min_point_size: 1571.25, min_point_size_aa: 1572.25, max_point_size: 1573.25, max_point_size_aa: 1574.25, point_size_granularity: 1575.25, max_texture_anisotropy: 1576.25, max_texture_lod_bias: 1577.25, min_conservative_raster_dilate: 1578.25, max_conservative_raster_dilate: 1579.25, conservative_raster_dilate_granularity: 1580.25, mesh: MeshCaps { max_task_work_group_total_count: 2147549765, max_mesh_work_group_total_count: 2147549766, max_mesh_work_group_invocations: 2147549767, max_task_work_group_invocations: 2147549768, max_task_payload_size: 2147549769, max_task_shared_memory_size: 2147549770, max_mesh_shared_memory_size: 2147549771, max_task_payload_and_shared_memory_size: 2147549772, max_mesh_payload_and_shared_memory_size: 2147549773, max_mesh_output_memory_size: 2147549774, max_mesh_payload_and_output_memory_size: 2147549775, max_mesh_output_vertices: 2147549776, max_mesh_output_primitives: 2147549777, max_mesh_output_components: 2147549778, max_mesh_output_layers: 2147549779, max_mesh_multiview_view_count: 2147549780, mesh_output_per_vertex_granularity: 2147549781, mesh_output_per_primitive_granularity: 2147549782, max_preferred_task_work_group_invocations: 2147549783, max_preferred_mesh_work_group_invocations: 2147549784, mesh_prefers_local_invocation_vertex_output: false, mesh_prefers_local_invocation_primitive_output: true, mesh_prefers_compact_vertex_output: true, mesh_prefers_compact_primitive_output: false, max_task_work_group_count: [2147549789, 2147549790, 2147549791], max_mesh_work_group_count: [2147549792, 2147549793, 2147549794], max_task_work_group_size: [2147549795, 2147549796, 2147549797], max_mesh_work_group_size: [2147549798, 2147549799, 2147549800], pipeline_statistic_queries: false } },
        _ => Caps::default(),
    }
}

/// Every field of `ComputeCaps` set to a value of its own, by seed; Mesa's defaults past the seeds.
pub fn filled_compute_caps(seed: usize) -> ComputeCaps {
    match seed {
        0 => ComputeCaps { address_bits: 2147549800, grid_dimension: 2147549801, max_grid_size: [2147549802, 2147549803, 2147549804], max_block_size: [2147549805, 2147549806, 2147549807], max_threads_per_block: 2147549808, max_local_size: 2147549809, max_clock_frequency: 2147549810, max_compute_units: 2147549811, max_subgroups: 2147549812, subgroup_sizes: 2147549813, max_variable_threads_per_block: 2147549814, max_mem_alloc_size: 9223372041149743735, max_global_size: 9223372041149743736 },
        1 => ComputeCaps { address_bits: 2147549802, grid_dimension: 2147549803, max_grid_size: [2147549804, 2147549805, 2147549806], max_block_size: [2147549807, 2147549808, 2147549809], max_threads_per_block: 2147549810, max_local_size: 2147549811, max_clock_frequency: 2147549812, max_compute_units: 2147549813, max_subgroups: 2147549814, subgroup_sizes: 2147549815, max_variable_threads_per_block: 2147549816, max_mem_alloc_size: 9223372041149743737, max_global_size: 9223372041149743738 },
        _ => ComputeCaps::default(),
    }
}
