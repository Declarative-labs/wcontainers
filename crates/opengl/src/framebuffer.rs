//! The framebuffer st/mesa sets and its clears, on the Gallium trait: each surface kept as the
//! resource it names (a counted handle) with its format, level and layers, and the pass tracker's
//! targets made from them. A target in another format than its texture's, which the host views
//! only in its own format, draws into a twin of its format ([`Twin`]).

use std::sync::Arc;

use wcontainers_gallium::{FramebufferState, Surface};
use wcontainers_gpu::{
    Gpu, MAX_COLOR_TARGETS, Object, STORAGE_WORD, caps::Features, draw::EmptyPass,
    format::FORMAT_FACTS, format::Format, passes::ColorTarget, passes::PassTargets,
    passes::PassTracker, passes::Target, resource::BufferDesc, resource::BufferUsage,
    resource::CopyBufferTexture, resource::Extent, resource::MapIntent, resource::Origin,
    resource::TextureDesc, resource::TextureDimension, resource::TextureRegion,
    resource::TextureUsage, resource::TextureViewDesc, resource::ViewDimension, slow::SlowPath,
};

use crate::guest::refused;
use crate::passing::Passing;
use crate::resources::Resource;
use crate::states::{COLOR_CHANNELS, Retired};

/// One surface of the framebuffer: the resource it names and what of it is drawn into.
pub struct Attached<B: Gpu> {
    pub resource: Arc<Resource<B>>,
    /// Gallium's format the surface is seen in.
    pub format: u32,
    pub level: u32,
    pub first_layer: u32,
    pub last_layer: u32,
}

impl<B: Gpu> Attached<B> {
    /// The surface of a texture, none for one naming no resource.
    pub fn of(surface: &Surface<'_, Resource<B>>) -> Option<Self> {
        surface.texture.map(|resource| Attached {
            resource: Arc::clone(resource),
            format: surface.format.0,
            level: surface.level,
            first_layer: surface.first_layer,
            last_layer: surface.last_layer,
        })
    }
}

/// What the framebuffer holds: its surfaces, its size where it has none, and the views and twins
/// the pass tracker draws into.
pub struct Framebuffer<B: Gpu> {
    pub colors: Vec<Option<Attached<B>>>,
    pub depth: Option<Attached<B>>,
    pub width: u32,
    pub height: u32,
    /// Its layers where it has no surface.
    pub layers: u32,
    /// Its samples where it has no surface.
    pub samples: u32,
    pub views: Vec<B::TextureView>,
    /// The samples of each pixel its targets have.
    pub target_samples: u32,
    /// The twins its targets in another format than their textures' draw into, copied into before
    /// each draw and back after it and after each clear.
    pub twins: Vec<Twin<B>>,
}

impl<B: Gpu> Default for Framebuffer<B> {
    fn default() -> Self {
        Framebuffer {
            colors: Vec::new(),
            depth: None,
            width: 0,
            height: 0,
            layers: 0,
            samples: 0,
            views: Vec::new(),
            target_samples: 1,
            twins: Vec::new(),
        }
    }
}

impl<B: Gpu> Framebuffer<B> {
    /// The framebuffer st/mesa set, its surfaces held, with no views yet.
    pub fn of(state: &FramebufferState<'_, Resource<B>>) -> Self {
        let colors = usize::from(state.nr_cbufs).min(MAX_COLOR_TARGETS);
        Framebuffer {
            colors: state.cbufs[..colors].iter().map(Attached::of).collect(),
            depth: Attached::of(&state.zsbuf),
            width: state.width,
            height: state.height,
            layers: u32::from(state.layers),
            samples: u32::from(state.samples),
            ..Framebuffer::default()
        }
    }

    /// Its surfaces, colour ones first.
    fn surfaces(&self) -> impl Iterator<Item = &Attached<B>> {
        self.colors.iter().flatten().chain(self.depth.as_ref())
    }

    /// The layers a draw naming layers and a clear go through one at a time: the fewest its
    /// targets have (OpenGL leaves a layer past any target's undefined), or its own count without
    /// targets; one where it is not layered.
    pub fn layer_count(&self) -> u32 {
        self.surfaces()
            .map(|s| s.last_layer.saturating_sub(s.first_layer) + 1)
            .min()
            .unwrap_or(self.layers)
            .max(1)
    }

