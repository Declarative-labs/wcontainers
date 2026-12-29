//! Rules and values over several of a thing hold for each of them, wherever among the others it is: the entries of a
//! set, the streams and indices of a draw, the targets of a pass or a capture, the rows of a region, the attributes of a
//! layout, the values a program passes on, its variables and its stores. Each case breaks the rule at one of them, or
//! gives each a value of its own, and then does so at the next.

use crate::recorder::{full, texture_bytes, with_caps};
use crate::stream::{Bind, Call};
use crate::{Id, Recorder};
use std::array::from_fn;
use wcontainers_gpu::{caps::*, draw::*, error::*, format::*, resource::*, shader::*, state::*, *};

/// A triangle over any whole target at depth 0.5, and white.
pub(super) const COVER: &str = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0);
}
@fragment fn white() -> @location(0) vec4<f32> { return vec4<f32>(1.0); }
";

pub(super) const BUFFER: BufferUsage = BufferUsage::all().difference(BufferUsage::CAPTURE);
pub(super) const TEXTURE: TextureUsage = TextureUsage::all().difference(TextureUsage::STORAGE);
const ALWAYS: StencilFace = StencilFace {
    compare: CompareFn::Always,
    fail: StencilOp::Keep,
    depth_fail: StencilOp::Keep,
    pass: StencilOp::Keep,
};
pub(super) const RASTER: RasterDesc = RasterDesc {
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
};
pub(super) const TESTS: DepthStencilDesc = DepthStencilDesc {
    depth_compare: None,
    depth_write: false,
    stencil: None,
    stencil_read_mask: [0xff; 2],
    stencil_write_mask: [0xff; 2],
    depth_bounds: None,
};
pub(super) const BLEND: BlendDesc = BlendDesc {
    targets: [RenderTargetBlend {
        blend: None,
        writes: ColorWrites::all(),
    }; MAX_COLOR_TARGETS],
    same_for_all: true,
    alpha_to_coverage: false,
    logic_op: None,
};
/// The size of every target here.
pub(super) const SIZE: u32 = 4;
pub(super) const VIEWPORT: [Viewport; 1] = [Viewport {
    x: 0,
    y: 0,
    width: 4.0f32.to_bits(),
    height: 4.0f32.to_bits(),
    min_depth: 0,
    max_depth: 1.0f32.to_bits(),
}];

/// The pairs of the numbers below `n`, the lower first.
pub(super) fn pairs(n: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..n).flat_map(move |j| (0..j).map(move |i| (i, j)))
}

pub(super) fn buffer(r: &mut Recorder, size: u64, usage: BufferUsage) -> Id {
    r.create_buffer(&BufferDesc {
        size,
        usage,
        intent: MapIntent::Rarely,
    })
    .unwrap()
}

/// A square 2D texture of `size`, `mips` levels and `samples`.
pub(super) fn texture(r: &mut Recorder, format: Format, size: u32, mips: u32, samples: u32) -> Id {
    r.create_texture(&TextureDesc {
        dimension: TextureDimension::D2,
        format,
        width: size,
        height: size,
        depth_or_layers: 1,
        mip_levels: mips,
        samples,
        usage: if samples == 1 {
            TEXTURE
        } else {
            TextureUsage::RENDER
        },
        cube: false,
        reinterpret: false,
    })
    .unwrap()
}

/// The view of level `mip` of a texture.
pub(super) fn level(r: &mut Recorder, texture: &Id, format: Format, mip: u32) -> Id {
    r.create_view(
        texture,
        &TextureViewDesc {
            format,
            dimension: ViewDimension::D2,
            base_mip: mip,
            mip_count: 1,
            base_layer: 0,
            layer_count: 1,
            stencil: false,
        },
    )
    .unwrap()
}

/// A target of one level, and its view.
pub(super) fn target(r: &mut Recorder, format: Format, samples: u32) -> (Id, Id) {
    let t = texture(r, format, SIZE, 1, samples);
    (t, level(r, &t, format, 0))
}

pub(super) fn made(
    r: &mut Recorder,
    module: naga::Module,
    entry: &str,
    stage: ShaderStage,
) -> Result<Id, GpuError> {
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(&module)
    .unwrap();
    r.create_shader(&ShaderModule {
        key: *blake3::hash(format!("{module:?} {entry}").as_bytes()).as_bytes(),
        module,
        info,
        entry_point: entry.into(),
        stage,
    })
}

pub(super) fn parse(source: &str) -> naga::Module {
    naga::front::wgsl::parse_str(source).unwrap_or_else(|e| panic!("{}", e.emit_to_string(source)))
}

pub(super) fn shader(r: &mut Recorder, source: &str, entry: &str, stage: ShaderStage) -> Id {
    made(r, parse(source), entry, stage).unwrap()
}

/// The program of `vs` and `fragment` of `source`.
pub(super) fn program(r: &mut Recorder, source: &str, fragment: &str) -> Id {
    let v = shader(r, source, "vs", ShaderStage::Vertex);
    let f = shader(r, source, fragment, ShaderStage::Fragment);
    r.create_program(&Program::Render {
        vertex: &v,
        fragment: Some(&f),
    })
    .unwrap()
}

pub(super) fn layout(
    streams: &[Option<(u32, StepMode)>],
    attributes: &[(u32, u8, u32)],
) -> VertexLayoutDesc {
    let mut desc = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    for (slot, s) in desc.streams.iter_mut().zip(streams) {
        *slot = s.map(|(stride, step)| VertexStream { stride, step });
    }
    for (slot, &(location, stream, offset)) in desc.attributes.iter_mut().zip(attributes) {
        *slot = Some(VertexAttribute {
            location,
            stream,
            offset,
            format: VertexFormat::Float32x4,
        });
    }
    desc
}

/// The state blocks of a draw.
#[derive(Clone, Copy)]
pub(super) struct Blocks {
    pub(super) layout: Id,
    pub(super) blend: Id,
    pub(super) depth: Id,
    pub(super) raster: Id,
}

pub(super) fn blocks(r: &mut Recorder) -> Blocks {
    Blocks {
        layout: r.create_vertex_layout(&layout(&[], &[])).unwrap(),
        blend: r.create_blend(&BLEND).unwrap(),
        depth: r.create_depth_stencil(&TESTS).unwrap(),
        raster: r.create_raster(&RASTER).unwrap(),
    }
}

/// A draw of one triangle over a whole target.
pub(super) fn cover<'a>(b: &'a Blocks, program: &'a Id) -> DrawCall<'a, Recorder> {
    DrawCall {
        program,
        blend: &b.blend,
        depth_stencil: &b.depth,
        raster: &b.raster,
        vertex_layout: &b.layout,
        bindings: [None; MAX_BINDING_SETS],
        vertex_buffers: &[],
        index: None,
        topology: Topology::TriangleList,
        restart: false,
        viewports: &VIEWPORT,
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
    }
}

pub(super) fn indexed(count: u32) -> DrawRange<'static, Recorder> {
    DrawRange::Indexed {
        first: 0,
        count,
        base_vertex: 0,
        first_instance: 0,
        instances: 1,
    }
}

const KEPT: AspectOps<u32> = AspectOps {
    load: LoadOp::Load,
    store: StoreOp::Store,
    read_only: false,
};
const KEPT_STENCIL: AspectOps<u8> = AspectOps {
    load: LoadOp::Load,
    store: StoreOp::Store,
    read_only: false,
};

pub(super) fn pass<'a>(
    colors: &'a [Id],
    depth: Option<DepthAttachment<'a, Recorder>>,
) -> PassDesc<'a, Recorder> {
    let mut pass = PassDesc {
        colors: Default::default(),
        depth,
        empty: None,
        occlusion: None,
    };
    for (slot, view) in pass.colors.iter_mut().zip(colors) {
        *slot = Some(ColorAttachment {
            view,
            depth_slice: 0,
            resolve: None,
            load: LoadOp::Load,
            store: StoreOp::Store,
        });
    }
    pass
}

pub(super) fn range(buffer: &Id, offset: u64, size: u64) -> BufferRange<&Id> {
    BufferRange {
        buffer,
        offset,
        size,
    }
}

pub(super) fn storage(buffer: &Id, offset: u64, writable: bool) -> BindingResource<'_, Recorder> {
    BindingResource::StorageBuffer {
        range: range(buffer, offset, 256),
        writable,
    }
}

pub(super) fn set<'a>(
    r: &mut Recorder,
    stages: StageSet,
    entries: impl IntoIterator<Item = (u32, BindingResource<'a, Recorder>)>,
) -> Result<Id, GpuError> {
    let entries: Vec<_> = entries
        .into_iter()
        .map(|(binding, resource)| BindingEntry {
            binding,
            stages,
            resource,
        })
        .collect();
    r.create_binding_set(&entries)
}

pub(super) fn compute(r: &mut Recorder, source: &str) -> Result<Id, GpuError> {
    let s = shader(r, source, "f", ShaderStage::Compute);
    r.create_program(&Program::Compute(&s))
}

pub(super) fn dispatch(
    r: &mut Recorder,
    program: &Id,
    set: Option<&Id>,
    groups: [u32; 3],
) -> Result<(), GpuError> {
    r.dispatch(&DispatchCall {
        program,
        bindings: [set, None, None, None],
        immediates: &[],
        groups: DispatchGroups::Direct(groups),
    })
}

