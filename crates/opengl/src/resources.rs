//! Gallium's resources on the interface's buffers and textures, as the Gallium trait's `Resource`
//! kind, and the maps and writes that move bytes in and out of them (its `Mapping` kind). A
//! resource gives its back end object back when its last handle is dropped.

use std::cell::Cell;
use std::sync::Arc;

use wcontainers_gallium::{Mapped, PipeBox, ResourceTemplate, values::TextureTarget};
use wcontainers_gpu::{
    Gpu, Object, STORAGE_WORD, caps::Caps, caps::FormatUse, format::FORMAT_FACTS, format::Format,
    format::FormatKind, resource::BufferDesc, resource::BufferUsage, resource::CopyBufferTexture,
    resource::Extent, resource::MapIntent, resource::Origin, resource::ReadSource,
    resource::TextureDesc, resource::TextureDimension, resource::TextureRegion,
    resource::TextureUsage, resource::WriteMode,
};

use crate::guest::refuse;
use crate::pipe::*;
use crate::states::{Retired, retire};

/// What a resource holds on the back end.
pub enum Storage<B: Gpu> {
    Buffer(B::Buffer),
    Texture {
        texture: B::Texture,
        desc: TextureDesc,
    },
    /// A multisampled array texture, a 2D resource of this driver a layer: the host's multisampled
    /// textures are single layers.
    Layers(Vec<Arc<Resource<B>>>),
}

/// One resource: the template it was made from, and what holds it on the back end.
pub struct Resource<B: Gpu> {
    pub template: ResourceTemplate,
    pub storage: Storage<B>,
    retired: Retired<B>,
}

impl<B: Gpu> Drop for Resource<B> {
    /// The back end's object goes when the device is next used; a layered texture's layers go with
    /// their last handles.
    fn drop(&mut self) {
        match &self.storage {
            Storage::Buffer(buffer) => retire(&self.retired, Object::Buffer(buffer.clone())),
            Storage::Texture { texture, .. } => {
                retire(&self.retired, Object::Texture(texture.clone()));
            }
            Storage::Layers(_) => {}
        }
    }
}

impl<B: Gpu> Resource<B> {
    pub fn buffer(&self) -> Option<&B::Buffer> {
        match &self.storage {
            Storage::Buffer(buffer) => Some(buffer),
            Storage::Texture { .. } | Storage::Layers(_) => None,
        }
    }

    /// The texture, none for a buffer or a texture held a layer a resource ([`Resource::layer`]).
    pub fn texture(&self) -> Option<(&B::Texture, &TextureDesc)> {
        match &self.storage {
            Storage::Texture { texture, desc } => Some((texture, desc)),
            Storage::Buffer(_) | Storage::Layers(_) => None,
        }
    }

    /// The resources a layer of a texture held a layer a resource, empty for any other.
    pub fn layers(&self) -> &[Arc<Resource<B>>] {
        match &self.storage {
            Storage::Layers(layers) => layers,
            Storage::Buffer(_) | Storage::Texture { .. } => &[],
        }
    }

    /// The resource holding `layer` of this one and the layer's place in it: the layer's own
    /// resource at its layer 0 for a texture held a layer a resource, this one otherwise.
    pub fn layer(&self, layer: u32) -> (&Resource<B>, u32) {
        match self.layers().get(layer as usize) {
            Some(held) => (held, 0),
            None => (self, layer),
        }
    }

    /// The interface's format of the resource's Gallium format.
    pub fn format(&self) -> Option<Format> {
        crate::format::format(self.template.format.0)
    }
}

/// Every use a Gallium buffer may be put to: OpenGL binds any buffer any way.
/// Storage too, for vertex streams the vertex program fetches itself.
const BUFFER_USAGE: BufferUsage = BufferUsage::VERTEX
    .union(BufferUsage::INDEX)
    .union(BufferUsage::UNIFORM)
    .union(BufferUsage::STORAGE)
    .union(BufferUsage::INDIRECT)
    .union(BufferUsage::COPY_SRC)
    .union(BufferUsage::COPY_DST)
    .union(BufferUsage::READ_BACK);

/// The interface's texture of a Gallium template, if the interface holds its format and shape.
fn texture_desc(caps: &Caps, template: &ResourceTemplate) -> Option<TextureDesc> {
    let format = crate::format::format(template.format.0)?;
    let uses = caps.formats.uses[format as usize];
    let mut usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    if uses.contains(FormatUse::SAMPLE) {
        usage |= TextureUsage::SAMPLE;
    }
    if uses.intersects(FormatUse::RENDER | FormatUse::DEPTH_STENCIL) {
        usage |= TextureUsage::RENDER;
    }
    // OpenGL binds any colour texture as an image later (st/mesa names no image binding at
    // creation). Depth formats are never images, whatever their caps say.
    if uses.contains(FormatUse::STORAGE_WRITE)
        && !FORMAT_FACTS[format as usize].depth_stencil
        && template.nr_samples <= 1
    {
        usage |= TextureUsage::STORAGE;
    }
    let target = template.target.0;
    let (dimension, depth_or_layers) = if target == PIPE_TEXTURE_3D {
        (TextureDimension::D3, u32::from(template.depth0))
    } else {
        (TextureDimension::D2, u32::from(template.array_size))
    };
    Some(TextureDesc {
        dimension,
        format,
        width: template.width0,
        height: template.height0,
        depth_or_layers,
        mip_levels: u32::from(template.last_level) + 1,
        samples: u32::from(template.nr_samples).max(1),
        usage,
        cube: target == PIPE_TEXTURE_CUBE || target == PIPE_TEXTURE_CUBE_ARRAY,
        reinterpret: false,
    })
}

