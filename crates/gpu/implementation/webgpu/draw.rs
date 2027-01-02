//! Blocks, binding sets, the pipeline and bind group caches, passes and draws.

use crate::fill::{clear_by_draw, no_fragment, quantise, resolve_by_draw};
use crate::memory::inside;
use crate::vertex::vertex_shadows;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::hash::Hash;
use std::num::NonZeroU64;
use std::rc::{Rc, Weak};

use wcontainers_gpu::Gpu;
use wcontainers_gpu::{
    MAX_BINDING_SETS, MAX_COLOR_TARGETS, PrepareDesc, caps::Features, caps::FormatUse,
    draw::DispatchCall, draw::DispatchGroups, draw::DrawCall, draw::DrawRange, draw::LoadOp,
    draw::PassDesc, draw::ScissorRect, draw::Viewport, error::DeviceStatus, error::GpuError,
    format::FORMAT_FACTS, format::FormatKind, resource::BindingEntry, resource::BindingLayoutKey,
    resource::BindingResource, slow::SlowPath, state::BlendDesc, state::DepthStencilDesc,
    state::INDEX_FORMATS, state::RasterDesc, state::StepMode, state::TargetLayout,
    state::VertexLayoutDesc,
};

#[cfg(test)]
use wcontainers_gpu_conformance::keys::made;

use crate::{
    HeldBuffer, HeldSampler, HeldView, WebGpu, buffer_of, convert, held, layout, program_of,
    query_set_of, set_of, texture_of, view_of,
};

/// How many objects the caches made, which tests read to prove the caching.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub(crate) struct Counters {
    /// Render and compute pipelines built.
    pub(crate) pipelines: u64,
    /// `setPipeline` calls.
    pub(crate) pipeline_binds: u64,
    /// Bind groups made.
    pub(crate) bind_groups: u64,
    /// Bind groups a set had for a layout, checked again because the bind epoch moved.
    pub(crate) group_rechecks: u64,
    /// Bind group layouts made.
    pub(crate) group_layouts: u64,
    /// Buffers given fresh storage by a `Discard` write.
    pub(crate) renames: u64,
    /// Textures given fresh storage by a `Discard` write.
    pub(crate) texture_renames: u64,
    /// Renames of buffers or textures that took storage from the pool instead of making it.
    pub(crate) spares_reused: u64,
    /// Pooled storage destroyed because the buffer or texture whose renames made it was destroyed.
    pub(crate) spares_dropped: u64,
    /// Uniform arena buffers moved to a new slice by a `Discard` write.
    pub(crate) slices: u64,
    /// Writes ordered through a staging buffer and a copy.
    pub(crate) staged_writes: u64,
    /// Bytes the device was asked to write into buffers (`write_buffer`, every route).
    pub(crate) buffer_bytes: u64,
    /// Bytes the device was asked to write into textures (`write_texture`, as given).
    pub(crate) texture_bytes: u64,
    /// Staging rings made (the first, and each larger one a submit's staged bytes needed).
    pub(crate) staging_rings: u64,
    /// Query rings made, which resolved query results are taken from as staged bytes are from
    /// the staging ring.
    pub(crate) query_rings: u64,
    /// Bytes the edge program merged into words, and the pieces it took.
    ///
    /// Bytes of buffer copies merged into their words by the edge program, and the pieces it
    /// merged them in (edge.rs).
    pub(crate) edge_bytes: u64,
    pub(crate) edge_pieces: u64,
    /// Words the edge program merged into, one invocation each.
    pub(crate) edge_words: u64,
    /// Dispatches of the program converting vertex streams (vertex.rs).
    pub(crate) conversion_dispatches: u64,
}

/// An immutable block, made once per distinct value.
#[derive(Debug)]
pub(crate) struct Block<D> {
    pub(crate) id: u64,
    pub(crate) desc: D,
    /// How many creations gave it out and were not destroyed yet.
    holders: Cell<u32>,
}

/// The blocks made so far, by value, so equal blocks are one block and one pipeline key.
#[derive(Default)]
pub(crate) struct BlockTables {
    pub(crate) blends: BlockTable<BlendDesc>,
    pub(crate) depth_stencils: BlockTable<DepthStencilDesc>,
    pub(crate) rasters: BlockTable<RasterDesc>,
    pub(crate) vertex_layouts: BlockTable<VertexLayoutDesc>,
}

pub(crate) struct BlockTable<D>(HashMap<D, Weak<Block<D>>>);

#[cfg(test)]
impl BlockTables {
    /// How many blend, depth-stencil and raster blocks and vertex layouts are held.
    pub(crate) fn held(&self) -> [usize; 4] {
        [
            self.blends.0.len(),
            self.depth_stencils.0.len(),
            self.rasters.0.len(),
            self.vertex_layouts.0.len(),
        ]
    }
}

/// What one creation holds of a block or a binding set it gives out.
const ONE_CREATION: u32 = 1;

impl<D> Default for BlockTable<D> {
    fn default() -> Self {
        BlockTable(HashMap::new())
    }
}

impl<D: Hash + Eq + Copy + 'static> BlockTable<D> {
    /// The block equal to `desc`, made with `id` if none is alive; says whether it was made.
    pub(crate) fn get(&mut self, desc: &D, id: u64) -> (Rc<Block<D>>, bool) {
        if let Some(b) = self.0.get(desc).and_then(Weak::upgrade) {
            b.holders.set(b.holders.get() + 1);
            return (b, false);
        }
        let b = Rc::new(Block {
            id,
            desc: *desc,
            holders: Cell::new(ONE_CREATION),
        });
        #[cfg(test)]
        made(desc);
        self.0.insert(*desc, Rc::downgrade(&b));
        (b, true)
    }

    /// Notes one destroy of `b`; once every creation is destroyed, forgets it and answers its id.
    pub(crate) fn release(&mut self, b: &Block<D>) -> Option<u64> {
        let n = b.holders.get().saturating_sub(1);
        b.holders.set(n);
        if n > 0 {
            return None;
        }
        self.0.remove(&b.desc);
        Some(b.id)
    }
}

/// The most dynamic offsets one bind group takes: the uniform buffer slots of one set.
pub(crate) const MAX_GROUP_DYNAMIC: usize = 16;

/// A binding set: its resources, its layout key, and its bind group for each group layout.
#[derive(Debug)]
pub(crate) struct SetObj {
    /// The number its handles carry.
    pub(crate) number: u64,
    /// How many creations gave it out and were not destroyed yet.
    holders: Cell<u32>,
    pub(crate) key: BindingLayoutKey,
    entries: Vec<(u32, SetRes)>,
    groups: RefCell<HashMap<SetGroupKey, Rc<SetGroup>>>,
}

/// A set's bind group for one group layout, and where the set's dynamic offsets come from.
#[derive(Debug)]
pub(crate) struct SetGroup {
    /// The bind epoch at which `group` was last known to be the set's.
    epoch: Cell<u64>,
    group: Rc<GroupObj>,
    /// The set's entries giving the layout's dynamic offsets, in the layout's order.
    dynamic: Box<[usize]>,
}

/// What a bind group is made of. Sets differing only in dynamic offsets, or naming different buffers of the uniform arena, share one.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct GroupKey {
    layout: u64,
    /// One an entry of the layout.
    entries: Vec<GroupEntry>,
}

/// One resource of a bind group.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct GroupEntry {
    /// A buffer's storage number, or another resource's.
    resource: u64,
    /// The fixed offset, zero for a dynamic one; for a view, its texture's generation.
    offset: u64,
    size: u64,
}

/// What a set's bind group is found by in the set: the number of the group layout.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct SetGroupKey {
    layout: u64,
}

#[derive(Debug)]
enum SetRes {
    Buffer {
        buffer: HeldBuffer,
        offset: u64,
        size: u64,
        /// Bound as storage the program may write.
        writable: bool,
    },
    View(HeldView),
    Sampler(HeldSampler),
}

/// Whether a program writes the buffer it binds as `ty`.
fn writes(ty: &wgpu::BindingType) -> bool {
    let written = wgpu::BufferBindingType::Storage { read_only: false };
    matches!(ty, wgpu::BindingType::Buffer { ty, .. } if *ty == written)
}

impl SetObj {
    /// How many bind groups the set holds, one a group layout it was bound with.
    #[cfg(test)]
    pub(crate) fn group_count(&self) -> usize {
        self.groups.borrow().len()
    }

    /// Notes one destroy; true once every creation is destroyed.
    pub(crate) fn release(&self) -> bool {
        let n = self.holders.get().saturating_sub(1);
        self.holders.set(n);
        n == 0
    }

    /// The key of the bind group this set makes with `gl`, and the entries giving its dynamic
    /// offsets.
    fn group_key(&self, gl: &GroupLayout) -> Result<(GroupKey, Vec<usize>), &'static str> {
        let mut entries = Vec::with_capacity(gl.entries.len());
        let mut dynamic = Vec::new();
        for le in &gl.entries {
            let i = self
                .entries
                .iter()
                .position(|(b, _)| *b == le.binding)
                .ok_or("a binding set lacks a binding its program reads")?;
            entries.push(match (&self.entries[i].1, &le.ty) {
                (
                    SetRes::Buffer {
                        buffer,
                        offset,
                        size,
                        writable,
                    },
                    wgpu::BindingType::Buffer {
                        has_dynamic_offset, ..
                    },
                ) if *writable || !writes(&le.ty) => {
                    let b = &buffer.0;
                    let offset = if *has_dynamic_offset {
                        dynamic.push(i);
                        0
                    } else {
                        b.base.get() + offset
                    };
                    GroupEntry {
                        resource: b.storage.get(),
                        offset,
                        size: *size,
                    }
                }
                (
                    SetRes::View(v),
                    wgpu::BindingType::Texture { .. } | wgpu::BindingType::StorageTexture { .. },
                ) => {
                    // A renamed texture's views are made again, so the group is too.
                    let generation = v.0.texture.as_ref().map_or(0, |t| t.0.generation.get());
                    GroupEntry {
                        resource: v.0.id,
                        offset: generation,
                        size: 0,
                    }
                }
                (SetRes::Sampler(s), wgpu::BindingType::Sampler(_)) => GroupEntry {
                    resource: s.0.id,
                    offset: 0,
                    size: 0,
                },
                _ => {
                    return Err(
                        "a binding set's resource is not of the kind its program reads, or is \
                         written by the program and not bound so",
                    );
                }
            });
        }
        let key = GroupKey {
            layout: gl.id,
            entries,
        };
        Ok((key, dynamic))
    }

    /// Fills `out` with the dynamic offsets of `group`; says how many.
    fn offsets(&self, group: &SetGroup, out: &mut [u32; MAX_GROUP_DYNAMIC]) -> usize {
        for (o, &i) in out.iter_mut().zip(&group.dynamic) {
            if let SetRes::Buffer { buffer, offset, .. } = &self.entries[i].1 {
                *o = (buffer.0.base.get() + offset) as u32;
            }
        }
        group.dynamic.len()
    }

    fn mark_used(&self, serial: u64) {
        for (_, r) in &self.entries {
            match r {
                SetRes::Buffer {
                    buffer, writable, ..
                } => {
                    buffer.0.used_in.set(serial);
                    if *writable {
                        buffer.0.wrote();
                    }
                }
                SetRes::View(v) => {
                    if let Some(t) = &v.0.texture {
                        t.0.used_in.set(serial);
                    }
                }
                SetRes::Sampler(_) => {}
            }
        }
    }
}

