//! The recording back end's draws, stated from the rules they follow: comparisons, texel addresses,
//! blend operations and clipping by their definitions; interpolation, depth bias, culling and
//! per-sample shading by WebGPU's and Direct3D's rasterisation rules; sampling by Vulkan's level and
//! layer selection; the program's bindings by WebGPU's binding layouts; and the buffer bytes a draw
//! reads, by the no-overwrite rule that keeps writes off them.

use crate::draw::{ClipVertex, address, assemble, blend_op, clip, compare, restarts, stencil_op};
use crate::recorder::{full, texture_bytes};
use crate::{Id, Recorder, RecorderConfig};
use wcontainers_gpu::{
    caps::Features, draw::*, error::*, format::*, resource::*, shader::*, state::*, *,
};

const PROGRAMS: &str = "
enable wgpu_binding_array;
struct Linear {
    @builtin(position) p: vec4<f32>,
    @location(0) @interpolate(linear) a: vec4<f32>,
    @location(1) @interpolate(linear) b: vec4<f32>,
}
@vertex fn screen_affine(@location(0) p: vec4<f32>, @location(1) e: vec4<f32>) -> Linear {
    return Linear(p, -e, e);
}
@fragment fn second(@location(1) @interpolate(linear) b: vec4<f32>) -> @location(0) vec4<f32> {
    return b;
}
struct Plain { @builtin(position) p: vec4<f32>, @location(0) v: f32 }
@vertex fn plain(@location(0) p: vec4<f32>, @location(1) e: vec4<f32>) -> Plain {
    return Plain(p, e.x);
}
@fragment fn value(@location(0) v: f32) -> @location(0) vec4<f32> {
    return vec4<f32>(v, 0.0, 0.0, 1.0);
}
@fragment fn flat_value(@location(0) @interpolate(flat) v: f32) -> @location(0) vec4<f32> {
    return vec4<f32>(v, 0.0, 0.0, 1.0);
}
@fragment fn facing(@builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    return vec4<f32>(select(0.25, 1.0, front));
}
@vertex fn direct(@location(0) p: vec4<f32>) -> @builtin(position) vec4<f32> {
    return p;
}
@fragment fn white() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0);
}
@fragment fn per_sample(@builtin(sample_index) i: u32) -> @location(0) vec4<f32> {
    return vec4<f32>(1.0);
}
@group(0) @binding(32) var t: texture_2d<f32>;
@group(0) @binding(16) var s: sampler;
@fragment fn implicit() -> @location(0) vec4<f32> {
    return textureSample(t, s, vec2<f32>(0.5));
}
@fragment fn biased() -> @location(0) vec4<f32> {
    return vec4<f32>(
        textureSampleBias(t, s, vec2<f32>(0.3, 0.5), 1.0).r,
        textureSampleBias(t, s, vec2<f32>(0.3, 0.5), -1.0).r,
        0.0,
        1.0,
    );
}
struct Whole { @builtin(position) p: vec4<f32>, @location(0) @interpolate(flat) v: u32 }
@vertex fn whole(@location(0) p: vec4<f32>) -> Whole {
    return Whole(p, 1u);
}
@fragment fn whole_value(@location(0) @interpolate(flat) v: u32) -> @location(0) vec4<f32> {
    return vec4<f32>(f32(v), 0.0, 0.0, 1.0);
}
@fragment fn depth_past() -> @builtin(frag_depth) f32 {
    return 0.9;
}
@fragment fn depth_before() -> @builtin(frag_depth) f32 {
    return 0.1;
}
@fragment fn depth_within() -> @builtin(frag_depth) f32 {
    return 0.375;
}
@fragment fn placed(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    return vec4<f32>(p.xy, 0.0, 1.0);
}
@group(0) @binding(34) var td: texture_depth_2d;
@fragment fn stored_depth() -> @location(0) vec4<f32> {
    return vec4<f32>(textureLoad(td, vec2<i32>(0, 0), 0), 0.0, 0.0, 1.0);
}
@group(0) @binding(33) var ti: texture_2d<i32>;
@fragment fn signed() -> @location(0) vec4<f32> {
    return vec4<f32>(textureLoad(ti, vec2<i32>(0, 0), 0));
}
@group(0) @binding(34) var misplaced: sampler;
@fragment fn through_misplaced() -> @location(0) vec4<f32> {
    return textureSampleLevel(t, misplaced, vec2<f32>(0.5), 0.0);
}
@group(0) @binding(40) var ts: binding_array<texture_2d<f32>, 2>;
@fragment fn arrayed() -> @location(0) vec4<f32> {
    return textureLoad(ts[0], vec2<i32>(0, 0), 0);
}
@vertex fn instanced(@location(0) p: vec4<f32>, @location(1) shift: vec3<f32>) -> @builtin(position) vec4<f32> {
    return p;
}
@compute @workgroup_size(1) fn nothing() {}

@group(0) @binding(0) var<storage, read_write> out: array<f32>;
@group(0) @binding(35) var levels: texture_2d<f32>;
@group(0) @binding(36) var layers: texture_2d_array<f32>;
@group(0) @binding(37) var deep: texture_3d<f32>;
@group(0) @binding(38) var stripes: texture_2d<f32>;
@group(0) @binding(17) var nearest: sampler;
@group(0) @binding(18) var linear_filter: sampler;
@group(0) @binding(19) var magnify_nearest: sampler;
@compute @workgroup_size(1) fn sampling() {
    out[0] = textureSampleLevel(levels, nearest, vec2<f32>(0.5), 5.0).r;
    out[1] = textureSampleLevel(layers, nearest, vec2<f32>(0.5), 7, 0.0).r;
    out[2] = textureSampleLevel(deep, linear_filter, vec3<f32>(0.5, 0.5, 0.375), 0.0).r;
    out[3] = textureSampleLevel(stripes, magnify_nearest, vec2<f32>(0.3, 0.5), 0.0).r;
}
";

/// Values a draw computes in f64 and stores as f32 are this close to the exact ones.
const CLOSE: f64 = 1e-5;

/// One vertex: its clip-space position (location 0), then four more numbers (location 1).
type Vertex = [f32; 8];

/// A triangle over the whole of any target: (-1, -1), (3, -1), (-1, 3), depth 0.5.
const OVER_ALL: [Vertex; 3] = [
    [-1.0, -1.0, 0.5, 1.0, 0.0, 0.0, 0.0, 0.0],
    [3.0, -1.0, 0.5, 1.0, 0.0, 0.0, 0.0, 0.0],
    [-1.0, 3.0, 0.5, 1.0, 0.0, 0.0, 0.0, 0.0],
];

/// A triangle of no area, which covers no pixel.
const NO_AREA: [Vertex; 3] = [[0.0, 0.0, 0.5, 1.0, 0.0, 0.0, 0.0, 0.0]; 3];

fn raster() -> RasterDesc {
    RasterDesc {
        fill: FillMode::Solid,
        cull: CullMode::None,
        front: FrontFace::CounterClockwise,
        depth_bias: 0,
        depth_bias_slope: 0,
        depth_bias_clamp: 0,
        depth_clip: true,
        scissor: false,
        line_width: 1.0f32.to_bits(),
        provoking: ProvokingVertex::First,
        depth_minus_one: false,
        sample_mask: !0,
    }
}

fn buffer(r: &mut Recorder, size: u64, usage: BufferUsage) -> Id {
    r.create_buffer(&BufferDesc {
        size,
        usage,
        intent: MapIntent::Rarely,
    })
    .unwrap()
}

fn view_desc(format: Format, dimension: ViewDimension, mips: u32, layers: u32) -> TextureViewDesc {
    TextureViewDesc {
        format,
        dimension,
        base_mip: 0,
        mip_count: mips,
        base_layer: 0,
        layer_count: layers,
        stencil: false,
    }
}

/// A texture of `desc` holding `bytes` (four per texel) level after level, and its view of `view`.
fn filled(r: &mut Recorder, desc: TextureDesc, bytes: &[u8], view: TextureViewDesc) -> Id {
    let texture = r.create_texture(&desc).unwrap();
    let mut at = 0;
    for mip in 0..desc.mip_levels {
        let n = |v: u32| (v >> mip).max(1);
        let depth = match desc.dimension {
            TextureDimension::D3 => n(desc.depth_or_layers),
            TextureDimension::D2 => desc.depth_or_layers,
        };
        let size = (n(desc.width) * n(desc.height) * depth * 4) as usize;
        r.write_texture(
            &TextureRegion {
                texture: &texture,
                mip,
                layer: 0,
                origin: Origin { x: 0, y: 0, z: 0 },
                stencil: false,
            },
            Extent {
                width: n(desc.width),
                height: n(desc.height),
                depth_or_layers: depth,
            },
            &bytes[at..at + size],
            n(desc.width) * 4,
            n(desc.height),
            WriteMode::Ordered,
        );
        at += size;
    }
    r.create_view(&texture, &view).unwrap()
}

fn texture_desc(
    dimension: TextureDimension,
    format: Format,
    (width, height, depth_or_layers): (u32, u32, u32),
    mip_levels: u32,
) -> TextureDesc {
    TextureDesc {
        dimension,
        format,
        width,
        height,
        depth_or_layers,
        mip_levels,
        samples: 1,
        usage: TextureUsage::SAMPLE | TextureUsage::COPY_DST,
        cube: false,
        reinterpret: false,
    }
}

fn sampler(r: &mut Recorder, min: Filter, mag: Filter) -> Id {
    r.create_sampler(&SamplerDesc {
        min,
        mag,
        mip: Filter::Nearest,
        address: [AddressMode::Clamp; 3],
        lod_range: [0.0f32.to_bits(), 32.0f32.to_bits()],
        anisotropy: 1,
        compare: None,
        border: BorderColor::TransparentBlack,
    })
    .unwrap()
}

fn entry(binding: u32, resource: BindingResource<'_, Recorder>) -> BindingEntry<'_, Recorder> {
    BindingEntry {
        binding,
        stages: StageSet::FRAGMENT | StageSet::COMPUTE,
        resource,
    }
}

fn shader(
    r: &mut Recorder,
    entry: &str,
    stage: ShaderStage,
    edit: &dyn Fn(&mut naga::Module),
) -> Id {
    let mut module = naga::front::wgsl::parse_str(PROGRAMS).unwrap();
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(&module)
    .unwrap();
    edit(&mut module);
    r.create_shader(&ShaderModule {
        module,
        info,
        entry_point: entry.into(),
        stage,
        key: *blake3::hash(entry.as_bytes()).as_bytes(),
    })
    .unwrap()
}

/// What a draw changes from [`Scene::draw`]'s: its vertex layout, streams, indices, range and viewport, and whether its
/// vertices are points.
#[derive(Default)]
struct With<'a> {
    layout: Option<&'a Id>,
    streams: Option<&'a [Option<VertexBinding<'a, Recorder>>]>,
    index: Option<IndexBinding<'a, Recorder>>,
    range: Option<DrawRange<'a, Recorder>>,
    viewport: Option<Viewport>,
    points: bool,
}

