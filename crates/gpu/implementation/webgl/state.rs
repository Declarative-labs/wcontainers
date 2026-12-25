//! The GL values the back end last set, and each block as the GL values it stands for, converted once
//! when the block is made. A block is applied only when its handle differs from the last one applied,
//! and then only the values that differ from what GL holds are set.

use wcontainers_gpu::{
    MAX_COLOR_TARGETS, resource::CompareFn, state::BlendDesc, state::BlendFactor, state::BlendOp,
    state::CullMode, state::DepthStencilDesc, state::FillMode, state::FrontFace,
    state::ProvokingVertex, state::RasterDesc, state::RenderTargetBlend, state::StencilFace,
    state::StencilOp, state::StepMode, state::Topology, state::VertexFormat,
    state::VertexLayoutDesc,
};

use crate::format;
use wcontainers_opengl_es::OpenGlEs;
use wcontainers_opengl_es::constants as gles;

/// What GL holds now, for the values blocks and draws set.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GlValues {
    /// Per colour target: blending, its equation and factors, and the write mask. Only the first `drawn` stand for GL's.
    pub(crate) targets: [GlTarget; MAX_COLOR_TARGETS],
    /// How many colour targets the context draws into: it holds no values of any other, and calls naming one fail.
    pub(crate) drawn: usize,
    pub(crate) alpha_to_coverage: bool,
    pub(crate) depth_test: bool,
    pub(crate) depth_func: u32,
    pub(crate) depth_mask: bool,
    pub(crate) stencil_test: bool,
    /// The compare per face (front, back), then the reference and read mask both faces share
    /// (WebGL takes no other).
    pub(crate) stencil_func: ([u32; 2], u8, u8),
    /// Per face: fail, depth fail, pass.
    pub(crate) stencil_op: [[u32; 3]; 2],
    pub(crate) stencil_write_mask: u8,
    pub(crate) cull: Option<u32>,
    /// The face GL culls when culling is on, which it keeps while culling is off.
    pub(crate) cull_face: u32,
    pub(crate) front_face: u32,
    /// Slope factor, constant units and clamp, when the offset is on.
    pub(crate) polygon_offset: Option<(f32, f32, f32)>,
    /// The slope factor, constant units and clamp GL holds, which it keeps while the offset is off
    /// (`polygonOffset` sets a clamp of zero, as EXT_polygon_offset_clamp says).
    pub(crate) offset: (f32, f32, f32),
    /// Whether the line offset is on (WEBGL_polygon_mode).
    pub(crate) line_offset: bool,
    pub(crate) fill_lines: bool,
    pub(crate) depth_clamp: bool,
    pub(crate) scissor_test: bool,
    pub(crate) viewport: [i32; 4],
    pub(crate) depth_range: [f32; 2],
    pub(crate) scissor: [i32; 4],
    pub(crate) blend_color: [f32; 4],
    pub(crate) clip_depth: u32,
    pub(crate) provoking: u32,
}

impl GlValues {
    /// The initial values of a context drawing into `color_targets` colour targets, with the viewport and scissor
    /// unknown so the first draw sets them.
    pub(crate) fn initial(clip_depth: u32, color_targets: u32) -> GlValues {
        GlValues {
            targets: [GlTarget::OFF; MAX_COLOR_TARGETS],
            drawn: MAX_COLOR_TARGETS.min(color_targets as usize),
            alpha_to_coverage: false,
            depth_test: false,
            depth_func: gles::LESS,
            depth_mask: true,
            stencil_test: false,
            stencil_func: ([gles::ALWAYS; 2], 0, 0xff),
            stencil_op: [[gles::KEEP; 3]; 2],
            stencil_write_mask: 0xff,
            cull: None,
            cull_face: gles::BACK,
            front_face: gles::CCW,
            polygon_offset: None,
            offset: (0.0, 0.0, 0.0),
            line_offset: false,
            fill_lines: false,
            depth_clamp: false,
            scissor_test: false,
            viewport: [i32::MIN; 4],
            depth_range: [0.0, 1.0],
            scissor: [i32::MIN; 4],
            blend_color: [0.0; 4],
            clip_depth,
            provoking: gles::LAST_VERTEX_CONVENTION,
        }
    }

    /// The values of each colour target GL holds some of.
    fn drawn_targets(&mut self) -> &mut [GlTarget] {
        &mut self.targets[..self.drawn]
    }
}

/// Sets `field` to `value` with `set` when they differ.
macro_rules! set_if {
    ($field:expr, $value:expr, $set:expr) => {{
        let value = $value;
        if $field != value {
            $field = value;
            $set(value);
        }
    }};
}

fn enable(gl: &impl OpenGlEs, cap: u32, on: bool) {
    if on { gl.enable(cap) } else { gl.disable(cap) }
}

/// One colour target's blending and write mask.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GlTarget {
    pub(crate) on: bool,
    pub(crate) equation: [u32; 2],
    pub(crate) func: [u32; 4],
    pub(crate) mask: [bool; 4],
}

impl GlTarget {
    /// GL's initial values: no blending, every channel written.
    pub(crate) const OFF: GlTarget = GlTarget {
        on: false,
        equation: [gles::FUNC_ADD; 2],
        func: [gles::ONE, gles::ZERO, gles::ONE, gles::ZERO],
        mask: [true; 4],
    };