#[derive(Debug)]
pub(crate) struct GroupObj {
    id: u64,
    raw: wgpu::BindGroup,
    key: GroupKey,
    /// The pruning count when it was last bound.
    used: Cell<u64>,
}

pub(crate) struct GroupLayout {
    id: u64,
    raw: wgpu::BindGroupLayout,
    entries: Vec<wgpu::BindGroupLayoutEntry>,
}

/// A program's pipeline layout for one combination of layout keys.
pub(crate) struct ProgramLayout {
    raw: wgpu::PipelineLayout,
    groups: [Option<Rc<GroupLayout>>; MAX_BINDING_SETS],
    /// The bytes of immediates the program declares; a draw sets no more than these.
    immediates: usize,
}

/// Everything a render pipeline is built from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct PipelineKey {
    program: u64,
    blend: u64,
    depth_stencil: u64,
    raster: u64,
    vertex_layout: u64,
    targets: TargetLayout,
    /// The pass draws into the back end's own attachment (a pass without attachments).
    own_target: bool,
    topology: wgpu::PrimitiveTopology,
    /// A strip's index format, `uint32` for strips drawn without indices (it has no effect there);
    /// `None` for lists.
    strip_index: Option<wgpu::IndexFormat>,
    layouts: [BindingLayoutKey; MAX_BINDING_SETS],
    /// Front faces wind the other way: a strip's odd triangle drawn alone (`packed::Piece`).
    flipped: bool,
}

/// One resource of a binding set, by which a set made of the same ones is found.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct SetEntry {
    binding: u32,
    /// A program may write it: another set than one it reads alone, as the write is noted.
    written: bool,
    /// The object's number; no two objects have one, of whatever kind.
    object: u64,
    offset: u64,
    size: u64,
}

/// What a program's pipeline layout is found by.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct ProgramLayoutKey {
    program: u64,
    sets: [BindingLayoutKey; MAX_BINDING_SETS],
}

/// What a dispatch's pipeline is found by.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct ComputeKey {
    program: u64,
    sets: [BindingLayoutKey; MAX_BINDING_SETS],
}

/// What the target of a pass without attachments is found by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct OwnTargetKey {
    width: u32,
    height: u32,
    samples: u32,
}

#[derive(Default)]
pub(crate) struct Caches {
    sets: HashMap<Vec<SetEntry>, Weak<SetObj>>,
    /// How many binding sets were alive at the last pruning.
    sets_alive: usize,
    /// Bind groups by what they are made of, held while a set holds them or since the last
    /// pruning they were bound, so sets a front makes again each frame find theirs.
    groups: HashMap<GroupKey, Rc<GroupObj>>,
    /// How many bind groups were kept at the last pruning.
    groups_alive: usize,
    /// How many times the bind group table was pruned.
    group_prunings: u64,
    group_layouts: HashMap<Vec<wgpu::BindGroupLayoutEntry>, Rc<GroupLayout>>,
    layouts: HashMap<ProgramLayoutKey, Rc<ProgramLayout>>,
    pipelines: HashMap<PipelineKey, (u64, wgpu::RenderPipeline, Rc<ProgramLayout>)>,
    computes: HashMap<ComputeKey, (wgpu::ComputePipeline, Rc<ProgramLayout>)>,
    /// The targets of passes without attachments, at most [`MOST_SIZES`].
    own_targets: HashMap<OwnTargetKey, wgpu::TextureView>,
}

/// The sizes a table of the back end's own textures keeps, whatever number of them a guest draws at.
pub(crate) const MOST_SIZES: usize = 8;

impl Caches {
    /// Forgets the layouts and pipelines made with program or block `id`, destroyed.
    pub(crate) fn forget(&mut self, id: u64) {
        self.layouts.retain(|k, _| k.program != id);
        self.computes.retain(|k, _| k.program != id);
        self.pipelines.retain(|k, _| {
            ![
                k.program,
                k.blend,
                k.depth_stencil,
                k.raster,
                k.vertex_layout,
            ]
            .contains(&id)
        });
    }

    /// How many pipelines and program layouts are held.
    #[cfg(test)]
    pub(crate) fn held(&self) -> (usize, usize) {
        (
            self.pipelines.len() + self.computes.len(),
            self.layouts.len(),
        )
    }

    /// How many sizes of passes without attachments hold a target.
    #[cfg(test)]
    pub(crate) fn own_targets_held(&self) -> usize {
        self.own_targets.len()
    }

    /// How many bind groups the table holds.
    #[cfg(test)]
    pub(crate) fn groups(&self) -> usize {
        self.groups.len()
    }

    /// How many binding sets the table holds, live or not yet pruned.
    #[cfg(test)]
    pub(crate) fn sets(&self) -> usize {
        self.sets.len()
    }

    /// Forgets binding sets and bind groups nothing holds any more.
    pub(crate) fn prune(&mut self) {
        prune(&mut self.sets, &mut self.sets_alive);
        if self.groups.len() > 2 * self.groups_alive.max(PRUNE_LEAST) {
            let now = self.group_prunings;
            self.groups
                .retain(|_, g| Rc::strong_count(g) > 1 || g.used.get() == now);
            self.groups_alive = self.groups.len();
            self.group_prunings += 1;
        }
    }
}

/// Entries a table may hold before it is first pruned.
const PRUNE_LEAST: usize = 64;

/// The immediates to set of those `given`: as many as the program of `layout` declares, padded to whole words, as WebGPU
/// sets them; none where that is no byte, as wgpu's browser back end has no such call and ends the program at one.
fn immediates(layout: &ProgramLayout, given: &[u8]) -> Option<Vec<u8>> {
    let mut bytes = given[..given.len().min(layout.immediates)].to_vec();
    let align = wgpu::IMMEDIATE_DATA_ALIGNMENT as usize;
    bytes.resize(bytes.len().next_multiple_of(align), 0);
    (!bytes.is_empty()).then_some(bytes)
}

/// Forgets entries nothing holds, once the table has doubled since it was last pruned, so each
/// insert costs constant time on average.
fn prune<K, V>(table: &mut HashMap<K, Weak<V>>, alive: &mut usize) {
    if table.len() > 2 * (*alive).max(PRUNE_LEAST) {
        table.retain(|_, v| v.strong_count() > 0);
        *alive = table.len();
    }
}

/// One color attachment as the pass opened it.
struct ColorRaw {
    view: wgpu::TextureView,
    resolve: Option<wgpu::TextureView>,
    slice: Option<u32>,
    clear: Option<wgpu::Color>,
}

/// The depth-stencil attachment: for each aspect it has and writes, its clear value if any.
struct DepthRaw {
    view: wgpu::TextureView,
    depth: Option<Option<f32>>,
    stencil: Option<Option<u32>>,
}

/// The open pass, and what it last set, so a draw sets only what changed.
pub(crate) struct Pass {
    pub(crate) rp: wgpu::RenderPass<'static>,
    pub(crate) occlusion: bool,
    /// The interface index of the running occlusion query.
    pub(crate) query_running: Option<u32>,
    targets: TargetLayout,
    own_target: bool,
    width: u32,
    height: u32,
    colors: Vec<Option<ColorRaw>>,
    depth: Option<DepthRaw>,
    pub(crate) occlusion_set: Option<Rc<crate::QuerySetObj>>,
    /// The page of the query set this part counts in (0: the set's own).
    pub(crate) page: usize,
    last: Last,
    /// The textures it draws or resolves into, which a write may not rename while it is open.
    pub(crate) attached: Vec<crate::HeldTexture>,
    /// Its depth and stencil texture where it writes one of the two and only reads the other, which draws read from a copy.
    half_read: Option<crate::HeldTexture>,
    /// Its targets of 16-bit packed formats, rounded to their bits whenever a part of it ends.
    packed: Vec<crate::fill::PackedTarget>,
    /// The colour slots drawing into a packed format, a bit each.
    packed_slots: u32,
    /// Whether a draw wrote those slots since they were last rounded.
    packed_unrounded: bool,
}

#[derive(Default)]
struct Last {
    key: Option<PipelineKey>,
    pipeline: u64,
    layout: Option<Rc<ProgramLayout>>,
    groups: [Option<LastGroup>; MAX_BINDING_SETS],
    vertex: Vec<Option<(u64, u64, u64)>>,
    index: Option<(u64, u64, u64, wgpu::IndexFormat)>,
    viewport: Option<Viewport>,
    scissor: Option<ScissorRect>,
    blend_constant: Option<[u32; 4]>,
    stencil_reference: Option<u8>,
}

/// The bind group a group index holds, and the set and offsets it was bound for.
struct LastGroup {
    set: Rc<SetObj>,
    group: Rc<SetGroup>,
    offsets: [u32; MAX_GROUP_DYNAMIC],
    count: usize,
}

/// Whether a clear value would change these bits of a format of 32-bit float channels: a
/// denormal (flushed) or a NaN (its payload quieted) among the channels it has.
pub(crate) fn float_bits_changed(
    format: wcontainers_gpu::format::Format,
    bits: crate::fill::Words,
) -> bool {
    let (_, _, bytes) = FORMAT_FACTS[format as usize].block;
    let channels = FORMAT_FACTS[format as usize].components.count_ones();
    FORMAT_FACTS[format as usize].kind == FormatKind::Float
        && bytes == channels * size_of::<f32>() as u32
        && bits[..channels as usize].iter().any(|&b| {
            let f = f32::from_bits(b);
            f.is_subnormal() || f.is_nan()
        })
}