/// A recorder with a colour target (and a depth one if asked), its vertices in one stream of
/// [`Vertex`], and the blocks a draw into it needs: no blending, depth always passing and written.
struct Scene {
    r: Recorder,
    width: u32,
    height: u32,
    color: Id,
    color_view: Id,
    depth: Option<(Id, Id)>,
    vertices: Id,
    count: u32,
    layout: Id,
    blend: Id,
    depth_stencil: Id,
    raster: Id,
}

impl Scene {
    fn new(
        (width, height): (u32, u32),
        color: Format,
        samples: u32,
        depth: Option<Format>,
        vertices: &[Vertex],
    ) -> Scene {
        Scene::on(full(), (width, height), color, samples, depth, vertices)
    }

    /// The same on `r`.
    fn on(
        mut r: Recorder,
        (width, height): (u32, u32),
        color: Format,
        samples: u32,
        depth: Option<Format>,
        vertices: &[Vertex],
    ) -> Scene {
        let target = |r: &mut Recorder, format| {
            let texture = r
                .create_texture(&TextureDesc {
                    samples,
                    usage: TextureUsage::RENDER,
                    ..texture_desc(TextureDimension::D2, format, (width, height, 1), 1)
                })
                .unwrap();
            let view = r
                .create_view(&texture, &view_desc(format, ViewDimension::D2, 1, 1))
                .unwrap();
            (texture, view)
        };
        let (color, color_view) = target(&mut r, color);
        let depth = depth.map(|format| target(&mut r, format));
        let bytes: Vec<u8> = vertices
            .iter()
            .flatten()
            .flat_map(|f| f.to_le_bytes())
            .collect();
        let buffer = buffer(
            &mut r,
            bytes.len() as u64,
            BufferUsage::VERTEX | BufferUsage::COPY_DST,
        );
        r.write_buffer(&buffer, 0, &bytes, WriteMode::Discard);
        let mut desc = VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        };
        desc.streams[0] = Some(VertexStream {
            stride: 32,
            step: StepMode::Vertex,
        });
        for (location, attribute) in desc.attributes[..2].iter_mut().enumerate() {
            *attribute = Some(VertexAttribute {
                location: location as u32,
                stream: 0,
                offset: 16 * location as u32,
                format: VertexFormat::Float32x4,
            });
        }
        let layout = r.create_vertex_layout(&desc).unwrap();
        let blend = r
            .create_blend(&BlendDesc {
                targets: [RenderTargetBlend {
                    blend: None,
                    writes: ColorWrites::all(),
                }; MAX_COLOR_TARGETS],
                same_for_all: true,
                alpha_to_coverage: false,
                logic_op: None,
            })
            .unwrap();
        let depth_stencil = r
            .create_depth_stencil(&DepthStencilDesc {
                depth_compare: depth.map(|_| CompareFn::Always),
                depth_write: depth.is_some(),
                stencil: None,
                stencil_read_mask: [0xff; 2],
                stencil_write_mask: [0xff; 2],
                depth_bounds: None,
            })
            .unwrap();
        let raster = r.create_raster(&raster()).unwrap();
        Scene {
            r,
            width,
            height,
            color,
            color_view,
            depth,
            vertices: buffer,
            count: vertices.len() as u32,
            layout,
            blend,
            depth_stencil,
            raster,
        }
    }

    fn with_raster(&mut self, desc: RasterDesc) {
        self.raster = self.r.create_raster(&desc).unwrap();
    }

    fn program(&mut self, vertex: &str, fragment: &str) -> Id {
        self.program_edited(vertex, fragment, &|_| {})
    }

    /// The program of the entry points named, from [`PROGRAMS`] changed by `edit` after it is
    /// checked.
    fn program_edited(
        &mut self,
        vertex: &str,
        fragment: &str,
        edit: &dyn Fn(&mut naga::Module),
    ) -> Id {
        let v = shader(&mut self.r, vertex, ShaderStage::Vertex, edit);
        let f = shader(&mut self.r, fragment, ShaderStage::Fragment, edit);
        self.r
            .create_program(&Program::Render {
                vertex: &v,
                fragment: Some(&f),
            })
            .unwrap()
    }

    fn draw(&mut self, program: &Id, set: Option<&Id>) {
        self.draw_with(program, set, With::default());
    }

    /// One pass that clears the targets (colour to zero, depth to one) and makes one triangle-list
    /// draw of every vertex, changed by `with`.
    fn draw_with(&mut self, program: &Id, set: Option<&Id>, with: With<'_>) {
        let mut pass = PassDesc {
            colors: Default::default(),
            depth: self.depth.as_ref().map(|(_, view)| DepthAttachment {
                view,
                depth: Some(AspectOps {
                    load: LoadOp::Clear(1.0f32.to_bits()),
                    store: StoreOp::Store,
                    read_only: false,
                }),
                stencil: None,
            }),
            empty: None,
            occlusion: None,
        };
        pass.colors[0] = Some(ColorAttachment {
            view: &self.color_view,
            depth_slice: 0,
            resolve: None,
            load: LoadOp::Clear([0; 4]),
            store: StoreOp::Store,
        });
        self.r.begin_pass(&pass);
        let viewport = [with.viewport.unwrap_or(Viewport {
            x: 0f32.to_bits(),
            y: 0f32.to_bits(),
            width: (self.width as f32).to_bits(),
            height: (self.height as f32).to_bits(),
            min_depth: 0f32.to_bits(),
            max_depth: 1f32.to_bits(),
        })];
        let streams = [Some(VertexBinding {
            buffer: &self.vertices,
            offset: 0,
        })];
        let call = DrawCall {
            program,
            blend: &self.blend,
            depth_stencil: &self.depth_stencil,
            raster: &self.raster,
            vertex_layout: with.layout.unwrap_or(&self.layout),
            bindings: [set, None, None, None],
            vertex_buffers: with.streams.unwrap_or(&streams),
            index: with.index,
            topology: match with.points {
                true => Topology::PointList,
                false => Topology::TriangleList,
            },
            restart: false,
            viewports: &viewport,
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range: with.range.unwrap_or(DrawRange::Vertices {
                first: 0,
                count: self.count,
                first_instance: 0,
                instances: 1,
            }),
        };
        self.r.draw(&call);
        self.r.end_pass();
    }

    /// The colour target's texel at (x, y) of a 32-bit float target.
    fn texel(&self, x: u32, y: u32) -> [f32; 4] {
        let bytes = texture_bytes(&self.r, self.color).unwrap();
        let at = ((y * self.width + x) * 16) as usize;
        std::array::from_fn(|c| {
            f32::from_le_bytes(bytes[at + 4 * c..at + 4 * c + 4].try_into().unwrap())
        })
    }

    /// The depth target's bytes.
    fn depths(&self) -> Vec<u8> {
        texture_bytes(&self.r, self.depth.unwrap().0).unwrap()
    }

    fn healthy(&self) {
        assert_eq!(self.r.violations, Vec::<String>::new());
    }
}

/// Every pixel centre of a `width` by `height` target, as (x, y, centre x, centre y).
fn centres(width: u32, height: u32) -> impl Iterator<Item = (u32, u32, f64, f64)> {
    (0..height)
        .flat_map(move |y| (0..width).map(move |x| (x, y, f64::from(x) + 0.5, f64::from(y) + 0.5)))
}

/// Each comparison is the one its name says, of the new value against the stored one (WebGPU's
/// `GPUCompareFunction`): new values below, equal to and above the stored 0.5.
#[test]
fn comparisons_are_the_ones_their_names_say() {
    use CompareFn::*;
    let want = [
        (Never, [false, false, false]),
        (Less, [true, false, false]),
        (Equal, [false, true, false]),
        (LessEqual, [true, true, false]),
        (Greater, [false, false, true]),
        (NotEqual, [true, false, true]),
        (GreaterEqual, [false, true, true]),
        (Always, [true, true, true]),
    ];
    for (f, w) in want {
        assert_eq!([0.25, 0.5, 0.75].map(|n| compare(f, n, 0.5)), w, "{f:?}");
    }
}

/// Texel indices -7 to 7 on a level of 3 texels, by Vulkan's address formulas: repeat takes the index
/// modulo 3; mirrored repeat is (3 - 1) - mirror((i mod 6) - 3), with mirror(a) a when a >= 0 and
/// -(1 + a) otherwise, so 0 1 2 2 1 0 over and over on both sides of zero; clamp to edge and to the
/// border (whose colour this back end does not give) stop at 0 and 2.
#[test]
fn texel_indices_outside_a_level_repeat_mirror_or_clamp() {
    let at = |mode| (-7..=7).map(|i| address(mode, i, 3)).collect::<Vec<_>>();
    assert_eq!(
        at(AddressMode::Repeat),
        [2, 0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1, 2, 0, 1]
    );
    assert_eq!(
        at(AddressMode::Mirror),
        [0, 0, 1, 2, 2, 1, 0, 0, 1, 2, 2, 1, 0, 0, 1]
    );
    for mode in [AddressMode::Clamp, AddressMode::Border] {
        assert_eq!(at(mode), [0, 0, 0, 0, 0, 0, 0, 0, 1, 2, 2, 2, 2, 2, 2]);
    }
}

/// WebGPU's blend operations of source 0.75 and destination 0.25: add 1, subtract (source minus
/// destination) 0.5, reverse subtract -0.5, min 0.25, max 0.75.
#[test]
fn blend_operations_combine_source_and_destination_as_named() {
    let ops = [
        (BlendOp::Add, 1.0),
        (BlendOp::Subtract, 0.5),
        (BlendOp::ReverseSubtract, -0.5),
        (BlendOp::Min, 0.25),
        (BlendOp::Max, 0.75),
    ];
    for (op, want) in ops {
        assert_eq!(blend_op(op, 0.75, 0.25), want, "{op:?}");
    }
}

/// WebGPU's stencil operations (GPUStencilOperation) on an 8-bit stencil value, reference 0x5a, at
/// both ends of the range and in its middle: keep leaves the value, zero makes 0, replace takes the
/// reference, invert flips every bit; the clamping increment stops at 255 and the clamping decrement
/// at 0, while the wrapping increment takes 255 to 0 and the wrapping decrement 0 to 255.
#[test]
fn stencil_operations_clamp_or_wrap_at_both_ends_as_named() {
    // (operation, result from 0, from 7, from 255)
    let ops = [
        (StencilOp::Keep, [0, 7, 255]),
        (StencilOp::Zero, [0, 0, 0]),
        (StencilOp::Replace, [0x5a, 0x5a, 0x5a]),
        (StencilOp::Invert, [255, 248, 0]),
        (StencilOp::IncrementClamp, [1, 8, 255]),
        (StencilOp::DecrementClamp, [0, 6, 254]),
        (StencilOp::IncrementWrap, [1, 8, 0]),
        (StencilOp::DecrementWrap, [255, 6, 254]),
    ];
    for (op, want) in ops {
        assert_eq!(
            [0, 7, 255].map(|old| stencil_op(op, old, 0x5a)),
            want,
            "{op:?}"
        );
    }
}

