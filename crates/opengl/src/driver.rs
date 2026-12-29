//! The driver on the Gallium trait (`wcontainers-gallium`): the screen, [`Driver`], and its
//! contexts, [`DriverContext`], in safe Rust over a `Gpu` back end.

use std::cell::RefCell;
use std::ffi::CString;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use wcontainers_gallium::{
    BlendColor, BlendState, BlitInfo, Caps as GalliumCaps, ClipState, ComputeCaps, ComputeState,
    ConstantBuffer, DepthStencilAlphaState, DrawIndirectInfo, DrawInfo, DrawStartCountBias,
    FramebufferState, Gallium, GalliumContext, GridInfo, ImageView, Mapped, PipeBox, PolyStipple,
    RasterizerState, ResourceTemplate, SamplerState, SamplerViewTemplate, ScissorState,
    ShaderBuffer, ShaderCaps, ShaderState, StencilRef, Surface, VertexBuffer, VertexElement,
    ViewportState, values,
};
use wcontainers_gpu::{
    ClearValue, Gpu, Object, caps::Caps, caps::Features, draw::ScissorRect, error::DeviceStatus,
    passes::PassTracker,
};
use wcontainers_mesa_compiler::MesaCompiler;
use wcontainers_mesa_compiler_direct::Bridge;

use crate::blit::{Blits, Blitter};
use crate::bound::Bound;
use crate::device::HostWindows;
use crate::draw::{Context, Programs, State};
use crate::framebuffer::{self, Framebuffer};
use crate::guest::{self, guest_call, refuse, screen_call};
use crate::pipe::*;
use crate::queries::{self, ActiveQuery, EndOnlyQuery, Queries, Query};
use crate::resources::{self, Mapping, Resource};
use crate::screen::{DRIVER_NAME, whole};
use crate::shaders::{self, Live, Shader};
use crate::stage::{Samplers, Shaders, Stage, Stages, Views};
use crate::states::{self, Blend, DepthStencil, Elements, Raster, Retired, Sampler, retire};
use crate::streams::{self, StreamTarget, Streams};
use crate::views::{self, SamplerView};
use crate::windows::{self, Windows};
use wcontainers_nir::mesa::{ReceivedShader, Staged};

/// The timeout Gallium gives for a wait without limit (`OS_TIMEOUT_INFINITE`), in nanoseconds.
const WAIT_WITHOUT_LIMIT: u64 = u64::MAX;

/// The work a context's flush submitted, as Gallium's fence: done once the back end's fence is.
pub struct Flushed<B: Gpu> {
    fence: B::Fence,
}

/// The passes a context records: its own, but closed by another context's call that records on the
/// device, which has one pass open at a time.
type Passes<B> = Arc<Mutex<PassTracker<B>>>;

/// What the screen and every context made on it share: the back end and what is given back to it.
pub struct Shared<B: HostWindows> {
    backend: Mutex<B>,
    /// Objects whose holders went, given back to the back end when it is next used.
    retired: Retired<B>,
    caps: Caps,
    /// The live programs of each content, which contexts keep what was made of while any is.
    live: Mutex<Live>,
    /// The host windows frames were shown in.
    windows: Mutex<Windows<B>>,
    /// The passes of the context that recorded last, the only ones of which one may be open.
    recording: Mutex<Option<Passes<B>>>,
    /// The device's name, as OpenGL's renderer string ends.
    name: CString,
}

impl<B: HostWindows> Shared<B> {
    /// The back end, for one call of the driver's. Once its device is lost the call is refused
    /// here, so that no call of any context records work for a lost device.
    pub fn backend(&self) -> MutexGuard<'_, B> {
        let mut backend = whole(&self.backend);
        if let DeviceStatus::Lost(reason) = backend.status() {
            drop(backend);
            guest::lost(reason);
        }
        let retired = std::mem::take(&mut *whole(&self.retired));
        for object in retired {
            backend.destroy(object);
        }
        crate::screen::warn_slow_paths(&mut *backend);
        backend
    }
}

/// The screen: Gallium's view of the device over the back end `B`.
pub struct Driver<B: HostWindows> {
    shared: Arc<Shared<B>>,
}

impl<B: HostWindows> Driver<B> {
    /// The screen over `backend`, whose device is named `name`.
    pub fn new(backend: B, name: CString) -> Self {
        let caps = backend.caps().clone();
        Driver {
            shared: Arc::new(Shared {
                backend: Mutex::new(backend),
                retired: Arc::new(Mutex::new(Vec::new())),
                caps,
                live: Mutex::new(Live::default()),
                windows: Mutex::new(Windows::default()),
                recording: Mutex::new(None),
                name,
            }),
        }
    }
}

/// The screen on the GPU the back end finds, or none (Mesa then tries its next driver).
pub fn driver() -> Option<Driver<wcontainers_gpu_webgpu::WebGpu>> {
    screen_call(None, || {
        crate::device::webgpu().map(|(backend, name)| Driver::new(backend, name))
    })
}

/// The keys of contexts, each made once in the process's life.
static NEXT_CONTEXT: AtomicUsize = AtomicUsize::new(0);

/// The state st/mesa sets between draws that the trait's calls moved so far keep.
struct Set<B: Gpu> {
    blend: Option<Arc<Blend<B>>>,
    depth_stencil: Option<Arc<DepthStencil<B>>>,
    raster: Option<Arc<Raster<B>>>,
    elements: Option<Arc<Elements<B>>>,
    samplers: Samplers<B>,
    views: Views<B>,
    shaders: Shaders,
    blend_color: [u32; states::COLOR_CHANNELS],
    stencil_ref: [u8; 2],
    sample_mask: u32,
    viewport: Option<ViewportState>,
    scissor: Option<ScissorState>,
    /// The control points of a patch (`set_patch_vertices`).
    patch_vertices: u8,
    framebuffer: Framebuffer<B>,
    /// The queries running, the render condition and the occlusion sets.
    queries: Queries<B>,
    /// The stream output targets bound and their block of filled sizes.
    streams: Streams<B>,
    /// Each stage's uniform and storage buffers and images, and the vertex buffers.
    bound: Bound<B>,
    /// What was made of the programs drawn and dispatched.
    programs: Programs<B>,
    /// What blits are drawn with.
    blits: Blits<B>,
}

impl<B: Gpu> Set<B> {
    /// What a draw or dispatch reads of it, and what it changes, with the context's passes.
    fn context<'s>(
        &'s mut self,
        tracker: &'s mut PassTracker<B>,
        retired: &'s Retired<B>,
    ) -> Context<'s, B> {
        Context {
            stages: Stages {
                bound: &self.bound,
                samplers: &self.samplers,
                views: &self.views,
                shaders: &self.shaders,
                square: None,
            },
            bound: State {
                blend: self.blend.as_deref(),
                depth_stencil: self.depth_stencil.as_deref(),
                raster: self.raster.as_deref(),
                elements: self.elements.as_deref(),
                vertex_buffers: &self.bound.vertex,
                blend_color: self.blend_color,
                stencil_ref: self.stencil_ref,
                sample_mask: self.sample_mask,
                viewport: self.viewport.as_ref(),
                scissor: self.scissor.as_ref(),
                patch_vertices: self.patch_vertices,
            },
            tracker,
            framebuffer: &self.framebuffer,
            programs: &mut self.programs,
            queries: &mut self.queries,
            streams: &mut self.streams,
            retired,
        }
    }
}

impl<B: Gpu> Default for Set<B> {
    fn default() -> Self {
        Set {
            blend: None,
            depth_stencil: None,
            raster: None,
            elements: None,
            samplers: std::array::from_fn(|_| vec![None; PIPE_MAX_SAMPLERS as usize]),
            views: std::array::from_fn(|_| vec![None; PIPE_MAX_SHADER_SAMPLER_VIEWS as usize]),
            shaders: Default::default(),
            blend_color: Default::default(),
            stencil_ref: Default::default(),
            sample_mask: u32::MAX,
            viewport: None,
            scissor: None,
            patch_vertices: Default::default(),
            framebuffer: Framebuffer::default(),
            queries: Queries::default(),
            streams: Streams::default(),
            bound: Bound::default(),
            programs: Programs::default(),
            blits: Blits::default(),
        }
    }
}