fn color_value(bits: [u32; 4], kind: FormatKind) -> wgpu::Color {
    let [r, g, b, a] = match kind {
        FormatKind::Uint => bits.map(f64::from),
        FormatKind::Sint => bits.map(|b| f64::from(b as i32)),
        _ => bits.map(|b| f64::from(f32::from_bits(b))),
    };
    wgpu::Color { r, g, b, a }
}

/// Opens a render pass on `encoder`; `resume` loads every attachment instead of clearing.
fn open(
    encoder: &mut wgpu::CommandEncoder,
    colors: &[Option<ColorRaw>],
    depth: &Option<DepthRaw>,
    occlusion: Option<&wgpu::QuerySet>,
    resume: bool,
) -> wgpu::RenderPass<'static> {
    // Attachments always store: a pass may be split by an ordered write, and its first part must
    // keep what it drew.
    fn load<V>(clear: Option<V>, resume: bool) -> wgpu::LoadOp<V> {
        match clear {
            Some(v) if !resume => wgpu::LoadOp::Clear(v),
            _ => wgpu::LoadOp::Load,
        }
    }
    let attachments: Vec<_> = colors
        .iter()
        .map(|c| {
            c.as_ref().map(|c| wgpu::RenderPassColorAttachment {
                view: &c.view,
                depth_slice: c.slice,
                resolve_target: c.resolve.as_ref(),
                ops: wgpu::Operations {
                    load: load(c.clear, resume),
                    store: wgpu::StoreOp::Store,
                },
            })
        })
        .collect();
    let depth_stencil_attachment = depth
        .as_ref()
        .map(|d| wgpu::RenderPassDepthStencilAttachment {
            view: &d.view,
            depth_ops: d.depth.map(|clear| wgpu::Operations {
                load: load(clear, resume),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: d.stencil.map(|clear| wgpu::Operations {
                load: load(clear, resume),
                store: wgpu::StoreOp::Store,
            }),
        });
    encoder
        .begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &attachments,
            depth_stencil_attachment,
            timestamp_writes: None,
            occlusion_query_set: occlusion,
            multiview_mask: None,
        })
        .forget_lifetime()
}

pub(crate) fn binding_set(
    gpu: &mut WebGpu,
    entries: &[BindingEntry<'_, WebGpu>],
) -> Result<crate::BindingSet, GpuError> {
    let mut key = Vec::with_capacity(entries.len());
    let mut layout_key = BindingLayoutKey::default();
    let mut res = Vec::with_capacity(entries.len());
    for e in entries {
        let r = match &e.resource {
            BindingResource::UniformBuffer(r) | BindingResource::StorageBuffer { range: r, .. } => {
                let buffer = held(&gpu.objects.buffers, r.buffer.0)
                    .ok_or(GpuError::Invalid("a binding of a destroyed buffer"))?;
                if !inside(r.offset, r.size, buffer.0.desc.size) {
                    return Err(GpuError::Invalid("a binding past its buffer's end"));
                }
                buffer.0.in_sets.set(true);
                SetRes::Buffer {
                    buffer,
                    offset: r.offset,
                    size: r.size,
                    writable: matches!(
                        e.resource,
                        BindingResource::StorageBuffer { writable: true, .. }
                    ),
                }
            }
            BindingResource::Texture(v) => {
                let v = held(&gpu.objects.views, v.0)
                    .ok_or(GpuError::Invalid("a binding of a destroyed view"))?;
                let filterable =
                    gpu.caps.formats.uses[v.0.format as usize].contains(FormatUse::FILTER);
                if let Some(bit) = crate::layout::texture_bit(e.binding)
                    && !filterable
                {
                    layout_key.unfilterable_textures |= 1u128 << bit;
                }
                SetRes::View(v)
            }
            BindingResource::StorageTexture { view, .. } => SetRes::View(
                held(&gpu.objects.views, view.0)
                    .ok_or(GpuError::Invalid("a binding of a destroyed view"))?,
            ),
            BindingResource::Sampler(s) => SetRes::Sampler(
                held(&gpu.objects.samplers, s.0)
                    .ok_or(GpuError::Invalid("a binding of a destroyed sampler"))?,
            ),
            BindingResource::TexelBuffer { .. } => {
                return Err(GpuError::Absent(Features::TEXEL_BUFFERS));
            }
            BindingResource::Table(t) => match **t {},
        };
        let (written, object, offset, size) = match &r {
            SetRes::Buffer {
                buffer,
                offset,
                size,
                writable,
            } => (*writable, buffer.0.id, *offset, *size),
            SetRes::View(v) => (false, v.0.id, 0, 0),
            SetRes::Sampler(s) => (false, s.0.id, 0, 0),
        };
        if res.iter().any(|(b, _)| *b == e.binding) {
            return Err(GpuError::Invalid("two entries at one binding"));
        }
        key.push(SetEntry {
            binding: e.binding,
            written,
            object,
            offset,
            size,
        });
        res.push((e.binding, r));
    }
    key.sort_unstable();
    if let Some(set) = gpu.caches.sets.get(&key).and_then(Weak::upgrade) {
        set.holders.set(set.holders.get() + 1);
        let number = set.number;
        // A set every creation destroyed may still be held by recorded work: it is given out again.
        gpu.objects.sets.insert(number, crate::HeldSet(set));
        return Ok(crate::BindingSet(number));
    }
    let number = gpu.id();
    let set = Rc::new(SetObj {
        number,
        holders: Cell::new(ONE_CREATION),
        key: layout_key,
        entries: res,
        groups: RefCell::default(),
    });
    #[cfg(test)]
    made(&key);
    gpu.caches.sets.insert(key, Rc::downgrade(&set));
    gpu.objects.sets.insert(number, crate::HeldSet(set));
    Ok(crate::BindingSet(number))
}

fn program_layout(
    gpu: &mut WebGpu,
    program: &crate::ProgramObj,
    sets: [BindingLayoutKey; MAX_BINDING_SETS],
) -> Result<Rc<ProgramLayout>, &'static str> {
    let key = ProgramLayoutKey {
        program: program.id(),
        sets,
    };
    if let Some(l) = gpu.caches.layouts.get(&key) {
        return Ok(l.clone());
    }
    let max_dynamic = gpu
        .device
        .limits()
        .max_dynamic_uniform_buffers_per_pipeline_layout;
    let groups = layout::derive(&program.stages().collect::<Vec<_>>(), &sets, max_dynamic)?;
    let used = groups
        .iter()
        .rposition(|g| !g.is_empty())
        .map_or(0, |i| i + 1);
    let mut out: [Option<Rc<GroupLayout>>; MAX_BINDING_SETS] = Default::default();
    for (i, entries) in groups.into_iter().enumerate().take(used) {
        if entries.is_empty() {
            continue;
        }
        let gl = match gpu.caches.group_layouts.get(&entries) {
            Some(gl) => gl.clone(),
            None => {
                let raw = gpu
                    .device
                    .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                        label: None,
                        entries: &entries,
                    });
                gpu.counters.group_layouts += 1;
                let gl = Rc::new(GroupLayout {
                    id: gpu.id(),
                    raw,
                    entries: entries.clone(),
                });
                #[cfg(test)]
                made(&entries);
                gpu.caches.group_layouts.insert(entries, gl.clone());
                gl
            }
        };
        out[i] = Some(gl);
    }
    let refs: Vec<Option<&wgpu::BindGroupLayout>> = out[..used]
        .iter()
        .map(|g| g.as_ref().map(|g| &g.raw))
        .collect();
    let raw = gpu
        .device
        .create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &refs,
            immediate_size: program.immediate_size(),
        });
    let l = Rc::new(ProgramLayout {
        raw,
        groups: out,
        immediates: program.immediate_size() as usize,
    });
    #[cfg(test)]
    made(&key);
    gpu.caches.layouts.insert(key, l.clone());
    Ok(l)
}

/// The bind group of `set` for `gl`: checked again only when the bind epoch moved, and shared
/// between sets made of the same things.
fn set_group(
    gpu: &mut WebGpu,
    set: &SetObj,
    gl: &GroupLayout,
) -> Result<Rc<SetGroup>, &'static str> {
    let own = SetGroupKey { layout: gl.id };
    let found = set.groups.borrow().get(&own).cloned();
    let now = gpu.caches.group_prunings;
    if let Some(g) = &found
        && g.epoch.get() == gpu.bind_epoch
    {
        g.group.used.set(now);
        return Ok(g.clone());
    }
    if found.is_some() {
        gpu.counters.group_rechecks += 1;
    }
    let (key, dynamic) = set.group_key(gl)?;
    if let Some(g) = found
        && g.group.key == key
    {
        g.epoch.set(gpu.bind_epoch);
        g.group.used.set(now);
        return Ok(g);
    }
    let group = match gpu.caches.groups.get(&key) {
        Some(g) => g.clone(),
        None => make_group(gpu, set, gl, key)?,
    };
    group.used.set(now);
    let g = Rc::new(SetGroup {
        epoch: Cell::new(gpu.bind_epoch),
        group,
        dynamic: dynamic.into(),
    });
    #[cfg(test)]
    made(&own);
    set.groups.borrow_mut().insert(own, g.clone());
    Ok(g)
}