fn clip_vertex(position: [f64; 4], perspective: f64, linear: f64) -> ClipVertex {
    ClipVertex {
        position,
        perspective: vec![perspective],
        linear: vec![linear],
    }
}

/// Clipping a triangle to z >= 0 keeps its vertices on that side and puts a vertex where each edge
/// crosses z = 0. a (z -1, w 1) is cut off; b (z 3, w 3) and c (z 1, w 2) stay. The edge a-b crosses
/// a quarter of the way along (z goes -1 to 3): there the position and the perspective value are a
/// quarter of the way from a's to b's. A value without perspective is interpolated as seen on the
/// screen (x / w): a is at 0, b at 4/3, the crossing at 1/1.5 = 2/3, half way, so 150 between 100
/// and 200. The edge c-a crosses half way: position and perspective value half way, and on the
/// screen c is at 1, a at 0, the crossing at 2/3, a third of the way from c, so 300 - 200/3.
#[test]
fn clipping_puts_a_vertex_where_each_edge_crosses_the_plane() {
    let a = clip_vertex([0.0, 0.0, -1.0, 1.0], 10.0, 100.0);
    let b = clip_vertex([4.0, 8.0, 3.0, 3.0], 30.0, 200.0);
    let c = clip_vertex([2.0, -2.0, 1.0, 2.0], 20.0, 300.0);
    let got = clip(vec![a, b.clone(), c.clone()], |p| p[2]);
    let want = [
        clip_vertex([1.0, 2.0, 0.0, 1.5], 15.0, 150.0),
        b,
        c,
        clip_vertex([1.0, -1.0, 0.0, 1.5], 15.0, 300.0 - 200.0 / 3.0),
    ];
    assert_eq!(got.len(), want.len(), "{got:?}");
    for (g, w) in got.iter().zip(&want) {
        let numbers = |v: &ClipVertex| {
            let mut n = v.position.to_vec();
            n.extend(&v.perspective);
            n.extend(&v.linear);
            n
        };
        for (x, y) in numbers(g).iter().zip(numbers(w)) {
            assert!((x - y).abs() < 1e-12, "{got:?}");
        }
    }
}

/// A triangle of vertices with w 1, 2 and 4, so values with and without perspective differ, on a 4
/// by 4 target: screen positions (0, 4), (8, 4) and (0, -4).
fn leaning(extra: impl Fn(f64, f64, f64) -> [f32; 4]) -> [Vertex; 3] {
    let ndc = [(-1.0, -1.0, 1.0), (3.0, -1.0, 2.0), (-1.0, 3.0, 4.0)];
    ndc.map(|(x, y, w): (f64, f64, f64)| {
        let (sx, sy) = ((x + 1.0) * 2.0, (1.0 - y) * 2.0);
        let e = extra(sx, sy, w);
        [
            (x * w) as f32,
            (y * w) as f32,
            (0.5 * w) as f32,
            w as f32,
            e[0],
            e[1],
            e[2],
            e[3],
        ]
    })
}

/// Four affine functions of the screen position, one per component.
fn affine(x: f64, y: f64) -> [f64; 4] {
    [
        0.1 + 0.05 * x + 0.02 * y,
        0.9 - 0.03 * x + 0.01 * y,
        0.2 + 0.04 * y,
        0.3 + 0.06 * x,
    ]
}

/// A value interpolated without perspective (WGSL's `linear`) is affine on the screen, so vertex
/// values that are an affine function of the screen position give that function at each pixel
/// centre, in every component and for the second of two such values as for the first.
#[test]
fn values_without_perspective_are_affine_on_the_screen() {
    let vertices = leaning(|x, y, _| affine(x, y).map(|v| v as f32));
    let mut s = Scene::new((4, 4), Format::Rgba32Float, 1, None, &vertices);
    let p = s.program("screen_affine", "second");
    s.draw(&p, None);
    s.healthy();
    for (x, y, cx, cy) in centres(4, 4) {
        let got = s.texel(x, y);
        for (c, want) in affine(cx, cy).iter().enumerate() {
            assert!(
                (f64::from(got[c]) - want).abs() < CLOSE,
                "({x}, {y}) component {c}: {got:?}"
            );
        }
    }
}

/// The point of the triangle of clip-space positions `v` seen at normalised device coordinates
/// (x, y), as weights of its vertices: the weights l sum to 1 and the point's x / w and y / w are
/// the ones seen, three linear equations solved by Cramer's rule.
fn seen_at(v: [[f64; 4]; 3], x: f64, y: f64) -> [f64; 3] {
    let rows: [[f64; 3]; 3] = [
        std::array::from_fn(|i| v[i][0] - x * v[i][3]),
        std::array::from_fn(|i| v[i][1] - y * v[i][3]),
        [1.0; 3],
    ];
    let det = |m: [[f64; 3]; 3]| {
        m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
            - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0])
    };
    let d = det(rows);
    std::array::from_fn(|k| {
        let mut m = rows;
        for (r, want) in m.iter_mut().zip([0.0, 0.0, 1.0]) {
            r[k] = want;
        }
        det(m) / d
    })
}

/// A float vertex output with no interpolation stated is interpolated with perspective (WGSL's
/// default, which naga's front ends write in; here it is taken out again). Each vertex's value is
/// its own w, so at each pixel centre it is the w of the point of the triangle seen there.
#[test]
fn a_float_value_with_no_interpolation_stated_takes_perspective() {
    let vertices = leaning(|_, _, w| [w as f32, 0.0, 0.0, 0.0]);
    let mut s = Scene::new((4, 4), Format::Rgba32Float, 1, None, &vertices);
    let unstated = |m: &mut naga::Module| {
        let clear = |b: &mut Option<naga::Binding>| {
            if let Some(naga::Binding::Location {
                interpolation,
                sampling,
                ..
            }) = b
            {
                *interpolation = None;
                *sampling = None;
            }
        };
        let (h, plain) = m
            .types
            .iter()
            .find(|(_, t)| t.name.as_deref() == Some("Plain"))
            .map(|(h, t)| (h, t.clone()))
            .unwrap();
        let mut plain = plain;
        if let naga::TypeInner::Struct { members, .. } = &mut plain.inner {
            members.iter_mut().for_each(|m| clear(&mut m.binding));
        }
        m.types.replace(h, plain);
        for ep in &mut m.entry_points {
            ep.function
                .arguments
                .iter_mut()
                .for_each(|a| clear(&mut a.binding));
        }
    };
    let p = s.program_edited("plain", "value", &unstated);
    s.draw(&p, None);
    s.healthy();
    let clip = vertices.map(|v| std::array::from_fn(|i| f64::from(v[i])));
    for (x, y, cx, cy) in centres(4, 4) {
        let l = seen_at(clip, cx / 2.0 - 1.0, 1.0 - cy / 2.0);
        let want: f64 = (0..3).map(|i| l[i] * clip[i][3]).sum();
        let got = f64::from(s.texel(x, y)[0]);
        assert!((got - want).abs() < CLOSE, "({x}, {y}): {got} for {want}");
    }
}

/// A triangle whose depth runs from 0.5 at the left edge of a 4 by 1 target to 2.5 well past its
/// right edge is clipped where its depth passes w (1): at x = 2. The pixels left of that are drawn,
/// the ones right of it are not.
#[test]
fn a_triangle_is_clipped_where_its_depth_passes_w() {
    let mut vertices = OVER_ALL;
    vertices[1][2] = 2.5;
    let mut s = Scene::new((4, 1), Format::Rgba32Float, 1, None, &vertices);
    let p = s.program("direct", "white");
    s.draw(&p, None);
    s.healthy();
    let red: Vec<f32> = (0..4).map(|x| s.texel(x, 0)[0]).collect();
    assert_eq!(red, [1.0, 1.0, 0.0, 0.0]);
}

/// Under a clip depth from -w to w (OpenGL's) a depth z is stored as (z + 1) / 2 and clipped past -1 and 1: of depth
/// 1.5 x over a row of four pixels, centred at x = -0.75, -0.25, 0.25 and 0.75, the middle two are drawn, at
/// 0.3125 and 0.6875.
#[test]
fn a_clip_depth_from_minus_one_is_stored_from_zero() {
    let mut vertices = OVER_ALL;
    for v in &mut vertices {
        v[2] = 1.5 * v[0];
    }
    let depth = Some(Format::Depth32Float);
    let mut s = Scene::new((4, 1), Format::Rgba32Float, 1, depth, &vertices);
    s.with_raster(RasterDesc {
        depth_minus_one: true,
        ..raster()
    });
    let p = s.program("direct", "white");
    s.draw(&p, None);
    s.healthy();
    let red: Vec<f32> = (0..4).map(|x| s.texel(x, 0)[0]).collect();
    assert_eq!(red, [0.0, 1.0, 1.0, 0.0]);
    let depths = s.depths();
    let words = depths.as_chunks::<4>().0.iter();
    for (got, want) in words.zip([1.0, 0.3125, 0.6875, 1.0]) {
        let got = f64::from(f32::from_le_bytes(*got));
        // Corners are placed on a grid of 1/256 pixel, and a pixel is 0.375 deep.
        assert!((got - want).abs() < 1e-3, "{got} of {want}");
    }
}

/// Positions are divided by w: a triangle given with w 2 (every coordinate doubled) is drawn where
/// the same one with w 1 is, (0, 0), (2.4, 0) and (0, 2.4) on a 4 by 4 target, which covers the
/// pixel centres (0.5, 0.5), (1.5, 0.5) and (0.5, 1.5); its depth 0.4 / 2 = 0.2 is written there,
/// and the cleared 1 elsewhere.
#[test]
fn positions_are_divided_by_w() {
    let corner = |x: f32, y: f32| [2.0 * x, 2.0 * y, 0.4, 2.0, 0.0, 0.0, 0.0, 0.0];
    let vertices = [corner(-1.0, 1.0), corner(0.2, 1.0), corner(-1.0, -0.2)];
    let mut s = Scene::new(
        (4, 4),
        Format::Rgba32Float,
        1,
        Some(Format::Depth32Float),
        &vertices,
    );
    let p = s.program("direct", "white");
    s.draw(&p, None);
    s.healthy();
    let depths = s.depths();
    for (x, y, _, _) in centres(4, 4) {
        let inside = [(0, 0), (1, 0), (0, 1)].contains(&(x, y));
        let at = ((y * 4 + x) * 4) as usize;
        let depth = f64::from(f32::from_le_bytes(depths[at..at + 4].try_into().unwrap()));
        let (red, want) = if inside { (1.0, 0.2) } else { (0.0, 1.0) };
        assert_eq!(s.texel(x, y)[0], red, "({x}, {y})");
        assert!((depth - want).abs() < CLOSE, "({x}, {y}): depth {depth}");
    }
}

