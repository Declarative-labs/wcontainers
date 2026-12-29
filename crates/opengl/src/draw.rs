//! Draws: each stage's program converted by the NIR route for the state it is drawn with, its
//! resources bound by the route's reflection, and the draw handed to the pass tracker's pass.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;
use std::sync::Arc;

use wcontainers_gpu::{
    FanOrLoop, Gpu, IndexSource, MAX_BINDING_SETS, MAX_VERTEX_STREAMS, Object, RingKind,
    STORAGE_WORD, caps::Features, caps::FormatUse, draw::DrawCall, draw::DrawRange,
    draw::IndexBinding, draw::ScissorRect, draw::VertexBinding, draw::Viewport,
    format::FORMAT_FACTS, format::Format, format::FormatKind, occlusion::CountedDraw,
    occlusion::OcclusionCounter, passes::PassTracker, reflect::AddedBinding,
    reflect::DOMAIN_PATCHES_BINDING, reflect::DOMAIN_POINTS_BINDING, reflect::HELPER_SET,
    reflect::HelperSlot, reflect::HelperValue, reflect::Interpolation, reflect::LinkedValues,
    reflect::ReflectedBinding, reflect::Reflection, reflect::SLOT_KINDS, reflect::SlotKind,
    reflect::SourceStage, reflect::StageExtras, reflect::StageValue, reflect::VariantFlags,
    reflect::VariantKey, resource::AddressMode, resource::BindingEntry, resource::BindingResource,
    resource::BorderColor, resource::BufferDesc, resource::BufferRange, resource::BufferUsage,
    resource::Filter, resource::MapIntent, resource::ReadSource, resource::SamplerDesc,
    resource::ViewDimension, resource::WriteMode, shader::Program, shader::ShaderModule,
    shader::ShaderStage, shader::StageSet, slow::SlowPath, state::BlendDesc, state::BlendFactor,
    state::CullMode, state::FillMode, state::FrontFace, state::INDEX_FORMATS, state::IndexFormat,
    state::ProvokingVertex, state::RasterDesc, state::StepMode, state::Topology,
    state::VertexAttribute, state::VertexFormat, state::VertexLayoutDesc, state::VertexStream,
};
use wcontainers_mesa_compiler::Flat;
use wcontainers_mesa_compiler_direct::Bridge;
use wcontainers_nir::direct::Tessellator;
use wcontainers_nir::mesa::{
    Assembled, DrawSettings, Flattened, NearestSampler, PositionTransform, Squares as MadeSquares,
    TextureSwizzle, Wrap,
};
use wcontainers_shaders::Converted;
use wcontainers_shaders::front::cut_scissors;
use wcontainers_shaders::stage::{
    DomainSets, FinalDraw, InputTopology, PASSTHROUGH_HELPERS, PASSTHROUGH_LAYER_COUNT,
    STREAM_BUFFERS, StageDraw, StageError, StageIndex, Stages, StreamOutput,
};

use crate::bound::{Image, Range, Vertex};
use crate::framebuffer::{Attached, Framebuffer};
use crate::guest::{refuse, refused};
use crate::images::{FETCHED_UNIT, Images, read_beside, writes};
use crate::packed::Packed;
use crate::passing::Passing;
use crate::pipe::*;
use crate::queries::Queries;
use crate::resources::Resource;
use crate::shaders::{Drawn, Live, MadeShader, Shader, ShaderId};
use crate::stage::{Constant, Stage, StageState, Stages as Bindings};
use crate::states::{
    self, Blend, BlendKey, COLOR_CHANNELS, DepthStencil, Elements, Raster, RasterKey, Retired,
    VERTEX_ALIGNMENT, retire,
};
use crate::streams::Streams;
use crate::views::IDENTITY;
use crate::{indices, outputs, stream};
use wcontainers_gallium::{
    DrawIndirectInfo, DrawInfo, DrawStartCountBias, ScissorState, ViewportState,
};
#[cfg(test)]
use wcontainers_gpu_conformance::keys::made as made_for;

/// What a draw or dispatch reads of its context, and what it changes there.
pub(crate) struct Context<'s, B: Gpu> {
    pub(crate) stages: Bindings<'s, B>,
    pub(crate) bound: State<'s, B>,
    pub(crate) tracker: &'s mut PassTracker<B>,
    pub(crate) framebuffer: &'s Framebuffer<B>,
    pub(crate) programs: &'s mut Programs<B>,
    pub(crate) queries: &'s mut Queries<B>,
    pub(crate) streams: &'s mut Streams<B>,
    pub(crate) retired: &'s Retired<B>,
}

/// The states and values st/mesa set between draws.
pub(crate) struct State<'s, B: Gpu> {
    pub(crate) blend: Option<&'s Blend<B>>,
    pub(crate) depth_stencil: Option<&'s DepthStencil<B>>,
    pub(crate) raster: Option<&'s Raster<B>>,
    pub(crate) elements: Option<&'s Elements<B>>,
    pub(crate) vertex_buffers: &'s [Option<Vertex<B>>],
    pub(crate) blend_color: [u32; COLOR_CHANNELS],
    pub(crate) stencil_ref: [u8; 2],
    pub(crate) sample_mask: u32,
    pub(crate) viewport: Option<&'s ViewportState>,
    pub(crate) scissor: Option<&'s ScissorState>,
    pub(crate) patch_vertices: u8,
}

/// Where a draw's indices are.
enum Indices<'s, B: Gpu> {
    /// It has none.
    None,
    Buffer(&'s Resource<B>),
    /// In the program's memory, from index 0.
    Memory(&'s [u8]),
}

/// One draw call: its primitive, its indices and its instances.
struct Call<'s, B: Gpu> {
    mode: mesa_prim,
    indices: Indices<'s, B>,
    format: IndexFormat,
    /// The index a strip, fan or loop starts again at, where one does.
    restart: Option<u32>,
    /// Where the streams read by instance start; the instances are numbered from nought wherever that is.
    start_instance: u32,
    instance_count: u32,
}

impl<'s, B: Gpu> Call<'s, B> {
    /// The call `info` makes, refused by name where its indices are missing or of no width.
    fn of(info: &DrawInfo<'s, Resource<B>>) -> Result<Self, String> {
        let format = match info.index_size {
            0 => IndexFormat::U32,
            size => [IndexFormat::U8, IndexFormat::U16, IndexFormat::U32]
                .into_iter()
                .find(|f| INDEX_FORMATS[*f as usize].size == u32::from(size))
                .ok_or_else(|| format!("indices of {size} bytes"))?,
        };
        let indices = match (info.index_size, info.has_user_indices) {
            (0, _) => Indices::None,
            (_, true) => Indices::Memory(info.index.user.ok_or("a draw without its indices")?),
            (_, false) => Indices::Buffer(info.index.resource.ok_or("a draw without its indices")?),
        };
        Ok(Call {
            mode: mesa_prim::try_from(info.mode.0)
                .map_err(|_| format!("a draw of primitive {}", info.mode.0))?,
            restart: (info.primitive_restart && info.index_size > 0).then_some(info.restart_index),
            indices,
            format,
            start_instance: info.start_instance,
            instance_count: info.instance_count,
        })
    }

    /// The ranges `draws` as far as they go: no index past its buffer's end, no vertex past the last
    /// number there is.
    fn held(&self, draws: &[DrawStartCountBias]) -> Vec<DrawStartCountBias> {
        let held = match self.indices {
            Indices::Buffer(resource) => {
                resource.template.width0 / INDEX_FORMATS[self.format as usize].size
            }
            Indices::None | Indices::Memory(_) => u32::MAX,
        };
        let within = |d: &DrawStartCountBias| DrawStartCountBias {
            count: d.count.min(held.saturating_sub(d.start)),
            ..*d
        };
        draws.iter().map(within).collect()
    }

    fn indexed(&self) -> bool {
        !matches!(self.indices, Indices::None)
    }

    /// The buffer its indices are in and its bytes, none for a draw without indices or with them in
    /// memory.
    fn index_buffer(&self) -> Result<Option<(&'s B::Buffer, u64)>, String> {
        let Indices::Buffer(resource) = self.indices else {
            return Ok(None);
        };
        let buffer = resource.buffer().ok_or("indices in a texture")?;
        Ok(Some((buffer, resource.words())))
    }

    /// The bytes in memory of the indices of the range `d`.
    fn memory(&self, d: &DrawStartCountBias) -> Result<Option<&'s [u8]>, String> {
        let Indices::Memory(bytes) = self.indices else {
            return Ok(None);
        };
        let size = u64::from(INDEX_FORMATS[self.format as usize].size);
        let (first, length) = (u64::from(d.start) * size, u64::from(d.count) * size);
        let (first, end) = (first as usize, (first + length) as usize);
        let range = bytes.get(first..end);
        Ok(Some(range.ok_or("a draw past the indices it is given")?))
    }

    /// Whether it starts again at an index other than its format's largest, where the host does.
    fn restarts_elsewhere(&self) -> bool {
        self.restart
            .is_some_and(|at| at != INDEX_FORMATS[self.format as usize].restart_value)
    }
}

/// One stage's program converted for one variant, and what it binds.
pub(crate) struct Built<B: Gpu> {
    /// The program drawn or dispatched; none for a control program, which only the stage helper
    /// runs.
    pub(crate) shader: Option<B::Shader>,
    bindings: Vec<ReflectedBinding>,
    /// The bytes each uniform block declares, by its binding in the converted program.
    uniform_sizes: HashMap<u32, u32>,
    /// The bindings of the storage the converted program may write, buffers and textures, which a
    /// device is told of as they are bound; the API's program may be told to write more or less.
    written: Vec<u32>,
    /// How a fragment program interpolates each input, by location.
    inputs: Vec<Interpolated>,
    /// The locations the program that is drawn writes.
    outputs: Vec<u32>,
    /// The helper constants the program reads, and their block's bytes.
    helpers: Vec<HelperSlot>,
    helper_size: u32,
    /// The storage binding of each stream the program fetches itself, by its input's location.
    pulled: Vec<(u32, u32)>,
    /// The bindings of the textures the program reads as 2D arrays (an integer cube map it
    /// samples is one of its faces).
    layered: Vec<u32>,
    /// The kind of value each texture binding samples.
    sampled_kinds: Vec<(u32, naga::ScalarKind)>,
    /// The kind of value each input the program reads at a location is.
    input_kinds: Vec<(u32, naga::ScalarKind)>,
    /// A vertex program converted for the stage helper: its module, with its outputs.
    converted: Option<Converted>,
    /// An evaluation program's tessellator, which its control program is converted with.
    tessellator: Option<Tessellator>,
    /// The slow paths the program takes whenever it runs, counted at each use.
    slow_paths: Vec<SlowPath>,
    /// A fragment program forcing early depth and stencil tests: whether that differs from tests
    /// after it (it writes storage, may discard, or writes depth or the sample mask).
    early_tests: Option<bool>,
}

/// Deleted shader states whose conversions and pipelines a context keeps for one of equal content
/// made again: a program rebuilt in turn from a few shaders (as KHR's `vertex_ordering` does,
/// thousands of times) converts each once, and one making ever new shaders holds a bounded
/// number of the host's objects.
pub(crate) const KEPT_DELETED: usize = 64;

/// A program as it is converted: its content, and what it is converted for.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Conversion {
    shader: ShaderId,
    variant: Variant,
}

impl Conversion {
    pub(crate) fn of(shader: &Drawn, variant: &Variant) -> Conversion {
        Conversion {
            shader: shader.id(),
            variant: variant.clone(),
        }
    }
}

/// What a render program is found by: the program drawn first and the fragment program.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct ProgramKey {
    first: Conversion,
    fragment: Conversion,
}

/// What a tessellated draw's stage helper is found by: its programs, and whether it has a stream stage.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct TessellatedKey {
    vertex: Conversion,
    control: Conversion,
    evaluation: Conversion,
    geometry: Option<Conversion>,
    streams: bool,
}

impl TessellatedKey {
    /// Whether a program of content `id` is among its own.
    fn has(&self, id: ShaderId) -> bool {
        let own = [&self.vertex, &self.control, &self.evaluation];
        own.into_iter()
            .chain(&self.geometry)
            .any(|c| c.shader == id)
    }
}

/// What a vertex program's stage helper is found by: it, the geometry program after it, and whether it has a stream stage.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct StagedKey {
    vertex: Conversion,
    geometry: Option<Conversion>,
    streams: bool,
}

/// What the programs drawing a program's points as squares are found by: it, and the location their size and `gl_PointCoord` pass at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct SquaresKey {
    program: ShaderId,
    at: u32,
}

/// `gl_PointCoord` at a point's centre, as a point of one pixel reads it.
const POINT_CENTRE: f32 = 0.5;
/// The words of a point's square's uniform block (`Nir::point_square`).
const SQUARE_WORDS: usize = 4;
/// The size of a point of one pixel.
const ONE_PIXEL: f32 = 1.0;
/// Half a pixel, which a point's square's half side counts in.
const HALF_PIXEL: f32 = 0.5;
/// `gl_PointCoord`'s t growing with the rows, in a square's block; its negation falls.
const COORD_T_DOWN: f32 = 1.0;
/// The stages a draw through tessellation runs before a geometry program, in that order.
const TESSELLATED: &[Stage] = &[Stage::Vertex, Stage::TessControl, Stage::TessEvaluation];

/// The stream output declaration of a stage helper that only counts what a draw made.
fn counted_only() -> StreamOutput {
    StreamOutput {
        entries: Vec::new(),
        strides: [0; STREAM_BUFFERS],
    }
}

/// What a program is converted for beside its NIR: the position's transform (vertex programs) and
/// the swizzles of the views bound where it samples.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct Variant {
    transform: PositionTransform,
    /// The distances a program returns that it does not clip by, a bit each (the last program before the rasterizer).
    unclipped: u8,
    swizzles: Vec<TextureSwizzle>,
    /// How the fragment program it meets interpolates each input (vertex programs).
    interpolation: Vec<Interpolated>,
    /// The inputs the program fetches from their streams itself, by location, and their formats.
    pulled: Vec<(u32, VertexFormat)>,
    /// A vertex program the stage helper runs, every input fetched in it.
    streamed: bool,
    /// The kinds of the framebuffer's targets (fragment programs).
    targets: outputs::Targets,
    /// The samplers of the integer textures bound where it samples.
    nearest: Vec<NearestSampler>,
    /// The units whose border colour the program applies, a bit each (`BorderInShader`).
    border: u16,
    /// The units whose sampler's level-of-detail bias the program adds, a bit each
    /// (`LodBiasInShader`).
    lod_bias: u16,
    /// The blend constant's alpha given as the blend's second source (fragment programs).
    second_source: Option<u32>,
    /// The inputs of packed formats the interface lacks, by location, which the program unpacks
    /// from one word each (vertex programs).
    packed: Vec<(u32, Packed)>,
    /// The control points of a tessellation program's input patches.
    points_in: u32,
    /// The tessellator a control program's evaluation program declares.
    tessellator: Option<Tessellator>,
    /// The targets' samples, for a fragment program that reads where its samples are, its target's
    /// texels or writes `gl_SampleMask`, which one sample ignores; zero otherwise.
    samples: u32,
    /// The formats of the images bound where the program declares images without a format, by
    /// unit.
    image_formats: Vec<(u32, Format)>,
    /// The image units with nothing bound, a bit each, which the program reads zeros at.
    unbound_images: u64,
    /// The layers of the multisampled arrays bound where the program samples, by unit, which it
    /// reads a texture each.
    texture_layers: Vec<(u32, u32)>,
    /// Where the pass-through of a geometry program writing `gl_Layer` passes the layer it names
    /// (geometry programs, and fragment programs, which read their `gl_Layer` there; zero
    /// without one).
    named_layer: Option<u32>,
    /// Where a point's square passes `gl_PointCoord` (fragment programs, which read the centre's
    /// without one).
    point_coord: Option<u32>,
    /// The inputs of a fragment program the stage before writes nothing to, by location.
    unwritten: Vec<u32>,
    /// A fragment program's counting form, which a counted occlusion query draws again
    /// (`OcclusionCountReplay`).
    counting: bool,
}

impl Variant {
    /// What the textures, samplers and images `bound` has ask of a program: all a compute program's
    /// variant is.
    pub(crate) fn sampling<B: Gpu>(bound: &StageState<'_, B>) -> Variant {
        Variant {
            swizzles: swizzles(bound),
            nearest: nearest_samplers(bound),
            border: border_in_program(bound),
            lod_bias: lod_bias_in_program(bound),
            image_formats: image_formats(bound),
            unbound_images: bound.shader.map_or(0, |_| bound.without_image),
            texture_layers: texture_layers(bound),
            ..Variant::default()
        }
    }

    /// Whether the program rearranges what it samples.
    pub(crate) fn swizzled(&self) -> bool {
        !self.swizzles.is_empty()
    }

    /// The rewrites of what the program samples and stores, by the slots of `bindings`.
    fn rewrites(&self, bindings: &[ReflectedBinding]) -> Result<VariantKey, String> {
        Ok(VariantKey {
            border_in_shader: slots_of(bindings, SlotKind::Sampler, self.border)?,
            lod_bias: slots_of(bindings, SlotKind::Sampler, self.lod_bias)?,
            storage_formats: by_slot(bindings, SlotKind::Storage, &self.image_formats),
            texture_layers: by_slot(bindings, SlotKind::Texture, &self.texture_layers),
            ..VariantKey::default()
        })
    }
}

/// A value passed between stages at one location, and how it is interpolated.
type Interpolated = (u32, Option<naga::Interpolation>, Option<naga::Sampling>);

impl<B: Gpu> Programs<B> {
    /// `shader` converted for `variant`, converted now if it was not before.
    pub(crate) fn built_for(
        &mut self,
        backend: &mut B,
        shader: &Drawn,
        variant: &Variant,
    ) -> Result<&Built<B>, String> {
        let key = Conversion::of(shader, variant);
        let built = match self.built.entry(key) {
            Entry::Occupied(built) => built.into_mut(),
            Entry::Vacant(slot) => {
                let built = convert(backend, shader, variant)?;
                #[cfg(test)]
                made_for(slot.key());
                slot.insert(built)
            }
        };
        for &path in &built.slow_paths {
            backend.record_slow_path(path);
        }
        Ok(built)
    }
}

/// The programs and blocks made so far, by what they were made from.
pub struct Programs<B: Gpu> {
    built: HashMap<Conversion, Built<B>>,
    programs: HashMap<ProgramKey, B::Program>,
    pub(crate) compute: HashMap<Conversion, B::Program>,
    /// The stage helpers of vertex programs and the geometry programs after them.
    staged: HashMap<StagedKey, Staged<B>>,
    /// The stage helpers of vertex programs and the tessellation and geometry programs after them.
    tessellated: HashMap<TessellatedKey, Staged<B>>,
    /// The programs drawing a program's points as squares; `None` for one whose every point is a pixel.
    squares: HashMap<SquaresKey, Option<Box<Squares>>>,
    deleted: Deleted,
}

/// Deleted shader states whose objects a context keeps, the longest deleted first.
#[derive(Default)]
struct Deleted(VecDeque<ShaderId>);

impl Deleted {
    /// Notes content `id` deleted, no state of it left live; gives the contents past
    /// [`KEPT_DELETED`] whose objects go, those that no live state has.
    fn note(&mut self, id: ShaderId, live: impl Fn(&ShaderId) -> bool) -> Vec<ShaderId> {
        self.0.retain(|d| *d != id);
        self.0.push_back(id);
        let past = self.0.len().saturating_sub(KEPT_DELETED);
        self.0.drain(..past).filter(|d| !live(d)).collect()
    }
}

/// A vertex or evaluation program's points drawn as squares (`PointsAsQuads`): the geometry
/// program making them, after that program or its copy that also writes its point size at a
/// location.
struct Squares {
    before: Option<Rc<MadeShader>>,
    /// `None` for a program whose squares are not built, refused only where its points are wide.
    geometry: Option<Rc<MadeShader>>,
}

/// A vertex program and the geometry program after it run by the stage helper, and the vertex
/// layout a geometry program's output is drawn with.
struct Staged<B: Gpu> {
    stages: Stages<B>,
    layout: Option<B::VertexLayout>,
    /// Indices made on the host, and the buffer's bytes, grown as draws need.
    indices: Option<(B::Buffer, u64)>,
}

impl<B: Gpu> Staged<B> {
    /// The helper `stages`, whose output is drawn with the vertices `desc` lays out.
    fn new(
        backend: &mut B,
        stages: Stages<B>,
        desc: Option<VertexLayoutDesc>,
    ) -> Result<Self, String> {
        let layout = match desc.map(|desc| backend.create_vertex_layout(&desc)) {
            Some(Err(e)) => {
                stages.destroy(backend);
                return Err(format!("the stage helper's vertices: {e:?}"));
            }
            Some(Ok(layout)) => Some(layout),
            None => None,
        };
        Ok(Staged {
            stages,
            layout,
            indices: None,
        })
    }

    fn destroy(self, backend: &mut B) {
        self.stages.destroy(backend);
        if let Some(layout) = self.layout {
            backend.destroy(Object::VertexLayout(layout));
        }
        if let Some((buffer, _)) = self.indices {
            backend.destroy(Object::Buffer(buffer));
        }
    }

    /// Writes `bytes` at the start of the host's index buffer, grown to hold them; earlier work
    /// still reads the bytes it was recorded with.
    fn write_indices(&mut self, backend: &mut B, bytes: &[u8]) -> Result<(), String> {
        let size = (bytes.len() as u64).next_multiple_of(STORAGE_WORD);
        if self.indices.as_ref().is_none_or(|&(_, held)| held < size) {
            if let Some((old, _)) = self.indices.take() {
                backend.destroy(Object::Buffer(old));
            }
            let buffer = backend
                .create_buffer(&BufferDesc {
                    size,
                    usage: BufferUsage::INDEX | BufferUsage::STORAGE | BufferUsage::COPY_DST,
                    intent: MapIntent::Often,
                })
                .map_err(|e| format!("{e:?}"))?;
            self.indices = Some((buffer, size));
        }
        let (buffer, _) = self.indices.as_ref().ok_or("the helper's indices")?;
        backend.write_buffer(buffer, 0, bytes, WriteMode::Discard);
        Ok(())
    }
}

impl<B: Gpu> Default for Programs<B> {
    fn default() -> Self {
        Programs {
            built: HashMap::new(),
            programs: HashMap::new(),
            compute: HashMap::new(),
            staged: HashMap::new(),
            tessellated: HashMap::new(),
            squares: HashMap::new(),
            deleted: Deleted::default(),
        }
    }
}

impl<B: Gpu> Programs<B> {
    /// Shader states Mesa deleted, none of equal content left live: what was made of each is kept
    /// for one made again, and what was made of the longest deleted beyond [`KEPT_DELETED`] whose
    /// content no live state has is dropped.
    pub fn deleted(&mut self, backend: &mut B, live: &Live, ids: Vec<ShaderId>) {
        for id in ids {
            for gone in self.deleted.note(id, |d| live.has(d)) {
                self.forget(backend, gone);
            }
        }
    }

    /// Whether some program's points are drawn as squares by a program of content `id`.
    fn makes_squares(&self, id: ShaderId) -> bool {
        let squares = self.squares.values().flatten();
        let made = squares.flat_map(|s| [&s.geometry, &s.before]);
        made.flatten().any(|made| made.id == id)
    }

    /// Drops everything made from shader states of one content.
    fn forget(&mut self, backend: &mut B, id: ShaderId) {
        let squares: Vec<_> = self
            .squares
            .keys()
            .filter(|k| k.program == id)
            .copied()
            .collect();
        for key in squares {
            let Some(squares) = self.squares.remove(&key).flatten() else {
                continue;
            };
            for made in [squares.geometry, squares.before].into_iter().flatten() {
                // Another program's points may be drawn by one of the same content.
                if !self.makes_squares(made.id) {
                    self.forget(backend, made.id);
                }
            }
        }
        let built: Vec<_> = self
            .built
            .keys()
            .filter(|k| k.shader == id)
            .cloned()
            .collect();
        for key in built {
            if let Some(shader) = self.built.remove(&key).and_then(|b| b.shader) {
                backend.destroy(Object::Shader(shader));
            }
        }
        let programs: Vec<_> = self
            .programs
            .keys()
            .filter(|k| [&k.first, &k.fragment].iter().any(|c| c.shader == id))
            .cloned()
            .collect();
        for key in programs {
            if let Some(p) = self.programs.remove(&key) {
                backend.destroy(Object::Program(p));
            }
        }
        let compute: Vec<_> = self
            .compute
            .keys()
            .filter(|k| k.shader == id)
            .cloned()
            .collect();
        for key in compute {
            if let Some(p) = self.compute.remove(&key) {
                backend.destroy(Object::Program(p));
            }
        }
        let staged: Vec<_> = self
            .staged
            .keys()
            .filter(|k| {
                [&k.vertex]
                    .into_iter()
                    .chain(&k.geometry)
                    .any(|c| c.shader == id)
            })
            .cloned()
            .collect();
        for key in staged {
            if let Some(staged) = self.staged.remove(&key) {
                staged.destroy(backend);
            }
        }
        let tessellated: Vec<_> = self
            .tessellated
            .keys()
            .filter(|k| k.has(id))
            .cloned()
            .collect();
        for key in tessellated {
            if let Some(staged) = self.tessellated.remove(&key) {
                staged.destroy(backend);
            }
        }
    }

