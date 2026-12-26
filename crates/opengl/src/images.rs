//! The images a draw or dispatch binds, and what it makes for the time of its work: views and twins of
//! images, buffers of their texels, stand-ins for textures of another kind of value than a program
//! samples, and a copy of a target it fetches from.

use std::sync::Arc;

use wcontainers_gpu::{
    Gpu, Object, STORAGE_WORD, format::FORMAT_FACTS, format::Format, format::FormatKind,
    resource::BufferDesc, resource::BufferUsage, resource::CUBE_FACES, resource::CopyBufferTexture,
    resource::Extent, resource::MapIntent, resource::Origin, resource::TextureDesc,
    resource::TextureDimension, resource::TextureRegion, resource::TextureUsage,
    resource::TextureViewDesc, resource::ViewDimension, resource::WriteMode, slow::SlowPath,
};

use crate::bound::Image;
use crate::framebuffer::Attached;
use crate::guest::refused;
use crate::pipe::*;
use crate::resources::Resource;
use crate::views::{SamplerView, corner};

/// A texture of an image's own format and shape that the image is bound through, where the
/// texture it names is of another format of the same texel size, or is a volume texture of which
/// the image is one slice (`ReinterpretCopy`): copied into before the work and, for an image the
/// program writes, back after it, through `buffer`. A target in another format than its texture's
/// draws into one the same way ([`Twin::of_target`]).
pub struct Twin<B: Gpu> {
    texture: B::Texture,
    buffer: B::Buffer,
    source: B::Texture,
    mip: u32,
    layer: u32,
    /// The first depth slice of a volume texture's.
    slice: u32,
    extent: Extent,
    row_pitch: u32,
    writable: bool,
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

/// Where an image's texels are in its texture and in the buffer they are read through.
#[derive(Clone, Copy, PartialEq)]
pub struct TexelLayout {
    mip: u32,
    /// The first layer, or the first depth slice of a volume texture.
    first: u32,
    three_d: bool,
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
        (u64::from(self.texels()) * u64::from(self.texel_bytes)).next_multiple_of(STORAGE_WORD)
    }

    fn region<'a, B: Gpu>(&self, texture: &'a B::Texture) -> TextureRegion<'a, B> {
        TextureRegion {
            texture,
            mip: self.mip,
            layer: if self.three_d { 0 } else { self.first },
            origin: Origin {
                z: if self.three_d { self.first } else { 0 },
                ..Origin::default()
            },
            stencil: false,
        }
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
    let (width, height, texel_bytes) = FORMAT_FACTS[format as usize].block;
    let (their_width, their_height, theirs) = FORMAT_FACTS[desc.format as usize].block;
    if (width, height, their_width, their_height) != (1, 1, 1, 1) || texel_bytes != theirs {
        return Err(format!(
            "an image in {format:?} read as texels of a texture in {:?}",
            desc.format
        ));
    }
    if desc.samples > 1 {
        return refused(format_args!("an atomic on a multisampled image"));
    }
    let range = image.u.tex;
    let mip = range.level;
    let size = |n: u32| (n >> mip).max(1);
    let three_d = desc.dimension == TextureDimension::D3;
    let (first, layers) = if range.single_layer_view {
        (range.first_layer, 1)
    } else if three_d {
        (0, size(desc.depth_or_layers))
    } else {
        (
            range.first_layer,
            range.last_layer.saturating_sub(range.first_layer) + 1,
        )
    };
    Ok(TexelLayout {
        mip,
        first,
        three_d,
        extent: Extent {
            width: size(desc.width),
            height: size(desc.height),
            depth_or_layers: layers,
        },
        texel_bytes,
    })
}

