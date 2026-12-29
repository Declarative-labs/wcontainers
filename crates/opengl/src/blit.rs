//! Blits on the Gallium trait: a resolve or a copy of the back end's own where the blit is one, and
//! otherwise a draw of the driver's that reads the source texel by texel, filters it, and writes the
//! destination's colour, depth or stencil. A stencil is written a bit a draw, as no program writes one
//! on the host.

use std::collections::HashMap;
use std::sync::Arc;

use wcontainers_gallium::{
    BlitInfo, PipeBox, SamplerViewTemplate, SamplerViewU, SamplerViewUBuf, SamplerViewUTex,
    Tex2dFromBuf, values,
};
use wcontainers_gpu::{
    Gpu, MAX_COLOR_TARGETS, MAX_VERTEX_STREAMS, Object, RingKind, caps::Features, caps::FormatUse,
    draw::DrawCall, draw::DrawRange, draw::ScissorRect, draw::Viewport, format::FORMAT_FACTS,
    format::Format, format::FormatKind, passes::PassTracker, reflect::SLOT_KINDS,
    reflect::SlotKind, resource::BindingEntry, resource::BindingResource, resource::BufferRange,
    resource::CompareFn, resource::Extent, resource::TextureDesc, resource::TextureDimension,
    resource::TextureRegion, shader::Program, shader::ShaderModule, shader::ShaderStage,
    shader::StageSet, slow::SlowPath, state::BlendDesc, state::ColorWrites, state::CullMode,
    state::DepthStencilDesc, state::FillMode, state::FrontFace, state::ProvokingVertex,
    state::RasterDesc, state::RenderTargetBlend, state::StencilFace, state::StencilOp,
    state::Topology, state::VertexLayoutDesc,
};
use wcontainers_shaders::stage::TRIANGLE_VERTICES;

use crate::framebuffer::{Attached, Framebuffer};
use crate::guest::refused;
use crate::passing::Passing;
use crate::pipe::*;
use crate::resources::{Resource, copy_bits};
use crate::states::{Retired, retire};
use crate::views::{self, SamplerView, corner};
#[cfg(test)]
use wcontainers_gpu_conformance::keys::made as made_for;

/// The parts of a texel a blit writes.
const COLOUR: u32 = PIPE_MASK_RGBA;
const DEPTH: u32 = PIPE_MASK_Z;
const STENCIL: u32 = PIPE_MASK_S;

/// What a blit's program reads and writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Shape {
    writes: Writes,
    /// The kind of value the source's texels are.
    kind: naga::ScalarKind,
    /// The source is a volume texture, of which two slices may blend.
    volume: bool,
    /// The source's samples.
    samples: u32,
    /// What of them each pixel or sample written takes.
    takes: Takes,
    linear: bool,
    /// The channel of the source each written one is, or 4 for zero and 5 for one.
    swizzle: [u8; 4],
}

/// What a blit's program writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Writes {
    Colour,
    Depth,
    /// The pixels whose source has the bit the draw is of.
    StencilBit,
}

/// Which of a multisampled source's samples a blit takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Takes {
    /// The first, as OpenGL takes one of integers, depths and stencils.
    First,
    /// Their average.
    Average,
    /// Each sample written takes the source's of its number.
    Each,
}

/// What a blit's blend is found by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Channels {
    writes: ColorWrites,
}

/// What a blit's depth and stencil block is found by: whether it writes the depth, and which bits of the stencil.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Aspects {
    depth: bool,
    stencil: u8,
}

/// The programs and blocks blits are drawn with, made at the first that needs each.
pub struct Blits<B: Gpu> {
    programs: HashMap<Shape, B::Program>,
    blends: HashMap<Channels, B::Blend>,
    depth_stencils: HashMap<Aspects, B::DepthStencil>,
    raster: Option<B::Raster>,
    layout: Option<B::VertexLayout>,
}

impl<B: Gpu> Default for Blits<B> {
    fn default() -> Self {
        Blits {
            programs: HashMap::new(),
            blends: HashMap::new(),
            depth_stencils: HashMap::new(),
            raster: None,
            layout: None,
        }
    }
}

const VERTEX_ENTRY: &str = "vs";
const FRAGMENT_ENTRY: &str = "fs";
/// The words of the program's uniform block.
const BLOCK_WORDS: usize = 8;