    /// Gives every object back, with the context.
    pub fn release(&mut self, backend: &mut B, retired: &Retired<B>) {
        for shader in self.built.drain().filter_map(|(_, b)| b.shader) {
            retire(retired, Object::Shader(shader));
        }
        for (_, p) in self.programs.drain() {
            retire(retired, Object::Program(p));
        }
        for (_, p) in self.compute.drain() {
            retire(retired, Object::Program(p));
        }
        let tessellated = self.tessellated.drain().map(|(_, staged)| staged);
        for staged in self
            .staged
            .drain()
            .map(|(_, staged)| staged)
            .chain(tessellated)
        {
            staged.destroy(backend);
        }
    }
}

/// The bytes of each uniform block a converted program declares in its stage's `set`, by binding.
fn uniform_sizes(module: &naga::Module, set: u32) -> HashMap<u32, u32> {
    module
        .global_variables
        .iter()
        .filter(|(_, g)| g.space == naga::AddressSpace::Uniform)
        .filter_map(|(_, g)| {
            let binding = g.binding.as_ref().filter(|b| b.group == set)?;
            Some((
                binding.binding,
                module.types[g.ty].inner.size(module.to_ctx()),
            ))
        })
        .collect()
}

/// The bindings of the storage a converted program declares in its stage's `set` to write.
fn written_storage(module: &naga::Module, set: u32) -> Vec<u32> {
    module
        .global_variables
        .iter()
        .filter_map(|(_, g)| {
            let access = match (g.space, &module.types[g.ty].inner) {
                (naga::AddressSpace::Storage { access }, _) => access,
                (
                    _,
                    naga::TypeInner::Image {
                        class: naga::ImageClass::Storage { access, .. },
                        ..
                    },
                ) => *access,
                _ => return None,
            };
            let binding = g.binding.as_ref().filter(|b| b.group == set)?;
            access
                .contains(naga::StorageAccess::STORE)
                .then_some(binding.binding)
        })
        .collect()
}

/// How the fragment program interpolates each input, as the interface names it, where not as
/// perspective at the pixel's centre.
fn output_interpolation(inputs: &[Interpolated]) -> Vec<(u32, Interpolation)> {
    use naga::Interpolation as I;
    use naga::Sampling as S;
    inputs
        .iter()
        .filter_map(|&(location, interpolation, sampling)| {
            let linear = interpolation == Some(I::Linear);
            let named = match (interpolation, sampling) {
                (Some(I::Flat), _) => Interpolation::Flat,
                (_, Some(S::Centroid)) if linear => Interpolation::LinearCentroid,
                (_, Some(S::Sample)) if linear => Interpolation::LinearSample,
                _ if linear => Interpolation::Linear,
                (_, Some(S::Centroid)) => Interpolation::PerspectiveCentroid,
                (_, Some(S::Sample)) => Interpolation::PerspectiveSample,
                _ => return None,
            };
            Some((location, named))
        })
        .collect()
}

/// Whether a program reads values interpolated flat, taken from the provoking vertex.
fn flat_inputs(inputs: &[Interpolated]) -> bool {
    inputs
        .iter()
        .any(|&(_, interpolation, _)| interpolation == Some(naga::Interpolation::Flat))
}

/// The locations a program writes.
fn written_locations(module: &naga::Module) -> Vec<u32> {
    let at_locations = |v: &StageValue| v.system.is_none();
    let outputs = stream::outputs(module).into_iter();
    outputs.filter(at_locations).map(|v| v.location).collect()
}

/// How an entry point interpolates each input it reads at a location.
fn input_interpolation(module: &naga::Module) -> Vec<Interpolated> {
    // The route gives each input as an argument of its own.
    let entries = module.entry_points.iter();
    entries
        .flat_map(|entry| &entry.function.arguments)
        .filter_map(|argument| match argument.binding {
            Some(naga::Binding::Location {
                location,
                interpolation,
                sampling,
                ..
            }) => Some((location, interpolation, sampling)),
            _ => None,
        })
        .collect()
}

/// The scalar kind of each input of a module's entry point at a location.
fn input_kinds(module: &naga::Module) -> Vec<(u32, naga::ScalarKind)> {
    let mut found = Vec::new();
    for entry in &module.entry_points {
        for argument in &entry.function.arguments {
            if let Some(naga::Binding::Location { location, .. }) = argument.binding
                && let Some(scalar) = module.types[argument.ty].inner.scalar()
            {
                found.push((location, scalar.kind));
            }
        }
    }
    found
}

/// The kind of value a vertex format holds as a program reads it.
fn vertex_kind(format: VertexFormat) -> naga::ScalarKind {
    use VertexFormat::*;
    match format {
        Uint8x1 | Uint8x2 | Uint8x3 | Uint8x4 | Uint16x1 | Uint16x2 | Uint16x3 | Uint16x4
        | Uint32x1 | Uint32x2 | Uint32x3 | Uint32x4 | Uint10_10_10_2 => naga::ScalarKind::Uint,
        Sint8x1 | Sint8x2 | Sint8x3 | Sint8x4 | Sint16x1 | Sint16x2 | Sint16x3 | Sint16x4
        | Sint32x1 | Sint32x2 | Sint32x3 | Sint32x4 => naga::ScalarKind::Sint,
        _ => naga::ScalarKind::Float,
    }
}

/// `vertex` with each input whose stream holds another kind of value than the program reads
/// fetched in the program, which keeps its bits as the declared kind (OpenGL leaves what such a
/// program reads undefined; the host refuses the pipeline).
fn fit_input_kinds<B: Gpu>(
    programs: &mut Programs<B>,
    backend: &mut B,
    shader: &Drawn,
    vertex: Variant,
    elements: &Elements<B>,
) -> Result<Variant, String> {
    // An input the program fetches already is none of the converted program's.
    let built = programs.built_for(backend, shader, &vertex)?;
    let mismatched: Vec<(u32, VertexFormat)> = built
        .input_kinds
        .iter()
        .filter_map(|&(location, kind)| {
            let format = elements.format(location)?;
            (vertex_kind(format) != kind).then_some((location, format))
        })
        .collect();
    if mismatched.is_empty() {
        return Ok(vertex);
    }
    backend.record_slow_path(SlowPath::VertexPulledInShader);
    let pulled = [vertex.pulled.clone(), mismatched].concat();
    Ok(Variant { pulled, ..vertex })
}

/// A vertex program's outputs interpolated as the fragment program's inputs at the same
/// locations: the host requires the two to agree, where OpenGL's fragment stage alone decides.
fn meet_inputs(module: &mut naga::Module, inputs: &[Interpolated]) {
    let meet = |binding: &mut Option<naga::Binding>| {
        if let Some(naga::Binding::Location {
            location,
            interpolation,
            sampling,
            ..
        }) = binding
            && let Some(&(_, i, s)) = inputs.iter().find(|&&(at, ..)| at == *location)
        {
            (*interpolation, *sampling) = (i, s);
        }
    };
    let types = &mut module.types;
    for entry in &mut module.entry_points {
        let Some(result) = &mut entry.function.result else {
            continue;
        };
        // A result that is no structure is the position alone.
        let old = &types[result.ty];
        if let naga::TypeInner::Struct { members, span } = &old.inner {
            let mut members = members.clone();
            members.iter_mut().for_each(|m| meet(&mut m.binding));
            let new = naga::Type {
                name: old.name.clone(),
                inner: naga::TypeInner::Struct {
                    members,
                    span: *span,
                },
            };
            if types.get(&new).is_none() {
                types.replace(result.ty, new);
            }
        }
    }
}

/// The units of `units` (a bit each) as the slots of `kind` the program binds them at, a bit each,
/// as the variant names them.
fn slots_of(bindings: &[ReflectedBinding], kind: SlotKind, units: u16) -> Result<u16, String> {
    let mut slots = 0;
    for b in bindings
        .iter()
        .filter(|b| b.kind == kind && b.added.is_none())
    {
        for i in 0..b.count {
            let unit = b.register + i;
            if unit >= u16::BITS || units & (1 << unit) == 0 {
                continue;
            }
            let slot = (b.binding - SLOT_KINDS[b.kind as usize].first_binding) + i;
            if slot >= u16::BITS {
                return refused(format_args!("a border colour at a slot past the variant's"));
            }
            slots |= 1 << slot;
        }
    }
    Ok(slots)
}

/// The unit bound at a slot of `kind` the program binds, whose arrays are split ([`elements`]).
fn unit_of(bindings: &[ReflectedBinding], kind: SlotKind, slot: u32) -> Option<u32> {
    let binding = SLOT_KINDS[kind as usize].first_binding + slot;
    bindings
        .iter()
        .find(|b| b.added.is_none() && b.binding == binding)
        .map(|b| b.register)
}

/// A program's outputs and inputs fitted to the stages and targets it meets.
fn fit_stages(module: &mut naga::Module, variant: &Variant) -> Result<(), String> {
    meet_inputs(module, &variant.interpolation);
    outputs::fit(module, &variant.targets);
    if let Some(alpha) = variant.second_source {
        outputs::second_source(module, alpha)?;
    }
    read_named_layer(module, variant.named_layer);
    read_point_coord(module, variant.point_coord);
    read_unwritten(module, &variant.unwritten);
    crate::position::unclipped(module, variant.unclipped);
    Ok(())
}

/// Gives a program `value` (of its type, made in `module`) in place of the input `is` tells.
fn read_instead(
    module: &mut naga::Module,
    is: impl Fn(&naga::Binding) -> bool,
    value: impl FnOnce(&mut naga::Module, naga::Handle<naga::Type>) -> naga::Expression,
) {
    let mut arguments = match module.entry_points.first() {
        Some(entry) => entry.function.arguments.iter(),
        None => return,
    };
    let Some(index) = arguments.position(|a| a.binding.as_ref().is_some_and(&is)) else {
        return;
    };
    let ty = module.entry_points[0].function.arguments.remove(index).ty;
    let value = value(module, ty);
    let index = index as u32;
    for (_, e) in module.entry_points[0].function.expressions.iter_mut() {
        match e {
            naga::Expression::FunctionArgument(i) if *i == index => *e = value.clone(),
            naga::Expression::FunctionArgument(i) if *i > index => *i -= 1,
            _ => {}
        }
    }
}

/// Reads the input the route left at `from` at the location `to`, where the stage before passes it.
fn read_at(module: &mut naga::Module, from: u32, to: u32) {
    let arguments = module.entry_points.iter_mut();
    for a in arguments.flat_map(|entry| &mut entry.function.arguments) {
        if let Some(naga::Binding::Location { location, .. }) = &mut a.binding
            && *location == from
        {
            *location = to;
        }
    }
}

/// Whether a binding is of `location`.
fn is_at(binding: &naga::Binding, at: u32) -> bool {
    matches!(binding, naga::Binding::Location { location, .. } if *location == at)
}

/// A fragment program's `gl_PointCoord` (the route's input at `POINT_COORD_INPUT`) read where a
/// point's square passes it, at `at`; the centre's, as a point of one pixel has, without one.
fn read_point_coord(module: &mut naga::Module, at: Option<u32>) {
    let input = wcontainers_nir::direct::POINT_COORD_INPUT;
    if let Some(at) = at {
        return read_at(module, input, at);
    }
    read_instead(
        module,
        |b| is_at(b, input),
        |module, ty| {
            let mut constant = |e| module.global_expressions.append(e, naga::Span::UNDEFINED);
            let centre = constant(naga::Expression::Literal(naga::Literal::F32(POINT_CENTRE)));
            let init = constant(naga::Expression::Compose {
                ty,
                components: vec![centre; naga::VectorSize::Bi as usize],
            });
            let constant = naga::Constant {
                name: None,
                ty,
                init,
            };
            let constant = module.constants.append(constant, naga::Span::UNDEFINED);
            naga::Expression::Constant(constant)
        },
    );
}

/// A fragment program's `gl_Layer` (the route's input at `NAMED_LAYER_INPUT`) read where the
/// geometry program's pass-through passes the layer it names, at `at`; zero, as OpenGL reads it,
/// where no earlier stage names one.
fn read_named_layer(module: &mut naga::Module, at: Option<u32>) {
    let input = wcontainers_nir::direct::NAMED_LAYER_INPUT;
    match at {
        Some(at) => read_at(module, input, at),
        None => read_instead(
            module,
            |b| is_at(b, input),
            |_, ty| naga::Expression::ZeroValue(ty),
        ),
    }
}

/// A fragment program's inputs at `locations`, which the stage before writes nothing to (programs
/// compiled apart need not agree, and OpenGL leaves such an input open), read as zeros: the host
/// takes no such program.
fn read_unwritten(module: &mut naga::Module, locations: &[u32]) {
    for &at in locations {
        read_instead(
            module,
            |b| is_at(b, at),
            |_, ty| naga::Expression::ZeroValue(ty),
        );
    }
}

/// The key of the module a program of content `program` is converted into for `variant`: a back end keeps
/// what it makes of a module by its key, so two that differ in anything have two.
fn module_key(program: ShaderId, variant: &Variant) -> ShaderId {
    let mut own = blake3::Hasher::new();
    own.update(&program)
        .update(format!("{variant:?}").as_bytes());
    *own.finalize().as_bytes()
}

/// One stage's program through the NIR route, for `variant`.
fn convert<B: Gpu>(backend: &mut B, shader: &Drawn, variant: &Variant) -> Result<Built<B>, String> {
    // A geometry program writes its records' position as written; its pass-through transforms it.
    let transform = match shader.stage() {
        Stage::Geometry => RECORDED,
        _ => variant.transform,
    };
    let settings = DrawSettings {
        transform,
        key_transform: transform,
        fixed_point_size: !backend.caps().features.contains(Features::POINT_SIZE),
        fetch_unit: FETCHED_UNIT,
        fetch_multisampled: variant.samples > 1,
        samples: variant.samples,
    };
    let flattened = shader
        .variant(&settings, &variant.swizzles, &variant.nearest)
        .and_then(|made| made.flatten(variant.points_in))
        .map_err(|e| e.to_string())?;
    let stage = shader.stage().nir();
    let set = wcontainers_nir::bind::stage_set(stage.shader_stage());
    let Flattened {
        flat,
        key,
        bindings,
    } = flattened;
    let (key, bindings) = (
        module_key(key, variant),
        bound_images(bindings, variant.unbound_images),
    );
    match shader.stage() {
        Stage::Geometry => return convert_geometry(backend, flat, bindings, variant, &key),
        Stage::TessControl => return convert_control(flat, bindings, variant, &key),
        Stage::TessEvaluation => {
            return convert_evaluation(backend, flat, bindings, variant, &key);
        }
        Stage::Vertex | Stage::Fragment | Stage::Compute => {}
    }
    let rewrites = VariantKey {
        flags: if variant.counting {
            VariantFlags::COUNTING
        } else {
            VariantFlags::empty()
        },
        pulled: variant.pulled.clone(),
        ..variant.rewrites(&bindings)?
    };
    let mut routed = wcontainers_nir::direct::route(flat).map_err(|e| e.to_string())?;
    fit_stages(&mut routed.module, variant)?;
    crate::packed::unpack_inputs(&mut routed.module, &variant.packed)?;
    let (module, bindings, helpers, helper_size, slow_paths, early_tests) = if rewrites
        == VariantKey::default()
        && variant.unbound_images == 0
        && routed.helpers.is_empty()
        && routed.typed.buffers.is_empty()
        && routed.rewrites == wcontainers_nir::direct::Rewrites::default()
        && !forces_early_tests(&routed.module)
        && !binds_arrays(&routed.module)
    {
        let slow_paths = std::mem::take(&mut routed.slow_paths);
        let module = wcontainers_nir::direct::plain(routed).map_err(|e| e.to_string())?;
        let info = wcontainers_nir::valid::validate(&module).map_err(|e| e.to_string())?;
        let entry_point = module
            .entry_points
            .first()
            .map(|e| e.name.clone())
            .ok_or("no entry point")?;
        (
            ShaderModule {
                module,
                info,
                entry_point,
                stage: stage.shader_stage(),
                key,
            },
            bindings,
            Vec::new(),
            0,
            slow_paths,
            None,
        )
    } else {
        let (module, reflection) =
            wcontainers_nir::direct::rewrite(routed, bindings, &rewrites, &key)
                .map_err(|e| e.to_string())?;
        let early_tests = match reflection.extras {
            StageExtras::Pixel {
                early_tests: true,
                side_effects,
                discards,
                ..
            } => Some(side_effects || discards || writes_depth_or_mask(&module.module)),
            _ => None,
        };
        (
            module,
            elements(reflection.bindings),
            reflection.helpers,
            reflection.helper_size,
            reflection.slow_paths,
            early_tests,
        )
    };
    let converted = variant.streamed.then(|| Converted {
        modules: vec![module.clone()],
        reflection: Reflection {
            stage: SourceStage::Vertex,
            inputs: Vec::new(),
            outputs: stream::outputs(&module.module),
            // The stage helper binds what is kept beside it.
            bindings: Vec::new(),
            helpers: Vec::new(),
            helper_size: 0,
            sampled_pairs: Vec::new(),
            extras: StageExtras::None,
            slow_paths: Vec::new(),
        },
    });
    let uniform_sizes = uniform_sizes(&module.module, set);
    let written = written_storage(&module.module, set);
    let layered = layered_textures(&module.module);
    let sampled = sampled_kinds(&module.module);
    let input_kinds = input_kinds(&module.module);
    let inputs = input_interpolation(&module.module);
    let outputs = written_locations(&module.module);
    let pulled = bindings
        .iter()
        .filter_map(|b| match b.added {
            Some(AddedBinding::PulledStream(location)) => Some((b.binding, location)),
            _ => None,
        })
        .collect();
    let shader = backend
        .create_shader(&module)
        .map_err(|e| format!("{e:?}"))?;
    Ok(Built {
        shader: Some(shader),
        bindings,
        uniform_sizes,
        written,
        inputs,
        outputs,
        helpers,
        helper_size,
        pulled,
        layered,
        sampled_kinds: sampled,
        input_kinds,
        converted,
        tessellator: None,
        slow_paths,
        early_tests,
    })
}

/// A program converted for the stage helper in the forms the helper runs (or draws, of an evaluation
/// program), binding its resources in `set`; `shader` is what a draw of what the helper
/// made runs, which writes the locations `outputs`.
fn staged<B: Gpu>(
    shader: Option<B::Shader>,
    outputs: Vec<u32>,
    mut converted: Converted,
    set: u32,
    tessellator: Option<Tessellator>,
) -> Result<Built<B>, String> {
    // The shaders crate's staged forms split every array of resources as its rewrite does.
    let reflection = &mut converted.reflection;
    reflection.bindings = elements(std::mem::take(&mut reflection.bindings));
    let reflection = reflection.clone();
    // Each form declares what the program reads.
    let form = converted
        .modules
        .first()
        .ok_or("a program without its form")?;
    let form = &form.module;
    Ok(Built {
        shader,
        uniform_sizes: uniform_sizes(form, set),
        written: written_storage(form, set),
        layered: layered_textures(form),
        sampled_kinds: sampled_kinds(form),
        bindings: reflection.bindings,
        inputs: Vec::new(),
        outputs,
        helpers: reflection.helpers,
        helper_size: reflection.helper_size,
        pulled: Vec::new(),
        input_kinds: Vec::new(),
        slow_paths: reflection.slow_paths,
        converted: Some(converted),
        tessellator,
        early_tests: None,
    })
}

/// A geometry program through route B in the stage helper's forms: its compute form, which each
/// draw's stage helper is made from, and the pass-through vertex program the draw of its output
/// runs, made here. Its outputs are written as the fragment program interpolates them.
fn convert_geometry<B: Gpu>(
    backend: &mut B,
    flat: Flat,
    bindings: Vec<ReflectedBinding>,
    variant: &Variant,
    key: &[u8; wcontainers_shaders::cache::KEY_BYTES],
) -> Result<Built<B>, String> {
    // A program naming layers passes the layer named on after its outputs, and its pass-through
    // keeps a primitive naming a layer past the framebuffer's in the run of layer 0.
    let (flags, linked) = match variant.named_layer {
        Some(location) => (
            VariantFlags::LAYER_FROM_STAGE,
            LinkedValues {
                location,
                clip_distances: 0,
            },
        ),
        None => Default::default(),
    };
    let rewrites = VariantKey {
        flags,
        linked,
        output_interpolation: output_interpolation(&variant.interpolation),
        ..variant.rewrites(&bindings)?
    };
    let routed = wcontainers_nir::direct::route(flat).map_err(|e| e.to_string())?;
    let mut converted = wcontainers_nir::direct::geometry(routed, bindings, &rewrites, key)
        .map_err(|e| e.to_string())?;
    stream::name_outputs(&mut converted.reflection.outputs);
    let mut drawn = converted
        .modules
        .get(PASSTHROUGH_MODULE)
        .ok_or("a geometry program without its pass-through")?
        .clone();
    crate::position::transform(&mut drawn.module, drawn_from_records(variant.transform))?;
    crate::position::unclipped(&mut drawn.module, variant.unclipped);
    drawn.info = wcontainers_nir::valid::validate(&drawn.module).map_err(|e| e.to_string())?;
    let shader = backend
        .create_shader(&drawn)
        .map_err(|e| format!("{e:?}"))?;
    let set = wcontainers_nir::bind::stage_set(ShaderStage::Compute);
    staged(
        Some(shader),
        written_locations(&drawn.module),
        converted,
        set,
        None,
    )
}

/// A tessellation control program through route B in the stage helper's compute form, for input
/// patches of `variant.points_in` control points and its evaluation program's tessellator.
fn convert_control<B: Gpu>(
    flat: Flat,
    bindings: Vec<ReflectedBinding>,
    variant: &Variant,
    key: &[u8; wcontainers_shaders::cache::KEY_BYTES],
) -> Result<Built<B>, String> {
    let tessellator = variant
        .tessellator
        .ok_or("a control program without its evaluation program's tessellator")?;
    let rewrites = variant.rewrites(&bindings)?;
    let routed = wcontainers_nir::direct::route(flat).map_err(|e| e.to_string())?;
    let converted = wcontainers_nir::direct::hull(routed, bindings, tessellator, &rewrites, key)
        .map_err(|e| e.to_string())?;
    let set = wcontainers_nir::bind::stage_set(ShaderStage::Compute);
    staged(None, Vec::new(), converted, set, None)
}

/// A tessellation evaluation program through route B in the vertex form that draws the
/// tessellated points, for patches of `variant.points_in` control points, its outputs written as
/// the fragment program interpolates them; with the tessellator it declares.
fn convert_evaluation<B: Gpu>(
    backend: &mut B,
    flat: Flat,
    bindings: Vec<ReflectedBinding>,
    variant: &Variant,
    key: &[u8; wcontainers_shaders::cache::KEY_BYTES],
) -> Result<Built<B>, String> {
    let rewrites = variant.rewrites(&bindings)?;
    let routed = wcontainers_nir::direct::route(flat).map_err(|e| e.to_string())?;
    let tessellator = routed
        .tessellator
        .ok_or("an evaluation program without a tessellator")?;
    let mut converted = wcontainers_nir::direct::domain(routed, bindings, &rewrites, key)
        .map_err(|e| e.to_string())?;
    // Its outputs, which the shaders crate keeps as given, are its vertex form's, as a vertex
    // program's are; they are interpolated as the fragment program's inputs, as a vertex
    // program's are (Mesa's linker may pack an integer value flat into a float one).
    let drawn = converted
        .modules
        .first_mut()
        .ok_or("an evaluation program without its vertex form")?;
    meet_inputs(&mut drawn.module, &variant.interpolation);
    crate::position::unclipped(&mut drawn.module, variant.unclipped);
    drawn.info = wcontainers_nir::valid::validate(&drawn.module).map_err(|e| e.to_string())?;
    converted.reflection.outputs = stream::outputs(&drawn.module);
    let shader = backend.create_shader(drawn).map_err(|e| format!("{e:?}"))?;
    let set = wcontainers_nir::bind::stage_set(ShaderStage::Vertex);
    let outputs = written_locations(&drawn.module);
    staged(Some(shader), outputs, converted, set, Some(tessellator))
}

/// Whether a draw's forced early tests can give another result than tests after the program: a
/// depth or stencil test is made on an attached target and the program's results depend on when
/// it runs (`forced`, [`Built::early_tests`]). Elsewhere both orders draw alike.
fn early_tests_matter(forced: Option<bool>, attached: bool, tested: bool) -> bool {
    forced == Some(true) && attached && tested
}

/// Whether a fragment program forces early depth and stencil tests, which the shaders crate's
/// rewrite moves into its pixel extras.
fn forces_early_tests(module: &naga::Module) -> bool {
    module
        .entry_points
        .iter()
        .any(|ep| ep.early_depth_test == Some(naga::EarlyDepthTest::Force))
}

/// Whether a fragment program writes its depth or sample mask.
fn writes_depth_or_mask(module: &naga::Module) -> bool {
    let written = |b: &Option<naga::Binding>| {
        matches!(
            b,
            Some(naga::Binding::BuiltIn(
                naga::BuiltIn::FragDepth | naga::BuiltIn::SampleMask
            ))
        )
    };
    module.entry_points.iter().any(|ep| {
        let result = ep
            .function
            .result
            .as_ref()
            .map(|r| &module.types[r.ty].inner);
        matches!(result, Some(naga::TypeInner::Struct { members, .. })
            if members.iter().any(|m| written(&m.binding)))
    })
}

/// The bindings of a program's sampled 2D array textures.
fn layered_textures(module: &naga::Module) -> Vec<u32> {
    module
        .global_variables
        .iter()
        .filter(|(_, g)| {
            matches!(
                module.types[g.ty].inner,
                naga::TypeInner::Image {
                    dim: naga::ImageDimension::D2,
                    arrayed: true,
                    class: naga::ImageClass::Sampled { .. },
                }
            )
        })
        .filter_map(|(_, g)| Some(g.binding.as_ref()?.binding))
        .collect()
}

