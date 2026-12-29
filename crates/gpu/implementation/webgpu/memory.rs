//! Bytes in and out: writes in their three modes, renaming, copies, clears and read backs.

use crate::blocks::{copy_blocks, copy_buffer_blocks, read_blocks, write_blocks};
use crate::draw::split_pass;
use crate::edge::copy_bytes;
use crate::fill::{aspect_by_draw, depth_by_draw, stencil_by_draw};
use crate::packed::{copy_buffer_packed, copy_packed, write_packed};
use crate::{HeldReadback, buffer_of, forget_texture, query_set_of, texture_of};
use std::collections::HashMap;
use std::num::NonZeroU64;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

use wcontainers_gpu::{
    Gpu, HeldBytes, HeldBytesMut, error::GpuError, format::FORMAT_FACTS, format::Format,
    format::FormatKind, resource::CopyBufferTexture, resource::Extent, resource::Origin,
    resource::ReadSource, resource::TextureDesc, resource::TextureDimension,
    resource::TextureRegion, resource::TextureUsage, resource::WriteMode, slow::SlowPath,
};

use crate::fill::{AspectRead, DepthSource};
use crate::{
    Buffer, BufferObj, QuerySet, Readback, ReadbackObj, Stream, Texture, TextureObj, WebGpu,
    convert, packed, row_bytes,
};

/// Where and how much buffer copies, queue writes and clears may move.
const ALIGN: u64 = wgpu::COPY_BUFFER_ALIGNMENT;

/// The place of byte `at` in its word of `ALIGN` bytes, which copies and queue writes keep.
pub(crate) fn word_place(at: u64) -> u64 {
    at % ALIGN
}

/// The bytes of one query result.
const QUERY_BYTES: u64 = wgpu::QUERY_SIZE as u64;

/// Direct3D 12's alignment of a texture's rows placed in a buffer
/// (`D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT`).
pub(crate) const DX12_PLACEMENT_ALIGNMENT: u64 = 512;

/// The most bytes of pattern a non-zero clear uploads.
pub(crate) const PATTERN_BLOCK: u64 = 64 * 1024;

/// GPU storage a renamed buffer or texture gives up.
#[derive(Clone)]
pub(crate) enum Spare {
    Buffer(wgpu::Buffer),
    Texture(wgpu::Texture),
}

/// What storage must share to stand in for another.
///
/// A buffer's key finds only buffers, and a texture's only textures.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum SpareKey {
    Buffer(SpareBufferKey),
    Texture(SpareTextureKey),
}

/// What a buffer's storage must share with another's to stand in for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct SpareBufferKey {
    pub(crate) size: u64,
    pub(crate) usage: u32,
}

/// What a texture's storage must share with another's to stand in for it; the view formats follow the format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct SpareTextureKey {
    pub(crate) size: wgpu::Extent3d,
    pub(crate) levels: u32,
    pub(crate) samples: u32,
    pub(crate) dimension: wgpu::TextureDimension,
    pub(crate) format: wgpu::TextureFormat,
    pub(crate) usage: u32,
}

/// Returns what storage must share to stand in for this buffer.
fn buffer_key(b: &wgpu::Buffer) -> SpareKey {
    SpareKey::Buffer(SpareBufferKey {
        size: b.size(),
        usage: b.usage().bits(),
    })
}

/// Returns what storage must share to stand in for this texture.
fn texture_key(t: &wgpu::Texture) -> SpareKey {
    SpareKey::Texture(SpareTextureKey {
        size: t.size(),
        levels: t.mip_level_count(),
        samples: t.sample_count(),
        dimension: t.dimension(),
        format: t.format(),
        usage: t.usage().bits(),
    })
}

impl Spare {
    pub(crate) fn key(&self) -> SpareKey {
        match self {
            Spare::Buffer(b) => buffer_key(b),
            Spare::Texture(t) => texture_key(t),
        }
    }

    fn destroy(&self) {
        match self {
            Spare::Buffer(b) => b.destroy(),
            Spare::Texture(t) => t.destroy(),
        }
    }
}

/// Starts `table` afresh where it holds `most` entries and none at `key`, before one is made there. What work already
/// recorded uses of the old ones it holds itself.
pub(crate) fn room<K: Eq + std::hash::Hash, V>(table: &mut HashMap<K, V>, key: &K, most: usize) {
    if table.len() >= most && !table.contains_key(key) {
        table.clear();
    }
}

/// Storage that renamed buffers or textures gave up, reused once the GPU has finished with it.
/// Each buffer or texture counts the storage its renames made; destroying it destroys as much of
/// the pool's storage of its key, so the pool holds no more than its live objects made.
#[derive(Default)]
pub(crate) struct Pool {
    /// Storage still used by the work of the serial it was retired in.
    retired: Vec<(u64, Spare)>,
    /// Storage free to reuse, by key.
    free: HashMap<SpareKey, Vec<Spare>>,
    /// Storage destroyed objects made and the pool still holds, by key: destroyed as it becomes
    /// free.
    owed: HashMap<SpareKey, u64>,
}

impl Pool {
    /// Frees storage whose work has completed, destroying what is owed; answers how much it
    /// destroyed.
    pub(crate) fn reclaim(&mut self, completed: u64) -> u64 {
        let (free, owed) = (&mut self.free, &mut self.owed);
        let mut dropped = 0;
        self.retired.retain(|(serial, b)| {
            if *serial > completed {
                return true;
            }
            match owed.get_mut(&b.key()) {
                Some(n) if *n > 0 => {
                    *n -= 1;
                    b.destroy();
                    dropped += 1;
                }
                _ => free.entry(b.key()).or_default().push(b.clone()),
            }
            false
        });
        dropped
    }

    pub(crate) fn take(&mut self, key: SpareKey) -> Option<Spare> {
        let found = self.free.get_mut(&key).and_then(Vec::pop);
        #[cfg(test)]
        if found.is_none() {
            // The caller makes one.
            match key {
                SpareKey::Buffer(key) => wcontainers_gpu_conformance::keys::made(&key),
                SpareKey::Texture(key) => wcontainers_gpu_conformance::keys::made(&key),
            }
        }
        found
    }

    pub(crate) fn retire(&mut self, serial: u64, old: Spare) {
        self.retired.push((serial, old));
    }

    /// Owes back `spares` of this key, destroying free ones at once; answers how many it
    /// destroyed.
    pub(crate) fn give_back(&mut self, key: SpareKey, spares: u64) -> u64 {
        if spares == 0 {
            return 0;
        }
        let free = self.free.entry(key).or_default();
        let now = (spares as usize).min(free.len());
        for b in free.drain(free.len() - now..) {
            b.destroy();
        }
        *self.owed.entry(key).or_default() += spares - now as u64;
        now as u64
    }
}

/// Bytes of the first uniform arena; each one that fills is replaced by one twice as large.
const FIRST_ARENA: u64 = 1 << 20;

/// Slices of the size asked that an arena made for it holds at least.
const ARENA_SLICES_AT_LEAST: u64 = 4;

/// The uniform arena: one large GPU buffer holding every uniform-only
/// buffer written often, each in a slice of its own. A `Discard` of such a buffer while recorded work
/// uses it moves it to a free slice, so bind groups keep naming the arena and draws give the slice's
/// offset as a dynamic offset.
pub(crate) struct Arena {
    /// The storage number buffers living in it carry.
    pub(crate) id: u64,
    pub(crate) raw: wgpu::Buffer,
    /// The end of the slices handed out so far.
    top: u64,
    /// Free slices by size.
    free: HashMap<u64, Vec<u64>>,
    /// Slices given up in the encoder being recorded (size, offset), free once it is submitted: queue
    /// writes land after work already submitted.
    retired: Vec<(u64, u64)>,
}

impl Arena {
    fn new(device: &wgpu::Device, id: u64, size: u64) -> Self {
        Arena {
            id,
            raw: device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size,
                usage: arena_usage(),
                mapped_at_creation: false,
            }),
            top: 0,
            free: HashMap::new(),
            retired: Vec::new(),
        }
    }

    fn take(&mut self, size: u64) -> Option<u64> {
        if let Some(at) = self.free.get_mut(&size).and_then(Vec::pop) {
            return Some(at);
        }
        (self.top + size <= self.raw.size()).then(|| {
            self.top += size;
            self.top - size
        })
    }

    /// Frees the slices given up before a submit.
    pub(crate) fn submitted(&mut self) {
        for (size, at) in self.retired.drain(..) {
            self.free.entry(size).or_default().push(at);
        }
    }
}

/// The usages of the arena's buffer, which are also those of every buffer placed in it.
pub(crate) fn arena_usage() -> wgpu::BufferUsages {
    wgpu::BufferUsages::UNIFORM
        .union(wgpu::BufferUsages::COPY_DST)
        .union(wgpu::BufferUsages::COPY_SRC)
        .union(wgpu::BufferUsages::STORAGE)
}

/// Whether WebGPU cannot write this format's depth from a buffer, so writes and buffer copies
/// into it are drawn (`DepthWrittenByDraw`).
fn filled_by_draw(format: Format) -> bool {
    matches!(
        format,
        Format::Depth24Plus
            | Format::Depth24PlusStencil8
            | Format::Depth32Float
            | Format::Depth32FloatStencil8
    )
}

/// Whether `len` bytes from `offset` lie inside a buffer of `size` bytes. A buffer in the uniform
/// arena shares its API buffer with others, so this check alone keeps a range from reaching them.
pub(crate) fn inside(offset: u64, len: u64, size: u64) -> bool {
    offset.checked_add(len).is_some_and(|end| end <= size)
}

/// Whether a copy between a buffer and a texture region keeps to the buffer's bytes: from its
/// offset, whole rows of blocks of the region's format as the guest holds it, `row_pitch` apart,
/// layers `rows_per_layer` rows apart.
fn copy_inside<B>(
    texture: &crate::TextureObj,
    region: &TextureRegion<'_, B>,
    buffer: &CopyBufferTexture<'_, B>,
    extent: Extent,
    size: u64,
) -> bool
where
    B: wcontainers_gpu::Gpu,
{
    let format = match (region.stencil, texture.desc.format) {
        (true, _) => Format::Stencil8,
        (false, Format::Depth24PlusStencil8) => Format::Depth24Plus,
        (false, Format::Depth32FloatStencil8) => Format::Depth32Float,
        (false, format) => format,
    };
    let (row, rows) = row_bytes(format, extent.width, extent.height);
    let len = rows_span(
        row,
        rows,
        extent.depth_or_layers,
        buffer.row_pitch,
        buffer.rows_per_layer,
    );
    u128::from(buffer.offset) + len <= u128::from(size)
}