/// One context: the state st/mesa sets and the work it records, on the screen it was made on.
pub struct DriverContext<B: HostWindows> {
    shared: Arc<Shared<B>>,
    /// Its key among the guest calls' contexts ([`guest::guest_call`]).
    key: usize,
    set: RefCell<Set<B>>,
    /// The passes recorded, closed where later work must see what they wrote.
    passes: Passes<B>,
}

/// Closes the open pass, as every read back, copy and texture write needs (a target's clears wait
/// in the pass tracker for its next pass, which must come first).
fn close<B: Gpu>(tracker: &mut PassTracker<B>, backend: &mut B) {
    if let Err(error) = tracker.close(backend) {
        refuse(format_args!("closing a pass: {error:?}"));
    }
}

impl<B: HostWindows> DriverContext<B> {
    /// Runs one call of this context as a guest call ([`guest::guest_call`]).
    fn call<T>(&self, dropped: T, call: impl FnOnce() -> T) -> T {
        guest_call(self.key, dropped, call)
    }

    /// The back end and this context's passes, for a call that records work. A pass another
    /// context left open is closed first; that context's next draw goes on in one that loads
    /// everything it drew.
    fn recording(&self) -> (MutexGuard<'_, B>, MutexGuard<'_, PassTracker<B>>) {
        let mut backend = self.shared.backend();
        let last = whole(&self.shared.recording).replace(Arc::clone(&self.passes));
        if let Some(last) = last.filter(|last| !Arc::ptr_eq(last, &self.passes)) {
            close(&mut whole(&last), &mut *backend);
        }
        (backend, whole(&self.passes))
    }

    /// The back end with no pass open.
    fn closed(&self) -> MutexGuard<'_, B> {
        let (mut backend, mut tracker) = self.recording();
        close(&mut tracker, &mut *backend);
        backend
    }

    /// Writes the part `area` of what `mapping` mapped from `written`: a buffer's within the passes
    /// open, a texture's outside any.
    fn write_mapped(&self, mapping: &Mapping<B>, written: &[u8], area: &PipeBox) {
        let mut backend = if mapping.resource().texture().is_some() {
            self.closed()
        } else {
            self.shared.backend()
        };
        resources::write_mapped(&mut *backend, &self.shared.retired, mapping, written, area);
    }

    /// Maps a box of one level of `resource`, reading it back first where the map reads.
    fn map(
        &self,
        resource: &Arc<Resource<B>>,
        level: u32,
        usage: u32,
        area: &PipeBox,
    ) -> Option<Mapped<Mapping<B>>> {
        let mut backend = if usage & PIPE_MAP_READ != 0 {
            self.closed()
        } else {
            self.shared.backend()
        };
        resources::map(&mut *backend, resource, level, usage, area)
    }

    /// The program st/mesa handed over, noted live on the screen.
    fn program(&self, program: ReceivedShader<Bridge>) -> Rc<Shader> {
        let shader = shaders::create(program);
        whole(&self.shared.live).made(&shader);
        shader
    }

    /// Notes a program deleted: what was made of it is kept a while for one of equal content.
    fn delete_program(&self, shader: &Shader) {
        self.call((), || {
            let mut live = whole(&self.shared.live);
            let gone = live.deleted(shader);
            let mut backend = self.shared.backend();
            let mut set = self.set.borrow_mut();
            set.programs.deleted(&mut *backend, &live, gone);
        });
    }

    /// Clears a rectangle of one surface, outside any pass.
    fn clear_surface(
        &self,
        surface: &Surface<'_, Resource<B>>,
        value: ClearValue,
        rect: ScissorRect,
    ) {
        let Some(surface) = framebuffer::Attached::of(surface) else {
            return;
        };
        let mut backend = self.closed();
        let viewed = framebuffer::surface_view(&mut *backend, &surface, surface.first_layer);
        let (view, format) = viewed.unwrap_or_else(|why| refuse(why));
        let cleared = backend.clear_rects(&view, format, value, &[rect]);
        backend.destroy(Object::TextureView(view));
        if let Err(error) = cleared {
            refuse(format_args!("a clear: {error:?}"));
        }
    }

    /// Whether the render condition lets a draw or clear through.
    fn condition_holds(
        &self,
        set: &mut Set<B>,
        tracker: &mut PassTracker<B>,
        backend: &mut B,
    ) -> bool {
        queries::condition_holds(&mut set.queries, tracker, backend)
            .unwrap_or_else(|reason| refuse(format_args!("a render condition: {reason}")))
    }

    /// [`Self::condition_holds`], for a call that holds neither the back end nor the state.
    fn condition_holds_now(&self) -> bool {
        let (mut backend, mut tracker) = self.recording();
        self.condition_holds(&mut self.set.borrow_mut(), &mut tracker, &mut backend)
    }

    /// Writes what `mapping` mapped for writing from `written`, unless the caller flushed its parts
    /// itself.
    fn unmap(&self, mapping: &Mapping<B>, written: &[u8]) {
        if mapping.unmap_writes() {
            self.write_mapped(mapping, written, &mapping.whole());
        }
    }
}

/// The f32 bits of a depth clear value.
fn depth_bits(depth: f64) -> u32 {
    (depth as f32).to_bits()
}

/// The stencil bits of a clear value.
fn stencil_bits(stencil: u32) -> u8 {
    (stencil & u32::from(u8::MAX)) as u8
}

/// The driver's stage of a Gallium stage, for the stages it takes.
pub fn stage(stage: values::MesaShaderStage) -> Option<Stage> {
    use values::MesaShaderStage as S;
    match stage {
        S::MESA_SHADER_VERTEX => Some(Stage::Vertex),
        S::MESA_SHADER_FRAGMENT => Some(Stage::Fragment),
        S::MESA_SHADER_COMPUTE => Some(Stage::Compute),
        S::MESA_SHADER_GEOMETRY => Some(Stage::Geometry),
        S::MESA_SHADER_TESS_CTRL => Some(Stage::TessControl),
        S::MESA_SHADER_TESS_EVAL => Some(Stage::TessEvaluation),
        _ => None,
    }
}

impl<B: HostWindows> Gallium for Driver<B> {
    type Compiler = Bridge;
    type Context = DriverContext<B>;
    type Resource = Resource<B>;
    type Fence = Flushed<B>;
    type Blend = Arc<Blend<B>>;
    type DepthStencilAlpha = Arc<DepthStencil<B>>;
    type Rasterizer = Arc<Raster<B>>;
    type Sampler = Arc<Sampler<B>>;
    type VertexElements = Arc<Elements<B>>;
    type VertexShader = Rc<Shader>;
    type FragmentShader = Rc<Shader>;
    type GeometryShader = Rc<Shader>;
    type TessControlShader = Rc<Shader>;
    type TessEvaluationShader = Rc<Shader>;
    type ComputeShader = Rc<Shader>;
    type SamplerView = SamplerView<B>;
    type StreamOutputTarget = StreamTarget<B>;
    type Query = Query<B>;
    type ActiveQuery = ActiveQuery<B>;
    type EndOnlyQuery = EndOnlyQuery<B>;
    type Mapping = Mapping<B>;

    fn context_create(&self, _: u64, _: u32) -> Option<Self::Context> {
        Some(DriverContext {
            shared: Arc::clone(&self.shared),
            key: NEXT_CONTEXT.fetch_add(1, Ordering::Relaxed),
            set: RefCell::new(Set::default()),
            passes: Passes::default(),
        })
    }

