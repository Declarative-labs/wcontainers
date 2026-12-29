//! For unit tests: what the back end keeps of the GL objects it last bound (the program, the vertex
//! layout, the uniform blocks, the draw framebuffer, a texture's level range and stencil mode), which
//! lets it skip a call that would set what GL holds. A value recorded wrongly shows in one of two ways.
//! Where the next object can be the one wrongly recorded, the tests below make it so, and the call the
//! back end then skips shows in what is drawn or read. Where no object can be (a level range whose base
//! is past its end, a uniform block offset off its alignment, a framebuffer name GL gives), a wrong
//! record costs a call setting what GL holds, and the tests count those calls.

use crate::{
    BindingSet, Blend, Buffer, DepthStencil, Gl, Program, Raster, Shader, Texture, TextureView,
    VertexLayout, calls, platform,
};
use wcontainers_gpu::{
    Gpu, MAX_BINDING_SETS, MAX_COLOR_TARGETS, MAX_VERTEX_STREAMS,
    caps::*,
    draw::*,
    error::{DeviceStatus, LossReason},
    format::*,
    resource::*,
    shader::*,
    state::*,
};
use wcontainers_opengl_es::OpenGlEs;
use wcontainers_opengl_es::constants as gles;

type Direct = wcontainers_opengl_es_direct::OpenGlEsContext;

pub(crate) fn device() -> Gl<Direct> {
    use crate::{GlConfig, StandaloneGpu};
    <Gl<Direct> as StandaloneGpu>::new(GlConfig {
        egl: None,
        off: Vec::new(),
    })
    .expect("an OpenGL ES 3.0 context from the system's EGL library")
}

/// A device whose context records its calls ([`calls::Recorded`]).
pub(crate) fn recorded() -> Gl<calls::Recorded<Direct>> {
    let library = platform::library(None).expect("the system's EGL library");
    let (gl, held) = platform::context::<_, Direct>(library).expect("an OpenGL ES 3.0 context");
    let mut b = Gl::new(
        calls::Recorded::new(gl),
        crate::UNUSABLE_UNIFORM_BLOCKS,
        &[],
    );
    b.held = Some(held);
    // The probes made at creation set their state once each; only what the device does after is judged.
    b.gl.redundant.borrow_mut().clear();
    b
}

/// The calls `work` makes, as `name(arguments)`.
pub(crate) fn calls_of(
    b: &mut Gl<calls::Recorded<Direct>>,
    work: impl FnOnce(&mut Gl<calls::Recorded<Direct>>),
) -> Vec<String> {
    *b.gl.log.borrow_mut() = Some(Vec::new());
    work(b);
    b.gl.log.borrow_mut().take().expect("the log")
}

pub(crate) fn count(calls: &[String], prefix: &str) -> usize {
    calls.iter().filter(|c| c.starts_with(prefix)).count()
}

pub(crate) fn texture<O: OpenGlEs>(
    b: &mut Gl<O>,
    format: Format,
    size: u32,
    mips: u32,
    samples: u32,
    usage: TextureUsage,
) -> Texture {
    b.create_texture(&TextureDesc {
        dimension: TextureDimension::D2,
        format,
        width: size,
        height: size,
        depth_or_layers: 1,
        mip_levels: mips,
        samples,
        usage,
        cube: false,
        reinterpret: false,
    })
    .expect("create_texture")
}

pub(crate) fn view<O: OpenGlEs>(
    b: &mut Gl<O>,
    t: &Texture,
    format: Format,
    mips: (u32, u32),
) -> TextureView {
    b.create_view(
        t,
        &TextureViewDesc {
            format,
            dimension: ViewDimension::D2,
            base_mip: mips.0,
            mip_count: mips.1,
            base_layer: 0,
            layer_count: 1,
            stencil: false,
        },
    )
    .expect("create_view")
}

pub(crate) fn shader<O: OpenGlEs>(
    b: &mut Gl<O>,
    source: &str,
    entry: &str,
    stage: ShaderStage,
) -> Shader {
    use std::hash::{Hash, Hasher};
    let module = naga::front::wgsl::parse_str(source).expect("the program parses");
    // Immediates need their capability; the back end takes what its caps report.
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::IMMEDIATES,
    )
    .validate(&module)
    .expect("the program validates");
    let mut hasher = std::hash::DefaultHasher::new();
    (source, entry).hash(&mut hasher);
    let key = hasher.finish().to_le_bytes();
    b.create_shader(&ShaderModule {
        module,
        info,
        entry_point: entry.into(),
        stage,
        key: core::array::from_fn(|i| key[i % 8]),
    })
    .expect("create_shader")
}

pub(crate) fn program<O: OpenGlEs>(b: &mut Gl<O>, vertex: &Shader, fragment: &Shader) -> Program {
    b.create_program(&wcontainers_gpu::shader::Program::Render {
        vertex,
        fragment: Some(fragment),
    })
    .expect("create_program")
}

/// Blocks that write every channel and test nothing.
pub(crate) fn blocks<O: OpenGlEs>(b: &mut Gl<O>) -> (Blend, DepthStencil, Raster) {
    let blend = b
        .create_blend(&BlendDesc {
            targets: [RenderTargetBlend {
                blend: None,
                writes: ColorWrites::all(),
            }; MAX_COLOR_TARGETS],
            same_for_all: true,
            alpha_to_coverage: false,
            logic_op: None,
        })
        .expect("create_blend");
    let depth_stencil = b
        .create_depth_stencil(&DepthStencilDesc {
            depth_compare: None,
            depth_write: false,
            stencil: None,
            stencil_read_mask: [0xff; 2],
            stencil_write_mask: [0xff; 2],
            depth_bounds: None,
        })
        .expect("create_depth_stencil");
    let provoking = if b.caps().features.contains(Features::PROVOKING_VERTEX_FIRST) {
        ProvokingVertex::First
    } else {
        ProvokingVertex::Last
    };
    let raster = b
        .create_raster(&RasterDesc {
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
        })
        .expect("create_raster");
    (blend, depth_stencil, raster)
}