/// Direct3D's slope-scaled depth bias adds the slope scale times the larger of |dz/dx| and |dz/dy|
/// on the screen, capped by a positive clamp and floored by a negative one. Depth 0.25 + 0.01 x +
/// 0.03 y, and depth 0.25 + 0.03 x + 0.01 y, over a 4 by 4 target, on a triangle over all of it
/// whose corners share no coordinate (screen positions (-0.5, 4.5), (9, 3.75) and (0.25, -4.5)),
/// slope scale 1 and no constant: 0.03 more at each pixel centre; 0.02 more with a clamp of 0.02;
/// still 0.03 more with a clamp of -0.01.
#[test]
fn a_slope_scaled_depth_bias_adds_the_steeper_slope() {
    let planes: [fn(f64, f64) -> f64; 2] = [
        |x, y| 0.25 + 0.01 * x + 0.03 * y,
        |x, y| 0.25 + 0.03 * x + 0.01 * y,
    ];
    for (k, plane) in planes.iter().enumerate() {
        let at = |x: f32, y: f32, (sx, sy): (f64, f64)| {
            [x, y, plane(sx, sy) as f32, 1.0, 0.0, 0.0, 0.0, 0.0]
        };
        let vertices = [
            at(-1.25, -1.25, (-0.5, 4.5)),
            at(3.5, -0.875, (9.0, 3.75)),
            at(-0.875, 3.25, (0.25, -4.5)),
        ];
        for (clamp, more) in [(0.0f32, 0.03), (0.02, 0.02), (-0.01, 0.03)] {
            let mut s = Scene::new(
                (4, 4),
                Format::Rgba32Float,
                1,
                Some(Format::Depth32Float),
                &vertices,
            );
            s.with_raster(RasterDesc {
                depth_bias_slope: 1.0f32.to_bits(),
                depth_bias_clamp: clamp.to_bits(),
                ..raster()
            });
            let p = s.program("direct", "white");
            s.draw(&p, None);
            s.healthy();
            let depths = s.depths();
            for (x, y, cx, cy) in centres(4, 4) {
                let at = ((y * 4 + x) * 4) as usize;
                let got = f64::from(f32::from_le_bytes(depths[at..at + 4].try_into().unwrap()));
                let want = plane(cx, cy) + more;
                assert!(
                    (got - want).abs() < CLOSE,
                    "plane {k}, clamp {clamp}, ({x}, {y}): {got} for {want}"
                );
            }
        }
    }
}

/// Direct3D's constant depth bias is counted in steps of the depth format: 2^-16 for a 16-bit one and
/// 2^-24 for a 24-bit one. Four steps over depth 0.25: a 16-bit depth of 0.25 * 65535 + 4 * 65535 /
/// 65536 = 16387.75 is stored as 16388, a 24-bit one of 0.25 * 16777215 + 4 * 16777215 / 16777216
/// = 4194307.75 as 4194308. A step count may have a fraction: 2.5 steps make the 16-bit one
/// 16383.75 + 2.5 * 65535 / 65536 = 16386.25, stored as 16386.
#[test]
fn a_constant_depth_bias_counts_steps_of_the_depth_format() {
    let mut vertices = OVER_ALL;
    for v in &mut vertices {
        v[2] = 0.25;
    }
    for (format, steps, want) in [
        (Format::Depth16Unorm, 4.0f32, 16388u32),
        (Format::Depth24Plus, 4.0, 4_194_308),
        (Format::Depth16Unorm, 2.5, 16386),
    ] {
        let mut s = Scene::new((2, 2), Format::Rgba32Float, 1, Some(format), &vertices);
        s.with_raster(RasterDesc {
            depth_bias: steps.to_bits(),
            ..raster()
        });
        let p = s.program("direct", "white");
        s.draw(&p, None);
        s.healthy();
        let depths = s.depths();
        let size = depths.len() / 4;
        for texel in depths.chunks(size) {
            let got = match format {
                Format::Depth16Unorm => u32::from(u16::from_le_bytes([texel[0], texel[1]])),
                _ => u32::from_le_bytes(texel.try_into().unwrap()) & 0xff_ffff,
            };
            assert_eq!(got, want, "{format:?}");
        }
    }
}

/// [`OVER_ALL`] runs counter-clockwise in normalised device coordinates (y up), so it is a front face
/// when counter-clockwise faces are front (WebGPU's `ccw`, OpenGL's default): culling front faces
/// drops it, culling back faces or none keeps it.
#[test]
fn culling_drops_the_faces_it_names() {
    for (cull, drawn) in [
        (CullMode::Front, 0.0),
        (CullMode::Back, 1.0),
        (CullMode::None, 1.0),
    ] {
        let mut s = Scene::new((2, 2), Format::Rgba32Float, 1, None, &OVER_ALL);
        s.with_raster(RasterDesc { cull, ..raster() });
        let p = s.program("direct", "white");
        s.draw(&p, None);
        s.healthy();
        for (x, y, _, _) in centres(2, 2) {
            assert_eq!(s.texel(x, y), [drawn; 4], "{cull:?} at ({x}, {y})");
        }
    }
}

/// A point covers the pixels whose centres are in the square of its size about its place, one pixel wide where its program says
/// no size, whichever face is front or culled; every one of them has its values, whole, and its depth. One outside the volume
/// clipped to covers none.
#[test]
fn points_are_squares_of_their_size() {
    // Places in pixels of a target of four by four, a depth and a value.
    let at =
        |x: f32, y: f32, z: f32, v: f32| [x / 2.0 - 1.0, 1.0 - y / 2.0, z, 1.0, v, 0.0, 0.0, 0.0];
    let vertices = [
        at(0.25, 0.5, 0.25, 3.0),
        at(2.5, 2.5, 0.75, 5.0),
        at(3.5, 0.5, 1.5, 7.0),
    ];
    // The value given as the size instead.
    let sized = |m: &mut naga::Module| {
        let (plain, mut ty) = m
            .types
            .iter()
            .find(|(_, t)| t.name.as_deref() == Some("Plain"))
            .map(|(h, t)| (h, t.clone()))
            .unwrap();
        let naga::TypeInner::Struct { members, .. } = &mut ty.inner else {
            unreachable!()
        };
        members[1].binding = Some(naga::Binding::BuiltIn(naga::BuiltIn::PointSize));
        m.types.replace(plain, ty);
    };
    for (front, cull) in [
        (FrontFace::CounterClockwise, CullMode::None),
        (FrontFace::CounterClockwise, CullMode::Front),
        (FrontFace::Clockwise, CullMode::Back),
    ] {
        for wide in [false, true] {
            let depth = Some(Format::Depth32Float);
            let mut s = Scene::new((4, 4), Format::Rgba32Float, 1, depth, &vertices);
            s.with_raster(RasterDesc {
                front,
                cull,
                ..raster()
            });
            let p = match wide {
                false => s.program("plain", "value"),
                true => s.program_edited("plain", "white", &sized),
            };
            let points = With {
                points: true,
                ..With::default()
            };
            s.draw_with(&p, None, points);
            s.healthy();
            let depths = s.depths();
            for (n, (x, y, cx, cy)) in centres(4, 4).enumerate() {
                let mut want = (0.0, 1.0f32);
                for [px, py, z, v] in [[0.25, 0.5, 0.25, 3.0], [2.5, 2.5, 0.75, 5.0]] {
                    let half = if wide { v / 2.0 } else { 0.5 };
                    // A square holds its upper and left sides and not its others.
                    let inside = |at: f64, middle: f64| at >= middle - half && at < middle + half;
                    if inside(cx, px) && inside(cy, py) {
                        want = (if wide { 1.0 } else { v }, z as f32);
                    }
                }
                let what = format!("{front:?}, {cull:?}, wide {wide}, ({x}, {y})");
                assert_eq!(f64::from(s.texel(x, y)[0]), want.0, "{what}");
                let depth = f32::from_le_bytes(depths[4 * n..][..4].try_into().unwrap());
                assert_eq!(depth, want.1, "{what}");
            }
        }
    }
}

/// A point faces front, whichever way round a triangle has to be for it.
#[test]
fn a_point_faces_front_whichever_way_a_triangle_does() {
    let middle = [[0.25f32, -0.25, 0.5, 1.0, 0.0, 0.0, 0.0, 0.0]; 1];
    for front in [FrontFace::CounterClockwise, FrontFace::Clockwise] {
        let mut s = Scene::new((4, 4), Format::Rgba32Float, 1, None, &middle);
        s.with_raster(RasterDesc { front, ..raster() });
        let p = s.program("direct", "facing");
        let points = With {
            points: true,
            ..With::default()
        };
        s.draw_with(&p, None, points);
        s.healthy();
        assert_eq!(s.texel(2, 2), [1.0; 4], "{front:?}");
    }
}

/// Of a triangle that reaches through the nearest and the farthest depth only what lies between them is drawn.
#[test]
fn a_triangle_is_cut_at_the_nearest_and_the_farthest_depth() {
    // Depth rises by a half from one side of the target to its middle, from `first` at its left.
    for (first, drawn) in [
        (0.25f32, [true, true, true, false]),
        (-0.5, [false, false, true, true]),
        (0.0, [true; 4]),
    ] {
        let corner = |x: f32, y: f32| {
            let depth = first + 0.5 * (x + 1.0);
            [x, y, depth, 1.0, 0.0, 0.0, 0.0, 0.0]
        };
        let vertices = [corner(-1.0, -1.0), corner(3.0, -1.0), corner(-1.0, 3.0)];
        let mut s = Scene::new((4, 4), Format::Rgba32Float, 1, None, &vertices);
        let p = s.program("direct", "white");
        s.draw(&p, None);
        s.healthy();
        for (x, y) in (0..4).flat_map(|y| (0..4).map(move |x| (x, y))) {
            let want = if drawn[x as usize] { 1.0 } else { 0.0 };
            assert_eq!(s.texel(x, y), [want; 4], "from {first}, ({x}, {y})");
        }
    }
}

/// Two samples lie where Direct3D and Vulkan put them, the first three quarters across and down its pixel and the second a
/// quarter: a triangle right of the pixel's middle covers the first alone, and one left of it the second.
#[test]
fn two_samples_lie_at_opposite_quarters() {
    let at = |x: f32, y: f32| [x, y, 0.5, 1.0, 0.0, 0.0, 0.0, 0.0];
    let right = [at(0.0, -9.0), at(9.0, 0.0), at(0.0, 9.0)];
    let left = [at(0.0, -9.0), at(0.0, 9.0), at(-9.0, 0.0)];
    let upper = [at(-9.0, 0.0), at(9.0, 0.0), at(0.0, 9.0)];
    for (triangle, want) in [
        (right, [[255; 4], [0; 4]]),
        (left, [[0; 4], [255; 4]]),
        (upper, [[0; 4], [255; 4]]),
    ] {
        let mut s = Scene::on(
            two_sampled(),
            (1, 1),
            Format::Rgba8Unorm,
            2,
            None,
            &triangle,
        );
        let p = s.program("direct", "white");
        s.draw(&p, None);
        s.healthy();
        assert_eq!(texture_bytes(&s.r, s.color).unwrap(), want.concat());
    }
}

/// A recorder that has targets of two samples as well.
fn two_sampled() -> Recorder {
    let mut caps = full().caps().clone();
    for samples in caps.formats.samples.iter_mut().filter(|n| **n != 0) {
        *samples |= 1 << 1;
    }
    <Recorder as StandaloneGpu>::new(RecorderConfig { caps: Some(caps) }).unwrap()
}