    /// Reports every slow path the device took, with how many times, at the end of its life.
    fn destroy(&self) {
        screen_call((), || {
            let mut backend = self.shared.backend();
            for (reason, count) in crate::screen::slow_path_counts(&mut *backend) {
                eprintln!(
                    "{}: slow path taken {count} times: {reason}",
                    DRIVER_NAME.to_string_lossy()
                );
            }
        });
    }

    /// Done at once when the work is; otherwise waited for: without limit for Gallium's infinite
    /// timeout, else polled until `timeout` nanoseconds have passed.
    fn fence_finish(
        &self,
        _: Option<&Self::Context>,
        fence: &Arc<Flushed<B>>,
        timeout: u64,
    ) -> bool {
        screen_call(true, || {
            let mut backend = self.shared.backend();
            let limit = std::time::Duration::from_nanos(timeout);
            let deadline = std::time::Instant::now().checked_add(limit);
            match deadline.filter(|_| timeout != WAIT_WITHOUT_LIMIT) {
                Some(deadline) => done_by(deadline, || backend.fence_done(&fence.fence)),
                None => {
                    backend.wait_fence(&fence.fence);
                    true
                }
            }
        })
    }

    /// Shows a level and layer of `resource` in the window the frontend names
    /// `winsys_drawable_handle`, through the copy of the context that drew it; a frame shown without a
    /// context is not shown.
    fn flush_frontbuffer(
        &self,
        ctx: Option<&DriverContext<B>>,
        resource: &Arc<Resource<B>>,
        level: u32,
        layer: u32,
        winsys_drawable_handle: u64,
        _: &[PipeBox],
    ) {
        screen_call((), || {
            let Some(context) = ctx else {
                eprintln!(
                    "{}: a frame shown without a context is not shown",
                    DRIVER_NAME.to_string_lossy()
                );
                return;
            };
            let (mut backend, mut tracker) = context.recording();
            let mut windows = whole(&self.shared.windows);
            let shown = windows::show(
                &mut *backend,
                &mut tracker,
                &mut windows,
                &mut context.set.borrow_mut().blits,
                &windows::Frame {
                    resource,
                    level,
                    layer,
                    handle: winsys_drawable_handle,
                },
                &self.shared.retired,
            );
            if let Err(why) = shown {
                eprintln!(
                    "{}: a frame not shown: {why}",
                    DRIVER_NAME.to_string_lossy()
                );
            }
        });
    }

    fn get_device_vendor(&self) -> Vec<u8> {
        self.shared.name.to_bytes().to_vec()
    }

    fn get_name(&self) -> Vec<u8> {
        DRIVER_NAME.to_bytes().to_vec()
    }

    fn get_vendor(&self) -> Vec<u8> {
        DRIVER_NAME.to_bytes().to_vec()
    }

    fn is_format_supported(
        &self,
        format: values::Format,
        target: values::TextureTarget,
        sample_count: u32,
        storage_sample_count: u32,
        bindings: u32,
    ) -> bool {
        crate::format::supported(
            &self.shared.caps.formats,
            format.0,
            target.0,
            sample_count,
            storage_sample_count,
            bindings,
        )
    }

    /// The interface's limits over Mesa's defaults.
    fn caps(&self, caps: &mut GalliumCaps) {
        crate::caps::fill(caps, &self.shared.caps);
    }

    /// The stages the driver takes programs for; the geometry and tessellation stages only where
    /// the back end runs compute work, which the stage helper runs them as.
    fn shader_caps(&self, stage: values::MesaShaderStage, caps: &mut ShaderCaps) {
        let staged = self.shared.caps.features.contains(Features::COMPUTE);
        if self::stage(stage).is_some() && (staged || !crate::caps::STAGED.contains(&stage)) {
            crate::caps::fill_shader(caps, stage, &self.shared.caps);
        }
    }

    /// Compute work's limits, where the back end runs it.
    fn compute_caps(&self, caps: &mut ComputeCaps) {
        if self.shared.caps.features.contains(Features::COMPUTE) {
            crate::caps::fill_compute(caps, &self.shared.caps);
        }
    }

    fn resource_create(&self, template: &ResourceTemplate) -> Option<Resource<B>> {
        screen_call(None, || {
            let mut backend = self.shared.backend();
            resources::create(
                &mut *backend,
                &self.shared.caps,
                &self.shared.retired,
                template,
            )
        })
    }
}

/// Asks whether something is `done` until it is, once at least, or `deadline` has passed.
fn done_by(deadline: std::time::Instant, mut done: impl FnMut() -> bool) -> bool {
    loop {
        if done() {
            return true;
        }
        if std::time::Instant::now() >= deadline {
            return false;
        }
        std::thread::yield_now();
    }
}

/// The compiler whose received programs the shader states are made from.
type Compiled = Bridge;

impl<B: HostWindows> GalliumContext for DriverContext<B> {
    type Screen = Driver<B>;

    /// A refused begin hands the query back, never begun.
    fn begin_query(&self, q: Query<B>) -> Result<ActiveQuery<B>, Query<B>> {
        self.call(Err(q.handle()), || {
            let (mut backend, mut tracker) = self.recording();
            let mut set = self.set.borrow_mut();
            let set = &mut *set;
            queries::begin(q, &mut set.queries, &mut tracker, &mut *backend).map_err(
                |(q, reason)| {
                    eprintln!(
                        "{}: a query's begin refused: {reason}",
                        DRIVER_NAME.to_string_lossy()
                    );
                    q
                },
            )
        })
    }

    fn bind_blend_state(&self, state: Option<&Arc<Blend<B>>>) {
        self.set.borrow_mut().blend = state.cloned();
    }

    fn bind_compute_state(&self, state: Option<&Rc<Shader>>) {
        self.set.borrow_mut().shaders[Stage::Compute as usize] = state.cloned();
    }

    fn bind_depth_stencil_alpha_state(&self, state: Option<&Arc<DepthStencil<B>>>) {
        self.set.borrow_mut().depth_stencil = state.cloned();
    }

    fn bind_fs_state(&self, state: Option<&Rc<Shader>>) {
        self.set.borrow_mut().shaders[Stage::Fragment as usize] = state.cloned();
    }

    fn bind_gs_state(&self, state: Option<&Rc<Shader>>) {
        self.set.borrow_mut().shaders[Stage::Geometry as usize] = state.cloned();
    }

    fn bind_rasterizer_state(&self, state: Option<&Arc<Raster<B>>>) {
        self.set.borrow_mut().raster = state.cloned();
    }

    fn bind_sampler_states(
        &self,
        shader: values::MesaShaderStage,
        start_slot: u32,
        samplers: &[Option<&Arc<Sampler<B>>>],
    ) {
        self.call((), || {
            let Some(stage) = stage(shader) else {
                return;
            };
            let mut set = self.set.borrow_mut();
            let slots = &mut set.samplers[stage as usize];
            let start = start_slot as usize;
            let Some(slots) = slots.get_mut(start..start + samplers.len()) else {
                refuse(format_args!(
                    "samplers past the {} the screen reports",
                    PIPE_MAX_SAMPLERS
                ));
            };
            for (slot, sampler) in slots.iter_mut().zip(samplers) {
                *slot = sampler.cloned();
            }
        });
    }

    fn bind_tcs_state(&self, state: Option<&Rc<Shader>>) {
        self.set.borrow_mut().shaders[Stage::TessControl as usize] = state.cloned();
    }

    fn bind_tes_state(&self, state: Option<&Rc<Shader>>) {
        self.set.borrow_mut().shaders[Stage::TessEvaluation as usize] = state.cloned();
    }

    fn bind_vertex_elements_state(&self, state: Option<&Arc<Elements<B>>>) {
        self.set.borrow_mut().elements = state.cloned();
    }