/// The kind of value each sampled texture binding of a module reads.
fn sampled_kinds(module: &naga::Module) -> Vec<(u32, naga::ScalarKind)> {
    module
        .global_variables
        .iter()
        .filter_map(|(_, g)| match module.types[g.ty].inner {
            naga::TypeInner::Image {
                class: naga::ImageClass::Sampled { kind, .. },
                ..
            } => Some((g.binding.as_ref()?.binding, kind)),
            _ => None,
        })
        .collect()
}

/// The interface's topology of a Gallium primitive; none for a primitive with adjacency, which
/// only a geometry program takes, or one the screen does not report.
fn topology(mode: mesa_prim) -> Option<Topology> {
    Some(match mode {
        MESA_PRIM_POINTS => Topology::PointList,
        MESA_PRIM_LINES => Topology::LineList,
        MESA_PRIM_LINE_STRIP => Topology::LineStrip,
        MESA_PRIM_LINE_LOOP => Topology::LineLoop,
        MESA_PRIM_TRIANGLES => Topology::TriangleList,
        MESA_PRIM_TRIANGLE_STRIP => Topology::TriangleStrip,
        MESA_PRIM_TRIANGLE_FAN => Topology::TriangleFan,
        _ => return None,
    })
}

/// The interface's topology of a primitive with adjacency drawn without a geometry program: its
/// list without the adjacent vertices, as OpenGL draws it.
fn without_adjacency(mode: mesa_prim) -> Option<Topology> {
    Some(match mode {
        MESA_PRIM_LINES_ADJACENCY | MESA_PRIM_LINE_STRIP_ADJACENCY => Topology::LineList,
        MESA_PRIM_TRIANGLES_ADJACENCY | MESA_PRIM_TRIANGLE_STRIP_ADJACENCY => {
            Topology::TriangleList
        }
        _ => return None,
    })
}

/// The primitive a geometry program takes for a draw of `mode`.
fn assembled(mode: mesa_prim) -> Option<Assembled> {
    Some(match mode {
        MESA_PRIM_POINTS => Assembled::Points,
        MESA_PRIM_LINES | MESA_PRIM_LINE_STRIP | MESA_PRIM_LINE_LOOP => Assembled::Lines,
        MESA_PRIM_TRIANGLES | MESA_PRIM_TRIANGLE_STRIP | MESA_PRIM_TRIANGLE_FAN => {
            Assembled::Triangles
        }
        MESA_PRIM_LINES_ADJACENCY | MESA_PRIM_LINE_STRIP_ADJACENCY => Assembled::LinesAdjacency,
        MESA_PRIM_TRIANGLES_ADJACENCY | MESA_PRIM_TRIANGLE_STRIP_ADJACENCY => {
            Assembled::TrianglesAdjacency
        }
        _ => return None,
    })
}

/// The interface's viewport of Gallium's, and how the vertex program meets it: the NIR route
/// takes a program's clip space as Vulkan's, whose viewport maps y downwards in the rows, as a
/// Gallium viewport with a positive y scale does, so a negative scale negates y in the program
/// first; depth from OpenGL's -1..1 moves to the host's 0..1 in the program, and a range whose
/// near value is the larger is drawn reversed.
fn viewport(v: &ViewportState, minus_one: bool) -> (Viewport, PositionTransform) {
    let [sx, sy, sz] = v.scale;
    let [tx, ty, tz] = v.translate;
    // OpenGL clamps its depth range to the host's; only Mesa's blitter maps -1..1 to itself, for
    // depths it gives at zero or above, which the zero-to-one reading draws alike.
    let host_range = 0.0..=1.0;
    let minus_one = minus_one && host_range.contains(&(tz - sz)) && host_range.contains(&(tz + sz));
    let (near, far) = if minus_one {
        (tz - sz, tz + sz)
    } else {
        (tz, tz + sz)
    };
    let reverse_z = near > far;
    let (min, max) = if reverse_z { (far, near) } else { (near, far) };
    (
        Viewport {
            x: (tx - sx.abs()).to_bits(),
            y: (ty - sy.abs()).to_bits(),
            width: (2.0 * sx.abs()).to_bits(),
            height: (2.0 * sy.abs()).to_bits(),
            min_depth: min.to_bits(),
            max_depth: max.to_bits(),
        },
        PositionTransform {
            flip_y: sy < 0.0,
            half_z: minus_one,
            reverse_z,
        },
    )
}

/// The colour factors of a blend block, source and destination, and its alpha factors.
type Factors<'a> = (Vec<&'a mut BlendFactor>, Vec<&'a mut BlendFactor>);

fn factors(desc: &mut BlendDesc) -> Factors<'_> {
    let mut colour = Vec::new();
    let mut alpha = Vec::new();
    for (c, a) in desc.targets.iter_mut().filter_map(|t| t.blend.as_mut()) {
        colour.extend([&mut c.src, &mut c.dst]);
        alpha.extend([&mut a.src, &mut a.dst]);
    }
    (colour, alpha)
}

/// The constant factor reading what `factor` reads where the constant's colour is its alpha.
fn constant_of_alpha(factor: BlendFactor) -> BlendFactor {
    match factor {
        BlendFactor::ConstantAlpha => BlendFactor::Constant,
        BlendFactor::OneMinusConstantAlpha => BlendFactor::OneMinusConstant,
        other => other,
    }
}

/// The second source's factor reading what `factor` reads where the second source holds the
/// constant's alpha in every channel.
fn second_source_of_alpha(factor: BlendFactor) -> BlendFactor {
    match factor {
        BlendFactor::ConstantAlpha => BlendFactor::Src1Alpha,
        BlendFactor::OneMinusConstantAlpha => BlendFactor::OneMinusSrc1Alpha,
        other => other,
    }
}

/// The blend constant's alpha the fragment program gives as the blend's second source: where the
/// block's colour factors read the constant's colour and its alpha, for a constant whose colour is
/// not its alpha, on a back end with no constant alpha factors but a second source, drawing into
/// one target (`BlendInShader`).
fn second_source_alpha<B: Gpu>(
    backend: &B,
    desc: &BlendDesc,
    framebuffer: &Framebuffer<B>,
    constant: [u32; COLOR_CHANNELS],
) -> Option<u32> {
    let caps = backend.caps();
    let [.., alpha] = constant;
    let colour: Vec<BlendFactor> = desc
        .targets
        .iter()
        .filter_map(|t| t.blend)
        .flat_map(|(c, _)| [c.src, c.dst])
        .collect();
    let reads = |wanted: [BlendFactor; 2]| colour.iter().any(|f| wanted.contains(f));
    let needed = !caps.features.contains(Features::BLEND_CONSTANT_ALPHA)
        && reads([
            BlendFactor::ConstantAlpha,
            BlendFactor::OneMinusConstantAlpha,
        ])
        && reads([BlendFactor::Constant, BlendFactor::OneMinusConstant])
        && constant != [alpha; COLOR_CHANNELS];
    let one_target = framebuffer.colors.len() == 1;
    // A block blending with the program's own second source leaves none to give the alpha.
    let own_second = desc
        .targets
        .iter()
        .filter_map(|t| t.blend)
        .flat_map(|(c, a)| [c.src, c.dst, a.src, a.dst])
        .any(|f| {
            matches!(
                f,
                BlendFactor::Src1
                    | BlendFactor::OneMinusSrc1
                    | BlendFactor::Src1Alpha
                    | BlendFactor::OneMinusSrc1Alpha
            )
        });
    (needed && one_target && !own_second && caps.features.contains(Features::DUAL_SOURCE_BLEND))
        .then_some(alpha)
}

/// The blend block of `blend` for the framebuffer's formats (no blending on targets that cannot
/// blend: integer targets, as OpenGL defines), and whether the draw's blend constant is its alpha
/// in every channel. On a back end without constant alpha factors, an alpha factor reading the
/// constant's alpha is the constant factor (exact); a colour factor reading it is too where the
/// constant is given its alpha in every channel, which a block whose colour factors also read the
/// constant's colour allows only for a constant whose colour is its alpha.
fn blend_for<B: Gpu>(
    backend: &mut B,
    blend: &Blend<B>,
    framebuffer: &Framebuffer<B>,
    constant: [u32; COLOR_CHANNELS],
    second_source: bool,
) -> (B::Blend, bool) {
    let mut desc = blend.desc;
    let caps = backend.caps().clone();
    let mut alpha_constant = false;
    if !caps.features.contains(Features::BLEND_CONSTANT_ALPHA) {
        let (colour, alpha) = factors(&mut desc);
        for f in alpha {
            *f = constant_of_alpha(*f);
        }
        let reads = |wanted: [BlendFactor; 2]| colour.iter().any(|f| wanted.contains(f));
        let reads_alpha = reads([
            BlendFactor::ConstantAlpha,
            BlendFactor::OneMinusConstantAlpha,
        ]);
        let reads_colour = reads([BlendFactor::Constant, BlendFactor::OneMinusConstant]);
        if second_source {
            for f in colour {
                *f = second_source_of_alpha(*f);
            }
        } else if reads_alpha {
            let [.., a] = constant;
            if reads_colour && constant != [a; COLOR_CHANNELS] {
                refuse(format_args!(
                    "the blend constant's colour and its alpha as colour factors of one block, for a constant whose colour is not its alpha, where no second source can give the alpha (more than one target, or none on the back end)"
                ));
            }
            for f in colour {
                *f = constant_of_alpha(*f);
            }
            alpha_constant = true;
        }
    }
    let mut blending = 0u8;
    for (i, target) in desc.targets.iter_mut().enumerate() {
        let format = framebuffer
            .colors
            .get(i)
            .and_then(Option::as_ref)
            .and_then(|s| crate::format::format(s.format));
        let blends =
            format.is_some_and(|f| caps.formats.uses[f as usize].contains(FormatUse::BLEND));
        if blends {
            blending |= 1 << i;
        } else {
            target.blend = None;
        }
    }
    if desc.targets.iter().any(|t| t != &desc.targets[0]) {
        desc.same_for_all = false;
    }
    let key = BlendKey {
        blending,
        second_source,
    };
    if let Some(block) = blend.blocks.borrow().get(&key) {
        return (block.clone(), alpha_constant);
    }
    match backend.create_blend(&desc) {
        Ok(block) => {
            #[cfg(test)]
            made_for(&key);
            blend.blocks.borrow_mut().insert(key, block.clone());
            (block, alpha_constant)
        }
        Err(error) => refuse(format!("a blend state: {error:?}")),
    }
}

/// Where a uniform block's bytes come from: the next copy written to the ring, or a range of a
/// buffer.
enum Uniform<'a, B: Gpu> {
    Copied,
    Range(&'a B::Buffer, u64, u64),
    /// A buffer of `made`'s, at this index, of this size.
    Grown(usize, u64),
}

/// A stream the vertex program fetches an input from itself.
pub(crate) struct Pulled<'a, B: Gpu> {
    location: u32,
    /// What of its buffer is bound, from a place storage is bound at, and where the input is there.
    range: BufferRange<&'a B::Buffer>,
    offset: u32,
    stride: u32,
    /// How many instances read one element; zero for a stream read per vertex.
    divisor: u32,
}

/// The helper constants of `built`, of the stage `bound`.
fn helper_block<B: Gpu>(
    built: &Built<B>,
    bound: &StageState<'_, B>,
    pulled: &[Pulled<'_, B>],
    storage_align: u64,
) -> Result<Vec<u8>, String> {
    let mut block = vec![0; built.helper_size as usize];
    let sampler = |slot: u32| -> Result<&states::Sampler<B>, String> {
        let unit =
            unit_of(&built.bindings, SlotKind::Sampler, slot).ok_or("a sampler slot unbound")?;
        Ok(bound
            .sampler(unit)
            .ok_or("a border colour without its sampler")?)
    };
    for slot in &built.helpers {
        let words: Vec<u32> = match slot.value {
            HelperValue::PulledStream { input } => {
                let p = pulled
                    .iter()
                    .find(|p| p.location == input)
                    .ok_or("a fetched input without its stream")?;
                vec![p.offset, p.stride, p.divisor, 0]
            }
            HelperValue::BorderColor { sampler: slot } => sampler(slot)?.border_color.to_vec(),
            HelperValue::LodBias { sampler: slot } => vec![sampler(slot)?.lod_bias.to_bits()],
            HelperValue::SamplerState { sampler: slot } => {
                let d = sampler(slot)?
                    .border_in_program
                    .ok_or("a sampler's state for a sampler the host addresses")?;
                [d.min, d.mag, d.mip]
                    .map(|f| f as u32)
                    .into_iter()
                    .chain(d.address.map(|a| a as u32))
                    .chain([u32::from(d.anisotropy)])
                    .chain(d.lod_range)
                    .collect()
            }
            HelperValue::TextureComponents { texture: slot } => {
                let unit = unit_of(&built.bindings, SlotKind::Texture, slot)
                    .ok_or("a texture slot unbound")?;
                let view = bound
                    .view(unit)
                    .ok_or("a border colour without its texture")?;
                vec![view.components]
            }
            HelperValue::TexelBufferView { binding, .. } => {
                let slot = built
                    .bindings
                    .iter()
                    .find(|b| b.binding == binding)
                    .ok_or("a texel buffer's slot unbound")?;
                let unit = slot.register;
                if read_as_texels(built, slot) {
                    // An image of a texture read as its texels: every texel of the buffer.
                    let layout = crate::images::texel_layout::<B>(bound_image(bound, unit)?)?;
                    vec![0, layout.texels()]
                } else if slot.kind == SlotKind::Storage {
                    // An image of a buffer: where its view starts in the bound range.
                    image_buffer::<B>(bound_image(bound, unit)?, storage_align)?
                        .1
                        .to_vec()
                } else {
                    // One with no buffer has no texels.
                    let length = match bound.view(unit) {
                        None => 0,
                        Some(view) => {
                            let texels = view.texels.as_ref();
                            texels
                                .ok_or("a texture bound where the program reads a texel buffer")?
                                .length
                        }
                    };
                    // The view starts the texture it is copied into.
                    vec![0, length]
                }
            }
            HelperValue::TexelLayout { slot } => {
                match unit_of(&built.bindings, SlotKind::Storage, slot) {
                    // Nothing is bound there.
                    None => vec![0; wcontainers_nir::direct::TEXEL_LAYOUT_WORDS],
                    Some(unit) => crate::images::texel_layout::<B>(bound_image(bound, unit)?)?
                        .words()
                        .to_vec(),
                }
            }
            other => return Err(format!("the helper constant {other:?}")),
        };
        let at = slot.offset as usize;
        for (i, word) in words.iter().enumerate() {
            let start = at + i * size_of::<u32>();
            block[start..start + size_of::<u32>()].copy_from_slice(&word.to_le_bytes());
        }
    }
    Ok(block)
}

/// The sampler bound beside a texel buffer: programs load texel buffers and never sample them.
const TEXEL_SAMPLER: SamplerDesc = SamplerDesc {
    min: Filter::Nearest,
    mag: Filter::Nearest,
    mip: Filter::Nearest,
    address: [AddressMode::Clamp; 3],
    lod_range: [0, 0],
    anisotropy: 1,
    compare: None,
    border: BorderColor::TransparentBlack,
};

/// The stages a stage's bindings are visible to, the vertex program's (and an evaluation
/// program's drawing tessellated points) to `vertex_visible`.
fn stage_visibility(stage: Stage, vertex_visible: StageSet) -> StageSet {
    match stage {
        Stage::Vertex | Stage::TessEvaluation => vertex_visible,
        Stage::Fragment => StageSet::FRAGMENT,
        Stage::Compute | Stage::Geometry | Stage::TessControl => StageSet::COMPUTE,
    }
}

/// The helper set of the stages' helper constants `blocks`, written to the ring; none without
/// any.
fn helper_set<B: Gpu>(
    backend: &mut B,
    blocks: &[(Stage, Vec<u8>)],
    vertex_visible: StageSet,
    passing: &mut Passing<B>,
) -> Result<Option<B::BindingSet>, String> {
    if blocks.is_empty() {
        return Ok(None);
    }
    let align = backend.caps().limits.min_uniform_offset_alignment;
    let parts: Vec<&[u8]> = blocks.iter().map(|(_, bytes)| bytes.as_slice()).collect();
    let mut offsets = vec![0; parts.len()];
    let ring = backend
        .write_buffer_ring(RingKind::Data, &parts, align, &mut offsets)
        .map_err(|e| format!("{e:?}"))?;
    let entries: Vec<_> = blocks
        .iter()
        .zip(offsets)
        .map(|((stage, bytes), offset)| BindingEntry {
            binding: wcontainers_gpu::shader::ShaderStage::helper_binding(
                stage.nir().shader_stage(),
            ),
            stages: stage_visibility(*stage, vertex_visible),
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &ring,
                offset,
                size: bytes.len() as u64,
            }),
        })
        .collect();
    let set = backend
        .create_binding_set(&entries)
        .map_err(|e| format!("{e:?}"))?;
    Ok(Some(passing.keep(set, Object::BindingSet)))
}