/// A program run per sample runs only at the samples the triangle covers. With four samples at
/// Direct3D's standard positions ((6, 2), (14, 6), (2, 10) and (10, 14) sixteenths of a pixel), a
/// triangle whose right edge is the line x = 1/4 covers sample 2 alone: sample 2 is written and the
/// other three keep their cleared zero.
#[test]
fn a_program_run_per_sample_runs_at_covered_samples_alone() {
    let at = |x: f32, y: f32| [x, y, 0.5, 1.0, 0.0, 0.0, 0.0, 0.0];
    let vertices = [at(-0.5, -3.0), at(-0.5, 3.0), at(-5.0, 0.0)];
    let mut s = Scene::new((1, 1), Format::Rgba8Unorm, 4, None, &vertices);
    let p = s.program("direct", "per_sample");
    s.draw(&p, None);
    s.healthy();
    let planes = texture_bytes(&s.r, s.color).unwrap();
    assert_eq!(planes, [[0; 4], [0; 4], [255; 4], [0; 4]].concat());
}

/// A sample's bias moves its level of detail, and so its filter (Vulkan's selection: minification
/// past level 0, magnification at or below it). Drawn into one pixel over a texture of four texels
/// (one level, red 0, 255, 0, 255) its base level is 0: bias 1 minifies, by a linear filter (at 0.3
/// it weighs texel 0 by 0.3 and texel 1 by 0.7: 0.7); bias -1 magnifies, by the nearest texel
/// (texel 1: 1).
#[test]
fn a_samples_bias_moves_its_level_and_so_its_filter() {
    let mut s = Scene::new((1, 1), Format::Rgba32Float, 1, None, &OVER_ALL);
    let image = filled(
        &mut s.r,
        texture_desc(TextureDimension::D2, Format::Rgba8Unorm, (4, 1, 1), 1),
        &[[0, 0, 0, 255], [255, 0, 0, 255]].concat().repeat(2),
        view_desc(Format::Rgba8Unorm, ViewDimension::D2, 1, 1),
    );
    let minify_linear = sampler(&mut s.r, Filter::Linear, Filter::Nearest);
    let set =
        s.r.create_binding_set(&[
            entry(32, BindingResource::Texture(&image)),
            entry(16, BindingResource::Sampler(&minify_linear)),
        ])
        .unwrap();
    let p = s.program("direct", "biased");
    s.draw(&p, Some(&set));
    s.healthy();
    let got = s.texel(0, 0);
    let want = [0.7, 1.0, 0.0, 1.0];
    for (g, w) in got.iter().zip(want) {
        assert!((f64::from(*g) - w).abs() < CLOSE, "{got:?}");
    }
}

/// A program taking a built-in this back end does not make is refused when it runs, by name: a
/// vertex input other than the vertex and instance numbers, and a fragment input other than the
/// position, facing, sample number and mask (a module changed after it was checked).
#[test]
fn a_built_in_input_this_back_end_does_not_make_is_refused() {
    let as_built_in = |entry: &'static str, built_in: naga::BuiltIn| {
        move |m: &mut naga::Module| {
            for ep in m.entry_points.iter_mut().filter(|e| e.name == entry) {
                ep.function.arguments[0].binding = Some(naga::Binding::BuiltIn(built_in));
            }
        }
    };
    let mut s = Scene::new((1, 1), Format::Rgba32Float, 1, None, &OVER_ALL);
    let p = s.program_edited(
        "direct",
        "white",
        &as_built_in("direct", naga::BuiltIn::BaseInstance),
    );
    s.draw(&p, None);
    assert_eq!(s.r.violations, ["vertex input BaseInstance"]);
    let mut s = Scene::new((1, 1), Format::Rgba32Float, 1, None, &OVER_ALL);
    let p = s.program_edited(
        "plain",
        "value",
        &as_built_in("value", naga::BuiltIn::PrimitiveIndex),
    );
    s.draw(&p, None);
    assert_eq!(s.r.violations, ["fragment input PrimitiveIndex"]);
}

/// A sample with an implicit level of detail over a view of several levels needs derivatives,
/// which this back end does not compute, so it is refused; over a view of one level it reads that
/// level.
#[test]
fn an_implicit_level_of_detail_needs_a_view_of_one_level() {
    for mips in [1, 2] {
        let mut s = Scene::new((1, 1), Format::Rgba32Float, 1, None, &OVER_ALL);
        let image = filled(
            &mut s.r,
            texture_desc(TextureDimension::D2, Format::Rgba8Unorm, (2, 2, 1), 2),
            &[[51, 0, 0, 255].repeat(4), [102, 0, 0, 255].to_vec()].concat(),
            view_desc(Format::Rgba8Unorm, ViewDimension::D2, mips, 1),
        );
        let near = sampler(&mut s.r, Filter::Nearest, Filter::Nearest);
        let set =
            s.r.create_binding_set(&[
                entry(32, BindingResource::Texture(&image)),
                entry(16, BindingResource::Sampler(&near)),
            ])
            .unwrap();
        let p = s.program("direct", "implicit");
        s.draw(&p, Some(&set));
        if mips == 1 {
            s.healthy();
            assert_eq!(s.texel(0, 0), [0.2, 0.0, 0.0, 1.0]);
        } else {
            assert_eq!(
                s.r.violations,
                [
                    "implicit level of detail over several levels needs derivatives, which the recording back end does not compute"
                ]
            );
        }
    }
}

/// Sampling at an explicit level, by Vulkan's selection: the level is clamped to the view's last
/// (level 5 of a view of levels 0 and 1 of a 3-level texture reads level 1, red 20); the layer to
/// the view's last (layer 7 of a view of layers 0 and 1 of 4 reads layer 1, red 50); a linear
/// filter weighs a 3D texture's slices too (depth 0.375 of 2 slices is a quarter of the way from
/// slice 0, red 0, to slice 1, red 200: 50); and at level of detail 0 the magnification filter
/// applies (nearest of 4 texels red 0, 255, 0, 255 at 0.3 is texel 1, where a linear filter would
/// give 0.7).
#[test]
fn explicit_levels_and_layers_clamp_to_the_view_and_filters_weigh_every_axis() {
    let mut r = full();
    let out = buffer(
        &mut r,
        16,
        BufferUsage::STORAGE | BufferUsage::COPY_SRC | BufferUsage::READ_BACK,
    );
    let red = |values: &[u8], each: usize| -> Vec<u8> {
        values
            .iter()
            .flat_map(|&v| [v, 0, 0, 255].repeat(each))
            .collect()
    };
    let rgba = Format::Rgba8Unorm;
    let levels = filled(
        &mut r,
        texture_desc(TextureDimension::D2, rgba, (4, 4, 1), 3),
        &[red(&[10], 16), red(&[20], 4), red(&[30], 1)].concat(),
        view_desc(rgba, ViewDimension::D2, 2, 1),
    );
    let layers = filled(
        &mut r,
        texture_desc(TextureDimension::D2, rgba, (2, 2, 4), 1),
        &red(&[40, 50, 60, 70], 4),
        view_desc(rgba, ViewDimension::D2Array, 1, 2),
    );
    let deep = filled(
        &mut r,
        texture_desc(TextureDimension::D3, rgba, (2, 2, 2), 1),
        &red(&[0, 200], 4),
        view_desc(rgba, ViewDimension::D3, 1, 1),
    );
    let stripes = filled(
        &mut r,
        texture_desc(TextureDimension::D2, rgba, (4, 1, 1), 1),
        &red(&[0, 255, 0, 255], 1),
        view_desc(rgba, ViewDimension::D2, 1, 1),
    );
    let nearest = sampler(&mut r, Filter::Nearest, Filter::Nearest);
    let linear = sampler(&mut r, Filter::Linear, Filter::Linear);
    let magnify_nearest = sampler(&mut r, Filter::Linear, Filter::Nearest);
    let set = r
        .create_binding_set(&[
            entry(
                0,
                BindingResource::StorageBuffer {
                    range: BufferRange {
                        buffer: &out,
                        offset: 0,
                        size: 16,
                    },
                    writable: true,
                },
            ),
            entry(35, BindingResource::Texture(&levels)),
            entry(36, BindingResource::Texture(&layers)),
            entry(37, BindingResource::Texture(&deep)),
            entry(38, BindingResource::Texture(&stripes)),
            entry(17, BindingResource::Sampler(&nearest)),
            entry(18, BindingResource::Sampler(&linear)),
            entry(19, BindingResource::Sampler(&magnify_nearest)),
        ])
        .unwrap();
    let s = shader(&mut r, "sampling", ShaderStage::Compute, &|_| {});
    let program = r.create_program(&Program::Compute(&s)).unwrap();
    r.dispatch(&DispatchCall {
        program: &program,
        bindings: [Some(&set), None, None, None],
        immediates: &[],
        groups: DispatchGroups::Direct([1, 1, 1]),
    })
    .unwrap();
    assert_eq!(r.violations, Vec::<String>::new());
    let mut got = vec![0; 16];
    r.read_back_now(
        &ReadSource::Buffer {
            buffer: &out,
            offset: 0,
            size: 16,
        },
        &mut got,
    )
    .unwrap();
    let got: Vec<f64> = got
        .as_chunks::<4>()
        .0
        .iter()
        .map(|w| f64::from(f32::from_le_bytes(*w)))
        .collect();
    let want = [20.0 / 255.0, 50.0 / 255.0, 50.0 / 255.0, 1.0];
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() < CLOSE, "{got:?}");
    }
}

/// A program that reads `texture_2d<i32>` takes a view of signed integers (WebGPU's sample type
/// `sint`), reading its values (-3 here), and no other: a view of normalised bytes is refused,
/// even when the draw covers no pixel.
#[test]
fn a_signed_integer_texture_is_read_through_a_signed_integer_view_alone() {
    for (format, vertices) in [(Format::Rgba8Sint, OVER_ALL), (Format::Rgba8Unorm, NO_AREA)] {
        let mut s = Scene::new((1, 1), Format::Rgba32Float, 1, None, &vertices);
        let image = filled(
            &mut s.r,
            texture_desc(TextureDimension::D2, format, (1, 1, 1), 1),
            &[253, 0, 0, 255],
            view_desc(format, ViewDimension::D2, 1, 1),
        );
        let set =
            s.r.create_binding_set(&[entry(33, BindingResource::Texture(&image))])
                .unwrap();
        let p = s.program("direct", "signed");
        s.draw(&p, Some(&set));
        if format == Format::Rgba8Sint {
            s.healthy();
            assert_eq!(s.texel(0, 0), [-3.0, 0.0, 0.0, -1.0]);
        } else {
            assert_eq!(
                s.r.violations,
                ["a Rgba8Unorm view at (0, 33) where the program reads another sample type"]
            );
        }
    }
}