    fn bind_vs_state(&self, state: Option<&Rc<Shader>>) {
        self.set.borrow_mut().shaders[Stage::Vertex as usize] = state.cloned();
    }

    /// Skipped while the render condition skips it, where the blit keeps to it.
    fn blit(&self, info: &BlitInfo<'_, Resource<B>>) {
        self.call((), || {
            let (mut backend, mut tracker) = self.recording();
            let mut set = self.set.borrow_mut();
            let set = &mut *set;
            if info.render_condition_enable
                && !self.condition_holds(set, &mut tracker, &mut backend)
            {
                return;
            }
            let mut blitter = Blitter {
                tracker: &mut tracker,
                made: &mut set.blits,
                retired: &self.shared.retired,
            };
            if let Err(reason) = crate::blit::blit(&mut blitter, &mut *backend, info) {
                refuse(format_args!("{reason}"));
            }
        });
    }

    fn buffer_map(
        &self,
        resource: &Arc<Resource<B>>,
        level: u32,
        usage: values::MapFlags,
        area: &PipeBox,
    ) -> Option<Mapped<Mapping<B>>> {
        self.call(None, || self.map(resource, level, usage.0, area))
    }

    /// Written from the caller's bytes, with no copy before.
    fn buffer_subdata(
        &self,
        resource: &Arc<Resource<B>>,
        usage: values::MapFlags,
        offset: u32,
        data: &[u8],
    ) {
        self.call((), || {
            let Some(buffer) = resource.buffer() else {
                return;
            };
            self.shared.backend().write_buffer(
                buffer,
                u64::from(offset),
                data,
                resources::write_mode(usage.0),
            );
        });
    }

    /// Writes what was mapped for writing, unless the caller flushed its parts itself.
    fn buffer_unmap(&self, transfer: Mapping<B>, written: &[u8]) {
        self.call((), || self.unmap(&transfer, written));
    }

    /// Clears the framebuffer's targets `buffers` names, every layer of a layered one, a layer at
    /// a time; none while the render condition skips them.
    fn clear(
        &self,
        buffers: u32,
        _: u32,
        _: u8,
        scissor: Option<&ScissorState>,
        color: &[u32; 4],
        depth: f64,
        stencil: u32,
    ) {
        self.call((), || {
            if scissor.is_some() {
                refuse(format_args!("a scissored clear (the screen reports none)"));
            }
            let (mut backend, mut tracker) = self.recording();
            let mut set = self.set.borrow_mut();
            let set = &mut *set;
            if !self.condition_holds(set, &mut tracker, &mut backend) {
                return;
            }
            let asked = framebuffer::Clear {
                colors: buffers / PIPE_CLEAR_COLOR0,
                color: *color,
                depth: (buffers & PIPE_CLEAR_DEPTH != 0).then(|| depth_bits(depth)),
                stencil: (buffers & PIPE_CLEAR_STENCIL != 0).then(|| stencil_bits(stencil)),
            };
            let retired = &self.shared.retired;
            let cleared = set
                .framebuffer
                .clear(&mut tracker, &mut *backend, &asked, retired);
            if let Err(why) = cleared {
                refuse(why);
            }
        });
    }

    /// Skipped while the render condition skips it, where `conditioned`.
    fn clear_depth_stencil(
        &self,
        dst: &Surface<'_, Resource<B>>,
        clear_flags: u32,
        depth: f64,
        stencil: u32,
        dstx: u32,
        dsty: u32,
        width: u32,
        height: u32,
        conditioned: bool,
    ) {
        self.call((), || {
            if conditioned && !self.condition_holds_now() {
                return;
            }
            let value = ClearValue::DepthStencil {
                depth: (clear_flags & PIPE_CLEAR_DEPTH != 0).then(|| depth_bits(depth)),
                stencil: (clear_flags & PIPE_CLEAR_STENCIL != 0).then(|| stencil_bits(stencil)),
            };
            let rect = ScissorRect {
                x: dstx,
                y: dsty,
                width,
                height,
            };
            self.clear_surface(dst, value, rect);
        });
    }

    /// Skipped while the render condition skips it, where `conditioned`.
    fn clear_render_target(
        &self,
        dst: &Surface<'_, Resource<B>>,
        color: &[u32; 4],
        dstx: u32,
        dsty: u32,
        width: u32,
        height: u32,
        conditioned: bool,
    ) {
        self.call((), || {
            if conditioned && !self.condition_holds_now() {
                return;
            }
            let rect = ScissorRect {
                x: dstx,
                y: dsty,
                width,
                height,
            };
            self.clear_surface(dst, ClearValue::Color(*color), rect);
        });
    }

    fn create_blend_state(&self, state: &BlendState) -> Option<Arc<Blend<B>>> {
        self.call(None, || {
            Some(Arc::new(states::blend(&self.shared.retired, state)))
        })
    }

    fn create_compute_state(
        &self,
        program: <Compiled as MesaCompiler>::ReceivedCompute,
        _: &ComputeState,
    ) -> Option<Rc<Shader>> {
        self.call(None, || Some(self.program(Staged::Compute(program))))
    }

    fn create_depth_stencil_alpha_state(
        &self,
        state: &DepthStencilAlphaState,
    ) -> Option<Arc<DepthStencil<B>>> {
        self.call(None, || {
            let mut backend = self.shared.backend();
            Some(Arc::new(states::depth_stencil(
                &mut *backend,
                &self.shared.retired,
                state,
            )))
        })
    }

    fn create_fs_state(
        &self,
        program: <Compiled as MesaCompiler>::ReceivedFragment,
        _: &ShaderState,
    ) -> Option<Rc<Shader>> {
        self.call(None, || Some(self.program(Staged::Fragment(program))))
    }

    fn create_gs_state(
        &self,
        program: <Compiled as MesaCompiler>::ReceivedGeometry,
        _: &ShaderState,
    ) -> Option<Rc<Shader>> {
        self.call(None, || Some(self.program(Staged::Geometry(program))))
    }

    /// Occlusion predicates, exact counts of samples, counts of primitives and times elapsed; None
    /// for the rest, which st/mesa reports as out of memory.
    fn create_query(&self, kind: values::QueryType, _: u32) -> Option<Query<B>> {
        self.call(None, || {
            queries::create(&mut *self.shared.backend(), kind)
                .unwrap_or_else(|reason| refuse(format_args!("{reason}")))
        })
    }

    /// Timestamps; None for the rest.
    fn create_query_end_only_query(
        &self,
        kind: values::QueryType,
        _: u32,
    ) -> Option<EndOnlyQuery<B>> {
        self.call(None, || {
            queries::create_end_only(&mut *self.shared.backend(), kind)
                .unwrap_or_else(|reason| refuse(format_args!("{reason}")))
        })
    }

    fn create_rasterizer_state(&self, state: &RasterizerState) -> Option<Arc<Raster<B>>> {
        self.call(None, || {
            let mut backend = self.shared.backend();
            Some(Arc::new(states::raster(
                &mut *backend,
                &self.shared.retired,
                state,
            )))
        })
    }

    fn create_sampler_state(&self, state: &SamplerState) -> Option<Arc<Sampler<B>>> {
        self.call(None, || {
            let mut backend = self.shared.backend();
            Some(Arc::new(states::sampler(
                &mut *backend,
                &self.shared.retired,
                &self.shared.caps,
                state,
            )))
        })
    }

    fn create_sampler_view(
        &self,
        texture: &Arc<Resource<B>>,
        templ: &SamplerViewTemplate,
    ) -> Option<SamplerView<B>> {
        self.call(None, || {
            let mut backend = self.shared.backend();
            Some(views::create(
                &mut *backend,
                &self.shared.retired,
                texture,
                templ,
            ))
        })
    }