/// The format a region's texels are in when copied to or from a buffer: the stencil aspect is
/// 8-bit, a combined format's depth aspect that depth format.
fn region_format<B>(texture: &crate::TextureObj, region: &TextureRegion<'_, B>) -> Format
where
    B: wcontainers_gpu::Gpu,
{
    match (region.stencil, texture.held) {
        (true, _) => Format::Stencil8,
        (false, Format::Depth24PlusStencil8) => Format::Depth24Plus,
        (false, Format::Depth32FloatStencil8) => Format::Depth32Float,
        (false, held) => held,
    }
}

fn texel_copy<'a>(
    raw: &'a wgpu::Texture,
    texture: &crate::TextureObj,
    mip: u32,
    layer: u32,
    origin: wcontainers_gpu::resource::Origin,
    stencil: bool,
) -> wgpu::TexelCopyTextureInfo<'a> {
    wgpu::TexelCopyTextureInfo {
        texture: raw,
        mip_level: mip,
        origin: wgpu::Origin3d {
            x: origin.x,
            y: origin.y,
            z: if texture.desc.dimension == TextureDimension::D3 {
                origin.z
            } else {
                layer
            },
        },
        aspect: convert::aspect(stencil, texture.desc.format),
    }
}

/// The top bit of a pair's spare slot: the pair replaces the result instead of adding to it (a
/// query not begun in its own slot).
pub(crate) const REPLACE: u32 = 1 << (u32::BITS - 1);

/// Adds 64-bit counts of spare query slots into resolved results, pair by pair, or replaces a
/// result where the slot has `REPLACE`.
pub(crate) fn query_sum_wgsl() -> String {
    format!(
        "
@group(0) @binding(0) var<storage, read_write> sums: array<vec2<u32>>;
@group(0) @binding(1) var<storage, read> spare: array<vec2<u32>>;
@group(0) @binding(2) var<storage, read> pairs: array<vec2<u32>>;
@compute @workgroup_size(1) fn add() {{
    for (var k = 0u; k < arrayLength(&pairs); k++) {{
        let p = pairs[k];
        let a = select(sums[p.x], vec2(0u), p.y >= {REPLACE}u);
        let b = spare[p.y & {}u];
        let low = a.x + b.x;
        sums[p.x] = vec2(low, a.y + b.y + select(0u, 1u, low < a.x));
    }}
}}
",
        !REPLACE
    )
}

/// The staging ring's first size; it is made twice as large when a submit's staged bytes do not
/// fit.
pub(crate) const RING_SIZE: u64 = 1 << 20;

/// Regions of the staging ring start at multiples of this, the largest offset alignment a copy or
/// storage binding of them needs.
pub(crate) const RING_ALIGN: u64 = 256;

/// The staging ring: one buffer staged bytes are queued into and copied from in command order,
/// taken again from its start after each submit (queued writes land after submitted work).
#[derive(Debug)]
pub(crate) struct Ring {
    buffer: wgpu::Buffer,
    used: u64,
}

impl Ring {
    /// Starts again from the beginning, the submit having taken every region.
    pub(crate) fn submitted(&mut self) {
        self.used = 0;
    }

    /// A region of `size` bytes of the ring in `slot` and where it starts, making a ring twice
    /// as large (or as large as the region) with `usage` when it has no room, counted in `made`.
    pub(crate) fn region(
        slot: &mut Option<Ring>,
        device: &wgpu::Device,
        size: u64,
        usage: wgpu::BufferUsages,
        made: &mut u64,
    ) -> (wgpu::Buffer, u64) {
        let ring = match slot.take() {
            Some(r) if r.used + size <= r.buffer.size() => r,
            old => {
                let least = old.map_or(RING_SIZE, |r| r.buffer.size() * 2);
                *made += 1;
                Ring {
                    buffer: device.create_buffer(&wgpu::BufferDescriptor {
                        label: None,
                        size: least.max(size.next_multiple_of(RING_ALIGN)),
                        usage,
                        mapped_at_creation: false,
                    }),
                    used: 0,
                }
            }
        };
        let base = ring.used;
        let buffer = ring.buffer.clone();
        *slot = Some(Ring {
            used: (base + size).next_multiple_of(RING_ALIGN),
            ..ring
        });
        (buffer, base)
    }
}

/// A page's part of resolved query results: (first result, byte offset in the query ring's
/// buffer, results).
type ResolvedPart = (u32, u64, u32);

/// The staging ring's usages: copied from, bound as read-only storage, and resolved spare query
/// slots go into it.
pub(crate) const STAGING_USAGE: wgpu::BufferUsages = wgpu::BufferUsages::COPY_SRC
    .union(wgpu::BufferUsages::COPY_DST)
    .union(wgpu::BufferUsages::STORAGE)
    .union(wgpu::BufferUsages::QUERY_RESOLVE);

/// The query ring's usages: resolved into, summed in place, copied from.
const QUERY_USAGE: wgpu::BufferUsages = wgpu::BufferUsages::QUERY_RESOLVE
    .union(wgpu::BufferUsages::COPY_SRC)
    .union(wgpu::BufferUsages::STORAGE);

/// Spare slots resolved per page start at multiples of this, as WebGPU aligns resolves to 256
/// bytes.
const PAGE_ALIGN: u32 = 32;

/// WebGPU's size of a copy of `e` texels of `format`: whole blocks, as a level smaller than a block
/// still holds one.
fn extent3d(e: Extent, format: Format) -> wgpu::Extent3d {
    let (bw, bh, _) = FORMAT_FACTS[format as usize].block;
    wgpu::Extent3d {
        width: e.width.next_multiple_of(bw),
        height: e.height.next_multiple_of(bh),
        depth_or_array_layers: e.depth_or_layers,
    }
}

/// A copy source holding `data` from byte `at` of a region of the staging ring, padded to a
/// multiple of four bytes, and where the region starts; also readable by the edge program.
/// The bytes are queued, so they land before the commands recorded until the next submit; the
/// browser stages queued bytes in a ring of its own, natively wgpu copies them once more.
fn staging_at(gpu: &mut WebGpu, at: u64, data: &[u8]) -> (wgpu::Buffer, u64) {
    staging_from(gpu, at, &mut WriteSource::Owned(data))
}

/// As [`staging_at`], the bytes of `src`.
fn staging_from(gpu: &mut WebGpu, at: u64, src: &mut WriteSource<'_>) -> (wgpu::Buffer, u64) {
    let len = src.len();
    let size = (at + len).next_multiple_of(ALIGN);
    let (buffer, base) = staging_region(gpu, size);
    let mut padded = vec![0; size as usize];
    src.copy_into(&mut padded[at as usize..(at + len) as usize]);
    gpu.queue.write_buffer(&buffer, base, &padded);
    (buffer, base)
}

/// The bytes a buffer write takes.
pub(crate) enum WriteSource<'a> {
    /// The caller's own.
    Owned(&'a [u8]),
    /// Bytes another party holds and may change during the call: their length, and a read of them
    /// from an offset by [`VolatileBytes::read_at`]'s rule, which its caller keeps inside that length.
    Held(u64, &'a mut dyn FnMut(u64, &mut [u8])),
}

impl WriteSource<'_> {
    fn len(&self) -> u64 {
        match self {
            WriteSource::Owned(data) => data.len() as u64,
            WriteSource::Held(len, _) => *len,
        }
    }

    /// Copies all the bytes into `into`, which is as long as they are.
    fn copy_into(&mut self, into: &mut [u8]) {
        match self {
            WriteSource::Owned(data) => into.copy_from_slice(data),
            WriteSource::Held(_, read) => read(0, into),
        }
    }
}

/// A region of the staging ring no bytes are queued into, for commands to write.
fn staging_region(gpu: &mut WebGpu, size: u64) -> (wgpu::Buffer, u64) {
    Ring::region(
        &mut gpu.ring,
        &gpu.device,
        size,
        STAGING_USAGE,
        &mut gpu.counters.staging_rings,
    )
}

fn staging(gpu: &mut WebGpu, data: &[u8]) -> (wgpu::Buffer, u64) {
    staging_at(gpu, 0, data)
}

/// Whether the encoder being recorded names this buffer, so a write from the queue would land
/// before commands recorded ahead of it: it was used in this serial, whose commands only a submit,
/// which moves to the next serial, takes.
fn pending(gpu: &WebGpu, used_in: u64) -> bool {
    used_in == gpu.serial
}

/// Gives a buffer fresh storage; the old storage is kept for the work already recorded with it.
fn rename(gpu: &mut WebGpu, b: &BufferObj) {
    let old = b.raw.borrow().clone();
    reclaim_spares(gpu);
    let fresh = match gpu.pool.take(buffer_key(&old)) {
        Some(Spare::Buffer(spare)) => {
            gpu.counters.spares_reused += 1;
            spare
        }
        _ => {
            b.spares.set(b.spares.get() + 1);
            gpu.device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: old.size(),
                usage: b.usage,
                mapped_at_creation: false,
            })
        }
    };
    b.raw.replace(fresh);
    gpu.pool.retire(gpu.serial, Spare::Buffer(old));
    let storage = gpu.id();
    moved(gpu, b, Some(storage), 0);
    gpu.counters.renames += 1;
}

/// Gives a texture fresh storage for a `Discard` write, as `rename` does for buffers; views and
/// bind groups naming the old storage are made again at their next use.
fn rename_texture(gpu: &mut WebGpu, t: &TextureObj) {
    let old = t.raw.replace(storage_like(gpu, t));
    gpu.texture_pool.retire(gpu.serial, Spare::Texture(old));
    made_again(gpu, t);
    gpu.counters.texture_renames += 1;
}

/// The views and bind groups of `t` are made again at their next use.
fn made_again(gpu: &mut WebGpu, t: &TextureObj) {
    t.generation.set(t.generation.get() + 1);
    gpu.bind_epoch += 1;
}

/// Copies `t`, one of whose aspects the open pass writes, for the pass's bindings to read the other from, once until
/// [`read_itself`]: wgpu lets no binding read a texture a pass writes either aspect of.
pub(crate) fn copy_for_reading(gpu: &mut WebGpu, t: &TextureObj) {
    if t.read_from.borrow().is_some() {
        return;
    }
    crate::draw::split_pass(gpu, SlowPath::UsageScopeCopied, |gpu| {
        let (from, to) = (t.raw(), storage_like(gpu, t));
        for mip_level in 0..t.desc.mip_levels {
            let whole = |texture| wgpu::TexelCopyTextureInfo {
                texture,
                mip_level,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            };
            let level = extent3d(t.desc.level(mip_level), t.held);
            gpu.encoder()
                .copy_texture_to_texture(whole(&from), whole(&to), level);
        }
        t.read_from.replace(Some(to));
        made_again(gpu, t);
    });
}