/// Binds every resource the programs read, one set a stage, as the route's reflection numbers
/// them, with the streams the vertex program fetches itself and its helper constants; the vertex
/// program's visible to `vertex_visible`. What images are bound through goes to `made`, to
/// finish after the work that binds them (outside a pass where binding copies texels:
/// [`close_for_copies`]).
pub(crate) fn binding_sets<B: Gpu>(
    backend: &mut B,
    stages: &Bindings<'_, B>,
    all: &[(Stage, &Built<B>)],
    pulled: &[Pulled<'_, B>],
    vertex_visible: StageSet,
    made: &mut Images<B>,
) -> Result<[Option<B::BindingSet>; MAX_BINDING_SETS], String> {
    let mut sets = [const { None }; MAX_BINDING_SETS];
    let limits = &backend.caps().limits;
    let align = limits.min_uniform_offset_alignment;
    let storage_align = u64::from(limits.min_storage_offset_alignment);
    let largest_storage = limits.max_storage_buffer_size;
    let visibility = |stage| stage_visibility(stage, vertex_visible);
    // Every stage's helper constants, in the one helper set.
    let mut blocks = Vec::new();
    for &(stage, b) in all.iter().filter(|(_, b)| b.helper_size != 0) {
        let bytes = helper_block(b, &stages.get(stage), pulled, storage_align)?;
        blocks.push((stage, bytes));
    }
    sets[HELPER_SET as usize] = helper_set(backend, &blocks, vertex_visible, &mut made.passing)?;
    for &(stage, built) in all {
        let bound = &stages.get(stage);
        let visible = visibility(stage);
        let beside = |image: &Image<B>| beside_written(stages, all, image);
        let images = image_views(backend, bound, built, made, beside)?;
        // Programs load texel buffers and never sample them: Gallium binds no sampler beside one, and
        // the converted program declares one. All of a stage's are the same.
        let beside_texels: Vec<u32> = built
            .bindings
            .iter()
            .filter(|b| b.added.is_none() && b.kind == SlotKind::Sampler)
            .filter(|b| bound.sampler(b.register).is_none())
            .filter(|b| bound.view(b.register).is_none_or(|v| v.texels.is_some()))
            .map(|b| b.binding)
            .collect();
        let stand_ins = stand_ins(backend, bound, built, made)?;
        let texel_sampler = match beside_texels.is_empty() {
            true => None,
            false => {
                let sampler = backend
                    .create_sampler(&TEXEL_SAMPLER)
                    .map_err(|e| format!("a texel buffer's sampler: {e:?}"))?;
                Some(made.passing.keep(sampler, Object::Sampler))
            }
        };
        // Uniform blocks the program reads that the frontend handed as bytes go through the
        // ring first, each as long as the program declares it.
        let mut copies: Vec<Vec<u8>> = Vec::new();
        let mut uniforms: Vec<(u32, Uniform<'_, B>)> = Vec::new();
        for b in built
            .bindings
            .iter()
            .filter(|b| b.kind == SlotKind::Uniform)
        {
            // A block the program has and reads nothing of is none of the module's.
            let Some(&size) = built.uniform_sizes.get(&b.binding) else {
                continue;
            };
            let (resource, start, bytes) = match bound.constant(b.register) {
                Constant::Bytes(bytes) => {
                    let mut bytes = bytes.to_vec();
                    bytes.resize(size as usize, 0);
                    copies.push(bytes);
                    uniforms.push((b.binding, Uniform::Copied));
                    continue;
                }
                Constant::Range(resource, start, bytes) => (resource, start, bytes),
            };
            let buffer = resource
                .buffer()
                .ok_or("a uniform block bound to a texture")?;
            let size = u64::from(size);
            let (offset, end) = (u64::from(start), u64::from(resource.template.width0));
            if offset + size > end {
                // Read past the buffer's end as zero: the bound bytes moved into a buffer of
                // the declared size.
                backend.record_slow_path(SlowPath::ConstantBufferGrown);
                let grown = made.zeros(backend, size)?;
                let bound = end.saturating_sub(offset).min(u64::from(bytes));
                let whole = bound - bound % STORAGE_WORD;
                if whole != 0 {
                    backend.copy_buffer(buffer, offset, &made.buffers[grown], 0, whole);
                }
                uniforms.push((b.binding, Uniform::Grown(grown, size)));
                continue;
            }
            uniforms.push((b.binding, Uniform::Range(buffer, offset, size)));
        }
        // Storage with no buffer, or whose range its buffer holds none of, is a word of zeros: a device
        // binds no range of no bytes. (The route declares every block of storage as long as its buffer.)
        let mut stored: Vec<(u32, Stored<'_, B>)> = Vec::new();
        for b in stored_buffers(built) {
            let range = match b.register.checked_sub(PIPE_MAX_SHADER_IMAGES) {
                Some(index) => storage_buffer(bound.buffers, index, largest_storage)?,
                None => {
                    let image = bound_image(bound, b.register)?;
                    if !views_buffer::<B>(image) {
                        continue;
                    }
                    backend.record_slow_path(SlowPath::TexelBufferAsStorage);
                    Some(image_buffer::<B>(image, storage_align)?.0)
                }
            };
            let bound = match range.filter(|range| range.size != 0) {
                Some(range) => Stored::Range(range),
                None => Stored::Zeros(made.zeros(backend, STORAGE_WORD)?),
            };
            stored.push((b.binding, bound));
        }
        let parts: Vec<&[u8]> = copies.iter().map(Vec::as_slice).collect();
        let mut offsets = vec![0; parts.len()];
        let ring = if parts.is_empty() {
            None
        } else {
            Some(
                backend
                    .write_buffer_ring(RingKind::Data, &parts, align, &mut offsets)
                    .map_err(|e| format!("{e:?}"))?,
            )
        };
        let mut copied = offsets.iter().zip(&copies);
        let mut entries = Vec::new();
        for &(binding, location) in &built.pulled {
            let p = pulled
                .iter()
                .find(|p| p.location == location)
                .ok_or("a fetched input without its stream")?;
            entries.push(BindingEntry {
                binding,
                stages: visible,
                resource: BindingResource::StorageBuffer {
                    range: p.range,
                    writable: false,
                },
            });
        }
        for (binding, uniform) in &uniforms {
            let range = match uniform {
                Uniform::Copied => {
                    let (offset, bytes) = copied.next().ok_or("a uniform copy")?;
                    BufferRange {
                        buffer: ring.as_ref().ok_or("the ring")?,
                        offset: *offset,
                        size: bytes.len() as u64,
                    }
                }
                Uniform::Range(buffer, offset, size) => BufferRange {
                    buffer: *buffer,
                    offset: *offset,
                    size: *size,
                },
                Uniform::Grown(index, size) => BufferRange {
                    buffer: &made.buffers[*index],
                    offset: 0,
                    size: *size,
                },
            };
            entries.push(BindingEntry {
                binding: *binding,
                stages: visible,
                resource: BindingResource::UniformBuffer(range),
            });
        }
        // The layers after the first of the multisampled arrays the program reads.
        for b in &built.bindings {
            let Some(AddedBinding::TextureLayer(slot, layer)) = b.added else {
                continue;
            };
            let view = unit_of(&built.bindings, SlotKind::Texture, slot)
                .and_then(|unit| bound.view(unit))
                .ok_or("a multisampled array the program reads is not bound")?;
            // A view of another kind than the program reads is read through its stand-in, every
            // layer alike.
            let first = SLOT_KINDS[SlotKind::Texture as usize].first_binding + slot;
            let stand_in = stand_ins.iter().find(|&&(at, _)| at == first);
            let view = match stand_in {
                Some(&(_, index)) => made.stand_in_view(index),
                None => view
                    .layer_view(layer)
                    .ok_or("a layer of a multisampled array past its view's")?,
            };
            entries.push(BindingEntry {
                binding: b.binding,
                stages: visible,
                resource: BindingResource::Texture(view),
            });
        }
        for b in built.bindings.iter().filter(|b| b.added.is_none()) {
            let writable = built.written.contains(&b.binding);
            let resource = match b.kind {
                SlotKind::Uniform => continue,
                SlotKind::Texture if b.register == FETCHED_UNIT => BindingResource::Texture(
                    made.fetched
                        .as_ref()
                        .ok_or("a fetched target without its copy")?,
                ),
                SlotKind::Texture if stand_ins.iter().any(|&(at, _)| at == b.binding) => {
                    let &(_, index) = stand_ins
                        .iter()
                        .find(|&&(at, _)| at == b.binding)
                        .ok_or("a stand-in texture not made")?;
                    BindingResource::Texture(made.stand_in_view(index))
                }
                SlotKind::Texture => {
                    let view = bound
                        .view(b.register)
                        .ok_or("a texture the program reads is not bound")?;
                    view.copy_texels(backend)?;
                    // An integer cube map the program samples is loaded from its faces.
                    match view.faces() {
                        Some(faces) if built.layered.contains(&b.binding) => {
                            BindingResource::Texture(faces?)
                        }
                        _ => BindingResource::Texture(view.view()?),
                    }
                }
                SlotKind::Sampler => {
                    let beside = beside_texels.contains(&b.binding);
                    BindingResource::Sampler(match texel_sampler.as_ref().filter(|_| beside) {
                        Some(sampler) => sampler,
                        None => {
                            let bound = bound.sampler(b.register);
                            &bound
                                .ok_or("a sampler the program reads is not bound")?
                                .sampler
                        }
                    })
                }
                SlotKind::Storage => match stored.iter().find(|(at, _)| *at == b.binding) {
                    Some((_, stored)) => BindingResource::StorageBuffer {
                        range: match *stored {
                            Stored::Zeros(index) => BufferRange {
                                buffer: &made.buffers[index],
                                offset: 0,
                                size: STORAGE_WORD,
                            },
                            Stored::Range(range) => range,
                        },
                        writable,
                    },
                    None => {
                        let &(_, binding) = images
                            .iter()
                            .find(|(unit, _)| *unit == b.register)
                            .ok_or("an image the program reads is not bound")?;
                        match binding {
                            ImageBinding::View(index) => BindingResource::StorageTexture {
                                view: &made.views[index],
                                writable,
                            },
                            ImageBinding::Texels(index, size) => BindingResource::StorageBuffer {
                                range: BufferRange {
                                    buffer: made.texel_buffer(index),
                                    offset: 0,
                                    size,
                                },
                                writable,
                            },
                        }
                    }
                },
                SlotKind::Counter => {
                    return refused(format_args!("a storage counter in an OpenGL program"));
                }
            };
            entries.push(BindingEntry {
                binding: b.binding,
                stages: visible,
                resource,
            });
        }
        if !entries.is_empty() {
            let at = wcontainers_nir::bind::stage_set(stage.nir().shader_stage()) as usize;
            let set = backend
                .create_binding_set(&entries)
                .map_err(|e| format!("{e:?}"))?;
            sets[at] = Some(made.passing.keep(set, Object::BindingSet));
        }
    }
    Ok(sets)
}

/// The bindings of a program's storage that may be of buffers: its blocks and its images.
fn stored_buffers<B: Gpu>(built: &Built<B>) -> impl Iterator<Item = &ReflectedBinding> {
    let of_api = |b: &&ReflectedBinding| b.added.is_none() && b.kind == SlotKind::Storage;
    built.bindings.iter().filter(of_api)
}

/// What storage of a buffer is bound as: a range of its own, or a buffer of zeros `Images` made.
enum Stored<'a, B: Gpu> {
    Range(BufferRange<&'a B::Buffer>),
    Zeros(usize),
}

/// The storage buffer bound at `index` of a stage's slots, as the interface binds it: its range rounded
/// to whole words, within the buffer and the back end's largest binding; none where none is bound.
pub(crate) fn storage_buffer<B: Gpu>(
    slots: &[Option<Range<B>>],
    index: u32,
    largest: u64,
) -> Result<Option<BufferRange<&B::Buffer>>, String> {
    let Some(slot) = slots.get(index as usize).and_then(Option::as_ref) else {
        return Ok(None);
    };
    let resource = &slot.resource;
    let buffer = resource
        .buffer()
        .ok_or("a storage buffer bound to a texture")?;
    let bytes = resource.words();
    let offset = u64::from(slot.offset);
    let size = u64::from(slot.size).next_multiple_of(STORAGE_WORD);
    Ok(Some(BufferRange {
        buffer,
        offset,
        size: size.min(bytes.saturating_sub(offset)).min(largest),
    }))
}

/// How an image the program binds is bound: a view in `made`, or a buffer of its texels there
/// with its size.
#[derive(Clone, Copy)]
enum ImageBinding {
    View(usize),
    Texels(usize, u64),
}

/// Whether the program reads and writes the image at storage binding `b` through a buffer of its
/// texels (route B's `HelperValue::TexelLayout` of its slot).
fn read_as_texels<B: Gpu>(built: &Built<B>, b: &ReflectedBinding) -> bool {
    built.helpers.iter().any(|h| {
        matches!(h.value, HelperValue::TexelLayout { slot }
            if b.binding == SLOT_KINDS[SlotKind::Storage as usize].first_binding + slot)
    })
}

/// The bindings of a program's images.
fn image_slots<B: Gpu>(built: &Built<B>) -> impl Iterator<Item = &ReflectedBinding> {
    built.bindings.iter().filter(|b| {
        b.added.is_none() && b.kind == SlotKind::Storage && b.register < PIPE_MAX_SHADER_IMAGES
    })
}

/// Whether the last of the programs `all`, which run in one pass, writes the texels of `image`, which its
/// own only reads ([`read_beside`]): a program before it that uses storage runs before the pass.
fn beside_written<B: Gpu>(
    stages: &Bindings<'_, B>,
    all: &[(Stage, &Built<B>)],
    image: &Image<B>,
) -> bool {
    all.last().is_some_and(|&(stage, built)| {
        let bound = stages.get(stage);
        image_slots(built)
            .filter_map(|b| bound_image(&bound, b.register).ok())
            .any(|other| read_beside(image, other))
    })
}

/// How each image the program binds is bound in `made`, by its unit; one `beside` another that is
/// written, through a copy.
fn image_views<B: Gpu>(
    backend: &mut B,
    bound: &StageState<'_, B>,
    built: &Built<B>,
    made: &mut Images<B>,
    beside: impl Fn(&Image<B>) -> bool,
) -> Result<Vec<(u32, ImageBinding)>, String> {
    let mut views = Vec::new();
    for b in image_slots(built) {
        let image = bound_image(bound, b.register)?;
        // An image of a buffer is bound as its buffer.
        if views_buffer::<B>(image) {
            continue;
        }
        let binding = if read_as_texels(built, b) {
            let (index, bytes) = crate::images::image_texels(backend, image, made)?;
            ImageBinding::Texels(index, bytes)
        } else {
            let beside = beside(image);
            ImageBinding::View(crate::images::image_view(backend, image, made, beside)?)
        };
        views.push((b.register, binding));
    }
    Ok(views)
}

/// Whether the program reads a texel buffer at `binding`.
fn reads_texel_buffer<B: Gpu>(built: &Built<B>, binding: u32) -> bool {
    built.helpers.iter().any(
        |h| matches!(h.value, HelperValue::TexelBufferView { binding: at, .. } if at == binding),
    )
}

/// The bindings of a program without its images at the units `unbound` has a bit of.
fn bound_images(bindings: Vec<ReflectedBinding>, unbound: u64) -> Vec<ReflectedBinding> {
    if unbound == 0 {
        return bindings;
    }
    let mut bindings = elements(bindings);
    bindings.retain(|b| {
        let image = b.kind == SlotKind::Storage && b.register < PIPE_MAX_SHADER_IMAGES;
        !image || unbound & crate::bound::unit(b.register) == 0
    });
    bindings
}

/// The image bound at `unit` of a stage.
fn bound_image<'s, B: Gpu>(
    bound: &StageState<'s, B>,
    unit: u32,
) -> Result<&'s Image<B>, &'static str> {
    bound
        .images
        .get(unit as usize)
        .and_then(Option::as_ref)
        .ok_or("an image the program reads is not bound")
}

/// The stand-ins made for the views bound where a stage's program samples another kind of value
/// than theirs, and for the texel buffers with none bound ([`Images::stand_in`]), by binding.
fn stand_ins<B: Gpu>(
    backend: &mut B,
    bound: &StageState<'_, B>,
    built: &Built<B>,
    made: &mut Images<B>,
) -> Result<Vec<(u32, usize)>, String> {
    let mut stand_ins = Vec::new();
    for b in built.bindings.iter().filter(|b| b.added.is_none()) {
        let Some(&(_, kind)) = built.sampled_kinds.iter().find(|&&(at, _)| at == b.binding) else {
            continue;
        };
        // A texel buffer is read from a flat texture.
        let shape = match bound.view(b.register) {
            Some(view) if view.sampled == kind => continue,
            Some(view) => (view.dimension, view.samples),
            None if reads_texel_buffer(built, b.binding) => (ViewDimension::D2, 1),
            None => continue,
        };
        let faces = built.layered.contains(&b.binding);
        stand_ins.push((b.binding, made.stand_in(backend, shape, kind, faces)?));
    }
    Ok(stand_ins)
}

/// Closes the open pass where binding the resources of `built`'s stages copies texels
/// ([`binding_sets`]).
fn close_for_copies<B: Gpu>(
    tracker: &mut PassTracker<B>,
    backend: &mut B,
    stages: &Bindings<'_, B>,
    built: &[(Stage, &Built<B>)],
) -> Result<(), String> {
    if built.iter().any(|&(stage, b)| {
        let beside = |image: &Image<B>| beside_written(stages, built, image);
        makes_copies(&stages.get(stage), b, beside)
    }) {
        tracker
            .close(backend)
            .map_err(|e| format!("closing the pass for a copy: {e:?}"))?;
    }
    Ok(())
}

/// Whether binding a stage's resources copies bytes or texels, which is done outside a pass: a block
/// longer than its buffer goes, a texture read from a copy of its texels, an image bound through
/// a twin or a buffer of its texels.
fn makes_copies<B: Gpu>(
    bound: &StageState<'_, B>,
    built: &Built<B>,
    beside: impl Fn(&Image<B>) -> bool,
) -> bool {
    built
        .bindings
        .iter()
        .filter(|b| b.added.is_none())
        .any(|b| match b.kind {
            SlotKind::Texture => bound.view(b.register).is_some_and(|view| view.copies()),
            SlotKind::Uniform => match bound.constant(b.register) {
                Constant::Range(resource, start, _) => {
                    let held = u64::from(resource.template.width0).saturating_sub(start.into());
                    let declared = built.uniform_sizes.get(&b.binding);
                    declared.is_some_and(|&size| u64::from(size) > held)
                }
                Constant::Bytes(_) => false,
            },
            SlotKind::Storage => bound_image(bound, b.register).is_ok_and(|image| {
                !views_buffer::<B>(image)
                    && (read_as_texels(built, b)
                        || crate::images::image_copied::<B>(image)
                        || beside(image))
            }),
            _ => false,
        })
}

/// Whether a bound image views a buffer.
fn views_buffer<B: Gpu>(image: &Image<B>) -> bool {
    image.resource.buffer().is_some()
}

/// The range an image of a buffer is bound as, a storage buffer of words
/// (`TexelBufferRoute::Storage`): from its view's offset rounded down to the back end's
/// alignment `align` to the view's end rounded up to a word; and its
/// `HelperValue::TexelBufferView`, the view's first byte in that range and its elements.
fn image_buffer<'a, B: Gpu + 'a>(
    image: &'a Image<B>,
    align: u64,
) -> Result<(BufferRange<&'a B::Buffer>, [u32; 2]), String> {
    let resource = &image.resource;
    let buffer = resource.buffer().ok_or("an image of a texture")?;
    let format =
        crate::format::format(image.format.0).ok_or("an image of a buffer the device lacks")?;
    let (_, _, element_bytes) = FORMAT_FACTS[format as usize].block;
    let range = image.u.buf;
    let first = u64::from(range.offset);
    let start = first - first % align;
    let bytes = resource.words();
    let end = (first + u64::from(range.size)).next_multiple_of(STORAGE_WORD);
    let view = [
        u32::try_from(first - start).map_err(|e| e.to_string())?,
        range.size / element_bytes,
    ];
    Ok((
        BufferRange {
            buffer,
            offset: start,
            size: end.min(bytes).saturating_sub(start),
        },
        view,
    ))
}

/// `pipe_context::draw_vbo`, which the render condition let through.
pub(crate) fn draw_vbo<B: Gpu>(
    context: &mut Context<'_, B>,
    backend: &mut B,
    info: &DrawInfo<'_, Resource<B>>,
    indirect: Option<&DrawIndirectInfo<'_, Resource<B>, crate::streams::StreamTarget<B>>>,
    draws: &[DrawStartCountBias],
) -> Result<(), String> {
    let call = Call::of(info)?;
    match indirect {
        None => draw(context, backend, &call, &call.held(draws)),
        Some(indirect) => draw_indirect(context, backend, call, indirect),
    }
}

/// One indirect draw's arguments as OpenGL lays them out in a buffer (`DrawArraysIndirectCommand`
/// and `DrawElementsIndirectCommand`), for their sizes.
#[repr(C)]
struct DrawArraysArguments {
    count: u32,
    instances: u32,
    first: u32,
    first_instance: u32,
}

#[repr(C)]
struct DrawElementsArguments {
    count: u32,
    instances: u32,
    first: u32,
    base_vertex: i32,
    first_instance: u32,
}

/// An indirect draw, its arguments read back now (`IndirectReadBack`) and drawn as a direct draw,
/// so that every rewrite a direct draw takes applies to it.
fn draw_indirect<B: Gpu>(
    context: &mut Context<'_, B>,
    backend: &mut B,
    mut call: Call<'_, B>,
    indirect: &DrawIndirectInfo<'_, Resource<B>, crate::streams::StreamTarget<B>>,
) -> Result<(), String> {
    if indirect.count_from_stream_output.is_some() || indirect.indirect_draw_count.is_some() {
        return refused(format_args!(
            "a draw counted by stream output or by a buffer (the screen reports neither)"
        ));
    }
    let size = if call.indexed() {
        size_of::<DrawElementsArguments>()
    } else {
        size_of::<DrawArraysArguments>()
    };
    let stride = indirect.stride as usize;
    let draws = indirect.draw_count as usize;
    let span = (draws.saturating_sub(1) * stride + size) as u64;
    let resource = indirect
        .buffer
        .ok_or("an indirect draw without its buffer")?;
    let buffer = resource.buffer().ok_or("a draw's arguments in a texture")?;
    let offset = u64::from(indirect.offset);
    let mut bytes = vec![0; span.next_multiple_of(STORAGE_WORD) as usize];
    backend.record_slow_path(SlowPath::IndirectReadBack);
    context
        .tracker
        .close(backend)
        .map_err(|e| format!("{e:?}"))?;
    backend
        .read_back_now(
            &ReadSource::Buffer {
                buffer,
                offset,
                size: bytes.len() as u64,
            },
            &mut bytes,
        )
        .map_err(|e| format!("a draw's arguments: {e:?}"))?;
    for d in 0..draws {
        let words: Vec<u32> = bytes[d * stride..d * stride + size]
            .as_chunks::<{ size_of::<u32>() }>()
            .0
            .iter()
            .map(|w| u32::from_le_bytes(*w))
            .collect();
        let arguments = match *words.as_slice() {
            [count, instances, first, base_vertex, first_instance] => DrawElementsArguments {
                count,
                instances,
                first,
                base_vertex: base_vertex as i32,
                first_instance,
            },
            [count, instances, first, first_instance] => DrawElementsArguments {
                count,
                instances,
                first,
                base_vertex: 0,
                first_instance,
            },
            _ => return refused(format_args!("indirect arguments of another size")),
        };
        (call.instance_count, call.start_instance) =
            (arguments.instances, arguments.first_instance);
        let range = DrawStartCountBias {
            start: arguments.first,
            count: arguments.count,
            index_bias: arguments.base_vertex,
        };
        draw(context, backend, &call, &call.held(&[range]))?;
    }
    Ok(())
}

/// One draw: the API's vertices drawn by the vertex program, or, behind a geometry program, what
/// the stage helper made of them drawn by its pass-through program, with the fragment program.
fn draw<B: Gpu>(
    context: &mut Context<'_, B>,
    backend: &mut B,
    info: &Call<'_, B>,
    draws: &[DrawStartCountBias],
) -> Result<(), String> {
    let mode = info.mode;
    let [api_vs, tcs, api_tes, api_gs, fs] = [
        Stage::Vertex,
        Stage::TessControl,
        Stage::TessEvaluation,
        Stage::Geometry,
        Stage::Fragment,
    ]
    .map(|stage| context.stages.shaders[stage as usize].clone());
    let tessellated = api_tes.is_some();
    // The last program before the geometry stage, which runs before a pass-through geometry
    // program where it uses storage.
    let last = if tessellated { &api_tes } else { &api_vs };
    let mut geometry_shader = api_gs.map(Drawn::Given);
    if geometry_shader.is_none()
        && let Some(made) = last.as_ref().and_then(|s| s.pass_through.as_ref())
    {
        let pass_through = if tessellated {
            made.iter().flatten().next()
        } else {
            assembled(mode).and_then(|a| made[a as usize].as_ref())
        };
        let Some(pass_through) = pass_through else {
            return refused(format_args!(
                "a program using storage, writing outputs at offsets known only when run or a \
                 point size past the last location, or drawing a primitive no geometry program \
                 takes"
            ));
        };
        backend.record_slow_path(SlowPath::VertexStorageAsCompute);
        geometry_shader = Some(Drawn::Made(Rc::clone(pass_through)));
    }
    let staged_primitives = geometry_shader.is_some();
    if tessellated {
        // OpenGL draws nothing through tessellation but patches (the API refuses others).
        if mode != MESA_PRIM_PATCHES {
            return Ok(());
        }
        if tcs.is_none() {
            return refused(format_args!(
                "an evaluation program without a control program (its default levels not built)"
            ));
        }
    }
    // Behind a geometry program or tessellation each range runs the stage helper and draws what
    // it made.
    // Points drawn as squares run the stage helper too (`PointsAsQuads`).
    let one_size =
        mode == MESA_PRIM_POINTS && !backend.caps().features.contains(Features::POINT_SIZE);
    if (staged_primitives || tessellated || one_size) && draws.len() > 1 {
        for d in draws {
            draw(context, backend, info, std::slice::from_ref(d))?;
        }
        return Ok(());
    }
    // A geometry program emitting no vertex makes nothing to draw, stream or count.
    if let Some(Drawn::Given(g)) = &geometry_shader
        && g.prepared.geometry_vertices_out == 0
    {
        return Ok(());
    }
    let bound = &context.bound;
    let (Some(raster), Some(depth_stencil), Some(blend), Some(elements)) = (
        bound.raster,
        bound.depth_stencil,
        bound.blend,
        bound.elements,
    ) else {
        return refused(format_args!(
            "a draw without rasterizer, depth, blend or vertex state"
        ));
    };
    // Of a primitive with adjacency its own vertices alone, where no geometry program takes it.
    let drops_adjacency = topology(mode).is_none();
    let api_topology = topology(mode).or_else(|| without_adjacency(mode));
    if !tessellated && api_topology.is_none() {
        return refused(format_args!("a primitive the screen does not report"));
    }
    let (Some(api_vs), Some(fs)) = (api_vs, fs) else {
        return refused(format_args!("a draw without a vertex or fragment program"));
    };
    let given_viewport = bound.viewport.ok_or("a draw without a viewport")?;
    let (viewport, transform) = viewport(given_viewport, raster.minus_one);
    // The program whose points are rasterized: an evaluation program in point mode, or the
    // vertex program of a draw of points.
    let pointed = if staged_primitives {
        None
    } else if tessellated {
        api_tes.as_ref().filter(|tes| tes.prepared.makes_points)
    } else {
        (mode == MESA_PRIM_POINTS).then_some(&api_vs)
    };
    let sized = backend.caps().features.contains(Features::POINT_SIZE);
    let squares = match (pointed, &geometry_shader) {
        // Points that are not rasterized, or that the host sizes, are not drawn as squares.
        _ if raster.discard || sized => None,
        (Some(before), _) => squares_for(context.programs, backend, before, &fs)?
            .map(|(before, geometry, at)| (Some(before), geometry, at, 0)),
        (None, Some(Drawn::Given(g))) if g.prepared.makes_points => {
            geometry_squares_for(context.programs, backend, g, &fs)?
                .map(|(geometry, at, block)| (None, geometry, at, block))
        }
        (None, Some(Drawn::Made(g))) if Drawn::Made(Rc::clone(g)).makes_points() => {
            let before = last_given(tessellated, &api_tes, &api_vs)?;
            passed_on_are_pixels(context.programs, backend, before, &fs)?;
            None
        }
        (None, _) => None,
    };
    let fragment_shader = &Drawn::Given(Rc::clone(&fs));
    // Where the squares read their block: 0 for the squares' own geometry program, another for a
    // geometry program rewritten to make them.
    let api_vs = &Drawn::Given(api_vs);
    let given_tes = api_tes.map(Drawn::Given);
    let (vs, tes, gs, point_coord, squares_block_at) = match squares {
        Some((before, geometry, at, block)) => {
            backend.record_slow_path(SlowPath::PointsAsQuads);
            let (vs, tes) = match before {
                Some(before) if tessellated => (api_vs.clone(), Some(before)),
                Some(before) => (before, given_tes),
                None => (api_vs.clone(), given_tes),
            };
            (vs, tes, Some(geometry), Some(at), block)
        }
        None => (api_vs.clone(), given_tes, geometry_shader.clone(), None, 0),
    };
    // One made to draw squares names the layer after their coordinate.
    let named_layer = gs.as_ref().and_then(Drawn::named_layer);
    if transform.half_z {
        backend.record_slow_path(SlowPath::ClipDepthRewrite);
    }
    if transform.reverse_z {
        backend.record_slow_path(SlowPath::ViewportDepthFlip);
    }
    let fragment = Variant {
        targets: target_kinds(context.framebuffer),
        second_source: second_source_alpha(
            backend,
            &blend.desc,
            context.framebuffer,
            bound.blend_color,
        ),
        samples: if fs.prepared.reads_sample_positions
            || fs.prepared.fetches_target
            || fs.prepared.writes_sample_mask
        {
            context.framebuffer.target_samples
        } else {
            0
        },
        named_layer,
        point_coord,
        ..Variant::sampling(&context.stages.get(Stage::Fragment))
    };
    if fragment.second_source.is_some() {
        backend.record_slow_path(SlowPath::BlendInShader);
    }
    let programs = &mut *context.programs;
    // The fragment program first: the last stage's outputs are interpolated as its inputs.
    let built_fragment = programs.built_for(backend, fragment_shader, &fragment)?;
    if early_tests_matter(
        built_fragment.early_tests,
        context.framebuffer.depth.is_some(),
        depth_stencil.depth || depth_stencil.stencil,
    ) {
        return refused(format_args!(
            "early depth and stencil tests a fragment program forces before its storage writes, \
             discards or depth (EarlyTestsInShader, not built)"
        ));
    }
    let inputs = built_fragment.inputs.clone();
    let read: Vec<u32> = inputs.iter().map(|&(location, ..)| location).collect();
    // The stage helper's primitives are listed turned where the draw takes flat values it reads
    // from the other vertex.
    let staged_provoking = Provoking {
        api: raster.provoking,
        host: if flat_inputs(&inputs) {
            raster.host_provoking
        } else {
            raster.provoking
        },
    };
    let (pulled, paths) = pulled_inputs(elements, bound.vertex_buffers, info, draws);
    let vertex = Variant {
        transform,
        unclipped: raster.unclipped,
        interpolation: inputs.clone(),
        pulled: pulled
            .iter()
            .filter_map(|&l| Some((l, elements.format(l)?)))
            .collect(),
        packed: elements.packed.clone(),
        ..Variant::sampling(&context.stages.get(Stage::Vertex))
    };
    let vertex = fit_input_kinds(programs, backend, &vs, vertex, elements)?;
    // The program fetches the inputs of other kinds as well, so the draw binds their streams too.
    let pulled: Vec<u32> = vertex
        .pulled
        .iter()
        .map(|&(location, _)| location)
        .collect();
    // The geometry program takes the position's transform, the vertex program's streamed as
    // written.
    let geometry = Variant {
        transform,
        unclipped: raster.unclipped,
        interpolation: inputs,
        named_layer,
        ..Variant::sampling(&context.stages.get(Stage::Geometry))
    };
    // The evaluation program draws the tessellated points with the position's transform, for its
    // control program's patches; before a geometry program, which takes its position as a vertex
    // program's, it only runs in the stage helper, untransformed.
    let last = gs.is_none();
    let evaluation = Variant {
        transform: if last {
            transform
        } else {
            PositionTransform::default()
        },
        unclipped: if last { raster.unclipped } else { 0 },
        interpolation: geometry.interpolation.clone(),
        points_in: tcs
            .as_ref()
            .map_or(0, |tcs| tcs.prepared.control_points_out),
        ..Variant::sampling(&context.stages.get(Stage::TessEvaluation))
    };
    let (first_shader, first_variant, first_stage) = match (&gs, &tes) {
        (Some(gs), _) => (gs, geometry.clone(), Stage::Geometry),
        (None, Some(tes)) => (tes, evaluation.clone(), Stage::TessEvaluation),
        (None, None) => (&vs, vertex.clone(), Stage::Vertex),
    };
    let written = &programs
        .built_for(backend, first_shader, &first_variant)?
        .outputs;
    let unwritten: Vec<u32> = read.into_iter().filter(|l| !written.contains(l)).collect();
    let fragment = Variant {
        unwritten,
        ..fragment
    };
    programs.built_for(backend, fragment_shader, &fragment)?;
    if first_variant.swizzled() || fragment.swizzled() {
        backend.record_slow_path(SlowPath::SwizzleInShader);
    }
    if first_variant.border != 0 || fragment.border != 0 {
        backend.record_slow_path(SlowPath::BorderInShader);
    }
    if first_variant.lod_bias != 0 || fragment.lod_bias != 0 {
        backend.record_slow_path(SlowPath::LodBiasInShader);
    }
    if !vertex.packed.is_empty() {
        backend.record_slow_path(SlowPath::VertexFormatConverted);
    }
    let made = if let (Some(tes), Some(tcs)) = (&tes, tcs) {
        let Some(d) = draws.first() else {
            return Ok(());
        };
        backend.record_slow_path(SlowPath::TessellationAsCompute);
        let control = Variant {
            points_in: u32::from(context.bound.patch_vertices),
            ..Variant::sampling(&context.stages.get(Stage::TessControl))
        };
        let tcs = Drawn::Given(tcs);
        let stages = [(&vs, &vertex), (&tcs, &control), (tes, &evaluation)];
        let geometry_stage = gs.as_ref().map(|g| (g, &geometry));
        // Squares made after tessellation would stream and count squares, not the API's points.
        if point_coord.is_some() {
            if context.streams.active() || context.queries.counts_primitives() {
                return refused(format_args!(
                    "points drawn as squares after tessellation or a geometry program while \
                     streaming or counting (not built)"
                ));
            }
            context.stages.square = Some((squares_block_at, square_block(given_viewport, raster)));
        }
        let made = run_tessellated(
            context,
            backend,
            stages,
            geometry_stage,
            elements,
            (info, d),
            staged_provoking,
        )?;
        match made {
            Some(made) => Some(made),
            None => return Ok(()),
        }
    } else if gs.is_none() {
        for path in paths {
            backend.record_slow_path(path);
        }
        for d in draws {
            run_stages(
                context,
                backend,
                (&vs, &vertex),
                None,
                elements,
                (info, d),
                staged_provoking,
            )?;
        }
        None
    } else {
        let (Some(d), Some(gs)) = (draws.first(), &gs) else {
            return Ok(());
        };
        let (vertex_stage, geometry_stage) = ((&vs, &vertex), (gs, &geometry));
        let made = match point_coord {
            None => run_stages(
                context,
                backend,
                vertex_stage,
                Some(geometry_stage),
                elements,
                (info, d),
                staged_provoking,
            )?,
            Some(_) => {
                let square = square_block(given_viewport, raster);
                // A rewritten geometry program would stream and count squares, not its points.
                if staged_primitives
                    && (context.streams.active() || context.queries.counts_primitives())
                {
                    return refused(format_args!(
                        "points drawn as squares after tessellation or a geometry program while \
                         streaming or counting (not built)"
                    ));
                }
                run_stages(
                    context,
                    backend,
                    (api_vs, &vertex),
                    None,
                    elements,
                    (info, d),
                    staged_provoking,
                )?;
                let stages = (vertex_stage, geometry_stage);
                draw_squares(
                    context,
                    backend,
                    stages,
                    elements,
                    (info, d),
                    staged_provoking,
                    (squares_block_at, square),
                )?
            }
        };
        match made {
            Some(made) => Some(made),
            None => return Ok(()),
        }
    };
    // The stage helper counted what it streamed and what a geometry program made, but squares; of
    // patches nothing is counted here.
    let unstaged = gs.is_none() || point_coord.is_some();
    if unstaged && streamed(context, api_vs)?.0 != Streamed::Written {
        context.queries.count_drawn(
            mode,
            draws.iter().map(|d| d.count),
            info.instance_count,
            info.restart.is_some(),
        )?;
    }
    let topology = match &made {
        Some(m) => m.out.topology,
        None => api_topology.ok_or("a primitive the screen does not report")?,
    };
    // Points drawn as squares are points still, which nothing culls.
    let squared = point_coord.is_some();
    if raster.discard || (raster.cull_both && triangles(topology) && !squared) {
        return Ok(());
    }
    // A counted occlusion query draws each host draw again with the fragment program's counting
    // form.
    let counting_program = if context.queries.counter().is_some() {
        let counting = Variant {
            counting: true,
            ..fragment.clone()
        };
        let first = Conversion::of(first_shader, &first_variant);
        let made = counting_program(context.programs, backend, first, fragment_shader, counting);
        Some(made?)
    } else {
        None
    };
    let bound = &context.bound;
    let programs = &mut *context.programs;
    let program_key = ProgramKey {
        first: Conversion::of(first_shader, &first_variant),
        fragment: Conversion::of(fragment_shader, &fragment),
    };
    let built = [&program_key.first, &program_key.fragment].map(|key| &programs.built[key]);
    // Flat values from the vertex OpenGL names where the host takes the other: indices rewritten
    // (the stage helper turned what it made already).
    let flat_from_other = raster.provoking != raster.host_provoking
        && flat_inputs(&built[1].inputs)
        && topology != Topology::PointList;
    let provoking = flat_from_other.then_some(Provoking {
        api: raster.provoking,
        host: raster.host_provoking,
    });
    let fragment_second_source = fragment.second_source.is_some();
    if let Entry::Vacant(slot) = programs.programs.entry(program_key.clone()) {
        #[cfg(test)]
        made_for(slot.key());
        slot.insert(
            backend
                .create_program(&Program::Render {
                    vertex: built[0]
                        .shader
                        .as_ref()
                        .ok_or("a drawn program without its shader")?,
                    fragment: Some(
                        built[1]
                            .shader
                            .as_ref()
                            .ok_or("a fragment program without its shader")?,
                    ),
                })
                .map_err(|e| format!("a program: {e:?}"))?,
        );
    }
    // Behind a geometry program the vertex stage ran already: the draw binds the fragment stage's.
    // Behind tessellation the evaluation program draws, with its own resources.
    let both = [(first_stage, built[0]), (Stage::Fragment, built[1])];
    let (fetched, drawn) = match &made {
        Some(_) if first_stage == Stage::TessEvaluation => (Vec::new(), &both[..]),
        Some(_) => (Vec::new(), &both[1..]),
        None => (
            fetched_streams(
                backend,
                elements,
                context.bound.vertex_buffers,
                &pulled,
                info,
            )?,
            &both[..],
        ),
    };
    let mut images = Images::new(context.retired);
    if fragment_shader.fetches_target() {
        context
            .tracker
            .close(backend)
            .map_err(|e| format!("closing the pass for a copy: {e:?}"))?;
        let target: Option<&Attached<B>> =
            context.framebuffer.colors.first().and_then(Option::as_ref);
        let target = target.ok_or("a program fetching a target that is not bound")?;
        images.fetch_target(backend, target)?;
    }
    close_for_copies(context.tracker, backend, &context.stages, drawn)?;
    let mut sets = binding_sets(
        backend,
        &context.stages,
        drawn,
        &fetched,
        StageSet::VERTEX,
        &mut images,
    )?;
    // The evaluation program reads the patches and points from the helper set.
    if let Some(t) = made.as_ref().and_then(|m| m.out.tessellated.as_ref()) {
        if sets[HELPER_SET as usize].is_some() {
            return refused(format_args!(
                "helper constants in an evaluation or fragment program behind tessellation (not \
                 built)"
            ));
        }
        let entries = [
            domain_read::<B>(DOMAIN_PATCHES_BINDING, &t.patches),
            domain_read::<B>(DOMAIN_POINTS_BINDING, &t.points),
        ];
        let set = backend
            .create_binding_set(&entries)
            .map_err(|e| format!("the tessellated points' set: {e:?}"))?;
        sets[HELPER_SET as usize] = Some(images.passing.keep(set, Object::BindingSet));
    }
    // Behind a geometry program naming layers each run's helper set holds the fragment
    // program's helper constants beside the pass-through's.
    let layered = match &made {
        Some(m) if m.selects => {
            let storage_align = u64::from(backend.caps().limits.min_storage_offset_alignment);
            let fragment = (built[1].helper_size != 0)
                .then(|| {
                    helper_block(
                        built[1],
                        &context.stages.get(Stage::Fragment),
                        &[],
                        storage_align,
                    )
                })
                .transpose()?;
            Some(LayeredHelpers {
                fragment,
                size: passthrough_helper_size(built[0])?,
            })
        }
        _ => None,
    };
    let pulled_mask = pulled.iter().fold(0, |mask, l| mask | 1 << l);
    let layout = match &made {
        Some(m) => m.layout.clone(),
        None => elements.block(backend, pulled_mask)?,
    };
    let program = programs.programs[&program_key].clone();
    let alpha_to_coverage = blend.desc.alpha_to_coverage;
    let (blend, alpha_constant) = blend_for(
        backend,
        blend,
        context.framebuffer,
        bound.blend_color,
        fragment_second_source,
    );
    let bound = &context.bound;
    let [.., alpha] = bound.blend_color;
    let blend_constant = if alpha_constant {
        [alpha; COLOR_CHANNELS]
    } else {
        bound.blend_color
    };
    let mut streams = Vec::new();
    match &made {
        Some(m) if m.out.tessellated.is_some() => {}
        Some(m) => streams.push(Some(VertexBinding {
            buffer: &m.out.buffer,
            offset: 0,
        })),
        None => {
            for (i, stream) in bound.vertex_buffers.iter().enumerate() {
                let read =
                    elements.desc.attributes.iter().flatten().any(|a| {
                        usize::from(a.stream) == i && pulled_mask & (1 << a.location) == 0
                    });
                let stream = stream.as_ref().filter(|_| read);
                streams.push(stream.and_then(|s| {
                    Some(VertexBinding {
                        buffer: s.resource.buffer()?,
                        offset: stream_start(elements, i, s, info),
                    })
                }));
            }
        }
    }
    let fan = matches!(topology, Topology::TriangleFan | Topology::LineLoop);
    let restart = match &made {
        Some(m) => m.out.index_offset.is_some(),
        None => info.restart.is_some(),
    };
    // Indices in a buffer the host cannot draw as they are (a fan or loop, flat values from the
    // other vertex, restart in a list or at another index, 8-bit indices the back end lacks): read
    // back now (`ReadBackWait`), then converted as the program's own.
    let rewritten_on_host = made.is_none()
        && (fan
            || drops_adjacency
            || provoking.is_some()
            || indices::restarts_otherwise(mode, restart)
            // Restart at an index other than the largest, where the host restarts, or none asked for
            // where it does and a vertex has that number.
            || info.restarts_elsewhere()
            || cut_unasked(backend, topology, info, elements, bound.vertex_buffers, draws)
            || needs_widening(backend, info.format));
    let read = if rewritten_on_host && matches!(info.indices, Indices::Buffer(_)) {
        Some(read_indices(context.tracker, backend, info, draws)?)
    } else {
        None
    };
    // Targets drawn through twins see their textures as they are now.
    context
        .framebuffer
        .copy_into_twins(context.tracker, backend)?;
    // A layered framebuffer is drawn a layer at a time (`LayerSplit`), each run into that
    // layer's targets; another draws once.
    let runs = match &layered {
        Some(_) => context.framebuffer.layer_count(),
        None => 1,
    };
    if runs > 1 {
        backend.record_slow_path(SlowPath::LayerSplit);
        if !context.framebuffer.twins.is_empty() {
            return refused(format_args!(
                "a layered target drawn through a twin (not built)"
            ));
        }
    }
    let kept = (runs > 1).then(|| context.tracker.targets().cloned());
    let mut each = 0..runs;
    let drawn = each.try_for_each(|run| -> Result<(), String> {
        if run > 0 {
            let (targets, views, _) = context.framebuffer.layer_targets(
                backend,
                run,
                &mut Vec::new(),
                context.retired,
            )?;
            for view in views {
                images.passing.hold(Object::TextureView(view));
            }
            context
                .tracker
                .set_targets(backend, targets)
                .map_err(|e| format!("a layer's targets: {e:?}"))?;
        }
        if let Some(helpers) = &layered {
            sets[HELPER_SET as usize] =
                Some(helpers.set(backend, run, runs, &mut images.passing)?);
        }
        let mut scissors = Vec::new();
        let area = context
            .tracker
            .before_draw(backend, &[])
            .map_err(|e| format!("{e:?}"))?;
        // Before any is set it is empty.
        let corners = |s: &ScissorState| [s.minx, s.miny, s.maxx, s.maxy];
        let [x, y, right, top] = bound.scissor.map(corners).unwrap_or_default();
        let scissor = ScissorRect {
            x,
            y,
            width: right.saturating_sub(x),
            height: top.saturating_sub(y),
        };
        match (raster.scissor, area) {
            (true, Some(area)) => cut_scissors(&[scissor], area, &mut scissors),
            (true, None) => scissors.push(scissor),
            (false, Some(area)) => scissors.push(area),
            (false, None) => {}
        }
        let samples = context.framebuffer.target_samples;
        let all = u32::MAX.unbounded_shr(u32::BITS.saturating_sub(samples));
        let mask = Some(bound.sample_mask & all).filter(|&m| samples != 1 && m != all);
        let blocks = masked_blocks(backend, raster, mask, squared)?;
        let bound = &context.bound;
        let passes = face_passes(
            backend,
            depth_stencil,
            &blocks,
            raster.cull,
            triangles(topology) && !squared,
            bound.stencil_ref,
        )?;
        let mut counting = match &counting_program {
            Some(program) => Some(Counting {
                counter: context.queries.counter().ok_or("the count of samples")?,
                tracker: &mut *context.tracker,
                program,
                alpha_to_coverage,
                writes_depth_stencil: depth_stencil.depth || depth_stencil.stencil,
                instances_step_by_one: elements.instances_step_by_one(),
            }),
            None => None,
        };
        for (depth_stencil, block, stencil_reference) in passes {
            // What each draw of it draws is its own.
            let pass = DrawCall {
                program: &program,
                blend: &blend,
                depth_stencil,
                raster: block,
                vertex_layout: &layout,
                bindings: std::array::from_fn(|set| sets[set].as_ref()),
                vertex_buffers: &streams,
                index: None,
                topology,
                restart,
                viewports: std::slice::from_ref(&viewport),
                scissors: &scissors,
                blend_constant,
                stencil_reference,
                immediates: &[],
                range: DrawRange::Vertices {
                    first: 0,
                    count: 0,
                    first_instance: 0,
                    instances: 0,
                },
            };
            match &made {
                Some(m) => draw_made(backend, &mut counting, &pass, &m.out)?,
                None => draw_ranges(
                    backend,
                    &mut counting,
                    &pass,
                    info,
                    draws,
                    read.as_ref(),
                    raster.host_provoking,
                    provoking,
                    drops_adjacency,
                )?,
            }
        }
        Ok(())
    });
    // Whatever became of the runs, the framebuffer's own targets are the next work's.
    if let Some(kept) = kept {
        context
            .tracker
            .put_back(backend, kept)
            .map_err(|e| format!("the framebuffer's targets: {e:?}"))?;
    }
    drawn?;
    images.finish(context.tracker, backend)?;
    context
        .framebuffer
        .copy_back_twins(context.tracker, backend)
}

/// Whether a topology draws triangles, which have faces.
fn triangles(topology: Topology) -> bool {
    matches!(
        topology,
        Topology::TriangleList | Topology::TriangleStrip | Topology::TriangleFan
    )
}

/// What the geometry stage made of one range of a draw: the stage helper's output, and the vertex
/// layout it is drawn with.
struct Made<B: Gpu> {
    out: FinalDraw<B>,
    layout: B::VertexLayout,
    /// Its geometry program names layers: it is drawn once a layer of a layered framebuffer
    /// (`LayerSplit`), its pass-through keeping the primitives naming the run's.
    selects: bool,
}

/// The helper constants of the draw of a geometry program naming layers, but the run's.
struct LayeredHelpers {
    /// The fragment program's block, where it has one.
    fragment: Option<Vec<u8>>,
    /// The bytes of the pass-through's block.
    size: u32,
}

impl LayeredHelpers {
    /// The helper set of run `run` of a framebuffer of `count` layers (one where it is not layered:
    /// every primitive is then drawn in the one run, as OpenGL draws it).
    fn set<B: Gpu>(
        &self,
        backend: &mut B,
        run: u32,
        count: u32,
        passing: &mut Passing<B>,
    ) -> Result<B::BindingSet, String> {
        let mut block = vec![0; self.size as usize];
        for slot in PASSTHROUGH_HELPERS.iter().chain([&PASSTHROUGH_LAYER_COUNT]) {
            let word: u32 = match slot.value {
                HelperValue::Layer => run,
                HelperValue::LayerCount => count,
                // OpenGL ES draws through one viewport.
                HelperValue::Viewport => 0,
                other => return Err(format!("the pass-through's helper constant {other:?}")),
            };
            let at = slot.offset as usize;
            block
                .get_mut(at..at + size_of::<u32>())
                .ok_or("a pass-through's helper block without its run")?
                .copy_from_slice(&word.to_le_bytes());
        }
        let mut blocks = vec![(Stage::Vertex, block)];
        blocks.extend(self.fragment.clone().map(|b| (Stage::Fragment, b)));
        let set = helper_set(backend, &blocks, StageSet::VERTEX, passing)?;
        Ok(set.ok_or("a run's helper set")?)
    }
}

/// Where a geometry program's converted forms hold its pass-through.
const PASSTHROUGH_MODULE: usize = 1;

/// The bytes of the helper block a geometry program's pass-through reads its run from.
fn passthrough_helper_size<B: Gpu>(built: &Built<B>) -> Result<u32, String> {
    let module = &built
        .converted
        .as_ref()
        .and_then(|c| c.modules.get(PASSTHROUGH_MODULE))
        .ok_or("a geometry program without its pass-through")?
        .module;
    let binding = wcontainers_gpu::shader::ShaderStage::helper_binding(ShaderStage::Vertex);
    Ok(module
        .global_variables
        .iter()
        .find(|(_, g)| {
            g.binding
                .as_ref()
                .is_some_and(|b| b.group == HELPER_SET && b.binding == binding)
        })
        .map(|(_, g)| module.types[g.ty].inner.size(module.to_ctx()))
        .ok_or("a pass-through without its run's helper constants")?)
}

/// The program a counted occlusion query draws a draw again with: the first stage's program, as
/// drawn, and `counting`, the fragment program's variant of its counting form.
fn counting_program<B: Gpu>(
    programs: &mut Programs<B>,
    backend: &mut B,
    first: Conversion,
    fragment: &Drawn,
    counting: Variant,
) -> Result<B::Program, String> {
    programs.built_for(backend, fragment, &counting)?;
    let key = ProgramKey {
        first,
        fragment: Conversion::of(fragment, &counting),
    };
    if let Some(program) = programs.programs.get(&key) {
        return Ok(program.clone());
    }
    let shader = |built: &Built<B>| {
        built
            .shader
            .clone()
            .ok_or("a counted program without its shader")
    };
    let vertex = shader(&programs.built[&key.first])?;
    let counting = shader(&programs.built[&key.fragment])?;
    let program = backend
        .create_program(&Program::Render {
            vertex: &vertex,
            fragment: Some(&counting),
        })
        .map_err(|e| format!("a counting program: {e:?}"))?;
    #[cfg(test)]
    made_for(&key);
    programs.programs.insert(key, program.clone());
    Ok(program)
}

/// A counted occlusion query's part in a draw (`OcclusionCountReplay`): each host draw is kept by
/// the occlusion counter, drawn, and counted at once with the fragment program's counting form, as
/// what it reads from the rings stays valid only until their next write.
struct Counting<'a, B: Gpu> {
    counter: &'a mut OcclusionCounter<B>,
    tracker: &'a mut PassTracker<B>,
    program: &'a B::Program,
    alpha_to_coverage: bool,
    /// The depth or stencil test is on, so the draw may write them.
    writes_depth_stencil: bool,
    /// No stream the device reads by instance steps by more than one: the draw's later instances
    /// alone read what they read in it.
    instances_step_by_one: bool,
}

/// Draws `call`, counted where a counted query runs.
fn host_draw<B: Gpu>(
    backend: &mut B,
    counting: &mut Option<Counting<'_, B>>,
    call: &DrawCall<'_, B>,
) -> Result<(), String> {
    let Some(c) = counting else {
        backend.draw(call);
        return Ok(());
    };
    let counted = CountedDraw {
        counting: c.program,
        alpha_to_coverage: c.alpha_to_coverage,
        writes_depth_stencil: c.writes_depth_stencil,
        instances_step_by_one: c.instances_step_by_one,
    };
    let failed = |e| format!("a counted draw: {e:?}");
    c.counter
        .draw(backend, c.tracker, call, &counted)
        .map_err(failed)?;
    // Keeping a draw that writes depth or stencil copies the target first, outside the pass.
    c.tracker.before_draw(backend, &[]).map_err(failed)?;
    backend.draw(call);
    c.counter.flush(backend, c.tracker).map_err(failed)
}

/// The draw of what the stage helper made, as `pass` binds it otherwise: its vertices from the
/// helper's buffer as stream 0, through its indices (32-bit, strips restarting) where it gives them.
fn draw_made<B: Gpu>(
    backend: &mut B,
    counting: &mut Option<Counting<'_, B>>,
    pass: &DrawCall<'_, B>,
    out: &FinalDraw<B>,
) -> Result<(), String> {
    // Tessellated points: an indexed indirect draw the tessellator wrote, its indices at the
    // buffer's start, without vertex streams.
    if let Some(t) = &out.tessellated {
        return host_draw(
            backend,
            counting,
            &DrawCall {
                index: Some(IndexBinding {
                    buffer: &out.buffer,
                    offset: 0,
                    format: IndexFormat::U32,
                }),
                range: DrawRange::IndexedIndirect {
                    args: &t.arguments,
                    offset: 0,
                },
                ..*pass
            },
        );
    }
    let index = out.index_offset.map(|offset| IndexBinding {
        buffer: &out.buffer,
        offset,
        format: IndexFormat::U32,
    });
    let range = match index {
        Some(_) => DrawRange::Indexed {
            first: 0,
            count: out.count,
            base_vertex: 0,
            first_instance: 0,
            instances: 1,
        },
        None => DrawRange::Vertices {
            first: 0,
            count: out.count,
            first_instance: 0,
            instances: 1,
        },
    };
    host_draw(
        backend,
        counting,
        &DrawCall {
            index,
            range,
            ..*pass
        },
    )
}

/// The stage helper's topology of a Gallium primitive, adjacency included; none for a fan or loop.
fn stage_topology(mode: mesa_prim) -> Option<InputTopology> {
    Some(match mode {
        MESA_PRIM_LINES_ADJACENCY => InputTopology::LineListAdjacency,
        MESA_PRIM_LINE_STRIP_ADJACENCY => InputTopology::LineStripAdjacency,
        MESA_PRIM_TRIANGLES_ADJACENCY => InputTopology::TriangleListAdjacency,
        MESA_PRIM_TRIANGLE_STRIP_ADJACENCY => InputTopology::TriangleStripAdjacency,
        _ => return topology(mode).and_then(input_topology),
    })
}

/// The indices of one range of a draw behind a geometry program, as the stage helper takes them.
enum HelperIndices {
    /// The draw's own: none, or its index buffer.
    Own,
    /// Lists made on the host from the draw's vertices or indices.
    Rewritten(indices::Rewritten),
    /// Not one whole primitive.
    Nothing,
}

/// Lists made on the host where the stage helper cannot take a draw's own indices: a fan or loop,
/// indices in the program's memory or of 8 bits, restart in a list or at an index other than the
/// largest, an indexed strip without restart (the helper restarts strips at the largest index,
/// as Direct3D does), or a triangle strip whose odd triangles OpenGL orders otherwise. The
/// vertices keep OpenGL's order for its provoking vertex `provoking` (Mesa's index translator
/// with it as both conventions).
fn helper_indices<B: Gpu>(
    tracker: &mut PassTracker<B>,
    backend: &mut B,
    info: &Call<'_, B>,
    d: &DrawStartCountBias,
    provoking: ProvokingVertex,
) -> Result<HelperIndices, String> {
    let mode = info.mode;
    let fan = stage_topology(mode).is_none();
    let strip = matches!(
        mode,
        MESA_PRIM_LINE_STRIP
            | MESA_PRIM_TRIANGLE_STRIP
            | MESA_PRIM_LINE_STRIP_ADJACENCY
            | MESA_PRIM_TRIANGLE_STRIP_ADJACENCY
    );
    let indexed = info.indexed();
    let restarts = indexed && (info.restart.is_some() != strip || info.restarts_elsewhere());
    // The helper reads 16- and 32-bit indices.
    let widened = info.format == IndexFormat::U8;
    // The helper gives an odd triangle of a strip its first vertex first, as Direct3D does;
    // OpenGL with the last vertex provoking gives it the strip's order of its first two.
    let reordered = provoking == ProvokingVertex::Last
        && matches!(
            mode,
            MESA_PRIM_TRIANGLE_STRIP | MESA_PRIM_TRIANGLE_STRIP_ADJACENCY
        );
    let in_memory = matches!(info.indices, Indices::Memory(_));
    if !(fan || reordered || restarts || widened || in_memory) {
        return Ok(HelperIndices::Own);
    }
    let paths = [
        (fan, SlowPath::FanConverted),
        (reordered, SlowPath::ProvokingRewrite),
        (restarts, SlowPath::RestartRewrite),
        (widened, SlowPath::IndexWidened),
    ];
    for (_, path) in paths.into_iter().filter(|&(taken, _)| taken) {
        backend.record_slow_path(path);
    }
    let read;
    let conventions = (provoking, provoking);
    let largest = backend.caps().limits.max_buffer_size;
    let rewritten = if !indexed {
        indices::generated(mode, d.start, d.count, true, conventions, largest)
    } else {
        let bytes = match info.memory(d)? {
            Some(bytes) => bytes,
            None => {
                (read, _) = read_indices(tracker, backend, info, std::slice::from_ref(d))?;
                read.as_slice()
            }
        };
        let restart = info.restart;
        indices::translated(
            mode,
            bytes,
            info.format,
            restart,
            true,
            conventions,
            largest,
        )
    };
    Ok(rewritten?.map_or(HelperIndices::Nothing, HelperIndices::Rewritten))
}

/// The geometry program drawing a vertex or evaluation program's points as squares for a
/// back end that draws points of one size (`PointsAsQuads`), the program before
/// it (`vs` or its copy also writing its point size where the squares read it), and where the
/// squares pass `gl_PointCoord`; `None` for points of one pixel.
fn squares_for<B: Gpu>(
    programs: &mut Programs<B>,
    backend: &B,
    vs: &Rc<Shader>,
    fs: &Shader,
) -> Result<Option<(Drawn, Drawn, u32)>, String> {
    // After every generic location either program uses.
    let at = vs.prepared.generic_end.max(fs.prepared.generic_end);
    let key = SquaresKey {
        program: vs.prepared.key,
        at,
    };
    let made = match programs.squares.entry(key) {
        Entry::Occupied(made) => made.into_mut(),
        Entry::Vacant(slot) => {
            #[cfg(test)]
            made_for(&key);
            let largest = crate::caps::largest_point_size(backend.caps());
            let made = vs.prepared.points_as_squares(at, largest);
            slot.insert(squares_made(made.map_err(|e| e.to_string())?, vs.stage)?)
        }
    };
    let Some(made) = wide(made, backend, at)? else {
        return Ok(None);
    };
    let Some(geometry) = &made.geometry else {
        return refused(format_args!(
            "points drawn as squares from a program writing clip distances or outputs at \
             offsets known only when run (not built)"
        ));
    };
    let before = match &made.before {
        Some(copy) => Drawn::Made(Rc::clone(copy)),
        None => Drawn::Given(Rc::clone(vs)),
    };
    Ok(Some((before, Drawn::Made(Rc::clone(geometry)), at)))
}

/// What the compiler made of points drawn as squares after a program of stage `before`, kept: none
/// where every point is one pixel, which the back end draws itself.
fn squares_made(
    made: MadeSquares<Bridge>,
    before_stage: Stage,
) -> Result<Option<Box<Squares>>, String> {
    let kept = |stage, made| {
        MadeShader::new(stage, made, Ok(None), false)
            .map_err(|e| format!("points drawn as squares: {e}"))
    };
    Ok(match made {
        MadeSquares::OnePixel => None,
        MadeSquares::Refused => Some(Box::new(Squares {
            before: None,
            geometry: None,
        })),
        MadeSquares::Made { before, geometry } => Some(Box::new(Squares {
            before: before.map(|copy| kept(before_stage, copy)).transpose()?,
            geometry: Some(kept(Stage::Geometry, geometry)?),
        })),
    })
}

/// The squares `made`, none where every point is one pixel; refused where the host passes no
/// `gl_PointCoord` at location `at`.
fn wide<'m, B: Gpu>(
    made: &'m Option<Box<Squares>>,
    backend: &B,
    at: u32,
) -> Result<Option<&'m Squares>, String> {
    let Some(made) = made else {
        return Ok(None);
    };
    if !crate::caps::point_coordinate_passes(&backend.caps().limits, at) {
        return refused(format_args!(
            "points drawn as squares passing gl_PointCoord at location {at}, past the host's"
        ));
    }
    Ok(Some(made))
}