    /// A refused target is none, as Gallium's call answers one it cannot make.
    fn create_stream_output_target(
        &self,
        buffer: &Arc<Resource<B>>,
        offset: u32,
        size: u32,
    ) -> Option<StreamTarget<B>> {
        self.call(None, || {
            let mut backend = self.shared.backend();
            streams::create(&mut *backend, &self.shared.retired, buffer, offset, size)
                .map_err(|reason| {
                    eprintln!("{}: {reason}", DRIVER_NAME.to_string_lossy());
                })
                .ok()
        })
    }

    fn create_tcs_state(
        &self,
        program: <Compiled as MesaCompiler>::ReceivedTessControl,
        _: &ShaderState,
    ) -> Option<Rc<Shader>> {
        self.call(None, || Some(self.program(Staged::TessControl(program))))
    }

    fn create_tes_state(
        &self,
        program: <Compiled as MesaCompiler>::ReceivedTessEvaluation,
        _: &ShaderState,
    ) -> Option<Rc<Shader>> {
        self.call(None, || Some(self.program(Staged::TessEvaluation(program))))
    }

    fn create_vertex_elements_state(&self, elements: &[VertexElement]) -> Option<Arc<Elements<B>>> {
        self.call(None, || {
            let mut backend = self.shared.backend();
            Some(Arc::new(states::elements(
                &mut *backend,
                &self.shared.retired,
                elements,
            )))
        })
    }

    fn create_vs_state(
        &self,
        program: <Compiled as MesaCompiler>::ReceivedVertex,
        _: &ShaderState,
    ) -> Option<Rc<Shader>> {
        self.call(None, || Some(self.program(Staged::Vertex(program))))
    }

    /// The state goes when its last holder drops it: a bound state stays until unbound.
    fn delete_blend_state(&self, state: Arc<Blend<B>>) {
        drop(state);
    }

    /// The program goes when its last holder drops it: a bound program stays until unbound.
    fn delete_compute_state(&self, state: Rc<Shader>) {
        self.delete_program(&state);
    }

    fn delete_depth_stencil_alpha_state(&self, state: Arc<DepthStencil<B>>) {
        drop(state);
    }

    /// The program goes when its last holder drops it: a bound program stays until unbound.
    fn delete_fs_state(&self, state: Rc<Shader>) {
        self.delete_program(&state);
    }

    /// The program goes when its last holder drops it: a bound program stays until unbound.
    fn delete_gs_state(&self, state: Rc<Shader>) {
        self.delete_program(&state);
    }

    fn delete_rasterizer_state(&self, state: Arc<Raster<B>>) {
        drop(state);
    }

    fn delete_sampler_state(&self, state: Arc<Sampler<B>>) {
        drop(state);
    }

    /// The program goes when its last holder drops it: a bound program stays until unbound.
    fn delete_tcs_state(&self, state: Rc<Shader>) {
        self.delete_program(&state);
    }

    /// The program goes when its last holder drops it: a bound program stays until unbound.
    fn delete_tes_state(&self, state: Rc<Shader>) {
        self.delete_program(&state);
    }

    fn delete_vertex_elements_state(&self, state: Arc<Elements<B>>) {
        drop(state);
    }

    /// The program goes when its last holder drops it: a bound program stays until unbound.
    fn delete_vs_state(&self, state: Rc<Shader>) {
        self.delete_program(&state);
    }

    /// The work the context recorded is done, its open pass and the clears that wait for one too;
    /// its states go with it, and its reset is forgotten.
    fn destroy(&self) {
        screen_call((), || {
            let (mut backend, mut tracker) = self.recording();
            // No other context need close these passes any more.
            whole(&self.shared.recording).take();
            if let Err(error) = tracker.release(&mut *backend) {
                refuse(format_args!("a destroyed context's last pass: {error:?}"));
            }
        });
        let mut old = std::mem::take(&mut *self.set.borrow_mut());
        for object in old.framebuffer.objects() {
            retire(&self.shared.retired, object);
        }
        old.streams.release(&self.shared.retired);
        old.blits.release(&self.shared.retired);
        screen_call((), || {
            let mut backend = self.shared.backend();
            old.queries.release(&mut *backend);
            old.programs.release(&mut *backend, &self.shared.retired);
        });
        guest::forget_reset(self.key);
    }

    fn destroy_query(&self, q: Query<B>) {
        q.destroy(&mut self.set.borrow_mut().queries, &self.shared.retired);
    }

    fn destroy_query_end_only_query(&self, q: EndOnlyQuery<B>) {
        q.destroy(&self.shared.retired);
    }

    /// Destroyed while running: it ends first.
    fn destroy_query_active_query(&self, q: ActiveQuery<B>) {
        self.call((), || {
            let (mut backend, mut tracker) = self.recording();
            let mut set = self.set.borrow_mut();
            let set = &mut *set;
            q.destroy(
                &mut set.queries,
                &mut tracker,
                &mut *backend,
                &self.shared.retired,
            );
        });
    }

    /// Skipped while the render condition skips it.
    fn draw_vbo(
        &self,
        info: &DrawInfo<'_, Resource<B>>,
        _: u32,
        indirect: Option<&DrawIndirectInfo<'_, Resource<B>, StreamTarget<B>>>,
        draws: &[DrawStartCountBias],
    ) {
        self.call((), || {
            let (mut backend, mut tracker) = self.recording();
            let mut set = self.set.borrow_mut();
            let set = &mut *set;
            if !self.condition_holds(set, &mut tracker, &mut backend) {
                return;
            }
            let mut context = set.context(&mut tracker, &self.shared.retired);
            let drawn = crate::draw::draw_vbo(&mut context, &mut *backend, info, indirect, draws);
            if let Err(reason) = drawn {
                refuse(format_args!("{reason}"));
            }
        });
    }

    /// A refused end hands the query back, still running.
    fn end_query(&self, q: ActiveQuery<B>) -> Result<Query<B>, ActiveQuery<B>> {
        self.call(Err(q.handle()), || {
            let (mut backend, mut tracker) = self.recording();
            let mut set = self.set.borrow_mut();
            let set = &mut *set;
            queries::end(q, &mut set.queries, &mut tracker, &mut *backend).map_err(|(q, reason)| {
                eprintln!(
                    "{}: a query's end refused: {reason}",
                    DRIVER_NAME.to_string_lossy()
                );
                q
            })
        })
    }

    fn end_query_end_only_query(&self, q: &EndOnlyQuery<B>) -> bool {
        self.call(false, || {
            let (mut backend, mut tracker) = self.recording();
            queries::end_only(q, &mut tracker, &mut *backend)
                .unwrap_or_else(|reason| refuse(format_args!("a timestamp: {reason}")));
            true
        })
    }

    /// The open pass ends and everything recorded is submitted; the fence is that submission's.
    fn flush(&self, _: values::FlushFlags) -> Option<Flushed<B>> {
        self.call(None, || {
            let fence = self.closed().submit();
            Some(Flushed { fence })
        })
    }

    /// A resource about to be shown or shared needs nothing more: every write is already ordered.
    fn flush_resource(&self, _: &Arc<Resource<B>>) {}

    /// The levels after `base_level` up to `last_level` are each filled from the one above, in `format`,
    /// in layers `first_layer` to `last_layer`; false when the device cannot, and st/mesa then makes
    /// them its own way.
    fn generate_mipmap(
        &self,
        resource: &Arc<Resource<B>>,
        format: values::Format,
        base_level: u32,
        last_level: u32,
        first_layer: u32,
        last_layer: u32,
    ) -> bool {
        self.call(false, || {
            let (Some((texture, desc)), Some(format)) =
                (resource.texture(), crate::format::format(format.0))
            else {
                return false;
            };
            self.closed()
                .generate_mips(
                    texture,
                    desc,
                    format,
                    base_level + 1..last_level + 1,
                    first_layer..last_layer + 1,
                )
                .is_ok()
        })
    }

    fn get_device_reset_status(&self) -> values::ResetStatus {
        values::ResetStatus(guest::reset_status(self.key))
    }