/// A layout of one stream of `vec2<f32>` positions at location 0, `stride` bytes apart.
pub(crate) fn positions<O: OpenGlEs>(b: &mut Gl<O>, stride: u32) -> VertexLayout {
    let mut desc = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    desc.streams[0] = Some(VertexStream {
        stride,
        step: StepMode::Vertex,
    });
    desc.attributes[0] = Some(VertexAttribute {
        location: 0,
        stream: 0,
        offset: 0,
        format: VertexFormat::Float32x2,
    });
    b.create_vertex_layout(&desc).expect("create_vertex_layout")
}

pub(crate) fn buffer<O: OpenGlEs>(b: &mut Gl<O>, bytes: &[u8], usage: BufferUsage) -> Buffer {
    let buffer = b
        .create_buffer(&BufferDesc {
            size: bytes.len() as u64,
            usage: usage | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .expect("create_buffer");
    b.write_buffer(&buffer, 0, bytes, WriteMode::Discard);
    buffer
}

pub(crate) fn floats(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|f| f.to_le_bytes()).collect()
}

/// The triangle covering the whole target.
pub(crate) const COVERING: [f32; 6] = [-1.0, -1.0, 3.0, -1.0, -1.0, 3.0];

pub(crate) struct Draw<'a> {
    pub(crate) program: &'a Program,
    pub(crate) blocks: &'a (Blend, DepthStencil, Raster),
    pub(crate) layout: &'a VertexLayout,
    pub(crate) vertices: &'a Buffer,
    pub(crate) set: Option<&'a BindingSet>,
    pub(crate) size: u32,
}

/// Draws three vertices with what `d` names.
pub(crate) fn draw<O: OpenGlEs>(b: &mut Gl<O>, d: &Draw<'_>) {
    let streams = [Some(VertexBinding {
        buffer: d.vertices,
        offset: 0,
    })];
    let viewports = [Viewport {
        x: 0,
        y: 0,
        width: (d.size as f32).to_bits(),
        height: (d.size as f32).to_bits(),
        min_depth: 0.0f32.to_bits(),
        max_depth: 1.0f32.to_bits(),
    }];
    let mut bindings = [None; MAX_BINDING_SETS];
    bindings[0] = d.set;
    b.draw(&DrawCall {
        program: d.program,
        blend: &d.blocks.0,
        depth_stencil: &d.blocks.1,
        raster: &d.blocks.2,
        vertex_layout: d.layout,
        bindings,
        vertex_buffers: &streams,
        index: None,
        topology: Topology::TriangleList,
        restart: false,
        viewports: &viewports,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: DrawRange::Vertices {
            first: 0,
            count: 3,
            first_instance: 0,
            instances: 1,
        },
    });
}

pub(crate) fn colour_pass<'a, O: OpenGlEs>(
    target: &'a TextureView,
    resolve: Option<&'a TextureView>,
) -> PassDesc<'a, Gl<O>> {
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    pass.colors[0] = Some(ColorAttachment {
        view: target,
        depth_slice: 0,
        resolve,
        load: LoadOp::Clear([0, 0, 0, 1.0f32.to_bits()]),
        store: if resolve.is_some() {
            StoreOp::Discard
        } else {
            StoreOp::Store
        },
    });
    pass
}

/// Reads texel (0, 0) of level `mip` (its stencil byte with `stencil`).
pub(crate) fn texel<O: OpenGlEs>(
    b: &mut Gl<O>,
    t: &Texture,
    mip: u32,
    stencil: bool,
    len: usize,
) -> Vec<u8> {
    let rb = b
        .read_back(&ReadSource::Texture {
            region: TextureRegion {
                texture: t,
                mip,
                layer: 0,
                origin: Origin { x: 0, y: 0, z: 0 },
                stencil,
            },
            extent: Extent {
                width: 1,
                height: 1,
                depth_or_layers: 1,
            },
        })
        .expect("read_back");
    b.submit();
    b.wait_read(&rb);
    let mut out = vec![0; len];
    b.finish_read(rb, &mut out);
    out
}

pub(crate) const POSITIONS: &str = "
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn red() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, 0.0, 0.0, 1.0);
}
@fragment fn green() -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, 1.0, 0.0, 1.0);
}
";