/// The program st/mesa handed over that runs last before the rasterizer or a geometry program.
fn last_given<'s>(
    tessellated: bool,
    tes: &'s Option<Rc<Shader>>,
    vs: &'s Rc<Shader>,
) -> Result<&'s Rc<Shader>, String> {
    match tessellated {
        true => Ok(tes
            .as_ref()
            .ok_or("a draw without its evaluation program")?),
        false => Ok(vs),
    }
}

/// Refuses points of `before`, passed on by a pass-through geometry program, that are larger than one
/// pixel: squares of a program the driver's steps made are not built.
fn passed_on_are_pixels<B: Gpu>(
    programs: &mut Programs<B>,
    backend: &B,
    before: &Rc<Shader>,
    fs: &Shader,
) -> Result<(), String> {
    match squares_for(programs, backend, before, fs)? {
        None => Ok(()),
        Some(_) => refused(format_args!(
            "points of a program using storage drawn as squares (not built)"
        )),
    }
}

/// A geometry program whose output is points rewritten to draw them as squares where the back end
/// draws points of one size and these are larger (`PointsAsQuads`), where it passes
/// `gl_PointCoord`, and the uniform block its squares read (after every one the screen reports,
/// which leaves one of the host's free); `None` for points of one pixel.
fn geometry_squares_for<B: Gpu>(
    programs: &mut Programs<B>,
    backend: &B,
    gs: &Shader,
    fs: &Shader,
) -> Result<Option<(Drawn, u32, u32)>, String> {
    let at = gs.prepared.generic_end.max(fs.prepared.generic_end);
    let block = crate::caps::uniform_blocks(backend.caps());
    let key = SquaresKey {
        program: gs.prepared.key,
        at,
    };
    let made = match programs.squares.entry(key) {
        Entry::Occupied(made) => made.into_mut(),
        Entry::Vacant(slot) => {
            #[cfg(test)]
            made_for(&key);
            let largest = crate::caps::largest_point_size(backend.caps());
            let made = gs.prepared.geometry_points_as_squares(at, largest, block);
            slot.insert(squares_made(made.map_err(|e| e.to_string())?, gs.stage)?)
        }
    };
    let Some(made) = wide(made, backend, at)? else {
        return Ok(None);
    };
    let Some(geometry) = &made.geometry else {
        return refused(format_args!(
            "points of a geometry program drawn as squares where it writes clip distances, \
             outputs at offsets known only when run or to several streams, or emits with counters \
             (not built)"
        ));
    };
    Ok(Some((Drawn::Made(Rc::clone(geometry)), at, block)))
}