fn make_group(
    gpu: &mut WebGpu,
    set: &SetObj,
    gl: &GroupLayout,
    key: GroupKey,
) -> Result<Rc<GroupObj>, &'static str> {
    let buffers: Vec<Option<wgpu::Buffer>> = set
        .entries
        .iter()
        .map(|(_, r)| match r {
            SetRes::Buffer { buffer, .. } => Some(buffer.0.raw.borrow().clone()),
            _ => None,
        })
        .collect();
    let views: Vec<Option<wgpu::TextureView>> = set
        .entries
        .iter()
        .map(|(_, r)| match r {
            SetRes::View(v) => Some(v.0.read()),
            _ => None,
        })
        .collect();
    let mut entries = Vec::with_capacity(gl.entries.len());
    for (le, &GroupEntry { offset, size, .. }) in gl.entries.iter().zip(&key.entries) {
        let i = set
            .entries
            .iter()
            .position(|(b, _)| *b == le.binding)
            .ok_or("a binding set lacks a binding its program reads")?;
        let resource = match &set.entries[i].1 {
            SetRes::Buffer { buffer, .. } => {
                if !matches!(
                    le.ty,
                    wgpu::BindingType::Buffer {
                        has_dynamic_offset: true,
                        ..
                    }
                ) {
                    buffer.0.static_bound.set(true);
                }
                wgpu::BindingResource::Buffer(wgpu::BufferBinding {
                    buffer: buffers[i].as_ref().ok_or("buffer")?,
                    offset,
                    // WebGPU takes a size left out as the rest of the buffer.
                    size: Some(NonZeroU64::new(size).ok_or("a buffer binding of no bytes")?),
                })
            }
            SetRes::View(_) => wgpu::BindingResource::TextureView(views[i].as_ref().ok_or("view")?),
            SetRes::Sampler(s) => {
                if s.0.filtering
                    && le.ty == wgpu::BindingType::Sampler(wgpu::SamplerBindingType::NonFiltering)
                {
                    return Err(
                        "a filtering sampler with a texture this device cannot filter; fronts filter in the program (FilterInShader)",
                    );
                }
                wgpu::BindingResource::Sampler(&s.0.raw)
            }
        };
        entries.push(wgpu::BindGroupEntry {
            binding: le.binding,
            resource,
        });
    }
    let raw = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &gl.raw,
        entries: &entries,
    });
    gpu.counters.bind_groups += 1;
    let g = Rc::new(GroupObj {
        id: gpu.id(),
        raw,
        key: key.clone(),
        used: Cell::new(0),
    });
    #[cfg(test)]
    made(&key);
    gpu.caches.groups.insert(key, g.clone());
    Ok(g)
}

fn render_pipeline(
    gpu: &mut WebGpu,
    key: &PipelineKey,
    call: &PrepareDesc<'_, WebGpu>,
) -> Result<(u64, wgpu::RenderPipeline, Rc<ProgramLayout>), &'static str> {
    let blocks = (
        program_of(gpu, call.program),
        held(&gpu.objects.vertex_layouts, call.vertex_layout.0),
        held(&gpu.objects.blends, call.blend.0),
        held(&gpu.objects.rasters, call.raster.0),
        held(&gpu.objects.depth_stencils, call.depth_stencil.0),
    );
    let (Some(program), Some(vertex_layout), Some(blend), Some(raster), Some(depth_stencil)) =
        blocks
    else {
        return Err(GpuError::GONE);
    };
    let crate::ProgramObj::Render {
        vertex, fragment, ..
    } = &*program
    else {
        return Err("draw with a compute program");
    };
    let layout = program_layout(gpu, &program, key.layouts)?;
    let vl = &vertex_layout.0.desc;
    // Streams read through shadows (`VertexFormatConverted`) take the shadow's layout.
    let shadows = gpu.vertices.plans.get(&vertex_layout.0.id).cloned();
    let shadow = |s: usize| shadows.as_ref().and_then(|p| p[s].as_ref());
    let attributes: Vec<Vec<wgpu::VertexAttribute>> = (0..vl.streams.len())
        .map(|s| {
            if let Some(p) = shadow(s) {
                return p.attributes.clone();
            }
            vl.attributes
                .iter()
                .flatten()
                .filter(|a| usize::from(a.stream) == s)
                .filter_map(|a| {
                    Some(wgpu::VertexAttribute {
                        format: convert::vertex_format(a.format)?,
                        offset: u64::from(a.offset),
                        shader_location: a.location,
                    })
                })
                .collect()
        })
        .collect();
    // WebGPU asks a buffer for every stream of a pipeline: one the program reads nothing from is none of it.
    let reads = |attrs: &Vec<wgpu::VertexAttribute>| {
        let location =
            |a: &wgpu::VertexAttribute| vertex.0.attributes >> a.shader_location & 1 == 1;
        attrs.iter().any(location)
    };
    let streams = attributes.iter().rposition(reads).map_or(0, |i| i + 1);
    let buffers: Vec<Option<wgpu::VertexBufferLayout>> = vl.streams[..streams]
        .iter()
        .zip(&attributes)
        .enumerate()
        .map(|(i, (s, attrs))| {
            s.filter(|_| reads(attrs))
                .map(|s| wgpu::VertexBufferLayout {
                    array_stride: shadow(i).map_or(u64::from(s.stride), |p| p.stride()),
                    step_mode: match s.step {
                        StepMode::Vertex => wgpu::VertexStepMode::Vertex,
                        StepMode::Instance(_) => wgpu::VertexStepMode::Instance,
                    },
                    attributes: attrs,
                })
        })
        .collect();
    let blend = &blend.0.desc;
    let outputs = fragment.as_ref().map_or(0, |f| f.0.targets);
    let mut targets: Vec<Option<wgpu::ColorTargetState>> = Vec::new();
    if key.own_target {
        targets.push(Some(wgpu::ColorTargetState {
            format: wgpu::TextureFormat::R8Unorm,
            blend: None,
            write_mask: wgpu::ColorWrites::empty(),
        }));
    } else {
        let used = key
            .targets
            .colors
            .iter()
            .rposition(Option::is_some)
            .map_or(0, |i| i + 1);
        for (i, format) in key.targets.colors[..used].iter().enumerate() {
            let Some(f) = *format else {
                targets.push(None);
                continue;
            };
            let t = blend.target(i);
            // A target the program has no output for keeps what it holds, as in every API. Integer
            // targets ignore blending, as there too; any other format this device cannot blend is
            // the front's to blend in the program (BlendInShader).
            let written = outputs >> i & 1 == 1;
            let blend = match t.blend.filter(|_| written) {
                Some(_)
                    if matches!(
                        FORMAT_FACTS[f as usize].kind,
                        FormatKind::Uint | FormatKind::Sint
                    ) =>
                {
                    None
                }
                Some(_) if !gpu.caps.formats.uses[f as usize].contains(FormatUse::BLEND) => {
                    return Err(
                        "blending into a format this device cannot blend; fronts blend in the program (BlendInShader)",
                    );
                }
                b => b.map(|(c, a)| wgpu::BlendState {
                    color: blend_component(c),
                    alpha: blend_component(a),
                }),
            };
            // Converted formats keep the channels they lack as they read.
            let mut write_mask = match written {
                true => convert::color_writes(t.writes),
                false => wgpu::ColorWrites::empty(),
            };
            if let Some(kept) = crate::packed::drawn(f) {
                write_mask &= kept;
            }
            targets.push(Some(wgpu::ColorTargetState {
                format: convert::texture_format(f),
                blend,
                write_mask,
            }));
        }
    }
    // A depth goes nowhere where there is none to write.
    let takes_depth = key.targets.depth_stencil.is_some_and(crate::has_depth);
    let fragment = match fragment {
        Some(f) => {
            let depthless = f.0.depthless.as_ref().filter(|_| !takes_depth);
            let module = depthless.unwrap_or(&f.0.raw).clone();
            Some((module, crate::ENTRY_POINT, targets))
        }
        None if targets.iter().all(Option::is_none) => None,
        // WebGPU draws into colour targets only with a fragment stage: one writing nothing.
        None => Some((no_fragment(gpu), crate::fill::NO_FRAGMENT, targets)),
    };
    let raster = &raster.0.desc;
    let ds = &depth_stencil.0.desc;
    let triangles = matches!(
        key.topology,
        wgpu::PrimitiveTopology::TriangleList | wgpu::PrimitiveTopology::TriangleStrip
    );
    let depth_stencil = key.targets.depth_stencil.map(|f| {
        let has_depth = crate::has_depth(f);
        let stencil = ds.stencil.filter(|_| crate::has_stencil(f));
        wgpu::DepthStencilState {
            format: convert::texture_format(f),
            depth_write_enabled: Some(has_depth && ds.depth_compare.is_some() && ds.depth_write),
            depth_compare: ds
                .depth_compare
                .filter(|_| has_depth)
                .map_or(Some(wgpu::CompareFunction::Always), |c| {
                    Some(convert::compare(c))
                }),
            stencil: match stencil {
                Some((front, back)) => wgpu::StencilState {
                    front: convert::stencil_face(&front),
                    back: convert::stencil_face(&back),
                    read_mask: u32::from(ds.stencil_read_mask[0]),
                    write_mask: u32::from(ds.stencil_write_mask[0]),
                },
                None => wgpu::StencilState::default(),
            },
            bias: if triangles {
                wgpu::DepthBiasState {
                    constant: f32::from_bits(raster.depth_bias) as i32,
                    slope_scale: f32::from_bits(raster.depth_bias_slope),
                    clamp: f32::from_bits(raster.depth_bias_clamp),
                }
            } else {
                wgpu::DepthBiasState::default()
            },
        }
    });
    let raw = gpu
        .device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: Some(&layout.raw),
            vertex: wgpu::VertexState {
                module: &vertex.0.raw,
                entry_point: Some(crate::ENTRY_POINT),
                compilation_options: Default::default(),
                buffers: &buffers,
            },
            primitive: wgpu::PrimitiveState {
                topology: key.topology,
                strip_index_format: key.strip_index,
                front_face: match (convert::front_face(raster.front), key.flipped) {
                    (wgpu::FrontFace::Ccw, true) => wgpu::FrontFace::Cw,
                    (wgpu::FrontFace::Cw, true) => wgpu::FrontFace::Ccw,
                    (face, false) => face,
                },
                cull_mode: convert::cull(raster.cull),
                unclipped_depth: !raster.depth_clip,
                polygon_mode: convert::fill(raster.fill),
                conservative: false,
            },
            depth_stencil,
            multisample: wgpu::MultisampleState {
                count: key.targets.samples,
                mask: u64::from(raster.sample_mask),
                // WebGPU takes alpha to coverage for more than one sample alone: of one, it changes nothing, as in OpenGL.
                alpha_to_coverage_enabled: blend.alpha_to_coverage && key.targets.samples > 1,
            },
            fragment: fragment
                .as_ref()
                .map(|(module, entry, targets)| wgpu::FragmentState {
                    module,
                    entry_point: Some(entry),
                    compilation_options: Default::default(),
                    targets,
                }),
            multiview_mask: None,
            cache: None,
        });
    gpu.counters.pipelines += 1;
    Ok((gpu.id(), raw, layout))
}