impl Shape {
    /// The program's WGSL. Its block holds where the source is read at a pixel's centre (`start` and
    /// `pace`, in texels), the slices read and how far the second counts, and the bit of a stencil.
    fn wgsl(self) -> String {
        let picture = SLOT_KINDS[SlotKind::Texture as usize].first_binding;
        let block = SLOT_KINDS[SlotKind::Uniform as usize].first_binding;
        let scalar = match self.kind {
            naga::ScalarKind::Sint => "i32",
            naga::ScalarKind::Uint => "u32",
            _ => "f32",
        };
        let multisampled = self.samples != 1;
        let texture = match (multisampled, self.volume) {
            (true, _) => "texture_multisampled_2d",
            (false, true) => "texture_3d",
            (false, false) => "texture_2d_array",
        };
        let load = match (multisampled, self.volume) {
            (true, _) => "textureLoad(picture, at, s)",
            (false, true) => "textureLoad(picture, vec3<i32>(at, z), 0)",
            (false, false) => "textureLoad(picture, at, z, 0)",
        };
        let texel = match self.linear {
            true => {
                "    let p = point - 0.5;
    let low = floor(p);
    let part = p - low;
    let at = vec2<i32>(low);
    let above = mix(load(at, z, s), load(at + vec2<i32>(1, 0), z, s), part.x);
    let below = mix(load(at + vec2<i32>(0, 1), z, s), load(at + 1, z, s), part.x);
    return mix(above, below, part.y);"
            }
            false => "    return load(vec2<i32>(floor(point)), z, s);",
        };
        let sample = match self.takes {
            Takes::First => "    let t = slices(point, 0);".into(),
            Takes::Each => "    let t = slices(point, i32(own));".into(),
            Takes::Average => format!(
                "    var t = vec4<f32>(0.0);
    for (var s = 0; s < {samples}; s++) {{ t += slices(point, s); }}
    t /= {samples}.0;",
                samples = self.samples
            ),
        };
        let slices = match self.volume && self.kind == naga::ScalarKind::Float {
            true => {
                "    return mix(texel(point, block.z.x, s), texel(point, block.z.y, s), block.next);"
            }
            false => "    return texel(point, block.z.x, s);",
        };
        let channel = |c: u8| match c {
            0..4 => format!("t[{c}]"),
            4 => format!("{scalar}(0)"),
            _ => format!("{scalar}(1)"),
        };
        let own = match self.takes {
            Takes::Each => ", @builtin(sample_index) own: u32",
            _ => "",
        };
        let (output, write) = match self.writes {
            Writes::Colour => (
                format!("-> @location(0) vec4<{scalar}> "),
                format!(
                    "    return vec4<{scalar}>({});",
                    self.swizzle.map(channel).join(", ")
                ),
            ),
            Writes::Depth => (
                "-> @builtin(frag_depth) f32 ".into(),
                "    return t.x;".into(),
            ),
            Writes::StencilBit => (
                String::new(),
                "    if (u32(t.x) & block.bit) == 0u { discard; }".into(),
            ),
        };
        format!(
            "struct Block {{ start: vec2<f32>, pace: vec2<f32>, z: vec2<i32>, next: f32, bit: u32 }}
@group(0) @binding({block}) var<uniform> block: Block;
@group(0) @binding({picture}) var picture: {texture}<{scalar}>;
@vertex fn {VERTEX_ENTRY}(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {{
    let corner = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
}}
fn load(place: vec2<i32>, z: i32, s: i32) -> vec4<{scalar}> {{
    let at = clamp(place, vec2<i32>(0), vec2<i32>(textureDimensions(picture).xy) - 1);
    return {load};
}}
fn texel(point: vec2<f32>, z: i32, s: i32) -> vec4<{scalar}> {{
{texel}
}}
fn slices(point: vec2<f32>, s: i32) -> vec4<{scalar}> {{
{slices}
}}
@fragment fn {FRAGMENT_ENTRY}(@builtin(position) at: vec4<f32>{own}) {output}{{
    let point = block.start + at.xy * block.pace;
{sample}
{write}
}}"
        )
    }
}

/// The entry point `entry` of the program `source`, which may run once a sample.
fn module_of(source: &str, entry: &str, stage: ShaderStage) -> Result<ShaderModule, String> {
    let module = naga::front::wgsl::parse_str(source).map_err(|e| e.emit_to_string(source))?;
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::MULTISAMPLED_SHADING,
    )
    .validate(&module)
    .map_err(|e| format!("a blit's program: {e:?}"))?;
    Ok(ShaderModule {
        module,
        info,
        entry_point: entry.into(),
        stage,
        key: *blake3::Hasher::new()
            .update(source.as_bytes())
            .update(entry.as_bytes())
            .finalize()
            .as_bytes(),
    })
}

impl<B: Gpu> Blits<B> {
    fn program(
        &mut self,
        backend: &mut B,
        shape: Shape,
        passing: &mut Passing<B>,
    ) -> Result<B::Program, String> {
        if let Some(program) = self.programs.get(&shape) {
            return Ok(program.clone());
        }
        let source = shape.wgsl();
        let mut shader = |entry, stage| {
            let made = backend
                .create_shader(&module_of(&source, entry, stage)?)
                .map_err(|e| format!("a blit's program: {e:?}"))?;
            Ok::<_, String>(passing.keep(made, Object::Shader))
        };
        let vertex = shader(VERTEX_ENTRY, ShaderStage::Vertex)?;
        let fragment = shader(FRAGMENT_ENTRY, ShaderStage::Fragment)?;
        let program = backend
            .create_program(&Program::Render {
                vertex: &vertex,
                fragment: Some(&fragment),
            })
            .map_err(|e| format!("a blit's program: {e:?}"))?;
        #[cfg(test)]
        made_for(&shape);
        self.programs.insert(shape, program.clone());
        Ok(program)
    }