/// The triangle the draws here take covers the whole target: drawn red into a 2 by 2 target,
/// every texel is red.
#[test]
fn the_covering_triangle_covers_every_texel() {
    let mut b = device();
    let target = texture(
        &mut b,
        Format::Rgba8Unorm,
        2,
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let tv = view(&mut b, &target, Format::Rgba8Unorm, (0, 1));
    let vs = shader(&mut b, POSITIONS, "vs", ShaderStage::Vertex);
    let red = shader(&mut b, POSITIONS, "red", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &red);
    let blocks = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    b.begin_pass(&colour_pass(&tv, None));
    draw(
        &mut b,
        &Draw {
            program: &p,
            blocks: &blocks,
            layout: &layout,
            vertices: &vertices,
            set: None,
            size: 2,
        },
    );
    b.end_pass();
    let mut got = [0; 16];
    b.read_back_now(
        &ReadSource::Texture {
            region: TextureRegion {
                texture: &target,
                mip: 0,
                layer: 0,
                origin: Origin::default(),
                stencil: false,
            },
            extent: Extent {
                width: 2,
                height: 2,
                depth_or_layers: 1,
            },
        },
        &mut got,
    )
    .expect("read_back_now");
    assert_eq!(got, [255, 0, 0, 255].repeat(4)[..]);
}

/// Program A is put back in use after program B, whose number is A's plus one, has drawn; B's next draw
/// must put B in use again, so the target holds B's green.
#[test]
fn the_program_numbered_next_draws_its_own_after_the_one_before_is_put_back() {
    let mut b = device();
    let target = texture(
        &mut b,
        Format::Rgba8Unorm,
        1,
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let tv = view(&mut b, &target, Format::Rgba8Unorm, (0, 1));
    let vs = shader(&mut b, POSITIONS, "vs", ShaderStage::Vertex);
    let red = shader(&mut b, POSITIONS, "red", ShaderStage::Fragment);
    let green = shader(&mut b, POSITIONS, "green", ShaderStage::Fragment);
    let a = program(&mut b, &vs, &red);
    let next = program(&mut b, &vs, &green);
    assert_eq!(next.0, a.0 + 1, "the second program is numbered next");
    let blocks = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    let with = |program| Draw {
        program,
        blocks: &blocks,
        layout: &layout,
        vertices: &vertices,
        set: None,
        size: 1,
    };
    b.begin_pass(&colour_pass(&tv, None));
    for p in [&a, &next, &a, &next] {
        draw(&mut b, &with(p));
    }
    b.end_pass();
    assert_eq!(texel(&mut b, &target, 0, false, 4), [0, 255, 0, 255]);
}

/// A program's first draw reads its link, which leaves it in use: the draw puts it in use once (the
/// link's), and a second draw with it none.
#[test]
fn a_programs_first_draw_puts_it_in_use_once_and_the_next_not_again() {
    let mut b = recorded();
    let target = texture(&mut b, Format::Rgba8Unorm, 1, 1, 1, TextureUsage::RENDER);
    let tv = view(&mut b, &target, Format::Rgba8Unorm, (0, 1));
    let vs = shader(&mut b, POSITIONS, "vs", ShaderStage::Vertex);
    // Two programs, one after the other: what is kept of the second is its own.
    let both = ["red", "green"].map(|name| {
        let fragment = shader(&mut b, POSITIONS, name, ShaderStage::Fragment);
        program(&mut b, &vs, &fragment)
    });
    let blocks = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    b.begin_pass(&colour_pass(&tv, None));
    for p in &both {
        let d = Draw {
            program: p,
            blocks: &blocks,
            layout: &layout,
            vertices: &vertices,
            set: None,
            size: 1,
        };
        let first = calls_of(&mut b, |b| draw(b, &d));
        let second = calls_of(&mut b, |b| draw(b, &d));
        assert_eq!(count(&first, "use_program("), 1, "{first:?}");
        assert_eq!(count(&second, "use_program("), 0, "{second:?}");
    }
    b.end_pass();
}

/// Layout A reads its positions 8 bytes apart, which makes a triangle of no area; layout B, numbered
/// next, reads the same stream 16 bytes apart, which makes the triangle covering the target. Drawn
/// after A, B must point GL at its own stride, so the target holds the red B draws.
#[test]
fn the_vertex_layout_numbered_next_draws_by_its_own_stride() {
    let mut b = device();
    let target = texture(
        &mut b,
        Format::Rgba8Unorm,
        1,
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let tv = view(&mut b, &target, Format::Rgba8Unorm, (0, 1));
    let vs = shader(&mut b, POSITIONS, "vs", ShaderStage::Vertex);
    let red = shader(&mut b, POSITIONS, "red", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &red);
    let blocks = blocks(&mut b);
    let a = positions(&mut b, 8);
    let next = positions(&mut b, 16);
    assert_eq!(next.0, a.0 + 1, "the second layout is numbered next");
    let vertices = buffer(
        &mut b,
        &floats(&[
            -1.0, -1.0, -1.0, -1.0, 3.0, -1.0, 3.0, -1.0, -1.0, 3.0, -1.0, 3.0,
        ]),
        BufferUsage::VERTEX,
    );
    b.begin_pass(&colour_pass(&tv, None));
    for layout in [&a, &next] {
        draw(
            &mut b,
            &Draw {
                program: &p,
                blocks: &blocks,
                layout,
                vertices: &vertices,
                set: None,
                size: 1,
            },
        );
    }
    b.end_pass();
    assert_eq!(texel(&mut b, &target, 0, false, 4), [255, 0, 0, 255]);
}

/// Reading a `depth24plus-stencil8` texture's depth, then its stencil, then its depth gives each
/// aspect as cleared: depth 0.25 (24-bit unorm 0x400000, 0.25 of 2^24 - 1 rounded, in the low bits of
/// a word; one step either way allowed), stencil 0x5a. The back end switches the texture's stencil
/// mode for the stencil and back for the depth.
#[test]
fn depth_then_stencil_then_depth_reads_each_aspect() {
    let mut b = device();
    let f = Format::Depth24PlusStencil8;
    assert!(b.caps().formats.uses[f as usize].contains(FormatUse::COPY_OUT));
    let t = texture(
        &mut b,
        f,
        1,
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let tv = view(&mut b, &t, f, (0, 1));
    b.begin_pass(&PassDesc {
        colors: Default::default(),
        depth: Some(DepthAttachment {
            view: &tv,
            depth: Some(AspectOps {
                load: LoadOp::Clear(0.25f32.to_bits()),
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: Some(AspectOps {
                load: LoadOp::Clear(0x5a),
                store: StoreOp::Store,
                read_only: false,
            }),
        }),
        empty: None,
        occlusion: None,
    });
    b.end_pass();
    let depth = |b: &mut Gl<Direct>| {
        let got = texel(b, &t, 0, false, 4);
        let word = u32::from_le_bytes([got[0], got[1], got[2], got[3]]) & 0xff_ffff;
        assert!(word.abs_diff(0x40_0000) <= 1, "depth {word:#x}");
    };
    depth(&mut b);
    assert_eq!(texel(&mut b, &t, 0, true, 1), [0x5a], "stencil");
    depth(&mut b);
}

/// After `generate_mips` fills levels 1 and 2 of a 4 by 4 texture whose level 0 is [`red_corner`], a
/// draw loading texel (0, 0) of a view of levels 1 and 2 reads level 1 ([`red_of_level`]).
#[test]
fn a_view_from_level_one_after_generated_levels_reads_level_one() {
    const LOADS: &str = "
@group(0) @binding(32) var t: texture_2d<f32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return textureLoad(t, vec2<i32>(0, 0), 0);
}
";
    let mut b = device();
    let f = Format::Rgba8Unorm;
    let usage = TextureUsage::RENDER | TextureUsage::SAMPLE | TextureUsage::COPY_DST;
    let desc = TextureDesc {
        dimension: TextureDimension::D2,
        format: f,
        width: 4,
        height: 4,
        depth_or_layers: 1,
        mip_levels: 3,
        samples: 1,
        usage,
        cube: false,
        reinterpret: false,
    };
    let source = b.create_texture(&desc).expect("create_texture");
    let corner = red_corner();
    b.write_texture(
        &TextureRegion {
            texture: &source,
            mip: 0,
            layer: 0,
            origin: Origin { x: 0, y: 0, z: 0 },
            stencil: false,
        },
        Extent {
            width: 4,
            height: 4,
            depth_or_layers: 1,
        },
        &corner,
        16,
        4,
        WriteMode::Discard,
    );
    b.generate_mips(&source, &desc, f, 0..3, 0..1)
        .expect("generate_mips");
    let levels = view(&mut b, &source, f, (1, 2));
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&levels),
        }])
        .expect("create_binding_set");
    let target = texture(
        &mut b,
        f,
        1,
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let tv = view(&mut b, &target, f, (0, 1));
    let vs = shader(&mut b, LOADS, "vs", ShaderStage::Vertex);
    let fs = shader(&mut b, LOADS, "fs", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &fs);
    let blocks = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    b.begin_pass(&colour_pass(&tv, None));
    draw(
        &mut b,
        &Draw {
            program: &p,
            blocks: &blocks,
            layout: &layout,
            vertices: &vertices,
            set: Some(&set),
            size: 1,
        },
    );
    b.end_pass();
    red_of_level(&texel(&mut b, &target, 0, false, 4), 1);
}

/// GL's own info log of the shader `object` (of the program where `program`), read from `gl` itself.
pub(crate) fn info_log(gl: &impl OpenGlEs, object: u32, program: bool) -> String {
    let mut length = [0];
    if program {
        gl.get_programiv(object, gles::INFO_LOG_LENGTH, &mut length);
    } else {
        gl.get_shaderiv(object, gles::INFO_LOG_LENGTH, &mut length);
    }
    let mut bytes = vec![0; usize::try_from(length[0]).unwrap_or(0).max(1)];
    let written = if program {
        gl.get_program_info_log(object, &mut bytes)
    } else {
        gl.get_shader_info_log(object, &mut bytes)
    };
    bytes.truncate(usize::try_from(written).unwrap_or(0));
    String::from_utf8(bytes).expect("GL's log is text")
}

/// A 4 by 4 `rgba8unorm` level 0, opaque black but for red texel (0, 0): each generated level's
/// texel (0, 0) averages the four texels of the level below it that it covers, so levels 0, 1 and 2
/// read different reds there (see [`red_of_level`]).
fn red_corner() -> Vec<u8> {
    (0..16)
        .flat_map(|i| [if i == 0 { 255 } else { 0 }, 0, 0, 255])
        .collect()
}

/// Checks that `got` is texel (0, 0) of `level` of a texture whose level 0 is [`red_corner`] and
/// whose other levels were generated: red 255 at level 0, a quarter of it at level 1 (63.75, so 63
/// or 64), and a quarter of level 1's at level 2 (15 or 16); no green or blue, alpha one.
fn red_of_level(got: &[u8], level: usize) {
    let reds: [&[u8]; 3] = [&[255], &[63, 64], &[15, 16]];
    assert!(reds[level].contains(&got[0]), "level {level}: {got:?}");
    assert_eq!(got[1..], [0, 0, 255], "level {level}: {got:?}");
}

/// A uniform block bound for one draw stays bound for the next draw binding the same buffer range:
/// that draw binds no uniform buffer range again.
#[test]
fn a_second_draw_with_the_same_uniform_block_binds_no_range_again() {
    const UNIFORM: &str = "
struct Colour { value: vec4<f32> }
@group(0) @binding(0) var<uniform> colour: Colour;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return colour.value;
}
";
    let mut b = recorded();
    let target = texture(
        &mut b,
        Format::Rgba8Unorm,
        1,
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let tv = view(&mut b, &target, Format::Rgba8Unorm, (0, 1));
    let uniforms = buffer(&mut b, &floats(&[0.0, 1.0, 0.0, 1.0]), BufferUsage::UNIFORM);
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 0,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &uniforms,
                offset: 0,
                size: 16,
            }),
        }])
        .expect("create_binding_set");
    let vs = shader(&mut b, UNIFORM, "vs", ShaderStage::Vertex);
    let fs = shader(&mut b, UNIFORM, "fs", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &fs);
    let blocks = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    let d = Draw {
        program: &p,
        blocks: &blocks,
        layout: &layout,
        vertices: &vertices,
        set: Some(&set),
        size: 1,
    };
    b.begin_pass(&colour_pass(&tv, None));
    let first = calls_of(&mut b, |b| draw(b, &d));
    let second = calls_of(&mut b, |b| draw(b, &d));
    b.end_pass();
    assert_eq!(count(&first, "bind_buffer_range("), 1, "{first:?}");
    assert_eq!(count(&second, "bind_buffer_range("), 0, "{second:?}");
    assert_eq!(texel(&mut b, &target, 0, false, 4), [0, 255, 0, 255]);
}