    fn new(t: &RenderTargetBlend) -> GlTarget {
        use wcontainers_gpu::state::ColorWrites as C;
        let w = t.writes;
        let mask = [
            w.contains(C::R),
            w.contains(C::G),
            w.contains(C::B),
            w.contains(C::A),
        ];
        match t.blend {
            Some((c, a)) => GlTarget {
                on: true,
                equation: [op(c.op), op(a.op)],
                func: [factor(c.src), factor(c.dst), factor(a.src), factor(a.dst)],
                mask,
            },
            None => GlTarget {
                mask,
                ..GlTarget::OFF
            },
        }
    }
}

/// A blend block as the GL values it stands for.
#[derive(Debug)]
pub struct GlBlend {
    targets: [GlTarget; MAX_COLOR_TARGETS],
    alpha_to_coverage: bool,
    /// Whether a factor reads the fragment's second output.
    pub second_source: bool,
}

impl GlBlend {
    /// `create_blend` has refused what the context lacks.
    pub fn new(d: &BlendDesc) -> GlBlend {
        let targets = if d.same_for_all {
            [GlTarget::new(&d.targets[0]); MAX_COLOR_TARGETS]
        } else {
            d.targets.each_ref().map(GlTarget::new)
        };
        GlBlend {
            targets,
            alpha_to_coverage: d.alpha_to_coverage,
            second_source: d
                .targets
                .iter()
                .filter_map(|t| t.blend)
                .any(|(c, a)| [c.src, c.dst, a.src, a.dst].into_iter().any(second_source)),
        }
    }
}

/// Sets every target's `T` to `value` by one call for all targets, when any differs.
fn all_targets<T: PartialEq + Copy>(
    v: &mut GlValues,
    value: T,
    field: fn(&mut GlTarget) -> &mut T,
    set: impl FnOnce(T),
) {
    let targets = v.drawn_targets();
    if targets.iter_mut().any(|t| *field(t) != value) {
        set(value);
        for t in targets {
            *field(t) = value;
        }
    }
}

/// Sets every target to `t` by GL's calls for all targets, only where they differ.
pub(crate) fn uniform(gl: &impl OpenGlEs, v: &mut GlValues, t: &GlTarget) {
    all_targets(v, t.on, |x| &mut x.on, |on| enable(gl, gles::BLEND, on));
    if t.on {
        all_targets(
            v,
            t.equation,
            |x| &mut x.equation,
            |e| gl.blend_equation_separate(e[0], e[1]),
        );
        all_targets(
            v,
            t.func,
            |x| &mut x.func,
            |f| gl.blend_func_separate(f[0], f[1], f[2], f[3]),
        );
    }
    all_targets(
        v,
        t.mask,
        |x| &mut x.mask,
        |m| gl.color_mask(m[0], m[1], m[2], m[3]),
    );
}

/// The channels a draw leaves, [`format::CHANNELS`] bits a target from the first, each from red: those
/// of `lacking`, and every one of each of the pass's `targets` the program has no output for, which
/// WebGL refuses to draw into (`written` and `targets` hold a bit a slot). Slots without a target
/// follow the pass's first.
pub(crate) fn unwritten(lacking: u32, targets: u8, written: u8) -> u32 {
    if targets & !written == 0 {
        return lacking;
    }
    let first = targets.trailing_zeros() as usize;
    (0..MAX_COLOR_TARGETS).fold(lacking, |all, i| {
        let slot = if targets >> i & 1 != 0 { i } else { first };
        let left = if written >> slot & 1 != 0 { 0 } else { 0xf };
        all | left << (i * format::CHANNELS)
    })
}

/// Applies `b`, leaving the channels of `unwritten` as [`unwritten`] gives them. False, with nothing
/// changed, where its targets then differ and the context sets them only together, not
/// `independent`ly.
pub(crate) fn blend(
    gl: &impl OpenGlEs,
    v: &mut GlValues,
    b: &GlBlend,
    unwritten: u32,
    independent: bool,
) -> bool {
    let masked;
    let targets = if unwritten == 0 {
        &b.targets
    } else {
        masked = core::array::from_fn::<_, MAX_COLOR_TARGETS, _>(|i| {
            let mut t = b.targets[i];
            for (c, on) in t.mask.iter_mut().enumerate() {
                if unwritten >> (i * format::CHANNELS + c) & 1 != 0 {
                    *on = false;
                }
            }
            t
        });
        &masked
    };
    if targets[..v.drawn].iter().all(|t| *t == targets[0]) {
        uniform(gl, v, &targets[0]);
    } else if !independent {
        return false;
    } else {
        for (i, (t, x)) in targets.iter().zip(v.drawn_targets()).enumerate() {
            let i = i as u32;
            set_if!(x.on, t.on, |on| if on {
                gl.enablei_oes(gles::BLEND, i)
            } else {
                gl.disablei_oes(gles::BLEND, i)
            });
            if t.on {
                set_if!(x.equation, t.equation, |e: [u32; 2]| gl
                    .blend_equation_separatei_oes(i, e[0], e[1]));
                set_if!(x.func, t.func, |f: [u32; 4]| gl
                    .blend_func_separatei_oes(i, f[0], f[1], f[2], f[3]));
            }
            set_if!(x.mask, t.mask, |m: [bool; 4]| gl
                .color_maski_oes(i, m[0], m[1], m[2], m[3]));
        }
    }
    set_if!(v.alpha_to_coverage, b.alpha_to_coverage, |on| enable(
        gl,
        gles::SAMPLE_ALPHA_TO_COVERAGE,
        on
    ));
    true
}