/// Has the bindings of `t` read its own texels again where they read a copy: the pass ended, or its texels were written.
pub(crate) fn read_itself(gpu: &mut WebGpu, t: &TextureObj) {
    if let Some(copy) = t.read_from.take() {
        gpu.texture_pool.retire(gpu.serial, Spare::Texture(copy));
        made_again(gpu, t);
    }
}

/// A GPU texture like the one `t` has: one an earlier use is done with, or a new one.
fn storage_like(gpu: &mut WebGpu, t: &TextureObj) -> wgpu::Texture {
    let old = t.raw();
    reclaim_spares(gpu);
    match gpu.texture_pool.take(texture_key(&old)) {
        Some(Spare::Texture(spare)) => {
            gpu.counters.spares_reused += 1;
            spare
        }
        _ => {
            t.spares.set(t.spares.get() + 1);
            let twin = convert::srgb_twin(old.format());
            gpu.device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: old.size(),
                mip_level_count: old.mip_level_count(),
                sample_count: old.sample_count(),
                dimension: old.dimension(),
                format: old.format(),
                usage: old.usage(),
                view_formats: twin.as_slice(),
            })
        }
    }
}

/// Frees renamed storage the GPU has finished with.
pub(crate) fn reclaim_spares(gpu: &mut WebGpu) {
    let completed = gpu.completed.load(Ordering::Acquire);
    gpu.counters.spares_dropped +=
        gpu.pool.reclaim(completed) + gpu.texture_pool.reclaim(completed);
}

/// Destroys as much pooled storage as a destroyed buffer's renames made.
pub(crate) fn give_back_spares(gpu: &mut WebGpu, b: &BufferObj) {
    let key = buffer_key(&b.raw.borrow());
    gpu.counters.spares_dropped += gpu.pool.give_back(key, b.spares.get());
}

/// Destroys as much pooled storage as a destroyed texture's renames made.
pub(crate) fn give_back_texture_spares(gpu: &mut WebGpu, t: &TextureObj) {
    let key = texture_key(&t.raw());
    gpu.counters.spares_dropped += gpu.texture_pool.give_back(key, t.spares.get());
}

/// Records that a buffer's bytes now start at `base` of new storage or of the same.
fn moved(gpu: &mut WebGpu, b: &BufferObj, storage: Option<u64>, base: u64) {
    if let Some(s) = storage {
        b.storage.set(s);
    }
    b.base.set(base);
    b.generation.set(b.generation.get() + 1);
    b.lead_in.set(0);
    if b.in_sets.get() && (storage.is_some() || b.static_bound.get()) {
        gpu.bind_epoch += 1;
    }
}

/// How large an arena is made for a slice of `slice` bytes after one of `filled` bytes filled up, on a device whose buffers hold
/// at most `most`.
pub(crate) fn arena_size(filled: Option<u64>, slice: u64, most: u64) -> u64 {
    filled
        .map_or(FIRST_ARENA, |size| size * 2)
        .max(slice * ARENA_SLICES_AT_LEAST)
        .min(most)
        .max(slice)
}

/// A free slice of the uniform arena for a buffer of `size` bytes: the arena's buffer, the
/// slice's offset and the arena's storage number. A full arena is replaced by a larger one;
/// buffers still in the old one keep it alive until they move.
pub(crate) fn arena_slice(gpu: &mut WebGpu, size: u64) -> (wgpu::Buffer, u64, u64) {
    let slice = slice_size(gpu, size);
    if let Some(a) = &mut gpu.arena
        && let Some(at) = a.take(slice)
    {
        return (a.raw.clone(), at, a.id);
    }
    let filled = gpu.arena.as_ref().map(|a| a.raw.size());
    let grown = arena_size(filled, slice, gpu.caps.limits.max_buffer_size);
    let id = gpu.id();
    let mut a = Arena::new(&gpu.device, id, grown);
    let at = a
        .take(slice)
        .expect("a new arena holds the slice it was made for");
    let raw = a.raw.clone();
    gpu.arena = Some(a);
    (raw, at, id)
}

fn slice_size(gpu: &WebGpu, size: u64) -> u64 {
    let align = u64::from(gpu.caps.limits.min_uniform_offset_alignment);
    size.next_multiple_of(align).max(align)
}

/// Gives up an arena buffer's slice; it is reused after the next submit.
pub(crate) fn release_slice(gpu: &mut WebGpu, b: &BufferObj) {
    let slice = slice_size(gpu, b.desc.size);
    if let Some(a) = &mut gpu.arena
        && a.id == b.storage.get()
    {
        a.retired.push((slice, b.base.get()));
    }
}

/// Moves an arena buffer to a free slice, leaving the old one to the work recorded with it.
fn move_in_arena(gpu: &mut WebGpu, b: &BufferObj) {
    release_slice(gpu, b);
    let (raw, base, storage) = arena_slice(gpu, b.desc.size);
    let new_storage = (storage != b.storage.get()).then_some(storage);
    b.raw.replace(raw);
    moved(gpu, b, new_storage, base);
    gpu.counters.slices += 1;
}

pub(crate) fn write_buffer_impl(
    gpu: &mut WebGpu,
    buffer: &Buffer,
    offset: u64,
    data: &[u8],
    mode: WriteMode,
) {
    write_buffer_by(gpu, buffer, offset, &mut WriteSource::Owned(data), mode);
}

/// As [`write_buffer_impl`], for bytes another party holds: each route moves them once, from those
/// bytes into the staging memory it writes from.
pub(crate) fn write_buffer_from_impl(
    gpu: &mut WebGpu,
    buffer: &Buffer,
    offset: u64,
    data: HeldBytes<'_, impl VolatileBytes>,
    mode: WriteMode,
) {
    let HeldBytes {
        bytes,
        memory_writer,
    } = data;
    let mut read = |from: u64, into: &mut [u8]| bytes.read_at(memory_writer, from, into);
    write_buffer_by(
        gpu,
        buffer,
        offset,
        &mut WriteSource::Held(bytes.len(), &mut read),
        mode,
    );
}

fn write_buffer_by(
    gpu: &mut WebGpu,
    buffer: &Buffer,
    offset: u64,
    src: &mut WriteSource<'_>,
    mode: WriteMode,
) {
    let Some(b) = buffer_of(gpu, buffer) else {
        return gpu.fail(GpuError::GONE);
    };
    let len = src.len();
    if len == 0 {
        return;
    }
    b.wrote();
    if !inside(offset, len, b.desc.size) {
        gpu.fail("write_buffer past the buffer's end");
        return;
    }
    let recorded = pending(gpu, b.used_in.get());
    match mode {
        WriteMode::Ordered if recorded => {
            staged_write(gpu, &b, offset, src);
            return;
        }
        WriteMode::Discard if recorded && b.in_arena => move_in_arena(gpu, &b),
        WriteMode::Discard if recorded => rename(gpu, &b),
        _ => {}
    }
    write_now(gpu, &b, offset, src);
}

/// The bytes a write from bytes another party holds moves at a time into the queue's staging bytes.
const STAGED_PART: usize = 4096;

/// Writes ahead of every command recorded so far: from the queue, or, for bytes not in whole words
/// and for any write behind such a one, by a copy in the lead encoder, since queue writes land
/// before it.
fn write_now(gpu: &mut WebGpu, b: &BufferObj, offset: u64, src: &mut WriteSource<'_>) {
    let at = b.base.get() + offset;
    let len = src.len();
    let words = at.is_multiple_of(ALIGN) && len.is_multiple_of(ALIGN);
    if words && !gpu.lead_pending(b) {
        let raw = b.raw.borrow();
        match src {
            WriteSource::Owned(data) => gpu.queue.write_buffer(&raw, at, data),
            // A part at a time through a small buffer, which stays in the cache: no copy of the
            // whole is made first. A write the queue refuses is reported by wgpu.
            WriteSource::Held(_, read) => {
                let staged = NonZeroU64::new(len)
                    .and_then(|size| gpu.queue.write_buffer_with(&raw, at, size));
                if let Some(mut staged) = staged {
                    let mut part = [0u8; STAGED_PART];
                    let mut view = staged.slice(..);
                    for start in (0..view.len()).step_by(STAGED_PART) {
                        // The view is as long as the bytes: the last part is what is left of them.
                        let n = (view.len() - start).min(STAGED_PART);
                        read(start as u64, &mut part[..n]);
                        view.slice(start..start + n).copy_from_slice(&part[..n]);
                    }
                }
            }
        }
        return;
    }
    let (staging, base) = staging_from(gpu, word_place(at), src);
    gpu.counters.staged_writes += 1;
    b.lead_in.set(gpu.serial);
    let dst = b.raw.borrow().clone();
    copy_bytes(
        gpu,
        Stream::Lead,
        &staging,
        base + word_place(at),
        &dst,
        at,
        len,
    );
}

/// Writes through a staging buffer and a copy recorded in command order, splitting an open pass.
fn staged_write(gpu: &mut WebGpu, b: &BufferObj, offset: u64, src: &mut WriteSource<'_>) {
    let at = b.base.get() + offset;
    // The staged bytes sit in the same place of their word as their destination.
    let (staging, base) = staging_from(gpu, word_place(at), src);
    gpu.counters.staged_writes += 1;
    b.used_in.set(gpu.serial);
    let dst = b.raw.borrow().clone();
    let size = src.len();
    split_pass(gpu, SlowPath::WriteSplitPass, |w| {
        copy_bytes(
            w,
            Stream::Main,
            &staging,
            base + word_place(at),
            &dst,
            at,
            size,
        )
    });
}

pub(crate) fn write_texture_impl(
    gpu: &mut WebGpu,
    region: &TextureRegion<'_, WebGpu>,
    extent: Extent,
    data: &[u8],
    row_pitch: u32,
    rows_per_layer: u32,
    mode: WriteMode,
) {
    let Some(t) = texture_of(gpu, region.texture) else {
        return gpu.fail(GpuError::GONE);
    };
    if extent.is_empty() {
        return;
    }
    if t.blocks.is_some() {
        write_blocks(gpu, region, extent, data, row_pitch, rows_per_layer, mode);
    } else if t.held != t.desc.format {
        write_packed(gpu, region, extent, data, row_pitch, rows_per_layer, mode);
    } else {
        let mut src = WriteSource::Owned(data);
        write_texels(
            gpu,
            region,
            extent,
            &mut src,
            row_pitch,
            rows_per_layer,
            mode,
        );
    }
}