/// An empty pass binds the framebuffer it makes for itself once, when it makes it; its first draw
/// binds none.
#[test]
fn the_first_draw_of_a_new_empty_pass_binds_no_framebuffer() {
    let mut b = recorded();
    let vs = shader(&mut b, POSITIONS, "vs", ShaderStage::Vertex);
    let red = shader(&mut b, POSITIONS, "red", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &red);
    let blocks = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    let begun = calls_of(&mut b, |b| {
        b.begin_pass(&PassDesc {
            colors: Default::default(),
            depth: None,
            empty: Some(EmptyPass {
                width: 4,
                height: 4,
                samples: 1,
            }),
            occlusion: None,
        })
    });
    let draw_target = format!("bind_framebuffer({}", gles::DRAW_FRAMEBUFFER);
    assert_eq!(count(&begun, &draw_target), 1, "{begun:?}");
    let drawn = calls_of(&mut b, |b| {
        draw(
            b,
            &Draw {
                program: &p,
                blocks: &blocks,
                layout: &layout,
                vertices: &vertices,
                set: None,
                size: 4,
            },
        )
    });
    b.end_pass();
    assert_eq!(count(&drawn, "bind_framebuffer("), 0, "{drawn:?}");
}

/// A pass resolving a multisampled target it then discards ends with its own framebuffer bound
/// again; the same pass begun once more binds no framebuffer for drawing.
#[test]
fn a_pass_begun_again_after_its_resolve_binds_no_draw_framebuffer() {
    let mut b = recorded();
    let f = Format::Rgba8Unorm;
    let ms = texture(&mut b, f, 4, 1, 4, TextureUsage::RENDER);
    let resolved = texture(
        &mut b,
        f,
        4,
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let msv = view(&mut b, &ms, f, (0, 1));
    let rv = view(&mut b, &resolved, f, (0, 1));
    b.begin_pass(&colour_pass(&msv, Some(&rv)));
    b.end_pass();
    let begun = calls_of(&mut b, |b| b.begin_pass(&colour_pass(&msv, Some(&rv))));
    b.end_pass();
    let draw_target = format!("bind_framebuffer({}", gles::DRAW_FRAMEBUFFER);
    assert_eq!(count(&begun, &draw_target), 0, "{begun:?}");
}

/// The back end's own read of a texture's depth sets level 0 alone as the texture's level range; a
/// draw then reading a view of level 0 alone sets no level range again.
#[test]
fn a_draw_after_a_depth_read_of_the_same_level_sets_no_level_range() {
    const LOADS: &str = "
@group(0) @binding(32) var depth: texture_depth_2d;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return vec4<f32>(textureLoad(depth, vec2<i32>(0, 0), 0), 0.0, 0.0, 1.0);
}
";
    let mut b = recorded();
    let f = Format::Depth32Float;
    let d = texture(
        &mut b,
        f,
        1,
        1,
        1,
        TextureUsage::RENDER | TextureUsage::SAMPLE | TextureUsage::COPY_SRC,
    );
    let dv = view(&mut b, &d, f, (0, 1));
    b.begin_pass(&PassDesc {
        colors: Default::default(),
        depth: Some(DepthAttachment {
            view: &dv,
            depth: Some(AspectOps {
                load: LoadOp::Clear(0.5f32.to_bits()),
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: None,
        }),
        empty: None,
        occlusion: None,
    });
    b.end_pass();
    assert_eq!(texel(&mut b, &d, 0, false, 4), 0.5f32.to_le_bytes());
    let set = b
        .create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&dv),
        }])
        .expect("create_binding_set");
    let target = texture(
        &mut b,
        Format::Rgba8Unorm,
        1,
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let tv = view(&mut b, &target, Format::Rgba8Unorm, (0, 1));
    let vs = shader(&mut b, LOADS, "vs", ShaderStage::Vertex);
    let fs = shader(&mut b, LOADS, "fs", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &fs);
    let blocks = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    b.begin_pass(&colour_pass(&tv, None));
    let drawn = calls_of(&mut b, |b| {
        draw(
            b,
            &Draw {
                program: &p,
                blocks: &blocks,
                layout: &layout,
                vertices: &vertices,
                set: Some(&set),
                size: 1,
            },
        )
    });
    b.end_pass();
    let base_level = format!(
        "tex_parameteri({}, {}",
        gles::TEXTURE_2D,
        gles::TEXTURE_BASE_LEVEL
    );
    assert_eq!(count(&drawn, &base_level), 0, "{drawn:?}");
    let got = texel(&mut b, &target, 0, false, 4);
    assert!(got[0] == 127 || got[0] == 128, "{got:?}");
}