    /// The blend writing the channels `writes` of each target.
    fn blend(&mut self, backend: &mut B, writes: ColorWrites) -> Result<B::Blend, String> {
        let key = Channels { writes };
        if let Some(blend) = self.blends.get(&key) {
            return Ok(blend.clone());
        }
        let blend = backend
            .create_blend(&BlendDesc {
                targets: [RenderTargetBlend {
                    blend: None,
                    writes,
                }; MAX_COLOR_TARGETS],
                same_for_all: true,
                alpha_to_coverage: false,
                logic_op: None,
            })
            .map_err(|e| format!("a blit's blend: {e:?}"))?;
        #[cfg(test)]
        made_for(&key);
        self.blends.insert(key, blend.clone());
        Ok(blend)
    }

    /// The block writing the program's depth and the bits of the stencil reference that `aspects` names.
    fn depth_stencil(
        &mut self,
        backend: &mut B,
        aspects: Aspects,
    ) -> Result<B::DepthStencil, String> {
        let Aspects {
            depth,
            stencil: bits,
        } = aspects;
        if let Some(block) = self.depth_stencils.get(&aspects) {
            return Ok(block.clone());
        }
        let replace = StencilFace {
            compare: CompareFn::Always,
            fail: StencilOp::Keep,
            depth_fail: StencilOp::Keep,
            pass: StencilOp::Replace,
        };
        let block = backend
            .create_depth_stencil(&DepthStencilDesc {
                depth_compare: depth.then_some(CompareFn::Always),
                depth_write: depth,
                stencil: (bits != 0).then_some((replace, replace)),
                stencil_read_mask: [u8::MAX; 2],
                stencil_write_mask: [bits; 2],
                depth_bounds: None,
            })
            .map_err(|e| format!("a blit's depth and stencil: {e:?}"))?;
        #[cfg(test)]
        made_for(&aspects);
        self.depth_stencils.insert(aspects, block.clone());
        Ok(block)
    }

    fn raster(&mut self, backend: &mut B) -> Result<B::Raster, String> {
        if let Some(raster) = &self.raster {
            return Ok(raster.clone());
        }
        let raster = backend
            .create_raster(&RasterDesc {
                fill: FillMode::Solid,
                cull: CullMode::None,
                front: FrontFace::CounterClockwise,
                depth_bias: 0,
                depth_bias_slope: 0,
                depth_bias_clamp: 0,
                depth_clip: true,
                scissor: true,
                line_width: 1.0f32.to_bits(),
                provoking: ProvokingVertex::First,
                depth_minus_one: false,
                sample_mask: u32::MAX,
            })
            .map_err(|e| format!("a blit's rasterizer: {e:?}"))?;
        Ok(self.raster.insert(raster).clone())
    }

    fn layout(&mut self, backend: &mut B) -> Result<B::VertexLayout, String> {
        if let Some(layout) = &self.layout {
            return Ok(layout.clone());
        }
        let layout = backend
            .create_vertex_layout(&VertexLayoutDesc {
                streams: [None; MAX_VERTEX_STREAMS],
                attributes: [None; MAX_VERTEX_STREAMS],
            })
            .map_err(|e| format!("a blit's vertices: {e:?}"))?;
        Ok(self.layout.insert(layout).clone())
    }

    /// Gives its objects back, with the context.
    pub fn release(&mut self, retired: &Retired<B>) {
        let Blits {
            programs,
            blends,
            depth_stencils,
            raster,
            layout,
        } = std::mem::take(self);
        let programs = programs.into_values().map(Object::Program);
        let blends = blends.into_values().map(Object::Blend);
        let blocks = depth_stencils.into_values().map(Object::DepthStencil);
        let objects = programs.chain(blends).chain(blocks);
        let rasters = raster.map(Object::Raster).into_iter();
        let layouts = layout.map(Object::VertexLayout).into_iter();
        for object in objects.chain(rasters).chain(layouts) {
            retire(retired, object);
        }
    }
}

/// One side of a blit: its texture, the format it is seen in, its level and its box.
#[derive(Clone, Copy)]
struct Side<'a, B: Gpu> {
    resource: &'a Arc<Resource<B>>,
    format: u32,
    level: u32,
    area: PipeBox,
}

impl<B: Gpu> Side<'_, B> {
    /// Whether its box is the whole of its level, one layer of it.
    fn is_whole(&self) -> bool {
        let side = |size: u32| i64::from((size >> self.level).max(1));
        let (area, template) = (&self.area, &self.resource.template);
        (area.x == 0 && area.y == 0 && area.depth == 1)
            && i64::from(area.width) == side(template.width0)
            && i64::from(area.height) == side(template.height0)
    }

    /// Whether it is seen in its texture's own format.
    fn is_own(&self) -> bool {
        self.format == self.resource.template.format.0
    }

    fn samples(&self) -> u32 {
        u32::from(self.resource.template.nr_samples).max(1)
    }
}