pub(crate) fn begin_pass_impl(gpu: &mut WebGpu, pass: &PassDesc<'_, WebGpu>) {
    if gpu.pass.is_some() {
        gpu.fail("begin_pass inside a pass");
        return;
    }
    let serial = gpu.serial;
    let mut targets = TargetLayout {
        colors: [None; MAX_COLOR_TARGETS],
        depth_stencil: None,
        samples: 1,
    };
    let (mut width, mut height) = (0, 0);
    let mut colors = Vec::new();
    let mut by_draw = Vec::new();
    let mut attached = Vec::new();
    let mut packed = Vec::new();
    let mut packed_slots = 0;
    for (i, c) in pass.colors.iter().enumerate() {
        let Some(c) = c else {
            colors.push(None);
            continue;
        };
        let resolve = match c.resolve {
            Some(r) => match view_of(gpu, r) {
                Some(r) => Some(r),
                None => return gpu.fail(GpuError::GONE),
            },
            None => None,
        };
        let Some(v) = view_of(gpu, c.view) else {
            return gpu.fail(GpuError::GONE);
        };
        for (view, t) in std::iter::once(&*v)
            .chain(resolve.as_deref())
            .filter_map(|v| Some((v, v.texture.as_ref()?)))
        {
            t.0.used_in.set(serial);
            attached.push(t.clone());
            if let Some(desc) = view.desc.filter(|d| crate::packed::quantised(d.format)) {
                packed.push(crate::fill::PackedTarget {
                    format: desc.format,
                    texture: t.0.raw(),
                    mip: desc.base_mip,
                    z: if view.three_d {
                        c.depth_slice
                    } else {
                        desc.base_layer
                    },
                });
            }
        }
        if crate::packed::quantised(v.format) {
            packed_slots |= 1 << i;
        }
        targets.colors[i] = Some(v.format);
        targets.samples = v.samples;
        (width, height) = (v.width, v.height);
        colors.push(Some(ColorRaw {
            view: v.raw(),
            resolve: resolve.map(|r| r.raw()),
            slice: v.three_d.then_some(c.depth_slice),
            clear: match c.load {
                LoadOp::Load => None,
                LoadOp::Clear(bits) => {
                    let kind = FORMAT_FACTS[v.format as usize].kind;
                    let exact = |b: u32| match kind {
                        FormatKind::Uint => b <= 1 << f32::MANTISSA_DIGITS,
                        FormatKind::Sint => (b as i32).unsigned_abs() <= 1 << f32::MANTISSA_DIGITS,
                        _ => true,
                    };
                    if (gpu.float_clears && !bits.iter().all(|b| exact(*b)))
                        || float_bits_changed(v.format, bits)
                    {
                        // Loaded, then cleared by a draw once the pass is open.
                        by_draw.push((i, bits));
                        None
                    } else {
                        Some(crate::packed::clear(v.format, color_value(bits, kind)))
                    }
                }
                LoadOp::DontCare => Some(crate::packed::clear(v.format, wgpu::Color::TRANSPARENT)),
            },
        }));
    }
    let used = colors
        .iter()
        .rposition(Option::is_some)
        .map_or(0, |i| i + 1);
    colors.truncate(used);
    let depth_view = match pass.depth.as_ref() {
        Some(d) => match view_of(gpu, d.view) {
            Some(v) => Some(v),
            None => return gpu.fail(GpuError::GONE),
        },
        None => None,
    };
    let mut half_read = None;
    let depth = pass.depth.as_ref().zip(depth_view).map(|(d, v)| {
        if let Some(t) = &v.texture {
            t.0.used_in.set(serial);
            attached.push(t.clone());
        }
        let read_only = (d.depth.map(|a| a.read_only), d.stencil.map(|a| a.read_only));
        if matches!(read_only, (Some(depth), Some(stencil)) if depth != stencil) {
            half_read = v.texture.clone();
        }
        targets.depth_stencil = Some(v.format);
        targets.samples = v.samples;
        (width, height) = (v.width, v.height);
        fn aspect<V: Copy, W>(
            ops: Option<wcontainers_gpu::draw::AspectOps<V>>,
            f: impl Fn(V) -> W,
        ) -> Option<Option<W>> {
            ops.filter(|o| !o.read_only).map(|o| match o.load {
                LoadOp::Load => None,
                LoadOp::Clear(v) => Some(f(v)),
                LoadOp::DontCare => None,
            })
        }
        DepthRaw {
            view: v.raw(),
            depth: aspect(d.depth, f32::from_bits),
            stencil: aspect(d.stencil, u32::from),
        }
    });
    let own_target = colors.is_empty() && depth.is_none();
    if own_target {
        let Some(e) = pass.empty else {
            gpu.fail("a pass with no attachment and no empty size");
            return;
        };
        targets.colors[0] = Some(wcontainers_gpu::format::Format::R8Unorm);
        targets.samples = e.samples;
        (width, height) = (e.width, e.height);
        let device = &gpu.device;
        let own_targets = &mut gpu.caches.own_targets;
        let key = OwnTargetKey {
            width: e.width,
            height: e.height,
            samples: e.samples,
        };
        crate::memory::room(own_targets, &key, MOST_SIZES);
        let view = own_targets
            .entry(key)
            .or_insert_with(|| {
                #[cfg(test)]
                made(&key);
                device
                    .create_texture(&wgpu::TextureDescriptor {
                        label: None,
                        size: wgpu::Extent3d {
                            width: e.width,
                            height: e.height,
                            depth_or_array_layers: 1,
                        },
                        mip_level_count: 1,
                        sample_count: e.samples,
                        dimension: wgpu::TextureDimension::D2,
                        format: wgpu::TextureFormat::R8Unorm,
                        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                        view_formats: &[],
                    })
                    .create_view(&Default::default())
            })
            .clone();
        colors.push(Some(ColorRaw {
            view,
            resolve: None,
            slice: None,
            clear: Some(wgpu::Color::TRANSPARENT),
        }));
    }
    let occlusion_set = match pass.occlusion {
        Some(q) => match query_set_of(gpu, q) {
            Some(q) => Some(q),
            None => return gpu.fail(GpuError::GONE),
        },
        None => None,
    };
    let first_page = occlusion_set.as_ref().map(|q| q.page(0));
    let mut rp = open(gpu.encoder(), &colors, &depth, first_page.as_ref(), false);
    for (i, bits) in by_draw {
        clear_by_draw(gpu, &mut rp, &targets, i, bits);
    }
    gpu.pass = Some(Pass {
        rp,
        occlusion: occlusion_set.is_some(),
        query_running: None,
        targets,
        own_target,
        width,
        height,
        colors,
        depth,
        occlusion_set,
        page: 0,
        last: Last::default(),
        attached,
        half_read,
        packed,
        packed_slots,
        packed_unrounded: false,
    });
}

/// Ends `pass`, rounding its packed targets to their bits (`PackedTargetQuantised`).
pub(crate) fn close_pass(gpu: &mut WebGpu, pass: Pass) {
    let Pass {
        rp,
        packed,
        half_read,
        ..
    } = pass;
    drop(rp);
    for t in &packed {
        quantise(gpu, t);
    }
    if let Some(t) = half_read {
        crate::memory::read_itself(gpu, &t.0);
    }
}

/// Ends the open pass, records `between` outside it, and opens the pass again loading what it
/// drew, counted as the slow path `why` that needs it.
pub(crate) fn split_pass(gpu: &mut WebGpu, why: SlowPath, between: impl FnOnce(&mut WebGpu)) {
    split_onto_page(gpu, why, between, false);
}

/// `split_pass`, also moving the next part to a page of its query set with a free slot
/// when `move_page` or a query runs.
pub(crate) fn split_onto_page(
    gpu: &mut WebGpu,
    why: SlowPath,
    between: impl FnOnce(&mut WebGpu),
    move_page: bool,
) {
    let Some(mut pass) = gpu.pass.take() else {
        between(gpu);
        return;
    };
    // A running query carries over: it ends here and goes on in a spare slot in the next
    // part, whose count resolving adds (`QueriesSegmented`).
    let mut carried = None;
    if let Some(set) = &pass.occlusion_set {
        set.settle();
        let running = pass.query_running;
        if running.is_some() || move_page {
            let page = set.page_with_room(&gpu.device);
            if let Some(index) = running {
                pass.rp.end_occlusion_query();
                let slot = set.take(page).expect("the page has room");
                set.carry(index, page, slot, false);
                gpu.record_slow_path(SlowPath::QueriesSegmented);
                carried = Some(slot);
            }
            pass.page = page;
        }
    }
    gpu.record_slow_path(why);
    drop(pass.rp);
    for t in &pass.packed {
        quantise(gpu, t);
    }
    pass.packed_unrounded = false;
    between(gpu);
    let raw = pass.occlusion_set.as_ref().map(|q| q.page(pass.page));
    // `between` may have submitted: the encoder is made again where it did, and the pass draws into
    // its textures in that one.
    for t in &pass.attached {
        t.0.used_in.set(gpu.serial);
    }
    let encoder = gpu.encoder();
    pass.rp = open(encoder, &pass.colors, &pass.depth, raw.as_ref(), true);
    if let Some(slot) = carried {
        pass.rp.begin_occlusion_query(slot);
    }
    pass.last = Last::default();
    gpu.pass = Some(pass);
}