/// A depth and stencil block as the GL values it stands for.
#[derive(Debug)]
pub struct GlDepthStencil {
    depth_func: Option<u32>,
    depth_mask: bool,
    stencil: Option<GlStencil>,
}

/// Both faces' compare and operations (fail, depth fail, pass), with one read and one write mask, as
/// WebGL requires.
#[derive(Debug)]
struct GlStencil {
    compare: [u32; 2],
    ops: [[u32; 3]; 2],
    read_mask: u8,
    write_mask: u8,
}

impl GlDepthStencil {
    /// `create_depth_stencil` has refused per-face masks and depth bounds.
    pub fn new(d: &DepthStencilDesc) -> GlDepthStencil {
        let ops = |f: StencilFace| [stencil(f.fail), stencil(f.depth_fail), stencil(f.pass)];
        GlDepthStencil {
            depth_func: d.depth_compare.map(compare),
            depth_mask: d.depth_write,
            stencil: d.stencil.map(|(front, back)| GlStencil {
                compare: [compare(front.compare), compare(back.compare)],
                ops: [ops(front), ops(back)],
                read_mask: d.stencil_read_mask[0],
                write_mask: d.stencil_write_mask[0],
            }),
        }
    }
}

/// The depth and stencil block, with the draw's stencil reference (one for both faces, as WebGL
/// requires). Each face's compare and operations are set apart where they differ
/// (glStencilFuncSeparate, glStencilOpSeparate); GL's front face is the interface's (the raster block
/// sets the winding).
pub(crate) fn depth_stencil(
    gl: &impl OpenGlEs,
    v: &mut GlValues,
    d: &GlDepthStencil,
    reference: u8,
) {
    set_if!(v.depth_test, d.depth_func.is_some(), |on| enable(
        gl,
        gles::DEPTH_TEST,
        on
    ));
    if let Some(f) = d.depth_func {
        set_if!(v.depth_func, f, |f| gl.depth_func(f));
    }
    // GL writes no depth with the test off, as an absent test means in Direct3D.
    set_if!(v.depth_mask, d.depth_mask, |on| gl.depth_mask(on));
    set_if!(v.stencil_test, d.stencil.is_some(), |on| enable(
        gl,
        gles::STENCIL_TEST,
        on
    ));
    if let Some(s) = &d.stencil {
        let funcs = (s.compare, reference, s.read_mask);
        set_if!(v.stencil_func, funcs, |(c, r, m): ([u32; 2], u8, u8)| {
            if c[0] == c[1] {
                gl.stencil_func(c[0], i32::from(r), u32::from(m));
            } else {
                for (face, c) in [gles::FRONT, gles::BACK].into_iter().zip(c) {
                    gl.stencil_func_separate(face, c, i32::from(r), u32::from(m));
                }
            }
        });
        set_if!(v.stencil_op, s.ops, |o: [[u32; 3]; 2]| {
            if o[0] == o[1] {
                gl.stencil_op(o[0][0], o[0][1], o[0][2]);
            } else {
                for (face, o) in [gles::FRONT, gles::BACK].into_iter().zip(o) {
                    gl.stencil_op_separate(face, o[0], o[1], o[2]);
                }
            }
        });
        set_if!(v.stencil_write_mask, s.write_mask, |m: u8| gl
            .stencil_mask(u32::from(m)));
    }
}

/// A raster block as the GL values it stands for.
#[derive(Debug)]
pub struct GlRaster {
    cull: Option<u32>,
    front_face: u32,
    /// Slope factor, constant units and clamp, when the factor or the units are not zero.
    polygon_offset: Option<(f32, f32, f32)>,
    fill_lines: bool,
    depth_clamp: bool,
    scissor_test: bool,
    /// The window origin and the clip depth convention, where EXT_clip_control sets them.
    clip: Option<(u32, u32)>,
    provoking: u32,
}

impl GlRaster {
    /// Programs negate y (under GL's lower-left origin), which reverses every triangle's winding in
    /// window space; `clip_control` says EXT_clip_control sets the origin (lower-left) and the clip
    /// depth. `create_raster` has refused what the context lacks.
    pub fn new(d: &RasterDesc, clip_control: bool) -> GlRaster {
        let ccw = d.front != FrontFace::CounterClockwise;
        let bias = f32::from_bits(d.depth_bias);
        let slope = f32::from_bits(d.depth_bias_slope);
        let clamp = f32::from_bits(d.depth_bias_clamp);
        GlRaster {
            cull: match d.cull {
                CullMode::None => None,
                CullMode::Front => Some(gles::FRONT),
                CullMode::Back => Some(gles::BACK),
            },
            front_face: if ccw { gles::CCW } else { gles::CW },
            polygon_offset: (bias != 0.0 || slope != 0.0).then_some((slope, bias, clamp)),
            fill_lines: d.fill == FillMode::Line,
            depth_clamp: !d.depth_clip,
            scissor_test: d.scissor,
            clip: clip_control.then_some((
                gles::LOWER_LEFT_EXT,
                if d.depth_minus_one {
                    gles::NEGATIVE_ONE_TO_ONE_EXT
                } else {
                    gles::ZERO_TO_ONE_EXT
                },
            )),
            provoking: match d.provoking {
                ProvokingVertex::First => gles::FIRST_VERTEX_CONVENTION,
                ProvokingVertex::Last => gles::LAST_VERTEX_CONVENTION,
            },
        }
    }