/// `pipe_screen::resource_create`: none where the back end or the interface cannot hold it.
pub fn create<B: Gpu>(
    backend: &mut B,
    caps: &Caps,
    retired: &Retired<B>,
    template: &ResourceTemplate,
) -> Option<Resource<B>> {
    let storage = if template.target.0 == PIPE_BUFFER {
        let usage = template.usage.0;
        let intent = if usage == PIPE_USAGE_STREAM || usage == PIPE_USAGE_DYNAMIC {
            MapIntent::Often
        } else {
            MapIntent::Rarely
        };
        let desc = BufferDesc {
            size: u64::from(template.width0.max(1)).next_multiple_of(STORAGE_WORD),
            usage: BUFFER_USAGE,
            intent,
        };
        match backend.create_buffer(&desc) {
            Ok(buffer) => Storage::Buffer(buffer),
            Err(error) => {
                eprintln!("{}: no buffer: {error:?}", screen_name());
                return None;
            }
        }
    } else if template.target.0 == PIPE_TEXTURE_2D_ARRAY && template.nr_samples > 1 {
        let layer = ResourceTemplate {
            target: TextureTarget(PIPE_TEXTURE_2D),
            array_size: 1,
            ..*template
        };
        let layers = (0..template.array_size)
            .map(|_| create(backend, caps, retired, &layer).map(Arc::new))
            .collect::<Option<Vec<_>>>()?;
        Storage::Layers(layers)
    } else {
        let desc = texture_desc(caps, template)?;
        match backend.create_texture(&desc) {
            Ok(texture) => Storage::Texture { texture, desc },
            Err(error) => {
                eprintln!("{}: no texture: {error:?}", screen_name());
                return None;
            }
        }
    };
    Some(Resource {
        template: *template,
        storage,
        retired: retired.clone(),
    })
}

fn screen_name() -> std::borrow::Cow<'static, str> {
    crate::screen::DRIVER_NAME.to_string_lossy()
}

/// Whether Gallium's map flags `usage` hold `flag` (whose C enum is signed on some hosts).
fn has(usage: u32, flag: pipe_map_flags) -> bool {
    usage & flag != 0
}

/// How a write treats the bytes already there, from Gallium's map flags.
pub fn write_mode(usage: u32) -> WriteMode {
    if has(usage, PIPE_MAP_DISCARD_WHOLE_RESOURCE) {
        WriteMode::Discard
    } else if has(usage, PIPE_MAP_UNSYNCHRONIZED) {
        WriteMode::NoOverwrite
    } else {
        WriteMode::Ordered
    }
}

/// One map: the resource, the box of one level mapped, and how its next write treats the bytes
/// already there. The bytes the caller sees are the trait's copy ([`Mapped::bytes`]).
pub struct Mapping<B: Gpu> {
    resource: Arc<Resource<B>>,
    level: u32,
    usage: u32,
    area: PipeBox,
    mode: Cell<WriteMode>,
}

impl<B: Gpu> Mapping<B> {
    /// Notes a write made, after which a map that discarded the resource keeps what it wrote.
    fn wrote(&self) {
        if self.mode.get() == WriteMode::Discard {
            self.mode.set(WriteMode::NoOverwrite);
        }
    }

    /// Whether its unmap writes the mapped bytes: mapped for writing, and not flushed by parts.
    pub fn unmap_writes(&self) -> bool {
        has(self.usage, PIPE_MAP_WRITE) && !has(self.usage, PIPE_MAP_FLUSH_EXPLICIT)
    }
}

/// A box's coordinates, which Gallium declares signed, as the interface's.
fn unsigned(value: impl TryInto<u32>) -> u32 {
    match value.try_into() {
        Ok(value) => value,
        Err(_) => refuse(format_args!("a negative coordinate or size of a box")),
    }
}

/// Gallium's block of a format: width and height in texels, and bytes, from the interface's facts
/// of the format of the same bits (Mesa's own table, `util_format_description`, is a helper the
/// Gallium trait does not offer: NEEDED, G4).
fn block(format: u32) -> (u32, u32, u32) {
    match crate::format::format(format) {
        Some(ours) => FORMAT_FACTS[ours as usize].block,
        None => refuse(format_args!(
            "the blocks of pipe_format {format}, which the interface has no format of (G4)"
        )),
    }
}

/// The rows of blocks of a box, and the bytes of one row.
fn box_layout(format: u32, area: &PipeBox) -> (u32, u32) {
    let (width, height, bytes) = block(format);
    (
        unsigned(area.height).div_ceil(height),
        unsigned(area.width).div_ceil(width) * bytes,
    )
}

/// The texels of one map or write: a level's region and its size.
fn region_of<'a, B: Gpu>(
    texture: &'a B::Texture,
    desc: &TextureDesc,
    level: u32,
    area: &PipeBox,
    stencil: bool,
) -> (TextureRegion<'a, B>, Extent) {
    let three_d = desc.dimension == TextureDimension::D3;
    let z = unsigned(area.z);
    (
        TextureRegion {
            texture,
            mip: level,
            layer: if three_d { 0 } else { z },
            origin: Origin {
                x: unsigned(area.x),
                y: unsigned(area.y),
                z: if three_d { z } else { 0 },
            },
            stencil,
        },
        Extent {
            width: unsigned(area.width),
            height: unsigned(area.height),
            depth_or_layers: unsigned(area.depth),
        },
    )
}

/// Bits of depth in the low part of a word of 24-bit depth and 8-bit stencil.
const DEPTH24_MASK: u32 = u32::MAX >> u8::BITS;
/// Where stencil starts in such a word.
const STENCIL_SHIFT: u32 = u32::BITS - u8::BITS;

/// For a format with both depth and stencil, its texel's bytes as Gallium lays it out.
fn depth_stencil_layout(format: Format) -> Option<usize> {
    match format {
        Format::Depth24PlusStencil8 => Some(size_of::<u32>()),
        Format::Depth32FloatStencil8 => Some(size_of::<u64>()),
        _ => None,
    }
}