/// Builds the pipeline of a combination before its first draw, as that draw would.
/// A strip's index format is not known ahead, so a strip is built for both.
pub(crate) fn prepare_impl(gpu: &mut WebGpu, desc: &PrepareDesc<'_, WebGpu>) {
    let Some(topology) = convert::topology(desc.topology) else {
        return;
    };
    let Some(program) = program_of(gpu, desc.program) else {
        return gpu.fail(GpuError::GONE);
    };
    let targets = desc.targets;
    let own_target = targets.colors.iter().all(Option::is_none) && targets.depth_stencil.is_none();
    let key = PipelineKey {
        program: program.id(),
        blend: desc.blend.0,
        depth_stencil: desc.depth_stencil.0,
        raster: desc.raster.0,
        vertex_layout: desc.vertex_layout.0,
        targets: if own_target {
            TargetLayout {
                colors: {
                    let mut c = [None; MAX_COLOR_TARGETS];
                    c[0] = Some(wcontainers_gpu::format::Format::R8Unorm);
                    c
                },
                ..targets
            }
        } else {
            targets
        },
        own_target,
        topology,
        strip_index: None,
        layouts: program.own_keys(desc.layouts),
        flipped: false,
    };
    let strips: &[_] = match topology.is_strip() {
        true => &[
            Some(wgpu::IndexFormat::Uint16),
            Some(wgpu::IndexFormat::Uint32),
        ],
        false => &[None],
    };
    for &strip_index in strips {
        let key = PipelineKey { strip_index, ..key };
        if gpu.caches.pipelines.contains_key(&key) {
            continue;
        }
        match render_pipeline(gpu, &key, desc) {
            Ok(p) => {
                #[cfg(test)]
                made(&key);
                gpu.caches.pipelines.insert(key, p);
            }
            Err(why) => {
                gpu.fail(why);
                return;
            }
        }
    }
}

pub(crate) fn draw_impl(gpu: &mut WebGpu, call: &DrawCall<'_, WebGpu>) {
    if gpu.pass.is_none() {
        gpu.fail("draw outside a pass");
        return;
    }
    match draws_anything(gpu, call) {
        Err(why) => return gpu.fail(why),
        Ok(false) => return,
        Ok(true) => {}
    }
    let half_read = gpu.pass.as_ref().and_then(|p| p.half_read.clone());
    if let Some(t) = half_read
        && call
            .bindings
            .iter()
            .flatten()
            .any(|s| set_reads(gpu, s, &t))
    {
        crate::memory::copy_for_reading(gpu, &t.0);
    }
    let Some(shadows) = vertex_shadows(gpu, call) else {
        return;
    };
    let Some(blend) = held(&gpu.objects.blends, call.blend.0) else {
        return gpu.fail(GpuError::GONE);
    };
    let reads = gpu
        .pass
        .as_ref()
        .is_some_and(|p| reads_target(&blend.0.desc, p.packed_slots));
    if !reads {
        draw_piece(gpu, call, &shadows, None);
        return;
    }
    // A blend reads the target as its format holds it, so what earlier draws and primitives left in
    // a packed target is rounded to its bits first: each primitive is drawn alone, however many the
    // draw has. They are drawn a part at a time, so that the commands of no more than a part wait
    // for the GPU.
    let Some(Primitives {
        topology,
        runs,
        instances,
        base_vertex,
    }) = primitives(gpu, call)
    else {
        return;
    };
    for (drawn, piece) in crate::packed::pieces(topology, &runs, instances).enumerate() {
        let part_ends = drawn > 0 && drawn.is_multiple_of(PART);
        if gpu.pass.as_ref().is_some_and(|p| p.packed_unrounded) {
            split_pass(gpu, SlowPath::PackedTargetReadByBlend, |gpu| {
                if part_ends {
                    let fence = gpu.submit();
                    gpu.wait_fence(&fence);
                }
            });
        }
        // The rest of the primitives of a lost device are not counted through.
        if part_ends && gpu.status() != DeviceStatus::Ok {
            return;
        }
        if !draw_piece(gpu, call, &shadows, Some((&piece, base_vertex))) {
            return;
        }
    }
}

/// How many primitives drawn alone make a part, which is submitted and waited for before the next is recorded.
pub(crate) const PART: usize = 1 << 12;

/// Draws one primitive of a draw, or the whole draw. False where it was refused, which has lost the device.
fn draw_piece(
    gpu: &mut WebGpu,
    call: &DrawCall<'_, WebGpu>,
    shadows: &[crate::vertex::Bound],
    piece: Option<(&crate::packed::Piece, Option<i32>)>,
) -> bool {
    let Some(mut pass) = gpu.pass.take() else {
        return false;
    };
    let drawn = draw_in(gpu, &mut pass, call, shadows, piece);
    match drawn {
        Ok(()) => pass.packed_unrounded |= pass.packed_slots != 0,
        Err(why) => gpu.fail(why),
    }
    gpu.pass = Some(pass);
    drawn.is_ok()
}

/// Whether a view of `set` is of `t`.
fn set_reads(gpu: &WebGpu, set: &crate::BindingSet, t: &crate::HeldTexture) -> bool {
    let of = |r: &SetRes| matches!(r, SetRes::View(v) if v.0.texture.as_ref().is_some_and(|of| Rc::ptr_eq(&of.0, &t.0)));
    set_of(gpu, set).is_some_and(|s| s.entries.iter().any(|(_, r)| of(r)))
}

/// Whether a draw has anything to draw. Refuses one whose vertex or index buffer is bound past its end, before anything reads
/// from there, and one that reads an element of a stream, or an index, bound at its buffer's end, where there is none.
fn draws_anything(gpu: &WebGpu, call: &DrawCall<'_, WebGpu>) -> Result<bool, &'static str> {
    let layout = held(&gpu.objects.vertex_layouts, call.vertex_layout.0).ok_or(GpuError::GONE)?;
    let empty = call.range.is_empty();
    if call.range.overflows() {
        return Err(GpuError::RANGE_OVERFLOWS);
    }
    for (slot, vb) in call.vertex_buffers.iter().enumerate() {
        let Some(vb) = vb else { continue };
        let b = buffer_of(gpu, vb.buffer).ok_or(GpuError::GONE)?;
        if !inside(vb.offset, 0, b.desc.size) {
            return Err("a vertex buffer bound past its end");
        }
        let stream = layout.0.desc.streams.get(slot).copied().flatten();
        let reads = !empty && stream.is_some_and(|s| reads_elements(&call.range, s.step));
        if vb.offset == b.desc.size && reads {
            return Err(NO_ELEMENT);
        }
    }
    if let Some(i) = call.indices() {
        let b = buffer_of(gpu, i.buffer).ok_or(GpuError::GONE)?;
        if !inside(i.offset, 0, b.desc.size) {
            return Err("an index buffer bound past its end");
        }
        if i.offset == b.desc.size && !empty {
            // Of no index a draw reading its arguments from a buffer draws nothing.
            return match call.range {
                DrawRange::Indexed { .. } => Err("an index past its buffer's end"),
                _ => Ok(false),
            };
        }
    }
    Ok(!empty)
}

/// What a stream bound at its buffer's end reads, as wgpu binds no empty range: zero, which a fetch past a stream may give.
fn no_elements(device: &wgpu::Device) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: wgpu::VERTEX_ALIGNMENT,
        usage: wgpu::BufferUsages::VERTEX,
        mapped_at_creation: false,
    })
}

/// Why a draw reading an element of a stream that holds none is refused.
pub(crate) const NO_ELEMENT: &str = "a draw reading an element past its stream's end";

/// Whether a draw of something is sure to read elements of a stream stepped so: its instances, and the vertices of a draw
/// without indices. What an indexed draw's vertices and an indirect draw fetch may lie past the stream's end.
pub(crate) fn reads_elements(range: &DrawRange<'_, WebGpu>, step: StepMode) -> bool {
    matches!(
        (range, step),
        (DrawRange::Vertices { .. }, _) | (DrawRange::Indexed { .. }, StepMode::Instance(_))
    )
}

/// The primitives of a draw whose blend reads a target of a packed format, each drawn alone ([`crate::packed::pieces`]).
struct Primitives {
    topology: wgpu::PrimitiveTopology,
    /// The vertices, or the indices, that make them ([`crate::packed::runs_of`]).
    runs: Vec<std::ops::Range<u32>>,
    instances: std::ops::Range<u32>,
    /// The base vertex of an indexed draw.
    base_vertex: Option<i32>,
}

/// Whether a draw of `count` vertices or indices from `first` and `instances` instances from `first_instance` reads its
/// indices, its instances and, without indices, its vertices where its buffers hold them.
fn within_its_buffers(
    gpu: &WebGpu,
    layout: &VertexLayoutDesc,
    call: &DrawCall<'_, WebGpu>,
    (first, count): (u32, u32),
    (first_instance, instances): (u32, u32),
) -> bool {
    let end = u64::from(first) + u64::from(count);
    let last = u64::from(first_instance) + u64::from(instances);
    // Vertices, indices and instances are numbered in 32 bits.
    let numbered = [end, last].iter().all(|end| *end <= u64::from(u32::MAX));
    // A binding lies inside its buffer (`draws_anything`).
    let left = |buffer, offset| buffer_of(gpu, buffer).map_or(0, |b| b.desc.size - offset);
    let indices = call.indices().map(|i| {
        let size = INDEX_FORMATS[i.format as usize].size as u64;
        left(i.buffer, i.offset) / size
    });
    let bound = call.vertex_buffers.iter().zip(&layout.streams).enumerate();
    let mut streams =
        bound.filter_map(|(slot, (vb, stream))| Some((slot, vb.as_ref()?, stream.as_ref()?)));
    numbered
        && indices.is_none_or(|held| end <= held)
        && streams.all(|(slot, vb, stream)| {
            let held = crate::vertex::elements(layout, slot, left(vb.buffer, vb.offset));
            match stream.step {
                StepMode::Vertex => indices.is_some() || end <= held,
                StepMode::Instance(_) => last <= held,
            }
        })
}