/// As [`write_texture_impl`], for texels another party holds: a texture holding the guest's own
/// format takes each row from them once, into the staging memory it copies from; a converted or
/// decoded one converts from one copy of them, as it converts the caller's own bytes.
pub(crate) fn write_texture_from_impl(
    gpu: &mut WebGpu,
    region: &TextureRegion<'_, WebGpu>,
    extent: Extent,
    data: HeldBytes<'_, impl VolatileBytes>,
    row_pitch: u32,
    rows_per_layer: u32,
    mode: WriteMode,
) {
    let Some(t) = texture_of(gpu, region.texture) else {
        return gpu.fail(GpuError::GONE);
    };
    if extent.is_empty() {
        return;
    }
    let HeldBytes {
        bytes: held,
        memory_writer,
    } = data;
    // Decoded blocks and converted formats are both held in another format.
    if t.held != t.desc.format {
        // The copy is as long as the bytes, so the read asks for no byte past their end.
        let mut bytes = vec![0; usize::try_from(held.len()).unwrap_or(usize::MAX)];
        held.read(memory_writer, &mut bytes);
        write_texture_impl(gpu, region, extent, &bytes, row_pitch, rows_per_layer, mode);
        return;
    }
    let mut read = |from: u64, into: &mut [u8]| held.read_at(memory_writer, from, into);
    let mut src = WriteSource::Held(held.len(), &mut read);
    write_texels(
        gpu,
        region,
        extent,
        &mut src,
        row_pitch,
        rows_per_layer,
        mode,
    );
}

/// The bytes rows of blocks cover from the first: `rows` rows of `row` bytes in each of `layers`
/// layers, `pitch` apart, layers `rows_per_layer` rows apart, at least one of each. Counted in
/// 128 bits, where no product of these overflows.
fn rows_span(row: u64, rows: u64, layers: u32, pitch: u32, rows_per_layer: u32) -> u128 {
    let last_row = u128::from(rows_per_layer) * u128::from(layers - 1) + u128::from(rows - 1);
    u128::from(pitch) * last_row + u128::from(row)
}

/// Writes texels in the format the texture holds.
pub(crate) fn write_texels(
    gpu: &mut WebGpu,
    region: &TextureRegion<'_, WebGpu>,
    extent: Extent,
    src: &mut WriteSource<'_>,
    row_pitch: u32,
    rows_per_layer: u32,
    mode: WriteMode,
) {
    let Some(t) = texture_of(gpu, region.texture) else {
        return gpu.fail(GpuError::GONE);
    };
    // Draws after the write read what it wrote.
    read_itself(gpu, &t);
    if !region.stencil && filled_by_draw(t.desc.format) {
        let Some((staged, sf, how)) = depth_staging(gpu, t.desc.format, extent) else {
            return;
        };
        let at = TextureRegion {
            texture: &staged,
            mip: 0,
            layer: 0,
            origin: Origin::default(),
            stencil: false,
        };
        // A new texture: written straight from the queue.
        write_texels(gpu, &at, extent, src, row_pitch, rows_per_layer, mode);
        let Some(staged) = forget_texture(gpu, &staged) else {
            return gpu.fail(GpuError::GONE);
        };
        let (tex, mip, layer, origin) = (
            region.texture.clone(),
            region.mip,
            region.layer,
            region.origin,
        );
        let draw = move |w: &mut WebGpu, stream| {
            let dst = TextureRegion {
                texture: &tex,
                mip,
                layer,
                origin,
                stencil: false,
            };
            depth_copy(
                w,
                (&staged.raw(), sf, how),
                (0, 0, [0, 0]),
                &dst,
                extent,
                stream,
            );
        };
        if pending(gpu, t.used_in.get()) && mode != WriteMode::NoOverwrite {
            split_pass(gpu, SlowPath::WriteSplitPass, move |w| {
                draw(w, Stream::Main)
            });
        } else {
            draw(gpu, Stream::Lead);
        }
        return;
    }
    let format = region_format(&t, region);
    let (row, rows) = row_bytes(format, extent.width, extent.height);
    let layers = extent.depth_or_layers;
    let span = rows_span(row, rows, layers, row_pitch, rows_per_layer);
    if span > u128::from(src.len()) {
        gpu.fail("write_texture with fewer bytes than its extent");
        return;
    }
    // A discard of a texture recorded work uses takes fresh storage, unless the open pass draws
    // into it, which must keep drawing into the storage it opened with.
    let attached = gpu
        .pass
        .as_ref()
        .is_some_and(|p| p.attached.iter().any(|a| Rc::ptr_eq(&a.0, &t)));
    let renamed = mode == WriteMode::Discard && pending(gpu, t.used_in.get()) && !attached;
    if renamed {
        rename_texture(gpu, &t);
    }
    let ahead = renamed || !pending(gpu, t.used_in.get()) || mode == WriteMode::NoOverwrite;
    let raw = t.raw();
    let copy = texel_copy(
        &raw,
        &t,
        region.mip,
        region.layer,
        region.origin,
        region.stencil,
    );
    // Ahead of every recorded command: from the queue, for the caller's own bytes and no copy
    // already made in the lead encoder (queue writes land before it).
    if let (true, false, WriteSource::Owned(data)) = (ahead, gpu.lead_pending_texture(&t), &*src) {
        // wgpu's Direct3D 12 loses every layer after the first when layers are further apart
        // than their rows: such layers are packed together first.
        let packed;
        let (data, rows_per_layer) = if layers > 1 && u64::from(rows_per_layer) > rows {
            gpu.record_slow_path(SlowPath::RowsRepacked);
            let layer = u64::from(row_pitch) * u64::from(rows_per_layer);
            let tight = u64::from(row_pitch) * (rows - 1) + row;
            let mut out = Vec::new();
            for l in 0..u64::from(layers) {
                out.extend_from_slice(&data[(l * layer) as usize..(l * layer + tight) as usize]);
                out.resize((u64::from(row_pitch) * rows * (l + 1)) as usize, 0);
            }
            packed = out;
            (&packed[..], rows as u32)
        } else {
            (*data, rows_per_layer)
        };
        gpu.queue.write_texture(
            copy,
            data,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(row_pitch),
                rows_per_image: Some(rows_per_layer),
            },
            extent3d(extent, format),
        );
        return;
    }
    // Otherwise each row goes once into staging memory at a pitch WebGPU copies from, and a copy
    // takes it: in the lead encoder when the write goes ahead of recorded commands, else in
    // command order.
    let pitch = row.next_multiple_of(u64::from(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT));
    let (staging, base) = staging_rows(
        gpu,
        src,
        (row, rows, layers),
        row_pitch,
        rows_per_layer,
        pitch,
    );
    gpu.counters.staged_writes += 1;
    let tex = t.clone();
    let (mip, layer, origin, stencil) = (region.mip, region.layer, region.origin, region.stencil);
    let record = move |w: &mut WebGpu, stream| {
        w.stream(stream).copy_buffer_to_texture(
            wgpu::TexelCopyBufferInfo {
                buffer: &staging,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: base,
                    bytes_per_row: Some(pitch as u32),
                    rows_per_image: Some(rows as u32),
                },
            },
            texel_copy(&tex.raw(), &tex, mip, layer, origin, stencil),
            extent3d(extent, format),
        );
    };
    if ahead {
        t.lead_in.set(gpu.serial);
        record(gpu, Stream::Lead);
    } else {
        split_pass(gpu, SlowPath::WriteSplitPass, move |w| {
            record(w, Stream::Main)
        });
    }
}

/// Stages the rows a texture write takes from `src`, `pitch` apart with the layers packed
/// together, each byte moved once from `src` into the queue's staging memory: the caller's own
/// bytes straight, bytes another party holds a part at a time through a small buffer.
fn staging_rows(
    gpu: &mut WebGpu,
    src: &mut WriteSource<'_>,
    (row, rows, layers): (u64, u64, u32),
    row_pitch: u32,
    rows_per_layer: u32,
    pitch: u64,
) -> (wgpu::Buffer, u64) {
    let layers = u64::from(layers);
    let size = pitch * rows * layers;
    let (staging, base) = staging_region(gpu, size);
    let mut part = [0u8; STAGED_PART];
    // Refused where the device is lost alone.
    if let Some(mut staged) =
        NonZeroU64::new(size).and_then(|size| gpu.queue.write_buffer_with(&staging, base, size))
    {
        for (l, r) in (0..layers).flat_map(|l| (0..rows).map(move |r| (l, r))) {
            let from = (l * u64::from(rows_per_layer) + r) * u64::from(row_pitch);
            let to = ((l * rows + r) * pitch) as usize;
            match src {
                WriteSource::Owned(data) => staged
                    .slice(to..to + row as usize)
                    .copy_from_slice(&data[from as usize..(from + row) as usize]),
                WriteSource::Held(_, read) => {
                    for start in (0..row as usize).step_by(STAGED_PART) {
                        let n = (row as usize - start).min(STAGED_PART);
                        // `write_texels` refused bytes shorter than the rows' span, so the read
                        // stays inside them.
                        read(from + start as u64, &mut part[..n]);
                        staged
                            .slice(to + start..to + start + n)
                            .copy_from_slice(&part[..n]);
                    }
                }
            }
        }
    }
    (staging, base)
}

pub(crate) fn copy_buffer_impl(
    gpu: &mut WebGpu,
    src: &Buffer,
    src_offset: u64,
    dst: &Buffer,
    dst_offset: u64,
    size: u64,
) {
    let (Some(src), Some(dst)) = (buffer_of(gpu, src), buffer_of(gpu, dst)) else {
        return gpu.fail(GpuError::GONE);
    };
    if gpu.pass.is_some() {
        gpu.fail("copy_buffer inside a pass");
        return;
    }
    dst.wrote();
    if !inside(src_offset, size, src.desc.size) || !inside(dst_offset, size, dst.desc.size) {
        gpu.fail("copy_buffer past a buffer's end");
        return;
    }
    let serial = gpu.serial;
    src.used_in.set(serial);
    dst.used_in.set(serial);
    let (s, d) = (src.raw.borrow().clone(), dst.raw.borrow().clone());
    let (src_offset, dst_offset) = (src.base.get() + src_offset, dst.base.get() + dst_offset);
    // One GPU buffer: the same buffer, or two living in the uniform arena.
    if src.storage.get() == dst.storage.get() {
        gpu.record_slow_path(SlowPath::CopyWithinBuffer);
        // The temporary holds the bytes in the same place of their word as the source.
        let at = word_place(src_offset);
        let temp = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: (at + size).next_multiple_of(ALIGN),
            usage: wgpu::BufferUsages::COPY_SRC
                .union(wgpu::BufferUsages::COPY_DST)
                .union(wgpu::BufferUsages::STORAGE),
            mapped_at_creation: false,
        });
        copy_bytes(gpu, Stream::Main, &s, src_offset, &temp, at, size);
        copy_bytes(gpu, Stream::Main, &temp, at, &d, dst_offset, size);
    } else {
        copy_bytes(gpu, Stream::Main, &s, src_offset, &d, dst_offset, size);
    }
}