/// What a blit is beside its two sides.
struct Asked<'a> {
    mask: u32,
    linear: bool,
    first_sample: bool,
    scissor: Option<&'a wcontainers_gallium::ScissorState>,
    swizzle: Option<[u8; 4]>,
}

/// What blits draw with: the pass tracker, whose targets are put back after them, and what they made.
pub struct Blitter<'s, B: Gpu> {
    pub tracker: &'s mut PassTracker<B>,
    pub made: &'s mut Blits<B>,
    pub retired: &'s Retired<B>,
}

/// `pipe_context.blit`, which the render condition let through.
pub fn blit<B: Gpu>(
    with: &mut Blitter<'_, B>,
    backend: &mut B,
    info: &BlitInfo<'_, Resource<B>>,
) -> Result<(), String> {
    if info.num_window_rectangles != 0 || info.alpha_blend || info.dst_sample != 0 {
        return refused(format_args!(
            "a blit through window rectangles, blended or into one sample (the screen reports none)"
        ));
    }
    let source = Side {
        resource: info.src.resource.ok_or("a blit from no texture")?,
        format: info.src.format.0,
        level: info.src.level,
        area: info.src.box_,
    };
    let target = Side {
        resource: info.dst.resource.ok_or("a blit into no texture")?,
        format: info.dst.format.0,
        level: info.dst.level,
        area: info.dst.box_,
    };
    let asked = Asked {
        mask: info.mask,
        linear: info.filter == values::TexFilter::PIPE_TEX_FILTER_LINEAR,
        first_sample: info.sample0_only,
        scissor: info.scissor_enable.then_some(&info.scissor),
        swizzle: info.swizzle_enable.then_some(info.swizzle),
    };
    let layered = |side: &Side<'_, B>| !side.resource.layers().is_empty();
    if !layered(&source) && !layered(&target) {
        return one(with, backend, &source, &target, &asked);
    }
    // A texture held a layer a resource, layer by layer.
    if source.area.depth != target.area.depth {
        return refused(format_args!(
            "a blit scaling the layers of a multisampled array"
        ));
    }
    for i in 0..target.area.depth {
        let layer = |side: &Side<'_, B>| -> Result<(Option<Arc<Resource<B>>>, PipeBox), String> {
            let z = side.area.z + i;
            let of = side.resource.layers();
            let held = usize::try_from(z).ok().and_then(|z| of.get(z)).cloned();
            if held.is_none() && !of.is_empty() {
                return Err("a blit of a layer past a multisampled array's".into());
            }
            let z = if held.is_some() { 0 } else { z };
            Ok((
                held,
                PipeBox {
                    z,
                    depth: 1,
                    ..side.area
                },
            ))
        };
        let ((from, from_area), (to, to_area)) = (layer(&source)?, layer(&target)?);
        let source = Side {
            resource: from.as_ref().unwrap_or(source.resource),
            area: from_area,
            ..source
        };
        let target = Side {
            resource: to.as_ref().unwrap_or(target.resource),
            area: to_area,
            ..target
        };
        one(with, backend, &source, &target, &asked)?;
    }
    Ok(())
}

/// A blit between two textures each held whole.
fn one<B: Gpu>(
    with: &mut Blitter<'_, B>,
    backend: &mut B,
    source: &Side<'_, B>,
    target: &Side<'_, B>,
    asked: &Asked<'_>,
) -> Result<(), String> {
    with.tracker
        .close(backend)
        .map_err(|e| format!("closing a pass: {e:?}"))?;
    let plain = asked.mask == COLOUR
        && asked.scissor.is_none()
        && asked.swizzle.is_none()
        && !asked.first_sample;
    if plain && (whole_resolve(backend, source, target) || bit_copy(backend, source, target)?) {
        return Ok(());
    }
    let sources = [
        (COLOUR, Writes::Colour),
        (DEPTH, Writes::Depth),
        (STENCIL, Writes::StencilBit),
    ];
    for (part, writes) in sources {
        if asked.mask & part != 0 {
            drawn(with, backend, source, target, asked, writes)?;
        }
    }
    Ok(())
}

/// Resolves a whole multisampled level's layer into a single-sampled one of its size and format
/// by the back end's own resolve, where the blit is that and nothing more; false for any other.
fn whole_resolve<B: Gpu>(backend: &mut B, source: &Side<'_, B>, target: &Side<'_, B>) -> bool {
    let (Some((from, from_desc)), Some((to, to_desc)), Some(format)) = (
        source.resource.texture(),
        target.resource.texture(),
        crate::format::format(source.format),
    ) else {
        return false;
    };
    // The host resolves only formats it averages; a draw takes the rest (integers, one sample of
    // each pixel, as OpenGL resolves them).
    let resolves = backend.caps().formats.uses[format as usize].contains(FormatUse::RESOLVE);
    let (a, b) = (&source.area, &target.area);
    let plain = resolves
        && source.samples() != 1
        && target.samples() == 1
        && source.format == target.format
        && source.is_own()
        && target.is_own()
        && (a.width, a.height) == (b.width, b.height)
        && source.is_whole()
        && target.is_whole();
    if !plain {
        return false;
    }
    // A multisampled level is of a flat texture's; one of a volume texture resolved into is a slice.
    let region = |texture, desc: &TextureDesc, level, z: i16| {
        corner::<B>(
            texture,
            desc.dimension,
            level,
            [0, 0, z.unsigned_abs().into()],
        )
    };
    backend.resolve(
        &region(from, from_desc, source.level, a.z),
        &region(to, to_desc, target.level, b.z),
        format,
    );
    true
}