/// The primitives of a draw. Indirect arguments, and a strip's indices where it restarts, are read
/// back first, which ends the pass part and waits. None where nothing is drawn: the arguments reach past the draw's buffers,
/// or, the device lost, the read failed.
fn primitives(gpu: &mut WebGpu, call: &DrawCall<'_, WebGpu>) -> Option<Primitives> {
    let topology = convert::topology(call.topology)?;
    let read = |w: &mut WebGpu, buffer: &crate::Buffer, offset: u64, size: u64| {
        let mut bytes = vec![0; size as usize];
        let mut read = Ok(());
        split_pass(w, SlowPath::PackedTargetReadByBlend, |w| {
            read = wcontainers_gpu::Gpu::read_back_now(
                w,
                &wcontainers_gpu::resource::ReadSource::Buffer {
                    buffer,
                    offset,
                    size,
                },
                &mut bytes,
            );
        });
        read.ok().map(|()| bytes)
    };
    let words = |bytes: Vec<u8>| -> Vec<u32> {
        bytes
            .as_chunks::<{ size_of::<u32>() }>()
            .0
            .iter()
            .map(|c| u32::from_le_bytes(*c))
            .collect()
    };
    let (vertices, base_vertex, (first_instance, instances)) = match &call.range {
        DrawRange::Vertices {
            first,
            count,
            first_instance,
            instances,
        } => ((*first, *count), None, (*first_instance, *instances)),
        DrawRange::Indexed {
            first,
            count,
            base_vertex,
            first_instance,
            instances,
        } => (
            (*first, *count),
            Some(*base_vertex),
            (*first_instance, *instances),
        ),
        // Arguments in WebGPU's order.
        DrawRange::Indirect { args, offset } => {
            let &[count, instances, first, first_instance] =
                &words(read(gpu, args, *offset, ARGS_BYTES)?)[..]
            else {
                return None;
            };
            ((first, count), None, (first_instance, instances))
        }
        DrawRange::IndexedIndirect { args, offset } => {
            let &[count, instances, first, base_vertex, first_instance] =
                &words(read(gpu, args, *offset, INDEXED_ARGS_BYTES)?)[..]
            else {
                return None;
            };
            let base = Some(base_vertex as i32);
            ((first, count), base, (first_instance, instances))
        }
    };
    let (first, count) = vertices;
    let indirect = matches!(
        call.range,
        DrawRange::Indirect { .. } | DrawRange::IndexedIndirect { .. }
    );
    let layout = held(&gpu.objects.vertex_layouts, call.vertex_layout.0)?;
    let layout = &layout.0.desc;
    if !within_its_buffers(gpu, layout, call, vertices, (first_instance, instances)) {
        // WebGPU drops an indirect draw there and refuses a direct one.
        if !indirect {
            gpu.fail("a draw past the end of its buffers");
        }
        return None;
    }
    let strip = matches!(
        topology,
        wgpu::PrimitiveTopology::LineStrip | wgpu::PrimitiveTopology::TriangleStrip
    );
    let mut cuts = Vec::new();
    if let (true, true, Some(index)) = (strip, call.restart, call.indices()) {
        let size = INDEX_FORMATS[index.format as usize].size as u64;
        let start = index.offset + u64::from(first) * size;
        let bytes = read(gpu, index.buffer, start, u64::from(count) * size)?;
        cuts = match index.format {
            wcontainers_gpu::state::IndexFormat::U16 => bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_le_bytes(*c) == u16::MAX)
                .collect(),
            _ => words(bytes).into_iter().map(|i| i == u32::MAX).collect(),
        };
    }
    Some(Primitives {
        topology,
        runs: crate::packed::runs_of(topology, first..first + count, &cuts),
        instances: first_instance..first_instance + instances,
        base_vertex,
    })
}

fn draw_in(
    gpu: &mut WebGpu,
    pass: &mut Pass,
    call: &DrawCall<'_, WebGpu>,
    shadows: &[crate::vertex::Bound],
    piece: Option<(&crate::packed::Piece, Option<i32>)>,
) -> Result<(), &'static str> {
    let topology =
        convert::topology(call.topology).ok_or("fans and loops go through draw_fan_or_loop")?;
    if call.immediates.len() > gpu.caps.limits.immediate_bytes as usize {
        return Err("immediates past immediate_bytes");
    }
    if call.viewports.len() > 1 || call.scissors.len() > 1 {
        return Err(
            "one viewport and scissor per draw; fronts split the others (MultiViewportSplit)",
        );
    }
    if call.stencil_reference[0] != call.stencil_reference[1] {
        return Err("one stencil reference per draw without STENCIL_PER_FACE (StencilFacesSplit)");
    }
    let strip = matches!(
        topology,
        wgpu::PrimitiveTopology::LineStrip | wgpu::PrimitiveTopology::TriangleStrip
    );
    let index_format = match call.indices() {
        Some(i) => {
            Some(convert::index_format(i.format).ok_or("8-bit indices are widened by the front")?)
        }
        None => None,
    };
    let Some(program) = program_of(gpu, call.program) else {
        return Err(GpuError::GONE);
    };
    let mut sets: [Option<Rc<SetObj>>; MAX_BINDING_SETS] = Default::default();
    for (held, set) in sets.iter_mut().zip(call.bindings) {
        if let Some(set) = set {
            *held = Some(set_of(gpu, set).ok_or(GpuError::GONE)?);
        }
    }
    let layouts = program.layout_keys(&sets);
    let key = PipelineKey {
        program: program.id(),
        blend: call.blend.0,
        depth_stencil: call.depth_stencil.0,
        raster: call.raster.0,
        vertex_layout: call.vertex_layout.0,
        targets: pass.targets,
        own_target: pass.own_target,
        topology,
        strip_index: strip.then(|| index_format.unwrap_or(wgpu::IndexFormat::Uint32)),
        layouts,
        flipped: piece.is_some_and(|(p, _)| p.odd),
    };
    let rp = &mut pass.rp;
    let last = &mut pass.last;
    if last.key != Some(key) {
        let (id, pipeline, layout) = match gpu.caches.pipelines.get(&key) {
            Some(p) => p.clone(),
            None => {
                gpu.record_slow_path(SlowPath::PipelineMiss);
                let p = render_pipeline(
                    gpu,
                    &key,
                    &PrepareDesc {
                        program: call.program,
                        blend: call.blend,
                        depth_stencil: call.depth_stencil,
                        raster: call.raster,
                        vertex_layout: call.vertex_layout,
                        targets: key.targets,
                        topology: call.topology,
                        layouts,
                    },
                )?;
                #[cfg(test)]
                made(&key);
                gpu.caches.pipelines.insert(key, p.clone());
                p
            }
        };
        if last.pipeline != id {
            rp.set_pipeline(&pipeline);
            gpu.counters.pipeline_binds += 1;
            last.pipeline = id;
        }
        last.key = Some(key);
        last.layout = Some(layout);
    }
    let layout = last.layout.as_ref().expect("set with the pipeline");
    for (i, gl) in layout.groups.iter().enumerate() {
        let Some(gl) = gl else { continue };
        let set = sets[i]
            .as_ref()
            .ok_or("a draw lacks a binding set its program reads")?;
        let held = last.groups[i].as_ref();
        let same_set = held.is_some_and(|l| Rc::ptr_eq(&l.set, set));
        // The set's group for this layout, made again only where the set changed since.
        let group = set_group(gpu, set, gl)?;
        let mut offsets = [0; MAX_GROUP_DYNAMIC];
        let count = set.offsets(&group, &mut offsets);
        let bound = held.is_some_and(|l| {
            l.group.group.id == group.group.id && l.offsets[..l.count] == offsets[..count]
        });
        if !bound {
            rp.set_bind_group(i as u32, &group.group.raw, &offsets[..count]);
        }
        if !same_set {
            set.mark_used(gpu.serial);
        }
        last.groups[i] = Some(LastGroup {
            set: set.clone(),
            group,
            offsets,
            count,
        });
    }
    last.vertex
        .resize(last.vertex.len().max(call.vertex_buffers.len()), None);
    for (slot, vb) in call.vertex_buffers.iter().enumerate() {
        let Some(vb) = vb else { continue };
        let shadow = shadows.iter().find(|s| s.0 == slot);
        let b = buffer_of(gpu, vb.buffer).ok_or(GpuError::GONE)?;
        // Shadow numbers are object ids, which no buffer shares.
        let now = Some(match shadow {
            Some((_, id, _)) => (*id, 0, 0),
            None => (b.id, b.generation.get(), vb.offset),
        });
        if last.vertex[slot] == now {
            continue;
        }
        // The arena holds uniform-only buffers alone (its usage has no VERTEX, INDEX or
        // INDIRECT), so vertex, index and indirect buffers start at byte 0 of their storage.
        let raw = b.raw.borrow();
        if let Some((_, _, shadow)) = shadow {
            rp.set_vertex_buffer(slot as u32, shadow.slice(..));
        } else {
            if vb.offset == raw.size() {
                rp.set_vertex_buffer(slot as u32, no_elements(&gpu.device).slice(..));
            } else {
                rp.set_vertex_buffer(slot as u32, raw.slice(vb.offset..));
            }
            b.used_in.set(gpu.serial);
        }
        last.vertex[slot] = now;
    }
    if let (Some(i), Some(format)) = (call.indices(), index_format) {
        let b = buffer_of(gpu, i.buffer).ok_or(GpuError::GONE)?;
        let now = Some((b.id, b.generation.get(), i.offset, format));
        if last.index != now {
            rp.set_index_buffer(b.raw.borrow().slice(i.offset..), format);
            b.used_in.set(gpu.serial);
            last.index = now;
        }
    }
    let viewport = call.viewports.first().copied().unwrap_or(Viewport {
        x: 0,
        y: 0,
        width: (pass.width as f32).to_bits(),
        height: (pass.height as f32).to_bits(),
        min_depth: 0,
        max_depth: 1.0f32.to_bits(),
    });
    if last.viewport != Some(viewport) {
        let v = viewport;
        rp.set_viewport(
            f32::from_bits(v.x),
            f32::from_bits(v.y),
            f32::from_bits(v.width),
            f32::from_bits(v.height),
            f32::from_bits(v.min_depth),
            f32::from_bits(v.max_depth),
        );
        last.viewport = Some(viewport);
    }
    let (pw, ph) = (pass.width, pass.height);
    let scissor = match call.scissors.first() {
        Some(s) if held(&gpu.objects.rasters, call.raster.0).is_some_and(|r| r.0.desc.scissor) => {
            let x = s.x.min(pw);
            let y = s.y.min(ph);
            ScissorRect {
                x,
                y,
                width: s.width.min(pw - x),
                height: s.height.min(ph - y),
            }
        }
        _ => ScissorRect {
            x: 0,
            y: 0,
            width: pw,
            height: ph,
        },
    };
    if last.scissor != Some(scissor) {
        let s = scissor;
        rp.set_scissor_rect(s.x, s.y, s.width, s.height);
        last.scissor = Some(scissor);
    }
    if last.blend_constant != Some(call.blend_constant) {
        let [r, g, b, a] = call.blend_constant.map(|c| f64::from(f32::from_bits(c)));
        rp.set_blend_constant(wgpu::Color { r, g, b, a });
        last.blend_constant = Some(call.blend_constant);
    }
    if last.stencil_reference != Some(call.stencil_reference[0]) {
        rp.set_stencil_reference(u32::from(call.stencil_reference[0]));
        last.stencil_reference = Some(call.stencil_reference[0]);
    }
    if let Some(given) = immediates(layout, call.immediates) {
        rp.set_immediates(0, &given);
    }
    if let Some((p, base)) = piece {
        let instance = p.instance..p.instance + 1;
        match base {
            Some(base) => rp.draw_indexed(p.range.clone(), base, instance),
            None => rp.draw(p.range.clone(), instance),
        }
        return Ok(());
    }
    match &call.range {
        DrawRange::Vertices {
            first,
            count,
            first_instance,
            instances,
        } => rp.draw(
            *first..first + count,
            *first_instance..first_instance + instances,
        ),
        DrawRange::Indexed {
            first,
            count,
            base_vertex,
            first_instance,
            instances,
        } => rp.draw_indexed(
            *first..first + count,
            *base_vertex,
            *first_instance..first_instance + instances,
        ),
        DrawRange::Indirect { args, offset } => {
            let args = buffer_of(gpu, args).ok_or(GpuError::GONE)?;
            args.used_in.set(gpu.serial);
            rp.draw_indirect(&args.raw.borrow(), *offset);
        }
        DrawRange::IndexedIndirect { args, offset } => {
            let args = buffer_of(gpu, args).ok_or(GpuError::GONE)?;
            args.used_in.set(gpu.serial);
            rp.draw_indexed_indirect(&args.raw.borrow(), *offset);
        }
    }
    Ok(())
}