    /// The vertex whose flat values the block's primitives take.
    pub fn provoking(&self) -> ProvokingVertex {
        if self.provoking == gles::FIRST_VERTEX_CONVENTION {
            ProvokingVertex::First
        } else {
            ProvokingVertex::Last
        }
    }
}

pub(crate) fn raster(gl: &impl OpenGlEs, v: &mut GlValues, r: &GlRaster) {
    if v.cull != r.cull {
        match r.cull {
            Some(face) => {
                if v.cull.is_none() {
                    enable(gl, gles::CULL_FACE, true);
                }
                set_if!(v.cull_face, face, |f| gl.cull_face(f));
            }
            None => enable(gl, gles::CULL_FACE, false),
        }
        v.cull = r.cull;
    }
    set_if!(v.front_face, r.front_face, |f| gl.front_face(f));
    if v.polygon_offset != r.polygon_offset {
        if v.polygon_offset.is_none() || r.polygon_offset.is_none() {
            enable(gl, gles::POLYGON_OFFSET_FILL, r.polygon_offset.is_some());
        }
        if let Some(offset) = r.polygon_offset {
            set_if!(v.offset, offset, |(factor, units, clamp)| if clamp != 0.0 {
                // EXT_polygon_offset_clamp, which `create_raster` asked for.
                let _ = gl.polygon_offset_clamp_ext(factor, units, clamp);
            } else {
                gl.polygon_offset(factor, units)
            });
        }
        v.polygon_offset = r.polygon_offset;
    }
    // WEBGL_polygon_mode, which `create_raster` asked for when a block draws lines; edges take the
    // offset as filled polygons do in Direct3D.
    set_if!(v.fill_lines, r.fill_lines, |lines| polygon_mode(
        gl,
        if lines {
            gles::LINE_ANGLE
        } else {
            gles::FILL_ANGLE
        }
    ));
    let line_offset = r.fill_lines && r.polygon_offset.is_some();
    set_if!(v.line_offset, line_offset, |on| enable(
        gl,
        gles::POLYGON_OFFSET_LINE_ANGLE,
        on
    ));
    // EXT_depth_clamp, which `create_raster` asked for when a block clamps.
    set_if!(v.depth_clamp, r.depth_clamp, |on| enable(
        gl,
        gles::DEPTH_CLAMP_EXT,
        on
    ));
    set_if!(v.scissor_test, r.scissor_test, |on| enable(
        gl,
        gles::SCISSOR_TEST,
        on
    ));
    if let Some((origin, depth)) = r.clip {
        set_if!(v.clip_depth, depth, |depth| {
            let _ = gl.clip_control_ext(origin, depth);
        });
    }
    set_if!(v.provoking, r.provoking, |mode| {
        let _ = gl.provoking_vertex_angle(mode);
    });
}

/// Fills polygons (`FILL_ANGLE`) or draws their edges (`LINE_ANGLE`), for both faces
/// (WEBGL_polygon_mode).
fn polygon_mode(gl: &impl OpenGlEs, mode: u32) {
    let _ = gl.polygon_mode_angle(gles::FRONT_AND_BACK, mode);
}

/// A vertex layout block as the attribute pointers it stands for.
#[derive(Debug)]
pub struct GlLayout {
    pub attributes: Vec<GlAttribute>,
    /// Two bits per location of [`conversion`]: draws with it use a program variant
    /// ([`wcontainers_gpu::slow::SlowPath::VertexFormatConverted`]); 0 when GL reads every attribute as
    /// stored.
    pub converted: u32,
}

/// One attribute's pointer, less its buffer and the draw's offsets.
#[derive(Clone, Copy, Debug)]
pub struct GlAttribute {
    pub location: u32,
    pub stream: usize,
    pub offset: u32,
    pub stride: u32,
    /// Whether the draw's first instance (else its base vertex) moves the stream.
    pub per_instance: bool,
    pub components: i32,
    pub ty: u32,
    pub normalized: bool,
    pub integer: bool,
    pub divisor: u32,
}

impl GlLayout {
    /// None when an attribute names a missing stream.
    pub fn new(d: &VertexLayoutDesc) -> Option<GlLayout> {
        let mut attributes = Vec::new();
        let mut converted = 0;
        for a in d.attributes.iter().flatten() {
            converted |= conversion(a.format) << (2 * a.location);
            let stream = d.streams.get(usize::from(a.stream)).copied().flatten()?;
            let (components, ty, normalized, integer) = attribute(a.format);
            // Stride 0 (one element for every vertex and instance) and step rate 0 never advance:
            // GL's stride 0 means tightly packed and its divisor 0 per vertex, so both take a divisor
            // no instance count reaches.
            let divisor = match stream.step {
                _ if stream.stride == 0 => crate::NEVER_ADVANCES,
                StepMode::Vertex => 0,
                StepMode::Instance(0) => crate::NEVER_ADVANCES,
                StepMode::Instance(n) => n,
            };
            attributes.push(GlAttribute {
                location: a.location,
                stream: usize::from(a.stream),
                offset: a.offset,
                stride: stream.stride,
                per_instance: matches!(stream.step, StepMode::Instance(_)),
                components,
                ty,
                normalized,
                integer,
                divisor,
            });
        }
        Some(GlLayout {
            attributes,
            converted,
        })
    }
}