/// Copies texels unchanged where the blit is a copy of their bits and nothing more: one format
/// for both sides, whose texels are as large as each texture's, unscaled and single-sampled, and
/// either integer or seen in another format than a texture's own and not sRGB (st/mesa's image
/// copies between formats of one size, seen as one canonical format, which a blit carries bit for
/// bit); false for any other. No view of a texture in another format is needed for it.
fn bit_copy<B: Gpu>(
    backend: &mut B,
    source: &Side<'_, B>,
    target: &Side<'_, B>,
) -> Result<bool, String> {
    let (Some((from, from_desc)), Some((to, to_desc)), Some(format)) = (
        source.resource.texture(),
        target.resource.texture(),
        crate::format::format(source.format),
    ) else {
        return Ok(false);
    };
    let facts = &FORMAT_FACTS[format as usize];
    let one_texel = |f: Format| {
        let theirs = &FORMAT_FACTS[f as usize];
        theirs.block == (1, 1, facts.block.2) && !theirs.depth_stencil
    };
    let reinterprets = !source.is_own() || !target.is_own();
    let exact = matches!(facts.kind, FormatKind::Uint | FormatKind::Sint)
        || reinterprets && facts.linear == format;
    let (a, b) = (&source.area, &target.area);
    let plain = source.format == target.format
        && exact
        && [from_desc, to_desc]
            .iter()
            .all(|d| one_texel(d.format) && d.samples == 1)
        && a.width > 0
        && a.height > 0
        && a.depth > 0
        && (a.width, a.height, a.depth) == (b.width, b.height, b.depth);
    if !plain {
        return Ok(false);
    }
    let at = |texture, desc: &TextureDesc, level, area: &PipeBox| {
        let [x, y] = [area.x, area.y].map(i32::unsigned_abs);
        corner::<B>(
            texture,
            desc.dimension,
            level,
            [x, y, area.z.unsigned_abs().into()],
        )
    };
    let copied = copy_bits(
        backend,
        (&at(from, from_desc, source.level, a), from_desc.format),
        (&at(to, to_desc, target.level, b), to_desc.format),
        Extent {
            width: a.width.unsigned_abs(),
            height: a.height.unsigned_abs(),
            depth_or_layers: u32::from(a.depth.unsigned_abs()),
        },
    );
    copied.map(|()| true)
}

/// How one axis of a blit goes: the pixels it covers, and where the source is read at pixel
/// coordinate `x`: `from + x * step`. Either side may run backwards.
fn axis(source: (i32, i32), target: (i32, i32)) -> Option<(i32, i32, f32, f32)> {
    let ((at, length), (first, size)) = (source, target);
    if size == 0 || length == 0 {
        return None;
    }
    let step = length as f32 / size as f32;
    let from = at as f32 - first as f32 * step;
    let (low, high) = (first.min(first + size), first.max(first + size));
    Some((low, high, from, step))
}

/// The view of the source's level a blit reads: its colour or depth, or its stencil.
fn seen<B: Gpu>(
    backend: &mut B,
    retired: &Retired<B>,
    source: &Side<'_, B>,
    stencil: bool,
) -> SamplerView<B> {
    let format = match (stencil, source.format) {
        (true, PIPE_FORMAT_Z24_UNORM_S8_UINT) => PIPE_FORMAT_X24S8_UINT,
        (true, PIPE_FORMAT_Z32_FLOAT_S8X24_UINT) => PIPE_FORMAT_X32_S8X24_UINT,
        (_, format) => format,
    };
    let template = &source.resource.template;
    let volume = template.target.0 == PIPE_TEXTURE_3D;
    let multisampled = source.samples() != 1;
    views::create(
        backend,
        retired,
        source.resource,
        &SamplerViewTemplate {
            format: values::Format(format),
            astc_decode_format: 0,
            is_tex2d_from_buf: false,
            target: match (volume, multisampled) {
                (true, _) => values::TextureTarget::PIPE_TEXTURE_3D,
                (false, true) => values::TextureTarget::PIPE_TEXTURE_2D,
                (false, false) => values::TextureTarget::PIPE_TEXTURE_2D_ARRAY,
            },
            swizzle_r: values::Swizzle::PIPE_SWIZZLE_X,
            swizzle_g: values::Swizzle::PIPE_SWIZZLE_Y,
            swizzle_b: values::Swizzle::PIPE_SWIZZLE_Z,
            swizzle_a: values::Swizzle::PIPE_SWIZZLE_W,
            u: SamplerViewU {
                tex: SamplerViewUTex {
                    first_layer: 0,
                    last_layer: u32::from(template.array_size).saturating_sub(1),
                    first_level: source.level,
                    last_level: source.level,
                    min_lod_clamp: 0.0,
                },
                buf: SamplerViewUBuf { offset: 0, size: 0 },
                tex2d_from_buf: Tex2dFromBuf {
                    offset: 0,
                    row_stride: 0,
                    width: 0,
                    height: 0,
                },
            },
        },
    )
}

