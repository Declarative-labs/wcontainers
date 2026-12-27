//! The images a draw or dispatch binds, and what it makes for the time of its work: views and twins of
//! images, buffers of their texels, stand-ins for textures of another kind of value than a program
//! samples, and a copy of a target it fetches from.

use std::sync::Arc;

use wcontainers_gpu::{
    Gpu, Object, format::FORMAT_FACTS, format::Format, format::FormatKind, passes::PassTracker,
    resource::BufferDesc, resource::BufferRange, resource::BufferUsage, resource::CUBE_FACES,
    resource::CopyBufferTexture, resource::Extent, resource::MapIntent, resource::Origin,
    resource::TextureDesc, resource::TextureDimension, resource::TextureRegion,
    resource::TextureUsage, resource::TextureViewDesc, resource::ViewDimension,
    resource::WriteMode, slow::SlowPath,
};

use crate::bound::Image;
use crate::draw::StoredBuffer;
use crate::framebuffer::Attached;
use crate::guest::refused;
use crate::passing::Passing;
use crate::pipe::*;
use crate::resources::Resource;
use crate::states::Retired;
use crate::views::{SamplerView, corner};

/// A texture in the format and shape an image or a target is seen in, which it is bound or drawn
/// through where the texture it names is of another format of the same texel size, or is a volume
/// texture of which it is one slice (`ReinterpretCopy`): copied into before the work, and back
/// after it where that writes it, through `buffer`.
pub struct Twin<B: Gpu> {
    pub texture: B::Texture,
    buffer: B::Buffer,
    source: B::Texture,
    dimension: TextureDimension,
    part: Part,
    extent: Extent,
    row_pitch: u32,
}

/// What of a texture a twin stands for: a level's layers from the first, one slice of a volume
/// texture, or the whole of its level.
#[derive(Clone, Copy)]
pub struct Part {
    pub mip: u32,
    pub first: u32,
    pub layers: u32,
    pub whole_volume: bool,
}

/// An image of a texture read and written through a buffer of its texels, as
/// `HelperValue::TexelLayout` lays them out: for atomics on it (`AtomicsThroughBuffer`), which the
/// common form has none of that give the old value. Copied into before the work and, for an image
/// the program writes, back after it.
struct Texels<B: Gpu> {
    /// The resource the texels are of, which images naming the same texels share.
    resource: Arc<Resource<B>>,
    buffer: B::Buffer,
    source: B::Texture,
    layout: TexelLayout,
    writable: bool,
}

/// A range of a buffer in the buffer of `declared` bytes a program reads and writes in its place, which
/// declares more than the range holds: the range's bytes, copied in before the work and, where the program writes them, back
/// after it, and zeros.
struct Grown<B: Gpu> {
    resource: Arc<Resource<B>>,
    offset: u64,
    size: u64,
    writable: bool,
    buffer: B::Buffer,
    declared: u64,
}

/// Where an image's texels are in its texture and in the buffer they are read through.
#[derive(Clone, Copy, PartialEq)]
pub struct TexelLayout {
    mip: u32,
    /// The first layer, or the first depth slice of a volume texture.
    first: u32,
    dimension: TextureDimension,
    extent: Extent,
    texel_bytes: u32,
}

impl TexelLayout {
    /// `HelperValue::TexelLayout`'s words: row pitch in texels, rows per layer, then the view's
    /// width, height and layers.
    pub fn words(&self) -> [u32; wcontainers_nir::direct::TEXEL_LAYOUT_WORDS] {
        let e = self.extent;
        [e.width, e.height, e.width, e.height, e.depth_or_layers]
    }

    /// The texels in the buffer.
    pub fn texels(&self) -> u32 {
        let e = self.extent;
        e.width * e.height * e.depth_or_layers
    }

    fn bytes(&self) -> u64 {
        u64::from(self.texels()) * u64::from(self.texel_bytes)
    }

    fn region<'a, B: Gpu>(&self, texture: &'a B::Texture) -> TextureRegion<'a, B> {
        corner::<B>(texture, self.dimension, self.mip, [0, 0, self.first])
    }

    fn rows<'a, B: Gpu>(&self, buffer: &'a B::Buffer) -> CopyBufferTexture<'a, B> {
        CopyBufferTexture {
            buffer,
            offset: 0,
            row_pitch: self.extent.width * self.texel_bytes,
            rows_per_layer: self.extent.height,
        }
    }
}