pub(crate) fn copy_texture_impl(
    gpu: &mut WebGpu,
    src: &TextureRegion<'_, WebGpu>,
    dst: &TextureRegion<'_, WebGpu>,
    extent: Extent,
) {
    let (Some(s), Some(d)) = (texture_of(gpu, src.texture), texture_of(gpu, dst.texture)) else {
        return gpu.fail(GpuError::GONE);
    };
    if gpu.pass.is_some() {
        gpu.fail("copy_texture inside a pass");
        return;
    }
    if extent.is_empty() {
        return;
    }
    if s.blocks.is_some() || d.blocks.is_some() {
        copy_blocks(gpu, src, dst, extent);
        return;
    }
    let (s, d) = (&*s, &*d);
    let converted = |t: &crate::TextureObj| packed::held(t.desc.format).is_some();
    if s.desc.format != d.desc.format && (converted(s) || converted(d)) {
        copy_packed(gpu, src, dst, extent);
        return;
    }
    s.used_in.set(gpu.serial);
    d.used_in.set(gpu.serial);
    let (sf, df) = (s.held, d.held);
    let whole =
        as_wide_and_high(&d.desc, dst.mip, extent) && as_wide_and_high(&s.desc, src.mip, extent);
    // WebGPU refuses one subresource as both source and destination.
    let within = src.texture.0 == dst.texture.0
        && src.mip == dst.mip
        && (s.desc.dimension == TextureDimension::D3
            || (src.layer < dst.layer + extent.depth_or_layers
                && dst.layer < src.layer + extent.depth_or_layers));
    // Depth and stencil go through a temporary texture of their format, each half by the
    // draws below.
    if within && FORMAT_FACTS[df as usize].depth_stencil {
        gpu.record_slow_path(SlowPath::CopyWithinTexture);
        let both = TextureUsage::COPY_SRC.union(TextureUsage::COPY_DST);
        let Some(temp) = own_texture(gpu, d.desc.format, extent, both) else {
            return;
        };
        let staged = |stencil| TextureRegion {
            texture: &temp,
            mip: 0,
            layer: 0,
            origin: Default::default(),
            stencil,
        };
        copy_texture_impl(gpu, src, &staged(dst.stencil), extent);
        copy_texture_impl(gpu, &staged(src.stencil), dst, extent);
        forget_texture(gpu, &temp);
        return;
    }
    // A combined format is copied only from and into itself: into depth from another format no
    // `DepthSource` reads it and stencil takes only its own format, and into a colour format
    // WebGPU refuses the copy.
    // WebGPU copies depth and stencil only between equal formats and only whole; the rest
    // are draws writing each aspect.
    if FORMAT_FACTS[df as usize].depth_stencil && (sf != df || !whole) {
        let at = (src.mip, src.layer, [src.origin.x, src.origin.y]);
        if FORMAT_FACTS[df as usize].kind != FormatKind::Stencil {
            if let Some(how) = DepthSource::of(sf, df) {
                depth_copy(gpu, (&s.raw(), sf, how), at, dst, extent, Stream::Main);
            } else if df == Format::Depth16Unorm
                && matches!(sf, Format::R16Float | Format::R16Snorm | Format::R16Sint)
            {
                // The rest of the 16-bit group is drawn from its bits, copied first into
                // `r16uint` through a buffer.
                let Some(bits) = own_texture(gpu, Format::R16Uint, extent, FILLED) else {
                    return;
                };
                let staged = TextureRegion {
                    texture: &bits,
                    mip: 0,
                    layer: 0,
                    origin: Default::default(),
                    stencil: false,
                };
                copy_texture_impl(gpu, src, &staged, extent);
                let how = DepthSource::Unorm16;
                let Some(bits) = forget_texture(gpu, &bits) else {
                    return gpu.fail(GpuError::GONE);
                };
                let raw = bits.raw();
                depth_copy(
                    gpu,
                    (&raw, Format::R16Uint, how),
                    (0, 0, [0, 0]),
                    dst,
                    extent,
                    Stream::Main,
                );
            } else {
                gpu.fail("a copy into depth from a format outside its typeless group");
                return;
            }
        }
        if FORMAT_FACTS[df as usize].kind != FormatKind::Depth {
            if sf != df {
                gpu.fail("a copy into stencil from another format");
                return;
            }
            stencil_copy(
                gpu,
                (&s.raw(), wgpu::TextureAspect::StencilOnly),
                at,
                dst,
                extent,
            );
        }
        return;
    }
    let (s_raw, d_raw) = (s.raw(), d.raw());
    // Copied by WebGPU whole: every aspect, both of a combined format in one copy (a colour or a
    // single-aspect format has only the one).
    let mut from = texel_copy(&s_raw, s, src.mip, src.layer, src.origin, src.stencil);
    let mut to = texel_copy(&d_raw, d, dst.mip, dst.layer, dst.origin, dst.stencil);
    from.aspect = wgpu::TextureAspect::All;
    to.aspect = wgpu::TextureAspect::All;
    if FORMAT_FACTS[sf as usize].linear == FORMAT_FACTS[df as usize].linear && !within {
        gpu.encoder
            .get_or_insert_with(|| {
                gpu.device
                    .create_command_encoder(&wgpu::CommandEncoderDescriptor::default())
            })
            .copy_texture_to_texture(from, to, extent3d(extent, sf));
    } else if FORMAT_FACTS[sf as usize].block.2 == FORMAT_FACTS[df as usize].block.2 {
        // Regions of one subresource, typeless twins, or a block-compressed format and an
        // uncompressed one whose texels are its blocks: the destination's extent covers the
        // same blocks. No depth or stencil destination comes here: those above are whole copies
        // between equal formats of two subresources, which WebGPU copies itself.
        gpu.record_slow_path(if within {
            SlowPath::CopyWithinTexture
        } else {
            SlowPath::CopyThroughBuffer
        });
        // Depth WebGPU cannot copy out (part of a level, 24-bit) is drawn into a colour
        // texture of its bytes first (`DepthReadByDraw`).
        let drawn = match FORMAT_FACTS[sf as usize].depth_stencil {
            true => match aspect_as_colour(gpu, s, src, extent) {
                Ok(drawn) => drawn,
                Err(()) => return,
            },
            false => None,
        };
        let drawn = drawn.and_then(|t| forget_texture(gpu, &t));
        let drawn_raw = drawn.as_ref().map(|t| t.raw());
        if let (Some(t), Some(raw)) = (&drawn, &drawn_raw) {
            from = texel_copy(raw, t, 0, 0, Default::default(), false);
        }
        let ((sbw, sbh, _), (dbw, dbh, _)) = (
            FORMAT_FACTS[sf as usize].block,
            FORMAT_FACTS[df as usize].block,
        );
        let into = Extent {
            width: extent.width.div_ceil(sbw) * dbw,
            height: extent.height.div_ceil(sbh) * dbh,
            depth_or_layers: extent.depth_or_layers,
        };
        let (row, rows) = row_bytes(sf, extent.width, extent.height);
        let pitch = row.next_multiple_of(u64::from(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT));
        let temp = gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: pitch * rows * u64::from(extent.depth_or_layers),
            usage: wgpu::BufferUsages::COPY_SRC.union(wgpu::BufferUsages::COPY_DST),
            mapped_at_creation: false,
        });
        let layout = wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(pitch as u32),
            rows_per_image: Some(rows as u32),
        };
        let e = gpu.encoder.get_or_insert_with(|| {
            gpu.device
                .create_command_encoder(&wgpu::CommandEncoderDescriptor::default())
        });
        let info = wgpu::TexelCopyBufferInfo {
            buffer: &temp,
            layout,
        };
        e.copy_texture_to_buffer(from, info, extent3d(extent, sf));
        e.copy_buffer_to_texture(info, to, extent3d(into, df));
    } else {
        gpu.fail("a copy between formats of different block sizes");
    }
}

/// Writes the depth of `dst` from `src` by draws, after checking what the draw needs.
fn depth_copy(
    gpu: &mut WebGpu,
    src: (&wgpu::Texture, Format, DepthSource),
    src_at: (u32, u32, [u32; 2]),
    dst: &TextureRegion<'_, WebGpu>,
    extent: Extent,
    stream: Stream,
) {
    let Some(d) = texture_of(gpu, dst.texture) else {
        return gpu.fail(GpuError::GONE);
    };
    if TextureDesc::multisampled(src.0.sample_count()) || TextureDesc::multisampled(d.desc.samples)
    {
        gpu.fail("multisampled depth copies by a draw are not built yet");
        return;
    }
    if !src.0.usage().contains(wgpu::TextureUsages::TEXTURE_BINDING)
        || !d
            .raw()
            .usage()
            .contains(wgpu::TextureUsages::RENDER_ATTACHMENT)
    {
        gpu.fail("a depth copy by a draw needs the source sampled and the destination rendered");
        return;
    }
    depth_by_draw(
        gpu,
        stream,
        src,
        src_at,
        (&d.raw(), d.desc.format),
        (dst.mip, dst.layer, [dst.origin.x, dst.origin.y]),
        [extent.width, extent.height],
        extent.depth_or_layers,
    );
}

/// Writes the stencil of `dst` from the `u32` texels of `src` in its aspect by draws, after
/// checking what the draws need.
fn stencil_copy(
    gpu: &mut WebGpu,
    src: (&wgpu::Texture, wgpu::TextureAspect),
    src_at: (u32, u32, [u32; 2]),
    dst: &TextureRegion<'_, WebGpu>,
    extent: Extent,
) {
    let Some(d) = texture_of(gpu, dst.texture) else {
        return gpu.fail(GpuError::GONE);
    };
    if TextureDesc::multisampled(src.0.sample_count()) || TextureDesc::multisampled(d.desc.samples)
    {
        gpu.fail("multisampled stencil copies by a draw are not built yet");
        return;
    }
    if !src.0.usage().contains(wgpu::TextureUsages::TEXTURE_BINDING)
        || !d
            .raw()
            .usage()
            .contains(wgpu::TextureUsages::RENDER_ATTACHMENT)
    {
        gpu.fail("a stencil copy by a draw needs the source sampled and the destination rendered");
        return;
    }
    stencil_by_draw(
        gpu,
        Stream::Main,
        src,
        src_at,
        &d.raw(),
        (dst.mip, dst.layer, [dst.origin.x, dst.origin.y]),
        [extent.width, extent.height],
        extent.depth_or_layers,
    );
}