/// Whether a write that may touch nothing in use, of the `size` bytes from `offset` of a buffer, is refused; the device
/// is as it was.
pub(super) fn buffer_in_use(r: &mut Recorder, buffer: &Id, offset: u64, size: usize) -> bool {
    r.write_buffer(buffer, offset, &vec![0; size], WriteMode::NoOverwrite);
    let refused = std::mem::take(&mut r.violations);
    r.lost = None;
    assert!(refused.len() < 2, "{refused:?}");
    refused
        .iter()
        .any(|v| v.starts_with("a NoOverwrite write over bytes of buffer"))
}

pub(super) fn region(texture: &Id, x: u32, y: u32) -> TextureRegion<'_, Recorder> {
    TextureRegion {
        texture,
        mip: 0,
        layer: 0,
        origin: Origin { x, y, z: 0 },
        stencil: false,
    }
}

pub(super) fn extent(width: u32, height: u32) -> Extent {
    Extent {
        width,
        height,
        depth_or_layers: 1,
    }
}

/// Whether a write that may touch nothing in use, of `height` rows of one 4-byte texel from (x, y), is refused.
pub(super) fn texels_in_use(
    r: &mut Recorder,
    texture: &Id,
    (x, y): (u32, u32),
    height: u32,
) -> bool {
    r.write_texture(
        &region(texture, x, y),
        extent(1, height),
        &vec![0; 4 * height as usize],
        4,
        height,
        WriteMode::NoOverwrite,
    );
    let refused = std::mem::take(&mut r.violations);
    r.lost = None;
    assert!(refused.len() < 2, "{refused:?}");
    refused
        .iter()
        .any(|v| v.starts_with("a NoOverwrite write over texels of texture"))
}

pub(super) fn healthy(r: &Recorder) {
    assert_eq!(r.violations, Vec::<String>::new());
}

/// A buffer a dispatch binds as writable storage is bound no other way over the same bytes, whichever two of its entries
/// bind it.
#[test]
fn a_dispatch_binds_a_buffer_one_way_in_any_two_entries() {
    for (i, j) in pairs(4) {
        for ((offset, writable), refused) in
            [((0, false), true), ((0, true), true), ((256, true), false)]
        {
            let mut r = full();
            let p = compute(&mut r, "@compute @workgroup_size(1) fn f() {}").unwrap();
            let buffers: [Id; 4] = from_fn(|_| buffer(&mut r, 512, BUFFER));
            let entries: [_; 4] = from_fn(|n| {
                let bound = match n == j {
                    true => storage(&buffers[i], offset, writable),
                    false => storage(&buffers[n], 0, true),
                };
                (n as u32, bound)
            });
            let s = set(&mut r, StageSet::COMPUTE, entries).unwrap();
            let done = dispatch(&mut r, &p, Some(&s), [1; 3]);
            assert_eq!(done.is_err(), refused, "{i} {j} {offset} {writable}");
            let why = "a dispatch binding a buffer as writable storage and another way";
            assert_eq!(r.violations, vec![why; usize::from(refused)]);
        }
    }
}

/// Every buffer and texture a dispatch binds is in use until it finishes, and nothing else is.
#[test]
fn a_dispatch_uses_every_resource_it_binds() {
    let mut r = full();
    let p = compute(&mut r, "@compute @workgroup_size(1) fn f() {}").unwrap();
    let buffers: [Id; 4] = from_fn(|_| buffer(&mut r, 256, BUFFER));
    let textures: [Id; 4] = from_fn(|_| texture(&mut r, Format::Rgba8Unorm, SIZE, 1, 1));
    let views = textures.map(|t| level(&mut r, &t, Format::Rgba8Unorm, 0));
    let mut entries = Vec::new();
    for n in 0..3 {
        entries.push((n as u32, storage(&buffers[n], 0, true)));
        entries.push((32 + n as u32, BindingResource::Texture(&views[n])));
    }
    let s = set(&mut r, StageSet::COMPUTE, entries).unwrap();
    dispatch(&mut r, &p, Some(&s), [1; 3]).unwrap();
    for n in 0..4 {
        assert_eq!(
            buffer_in_use(&mut r, &buffers[n], 0, 256),
            n < 3,
            "buffer {n}"
        );
        assert_eq!(
            texels_in_use(&mut r, &textures[n], (0, 0), 1),
            n < 3,
            "texture {n}"
        );
    }
}

/// The groups of a dispatch are at most `max_dispatch` along each axis, and a workgroup's invocations at most the limit
/// along each.
#[test]
fn a_dispatch_is_bounded_along_each_axis() {
    for axis in 0..3 {
        let mut groups = [1; 3];
        groups[axis] = 65536;
        let mut r = full();
        let p = compute(&mut r, "@compute @workgroup_size(1) fn f() {}").unwrap();
        assert!(dispatch(&mut r, &p, None, groups).is_err());
        assert_eq!(
            r.violations,
            ["a dispatch of more groups than max_dispatch"]
        );

        let most = [256, 256, 64];
        for (over, taken) in [(0, true), (1, false)] {
            let mut size = [1; 3];
            size[axis] = most[axis] + over;
            let mut r = with_caps(|c| c.limits.compute_invocations = 1 << 20);
            assert_eq!(r.caps().limits.compute_size, most);
            let source = format!(
                "@compute @workgroup_size({}, {}, {}) fn f() {{}}",
                size[0], size[1], size[2]
            );
            let past = Err(GpuError::Invalid("a workgroup past the compute limits"));
            let got = compute(&mut r, &source).map(|_| ());
            assert_eq!(got, if taken { Ok(()) } else { past }, "{size:?}");
        }
    }
}

/// A workgroup's memory is that of all the variables its invocations share: 8, 16 and 4 bytes, and not the 64 of one the
/// program does not use.
#[test]
fn a_workgroups_memory_is_all_its_variables() {
    let source = "
var<workgroup> a: array<u32, 2>;
var<workgroup> unused: array<u32, 16>;
var<workgroup> b: vec4<u32>;
var<workgroup> c: u32;
@compute @workgroup_size(1) fn f() { a[1] = 1u; b = vec4<u32>(a[1]); c = b.x; }";
    for (limit, taken) in [(27, false), (28, true)] {
        let mut r = with_caps(|c| c.limits.compute_workgroup_storage = limit);
        let past = Err(GpuError::Invalid("workgroup variables past the limit"));
        let got = compute(&mut r, source).map(|_| ());
        assert_eq!(got, if taken { Ok(()) } else { past }, "{limit}");
    }
}

/// A capture of three vertices, from two streams and an index buffer, into two targets.
struct Capture {
    r: Recorder,
    program: Id,
    blocks: Blocks,
    /// The two streams and the indices.
    sources: [Id; 3],
    targets: [Id; 2],
    textures: [Id; 2],
    set: Id,
}

impl Capture {
    fn new() -> Capture {
        let mut r = full();
        let source = "
struct Out { @builtin(position) p: vec4<f32>, @location(0) a: vec4<f32>, @location(1) b: vec4<f32> }
@group(0) @binding(32) var t: texture_2d<f32>;
@group(0) @binding(33) var u: texture_2d<f32>;
@vertex fn vs(@location(0) a: vec4<f32>, @location(1) b: vec4<f32>) -> Out {
    let zero = textureLoad(t, vec2<i32>(0, 0), 0) + textureLoad(u, vec2<i32>(0, 0), 0);
    return Out(a, a + zero, b);
}";
        let v = shader(&mut r, source, "vs", ShaderStage::Vertex);
        let program = r
            .create_program(&Program::Render {
                vertex: &v,
                fragment: None,
            })
            .unwrap();
        let mut blocks = blocks(&mut r);
        let stream = Some((16, StepMode::Vertex));
        blocks.layout = r
            .create_vertex_layout(&layout(&[stream, stream], &[(0, 0, 0), (1, 1, 0)]))
            .unwrap();
        let sources = from_fn(|_| buffer(&mut r, 80, BufferUsage::all()));
        for (n, s) in sources[..2].iter().enumerate() {
            let words: Vec<u8> = (0..20)
                .flat_map(|w| ((100 * n + w) as f32).to_le_bytes())
                .collect();
            r.write_buffer(s, 0, &words, WriteMode::Discard);
        }
        let order: Vec<u8> = [3u32, 1, 2].iter().flat_map(|i| i.to_le_bytes()).collect();
        r.write_buffer(&sources[2], 0, &order, WriteMode::Discard);
        let targets = from_fn(|_| buffer(&mut r, 64, BufferUsage::all()));
        let textures = from_fn(|_| texture(&mut r, Format::Rgba8Unorm, SIZE, 1, 1));
        let views = textures.map(|t| level(&mut r, &t, Format::Rgba8Unorm, 0));
        let entries: [_; 2] = from_fn(|n| (32 + n as u32, BindingResource::Texture(&views[n])));
        let set = set(&mut r, StageSet::VERTEX, entries).unwrap();
        Capture {
            r,
            program,
            blocks,
            sources,
            targets,
            textures,
            set,
        }
    }

    fn run(&mut self, targets: &[BufferRange<&Id>]) -> Result<(), GpuError> {
        let [a, b, index] = &self.sources;
        let streams = [a, b].map(|buffer| Some(VertexBinding { buffer, offset: 16 }));
        let mut call = cover(&self.blocks, &self.program);
        call.bindings[0] = Some(&self.set);
        call.vertex_buffers = &streams;
        call.index = Some(IndexBinding {
            buffer: index,
            offset: 0,
            format: IndexFormat::U32,
        });
        call.range = indexed(3);
        self.r.capture_vertices(&call, targets, false)
    }