/// The uniform block of a point's square (`Nir::point_square`): the size of points whose program writes
/// none (every one writes it, as the screen has st/mesa do: `point_size_fixed`), half a pixel's
/// clip-space length over w in x and in y (signed as the viewport's scale), and the direction of
/// `gl_PointCoord`'s t.
fn square_block<B: Gpu>(viewport: &ViewportState, raster: &Raster<B>) -> Vec<u8> {
    let [sx, sy, _] = viewport.scale;
    let words: [f32; SQUARE_WORDS] = [
        ONE_PIXEL,
        HALF_PIXEL / sx,
        HALF_PIXEL / sy,
        if raster.point_coord_down {
            COORD_T_DOWN
        } else {
            -COORD_T_DOWN
        },
    ];
    words.iter().flat_map(|w| w.to_ne_bytes()).collect()
}

/// What becomes of the primitives the last stage before the rasterizer makes, beside their drawing.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Streamed {
    Not,
    /// Written to the bound targets, and counted.
    Written,
    /// Counted alone, by the stream stage run without buffers.
    Counted,
}

/// What is streamed of the program `last`, the last before the rasterizer, and the declaration its
/// stream stage is made with.
fn streamed<B: Gpu>(
    context: &Context<'_, B>,
    last: &Drawn,
) -> Result<(Streamed, Option<StreamOutput>), String> {
    let declared = last.streamed().clone()?;
    Ok(match declared {
        Some(declared) if context.streams.active() => (Streamed::Written, Some(declared)),
        _ if context.queries.counts_primitives() => (Streamed::Counted, Some(counted_only())),
        _ => (Streamed::Not, None),
    })
}

/// One range of points drawn as squares (`PointsAsQuads`): the stage helper runs the vertex
/// program and the geometry program making squares, which reads `block` as its uniform block
/// `at`, and neither streams nor counts what it makes (the API's points are counted as drawn).
fn draw_squares<B: Gpu>(
    context: &mut Context<'_, B>,
    backend: &mut B,
    (vertex, geometry): ((&Drawn, &Variant), (&Drawn, &Variant)),
    elements: &Elements<B>,
    range: (&Call<'_, B>, &DrawStartCountBias),
    provoking: Provoking,
    square: (u32, Vec<u8>),
) -> Result<Option<Made<B>>, String> {
    context.stages.square = Some(square);
    let counts = context.queries.hold();
    let made = run_stages(
        context,
        backend,
        vertex,
        Some(geometry),
        elements,
        range,
        provoking,
    );
    context.queries.resume(counts);
    made
}

/// One range of a draw run by the stage helper outside the pass: the vertex program, then the
/// geometry program where one is given (`GeometryAsCompute`), the last of them streamed to the
/// bound targets where stream output is active (`StreamOutAsCompute`). What a geometry program
/// made, to draw, its flat values from `provoking.host`; `None` without one, or where it made no
/// primitive.
fn run_stages<B: Gpu>(
    context: &mut Context<'_, B>,
    backend: &mut B,
    (vs, vertex): (&Drawn, &Variant),
    geometry: Option<(&Drawn, &Variant)>,
    elements: &Elements<B>,
    (info, d): (&Call<'_, B>, &DrawStartCountBias),
    provoking: Provoking,
) -> Result<Option<Made<B>>, String> {
    let last = geometry.map_or(vs, |(gs, _)| gs);
    let (streamed, declared) = streamed(context, last)?;
    if geometry.is_none() && streamed != Streamed::Written {
        return Ok(None);
    }
    let mode = info.mode;
    // A draw of no whole primitive records nothing, its statistics included.
    if indices::primitives(mode, d.count) == 0 {
        return Ok(None);
    }
    let host_indices = helper_indices(context.tracker, backend, info, d, provoking.api)?;
    let (topology, range_count) = match &host_indices {
        HelperIndices::Nothing => return Ok(None),
        HelperIndices::Own => (stage_topology(mode).ok_or("a fan or loop")?, d.count),
        HelperIndices::Rewritten(r) => (
            stage_topology(r.primitive).ok_or("rewritten indices of a fan or loop")?,
            r.count(),
        ),
    };
    context
        .tracker
        .close(backend)
        .map_err(|e| format!("{e:?}"))?;
    let (mut variant, locations) = streamed_variant(vertex, elements);
    if geometry.is_none() {
        variant.transform = RECORDED;
    }
    let programs = &mut *context.programs;
    programs.built_for(backend, vs, &variant)?;
    let key = StagedKey {
        vertex: Conversion::of(vs, &variant),
        geometry: geometry.map(|(gs, v)| Conversion::of(gs, v)),
        streams: declared.is_some(),
    };
    let built_vertex = &programs.built[&key.vertex];
    let built_geometry = key.geometry.as_ref().map(|key| &programs.built[key]);
    if built_geometry.is_some_and(|g| g.helper_size != 0) {
        return refused(format_args!(
            "helper constants in a geometry program (not built)"
        ));
    }
    let streams = context.bound.vertex_buffers;
    let fetched = fetched_streams(backend, elements, streams, &locations, info)?;
    let mut images = Images::new(context.retired);
    let vertex_sets = binding_sets(
        backend,
        &context.stages,
        &[(Stage::Vertex, built_vertex)],
        &fetched,
        StageSet::VERTEX.union(StageSet::COMPUTE),
        &mut images,
    )?;
    let geometry_sets = match built_geometry {
        Some(g) => binding_sets(
            backend,
            &context.stages,
            &[(Stage::Geometry, g)],
            &[],
            StageSet::COMPUTE,
            &mut images,
        )?,
        None => [const { None }; MAX_BINDING_SETS],
    };
    if !programs.staged.contains_key(&key) {
        let vertex_forms = built_vertex
            .converted
            .as_ref()
            .ok_or("a streamed program without its module")?;
        let geometry_forms = match built_geometry {
            Some(g) => Some(
                g.converted
                    .as_ref()
                    .ok_or("a geometry program without its forms")?,
            ),
            None => None,
        };
        let stages = Stages::new(backend, vertex_forms, geometry_forms, declared.as_ref())
            .map_err(|e| format!("the stage helper: {e:?}"))?;
        let desc = stages.vertex_layout();
        #[cfg(test)]
        made_for(&key);
        programs
            .staged
            .insert(key.clone(), Staged::new(backend, stages, desc)?);
    }
    let staged = programs.staged.get_mut(&key).ok_or("the stage helper")?;
    // Rewritten indices go to a buffer of the helper's, which it reads as storage.
    if let HelperIndices::Rewritten(r) = &host_indices {
        staged.write_indices(backend, r.indices())?;
    }
    let index = match &host_indices {
        HelperIndices::Rewritten(r) => Some(StageIndex {
            buffer: &staged.indices.as_ref().ok_or("the helper's indices")?.0,
            size: (r.indices().len() as u64).next_multiple_of(STORAGE_WORD),
            offset: 0,
            format: r.format,
        }),
        _ => info.index_buffer()?.map(|(buffer, bytes)| StageIndex {
            buffer,
            size: bytes,
            offset: 0,
            format: info.format,
        }),
    };
    let range = match (&host_indices, index.is_some()) {
        // Indices made from a draw without any name the vertices themselves.
        (HelperIndices::Rewritten(_), _) => DrawRange::Indexed {
            first: 0,
            count: range_count,
            base_vertex: if info.indexed() { d.index_bias } else { 0 },
            first_instance: 0,
            instances: info.instance_count,
        },
        (_, true) => DrawRange::Indexed {
            first: d.start,
            count: range_count,
            base_vertex: d.index_bias,
            first_instance: 0,
            instances: info.instance_count,
        },
        (_, false) => DrawRange::Vertices {
            first: d.start,
            count: range_count,
            first_instance: 0,
            instances: info.instance_count,
        },
    };
    let stream_output = match streamed {
        Streamed::Written => Some(context.streams.targets()?),
        Streamed::Counted => Some(context.streams.counted(backend)?),
        Streamed::Not => None,
    };
    if geometry.is_some() {
        staged
            .stages
            .provoking(backend, provoking.api, provoking.host)
            .map_err(|e| format!("the stage helper: {e:?}"))?;
    }
    let ran = staged.stages.run(
        backend,
        &StageDraw {
            vertex_sets: std::array::from_fn(|set| vertex_sets[set].as_ref()),
            geometry_sets: std::array::from_fn(|set| geometry_sets[set].as_ref()),
            index,
            topology,
            range,
            stream_output,
        },
    );
    images.finish(context.tracker, backend)?;
    let out = ran.map_err(|e: StageError| format!("the stage helper: {e:?}"))?;
    if streamed != Streamed::Not {
        let statistics = context.streams.statistics()?;
        context.queries.count_emitted(backend, statistics)?;
    }
    let made = match (out, &staged.layout) {
        (Some(out), Some(layout)) => Some(Made {
            out,
            layout: layout.clone(),
            selects: staged.stages.selects(),
        }),
        _ => None,
    };
    Ok(made)
}

/// One range of a draw through tessellation run by the stage helper outside the pass
/// (`TessellationAsCompute`): the vertex program, the control program and the tessellator, then
/// the evaluation program and the geometry program where one is given as compute work too, the
/// last of them streamed to the bound targets where stream output is active. What the evaluation
/// or geometry program draws, its flat values from `provoking.host`; `None` where the range holds
/// no whole patch. The control program's variant is completed here with its evaluation program's
/// tessellator.
fn run_tessellated<B: Gpu>(
    context: &mut Context<'_, B>,
    backend: &mut B,
    [(vs, vertex), (tcs, control), (tes, evaluation)]: [(&Drawn, &Variant); TESSELLATED.len()],
    geometry: Option<(&Drawn, &Variant)>,
    elements: &Elements<B>,
    (info, d): (&Call<'_, B>, &DrawStartCountBias),
    provoking: Provoking,
) -> Result<Option<Made<B>>, String> {
    let points = context.bound.patch_vertices;
    if points == 0 || d.count < u32::from(points) {
        return Ok(None);
    }
    let (streamed, declared) = streamed(context, geometry.map_or(tes, |(gs, _)| gs))?;
    // After the domain stage the helper runs a stage of its own.
    let later = declared.is_some() || geometry.is_some();
    let indexed = info.indexed();
    let in_memory = matches!(info.indices, Indices::Memory(_));
    if in_memory || info.format == IndexFormat::U8 {
        return refused(format_args!(
            "patches from indices in memory or of single bytes (not built)"
        ));
    }
    context
        .tracker
        .close(backend)
        .map_err(|e| format!("{e:?}"))?;
    let (variant, locations) = streamed_variant(vertex, elements);
    let programs = &mut *context.programs;
    programs.built_for(backend, vs, &variant)?;
    let tessellator = programs
        .built_for(backend, tes, evaluation)?
        .tessellator
        .ok_or("an evaluation program without its tessellator")?;
    let control = Variant {
        tessellator: Some(tessellator),
        ..control.clone()
    };
    programs.built_for(backend, tcs, &control)?;
    // The evaluation program's compute form, which stream output reads, writes its position as
    // written; its drawn form, which reads the patches and points, transforms it.
    let recorded = later && geometry.is_none();
    let computed = Variant {
        transform: if recorded {
            RECORDED
        } else {
            evaluation.transform
        },
        ..evaluation.clone()
    };
    programs.built_for(backend, tes, &computed)?;
    let key = TessellatedKey {
        vertex: Conversion::of(vs, &variant),
        control: Conversion::of(tcs, &control),
        evaluation: Conversion::of(tes, &computed),
        geometry: geometry.map(|(gs, v)| Conversion::of(gs, v)),
        streams: declared.is_some(),
    };
    let [built_vertex, built_control, built_evaluation] =
        [&key.vertex, &key.control, &key.evaluation].map(|k| &programs.built[k]);
    let built_geometry = key.geometry.as_ref().map(|key| &programs.built[key]);
    if built_control.helper_size != 0 || built_geometry.is_some_and(|g| g.helper_size != 0) {
        return refused(format_args!(
            "helper constants in a control or geometry program (not built)"
        ));
    }
    let streams = context.bound.vertex_buffers;
    let fetched = fetched_streams(backend, elements, streams, &locations, info)?;
    let mut images = Images::new(context.retired);
    let vertex_sets = binding_sets(
        backend,
        &context.stages,
        &[(Stage::Vertex, built_vertex)],
        &fetched,
        StageSet::VERTEX.union(StageSet::COMPUTE),
        &mut images,
    )?;
    let control_sets = binding_sets(
        backend,
        &context.stages,
        &[(Stage::TessControl, built_control)],
        &[],
        StageSet::COMPUTE,
        &mut images,
    )?;
    // The evaluation program runs as compute work when a stage follows it.
    let evaluation_sets = if later {
        binding_sets(
            backend,
            &context.stages,
            &[(Stage::TessEvaluation, built_evaluation)],
            &[],
            StageSet::COMPUTE,
            &mut images,
        )?
    } else {
        [const { None }; MAX_BINDING_SETS]
    };
    let geometry_sets = match built_geometry {
        Some(g) => binding_sets(
            backend,
            &context.stages,
            &[(Stage::Geometry, g)],
            &[],
            StageSet::COMPUTE,
            &mut images,
        )?,
        None => [const { None }; MAX_BINDING_SETS],
    };
    if !programs.tessellated.contains_key(&key) {
        let geometry_forms = match built_geometry {
            Some(g) => Some(staged_forms(g)?),
            None => None,
        };
        let stages = Stages::tessellated_with(
            backend,
            staged_forms(built_vertex)?,
            staged_forms(built_control)?,
            staged_forms(built_evaluation)?,
            geometry_forms,
            declared.as_ref(),
        )
        .map_err(|e| format!("the stage helper: {e:?}"))?;
        // The tessellated points are drawn without vertex streams, a geometry program's output
        // from its records.
        let desc = stages.vertex_layout().unwrap_or(VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        });
        #[cfg(test)]
        made_for(&key);
        programs
            .tessellated
            .insert(key.clone(), Staged::new(backend, stages, Some(desc))?);
    }
    let staged = programs
        .tessellated
        .get_mut(&key)
        .ok_or("the stage helper")?;
    staged
        .stages
        .provoking(backend, provoking.api, provoking.host)
        .map_err(|e| format!("the stage helper: {e:?}"))?;
    let index = info.index_buffer()?.map(|(buffer, bytes)| StageIndex {
        buffer,
        size: bytes,
        offset: 0,
        format: info.format,
    });
    let range = if indexed {
        DrawRange::Indexed {
            first: d.start,
            count: d.count,
            base_vertex: d.index_bias,
            first_instance: 0,
            instances: info.instance_count,
        }
    } else {
        DrawRange::Vertices {
            first: d.start,
            count: d.count,
            first_instance: 0,
            instances: info.instance_count,
        }
    };
    let stream_output = match streamed {
        Streamed::Written => Some(context.streams.targets()?),
        Streamed::Counted => Some(context.streams.counted(backend)?),
        Streamed::Not => None,
    };
    let draw = StageDraw {
        vertex_sets: std::array::from_fn(|set| vertex_sets[set].as_ref()),
        geometry_sets: std::array::from_fn(|set| control_sets[set].as_ref()),
        index,
        topology: InputTopology::PatchList(points),
        range,
        stream_output,
    };
    let ran = if later {
        let later = DomainSets {
            domain_sets: std::array::from_fn(|set| evaluation_sets[set].as_ref()),
            geometry_sets: std::array::from_fn(|set| geometry_sets[set].as_ref()),
        };
        staged.stages.run_after_domain(backend, &draw, &later)
    } else {
        staged.stages.run(backend, &draw)
    };
    images.finish(context.tracker, backend)?;
    let out = ran.map_err(|e: StageError| format!("the stage helper: {e:?}"))?;
    if streamed != Streamed::Not {
        let statistics = context.streams.statistics()?;
        context.queries.count_emitted(backend, statistics)?;
    }
    Ok(match (out, &staged.layout) {
        (Some(out), Some(layout)) => Some(Made {
            out,
            layout: layout.clone(),
            selects: staged.stages.selects(),
        }),
        _ => None,
    })
}

/// A program's forms for the stage helper.
fn staged_forms<B: Gpu>(built: &Built<B>) -> Result<&Converted, &'static str> {
    built
        .converted
        .as_ref()
        .ok_or("a staged program without its forms")
}

/// A buffer of the tessellated patches or points the evaluation program reads.
fn domain_read<B: Gpu>(binding: u32, range: &BufferRange<B::Buffer>) -> BindingEntry<'_, B> {
    BindingEntry {
        binding,
        stages: StageSet::VERTEX,
        resource: BindingResource::StorageBuffer {
            range: BufferRange {
                buffer: &range.buffer,
                offset: range.offset,
                size: range.size,
            },
            writable: false,
        },
    }
}

/// The variant of a vertex program the stage helper runs, and the locations of its inputs: every
/// input fetched in it, its position as a stage after it takes it.
fn streamed_variant<B: Gpu>(vertex: &Variant, elements: &Elements<B>) -> (Variant, Vec<u32>) {
    let attributes = elements.desc.attributes.iter().flatten();
    let locations: Vec<u32> = attributes.map(|a| a.location).collect();
    let variant = Variant {
        pulled: locations
            .iter()
            .filter_map(|&l| Some((l, elements.format(l)?)))
            .collect(),
        streamed: true,
        transform: PositionTransform::default(),
        ..vertex.clone()
    };
    (variant, locations)
}

/// The position's transform of the last program before the rasterizer whose records are streamed: the
/// position as written. The route turns y over on its way out, so it is turned over before.
const RECORDED: PositionTransform = PositionTransform {
    flip_y: true,
    half_z: false,
    reverse_z: false,
};

/// What the draw of such records still applies: the depth steps, and y as drawn.
fn drawn_from_records(drawn: PositionTransform) -> PositionTransform {
    PositionTransform {
        flip_y: !drawn.flip_y,
        half_z: drawn.half_z,
        reverse_z: drawn.reverse_z,
    }
}

/// Where the draw `info` reads stream `stream` of `elements` from in the buffer of `vertex`: one read by
/// instance from the element of the draw's first, any no further than the buffer goes.
fn stream_start<B: Gpu>(
    elements: &Elements<B>,
    stream: usize,
    vertex: &Vertex<B>,
    info: &Call<'_, B>,
) -> u64 {
    let first = match elements.desc.streams[stream] {
        Some(VertexStream {
            stride,
            step: StepMode::Instance(_),
        }) => u64::from(stride) * u64::from(info.start_instance),
        _ => 0,
    };
    (u64::from(vertex.offset) + first).min(vertex.resource.words())
}

/// The streams of the inputs at `pulled`, which the vertex program fetches itself in the draw `info`.
/// One that starts at its buffer's end reads what the device gives past it.
fn fetched_streams<'a, B: Gpu + 'a>(
    backend: &B,
    elements: &Elements<B>,
    streams: &'a [Option<Vertex<B>>],
    pulled: &[u32],
    info: &Call<'_, B>,
) -> Result<Vec<Pulled<'a, B>>, String> {
    let limits = &backend.caps().limits;
    let align = u64::from(limits.min_storage_offset_alignment);
    let mut fetched = Vec::new();
    for &location in pulled {
        let stream = elements
            .stream(location)
            .ok_or("a fetched input without a stream")?;
        let attribute = elements
            .desc
            .attributes
            .iter()
            .flatten()
            .find(|a| a.location == location)
            .ok_or("a fetched input without its element")?;
        let layout = elements.desc.streams[stream].ok_or("an element of no stream")?;
        let bound_stream = streams
            .get(stream)
            .and_then(Option::as_ref)
            .ok_or("a fetched vertex stream that is not bound")?;
        let resource = &bound_stream.resource;
        let from = stream_start(elements, stream, bound_stream, info);
        let size = resource.words();
        let last = from.min(size - 1);
        let start = last - last % align;
        fetched.push(Pulled {
            location,
            range: BufferRange {
                buffer: resource.buffer().ok_or("a vertex stream in a texture")?,
                offset: start,
                size: (size - start).min(limits.max_storage_buffer_size),
            },
            offset: (from - start) as u32 + attribute.offset,
            stride: layout.stride,
            divisor: match layout.step {
                StepMode::Vertex => 0,
                StepMode::Instance(n) => n,
            },
        });
    }
    Ok(fetched)
}