    /// Copies each target's twin into its texture, after the work drawing into them (outside a
    /// pass: the open one is closed).
    pub fn copy_back_twins(
        &self,
        tracker: &mut PassTracker<B>,
        backend: &mut B,
    ) -> Result<(), String> {
        if self.twins.is_empty() {
            return Ok(());
        }
        tracker
            .close(backend)
            .map_err(|e| format!("closing the pass for a target's twin: {e:?}"))?;
        for twin in &self.twins {
            twin.copy(backend, false);
        }
        Ok(())
    }

    /// Copies each target's texture into its twin, before work drawing into them (outside a pass:
    /// the open one is closed).
    pub fn copy_into_twins(
        &self,
        tracker: &mut PassTracker<B>,
        backend: &mut B,
    ) -> Result<(), String> {
        if self.twins.is_empty() {
            return Ok(());
        }
        tracker
            .close(backend)
            .map_err(|e| format!("closing the pass for a target's twin: {e:?}"))?;
        for twin in &self.twins {
            twin.copy(backend, true);
        }
        Ok(())
    }

    /// The pass tracker's targets of layer `run` of each surface (its first layer and on), the
    /// views made for them and their samples; targets in another format than their textures'
    /// draw into twins, added to `twins`. The caller gives views and twins back.
    pub fn layer_targets(
        &self,
        backend: &mut B,
        run: u32,
        twins: &mut Vec<Twin<B>>,
        retired: &Retired<B>,
    ) -> Result<(PassTargets<B>, Vec<B::TextureView>, u32), String> {
        let mut passing = Passing::new(retired);
        let mut targets = PassTargets {
            colors: [const { None }; MAX_COLOR_TARGETS],
            depth: None,
            empty: None,
        };
        let mut views = Vec::new();
        let mut samples = self.samples.max(1);
        for (slot, surface) in targets.colors.iter_mut().zip(&self.colors) {
            let Some(made) = (match surface {
                Some(surface) => target(backend, surface, run, twins, &mut passing)?,
                None => None,
            }) else {
                continue;
            };
            views.push(made.view.clone());
            samples = made.samples;
            *slot = Some(ColorTarget {
                target: made,
                resolve: None,
            });
        }
        if let Some(surface) = &self.depth
            && let Some(made) = target(backend, surface, run, twins, &mut passing)?
        {
            views.push(made.view.clone());
            samples = made.samples;
            targets.depth = Some(made);
        }
        if views.is_empty() && self.width > 0 && self.height > 0 {
            targets.empty = Some(EmptyPass {
                width: self.width,
                height: self.height,
                samples,
            });
        }
        passing.leave();
        Ok((targets, views, samples))
    }

    /// Clears what `asked` names of its targets, set in `tracker`, every layer of a layered one, a
    /// layer at a time, and copies its twins back.
    pub fn clear(
        &self,
        tracker: &mut PassTracker<B>,
        backend: &mut B,
        asked: &Clear,
        retired: &Retired<B>,
    ) -> Result<(), String> {
        let layers = self.layer_count();
        if layers > 1 && !self.twins.is_empty() {
            return refused(format_args!(
                "a clear of a layered target drawn through a twin (not built)"
            ));
        }
        asked.of_layer(self, tracker, backend)?;
        if layers > 1 {
            let kept = tracker.targets().cloned();
            let mut passing = Passing::new(retired);
            let mut each = 1..layers;
            let done = each.try_for_each(|layer| {
                let (targets, views, _) =
                    self.layer_targets(backend, layer, &mut Vec::new(), retired)?;
                for view in views {
                    passing.hold(Object::TextureView(view));
                }
                tracker
                    .set_targets(backend, targets)
                    .map_err(|e| format!("a layer's targets: {e:?}"))?;
                asked.of_layer(self, tracker, backend)
            });
            // Whatever became of the layers, the framebuffer's own targets are the next work's.
            let back = tracker.put_back(backend, kept);
            passing.give_back(backend);
            done?;
            back.map_err(|e| format!("a layer's clear: {e:?}"))?;
        }
        self.copy_back_twins(tracker, backend)
    }