    /// The capture with target `at` replaced is refused as `why`.
    fn refused(
        at: usize,
        change: impl Fn(&Capture, &mut BufferRange<Id>),
        why: impl Fn(&Capture) -> String,
    ) {
        let mut c = Capture::new();
        let mut targets = c.targets.map(|buffer| BufferRange {
            buffer,
            offset: 0,
            size: 48,
        });
        change(&c, &mut targets[at]);
        let given = targets
            .each_ref()
            .map(|t| range(&t.buffer, t.offset, t.size));
        assert_eq!(
            c.run(&given),
            Err(GpuError::Invalid("capture_vertices refused")),
            "target {at}"
        );
        assert_eq!(c.r.violations, [why(&c)], "target {at}");
    }
}

/// Each target of a capture is made for it, holds its bytes, and is nothing the call uses another way; each output goes
/// into the target of its place.
#[test]
fn each_capture_target_keeps_the_rules() {
    for at in 0..2 {
        for source in 0..3 {
            Capture::refused(
                at,
                |c, t| t.buffer = c.sources[source],
                |_| "a capture target the call also uses another way".into(),
            );
        }
        for (offset, size) in [(0, 65), (32, 48), (u64::MAX - 3, 48)] {
            Capture::refused(
                at,
                |_, t| (t.offset, t.size) = (offset, size),
                |_| "a capture target past its buffer's end".into(),
            );
        }
        Capture::refused(
            at,
            |_, t| t.size = 44,
            |_| "capture targets that do not hold every vertex the draw makes".into(),
        );
    }
    let mut c = Capture::new();
    let [t, u] = c.targets;
    // Elements 3, 1 and 2 past the first, of each stream.
    c.run(&[range(&t, 0, 48), range(&u, 16, 48)]).unwrap();
    healthy(&c.r);
    match c.r.calls.last() {
        Some(Call::CaptureVertices(draw, targets, false, Ok(()))) => {
            assert_eq!(targets, &[(t, 0, 48), (u, 16, 48)]);
            assert_eq!(
                draw.vertex_buffers,
                [Some((c.sources[0], 16)), Some((c.sources[1], 16))]
            );
        }
        other => panic!("{other:?}"),
    }
    for (n, (target, offset)) in [(t, 0), (u, 16)].into_iter().enumerate() {
        let mut got = [0; 48];
        c.r.read_back_now(
            &ReadSource::Buffer {
                buffer: &target,
                offset,
                size: 48,
            },
            &mut got,
        )
        .unwrap();
        let got: Vec<f32> = got
            .as_chunks::<4>()
            .0
            .iter()
            .map(|w| f32::from_le_bytes(*w))
            .collect();
        let want: Vec<f32> = [3, 1, 2]
            .iter()
            .flat_map(|v| (0..4).map(move |k| (100 * n + 4 * (v + 1) + k) as f32))
            .collect();
        assert_eq!(got, want, "target {n}");
    }
}

/// Every buffer and texture a capture reads is in use until it finishes.
#[test]
fn a_capture_uses_every_resource_it_reads() {
    let mut c = Capture::new();
    let [t, u] = c.targets;
    c.run(&[range(&t, 0, 48), range(&u, 0, 48)]).unwrap();
    healthy(&c.r);
    for n in 0..3 {
        let source = c.sources[n];
        assert!(buffer_in_use(&mut c.r, &source, 0, 80), "source {n}");
    }
    for n in 0..2 {
        let texture = c.textures[n];
        assert!(texels_in_use(&mut c.r, &texture, (0, 0), 1), "texture {n}");
    }
}

/// The texel an index of a side of `n` texels names: repeated, mirrored at each end, or held at the ends.
fn named(mode: AddressMode, mut i: i64, n: i64) -> i64 {
    while i < 0 || i >= n {
        i = match mode {
            AddressMode::Repeat => i + if i < 0 { n } else { -n },
            AddressMode::Mirror => (if i < 0 { -1 } else { 2 * n - 1 }) - i,
            _ => i.clamp(0, n - 1),
        };
    }
    i
}

/// Each axis of a sampled texture has its own size and address mode: a 2 by 3 by 5 texture whose texel n of 30 holds
/// n of 255, sampled outside it on every axis.
#[test]
fn each_axis_is_addressed_by_its_own_mode_and_size() {
    let size = [2i64, 3, 5];
    let modes = [AddressMode::Repeat, AddressMode::Mirror, AddressMode::Clamp];
    for turn in 0..3 {
        let address: [AddressMode; 3] = from_fn(|a| modes[(a + turn) % 3]);
        for (filter, at) in [
            (Filter::Nearest, [-0.3, 1.4, 2.2]),
            (Filter::Nearest, [1.8, -0.45, -0.7]),
            (Filter::Linear, [-0.3, 1.4, 1.05]),
            (Filter::Linear, [1.4, -0.45, -0.7]),
            (Filter::Linear, [0.6, 0.4, 0.3]),
        ] {
            let mut r = full();
            let t = r
                .create_texture(&TextureDesc {
                    dimension: TextureDimension::D3,
                    format: Format::Rgba8Unorm,
                    width: 2,
                    height: 3,
                    depth_or_layers: 5,
                    mip_levels: 1,
                    samples: 1,
                    usage: TextureUsage::SAMPLE | TextureUsage::COPY_DST,
                    cube: false,
                    reinterpret: false,
                })
                .unwrap();
            let texels: Vec<u8> = (0..30).flat_map(|n| [n, 0, 0, 0]).collect();
            r.write_texture(
                &region(&t, 0, 0),
                Extent {
                    width: 2,
                    height: 3,
                    depth_or_layers: 5,
                },
                &texels,
                8,
                3,
                WriteMode::Ordered,
            );
            let view = r
                .create_view(
                    &t,
                    &TextureViewDesc {
                        format: Format::Rgba8Unorm,
                        dimension: ViewDimension::D3,
                        base_mip: 0,
                        mip_count: 1,
                        base_layer: 0,
                        layer_count: 1,
                        stencil: false,
                    },
                )
                .unwrap();
            let sampler = r
                .create_sampler(&SamplerDesc {
                    min: filter,
                    mag: filter,
                    mip: Filter::Nearest,
                    address,
                    lod_range: [0, 32.0f32.to_bits()],
                    anisotropy: 1,
                    compare: None,
                    border: BorderColor::TransparentBlack,
                })
                .unwrap();
            let out = buffer(&mut r, 256, BUFFER);
            let s = set(
                &mut r,
                StageSet::COMPUTE,
                [
                    (0, storage(&out, 0, true)),
                    (16, BindingResource::Sampler(&sampler)),
                    (32, BindingResource::Texture(&view)),
                ],
            )
            .unwrap();
            let [x, y, z]: [f64; 3] = at;
            let p = compute(
                &mut r,
                &format!(
                    "@group(0) @binding(0) var<storage, read_write> out: array<f32>;
@group(0) @binding(16) var s: sampler;
@group(0) @binding(32) var t: texture_3d<f32>;
@compute @workgroup_size(1) fn f() {{
    out[0] = textureSampleLevel(t, s, vec3<f32>({x:?}, {y:?}, {z:?}), 0.0).r;
}}"
                ),
            )
            .unwrap();
            dispatch(&mut r, &p, Some(&s), [1; 3]).unwrap();
            healthy(&r);
            // Per axis, the texels the filter reads and what each weighs.
            let taps: [Vec<(i64, f64)>; 3] = from_fn(|a| {
                let x = at[a] * size[a] as f64;
                let named = |i: f64| named(address[a], i as i64, size[a]);
                match filter {
                    Filter::Nearest => vec![(named(x.floor()), 1.0)],
                    Filter::Linear => {
                        let low = (x - 0.5).floor();
                        let part = x - 0.5 - low;
                        vec![(named(low), 1.0 - part), (named(low + 1.0), part)]
                    }
                }
            });
            let mut want = 0.0;
            for (i, wi) in &taps[0] {
                for (j, wj) in &taps[1] {
                    for (k, wk) in &taps[2] {
                        want += wi * wj * wk * ((k * 3 + j) * 2 + i) as f64 / 255.0;
                    }
                }
            }
            let mut got = [0; 4];
            r.read_back_now(
                &ReadSource::Buffer {
                    buffer: &out,
                    offset: 0,
                    size: 4,
                },
                &mut got,
            )
            .unwrap();
            let got = f64::from(f32::from_le_bytes(got));
            assert!(
                (got - want).abs() < 1e-5,
                "{address:?} {filter:?} {at:?}: {got}, not {want}"
            );
        }
    }
}

/// The viewport's four numbers are whole without `FRACTIONAL_VIEWPORT`, each of them.
#[test]
fn each_number_of_a_viewport_is_whole_without_the_feature() {
    for at in 0..5 {
        let mut r = with_caps(|c| c.features.remove(Features::FRACTIONAL_VIEWPORT));
        let (_, view) = target(&mut r, Format::Rgba8Unorm, 1);
        let b = blocks(&mut r);
        let p = program(&mut r, COVER, "white");
        let mut numbers = [1.0f32, 1.0, 2.0, 2.0];
        if let Some(n) = numbers.get_mut(at) {
            *n += 0.5;
        }
        let [x, y, width, height] = numbers.map(f32::to_bits);
        let viewport = [Viewport {
            x,
            y,
            width,
            height,
            ..VIEWPORT[0]
        }];
        r.begin_pass(&pass(&[view], None));
        r.draw(&DrawCall {
            viewports: &viewport,
            ..cover(&b, &p)
        });
        let why = "a fractional viewport without FRACTIONAL_VIEWPORT";
        assert_eq!(r.violations, vec![why; usize::from(at < 4)], "{at}");
    }
}