/// The stage helper's topology of a list or strip.
fn input_topology(topology: Topology) -> Option<InputTopology> {
    Some(match topology {
        Topology::PointList => InputTopology::PointList,
        Topology::LineList => InputTopology::LineList,
        Topology::LineStrip => InputTopology::LineStrip,
        Topology::TriangleList => InputTopology::TriangleList,
        Topology::TriangleStrip => InputTopology::TriangleStrip,
        _ => return None,
    })
}

/// One depth, stencil and rasterizer block and stencil reference a draw is made with.
type FacePass<'a, B> = (
    &'a <B as Gpu>::DepthStencil,
    &'a <B as Gpu>::Raster,
    [u8; 2],
);

/// The rasterizer blocks a draw takes: the one drawing both faces, and one a face for a draw split
/// by face.
struct RasterBlocks<R> {
    block: R,
    faces: Option<[R; 2]>,
}

/// The bound rasterizer's blocks, or with `mask` (fewer than all of the targets' samples) blocks of
/// it with that sample mask, which a device without one refuses.
fn masked_blocks<B: Gpu>(
    backend: &mut B,
    raster: &Raster<B>,
    mask: Option<u32>,
    squared: bool,
) -> Result<RasterBlocks<B::Raster>, String> {
    let mut made = |culled: Option<CullMode>, desc: RasterDesc| -> Result<B::Raster, String> {
        let key = RasterKey {
            sample_mask: desc.sample_mask,
            culled,
        };
        if let Some(block) = raster.others.borrow().get(&key) {
            return Ok(block.clone());
        }
        let block = backend
            .create_raster(&desc)
            .map_err(|e| format!("a rasterizer state: {e:?}"))?;
        #[cfg(test)]
        made_for(&key);
        raster.others.borrow_mut().insert(key, block.clone());
        Ok(block)
    };
    if squared {
        // Points drawn as squares: filled, never culled, unbiased and facing front, as OpenGL
        // draws points (`Nir::point_square` turns them so that they are clockwise in the rows).
        let desc = RasterDesc {
            fill: FillMode::Solid,
            cull: CullMode::None,
            front: FrontFace::Clockwise,
            depth_bias: 0,
            depth_bias_slope: 0,
            depth_bias_clamp: 0,
            sample_mask: mask.unwrap_or(u32::MAX),
            ..raster.desc
        };
        return Ok(RasterBlocks {
            block: made(None, desc)?,
            faces: None,
        });
    }
    let Some(mask) = mask else {
        return Ok(RasterBlocks {
            block: raster.block.clone(),
            faces: raster.faces.clone(),
        });
    };
    let desc = RasterDesc {
        sample_mask: mask,
        ..raster.desc
    };
    let faces = if raster.faces.is_some() {
        let mut face = |cull| made(Some(cull), RasterDesc { cull, ..desc });
        Some([face(CullMode::Back)?, face(CullMode::Front)?])
    } else {
        None
    };
    Ok(RasterBlocks {
        block: made(Some(desc.cull), desc)?,
        faces,
    })
}

/// The blocks a draw is made with: its own, or, where the stencil test's faces differ in masks or
/// reference and the back end has one of each per draw, each face alone with its own
/// (`StencilFacesSplit`). Points and lines are front faces, as OpenGL draws them.
fn face_passes<'a, B: Gpu>(
    backend: &mut B,
    depth_stencil: &'a DepthStencil<B>,
    raster: &'a RasterBlocks<B::Raster>,
    cull: CullMode,
    triangles: bool,
    reference: [u8; 2],
) -> Result<Vec<FacePass<'a, B>>, String> {
    // Mesa sets the back face's reference only for a two-sided test (st/mesa's clear by a quad
    // leaves it zero), and without the test the references read nothing: the back end takes one.
    let reference = if depth_stencil.two_sided {
        reference
    } else {
        [reference[0]; 2]
    };
    let split = (depth_stencil.faces.is_some() || reference[0] != reference[1])
        && !backend.caps().features.contains(Features::STENCIL_PER_FACE);
    if !split {
        return Ok(vec![(&depth_stencil.block, &raster.block, reference)]);
    }
    let face = |i: usize, block: &'a B::Raster| {
        let blocks = depth_stencil.faces.as_ref();
        (
            blocks.map_or(&depth_stencil.block, |f| &f[i]),
            block,
            [reference[i]; 2],
        )
    };
    const FRONT: usize = 0;
    const BACK: usize = 1;
    Ok(match (triangles, cull) {
        (false, _) | (true, CullMode::Back) => vec![face(FRONT, &raster.block)],
        (true, CullMode::Front) => vec![face(BACK, &raster.block)],
        (true, CullMode::None) => {
            let [front, back] = raster
                .faces
                .as_ref()
                .ok_or("a rasterizer state without its blocks a face")?;
            backend.record_slow_path(SlowPath::StencilFacesSplit);
            vec![face(FRONT, front), face(BACK, back)]
        }
    })
}

/// The indices of every range of a draw from an index buffer, read back, and the first one's
/// position in the buffer.
fn read_indices<B: Gpu>(
    tracker: &mut PassTracker<B>,
    backend: &mut B,
    info: &Call<'_, B>,
    draws: &[DrawStartCountBias],
) -> Result<(Vec<u8>, u32), String> {
    let bytes = u64::from(INDEX_FORMATS[info.format as usize].size);
    let first = draws.iter().map(|d| d.start).min().unwrap_or(0);
    let end = draws
        .iter()
        .map(|d| u64::from(d.start) + u64::from(d.count))
        .max()
        .unwrap_or(0);
    let (buffer, _) = info
        .index_buffer()?
        .ok_or("a draw's indices read back from no buffer")?;
    tracker.close(backend).map_err(|e| format!("{e:?}"))?;
    let offset = u64::from(first) * bytes;
    let size = end * bytes - offset;
    let mut indices = vec![0; size as usize];
    let source = ReadSource::Buffer {
        buffer,
        offset,
        size,
    };
    backend
        .read_back_now(&source, &mut indices)
        .map_err(|e| format!("{e:?}"))?;
    Ok((indices, first))
}

/// OpenGL's provoking vertex and the host's, where a draw's flat values need them swapped.
#[derive(Clone, Copy)]
struct Provoking {
    api: ProvokingVertex,
    host: ProvokingVertex,
}

/// Whether `indices` hold the largest value of their format, at which the host's strips restart.
fn holds_largest(bytes: &[u8], format: IndexFormat) -> bool {
    indices::numbers(bytes, format).contains(&INDEX_FORMATS[format as usize].restart_value)
}

/// Draws `rewritten`'s indices, from the ring, with `base`'s blocks.
fn draw_rewritten<B: Gpu>(
    backend: &mut B,
    counting: &mut Option<Counting<'_, B>>,
    base: &DrawCall<'_, B>,
    rewritten: &indices::Rewritten,
    base_vertex: i32,
    info: &Call<'_, B>,
) -> Result<(), String> {
    let mut offset = [0];
    let ring = backend
        .write_buffer_ring(
            RingKind::Indices,
            &[rewritten.indices()],
            INDEX_FORMATS[rewritten.format as usize].size,
            &mut offset,
        )
        .map_err(|e| format!("{e:?}"))?;
    host_draw(
        backend,
        counting,
        &DrawCall {
            topology: rewritten.topology()?,
            restart: false,
            index: Some(IndexBinding {
                buffer: &ring,
                offset: offset[0],
                format: rewritten.format,
            }),
            range: DrawRange::Indexed {
                first: 0,
                count: rewritten.count(),
                base_vertex,
                first_instance: 0,
                instances: info.instance_count,
            },
            ..*base
        },
    )
}

/// Each range of one draw call made with `base`'s blocks; `read` holds indices read back from
/// the index buffer, and the first one's position in it. Where `provoking` is given, every
/// primitive's vertices are reordered for the host's provoking vertex; where `drops_adjacency`,
/// primitives with adjacency are drawn without their adjacent vertices. A counted draw's fans and
/// loops are drawn as lists made here, which the occlusion counter draws again.
#[allow(
    clippy::too_many_arguments,
    reason = "one draw call's ranges and how each is rewritten"
)]
fn draw_ranges<B: Gpu>(
    backend: &mut B,
    counting: &mut Option<Counting<'_, B>>,
    base: &DrawCall<'_, B>,
    info: &Call<'_, B>,
    draws: &[DrawStartCountBias],
    read: Option<&(Vec<u8>, u32)>,
    host_provoking: ProvokingVertex,
    provoking: Option<Provoking>,
    drops_adjacency: bool,
) -> Result<(), String> {
    let topology = base.topology;
    let fan = matches!(topology, Topology::TriangleFan | Topology::LineLoop);
    let counted_fan = fan && counting.is_some();
    let restart = base.restart;
    let format = info.format;
    let mode = info.mode;
    let strip = matches!(topology, Topology::LineStrip | Topology::TriangleStrip);
    let restart_switch = backend.caps().features.contains(Features::RESTART_SWITCH);
    let largest = backend.caps().limits.max_buffer_size;
    let same = Provoking {
        api: host_provoking,
        host: host_provoking,
    };
    if drops_adjacency {
        backend.record_slow_path(SlowPath::AdjacencyDropped);
    }
    for d in draws {
        if d.count == 0 {
            continue;
        }
        if !info.indexed() && (provoking.is_some() || drops_adjacency || counted_fan) {
            if provoking.is_some() {
                backend.record_slow_path(SlowPath::ProvokingRewrite);
            }
            let p = provoking.unwrap_or(same);
            let conventions = (p.api, p.host);
            let made = indices::generated(mode, d.start, d.count, false, conventions, largest)?;
            if let Some(r) = made {
                let r = indices::without_adjacency(r);
                draw_rewritten(backend, counting, base, &r, 0, info)?;
            }
            continue;
        }
        if !info.indexed() {
            let vertices = DrawCall {
                index: None,
                range: DrawRange::Vertices {
                    first: d.start,
                    count: d.count,
                    first_instance: 0,
                    instances: info.instance_count,
                },
                ..*base
            };
            if fan {
                let source = IndexSource::Sequential {
                    first: d.start,
                    count: d.count,
                };
                backend
                    .draw_fan_or_loop(
                        &vertices,
                        fan_or_loop(topology),
                        source,
                        host_provoking,
                        0,
                        info.instance_count,
                    )
                    .map_err(|e| format!("{e:?}"))?;
            } else {
                host_draw(backend, counting, &vertices)?;
            }
            continue;
        }
        let bytes = u64::from(INDEX_FORMATS[format as usize].size);
        let range = || DrawRange::Indexed {
            first: 0,
            count: d.count,
            base_vertex: d.index_bias,
            first_instance: 0,
            instances: info.instance_count,
        };
        let at = |first: u32| (u64::from(d.start - first) * bytes) as usize;
        let length = (u64::from(d.count) * bytes) as usize;
        let host = match read {
            Some((indices, first)) => Some(&indices[at(*first)..at(*first) + length]),
            None => info.memory(d)?,
        };
        if let Some(indices) = host {
            // Restart cut where the host would not, or made where OpenGL does not: lists never
            // restart there, and its strips always do at the largest value.
            // A rewritten draw is cut at every restart value: its primitives may become lists.
            // The host restarts only at the largest value.
            let other_restart = info.restarts_elsewhere();
            let cut = indices::restarts_otherwise(mode, restart) || other_restart;
            let lists_only = (!restart || other_restart)
                && strip
                && !restart_switch
                && holds_largest(indices, format);
            if provoking.is_some() || cut || lists_only || drops_adjacency || counted_fan {
                let paths = [
                    (provoking.is_some(), SlowPath::ProvokingRewrite),
                    (cut || lists_only, SlowPath::RestartRewrite),
                    (needs_widening(backend, format), SlowPath::IndexWidened),
                ];
                for (_, path) in paths.into_iter().filter(|&(taken, _)| taken) {
                    backend.record_slow_path(path);
                }
                let Provoking { api, host } = provoking.unwrap_or(same);
                let conventions = (api, host);
                let restart = info.restart;
                let made = indices::translated(
                    mode,
                    indices,
                    format,
                    restart,
                    lists_only,
                    conventions,
                    largest,
                )?;
                if let Some(r) = made {
                    let r = indices::without_adjacency(r);
                    draw_rewritten(backend, counting, base, &r, d.index_bias, info)?;
                }
                continue;
            }
            if fan {
                let source = IndexSource::Guest {
                    indices,
                    format,
                    base_vertex: d.index_bias,
                };
                backend
                    .draw_fan_or_loop(
                        base,
                        fan_or_loop(topology),
                        source,
                        host_provoking,
                        0,
                        info.instance_count,
                    )
                    .map_err(|e| format!("{e:?}"))?;
                continue;
            }
            let widened;
            let (indices, format) = if needs_widening(backend, format) {
                backend.record_slow_path(SlowPath::IndexWidened);
                widened = widen(indices, restart);
                (widened.as_slice(), IndexFormat::U16)
            } else {
                (indices, format)
            };
            let mut offset = [0];
            let ring = backend
                .write_buffer_ring(
                    RingKind::Indices,
                    &[indices],
                    INDEX_FORMATS[format as usize].size,
                    &mut offset,
                )
                .map_err(|e| format!("{e:?}"))?;
            host_draw(
                backend,
                counting,
                &DrawCall {
                    index: Some(IndexBinding {
                        buffer: &ring,
                        offset: offset[0],
                        format,
                    }),
                    range: range(),
                    ..*base
                },
            )?;
            continue;
        }
        let (buffer, _) = info
            .index_buffer()?
            .ok_or("a draw's indices in no buffer")?;
        host_draw(
            backend,
            counting,
            &DrawCall {
                index: Some(IndexBinding {
                    buffer,
                    offset: u64::from(d.start) * bytes,
                    format,
                }),
                range: range(),
                ..*base
            },
        )?;
    }
    Ok(())
}

/// The inputs the vertex program fetches from their streams itself, by location, and why: those
/// the elements state named, those of streams the back end cannot read from where they start, and
/// those the ranges `draws` of `info` read past their streams' ends, where the program finds
/// zeros or other bytes of the buffer and the back end takes no such draw.
fn pulled_inputs<B: Gpu>(
    elements: &Elements<B>,
    streams: &[Option<Vertex<B>>],
    info: &Call<'_, B>,
    draws: &[DrawStartCountBias],
) -> (Vec<u32>, Vec<SlowPath>) {
    let mut pulled = Vec::new();
    let mut paths = Vec::new();
    let mut note = |location: u32, path: SlowPath| {
        pulled.push(location);
        if !paths.contains(&path) {
            paths.push(path);
        }
    };
    for &(location, path) in &elements.pulled {
        note(location, path);
    }
    // An indexed draw may read any vertex: only its instances are counted.
    let vertices = match info.indexed() {
        true => 0,
        false => draws.iter().map(|d| d.start + d.count).max().unwrap_or(0),
    };
    let own = |a: &&VertexAttribute| elements.pulled.iter().all(|&(l, _)| l != a.location);
    for a in elements.desc.attributes.iter().flatten().filter(own) {
        let stream = usize::from(a.stream);
        let bound = streams.get(stream).and_then(Option::as_ref);
        let (Some(bound), Some(layout)) = (bound, elements.desc.streams[stream]) else {
            continue;
        };
        let from = stream_start(elements, stream, bound, info);
        let read = match layout.step {
            StepMode::Vertex => vertices,
            StepMode::Instance(n) => info.instance_count.div_ceil(n),
        };
        let past = u64::from(read) > held_elements(a, layout, bound, from);
        if past || !from.is_multiple_of(VERTEX_ALIGNMENT.into()) {
            note(a.location, SlowPath::VertexPulledInShader);
        }
    }
    (pulled, paths)
}

/// How many elements of the stream `layout`, from `from` in the buffer of `vertex` on, hold all of
/// `attribute`: without end where every one is the first.
fn held_elements<B: Gpu>(
    attribute: &VertexAttribute,
    layout: VertexStream,
    vertex: &Vertex<B>,
    from: u64,
) -> u64 {
    let span = u64::from(attribute.offset) + u64::from(attribute.format.bytes());
    let left = vertex.resource.words().checked_sub(from + span);
    left.map_or(0, |left| match layout.stride {
        0 => u64::MAX,
        stride => left / u64::from(stride) + 1,
    })
}

/// Whether the host cuts a strip of `info` at its largest index, for which OpenGL draws the vertex of
/// that number: a host without the switch always cuts there, and every stream read by vertex goes as
/// far.
fn cut_unasked<B: Gpu>(
    backend: &B,
    topology: Topology,
    info: &Call<'_, B>,
    elements: &Elements<B>,
    streams: &[Option<Vertex<B>>],
    draws: &[DrawStartCountBias],
) -> bool {
    let strip = matches!(topology, Topology::LineStrip | Topology::TriangleStrip);
    if !strip
        || info.restart.is_some()
        || backend.caps().features.contains(Features::RESTART_SWITCH)
    {
        return false;
    }
    let mut vertices = u64::MAX;
    for a in elements.desc.attributes.iter().flatten() {
        let stream = usize::from(a.stream);
        let bound = streams.get(stream).and_then(Option::as_ref);
        if let (Some(bound), Some(layout)) = (bound, elements.desc.streams[stream])
            && layout.step == StepMode::Vertex
        {
            let from = u64::from(bound.offset);
            vertices = vertices.min(held_elements(a, layout, bound, from));
        }
    }
    let largest = i64::from(INDEX_FORMATS[info.format as usize].restart_value);
    draws.iter().any(|d| {
        u64::try_from(largest + i64::from(d.index_bias)).is_ok_and(|vertex| vertex < vertices)
    })
}

/// Whether a module binds arrays of resources, which the shaders crate's rewrite splits into a
/// binding an element (the host may have no arrays of bindings).
fn binds_arrays(module: &naga::Module) -> bool {
    module.global_variables.iter().any(|(_, g)| {
        matches!(
            module.types[g.ty].inner,
            naga::TypeInner::BindingArray { .. }
        )
    })
}

/// `bindings` with each array of textures, samplers or images, which the shaders crate's rewrite
/// splits into its elements at consecutive bindings, as one binding an element at consecutive
/// units.
fn elements(bindings: Vec<ReflectedBinding>) -> Vec<ReflectedBinding> {
    bindings
        .into_iter()
        .flat_map(|b| {
            let split = b.added.is_none()
                && match b.kind {
                    SlotKind::Texture | SlotKind::Sampler => true,
                    SlotKind::Storage => b.register < PIPE_MAX_SHADER_IMAGES,
                    SlotKind::Uniform | SlotKind::Counter => false,
                };
            let count = if split { b.count } else { 1 };
            (0..count).map(move |k| ReflectedBinding {
                register: b.register + k,
                binding: b.binding + k,
                count: if split { 1 } else { b.count },
                ..b.clone()
            })
        })
        .collect()
}

/// Values by unit of `kind`, by the slots the route binds those units at.
fn by_slot<T: Copy>(
    bindings: &[ReflectedBinding],
    kind: SlotKind,
    by_unit: &[(u32, T)],
) -> Vec<(u32, T)> {
    bindings
        .iter()
        .filter(|b| b.added.is_none() && b.kind == kind)
        .flat_map(|b| {
            by_unit
                .iter()
                .filter(|&&(unit, _)| (b.register..b.register + b.count).contains(&unit))
                .map(|&(unit, value)| {
                    (
                        (b.binding - SLOT_KINDS[b.kind as usize].first_binding) + unit - b.register,
                        value,
                    )
                })
        })
        .collect()
}

/// The layers of the multisampled arrays a stage binds, by unit.
fn texture_layers<B: Gpu>(stage: &StageState<'_, B>) -> Vec<(u32, u32)> {
    stage
        .viewed()
        .filter_map(|(unit, view, _)| Some((unit, view.layer_count()?)))
        .collect()
}

/// The sampler of an integer sampling at a unit whose texture does not hold integers, which OpenGL
/// leaves undefined (the program reads a stand-in of its own kind there): the first level's nearest
/// texel, clamped to the edge.
const UNDEFINED_INTEGER_SAMPLER: NearestSampler = NearestSampler {
    unit: 0,
    wrap: [Wrap::ClampToEdge; naga::VectorSize::Tri as usize],
    mipmapped: false,
    min_lod: 0,
    max_lod: 0,
    border: [0; naga::VectorSize::MAX],
};

/// The samplers bound with a stage's integer textures, by unit, and the undefined one at the
/// units where its program samples integers from a texture that holds none.
fn nearest_samplers<B: Gpu>(stage: &StageState<'_, B>) -> Vec<NearestSampler> {
    let integer_sampled = stage.shader.map_or(0, |s| s.prepared.integer_sampled_units);
    stage
        .viewed()
        .filter_map(|(unit, view, sampler)| {
            let nearest = if view.integer {
                sampler?.nearest?
            } else if integer_sampled
                .checked_shr(unit)
                .is_some_and(|bits| bits & 1 != 0)
            {
                UNDEFINED_INTEGER_SAMPLER
            } else {
                return None;
            };
            Some(NearestSampler { unit, ..nearest })
        })
        .collect()
}

/// The bit of a texture unit whose sampler the program does a part of, refused past the last a
/// variant has.
fn unit_bit(unit: u32) -> u16 {
    1u16.checked_shl(unit).unwrap_or_else(|| {
        refuse(format_args!(
            "a border colour or a bias at texture unit {unit}, past a variant's"
        ))
    })
}

/// The units of a stage whose sampler's border colour the program applies, a bit each: those
/// whose texture is not integer (an integer texture's nearest load applies it, `NearestSampler`).
fn border_in_program<B: Gpu>(stage: &StageState<'_, B>) -> u16 {
    let mut mask = 0;
    for (unit, view, sampler) in stage.viewed() {
        let Some(sampler) = sampler else {
            continue;
        };
        if sampler.border_in_program.is_none() || view.integer {
            continue;
        }
        mask |= unit_bit(unit);
    }
    mask
}

/// The kind of each bound colour target, by location.
fn target_kinds<B: Gpu>(framebuffer: &Framebuffer<B>) -> outputs::Targets {
    framebuffer
        .colors
        .iter()
        .enumerate()
        .filter_map(|(i, s)| {
            let format = crate::format::format(s.as_ref()?.format)?;
            let kind = match FORMAT_FACTS[format as usize].kind {
                FormatKind::Uint => naga::ScalarKind::Uint,
                FormatKind::Sint => naga::ScalarKind::Sint,
                _ => naga::ScalarKind::Float,
            };
            Some((i as u32, kind))
        })
        .collect()
}

/// The formats of the images bound at the units where a stage's program declares images without a
/// format.
fn image_formats<B: Gpu>(stage: &StageState<'_, B>) -> Vec<(u32, Format)> {
    let Some(shader) = stage.shader else {
        return Vec::new();
    };
    (0..u64::BITS)
        .filter(|unit| shader.prepared.formatless_images & (1 << unit) != 0)
        .filter_map(|unit| {
            let image = bound_image(stage, unit).ok()?;
            Some((unit, crate::format::format(image.format.0)?))
        })
        .collect()
}

/// The units of a stage whose sampler's level-of-detail bias the program adds, a bit each: those
/// with a bias other than zero (the host's samplers have none).
fn lod_bias_in_program<B: Gpu>(stage: &StageState<'_, B>) -> u16 {
    let mut mask = 0;
    for (unit, view, sampler) in stage.viewed() {
        let Some(sampler) = sampler else {
            continue;
        };
        if sampler.lod_bias == 0.0 {
            continue;
        }
        if view.integer {
            refuse(format_args!(
                "a level-of-detail bias on the sampler of an integer texture (not built)"
            ));
        }
        mask |= unit_bit(unit);
    }
    mask
}

/// The swizzles of a stage's bound views that rearrange their results.
fn swizzles<B: Gpu>(stage: &StageState<'_, B>) -> Vec<TextureSwizzle> {
    stage
        .viewed()
        .filter(|(_, view, _)| view.swizzle != IDENTITY)
        .map(|(unit, view, _)| TextureSwizzle {
            unit,
            swizzle: view.swizzle,
        })
        .collect()
}

fn fan_or_loop(topology: Topology) -> FanOrLoop {
    if topology == Topology::LineLoop {
        FanOrLoop::LineLoop
    } else {
        FanOrLoop::TriangleFan
    }
}

/// Whether the back end lacks indices of this width.
fn needs_widening<B: Gpu>(backend: &B, format: IndexFormat) -> bool {
    format == IndexFormat::U8 && !backend.caps().features.contains(Features::INDEX_U8)
}