/// A blit drawn: each layer or slice of the destination's box by a triangle over the box's pixels.
fn drawn<B: Gpu>(
    with: &mut Blitter<'_, B>,
    backend: &mut B,
    source: &Side<'_, B>,
    target: &Side<'_, B>,
    asked: &Asked<'_>,
    writes: Writes,
) -> Result<(), String> {
    let (a, b) = (&source.area, &target.area);
    let (Some(across), Some(down), Some(deep)) = (
        axis((a.x, a.width), (b.x, b.width)),
        axis((a.y, a.height), (b.y, b.height)),
        axis((a.z.into(), a.depth.into()), (b.z.into(), b.depth.into())),
    ) else {
        return Ok(());
    };
    let limits = asked.scissor.map_or([0, i64::MAX, 0, i64::MAX], |s| {
        [s.minx, s.maxx, s.miny, s.maxy].map(i64::from)
    });
    let clipped = |low: i32, high: i32, least: i64, most: i64| {
        let low = i64::from(low).max(least);
        let high = i64::from(high).min(most);
        u32::try_from(low).ok().zip(u32::try_from(high - low).ok())
    };
    let (Some((x, width)), Some((y, height))) = (
        clipped(across.0, across.1, limits[0], limits[1]),
        clipped(down.0, down.1, limits[2], limits[3]),
    ) else {
        return Ok(());
    };
    let area = ScissorRect {
        x,
        y,
        width,
        height,
    };
    let stencil = writes == Writes::StencilBit;
    let view = seen(backend, with.retired, source, stencil);
    view.copy_texels(backend)?;
    let samples = [source.samples(), target.samples()];
    let float = view.sampled == naga::ScalarKind::Float && writes == Writes::Colour;
    let shape = Shape {
        writes,
        kind: view.sampled,
        volume: source.resource.template.target.0 == PIPE_TEXTURE_3D,
        samples: samples[0],
        takes: match samples {
            [1, _] => Takes::First,
            [from, to] if from == to => Takes::Each,
            [_, 1] if float && !asked.first_sample => Takes::Average,
            _ => Takes::First,
        },
        linear: asked.linear && float,
        swizzle: asked.swizzle.unwrap_or([0, 1, 2, 3]),
    };
    if shape.takes == Takes::Each && !backend.caps().features.contains(Features::SAMPLE_SHADING) {
        return refused(format_args!(
            "a blit between multisampled textures on a back end that runs no program per sample"
        ));
    }
    let channels = match writes {
        Writes::Colour => crate::states::writes(asked.mask),
        Writes::Depth | Writes::StencilBit => ColorWrites::empty(),
    };
    backend.record_slow_path(match writes {
        Writes::Colour => SlowPath::CopyThroughBuffer,
        Writes::Depth => SlowPath::DepthWrittenByDraw,
        Writes::StencilBit => SlowPath::StencilWrittenByDraw,
    });
    let all = Drawing {
        view: &view,
        shape,
        channels,
        target,
        area,
    };
    let kept = with.tracker.targets().cloned();
    let mut done = Ok(());
    for layer in (deep.0..deep.1).filter_map(|layer| u32::try_from(layer).ok()) {
        // Where the slice's middle falls in the source, as its first and next slices and the share
        // of the next.
        let middle = deep.2 + (layer as f32 + 0.5) * deep.3;
        let (first, share) = match shape.volume && shape.linear {
            true => (
                (middle - 0.5).floor(),
                (middle - 0.5) - (middle - 0.5).floor(),
            ),
            false => (middle.floor(), 0.0),
        };
        let last = (u32::from(source.resource.template.depth0) >> source.level).max(1) as f32 - 1.0;
        let within = |z: f32| match shape.volume {
            true => z.clamp(0.0, last) as i32,
            false => z as i32,
        };
        let block = Block {
            from: [across.2, down.2],
            step: [across.3, down.3],
            z: [within(first), within(first + 1.0)],
            share,
        };
        done = done.and_then(|()| slice(with, backend, &all, layer, &block));
    }
    let back = with.tracker.put_back(backend, kept);
    done?;
    back.map_err(|e| format!("the framebuffer's targets: {e:?}"))
}

/// What one slice of a blit reads of its source.
struct Block {
    from: [f32; 2],
    step: [f32; 2],
    z: [i32; 2],
    share: f32,
}

impl Block {
    /// As the program holds it, for the stencil bit `bit`.
    fn bytes(&self, bit: u32) -> Vec<u8> {
        let [from, step] = [self.from, self.step].map(|v| v.map(f32::to_bits));
        let z = self.z.map(i32::cast_unsigned);
        let share = self.share.to_bits();
        let words: [u32; BLOCK_WORDS] =
            [from[0], from[1], step[0], step[1], z[0], z[1], share, bit];
        words.into_iter().flat_map(u32::to_le_bytes).collect()
    }
}