/// A 4 by 4 `rgba8unorm` texture of three levels whose level 0 is [`red_corner`], its levels 1 and 2
/// generated, and a program loading texel (0, 0) at `level` of the view bound at set 0, binding 32.
struct Levels {
    texture: Texture,
    desc: TextureDesc,
    target: Texture,
    target_view: TextureView,
    program: Program,
    blocks: (Blend, DepthStencil, Raster),
    layout: VertexLayout,
    vertices: Buffer,
}

fn levels(b: &mut Gl<Direct>, level: u32) -> Levels {
    let source = format!(
        "
@group(0) @binding(32) var t: texture_2d<f32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {{
    return vec4<f32>(p, 0.5, 1.0);
}}
@fragment fn fs() -> @location(0) vec4<f32> {{
    return textureLoad(t, vec2<i32>(0, 0), {level});
}}
"
    );
    let f = Format::Rgba8Unorm;
    let desc = TextureDesc {
        dimension: TextureDimension::D2,
        format: f,
        width: 4,
        height: 4,
        depth_or_layers: 1,
        mip_levels: 3,
        samples: 1,
        usage: TextureUsage::RENDER | TextureUsage::SAMPLE | TextureUsage::COPY_DST,
        cube: false,
        reinterpret: false,
    };
    let texture = b.create_texture(&desc).expect("create_texture");
    let corner = red_corner();
    b.write_texture(
        &TextureRegion {
            texture: &texture,
            mip: 0,
            layer: 0,
            origin: Origin { x: 0, y: 0, z: 0 },
            stencil: false,
        },
        Extent {
            width: 4,
            height: 4,
            depth_or_layers: 1,
        },
        &corner,
        16,
        4,
        WriteMode::Discard,
    );
    b.generate_mips(&texture, &desc, f, 0..3, 0..1)
        .expect("generate_mips");
    let target = self::texture(b, f, 1, 1, 1, TextureUsage::RENDER | TextureUsage::COPY_SRC);
    let target_view = view(b, &target, f, (0, 1));
    let vs = shader(b, &source, "vs", ShaderStage::Vertex);
    let fs = shader(b, &source, "fs", ShaderStage::Fragment);
    let program = program(b, &vs, &fs);
    let blocks = blocks(b);
    let layout = positions(b, 8);
    let vertices = buffer(b, &floats(&COVERING), BufferUsage::VERTEX);
    Levels {
        texture,
        desc,
        target,
        target_view,
        program,
        blocks,
        layout,
        vertices,
    }
}