/// 8-bit indices as 16-bit ones, restart values kept as restart values.
fn widen(indices: &[u8], restart: bool) -> Vec<u8> {
    indices
        .iter()
        .flat_map(|&i| {
            let wide = if restart
                && u32::from(i) == INDEX_FORMATS[IndexFormat::U8 as usize].restart_value
            {
                u16::MAX
            } else {
                u16::from(i)
            };
            wide.to_le_bytes()
        })
        .collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::{
        BlendKey, Conversion, Deleted, Framebuffer, KEPT_DELETED, NearestSampler,
        PIPE_MAX_SHADER_IMAGES, PositionTransform, ProgramKey, Programs, RasterKey, ShaderId,
        SquaresKey, StagedKey, TessellatedKey, Topology, Variant, binds_arrays, early_tests_matter,
        elements, flat_inputs, holds_largest, layered_textures, second_source_alpha, slots_of,
        triangles, uniform_sizes, unit_of, viewport, written_storage,
    };
    use crate::states::LayoutKey;
    use std::collections::HashMap;
    use wcontainers_gallium::{ViewportState, values::ViewportSwizzle};
    use wcontainers_gpu::caps::Features;
    use wcontainers_gpu::reflect::{AddedBinding, ReflectedBinding, SlotKind};
    use wcontainers_gpu::state::{
        BlendComponent, BlendDesc, BlendFactor, BlendOp, ColorWrites, IndexFormat,
        RenderTargetBlend,
    };
    use wcontainers_gpu::{Gpu, MAX_COLOR_TARGETS, StandaloneGpu};
    use wcontainers_gpu_conformance::apart_by_field;
    use wcontainers_gpu_recording::{Recorder, RecorderConfig};

    /// The driver, which names the parts of its keys.
    pub(crate) struct Own;

    apart_by_field! {
        [Own] Variant: unclipped swizzles interpolation pulled streamed targets border lod_bias second_source packed points_in tessellator samples
            image_formats unbound_images texture_layers named_layer point_coord unwritten counting; transform nearest
    }
    apart_by_field! { [Own] PositionTransform: flip_y half_z reverse_z; }
    apart_by_field! { [Own] NearestSampler: unit wrap mipmapped min_lod max_lod border; }
    // What each program is converted for is told apart by the tests of `Variant` itself (driver/draws/kept.rs).
    apart_by_field! { [Own] Conversion: shader variant; }
    apart_by_field! { [Own] ProgramKey: ; first fragment }
    apart_by_field! { [Own] StagedKey: streams; vertex geometry }
    apart_by_field! { [Own] TessellatedKey: streams; vertex control evaluation geometry }
    apart_by_field! { [Own] SquaresKey: program at; }
    apart_by_field! { [Own] BlendKey: blending second_source; }
    apart_by_field! { [Own] RasterKey: sample_mask culled; }
    apart_by_field! { [Own] LayoutKey: pulled; }

    impl<B: Gpu> Programs<B> {
        /// The variants each program was converted for so far.
        pub(crate) fn variants(&self) -> Vec<(ShaderId, Variant)> {
            let made = self.built.keys();
            made.map(|key| (key.shader, key.variant.clone())).collect()
        }

        /// Numbers the blocks of storage of every program made so far as st/mesa does, after the
        /// images, from the slot `first` on: the tests' compiler counts them after the constants alone.
        pub(crate) fn blocks_after_images(&mut self, first: u32) {
            for built in self.built.values_mut() {
                let blocks = built.bindings.iter_mut();
                let blocks = blocks.filter(|b| b.kind == SlotKind::Storage && b.added.is_none());
                let blocks: Vec<_> = blocks.collect();
                let least = blocks.iter().map(|b| b.register).min().unwrap_or(0);
                for b in blocks {
                    b.register = PIPE_MAX_SHADER_IMAGES + first + (b.register - least);
                }
            }
        }

        /// The keys of the modules each program made so far runs in the stage helper, by the program
        /// they are of.
        pub(crate) fn staged_keys(&self) -> Vec<(ShaderId, Vec<[u8; 32]>)> {
            let of = |(key, built): (&super::Conversion, &super::Built<B>)| {
                let modules = built.converted.as_ref()?.modules.iter();
                Some((key.shader, modules.map(|m| m.key).collect()))
            };
            self.built.iter().filter_map(of).collect()
        }
    }

    /// A uniform block's bytes are those its own set declares at its binding, whatever another set has there. What a program writes
    /// are the buffers and textures its set declares so.
    #[test]
    fn a_block_is_as_long_as_its_own_set_says() {
        let source = "
@group(0) @binding(1) var<uniform> own: vec4<f32>;
@group(1) @binding(1) var<uniform> other: mat4x4<f32>;
@group(0) @binding(7) var<storage> long: array<vec2<u32>>;
@group(1) @binding(8) var<storage, read_write> fixed: array<u32, 9>;
@group(0) @binding(9) var picture: texture_2d<f32>;
@group(0) @binding(10) var<storage, read_write> more: array<u32>;
@group(0) @binding(11) var told: texture_storage_2d<r32uint, write>;
@group(0) @binding(12) var both: texture_storage_2d<r32uint, read_write>;
@group(0) @binding(13) var seen: texture_storage_2d<r32uint, read>;
@group(1) @binding(13) var other_told: texture_storage_2d<r32uint, write>;
@fragment fn main() -> @location(0) vec4<f32> { return own; }";
        let module = naga::front::wgsl::parse_str(source).expect("a program");
        assert_eq!(uniform_sizes(&module, 0), HashMap::from([(1, 16)]));
        assert_eq!(uniform_sizes(&module, 1), HashMap::from([(1, 64)]));
        assert_eq!(written_storage(&module, 0), [10, 11, 12]);
        assert_eq!(written_storage(&module, 1), [8, 13]);
    }

    /// A program reads flat values where any one input is flat, whichever it is.
    #[test]
    fn any_input_may_be_the_flat_one() {
        use naga::Interpolation as I;
        let inputs = |flat: [bool; 4]| {
            let of = |(location, flat)| {
                let way = if flat { I::Flat } else { I::Perspective };
                (location, Some(way), None)
            };
            (0..).zip(flat).map(of).collect::<Vec<_>>()
        };
        assert!(!flat_inputs(&inputs([false; 4])));
        for flat in 0..4 {
            let one = std::array::from_fn(|n| n == flat);
            assert!(flat_inputs(&inputs(one)), "input {flat}");
        }
    }

    /// Indices hold the largest of their own width, and not that of another.
    #[test]
    fn the_largest_index_is_that_of_its_width() {
        let [byte, short, word] = [0xff, 0xffff, u32::MAX];
        for (format, size, own) in [
            (IndexFormat::U8, 1, byte),
            (IndexFormat::U16, 2, short),
            (IndexFormat::U32, 4, word),
        ] {
            for largest in [7, byte, short, word].into_iter().filter(|n| *n <= own) {
                for place in 0..4 {
                    let numbers = (0..4u32).map(|n| if n == place { largest } else { n });
                    let bytes: Vec<u8> = numbers
                        .flat_map(|n| n.to_le_bytes().into_iter().take(size))
                        .collect();
                    let held = holds_largest(&bytes, format);
                    assert_eq!(held, largest == own, "{largest} at {place}, {format:?}");
                }
            }
        }
    }

    /// Lists, strips and fans of triangles are triangles, and no other primitive is.
    #[test]
    fn triangles_are_drawn_three_ways() {
        for (topology, are) in [
            (Topology::PointList, false),
            (Topology::LineList, false),
            (Topology::LineStrip, false),
            (Topology::LineLoop, false),
            (Topology::TriangleList, true),
            (Topology::TriangleStrip, true),
            (Topology::TriangleFan, true),
        ] {
            assert_eq!(triangles(topology), are, "{topology:?}");
        }
    }

    /// A program binds arrays of resources where any one of its variables is such an array.
    #[test]
    fn any_variable_may_be_the_array_of_resources() {
        let kinds = [
            "texture_2d<f32>",
            "texture_3d<f32>",
            "binding_array<texture_2d<f32>, 3>",
        ];
        let binds = |count: usize| {
            let declared: String = kinds[..count]
                .iter()
                .enumerate()
                .map(|(n, kind)| format!("@group(0) @binding({n}) var v{n}: {kind};\n"))
                .collect();
            let source = format!(
                "enable wgpu_binding_array;\n{declared}@compute @workgroup_size(1) fn main() {{}}"
            );
            let module = naga::front::wgsl::parse_str(&source).expect("a program");
            binds_arrays(&module)
        };
        assert!(!binds(2));
        assert!(binds(3));
    }

    /// Every sampled array of flat textures a program has is told of, by its binding, and no other texture.
    #[test]
    fn each_sampled_array_is_told_of() {
        let source = "
@group(0) @binding(4) var a: texture_2d_array<f32>;
@group(0) @binding(9) var b: texture_2d<f32>;
@group(0) @binding(2) var c: texture_2d_array<i32>;
@group(1) @binding(7) var d: texture_cube_array<f32>;
@group(0) @binding(6) var e: texture_storage_2d_array<rgba8unorm, write>;
@group(1) @binding(8) var f: texture_2d_array<u32>;
@group(0) @binding(1) var g: texture_2d_array<f32>;
@compute @workgroup_size(1) fn main() {}";
        let module = naga::front::wgsl::parse_str(source).expect("a program");
        assert_eq!(layered_textures(&module), [4, 2, 8, 1]);
    }

    /// The constant's alpha goes to a blend as the program's second source where one target weighs colours by both, the device
    /// takes no factor of the alpha and has a second source, which the blend itself leaves free.
    #[test]
    fn a_blend_of_a_second_source_leaves_none_for_the_constants_alpha() {
        let Ok(plain) = <Recorder as StandaloneGpu>::new(RecorderConfig { caps: None });
        let device = |has: Features, lacks: Features| {
            let mut caps = plain.caps().clone();
            caps.features = (caps.features | has) - lacks;
            let Ok(made) = <Recorder as StandaloneGpu>::new(RecorderConfig { caps: Some(caps) });
            made
        };
        let (second, alpha) = (Features::DUAL_SOURCE_BLEND, Features::BLEND_CONSTANT_ALPHA);
        let blend = |colour: [BlendFactor; 2], over: [BlendFactor; 2]| {
            let of = |[src, dst]: [BlendFactor; 2]| BlendComponent {
                src,
                dst,
                op: BlendOp::Add,
            };
            BlendDesc {
                targets: [RenderTargetBlend {
                    blend: Some((of(colour), of(over))),
                    writes: ColorWrites::all(),
                }; MAX_COLOR_TARGETS],
                same_for_all: true,
                alpha_to_coverage: false,
                logic_op: None,
            }
        };
        use BlendFactor as F;
        let (both, ones) = ([F::Constant, F::ConstantAlpha], [F::One, F::One]);
        let (colour, constant) = (0.5f32.to_bits(), [0.5f32, 0.5, 0.5, 0.25].map(f32::to_bits));
        let given = Some(constant[3]);
        for (what, on, desc, targets, constant, want) in [
            (
                "both",
                device(second, alpha),
                blend(both, ones),
                1,
                constant,
                given,
            ),
            (
                "turned",
                device(second, alpha),
                blend([F::OneMinusConstantAlpha, F::OneMinusConstant], ones),
                1,
                constant,
                given,
            ),
            (
                "a factor of the alpha",
                device(second | alpha, Features::empty()),
                blend(both, ones),
                1,
                constant,
                None,
            ),
            (
                "no second source",
                device(Features::empty(), second | alpha),
                blend(both, ones),
                1,
                constant,
                None,
            ),
            (
                "two targets",
                device(second, alpha),
                blend(both, ones),
                2,
                constant,
                None,
            ),
            (
                "the colour alone",
                device(second, alpha),
                blend([F::Constant, F::One], ones),
                1,
                constant,
                None,
            ),
            (
                "the alpha alone",
                device(second, alpha),
                blend([F::ConstantAlpha, F::One], ones),
                1,
                constant,
                None,
            ),
            (
                "alike",
                device(second, alpha),
                blend(both, ones),
                1,
                [colour; 4],
                None,
            ),
            (
                "its own source's alpha",
                device(second, alpha),
                blend(both, [F::One, F::Src1Alpha]),
                1,
                constant,
                None,
            ),
            (
                "less its own source's alpha",
                device(second, alpha),
                blend(both, [F::OneMinusSrc1Alpha, F::One]),
                1,
                constant,
                None,
            ),
            (
                "its own source",
                device(second, alpha),
                blend(both, [F::Src1, F::One]),
                1,
                constant,
                None,
            ),
            (
                "less its own source",
                device(second, alpha),
                blend(both, [F::One, F::OneMinusSrc1]),
                1,
                constant,
                None,
            ),
        ] {
            let framebuffer = Framebuffer {
                colors: (0..targets).map(|_| None).collect(),
                ..Framebuffer::<Recorder>::default()
            };
            let got = second_source_alpha(&on, &desc, &framebuffer, constant);
            assert_eq!(got, want, "{what}");
        }
    }

    /// A content key told apart by `n`.
    fn content(n: usize) -> ShaderId {
        let mut id = ShaderId::default();
        id[..size_of::<usize>()].copy_from_slice(&n.to_le_bytes());
        id
    }

    #[test]
    fn deleted_shaders_are_kept_to_a_bound_the_longest_deleted_going_first_unless_live() {
        let none_live = |_: &ShaderId| false;
        let mut deleted = Deleted::default();
        for n in 0..KEPT_DELETED {
            assert!(deleted.note(content(n), none_live).is_empty());
        }
        // Deleted again (made again in between), the first is now the last deleted.
        assert!(deleted.note(content(0), none_live).is_empty());
        let next = KEPT_DELETED;
        assert_eq!(deleted.note(content(next), none_live), [content(1)]);
        // A content made again and live keeps its objects when it falls past the bound.
        let live = content(2);
        assert!(deleted.note(content(next + 1), |d| *d == live).is_empty());
        assert_eq!(deleted.note(content(next + 2), none_live), [content(3)]);
    }

    /// What a fragment program asks of each input has the interface's name for it; perspective at the pixel's centre has none.
    #[test]
    fn each_way_of_interpolating_has_its_name() {
        use naga::{Interpolation as I, Sampling as S};
        use wcontainers_gpu::reflect::Interpolation as N;
        let ways = [
            (I::Flat, None, Some(N::Flat)),
            (I::Linear, None, Some(N::Linear)),
            (I::Linear, Some(S::Center), Some(N::Linear)),
            (I::Linear, Some(S::Centroid), Some(N::LinearCentroid)),
            (I::Linear, Some(S::Sample), Some(N::LinearSample)),
            (I::Perspective, None, None),
            (I::Perspective, Some(S::Center), None),
            (
                I::Perspective,
                Some(S::Centroid),
                Some(N::PerspectiveCentroid),
            ),
            (I::Perspective, Some(S::Sample), Some(N::PerspectiveSample)),
        ];
        let placed = || (3u32..).zip(ways);
        let inputs: Vec<_> = placed()
            .map(|(at, (way, sampling, _))| (at, Some(way), sampling))
            .collect();
        let want: Vec<_> = placed()
            .filter_map(|(at, (_, _, name))| Some((at, name?)))
            .collect();
        assert_eq!(super::output_interpolation(&inputs), want);
    }

    /// A program reads whole numbers of the formats named so and floats of every other.
    #[test]
    fn each_vertex_format_holds_the_kind_its_name_says() {
        let mut kinds = [0; 3];
        for (_, format) in crate::format::VERTEX_FORMATS {
            let name = format!("{format:?}");
            let (k, want) = match (name.starts_with("Uint"), name.starts_with("Sint")) {
                (true, _) => (0, naga::ScalarKind::Uint),
                (_, true) => (1, naga::ScalarKind::Sint),
                _ => (2, naga::ScalarKind::Float),
            };
            kinds[k] += 1;
            assert_eq!(super::vertex_kind(*format), want, "{name}");
        }
        assert!(kinds.iter().all(|&n| n > 1), "{kinds:?}");
    }

    /// A geometry program takes each mode as the primitive it is made of (OpenGL 4.6, 11.3.1), and the stage helper, which
    /// makes a fan's and a loop's primitives of a list, takes a list and a strip apart.
    #[test]
    fn each_mode_is_taken_as_its_primitives() {
        use super::{Assembled as A, InputTopology as T};
        use crate::pipe::*;
        for (mode, assembled, topology) in [
            (MESA_PRIM_POINTS, A::Points, Some(T::PointList)),
            (MESA_PRIM_LINES, A::Lines, Some(T::LineList)),
            (MESA_PRIM_LINE_STRIP, A::Lines, Some(T::LineStrip)),
            (MESA_PRIM_LINE_LOOP, A::Lines, None),
            (MESA_PRIM_TRIANGLES, A::Triangles, Some(T::TriangleList)),
            (
                MESA_PRIM_TRIANGLE_STRIP,
                A::Triangles,
                Some(T::TriangleStrip),
            ),
            (MESA_PRIM_TRIANGLE_FAN, A::Triangles, None),
            (
                MESA_PRIM_LINES_ADJACENCY,
                A::LinesAdjacency,
                Some(T::LineListAdjacency),
            ),
            (
                MESA_PRIM_LINE_STRIP_ADJACENCY,
                A::LinesAdjacency,
                Some(T::LineStripAdjacency),
            ),
            (
                MESA_PRIM_TRIANGLES_ADJACENCY,
                A::TrianglesAdjacency,
                Some(T::TriangleListAdjacency),
            ),
            (
                MESA_PRIM_TRIANGLE_STRIP_ADJACENCY,
                A::TrianglesAdjacency,
                Some(T::TriangleStripAdjacency),
            ),
        ] {
            assert_eq!(super::assembled(mode), Some(assembled), "{mode}");
            assert_eq!(super::stage_topology(mode), topology, "{mode}");
        }
        let patches = MESA_PRIM_PATCHES;
        assert_eq!(
            (super::assembled(patches), super::stage_topology(patches)),
            (None, None)
        );
    }

    #[test]
    fn forced_early_tests_matter_only_for_a_dependent_program_tested_on_an_attached_target() {
        assert!(early_tests_matter(Some(true), true, true));
        for (forced, attached, tested) in [
            (Some(true), false, true),
            (Some(true), true, false),
            (Some(false), true, true),
            (None, true, true),
        ] {
            assert!(!early_tests_matter(forced, attached, tested));
        }
    }

    /// A viewport covers the pixels of its scale around its place, turned over where its y falls, its depths in their order
    /// with the program turning them over where the far one is nearer; from -1 to 1 where the program's depths are and the
    /// range lies within the host's, else from 0.
    #[test]
    fn a_viewport_is_its_pixels_and_how_depths_reach_it() {
        let swizzle = ViewportSwizzle(0);
        // Scale, translation and whether depths are from -1; then the corner, the size, the depths, and what is turned over.
        for (scale, translate, minus_one, area, depths, turned) in [
            (
                [2.0, 3.0, 0.5],
                [10.0, 20.0, 0.5],
                true,
                [8.0, 17.0, 4.0, 6.0],
                [0.0, 1.0],
                (false, true, false),
            ),
            (
                [-2.0, -3.0, 0.25],
                [10.0, 20.0, 0.5],
                true,
                [8.0, 17.0, 4.0, 6.0],
                [0.25, 0.75],
                (true, true, false),
            ),
            (
                [2.0, 0.5, -0.25],
                [2.0, 0.5, 0.5],
                true,
                [0.0, 0.0, 4.0, 1.0],
                [0.25, 0.75],
                (false, true, true),
            ),
            (
                [2.0, 3.0, 0.5],
                [10.0, 20.0, 0.25],
                false,
                [8.0, 17.0, 4.0, 6.0],
                [0.25, 0.75],
                (false, false, false),
            ),
            // From 0 where from -1 would do as well.
            (
                [2.0, 3.0, 0.25],
                [10.0, 20.0, 0.5],
                false,
                [8.0, 17.0, 4.0, 6.0],
                [0.5, 0.75],
                (false, false, false),
            ),
            (
                [2.0, 3.0, -0.5],
                [10.0, 20.0, 0.75],
                false,
                [8.0, 17.0, 4.0, 6.0],
                [0.25, 0.75],
                (false, false, true),
            ),
            // From -1 to below the host's nought, and to above its one: read from 0.
            (
                [2.0, 3.0, 0.5],
                [10.0, 20.0, 0.25],
                true,
                [8.0, 17.0, 4.0, 6.0],
                [0.25, 0.75],
                (false, false, false),
            ),
            (
                [2.0, 3.0, 0.25],
                [10.0, 20.0, 1.0],
                true,
                [8.0, 17.0, 4.0, 6.0],
                [1.0, 1.25],
                (false, false, false),
            ),
        ] {
            let given = ViewportState {
                scale,
                translate,
                swizzle_x: swizzle,
                swizzle_y: swizzle,
                swizzle_z: swizzle,
                swizzle_w: swizzle,
            };
            let (made, transform) = viewport(&given, minus_one);
            let got = [made.x, made.y, made.width, made.height].map(f32::from_bits);
            let what = format!("{scale:?} at {translate:?}, from -1 {minus_one}");
            assert_eq!(got, area, "{what}");
            let got = [made.min_depth, made.max_depth].map(f32::from_bits);
            assert_eq!(got, depths, "{what}");
            let want = PositionTransform {
                flip_y: turned.0,
                half_z: turned.1,
                reverse_z: turned.2,
            };
            assert_eq!(transform, want, "{what}");
        }
    }

    /// The units a program's samplers are at are the slots it binds them at, those of an array each at its own, and back; a
    /// binding a variant adds and one of another kind have none, a unit past a bit's is none, and a slot past one's is refused.
    #[test]
    fn units_are_the_slots_a_program_binds_them_at() {
        let at = |kind, register, count, binding| ReflectedBinding {
            kind,
            space: 0,
            register,
            count,
            set: 0,
            binding,
            added: None,
            stride: 0,
        };
        let (sampler, texture) = (SlotKind::Sampler, SlotKind::Texture);
        // The samplers' bindings start at 16 and the textures' at 32.
        let bindings = [
            at(texture, 1, 1, 32),
            at(sampler, 5, 2, 16),
            at(sampler, 1, 1, 19),
            at(sampler, 14, 4, 24),
            ReflectedBinding {
                added: Some(AddedBinding::PulledStream(0)),
                ..at(sampler, 2, 1, 21)
            },
        ];
        let units = 1 << 1 | 1 << 2 | 1 << 6 | 1 << 15;
        assert_eq!(
            slots_of(&bindings, sampler, units),
            Ok(1 << 3 | 1 << 1 | 1 << 9)
        );
        assert_eq!(slots_of(&bindings, texture, units), Ok(1));
        let past = [at(texture, 3, 1, 32 + 16), at(texture, 4, 1, 32 + 15)];
        assert_eq!(slots_of(&past, texture, 1 << 4), Ok(1 << 15));
        assert!(slots_of(&past, texture, 1 << 3).is_err());
        let bindings = elements(bindings.into());
        for (slot, unit) in [
            (0, Some(5)),
            (1, Some(6)),
            (3, Some(1)),
            (10, Some(16)),
            (5, None),
            (2, None),
        ] {
            assert_eq!(unit_of(&bindings, sampler, slot), unit, "slot {slot}");
        }
        assert_eq!(unit_of(&bindings, texture, 0), Some(1));
    }

    /// What a variant asks for the units a stage binds is asked of the program by the slots it has them at, of each element of a list at
    /// its own, whichever order they come in; what a rewrite added is none of the stage's.
    #[test]
    fn what_a_variant_asks_of_units_is_asked_of_their_slots() {
        use wcontainers_gpu::format::Format;
        let of = |kind, register, slot, count| ReflectedBinding {
            kind,
            space: 0,
            register,
            count,
            set: 0,
            binding: super::SLOT_KINDS[kind as usize].first_binding + slot,
            added: None,
            stride: 0,
        };
        let bindings = [
            of(SlotKind::Sampler, 3, 0, 1),
            of(SlotKind::Sampler, 5, 1, 3),
            of(SlotKind::Texture, 2, 0, 2),
            of(SlotKind::Texture, 6, 2, 1),
            of(SlotKind::Storage, 1, 0, 3),
            of(SlotKind::Storage, 7, 3, 1),
            ReflectedBinding {
                added: Some(AddedBinding::PulledStream(0)),
                ..of(SlotKind::Storage, 9, 4, 1)
            },
        ];
        let (one, other, last) = (Format::Rgba8Unorm, Format::R32Float, Format::R32Uint);
        let variant = Variant {
            border: 1 << 3 | 1 << 7 | 1 << 2,
            lod_bias: 1 << 5 | 1 << 6,
            image_formats: vec![(1, one), (3, other), (7, last), (9, one)],
            texture_layers: vec![(2, 4), (3, 5), (6, 7), (5, 9)],
            ..Variant::default()
        };
        let asked = variant.rewrites(&bindings).expect("slots of a variant's");
        assert_eq!(asked.border_in_shader, 1 << 0 | 1 << 3);
        assert_eq!(asked.lod_bias, 1 << 1 | 1 << 2);
        assert_eq!(asked.storage_formats, [(0, one), (2, other), (3, last)]);
        assert_eq!(asked.texture_layers, [(0, 4), (1, 5), (2, 7)]);
    }

    /// An array of textures, of samplers or of images is a binding an element, at places and units one after another; blocks,
    /// buffers of storage and what a rewrite added stay one.
    #[test]
    fn arrays_are_split_into_their_elements() {
        let of = |kind, register, binding, count, added| ReflectedBinding {
            kind,
            space: 0,
            register,
            count,
            set: 0,
            binding,
            added,
            stride: 0,
        };
        let stream = Some(AddedBinding::PulledStream(1));
        let made = elements(vec![
            of(SlotKind::Texture, 3, 35, 2, None),
            of(SlotKind::Sampler, 3, 19, 2, None),
            of(SlotKind::Storage, 5, 165, 3, None),
            of(SlotKind::Storage, 64, 192, 2, None),
            of(SlotKind::Uniform, 1, 1, 2, None),
            of(SlotKind::Texture, 9, 41, 2, stream),
        ]);
        let made: Vec<_> = made
            .iter()
            .map(|b| (b.register, b.binding, b.count))
            .collect();
        let want = [
            (3, 35, 1),
            (4, 36, 1),
            (3, 19, 1),
            (4, 20, 1),
            (5, 165, 1),
            (6, 166, 1),
            (7, 167, 1),
            (64, 192, 2),
            (1, 1, 2),
            (9, 41, 2),
        ];
        assert_eq!(made, want);
    }
}