/// The texels of a depth or stencil region WebGPU cannot copy out (24-bit depth, or part of a
/// level), drawn into a colour texture of the extent's size whose texels are the bytes a copy
/// of that aspect holds (`DepthReadByDraw`), from `t`, the region's texture. `Ok(None)` where WebGPU copies the region
/// itself.
fn aspect_as_colour(
    gpu: &mut WebGpu,
    t: &TextureObj,
    region: &TextureRegion<'_, WebGpu>,
    extent: Extent,
) -> Result<Option<Texture>, ()> {
    let format = t.desc.format;
    let stencil = region.stencil || FORMAT_FACTS[format as usize].kind == FormatKind::Stencil;
    let Some((read, colour)) = AspectRead::of(format, stencil) else {
        return Ok(None);
    };
    let whole = as_wide_and_high(&t.desc, region.mip, extent);
    if whole && read != AspectRead::Unorm24 {
        return Ok(None);
    }
    if TextureDesc::multisampled(t.desc.samples)
        || !t
            .raw()
            .usage()
            .contains(wgpu::TextureUsages::TEXTURE_BINDING)
    {
        gpu.fail("a depth or stencil read by a draw needs a single-sampled bound source");
        return Err(());
    }
    // Copied out of as every texture whose format allows it is (`create_texture`).
    let drawn = own_texture(gpu, colour, extent, TextureUsage::RENDER).ok_or(())?;
    t.used_in.set(gpu.serial);
    let raw = t.raw();
    aspect_by_draw(
        gpu,
        (&raw, read),
        (region.mip, region.layer, [region.origin.x, region.origin.y]),
        &texture_of(gpu, &drawn).ok_or(())?.raw(),
        [extent.width, extent.height],
        extent.depth_or_layers,
    );
    Ok(Some(drawn))
}

/// Whether `extent` is as wide and high as level `mip`: a region of it within the texture is the whole level.
fn as_wide_and_high(desc: &TextureDesc, mip: u32, extent: Extent) -> bool {
    let level = desc.level(mip);
    (extent.width, extent.height) == (level.width, level.height)
}

/// What a texture of the back end's own is made for that a buffer or a copy fills and a draw reads.
const FILLED: TextureUsage = TextureUsage::COPY_DST.union(TextureUsage::SAMPLE);

/// A 2D texture of the back end's own that a copy goes through, of one level and one sample, `extent` its size and layers.
/// None, the device lost, where this back end holds no such texture for `usage`.
pub(crate) fn own_texture(
    gpu: &mut WebGpu,
    format: Format,
    extent: Extent,
    usage: TextureUsage,
) -> Option<Texture> {
    let made = gpu.create_texture(&TextureDesc {
        dimension: TextureDimension::D2,
        format,
        width: extent.width,
        height: extent.height,
        depth_or_layers: extent.depth_or_layers,
        mip_levels: 1,
        samples: 1,
        usage,
        cube: false,
        reinterpret: false,
    });
    if made.is_err() {
        gpu.fail("a texture a copy goes through could not be made");
    }
    made.ok()
}

/// A single-sampled texture holding a buffer's texels for a depth draw into `format`, which
/// WebGPU cannot fill from a buffer: `r32float` for 32-bit float depth, `r32uint` for 24-bit.
fn depth_staging(
    gpu: &mut WebGpu,
    format: Format,
    extent: Extent,
) -> Option<(Texture, Format, DepthSource)> {
    let (staged, how) = match format {
        Format::Depth24Plus | Format::Depth24PlusStencil8 => {
            (Format::R32Uint, DepthSource::Unorm24)
        }
        _ => (Format::R32Float, DepthSource::Float),
    };
    Some((own_texture(gpu, staged, extent, FILLED)?, staged, how))
}

/// A copy between a buffer and a texture region, either way, refused past the buffer's end.
///
/// That bound is the one every route of the copy keeps to: the routes copy their rows by
/// [`copy_rows`], which checks it no more.
pub(crate) fn copy_buffer_texture(
    gpu: &mut WebGpu,
    buffer: &CopyBufferTexture<'_, WebGpu>,
    region: &TextureRegion<'_, WebGpu>,
    extent: Extent,
    to_texture: bool,
) {
    let (Some(t), Some(b)) = (
        texture_of(gpu, region.texture),
        buffer_of(gpu, buffer.buffer),
    ) else {
        return gpu.fail(GpuError::GONE);
    };
    if gpu.pass.is_some() {
        gpu.fail("buffer and texture copies inside a pass");
        return;
    }
    if extent.is_empty() {
        return;
    }
    if !copy_inside(&t, region, buffer, extent, b.desc.size) {
        gpu.fail("a copy between a buffer and a texture past the buffer's end");
        return;
    }
    copy_rows(gpu, buffer, region, extent, to_texture);
}

/// The rows of a copy [`copy_buffer_texture`] has bounded, by the route its format takes.
///
/// A route through a staged texture of the same blocks copies its rows here again.
pub(crate) fn copy_rows(
    gpu: &mut WebGpu,
    buffer: &CopyBufferTexture<'_, WebGpu>,
    region: &TextureRegion<'_, WebGpu>,
    extent: Extent,
    to_texture: bool,
) {
    let (Some(t), Some(b)) = (
        texture_of(gpu, region.texture),
        buffer_of(gpu, buffer.buffer),
    ) else {
        return gpu.fail(GpuError::GONE);
    };
    if !to_texture {
        b.wrote();
    }
    if t.blocks.is_some() {
        copy_buffer_blocks(gpu, buffer, region, extent, to_texture);
        return;
    }
    if packed::held(t.desc.format).is_some() {
        copy_buffer_packed(gpu, buffer, region, extent, to_texture);
        return;
    }
    let at_origin = |texture| TextureRegion {
        texture,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    };
    let stencil =
        region.stencil || FORMAT_FACTS[t.desc.format as usize].kind == FormatKind::Stencil;
    let whole = as_wide_and_high(&t.desc, region.mip, extent);
    if !to_texture {
        match aspect_as_colour(gpu, &t, region, extent) {
            Err(()) => return,
            Ok(Some(drawn)) => {
                copy_rows(gpu, buffer, &at_origin(&drawn), extent, false);
                forget_texture(gpu, &drawn);
                return;
            }
            Ok(None) => {}
        }
    } else if stencil && !whole {
        let Some(staged) = own_texture(gpu, Format::R8Uint, extent, FILLED) else {
            return;
        };
        copy_rows(gpu, buffer, &at_origin(&staged), extent, true);
        t.used_in.set(gpu.serial);
        let Some(staged) = forget_texture(gpu, &staged) else {
            return gpu.fail(GpuError::GONE);
        };
        let raw = staged.raw();
        stencil_copy(
            gpu,
            (&raw, wgpu::TextureAspect::All),
            (0, 0, [0, 0]),
            region,
            extent,
        );
        return;
    } else if t.desc.format == Format::Depth16Unorm && !whole {
        gpu.fail("part of a 16-bit depth level written from a buffer");
        return;
    }
    if to_texture && !region.stencil && filled_by_draw(t.desc.format) {
        let Some((staged, sf, how)) = depth_staging(gpu, t.desc.format, extent) else {
            return;
        };
        copy_rows(gpu, buffer, &at_origin(&staged), extent, true);
        t.used_in.set(gpu.serial);
        let Some(staged) = forget_texture(gpu, &staged) else {
            return gpu.fail(GpuError::GONE);
        };
        depth_copy(
            gpu,
            (&staged.raw(), sf, how),
            (0, 0, [0, 0]),
            region,
            extent,
            Stream::Main,
        );
        return;
    }
    t.used_in.set(gpu.serial);
    b.used_in.set(gpu.serial);
    let raw = b.raw.borrow().clone();
    let offset = b.base.get() + buffer.offset;
    let tex = t.clone();
    let format = region_format(&t, region);
    let (mip, layer, origin, stencil) = (region.mip, region.layer, region.origin, region.stencil);
    let copy_layers = |w: &mut WebGpu,
                       staged: &wgpu::Buffer,
                       offset: u64,
                       pitch: u64,
                       rows: u64,
                       layers: Range<u32>| {
        let info = wgpu::TexelCopyBufferInfo {
            buffer: staged,
            layout: wgpu::TexelCopyBufferLayout {
                offset,
                bytes_per_row: Some(pitch as u32),
                rows_per_image: Some(rows as u32),
            },
        };
        let tex_raw = tex.raw();
        let shifted = Origin {
            z: origin.z + layers.start,
            ..origin
        };
        let to = texel_copy(&tex_raw, &tex, mip, layer + layers.start, shifted, stencil);
        let part = Extent {
            depth_or_layers: layers.len() as u32,
            ..extent
        };
        if to_texture {
            w.encoder()
                .copy_buffer_to_texture(info, to, extent3d(part, format));
        } else {
            w.encoder()
                .copy_texture_to_buffer(to, info, extent3d(part, format));
        }
    };
    let copy = |w: &mut WebGpu, staged: &wgpu::Buffer, offset: u64, pitch: u64, rows: u64| {
        copy_layers(w, staged, offset, pitch, rows, 0..extent.depth_or_layers);
    };
    let pitch = u64::from(buffer.row_pitch);
    let (row, rows) = row_bytes(region_format(&t, region), extent.width, extent.height);
    let gaps = (rows > 1 && pitch > row)
        || (extent.depth_or_layers > 1 && u64::from(buffer.rows_per_layer) > rows);
    let gaps_kept =
        to_texture || !gpu.padded_reads || !gaps || offset.is_multiple_of(DX12_PLACEMENT_ALIGNMENT);
    if pitch.is_multiple_of(u64::from(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT))
        && offset.is_multiple_of(wgpu::COPY_BUFFER_ALIGNMENT)
        && gaps_kept
    {
        // Each layer by a copy of its own, from its own place: right on every API, and what
        // wgpu's Direct3D 12 needs, as it reads the layers of one copy at the extent's height.
        let layer_bytes = u64::from(buffer.rows_per_layer) * pitch;
        for l in 0..extent.depth_or_layers {
            let at = offset + u64::from(l) * layer_bytes;
            copy_layers(gpu, &raw, at, pitch, rows, l..l + 1);
        }
        return;
    }
    // The rows go through a buffer at a pitch and place WebGPU takes, one buffer copy per row.
    gpu.record_slow_path(SlowPath::RowsRepacked);
    let api_pitch = row.next_multiple_of(u64::from(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT));
    let layers = u64::from(extent.depth_or_layers);
    let temp = gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: api_pitch * rows * layers,
        usage: wgpu::BufferUsages::COPY_SRC
            .union(wgpu::BufferUsages::COPY_DST)
            .union(wgpu::BufferUsages::STORAGE),
        mapped_at_creation: false,
    });
    let theirs = |l: u64, r: u64| offset + (l * u64::from(buffer.rows_per_layer) + r) * pitch;
    let ours = |l: u64, r: u64| (l * rows + r) * api_pitch;
    if !to_texture {
        copy(gpu, &temp, 0, api_pitch, rows);
    }
    for l in 0..layers {
        for r in 0..rows {
            if to_texture {
                copy_bytes(
                    gpu,
                    Stream::Main,
                    &raw,
                    theirs(l, r),
                    &temp,
                    ours(l, r),
                    row,
                );
            } else {
                copy_bytes(
                    gpu,
                    Stream::Main,
                    &temp,
                    ours(l, r),
                    &raw,
                    theirs(l, r),
                    row,
                );
            }
        }
    }
    if to_texture {
        copy(gpu, &temp, 0, api_pitch, rows);
    }
}