/// Draws texel (0, 0) of `set`'s view at the level `l`'s program loads into the target and reads it.
fn load(b: &mut Gl<Direct>, l: &Levels, set: &BindingSet) -> Vec<u8> {
    b.begin_pass(&colour_pass(&l.target_view, None));
    draw(
        b,
        &Draw {
            program: &l.program,
            blocks: &l.blocks,
            layout: &l.layout,
            vertices: &l.vertices,
            set: Some(set),
            size: 1,
        },
    );
    b.end_pass();
    texel(b, &l.target, 0, false, 4)
}

fn set_of(b: &mut Gl<Direct>, view: &TextureView) -> BindingSet {
    b.create_binding_set(&[BindingEntry {
        binding: 32,
        stages: StageSet::FRAGMENT,
        resource: BindingResource::Texture(view),
    }])
    .expect("create_binding_set")
}

/// A view of levels 1 and 2, drawn, then its texture's levels generated again (which sets their own
/// level range on it), then drawn again: the second draw sets the view's base level back, so both
/// load level 1.
#[test]
fn a_view_drawn_again_after_its_levels_are_generated_takes_its_own_base_level() {
    let mut b = device();
    let l = levels(&mut b, 0);
    let upper = view(&mut b, &l.texture, Format::Rgba8Unorm, (1, 2));
    let set = set_of(&mut b, &upper);
    red_of_level(&load(&mut b, &l, &set), 1);
    b.generate_mips(&l.texture, &l.desc, Format::Rgba8Unorm, 0..3, 0..1)
        .expect("generate_mips");
    red_of_level(&load(&mut b, &l, &set), 1);
}

/// A view of all three levels loading level 2, drawn, then levels 1 alone generated again (which
/// sets the range 0 to 1 on the texture), then drawn again: the second draw sets the view's last
/// level back, so both load level 2.
#[test]
fn a_view_drawn_again_after_fewer_levels_are_generated_takes_its_own_last_level() {
    let mut b = device();
    let l = levels(&mut b, 2);
    let whole = view(&mut b, &l.texture, Format::Rgba8Unorm, (0, 3));
    let set = set_of(&mut b, &whole);
    red_of_level(&load(&mut b, &l, &set), 2);
    b.generate_mips(&l.texture, &l.desc, Format::Rgba8Unorm, 0..2, 0..1)
        .expect("generate_mips");
    red_of_level(&load(&mut b, &l, &set), 2);
}

/// Every format the device takes more than one sample of has blocks of one texel (so a copy between
/// multisampled textures compares their blocks' bytes alone).
#[test]
fn every_format_taking_samples_has_blocks_of_one_texel() {
    let b = device();
    let mut sampled = 0;
    // Bit k of a format's counts is 2^k samples.
    for (i, facts) in FORMAT_FACTS.iter().enumerate() {
        if b.caps().formats.samples[i] & !1 != 0 {
            sampled += 1;
            let (w, h, _) = facts.block;
            assert_eq!((w, h), (1, 1), "format number {i}");
        }
    }
    assert!(sampled > 0, "no format takes samples");
}

/// A copy from a multisampled texture is whole and into one of its own sample count: a copy into a
/// texture of another sample count, or of another width, loses the device, naming the rule.
#[test]
fn a_multisampled_copy_into_another_count_or_width_is_refused() {
    for (samples, width) in [(1, 4), (4, 8)] {
        let mut b = device();
        let f = Format::Rgba8Unorm;
        let src = texture(
            &mut b,
            f,
            4,
            1,
            4,
            TextureUsage::RENDER | TextureUsage::COPY_SRC,
        );
        let dst = b
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format: f,
                width,
                height: 4,
                depth_or_layers: 1,
                mip_levels: 1,
                samples,
                usage: TextureUsage::RENDER | TextureUsage::COPY_DST,
                cube: false,
                reinterpret: false,
            })
            .expect("create_texture");
        let at = |texture| TextureRegion {
            texture,
            mip: 0,
            layer: 0,
            origin: Origin { x: 0, y: 0, z: 0 },
            stencil: false,
        };
        b.copy_texture(
            &at(&src),
            &at(&dst),
            Extent {
                width: 4,
                height: 4,
                depth_or_layers: 1,
            },
        );
        assert_eq!(
            b.status(),
            DeviceStatus::Lost(LossReason::Error),
            "{samples} samples, {width} wide"
        );
        assert_eq!(
            b.last_log(),
            "webgl: invalid: a copy of a multisampled texture other than whole into one of its sample count",
            "{samples} samples, {width} wide"
        );
    }
}