pub(crate) fn dispatch_impl(
    gpu: &mut WebGpu,
    call: &DispatchCall<'_, WebGpu>,
) -> Result<(), GpuError> {
    if gpu.pass.is_some() {
        return Err(GpuError::Invalid("dispatch inside a pass"));
    }
    if call.immediates.len() > gpu.caps.limits.immediate_bytes as usize {
        return Err(GpuError::Invalid("immediates past immediate_bytes"));
    }
    let program = program_of(gpu, call.program).ok_or(GpuError::Invalid(GpuError::GONE))?;
    let crate::ProgramObj::Compute { id, shader } = &*program else {
        return Err(GpuError::Invalid("dispatch with a render program"));
    };
    let mut sets: [Option<Rc<SetObj>>; MAX_BINDING_SETS] = Default::default();
    for (held, set) in sets.iter_mut().zip(call.bindings) {
        if let Some(set) = set {
            *held = Some(set_of(gpu, set).ok_or(GpuError::Invalid(GpuError::GONE))?);
        }
    }
    let key = ComputeKey {
        program: *id,
        sets: program.layout_keys(&sets),
    };
    let (pipeline, layout) = match gpu.caches.computes.get(&key) {
        Some(p) => p.clone(),
        None => {
            gpu.record_slow_path(SlowPath::PipelineMiss);
            let layout = program_layout(gpu, &program, key.sets).map_err(GpuError::Invalid)?;
            let raw = gpu
                .device
                .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                    label: None,
                    layout: Some(&layout.raw),
                    module: &shader.0.raw,
                    entry_point: Some(crate::ENTRY_POINT),
                    compilation_options: Default::default(),
                    cache: None,
                });
            gpu.counters.pipelines += 1;
            #[cfg(test)]
            made(&key);
            gpu.caches
                .computes
                .insert(key, (raw.clone(), layout.clone()));
            (raw, layout)
        }
    };
    let mut groups = Vec::new();
    for (i, gl) in layout.groups.iter().enumerate() {
        let Some(gl) = gl else { continue };
        let set = sets[i].clone().ok_or(GpuError::Invalid(
            "a dispatch lacks a binding set its program reads",
        ))?;
        let group = set_group(gpu, &set, gl).map_err(GpuError::Invalid)?;
        set.mark_used(gpu.serial);
        let mut offsets = [0; MAX_GROUP_DYNAMIC];
        let count = set.offsets(&group, &mut offsets);
        groups.push((i as u32, group, offsets, count));
    }
    let indirect = match &call.groups {
        DispatchGroups::Indirect { args, offset } => {
            let args = buffer_of(gpu, args).ok_or(GpuError::Invalid(GpuError::GONE))?;
            args.used_in.set(gpu.serial);
            // Never in the arena, so at byte 0 of its storage (draw_in).
            Some((args.raw.borrow().clone(), *offset))
        }
        DispatchGroups::Direct(_) => None,
    };
    let mut cp = gpu
        .encoder()
        .begin_compute_pass(&wgpu::ComputePassDescriptor::default());
    cp.set_pipeline(&pipeline);
    for (i, g, offsets, count) in &groups {
        cp.set_bind_group(*i, &g.group.raw, &offsets[..*count]);
    }
    if let Some(given) = immediates(&layout, call.immediates) {
        cp.set_immediates(0, &given);
    }
    match (&call.groups, indirect) {
        (_, Some((args, offset))) => cp.dispatch_workgroups_indirect(&args, offset),
        (DispatchGroups::Direct([x, y, z]), None) => cp.dispatch_workgroups(*x, *y, *z),
        (DispatchGroups::Indirect { .. }, None) => {
            unreachable!("indirect arguments taken above")
        }
    }
    Ok(())
}

pub(crate) fn resolve_impl(
    gpu: &mut WebGpu,
    src: &wcontainers_gpu::resource::TextureRegion<'_, WebGpu>,
    dst: &wcontainers_gpu::resource::TextureRegion<'_, WebGpu>,
    format: wcontainers_gpu::format::Format,
) {
    if gpu.pass.is_some() {
        gpu.fail("resolve inside a pass");
        return;
    }
    // Both views in the resolve format, so an sRGB twin averages in linear light. Chrome
    // (Dawn on Direct3D 12) averages the stored values whatever the views' format, so in the
    // browser a resolve in the other twin is a draw averaging the samples read through it. So
    // is a resolve of a format WebGPU does not resolve.
    let (Some(src_texture), Some(dst_texture)) =
        (texture_of(gpu, src.texture), texture_of(gpu, dst.texture))
    else {
        return gpu.fail(GpuError::GONE);
    };
    let stored = src_texture.held;
    let format = crate::packed::held(format).unwrap_or(format);
    let by_draw = crate::resolve_draws_from_samples(
        cfg!(target_arch = "wasm32"),
        format != stored,
        gpu.resolved_by_draw[format as usize],
    );
    let format = convert::texture_format(format);
    let view = |t: &crate::TextureObj, r: &wcontainers_gpu::resource::TextureRegion<'_, WebGpu>| {
        t.used_in.set(gpu.serial);
        t.raw().create_view(&wgpu::TextureViewDescriptor {
            format: Some(format),
            // One level and one layer, of WebGPU's default dimension: `2d` for a texture of one
            // layer, `2d-array` for an array, either taken by a pass with one layer.
            base_mip_level: r.mip,
            mip_level_count: Some(1),
            base_array_layer: r.layer,
            array_layer_count: Some(1),
            ..Default::default()
        })
    };
    if by_draw {
        let (s, d) = (view(&src_texture, src), view(&dst_texture, dst));
        return resolve_by_draw(gpu, &s, &d, format);
    }
    let colors = [Some(ColorRaw {
        view: view(&src_texture, src),
        resolve: Some(view(&dst_texture, dst)),
        slice: None,
        clear: None,
    })];
    drop(open(gpu.encoder(), &colors, &None, None, false));
    if crate::packed::quantised(dst_texture.desc.format) {
        quantise(
            gpu,
            &crate::fill::PackedTarget {
                format: dst_texture.desc.format,
                texture: dst_texture.raw(),
                mip: dst.mip,
                z: dst.layer,
            },
        );
    }
}

/// The bytes of an indirect draw's arguments, and of an indexed one's.
const ARGS_BYTES: u64 = size_of::<wgpu::util::DrawIndirectArgs>() as u64;
const INDEXED_ARGS_BYTES: u64 = size_of::<wgpu::util::DrawIndexedIndirectArgs>() as u64;

/// Whether `blend` reads what a target holds in any of the colour slots of `slots`.
pub(crate) fn reads_target(blend: &wcontainers_gpu::state::BlendDesc, slots: u32) -> bool {
    use wcontainers_gpu::{state::BlendComponent, state::BlendFactor as F, state::BlendOp};
    let reads = |c: BlendComponent| {
        c.dst != F::Zero
            || matches!(c.op, BlendOp::Min | BlendOp::Max)
            || matches!(
                c.src,
                F::Dst | F::OneMinusDst | F::DstAlpha | F::OneMinusDstAlpha | F::SrcAlphaSaturated
            )
    };
    (0..blend.targets.len())
        .filter(|i| slots & 1 << i != 0)
        .map(|i| blend.target(i))
        .any(|t| t.blend.is_some_and(|(c, a)| reads(c) || reads(a)))
}

fn blend_component(c: wcontainers_gpu::state::BlendComponent) -> wgpu::BlendComponent {
    // WebGPU requires factors of one with min and max, which ignore them in every API.
    let minmax = matches!(
        c.op,
        wcontainers_gpu::state::BlendOp::Min | wcontainers_gpu::state::BlendOp::Max
    );
    let factor = |f| {
        if minmax {
            wgpu::BlendFactor::One
        } else {
            convert::blend_factor(f).unwrap_or(wgpu::BlendFactor::One)
        }
    };
    wgpu::BlendComponent {
        src_factor: factor(c.src),
        dst_factor: factor(c.dst),
        operation: convert::blend_op(c.op),
    }
}

/// The parts of the keys of the tables here, which unit_tests/keys.rs holds each to a test.
#[cfg(test)]
pub(crate) mod key_parts {
    use super::*;
    use wcontainers_gpu_conformance::apart_by_field;

    /// The back end, which names the parts of `wgpu`'s own key.
    pub(crate) struct Own;

    apart_by_field! {
        PipelineKey: program blend depth_stencil raster vertex_layout own_target topology strip_index flipped; targets layouts
    }
    apart_by_field! { SetEntry: binding written object offset size; }
    apart_by_field! { SetGroupKey: layout; }
    apart_by_field! { GroupEntry: resource offset size; }
    apart_by_field! { GroupKey: layout; entries }
    apart_by_field! { ProgramLayoutKey: program; sets }
    apart_by_field! { ComputeKey: program; sets }
    apart_by_field! { OwnTargetKey: width height samples; }
    apart_by_field! { [Own] wgpu::BindGroupLayoutEntry: binding visibility ty count; }
}