/// Without `TEXTURE_VIEWS` a draw reads each texture through one mip range, whichever two of its bindings, in one set or
/// in two of three, name it.
#[test]
fn any_two_bindings_read_a_texture_through_one_range_without_views() {
    for (i, j) in pairs(9) {
        for mip in [0, 1] {
            let mut r = with_caps(|c| c.features.remove(Features::TEXTURE_VIEWS));
            let (_, view) = target(&mut r, Format::Rgba8Unorm, 1);
            let textures: [Id; 9] = from_fn(|_| texture(&mut r, Format::Rgba8Unorm, SIZE, 2, 1));
            let views: [Id; 9] = from_fn(|n| match n == j {
                true => level(&mut r, &textures[i], Format::Rgba8Unorm, mip),
                false => level(&mut r, &textures[n], Format::Rgba8Unorm, 0),
            });
            let sets: [Id; 3] = from_fn(|s| {
                let entries: [_; 3] =
                    from_fn(|n| (32 + n as u32, BindingResource::Texture(&views[3 * s + n])));
                set(&mut r, StageSet::FRAGMENT, entries).unwrap()
            });
            let b = blocks(&mut r);
            let p = program(&mut r, COVER, "white");
            r.begin_pass(&pass(&[view], None));
            r.draw(&DrawCall {
                bindings: [Some(&sets[0]), None, Some(&sets[1]), Some(&sets[2])],
                ..cover(&b, &p)
            });
            let why = "one texture through two mip ranges without TEXTURE_VIEWS";
            assert_eq!(r.violations, vec![why; mip as usize], "{i} {j}");
        }
    }
}

/// The bindings of a stage are counted over all of a draw's sets, each kind of each stage against its own limit.
#[test]
fn each_kind_of_binding_of_each_stage_has_its_limit() {
    for stage in [StageSet::VERTEX, StageSet::FRAGMENT] {
        for kind in 0..4 {
            for (counts, taken) in [
                ([1, 1, 1], true),
                ([2, 0, 1], true),
                ([1, 1, 2], false),
                ([2, 2, 0], false),
            ] {
                let mut r = with_caps(|c| {
                    c.limits.uniform_buffers_per_stage = 3;
                    c.limits.textures_per_stage = 3;
                    c.limits.samplers_per_stage = 3;
                    c.limits.storage_buffers_per_stage = 3;
                });
                let (_, view) = target(&mut r, Format::Rgba8Unorm, 1);
                let bytes = buffer(&mut r, 256, BUFFER);
                let read = texture(&mut r, Format::Rgba8Unorm, SIZE, 1, 1);
                let read = level(&mut r, &read, Format::Rgba8Unorm, 0);
                let sampler = r
                    .create_sampler(&SamplerDesc {
                        min: Filter::Nearest,
                        mag: Filter::Nearest,
                        mip: Filter::Nearest,
                        address: [AddressMode::Clamp; 3],
                        lod_range: [0, 0],
                        anisotropy: 1,
                        compare: None,
                        border: BorderColor::TransparentBlack,
                    })
                    .unwrap();
                let bound = |n| match kind {
                    0 => (n, BindingResource::UniformBuffer(range(&bytes, 0, 256))),
                    1 => (32 + n, BindingResource::Texture(&read)),
                    2 => (16 + n, BindingResource::Sampler(&sampler)),
                    _ => (160 + n, storage(&bytes, 0, false)),
                };
                let sets = counts.map(|n| set(&mut r, stage, (0..n).map(bound)).unwrap());
                let b = blocks(&mut r);
                let p = program(&mut r, COVER, "white");
                r.begin_pass(&pass(&[view], None));
                r.draw(&DrawCall {
                    bindings: [Some(&sets[0]), Some(&sets[1]), Some(&sets[2]), None],
                    ..cover(&b, &p)
                });
                let why = "bindings of one stage past a limit per stage";
                assert_eq!(
                    r.violations,
                    vec![why; usize::from(!taken)],
                    "{stage:?} {kind} {counts:?}"
                );
            }
        }
    }
}

/// Of three textures a program samples, the one of a format this back end does not filter is refused, whichever it is.
#[test]
fn each_texture_sampled_linearly_is_one_the_back_end_filters() {
    let source = format!(
        "{COVER}
@group(0) @binding(32) var a: texture_2d<f32>;
@group(0) @binding(33) var b: texture_2d<f32>;
@group(0) @binding(34) var c: texture_2d<f32>;
@group(0) @binding(16) var s: sampler;
@group(0) @binding(17) var t: sampler;
@group(0) @binding(18) var u: sampler;
@fragment fn all_three() -> @location(0) vec4<f32> {{
    let at = vec2<f32>(0.5);
    return textureSampleLevel(a, s, at, 0.0) + textureSampleLevel(b, t, at, 0.0) + textureSampleLevel(c, u, at, 0.0);
}}"
    );
    for at in 0..4 {
        let mut r =
            with_caps(|c| c.formats.uses[Format::Bgra8Unorm as usize].remove(FormatUse::FILTER));
        let (_, view) = target(&mut r, Format::Rgba8Unorm, 1);
        let views: [Id; 3] = from_fn(|n| {
            let format = [Format::Rgba8Unorm, Format::Bgra8Unorm][usize::from(n == at)];
            target(&mut r, format, 1).1
        });
        let sampler = r
            .create_sampler(&SamplerDesc {
                min: Filter::Linear,
                mag: Filter::Linear,
                mip: Filter::Nearest,
                address: [AddressMode::Clamp; 3],
                lod_range: [0, 0],
                anisotropy: 1,
                compare: None,
                border: BorderColor::TransparentBlack,
            })
            .unwrap();
        let mut entries = Vec::new();
        for (n, v) in views.iter().enumerate() {
            entries.push((16 + n as u32, BindingResource::Sampler(&sampler)));
            entries.push((32 + n as u32, BindingResource::Texture(v)));
        }
        let s = set(&mut r, StageSet::FRAGMENT, entries).unwrap();
        let b = blocks(&mut r);
        let p = program(&mut r, &source, "all_three");
        r.begin_pass(&pass(&[view], None));
        r.draw(&DrawCall {
            bindings: [Some(&s), None, None, None],
            ..cover(&b, &p)
        });
        let why = "Bgra8Unorm filtered, which this back end does not filter";
        assert_eq!(r.violations, vec![why; usize::from(at < 3)], "{at}");
    }
}

/// No buffer a draw writes as storage is also one of its streams, whichever entry and whichever stream; and each stream
/// is of a buffer made for it.
#[test]
fn each_stream_and_entry_of_a_draw_is_used_as_made_and_one_way() {
    for (written, stream) in (0..3).flat_map(|w| (0..3).map(move |s| (w, s))) {
        let mut r = full();
        let (_, view) = target(&mut r, Format::Rgba8Unorm, 1);
        let bound: [Id; 3] = from_fn(|_| buffer(&mut r, 256, BUFFER));
        let streams: [Id; 3] = from_fn(|n| match n == stream {
            true => bound[written],
            false => buffer(&mut r, 256, BUFFER),
        });
        let entries: [_; 3] = from_fn(|n| (160 + n as u32, storage(&bound[n], 0, true)));
        let s = set(&mut r, StageSet::FRAGMENT, entries).unwrap();
        let b = blocks(&mut r);
        let p = program(&mut r, COVER, "white");
        r.begin_pass(&pass(&[view], None));
        let streams = streams
            .each_ref()
            .map(|buffer| Some(VertexBinding { buffer, offset: 0 }));
        r.draw(&DrawCall {
            bindings: [Some(&s), None, None, None],
            vertex_buffers: &streams,
            ..cover(&b, &p)
        });
        let why = format!(
            "a pass uses buffer {} as writable storage and another way",
            bound[written].0
        );
        assert_eq!(r.violations, [why], "{written} {stream}");
    }
    for without in 0..3 {
        let mut r = full();
        let (_, view) = target(&mut r, Format::Rgba8Unorm, 1);
        let usages = |n| match n == without {
            true => BufferUsage::INDEX,
            false => BufferUsage::VERTEX,
        };
        let streams: [Id; 3] = from_fn(|n| buffer(&mut r, 256, usages(n)));
        let b = blocks(&mut r);
        let p = program(&mut r, COVER, "white");
        r.begin_pass(&pass(&[view], None));
        let bound = streams
            .each_ref()
            .map(|buffer| Some(VertexBinding { buffer, offset: 0 }));
        r.draw(&DrawCall {
            vertex_buffers: &bound,
            ..cover(&b, &p)
        });
        let why = format!(
            "a vertex stream of buffer {} made without VERTEX",
            streams[without].0
        );
        assert_eq!(r.violations.len(), 1, "{without}");
        assert!(
            r.violations[0].starts_with(&why[..why.len() - 6]),
            "{:?}",
            r.violations
        );
    }
}