    /// The views and what the twins are made of, which its maker gives back.
    pub fn objects(&self) -> impl Iterator<Item = Object<B>> {
        let views = self.views.iter().cloned().map(Object::TextureView);
        views.chain(self.twins.iter().flat_map(Twin::objects))
    }
}

/// What a clear asks for: the colour targets it names, a bit each, their colour's bits, the bits of
/// the depth and the stencil.
pub struct Clear {
    pub colors: u32,
    pub color: [u32; COLOR_CHANNELS],
    pub depth: Option<u32>,
    pub stencil: Option<u8>,
}

impl Clear {
    /// Clears the targets set in `tracker`, those of one layer of `framebuffer`.
    fn of_layer<B: Gpu>(
        &self,
        framebuffer: &Framebuffer<B>,
        tracker: &mut PassTracker<B>,
        backend: &mut B,
    ) -> Result<(), String> {
        let failed = |e| format!("a clear: {e:?}");
        for target in 0..framebuffer.colors.len() {
            if self.colors & (1 << target) != 0 {
                tracker
                    .clear_color(backend, target, self.color)
                    .map_err(failed)?;
            }
        }
        if self.depth.is_some() || self.stencil.is_some() {
            tracker
                .clear_depth_stencil(backend, self.depth, self.stencil)
                .map_err(failed)?;
        }
        Ok(())
    }
}

/// Whether a colour target in `format` of a texture `desc` describes is drawn into through a twin:
/// the host views a texture only in its own format or its sRGB twin unless it reinterprets.
fn through_twin<B: Gpu>(backend: &B, format: Format, desc: &TextureDesc) -> bool {
    let reinterprets = desc.reinterpret
        && backend
            .caps()
            .features
            .contains(Features::FORMAT_REINTERPRET);
    let colour = !FORMAT_FACTS[format as usize].depth_stencil
        && !FORMAT_FACTS[desc.format as usize].depth_stencil;
    colour
        && FORMAT_FACTS[format as usize].linear != FORMAT_FACTS[desc.format as usize].linear
        && !reinterprets
}

/// A view to draw into of layer `layer` of one surface's texture, with the format it is seen in;
/// none for a surface of no texture or of a format the device lacks.
pub fn surface_view<B: Gpu>(
    backend: &mut B,
    surface: &Attached<B>,
    layer: u32,
) -> Result<Option<(B::TextureView, Format)>, String> {
    let (resource, layer) = surface.resource.layer(layer);
    let (Some((texture, desc)), Some(format)) =
        (resource.texture(), crate::format::format(surface.format))
    else {
        return Ok(None);
    };
    if through_twin(backend, format, desc) {
        return refused(format_args!(
            "a target in {format:?} of a texture in {:?}, which the host views only in its own \
             format, cleared alone (not built)",
            desc.format
        ));
    }
    let three_d = desc.dimension == TextureDimension::D3;
    let view = backend
        .create_view(
            texture,
            &TextureViewDesc {
                format,
                dimension: if three_d {
                    ViewDimension::D3
                } else {
                    ViewDimension::D2
                },
                base_mip: surface.level,
                mip_count: 1,
                base_layer: if three_d { 0 } else { layer },
                layer_count: 1,
                stencil: false,
            },
        )
        .map_err(|e| format!("a target's view: {e:?}"))?;
    Ok(Some((view, format)))
}