/// A program reading an `rgba8unorm` texture at set 0, binding 32 (unit 0) and level `level` of a
/// `depth32float` view of both levels of a texture at binding 33 (unit 1: units follow the GLSL
/// names, and the depth texture is read through its float copy, bound past 33), whose level 0 is
/// cleared to depth 0.25 and level 1 to 0.75. Drawn, then the back end's own read of the depth
/// texture at level `fetched` (which sets that level alone as the texture's range on unit 0), then
/// drawn again: unit 1 still holds the view, and the second draw sets its range back, so both draws
/// read `level`'s depth (0.25 as red 64, 0.75 as 191).
fn second_unit_after_a_fetch(level: u32, fetched: u32) {
    let source = format!(
        "
@group(0) @binding(32) var other: texture_2d<f32>;
@group(0) @binding(33) var depth: texture_depth_2d;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {{
    return vec4<f32>(p, 0.5, 1.0);
}}
@fragment fn fs() -> @location(0) vec4<f32> {{
    return vec4<f32>(textureLoad(depth, vec2<i32>(0, 0), {level}), textureLoad(other, vec2<i32>(0, 0), 0).g, 0.0, 1.0);
}}
"
    );
    let mut b = device();
    let f = Format::Depth32Float;
    let usage = TextureUsage::RENDER | TextureUsage::SAMPLE | TextureUsage::COPY_SRC;
    let d = texture(&mut b, f, 2, 2, 1, usage);
    for (mip, value) in [(0, 0.25f32), (1, 0.75)] {
        let at = view(&mut b, &d, f, (mip, 1));
        b.begin_pass(&PassDesc {
            colors: Default::default(),
            depth: Some(DepthAttachment {
                view: &at,
                depth: Some(AspectOps {
                    load: LoadOp::Clear(value.to_bits()),
                    store: StoreOp::Store,
                    read_only: false,
                }),
                stencil: None,
            }),
            empty: None,
            occlusion: None,
        });
        b.end_pass();
    }
    let both = view(&mut b, &d, f, (0, 2));
    let other = texture(&mut b, Format::Rgba8Unorm, 1, 1, 1, TextureUsage::SAMPLE);
    let other_view = view(&mut b, &other, Format::Rgba8Unorm, (0, 1));
    let set = b
        .create_binding_set(&[
            BindingEntry {
                binding: 32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&other_view),
            },
            BindingEntry {
                binding: 33,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&both),
            },
        ])
        .expect("create_binding_set");
    let target = texture(
        &mut b,
        Format::Rgba8Unorm,
        1,
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let tv = view(&mut b, &target, Format::Rgba8Unorm, (0, 1));
    let vs = shader(&mut b, &source, "vs", ShaderStage::Vertex);
    let fs = shader(&mut b, &source, "fs", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &fs);
    let blocks = blocks(&mut b);
    let layout = positions(&mut b, 8);
    let vertices = buffer(&mut b, &floats(&COVERING), BufferUsage::VERTEX);
    let red = [64, 191][level as usize];
    let drawn = |b: &mut Gl<Direct>| {
        b.begin_pass(&colour_pass(&tv, None));
        draw(
            b,
            &Draw {
                program: &p,
                blocks: &blocks,
                layout: &layout,
                vertices: &vertices,
                set: Some(&set),
                size: 1,
            },
        );
        b.end_pass();
        texel(b, &target, 0, false, 4)[0]
    };
    assert_eq!(drawn(&mut b), red, "the first draw");
    let fetched_depth = [0.25f32, 0.75][fetched as usize].to_le_bytes();
    assert_eq!(
        texel(&mut b, &d, fetched, false, 4),
        fetched_depth,
        "the read of level {fetched}"
    );
    assert_eq!(drawn(&mut b), red, "the draw after the read");
}

/// [`second_unit_after_a_fetch`] with the read setting a range whose base differs from the view's.
#[test]
fn a_view_on_a_second_unit_takes_its_base_back_after_a_fetch_of_another_level() {
    second_unit_after_a_fetch(0, 1);
}

/// [`second_unit_after_a_fetch`] with the read setting a range whose last level differs from the
/// view's.
#[test]
fn a_view_on_a_second_unit_takes_its_last_level_back_after_a_fetch_of_its_base() {
    second_unit_after_a_fetch(1, 0);
}