/// Every buffer a draw's sets bind is in use until it finishes, and of a stream the elements from the least index to the
/// greatest, wherever the two are among the indices.
#[test]
fn a_draw_uses_every_buffer_bound_and_the_elements_between_its_indices() {
    let mut r = full();
    let (_, view) = target(&mut r, Format::Rgba8Unorm, 1);
    let bound: [Id; 4] = from_fn(|_| buffer(&mut r, 256, BUFFER));
    let entries: [_; 3] = from_fn(|n| {
        (
            n as u32,
            BindingResource::UniformBuffer(range(&bound[n], 0, 256)),
        )
    });
    let s = set(&mut r, StageSet::FRAGMENT, entries).unwrap();
    let mut b = blocks(&mut r);
    let step = Some((16, StepMode::Vertex));
    b.layout = r
        .create_vertex_layout(&layout(&[step, step], &[(0, 0, 0), (1, 1, 0)]))
        .unwrap();
    let p = program(&mut r, COVER, "white");
    let streams: [Id; 2] = from_fn(|_| buffer(&mut r, 16 * 8, BUFFER));
    let indices = buffer(&mut r, 24, BUFFER);
    let order: Vec<u8> = [4u32, 2, 5, 3, 6, 4]
        .iter()
        .flat_map(|i| i.to_le_bytes())
        .collect();
    r.write_buffer(&indices, 0, &order, WriteMode::Discard);
    r.begin_pass(&pass(&[view], None));
    let vertex_buffers = streams
        .each_ref()
        .map(|buffer| Some(VertexBinding { buffer, offset: 0 }));
    r.draw(&DrawCall {
        bindings: [Some(&s), None, None, None],
        vertex_buffers: &vertex_buffers,
        index: Some(IndexBinding {
            buffer: &indices,
            offset: 0,
            format: IndexFormat::U32,
        }),
        range: indexed(6),
        ..cover(&b, &p)
    });
    r.end_pass();
    healthy(&r);
    for (n, bound) in bound.iter().enumerate() {
        assert_eq!(buffer_in_use(&mut r, bound, 0, 256), n < 3, "entry {n}");
    }
    for stream in &streams {
        let used: Vec<bool> = (0..8)
            .map(|e| buffer_in_use(&mut r, stream, 16 * e, 16))
            .collect();
        assert_eq!(used, [false, false, true, true, true, true, true, false]);
    }
}

/// An indexed draw is dropped where any of its indices reaches past any of its streams, by any of the attributes.
#[test]
fn an_indexed_draw_is_dropped_for_any_stream_index_and_attribute_past_the_end() {
    for short in [0, 1, 2, 4, 5] {
        for order in [[5u32, 1, 2], [1, 5, 2], [1, 2, 5]] {
            for far_first in [false, true] {
                let mut r = full();
                let (_, view) = target(&mut r, Format::Rgba8Unorm, 1);
                let mut b = blocks(&mut r);
                let step = Some((32, StepMode::Vertex));
                let [near, far] = if far_first { [16, 0] } else { [0, 16] };
                b.layout = r
                    .create_vertex_layout(&layout(
                        &[step; 5],
                        &[
                            (0, 0, near),
                            (1, 0, far),
                            (2, 1, near),
                            (3, 1, far),
                            (4, 2, near),
                            (5, 2, far),
                            (6, 3, 0),
                            (7, 4, near),
                            (8, 4, far),
                        ],
                    ))
                    .unwrap();
                let p = program(&mut r, COVER, "white");
                // Element 5 ends at 192: the stream that is short holds all of it but its last attribute.
                let streams: [Id; 5] = from_fn(|n| {
                    buffer(&mut r, if n == short || n == 3 { 176 } else { 192 }, BUFFER)
                });
                let indices = buffer(&mut r, 12, BUFFER);
                let bytes: Vec<u8> = order.iter().flat_map(|i| i.to_le_bytes()).collect();
                r.write_buffer(&indices, 0, &bytes, WriteMode::Discard);
                r.begin_pass(&pass(&[view], None));
                let vertex_buffers = streams
                    .each_ref()
                    .map(|buffer| Some(VertexBinding { buffer, offset: 0 }));
                r.draw(&DrawCall {
                    vertex_buffers: &vertex_buffers,
                    index: Some(IndexBinding {
                        buffer: &indices,
                        offset: 0,
                        format: IndexFormat::U32,
                    }),
                    range: indexed(3),
                    ..cover(&b, &p)
                });
                healthy(&r);
                assert_eq!(
                    r.dropped_draws,
                    u64::from(short < 5),
                    "{short} {order:?} {far_first}"
                );
            }
        }
    }
}

/// A draw writes no stencil that its pass only reads, by either face and any of its three operations; a face whose mask is
/// zero writes none. A format without stencil has none to write.
#[test]
fn a_draw_writes_no_stencil_the_pass_only_reads_by_either_face() {
    let cases =
        (0..2).flat_map(|face| (0..4).flat_map(move |op| [(face, op, 0xff), (face, op, 0)]));
    for (face, op, mask) in cases {
        let mut r = with_caps(|c| c.features.insert(Features::STENCIL_PER_FACE));
        let (_, view) = target(&mut r, Format::Depth24PlusStencil8, 1);
        let mut b = blocks(&mut r);
        let mut writes = ALWAYS;
        match op {
            0 => writes.fail = StencilOp::Replace,
            1 => writes.depth_fail = StencilOp::Replace,
            2 => writes.pass = StencilOp::Replace,
            _ => {}
        }
        let mut masks = [0xff; 2];
        masks[face] = mask;
        b.depth = r
            .create_depth_stencil(&DepthStencilDesc {
                stencil: Some(if face == 0 {
                    (writes, ALWAYS)
                } else {
                    (ALWAYS, writes)
                }),
                stencil_write_mask: masks,
                ..TESTS
            })
            .unwrap();
        let p = program(&mut r, COVER, "white");
        r.begin_pass(&pass(
            &[],
            Some(DepthAttachment {
                view: &view,
                depth: Some(KEPT),
                stencil: Some(AspectOps {
                    read_only: true,
                    ..KEPT_STENCIL
                }),
            }),
        ));
        r.draw(&cover(&b, &p));
        let why = "a draw writing stencil into a read-only attachment";
        let refused = op < 3 && mask != 0;
        assert_eq!(
            r.violations,
            vec![why; usize::from(refused)],
            "{face} {op} {mask}"
        );
    }
    // The same block, writing by every operation, over a target of depth alone.
    let mut r = full();
    let (_, view) = target(&mut r, Format::Depth32Float, 1);
    let mut b = blocks(&mut r);
    let writes = StencilFace {
        fail: StencilOp::Replace,
        depth_fail: StencilOp::Replace,
        pass: StencilOp::Replace,
        ..ALWAYS
    };
    b.depth = r
        .create_depth_stencil(&DepthStencilDesc {
            stencil: Some((writes, writes)),
            ..TESTS
        })
        .unwrap();
    let p = program(&mut r, COVER, "white");
    r.begin_pass(&pass(
        &[],
        Some(DepthAttachment {
            view: &view,
            depth: Some(KEPT),
            stencil: None,
        }),
    ));
    r.draw(&cover(&b, &p));
    healthy(&r);
}

/// The clip-space positions of a triangle, given in the program.
fn placed(positions: [[f32; 4]; 3], fragment: &str) -> String {
    let [a, b, c] = positions.map(|[x, y, z, w]| format!("vec4<f32>({x:?}, {y:?}, {z:?}, {w:?})"));
    format!(
        "@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {{
    var p = array<vec4<f32>, 3>({a}, {b}, {c});
    return p[i];
}}
{fragment}"
    )
}

/// A triangle with a corner at the origin of clip space, which has no place on the screen: the other points lie on the
/// line between the other two corners, so it covers nothing, whichever corner it is.
#[test]
fn a_triangle_with_a_corner_of_no_place_covers_nothing() {
    for at in 0..4 {
        let mut positions = [
            [-1.0, -1.0, 0.5, 1.0],
            [3.0, -1.0, 0.5, 1.0],
            [-1.0, 3.0, 0.5, 1.0],
        ];
        if let Some(p) = positions.get_mut(at) {
            *p = [0.0; 4];
        }
        let mut r = full();
        let (color, view) = target(&mut r, Format::Rgba8Unorm, 1);
        let b = blocks(&mut r);
        let white = "@fragment fn white() -> @location(0) vec4<f32> { return vec4<f32>(1.0); }";
        let p = program(&mut r, &placed(positions, white), "white");
        r.begin_pass(&pass(&[view], None));
        r.draw(&cover(&b, &p));
        r.end_pass();
        healthy(&r);
        let covered = [0, 0xff][usize::from(at == 3)];
        assert_eq!(texture_bytes(&r, color).unwrap(), [covered; 64], "{at}");
    }
}

/// The step of a constant depth bias into a float format is that of the greatest depth of the triangle's three
/// (Direct3D: 2^(e - 23), with e the exponent of the greatest), whichever vertex has it.
#[test]
fn a_float_depth_bias_steps_by_the_greatest_of_the_three_depths() {
    for at in 0..3 {
        // Depth varies over the screen, from 0.125 at two corners to 0.75 at the third.
        let corners = [[-1.0f32, -1.0], [3.0, -1.0], [-1.0, 3.0]];
        let depths: [f32; 3] = from_fn(|n| if n == at { 0.75 } else { 0.125 });
        let positions = from_fn(|n| [corners[n][0], corners[n][1], depths[n], 1.0]);
        let mut r = full();
        let (depth, view) = target(&mut r, Format::Depth32Float, 1);
        let mut b = blocks(&mut r);
        b.depth = r
            .create_depth_stencil(&DepthStencilDesc {
                depth_compare: Some(CompareFn::Always),
                depth_write: true,
                ..TESTS
            })
            .unwrap();
        b.raster = r
            .create_raster(&RasterDesc {
                depth_bias: 2.0f32.powi(20).to_bits(),
                ..RASTER
            })
            .unwrap();
        let p = program(&mut r, &placed(positions, "@fragment fn none() {}"), "none");
        r.begin_pass(&pass(
            &[],
            Some(DepthAttachment {
                view: &view,
                depth: Some(KEPT),
                stencil: None,
            }),
        ));
        r.draw(&cover(&b, &p));
        r.end_pass();
        healthy(&r);
        let bytes = texture_bytes(&r, depth).unwrap();
        for (n, texel) in bytes.as_chunks::<4>().0.iter().enumerate() {
            let (x, y) = (n as f64 % 4.0 + 0.5, (n / 4) as f64 + 0.5);
            // The weight of each corner at the pixel's centre: the target spans half the triangle on each axis, y up.
            let (right, up) = (x / 8.0, (4.0 - y) / 8.0);
            let weights = [1.0 - right - up, right, up];
            let z: f64 = weights
                .iter()
                .zip(depths)
                .map(|(w, d)| w * f64::from(d))
                .sum();
            // 0.75 has the exponent -1: 2^20 steps of 2^-24.
            let want = z + 2f64.powi(20 - 24);
            let got = f64::from(f32::from_le_bytes(*texel));
            assert!(
                (got - want).abs() < 1e-6,
                "vertex {at}, texel {n}: {got}, not {want}"
            );
        }
    }
}