/// The layout of the texels of an image of a texture read through a buffer: its level's
/// layers it names (one slice of a volume texture where it names one), tightly packed.
pub fn texel_layout<B: Gpu>(image: &Image<B>) -> Result<TexelLayout, String> {
    let (_, desc) = image
        .resource
        .texture()
        .ok_or("an image of a buffer read as texels")?;
    let format = crate::format::format(image.format.0).ok_or("an image format the device lacks")?;
    // An image's format is of whole texels.
    let block = FORMAT_FACTS[format as usize].block;
    if block != FORMAT_FACTS[desc.format as usize].block {
        return Err(format!(
            "an image in {format:?} read as texels of a texture in {:?}",
            desc.format
        ));
    }
    if desc.samples != 1 {
        return refused(format_args!("an atomic on a multisampled image"));
    }
    let range = image.u.tex;
    let mip = range.level;
    let size = |n: u32| (n >> mip).max(1);
    let layers = range.last_layer + 1 - range.first_layer;
    Ok(TexelLayout {
        mip,
        first: range.first_layer,
        dimension: desc.dimension,
        extent: Extent {
            width: size(desc.width),
            height: size(desc.height),
            depth_or_layers: layers,
        },
        texel_bytes: block.2,
    })
}

/// A flat texture of one level the driver makes for itself, of `extent` and `samples`, for `usage`.
pub fn flat(format: Format, extent: Extent, samples: u32, usage: TextureUsage) -> TextureDesc {
    TextureDesc {
        dimension: TextureDimension::D2,
        format,
        width: extent.width,
        height: extent.height,
        depth_or_layers: extent.depth_or_layers,
        mip_levels: 1,
        samples,
        usage,
        cube: false,
        reinterpret: false,
    }
}