/// Sets a draw of the back end's own into the viewport `rect`: no blending, alpha to coverage, tests or culling.
///
/// The caller opens the write masks and the scissor.
pub(crate) fn plain(gl: &impl OpenGlEs, v: &mut GlValues, rect: [i32; 4]) {
    all_targets(v, false, |t| &mut t.on, |on| enable(gl, gles::BLEND, on));
    set_if!(v.alpha_to_coverage, false, |on| enable(
        gl,
        gles::SAMPLE_ALPHA_TO_COVERAGE,
        on
    ));
    set_if!(v.fill_lines, false, |_| polygon_mode(gl, gles::FILL_ANGLE));
    set_if!(v.depth_test, false, |on| enable(gl, gles::DEPTH_TEST, on));
    set_if!(v.stencil_test, false, |on| enable(
        gl,
        gles::STENCIL_TEST,
        on
    ));
    if v.cull.is_some() {
        enable(gl, gles::CULL_FACE, false);
        v.cull = None;
    }
    set_if!(v.viewport, rect, |r: [i32; 4]| gl
        .viewport(r[0], r[1], r[2], r[3]));
}

/// Opens every channel of every target's write mask.
pub(crate) fn open_masks(gl: &impl OpenGlEs, v: &mut GlValues) {
    all_targets(
        v,
        [true; 4],
        |t| &mut t.mask,
        |m| gl.color_mask(m[0], m[1], m[2], m[3]),
    );
}

pub(crate) fn mode(t: Topology) -> u32 {
    match t {
        Topology::PointList => gles::POINTS,
        Topology::LineList => gles::LINES,
        Topology::LineStrip => gles::LINE_STRIP,
        Topology::TriangleList => gles::TRIANGLES,
        Topology::TriangleStrip => gles::TRIANGLE_STRIP,
        Topology::TriangleFan => gles::TRIANGLE_FAN,
        Topology::LineLoop => gles::LINE_LOOP,
    }
}

pub(crate) fn compare(f: CompareFn) -> u32 {
    match f {
        CompareFn::Never => gles::NEVER,
        CompareFn::Less => gles::LESS,
        CompareFn::Equal => gles::EQUAL,
        CompareFn::LessEqual => gles::LEQUAL,
        CompareFn::Greater => gles::GREATER,
        CompareFn::NotEqual => gles::NOTEQUAL,
        CompareFn::GreaterEqual => gles::GEQUAL,
        CompareFn::Always => gles::ALWAYS,
    }
}

fn stencil(op: StencilOp) -> u32 {
    match op {
        StencilOp::Keep => gles::KEEP,
        StencilOp::Zero => gles::ZERO,
        StencilOp::Replace => gles::REPLACE,
        StencilOp::IncrementClamp => gles::INCR,
        StencilOp::DecrementClamp => gles::DECR,
        StencilOp::Invert => gles::INVERT,
        StencilOp::IncrementWrap => gles::INCR_WRAP,
        StencilOp::DecrementWrap => gles::DECR_WRAP,
    }
}

fn op(o: BlendOp) -> u32 {
    match o {
        BlendOp::Add => gles::FUNC_ADD,
        BlendOp::Subtract => gles::FUNC_SUBTRACT,
        BlendOp::ReverseSubtract => gles::FUNC_REVERSE_SUBTRACT,
        BlendOp::Min => gles::MIN,
        BlendOp::Max => gles::MAX,
    }
}

/// Whether a factor reads the fragment's second output (dual-source blending).
pub(crate) fn second_source(f: BlendFactor) -> bool {
    matches!(
        f,
        BlendFactor::Src1
            | BlendFactor::OneMinusSrc1
            | BlendFactor::Src1Alpha
            | BlendFactor::OneMinusSrc1Alpha
    )
}

/// GL's blend factor; the second-source ones are WEBGL_blend_func_extended's, which `create_blend`
/// asked for.
pub(crate) fn factor(f: BlendFactor) -> u32 {
    match f {
        BlendFactor::Zero => gles::ZERO,
        BlendFactor::One => gles::ONE,
        BlendFactor::Src => gles::SRC_COLOR,
        BlendFactor::OneMinusSrc => gles::ONE_MINUS_SRC_COLOR,
        BlendFactor::SrcAlpha => gles::SRC_ALPHA,
        BlendFactor::OneMinusSrcAlpha => gles::ONE_MINUS_SRC_ALPHA,
        BlendFactor::Dst => gles::DST_COLOR,
        BlendFactor::OneMinusDst => gles::ONE_MINUS_DST_COLOR,
        BlendFactor::DstAlpha => gles::DST_ALPHA,
        BlendFactor::OneMinusDstAlpha => gles::ONE_MINUS_DST_ALPHA,
        BlendFactor::SrcAlphaSaturated => gles::SRC_ALPHA_SATURATE,
        BlendFactor::Constant => gles::CONSTANT_COLOR,
        BlendFactor::OneMinusConstant => gles::ONE_MINUS_CONSTANT_COLOR,
        BlendFactor::ConstantAlpha => gles::CONSTANT_ALPHA,
        BlendFactor::OneMinusConstantAlpha => gles::ONE_MINUS_CONSTANT_ALPHA,
        BlendFactor::Src1 => gles::SRC1_COLOR_EXT,
        BlendFactor::OneMinusSrc1 => gles::ONE_MINUS_SRC1_COLOR_EXT,
        BlendFactor::Src1Alpha => gles::SRC1_ALPHA_EXT,
        BlendFactor::OneMinusSrc1Alpha => gles::ONE_MINUS_SRC1_ALPHA_EXT,
    }
}