/// A draw of every kind of state the back end keeps, made twice in one pass: a program reading its
/// vertex and instance indices, a uniform block, a sampled texture with its sampler, immediates,
/// blending, the depth and stencil tests with a
/// reference, culling, a depth offset, the scissor, and an indexed draw of two instances from a
/// base vertex of 1 and a first instance of 1 (the instance and vertex bases where the device lacks
/// BASE_VERTEX_INSTANCE: 0). The second draw sets nothing: of its calls, every one but its draw
/// call reads GL's values (the check of the kept values, [`crate::held`]).
#[test]
fn a_draw_made_again_sets_nothing_again() {
    const PROGRAM: &str = "
struct Colour { value: vec4<f32> }
struct Imm { scale: f32 }
@group(0) @binding(0) var<uniform> colour: Colour;
@group(0) @binding(16) var s: sampler;
@group(0) @binding(32) var t: texture_2d<f32>;
var<immediate> k: Imm;
struct Out { @builtin(position) at: vec4<f32>, @location(0) @interpolate(flat) n: u32 }
@vertex fn vs(
    @location(0) p: vec2<f32>,
    @builtin(vertex_index) v: u32,
    @builtin(instance_index) i: u32,
) -> Out {
    return Out(vec4<f32>(p, 0.5, 1.0), v + i);
}
@fragment fn fs(@location(0) @interpolate(flat) n: u32) -> @location(0) vec4<f32> {
    let c = colour.value * k.scale + textureSampleLevel(t, s, vec2<f32>(0.5), 0.0);
    return select(c, vec4<f32>(1.0), n > 100u);
}
";
    let mut b = recorded();
    let size = 4;
    let target = texture(
        &mut b,
        Format::Rgba8Unorm,
        size,
        1,
        1,
        TextureUsage::RENDER | TextureUsage::COPY_SRC,
    );
    let tv = view(&mut b, &target, Format::Rgba8Unorm, (0, 1));
    let depth = texture(
        &mut b,
        Format::Depth24PlusStencil8,
        size,
        1,
        1,
        TextureUsage::RENDER,
    );
    let dv = view(&mut b, &depth, Format::Depth24PlusStencil8, (0, 1));
    let sampled = texture(&mut b, Format::Rgba8Unorm, 1, 1, 1, TextureUsage::SAMPLE);
    let sv = view(&mut b, &sampled, Format::Rgba8Unorm, (0, 1));
    let sampler = b
        .create_sampler(&SamplerDesc {
            min: Filter::Nearest,
            mag: Filter::Nearest,
            mip: Filter::Nearest,
            address: [AddressMode::Clamp; 3],
            lod_range: [0, 0x7f7f_ffff],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        })
        .expect("create_sampler");
    let uniforms = buffer(
        &mut b,
        &floats(&[0.25, 0.5, 0.0, 1.0]),
        BufferUsage::UNIFORM,
    );
    let set = b
        .create_binding_set(&[
            BindingEntry {
                binding: 0,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::UniformBuffer(BufferRange {
                    buffer: &uniforms,
                    offset: 0,
                    size: 16,
                }),
            },
            BindingEntry {
                binding: 16,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Sampler(&sampler),
            },
            BindingEntry {
                binding: 32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&sv),
            },
        ])
        .expect("create_binding_set");
    let vs = shader(&mut b, PROGRAM, "vs", ShaderStage::Vertex);
    let fs = shader(&mut b, PROGRAM, "fs", ShaderStage::Fragment);
    let p = program(&mut b, &vs, &fs);
    let add = BlendComponent {
        src: BlendFactor::SrcAlpha,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    let blend = b
        .create_blend(&BlendDesc {
            targets: [RenderTargetBlend {
                blend: Some((add, add)),
                writes: ColorWrites::all(),
            }; MAX_COLOR_TARGETS],
            same_for_all: true,
            alpha_to_coverage: false,
            logic_op: None,
        })
        .expect("create_blend");
    let face = StencilFace {
        compare: CompareFn::Always,
        fail: StencilOp::Keep,
        depth_fail: StencilOp::Keep,
        pass: StencilOp::Replace,
    };
    let depth_stencil = b
        .create_depth_stencil(&DepthStencilDesc {
            depth_compare: Some(CompareFn::LessEqual),
            depth_write: true,
            stencil: Some((face, face)),
            stencil_read_mask: [0xff; 2],
            stencil_write_mask: [0xff; 2],
            depth_bounds: None,
        })
        .expect("create_depth_stencil");
    let provoking = if b.caps().features.contains(Features::PROVOKING_VERTEX_FIRST) {
        ProvokingVertex::First
    } else {
        ProvokingVertex::Last
    };
    let raster = b
        .create_raster(&RasterDesc {
            fill: FillMode::Solid,
            cull: CullMode::Back,
            front: FrontFace::CounterClockwise,
            depth_bias: 1,
            depth_bias_slope: 0,
            depth_bias_clamp: 0,
            depth_clip: true,
            scissor: true,
            line_width: 1.0f32.to_bits(),
            provoking,
            depth_minus_one: false,
            sample_mask: !0,
        })
        .expect("create_raster");
    let layout = positions(&mut b, 8);
    let vertices = buffer(
        &mut b,
        &floats(&[9.0, 9.0, -1.0, -1.0, 3.0, -1.0, -1.0, 3.0]),
        BufferUsage::VERTEX,
    );
    let indices = buffer(
        &mut b,
        &[0u16, 1, 2]
            .iter()
            .flat_map(|i| i.to_le_bytes())
            .collect::<Vec<_>>(),
        BufferUsage::INDEX,
    );
    let bases = u32::from(b.caps().features.contains(Features::BASE_VERTEX_INSTANCE));
    let streams = [Some(VertexBinding {
        buffer: &vertices,
        offset: 0,
    })];
    let viewports = [Viewport {
        x: 0,
        y: 0,
        width: (size as f32).to_bits(),
        height: (size as f32).to_bits(),
        min_depth: 0.0f32.to_bits(),
        max_depth: 1.0f32.to_bits(),
    }];
    let scissors = [ScissorRect {
        x: 1,
        y: 0,
        width: 2,
        height: 3,
    }];
    let mut bindings = [None; MAX_BINDING_SETS];
    bindings[0] = Some(&set);
    let call = DrawCall {
        program: &p,
        blend: &blend,
        depth_stencil: &depth_stencil,
        raster: &raster,
        vertex_layout: &layout,
        bindings,
        vertex_buffers: &streams,
        index: Some(IndexBinding {
            buffer: &indices,
            offset: 0,
            format: IndexFormat::U16,
        }),
        topology: Topology::TriangleList,
        restart: false,
        viewports: &viewports,
        scissors: &scissors,
        blend_constant: [0; 4],
        stencil_reference: [0x5a; 2],
        immediates: &0.5f32.to_le_bytes(),
        range: DrawRange::Indexed {
            first: 0,
            count: 3,
            base_vertex: bases as i32,
            first_instance: bases,
            instances: 2,
        },
    };
    let mut pass = colour_pass(&tv, None);
    pass.depth = Some(DepthAttachment {
        view: &dv,
        depth: Some(AspectOps {
            load: LoadOp::Clear(1.0f32.to_bits()),
            store: StoreOp::Store,
            read_only: false,
        }),
        stencil: Some(AspectOps {
            load: LoadOp::Clear(0),
            store: StoreOp::Store,
            read_only: false,
        }),
    });
    b.begin_pass(&pass);
    let first = calls_of(&mut b, |b| b.draw(&call));
    let second = calls_of(&mut b, |b| b.draw(&call));
    b.end_pass();
    let sets = |calls: &[String]| -> Vec<String> {
        calls
            .iter()
            .filter(|c| !c.starts_with("get_"))
            .cloned()
            .collect()
    };
    let drawn = sets(&first).pop().expect("the first draw's calls");
    assert!(drawn.starts_with("draw_elements_instanced("), "{first:?}");
    assert_eq!(sets(&second), [drawn], "{second:?}");
    assert_eq!(b.status(), DeviceStatus::Ok);
}