    /// False while the answer is not known; a refused answer is not known either.
    fn get_query_result(&self, q: &Query<B>, wait: bool, result: &mut [u8]) -> bool {
        self.call(false, || {
            let (mut backend, mut tracker) = self.recording();
            queries::result(q, &mut tracker, &mut *backend, wait, result)
                .unwrap_or_else(|reason| refuse(format_args!("a query's result: {reason}")))
        })
    }

    fn get_query_result_end_only_query(
        &self,
        q: &EndOnlyQuery<B>,
        wait: bool,
        result: &mut [u8],
    ) -> bool {
        self.call(false, || {
            let (mut backend, mut tracker) = self.recording();
            queries::end_only_result(q, &mut tracker, &mut *backend, wait, result)
                .unwrap_or_else(|reason| refuse(format_args!("a timestamp's result: {reason}")))
        })
    }

    /// The GPU time now, after the work recorded so far.
    fn get_timestamp(&self) -> u64 {
        self.call(0, || {
            let (mut backend, mut tracker) = self.recording();
            queries::now(&mut tracker, &mut *backend, &self.shared.retired)
                .unwrap_or_else(|reason| refuse(format_args!("{reason}")))
        })
    }

    /// Skipped while the render condition skips it.
    fn launch_grid(&self, info: &GridInfo<'_, Resource<B>>) {
        self.call((), || {
            let (mut backend, mut tracker) = self.recording();
            let mut set = self.set.borrow_mut();
            let set = &mut *set;
            if !self.condition_holds(set, &mut tracker, &mut backend) {
                return;
            }
            let mut context = set.context(&mut tracker, &self.shared.retired);
            if let Err(reason) = crate::compute::dispatch(&mut context, &mut *backend, info) {
                refuse(format_args!("{reason}"));
            }
        });
    }

    /// Later work sees what earlier work wrote, to targets or storage: the open pass ends (the host
    /// orders passes and dispatches after the ones before).
    fn memory_barrier(&self, _: u32) {
        self.call((), || drop(self.closed()));
    }

    /// Draws, dispatches, clears and blits are skipped while the query's answer equals `condition`; every mode
    /// waits for the answer (the waiting modes as they ask; the others may draw before it is
    /// known and are given it).
    fn render_condition(
        &self,
        query: Option<&Query<B>>,
        condition: bool,
        _: values::RenderCondFlag,
    ) {
        queries::condition(&mut self.set.borrow_mut().queries, query, condition);
    }

    /// A timestamp answers no condition: refused by name.
    fn render_condition_end_only_query(
        &self,
        _: &EndOnlyQuery<B>,
        _: bool,
        _: values::RenderCondFlag,
    ) {
        self.call((), || {
            refuse(format_args!("a render condition on a timestamp"))
        });
    }

    /// After the open pass, whose draws come first.
    fn resource_copy_region(
        &self,
        dst: &Arc<Resource<B>>,
        dst_level: u32,
        dstx: u32,
        dsty: u32,
        dstz: u32,
        src: &Arc<Resource<B>>,
        src_level: u32,
        src_box: &PipeBox,
    ) {
        self.call((), || {
            let mut backend = self.closed();
            resources::copy_region(
                &mut *backend,
                dst,
                dst_level,
                [dstx, dsty, dstz],
                src,
                src_level,
                src_box,
            );
        });
    }

    /// st/mesa's own draws count in no query while it is off.
    fn set_active_query_state(&self, enable: bool) {
        self.call((), || {
            let (mut backend, mut tracker) = self.recording();
            let mut set = self.set.borrow_mut();
            let set = &mut *set;
            queries::set_active(&mut set.queries, &mut tracker, &mut *backend, enable)
                .unwrap_or_else(|reason| refuse(format_args!("pausing a query: {reason}")));
        });
    }

    fn set_blend_color(&self, color: &BlendColor) {
        self.set.borrow_mut().blend_color = color.color.map(f32::to_bits);
    }

    /// User clip planes are lowered into the programs by st/mesa (the screen reports none).
    fn set_clip_state(&self, _: &ClipState) {}

    fn set_constant_buffer(
        &self,
        shader: values::MesaShaderStage,
        index: u32,
        buf: Option<&ConstantBuffer<'_, Resource<B>>>,
    ) {
        self.call((), || {
            let Some(stage) = stage(shader) else {
                return;
            };
            if let Err(reason) = self.set.borrow_mut().bound.set_constants(stage, index, buf) {
                refuse(format_args!("{reason}"));
            }
        });
    }

    /// The framebuffer's surfaces held and their targets set; the old ones' views and twins go
    /// when the device is next used (the old twins were copied back after their work).
    fn set_framebuffer_state(&self, state: &FramebufferState<'_, Resource<B>>) {
        self.call((), || {
            let (mut backend, mut tracker) = self.recording();
            let mut set = self.set.borrow_mut();
            let set = &mut *set;
            let old = std::mem::replace(&mut set.framebuffer, Framebuffer::of(state));
            for object in old.objects() {
                retire(&self.shared.retired, object);
            }
            let mut twins = Vec::new();
            let made =
                set.framebuffer
                    .layer_targets(&mut *backend, 0, &mut twins, &self.shared.retired);
            let made = made.and_then(|(targets, views, samples)| {
                set.framebuffer.target_samples = samples;
                set.framebuffer.twins = twins;
                set.framebuffer.views = views;
                let copied = set.framebuffer.copy_into_twins(&mut tracker, &mut backend);
                copied.map(|()| targets)
            });
            let targets = made.unwrap_or_else(|why| {
                // The last one's views are gone: nothing is drawn into until another is set.
                let closed = tracker.put_back(&mut *backend, None);
                refuse(format_args!("framebuffer: {why} ({closed:?})"))
            });
            // One of no surface and no size is drawn into by nothing.
            let of_any = !set.framebuffer.views.is_empty() || targets.empty.is_some();
            if let Err(error) = tracker.put_back(&mut *backend, of_any.then_some(targets)) {
                refuse(format_args!("framebuffer: {error:?}"));
            }
        });
    }

    fn set_patch_vertices(&self, patch_vertices: u8) {
        self.set.borrow_mut().patch_vertices = patch_vertices;
    }

    /// The stipple pattern applies only to a rasterizer state that stipples, which is refused by
    /// name.
    fn set_polygon_stipple(&self, _: &PolyStipple) {}

    fn set_sample_mask(&self, sample_mask: u32) {
        self.set.borrow_mut().sample_mask = sample_mask;
    }

    fn set_sampler_views(
        &self,
        shader: values::MesaShaderStage,
        start_slot: u32,
        num_views: u32,
        unbind_num_trailing_slots: u32,
        views: Option<&[Option<&Arc<SamplerView<B>>>]>,
    ) {
        self.call((), || {
            let Some(stage) = stage(shader) else {
                return;
            };
            let mut set = self.set.borrow_mut();
            let slots = &mut set.views[stage as usize];
            let (start, count) = (start_slot as usize, num_views as usize);
            let end = start + count + unbind_num_trailing_slots as usize;
            let Some(slots) = slots.get_mut(start..end) else {
                refuse(format_args!(
                    "sampler views past the {} the screen reports",
                    PIPE_MAX_SHADER_SAMPLER_VIEWS
                ));
            };
            // The views given, one for each of the count, then the trailing slots emptied.
            for (at, slot) in slots.iter_mut().enumerate() {
                let given = views.and_then(|views| views.get(at));
                *slot = given.copied().flatten().cloned();
            }
        });
    }

    /// The first scissor: the host has one.
    fn set_scissor_states(&self, start_slot: u32, scissors: &[ScissorState]) {
        if start_slot == 0
            && let Some(first) = scissors.first()
        {
            self.set.borrow_mut().scissor = Some(*first);
        }
    }