/// How a vertex program turns an attribute GL ES cannot read as stored into its value
/// ([`crate::shader::convert_inputs`]): 0 for none, 1 for BGRA bytes swapped, 2 for a word of
/// 10-10-10-2 integers, 3 for a word of 11-11-10 floats.
pub(crate) fn conversion(f: VertexFormat) -> u32 {
    match f {
        VertexFormat::Bgra8Unorm | VertexFormat::Bgrx8Unorm => 1,
        VertexFormat::Uint10_10_10_2 => 2,
        VertexFormat::Float11_11_10 => 3,
        _ => 0,
    }
}

/// How GL reads an attribute: components, type, normalised, and whether it is read as integers.
fn attribute(f: VertexFormat) -> (i32, u32, bool, bool) {
    use VertexFormat as V;
    let (n, ty, norm, int) = match f {
        V::Uint8x1 | V::Uint8x2 | V::Uint8x3 | V::Uint8x4 => (0, gles::UNSIGNED_BYTE, false, true),
        V::Sint8x1 | V::Sint8x2 | V::Sint8x3 | V::Sint8x4 => (0, gles::BYTE, false, true),
        V::Unorm8x1 | V::Unorm8x2 | V::Unorm8x3 | V::Unorm8x4 => {
            (0, gles::UNSIGNED_BYTE, true, false)
        }
        V::Snorm8x1 | V::Snorm8x2 | V::Snorm8x3 | V::Snorm8x4 => (0, gles::BYTE, true, false),
        V::Uint16x1 | V::Uint16x2 | V::Uint16x3 | V::Uint16x4 => {
            (0, gles::UNSIGNED_SHORT, false, true)
        }
        V::Sint16x1 | V::Sint16x2 | V::Sint16x3 | V::Sint16x4 => (0, gles::SHORT, false, true),
        V::Unorm16x1 | V::Unorm16x2 | V::Unorm16x3 | V::Unorm16x4 => {
            (0, gles::UNSIGNED_SHORT, true, false)
        }
        V::Snorm16x1 | V::Snorm16x2 | V::Snorm16x3 | V::Snorm16x4 => (0, gles::SHORT, true, false),
        V::Float16x1 | V::Float16x2 | V::Float16x3 | V::Float16x4 => {
            (0, gles::HALF_FLOAT, false, false)
        }
        V::Float32x1 | V::Float32x2 | V::Float32x3 | V::Float32x4 => (0, gles::FLOAT, false, false),
        V::Uint32x1 | V::Uint32x2 | V::Uint32x3 | V::Uint32x4 => {
            (0, gles::UNSIGNED_INT, false, true)
        }
        V::Sint32x1 | V::Sint32x2 | V::Sint32x3 | V::Sint32x4 => (0, gles::INT, false, true),
        V::Unorm10_10_10_2 => (4, gles::UNSIGNED_INT_2_10_10_10_REV, true, false),
        // Read as bytes or one word and turned into their values in the program (`conversion`).
        V::Bgra8Unorm => (4, gles::UNSIGNED_BYTE, true, false),
        // Its three bytes as `Unorm8x3`'s, so the fourth component reads one.
        V::Bgrx8Unorm => return attribute(V::Unorm8x3),
        V::Uint10_10_10_2 | V::Float11_11_10 => (1, gles::UNSIGNED_INT, false, true),
    };
    let components = if n != 0 {
        n
    } else {
        // The variants of each type run x1 to x4 in order.
        let base = match ty {
            gles::UNSIGNED_BYTE if int => V::Uint8x1,
            gles::BYTE if int => V::Sint8x1,
            gles::UNSIGNED_BYTE => V::Unorm8x1,
            gles::BYTE => V::Snorm8x1,
            gles::UNSIGNED_SHORT if int => V::Uint16x1,
            gles::SHORT if int => V::Sint16x1,
            gles::UNSIGNED_SHORT => V::Unorm16x1,
            gles::SHORT => V::Snorm16x1,
            gles::HALF_FLOAT => V::Float16x1,
            gles::FLOAT => V::Float32x1,
            gles::UNSIGNED_INT => V::Uint32x1,
            _ => V::Sint32x1,
        };
        f as i32 - base as i32 + 1
    };
    (components, ty, norm, int)
}

#[cfg(test)]
mod tests {
    use wcontainers_gpu::state::BlendFactor as F;

    use super::{attribute, compare, factor, mode, op, stencil};
    use serde::Deserialize;
    use wcontainers_gpu::{
        resource::CompareFn, state::BlendOp, state::StencilOp, state::Topology, state::VertexFormat,
    };
    use wcontainers_opengl_es::constants as gl;