pub(crate) fn clear_buffer_impl(
    gpu: &mut WebGpu,
    buffer: &Buffer,
    offset: u64,
    size: u64,
    pattern: &[u8],
) {
    let Some(b) = buffer_of(gpu, buffer) else {
        return gpu.fail(GpuError::GONE);
    };
    if gpu.pass.is_some() {
        gpu.fail("clear_buffer inside a pass");
        return;
    }
    b.wrote();
    // The interface's patterns are 1, 2, 4, 8 or 16 bytes, and the range a whole number of them.
    if !matches!(pattern.len(), 1 | 2 | 4 | 8 | 16) || !size.is_multiple_of(pattern.len() as u64) {
        gpu.fail("clear_buffer with a pattern of another length or part of a pattern");
        return;
    }
    if !inside(offset, size, b.desc.size) {
        gpu.fail("clear_buffer past the buffer's end");
        return;
    }
    if size == 0 {
        return;
    }
    b.used_in.set(gpu.serial);
    let raw = b.raw.borrow().clone();
    let offset = b.base.get() + offset;
    let zero = pattern.iter().all(|b| *b == 0);
    if zero && offset.is_multiple_of(ALIGN) && size.is_multiple_of(ALIGN) {
        gpu.encoder().clear_buffer(&raw, offset, Some(size));
        return;
    }
    if !zero {
        gpu.record_slow_path(SlowPath::PatternClearCopied);
    }
    // One block of whole patterns, in the same place of its word as the range, copied over the
    // range. The range holds whole patterns and `PATTERN_BLOCK` is a multiple of every pattern
    // length and of 4, so every copy starts on a pattern and on the same place of a word.
    let block_size = size.min(PATTERN_BLOCK);
    let block: Vec<u8> = pattern
        .iter()
        .copied()
        .cycle()
        .take(block_size as usize)
        .collect();
    let at = word_place(offset);
    let (staging, base) = staging_at(gpu, at, &block);
    for (done, n) in pieces(size, PATTERN_BLOCK) {
        copy_bytes(
            gpu,
            Stream::Main,
            &staging,
            base + at,
            &raw,
            offset + done,
            n,
        );
    }
}

/// The pieces of at most `most` (above zero) that cover `0..total` in order, as (start, length).
pub(crate) fn pieces(total: u64, most: u64) -> impl Iterator<Item = (u64, u64)> {
    (0..total.div_ceil(most)).map(move |n| (n * most, most.min(total - n * most)))
}

fn map_target(gpu: &WebGpu, size: u64) -> wgpu::Buffer {
    gpu.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: size.max(ALIGN),
        usage: wgpu::BufferUsages::MAP_READ.union(wgpu::BufferUsages::COPY_DST),
        mapped_at_creation: false,
    })
}

fn readback(
    gpu: &mut WebGpu,
    buffer: wgpu::Buffer,
    packed: Option<Format>,
    skip: u64,
    row: u64,
    pitch: u64,
    rows: u64,
) -> Readback {
    let rb = HeldReadback(Rc::new(ReadbackObj {
        buffer: Some(buffer),
        host: Vec::new(),
        packed,
        answered: Arc::new(AtomicBool::new(false)),
        serial: gpu.serial,
        skip,
        row,
        pitch,
        rows,
    }));
    gpu.to_map.push(rb.clone());
    let number = gpu.id();
    gpu.objects.readbacks.insert(number, rb);
    Readback(number)
}

/// A read back the host answers at once.
pub(crate) fn host_readback(gpu: &mut WebGpu, bytes: Vec<u8>) -> Readback {
    let len = bytes.len() as u64;
    let rb = HeldReadback(Rc::new(ReadbackObj {
        buffer: None,
        host: bytes,
        packed: None,
        answered: Arc::new(AtomicBool::new(true)),
        serial: gpu.serial,
        skip: 0,
        row: len,
        pitch: len,
        rows: 1,
    }));
    let number = gpu.id();
    gpu.objects.readbacks.insert(number, rb);
    Readback(number)
}

pub(crate) fn read_back_impl(
    gpu: &mut WebGpu,
    src: &ReadSource<'_, WebGpu>,
) -> Result<Readback, GpuError> {
    if gpu.pass.is_some() {
        return Err(GpuError::Invalid("read backs are recorded outside a pass"));
    }
    match src {
        ReadSource::Buffer {
            buffer,
            offset,
            size,
        } => {
            let buffer = buffer_of(gpu, buffer).ok_or(GpuError::Invalid(GpuError::GONE))?;
            if !inside(*offset, *size, buffer.desc.size) {
                return Err(GpuError::Invalid("a read back past the buffer's end"));
            }
            // Whole words around the range, which stay inside the buffer's own words.
            let start = offset & !(ALIGN - 1);
            let words = (offset + size).next_multiple_of(ALIGN) - start;
            let target = map_target(gpu, words);
            buffer.used_in.set(gpu.serial);
            let raw = buffer.raw.borrow().clone();
            gpu.encoder()
                .copy_buffer_to_buffer(&raw, buffer.base.get() + start, &target, 0, words);
            Ok(readback(gpu, target, None, offset - start, *size, *size, 1))
        }
        ReadSource::Texture { region, extent } => {
            let texture =
                texture_of(gpu, region.texture).ok_or(GpuError::Invalid(GpuError::GONE))?;
            if texture.blocks.is_some() {
                return read_blocks(gpu, region, *extent).ok_or(GpuError::Invalid(
                    "a read back outside the texture's blocks",
                ));
            }
            let drawn = match aspect_as_colour(gpu, &texture, region, *extent) {
                Err(()) => return Err(GpuError::DeviceLost),
                Ok(drawn) => drawn,
            };
            let at;
            let region = match &drawn {
                Some(texture) => {
                    at = TextureRegion {
                        texture,
                        mip: 0,
                        layer: 0,
                        origin: Origin::default(),
                        stencil: false,
                    };
                    &at
                }
                None => region,
            };
            let t = match &drawn {
                Some(drawn) => {
                    forget_texture(gpu, drawn).ok_or(GpuError::Invalid(GpuError::GONE))?
                }
                None => texture,
            };
            let t = &*t;
            t.used_in.set(gpu.serial);
            let packed = packed::held(t.desc.format).map(|_| t.desc.format);
            if let Some(f) = packed {
                if !region
                    .origin
                    .x
                    .is_multiple_of(FORMAT_FACTS[f as usize].block.0)
                {
                    return Err(GpuError::Invalid(
                        "a read back of a two-pixel format starting inside a pair",
                    ));
                }
                gpu.record_slow_path(SlowPath::FormatConverted);
            }
            let (row, rows) = row_bytes(region_format(t, region), extent.width, extent.height);
            let pitch = row.next_multiple_of(u64::from(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT));
            let layers = u64::from(extent.depth_or_layers);
            let target = map_target(gpu, pitch * rows * layers);
            let raw = t.raw();
            let tex = texel_copy(
                &raw,
                t,
                region.mip,
                region.layer,
                region.origin,
                region.stencil,
            );
            gpu.encoder().copy_texture_to_buffer(
                tex,
                wgpu::TexelCopyBufferInfo {
                    buffer: &target,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(pitch as u32),
                        rows_per_image: Some(rows as u32),
                    },
                },
                extent3d(*extent, region_format(t, region)),
            );
            let rb = readback(gpu, target, packed, 0, row, pitch, rows * layers);
            Ok(rb)
        }
    }
}

/// Where the results of queries `first..first + count` lie in a resolve region, page by page.
///
/// Each part is (first result, first place, results) for one own page of `max` queries; its
/// results lie in order, from the next multiple of `PAGE_ALIGN` places after the part before.
pub(crate) fn query_parts(first: u32, count: u32, max: u32) -> Vec<(u32, u32, u32)> {
    let mut parts = Vec::new();
    let (mut i, mut place) = (first, 0);
    while i < first + count {
        let end = (i / max + 1).saturating_mul(max).min(first + count);
        parts.push((i - first, place, end - i));
        place = (place + end - i).next_multiple_of(PAGE_ALIGN);
        i = end;
    }
    parts
}

/// The places a resolve region of `parts` takes, one when it holds no result.
///
/// It takes the places up to the last result; a region is never empty.
pub(crate) fn query_places(parts: &[(u32, u32, u32)]) -> u32 {
    parts.last().map_or(1, |&(_, at, n)| at + n)
}

/// The place of query `i`'s result among `parts` ([`query_parts`] of `first`).
pub(crate) fn query_place(parts: &[(u32, u32, u32)], first: u32, i: u32, max: u32) -> u32 {
    let &(r, at, _) = &parts[(i / max - first / max) as usize];
    at + (i - first - r)
}

/// How a query set's spare slots lie in the region they resolve into.
///
/// First the spare slots of the last own page, from place 0; then each further page's `max`
/// slots, the first of them at the next multiple of `PAGE_ALIGN` places.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SpareLayout {
    /// The set's own pages; the last is page `own_pages - 1`.
    pub(crate) own_pages: usize,
    /// The own queries of the last own page, whose spare slots follow them.
    pub(crate) own_in_last: u32,
    /// The spare slots of the last own page.
    pub(crate) spares_last: u32,
    /// Slots of a further page.
    pub(crate) max: u32,
}

impl SpareLayout {
    /// The place of spare `slot` of `page` (the last own page or a further one).
    pub(crate) fn place(self, page: usize, slot: u32) -> u32 {
        if page + 1 == self.own_pages {
            slot - self.own_in_last
        } else {
            self.spares_last.next_multiple_of(PAGE_ALIGN)
                + (page - self.own_pages) as u32 * self.max
                + slot
        }
    }

    /// The places the spare slots of a set of `pages` pages in all take.
    pub(crate) fn places(self, pages: usize) -> u32 {
        self.spares_last.next_multiple_of(PAGE_ALIGN) + (pages - self.own_pages) as u32 * self.max
    }