/// Gallium's texels of a depth and stencil format from the two aspects as the interface reads
/// them (depth in four bytes, stencil in one).
fn join_depth_stencil(format: Format, depth: &[u8], stencil: &[u8], out: &mut [u8]) {
    let texel = depth_stencil_layout(format).unwrap_or(size_of::<u32>());
    for ((out, depth), &stencil) in out
        .chunks_exact_mut(texel)
        .zip(depth.as_chunks::<{ size_of::<u32>() }>().0)
        .zip(stencil)
    {
        let depth = u32::from_le_bytes(*depth);
        if format == Format::Depth24PlusStencil8 {
            let word = depth & DEPTH24_MASK | u32::from(stencil) << STENCIL_SHIFT;
            out.copy_from_slice(&word.to_le_bytes());
        } else {
            let (d, s) = out.split_at_mut(size_of::<u32>());
            d.copy_from_slice(&depth.to_le_bytes());
            s.fill(0);
            s[0] = stencil;
        }
    }
}

/// The two aspects of Gallium's texels of a depth and stencil format, as the interface writes
/// them.
fn split_depth_stencil(format: Format, texels: &[u8]) -> (Vec<u8>, Vec<u8>) {
    let texel = depth_stencil_layout(format).unwrap_or(size_of::<u32>());
    let count = texels.len() / texel;
    let mut depth = Vec::with_capacity(count * size_of::<u32>());
    let mut stencil = Vec::with_capacity(count);
    for t in texels.chunks_exact(texel) {
        let word = u32::from_le_bytes(t[..size_of::<u32>()].try_into().unwrap_or_default());
        if format == Format::Depth24PlusStencil8 {
            depth.extend_from_slice(&(word & DEPTH24_MASK).to_le_bytes());
            stencil.push(word.to_le_bytes()[size_of::<u32>() - 1]);
        } else {
            depth.extend_from_slice(&word.to_le_bytes());
            stencil.push(t[size_of::<u32>()]);
        }
    }
    (depth, stencil)
}

/// Reads the mapped box of a resource back into `out` (`PIPE_MAP_READ`), outside any pass.
fn read_mapped<B: Gpu>(backend: &mut B, mapping: &Mapping<B>, out: &mut [u8]) -> Result<(), ()> {
    let resource = &mapping.resource;
    let area = &mapping.area;
    if let Some(buffer) = resource.buffer() {
        // Read backs move whole words: the words around the range, then the range from them.
        let offset = u64::from(unsigned(area.x));
        let size = out.len() as u64;
        let start = offset - offset % STORAGE_WORD;
        let end = (offset + size).next_multiple_of(STORAGE_WORD);
        let mut words = vec![0u8; usize::try_from(end - start).map_err(|_| ())?];
        backend
            .read_back_now(
                &ReadSource::Buffer {
                    buffer,
                    offset: start,
                    size: end - start,
                },
                &mut words,
            )
            .map_err(|_| ())?;
        let from = usize::try_from(offset - start).map_err(|_| ())?;
        out.copy_from_slice(&words[from..from + out.len()]);
        return Ok(());
    }
    let Some((texture, desc)) = resource.texture() else {
        return Err(());
    };
    let level = mapping.level;
    let mut read = |stencil: bool, out: &mut [u8]| {
        let (region, extent) = region_of::<B>(texture, desc, level, area, stencil);
        backend
            .read_back_now(&ReadSource::Texture { region, extent }, out)
            .map_err(|_| ())
    };
    match depth_stencil_layout(desc.format) {
        Some(texel) => {
            let texels = out.len() / texel;
            let mut depth = vec![0u8; texels * size_of::<u32>()];
            let mut stencil = vec![0u8; texels];
            read(false, &mut depth)?;
            read(true, &mut stencil)?;
            join_depth_stencil(desc.format, &depth, &stencil, out);
            Ok(())
        }
        None => read(
            FORMAT_FACTS[desc.format as usize].kind == FormatKind::Stencil,
            out,
        ),
    }
}

/// `pipe_context::buffer_map` and the transfer helper's `transfer_map` (a single-sampled texture;
/// the helper maps a multisampled one through one): the bytes of one box of a level, read back
/// first where the map reads. The caller has closed its open pass where it reads.
pub fn map<B: Gpu>(
    backend: &mut B,
    resource: &Arc<Resource<B>>,
    level: u32,
    usage: u32,
    area: &PipeBox,
) -> Option<Mapped<Mapping<B>>> {
    let (size, stride, layer_stride) = if resource.buffer().is_some() {
        (usize::try_from(unsigned(area.width)).ok()?, 0, 0)
    } else {
        resource.texture()?;
        let (rows, stride) = box_layout(resource.template.format.0, area);
        let layer_stride = u64::from(rows) * u64::from(stride);
        let size = layer_stride * u64::from(unsigned(area.depth));
        (usize::try_from(size).ok()?, stride, layer_stride)
    };
    let mapping = Mapping {
        resource: Arc::clone(resource),
        level,
        usage,
        area: *area,
        mode: Cell::new(write_mode(usage)),
    };
    let mut bytes = vec![0u8; size];
    if has(usage, PIPE_MAP_READ) && read_mapped(backend, &mapping, &mut bytes).is_err() {
        return None;
    }
    Some(Mapped {
        mapping,
        bytes,
        stride,
        layer_stride,
    })
}

/// Writes the bytes of `part` (relative to the map) of a map, from `written`, the whole map's
/// bytes as the caller left them (`transfer_flush_region`, and the unmap of the whole box).
pub fn write_mapped<B: Gpu>(
    backend: &mut B,
    retired: &Retired<B>,
    mapping: &Mapping<B>,
    written: &[u8],
    part: &PipeBox,
) {
    let resource = &mapping.resource;
    let mode = mapping.mode.get();
    if let Some(buffer) = resource.buffer() {
        let start = unsigned(part.x) as usize;
        let Some(data) = written.get(start..start + unsigned(part.width) as usize) else {
            refuse(format_args!("a flushed range past its map"));
        };
        let at = u64::from(unsigned(mapping.area.x)) + start as u64;
        backend.write_buffer(buffer, at, data, mode);
        mapping.wrote();
        return;
    }
    if resource.texture().is_none() {
        return;
    }
    // The part of the map flushed, written now (the transfer helper copies a multisampled
    // texture's single-sampled map into it before unmapping that).
    let format = resource.template.format.0;
    let mapped = mapping.area;
    let (width, height, bytes) = block(format);
    let (rows, stride) = box_layout(format, &mapped);
    let start = unsigned(part.z) as usize * rows as usize * stride as usize
        + (unsigned(part.y) / height) as usize * stride as usize
        + (unsigned(part.x) / width * bytes) as usize;
    let Some(data) = written.get(start..) else {
        refuse(format_args!("a flushed box past its map"));
    };
    let at = PipeBox {
        x: mapped.x + part.x,
        y: mapped.y + part.y,
        z: mapped.z + part.z,
        ..*part
    };
    write_texels(
        backend,
        retired,
        resource,
        mapping.level,
        &at,
        data,
        stride,
        rows,
        mode,
    );
    mapping.wrote();
}