    /// A raster block names the vertex flat values come from, as it was made.
    #[test]
    fn a_raster_block_keeps_its_provoking_vertex() {
        use wcontainers_gpu::state::{
            CullMode, FillMode, FrontFace, ProvokingVertex as P, RasterDesc,
        };
        for provoking in [P::First, P::Last] {
            let made = super::GlRaster::new(
                &RasterDesc {
                    fill: FillMode::Solid,
                    cull: CullMode::None,
                    front: FrontFace::CounterClockwise,
                    depth_bias: 0,
                    depth_bias_slope: 0,
                    depth_bias_clamp: 0,
                    depth_clip: true,
                    scissor: false,
                    line_width: 1.0f32.to_bits(),
                    provoking,
                    depth_minus_one: false,
                    sample_mask: !0,
                },
                false,
            );
            assert_eq!(made.provoking(), provoking);
        }
    }

    /// The channels a draw leaves, four bits a target: with an output for each of the pass's targets,
    /// or with no target, only those its formats lack; else also each target without an output, and
    /// each slot without a target as the pass's first.
    #[test]
    fn a_draw_leaves_the_targets_without_an_output() {
        // Per row: the channels lacking, the targets, the outputs, and the channels left.
        let rows = [
            (0x0000_0080, 0b0000_0011, 0b0000_0011, 0x0000_0080),
            (0x0000_0080, 0b0000_0000, 0b0000_0000, 0x0000_0080),
            (0x0000_0000, 0b0000_0001, 0b0000_0000, 0xffff_ffff),
            (0x0000_0000, 0b0000_0110, 0b0000_0100, 0xffff_f0ff),
            (0x0000_0008, 0b0000_0110, 0b0000_0010, 0x0000_0f08),
            (0x0000_0000, 0b1000_0001, 0b0000_0001, 0xf000_0000),
        ];
        for (lacking, targets, written, left) in rows {
            assert_eq!(
                super::unwritten(lacking, targets, written),
                left,
                "{targets:#b} with {written:#b}"
            );
        }
    }

    /// Each topology draws as GL ES's primitive mode of the same name (`glDrawArrays`' modes).
    #[test]
    fn topologies_draw_as_gl_modes_of_the_same_name() {
        let rows = [
            (Topology::PointList, gl::POINTS),
            (Topology::LineList, gl::LINES),
            (Topology::LineStrip, gl::LINE_STRIP),
            (Topology::TriangleList, gl::TRIANGLES),
            (Topology::TriangleStrip, gl::TRIANGLE_STRIP),
            (Topology::TriangleFan, gl::TRIANGLE_FAN),
            (Topology::LineLoop, gl::LINE_LOOP),
        ];
        for (ours, want) in rows {
            assert_eq!(mode(ours), want, "{ours:?}");
        }
    }

    /// Each comparison is GL ES's function of the same meaning (`glDepthFunc`, `glStencilFunc`,
    /// `TEXTURE_COMPARE_FUNC`).
    #[test]
    fn comparisons_are_gl_functions_of_the_same_meaning() {
        let rows = [
            (CompareFn::Never, gl::NEVER),
            (CompareFn::Less, gl::LESS),
            (CompareFn::Equal, gl::EQUAL),
            (CompareFn::LessEqual, gl::LEQUAL),
            (CompareFn::Greater, gl::GREATER),
            (CompareFn::NotEqual, gl::NOTEQUAL),
            (CompareFn::GreaterEqual, gl::GEQUAL),
            (CompareFn::Always, gl::ALWAYS),
        ];
        for (ours, want) in rows {
            assert_eq!(compare(ours), want, "{ours:?}");
        }
    }

    /// Each stencil operation is GL ES's of the same meaning (`glStencilOp`): the clamping
    /// increment and decrement are `INCR` and `DECR`, the wrapping ones `INCR_WRAP` and `DECR_WRAP`.
    #[test]
    fn stencil_operations_are_gls_of_the_same_meaning() {
        let rows = [
            (StencilOp::Keep, gl::KEEP),
            (StencilOp::Zero, gl::ZERO),
            (StencilOp::Replace, gl::REPLACE),
            (StencilOp::IncrementClamp, gl::INCR),
            (StencilOp::DecrementClamp, gl::DECR),
            (StencilOp::Invert, gl::INVERT),
            (StencilOp::IncrementWrap, gl::INCR_WRAP),
            (StencilOp::DecrementWrap, gl::DECR_WRAP),
        ];
        for (ours, want) in rows {
            assert_eq!(stencil(ours), want, "{ours:?}");
        }
    }

    /// Each blend operation is GL ES's equation of the same meaning (`glBlendEquation`).
    #[test]
    fn blend_operations_are_gl_equations_of_the_same_meaning() {
        let rows = [
            (BlendOp::Add, gl::FUNC_ADD),
            (BlendOp::Subtract, gl::FUNC_SUBTRACT),
            (BlendOp::ReverseSubtract, gl::FUNC_REVERSE_SUBTRACT),
            (BlendOp::Min, gl::MIN),
            (BlendOp::Max, gl::MAX),
        ];
        for (ours, want) in rows {
            assert_eq!(op(ours), want, "{ours:?}");
        }
    }