/// A picture drawn over the pixels `area` of a target of `size`.
struct Painted<'a, B: Gpu> {
    shape: Shape,
    channels: ColorWrites,
    view: &'a B::TextureView,
    size: (u32, u32),
    area: ScissorRect,
}

impl<B: Gpu> Blits<B> {
    /// Draws `painted` in the open pass, read of its source as `block` says, for the stencil bit
    /// `bit`, none for another part.
    fn paint(
        &mut self,
        backend: &mut B,
        passing: &mut Passing<B>,
        painted: &Painted<'_, B>,
        block: &Block,
        bit: u8,
    ) -> Result<(), String> {
        let failed = |e| format!("a blit: {e:?}");
        let program = self.program(backend, painted.shape, passing)?;
        let blend = self.blend(backend, painted.channels)?;
        let depth = painted.shape.writes == Writes::Depth;
        let depth_stencil = self.depth_stencil(
            backend,
            Aspects {
                depth,
                stencil: bit,
            },
        )?;
        let raster = self.raster(backend)?;
        let layout = self.layout(backend)?;
        let bytes = block.bytes(bit.into());
        let align = backend.caps().limits.min_uniform_offset_alignment;
        let mut offset = [0];
        let ring = backend
            .write_buffer_ring(RingKind::Data, &[&bytes], align, &mut offset)
            .map_err(failed)?;
        let entry = |kind: SlotKind, resource| BindingEntry {
            binding: SLOT_KINDS[kind as usize].first_binding,
            stages: StageSet::FRAGMENT,
            resource,
        };
        let set = backend
            .create_binding_set(&[
                entry(
                    SlotKind::Uniform,
                    BindingResource::UniformBuffer(BufferRange {
                        buffer: &ring,
                        offset: offset[0],
                        size: bytes.len() as u64,
                    }),
                ),
                entry(SlotKind::Texture, BindingResource::Texture(painted.view)),
            ])
            .map_err(failed)?;
        let set = passing.keep(set, Object::BindingSet);
        let (width, height) = painted.size;
        backend.draw(&DrawCall {
            program: &program,
            blend: &blend,
            depth_stencil: &depth_stencil,
            raster: &raster,
            vertex_layout: &layout,
            bindings: [Some(&set), None, None, None],
            vertex_buffers: &[],
            index: None,
            topology: Topology::TriangleList,
            restart: false,
            viewports: &[Viewport::full(width, height)],
            scissors: &[painted.area],
            blend_constant: [0; 4],
            stencil_reference: [u8::MAX; 2],
            immediates: &[],
            range: DrawRange::Vertices {
                first: 0,
                count: TRIANGLE_VERTICES,
                first_instance: 0,
                instances: 1,
            },
        });
        Ok(())
    }

    /// Draws the picture `view` sees, a layer of colours as an array of one, over the open pass's
    /// one target, as large.
    pub fn show(
        &mut self,
        backend: &mut B,
        passing: &mut Passing<B>,
        view: &B::TextureView,
        (width, height): (u32, u32),
    ) -> Result<(), String> {
        let painted = Painted {
            shape: Shape {
                writes: Writes::Colour,
                kind: naga::ScalarKind::Float,
                volume: false,
                samples: 1,
                takes: Takes::First,
                linear: false,
                swizzle: [0, 1, 2, 3],
            },
            channels: ColorWrites::all(),
            view,
            size: (width, height),
            area: ScissorRect {
                x: 0,
                y: 0,
                width,
                height,
            },
        };
        let block = Block {
            from: [0.0; 2],
            step: [1.0; 2],
            z: [0; 2],
            share: 0.0,
        };
        self.paint(backend, passing, &painted, &block, 0)
    }
}

/// What every slice of a blit is drawn with and into.
struct Drawing<'a, B: Gpu> {
    view: &'a SamplerView<B>,
    shape: Shape,
    channels: ColorWrites,
    target: &'a Side<'a, B>,
    /// The pixels of each layer drawn.
    area: ScissorRect,
}