/// Where the program declares a sampler, a sampler is bound: a texture there is refused when the
/// draw is made, before any pixel is shaded, so even a draw that covers none.
#[test]
fn a_programs_sampler_is_bound_to_a_sampler() {
    let mut s = Scene::new((1, 1), Format::Rgba32Float, 1, None, &NO_AREA);
    let image = filled(
        &mut s.r,
        texture_desc(TextureDimension::D2, Format::Rgba8Unorm, (1, 1, 1), 1),
        &[0, 0, 0, 255],
        view_desc(Format::Rgba8Unorm, ViewDimension::D2, 1, 1),
    );
    let set =
        s.r.create_binding_set(&[
            entry(32, BindingResource::Texture(&image)),
            entry(34, BindingResource::Texture(&image)),
        ])
        .unwrap();
    let p = s.program("direct", "through_misplaced");
    s.draw(&p, Some(&set));
    assert_eq!(s.r.violations, ["no sampler at (0, 34)"]);
}

/// Arrays of bindings are read through resource tables, which this back end reports absent: a draw
/// of a program that reads one is refused.
#[test]
fn a_program_reading_a_binding_array_is_refused() {
    let mut s = Scene::new((1, 1), Format::Rgba32Float, 1, None, &OVER_ALL);
    let image = filled(
        &mut s.r,
        texture_desc(TextureDimension::D2, Format::Rgba8Unorm, (1, 1, 1), 1),
        &[0, 0, 0, 255],
        view_desc(Format::Rgba8Unorm, ViewDimension::D2, 1, 1),
    );
    let set =
        s.r.create_binding_set(&[entry(40, BindingResource::Texture(&image))])
            .unwrap();
    let p = s.program("direct", "arrayed");
    s.draw(&p, Some(&set));
    assert_eq!(
        s.r.violations,
        [
            "a binding array at (0, 40), read through resource tables, which this back end reports absent"
        ]
    );
}

/// A compute program is dispatched, never drawn.
#[test]
fn a_compute_program_is_not_drawn() {
    let mut s = Scene::new((1, 1), Format::Rgba32Float, 1, None, &OVER_ALL);
    let c = shader(&mut s.r, "nothing", ShaderStage::Compute, &|_| {});
    let p = s.r.create_program(&Program::Compute(&c)).unwrap();
    s.draw(&p, None);
    assert_eq!(s.r.violations, ["a compute program drawn"]);
}

/// Whether a no-overwrite write over bytes `start` to `end` of the buffer a draw read is refused:
/// such a write may touch no byte an unfinished command reads (`WriteMode::NoOverwrite`).
fn no_overwrite_refused((start, end): (u64, u64), draw: impl FnOnce(&mut Scene) -> Id) -> bool {
    let mut s = Scene::new((1, 1), Format::Rgba32Float, 1, None, &OVER_ALL);
    let read = draw(&mut s);
    s.healthy();
    s.r.write_buffer(
        &read,
        start,
        &vec![0; (end - start) as usize],
        WriteMode::NoOverwrite,
    );
    !s.r.violations.is_empty()
}

/// An indexed draw reads its indices from `first` for `count`: 16-bit indices 2 to 4 are bytes 4
/// to 10, and no others.
#[test]
fn an_indexed_draw_reads_its_indices_from_first_for_count() {
    let draw = |s: &mut Scene| {
        let indices = buffer(&mut s.r, 16, BufferUsage::INDEX | BufferUsage::COPY_DST);
        let mut bytes = [0u8; 16];
        bytes[4..10].copy_from_slice(&[0, 0, 1, 0, 2, 0]);
        s.r.write_buffer(&indices, 0, &bytes, WriteMode::Discard);
        let p = s.program("direct", "white");
        s.draw_with(
            &p,
            None,
            With {
                index: Some(IndexBinding {
                    buffer: &indices,
                    offset: 0,
                    format: IndexFormat::U16,
                }),
                range: Some(DrawRange::Indexed {
                    first: 2,
                    count: 3,
                    base_vertex: 0,
                    first_instance: 0,
                    instances: 1,
                }),
                ..With::default()
            },
        );
        indices
    };
    for (range, refused) in [
        ((2, 4), false),
        ((10, 12), false),
        ((4, 5), true),
        ((9, 10), true),
    ] {
        assert_eq!(no_overwrite_refused(range, draw), refused, "{range:?}");
    }
}

/// A stream stepped once every 2 instances, read from `first_instance` 1, holds one element for
/// instances 1 and 2, the next for 3 and 4, and so on; its attribute (3 floats at byte 4 of each
/// 16-byte element) spans bytes 4 to 16 of an element. 7 instances read elements 1 to 4, bytes 20
/// to 80; 4 instances elements 1 and 2, bytes 20 to 48; none read nothing.
#[test]
fn an_instance_stream_reads_the_elements_its_instances_step_through() {
    let draw = |instances: u32| {
        move |s: &mut Scene| {
            let stepped = buffer(&mut s.r, 256, BufferUsage::VERTEX | BufferUsage::COPY_DST);
            s.r.write_buffer(&stepped, 0, &[0; 256], WriteMode::Discard);
            let mut desc = VertexLayoutDesc {
                streams: [None; MAX_VERTEX_STREAMS],
                attributes: [None; MAX_VERTEX_STREAMS],
            };
            desc.streams[0] = Some(VertexStream {
                stride: 32,
                step: StepMode::Vertex,
            });
            desc.streams[1] = Some(VertexStream {
                stride: 16,
                step: StepMode::Instance(2),
            });
            desc.attributes[0] = Some(VertexAttribute {
                location: 0,
                stream: 0,
                offset: 0,
                format: VertexFormat::Float32x4,
            });
            desc.attributes[1] = Some(VertexAttribute {
                location: 1,
                stream: 1,
                offset: 4,
                format: VertexFormat::Float32x3,
            });
            let layout = s.r.create_vertex_layout(&desc).unwrap();
            let vertices = s.vertices;
            let streams = [
                Some(VertexBinding {
                    buffer: &vertices,
                    offset: 0,
                }),
                Some(VertexBinding {
                    buffer: &stepped,
                    offset: 0,
                }),
            ];
            let p = s.program("instanced", "white");
            s.draw_with(
                &p,
                None,
                With {
                    layout: Some(&layout),
                    streams: Some(&streams),
                    range: Some(DrawRange::Vertices {
                        first: 0,
                        count: 3,
                        first_instance: 1,
                        instances,
                    }),
                    ..With::default()
                },
            );
            stepped
        }
    };
    let cases = [
        (7, (16, 20), false),
        (7, (80, 84), false),
        (7, (20, 21), true),
        (7, (79, 80), true),
        (4, (48, 52), false),
        (4, (47, 48), true),
        (0, (0, 256), false),
    ];
    for (instances, range, refused) in cases {
        assert_eq!(
            no_overwrite_refused(range, draw(instances)),
            refused,
            "{instances} instances, {range:?}"
        );
    }
}

/// A viewport may start and end inside pixels: one from x 0.75, 1 wide, over a 2 by 1 target holds
/// the centre of pixel 1 and not that of pixel 0, so a triangle over all of it covers pixel 1 alone.
#[test]
fn a_fractional_viewport_draws_where_it_lies() {
    let mut s = Scene::new((2, 1), Format::Rgba32Float, 1, None, &OVER_ALL);
    let p = s.program("direct", "white");
    let viewport = Viewport {
        x: 0.75f32.to_bits(),
        y: 0f32.to_bits(),
        width: 1f32.to_bits(),
        height: 1f32.to_bits(),
        min_depth: 0f32.to_bits(),
        max_depth: 1f32.to_bits(),
    };
    s.draw_with(
        &p,
        None,
        With {
            viewport: Some(viewport),
            ..With::default()
        },
    );
    s.healthy();
    assert_eq!([s.texel(0, 0)[0], s.texel(1, 0)[0]], [0.0, 1.0]);
}

/// 8-bit indices are read one byte each: indices 0, 1 and 2 draw [`OVER_ALL`].
#[test]
fn eight_bit_indices_are_read_a_byte_each() {
    let mut s = Scene::new((1, 1), Format::Rgba32Float, 1, None, &OVER_ALL);
    let indices = buffer(&mut s.r, 4, BufferUsage::INDEX | BufferUsage::COPY_DST);
    s.r.write_buffer(&indices, 0, &[0, 1, 2, 0], WriteMode::Discard);
    let p = s.program("direct", "white");
    s.draw_with(
        &p,
        None,
        With {
            index: Some(IndexBinding {
                buffer: &indices,
                offset: 0,
                format: IndexFormat::U8,
            }),
            range: Some(DrawRange::Indexed {
                first: 0,
                count: 3,
                base_vertex: 0,
                first_instance: 0,
                instances: 1,
            }),
            ..With::default()
        },
    );
    s.healthy();
    assert_eq!(s.texel(0, 0), [1.0; 4]);
}

/// A recorded draw tells the indices it reads: one of indices its buffer's, one without them none, though a buffer is bound
/// beside it.
#[test]
fn a_recorded_draw_tells_the_indices_it_reads() {
    let mut s = Scene::new((1, 1), Format::Rgba32Float, 1, None, &OVER_ALL);
    let indices = buffer(&mut s.r, 4, BufferUsage::INDEX | BufferUsage::COPY_DST);
    s.r.write_buffer(&indices, 0, &[0, 1, 2, 0], WriteMode::Discard);
    let p = s.program("direct", "white");
    let read = DrawRange::Indexed {
        first: 0,
        count: 3,
        base_vertex: 0,
        first_instance: 0,
        instances: 1,
    };
    for (range, told) in [
        (Some(read), Some((indices, 0, IndexFormat::U8))),
        (None, None),
    ] {
        s.draw_with(
            &p,
            None,
            With {
                index: Some(IndexBinding {
                    buffer: &indices,
                    offset: 0,
                    format: IndexFormat::U8,
                }),
                range,
                ..With::default()
            },
        );
        let last = s.r.calls.iter().rev().find_map(|call| match call {
            crate::Call::Draw(drawn) => Some(drawn.index),
            _ => None,
        });
        assert_eq!(last, Some(told));
        s.healthy();
    }
}

/// A draw recorded after a submit belongs to the next submit: waiting for the earlier one does not
/// finish it, so a no-overwrite write over the vertices it read is still refused.
#[test]
fn waiting_for_an_earlier_submit_leaves_a_later_draw_unfinished() {
    let mut s = Scene::new((1, 1), Format::Rgba32Float, 1, None, &OVER_ALL);
    let fence = s.r.submit();
    let p = s.program("direct", "white");
    s.draw(&p, None);
    s.healthy();
    s.r.wait_fence(&fence);
    let vertices = s.vertices;
    s.r.write_buffer(&vertices, 0, &[0; 4], WriteMode::NoOverwrite);
    assert_eq!(s.r.violations.len(), 1, "{:?}", s.r.violations);
}