/// Each flat value a fragment program reads is that of its own location, from the provoking vertex.
#[test]
fn each_flat_value_is_that_of_its_location() {
    let source = "
struct Out {
    @builtin(position) p: vec4<f32>,
    @location(0) @interpolate(flat) a: u32,
    @location(1) @interpolate(flat) b: vec2<u32>,
    @location(2) @interpolate(flat) c: u32,
}
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
    let p = vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0);
    return Out(p, 10u + i, vec2<u32>(20u + i, 30u + i), 40u + i);
}
@fragment fn fs(@location(2) @interpolate(flat) c: u32, @location(0) @interpolate(flat) a: u32,
                @location(1) @interpolate(flat) b: vec2<u32>) -> @location(0) vec4<u32> {
    return vec4<u32>(a, b, c);
}";
    let mut r = full();
    let (color, view) = target(&mut r, Format::Rgba8Uint, 1);
    let b = blocks(&mut r);
    let p = program(&mut r, source, "fs");
    r.begin_pass(&pass(&[view], None));
    r.draw(&cover(&b, &p));
    r.end_pass();
    healthy(&r);
    assert_eq!(
        texture_bytes(&r, color).unwrap(),
        [10, 20, 30, 40].repeat(16)
    );
}

/// Alpha to coverage takes the alpha of location 0, wherever the program's outputs name it, for every target; each target
/// has its own output.
#[test]
fn alpha_to_coverage_takes_the_first_targets_alpha_among_several_outputs() {
    for order in [[0, 1, 2], [1, 0, 2], [2, 1, 0]] {
        // Location 0 covers half of the samples; the others would cover all or none.
        let alpha = ["0.5", "1.0", "0.0"];
        let members = order
            .map(|n| format!("@location({n}) o{n}: vec4<f32>"))
            .join(", ");
        let values = order
            .map(|n| format!("vec4<f32>({n}.2, 0.0, 1.0, {})", alpha[n]))
            .join(", ");
        let source = format!(
            "{COVER}
struct Out {{ {members} }}
@fragment fn fs() -> Out {{ return Out({values}); }}"
        );
        let mut r = full();
        let targets: [(Id, Id); 3] = from_fn(|_| target(&mut r, Format::Rgba32Float, 4));
        let mut b = blocks(&mut r);
        b.blend = r
            .create_blend(&BlendDesc {
                alpha_to_coverage: true,
                ..BLEND
            })
            .unwrap();
        let p = program(&mut r, &source, "fs");
        r.begin_pass(&pass(&targets.map(|t| t.1), None));
        r.draw(&cover(&b, &p));
        r.end_pass();
        healthy(&r);
        for (n, (color, _)) in targets.iter().enumerate() {
            let bytes = texture_bytes(&r, *color).unwrap();
            let red: Vec<f32> = bytes
                .as_chunks::<16>()
                .0
                .iter()
                .map(|t| f32::from_le_bytes([t[0], t[1], t[2], t[3]]))
                .collect();
            let covered = [[n as f32 + 0.2; 32], [0.0; 32]].concat();
            assert_eq!(red, covered, "target {n} of {order:?}");
        }
    }
}

/// The least and the greatest of a blend are taken of each channel on its own.
#[test]
fn a_blend_takes_the_least_or_greatest_of_each_channel() {
    let source = "@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> { return vec4<f32>(0.5, 0.25, 0.75, 1.0); }";
    let held = [0.25f32, 0.75, 0.5, 2.0];
    for (op, want) in [
        (BlendOp::Min, [0.25f32, 0.25, 0.5, 1.0]),
        (BlendOp::Max, [0.5, 0.75, 0.75, 2.0]),
    ] {
        let mut r = full();
        let (color, view) = target(&mut r, Format::Rgba32Float, 1);
        let mut b = blocks(&mut r);
        let component = BlendComponent {
            src: BlendFactor::One,
            dst: BlendFactor::One,
            op,
        };
        let mut desc = BLEND;
        desc.targets[0].blend = Some((component, component));
        b.blend = r.create_blend(&desc).unwrap();
        let p = program(&mut r, source, "fs");
        let views = [view];
        let mut clear = pass(&views, None);
        if let Some(c) = &mut clear.colors[0] {
            c.load = LoadOp::Clear(held.map(f32::to_bits));
        }
        r.begin_pass(&clear);
        r.draw(&cover(&b, &p));
        r.end_pass();
        healthy(&r);
        let want: Vec<u8> = want.iter().flat_map(|v| v.to_le_bytes()).collect();
        assert_eq!(texture_bytes(&r, color).unwrap(), want.repeat(16), "{op:?}");
    }
}

/// What the entry point `f` of `module` leaves in the storage buffers of bindings 0 and 1, of 64 words each. The second
/// begins as the floats 1, 2, 3 and on, the first as zeros.
pub(super) fn computed(module: naga::Module) -> [Vec<u32>; 2] {
    let mut r = full();
    let s = made(&mut r, module, "f", ShaderStage::Compute).unwrap();
    let p = r.create_program(&Program::Compute(&s)).unwrap();
    let buffers: [Id; 2] = from_fn(|_| buffer(&mut r, 256, BUFFER));
    let given: Vec<u8> = (1..=64).flat_map(|n| (n as f32).to_le_bytes()).collect();
    r.write_buffer(&buffers[1], 0, &given, WriteMode::Ordered);
    let entries: [_; 2] = from_fn(|n| (n as u32, storage(&buffers[n], 0, true)));
    let s = set(&mut r, StageSet::COMPUTE, entries).unwrap();
    dispatch(&mut r, &p, Some(&s), [1; 3]).unwrap();
    healthy(&r);
    buffers.map(|buffer| {
        let mut got = vec![0; 256];
        r.read_back_now(
            &ReadSource::Buffer {
                buffer: &buffer,
                offset: 0,
                size: 256,
            },
            &mut got,
        )
        .unwrap();
        got.as_chunks::<4>()
            .0
            .iter()
            .map(|w| u32::from_le_bytes(*w))
            .collect()
    })
}

/// A constant made of several has each of its parts in its place, in the module's constants and in the first values of its
/// variables.
#[test]
fn a_composed_constant_holds_each_part() {
    let [out, _] = computed(parse(
        "@group(0) @binding(0) var<storage, read_write> out: array<u32>;
const C = vec3<u32>(1u, 2u, 3u);
var<private> p: array<vec2<u32>, 3> = array<vec2<u32>, 3>(vec2<u32>(4u, 5u), vec2<u32>(6u, 7u), vec2<u32>(8u, 9u));
@compute @workgroup_size(1) fn f() {
    var c = C;
    out[0] = c.x; out[1] = c.y; out[2] = c.z;
    out[3] = p[0].x; out[4] = p[0].y; out[5] = p[1].x; out[6] = p[1].y; out[7] = p[2].x; out[8] = p[2].y;
}",
    ));
    assert_eq!(out[..9], [1, 2, 3, 4, 5, 6, 7, 8, 9]);
}

/// A column of a matrix in a buffer is read and stored whole, and one of its floats alone, with no vector type declared
/// for it.
#[test]
fn a_matrixs_columns_are_read_and_stored_whole() {
    let source = "
struct M { m: mat3x2<f32>, n: mat3x3<f32> }
@group(0) @binding(1) var<storage, read_write> b: M;
@compute @workgroup_size(1) fn f() {
    b.m[2] = b.m[0];
    b.n[1] = b.n[2];
    b.n[0][1] = b.m[1][1];
}";
    let module = parse(source);
    let vectors = module
        .types
        .iter()
        .filter(|(_, t)| matches!(t.inner, naga::TypeInner::Vector { .. }))
        .count();
    assert_eq!(vectors, 0, "a vector type is declared");
    let [_, held] = computed(module);
    let held: Vec<f32> = held.iter().map(|w| f32::from_bits(*w)).collect();
    // Columns of two floats begin every 2 words, those of three every 4, the second matrix at word 8.
    let mut want: Vec<f32> = (1..=64).map(|n| n as f32).collect();
    (want[4], want[5]) = (1.0, 2.0);
    (want[12], want[13], want[14]) = (17.0, 18.0, 19.0);
    want[9] = 4.0;
    assert_eq!(held, want);
}