/// Writes texels laid out as Gallium lays them into one box of a level. The caller has closed its
/// open pass (a target's clears wait in the pass tracker for its next pass, which must come
/// first).
#[allow(
    clippy::too_many_arguments,
    reason = "one write of Gallium's, unpacked"
)]
pub fn write_texels<B: Gpu>(
    backend: &mut B,
    retired: &Retired<B>,
    resource: &Resource<B>,
    level: u32,
    area: &PipeBox,
    data: &[u8],
    row_pitch: u32,
    rows_per_layer: u32,
    mode: WriteMode,
) {
    let Some((texture, desc)) = resource.texture() else {
        return;
    };
    let mut write = |stencil: bool, data: &[u8], row_pitch: u32, mode: WriteMode| {
        let (region, extent) = region_of::<B>(texture, desc, level, area, stencil);
        write_aspect(
            backend,
            retired,
            desc,
            &region,
            extent,
            data,
            row_pitch,
            rows_per_layer,
            mode,
        );
    };
    if let Some(texel) = depth_stencil_layout(desc.format) {
        let (depth, stencil) = split_depth_stencil(desc.format, data);
        let ratio = (texel / size_of::<u32>()) as u32;
        write(false, &depth, row_pitch / ratio, mode);
        let stencil_mode = if mode == WriteMode::Discard {
            WriteMode::NoOverwrite
        } else {
            mode
        };
        write(true, &stencil, row_pitch / texel as u32, stencil_mode);
        return;
    }
    write(
        FORMAT_FACTS[desc.format as usize].kind == FormatKind::Stencil,
        data,
        row_pitch,
        mode,
    );
}

/// Writes one aspect's texels into a region. Part of a level of depth or stencil goes through a
/// buffer and the interface's copy from it, which makes every region of those aspects (WebGPU
/// writes them only whole, and draws such copies).
#[allow(
    clippy::too_many_arguments,
    reason = "one write of Gallium's, unpacked"
)]
fn write_aspect<B: Gpu>(
    backend: &mut B,
    retired: &Retired<B>,
    desc: &TextureDesc,
    region: &TextureRegion<'_, B>,
    extent: Extent,
    data: &[u8],
    row_pitch: u32,
    rows_per_layer: u32,
    mode: WriteMode,
) {
    let whole = region.origin.x == 0
        && region.origin.y == 0
        && extent.width == (desc.width >> region.mip).max(1)
        && extent.height == (desc.height >> region.mip).max(1);
    let aspect = region.stencil
        || matches!(
            FORMAT_FACTS[desc.format as usize].kind,
            FormatKind::Depth | FormatKind::DepthStencil | FormatKind::Stencil
        );
    if whole || !aspect {
        backend.write_texture(region, extent, data, row_pitch, rows_per_layer, mode);
        return;
    }
    let mut words = data.to_vec();
    words.resize(data.len().next_multiple_of(STORAGE_WORD as usize), 0);
    let staged = match backend.create_buffer(&BufferDesc {
        size: words.len() as u64,
        usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
        intent: MapIntent::Rarely,
    }) {
        Ok(staged) => staged,
        Err(error) => refuse(format_args!(
            "the buffer part of a depth or stencil level is written from: {error:?}"
        )),
    };
    backend.write_buffer(&staged, 0, &words, WriteMode::Discard);
    backend.copy_buffer_to_texture(
        &CopyBufferTexture {
            buffer: &staged,
            offset: 0,
            row_pitch,
            rows_per_layer,
        },
        region,
        extent,
    );
    retire(retired, Object::Buffer(staged));
}

/// `pipe_context::texture_subdata` of a single-sampled texture, from the caller's bytes at its
/// pitches (0: tightly packed). A multisampled one went through Mesa's default, which writes by
/// the transfer helper's maps: that helper is not offered by the Gallium trait (G4), so it is
/// refused by name.
#[allow(clippy::too_many_arguments, reason = "Gallium's signature")]
pub fn subdata<B: Gpu>(
    backend: &mut B,
    retired: &Retired<B>,
    resource: &Resource<B>,
    level: u32,
    usage: u32,
    area: &PipeBox,
    data: &[u8],
    stride: u32,
    layer_stride: u64,
) {
    if resource.template.nr_samples > 1 {
        refuse(format_args!(
            "texture_subdata of a multisampled texture: Mesa's u_default_texture_subdata (G4)"
        ));
    }
    let (rows, row) = box_layout(resource.template.format.0, area);
    let stride = if stride == 0 { row } else { stride };
    let rows_per_layer = if layer_stride == 0 {
        rows
    } else {
        u32::try_from(layer_stride / u64::from(stride)).unwrap_or(u32::MAX)
    };
    let layers = unsigned(area.depth) as usize;
    let size = (rows_per_layer as usize * layers.saturating_sub(1) + rows as usize)
        .saturating_sub(1)
        * stride as usize
        + row as usize;
    let Some(data) = data.get(..size) else {
        refuse(format_args!(
            "texture_subdata of {} bytes, fewer than its box at its pitches ({size})",
            data.len()
        ));
    };
    write_texels(
        backend,
        retired,
        resource,
        level,
        area,
        data,
        stride,
        rows_per_layer,
        write_mode(usage),
    );
}