/// The buffer an image of a texture is read and written through, its texels copied into it at
/// once (outside a pass), with its size in bytes.
pub fn image_texels<B: Gpu>(
    backend: &mut B,
    image: &Image<B>,
    images: &mut Images<B>,
) -> Result<(usize, u64), String> {
    let layout = texel_layout::<B>(image)?;
    let writable = writes(image);
    // Images of the same texels are bound to one buffer, as they would be to one texture; one the
    // program only reads is no part of what it writes ([`read_beside`]).
    if let Some(i) = images.texels.iter().position(|t| {
        Arc::ptr_eq(&t.resource, &image.resource) && t.layout == layout && t.writable == writable
    }) {
        return Ok((i, layout.bytes()));
    }
    let (texture, _) = image
        .resource
        .texture()
        .ok_or("an image of a buffer read as texels")?;
    let bytes = layout.bytes();
    let buffer = backend
        .create_buffer(&BufferDesc {
            size: bytes,
            usage: BufferUsage::STORAGE | BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .map_err(|e| format!("an image's texels: {e:?}"))?;
    let buffer = images.passing.keep(buffer, Object::Buffer);
    backend.record_slow_path(SlowPath::AtomicsThroughBuffer);
    backend.copy_texture_to_buffer(
        &layout.region::<B>(texture),
        &layout.rows::<B>(&buffer),
        layout.extent,
    );
    images.texels.push(Texels {
        resource: Arc::clone(&image.resource),
        buffer,
        source: texture.clone(),
        layout,
        writable,
    });
    Ok((images.texels.len() - 1, bytes))
}

/// What binding a draw's or dispatch's resources makes for it: the views of its images, and the
/// twins and buffers of texels they are bound through; given back by [`Images::finish`] after the
/// work, or as [`Passing`] is where the work is refused.
pub struct Images<B: Gpu> {
    /// Every object made for the work, those below among them.
    pub passing: Passing<B>,
    pub views: Vec<B::TextureView>,
    /// Each with whether the program may write it.
    twins: Vec<(Twin<B>, bool)>,
    texels: Vec<Texels<B>>,
    /// Buffers the work reads that were made for it (uniform blocks grown to their declared size).
    pub buffers: Vec<B::Buffer>,
    /// Storage grown to what its program declares.
    grown: Vec<Grown<B>>,
    /// Samplers bound beside texel buffers, which programs load and never sample: Gallium binds
    /// none there, the converted program declares one.
    pub samplers: Vec<B::Sampler>,
    /// The view of a copy of the first target, which a fragment program that fetches its target's
    /// texels reads at [`FETCHED_UNIT`].
    pub fetched: Option<B::TextureView>,
    /// Textures read in place of views of another kind of value than the program samples.
    stand_ins: Vec<B::TextureView>,
}

/// The texture unit a fragment program reads its first target's copy at: one Mesa never binds
/// (its units are fewer than `PIPE_MAX_SAMPLERS`).
pub const FETCHED_UNIT: u32 = PIPE_MAX_SHADER_SAMPLER_VIEWS - 1;

impl<B: Gpu> Images<B> {
    pub fn new(retired: &Retired<B>) -> Self {
        Images {
            passing: Passing::new(retired),
            views: Vec::new(),
            twins: Vec::new(),
            texels: Vec::new(),
            buffers: Vec::new(),
            grown: Vec::new(),
            samplers: Vec::new(),
            fetched: None,
            stand_ins: Vec::new(),
        }
    }

    /// The buffer of texels `image_texels` made at `index`.
    pub fn texel_buffer(&self, index: usize) -> &B::Buffer {
        &self.texels[index].buffer
    }

    /// A buffer of `declared` bytes in place of `held`, which has fewer (outside a pass: its bytes are
    /// copied at once). Its index for [`Images::grown_range`].
    pub fn grow(
        &mut self,
        backend: &mut B,
        held: &StoredBuffer<'_, B>,
        declared: u64,
    ) -> Result<usize, String> {
        backend.record_slow_path(SlowPath::ConstantBufferGrown);
        let usage = BufferUsage::STORAGE | BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
        let buffer = backend
            .create_buffer(&BufferDesc {
                size: declared,
                usage,
                intent: MapIntent::Rarely,
            })
            .map_err(|e| format!("a grown range of storage: {e:?}"))?;
        let buffer = self.passing.keep(buffer, Object::Buffer);
        let BufferRange {
            buffer: from,
            offset,
            size,
        } = held.range;
        if size != 0 {
            backend.copy_buffer(from, offset, &buffer, 0, size);
        }
        self.grown.push(Grown {
            resource: Arc::clone(held.resource),
            offset,
            size,
            writable: held.writable && size != 0,
            buffer,
            declared,
        });
        Ok(self.grown.len() - 1)
    }

    /// The whole of the buffer [`Images::grow`] made at `index`.
    pub fn grown_range(&self, index: usize) -> BufferRange<&B::Buffer> {
        let grown = &self.grown[index];
        BufferRange {
            buffer: &grown.buffer,
            offset: 0,
            size: grown.declared,
        }
    }

    /// A copy of the texels of `surface`, the first target, for a fragment program that reads
    /// them (framebuffer fetch, as OpenGL's advanced blending is made: its non-coherent form
    /// leaves a texel drawn twice in one draw undefined, so one copy a draw is OpenGL's).
    pub fn fetch_target(&mut self, backend: &mut B, surface: &Attached<B>) -> Result<(), String> {
        let (resource, layer) = surface.resource.layer(surface.first_layer);
        let (source, desc) = resource.texture().ok_or("a target of a buffer")?;
        let format = desc.format;
        if crate::format::format(surface.format) != Some(format) {
            return refused(format_args!(
                "a fetched target viewed in another format than its texture's (not built)"
            ));
        }
        let kind = FORMAT_FACTS[format as usize].kind;
        if matches!(kind, FormatKind::Uint | FormatKind::Sint) {
            // The compiler reads every fetched target as floats (`wc_nir_fetch_from_texture`).
            return refused(format_args!("a fetched target of integers (not built)"));
        }
        let side = |n: u32| (n >> surface.level).max(1);
        let extent = Extent {
            width: side(desc.width),
            height: side(desc.height),
            depth_or_layers: 1,
        };
        // A multisampled texture is made only as a target (WebGPU's rule).
        let usage = TextureUsage::SAMPLE | TextureUsage::COPY_DST | TextureUsage::RENDER;
        let texture = backend
            .create_texture(&flat(format, extent, desc.samples, usage))
            .map_err(|_| "a copy of a fetched target the device does not make")?;
        let texture = self.passing.keep(texture, Object::Texture);
        backend.record_slow_path(SlowPath::BlendInShader);
        backend.copy_texture(
            &corner::<B>(source, desc.dimension, surface.level, [0, 0, layer]),
            &corner::<B>(&texture, TextureDimension::D2, 0, [0; 3]),
            extent,
        );
        let view = backend
            .create_view(
                &texture,
                &TextureViewDesc {
                    format,
                    dimension: ViewDimension::D2,
                    base_mip: 0,
                    mip_count: 1,
                    base_layer: 0,
                    layer_count: 1,
                    stencil: false,
                },
            )
            .map_err(|_| "a view of a fetched target the device does not make")?;
        self.fetched = Some(self.passing.keep(view, Object::TextureView));
        Ok(())
    }

    /// What a program sampling `view` as `kind`, another kind of value than the view's, reads
    /// instead: a texture of one texel of `kind`, of the view's dimension (a cube's as a 2D array
    /// of its faces where `faces`) and samples, holding an incomplete texture's value (0, 0, 0, 1),
    /// or zeros where multisampled. OpenGL leaves what such a program reads undefined; the host
    /// refuses the binding. Its index for [`Images::stand_in_view`].
    pub fn stand_in(
        &mut self,
        backend: &mut B,
        view: &SamplerView<B>,
        kind: naga::ScalarKind,
        faces: bool,
    ) -> Result<usize, String> {
        let (format, one) = match kind {
            naga::ScalarKind::Sint => (Format::Rgba8Sint, 1),
            naga::ScalarKind::Uint => (Format::Rgba8Uint, 1),
            _ => (Format::Rgba8Unorm, u8::MAX),
        };
        let cube = matches!(
            view.dimension,
            ViewDimension::Cube | ViewDimension::CubeArray
        );
        let dimension = if faces {
            ViewDimension::D2Array
        } else {
            view.dimension
        };
        let layers = if cube { CUBE_FACES } else { 1 };
        let extent = Extent {
            width: 1,
            height: 1,
            depth_or_layers: layers,
        };
        // A multisampled texture is made only as a target (WebGPU's rule).
        let usage = TextureUsage::SAMPLE | TextureUsage::COPY_DST | TextureUsage::RENDER;
        let texture = backend
            .create_texture(&TextureDesc {
                dimension: if dimension == ViewDimension::D3 {
                    TextureDimension::D3
                } else {
                    TextureDimension::D2
                },
                cube,
                ..flat(format, extent, view.samples, usage)
            })
            .map_err(|e| format!("a stand-in texture: {e:?}"))?;
        let texture = self.passing.keep(texture, Object::Texture);
        if view.samples == 1 {
            let texel = [0, 0, 0, one];
            for layer in 0..layers {
                backend.write_texture(
                    &TextureRegion {
                        texture: &texture,
                        mip: 0,
                        layer,
                        origin: Origin { x: 0, y: 0, z: 0 },
                        stencil: false,
                    },
                    Extent {
                        width: 1,
                        height: 1,
                        depth_or_layers: 1,
                    },
                    &texel,
                    texel.len() as u32,
                    1,
                    WriteMode::Ordered,
                );
            }
        }
        let viewed = backend
            .create_view(
                &texture,
                &TextureViewDesc {
                    format,
                    dimension,
                    base_mip: 0,
                    mip_count: 1,
                    base_layer: 0,
                    layer_count: layers,
                    stencil: false,
                },
            )
            .map_err(|e| format!("a stand-in texture's view: {e:?}"))?;
        let viewed = self.passing.keep(viewed, Object::TextureView);
        self.stand_ins.push(viewed);
        Ok(self.stand_ins.len() - 1)
    }

    /// The view of the stand-in [`Images::stand_in`] made at `index`.
    pub fn stand_in_view(&self, index: usize) -> &B::TextureView {
        &self.stand_ins[index]
    }

    /// Copies each twin and buffer of texels the program wrote back into its texture, and each grown
    /// range it wrote into its buffer, after the pass that is open; what was made goes.
    pub fn finish(self, tracker: &mut PassTracker<B>, backend: &mut B) -> Result<(), String> {
        let closed = |e| format!("closing the pass for a copy: {e:?}");
        for t in self.texels.iter().filter(|t| t.writable) {
            tracker.close(backend).map_err(closed)?;
            backend.copy_buffer_to_texture(
                &t.layout.rows::<B>(&t.buffer),
                &t.layout.region::<B>(&t.source),
                t.layout.extent,
            );
        }
        for g in self.grown.iter().filter(|g| g.writable) {
            let Some(buffer) = g.resource.buffer() else {
                continue;
            };
            tracker.close(backend).map_err(closed)?;
            backend.copy_buffer(&g.buffer, 0, buffer, g.offset, g.size);
        }
        for (twin, _) in self.twins.iter().filter(|(_, writable)| *writable) {
            tracker.close(backend).map_err(closed)?;
            twin.copy(backend, false);
        }
        Ok(())
    }
}

impl<B: Gpu> Twin<B> {
    /// A twin in `format` of `part` of `source`, whose texture `desc` describes, for `usage`; why not
    /// where the formats' texels differ in size, or a pixel has several samples, whose texels the host
    /// does not copy through buffers. What it is made of is `passing`'s until the caller takes it.
    pub fn new(
        backend: &mut B,
        (source, desc): (&B::Texture, &TextureDesc),
        format: Format,
        part: Part,
        usage: TextureUsage,
        passing: &mut Passing<B>,
    ) -> Result<Self, String> {
        let [ours, theirs] = [format, desc.format].map(|f| FORMAT_FACTS[f as usize].block);
        if ours != theirs || desc.samples != 1 {
            return Err(format!(
                "a texture in {:?} of {} samples seen in {format:?}, of another texel size or of \
                 several samples (not built)",
                desc.format, desc.samples
            ));
        }
        backend.record_slow_path(SlowPath::ReinterpretCopy);
        let size = |n: u32| (n >> part.mip).max(1);
        let (dimension, depth_or_layers) = match part.whole_volume {
            true => (TextureDimension::D3, size(desc.depth_or_layers)),
            false => (TextureDimension::D2, part.layers),
        };
        let extent = Extent {
            width: size(desc.width),
            height: size(desc.height),
            depth_or_layers,
        };
        let (_, _, texel_bytes) = ours;
        let row_pitch = extent.width * texel_bytes;
        let usage = usage | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
        let texture = backend
            .create_texture(&TextureDesc {
                dimension,
                ..flat(format, extent, desc.samples, usage)
            })
            .map_err(|e| format!("a twin in another format: {e:?}"))?;
        let texture = passing.keep(texture, Object::Texture);
        let rows = u64::from(extent.height) * u64::from(depth_or_layers);
        let buffer = backend
            .create_buffer(&BufferDesc {
                size: u64::from(row_pitch) * rows,
                usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
                intent: MapIntent::Rarely,
            })
            .map_err(|e| format!("a twin's copy: {e:?}"))?;
        Ok(Twin {
            texture,
            buffer: passing.keep(buffer, Object::Buffer),
            source: source.clone(),
            dimension: desc.dimension,
            part,
            extent,
            row_pitch,
        })
    }

    /// What it is made of.
    pub fn objects(&self) -> [Object<B>; 2] {
        [
            Object::Texture(self.texture.clone()),
            Object::Buffer(self.buffer.clone()),
        ]
    }

    /// Moves the texels between the twin and its source (outside a pass): into the twin, or back
    /// from it.
    pub fn copy(&self, backend: &mut B, into: bool) {
        let first = [0, 0, self.part.first];
        let source = corner::<B>(&self.source, self.dimension, self.part.mip, first);
        let twin = corner::<B>(&self.texture, TextureDimension::D2, 0, [0; 3]);
        let (from, to) = if into { (source, twin) } else { (twin, source) };
        let rows = CopyBufferTexture {
            buffer: &self.buffer,
            offset: 0,
            row_pitch: self.row_pitch,
            rows_per_layer: self.extent.height,
        };
        backend.copy_texture_to_buffer(&from, &rows, self.extent);
        backend.copy_buffer_to_texture(&rows, &to, self.extent);
    }
}

/// Whether the program may write an image.
pub fn writes<B: Gpu>(image: &Image<B>) -> bool {
    u32::from(image.shader_access) & PIPE_IMAGE_ACCESS_WRITE != 0
}

/// Whether `image`, which the program only reads, is of texels it also writes through `other`: the
/// host takes no texels both ways in one pass. OpenGL lets the program read them as they were, so
/// they are read from a copy.
pub fn read_beside<B: Gpu>(image: &Image<B>, other: &Image<B>) -> bool {
    let (ours, theirs) = (image.u.tex, other.u.tex);
    !writes(image)
        && writes(other)
        && Arc::ptr_eq(&image.resource, &other.resource)
        && ours.level == theirs.level
        && ours.first_layer <= theirs.last_layer
        && theirs.first_layer <= ours.last_layer
}

/// Whether [`image_view`] binds an image of a texture through a copy (a twin) whatever is bound beside
/// it: a view in another format than its texture's, or one slice of a volume texture.
pub fn image_copied<B: Gpu>(image: &Image<B>) -> bool {
    image.resource.texture().is_some_and(|(_, desc)| {
        crate::format::format(image.format.0) != Some(desc.format)
            || (image.u.tex.single_layer_view && desc.dimension == TextureDimension::D3)
    })
}

/// The interface's view of an image a program binds, kept in `images`: one layer, or the layers
/// it names (a cube's as a 2D array of its faces, which is how the common form holds a storage
/// cube). An image of another format than its texture's, of the same texel size, is bound
/// through a twin of its format, and any image where `beside` one written. Outside a pass: a twin is
/// copied into at once.
pub fn image_view<B: Gpu>(
    backend: &mut B,
    image: &Image<B>,
    images: &mut Images<B>,
    beside: bool,
) -> Result<usize, String> {
    let resource = &image.resource;
    let (texture, desc) = resource
        .texture()
        .ok_or("an image of a buffer (the screen reports none)")?;
    let format = crate::format::format(image.format.0).ok_or("an image format the device lacks")?;
    let range = image.u.tex;
    let three_d = desc.dimension == TextureDimension::D3;
    // One slice of a volume texture, which the host views only whole, is bound through a flat
    // twin of it.
    let (dimension, base_layer, layer_count) = if range.single_layer_view {
        (ViewDimension::D2, range.first_layer, 1)
    } else if three_d {
        (ViewDimension::D3, 0, 1)
    } else {
        let layers = range.last_layer + 1 - range.first_layer;
        let dimension = match resource.template.target.0 {
            PIPE_TEXTURE_1D_ARRAY
            | PIPE_TEXTURE_2D_ARRAY
            | PIPE_TEXTURE_CUBE
            | PIPE_TEXTURE_CUBE_ARRAY => ViewDimension::D2Array,
            _ => ViewDimension::D2,
        };
        (dimension, range.first_layer, layers)
    };
    let (viewed, base_mip, base_layer) = if !beside && !image_copied::<B>(image) {
        (texture.clone(), range.level, base_layer)
    } else {
        let part = Part {
            mip: range.level,
            first: base_layer,
            layers: layer_count,
            whole_volume: dimension == ViewDimension::D3,
        };
        let passing = &mut images.passing;
        let of = (texture, desc);
        let twin = Twin::new(backend, of, format, part, TextureUsage::STORAGE, passing)?;
        twin.copy(backend, true);
        let viewed = twin.texture.clone();
        images.twins.push((twin, writes(image)));
        (viewed, 0, 0)
    };
    let view = backend
        .create_view(
            &viewed,
            &TextureViewDesc {
                format,
                dimension,
                base_mip,
                mip_count: 1,
                base_layer,
                layer_count,
                stencil: false,
            },
        )
        .map_err(|e| format!("an image's view: {e:?}"))?;
    let view = images.passing.keep(view, Object::TextureView);
    images.views.push(view);
    Ok(images.views.len() - 1)
}