    fn set_shader_buffers(
        &self,
        shader: values::MesaShaderStage,
        start_slot: u32,
        count: u32,
        buffers: Option<&[ShaderBuffer<'_, Resource<B>>]>,
        _writable_bitmask: u32,
    ) {
        self.call((), || {
            let Some(stage) = stage(shader) else {
                return;
            };
            let mut set = self.set.borrow_mut();
            let bound = &mut set.bound;
            if let Err(reason) = bound.set_buffers(stage, start_slot, count, buffers) {
                refuse(format_args!("{reason}"));
            }
        });
    }

    fn set_shader_images(
        &self,
        shader: values::MesaShaderStage,
        start_slot: u32,
        count: u32,
        unbind_num_trailing_slots: u32,
        images: Option<&[ImageView<'_, Resource<B>>]>,
    ) {
        self.call((), || {
            let Some(stage) = stage(shader) else {
                return;
            };
            let mut set = self.set.borrow_mut();
            let bound = &mut set.bound;
            if let Err(reason) =
                bound.set_images(stage, start_slot, count, unbind_num_trailing_slots, images)
            {
                refuse(format_args!("{reason}"));
            }
        });
    }

    fn set_stencil_ref(&self, value: StencilRef) {
        self.set.borrow_mut().stencil_ref = value.ref_value;
    }

    /// Closes the open pass first: what it drew comes before the outputs the next draws stream.
    fn set_stream_output_targets(
        &self,
        targets: &[Option<&Arc<StreamTarget<B>>>],
        offsets: &[u32],
        _: values::MesaPrim,
    ) {
        self.call((), || {
            let mut backend = self.closed();
            let mut set = self.set.borrow_mut();
            if let Err(reason) = set.streams.set(&mut *backend, targets, offsets) {
                refuse(format_args!("stream output targets: {reason}"));
            }
        });
    }

    fn set_vertex_buffers(&self, buffers: &[VertexBuffer<'_, Resource<B>>]) {
        self.call((), || {
            if let Err(reason) = self.set.borrow_mut().bound.set_vertex(buffers) {
                refuse(format_args!("{reason}"));
            }
        });
    }

    /// The first viewport: the host has one.
    fn set_viewport_states(&self, start_slot: u32, viewports: &[ViewportState]) {
        if start_slot == 0
            && let Some(first) = viewports.first()
        {
            self.set.borrow_mut().viewport = Some(*first);
        }
    }

    /// Later draws see what earlier ones wrote, to targets or storage: the open pass ends (the host
    /// orders passes and dispatches after the ones before).
    fn texture_barrier(&self, _: u32) {
        self.call((), || drop(self.closed()));
    }

    /// Written from the caller's bytes.
    fn texture_subdata(
        &self,
        resource: &Arc<Resource<B>>,
        level: u32,
        usage: values::MapFlags,
        area: &PipeBox,
        data: &[u8],
        stride: u32,
        layer_stride: u64,
    ) {
        self.call((), || {
            let mut backend = self.closed();
            resources::subdata(
                &mut *backend,
                &self.shared.retired,
                resource,
                level,
                usage.0,
                area,
                data,
                stride,
                layer_stride,
            );
        });
    }

    /// The transfer helper's map of a single-sampled texture (it maps a multisampled one through
    /// one) or a buffer.
    fn helper_transfer_map(
        &self,
        prsc: &Arc<Resource<B>>,
        level: u32,
        usage: values::MapFlags,
        box_: &PipeBox,
    ) -> Option<Mapped<Mapping<B>>> {
        self.call(None, || self.map(prsc, level, usage.0, box_))
    }

    /// Writes what was mapped for writing, unless the caller flushed its parts itself.
    fn helper_transfer_unmap(&self, ptrans: Mapping<B>, written: &[u8]) {
        self.call((), || self.unmap(&ptrans, written));
    }

    /// Writes the part `box_` (relative to the map) of what was mapped.
    fn helper_transfer_flush_region(&self, ptrans: &Mapping<B>, written: &[u8], box_: &PipeBox) {
        self.call((), || self.write_mapped(ptrans, written, box_));
    }
}

#[cfg(test)]
mod draws;

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::{HashMap, HashSet};

    use wcontainers_gpu_recording::Recorder;

    use super::*;
    use crate::pipe::{PIPE_TEXTURE_2D_ARRAY, PIPE_TEXTURE_3D};
    use crate::resources::tests::{
        Device, bytes, copied, copied_bytes, numbered, pipe_box, texels,
    };

    /// The windows of a host as a test has them: a device context draws into the window of its own number unless it is said to draw
    /// into another, that of nought into none.
    #[derive(Default)]
    pub(crate) struct Host {
        pub(crate) drawn_into: HashMap<u64, u64>,
        pub(crate) closed: HashSet<u64>,
        /// Those no back end presents to.
        pub(crate) unpresentable: HashSet<u64>,
        /// Those the driver registered, by the number it gave each.
        pub(crate) registered: Vec<(u32, u64)>,
    }

    thread_local! {
        /// The host of the test of this thread.
        pub(crate) static HOST: RefCell<Host> = RefCell::default();
    }

    impl Host {
        pub(crate) fn window_of(device_context: u64) -> Option<u64> {
            let window = HOST.with_borrow(|host| {
                let other = host.drawn_into.get(&device_context);
                *other.unwrap_or(&device_context)
            });
            (window != 0 && Host::is_open(window)).then_some(window)
        }

        pub(crate) fn is_open(window: u64) -> bool {
            HOST.with_borrow(|host| !host.closed.contains(&window))
        }

        pub(crate) fn register(number: u32, window: u64) -> bool {
            HOST.with_borrow_mut(|host| {
                let shown = !host.unpresentable.contains(&window);
                if shown {
                    host.registered.push((number, window));
                }
                shown
            })
        }
    }

    /// Has a back end's windows be those of the test's [`Host`].
    macro_rules! windows_of_the_test {
        () => {
            type Window = u64;

            fn window_of(&self, device_context: u64) -> Option<u64> {
                crate::driver::tests::Host::window_of(device_context)
            }

            fn is_open(&self, window: &u64) -> bool {
                crate::driver::tests::Host::is_open(*window)
            }

            fn register(&mut self, number: u32, window: u64) -> bool {
                crate::driver::tests::Host::register(number, window)
            }
        };
    }
    pub(crate) use windows_of_the_test;

    impl HostWindows for Recorder {
        windows_of_the_test!();
    }

    /// The driver over `device`'s recorder and a context of it.
    pub(crate) fn context(device: Device) -> (Driver<Recorder>, DriverContext<Recorder>) {
        let name = CString::new("recorder").expect("a name");
        let driver = Driver::new(device.backend, name);
        let context = driver.context_create(0, 0).expect("a context");
        (driver, context)
    }

    impl<B: HostWindows> Driver<B> {
        /// What the driver's contexts share, for what a test reads of it.
        pub(crate) fn shared(&self) -> &Shared<B> {
            &self.shared
        }
    }

    impl Driver<Recorder> {
        /// The back end, for what a test reads of it.
        pub(crate) fn backend(&self) -> MutexGuard<'_, Recorder> {
            self.shared.backend()
        }
    }

    /// The screen on the GPU found has that GPU's name, and a context of it is whole.
    #[test]
    fn the_screen_is_made_on_the_gpu_that_is_found() {
        let driver = super::driver().expect("a GPU");
        assert_eq!(driver.get_name(), b"wcontainers");
        assert_eq!(driver.get_vendor(), b"wcontainers");
        let caps = driver.shared.backend().caps().clone();
        assert_eq!(driver.get_device_vendor(), caps.adapter.name.as_bytes());
        let context = driver.context_create(0, 0).expect("a context");
        context.destroy();
    }

    /// Each screen has the name of its own GPU.
    #[test]
    fn each_screen_has_its_own_name() {
        let screens = ["first", "second"].map(|name| {
            let name = CString::new(name).expect("a name");
            Driver::new(Device::new().backend, name)
        });
        let names = screens.each_ref().map(|screen| screen.get_device_vendor());
        assert_eq!(names, [b"first".as_slice(), b"second"]);
    }

    /// Draws into level and layer nought of `texture` from now on, and clears it to `colour`.
    pub(crate) fn cleared(
        context: &DriverContext<Recorder>,
        texture: &Arc<Resource<Recorder>>,
        colour: [f32; 4],
    ) {
        let surface = |texture: Option<_>, format| Surface {
            reference: wcontainers_gallium::Reference { count: 0 },
            format,
            nr_samples: 0,
            first_layer: 0,
            last_layer: 0,
            level: 0,
            texture,
        };
        let none = || surface(None, values::Format(0));
        let mut cbufs = std::array::from_fn(|_| none());
        cbufs[0] = surface(Some(texture), texture.template.format);
        context.set_framebuffer_state(&FramebufferState {
            width: texture.template.width0,
            height: texture.template.height0,
            layers: 0,
            samples: 0,
            nr_cbufs: 1,
            pls_enabled: false,
            downscale_cbufs: false,
            _pad: 0,
            viewmask: 0,
            cbufs,
            zsbuf: none(),
            resolve: None,
        });
        let colour = colour.map(f32::to_bits);
        context.clear(PIPE_CLEAR_COLOR0, 0, 0, None, &colour, 0.0, 0);
    }

    /// Something waited for is asked after once at least, until it is done or its time is over.
    #[test]
    fn a_wait_ends_when_it_is_done_or_its_time_is_over() {
        let now = std::time::Instant::now();
        let later = now + std::time::Duration::from_secs(60);
        for (deadline, done_after, want, asked) in
            [(now, 0, true, 1), (now, 1, false, 1), (later, 5, true, 6)]
        {
            let mut times = 0;
            let done = done_by(deadline, || {
                times += 1;
                times > done_after
            });
            assert_eq!((done, times), (want, asked), "done after {done_after}");
        }
    }

    /// Each of `resource_copy_region`'s places reaches the copy: the destination's level and corner, the
    /// source's level and box.
    #[test]
    fn resource_copy_region_copies_the_box_of_the_source_level_to_the_destination_corner() {
        let mut device = Device::new();
        let src = Arc::new(device.texture(1, PIPE_TEXTURE_2D_ARRAY, [8, 8, 4], 2));
        let dst = Arc::new(device.texture(0, PIPE_TEXTURE_3D, [16, 16, 8], 2));
        let (driver, context) = context(device);
        let area = [1, 2, 1, 2, 1, 2];
        context.resource_copy_region(&dst, 1, 3, 4, 2, &src, 1, &pipe_box(area));
        let mut backend = driver.shared.backend();
        let got = texels(&mut backend, &dst, 1, [8, 8, 4]);
        assert_eq!(got, copied(1, [8, 8, 4], 1, area, [3, 4, 2]));
    }

    /// A flush submits what was recorded: its fence is done once waited for, and a wait of no time
    /// answers whether it is done without waiting.
    #[test]
    fn a_flush_gives_the_fence_of_its_submission() {
        let mut device = Device::new();
        let src = Arc::new(device.buffer(&numbered()));
        let dst = Arc::new(device.buffer(&[200; 64]));
        let (driver, context) = context(device);
        context.resource_copy_region(&dst, 0, 0, 0, 0, &src, 0, &pipe_box([0, 0, 0, 64, 1, 1]));
        let fence = Arc::new(context.flush(values::FlushFlags(0)).expect("a fence"));
        let done = driver.shared.backend().fence_done(&fence.fence);
        assert_eq!(driver.fence_finish(None, &fence, 0), done);
        assert!(driver.fence_finish(None, &fence, u64::MAX));
        assert!(driver.shared.backend().fence_done(&fence.fence));
        let got = bytes(&mut driver.shared.backend(), &dst);
        assert_eq!(got, numbered());
    }

    /// Levels after the base up to the last are each the average of the one above, in the layers named;
    /// the base level, the levels past the last and the other layers keep what they held.
    #[test]
    fn generate_mipmap_fills_the_levels_after_the_base_in_the_layers_named() {
        use crate::pipe::PIPE_FORMAT_R8G8B8A8_UNORM;
        use crate::resources::tests::template_of;
        use wcontainers_gpu::resource::{Extent, Origin, TextureRegion, WriteMode};
        let mut device = Device::new();
        let caps = device.backend.caps().clone();
        let template = template_of(
            PIPE_TEXTURE_2D_ARRAY,
            [8, 8, 2],
            4,
            PIPE_FORMAT_R8G8B8A8_UNORM,
        );
        let texture = resources::create(&mut device.backend, &caps, &device.retired, &template)
            .expect("a texture");
        // Level l of layer n holds 10 (l + 1) + n in every byte, but level 1 of layer 1, whose texel
        // (x, y) holds 10 (x + 4 y) + 5: its 2 by 2 blocks average 20 x + 80 y + 30 at level 2.
        let (raw, _) = texture.texture().expect("a texture");
        for layer in 0..2u32 {
            for level in 0..4u32 {
                let n = 8 >> level;
                let mut bytes = vec![(10 * (level + 1) + layer) as u8; (n * n * 4) as usize];
                if (layer, level) == (1, 1) {
                    for y in 0..n {
                        for x in 0..n {
                            let at = ((y * n + x) * 4) as usize;
                            bytes[at..at + 4].fill((10 * (x + 4 * y) + 5) as u8);
                        }
                    }
                }
                let region = TextureRegion {
                    texture: raw,
                    mip: level,
                    layer,
                    origin: Origin::default(),
                    stencil: false,
                };
                let extent = Extent {
                    width: n,
                    height: n,
                    depth_or_layers: 1,
                };
                device
                    .backend
                    .write_texture(&region, extent, &bytes, n * 4, n, WriteMode::Ordered);
            }
        }
        let texture = Arc::new(texture);
        let (driver, context) = context(device);
        let format = values::Format(PIPE_FORMAT_R8G8B8A8_UNORM);
        assert!(context.generate_mipmap(&texture, format, 1, 2, 1, 1));
        let mut backend = driver.shared.backend();
        let level = |backend: &mut Recorder, level: u32| {
            let n = 8 >> level;
            texels(backend, &texture, level, [n, n, 2])
        };
        let held = |level: u32, layer: u32| {
            let n = 8 >> level;
            vec![(10 * (level + 1) + layer) as u8; (n * n * 4) as usize]
        };
        let layers = |zero: Vec<u8>, one: Vec<u8>| [zero, one].concat();
        assert_eq!(
            level(&mut backend, 0),
            layers(held(0, 0), held(0, 1)),
            "the level above the base"
        );
        let made: Vec<u8> = [30u8, 50, 110, 130].iter().flat_map(|v| [*v; 4]).collect();
        assert_eq!(
            level(&mut backend, 2),
            layers(held(2, 0), made),
            "the level made"
        );
        assert_eq!(
            level(&mut backend, 3),
            layers(held(3, 0), held(3, 1)),
            "the level past the last"
        );
    }

    /// Between buffers the destination's x and the box's x and width are bytes.
    #[test]
    fn resource_copy_region_copies_a_range_of_bytes_between_buffers() {
        let mut device = Device::new();
        let src = Arc::new(device.buffer(&numbered()));
        let dst = Arc::new(device.buffer(&[200; 64]));
        let (driver, context) = context(device);
        let area = pipe_box([5, 0, 0, 7, 1, 1]);
        context.resource_copy_region(&dst, 0, 9, 0, 0, &src, 0, &area);
        let got = bytes(&mut driver.shared.backend(), &dst);
        assert_eq!(got, copied_bytes(&numbered(), 5, 7, 9));
    }
}