/// Copies `extent` texels from one region into another whose texels are as large, their bits unchanged: by one copy where
/// their formats are one but for sRGB, or either is of depth or of blocks (which `Gpu::copy_texture` copies to and from
/// theirs), else through a buffer, as the interface copies between no others.
pub fn copy_bits<B: Gpu>(
    backend: &mut B,
    (from, from_format): (&TextureRegion<'_, B>, Format),
    (to, to_format): (&TextureRegion<'_, B>, Format),
    extent: Extent,
) -> Result<(), String> {
    let facts = [from_format, to_format].map(|f| &FORMAT_FACTS[f as usize]);
    let own = facts.iter().any(|f| f.depth_stencil || f.block.0 > 1);
    if own || facts[0].linear == facts[1].linear {
        backend.copy_texture(from, to, extent);
        return Ok(());
    }
    let row_pitch = extent.width * facts[0].block.2;
    let rows = extent.height * extent.depth_or_layers;
    let buffer = backend
        .create_buffer(&BufferDesc {
            size: (u64::from(row_pitch) * u64::from(rows)).next_multiple_of(STORAGE_WORD),
            usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .map_err(|e| format!("a buffer between two formats: {e:?}"))?;
    let held = CopyBufferTexture {
        buffer: &buffer,
        offset: 0,
        row_pitch,
        rows_per_layer: extent.height,
    };
    backend.copy_texture_to_buffer(from, &held, extent);
    backend.copy_buffer_to_texture(&held, to, extent);
    backend.destroy(Object::Buffer(buffer));
    Ok(())
}

/// `pipe_context::resource_copy_region`: the box `area` of level `src_level` of `src` copied to level
/// `dst_level` of `dst` at `at` (x, y, z), bytes unchanged; between buffers `area`'s x and width and `at`'s
/// x are bytes. A texture held a layer a resource is copied a layer at a time, each between the layers'
/// own resources; a copy between a buffer and a texture is refused by name, as Gallium has none.
#[allow(clippy::too_many_arguments, reason = "Gallium's signature")]
pub fn copy_region<B: Gpu>(
    backend: &mut B,
    dst: &Resource<B>,
    dst_level: u32,
    at: [u32; 3],
    src: &Resource<B>,
    src_level: u32,
    area: &PipeBox,
) {
    let (x, y, z, depth) = (
        unsigned(area.x),
        unsigned(area.y),
        unsigned(area.z),
        unsigned(area.depth),
    );
    if !src.layers().is_empty() || !dst.layers().is_empty() {
        for i in 0..depth {
            let (from, from_z) = src.layer(z + i);
            let (to, to_z) = dst.layer(at[2] + i);
            let one = PipeBox {
                z: from_z as i16,
                depth: 1,
                ..*area
            };
            copy_region(
                backend,
                to,
                dst_level,
                [at[0], at[1], to_z],
                from,
                src_level,
                &one,
            );
        }
        return;
    }
    match (src.buffer(), dst.buffer(), src.texture(), dst.texture()) {
        (Some(from), Some(to), _, _) => backend.copy_buffer(
            from,
            u64::from(x),
            to,
            u64::from(at[0]),
            u64::from(unsigned(area.width)),
        ),
        (_, _, Some((from, from_desc)), Some((to, to_desc))) => {
            let corner = |texture, desc: &TextureDesc, mip, [x, y, z]: [u32; 3]| {
                let three_d = desc.dimension == TextureDimension::D3;
                TextureRegion {
                    texture,
                    mip,
                    layer: if three_d { 0 } else { z },
                    origin: Origin {
                        x,
                        y,
                        z: if three_d { z } else { 0 },
                    },
                    stencil: false,
                }
            };
            let copied = copy_bits(
                backend,
                (
                    &corner(from, from_desc, src_level, [x, y, z]),
                    from_desc.format,
                ),
                (&corner(to, to_desc, dst_level, at), to_desc.format),
                Extent {
                    width: unsigned(area.width),
                    height: unsigned(area.height),
                    depth_or_layers: depth,
                },
            );
            if let Err(why) = copied {
                refuse(format_args!("{why}"));
            }
        }
        _ => refuse(format_args!("a copy between a buffer and a texture")),
    }
}

/// The resource a map is of.
impl<B: Gpu> Mapping<B> {
    pub fn resource(&self) -> &Arc<Resource<B>> {
        &self.resource
    }

    /// The whole box mapped, relative to the map.
    pub fn whole(&self) -> PipeBox {
        PipeBox {
            x: 0,
            y: 0,
            z: 0,
            ..self.area
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Mutex;

    use wcontainers_gallium::values::{Format as PipeFormat, ResourceUsage};
    use wcontainers_gpu::{StandaloneGpu, resource::ReadSource};
    use wcontainers_gpu_recording::{Recorder, RecorderConfig};

    use super::*;

    /// The bytes of a texel of test texture `mark`: its mark and level, layer (or depth), x and y.
    pub(crate) fn texel(mark: u32, level: u32, layer: u32, x: u32, y: u32) -> [u8; 4] {
        [mark * 16 + level, layer, x, y].map(|v| v as u8 + 1)
    }

    fn template(target: u32, size: [u32; 3], levels: u8) -> ResourceTemplate {
        template_of(target, size, levels, PIPE_FORMAT_R8G8B8A8_UINT)
    }

    /// The template of a resource of `format`, `size` texels (the depth or the layers last) and `levels`.
    pub(crate) fn template_of(
        target: u32,
        size: [u32; 3],
        levels: u8,
        format: u32,
    ) -> ResourceTemplate {
        let three_d = target == PIPE_TEXTURE_3D;
        ResourceTemplate {
            width0: size[0],
            height0: size[1],
            depth0: if three_d { size[2] as u16 } else { 1 },
            array_size: if three_d { 1 } else { size[2] as u16 },
            format: PipeFormat(format),
            target: TextureTarget(target),
            last_level: levels - 1,
            nr_samples: 0,
            nr_storage_samples: 0,
            nr_sparse_levels: 0,
            compression_rate: 0,
            usage: ResourceUsage(PIPE_USAGE_DEFAULT),
            bind: 0,
            flags: 0,
        }
    }

    /// A recording device and the list its resources give their objects back to.
    pub(crate) struct Device {
        pub(crate) backend: Recorder,
        pub(crate) retired: Retired<Recorder>,
    }

    impl Device {
        pub(crate) fn new() -> Self {
            Device {
                backend: <Recorder as StandaloneGpu>::new(RecorderConfig { caps: None })
                    .expect("a recorder"),
                retired: Arc::new(Mutex::new(Vec::new())),
            }
        }

        /// A texture of `size` whose every level and layer holds [`texel`]s of `mark`.
        pub(crate) fn texture(
            &mut self,
            mark: u32,
            target: u32,
            size: [u32; 3],
            levels: u8,
        ) -> Resource<Recorder> {
            let caps = self.backend.caps().clone();
            let made = create(
                &mut self.backend,
                &caps,
                &self.retired,
                &template(target, size, levels),
            )
            .expect("a texture");
            let (texture, desc) = made.texture().expect("a texture");
            let three_d = desc.dimension == TextureDimension::D3;
            for level in 0..u32::from(levels) {
                let depth = if three_d { size[2] >> level } else { size[2] };
                let [w, h, d] = [size[0] >> level, size[1] >> level, depth];
                let mut bytes = Vec::new();
                for layer in 0..d {
                    for y in 0..h {
                        for x in 0..w {
                            bytes.extend(texel(mark, level, layer, x, y));
                        }
                    }
                }
                self.backend.write_texture(
                    &TextureRegion {
                        texture,
                        mip: level,
                        layer: 0,
                        origin: Origin::default(),
                        stencil: false,
                    },
                    Extent {
                        width: w,
                        height: h,
                        depth_or_layers: d,
                    },
                    &bytes,
                    w * 4,
                    h,
                    WriteMode::Ordered,
                );
            }
            made
        }

        /// A buffer of 64 bytes holding `bytes`.
        pub(crate) fn buffer(&mut self, bytes: &[u8; 64]) -> Resource<Recorder> {
            let caps = self.backend.caps().clone();
            let made = create(
                &mut self.backend,
                &caps,
                &self.retired,
                &template(PIPE_BUFFER, [64, 1, 1], 1),
            )
            .expect("a buffer");
            let buffer = made.buffer().expect("a buffer");
            self.backend
                .write_buffer(buffer, 0, bytes, WriteMode::Ordered);
            made
        }
    }

    fn read(backend: &mut Recorder, source: &ReadSource<'_, Recorder>, size: usize) -> Vec<u8> {
        let readback = backend.read_back(source).expect("a read back");
        backend.wait_read(&readback);
        let mut out = vec![0; size];
        backend.finish_read(readback, &mut out);
        out
    }

    /// Level `level` of `resource`, `size` texels by layer (or depth).
    pub(crate) fn texels(
        backend: &mut Recorder,
        resource: &Resource<Recorder>,
        level: u32,
        size: [u32; 3],
    ) -> Vec<u8> {
        let (texture, _) = resource.texture().expect("a texture");
        let extent = Extent {
            width: size[0],
            height: size[1],
            depth_or_layers: size[2],
        };
        let region = TextureRegion {
            texture,
            mip: level,
            layer: 0,
            origin: Origin::default(),
            stencil: false,
        };
        let bytes = (size[0] * size[1] * size[2] * 4) as usize;
        read(backend, &ReadSource::Texture { region, extent }, bytes)
    }

    /// The 64 bytes of a buffer.
    pub(crate) fn bytes(backend: &mut Recorder, resource: &Resource<Recorder>) -> Vec<u8> {
        let buffer = resource.buffer().expect("a buffer");
        let source = ReadSource::Buffer {
            buffer,
            offset: 0,
            size: 64,
        };
        read(backend, &source, 64)
    }

    /// What level `level` (of `size`) of texture 0 holds after a copy of the box `area` (x, y, z, width,
    /// height, depth) of level `from_level` of texture 1 to `at`.
    pub(crate) fn copied(
        level: u32,
        size: [u32; 3],
        from_level: u32,
        area: [u32; 6],
        at: [u32; 3],
    ) -> Vec<u8> {
        let inside = |c: u32, start: u32, extent: u32| c >= start && c < start + extent;
        let mut want = Vec::new();
        for layer in 0..size[2] {
            for y in 0..size[1] {
                for x in 0..size[0] {
                    let moved = inside(x, at[0], area[3])
                        && inside(y, at[1], area[4])
                        && inside(layer, at[2], area[5]);
                    want.extend(if moved {
                        let (fx, fy) = (x - at[0] + area[0], y - at[1] + area[1]);
                        texel(1, from_level, layer - at[2] + area[2], fx, fy)
                    } else {
                        texel(0, level, layer, x, y)
                    });
                }
            }
        }
        want
    }

    /// Gallium's box of `area` (x, y, z, width, height, depth).
    pub(crate) fn pipe_box(area: [u32; 6]) -> PipeBox {
        PipeBox {
            x: area[0] as i32,
            y: area[1] as i32,
            z: area[2] as i16,
            width: area[3] as i32,
            height: area[4] as i32,
            depth: area[5] as i16,
        }
    }

    /// The bytes of a buffer after a copy of `width` bytes from `x` of `from` to `at` of one holding 200s.
    pub(crate) fn copied_bytes(from: &[u8; 64], x: usize, width: usize, at: usize) -> Vec<u8> {
        let mut want = vec![200; 64];
        want[at..at + width].copy_from_slice(&from[x..x + width]);
        want
    }

    /// The source bytes of the buffer tests: each its own place.
    pub(crate) fn numbered() -> [u8; 64] {
        core::array::from_fn(|i| i as u8)
    }

    /// A box of a level of an array texture lands at a corner of another level of a 3D texture, layers
    /// becoming depths, every other texel kept.
    #[test]
    fn a_box_of_an_array_level_is_copied_to_a_corner_of_a_3d_level() {
        let mut device = Device::new();
        let src = device.texture(1, PIPE_TEXTURE_2D_ARRAY, [8, 8, 4], 2);
        let dst = device.texture(0, PIPE_TEXTURE_3D, [16, 16, 8], 2);
        let area = [1, 2, 1, 2, 1, 2];
        let at = [3, 4, 2];
        copy_region(&mut device.backend, &dst, 1, at, &src, 1, &pipe_box(area));
        let b = &mut device.backend;
        assert_eq!(
            texels(b, &dst, 1, [8, 8, 4]),
            copied(1, [8, 8, 4], 1, area, at)
        );
        let untouched = copied(0, [16, 16, 8], 0, [0; 6], [0; 3]);
        assert_eq!(texels(b, &dst, 0, [16, 16, 8]), untouched);
    }

    /// A box of a 3D level lands in layers of an array level: depths become layers.
    #[test]
    fn a_box_of_a_3d_level_is_copied_into_layers_of_an_array_level() {
        let mut device = Device::new();
        let src = device.texture(1, PIPE_TEXTURE_3D, [8, 8, 8], 1);
        let dst = device.texture(0, PIPE_TEXTURE_2D_ARRAY, [8, 8, 4], 2);
        let area = [2, 3, 4, 3, 2, 2];
        let at = [4, 1, 1];
        copy_region(&mut device.backend, &dst, 0, at, &src, 0, &pipe_box(area));
        let got = texels(&mut device.backend, &dst, 0, [8, 8, 4]);
        assert_eq!(got, copied(0, [8, 8, 4], 0, area, at));
    }

    /// Between buffers the box's x and width and the place's x are bytes.
    #[test]
    fn a_range_of_a_buffer_is_copied_into_another_at_its_place() {
        let mut device = Device::new();
        let src = device.buffer(&numbered());
        let dst = device.buffer(&[200; 64]);
        let area = pipe_box([5, 0, 0, 7, 1, 1]);
        copy_region(&mut device.backend, &dst, 0, [9, 0, 0], &src, 0, &area);
        let got = bytes(&mut device.backend, &dst);
        assert_eq!(got, copied_bytes(&numbered(), 5, 7, 9));
    }

    /// A resource held a layer a resource (a multisampled array's) is copied a layer at a time between
    /// the layers' own resources, the box's depth counting layers on both sides.
    #[test]
    fn layers_held_as_resources_are_copied_layer_by_layer() {
        let mut device = Device::new();
        let layered = |device: &mut Device, mark: u32| Resource {
            template: template(PIPE_TEXTURE_2D_ARRAY, [4, 4, 4], 1),
            storage: Storage::Layers(
                (0..4)
                    .map(|_| Arc::new(device.texture(mark, PIPE_TEXTURE_2D, [4, 4, 1], 1)))
                    .collect(),
            ),
            retired: device.retired.clone(),
        };
        let src = layered(&mut device, 1);
        let dst = layered(&mut device, 0);
        // Each source layer's texel (0, 0) holds its number.
        for (n, layer) in src.layers().iter().enumerate() {
            let (texture, _) = layer.texture().expect("a texture");
            let region = TextureRegion {
                texture,
                mip: 0,
                layer: 0,
                origin: Origin::default(),
                stencil: false,
            };
            let one = Extent {
                width: 1,
                height: 1,
                depth_or_layers: 1,
            };
            let marked = [100 + n as u8; 4];
            device
                .backend
                .write_texture(&region, one, &marked, 4, 1, WriteMode::Ordered);
        }
        let area = pipe_box([0, 0, 2, 2, 1, 2]);
        copy_region(&mut device.backend, &dst, 0, [1, 2, 1], &src, 0, &area);
        for (n, layer) in dst.layers().iter().enumerate() {
            let got = texels(&mut device.backend, layer, 0, [4, 4, 1]);
            let mut want = copied(0, [4, 4, 1], 0, [0; 6], [0; 3]);
            if n == 1 || n == 2 {
                // Texel (1, 2) takes the source layer n + 1's texel (0, 0), texel (2, 2) its (1, 0).
                let at = |x: usize, y: usize| (y * 4 + x) * 4;
                want[at(1, 2)..at(2, 2)].copy_from_slice(&[101 + n as u8; 4]);
                want[at(2, 2)..at(3, 2)].copy_from_slice(&texel(1, 0, 0, 1, 0));
            }
            assert_eq!(got, want, "layer {n}");
        }
    }

    /// A write waits for the work before it, unless its map says that nothing reads the bytes it writes; one that gives up the
    /// whole resource does so once, and what is written after it is kept.
    #[test]
    fn a_map_says_how_its_writes_treat_what_is_there() {
        let (whole, free) = (PIPE_MAP_DISCARD_WHOLE_RESOURCE, PIPE_MAP_UNSYNCHRONIZED);
        for (usage, mode, next) in [
            (PIPE_MAP_WRITE, WriteMode::Ordered, WriteMode::Ordered),
            (
                PIPE_MAP_WRITE | PIPE_MAP_DISCARD_RANGE,
                WriteMode::Ordered,
                WriteMode::Ordered,
            ),
            (
                PIPE_MAP_WRITE | free,
                WriteMode::NoOverwrite,
                WriteMode::NoOverwrite,
            ),
            (
                PIPE_MAP_WRITE | whole,
                WriteMode::Discard,
                WriteMode::NoOverwrite,
            ),
            (
                PIPE_MAP_WRITE | whole | free,
                WriteMode::Discard,
                WriteMode::NoOverwrite,
            ),
        ] {
            assert_eq!(write_mode(usage), mode, "{usage:#x}");
            let mut device = Device::new();
            let map = |usage| Mapping {
                resource: Arc::new(device.texture(0, PIPE_TEXTURE_2D, [4, 4, 1], 1)),
                level: 0,
                usage,
                area: pipe_box([1, 2, 0, 2, 1, 1]),
                mode: Cell::new(mode),
            };
            let mut map = map;
            let mapped = map(usage);
            mapped.wrote();
            assert_eq!(mapped.mode.get(), next, "{usage:#x}");
            assert!(mapped.unmap_writes());
            assert!(!map(usage | PIPE_MAP_FLUSH_EXPLICIT).unmap_writes());
            assert!(!map(PIPE_MAP_READ).unmap_writes());
            let whole = mapped.whole();
            let place = (whole.x, whole.y, whole.z);
            assert_eq!((place, whole.width, whole.height), ((0, 0, 0), 2, 1));
        }
    }

    /// Texels are taken from the caller's bytes at the pitches it names, or packed where it names none, layer after layer, and
    /// the last row needs no bytes past its own; fewer are refused.
    #[test]
    fn texels_are_taken_at_the_pitches_named() {
        let mut device = Device::new();
        let (retired, target) = (Arc::clone(&device.retired), PIPE_TEXTURE_2D_ARRAY);
        // A box of 2 by 3 texels of layers 1 and 2, from (1, 0).
        let area = pipe_box([1, 0, 1, 2, 3, 2]);
        for (stride, layer_stride, row, rows) in
            [(0, 0, 8, 3), (12, 0, 12, 3), (12, 60, 12, 5), (8, 32, 8, 4)]
        {
            let to = device.texture(0, target, [4, 4, 4], 1);
            let size = (rows + 2) * row + 8;
            let bytes: Vec<u8> = (0..size).map(|n| n as u8 + 1).collect();
            let backend = &mut device.backend;
            let write = |backend: &mut Recorder, bytes: &[u8]| {
                let usage = PIPE_MAP_WRITE;
                subdata(
                    backend,
                    &retired,
                    &to,
                    0,
                    usage,
                    &area,
                    bytes,
                    stride,
                    layer_stride,
                );
            };
            write(backend, &bytes);
            for layer in 0..2usize {
                let region = TextureRegion {
                    texture: to.texture().expect("a texture").0,
                    mip: 0,
                    layer: layer as u32 + 1,
                    origin: Origin { x: 1, y: 0, z: 0 },
                    stencil: false,
                };
                let extent = Extent {
                    width: 2,
                    height: 3,
                    depth_or_layers: 1,
                };
                let got = read(backend, &ReadSource::Texture { region, extent }, 24);
                let taken = (0..3).flat_map(|y| {
                    let at = (layer * rows + y) * row;
                    bytes[at..at + 8].to_vec()
                });
                let what = format!("{stride} and {layer_stride}, layer {layer}");
                assert_eq!(got, taken.collect::<Vec<u8>>(), "{what}");
            }
            let short = &bytes[..size - 1];
            let refused = crate::guest::guest_call(usize::MAX - 7, false, || {
                write(&mut device.backend, short);
                true
            });
            assert!(!refused, "{stride} and {layer_stride}, a byte short");
        }
    }

    /// Part of a level of depth, of stencil or of both is written, each corner of it apart, and what is beside it is kept, as
    /// a part of a colour level is.
    #[test]
    fn a_part_of_a_level_of_depth_keeps_the_rest() {
        for (format, bytes, stencil) in [
            (Format::R32Float, 4usize, false),
            (Format::Depth32Float, 4, false),
            (Format::Depth32FloatStencil8, 4, false),
            (Format::Depth32FloatStencil8, 1, true),
            (Format::Stencil8, 1, true),
        ] {
            for (x, y, width, height) in [
                (0, 0, 4, 4),
                (1, 0, 3, 4),
                (0, 1, 4, 3),
                (0, 0, 3, 4),
                (0, 0, 4, 3),
                (2, 3, 1, 1),
            ] {
                let mut device = Device::new();
                let desc = TextureDesc {
                    dimension: TextureDimension::D2,
                    format,
                    width: 8,
                    height: 8,
                    depth_or_layers: 1,
                    mip_levels: 2,
                    samples: 1,
                    usage: TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::RENDER,
                    cube: false,
                    reinterpret: false,
                };
                let texture = device.backend.create_texture(&desc).expect("a texture");
                let region = |x, y| TextureRegion {
                    texture: &texture,
                    mip: 1,
                    layer: 0,
                    origin: Origin { x, y, z: 0 },
                    stencil,
                };
                let extent = |width, height| Extent {
                    width,
                    height,
                    depth_or_layers: 1,
                };
                let texels = |first: usize, count: usize| -> Vec<u8> {
                    let each = |n: usize| match bytes {
                        1 => vec![(first + n) as u8],
                        _ => (((first + n) as f32) / 256.0).to_le_bytes().to_vec(),
                    };
                    (0..count).flat_map(each).collect()
                };
                let mut write = |at: (u32, u32), size: (u32, u32), data: &[u8]| {
                    write_aspect(
                        &mut device.backend,
                        &device.retired,
                        &desc,
                        &region(at.0, at.1),
                        extent(size.0, size.1),
                        data,
                        size.0 * bytes as u32,
                        size.1,
                        WriteMode::Ordered,
                    );
                };
                write((0, 0), (4, 4), &texels(1, 16));
                write(
                    (x, y),
                    (width, height),
                    &texels(100, (width * height) as usize),
                );
                let mut want = texels(1, 16);
                let given = texels(100, 16);
                for (n, to) in (0..height)
                    .flat_map(|v| (0..width).map(move |u| 4 * (y + v) + x + u))
                    .enumerate()
                {
                    let to = to as usize * bytes;
                    want[to..to + bytes].copy_from_slice(&given[n * bytes..][..bytes]);
                }
                let source = ReadSource::Texture {
                    region: region(0, 0),
                    extent: extent(4, 4),
                };
                let got = read(&mut device.backend, &source, 16 * bytes);
                assert_eq!(
                    got, want,
                    "{format:?}, stencil {stencil}, {width} by {height} at ({x}, {y})"
                );
            }
        }
    }
}