/// A pass uses only the slice of a 3D texture its attachment names: after a pass into slice 1 of a
/// 1 by 1 by 2 texture, a no-overwrite write may touch slice 0 and not slice 1.
#[test]
fn a_pass_uses_only_the_slice_of_a_3d_target_it_draws_into() {
    for (slice, refused) in [(0, false), (1, true)] {
        let mut r = full();
        let texture = r
            .create_texture(&TextureDesc {
                usage: TextureUsage::RENDER | TextureUsage::COPY_DST,
                ..texture_desc(TextureDimension::D3, Format::Rgba8Unorm, (1, 1, 2), 1)
            })
            .unwrap();
        let view = r
            .create_view(
                &texture,
                &view_desc(Format::Rgba8Unorm, ViewDimension::D3, 1, 1),
            )
            .unwrap();
        let mut pass = PassDesc {
            colors: Default::default(),
            depth: None,
            empty: None,
            occlusion: None,
        };
        pass.colors[0] = Some(ColorAttachment {
            view: &view,
            depth_slice: 1,
            resolve: None,
            load: LoadOp::Clear([0; 4]),
            store: StoreOp::Store,
        });
        r.begin_pass(&pass);
        r.end_pass();
        assert_eq!(r.violations, Vec::<String>::new());
        r.write_texture(
            &TextureRegion {
                texture: &texture,
                mip: 0,
                layer: 0,
                origin: Origin {
                    x: 0,
                    y: 0,
                    z: slice,
                },
                stencil: false,
            },
            Extent {
                width: 1,
                height: 1,
                depth_or_layers: 1,
            },
            &[0; 4],
            4,
            1,
            WriteMode::NoOverwrite,
        );
        assert_eq!(!r.violations.is_empty(), refused, "slice {slice}");
    }
}

/// A clear value of a signed integer target is read as signed integers: -5, 3, -128 and 127 clear
/// an `Rgba8Sint` texel to the bytes 251, 3, 128 and 127.
#[test]
fn a_signed_integer_target_clears_to_signed_values() {
    let mut s = Scene::new((1, 1), Format::Rgba8Sint, 1, None, &NO_AREA);
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &s.color_view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear([-5i32, 3, -128, 127].map(|v| v as u32)),
        store: StoreOp::Store,
    });
    s.r.begin_pass(&pass);
    s.r.end_pass();
    s.healthy();
    assert_eq!(texture_bytes(&s.r, s.color).unwrap(), [251, 3, 128, 127]);
}

/// A vertex output whose interpolation is unstated is perspective for a float (WGSL's default), so
/// a fragment input stating perspective takes it and one stating flat does not; an integer one is flat.
#[test]
fn an_unstated_float_output_meets_a_perspective_input() {
    let unstated_output = |m: &mut naga::Module| {
        for name in ["Plain", "Whole"] {
            let (h, mut plain) = m
                .types
                .iter()
                .find(|(_, t)| t.name.as_deref() == Some(name))
                .map(|(h, t)| (h, t.clone()))
                .unwrap();
            if let naga::TypeInner::Struct { members, .. } = &mut plain.inner {
                for member in members {
                    if let Some(naga::Binding::Location {
                        interpolation,
                        sampling,
                        ..
                    }) = &mut member.binding
                    {
                        *interpolation = None;
                        *sampling = None;
                    }
                }
            }
            m.types.replace(h, plain);
        }
    };
    for (fragment, refused) in [("value", false), ("flat_value", true)] {
        let mut s = Scene::new((1, 1), Format::Rgba32Float, 1, None, &OVER_ALL);
        let v = shader(&mut s.r, "plain", ShaderStage::Vertex, &unstated_output);
        let f = shader(&mut s.r, fragment, ShaderStage::Fragment, &|_| {});
        let made = s.r.create_program(&Program::Render {
            vertex: &v,
            fragment: Some(&f),
        });
        let want = if refused {
            Err(GpuError::Invalid(
                "a fragment input of another type, interpolation or sampling than the vertex output",
            ))
        } else {
            Ok(())
        };
        assert_eq!(made.map(|_| ()), want, "{fragment}");
    }
    let mut s = Scene::new((1, 1), Format::Rgba32Float, 1, None, &OVER_ALL);
    let v = shader(&mut s.r, "whole", ShaderStage::Vertex, &unstated_output);
    let f = shader(&mut s.r, "whole_value", ShaderStage::Fragment, &|_| {});
    let made = s.r.create_program(&Program::Render {
        vertex: &v,
        fragment: Some(&f),
    });
    assert_eq!(made.map(|_| ()), Ok(()), "whole_value");
}

/// A fragment's own depth is kept within the viewport's depth range, as WebGPU asks: 0.9 and 0.1 in a range of 0.25 to 0.5
/// are stored as its ends, and 0.375 as it is.
#[test]
fn a_fragments_depth_stays_in_the_viewports_range() {
    for (entry, stored) in [
        ("depth_past", 0.5f32),
        ("depth_before", 0.25),
        ("depth_within", 0.375),
    ] {
        let depth = Some(Format::Depth32Float);
        let mut s = Scene::new((1, 1), Format::Rgba32Float, 1, depth, &OVER_ALL);
        let p = s.program("direct", entry);
        let viewport = Viewport {
            x: 0,
            y: 0,
            width: 1.0f32.to_bits(),
            height: 1.0f32.to_bits(),
            min_depth: 0.25f32.to_bits(),
            max_depth: 0.5f32.to_bits(),
        };
        let with = With {
            viewport: Some(viewport),
            ..With::default()
        };
        s.draw_with(&p, None, with);
        s.healthy();
        assert_eq!(s.depths(), stored.to_le_bytes(), "{entry}");
    }
}

/// A slope that falls along an axis biases by as much as one that rises along it: 0.02 a pixel, either way, on either axis.
#[test]
fn a_slope_scaled_depth_bias_adds_the_slopes_size() {
    for (dx, dy) in [(0.02f64, 0.0), (-0.02, 0.0), (0.0, 0.02), (0.0, -0.02)] {
        let plane = |x: f64, y: f64| 0.5 + dx * (x - 2.0) + dy * (y - 2.0);
        let at = |x: f32, y: f32, sx: f64, sy: f64| {
            [x, y, plane(sx, sy) as f32, 1.0, 0.0, 0.0, 0.0, 0.0]
        };
        let vertices = [
            at(-1.0, 1.0, 0.0, 0.0),
            at(3.0, 1.0, 8.0, 0.0),
            at(-1.0, -3.0, 0.0, 8.0),
        ];
        let depth = Some(Format::Depth32Float);
        let mut s = Scene::new((4, 4), Format::Rgba32Float, 1, depth, &vertices);
        s.with_raster(RasterDesc {
            depth_bias_slope: 1.0f32.to_bits(),
            ..raster()
        });
        let p = s.program("direct", "white");
        s.draw(&p, None);
        s.healthy();
        let depths = s.depths();
        for (x, y, cx, cy) in centres(4, 4) {
            let at = ((y * 4 + x) * 4) as usize;
            let got = f64::from(f32::from_le_bytes(depths[at..at + 4].try_into().unwrap()));
            let want = plane(cx, cy) + 0.02;
            assert!(
                (got - want).abs() < CLOSE,
                "({dx}, {dy}) at ({x}, {y}): {got}"
            );
        }
    }
}

/// A viewport may begin left of its target and above it: the part of it there is drawn, each pixel where it lies.
#[test]
fn a_viewport_beginning_off_the_target_draws_the_rest() {
    let mut s = Scene::new((2, 2), Format::Rgba32Float, 1, None, &OVER_ALL);
    let p = s.program("direct", "placed");
    let viewport = Viewport {
        x: (-3.0f32).to_bits(),
        y: (-1.0f32).to_bits(),
        width: 4.0f32.to_bits(),
        height: 2.0f32.to_bits(),
        min_depth: 0,
        max_depth: 1.0f32.to_bits(),
    };
    let with = With {
        viewport: Some(viewport),
        ..With::default()
    };
    s.draw_with(&p, None, with);
    s.healthy();
    // The viewport ends one pixel in, each way.
    assert_eq!(s.texel(0, 0), [0.5, 0.5, 0.0, 1.0]);
    for (x, y) in [(1, 0), (0, 1), (1, 1)] {
        assert_eq!(s.texel(x, y), [0.0; 4], "({x}, {y})");
    }
}

/// A load from a depth texture gives its depth, one number.
#[test]
fn a_load_from_a_depth_texture_is_its_depth() {
    let mut s = Scene::new((1, 1), Format::Rgba32Float, 1, None, &OVER_ALL);
    let p = s.program("direct", "stored_depth");
    let desc = TextureDesc {
        usage: TextureUsage::SAMPLE | TextureUsage::COPY_DST,
        ..texture_desc(TextureDimension::D2, Format::Depth32Float, (1, 1, 1), 1)
    };
    let view = view_desc(Format::Depth32Float, ViewDimension::D2, 1, 1);
    let view = filled(&mut s.r, desc, &0.625f32.to_le_bytes(), view);
    let bound = entry(34, BindingResource::Texture(&view));
    let set = s.r.create_binding_set(&[bound]).unwrap();
    s.draw(&p, Some(&set));
    s.healthy();
    assert_eq!(s.texel(0, 0), [0.625, 0.0, 0.0, 1.0]);
}

/// Waiting for a read back that has come submits nothing: what was recorded since stays unsubmitted.
#[test]
fn waiting_for_what_has_come_submits_nothing() {
    let mut r = full();
    let held = buffer(&mut r, 4, BufferUsage::COPY_SRC | BufferUsage::COPY_DST);
    let source = ReadSource::Buffer {
        buffer: &held,
        offset: 0,
        size: 4,
    };
    let first = r.read_back(&source).unwrap();
    r.wait_read(&first);
    let second = r.read_back(&source).unwrap();
    r.wait_read(&first);
    assert_eq!(r.read_state(&second), ReadState::Pending);
    r.wait_read(&second);
    assert_eq!(r.read_state(&second), ReadState::Ready);
    assert_eq!(r.violations, Vec::<String>::new());
}

/// A write of a texture's depth aspect takes rows of 4 bytes a texel: a row pitch of 4 for a
/// region 2 texels wide of a `Depth32FloatStencil8` texture is refused.
#[test]
fn a_depth_aspect_write_needs_four_bytes_a_texel_in_each_row() {
    for (pitch, refused) in [(8, false), (4, true)] {
        let mut r = full();
        let texture = r
            .create_texture(&TextureDesc {
                usage: TextureUsage::COPY_DST,
                ..texture_desc(
                    TextureDimension::D2,
                    Format::Depth32FloatStencil8,
                    (2, 1, 1),
                    1,
                )
            })
            .unwrap();
        r.write_texture(
            &TextureRegion {
                texture: &texture,
                mip: 0,
                layer: 0,
                origin: Origin { x: 0, y: 0, z: 0 },
                stencil: false,
            },
            Extent {
                width: 2,
                height: 1,
                depth_or_layers: 1,
            },
            &[0; 8],
            pitch,
            1,
            WriteMode::Ordered,
        );
        assert_eq!(
            !r.violations.is_empty(),
            refused,
            "pitch {pitch}: {:?}",
            r.violations
        );
    }
}