/// Draws one slice of a blit into layer `layer` of its target.
fn slice<B: Gpu>(
    with: &mut Blitter<'_, B>,
    backend: &mut B,
    all: &Drawing<'_, B>,
    layer: u32,
    block: &Block,
) -> Result<(), String> {
    let failed = |e| format!("a blit: {e:?}");
    let attached = Attached {
        resource: Arc::clone(all.target.resource),
        format: all.target.format,
        level: all.target.level,
        first_layer: layer,
        last_layer: layer,
    };
    let mut framebuffer = Framebuffer::default();
    match all.shape.writes {
        Writes::Colour => framebuffer.colors = vec![Some(attached)],
        Writes::Depth | Writes::StencilBit => framebuffer.depth = Some(attached),
    }
    let mut passing = Passing::new(with.retired);
    let mut twins = Vec::new();
    let (targets, views, _) = framebuffer.layer_targets(backend, 0, &mut twins, with.retired)?;
    (framebuffer.views, framebuffer.twins) = (views, twins);
    for object in framebuffer.objects() {
        passing.hold(object);
    }
    let size = targets.colors[0].as_ref().map_or_else(
        || targets.depth.as_ref().map(|t| (t.width, t.height)),
        |c| Some((c.target.width, c.target.height)),
    );
    let (wide, high) = size.unwrap_or_default();
    framebuffer.copy_into_twins(with.tracker, backend)?;
    with.tracker.set_targets(backend, targets).map_err(failed)?;
    // The stencil is cleared within the blit, then each bit of it set where the source has it.
    let bits: Vec<u8> = match all.shape.writes {
        Writes::StencilBit => (0..u8::BITS).map(|bit| 1 << bit).collect(),
        Writes::Colour | Writes::Depth => vec![0],
    };
    if all.shape.writes == Writes::StencilBit {
        clear_stencil(backend, &framebuffer, all.area)?;
    }
    let painted = Painted {
        shape: all.shape,
        channels: all.channels,
        view: all.view.view()?,
        size: (wide, high),
        area: all.area,
    };
    for bit in bits {
        with.tracker.before_draw(backend, &[]).map_err(failed)?;
        with.made
            .paint(backend, &mut passing, &painted, block, bit)?;
    }
    framebuffer.copy_back_twins(with.tracker, backend)?;
    with.tracker.close(backend).map_err(failed)
}

/// Clears the stencil of `framebuffer`'s depth and stencil target within `area` (outside a pass).
fn clear_stencil<B: Gpu>(
    backend: &mut B,
    framebuffer: &Framebuffer<B>,
    area: ScissorRect,
) -> Result<(), String> {
    let surface = framebuffer
        .depth
        .as_ref()
        .ok_or("a stencil blit into no stencil")?;
    let (view, format) = crate::framebuffer::surface_view(backend, surface, surface.first_layer)?;
    let value = wcontainers_gpu::ClearValue::DepthStencil {
        depth: None,
        stencil: Some(0),
    };
    let cleared = backend.clear_rects(&view, format, value, &[area]);
    backend.destroy(Object::TextureView(view));
    cleared.map_err(|e| format!("a blit's stencil: {e:?}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::draw::tests::Own;
    use wcontainers_gpu_conformance::apart_by_field;

    apart_by_field! { [Own] Shape: writes kind volume samples takes linear swizzle; }
    apart_by_field! { [Own] Channels: writes; }
    apart_by_field! { [Own] Aspects: depth stencil; }

    /// Every shape's program is WGSL a back end takes: each part written, from each kind and number of samples, from a layer
    /// or slices, filtered or not, and rearranged with zeros and ones.
    #[test]
    fn every_blits_program_is_valid() {
        use naga::ScalarKind::{Float, Sint, Uint};
        let mut made = std::collections::HashSet::new();
        for (writes, kind) in [
            (Writes::Colour, Float),
            (Writes::Colour, Uint),
            (Writes::Colour, Sint),
            (Writes::Depth, Float),
            (Writes::StencilBit, Uint),
        ] {
            let float = kind == Float && writes == Writes::Colour;
            let kinds = [
                (1, false, Takes::First),
                (1, true, Takes::First),
                (4, false, Takes::First),
                (4, false, Takes::Each),
                (4, false, Takes::Average),
            ];
            for (samples, volume, takes) in kinds {
                for linear in [false, true] {
                    if (linear || takes == Takes::Average) && !float {
                        continue;
                    }
                    let shape = Shape {
                        writes,
                        kind,
                        volume,
                        samples,
                        takes,
                        linear,
                        swizzle: [2, 4, 5, 0],
                    };
                    for (entry, stage) in [
                        (VERTEX_ENTRY, ShaderStage::Vertex),
                        (FRAGMENT_ENTRY, ShaderStage::Fragment),
                    ] {
                        let source = shape.wgsl();
                        let module = module_of(&source, entry, stage)
                            .unwrap_or_else(|e| panic!("{shape:?}: {e}"));
                        let named = |e: &naga::EntryPoint| e.name == entry;
                        assert!(module.module.entry_points.iter().any(named));
                        // A back end keeps what it makes of a module by its key.
                        assert!(made.insert(module.key), "{shape:?}: a key of another");
                    }
                }
            }
        }
        assert_eq!(made.len(), 2 * 26);
    }

    /// An axis reads its source at each pixel's centre from its box's start by the boxes' ratio, forwards or back, and a box of no
    /// length covers nothing.
    #[test]
    fn an_axis_goes_from_box_to_box() {
        for (source, target, want) in [
            ((3, 4), (10, 8), Some((10, 18, -2.0, 0.5))),
            ((7, -4), (10, 4), Some((10, 14, 17.0, -1.0))),
            ((3, 4), (18, -8), Some((10, 18, 12.0, -0.5))),
            ((3, 0), (10, 8), None),
            ((3, 4), (10, 0), None),
        ] {
            assert_eq!(axis(source, target), want, "{source:?} to {target:?}");
        }
    }
}