/// The pass tracker's target of layer `run` of one surface (its first layer and on), with the view
/// made for it; a target in another format than its texture's draws into a twin, added to
/// `twins`. What it makes is `passing`'s until the caller takes it.
fn target<B: Gpu>(
    backend: &mut B,
    surface: &Attached<B>,
    run: u32,
    twins: &mut Vec<Twin<B>>,
    passing: &mut Passing<B>,
) -> Result<Option<Target<B>>, String> {
    let first = surface.first_layer + run;
    let (resource, layer) = surface.resource.layer(first);
    let (Some((texture, desc)), Some(format)) =
        (resource.texture(), crate::format::format(surface.format))
    else {
        return Ok(None);
    };
    let size = |n: u32| (n >> surface.level).max(1);
    if through_twin(backend, format, desc) {
        let of = (texture, desc);
        let twin = Twin::of_target(backend, of, format, surface.level, layer, passing)?;
        let view = backend
            .create_view(
                &twin.texture,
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
            .map_err(|e| format!("a target's twin's view: {e:?}"))?;
        let target = Target {
            view: passing.keep(view, Object::TextureView),
            texture: twin.texture.clone(),
            format,
            mip: 0,
            layer: 0,
            depth_slice: 0,
            width: size(desc.width),
            height: size(desc.height),
            samples: 1,
        };
        twins.push(twin);
        return Ok(Some(target));
    }
    let Some((view, format)) = surface_view(backend, surface, first)? else {
        return Ok(None);
    };
    let three_d = desc.dimension == TextureDimension::D3;
    Ok(Some(Target {
        view: passing.keep(view, Object::TextureView),
        texture: texture.clone(),
        format,
        mip: surface.level,
        layer: if three_d { 0 } else { layer },
        depth_slice: if three_d { layer } else { 0 },
        width: size(desc.width),
        height: size(desc.height),
        samples: desc.samples,
    }))
}

/// A texture of a target's own format that the target draws into, where the texture it names is
/// of another format of the same texel size (`ReinterpretCopy`): copied into before the work and
/// back after it, through `buffer`.
pub struct Twin<B: Gpu> {
    texture: B::Texture,
    buffer: B::Buffer,
    source: B::Texture,
    mip: u32,
    layer: u32,
    /// The depth slice of a volume texture's.
    slice: u32,
    extent: Extent,
    row_pitch: u32,
}

impl<B: Gpu> Twin<B> {
    /// A twin in `format` of one level and layer (a volume texture's depth slice) of `source`,
    /// whose texture `desc` describes; why not where the formats' texels differ in size or the
    /// texture is multisampled (whose texels the host does not copy through buffers).
    fn of_target(
        backend: &mut B,
        (source, desc): (&B::Texture, &TextureDesc),
        format: Format,
        mip: u32,
        layer: u32,
        passing: &mut Passing<B>,
    ) -> Result<Self, String> {
        let (width, _, bytes) = FORMAT_FACTS[format as usize].block;
        let (their_width, _, theirs) = FORMAT_FACTS[desc.format as usize].block;
        if bytes != theirs || width != 1 || their_width != 1 {
            return Err(format!(
                "a target in {format:?} of a texture in {:?}, of another texel size (not built)",
                desc.format
            ));
        }
        if desc.samples > 1 {
            return Err(format!(
                "a multisampled target in {format:?} of a texture in {:?} (not built)",
                desc.format
            ));
        }
        backend.record_slow_path(SlowPath::ReinterpretCopy);
        let side = |n: u32| (n >> mip).max(1);
        let extent = Extent {
            width: side(desc.width),
            height: side(desc.height),
            depth_or_layers: 1,
        };
        let row_pitch = extent.width * bytes;
        let texture = backend
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format,
                width: extent.width,
                height: extent.height,
                depth_or_layers: 1,
                mip_levels: 1,
                samples: 1,
                usage: TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
                cube: false,
                reinterpret: false,
            })
            .map_err(|e| format!("a target's twin: {e:?}"))?;
        let texture = passing.keep(texture, Object::Texture);
        let buffer = backend
            .create_buffer(&BufferDesc {
                size: (u64::from(row_pitch) * u64::from(extent.height))
                    .next_multiple_of(STORAGE_WORD),
                usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
                intent: MapIntent::Rarely,
            })
            .map_err(|e| format!("a target's copy: {e:?}"))?;
        let buffer = passing.keep(buffer, Object::Buffer);
        let three_d = desc.dimension == TextureDimension::D3;
        Ok(Twin {
            texture,
            buffer,
            source: source.clone(),
            mip,
            layer: if three_d { 0 } else { layer },
            slice: if three_d { layer } else { 0 },
            extent,
            row_pitch,
        })
    }

    fn objects(&self) -> [Object<B>; 2] {
        [
            Object::Texture(self.texture.clone()),
            Object::Buffer(self.buffer.clone()),
        ]
    }

    /// Moves the texels between the twin and its source (outside a pass): into the twin, or back
    /// from it.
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