/// Waiting for a read back finishes the work submitted with it and no later work: after a draw, a
/// read back and the wait for it, the draw's vertices may be written without overwriting; a draw
/// recorded after that stays unfinished through a second wait for the same read back.
#[test]
fn waiting_for_a_read_back_finishes_the_work_submitted_with_it_alone() {
    let mut s = Scene::new((1, 1), Format::Rgba32Float, 1, None, &OVER_ALL);
    let p = s.program("direct", "white");
    s.draw(&p, None);
    let read = buffer(&mut s.r, 4, BufferUsage::COPY_SRC | BufferUsage::READ_BACK);
    let readback =
        s.r.read_back(&ReadSource::Buffer {
            buffer: &read,
            offset: 0,
            size: 4,
        })
        .unwrap();
    s.r.wait_read(&readback);
    let bytes: Vec<u8> = OVER_ALL
        .iter()
        .flatten()
        .flat_map(|f| f.to_le_bytes())
        .collect();
    let later = buffer(
        &mut s.r,
        bytes.len() as u64,
        BufferUsage::VERTEX | BufferUsage::COPY_DST,
    );
    s.r.write_buffer(&later, 0, &bytes, WriteMode::Discard);
    let streams = [Some(VertexBinding {
        buffer: &later,
        offset: 0,
    })];
    s.draw_with(
        &p,
        None,
        With {
            streams: Some(&streams),
            ..With::default()
        },
    );
    s.r.wait_read(&readback);
    s.healthy();
    let vertices = s.vertices;
    s.r.write_buffer(&vertices, 0, &[0; 4], WriteMode::NoOverwrite);
    assert_eq!(s.r.violations, Vec::<String>::new());
    s.r.write_buffer(&later, 0, &[0; 4], WriteMode::NoOverwrite);
    assert_eq!(s.r.violations.len(), 1, "{:?}", s.r.violations);
}

/// A draw of no index or of no instance reads none of the bytes of its indices or streams, whether a stream steps by vertex
/// or by instance: they may be written without overwriting after it. After a draw of one triangle none of them may.
#[test]
fn a_draw_of_nothing_reads_no_byte_of_its_buffers() {
    for (count, instances, reads) in [(3, 1, true), (0, 1, false), (3, 0, false)] {
        for step in [StepMode::Vertex, StepMode::Instance(1)] {
            let mut s = Scene::new((1, 1), Format::Rgba32Float, 1, None, &OVER_ALL);
            let p = s.program("direct", "white");
            let mut desc = VertexLayoutDesc {
                streams: [None; MAX_VERTEX_STREAMS],
                attributes: [None; MAX_VERTEX_STREAMS],
            };
            let stride = 16;
            desc.streams[0] = Some(VertexStream { stride, step });
            desc.attributes[0] = Some(VertexAttribute {
                location: 0,
                stream: 0,
                offset: 0,
                format: VertexFormat::Float32x4,
            });
            let layout = s.r.create_vertex_layout(&desc).unwrap();
            let indices = buffer(&mut s.r, 12, BufferUsage::INDEX | BufferUsage::COPY_DST);
            s.r.write_buffer(&indices, 0, &[0; 12], WriteMode::Discard);
            let index = IndexBinding {
                buffer: &indices,
                offset: 0,
                format: IndexFormat::U32,
            };
            let range = DrawRange::Indexed {
                first: 0,
                count,
                base_vertex: 0,
                first_instance: 0,
                instances,
            };
            s.draw_with(
                &p,
                None,
                With {
                    layout: Some(&layout),
                    index: Some(index),
                    range: Some(range),
                    ..With::default()
                },
            );
            s.healthy();
            let vertices = s.vertices;
            for (n, read) in [vertices, indices].iter().enumerate() {
                s.r.violations.clear();
                s.r.write_buffer(read, 0, &[0; 4], WriteMode::NoOverwrite);
                let refused = !s.r.violations.is_empty();
                assert_eq!(
                    refused, reads,
                    "buffer {n}: {count} of {instances}, {step:?}"
                );
            }
        }
    }
}

/// The vertices of each whole primitive a topology makes, in the order drawn: a list's leftover
/// vertices draw nothing, a strip's lines and triangles overlap, a restart starts a strip anew, and
/// an odd triangle of a triangle strip keeps its provoking vertex where every API puts it: (i, i + 2,
/// i + 1) with the first vertex provoking, (i + 1, i, i + 2) with the last.
#[test]
fn each_topology_draws_its_whole_primitives_in_order() {
    let list = |n: u32| (0..n).map(Some).collect::<Vec<_>>();
    let first = ProvokingVertex::First;
    let cases: [(Topology, Vec<Option<u32>>, ProvokingVertex, Vec<u32>); 11] = [
        (Topology::PointList, list(3), first, vec![0, 1, 2]),
        (Topology::LineList, list(5), first, vec![0, 1, 2, 3]),
        (
            Topology::TriangleList,
            list(7),
            first,
            vec![0, 1, 2, 3, 4, 5],
        ),
        (Topology::LineStrip, list(3), first, vec![0, 1, 1, 2]),
        (
            Topology::TriangleStrip,
            list(4),
            first,
            vec![0, 1, 2, 1, 3, 2],
        ),
        (
            Topology::TriangleStrip,
            list(4),
            ProvokingVertex::Last,
            vec![0, 1, 2, 2, 1, 3],
        ),
        (
            Topology::TriangleStrip,
            list(6),
            first,
            vec![0, 1, 2, 1, 3, 2, 2, 3, 4, 3, 5, 4],
        ),
        (
            Topology::TriangleStrip,
            list(6),
            ProvokingVertex::Last,
            vec![0, 1, 2, 2, 1, 3, 2, 3, 4, 4, 3, 5],
        ),
        (
            Topology::LineStrip,
            [
                [Some(0), Some(1), None],
                [Some(2), Some(3), None],
                [Some(4), Some(5), None],
            ]
            .concat(),
            first,
            vec![0, 1, 2, 3, 4, 5],
        ),
        (
            Topology::LineStrip,
            vec![Some(0), Some(1), None, Some(2), Some(3)],
            first,
            vec![0, 1, 2, 3],
        ),
        (
            Topology::TriangleStrip,
            vec![Some(0), Some(1), Some(2), None, Some(3), Some(4)],
            first,
            vec![0, 1, 2],
        ),
    ];
    for (topology, places, provoking, want) in cases {
        assert_eq!(
            assemble(&places, topology, provoking),
            Ok(want),
            "{topology:?} {places:?} {provoking:?}"
        );
    }
}

/// A draw restarts at the largest index where it asks to; one that does not is a strip's on a device without the switch alone.
#[test]
fn a_strip_restarts_unasked_where_no_switch_turns_it_off() {
    let (without, with) = (
        Features::all() - Features::RESTART_SWITCH,
        Features::RESTART_SWITCH,
    );
    for (topology, strip) in [
        (Topology::PointList, false),
        (Topology::LineList, false),
        (Topology::LineStrip, true),
        (Topology::TriangleList, false),
        (Topology::TriangleStrip, true),
    ] {
        for features in [without, with] {
            assert!(restarts(true, topology, features), "{topology:?}");
        }
        assert_eq!(restarts(false, topology, without), strip, "{topology:?}");
        assert!(!restarts(false, topology, with), "{topology:?}");
    }
}

/// A stream no attribute names is read by no draw: one from a later vertex, with that stream bound and as long as
/// one vertex alone, breaks no rule.
#[test]
fn a_stream_no_attribute_names_is_not_read() {
    let corner = |x: f32, y: f32| [x, y, 0.5, 1.0, 0.25, 0.5, 0.75, 1.0];
    let away = [corner(2.0, 2.0); 3];
    let whole = [corner(-1.0, -1.0), corner(3.0, -1.0), corner(-1.0, 3.0)];
    let mut s = Scene::new(
        (2, 2),
        Format::Rgba32Float,
        1,
        None,
        &[away, whole].concat(),
    );
    let program = s.program("direct", "white");
    let mut desc = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    for (stream, step) in [(0, StepMode::Vertex), (1, StepMode::Vertex)] {
        desc.streams[stream] = Some(VertexStream { stride: 32, step });
    }
    for (location, attribute) in desc.attributes[..2].iter_mut().enumerate() {
        *attribute = Some(VertexAttribute {
            location: location as u32,
            stream: 0,
            offset: 16 * location as u32,
            format: VertexFormat::Float32x4,
        });
    }
    let layout = s.r.create_vertex_layout(&desc).unwrap();
    let short = buffer(&mut s.r, 32, BufferUsage::VERTEX);
    let vertices = s.vertices;
    let streams = [&vertices, &short].map(|buffer| Some(VertexBinding { buffer, offset: 0 }));
    s.draw_with(
        &program,
        None,
        With {
            layout: Some(&layout),
            streams: Some(&streams),
            range: Some(DrawRange::Vertices {
                first: 3,
                count: 3,
                first_instance: 0,
                instances: 1,
            }),
            ..With::default()
        },
    );
    s.healthy();
    assert_eq!(s.texel(0, 0), [1.0; 4]);
}

/// A vertex whose w is zero lies at no place on the screen but in a direction: a triangle of two vertices on one edge of
/// the target and a third so far across it covers the target whole, whichever edge, and one of no place at all none of it.
#[test]
fn a_triangle_reaching_without_end_covers_what_it_crosses() {
    let corner = |x: f32, y: f32, w: f32| [x, y, 0.0, w, 0.0, 0.0, 0.0, 0.0];
    for (across, along) in [
        ([1.0, 0.0], 1),
        ([-1.0, 0.0], 1),
        ([0.0, 1.0], 0),
        ([0.0, -1.0], 0),
    ] {
        let edge = |side: f32| match along {
            1 => corner(-across[0], side, 1.0),
            _ => corner(side, -across[1], 1.0),
        };
        let vertices = [edge(-1.0), edge(1.0), corner(across[0], across[1], 0.0)];
        let mut s = Scene::new((4, 4), Format::Rgba32Float, 1, None, &vertices);
        let p = s.program("direct", "white");
        s.draw(&p, None);
        s.healthy();
        for (x, y, _, _) in centres(4, 4) {
            assert_eq!(s.texel(x, y)[0], 1.0, "({x}, {y}) across {across:?}");
        }
    }
    // Toward each corner of the target, from two vertices beyond the one across from it.
    for (x, y) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let vertices = [
            corner(-3.0 * x, y, 1.0),
            corner(x, -3.0 * y, 1.0),
            corner(x, y, 0.0),
        ];
        let mut s = Scene::new((4, 4), Format::Rgba32Float, 1, None, &vertices);
        let p = s.program("direct", "white");
        s.draw(&p, None);
        s.healthy();
        for (px, py, _, _) in centres(4, 4) {
            assert_eq!(s.texel(px, py)[0], 1.0, "({px}, {py}) toward ({x}, {y})");
        }
    }
    for vertices in [
        [corner(0.0, 0.0, 0.0); 3],
        [
            corner(-1.0, -1.0, 1.0),
            corner(3.0, -1.0, 1.0),
            corner(0.0, 0.0, 0.0),
        ],
    ] {
        let mut s = Scene::new((4, 4), Format::Rgba32Float, 1, None, &vertices);
        let p = s.program("direct", "white");
        s.draw(&p, None);
        s.healthy();
        for (x, y, _, _) in centres(4, 4) {
            assert_eq!(s.texel(x, y)[0], 0.0, "({x}, {y}) of {vertices:?}");
        }
    }
}