/// Each expression a program evaluates at one place is evaluated there: three loads of a variable that changes after.
#[test]
fn every_expression_emitted_together_is_evaluated_there() {
    let mut module = parse(
        "@group(0) @binding(0) var<storage, read_write> out: array<u32>;
@compute @workgroup_size(1) fn f() {
    var v = vec3<u32>(1u, 2u, 3u);
    let a = v.x; let b = v.y; let c = v.z;
    v = vec3<u32>(4u, 5u, 6u);
    out[0] = a * 100u + b * 10u + c;
}",
    );
    // WGSL's front end evaluates each `let` on its own; others make one range of them.
    let body = &mut module.entry_points[0].function.body;
    let mut joined = naga::Block::new();
    let mut open: Option<naga::Range<naga::Expression>> = None;
    let mut most = 0;
    for (s, span) in body.span_iter() {
        if let naga::Statement::Emit(range) = s
            && let Some((first, last)) = range.first_and_last()
        {
            let start = match open.as_ref().and_then(|o| o.first_and_last()) {
                Some((start, end)) if end.index() + 1 == first.index() => start,
                _ => {
                    if let Some(range) = open.take() {
                        joined.push(naga::Statement::Emit(range), *span);
                    }
                    first
                }
            };
            let range = naga::Range::new_from_bounds(start, last);
            most = most.max(range.clone().count());
            open = Some(range);
        } else {
            if let Some(range) = open.take() {
                joined.push(naga::Statement::Emit(range), *span);
            }
            joined.push(s.clone(), *span);
        }
    }
    *body = joined;
    assert!(most >= 6, "the loads are not in one range");
    assert_eq!(computed(module)[0][0], 123);
}

/// No function is given a pointer to a local, whichever of its arguments that is.
#[test]
fn a_pointer_to_a_local_is_refused_in_any_argument() {
    for at in 0..4 {
        let kinds: [&str; 3] = from_fn(|n| if n == at { "ptr<function, u32>" } else { "u32" });
        let given: [&str; 3] = from_fn(|n| if n == at { "&x" } else { "x" });
        let source = format!(
            "@compute @workgroup_size(1) fn f() {{ var x = 1u; g({}, {}, {}); }}
fn g(a: {}, b: {}, c: {}) {{}}",
            given[0], given[1], given[2], kinds[0], kinds[1], kinds[2]
        );
        let mut r = full();
        let p = compute(&mut r, &source).unwrap();
        assert_eq!(dispatch(&mut r, &p, None, [1; 3]).is_err(), at < 3, "{at}");
        let why = "a pointer to a local passed to a function";
        assert_eq!(r.violations, vec![why; usize::from(at < 3)], "{at}");
    }
}

/// A store through several steps lands in the one component they lead to, of a local and of a private variable.
#[test]
fn a_store_goes_through_each_step_of_its_path() {
    for (space, local) in [("var<private> s: S;", ""), ("", "var s: S;")] {
        let [out, _] = computed(parse(&format!(
            "@group(0) @binding(0) var<storage, read_write> out: array<u32>;
struct S {{ a: array<vec2<u32>, 3>, b: array<vec2<u32>, 3> }}
{space}
@compute @workgroup_size(1) fn f() {{
    {local}
    s.a[1].x = 1u;
    s.b[2].y = 2u;
    s.b[0].x = 3u;
    out[0] = s.a[0].x; out[1] = s.a[0].y; out[2] = s.a[1].x; out[3] = s.a[1].y; out[4] = s.a[2].x; out[5] = s.a[2].y;
    out[6] = s.b[0].x; out[7] = s.b[0].y; out[8] = s.b[1].x; out[9] = s.b[1].y; out[10] = s.b[2].x; out[11] = s.b[2].y;
}}"
        )));
        assert_eq!(
            out[..12],
            [0, 0, 1, 0, 0, 0, 3, 0, 0, 0, 0, 2],
            "{space}{local}"
        );
    }
}

/// An invocation reads every one of its own earlier stores, whichever buffer each went into and in their order.
#[test]
fn an_invocation_reads_all_its_own_stores() {
    let [out, other] = computed(parse(
        "@group(0) @binding(0) var<storage, read_write> out: array<u32>;
@group(0) @binding(1) var<storage, read_write> other: array<u32>;
@compute @workgroup_size(1) fn f() {
    out[0] = 1u;
    out[8] = other[0];
    other[0] = 2u;
    out[1] = 3u;
    other[1] = 4u;
    out[9] = out[0] * 10u + out[1];
    other[8] = other[0] * 10u + other[1];
    out[0] = 5u;
    other[9] = other[0];
    out[10] = out[0];
}",
    ));
    assert_eq!(out[..11], [5, 3, 0, 0, 0, 0, 0, 0, 1.0f32.to_bits(), 13, 5]);
    assert_eq!((other[0], other[1], other[8], other[9]), (2, 4, 24, 2));
}

/// Every attachment of a pass is in use until it finishes: its colour targets and what one resolves into.
#[test]
fn a_pass_uses_every_attachment() {
    let mut r = full();
    let targets: [(Id, Id); 4] = from_fn(|_| target(&mut r, Format::Rgba8Unorm, 1));
    r.begin_pass(&pass(&[targets[0].1, targets[1].1, targets[2].1], None));
    r.end_pass();
    for (n, (t, _)) in targets.iter().enumerate() {
        assert_eq!(texels_in_use(&mut r, t, (0, 0), 1), n < 3, "target {n}");
    }
    healthy(&r);
}

/// Each colour target a pass discards holds nothing of what it held, and each it stores all of it.
#[test]
fn each_target_a_pass_discards_loses_its_contents() {
    for kept in 0..4 {
        let mut r = full();
        let targets: [(Id, Id); 3] = from_fn(|_| target(&mut r, Format::Rgba8Unorm, 1));
        let views = targets.map(|t| t.1);
        let mut desc = pass(&views, None);
        for (n, c) in desc.colors.iter_mut().flatten().enumerate() {
            c.load = LoadOp::Clear([1.0f32.to_bits(); 4]);
            c.store = if n == kept {
                StoreOp::Store
            } else {
                StoreOp::Discard
            };
        }
        r.begin_pass(&desc);
        r.end_pass();
        healthy(&r);
        for (n, (t, _)) in targets.iter().enumerate() {
            // The recorder's own garbage.
            let want = if n == kept { 0xff } else { 0xcd };
            assert_eq!(
                texture_bytes(&r, *t).unwrap(),
                [want; 64],
                "{n}, {kept} kept"
            );
        }
    }
}

/// An aspect a pass discards or does not load leaves the other as it was, in both formats that hold the two in one texel.
#[test]
fn an_aspect_discarded_or_not_loaded_leaves_the_other() {
    for (format, size, stencil_at, half) in [
        (
            Format::Depth24PlusStencil8,
            4,
            3,
            0x80_0000u32.to_le_bytes(),
        ),
        (Format::Depth32FloatStencil8, 8, 4, 0.5f32.to_le_bytes()),
    ] {
        let depth_bytes = if stencil_at == 3 { 3 } else { 4 };
        for (load, store) in [
            (LoadOp::DontCare, StoreOp::Store),
            (LoadOp::Load, StoreOp::Discard),
        ] {
            for of_stencil in [false, true] {
                let mut r = full();
                let (t, view) = target(&mut r, format, 1);
                let clear = DepthAttachment {
                    view: &view,
                    depth: Some(AspectOps {
                        load: LoadOp::Clear(0.5f32.to_bits()),
                        ..KEPT
                    }),
                    stencil: Some(AspectOps {
                        load: LoadOp::Clear(7),
                        ..KEPT_STENCIL
                    }),
                };
                r.begin_pass(&pass(&[], Some(clear)));
                r.end_pass();
                let (mut depth, mut stencil) = (KEPT, KEPT_STENCIL);
                if of_stencil {
                    (stencil.load, stencil.store) = (
                        match load {
                            LoadOp::DontCare => LoadOp::DontCare,
                            _ => LoadOp::Load,
                        },
                        store,
                    );
                } else {
                    (depth.load, depth.store) = (load, store);
                }
                r.begin_pass(&pass(
                    &[],
                    Some(DepthAttachment {
                        view: &view,
                        depth: Some(depth),
                        stencil: Some(stencil),
                    }),
                ));
                r.end_pass();
                healthy(&r);
                for texel in texture_bytes(&r, t).unwrap().chunks_exact(size) {
                    if of_stencil {
                        assert_eq!(
                            texel[..depth_bytes],
                            half[..depth_bytes],
                            "{format:?} {store:?}"
                        );
                    } else {
                        assert_eq!(texel[stencil_at], 7, "{format:?} {store:?}");
                    }
                }
            }
        }
    }
}

/// Of a region of several rows each row is in use, by a write in order and by a copy, and of the rows a write would go
/// into each is looked at.
#[test]
fn every_row_of_a_region_is_in_use() {
    for copied in [false, true] {
        let mut r = full();
        let t = texture(&mut r, Format::Rgba8Unorm, 8, 1, 1);
        if copied {
            let to = buffer(&mut r, 1024, BUFFER);
            r.copy_texture_to_buffer(
                &region(&t, 2, 3),
                &CopyBufferTexture {
                    buffer: &to,
                    offset: 0,
                    row_pitch: 256,
                    rows_per_layer: 3,
                },
                extent(2, 3),
            );
        } else {
            r.write_texture(
                &region(&t, 2, 3),
                extent(2, 3),
                &[1; 24],
                8,
                3,
                WriteMode::Ordered,
            );
        }
        healthy(&r);
        for y in 0..8 {
            for x in 0..8 {
                let inside = (2..4).contains(&x) && (3..6).contains(&y);
                assert_eq!(
                    texels_in_use(&mut r, &t, (x, y), 1),
                    inside,
                    "{x} {y} {copied}"
                );
            }
        }
        // Three rows of which one is in use, and three of which none is.
        for (y, used) in [(0, false), (1, true), (3, true), (4, true), (5, true)] {
            assert_eq!(
                texels_in_use(&mut r, &t, (2, y), 3),
                used,
                "from {y} {copied}"
            );
        }
    }
}