    /// Each blend factor is GL ES's of the same meaning (`glBlendFunc`): a colour factor is GL's
    /// `_COLOR` one, and the second output's are EXT_blend_func_extended's `SRC1_` factors.
    #[test]
    fn blend_factors_are_gl_factors_of_the_same_meaning() {
        let rows = [
            (F::Zero, gl::ZERO),
            (F::One, gl::ONE),
            (F::Src, gl::SRC_COLOR),
            (F::OneMinusSrc, gl::ONE_MINUS_SRC_COLOR),
            (F::SrcAlpha, gl::SRC_ALPHA),
            (F::OneMinusSrcAlpha, gl::ONE_MINUS_SRC_ALPHA),
            (F::Dst, gl::DST_COLOR),
            (F::OneMinusDst, gl::ONE_MINUS_DST_COLOR),
            (F::DstAlpha, gl::DST_ALPHA),
            (F::OneMinusDstAlpha, gl::ONE_MINUS_DST_ALPHA),
            (F::SrcAlphaSaturated, gl::SRC_ALPHA_SATURATE),
            (F::Constant, gl::CONSTANT_COLOR),
            (F::OneMinusConstant, gl::ONE_MINUS_CONSTANT_COLOR),
            (F::ConstantAlpha, gl::CONSTANT_ALPHA),
            (F::OneMinusConstantAlpha, gl::ONE_MINUS_CONSTANT_ALPHA),
            (F::Src1, gl::SRC1_COLOR_EXT),
            (F::OneMinusSrc1, gl::ONE_MINUS_SRC1_COLOR_EXT),
            (F::Src1Alpha, gl::SRC1_ALPHA_EXT),
            (F::OneMinusSrc1Alpha, gl::ONE_MINUS_SRC1_ALPHA_EXT),
        ];
        for (ours, want) in rows {
            assert_eq!(factor(ours), want, "{ours:?}");
        }
    }

    /// GL reads each attribute as `glVertexAttribPointer` (or its integer form) is told by the
    /// format's name: the type of its numbers (8, 16 and 32-bit, unsigned or signed, half and full
    /// floats), normalised for `unorm` and `snorm`, as integers for `uint` and `sint`, and its
    /// component count. The packed ones: 10-10-10-2 normalised as `UNSIGNED_INT_2_10_10_10_REV`
    /// with 4 components; BGRA bytes as 4 normalised unsigned bytes and BGRX as 3; the 10-10-10-2
    /// integers and 11-11-10 floats as one unsigned integer word, unpacked in the program.
    #[test]
    fn attributes_are_read_as_their_names_say() {
        let every: Vec<VertexFormat> = (0..)
            .map_while(|n| {
                VertexFormat::deserialize(serde::de::value::U32Deserializer::<
                    serde::de::value::Error,
                >::new(n))
                .ok()
            })
            .collect();
        for f in every {
            let name = format!("{f:?}");
            let want = match name.as_str() {
                "Unorm10_10_10_2" => (4, gl::UNSIGNED_INT_2_10_10_10_REV, true, false),
                "Bgra8Unorm" => (4, gl::UNSIGNED_BYTE, true, false),
                "Bgrx8Unorm" => (3, gl::UNSIGNED_BYTE, true, false),
                "Uint10_10_10_2" | "Float11_11_10" => (1, gl::UNSIGNED_INT, false, true),
                _ => {
                    let (kind, count) = name.split_once('x').expect("a component count");
                    let ty = match kind {
                        "Uint8" | "Unorm8" => gl::UNSIGNED_BYTE,
                        "Sint8" | "Snorm8" => gl::BYTE,
                        "Uint16" | "Unorm16" => gl::UNSIGNED_SHORT,
                        "Sint16" | "Snorm16" => gl::SHORT,
                        "Float16" => gl::HALF_FLOAT,
                        "Float32" => gl::FLOAT,
                        "Uint32" => gl::UNSIGNED_INT,
                        "Sint32" => gl::INT,
                        _ => panic!("{name}"),
                    };
                    let norm = kind.starts_with("Unorm") || kind.starts_with("Snorm");
                    let int = kind.starts_with("Uint") || kind.starts_with("Sint");
                    (count.parse().expect("a count"), ty, norm, int)
                }
            };
            assert_eq!(attribute(f), want, "{name}");
        }
    }

    /// The four factors of the fragment's second output (`Src1`, `OneMinusSrc1`, `Src1Alpha`,
    /// `OneMinusSrc1Alpha`) read it, and no other factor does.
    #[test]
    fn only_the_second_source_factors_read_the_second_output() {
        let all = [
            F::Zero,
            F::One,
            F::Src,
            F::OneMinusSrc,
            F::SrcAlpha,
            F::OneMinusSrcAlpha,
            F::Dst,
            F::OneMinusDst,
            F::DstAlpha,
            F::OneMinusDstAlpha,
            F::SrcAlphaSaturated,
            F::Constant,
            F::OneMinusConstant,
            F::ConstantAlpha,
            F::OneMinusConstantAlpha,
            F::Src1,
            F::OneMinusSrc1,
            F::Src1Alpha,
            F::OneMinusSrc1Alpha,
        ];
        let second: Vec<F> = all
            .into_iter()
            .filter(|&f| super::second_source(f))
            .collect();
        assert_eq!(
            second,
            [F::Src1, F::OneMinusSrc1, F::Src1Alpha, F::OneMinusSrc1Alpha]
        );
    }
}