/// The buffer an image of a texture is read and written through, its texels copied into it at
/// once (outside a pass), with its size in bytes.
pub fn image_texels<B: Gpu>(
    backend: &mut B,
    image: &Image<B>,
    images: &mut Images<B>,
) -> Result<(usize, u64), String> {
    let layout = texel_layout::<B>(image)?;
    let writable = u32::from(image.shader_access) & PIPE_IMAGE_ACCESS_WRITE != 0;
    // Images of the same texels are bound to one buffer, as they would be to one texture.
    if let Some(i) = images
        .texels
        .iter()
        .position(|t| Arc::ptr_eq(&t.resource, &image.resource) && t.layout == layout)
    {
        images.texels[i].writable |= writable;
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

/// The views a binding of images made for one draw or dispatch, and the twins and buffers of
/// texels they were bound through; given back by [`Images::finish`] after the work.
pub struct Images<B: Gpu> {
    pub views: Vec<B::TextureView>,
    twins: Vec<Twin<B>>,
    texels: Vec<Texels<B>>,
    /// Buffers the work reads that were made for it (uniform blocks grown to their declared size).
    pub buffers: Vec<B::Buffer>,
    /// Samplers bound beside texel buffers, which programs load and never sample: Gallium binds
    /// none there, the converted program declares one.
    pub samplers: Vec<B::Sampler>,
    /// A copy of the first target and its view, which a fragment program that fetches its
    /// target's texels reads at [`FETCHED_UNIT`].
    pub fetched: Option<(B::Texture, B::TextureView)>,
    /// Textures read in place of views of another kind of value than the program samples.
    stand_ins: Vec<(B::Texture, B::TextureView)>,
}

/// The texture unit a fragment program reads its first target's copy at: one Mesa never binds
/// (its units are fewer than `PIPE_MAX_SAMPLERS`).
pub const FETCHED_UNIT: u32 = PIPE_MAX_SHADER_SAMPLER_VIEWS - 1;

impl<B: Gpu> Default for Images<B> {
    fn default() -> Self {
        Images {
            views: Vec::new(),
            twins: Vec::new(),
            texels: Vec::new(),
            buffers: Vec::new(),
            samplers: Vec::new(),
            fetched: None,
            stand_ins: Vec::new(),
        }
    }
}

impl<B: Gpu> Images<B> {
    /// The buffer of texels `image_texels` made at `index`.
    pub fn texel_buffer(&self, index: usize) -> &B::Buffer {
        &self.texels[index].buffer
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
        let texture = backend
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format,
                width: extent.width,
                height: extent.height,
                depth_or_layers: 1,
                mip_levels: 1,
                samples: desc.samples,
                // A multisampled texture is made only as a target (WebGPU's rule).
                usage: if desc.samples > 1 {
                    TextureUsage::SAMPLE | TextureUsage::COPY_DST | TextureUsage::RENDER
                } else {
                    TextureUsage::SAMPLE | TextureUsage::COPY_DST
                },
                cube: false,
                reinterpret: false,
            })
            .map_err(|_| "a copy of a fetched target the device does not make")?;
        let three_d = desc.dimension == TextureDimension::D3;
        backend.record_slow_path(SlowPath::BlendInShader);
        backend.copy_texture(
            &corner::<B>(source, three_d, surface.level, layer),
            &corner::<B>(&texture, false, 0, 0),
            extent,
        );
        let view = backend.create_view(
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
        );
        let Ok(view) = view else {
            backend.destroy(Object::Texture(texture));
            return refused(format_args!(
                "a view of a fetched target the device does not make"
            ));
        };
        self.fetched = Some((texture, view));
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
        let dimension = if cube && faces {
            ViewDimension::D2Array
        } else {
            view.dimension
        };
        let layers = if cube { CUBE_FACES } else { 1 };
        let multisampled = view.samples > 1;
        let texture = backend
            .create_texture(&TextureDesc {
                dimension: if dimension == ViewDimension::D3 {
                    TextureDimension::D3
                } else {
                    TextureDimension::D2
                },
                format,
                width: 1,
                height: 1,
                depth_or_layers: layers,
                mip_levels: 1,
                samples: view.samples,
                // A multisampled texture is made only as a target (WebGPU's rule).
                usage: if multisampled {
                    TextureUsage::SAMPLE | TextureUsage::RENDER
                } else {
                    TextureUsage::SAMPLE | TextureUsage::COPY_DST
                },
                cube: cube && !faces,
                reinterpret: false,
            })
            .map_err(|e| format!("a stand-in texture: {e:?}"))?;
        if !multisampled {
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
        let viewed = backend.create_view(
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
        );
        let viewed = match viewed {
            Ok(viewed) => viewed,
            Err(e) => {
                backend.destroy(Object::Texture(texture));
                return Err(format!("a stand-in texture's view: {e:?}"));
            }
        };
        self.stand_ins.push((texture, viewed));
        Ok(self.stand_ins.len() - 1)
    }

    /// The view of the stand-in [`Images::stand_in`] made at `index`.
    pub fn stand_in_view(&self, index: usize) -> &B::TextureView {
        &self.stand_ins[index].1
    }

    /// Whether [`Images::finish`] copies anything back into a texture (outside a pass).
    pub fn copies_back(&self) -> bool {
        self.texels.iter().any(|t| t.writable) || self.twins.iter().any(|t| t.writable)
    }

    /// Copies each twin and buffer of texels the program wrote back into its texture, then
    /// destroys what was made.
    pub fn finish(self, backend: &mut B) {
        if let Some((texture, view)) = self.fetched {
            backend.destroy(Object::TextureView(view));
            backend.destroy(Object::Texture(texture));
        }
        for t in self.texels {
            if t.writable {
                backend.copy_buffer_to_texture(
                    &t.layout.rows::<B>(&t.buffer),
                    &t.layout.region::<B>(&t.source),
                    t.layout.extent,
                );
            }
            backend.destroy(Object::Buffer(t.buffer));
        }
        for buffer in self.buffers {
            backend.destroy(Object::Buffer(buffer));
        }
        for view in self.views {
            backend.destroy(Object::TextureView(view));
        }
        for sampler in self.samplers {
            backend.destroy(Object::Sampler(sampler));
        }
        for (texture, view) in self.stand_ins {
            backend.destroy(Object::TextureView(view));
            backend.destroy(Object::Texture(texture));
        }
        for twin in self.twins {
            if twin.writable {
                twin.copy(backend, false);
            }
            backend.destroy(Object::Texture(twin.texture));
            backend.destroy(Object::Buffer(twin.buffer));
        }
    }
}

impl<B: Gpu> Twin<B> {
    /// Moves the texels between the twin and its source: into the twin, or back from it.
    fn copy(&self, backend: &mut B, into: bool) {
        let region = |texture, mip, layer, z| TextureRegion {
            texture,
            mip,
            layer,
            origin: Origin {
                z,
                ..Origin::default()
            },
            stencil: false,
        };
        let source = region(&self.source, self.mip, self.layer, self.slice);
        let twin = region(&self.texture, 0, 0, 0);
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

/// Whether [`image_view`] binds an image of a texture through a copy (a twin): a view in another
/// format than its texture's, or one slice of a volume texture.
pub fn image_copied<B: Gpu>(image: &Image<B>) -> bool {
    let Some((_, desc)) = image.resource.texture() else {
        return false;
    };
    crate::format::format(image.format.0) != Some(desc.format)
        || (image.u.tex.single_layer_view && desc.dimension == TextureDimension::D3)
}

/// The interface's view of an image a program binds, kept in `images`: one layer, or the layers
/// it names (a cube's as a 2D array of its faces, which is how the common form holds a storage
/// cube). An image of another format than its texture's, of the same texel size, is bound
/// through a twin of its format. Outside a pass: a twin is copied into at once.
pub fn image_view<B: Gpu>(
    backend: &mut B,
    image: &Image<B>,
    images: &mut Images<B>,
) -> Result<usize, String> {
    let resource = &image.resource;
    let (texture, desc) = resource
        .texture()
        .ok_or("an image of a buffer (the screen reports none)")?;
    let format = crate::format::format(image.format.0).ok_or("an image format the device lacks")?;
    let range = image.u.tex;
    let three_d = desc.dimension == TextureDimension::D3;
    let mip = range.level;
    let size = |n: u32| (n >> mip).max(1);
    // One slice of a volume texture, which the host views only whole, is bound through a flat
    // twin of it.
    let slice = (range.single_layer_view && three_d).then_some(range.first_layer);
    let (dimension, base_layer, layer_count) = if range.single_layer_view {
        (ViewDimension::D2, range.first_layer, 1)
    } else if three_d {
        (ViewDimension::D3, 0, 1)
    } else {
        let layers = range.last_layer.saturating_sub(range.first_layer) + 1;
        let dimension = match resource.template.target.0 {
            PIPE_TEXTURE_1D_ARRAY
            | PIPE_TEXTURE_2D_ARRAY
            | PIPE_TEXTURE_CUBE
            | PIPE_TEXTURE_CUBE_ARRAY => ViewDimension::D2Array,
            _ => ViewDimension::D2,
        };
        (dimension, range.first_layer, layers)
    };
    let (viewed, base_mip, base_layer) = if format == desc.format && slice.is_none() {
        (texture.clone(), mip, base_layer)
    } else {
        let (width, _, bytes) = FORMAT_FACTS[format as usize].block;
        let (their_width, _, theirs) = FORMAT_FACTS[desc.format as usize].block;
        if bytes != theirs || width != 1 || their_width != 1 {
            return Err(format!(
                "an image in {format:?} of a texture in {:?}, of another texel size",
                desc.format
            ));
        }
        backend.record_slow_path(SlowPath::ReinterpretCopy);
        let extent = Extent {
            width: size(desc.width),
            height: size(desc.height),
            depth_or_layers: if three_d && slice.is_none() {
                size(desc.depth_or_layers)
            } else {
                layer_count
            },
        };
        let row_pitch = extent.width * bytes;
        let twin = backend
            .create_texture(&TextureDesc {
                dimension: if slice.is_some() {
                    TextureDimension::D2
                } else {
                    desc.dimension
                },
                format,
                width: extent.width,
                height: extent.height,
                depth_or_layers: extent.depth_or_layers,
                mip_levels: 1,
                samples: 1,
                usage: TextureUsage::STORAGE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
                cube: false,
                reinterpret: false,
            })
            .map_err(|e| format!("an image's twin: {e:?}"))?;
        let buffer = backend
            .create_buffer(&BufferDesc {
                size: (u64::from(row_pitch)
                    * u64::from(extent.height)
                    * u64::from(extent.depth_or_layers))
                .next_multiple_of(STORAGE_WORD),
                usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
                intent: MapIntent::Rarely,
            })
            .map_err(|e| format!("an image's copy: {e:?}"))?;
        let twin = Twin {
            texture: twin,
            buffer,
            source: texture.clone(),
            mip,
            layer: if three_d { 0 } else { base_layer },
            slice: slice.unwrap_or(0),
            extent,
            row_pitch,
            writable: u32::from(image.shader_access) & PIPE_IMAGE_ACCESS_WRITE != 0,
        };
        twin.copy(backend, true);
        let viewed = twin.texture.clone();
        images.twins.push(twin);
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
    images.views.push(view);
    Ok(images.views.len() - 1)
}