/// Each value a fragment program reads is one its vertex program writes, of the same type, whichever of its inputs it is
/// and whether they are arguments of their own or members of one.
#[test]
fn each_fragment_input_is_a_vertex_output_of_its_type() {
    let kinds = ["f32", "vec2<f32>", "vec4<f32>"];
    let outputs: Vec<String> = kinds
        .iter()
        .enumerate()
        .map(|(n, k)| format!("@location({n}) o{n}: {k}"))
        .collect();
    let vertex = format!(
        "struct Out {{ @builtin(position) p: vec4<f32>, {} }}
@vertex fn vs() -> Out {{ return Out(); }}",
        outputs.join(", ")
    );
    let missing = "a fragment input the vertex shader does not write";
    let other =
        "a fragment input of another type, interpolation or sampling than the vertex output";
    for at in 0..3 {
        for (location, kind, want) in [
            (at, kinds[at], Ok(())),
            (7, kinds[at], Err(GpuError::Invalid(missing))),
            (at, "vec3<f32>", Err(GpuError::Invalid(other))),
        ] {
            let inputs: Vec<String> = (0..3)
                .map(|n| match n == at {
                    true => format!("@location({location}) i{n}: {kind}"),
                    false => format!("@location({n}) i{n}: {}", kinds[n]),
                })
                .collect();
            let inputs = inputs.join(", ");
            for source in [
                format!("{vertex} @fragment fn fs({inputs}) {{}}"),
                format!("{vertex} struct In {{ {inputs} }} @fragment fn fs(i: In) {{}}"),
            ] {
                let mut r = full();
                let v = shader(&mut r, &source, "vs", ShaderStage::Vertex);
                let f = shader(&mut r, &source, "fs", ShaderStage::Fragment);
                let made = r.create_program(&Program::Render {
                    vertex: &v,
                    fragment: Some(&f),
                });
                assert_eq!(made.map(|_| ()), want, "{at}: {inputs}");
            }
        }
    }
}

/// Of the textures a program samples each lies in the bindings of sampled textures.
#[test]
fn each_texture_paired_with_a_sampler_lies_in_the_sampled_range() {
    for at in 0..4 {
        let binding: [u32; 3] = from_fn(|n| if n == at { 5 } else { 32 + n as u32 });
        let source = format!(
            "@group(0) @binding({}) var a: texture_2d<f32>;
@group(0) @binding({}) var b: texture_2d<f32>;
@group(0) @binding({}) var c: texture_2d<f32>;
@group(0) @binding(16) var s: sampler;
@fragment fn f() -> @location(0) vec4<f32> {{
    let at = vec2<f32>(0.5);
    return textureSampleLevel(a, s, at, 0.0) + textureSampleLevel(b, s, at, 0.0) + textureSampleLevel(c, s, at, 0.0);
}}",
            binding[0], binding[1], binding[2]
        );
        let outside = "a texture paired with a sampler outside the sampled-texture bindings";
        let want = if at < 3 {
            Err(GpuError::Invalid(outside))
        } else {
            Ok(())
        };
        let got = made(&mut full(), parse(&source), "f", ShaderStage::Fragment);
        assert_eq!(got.map(|_| ()), want, "{at}");
    }
}

/// A second blend source is refused wherever among a program's outputs it is, and among others that name none.
#[test]
fn a_second_blend_source_is_refused_among_other_outputs() {
    let sources = [
        "@location(0) @blend_src(0) a: vec4<f32>",
        "@location(0) @blend_src(1) b: vec4<f32>",
    ];
    let depth = "@builtin(frag_depth) z: f32";
    let mask = "@builtin(sample_mask) m: u32";
    for members in [
        [sources[0], sources[1], depth],
        [sources[0], depth, sources[1]],
        [depth, sources[0], sources[1]],
    ]
    .iter()
    .map(|m| m.to_vec())
    .chain([vec![depth, mask, sources[0], sources[1]]])
    {
        let source = format!(
            "enable dual_source_blending;
struct Out {{ {} }}
@fragment fn f() -> Out {{ return Out(); }}",
            members.join(", ")
        );
        let got = made(&mut full(), parse(&source), "f", ShaderStage::Fragment);
        assert_eq!(
            got,
            Err(GpuError::Absent(Features::DUAL_SOURCE_BLEND)),
            "{members:?}"
        );
    }
}

/// A raster block is refused by all the features it asks for that the back end lacks, and by those alone.
#[test]
fn a_raster_block_is_refused_by_every_feature_it_lacks() {
    let desc = RasterDesc {
        depth_bias: 1.5f32.to_bits(),
        depth_bias_clamp: 0.5f32.to_bits(),
        sample_mask: 1,
        ..RASTER
    };
    let (part, clamp, mask) = (
        Features::FRACTIONAL_DEPTH_BIAS,
        Features::DEPTH_BIAS_CLAMP,
        Features::SAMPLE_MASK,
    );
    for lacking in [
        part,
        clamp,
        mask,
        part | clamp,
        part | mask,
        clamp | mask,
        part | clamp | mask,
    ] {
        // One it does not ask for.
        let mut r = with_caps(|c| c.features.remove(lacking | Features::PROVOKING_VERTEX_LAST));
        assert_eq!(r.create_raster(&desc), Err(GpuError::Absent(lacking)));
    }
}

/// Each stream of a layout keeps its stride within the limit and steps by one without `INSTANCE_STEP_RATE`; a layout's
/// streams are counted to the last it uses.
#[test]
fn each_stream_of_a_layout_keeps_the_limits() {
    let vertex = Some((16, StepMode::Vertex));
    for at in 0..3 {
        let mut r = with_caps(|c| {
            c.limits.max_vertex_stride = 16;
            c.limits.vertex_streams = 3;
            c.features.remove(Features::INSTANCE_STEP_RATE);
        });
        let of = |stream| {
            let mut streams = [vertex; 3];
            streams[at] = stream;
            layout(&streams, &[])
        };
        assert!(r.create_vertex_layout(&of(vertex)).is_ok());
        assert_eq!(
            r.create_vertex_layout(&of(Some((20, StepMode::Vertex)))),
            Err(GpuError::Invalid("a vertex stride past the limit")),
            "{at}"
        );
        assert_eq!(
            r.create_vertex_layout(&of(Some((16, StepMode::Instance(2))))),
            Err(GpuError::Absent(Features::INSTANCE_STEP_RATE)),
            "{at}"
        );
        // Unused streams before the last one count.
        let mut streams = [None; 4];
        streams[at] = vertex;
        assert!(
            r.create_vertex_layout(&layout(&streams, &[])).is_ok(),
            "{at}"
        );
        streams[3] = vertex;
        assert_eq!(
            r.create_vertex_layout(&layout(&streams, &[])),
            Err(GpuError::Invalid(
                "a vertex layout of more streams or attributes than the limits"
            )),
            "{at}"
        );
    }
}

/// No two entries of a set are at one binding, whichever two; and the call as recorded names each entry.
#[test]
fn any_two_entries_of_a_set_have_bindings_of_their_own() {
    for (i, j) in pairs(4) {
        let mut r = full();
        let buffers: [Id; 4] = from_fn(|_| buffer(&mut r, 256, BUFFER));
        let binding = |n| if n == j { i } else { n } as u32;
        let entries = (0..4).map(|n| (binding(n), storage(&buffers[n], 0, false)));
        assert_eq!(
            set(&mut r, StageSet::COMPUTE, entries),
            Err(GpuError::Invalid("two entries at one binding")),
            "{i} {j}"
        );
        let bound = |n| Bind::Storage(buffers[n], 0, 256, false);
        let recorded: Vec<_> = (0..4)
            .map(|n| (binding(n), StageSet::COMPUTE, bound(n)))
            .collect();
        match r.calls.last() {
            Some(Call::CreateBindingSet(names, Err(_))) => assert_eq!(names, &recorded),
            other => panic!("{other:?}"),
        }
    }
}

/// Two stages of a module may share a name (GLSL's and SPIR-V's `main`): each shader is the entry point of its own stage,
/// whichever comes first.
#[test]
fn a_shader_is_the_entry_point_of_its_stage_among_two_of_one_name() {
    let vertex = "struct Out { @builtin(position) p: vec4<f32>, @location(0) v: f32 }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
    return Out(vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0), 0.2);
}";
    let fragment = "@fragment fn fs(@location(0) v: f32) -> @location(0) vec4<f32> { return vec4<f32>(v, 0.4, 0.6, 0.8); }";
    for source in [
        format!("{vertex} {fragment}"),
        format!("{fragment} {vertex}"),
    ] {
        let mut module = parse(&source);
        for e in &mut module.entry_points {
            e.name = "main".into();
        }
        let mut r = full();
        let (color, view) = target(&mut r, Format::Rgba8Unorm, 1);
        let v = made(&mut r, module.clone(), "main", ShaderStage::Vertex).unwrap();
        let f = made(&mut r, module, "main", ShaderStage::Fragment).unwrap();
        let p = r
            .create_program(&Program::Render {
                vertex: &v,
                fragment: Some(&f),
            })
            .unwrap();
        let b = blocks(&mut r);
        r.begin_pass(&pass(&[view], None));
        r.draw(&cover(&b, &p));
        r.end_pass();
        healthy(&r);
        assert_eq!(
            texture_bytes(&r, color).unwrap(),
            [51, 102, 153, 204].repeat(16)
        );
    }
}