    /// The resolves that fill the spare region of a set of `pages` pages.
    ///
    /// Each is (page, its slots, the place the first goes to). A last own page with no spare slot
    /// has none, as WebGPU resolves no query from a set's count on.
    pub(crate) fn resolves(self, pages: usize) -> Vec<(usize, Range<u32>, u32)> {
        let mut out = Vec::new();
        if self.spares_last > 0 {
            out.push((
                self.own_pages - 1,
                self.own_in_last..self.own_in_last + self.spares_last,
                0,
            ));
        }
        for page in self.own_pages..pages {
            out.push((page, 0..self.max, self.place(page, 0)));
        }
        out
    }
}

/// Resolves queries `first..first + count` into a region of the query ring, each own page's
/// part at a multiple of WebGPU's 256-byte resolve alignment; answers the ring's buffer and
/// the parts.
fn resolved(
    gpu: &mut WebGpu,
    set: &QuerySet,
    first: u32,
    count: u32,
) -> Result<(wgpu::Buffer, Vec<ResolvedPart>), GpuError> {
    let set = query_set_of(gpu, set).ok_or(GpuError::Invalid(GpuError::GONE))?;
    if gpu.pass.is_some() {
        return Err(GpuError::Invalid("query results are taken outside a pass"));
    }
    if first.checked_add(count).is_none_or(|end| end > set.count) {
        return Err(GpuError::Invalid("queries outside the set"));
    }
    let obj = &*set;
    let max = wgpu::QUERY_SET_MAX_QUERIES;
    let parts = query_parts(first, count, max);
    let places = query_places(&parts);
    // Queries carried across pass splits: (place, spare slot) pairs to add. The spare slots
    // resolve after the last own page's queries, then page by page.
    let last = obj.own_pages - 1;
    let own_in_last = obj.count - last as u32 * max;
    let spares = SpareLayout {
        own_pages: obj.own_pages,
        own_in_last,
        spares_last: obj.page(last).count() - own_in_last,
        max,
    };
    let pairs: Vec<u32> = obj
        .segments
        .borrow()
        .iter()
        .filter(|(i, _)| (first..first + count).contains(*i))
        .flat_map(|(&i, s)| {
            let parts = &parts;
            s.slots
                .iter()
                .enumerate()
                .flat_map(move |(k, &(page, slot))| {
                    // A query begun outside its own slot takes its first part's count in
                    // place of what its own slot holds (`REPLACE`, the word's top bit, which
                    // no place reaches).
                    let replace = if k == 0 && !s.own { REPLACE } else { 0 };
                    [
                        query_place(parts, first, i, max),
                        spares.place(page, slot) + replace,
                    ]
                })
        })
        .collect();
    let size = u64::from(places) * QUERY_BYTES;
    let (sums, at) = Ring::region(
        &mut gpu.query_ring,
        &gpu.device,
        size,
        QUERY_USAGE,
        &mut gpu.counters.query_rings,
    );
    for &(r, place, n) in &parts {
        let (page, slot) = (((first + r) / max) as usize, (first + r) % max);
        let raw = obj.page(page);
        gpu.encoder().resolve_query_set(
            &raw,
            slot..slot + n,
            &sums,
            at + u64::from(place) * QUERY_BYTES,
        );
    }
    if !pairs.is_empty() {
        let spare_count = spares.places(obj.pages.borrow().len());
        let (spare, spare_at) = staging_region(gpu, u64::from(spare_count) * QUERY_BYTES);
        let e = gpu.encoder();
        for (page, slots, place) in spares.resolves(obj.pages.borrow().len()) {
            e.resolve_query_set(
                &obj.page(page),
                slots,
                &spare,
                spare_at + u64::from(place) * QUERY_BYTES,
            );
        }
        add_segments(
            gpu,
            (&sums, at, size),
            (&spare, spare_at, u64::from(spare_count) * QUERY_BYTES),
            &pairs,
        );
    }
    let parts = parts
        .into_iter()
        .map(|(r, place, n)| (r, at + u64::from(place) * QUERY_BYTES, n))
        .collect();
    Ok((sums, parts))
}

/// Adds the counts of the resolved spare slots `pairs` names (place in `sums`, slot in
/// `spare`) into the resolved results; regions as (buffer, offset, size).
pub(crate) fn add_segments(
    gpu: &mut WebGpu,
    sums: (&wgpu::Buffer, u64, u64),
    spare: (&wgpu::Buffer, u64, u64),
    pairs: &[u32],
) {
    let bytes: Vec<u8> = pairs.iter().flat_map(|w| w.to_le_bytes()).collect();
    let (list, list_at) = staging(gpu, &bytes);
    let (pipeline, layout) = gpu.query_sum.get_or_insert_with(|| {
        let module = gpu
            .device
            .create_shader_module(wgpu::ShaderModuleDescriptor {
                label: None,
                source: wgpu::ShaderSource::Wgsl(query_sum_wgsl().into()),
            });
        let pipeline = gpu
            .device
            .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: None,
                layout: None,
                module: &module,
                entry_point: None,
                compilation_options: Default::default(),
                cache: None,
            });
        let layout = pipeline.get_bind_group_layout(0);
        (pipeline, layout)
    });
    let (pipeline, layout) = (pipeline.clone(), layout.clone());
    fn region((buffer, offset, size): (&wgpu::Buffer, u64, u64)) -> wgpu::BindingResource<'_> {
        wgpu::BindingResource::Buffer(wgpu::BufferBinding {
            buffer,
            offset,
            size: NonZeroU64::new(size),
        })
    }
    let group = gpu.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &layout,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: region(sums),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: region(spare),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: region((&list, list_at, bytes.len() as u64)),
            },
        ],
    });
    let mut cp = gpu
        .encoder()
        .begin_compute_pass(&wgpu::ComputePassDescriptor::default());
    cp.set_pipeline(&pipeline);
    cp.set_bind_group(0, &group, &[]);
    cp.dispatch_workgroups(1, 1, 1);
}

pub(crate) fn read_queries_impl(
    gpu: &mut WebGpu,
    set: &QuerySet,
    first: u32,
    count: u32,
) -> Result<Readback, GpuError> {
    let (sums, parts) = resolved(gpu, set, first, count)?;
    let size = u64::from(count) * QUERY_BYTES;
    let target = map_target(gpu, size);
    let e = gpu.encoder();
    for (r, at, n) in parts {
        e.copy_buffer_to_buffer(
            &sums,
            at,
            &target,
            u64::from(r) * QUERY_BYTES,
            u64::from(n) * QUERY_BYTES,
        );
    }
    Ok(readback(gpu, target, None, 0, size, size, 1))
}

pub(crate) fn resolve_queries_impl(
    gpu: &mut WebGpu,
    set: &QuerySet,
    first: u32,
    count: u32,
    dst: &Buffer,
    dst_offset: u64,
) -> Result<(), GpuError> {
    let dst = buffer_of(gpu, dst).ok_or(GpuError::Invalid(GpuError::GONE))?;
    if !dst_offset.is_multiple_of(QUERY_BYTES) {
        return Err(GpuError::Invalid(
            "query results go to multiples of 8 bytes",
        ));
    }
    if !inside(dst_offset, u64::from(count) * QUERY_BYTES, dst.desc.size) {
        return Err(GpuError::Invalid("query results past the buffer's end"));
    }
    let (sums, parts) = resolved(gpu, set, first, count)?;
    dst.wrote();
    dst.used_in.set(gpu.serial);
    let raw = dst.raw.borrow().clone();
    let to = dst.base.get() + dst_offset;
    let e = gpu.encoder();
    for (r, at, n) in parts {
        e.copy_buffer_to_buffer(
            &sums,
            at,
            &raw,
            to + u64::from(r) * QUERY_BYTES,
            u64::from(n) * QUERY_BYTES,
        );
    }
    Ok(())
}

/// As [`finish_read_impl`], into bytes another party holds: each row goes from the mapping, or from
/// its packed form, into them in one copy.
pub(crate) fn finish_read_into_impl(
    gpu: &mut WebGpu,
    readback: Readback,
    dst: HeldBytesMut<'_, impl VolatileBytesMut>,
) {
    let HeldBytesMut {
        bytes: held,
        memory_writer,
    } = dst;
    finish_read_by(gpu, readback, &mut |at, bytes| {
        // As into the caller's own bytes, a run past the end of `dst` is cut there.
        let Some(room) = held.len().checked_sub(at) else {
            return;
        };
        // At most the run's own length, so the count fits in `usize`.
        let n = (bytes.len() as u64).min(room) as usize;
        held.write_at(memory_writer, at, &bytes[..n]);
    });
}

/// As the interface leaves open, bytes of the read back past the end of `dst` are dropped.
pub(crate) fn finish_read_impl(gpu: &mut WebGpu, readback: Readback, dst: &mut [u8]) {
    finish_read_by(gpu, readback, &mut |at, bytes| {
        let to = dst.get_mut(at as usize..).unwrap_or_default();
        let n = bytes.len().min(to.len());
        to[..n].copy_from_slice(&bytes[..n]);
    });
}

/// Finishes a read back, each run of its bytes given to `write` with where it starts.
fn finish_read_by(gpu: &mut WebGpu, readback: Readback, write: &mut dyn FnMut(u64, &[u8])) {
    let Some(held) = gpu.objects.readbacks.remove(&readback.0) else {
        return gpu.fail(GpuError::GONE);
    };
    let o = &*held.0;
    // A converted texture's rows arrive in its held format and are packed into its blocks.
    let out_row = o.packed.map_or(o.row, |f| {
        packed::packed_bytes(f, o.row / u64::from(packed::held_bytes(f)))
    });
    let Some(buffer) = &o.buffer else {
        write(0, &o.host);
        return;
    };
    {
        // Mapped by the callback that makes the read back ready.
        let Ok(data) = buffer.slice(..).get_mapped_range() else {
            gpu.fail("finish_read of a read back that is not ready or failed");
            return;
        };
        let mut texels = Vec::new();
        for r in 0..o.rows {
            let from = (o.skip + r * o.pitch) as usize;
            let to = r * out_row;
            let row = &data[from..from + o.row as usize];
            match o.packed {
                Some(format) => {
                    texels.clear();
                    packed::pack(format, row, &mut texels);
                    write(to, &texels);
                }
                None => write(to, row),
            }
        }
    }
    buffer.unmap();
    buffer.destroy();
}

#[cfg(all(test, windows))]
mod tests {
    use windows::Win32::Graphics::Direct3D12::D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT;

    #[test]
    fn placement_alignment_is_direct3d_12s() {
        assert_eq!(
            super::DX12_PLACEMENT_ALIGNMENT,
            u64::from(D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT)
        );
    }
}

#[cfg(test)]
wcontainers_gpu_conformance::apart_by_field! { SpareBufferKey: size usage; }
#[cfg(test)]
wcontainers_gpu_conformance::apart_by_field! { SpareTextureKey: size levels samples dimension format usage; }
