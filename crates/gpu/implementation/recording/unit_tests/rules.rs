//! Each rule of the interface broken once on the recording back end, which refuses
//! it: as a violation that loses the device for recording calls, as `GpuError::Invalid` or
//! `GpuError::Absent` for calls that make objects. The rules `tests/recorder.rs` breaks (attachments
//! of different sizes, depth aspects, copies and read backs inside a pass, a read finished before it
//! is ready, objects used after destroy, blocks needing absent features) and the usage-scope rule
//! (`tests/helpers.rs`) are not repeated here.

use crate::recorder::{contents, full, texture_bytes, with_caps};
use crate::{Id, Recorder};
use wcontainers_gpu::{caps::*, draw::*, error::*, format::*, resource::*, shader::*, state::*, *};

const PROGRAM: &str = "
struct P { c: vec4<f32> }
@group(0) @binding(0) var<uniform> p: P;
@group(0) @binding(32) var t: texture_2d<f32>;
@vertex fn vs(@location(0) v: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(v, 0.5, 1.0);
}
@fragment fn plain() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0);
}
@fragment fn colored() -> @location(0) vec4<f32> {
    return p.c;
}
@fragment fn loads() -> @location(0) vec4<f32> {
    return textureLoad(t, vec2<i32>(0, 0), 0);
}
@group(0) @binding(36) var stencil: texture_2d<u32>;
@fragment fn loads_stencil() -> @location(0) vec4<f32> {
    return vec4<f32>(textureLoad(stencil, vec2<i32>(0, 0), 0));
}
@group(0) @binding(16) var s: sampler;
@fragment fn sampled() -> @location(0) vec4<f32> {
    return textureSampleLevel(t, s, vec2<f32>(0.5), 0.0);
}
@fragment fn per_sample(@builtin(sample_index) i: u32) -> @location(0) vec4<f32> {
    return vec4<f32>(f32(i));
}
@group(0) @binding(33) var m: texture_multisampled_2d<f32>;
@fragment fn loads_sample() -> @location(0) vec4<f32> {
    return textureLoad(m, vec2<i32>(0, 0), 0);
}
@group(0) @binding(34) var dt: texture_depth_2d;
@group(0) @binding(17) var c: sampler_comparison;
@fragment fn compared() -> @location(0) vec4<f32> {
    return vec4<f32>(textureSampleCompareLevel(dt, c, vec2<f32>(0.5), 0.4));
}
struct Q { c: vec4<f32>, d: vec4<f32> }
@group(0) @binding(1) var<uniform> q: Q;
@fragment fn first_of_two() -> @location(0) vec4<f32> {
    return q.c;
}
struct R { n: u32, a: array<vec4<f32>> }
@group(0) @binding(160) var<storage, read> r: R;
@fragment fn first_element() -> @location(0) vec4<f32> {
    return r.a[0];
}
@group(0) @binding(35) var ta: texture_2d_array<f32>;
@fragment fn loads_layer() -> @location(0) vec4<f32> {
    return textureLoad(ta, vec2<i32>(0, 0), 0, 0);
}
struct Out { @builtin(position) p: vec4<f32>, @location(0) c: vec4<f32> }
@vertex fn vs_out(@location(0) v: vec2<f32>) -> Out {
    return Out(vec4<f32>(v, 0.5, 1.0), vec4<f32>(1.0));
}
@vertex fn vs_reads(@location(0) v: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(v, p.c.z, 1.0);
}
@fragment fn discards_in_continuing() -> @location(0) vec4<f32> {
    var i = 0;
    loop {
        if i >= 2 {
            break;
        }
        continuing {
            i = i + 1;
            if i == 1 {
                discard;
            }
        }
    }
    return vec4<f32>(1.0);
}
";

fn buffer(r: &mut Recorder, size: u64, usage: BufferUsage) -> Id {
    r.create_buffer(&BufferDesc {
        size,
        usage,
        intent: MapIntent::Rarely,
    })
    .unwrap()
}

fn texture(r: &mut Recorder, format: Format, size: u32, usage: TextureUsage) -> Id {
    r.create_texture(&TextureDesc {
        usage,
        ..texture_desc(format, size)
    })
    .unwrap()
}

/// A square 2D texture of one level and layer with every use but storage.
fn texture_desc(format: Format, size: u32) -> TextureDesc {
    TextureDesc {
        dimension: TextureDimension::D2,
        format,
        width: size,
        height: size,
        depth_or_layers: 1,
        mip_levels: 1,
        samples: 1,
        usage: ALL,
        cube: false,
        reinterpret: false,
    }
}

fn view(r: &mut Recorder, t: &Id, format: Format) -> Id {
    r.create_view(
        t,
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
    .unwrap()
}

const ALL: TextureUsage = TextureUsage::all().difference(TextureUsage::STORAGE);
const COPIES: BufferUsage = BufferUsage::COPY_SRC.union(BufferUsage::COPY_DST);

fn region(t: &Id) -> TextureRegion<'_, Recorder> {
    TextureRegion {
        texture: t,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    }
}

fn extent(n: u32) -> Extent {
    Extent {
        width: n,
        height: n,
        depth_or_layers: 1,
    }
}

/// A recorder with a 2 by 2 target, its pass open, and what a draw into it needs.
struct Drawing {
    r: Recorder,
    target: Id,
    target_view: Id,
    vertices: Id,
    /// 8 bytes a draw's change may name as indices, vertices or indirect arguments.
    spare: Id,
    layout: Id,
    blend: Id,
    depth: Id,
    raster: Id,
}

impl Drawing {
    fn new() -> Drawing {
        Drawing::on(full())
    }

    /// The same on a recording back end whose capabilities `change` alters.
    fn with_caps(change: impl FnOnce(&mut Caps)) -> Drawing {
        Drawing::on(with_caps(change))
    }

    fn on(mut r: Recorder) -> Drawing {
        let target = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
        let target_view = view(&mut r, &target, Format::Rgba8Unorm);
        let vertices = buffer(&mut r, 24, BufferUsage::VERTEX | BufferUsage::COPY_DST);
        let corners: Vec<u8> = [-1.0f32, -1.0, 3.0, -1.0, -1.0, 3.0]
            .iter()
            .flat_map(|f| f.to_le_bytes())
            .collect();
        r.write_buffer(&vertices, 0, &corners, WriteMode::Discard);
        let uses = BufferUsage::VERTEX | BufferUsage::INDEX | BufferUsage::INDIRECT;
        let spare = buffer(&mut r, 8, uses | BufferUsage::COPY_DST);
        let mut desc = VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        };
        desc.streams[0] = Some(VertexStream {
            stride: 8,
            step: StepMode::Vertex,
        });
        desc.attributes[0] = Some(VertexAttribute {
            location: 0,
            stream: 0,
            offset: 0,
            format: VertexFormat::Float32x2,
        });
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
        let depth = r
            .create_depth_stencil(&DepthStencilDesc {
                depth_compare: None,
                depth_write: false,
                stencil: None,
                stencil_read_mask: [0xff; 2],
                stencil_write_mask: [0xff; 2],
                depth_bounds: None,
            })
            .unwrap();
        let raster = r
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
                provoking: ProvokingVertex::First,
                depth_minus_one: false,
                sample_mask: !0,
            })
            .unwrap();
        Drawing {
            r,
            target,
            target_view,
            vertices,
            spare,
            layout,
            blend,
            depth,
            raster,
        }
    }

    fn program(&mut self, fragment: &str) -> Id {
        self.program_of("vs", fragment)
    }

    /// The program of the entry points named.
    fn program_of(&mut self, vertex: &str, fragment: &str) -> Id {
        let module = naga::front::wgsl::parse_str(PROGRAM).unwrap();
        let info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::MULTISAMPLED_SHADING,
        )
        .validate(&module)
        .unwrap();
        let mut shader = |entry: &str, stage| {
            self.r
                .create_shader(&ShaderModule {
                    module: module.clone(),
                    info: info.clone(),
                    entry_point: entry.into(),
                    stage,
                    key: *blake3::hash(entry.as_bytes()).as_bytes(),
                })
                .unwrap()
        };
        let v = shader(vertex, ShaderStage::Vertex);
        let f = shader(fragment, ShaderStage::Fragment);
        self.r
            .create_program(&Program::Render {
                vertex: &v,
                fragment: Some(&f),
            })
            .unwrap()
    }

    fn begin(&mut self) {
        let mut pass = PassDesc {
            colors: Default::default(),
            depth: None,
            empty: None,
            occlusion: None,
        };
        pass.colors[0] = Some(ColorAttachment {
            view: &self.target_view,
            depth_slice: 0,
            resolve: None,
            load: LoadOp::Load,
            store: StoreOp::Store,
        });
        self.r.begin_pass(&pass);
    }

    /// Draws one triangle over the target with `program`, the binding set and topology given.
    fn draw(&mut self, program: &Id, set: Option<&Id>, topology: Topology, restart: bool) {
        self.draw_with(program, set, topology, restart, |_, _| {});
    }

    /// Draws as [`Drawing::draw`] with the call changed by `change` first, which is also given
    /// [`Drawing::spare`].
    fn draw_with(
        &mut self,
        program: &Id,
        set: Option<&Id>,
        topology: Topology,
        restart: bool,
        change: impl for<'c> FnOnce(&mut DrawCall<'c, Recorder>, &'c Id),
    ) {
        self.draw_sets(program, [set, None, None, None], topology, restart, change);
    }

    /// Draws as [`Drawing::draw_with`] with the binding sets given.
    fn draw_sets(
        &mut self,
        program: &Id,
        sets: [Option<&Id>; MAX_BINDING_SETS],
        topology: Topology,
        restart: bool,
        change: impl for<'c> FnOnce(&mut DrawCall<'c, Recorder>, &'c Id),
    ) {
        let viewport = [Viewport {
            x: 0f32.to_bits(),
            y: 0f32.to_bits(),
            width: 2f32.to_bits(),
            height: 2f32.to_bits(),
            min_depth: 0f32.to_bits(),
            max_depth: 1f32.to_bits(),
        }];
        let streams = [Some(VertexBinding {
            buffer: &self.vertices,
            offset: 0,
        })];
        let mut call = DrawCall {
            program,
            blend: &self.blend,
            depth_stencil: &self.depth,
            raster: &self.raster,
            vertex_layout: &self.layout,
            bindings: sets,
            vertex_buffers: &streams,
            index: None,
            topology,
            restart,
            viewports: &viewport,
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
        };
        change(&mut call, &self.spare);
        self.r.draw(&call);
    }

    fn refused(&mut self, violation: &str) {
        assert_eq!(self.r.violations(), [violation]);
        assert_eq!(self.r.status(), DeviceStatus::Lost(LossReason::Error));
    }
}

#[test]
fn draws_happen_inside_a_pass() {
    let mut d = Drawing::new();
    let p = d.program("plain");
    d.draw(&p, None, Topology::TriangleList, false);
    d.refused("draw outside a pass");
    // Before any other rule the draw breaks.
    let mut d = Drawing::new();
    let p = d.program("plain");
    d.draw_with(&p, None, Topology::TriangleList, false, |c, _| {
        c.viewports = &[]
    });
    d.refused("draw outside a pass");
}

#[test]
fn passes_do_not_nest() {
    let mut d = Drawing::new();
    d.begin();
    d.begin();
    d.refused("begin_pass inside a pass");
}

#[test]
fn submits_happen_outside_a_pass() {
    let mut d = Drawing::new();
    d.begin();
    d.r.submit();
    d.refused("submit inside a pass");
}

#[test]
fn texture_copies_and_buffer_clears_happen_outside_a_pass() {
    let mut d = Drawing::new();
    let other = texture(&mut d.r, Format::Rgba8Unorm, 2, ALL);
    let b = buffer(&mut d.r, 16, COPIES);
    d.begin();
    d.r.copy_texture(&region(&other), &region(&d.target), extent(2));
    d.r.clear_buffer(&b, 0, 16, &[0]);
    assert_eq!(
        d.r.violations(),
        ["copy_texture inside a pass", "clear_buffer inside a pass"]
    );

    // Copies between buffers and textures, and resolves, each alone.
    let side = |b| CopyBufferTexture {
        buffer: b,
        offset: 0,
        row_pitch: 256,
        rows_per_layer: 0,
    };
    let mut d = Drawing::new();
    let other = texture(&mut d.r, Format::Rgba8Unorm, 2, ALL);
    let b = buffer(&mut d.r, 1024, COPIES);
    d.begin();
    d.r.copy_buffer_to_texture(&side(&b), &region(&other), extent(2));
    d.refused("copy_buffer_to_texture inside a pass");
    let mut d = Drawing::new();
    let other = texture(&mut d.r, Format::Rgba8Unorm, 2, ALL);
    let b = buffer(&mut d.r, 1024, COPIES);
    d.begin();
    d.r.copy_texture_to_buffer(&region(&other), &side(&b), extent(2));
    d.refused("copy_texture_to_buffer inside a pass");
    let mut d = Drawing::new();
    let many =
        d.r.create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: 2,
            height: 2,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 4,
            usage: TextureUsage::RENDER,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    let other = texture(&mut d.r, Format::Rgba8Unorm, 2, ALL);
    d.begin();
    d.r.resolve(&region(&many), &region(&other), Format::Rgba8Unorm);
    d.refused("resolve inside a pass");
}

#[test]
fn queries_run_one_at_a_time_inside_a_pass_with_a_set() {
    let mut d = Drawing::new();
    d.r.begin_query(0);
    assert_eq!(d.r.violations, ["begin_query outside a pass"]);

    let mut d = Drawing::new();
    d.begin();
    d.r.begin_query(0);
    assert_eq!(
        d.r.violations,
        ["begin_query in a pass without an occlusion set"]
    );

    let mut d = Drawing::new();
    let set = d.r.create_query_set(QueryKind::OcclusionAny, 4).unwrap();
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: Some(&set),
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &d.target_view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Load,
        store: StoreOp::Store,
    });
    d.r.begin_pass(&pass);
    d.r.begin_query(1);
    d.r.begin_query(2);
    d.r.end_query();
    d.r.end_query();
    assert_eq!(
        d.r.violations,
        [
            "begin_query while a query runs",
            "end_query without a running query"
        ]
    );
}

/// A query ended after its set was destroyed writes into a destroyed object.
#[test]
fn a_query_ends_into_a_live_set() {
    let mut d = Drawing::new();
    let set = d.r.create_query_set(QueryKind::OcclusionAny, 1).unwrap();
    let v = d.target_view;
    d.r.begin_pass(&PassDesc {
        occlusion: Some(&set),
        ..pass_of([color(&v)])
    });
    d.r.begin_query(0);
    d.r.destroy(Object::QuerySet(set));
    d.r.end_query();
    d.refused("the occlusion set was destroyed");
}

#[test]
fn objects_are_used_live_and_as_their_kind() {
    let mut r = full();
    let b = buffer(&mut r, 16, COPIES);
    let t = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    r.write_texture(&region(&b), extent(1), &[0; 4], 4, 1, WriteMode::Ordered);
    r.write_buffer(&t, 0, &[0], WriteMode::Ordered);
    assert_eq!(
        r.create_view(
            &b,
            &TextureViewDesc {
                format: Format::Rgba8Unorm,
                dimension: ViewDimension::D2,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            }
        ),
        Err(GpuError::Invalid(
            "view of an object that is not a live texture"
        ))
    );
    r.destroy(Object::Buffer(b));
    r.write_buffer(&b, 0, &[0], WriteMode::Ordered);
    assert_eq!(
        r.violations,
        [
            format!("object {} is not a texture", n(&b)),
            format!("object {} is not a buffer", n(&t)),
            format!("object {} used after it was destroyed", n(&b)),
        ]
    );
}

#[test]
fn a_query_index_lies_inside_its_set() {
    let mut d = Drawing::new();
    let set = d.r.create_query_set(QueryKind::OcclusionAny, 1).unwrap();
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: Some(&set),
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &d.target_view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Load,
        store: StoreOp::Store,
    });
    d.r.begin_pass(&pass);
    d.r.begin_query(1);
    d.r.end_query();
    d.refused("query index past the set");
}

/// Step rates other than one, and typed texel buffers, are reported absent where their features
/// are, so fronts take their routes in the program.
#[test]
fn step_rates_and_texel_buffers_need_their_features() {
    let layout = |step| {
        let mut desc = VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        };
        desc.streams[0] = Some(VertexStream { stride: 8, step });
        desc
    };
    let mut r = full();
    for step in [StepMode::Instance(0), StepMode::Instance(2)] {
        assert!(r.create_vertex_layout(&layout(step)).is_ok());
    }
    let mut r = with_caps(|c| c.features.remove(Features::INSTANCE_STEP_RATE));
    for step in [StepMode::Vertex, StepMode::Instance(1)] {
        assert!(r.create_vertex_layout(&layout(step)).is_ok());
    }
    for step in [StepMode::Instance(0), StepMode::Instance(2)] {
        assert_eq!(
            r.create_vertex_layout(&layout(step)),
            Err(GpuError::Absent(Features::INSTANCE_STEP_RATE))
        );
    }

    let mut r = full();
    let b = buffer(&mut r, 64, BufferUsage::STORAGE);
    assert_eq!(
        r.create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::TexelBuffer {
                range: BufferRange {
                    buffer: &b,
                    offset: 0,
                    size: 64,
                },
                format: Format::R32Float,
                writable: false,
            },
        }]),
        Err(GpuError::Absent(Features::TEXEL_BUFFERS))
    );
}

#[test]
fn a_query_index_is_begun_once_in_a_pass() {
    let mut d = Drawing::new();
    let set = d.r.create_query_set(QueryKind::OcclusionAny, 2).unwrap();
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: Some(&set),
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &d.target_view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Load,
        store: StoreOp::Store,
    });
    // Once in each of two passes is fine.
    for _ in 0..2 {
        d.r.begin_pass(&pass);
        d.r.begin_query(0);
        d.r.end_query();
        d.r.begin_query(1);
        d.r.end_query();
        d.r.end_pass();
    }
    assert!(d.r.violations.is_empty(), "{:?}", d.r.violations);
    d.r.begin_pass(&pass);
    d.r.begin_query(0);
    d.r.end_query();
    d.r.begin_query(0);
    d.refused("query 0 begun twice in one pass");
}

#[test]
fn an_attachment_is_one_level_and_layer_with_render_usage() {
    let mut r = full();
    let t = texture(&mut r, Format::Rgba8Unorm, 2, TextureUsage::SAMPLE);
    let v = view(&mut r, &t, Format::Rgba8Unorm);
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &v,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Load,
        store: StoreOp::Store,
    });
    r.begin_pass(&pass);
    assert_eq!(r.violations, ["an attachment without render usage"]);
}

#[test]
fn an_attachment_slice_lies_inside_its_level() {
    let mut d = Drawing::new();
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &d.target_view,
        depth_slice: 1,
        resolve: None,
        load: LoadOp::Load,
        store: StoreOp::Store,
    });
    d.r.begin_pass(&pass);
    d.refused("an attachment's slice outside its level");
}

#[test]
fn a_draw_reads_no_subresource_it_writes() {
    let mut d = Drawing::new();
    let p = d.program("loads");
    let target_view = d.target_view;
    let set =
        d.r.create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&target_view),
        }])
        .unwrap();
    d.begin();
    d.draw(&p, Some(&set), Topology::TriangleList, false);
    d.refused("a subresource bound for reading while it is a written attachment");
}

/// A draw reading a view of two levels writes neither: with the target at level 0, and again at
/// level 1, the view of both levels bound for reading is refused.
#[test]
fn a_draw_reads_no_level_of_a_view_it_writes() {
    for written in [0, 1] {
        let mut d = Drawing::new();
        let p = d.program("loads");
        let t =
            d.r.create_texture(&TextureDesc {
                mip_levels: 2,
                ..texture_desc(Format::Rgba8Unorm, 4)
            })
            .unwrap();
        let level = |r: &mut Recorder, base_mip, mip_count| {
            r.create_view(
                &t,
                &TextureViewDesc {
                    format: Format::Rgba8Unorm,
                    dimension: ViewDimension::D2,
                    base_mip,
                    mip_count,
                    base_layer: 0,
                    layer_count: 1,
                    stencil: false,
                },
            )
            .unwrap()
        };
        let (target, both) = (level(&mut d.r, written, 1), level(&mut d.r, 0, 2));
        let set =
            d.r.create_binding_set(&[BindingEntry {
                binding: 32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&both),
            }])
            .unwrap();
        let mut pass = PassDesc {
            colors: Default::default(),
            depth: None,
            empty: None,
            occlusion: None,
        };
        pass.colors[0] = Some(ColorAttachment {
            view: &target,
            depth_slice: 0,
            resolve: None,
            load: LoadOp::Load,
            store: StoreOp::Store,
        });
        d.r.begin_pass(&pass);
        d.draw(&p, Some(&set), Topology::TriangleList, false);
        d.refused("a subresource bound for reading while it is a written attachment");
    }
}

/// An aspect of a depth attachment may also be bound for reading where the pass only reads that aspect, whatever it does to
/// the other: the depth of a format of depth alone, the stencil of one of stencil alone, and of one of both either, each aspect
/// read-only or not. Refused as a read of a written attachment where the aspect read is written, by a view that takes in the
/// attached level and layer, the middle ones of three, among others or alone, wherever it stands in its set and among the sets;
/// a view of other levels or layers is refused nowhere.
#[test]
fn an_aspect_the_pass_only_reads_may_be_bound_for_reading() {
    // The levels and layers of a view, and whether level 1 of layer 1 is among them.
    let views = [
        ((1, 1), (1, 1), true),
        ((0, 3), (1, 1), true),
        ((0, 2), (1, 1), true),
        ((1, 1), (0, 3), true),
        ((1, 2), (1, 2), true),
        ((0, 1), (1, 1), false),
        ((2, 1), (1, 1), false),
        ((1, 1), (0, 1), false),
        ((1, 1), (2, 1), false),
        ((2, 1), (0, 3), false),
    ];
    let mut cases = Vec::new();
    for only in [true, false] {
        for format in [Format::Depth16Unorm, Format::Depth32Float] {
            cases.push((format, Some(only), None, false));
        }
        cases.push((Format::Stencil8, None, Some(only), true));
        for (other, reads_stencil) in [(true, true), (true, false), (false, true), (false, false)] {
            let [depth, stencil] = if reads_stencil {
                [other, only]
            } else {
                [only, other]
            };
            for format in [Format::Depth24PlusStencil8, Format::Depth32FloatStencil8] {
                cases.push((format, Some(depth), Some(stencil), reads_stencil));
            }
        }
    }
    for (format, depth_read_only, stencil_read_only, reads_stencil) in cases {
        for (levels, layers, attached) in views {
            for apart in [false, true] {
                // No program here reads the stencil of an array.
                let of_layers = layers.1 > 1;
                if of_layers && reads_stencil && !apart {
                    continue;
                }
                let mut d = Drawing::new();
                let (binding, program) = match (reads_stencil, of_layers) {
                    (true, _) => (36, "loads_stencil"),
                    (false, false) => (32, "loads"),
                    (false, true) => (35, "loads_layer"),
                };
                let p = d.program(if apart { "plain" } else { program });
                let t = d.r.create_texture(&TextureDesc {
                    depth_or_layers: 3,
                    mip_levels: 3,
                    ..texture_desc(format, 4)
                });
                let t = t.unwrap();
                let desc = |dimension, levels: (u32, u32), layers: (u32, u32)| TextureViewDesc {
                    format,
                    dimension,
                    base_mip: levels.0,
                    mip_count: levels.1,
                    base_layer: layers.0,
                    layer_count: layers.1,
                    stencil: reads_stencil && depth_read_only.is_some(),
                };
                let whole = TextureViewDesc {
                    stencil: false,
                    ..desc(ViewDimension::D2, (1, 1), (1, 1))
                };
                let whole = d.r.create_view(&t, &whole).unwrap();
                let dimension = match of_layers {
                    true => ViewDimension::D2Array,
                    false => ViewDimension::D2,
                };
                let read =
                    d.r.create_view(&t, &desc(dimension, levels, layers))
                        .unwrap();
                let plain = texture(&mut d.r, Format::Rgba8Unorm, 2, ALL);
                let plain = view(&mut d.r, &plain, Format::Rgba8Unorm);
                let entry = |binding, view| BindingEntry {
                    binding,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Texture(view),
                };
                let among = [entry(33, &plain), entry(binding, &read), entry(38, &plain)];
                let among = d.r.create_binding_set(&among).unwrap();
                let beside = d.r.create_binding_set(&[entry(33, &plain)]).unwrap();
                let sets = match apart {
                    false => [Some(&among), Some(&beside), None, None],
                    true => [Some(&beside), None, Some(&among), Some(&beside)],
                };
                let mut pass = PassDesc {
                    colors: Default::default(),
                    depth: Some(DepthAttachment {
                        view: &whole,
                        depth: depth_read_only.map(|read_only| AspectOps {
                            load: LoadOp::Load,
                            store: StoreOp::Store,
                            read_only,
                        }),
                        stencil: stencil_read_only.map(|read_only| AspectOps {
                            load: LoadOp::Load,
                            store: StoreOp::Store,
                            read_only,
                        }),
                    }),
                    empty: None,
                    occlusion: None,
                };
                pass.colors[0] = Some(ColorAttachment {
                    view: &d.target_view,
                    depth_slice: 0,
                    resolve: None,
                    load: LoadOp::Load,
                    store: StoreOp::Store,
                });
                d.r.begin_pass(&pass);
                d.draw_sets(&p, sets, Topology::TriangleList, false, |_, _| {});
                let case = format!(
                    "{format:?}, depth {depth_read_only:?}, stencil {stencil_read_only:?}, reads the stencil \
                     {reads_stencil} of levels {levels:?} and layers {layers:?}, in the third set {apart}"
                );
                let only_read = match reads_stencil {
                    true => stencil_read_only == Some(true),
                    false => depth_read_only == Some(true),
                };
                if only_read || !attached {
                    d.r.end_pass();
                    assert!(d.r.violations.is_empty(), "{case}: {:?}", d.r.violations);
                } else {
                    assert_eq!(
                        d.r.violations,
                        ["a subresource bound for reading while it is a written attachment"],
                        "{case}"
                    );
                }
            }
        }
    }
}

/// One subresource attached twice is refused wherever the second comes: as targets 0 and 1 of
/// three, the third another texture.
#[test]
fn one_subresource_attached_twice_is_refused_among_others() {
    let mut d = Drawing::new();
    let other = texture(&mut d.r, Format::Rgba8Unorm, 2, ALL);
    let other_view = view(&mut d.r, &other, Format::Rgba8Unorm);
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    for (i, v) in [&d.target_view, &d.target_view, &other_view]
        .into_iter()
        .enumerate()
    {
        pass.colors[i] = Some(ColorAttachment {
            view: v,
            depth_slice: 0,
            resolve: None,
            load: LoadOp::Load,
            store: StoreOp::Store,
        });
    }
    d.r.begin_pass(&pass);
    d.refused("one subresource attached twice");
}

#[test]
fn strips_alone_restart() {
    let mut d = Drawing::new();
    let p = d.program("plain");
    d.begin();
    d.draw(&p, None, Topology::TriangleList, true);
    d.refused("restart on a list topology");
}

#[test]
fn a_program_finds_every_binding_it_reads() {
    let mut d = Drawing::new();
    let p = d.program("colored");
    d.begin();
    d.draw(&p, None, Topology::TriangleList, false);
    d.refused("nothing bound at group 0 binding 0");
}

/// Programs converted apart meet here: the vertex shader writes every location the fragment shader
/// reads, of its type, interpolation and sampling, and may write more (`VariantKey::linked` and
/// `output_interpolation`).
#[test]
fn fragment_inputs_are_vertex_outputs_of_their_type_and_interpolation() {
    const LINKED: &str = "
struct V { @builtin(position) p: vec4<f32>, @location(0) a: vec4<f32>, @location(3) b: vec4<f32>,
    @location(5) @interpolate(flat) n: u32, @location(7) @interpolate(flat) f: f32 }
@vertex fn vs() -> V { return V(vec4<f32>(0.0), vec4<f32>(0.0), vec4<f32>(0.0), 0u, 0.0); }
struct Gap { @location(0) a: vec4<f32>, @location(5) @interpolate(flat) n: u32 }
@fragment fn gap(i: Gap) -> @location(0) vec4<f32> { return i.a; }
@fragment fn past(@location(6) c: vec4<f32>) -> @location(0) vec4<f32> { return c; }
@fragment fn narrower(@location(3) b: vec2<f32>) -> @location(0) vec4<f32> { return vec4<f32>(b, 0.0, 1.0); }
@fragment fn linear(@location(3) @interpolate(linear) b: vec4<f32>) -> @location(0) vec4<f32> { return b; }
@fragment fn centroid(@location(3) @interpolate(perspective, centroid) b: vec4<f32>) -> @location(0) vec4<f32> { return b; }
@fragment fn stated(@location(3) @interpolate(perspective, center) b: vec4<f32>) -> @location(0) vec4<f32> { return b; }
struct First { @location(5) @interpolate(flat, first) n: u32, @location(7) @interpolate(flat, first) f: f32 }
@fragment fn first_vertex(i: First) -> @location(0) vec4<f32> { return vec4<f32>(f32(i.n), i.f, 0.0, 1.0); }
@fragment fn either_vertex(@location(7) @interpolate(flat, either) f: f32) -> @location(0) vec4<f32> { return vec4<f32>(f); }
@fragment fn perspective_in(@location(7) f: f32) -> @location(0) vec4<f32> { return vec4<f32>(f); }
";
    let mut r = full();
    let shader = |r: &mut Recorder, entry, stage| {
        r.create_shader(&ShaderModule::from_wgsl(LINKED, entry, stage).unwrap())
            .unwrap()
    };
    let v = shader(&mut r, "vs", ShaderStage::Vertex);
    let mut program = |entry| {
        let f = shader(&mut r, entry, ShaderStage::Fragment);
        r.create_program(&Program::Render {
            vertex: &v,
            fragment: Some(&f),
        })
        .map(|_| ())
    };
    // Reading fewer locations than are written, and stating the defaults (flat values are sampled
    // at the first vertex), are allowed.
    assert_eq!(program("gap"), Ok(()));
    assert_eq!(program("stated"), Ok(()));
    assert_eq!(program("first_vertex"), Ok(()));
    assert_eq!(
        program("past"),
        Err(GpuError::Invalid(
            "a fragment input the vertex shader does not write"
        ))
    );
    for entry in [
        "narrower",
        "linear",
        "centroid",
        "either_vertex",
        "perspective_in",
    ] {
        assert_eq!(
            program(entry),
            Err(GpuError::Invalid(
                "a fragment input of another type, interpolation or sampling than the vertex output"
            )),
            "{entry}"
        );
    }
}

#[test]
fn shaders_and_programs_hold_entry_points_of_their_stages() {
    let module = naga::front::wgsl::parse_str(PROGRAM).unwrap();
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::MULTISAMPLED_SHADING,
    )
    .validate(&module)
    .unwrap();
    let shader = |r: &mut Recorder, entry: &str, stage| {
        r.create_shader(&ShaderModule {
            module: module.clone(),
            info: info.clone(),
            entry_point: entry.into(),
            stage,
            key: [0; 32],
        })
    };
    let mut r = full();
    let lacks = Err(GpuError::Invalid(
        "a shader naming an entry point of its stage its module lacks",
    ));
    assert_eq!(shader(&mut r, "none", ShaderStage::Vertex), lacks);
    assert_eq!(shader(&mut r, "plain", ShaderStage::Vertex), lacks);
    let v = shader(&mut r, "vs", ShaderStage::Vertex).unwrap();
    let f = shader(&mut r, "plain", ShaderStage::Fragment).unwrap();
    let other = Err(GpuError::Invalid("a program of shaders of other stages"));
    let program = |r: &mut Recorder, vertex, fragment| {
        r.create_program(&Program::Render {
            vertex,
            fragment: Some(fragment),
        })
    };
    assert_eq!(program(&mut r, &f, &f), other);
    assert_eq!(program(&mut r, &v, &v), other);
    assert!(program(&mut r, &v, &f).is_ok());
}

#[test]
fn a_vertex_program_reads_only_locations_its_layout_has() {
    let mut d = Drawing::new();
    let mut desc = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    desc.streams[0] = Some(VertexStream {
        stride: 8,
        step: StepMode::Vertex,
    });
    desc.attributes[0] = Some(VertexAttribute {
        location: 1,
        stream: 0,
        offset: 0,
        format: VertexFormat::Float32x2,
    });
    d.layout = d.r.create_vertex_layout(&desc).unwrap();
    let p = d.program("plain");
    d.begin();
    d.draw(&p, None, Topology::TriangleList, false);
    d.refused("no attribute at location 0");
}

#[test]
fn a_binding_set_names_each_binding_once() {
    let mut r = full();
    let b = buffer(&mut r, 256, BufferUsage::UNIFORM);
    let entry = BindingEntry {
        binding: 0,
        stages: StageSet::FRAGMENT,
        resource: BindingResource::UniformBuffer(BufferRange {
            buffer: &b,
            offset: 0,
            size: 16,
        }),
    };
    let twice = [
        entry,
        BindingEntry {
            binding: 0,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &b,
                offset: 0,
                size: 16,
            }),
        },
    ];
    assert_eq!(
        r.create_binding_set(&twice),
        Err(GpuError::Invalid("two entries at one binding"))
    );
}

#[test]
fn buffers_and_textures_are_used_only_as_made() {
    let mut r = full();
    let b = buffer(&mut r, 16, BufferUsage::COPY_SRC);
    r.write_buffer(&b, 0, &[1], WriteMode::Ordered);
    assert_eq!(
        r.violations(),
        [format!(
            "write_buffer of buffer {} made without BufferUsage(COPY_DST)",
            0
        )]
    );

    let mut r = full();
    let b = buffer(&mut r, 256, BufferUsage::COPY_DST);
    let t = texture(&mut r, Format::Rgba8Unorm, 2, TextureUsage::COPY_DST);
    let v = view(&mut r, &t, Format::Rgba8Unorm);
    let uniform = [BindingEntry {
        binding: 0,
        stages: StageSet::FRAGMENT,
        resource: BindingResource::UniformBuffer(BufferRange {
            buffer: &b,
            offset: 0,
            size: 16,
        }),
    }];
    assert_eq!(
        r.create_binding_set(&uniform),
        Err(GpuError::Invalid(
            "a uniform binding of a buffer without UNIFORM"
        ))
    );
    let sampled = [BindingEntry {
        binding: 32,
        stages: StageSet::FRAGMENT,
        resource: BindingResource::Texture(&v),
    }];
    assert_eq!(
        r.create_binding_set(&sampled),
        Err(GpuError::Invalid(
            "a texture binding of a texture without SAMPLE"
        ))
    );
    assert!(
        r.read_back(&ReadSource::Texture {
            region: region(&t),
            extent: extent(2),
        })
        .is_err()
    );
    assert_eq!(
        r.violations,
        [format!(
            "a read back of texture {} made without TextureUsage(COPY_SRC)",
            1
        )]
    );

    let mut d = Drawing::new();
    let p = d.program("plain");
    let other = buffer(&mut d.r, 24, BufferUsage::COPY_DST);
    d.vertices = other;
    d.begin();
    d.draw(&p, None, Topology::TriangleList, false);
    d.refused(&format!(
        "a vertex stream of buffer {} made without BufferUsage(VERTEX)",
        format!("{other:?}")
            .trim_start_matches("Id(")
            .trim_end_matches(')')
    ));
}

/// An object's number as the recording back end names it.
fn n(id: &Id) -> String {
    format!("{id:?}")
        .trim_start_matches("Id(")
        .trim_end_matches(')')
        .into()
}

/// Every other call that reads or writes a buffer or texture, each with an object made without
/// the one usage that call needs.
#[test]
fn each_use_needs_its_usage_flag() {
    let all = COPIES | BufferUsage::VERTEX | BufferUsage::INDEX | BufferUsage::INDIRECT;
    let refused = |r: &Recorder, what: &str, kind: &str, id: &Id, flag: String| {
        assert_eq!(
            r.violations,
            [format!("{what} of {kind} {} made without {flag}", n(id))]
        );
    };
    let buffer_flag = |u: BufferUsage| format!("{u:?}");
    let texture_flag = |u: TextureUsage| format!("{u:?}");
    let side = |b| CopyBufferTexture {
        buffer: b,
        offset: 0,
        row_pitch: 256,
        rows_per_layer: 0,
    };

    // A read back takes a buffer made for it or for copies out of it.
    for usage in [
        BufferUsage::READ_BACK,
        BufferUsage::COPY_SRC,
        all.difference(BufferUsage::COPY_SRC),
    ] {
        let mut r = full();
        let b = buffer(&mut r, 64, usage);
        let read = r.read_back(&ReadSource::Buffer {
            buffer: &b,
            offset: 0,
            size: 4,
        });
        if usage.contains(BufferUsage::VERTEX) {
            let flag = buffer_flag(BufferUsage::READ_BACK);
            refused(&r, "a read back", "buffer", &b, flag);
        } else {
            assert!(read.is_ok() && r.violations.is_empty(), "{usage:?}");
        }
    }

    let mut r = full();
    let b = buffer(&mut r, 64, all);
    let less = buffer(&mut r, 64, all.difference(BufferUsage::COPY_SRC));
    r.copy_buffer(&less, 0, &b, 0, 4);
    refused(
        &r,
        "copy_buffer",
        "buffer",
        &less,
        buffer_flag(BufferUsage::COPY_SRC),
    );
    let mut r = full();
    let b = buffer(&mut r, 64, all);
    let less = buffer(&mut r, 64, all.difference(BufferUsage::COPY_DST));
    r.copy_buffer(&b, 0, &less, 0, 4);
    refused(
        &r,
        "copy_buffer",
        "buffer",
        &less,
        buffer_flag(BufferUsage::COPY_DST),
    );

    let mut r = full();
    let t = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    let less = buffer(&mut r, 1024, all.difference(BufferUsage::COPY_SRC));
    r.copy_buffer_to_texture(&side(&less), &region(&t), extent(2));
    refused(
        &r,
        "copy_buffer_to_texture",
        "buffer",
        &less,
        buffer_flag(BufferUsage::COPY_SRC),
    );
    let mut r = full();
    let t = texture(
        &mut r,
        Format::Rgba8Unorm,
        2,
        ALL.difference(TextureUsage::COPY_DST),
    );
    let b = buffer(&mut r, 1024, all);
    r.copy_buffer_to_texture(&side(&b), &region(&t), extent(2));
    refused(
        &r,
        "copy_buffer_to_texture",
        "texture",
        &t,
        texture_flag(TextureUsage::COPY_DST),
    );

    let mut r = full();
    let t = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    let less = buffer(&mut r, 1024, all.difference(BufferUsage::COPY_DST));
    r.copy_texture_to_buffer(&region(&t), &side(&less), extent(2));
    refused(
        &r,
        "copy_texture_to_buffer",
        "buffer",
        &less,
        buffer_flag(BufferUsage::COPY_DST),
    );
    let mut r = full();
    let t = texture(
        &mut r,
        Format::Rgba8Unorm,
        2,
        ALL.difference(TextureUsage::COPY_SRC),
    );
    let b = buffer(&mut r, 1024, all);
    r.copy_texture_to_buffer(&region(&t), &side(&b), extent(2));
    refused(
        &r,
        "copy_texture_to_buffer",
        "texture",
        &t,
        texture_flag(TextureUsage::COPY_SRC),
    );

    let mut r = full();
    let less = buffer(&mut r, 64, all.difference(BufferUsage::COPY_DST));
    r.clear_buffer(&less, 0, 4, &[0]);
    refused(
        &r,
        "clear_buffer",
        "buffer",
        &less,
        buffer_flag(BufferUsage::COPY_DST),
    );

    let mut r = full();
    let t = texture(
        &mut r,
        Format::Rgba8Unorm,
        2,
        ALL.difference(TextureUsage::COPY_DST),
    );
    r.write_texture(&region(&t), extent(2), &[0; 16], 8, 2, WriteMode::Ordered);
    refused(
        &r,
        "write_texture",
        "texture",
        &t,
        texture_flag(TextureUsage::COPY_DST),
    );

    let mut r = full();
    let less = texture(
        &mut r,
        Format::Rgba8Unorm,
        2,
        ALL.difference(TextureUsage::COPY_SRC),
    );
    let t = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    r.copy_texture(&region(&less), &region(&t), extent(2));
    refused(
        &r,
        "copy_texture",
        "texture",
        &less,
        texture_flag(TextureUsage::COPY_SRC),
    );
    let mut r = full();
    let t = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    let less = texture(
        &mut r,
        Format::Rgba8Unorm,
        2,
        ALL.difference(TextureUsage::COPY_DST),
    );
    r.copy_texture(&region(&t), &region(&less), extent(2));
    refused(
        &r,
        "copy_texture",
        "texture",
        &less,
        texture_flag(TextureUsage::COPY_DST),
    );

    // Both sides of a resolve are render targets.
    let many = |r: &mut Recorder, usage| {
        r.create_texture(&TextureDesc {
            samples: 4,
            usage,
            ..TextureDesc {
                dimension: TextureDimension::D2,
                format: Format::Rgba8Unorm,
                width: 2,
                height: 2,
                depth_or_layers: 1,
                mip_levels: 1,
                samples: 1,
                usage,
                cube: false,
                reinterpret: false,
            }
        })
        .unwrap()
    };
    let mut r = full();
    let src = many(&mut r, TextureUsage::SAMPLE);
    let dst = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    r.resolve(&region(&src), &region(&dst), Format::Rgba8Unorm);
    refused(
        &r,
        "resolve",
        "texture",
        &src,
        texture_flag(TextureUsage::RENDER),
    );
    let mut r = full();
    let src = many(&mut r, TextureUsage::RENDER);
    let dst = texture(
        &mut r,
        Format::Rgba8Unorm,
        2,
        ALL.difference(TextureUsage::RENDER),
    );
    r.resolve(&region(&src), &region(&dst), Format::Rgba8Unorm);
    refused(
        &r,
        "resolve",
        "texture",
        &dst,
        texture_flag(TextureUsage::RENDER),
    );

    // A draw's index binding and indirect arguments.
    let mut d = Drawing::new();
    let p = d.program("plain");
    d.spare = buffer(&mut d.r, 8, all.difference(BufferUsage::INDEX));
    let spare = d.spare;
    d.begin();
    d.draw_with(&p, None, Topology::TriangleList, false, |c, spare| {
        c.index = Some(IndexBinding {
            buffer: spare,
            offset: 0,
            format: IndexFormat::U16,
        });
        c.range = DrawRange::Indexed {
            first: 0,
            count: 3,
            base_vertex: 0,
            first_instance: 0,
            instances: 1,
        };
    });
    d.refused(&format!(
        "an index binding of buffer {} made without {}",
        n(&spare),
        buffer_flag(BufferUsage::INDEX)
    ));
    let mut d = Drawing::new();
    let p = d.program("plain");
    d.spare = buffer(&mut d.r, 32, all.difference(BufferUsage::INDIRECT));
    let spare = d.spare;
    d.begin();
    d.draw_with(&p, None, Topology::TriangleList, false, |c, spare| {
        c.range = DrawRange::Indirect {
            args: spare,
            offset: 0,
        }
    });
    d.refused(&format!(
        "indirect arguments of buffer {} made without {}",
        n(&spare),
        buffer_flag(BufferUsage::INDIRECT)
    ));
    // Indexed draws' arguments too, from a buffer whose index binding is taken.
    let mut d = Drawing::new();
    let p = d.program("plain");
    d.spare = buffer(&mut d.r, 32, all.difference(BufferUsage::INDIRECT));
    let spare = d.spare;
    d.begin();
    d.draw_with(&p, None, Topology::TriangleList, false, |c, spare| {
        c.index = Some(IndexBinding {
            buffer: spare,
            offset: 0,
            format: IndexFormat::U16,
        });
        c.range = DrawRange::IndexedIndirect {
            args: spare,
            offset: 0,
        }
    });
    d.refused(&format!(
        "indirect arguments of buffer {} made without {}",
        n(&spare),
        buffer_flag(BufferUsage::INDIRECT)
    ));
}

/// A call that moves no byte keeps the rules of one that does: each is refused in the same words inside a pass, for an
/// object destroyed, and for a buffer or texture made without the use the call has of it.
#[test]
fn a_call_of_nothing_keeps_the_rules_of_a_whole_one() {
    /// What a call takes on a side: a buffer, a texture, or nothing it reads.
    #[derive(Clone, Copy, PartialEq)]
    enum Side {
        Buffer,
        Texture,
        None,
    }
    fn bytes(buffer: &Id) -> CopyBufferTexture<'_, Recorder> {
        CopyBufferTexture {
            buffer,
            offset: 0,
            row_pitch: 256,
            rows_per_layer: 0,
        }
    }
    // Each on its source and destination, of `side` texels a side or `4 side` bytes, and whether a pass takes it.
    type Run = fn(&mut Recorder, [&Id; 2], u32);
    let calls: [(&str, [Side; 2], bool, Run); 7] = [
        (
            "copy_buffer",
            [Side::Buffer, Side::Buffer],
            false,
            |r, [s, d], side| r.copy_buffer(s, 0, d, 0, u64::from(4 * side)),
        ),
        (
            "copy_texture",
            [Side::Texture, Side::Texture],
            false,
            |r, [s, d], side| r.copy_texture(&region(s), &region(d), extent(side)),
        ),
        (
            "copy_buffer_to_texture",
            [Side::Buffer, Side::Texture],
            false,
            |r, [s, d], side| r.copy_buffer_to_texture(&bytes(s), &region(d), extent(side)),
        ),
        (
            "copy_texture_to_buffer",
            [Side::Texture, Side::Buffer],
            false,
            |r, [s, d], side| r.copy_texture_to_buffer(&region(s), &bytes(d), extent(side)),
        ),
        (
            "clear_buffer",
            [Side::None, Side::Buffer],
            false,
            |r, [_, d], side| r.clear_buffer(d, 0, u64::from(4 * side), &[0]),
        ),
        (
            "write_buffer",
            [Side::None, Side::Buffer],
            true,
            |r, [_, d], side| r.write_buffer(d, 0, &vec![0; 4 * side as usize], WriteMode::Ordered),
        ),
        (
            "write_texture",
            [Side::None, Side::Texture],
            true,
            |r, [_, d], side| {
                r.write_texture(&region(d), extent(side), &[0; 16], 8, 2, WriteMode::Ordered)
            },
        ),
    ];
    let make = |r: &mut Recorder, side, buffers, textures| match side {
        Side::Texture => texture(r, Format::Rgba8Unorm, 2, textures),
        _ => buffer(r, 1024, buffers),
    };
    for (name, kinds, in_pass, run) in calls {
        for side in [2, 0] {
            let mut d = Drawing::new();
            let [s, t] = kinds.map(|kind| make(&mut d.r, kind, COPIES, ALL));
            run(&mut d.r, [&s, &t], side);
            assert!(d.r.violations.is_empty(), "{name} of {side}");
            d.begin();
            run(&mut d.r, [&s, &t], side);
            let refused = (!in_pass).then(|| format!("{name} inside a pass"));
            assert_eq!(d.r.violations, Vec::from_iter(refused), "{name} of {side}");
            for (at, kind) in kinds.into_iter().enumerate() {
                let (uses, bits) = [
                    (BufferUsage::COPY_SRC, TextureUsage::COPY_SRC),
                    (BufferUsage::COPY_DST, TextureUsage::COPY_DST),
                ][at];
                let mut r = full();
                let mut both = kinds.map(|kind| make(&mut r, kind, COPIES, ALL));
                both[at] = make(&mut r, kind, COPIES - uses, ALL - bits);
                let lacking = both[at];
                run(&mut r, [&both[0], &both[1]], side);
                let refused = match kind {
                    Side::Buffer => Some(format!(
                        "{name} of buffer {} made without {uses:?}",
                        n(&lacking)
                    )),
                    Side::Texture => Some(format!(
                        "{name} of texture {} made without {bits:?}",
                        n(&lacking)
                    )),
                    Side::None => None,
                };
                assert_eq!(r.violations, Vec::from_iter(refused), "{name} of {side}");
                let mut r = full();
                let both = kinds.map(|kind| make(&mut r, kind, COPIES, ALL));
                r.destroy(match kind {
                    Side::Texture => Object::Texture(both[at]),
                    _ => Object::Buffer(both[at]),
                });
                run(&mut r, [&both[0], &both[1]], side);
                let gone = format!("object {} used after it was destroyed", n(&both[at]));
                let refused = (kind != Side::None).then_some(gone);
                assert_eq!(r.violations, Vec::from_iter(refused), "{name} of {side}");
            }
        }
    }
    // A texture whose format this back end does not copy out.
    for side in [2, 0] {
        let mut r = with_caps(|c| {
            c.formats.uses[Format::Rgba8Unorm as usize].remove(FormatUse::COPY_OUT);
        });
        let t = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
        let b = buffer(&mut r, 1024, COPIES);
        r.copy_texture_to_buffer(&region(&t), &bytes(&b), extent(side));
        let refused = "Rgba8Unorm copied out, which this back end does not declare";
        assert_eq!(r.violations, [refused], "of {side}");
    }
}

/// An indexed draw uses its index buffer, which then is no writable storage of its pass; a draw without indices uses none,
/// whatever its index binding names.
#[test]
fn a_draw_uses_the_indices_it_reads_alone() {
    let vertices = DrawRange::Vertices {
        first: 0,
        count: 3,
        first_instance: 0,
        instances: 1,
    };
    let indexed = DrawRange::Indexed {
        first: 0,
        count: 3,
        base_vertex: 0,
        first_instance: 0,
        instances: 1,
    };
    for (range, reads) in [(vertices, false), (indexed, true)] {
        let mut d = Drawing::new();
        let p = d.program("plain");
        let uses = BufferUsage::STORAGE | BufferUsage::INDEX | BufferUsage::COPY_DST;
        d.spare = buffer(&mut d.r, 32, uses);
        let spare = d.spare;
        let entry = BindingEntry {
            binding: 161,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::StorageBuffer {
                range: BufferRange {
                    buffer: &spare,
                    offset: 0,
                    size: 32,
                },
                writable: true,
            },
        };
        let set = d.r.create_binding_set(&[entry]).unwrap();
        d.begin();
        d.draw_with(&p, Some(&set), Topology::TriangleList, false, |c, spare| {
            c.index = Some(IndexBinding {
                buffer: spare,
                offset: 0,
                format: IndexFormat::U16,
            });
            c.range = range;
        });
        let refused = format!(
            "a pass uses buffer {} as writable storage and another way",
            n(&spare)
        );
        let refused = Vec::from_iter(reads.then_some(refused));
        assert_eq!(d.r.violations, refused, "indexed: {reads}");
    }
}

/// Indirect arguments are a use of their buffer in the pass's usage scope: a draw reading its
/// arguments from a buffer it binds as writable storage is refused, indexed or not (the indexed
/// draw's indices come from the vertex buffer, which reads them as another use of its own).
#[test]
fn indirect_arguments_share_the_pass_usage_scope() {
    for indexed in [false, true] {
        let mut d = Drawing::new();
        let p = d.program("plain");
        let vertices = buffer(
            &mut d.r,
            24,
            BufferUsage::VERTEX | BufferUsage::INDEX | BufferUsage::COPY_DST,
        );
        d.vertices = vertices;
        d.spare = buffer(
            &mut d.r,
            32,
            BufferUsage::STORAGE | BufferUsage::INDIRECT | BufferUsage::COPY_DST,
        );
        let spare = d.spare;
        let set =
            d.r.create_binding_set(&[BindingEntry {
                binding: 161,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::StorageBuffer {
                    range: BufferRange {
                        buffer: &spare,
                        offset: 0,
                        size: 32,
                    },
                    writable: true,
                },
            }])
            .unwrap();
        d.begin();
        d.draw_with(&p, Some(&set), Topology::TriangleList, false, |c, spare| {
            if indexed {
                let stream = c.vertex_buffers[0].as_ref().unwrap().buffer;
                c.index = Some(IndexBinding {
                    buffer: stream,
                    offset: 0,
                    format: IndexFormat::U16,
                });
                c.range = DrawRange::IndexedIndirect {
                    args: spare,
                    offset: 0,
                };
            } else {
                c.range = DrawRange::Indirect {
                    args: spare,
                    offset: 0,
                };
            }
        });
        d.refused(&format!(
            "a pass uses buffer {} as writable storage and another way",
            n(&spare)
        ));
    }
}

/// A copy may go between regions of one subresource that do not overlap (apart in columns, in rows,
/// or in slices of a 3D texture), and between layers or levels; regions that meet in all of them
/// overlap.
#[test]
fn texture_copies_within_one_texture_do_not_overlap() {
    let mut r = full();
    let flat = shaped(&mut r, TextureDimension::D2, 4, 2, 2);
    let volume = shaped(&mut r, TextureDimension::D3, 4, 4, 1);
    let at = |texture, x, y, z, layer, mip| TextureRegion {
        texture,
        mip,
        layer,
        origin: Origin { x, y, z },
        stencil: false,
    };
    let two = Extent {
        width: 2,
        height: 2,
        depth_or_layers: 1,
    };
    let deep = Extent {
        depth_or_layers: 2,
        ..two
    };
    let from = at(&flat, 0, 0, 0, 0, 0);
    r.copy_texture(&from, &at(&flat, 2, 2, 0, 0, 0), two);
    r.copy_texture(&from, &at(&flat, 2, 0, 0, 0, 0), two);
    r.copy_texture(&from, &at(&flat, 0, 2, 0, 0, 0), two);
    r.copy_texture(&from, &at(&flat, 0, 0, 0, 1, 0), two);
    r.copy_texture(&from, &at(&flat, 0, 0, 0, 0, 1), two);
    r.copy_texture(
        &at(&volume, 0, 0, 0, 0, 0),
        &at(&volume, 0, 0, 2, 0, 0),
        deep,
    );
    r.copy_texture(
        &at(&volume, 0, 0, 2, 0, 0),
        &at(&volume, 0, 0, 0, 0, 0),
        deep,
    );
    assert!(r.violations.is_empty());
    let overlap = "a copy between overlapping regions of one texture";
    r.copy_texture(&from, &at(&flat, 1, 1, 0, 0, 0), two);
    assert_eq!(r.violations, [overlap]);
    let mut r = full();
    let volume = shaped(&mut r, TextureDimension::D3, 4, 4, 1);
    r.copy_texture(
        &at(&volume, 0, 0, 0, 0, 0),
        &at(&volume, 0, 0, 1, 0, 0),
        deep,
    );
    assert_eq!(r.violations, [overlap]);
}

/// A resolve writes the level and layer its destination names, and no other.
///
/// A 2 by 2 texture of 4 samples cleared to white resolves into level 1, layer 1 of a 4 by 4
/// texture of 2 levels and 2 layers: that level's layer holds white, every other subresource
/// stays zero.
#[test]
fn a_resolve_writes_the_level_and_layer_it_names() {
    let mut r = full();
    let src = r
        .create_texture(&TextureDesc {
            samples: 4,
            usage: TextureUsage::RENDER,
            ..texture_desc(Format::Rgba8Unorm, 2)
        })
        .unwrap();
    let v = view(&mut r, &src, Format::Rgba8Unorm);
    let mut colors: [Option<ColorAttachment<'_, Recorder>>; MAX_COLOR_TARGETS] = Default::default();
    colors[0] = Some(ColorAttachment {
        view: &v,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear([1.0f32.to_bits(); 4]),
        store: StoreOp::Store,
    });
    r.begin_pass(&PassDesc {
        colors,
        depth: None,
        empty: None,
        occlusion: None,
    });
    r.end_pass();
    let dst = shaped(&mut r, TextureDimension::D2, 4, 2, 2);
    r.resolve(
        &region(&src),
        &TextureRegion {
            texture: &dst,
            mip: 1,
            layer: 1,
            origin: Origin::default(),
            stencil: false,
        },
        Format::Rgba8Unorm,
    );
    assert!(r.violations.is_empty(), "{:?}", r.violations);
    // Level 0's two layers of 16 texels, then level 1's two layers of 4.
    let mut want = vec![0u8; 2 * 64 + 16];
    want.extend([255u8; 16]);
    assert_eq!(texture_bytes(&r, dst).unwrap(), want);
}

#[test]
fn texture_copies_stay_in_one_typeless_group() {
    let mut r = full();
    let a = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    let b = texture(&mut r, Format::R32Float, 2, ALL);
    let c = texture(&mut r, Format::Rgba8Uint, 2, ALL);
    let d = texture(&mut r, Format::Depth32Float, 2, ALL);
    // The same bits seen differently copy.
    r.copy_texture(&region(&a), &region(&c), extent(2));
    r.copy_texture(&region(&b), &region(&d), extent(2));
    assert!(r.violations.is_empty());
    r.copy_texture(&region(&a), &region(&b), extent(2));
    assert_eq!(
        r.violations,
        ["copy between formats of different typeless groups"]
    );
}

#[test]
fn views_take_the_textures_format_or_its_twin() {
    let mut r = full();
    let t = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    let desc = TextureViewDesc {
        format: Format::Rgba8UnormSrgb,
        dimension: ViewDimension::D2,
        base_mip: 0,
        mip_count: 1,
        base_layer: 0,
        layer_count: 1,
        stencil: false,
    };
    // Without `reinterpret`, not even the twin.
    assert_eq!(
        r.create_view(&t, &desc),
        Err(GpuError::Invalid(
            "view format neither the texture's nor one of its size it may take"
        ))
    );
    assert_eq!(
        r.create_view(
            &t,
            &TextureViewDesc {
                format: Format::Rgba8Unorm,
                mip_count: 2,
                ..desc
            }
        ),
        Err(GpuError::Invalid("view range outside the texture"))
    );
    // Ranges whose ends pass the largest u32 are refused, not wrapped.
    for (base_mip, base_layer) in [(u32::MAX, 0), (0, u32::MAX)] {
        assert_eq!(
            r.create_view(
                &t,
                &TextureViewDesc {
                    format: Format::Rgba8Unorm,
                    base_mip,
                    base_layer,
                    ..desc
                }
            ),
            Err(GpuError::Invalid("view range outside the texture"))
        );
    }
}

/// A 2 by 2 `rgba8unorm` texture made to be viewed in other formats.
fn reinterpreting(r: &mut Recorder) -> Id {
    r.create_texture(&TextureDesc {
        dimension: TextureDimension::D2,
        format: Format::Rgba8Unorm,
        width: 2,
        height: 2,
        depth_or_layers: 1,
        mip_levels: 1,
        samples: 1,
        usage: ALL,
        cube: false,
        reinterpret: true,
    })
    .unwrap()
}

#[test]
fn views_in_other_formats_of_the_same_size_need_format_reinterpret() {
    let other = Err(GpuError::Invalid(
        "view format neither the texture's nor one of its size it may take",
    ));
    let desc = |format| TextureViewDesc {
        format,
        dimension: ViewDimension::D2,
        base_mip: 0,
        mip_count: 1,
        base_layer: 0,
        layer_count: 1,
        stencil: false,
    };
    let mut r = full();
    let t = reinterpreting(&mut r);
    assert!(r.create_view(&t, &desc(Format::Rgba8Uint)).is_ok());
    assert!(r.create_view(&t, &desc(Format::R32Float)).is_ok());
    // Not another size, nor a depth format of the same size.
    assert_eq!(r.create_view(&t, &desc(Format::R8Unorm)), other);
    assert_eq!(r.create_view(&t, &desc(Format::Depth32Float)), other);

    let mut r = with_caps(|c| c.features.remove(Features::FORMAT_REINTERPRET));
    let t = reinterpreting(&mut r);
    assert_eq!(
        r.create_view(&t, &desc(Format::R32Float)),
        Err(GpuError::Absent(Features::FORMAT_REINTERPRET))
    );
    // The sRGB twin needs no feature.
    assert!(r.create_view(&t, &desc(Format::Rgba8UnormSrgb)).is_ok());
}

/// A draw reads a texture through a view in another format by that format's meaning of the bytes.
#[test]
fn a_view_in_another_format_reads_the_bytes_as_that_format() {
    let mut d = Drawing::new();
    let t = reinterpreting(&mut d.r);
    let one = 1.0f32.to_le_bytes().repeat(4);
    d.r.write_texture(&region(&t), extent(2), &one, 8, 2, WriteMode::Ordered);
    let as_float = view(&mut d.r, &t, Format::R32Float);
    let set =
        d.r.create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&as_float),
        }])
        .unwrap();
    let p = d.program("loads");
    d.begin();
    d.draw(&p, Some(&set), Topology::TriangleList, false);
    d.r.end_pass();
    assert!(d.r.violations.is_empty());
    assert_eq!(
        texture_bytes(&d.r, d.target).unwrap(),
        [255, 0, 0, 255].repeat(4)
    );
}

/// Without `TEXTURE_VIEWS` a draw binds each texture through one mip range.
#[test]
fn a_draw_binds_a_texture_through_one_mip_range_without_texture_views() {
    for has in [true, false] {
        let mut d = Drawing::with_caps(|c| {
            if !has {
                c.features.remove(Features::TEXTURE_VIEWS);
            }
        });
        let t =
            d.r.create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format: Format::Rgba8Unorm,
                width: 4,
                height: 4,
                depth_or_layers: 1,
                mip_levels: 2,
                samples: 1,
                usage: ALL,
                cube: false,
                reinterpret: false,
            })
            .unwrap();
        let level = |r: &mut Recorder, base_mip| {
            let v = r
                .create_view(
                    &t,
                    &TextureViewDesc {
                        format: Format::Rgba8Unorm,
                        dimension: ViewDimension::D2,
                        base_mip,
                        mip_count: 1,
                        base_layer: 0,
                        layer_count: 1,
                        stencil: false,
                    },
                )
                .unwrap();
            r.create_binding_set(&[BindingEntry {
                binding: 32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&v),
            }])
            .unwrap()
        };
        let (first, again, second) = (level(&mut d.r, 0), level(&mut d.r, 0), level(&mut d.r, 1));
        let p = d.program("loads");
        d.begin();
        let sets = |a, b| [Some(a), Some(b), None, None];
        // One range through two views is one range.
        d.draw_sets(
            &p,
            sets(&first, &again),
            Topology::TriangleList,
            false,
            |_, _| {},
        );
        assert!(d.r.violations.is_empty());
        d.draw_sets(
            &p,
            sets(&first, &second),
            Topology::TriangleList,
            false,
            |_, _| {},
        );
        if has {
            assert!(d.r.violations.is_empty());
        } else {
            d.refused("one texture through two mip ranges without TEXTURE_VIEWS");
        }
    }
}

#[test]
fn writes_copies_and_clears_stay_inside_their_buffers() {
    let mut r = full();
    let b = buffer(&mut r, 16, COPIES);
    r.write_buffer(&b, 12, &[0; 8], WriteMode::Ordered);
    r.copy_buffer(&b, 0, &b, 4, 8);
    r.clear_buffer(&b, 0, 6, &[1, 2, 3, 4]);
    r.clear_buffer(&b, 0, 6, &[1, 2, 3]);
    assert_eq!(
        r.violations,
        [
            "write past the buffer's end",
            "copy between overlapping ranges of one buffer",
            "clear pattern of a size the interface does not take",
            "clear pattern of a size the interface does not take",
        ]
    );
}

#[test]
fn buffer_texture_copies_take_pitches_covering_the_region() {
    // A row of two texels is 8 bytes, and the region two rows: a pitch of 4 bytes, or of 1 row.
    for (row_pitch, rows_per_layer) in [(4, 2), (8, 1), (8, 2)] {
        let mut r = full();
        let b = buffer(&mut r, 256, COPIES);
        let t = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
        r.copy_texture_to_buffer(
            &region(&t),
            &CopyBufferTexture {
                buffer: &b,
                offset: 0,
                row_pitch,
                rows_per_layer,
            },
            extent(2),
        );
        let want: &[&str] = if (row_pitch, rows_per_layer) == (8, 2) {
            &[]
        } else {
            &["write or copy pitch smaller than the region"]
        };
        assert_eq!(r.violations, want, "{row_pitch} {rows_per_layer}");
    }
}

#[test]
fn buffer_texture_copies_take_offsets_and_pitches_of_whole_blocks() {
    // 4-byte blocks of rgba8unorm; of depth24plus-stencil8, 4 bytes of depth and 1 of stencil.
    let pitch = "a buffer-texture copy's row pitch is not a whole number of blocks";
    let offset = "a buffer-texture copy's offset is not a whole number of blocks";
    let cases: [(Format, bool, u64, u32, &[&str]); 8] = [
        (Format::Rgba8Unorm, false, 4, 12, &[]),
        (Format::Rgba8Unorm, false, 0, 9, &[pitch]),
        (Format::Rgba8Unorm, false, 2, 8, &[offset]),
        (Format::Depth24PlusStencil8, false, 4, 12, &[]),
        (Format::Depth24PlusStencil8, false, 0, 10, &[pitch]),
        (Format::Depth24PlusStencil8, false, 2, 8, &[offset]),
        (Format::Depth24PlusStencil8, true, 0, 3, &[]),
        (Format::Depth24PlusStencil8, true, 1, 2, &[]),
    ];
    for (format, stencil, at, row_pitch, want) in cases {
        for to_texture in [false, true] {
            let mut r = full();
            let b = buffer(&mut r, 64, COPIES);
            let t = texture(&mut r, format, 2, ALL);
            let side = CopyBufferTexture {
                buffer: &b,
                offset: at,
                row_pitch,
                rows_per_layer: 2,
            };
            let texels = TextureRegion {
                stencil,
                ..region(&t)
            };
            if to_texture {
                r.copy_buffer_to_texture(&side, &texels, extent(2));
            } else {
                r.copy_texture_to_buffer(&texels, &side, extent(2));
            }
            assert_eq!(
                r.violations, want,
                "{format:?} stencil {stencil} offset {at} pitch {row_pitch} to texture {to_texture}"
            );
        }
    }
}

#[test]
fn reads_back_stay_inside_their_buffers() {
    let mut r = full();
    let b = buffer(&mut r, 16, COPIES);
    let read = |r: &mut Recorder, offset, size| {
        r.read_back(&ReadSource::Buffer {
            buffer: &b,
            offset,
            size,
        })
    };
    assert!(read(&mut r, 8, 8).is_ok());
    assert!(r.violations.is_empty());
    assert!(read(&mut r, 12, 8).is_err());
    assert_eq!(r.violations, ["read back past the buffer's end"]);
}

#[test]
fn a_read_finishes_into_bytes_of_its_size() {
    let mut r = full();
    let b = buffer(&mut r, 8, COPIES);
    let rb = r
        .read_back(&ReadSource::Buffer {
            buffer: &b,
            offset: 0,
            size: 8,
        })
        .unwrap();
    r.wait_read(&rb);
    r.finish_read(rb, &mut [0; 4]);
    assert_eq!(
        r.violations,
        ["finish_read into 4 bytes of a 8-byte read back"]
    );
}

#[test]
fn no_overwrite_writes_touch_nothing_unfinished_reads() {
    let mut d = Drawing::new();
    let p = d.program("plain");
    d.begin();
    d.draw(&p, None, Topology::TriangleList, false);
    d.r.end_pass();
    let vertices = d.vertices;
    // The draw read bytes 0 to 24; past them a no-overwrite write is fine, and anywhere once the
    // caller waited for the work.
    let more = buffer(&mut d.r, 48, BufferUsage::VERTEX | BufferUsage::COPY_DST);
    d.r.write_buffer(&more, 0, &[0; 4], WriteMode::NoOverwrite);
    d.r.write_buffer(&vertices, 16, &[0; 4], WriteMode::NoOverwrite);
    d.refused(&format!(
        "a NoOverwrite write over bytes of buffer {} an unfinished command or an ordered write \
         touches",
        format!("{vertices:?}")
            .trim_start_matches("Id(")
            .trim_end_matches(')')
    ));
    let mut d = Drawing::new();
    let p = d.program("plain");
    d.begin();
    d.draw(&p, None, Topology::TriangleList, false);
    d.r.end_pass();
    let fence = d.r.submit();
    d.r.wait_fence(&fence);
    let vertices = d.vertices;
    d.r.write_buffer(&vertices, 16, &[0; 4], WriteMode::NoOverwrite);
    assert!(d.r.violations.is_empty());
    // An ordered write not yet waited for counts as unfinished too.
    d.r.write_buffer(&vertices, 0, &[0; 4], WriteMode::Ordered);
    d.r.write_buffer(&vertices, 2, &[0; 4], WriteMode::NoOverwrite);
    assert_eq!(d.r.violations.len(), 1);
}

#[test]
fn a_discard_write_gives_the_buffer_fresh_contents() {
    // After a discard, earlier commands keep the old bytes, so no-overwrite writes may follow over
    // the bytes they read; the bytes the discard did not write are undefined.
    let mut d = Drawing::new();
    let p = d.program("plain");
    d.begin();
    d.draw(&p, None, Topology::TriangleList, false);
    d.r.end_pass();
    let vertices = d.vertices;
    d.r.write_buffer(&vertices, 0, &[7; 4], WriteMode::Ordered);
    d.r.write_buffer(&vertices, 4, &[1; 4], WriteMode::Discard);
    d.r.write_buffer(&vertices, 0, &[2; 4], WriteMode::NoOverwrite);
    d.r.write_buffer(&vertices, 8, &[3; 8], WriteMode::NoOverwrite);
    assert!(d.r.violations.is_empty(), "{:?}", d.r.violations);
    let at: usize = n(&vertices).parse().unwrap();
    let got = contents(&d.r).0[at].clone().unwrap();
    assert_eq!(got[..16], [2, 2, 2, 2, 1, 1, 1, 1, 3, 3, 3, 3, 3, 3, 3, 3]);
    assert_eq!(
        got[16..],
        [0xcd; 8],
        "bytes no write since the discard made"
    );
    // A draw after the discard counts again.
    d.begin();
    d.draw(&p, None, Topology::TriangleList, false);
    d.r.end_pass();
    d.r.write_buffer(&vertices, 20, &[0; 4], WriteMode::NoOverwrite);
    assert_eq!(d.r.violations.len(), 1);
}

#[test]
fn a_discard_texture_write_gives_the_texture_fresh_contents() {
    // A 2 by 2 texture of two levels: a copy reads level 0, then a discard writes one texel of it.
    let mut r = full();
    let t = r
        .create_texture(&TextureDesc {
            mip_levels: 2,
            ..texture_desc(Format::Rgba8Unorm, 2)
        })
        .unwrap();
    let b = buffer(&mut r, 16, COPIES);
    let level = |mip| TextureRegion { mip, ..region(&t) };
    r.write_texture(&level(0), extent(2), &[9; 16], 8, 2, WriteMode::Ordered);
    r.write_texture(&level(1), extent(1), &[8; 4], 4, 1, WriteMode::Ordered);
    let side = CopyBufferTexture {
        buffer: &b,
        offset: 0,
        row_pitch: 8,
        rows_per_layer: 2,
    };
    r.copy_texture_to_buffer(&level(0), &side, extent(2));
    let corner = TextureRegion {
        origin: Origin { x: 1, y: 1, z: 0 },
        ..region(&t)
    };
    r.write_texture(&corner, extent(1), &[1; 4], 4, 1, WriteMode::Discard);
    // Nothing earlier uses the fresh texture, so no-overwrite writes may follow over the copy's texels.
    r.write_texture(
        &region(&t),
        extent(1),
        &[2; 4],
        4,
        1,
        WriteMode::NoOverwrite,
    );
    assert!(r.violations.is_empty(), "{:?}", r.violations);
    let (objects, _) = contents(&r);
    let mut want = [0xcd; 20];
    want[..4].copy_from_slice(&[2; 4]);
    want[12..16].copy_from_slice(&[1; 4]);
    assert_eq!(
        objects[n(&t).parse::<usize>().unwrap()].as_deref(),
        Some(&want[..])
    );
    assert_eq!(
        objects[n(&b).parse::<usize>().unwrap()].as_deref(),
        Some(&[9; 16][..]),
        "the copy recorded before the discard"
    );
}

/// A draw uses every level and layer of a view it reads: after a draw reading a view of two levels
/// (and, of an array, two levels and two layers), a no-overwrite write into the view's first and
/// into its last subresource is refused until the work is waited for.
#[test]
fn a_draw_uses_every_level_and_layer_of_a_view_it_reads() {
    for (program, layers, dimension, binding) in [
        ("loads", 1, ViewDimension::D2, 32),
        ("loads_layer", 2, ViewDimension::D2Array, 35),
    ] {
        for (mip, layer) in [(0, 0), (1, layers - 1)] {
            let mut d = Drawing::new();
            let p = d.program(program);
            let t =
                d.r.create_texture(&TextureDesc {
                    mip_levels: 2,
                    depth_or_layers: layers,
                    ..texture_desc(Format::Rgba8Unorm, 4)
                })
                .unwrap();
            let v =
                d.r.create_view(
                    &t,
                    &TextureViewDesc {
                        format: Format::Rgba8Unorm,
                        dimension,
                        base_mip: 0,
                        mip_count: 2,
                        base_layer: 0,
                        layer_count: layers,
                        stencil: false,
                    },
                )
                .unwrap();
            let set =
                d.r.create_binding_set(&[BindingEntry {
                    binding,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Texture(&v),
                }])
                .unwrap();
            d.begin();
            d.draw(&p, Some(&set), Topology::TriangleList, false);
            d.r.end_pass();
            assert!(d.r.violations.is_empty(), "{:?}", d.r.violations);
            let at = TextureRegion {
                mip,
                layer,
                ..region(&t)
            };
            d.r.write_texture(&at, extent(1), &[2; 4], 4, 1, WriteMode::NoOverwrite);
            assert_eq!(
                d.r.violations,
                [format!(
                    "a NoOverwrite write over texels of texture {} an unfinished command or an ordered write touches",
                    n(&t)
                )],
                "{program}: level {mip}, layer {layer}"
            );
        }
    }
}

/// The subresources of a view of level 1 and layer 1 of a 2D array of three levels and three
/// layers: the view and its neighbours, each (level, layer).
const VIEWED: (u32, u32) = (1, 1);
const BESIDE: [(u32, u32); 4] = [(0, 1), (2, 1), (1, 0), (1, 2)];

/// A texture of three levels and three layers, with a view of level 1 and layer 1 bound for
/// reading at binding 35.
fn three_by_three(d: &mut Drawing) -> (Id, Id) {
    let t =
        d.r.create_texture(&TextureDesc {
            mip_levels: 3,
            depth_or_layers: 3,
            ..texture_desc(Format::Rgba8Unorm, 4)
        })
        .unwrap();
    let v =
        d.r.create_view(
            &t,
            &TextureViewDesc {
                format: Format::Rgba8Unorm,
                dimension: ViewDimension::D2Array,
                base_mip: VIEWED.0,
                mip_count: 1,
                base_layer: VIEWED.1,
                layer_count: 1,
                stencil: false,
            },
        )
        .unwrap();
    let set =
        d.r.create_binding_set(&[BindingEntry {
            binding: 35,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&v),
        }])
        .unwrap();
    (t, set)
}

/// A draw reads only the level and layer of its view (level 1 and layer 1 of three each): with
/// that subresource attached the draw is refused; with a neighbouring level or layer attached
/// (levels 0 and 2 of layer 1, layers 0 and 2 of level 1) it is drawn.
#[test]
fn a_draw_reads_only_the_level_and_layer_of_its_view() {
    for (written, refused) in [(VIEWED, true)]
        .into_iter()
        .chain(BESIDE.map(|at| (at, false)))
    {
        let mut d = Drawing::new();
        let p = d.program("loads_layer");
        let (t, set) = three_by_three(&mut d);
        let target =
            d.r.create_view(
                &t,
                &TextureViewDesc {
                    format: Format::Rgba8Unorm,
                    dimension: ViewDimension::D2,
                    base_mip: written.0,
                    mip_count: 1,
                    base_layer: written.1,
                    layer_count: 1,
                    stencil: false,
                },
            )
            .unwrap();
        let mut pass = PassDesc {
            colors: Default::default(),
            depth: None,
            empty: None,
            occlusion: None,
        };
        pass.colors[0] = Some(ColorAttachment {
            view: &target,
            depth_slice: 0,
            resolve: None,
            load: LoadOp::Load,
            store: StoreOp::Store,
        });
        d.r.begin_pass(&pass);
        d.draw(&p, Some(&set), Topology::TriangleList, false);
        if refused {
            d.refused("a subresource bound for reading while it is a written attachment");
        } else {
            d.r.end_pass();
            assert!(
                d.r.violations.is_empty(),
                "{written:?}: {:?}",
                d.r.violations
            );
        }
    }
}

/// A draw uses only the level and layer of the view it reads (level 1 and layer 1 of three each):
/// after the draw, a no-overwrite write into that subresource is refused until the work is waited
/// for, and one into a neighbouring level or layer is not.
#[test]
fn a_draw_uses_only_the_level_and_layer_of_the_view_it_reads() {
    for (written, refused) in [(VIEWED, true)]
        .into_iter()
        .chain(BESIDE.map(|at| (at, false)))
    {
        let mut d = Drawing::new();
        let p = d.program("loads_layer");
        let (t, set) = three_by_three(&mut d);
        d.begin();
        d.draw(&p, Some(&set), Topology::TriangleList, false);
        d.r.end_pass();
        assert!(d.r.violations.is_empty(), "{:?}", d.r.violations);
        let at = TextureRegion {
            mip: written.0,
            layer: written.1,
            ..region(&t)
        };
        d.r.write_texture(&at, extent(1), &[2; 4], 4, 1, WriteMode::NoOverwrite);
        let want: Vec<String> = if refused {
            vec![format!(
                "a NoOverwrite write over texels of texture {} an unfinished command or an ordered write touches",
                n(&t)
            )]
        } else {
            Vec::new()
        };
        assert_eq!(d.r.violations, want, "{written:?}");
    }
}

/// A pass uses its resolve targets and its depth attachment until the work is waited for: after a
/// pass resolving a four-sample target into a texture, and after one with a `depth32float`
/// attachment, a no-overwrite write into that texture is refused.
#[test]
fn a_pass_uses_its_resolve_target_and_depth_attachment() {
    for depth in [false, true] {
        let mut r = full();
        let colour = r
            .create_texture(&TextureDesc {
                samples: if depth { 1 } else { 4 },
                usage: TextureUsage::RENDER,
                ..texture_desc(Format::Rgba8Unorm, 2)
            })
            .unwrap();
        let colour_view = view(&mut r, &colour, Format::Rgba8Unorm);
        let format = if depth {
            Format::Depth32Float
        } else {
            Format::Rgba8Unorm
        };
        let t = texture(&mut r, format, 2, ALL);
        let t_view = view(&mut r, &t, format);
        let mut pass = PassDesc {
            colors: Default::default(),
            depth: depth.then_some(DepthAttachment {
                view: &t_view,
                depth: Some(AspectOps {
                    load: LoadOp::Load,
                    store: StoreOp::Store,
                    read_only: false,
                }),
                stencil: None,
            }),
            empty: None,
            occlusion: None,
        };
        pass.colors[0] = Some(ColorAttachment {
            view: &colour_view,
            depth_slice: 0,
            resolve: (!depth).then_some(&t_view),
            load: LoadOp::Load,
            store: StoreOp::Store,
        });
        r.begin_pass(&pass);
        r.end_pass();
        assert!(r.violations.is_empty(), "{:?}", r.violations);
        r.write_texture(
            &region(&t),
            extent(1),
            &[2; 4],
            4,
            1,
            WriteMode::NoOverwrite,
        );
        assert_eq!(
            r.violations,
            [format!(
                "a NoOverwrite write over texels of texture {} an unfinished command or an ordered write touches",
                n(&t)
            )],
            "depth {depth}"
        );
    }
}

#[test]
fn a_no_overwrite_texture_write_keeps_off_texels_in_use() {
    let refusal = |t: &Id| {
        format!(
            "a NoOverwrite write over texels of texture {} an unfinished command or an ordered write touches",
            n(t)
        )
    };
    fn at(t: &Id, x: u32, y: u32) -> TextureRegion<'_, Recorder> {
        TextureRegion {
            origin: Origin { x, y, z: 0 },
            ..region(t)
        }
    }
    let one = extent(1);
    // An ordered write not waited for, then texels beside it and over it.
    let mut r = full();
    let t = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    r.write_texture(&at(&t, 0, 0), one, &[1; 4], 4, 1, WriteMode::Ordered);
    r.write_texture(&at(&t, 1, 0), one, &[2; 4], 4, 1, WriteMode::NoOverwrite);
    r.write_texture(&at(&t, 0, 1), one, &[2; 4], 4, 1, WriteMode::NoOverwrite);
    assert!(r.violations.is_empty(), "{:?}", r.violations);
    r.write_texture(&at(&t, 0, 0), one, &[2; 4], 4, 1, WriteMode::NoOverwrite);
    assert_eq!(r.violations, [refusal(&t)]);
    // Each command that reads or writes texel (1, 1), then writes beside it and over it; and over
    // it after a wait.
    type Use = fn(&mut Recorder, &Id, &Id, &Id);
    let uses: [(&str, Use); 5] = [
        ("copy_texture_to_buffer", |r, t, _, b| {
            r.copy_texture_to_buffer(
                &TextureRegion {
                    origin: Origin { x: 1, y: 1, z: 0 },
                    ..region(t)
                },
                &CopyBufferTexture {
                    buffer: b,
                    offset: 0,
                    row_pitch: 4,
                    rows_per_layer: 1,
                },
                extent(1),
            )
        }),
        ("copy_buffer_to_texture", |r, t, _, b| {
            r.copy_buffer_to_texture(
                &CopyBufferTexture {
                    buffer: b,
                    offset: 0,
                    row_pitch: 4,
                    rows_per_layer: 1,
                },
                &TextureRegion {
                    origin: Origin { x: 1, y: 1, z: 0 },
                    ..region(t)
                },
                extent(1),
            )
        }),
        ("copy_texture from", |r, t, other, _| {
            r.copy_texture(
                &TextureRegion {
                    origin: Origin { x: 1, y: 1, z: 0 },
                    ..region(t)
                },
                &region(other),
                extent(1),
            )
        }),
        ("copy_texture to", |r, t, other, _| {
            r.copy_texture(
                &region(other),
                &TextureRegion {
                    origin: Origin { x: 1, y: 1, z: 0 },
                    ..region(t)
                },
                extent(1),
            )
        }),
        ("read_back", |r, t, _, _| {
            r.read_back(&ReadSource::Texture {
                region: TextureRegion {
                    origin: Origin { x: 1, y: 1, z: 0 },
                    ..region(t)
                },
                extent: extent(1),
            })
            .unwrap();
        }),
    ];
    for (name, use_texels) in uses {
        for wait in [false, true] {
            let mut r = full();
            let t = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
            let other = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
            let b = buffer(&mut r, 64, COPIES);
            use_texels(&mut r, &t, &other, &b);
            if wait {
                let done = r.submit();
                r.wait_fence(&done);
            }
            r.write_texture(&at(&t, 0, 1), one, &[2; 4], 4, 1, WriteMode::NoOverwrite);
            assert!(r.violations.is_empty(), "{name}: {:?}", r.violations);
            r.write_texture(&at(&t, 1, 1), one, &[2; 4], 4, 1, WriteMode::NoOverwrite);
            let want = if wait { vec![] } else { vec![refusal(&t)] };
            assert_eq!(r.violations, want, "{name}, waited {wait}");
        }
    }
    // A resolve writes all of its destination.
    let mut r = full();
    let t = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    let ms = r
        .create_texture(&TextureDesc {
            samples: 4,
            usage: TextureUsage::RENDER,
            ..texture_desc(Format::Rgba8Unorm, 2)
        })
        .unwrap();
    r.resolve(&region(&ms), &region(&t), Format::Rgba8Unorm);
    r.write_texture(&at(&t, 1, 1), one, &[2; 4], 4, 1, WriteMode::NoOverwrite);
    assert_eq!(r.violations, [refusal(&t)]);
    // A pass attaching slice 1 of level 1 (2 by 2 by 2) of a 3D texture uses that slice alone.
    let mut r = full();
    let t = shaped(&mut r, TextureDimension::D3, 4, 4, 2);
    let level = view_of(&mut r, &t, ViewDimension::D3, (1, 1), (0, 1));
    r.begin_pass(&pass_of([ColorAttachment {
        depth_slice: 1,
        ..color(&level)
    }]));
    r.end_pass();
    let slice = |z| TextureRegion {
        mip: 1,
        origin: Origin { x: 0, y: 0, z },
        ..region(&t)
    };
    r.write_texture(&slice(0), extent(2), &[2; 16], 8, 2, WriteMode::NoOverwrite);
    assert!(r.violations.is_empty(), "{:?}", r.violations);
    r.write_texture(&slice(1), extent(2), &[2; 16], 8, 2, WriteMode::NoOverwrite);
    assert_eq!(r.violations, [refusal(&t)]);
    // A draw sampling the texture, and a pass attaching it, use all its texels.
    let mut d = Drawing::new();
    let sampled = texture(&mut d.r, Format::Rgba8Unorm, 2, ALL);
    let sampled_view = view(&mut d.r, &sampled, Format::Rgba8Unorm);
    let set =
        d.r.create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&sampled_view),
        }])
        .unwrap();
    let p = d.program("loads");
    d.begin();
    d.draw(&p, Some(&set), Topology::TriangleList, false);
    d.r.end_pass();
    let target = d.target;
    for t in [&sampled, &target] {
        d.r.write_texture(&at(t, 1, 1), one, &[2; 4], 4, 1, WriteMode::NoOverwrite);
    }
    assert_eq!(d.r.violations, [refusal(&sampled), refusal(&target)]);
}

#[test]
fn work_recorded_before_a_destroy_still_sees_the_object() {
    let mut r = full();
    let a = buffer(&mut r, 4, COPIES);
    let b = buffer(&mut r, 4, COPIES);
    r.write_buffer(&a, 0, &[1, 2, 3, 4], WriteMode::Discard);
    r.copy_buffer(&a, 0, &b, 0, 4);
    r.destroy(Object::Buffer(a));
    let mut got = [0; 4];
    r.read_back_now(
        &ReadSource::Buffer {
            buffer: &b,
            offset: 0,
            size: 4,
        },
        &mut got,
    )
    .unwrap();
    assert_eq!(got, [1, 2, 3, 4]);
    assert!(r.violations.is_empty());
}

#[test]
fn storage_writes_come_from_fragment_programs_only() {
    let mut r = full();
    let b = buffer(&mut r, 16, BufferUsage::STORAGE);
    let entry = [BindingEntry {
        binding: 160,
        stages: StageSet::VERTEX | StageSet::FRAGMENT,
        resource: BindingResource::StorageBuffer {
            range: BufferRange {
                buffer: &b,
                offset: 0,
                size: 16,
            },
            writable: true,
        },
    }];
    assert_eq!(
        r.create_binding_set(&entry),
        Err(GpuError::Absent(Features::VERTEX_STORAGE_WRITE))
    );
}

#[test]
fn present_needs_the_current_texture() {
    let mut r = full();
    let s = r.create_surface(1).unwrap();
    r.configure_surface(&s, Format::Rgba8Unorm, 2, 2, true)
        .unwrap();
    assert!(r.present(&s).is_err());
    assert_eq!(r.violations, ["present without a current texture"]);
}

fn multisampled(r: &mut Recorder, format: Format, size: u32) -> Result<Id, GpuError> {
    r.create_texture(&TextureDesc {
        dimension: TextureDimension::D2,
        format,
        width: size,
        height: size,
        depth_or_layers: 1,
        mip_levels: 1,
        samples: 4,
        usage: TextureUsage::RENDER
            | TextureUsage::SAMPLE
            | TextureUsage::COPY_SRC
            | TextureUsage::COPY_DST,
        cube: false,
        reinterpret: false,
    })
}

#[test]
fn a_multisampled_texture_is_2d_with_one_level_and_layer_and_no_storage() {
    let mut r = full();
    assert!(multisampled(&mut r, Format::Rgba8Unorm, 2).is_ok());
    let desc = TextureDesc {
        dimension: TextureDimension::D2,
        format: Format::Rgba8Unorm,
        width: 2,
        height: 2,
        depth_or_layers: 1,
        mip_levels: 1,
        samples: 4,
        usage: TextureUsage::RENDER,
        cube: false,
        reinterpret: false,
    };
    for broken in [
        TextureDesc {
            depth_or_layers: 2,
            ..desc
        },
        TextureDesc {
            mip_levels: 2,
            ..desc
        },
        TextureDesc {
            dimension: TextureDimension::D3,
            ..desc
        },
        TextureDesc {
            usage: TextureUsage::RENDER | TextureUsage::STORAGE,
            ..desc
        },
    ] {
        assert_eq!(
            r.create_texture(&broken),
            Err(GpuError::Invalid(
                "a multisampled texture that is not 2D with one level and one layer, or is storage"
            )),
            "{broken:?}"
        );
    }
    // A count the format does not take.
    assert_eq!(
        r.create_texture(&TextureDesc { samples: 2, ..desc }),
        Err(GpuError::Invalid(
            "texture sample count the format does not take"
        ))
    );
}

/// A call moving bytes of a multisampled texture (given with another, a single-sampled texture and a
/// buffer).
type MovesBytes = fn(&mut Recorder, &Id, &Id, &Id, &Id);

/// A call breaking a rule on a fresh recorder.
type Breaks = fn(&mut Recorder);

#[test]
fn a_multisampled_textures_bytes_move_by_draws_resolves_and_whole_copies() {
    let moved =
        "a multisampled texture's bytes moved other than by a draw, a resolve or a whole copy";
    let not_whole = "a multisampled copy that is not of whole subresources of one sample count";
    let broken: [(&str, MovesBytes); 5] = [
        (moved, |r, ms, _, _, _| {
            r.write_texture(&region(ms), extent(2), &[0; 16], 8, 2, WriteMode::Ordered)
        }),
        (moved, |r, ms, _, _, b| {
            let dst = CopyBufferTexture {
                buffer: b,
                offset: 0,
                row_pitch: 8,
                rows_per_layer: 2,
            };
            r.copy_texture_to_buffer(&region(ms), &dst, extent(2))
        }),
        (moved, |r, ms, _, _, _| {
            let _ = r.read_back(&ReadSource::Texture {
                region: region(ms),
                extent: extent(2),
            });
        }),
        (not_whole, |r, ms, other, _, _| {
            r.copy_texture(&region(ms), &region(other), extent(1))
        }),
        (not_whole, |r, ms, _, single, _| {
            r.copy_texture(&region(ms), &region(single), extent(2))
        }),
    ];
    for (violation, f) in broken {
        let mut r = full();
        let ms = multisampled(&mut r, Format::Rgba8Unorm, 2).unwrap();
        let other = multisampled(&mut r, Format::Rgba8Unorm, 2).unwrap();
        let single = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
        let b = buffer(&mut r, 64, COPIES);
        f(&mut r, &ms, &other, &single, &b);
        assert_eq!(r.violations, [violation]);
    }
    // Whole on one side only: all of a 2 by 2 into part of a 4 by 4, and part of the 4 by 4 into
    // all of the 2 by 2.
    for small_to_large in [true, false] {
        let mut r = full();
        let small = multisampled(&mut r, Format::Rgba8Unorm, 2).unwrap();
        let large = multisampled(&mut r, Format::Rgba8Unorm, 4).unwrap();
        let (src, dst) = if small_to_large {
            (&small, &large)
        } else {
            (&large, &small)
        };
        r.copy_texture(&region(src), &region(dst), extent(2));
        assert_eq!(r.violations, [not_whole], "{small_to_large}");
    }
    // A whole copy between equal sample counts is one of the ways.
    let mut r = full();
    let ms = multisampled(&mut r, Format::Rgba8Unorm, 2).unwrap();
    let other = multisampled(&mut r, Format::Rgba8Unorm, 2).unwrap();
    r.copy_texture(&region(&ms), &region(&other), extent(2));
    assert!(r.violations.is_empty());
}

#[test]
fn attachments_share_one_sample_count() {
    let mut r = full();
    let ms = multisampled(&mut r, Format::Rgba8Unorm, 2).unwrap();
    let ms = view(&mut r, &ms, Format::Rgba8Unorm);
    let single = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    let single = view(&mut r, &single, Format::Rgba8Unorm);
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    for (i, v) in [&ms, &single].into_iter().enumerate() {
        pass.colors[i] = Some(ColorAttachment {
            view: v,
            depth_slice: 0,
            resolve: None,
            load: LoadOp::Load,
            store: StoreOp::Store,
        });
    }
    r.begin_pass(&pass);
    assert_eq!(r.violations, ["attachments of different sample counts"]);

    // The depth attachment too.
    let mut r = full();
    let ms = multisampled(&mut r, Format::Depth32Float, 2).unwrap();
    let ms = view(&mut r, &ms, Format::Depth32Float);
    let single = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    let single = view(&mut r, &single, Format::Rgba8Unorm);
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: Some(DepthAttachment {
            view: &ms,
            depth: Some(AspectOps {
                load: LoadOp::Load,
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: None,
        }),
        empty: None,
        occlusion: None,
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &single,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Load,
        store: StoreOp::Store,
    });
    r.begin_pass(&pass);
    assert_eq!(r.violations, ["attachments of different sample counts"]);
}

/// A resolve, at a pass's end or by `resolve`, goes from a multisampled subresource into a
/// single-sampled one of its size and format (or the twin, for `resolve`), of a format that averages.
#[test]
fn resolves_go_from_many_samples_to_one_of_an_averaging_format() {
    fn pass_resolving(r: &mut Recorder, from: &Id, to: &Id) {
        let mut pass = PassDesc {
            colors: Default::default(),
            depth: None,
            empty: None,
            occlusion: None,
        };
        pass.colors[0] = Some(ColorAttachment {
            view: from,
            depth_slice: 0,
            resolve: Some(to),
            load: LoadOp::Load,
            store: StoreOp::Discard,
        });
        r.begin_pass(&pass);
    }
    let cases: [(&str, Breaks); 8] = [
        (
            "a resolve from a single-sampled attachment or into a multisampled one",
            |r| {
                let a = texture(r, Format::Rgba8Unorm, 2, ALL);
                let a = view(r, &a, Format::Rgba8Unorm);
                let b = texture(r, Format::Rgba8Unorm, 2, ALL);
                let b = view(r, &b, Format::Rgba8Unorm);
                pass_resolving(r, &a, &b);
            },
        ),
        (
            "a resolve from a single-sampled attachment or into a multisampled one",
            |r| {
                let a = multisampled(r, Format::Rgba8Unorm, 2).unwrap();
                let a = view(r, &a, Format::Rgba8Unorm);
                let b = multisampled(r, Format::Rgba8Unorm, 2).unwrap();
                let b = view(r, &b, Format::Rgba8Unorm);
                pass_resolving(r, &a, &b);
            },
        ),
        // The destination outside the source's format and its twin, with the format named the
        // source's.
        (
            "a resolve between formats other than one format and its sRGB twin",
            |r| {
                let a = multisampled(r, Format::Rgba8Unorm, 2).unwrap();
                let b = texture(r, Format::Bgra8Unorm, 2, ALL);
                r.resolve(&region(&a), &region(&b), Format::Rgba8Unorm);
            },
        ),
        (
            "a resolve target of another format than its attachment",
            |r| {
                let a = multisampled(r, Format::Rgba8Unorm, 2).unwrap();
                let a = view(r, &a, Format::Rgba8Unorm);
                let b = texture(r, Format::Bgra8Unorm, 2, ALL);
                let b = view(r, &b, Format::Bgra8Unorm);
                pass_resolving(r, &a, &b);
            },
        ),
        ("a resolve of a format that cannot be averaged", |r| {
            let a = multisampled(r, Format::Rgba8Uint, 2).unwrap();
            let a = view(r, &a, Format::Rgba8Uint);
            let b = texture(r, Format::Rgba8Uint, 2, ALL);
            let b = view(r, &b, Format::Rgba8Uint);
            pass_resolving(r, &a, &b);
        }),
        ("attachments of different sizes", |r| {
            let a = multisampled(r, Format::Rgba8Unorm, 2).unwrap();
            let a = view(r, &a, Format::Rgba8Unorm);
            let b = texture(r, Format::Rgba8Unorm, 4, ALL);
            let b = view(r, &b, Format::Rgba8Unorm);
            pass_resolving(r, &a, &b);
        }),
        ("a resolve between subresources of different sizes", |r| {
            let a = multisampled(r, Format::Rgba8Unorm, 2).unwrap();
            let b = texture(r, Format::Rgba8Unorm, 4, ALL);
            r.resolve(&region(&a), &region(&b), Format::Rgba8Unorm);
        }),
        (
            "a resolve between formats other than one format and its sRGB twin",
            |r| {
                let a = multisampled(r, Format::Rgba8Unorm, 2).unwrap();
                let b = texture(r, Format::Rgba8Unorm, 2, ALL);
                r.resolve(&region(&a), &region(&b), Format::Bgra8Unorm);
            },
        ),
    ];
    for (violation, f) in cases {
        let mut r = full();
        f(&mut r);
        assert_eq!(r.violations, [violation]);
    }
    // `resolve` from one sample, or into many.
    for samples in [(1, 1), (4, 4)] {
        let mut r = full();
        let mut make = |n| {
            if n > 1 {
                multisampled(&mut r, Format::Rgba8Unorm, 2).unwrap()
            } else {
                texture(&mut r, Format::Rgba8Unorm, 2, ALL)
            }
        };
        let (a, b) = (make(samples.0), make(samples.1));
        r.resolve(&region(&a), &region(&b), Format::Rgba8Unorm);
        assert_eq!(
            r.violations,
            ["a resolve from a single-sampled texture or into a multisampled one"]
        );
    }
    // `resolve` is of whole levels: neither region starts further right or down.
    for (n, side) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        let mut r = full();
        let a = multisampled(&mut r, Format::Rgba8Unorm, 2).unwrap();
        let b = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
        let mut regions = [region(&a), region(&b)];
        match side {
            0 => regions[n].origin.x = 1,
            _ => regions[n].origin.y = 1,
        }
        r.resolve(&regions[0], &regions[1], Format::Rgba8Unorm);
        assert_eq!(
            r.violations,
            ["a resolve of a part of a level"],
            "{n}, {side}"
        );
    }
    // `resolve` into level 1 of a 4 by 4 texture of two layers and two levels fits; past its levels
    // (level 2 of an 8 by 8 one, whose size would fit) or layers, or from a region other than the
    // source's one level and layer, it does not.
    let at = [
        ([0, 0, 1, 1], 4, true),
        ([0, 0, 2, 0], 8, false),
        ([0, 0, 1, 2], 4, false),
        ([1, 0, 1, 0], 4, false),
        ([0, 1, 1, 0], 4, false),
    ];
    for ([src_mip, src_layer, mip, layer], size, fits) in at {
        let mut r = full();
        let a = multisampled(&mut r, Format::Rgba8Unorm, 2).unwrap();
        let b = shaped(&mut r, TextureDimension::D2, size, 2, 2);
        let src = TextureRegion {
            mip: src_mip,
            layer: src_layer,
            ..region(&a)
        };
        let dst = TextureRegion {
            mip,
            layer,
            ..region(&b)
        };
        r.resolve(&src, &dst, Format::Rgba8Unorm);
        let want: &[&str] = if fits {
            &[]
        } else {
            &["a resolve between subresources of different sizes"]
        };
        assert_eq!(r.violations, want, "{src_mip} {src_layer} {mip} {layer}");
    }
}

/// A blend block where every target writes everything, blended as `blend` says.
fn blend_desc(blend: Option<(BlendComponent, BlendComponent)>) -> BlendDesc {
    BlendDesc {
        targets: [RenderTargetBlend {
            blend,
            writes: ColorWrites::all(),
        }; MAX_COLOR_TARGETS],
        same_for_all: true,
        alpha_to_coverage: false,
        logic_op: None,
    }
}

fn component(src: BlendFactor, dst: BlendFactor) -> BlendComponent {
    BlendComponent {
        src,
        dst,
        op: BlendOp::Add,
    }
}

#[test]
fn blocks_differ_per_target_only_with_independent_blend() {
    let mut r = with_caps(|c| c.features.remove(Features::INDEPENDENT_BLEND));
    let mut desc = blend_desc(None);
    assert!(r.create_blend(&desc).is_ok());
    desc.same_for_all = false;
    assert_eq!(
        r.create_blend(&desc),
        Err(GpuError::Absent(Features::INDEPENDENT_BLEND))
    );
    assert!(full().create_blend(&desc).is_ok());
}

#[test]
fn the_constant_alpha_factors_need_blend_constant_alpha() {
    // Each factor alone, as a source and as a destination.
    let add = component(BlendFactor::One, BlendFactor::Zero);
    for factor in [
        BlendFactor::ConstantAlpha,
        BlendFactor::OneMinusConstantAlpha,
    ] {
        for color in [
            component(factor, BlendFactor::One),
            component(BlendFactor::One, factor),
        ] {
            let mut r = with_caps(|c| c.features.remove(Features::BLEND_CONSTANT_ALPHA));
            let desc = blend_desc(Some((color, add)));
            assert_eq!(
                r.create_blend(&desc),
                Err(GpuError::Absent(Features::BLEND_CONSTANT_ALPHA)),
                "{factor:?}"
            );
            assert!(full().create_blend(&desc).is_ok(), "{factor:?}");
        }
    }
}

/// Each factor of the second source needs DUAL_SOURCE_BLEND, which the recording back end lacks.
#[test]
fn each_second_source_factor_needs_dual_source_blend() {
    let add = component(BlendFactor::One, BlendFactor::Zero);
    for factor in [
        BlendFactor::Src1,
        BlendFactor::OneMinusSrc1,
        BlendFactor::Src1Alpha,
        BlendFactor::OneMinusSrc1Alpha,
    ] {
        let desc = blend_desc(Some((add, component(BlendFactor::One, factor))));
        assert_eq!(
            full().create_blend(&desc),
            Err(GpuError::Absent(Features::DUAL_SOURCE_BLEND)),
            "{factor:?}"
        );
    }
    assert!(full().create_blend(&blend_desc(Some((add, add)))).is_ok());
}

#[test]
fn stencil_masks_differ_per_face_only_with_stencil_per_face() {
    let mut r = full();
    assert!(!r.caps().features.contains(Features::STENCIL_PER_FACE));
    let mut desc = DepthStencilDesc {
        depth_compare: None,
        depth_write: false,
        stencil: None,
        stencil_read_mask: [0xff, 0x0f],
        stencil_write_mask: [0xff; 2],
        depth_bounds: None,
    };
    let absent = Err(GpuError::Absent(Features::STENCIL_PER_FACE));
    assert_eq!(r.create_depth_stencil(&desc), absent);
    desc.stencil_read_mask = [0xff; 2];
    desc.stencil_write_mask = [0x01, 0x02];
    assert_eq!(r.create_depth_stencil(&desc), absent);
    // With the feature, both are made.
    let mut r = with_caps(|c| c.features.insert(Features::STENCIL_PER_FACE));
    assert!(r.create_depth_stencil(&desc).is_ok());
    desc.stencil_read_mask = [0xff, 0x0f];
    desc.stencil_write_mask = [0xff; 2];
    assert!(r.create_depth_stencil(&desc).is_ok());
}

#[test]
fn stencil_references_differ_per_face_only_with_stencil_per_face() {
    let mut d = Drawing::new();
    let p = d.program("plain");
    d.begin();
    d.draw_with(&p, None, Topology::TriangleList, false, |c, _| {
        c.stencil_reference = [1, 2]
    });
    d.refused("stencil references per face without STENCIL_PER_FACE");
}

/// The shared suite's per-face stencil test on a recorder with `STENCIL_PER_FACE`.
#[test]
fn stencil_references_and_masks_are_taken_per_face_with_the_feature() {
    wcontainers_gpu_conformance::stencil_references_and_masks_are_taken_per_face(with_caps(|c| {
        c.features.insert(Features::STENCIL_PER_FACE)
    }));
}

/// A change made to a block's description.
type Change = fn(&mut RasterDesc);

#[test]
fn raster_blocks_need_the_features_they_use() {
    let base = RasterDesc {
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
    let cases: [(Features, Change); 11] = [
        (Features::PROVOKING_VERTEX_FIRST, |_| {}),
        (Features::PROVOKING_VERTEX_LAST, |d| {
            d.provoking = ProvokingVertex::Last
        }),
        (Features::DEPTH_BIAS_CLAMP, |d| {
            d.depth_bias_clamp = 0.5f32.to_bits()
        }),
        (Features::FRACTIONAL_DEPTH_BIAS, |d| {
            d.depth_bias = 1.5f32.to_bits()
        }),
        (Features::SAMPLE_MASK, |d| d.sample_mask = 0b1110),
        (Features::CLIP_DEPTH_ZERO_ONE, |_| {}),
        (Features::WIDE_LINES, |d| d.line_width = 2.0f32.to_bits()),
        (Features::POLYGON_MODE, |d| d.fill = FillMode::Line),
        (Features::POLYGON_MODE_POINT, |d| d.fill = FillMode::Point),
        (Features::DEPTH_CLAMP, |d| d.depth_clip = false),
        (Features::CLIP_DEPTH_MINUS_ONE, |d| d.depth_minus_one = true),
    ];
    for (feature, change) in cases {
        let mut desc = base;
        change(&mut desc);
        let mut r = with_caps(|c| c.features.remove(feature));
        assert_eq!(
            r.create_raster(&desc),
            Err(GpuError::Absent(feature)),
            "{feature:?}"
        );
        // With the feature the block is made (but for the fill modes and depth clamping, which the
        // recorder never draws); without it, a block not using it is made.
        let never = Features::POLYGON_MODE | Features::POLYGON_MODE_POINT | Features::DEPTH_CLAMP;
        if !never.contains(feature) {
            let mut r = with_caps(|c| c.features.insert(feature));
            assert!(r.create_raster(&desc).is_ok(), "{feature:?}");
        }
        if desc != base {
            let mut r = with_caps(|c| c.features.remove(feature));
            assert!(r.create_raster(&base).is_ok(), "{feature:?}");
        }
    }
}

#[test]
fn buffer_bindings_are_aligned_inside_the_buffer_and_the_limits() {
    let mut r = full();
    let limits = r.caps().limits;
    let uniform = buffer(&mut r, 1 << 17, BufferUsage::UNIFORM);
    let storage = buffer(&mut r, 1024, BufferUsage::STORAGE);
    let bind = |r: &mut Recorder, resource| {
        r.create_binding_set(&[BindingEntry {
            binding: 0,
            stages: StageSet::FRAGMENT,
            resource,
        }])
    };
    let range = |buffer, offset, size| BufferRange {
        buffer,
        offset,
        size,
    };
    let storage_at = |offset, size| BindingResource::StorageBuffer {
        range: range(&storage, offset, size),
        writable: false,
    };
    let unaligned = Err(GpuError::Invalid(
        "a buffer binding at an offset off the limit's alignment",
    ));
    assert_eq!(limits.min_storage_offset_alignment, 256);
    assert_eq!(bind(&mut r, storage_at(4, 16)), unaligned);
    assert_eq!(
        bind(
            &mut r,
            BindingResource::UniformBuffer(range(&uniform, 4, 16))
        ),
        unaligned
    );
    assert!(bind(&mut r, storage_at(256, 16)).is_ok());
    assert_eq!(
        bind(&mut r, storage_at(256, 6)),
        Err(GpuError::Invalid(
            "a storage binding whose size is not a whole number of words"
        ))
    );
    // A six-byte buffer bound whole as storage, rounded up to whole words, passes its end: a front
    // makes a buffer it may bind so a whole number of words.
    let odd = buffer(&mut r, 6, BufferUsage::STORAGE);
    assert_eq!(
        bind(
            &mut r,
            BindingResource::StorageBuffer {
                range: range(&odd, 0, 6_u64.next_multiple_of(STORAGE_WORD)),
                writable: false,
            }
        ),
        Err(GpuError::Invalid("a buffer binding past the buffer's end"))
    );
    assert!(
        bind(
            &mut r,
            BindingResource::UniformBuffer(range(&uniform, 0, 6))
        )
        .is_ok()
    );
    assert_eq!(
        bind(&mut r, storage_at(768, 512)),
        Err(GpuError::Invalid("a buffer binding past the buffer's end"))
    );
    assert_eq!(
        bind(
            &mut r,
            BindingResource::UniformBuffer(range(
                &uniform,
                0,
                u64::from(limits.max_uniform_buffer_size) + 256
            ))
        ),
        Err(GpuError::Invalid("a buffer binding larger than the limit"))
    );
}

#[test]
fn bindings_need_the_features_their_stages_and_textures_use() {
    let storage = |r: &mut Recorder, stages, writable| {
        let b = buffer(r, 256, BufferUsage::STORAGE);
        r.create_binding_set(&[BindingEntry {
            binding: 0,
            stages,
            resource: BindingResource::StorageBuffer {
                range: BufferRange {
                    buffer: &b,
                    offset: 0,
                    size: 256,
                },
                writable,
            },
        }])
    };
    let mut r = with_caps(|c| c.features.remove(Features::FRAGMENT_STORAGE_WRITE));
    assert_eq!(
        storage(&mut r, StageSet::FRAGMENT, true),
        Err(GpuError::Absent(Features::FRAGMENT_STORAGE_WRITE))
    );
    // Writable storage for compute alone needs no fragment feature.
    assert!(storage(&mut r, StageSet::COMPUTE, true).is_ok());
    let mut r = with_caps(|c| c.features.remove(Features::VERTEX_STORAGE_READ));
    assert_eq!(
        storage(&mut r, StageSet::VERTEX, false),
        Err(GpuError::Absent(Features::VERTEX_STORAGE_READ))
    );

    let multisampled = |r: &mut Recorder| {
        let t = r
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format: Format::Rgba8Unorm,
                width: 2,
                height: 2,
                depth_or_layers: 1,
                mip_levels: 1,
                samples: 4,
                usage: TextureUsage::RENDER | TextureUsage::SAMPLE,
                cube: false,
                reinterpret: false,
            })
            .unwrap();
        let v = view(r, &t, Format::Rgba8Unorm);
        r.create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&v),
        }])
    };
    let mut r = with_caps(|c| c.features.remove(Features::MULTISAMPLE_READ));
    assert_eq!(
        multisampled(&mut r),
        Err(GpuError::Absent(Features::MULTISAMPLE_READ))
    );
    assert!(multisampled(&mut full()).is_ok());
}

#[test]
fn textures_take_only_the_usages_their_format_does() {
    let desc = |format, usage| TextureDesc {
        dimension: TextureDimension::D2,
        format,
        width: 2,
        height: 2,
        depth_or_layers: 1,
        mip_levels: 1,
        samples: 1,
        usage,
        cube: false,
        reinterpret: false,
    };
    let refused = Err(GpuError::Invalid(
        "a texture usage its format does not take",
    ));
    let mut r = full();
    assert_eq!(
        r.create_texture(&desc(Format::Rgba8Unorm, TextureUsage::STORAGE)),
        refused
    );
    let mut r = with_caps(|c| {
        let at = Format::R32Float as usize;
        c.formats.uses[at].remove(FormatUse::RENDER);
    });
    assert_eq!(
        r.create_texture(&desc(Format::R32Float, TextureUsage::RENDER)),
        refused
    );
    assert!(
        r.create_texture(&desc(Format::R32Float, TextureUsage::SAMPLE))
            .is_ok()
    );
    let mut r = with_caps(|c| {
        let at = Format::R32Float as usize;
        c.formats.uses[at].remove(FormatUse::SAMPLE);
    });
    assert_eq!(
        r.create_texture(&desc(Format::R32Float, TextureUsage::SAMPLE)),
        refused
    );
    assert!(
        r.create_texture(&desc(Format::R32Float, TextureUsage::RENDER))
            .is_ok()
    );
}

#[test]
fn viewports_keep_min_depth_at_most_max_depth() {
    const REVERSED: [Viewport; 1] = [Viewport {
        x: 0,
        y: 0,
        width: 0x4000_0000,
        height: 0x4000_0000,
        min_depth: 0x3f80_0000,
        max_depth: 0,
    }];
    let mut d = Drawing::new();
    let p = d.program("plain");
    d.begin();
    d.draw_with(&p, None, Topology::TriangleList, false, |c, _| {
        c.viewports = &REVERSED
    });
    d.refused("a viewport whose min_depth is above its max_depth");
}

/// WebGPU's bounds with the recorder's `max_texture_2d` of 16384: sizes to 16384, edges from -32768
/// to 32767, depths 0 to 1.
#[test]
fn viewports_keep_within_their_bounds() {
    let vp = |x: f32, y: f32, width: f32, height: f32, depths: [f32; 2]| Viewport {
        x: x.to_bits(),
        y: y.to_bits(),
        width: width.to_bits(),
        height: height.to_bits(),
        min_depth: depths[0].to_bits(),
        max_depth: depths[1].to_bits(),
    };
    let run = |v: Viewport| {
        let mut d = Drawing::new();
        let p = d.program("plain");
        d.begin();
        // The draw's changes take borrows of any lifetime; one viewport a case is leaked.
        let one: &'static [Viewport] = Box::leak(Box::new([v]));
        d.draw_with(&p, None, Topology::TriangleList, false, |c, _| {
            c.viewports = one
        });
        d
    };
    let unit = [0.0, 1.0];
    for v in [
        vp(0.0, 0.0, 16384.0, 16384.0, unit),
        vp(16383.0, 16383.0, 16384.0, 16384.0, unit),
        vp(-32768.0, -32768.0, 16384.0, 16384.0, unit),
        vp(0.0, 0.0, 0.0, 0.0, [0.5, 0.5]),
    ] {
        let d = run(v);
        assert!(d.r.violations.is_empty(), "{v:?}: {:?}", d.r.violations);
    }
    for v in [
        vp(0.0, 0.0, 16385.0, 4.0, unit),
        vp(0.0, 0.0, 4.0, 16385.0, unit),
        vp(16384.0, 0.0, 16384.0, 4.0, unit),
        vp(0.0, 16384.0, 4.0, 16384.0, unit),
        vp(-32769.0, 0.0, 4.0, 4.0, unit),
        vp(0.0, -32769.0, 4.0, 4.0, unit),
        vp(0.0, 0.0, -1.0, 4.0, unit),
        vp(0.0, 0.0, f32::NAN, 4.0, unit),
    ] {
        run(v).refused("a viewport past its bounds, by max_texture_2d");
    }
    for depths in [[-0.5, 1.0], [0.0, 1.5]] {
        run(vp(0.0, 0.0, 4.0, 4.0, depths)).refused("a viewport depth outside 0 to 1");
    }
}

#[test]
fn fractional_viewports_need_fractional_viewport() {
    const HALF: [Viewport; 1] = [Viewport {
        x: 0x3f00_0000,
        y: 0,
        width: 0x4000_0000,
        height: 0x4000_0000,
        min_depth: 0,
        max_depth: 0x3f80_0000,
    }];
    let mut d = Drawing::with_caps(|c| c.features.remove(Features::FRACTIONAL_VIEWPORT));
    let p = d.program("plain");
    d.begin();
    d.draw_with(&p, None, Topology::TriangleList, false, |c, _| {
        c.viewports = &HALF
    });
    d.refused("a fractional viewport without FRACTIONAL_VIEWPORT");
}

#[test]
fn draw_bases_need_base_vertex_instance() {
    let mut d = Drawing::with_caps(|c| c.features.remove(Features::BASE_VERTEX_INSTANCE));
    let p = d.program("plain");
    d.begin();
    d.draw_with(&p, None, Topology::TriangleList, false, |c, _| {
        c.range = DrawRange::Vertices {
            first: 0,
            count: 3,
            first_instance: 1,
            instances: 1,
        }
    });
    d.refused("a base vertex or first instance without BASE_VERTEX_INSTANCE");
}

/// An indexed draw's base vertex or first instance alone needs BASE_VERTEX_INSTANCE.
#[test]
fn indexed_bases_each_need_base_vertex_instance() {
    for (base_vertex, first_instance) in [(1, 0), (0, 1)] {
        for has in [false, true] {
            let mut d = Drawing::with_caps(|c| {
                c.features.set(Features::BASE_VERTEX_INSTANCE, has);
            });
            let p = d.program("plain");
            d.begin();
            d.draw_with(&p, None, Topology::TriangleList, false, |c, spare| {
                c.index = Some(IndexBinding {
                    buffer: spare,
                    offset: 0,
                    format: IndexFormat::U16,
                });
                c.range = DrawRange::Indexed {
                    first: 0,
                    count: 3,
                    base_vertex,
                    first_instance,
                    instances: 1,
                };
            });
            if has {
                assert_eq!(d.r.violations, Vec::<String>::new());
            } else {
                d.refused("a base vertex or first instance without BASE_VERTEX_INSTANCE");
            }
        }
    }
}

/// With STENCIL_PER_FACE, references per face and 8-bit indices with INDEX_U8 are drawn.
#[test]
fn per_face_references_and_eight_bit_indices_are_drawn_with_their_features() {
    let mut d = Drawing::with_caps(|c| {
        c.features
            .insert(Features::STENCIL_PER_FACE | Features::INDEX_U8);
    });
    let p = d.program("plain");
    d.begin();
    d.draw_with(&p, None, Topology::TriangleList, false, |c, _| {
        c.stencil_reference = [1, 2]
    });
    d.draw_with(&p, None, Topology::TriangleList, false, |c, spare| {
        c.index = Some(IndexBinding {
            buffer: spare,
            offset: 0,
            format: IndexFormat::U8,
        });
        c.range = DrawRange::Indexed {
            first: 0,
            count: 3,
            base_vertex: 0,
            first_instance: 0,
            instances: 1,
        };
    });
    assert_eq!(d.r.violations, Vec::<String>::new());
}

#[test]
fn eight_bit_indices_need_index_u8() {
    let mut d = Drawing::with_caps(|c| c.features.remove(Features::INDEX_U8));
    let p = d.program("plain");
    d.begin();
    d.draw_with(&p, None, Topology::TriangleList, false, |c, spare| {
        c.index = Some(IndexBinding {
            buffer: spare,
            offset: 0,
            format: IndexFormat::U8,
        });
        c.range = DrawRange::Indexed {
            first: 0,
            count: 3,
            base_vertex: 0,
            first_instance: 0,
            instances: 1,
        };
    });
    d.refused("8-bit indices without INDEX_U8");
}

#[test]
fn immediates_stay_within_the_limit() {
    let mut d = Drawing::new();
    assert_eq!(d.r.caps().limits.immediate_bytes, 0);
    let p = d.program("plain");
    d.begin();
    d.draw_with(&p, None, Topology::TriangleList, false, |c, _| {
        c.immediates = &[0; 4]
    });
    d.refused("immediates past the limit");
}

#[test]
fn draws_blend_only_into_formats_that_blend() {
    let mut d = Drawing::with_caps(|c| {
        c.formats.uses[Format::Rgba8Unorm as usize].remove(FormatUse::BLEND)
    });
    let add = component(BlendFactor::One, BlendFactor::One);
    d.blend = d.r.create_blend(&blend_desc(Some((add, add)))).unwrap();
    let p = d.program("plain");
    d.begin();
    d.draw(&p, None, Topology::TriangleList, false);
    d.refused("blending into Rgba8Unorm, which this back end does not blend");
}

/// Each target is judged by its own block where blocks differ per target: target 0 unblended and
/// target 1 blended, both of a format that does not blend, is refused for target 1.
#[test]
fn draws_blend_only_into_formats_that_blend_target_by_target() {
    let mut d = Drawing::with_caps(|c| {
        c.formats.uses[Format::Rgba8Unorm as usize].remove(FormatUse::BLEND)
    });
    let add = component(BlendFactor::One, BlendFactor::One);
    let mut desc = blend_desc(None);
    desc.same_for_all = false;
    desc.targets[1].blend = Some((add, add));
    d.blend = d.r.create_blend(&desc).unwrap();
    let second = texture(&mut d.r, Format::Rgba8Unorm, 2, ALL);
    let second_view = view(&mut d.r, &second, Format::Rgba8Unorm);
    let p = d.program("plain");
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    for (i, v) in [&d.target_view, &second_view].into_iter().enumerate() {
        pass.colors[i] = Some(ColorAttachment {
            view: v,
            depth_slice: 0,
            resolve: None,
            load: LoadOp::Load,
            store: StoreOp::Store,
        });
    }
    d.r.begin_pass(&pass);
    d.draw(&p, None, Topology::TriangleList, false);
    d.refused("blending into Rgba8Unorm, which this back end does not blend");
}

/// Alpha to coverage is drawn into a first target that holds alpha: into one that holds none, and into none at all, it is
/// refused, as WebGPU refuses it.
#[test]
fn alpha_to_coverage_takes_a_first_target_that_holds_alpha() {
    for (slot, format, refused) in [
        (0, Format::Rgba8Unorm, None),
        (0, Format::Rgba16Float, None),
        (
            0,
            Format::R8Unorm,
            Some("alpha to coverage into R8Unorm, which holds no alpha"),
        ),
        (
            0,
            Format::Rg8Unorm,
            Some("alpha to coverage into Rg8Unorm, which holds no alpha"),
        ),
        (
            1,
            Format::Rgba8Unorm,
            Some("alpha to coverage without a first target"),
        ),
    ] {
        let mut d = Drawing::new();
        d.blend =
            d.r.create_blend(&BlendDesc {
                alpha_to_coverage: true,
                ..blend_desc(None)
            })
            .unwrap();
        let t = texture(&mut d.r, format, 2, ALL);
        let v = view(&mut d.r, &t, format);
        let p = d.program("plain");
        let mut pass = PassDesc {
            colors: Default::default(),
            depth: None,
            empty: None,
            occlusion: None,
        };
        pass.colors[slot] = Some(ColorAttachment {
            view: &v,
            depth_slice: 0,
            resolve: None,
            load: LoadOp::Clear([0; 4]),
            store: StoreOp::Store,
        });
        d.r.begin_pass(&pass);
        d.draw(&p, None, Topology::TriangleList, false);
        match refused {
            Some(why) => d.refused(why),
            None => assert_eq!(d.r.violations, Vec::<String>::new(), "{format:?}"),
        }
    }
}

#[test]
fn draws_filter_only_formats_that_filter() {
    let mut d =
        Drawing::with_caps(|c| c.formats.uses[Format::R32Float as usize].remove(FormatUse::FILTER));
    let t = texture(&mut d.r, Format::R32Float, 2, TextureUsage::SAMPLE);
    let v = view(&mut d.r, &t, Format::R32Float);
    let s =
        d.r.create_sampler(&SamplerDesc {
            min: Filter::Linear,
            mag: Filter::Linear,
            mip: Filter::Nearest,
            address: [AddressMode::Clamp; 3],
            lod_range: [0.0f32.to_bits(), 32.0f32.to_bits()],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        })
        .unwrap();
    let set =
        d.r.create_binding_set(&[
            BindingEntry {
                binding: 32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&v),
            },
            BindingEntry {
                binding: 16,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Sampler(&s),
            },
        ])
        .unwrap();
    let p = d.program("sampled");
    d.begin();
    d.draw(&p, Some(&set), Topology::TriangleList, false);
    d.refused("R32Float filtered, which this back end does not filter");
}

#[test]
fn programs_run_per_sample_only_with_sample_shading() {
    let mut d = Drawing::with_caps(|c| c.features.remove(Features::SAMPLE_SHADING));
    let p = d.program("per_sample");
    d.begin();
    d.draw(&p, None, Topology::TriangleList, false);
    d.refused("a program run per sample without SAMPLE_SHADING");
}

#[test]
fn resolves_and_copies_out_need_the_formats_uses() {
    let mut r = with_caps(|c| {
        c.formats.uses[Format::Rgba8Unorm as usize].remove(FormatUse::RESOLVE | FormatUse::COPY_OUT)
    });
    let many = r
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: 2,
            height: 2,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 4,
            usage: TextureUsage::RENDER,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    let one = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    r.resolve(&region(&many), &region(&one), Format::Rgba8Unorm);
    assert_eq!(
        r.violations,
        ["a resolve of a format that cannot be averaged"]
    );
    let mut r =
        with_caps(|c| c.formats.uses[Format::Rgba8Unorm as usize].remove(FormatUse::COPY_OUT));
    let t = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    let b = buffer(&mut r, 16, COPIES);
    r.copy_texture_to_buffer(
        &region(&t),
        &CopyBufferTexture {
            buffer: &b,
            offset: 0,
            row_pitch: 8,
            rows_per_layer: 0,
        },
        extent(2),
    );
    assert_eq!(
        r.violations,
        ["Rgba8Unorm copied out, which this back end does not declare"]
    );
    // A read back copies out too.
    let mut r =
        with_caps(|c| c.formats.uses[Format::Rgba8Unorm as usize].remove(FormatUse::COPY_OUT));
    let t = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    let _ = r.read_back(&ReadSource::Texture {
        region: region(&t),
        extent: extent(2),
    });
    assert_eq!(
        r.violations,
        ["Rgba8Unorm copied out, which this back end does not declare"]
    );
}

/// Buffer copies and read backs of a format with depth and stencil move the aspect named: the
/// stencil byte, or depth in four bytes; copies between textures move both, naming neither.
#[test]
fn copies_of_depth_and_stencil_move_the_aspect_named() {
    let mut r = full();
    let t = texture(&mut r, Format::Depth24PlusStencil8, 2, ALL);
    let b = buffer(&mut r, 64, COPIES);
    let to_buffer = |stencil, row_pitch| {
        (
            TextureRegion {
                stencil,
                ..region(&t)
            },
            CopyBufferTexture {
                buffer: &b,
                offset: 0,
                row_pitch,
                rows_per_layer: 0,
            },
        )
    };
    // Stencil 1..4 and depth words 0x123456 + i written by aspect.
    let (s, from) = to_buffer(true, 2);
    r.write_texture(&s, extent(2), &[1, 2, 3, 4], 2, 0, WriteMode::Ordered);
    let depth: Vec<u8> = (0..4u32)
        .flat_map(|i| (0x0012_3456 + i).to_le_bytes())
        .collect();
    let (dr, _) = to_buffer(false, 8);
    r.write_texture(&dr, extent(2), &depth, 8, 0, WriteMode::Ordered);
    r.copy_texture_to_buffer(&s, &from, extent(2));
    let rb = r
        .read_back(&ReadSource::Buffer {
            buffer: &b,
            offset: 0,
            size: 4,
        })
        .unwrap();
    r.submit();
    r.wait_read(&rb);
    let mut got = [0u8; 4];
    r.finish_read(rb, &mut got);
    assert_eq!(got, [1, 2, 3, 4]);
    let rb = r
        .read_back(&ReadSource::Texture {
            region: dr,
            extent: extent(2),
        })
        .unwrap();
    r.submit();
    r.wait_read(&rb);
    let mut got = [0u8; 16];
    r.finish_read(rb, &mut got);
    assert_eq!(got.to_vec(), depth);
    assert!(r.violations.is_empty(), "{:?}", r.violations);

    // A copy between textures moves both aspects, over a copy holding other values.
    let copy = texture(&mut r, Format::Depth24PlusStencil8, 2, ALL);
    let copy_stencil = TextureRegion {
        stencil: true,
        ..region(&copy)
    };
    r.write_texture(&copy_stencil, extent(2), &[9; 4], 2, 0, WriteMode::Ordered);
    let other_depth = [0x77, 0x77, 0x77, 0].repeat(4);
    r.write_texture(
        &region(&copy),
        extent(2),
        &other_depth,
        8,
        0,
        WriteMode::Ordered,
    );
    r.copy_texture(&region(&t), &region(&copy), extent(2));
    let mut read = |region, len| {
        let rb = r
            .read_back(&ReadSource::Texture {
                region,
                extent: extent(2),
            })
            .unwrap();
        r.submit();
        r.wait_read(&rb);
        let mut got = vec![0u8; len];
        r.finish_read(rb, &mut got);
        got
    };
    assert_eq!(read(copy_stencil, 4), [1, 2, 3, 4]);
    assert_eq!(read(region(&copy), 16), depth);
    assert!(r.violations.is_empty(), "{:?}", r.violations);

    let other = texture(&mut r, Format::Depth24PlusStencil8, 2, ALL);
    r.copy_texture(&s, &region(&other), extent(2));
    assert_eq!(
        r.violations,
        ["a copy between textures naming one aspect of depth and stencil"]
    );
    let mut r = full();
    let t = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    r.write_texture(
        &TextureRegion {
            stencil: true,
            ..region(&t)
        },
        extent(2),
        &[0; 16],
        8,
        0,
        WriteMode::Ordered,
    );
    assert_eq!(
        r.violations,
        ["a stencil region of a format without stencil"]
    );
}

/// Without `TEXTURE_VIEWS` a back end makes views to draw into of one level and one layer (or all
/// layers) and views of all layers in the texture's own dimension; it binds only the latter.
#[test]
fn views_of_other_shapes_need_texture_views() {
    let mut r = with_caps(|c| c.features.remove(Features::TEXTURE_VIEWS));
    let t = r
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: 4,
            height: 4,
            depth_or_layers: 3,
            mip_levels: 2,
            samples: 1,
            usage: ALL,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    let shape = |dimension, mip_count, base_layer, layer_count| TextureViewDesc {
        format: Format::Rgba8Unorm,
        dimension,
        base_mip: 0,
        mip_count,
        base_layer,
        layer_count,
        stencil: false,
    };
    let absent = Err(GpuError::Absent(Features::TEXTURE_VIEWS));
    // Two layers of three, and one layer over two levels.
    assert_eq!(
        r.create_view(&t, &shape(ViewDimension::D2Array, 1, 0, 2)),
        absent
    );
    assert_eq!(
        r.create_view(&t, &shape(ViewDimension::D2, 2, 1, 1)),
        absent
    );
    let whole = r
        .create_view(&t, &shape(ViewDimension::D2Array, 2, 0, 3))
        .unwrap();
    let layer = r
        .create_view(&t, &shape(ViewDimension::D2, 1, 1, 1))
        .unwrap();
    let bind = |r: &mut Recorder, v: &Id| {
        r.create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(v),
        }])
    };
    assert!(bind(&mut r, &whole).is_ok());
    assert_eq!(
        bind(&mut r, &layer),
        Err(GpuError::Absent(Features::TEXTURE_VIEWS))
    );
    // Each part alone: one layer of three in the texture's own dimension, made to draw into but
    // not bound; all the layers of a texture of one layer in another dimension, likewise; that
    // view over both levels, not made.
    let first = r
        .create_view(&t, &shape(ViewDimension::D2Array, 1, 0, 1))
        .unwrap();
    assert_eq!(bind(&mut r, &first), absent);
    let single = r
        .create_texture(&TextureDesc {
            depth_or_layers: 1,
            ..texture_desc(Format::Rgba8Unorm, 4)
        })
        .unwrap();
    let as_array = r
        .create_view(&single, &shape(ViewDimension::D2Array, 1, 0, 1))
        .unwrap();
    assert_eq!(bind(&mut r, &as_array), absent);
    let levels = r
        .create_texture(&TextureDesc {
            mip_levels: 2,
            ..texture_desc(Format::Rgba8Unorm, 4)
        })
        .unwrap();
    assert_eq!(
        r.create_view(&levels, &shape(ViewDimension::D2Array, 2, 0, 1)),
        absent
    );
    // All six layers of a cube as a 2D array of one level, to draw into, is made.
    let cube = r
        .create_texture(&TextureDesc {
            depth_or_layers: 6,
            cube: true,
            ..texture_desc(Format::Rgba8Unorm, 4)
        })
        .unwrap();
    assert!(
        r.create_view(&cube, &shape(ViewDimension::D2Array, 1, 0, 6))
            .is_ok()
    );
}

/// A colour attachment that loads and stores `view`.
fn color(view: &Id) -> ColorAttachment<'_, Recorder> {
    ColorAttachment {
        view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Load,
        store: StoreOp::Store,
    }
}

fn pass_of<'a, const N: usize>(
    colors: [ColorAttachment<'a, Recorder>; N],
) -> PassDesc<'a, Recorder> {
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    for (slot, c) in pass.colors.iter_mut().zip(colors) {
        *slot = Some(c);
    }
    pass
}

/// An `rgba8unorm` texture of the shape given, with every usage but storage and one sample.
fn shaped(
    r: &mut Recorder,
    dimension: TextureDimension,
    size: u32,
    depth_or_layers: u32,
    mips: u32,
) -> Id {
    r.create_texture(&TextureDesc {
        dimension,
        format: Format::Rgba8Unorm,
        width: size,
        height: size,
        depth_or_layers,
        mip_levels: mips,
        samples: 1,
        usage: ALL,
        cube: false,
        reinterpret: false,
    })
    .unwrap()
}

fn view_of(
    r: &mut Recorder,
    t: &Id,
    dimension: ViewDimension,
    (base_mip, mip_count): (u32, u32),
    (base_layer, layer_count): (u32, u32),
) -> Id {
    r.create_view(
        t,
        &TextureViewDesc {
            format: Format::Rgba8Unorm,
            dimension,
            base_mip,
            mip_count,
            base_layer,
            layer_count,
            stencil: false,
        },
    )
    .unwrap()
}

#[test]
fn an_attachment_view_is_one_level_and_one_layer() {
    let one = "an attachment view must be one level and one layer";
    let mut r = full();
    let t = shaped(&mut r, TextureDimension::D2, 4, 1, 2);
    let levels = view_of(&mut r, &t, ViewDimension::D2, (0, 2), (0, 1));
    r.begin_pass(&pass_of([color(&levels)]));
    assert_eq!(r.violations, [one]);

    let mut r = full();
    let t = shaped(&mut r, TextureDimension::D2, 4, 2, 1);
    let layers = view_of(&mut r, &t, ViewDimension::D2Array, (0, 1), (0, 2));
    r.begin_pass(&pass_of([color(&layers)]));
    assert_eq!(r.violations, [one]);
}

/// A 3D texture's depth halves with each level: level 1 of a 4-deep texture has slices 0 and 1.
#[test]
fn a_3d_attachment_slice_lies_inside_its_levels_depth() {
    let mut r = full();
    let t = shaped(&mut r, TextureDimension::D3, 4, 4, 2);
    let level = view_of(&mut r, &t, ViewDimension::D3, (1, 1), (0, 1));
    let slice = |depth_slice| ColorAttachment {
        depth_slice,
        ..color(&level)
    };
    r.begin_pass(&pass_of([slice(1)]));
    r.end_pass();
    assert!(r.violations.is_empty());
    r.begin_pass(&pass_of([slice(2)]));
    assert_eq!(r.violations, ["an attachment's slice outside its level"]);
}

#[test]
fn a_subresource_is_attached_once() {
    let mut d = Drawing::new();
    let v = d.target_view;
    d.r.begin_pass(&pass_of([color(&v), color(&v)]));
    d.refused("one subresource attached twice");

    // Two resolves into one view.
    let mut r = full();
    let a = multisampled(&mut r, Format::Rgba8Unorm, 2).unwrap();
    let a = view(&mut r, &a, Format::Rgba8Unorm);
    let b = multisampled(&mut r, Format::Rgba8Unorm, 2).unwrap();
    let b = view(&mut r, &b, Format::Rgba8Unorm);
    let into = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    let into = view(&mut r, &into, Format::Rgba8Unorm);
    let resolved = |v| ColorAttachment {
        resolve: Some(&into),
        ..color(v)
    };
    r.begin_pass(&pass_of([resolved(&a), resolved(&b)]));
    assert_eq!(r.violations, ["one subresource attached twice"]);
}

#[test]
fn a_pass_has_attachments_or_empty_but_not_both() {
    let empty = EmptyPass {
        width: 2,
        height: 2,
        samples: 1,
    };
    let mut d = Drawing::new();
    let v = d.target_view;
    d.r.begin_pass(&PassDesc {
        empty: Some(empty),
        ..pass_of([color(&v)])
    });
    d.refused("a pass with attachments and `empty`");

    let mut r = full();
    r.begin_pass(&pass_of([]));
    assert_eq!(r.violations, ["a pass with no attachment and no `empty`"]);
    // `empty` alone is a pass.
    let mut r = full();
    r.begin_pass(&PassDesc {
        empty: Some(empty),
        ..pass_of([])
    });
    r.end_pass();
    assert!(r.violations.is_empty());
}

#[test]
fn the_depth_attachment_has_a_depth_format() {
    let mut d = Drawing::new();
    let other = texture(&mut d.r, Format::Rgba8Unorm, 2, ALL);
    let other = view(&mut d.r, &other, Format::Rgba8Unorm);
    let v = d.target_view;
    d.r.begin_pass(&PassDesc {
        depth: Some(DepthAttachment {
            view: &other,
            depth: Some(AspectOps {
                load: LoadOp::Load,
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: None,
        }),
        ..pass_of([color(&v)])
    });
    d.refused("a colour format as the depth attachment");
}

/// The depth attachment names exactly the aspects its format has (the stencil aspect's half is in
/// `tests/recorder.rs`).
#[test]
fn the_depth_attachment_names_depth_exactly_when_its_format_has_it() {
    let cases = [
        (Format::Depth32Float, false, false, false),
        (Format::Depth32Float, true, false, true),
        (Format::Stencil8, true, true, false),
        (Format::Stencil8, false, true, true),
    ];
    for (format, depth, stencil, fits) in cases {
        let depth = depth.then_some(AspectOps {
            load: LoadOp::Load,
            store: StoreOp::Store,
            read_only: false,
        });
        let stencil = stencil.then_some(AspectOps {
            load: LoadOp::Load,
            store: StoreOp::Store,
            read_only: false,
        });
        let mut d = Drawing::new();
        let t = texture(&mut d.r, format, 2, TextureUsage::RENDER);
        let v = view(&mut d.r, &t, format);
        let c = d.target_view;
        d.r.begin_pass(&PassDesc {
            depth: Some(DepthAttachment {
                view: &v,
                depth,
                stencil,
            }),
            ..pass_of([color(&c)])
        });
        let want: &[&str] = if fits {
            &[]
        } else {
            &["depth attachment aspects differ from the format's"]
        };
        assert_eq!(d.r.violations, want, "{format:?}");
    }
}

/// A depth-stencil block that writes depth (compare `Always`) or stencil (replace on pass).
fn writing(d: &mut Drawing, depth: bool, stencil: bool) -> Id {
    let face = StencilFace {
        compare: CompareFn::Always,
        fail: StencilOp::Keep,
        depth_fail: StencilOp::Keep,
        pass: if stencil {
            StencilOp::Replace
        } else {
            StencilOp::Keep
        },
    };
    d.r.create_depth_stencil(&DepthStencilDesc {
        depth_compare: Some(CompareFn::Always),
        depth_write: depth,
        stencil: Some((face, face)),
        stencil_read_mask: [0xff; 2],
        stencil_write_mask: [0xff; 2],
        depth_bounds: None,
    })
    .unwrap()
}

/// Draws with a block writing depth or stencil in a pass whose depth-stencil attachment has its
/// depth or its stencil read-only.
fn draw_read_only(depth_read_only: bool, depth: bool, stencil: bool) -> Drawing {
    let (mut d, p) = begin_read_only(depth_read_only, depth, stencil);
    d.draw(&p, None, Topology::TriangleList, false);
    d
}

/// Begins the pass of [`draw_read_only`], giving the program to draw.
fn begin_read_only(depth_read_only: bool, depth: bool, stencil: bool) -> (Drawing, Id) {
    let mut d = Drawing::new();
    let ds = texture(&mut d.r, Format::Depth24PlusStencil8, 2, ALL);
    let ds = view(&mut d.r, &ds, Format::Depth24PlusStencil8);
    let block = writing(&mut d, depth, stencil);
    d.depth = block;
    let p = d.program("plain");
    let v = d.target_view;
    d.r.begin_pass(&PassDesc {
        depth: Some(DepthAttachment {
            view: &ds,
            depth: Some(AspectOps {
                load: LoadOp::Load,
                store: StoreOp::Store,
                read_only: depth_read_only,
            }),
            stencil: Some(AspectOps {
                load: LoadOp::Load,
                store: StoreOp::Store,
                read_only: !depth_read_only,
            }),
        }),
        ..pass_of([color(&v)])
    });
    (d, p)
}

#[test]
fn a_draw_writes_no_read_only_aspect() {
    draw_read_only(true, true, false).refused("a draw writing depth into a read-only attachment");
    draw_read_only(false, false, true)
        .refused("a draw writing stencil into a read-only attachment");
    // Each aspect written where the other is read-only.
    for (depth_read_only, depth, stencil) in [(true, false, true), (false, true, false)] {
        let mut d = draw_read_only(depth_read_only, depth, stencil);
        d.r.end_pass();
        assert!(d.r.violations.is_empty());
    }
}

/// Read-only aspects take draws whose blocks write nothing.
///
/// A block that would write depth with no depth test writes none, and stencil operations under a
/// write mask of 0 write none: both are drawn into read-only aspects.
#[test]
fn a_draw_that_writes_nothing_meets_read_only_aspects() {
    let replace = StencilFace {
        compare: CompareFn::Always,
        fail: StencilOp::Replace,
        depth_fail: StencilOp::Replace,
        pass: StencilOp::Replace,
    };
    let blocks = [
        // Depth read-only: depth write on, no test.
        (
            true,
            DepthStencilDesc {
                depth_compare: None,
                depth_write: true,
                stencil: None,
                stencil_read_mask: [0xff; 2],
                stencil_write_mask: [0xff; 2],
                depth_bounds: None,
            },
        ),
        // Stencil read-only: replacing under a write mask of 0.
        (
            false,
            DepthStencilDesc {
                depth_compare: None,
                depth_write: false,
                stencil: Some((replace, replace)),
                stencil_read_mask: [0xff; 2],
                stencil_write_mask: [0; 2],
                depth_bounds: None,
            },
        ),
    ];
    for (depth_read_only, desc) in blocks {
        let (mut d, p) = begin_read_only(depth_read_only, false, false);
        d.depth = d.r.create_depth_stencil(&desc).unwrap();
        d.draw(&p, None, Topology::TriangleList, false);
        d.r.end_pass();
        assert_eq!(
            d.r.violations,
            Vec::<String>::new(),
            "depth read-only {depth_read_only}"
        );
    }
}

#[test]
fn a_pass_ends_with_no_query_running() {
    let mut d = Drawing::new();
    let set = d.r.create_query_set(QueryKind::OcclusionAny, 1).unwrap();
    let v = d.target_view;
    d.r.begin_pass(&PassDesc {
        occlusion: Some(&set),
        ..pass_of([color(&v)])
    });
    d.r.begin_query(0);
    d.r.end_pass();
    d.refused("a pass ended with its query running");
}

#[test]
fn present_happens_outside_a_pass() {
    let mut d = Drawing::new();
    let s = d.r.create_surface(1).unwrap();
    d.r.configure_surface(&s, Format::Rgba8Unorm, 2, 2, true)
        .unwrap();
    d.r.current_texture(&s).unwrap();
    d.begin();
    let _ = d.r.present(&s);
    // Presenting submits the frame's work, so the submit is refused too.
    assert_eq!(
        d.r.violations,
        ["present inside a pass", "submit inside a pass"]
    );
}

#[test]
fn a_surface_takes_a_format_it_can_present() {
    let mut r = full();
    let s = r.create_surface(1).unwrap();
    assert_eq!(
        r.configure_surface(&s, Format::R32Float, 2, 2, true),
        Err(GpuError::Invalid("surface format without PRESENT"))
    );
}

#[test]
fn regions_lie_inside_their_texture() {
    let write = |r: &mut Recorder, t: &Id, mip, layer, origin, n: u32, layers: u32| {
        r.write_texture(
            &TextureRegion {
                texture: t,
                mip,
                layer,
                origin,
                stencil: false,
            },
            Extent {
                width: n,
                height: n,
                depth_or_layers: layers,
            },
            &vec![0; (n * n * 4 * layers) as usize],
            n * 4,
            n,
            WriteMode::Ordered,
        );
    };
    let at = |x, y, z| Origin { x, y, z };
    let mut r = full();
    let flat = shaped(&mut r, TextureDimension::D2, 4, 2, 2);
    let deep = shaped(&mut r, TextureDimension::D3, 4, 4, 2);
    // Inside: level 1 is 2 by 2 (by 2 slices for the 3D one, whose layer says nothing).
    write(&mut r, &flat, 1, 1, at(0, 0, 0), 2, 1);
    write(&mut r, &deep, 1, 0, at(0, 0, 1), 2, 1);
    write(&mut r, &deep, 1, 7, at(0, 0, 1), 2, 1);
    assert!(r.violations.is_empty());
    write(&mut r, &flat, 2, 0, at(0, 0, 0), 1, 1);
    write(&mut r, &flat, 0, 1, at(0, 0, 0), 4, 2);
    write(&mut r, &deep, 1, 0, at(0, 0, 1), 2, 2);
    write(&mut r, &flat, 1, 0, at(1, 0, 0), 2, 1);
    write(&mut r, &flat, 1, 0, at(0, 1, 0), 2, 1);
    write(&mut r, &flat, 1, 1, at(0, 0, 1), 2, 1);
    assert_eq!(
        r.violations,
        [
            "a region past the last level",
            "a region past the last layer",
            "a region past the last slice",
            "a region outside its level",
            "a region outside its level",
            "a slice named of a texture that is not 3D",
        ]
    );
    // Ends past the largest u32 are refused, not wrapped.
    let one = |r: &mut Recorder, t: &Id, layer, origin, width, layers: u32| {
        r.write_texture(
            &TextureRegion {
                texture: t,
                mip: 0,
                layer,
                origin,
                stencil: false,
            },
            Extent {
                width,
                height: 1,
                depth_or_layers: layers,
            },
            &vec![0; (width * 4 * layers) as usize],
            width * 4,
            1,
            WriteMode::Ordered,
        );
    };
    let mut r = full();
    let flat = shaped(&mut r, TextureDimension::D2, 4, 2, 2);
    let deep = shaped(&mut r, TextureDimension::D3, 4, 4, 2);
    one(&mut r, &flat, 0, at(u32::MAX - 1, 0, 0), 2, 1);
    one(&mut r, &flat, u32::MAX, at(0, 0, 0), 1, 2);
    one(&mut r, &deep, 0, at(0, 0, u32::MAX), 1, 2);
    assert_eq!(
        r.violations,
        [
            "a region outside its level",
            "a region past the last layer",
            "a region past the last slice",
        ]
    );
}

/// A level smaller than its format's block takes one whole block (the block grid of WebGPU's
/// copies): given BC1 (4 by 4 texels in 8 bytes) through its caps, a block written at the corner of
/// a 4 by 4 texture's 2 by 2 level is a region 4 texels wide and high inside that level, and lands
/// as that level's 8 bytes.
#[test]
fn a_block_past_a_small_levels_edge_is_inside_the_level() {
    let mut r = with_caps(|c| {
        let at = Format::Bc1RgbaUnorm as usize;
        c.formats.uses[at] = FormatUse::SAMPLE | FormatUse::COPY_OUT;
        // One sample (bit n for 2^n samples).
        c.formats.samples[at] = 1;
    });
    let t = r
        .create_texture(&TextureDesc {
            mip_levels: 3,
            usage: TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            ..texture_desc(Format::Bc1RgbaUnorm, 4)
        })
        .unwrap();
    let level = TextureRegion {
        mip: 1,
        ..region(&t)
    };
    r.write_texture(&level, extent(4), &[5; 8], 8, 1, WriteMode::Ordered);
    assert_eq!(r.violations, Vec::<String>::new());
    // Levels of 1 block each: 4 by 4, 2 by 2 and 1 by 1.
    let bytes = texture_bytes(&r, t).unwrap();
    assert_eq!((bytes.len(), &bytes[8..16]), (24, &[5u8; 8][..]));
    // A corner one texel off the grid, across or down, is refused.
    for origin in [Origin { x: 1, y: 0, z: 0 }, Origin { x: 0, y: 1, z: 0 }] {
        let off = TextureRegion {
            origin,
            ..region(&t)
        };
        r.write_texture(&off, extent(4), &[6; 8], 8, 1, WriteMode::Ordered);
    }
    assert_eq!(
        r.violations,
        [
            "a region corner off its block grid",
            "a region corner off its block grid"
        ]
    );
}

/// Copies of blocks count rows of blocks: given BC1 through its caps, two layers of 8 by 8 texels (two rows of two blocks a
/// layer) copied out to a buffer, back into a second texture and between the two each keep every block; and the bytes a copy
/// in reads end with its last row, so those after it may be written without overwriting.
#[test]
fn copies_of_blocks_count_rows_of_blocks() {
    let format = Format::Bc1RgbaUnorm;
    let mut r = with_caps(|c| {
        c.formats.uses[format as usize] = FormatUse::SAMPLE | FormatUse::COPY_OUT;
        c.formats.samples[format as usize] = 1;
    });
    let desc = TextureDesc {
        depth_or_layers: 2,
        usage: TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
        ..texture_desc(format, 8)
    };
    let [from, to, last] = [(); 3].map(|()| r.create_texture(&desc).unwrap());
    let both = Extent {
        depth_or_layers: 2,
        ..extent(8)
    };
    let blocks: Vec<u8> = (0..64).collect();
    r.write_texture(&region(&from), both, &blocks, 16, 2, WriteMode::Ordered);
    let held = buffer(&mut r, 256 * 4, COPIES);
    for rows_per_layer in [0, 2] {
        let side = CopyBufferTexture {
            buffer: &held,
            offset: 0,
            row_pitch: 256,
            rows_per_layer,
        };
        r.copy_texture_to_buffer(&region(&from), &side, both);
        r.copy_buffer_to_texture(&side, &region(&to), both);
        assert_eq!(r.violations, Vec::<String>::new());
        assert_eq!(texture_bytes(&r, to).unwrap(), blocks);
        r.write_buffer(&held, 3 * 256 + 16, &[1; 4], WriteMode::NoOverwrite);
        assert_eq!(r.violations, Vec::<String>::new(), "{rows_per_layer}");
    }
    r.copy_texture(&region(&to), &region(&last), both);
    assert_eq!(texture_bytes(&r, last).unwrap(), blocks);
    // The last row's own bytes are the copy's.
    r.write_buffer(&held, 3 * 256 + 12, &[1; 4], WriteMode::NoOverwrite);
    assert_eq!(r.violations.len(), 1, "{:?}", r.violations);
}

/// A copy of a multisampled texture keeps the rules of any other: none onto itself, and none naming its stencil.
#[test]
fn a_copy_of_samples_keeps_the_rules_of_a_copy() {
    let format = Format::Depth24PlusStencil8;
    let samples = TextureDesc {
        samples: 4,
        usage: TextureUsage::RENDER,
        ..texture_desc(format, 2)
    };
    let made = |r: &mut Recorder| {
        let desc = TextureDesc {
            usage: samples.usage | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            ..samples
        };
        [(); 2].map(|()| r.create_texture(&desc).unwrap())
    };
    let mut r = full();
    let [from, to] = made(&mut r);
    r.copy_texture(&region(&from), &region(&to), extent(2));
    assert_eq!(r.violations, Vec::<String>::new());
    r.copy_texture(&region(&from), &region(&from), extent(2));
    let stencil = |t| TextureRegion {
        stencil: true,
        ..region(t)
    };
    r.copy_texture(&stencil(&from), &region(&to), extent(2));
    r.copy_texture(&region(&from), &stencil(&to), extent(2));
    let named = "a copy between textures naming one aspect of depth and stencil";
    let overlaps = "a copy between overlapping regions of one texture";
    assert_eq!(r.violations, [overlaps, named, named]);
}

/// A raster block needs the feature of the depth range it names and no other: one from minus one is made without a range from
/// zero, and one from zero without a range from minus one.
#[test]
fn a_raster_block_needs_its_own_depth_range_alone() {
    let [zero, minus] = [
        Features::CLIP_DEPTH_ZERO_ONE,
        Features::CLIP_DEPTH_MINUS_ONE,
    ];
    for (has, lacks, depth_minus_one) in [(zero, minus, false), (minus, zero, true)] {
        let mut r = with_caps(|c| {
            c.features.insert(has);
            c.features.remove(lacks);
        });
        let provoking = match r.caps().features.contains(Features::PROVOKING_VERTEX_FIRST) {
            true => ProvokingVertex::First,
            false => ProvokingVertex::Last,
        };
        let desc = |depth_minus_one| RasterDesc {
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
            depth_minus_one,
            sample_mask: !0,
        };
        assert!(r.create_raster(&desc(depth_minus_one)).is_ok(), "{has:?}");
        let refused = r.create_raster(&desc(!depth_minus_one)).err();
        assert_eq!(refused, Some(GpuError::Absent(lacks)));
    }
}

/// A 3D texture is as wide, high and deep as the limit at most, each side by itself.
#[test]
fn each_side_of_a_3d_texture_stays_within_the_limit() {
    let mut r = full();
    let most = r.caps().limits.max_texture_3d;
    let made = |r: &mut Recorder, [width, height, depth_or_layers]: [u32; 3]| {
        r.create_texture(&TextureDesc {
            dimension: TextureDimension::D3,
            width,
            height,
            depth_or_layers,
            usage: TextureUsage::SAMPLE | TextureUsage::COPY_DST,
            ..texture_desc(Format::R8Unorm, 1)
        })
        .map(|_| ())
    };
    for side in 0..3 {
        let mut size = [1; 3];
        size[side] = most;
        assert_eq!(made(&mut r, size), Ok(()), "side {side}");
        size[side] = most + 1;
        let refused = Err(GpuError::Invalid("a texture past the size limits"));
        assert_eq!(made(&mut r, size), refused, "side {side}");
    }
}

/// A block 2 texels wide and 1 high puts each side on its own axis: given Rgbg8Unorm (2 by 1 texels
/// in 4 bytes) through its caps, a 4 by 4 texture's levels are 2 blocks by 4 rows (32 bytes), 1 by
/// 2 (8 bytes) and 1 by 1 (4 bytes). A region at (2, 1), 2 by 2 texels, lands in rows 1 and 2 at
/// byte 4 of each; a block at the 1 by 1 level's corner is inside it; a corner at x = 1 is off the
/// grid; and the 1 by 1 level, one block row high, has no room for a region 2 rows high.
#[test]
fn a_block_wider_than_high_keeps_each_side_on_its_own_axis() {
    let mut r = with_caps(|c| {
        let at = Format::Rgbg8Unorm as usize;
        c.formats.uses[at] = FormatUse::SAMPLE | FormatUse::COPY_OUT;
        // One sample (bit n for 2^n samples).
        c.formats.samples[at] = 1;
    });
    let t = r
        .create_texture(&TextureDesc {
            mip_levels: 3,
            usage: TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            ..texture_desc(Format::Rgbg8Unorm, 4)
        })
        .unwrap();
    let at = |mip, x, y| TextureRegion {
        mip,
        origin: Origin { x, y, z: 0 },
        ..region(&t)
    };
    let size = |width, height| Extent {
        width,
        height,
        depth_or_layers: 1,
    };
    r.write_texture(&at(0, 2, 1), size(2, 2), &[5; 8], 4, 2, WriteMode::Ordered);
    r.write_texture(&at(2, 0, 0), size(2, 1), &[7; 4], 4, 1, WriteMode::Ordered);
    assert_eq!(r.violations, Vec::<String>::new());
    let mut expected = vec![0u8; 44];
    expected[12..16].fill(5);
    expected[20..24].fill(5);
    expected[40..44].fill(7);
    assert_eq!(texture_bytes(&r, t).unwrap(), expected);
    r.write_texture(&at(0, 1, 0), size(2, 1), &[6; 4], 4, 1, WriteMode::Ordered);
    r.write_texture(&at(2, 0, 0), size(2, 2), &[6; 8], 4, 2, WriteMode::Ordered);
    assert_eq!(
        r.violations,
        [
            "a region corner off its block grid",
            "a region outside its level"
        ]
    );
}

/// The copies move a 2 by 1 block format's blocks by their own axes. A 4 by 4 Rgbg8Unorm texture
/// holds bytes 0 to 31, 8 a row; its region at (2, 1), 2 by 2 texels, is bytes 12 to 15 and 20 to
/// 23. Copied out to a buffer at 4 bytes a row and 2 rows a layer, it is those 8 bytes; copied from
/// that buffer to (0, 2) of a second texture, it lands at bytes 16 and 24 there; copied from the
/// first texture to (2, 0) of a third, it lands at bytes 4 and 12 there.
#[test]
fn a_block_wider_than_high_is_copied_by_its_own_axes() {
    fn at(t: &Id, x: u32, y: u32) -> TextureRegion<'_, Recorder> {
        TextureRegion {
            origin: Origin { x, y, z: 0 },
            ..region(t)
        }
    }
    fn side(buffer: &Id) -> CopyBufferTexture<'_, Recorder> {
        CopyBufferTexture {
            buffer,
            offset: 0,
            row_pitch: 4,
            rows_per_layer: 2,
        }
    }
    let mut r = with_caps(|c| {
        let at = Format::Rgbg8Unorm as usize;
        c.formats.uses[at] = FormatUse::SAMPLE | FormatUse::COPY_OUT;
        // One sample (bit n for 2^n samples).
        c.formats.samples[at] = 1;
    });
    let mut make = || {
        r.create_texture(&TextureDesc {
            usage: TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            ..texture_desc(Format::Rgbg8Unorm, 4)
        })
        .unwrap()
    };
    let (a, b, c) = (make(), make(), make());
    let held: Vec<u8> = (0..32).collect();
    r.write_texture(&region(&a), extent(4), &held, 8, 4, WriteMode::Ordered);
    let buf = buffer(&mut r, 8, BufferUsage::COPY_SRC | BufferUsage::COPY_DST);
    let two = Extent {
        width: 2,
        height: 2,
        depth_or_layers: 1,
    };
    r.copy_texture_to_buffer(&at(&a, 2, 1), &side(&buf), two);
    r.copy_buffer_to_texture(&side(&buf), &at(&b, 0, 2), two);
    r.copy_texture(&at(&a, 2, 1), &at(&c, 2, 0), two);
    assert_eq!(r.violations, Vec::<String>::new());
    let moved = [12u8, 13, 14, 15, 20, 21, 22, 23];
    let in_buffer: usize = n(&buf).parse().unwrap();
    assert_eq!(contents(&r).0[in_buffer].as_deref(), Some(&moved[..]));
    let placed = |rows: [usize; 2]| {
        let mut bytes = vec![0u8; 32];
        bytes[rows[0]..rows[0] + 4].copy_from_slice(&moved[..4]);
        bytes[rows[1]..rows[1] + 4].copy_from_slice(&moved[4..]);
        bytes
    };
    assert_eq!(texture_bytes(&r, b).unwrap(), placed([16, 24]));
    assert_eq!(texture_bytes(&r, c).unwrap(), placed([4, 12]));
}

/// A copy between textures of 4 by 4 texel blocks moves whole blocks: two by two of them, of 16 bytes each, land
/// right of the first column and below the first row of a texture three blocks wide and high.
#[test]
fn a_copy_of_blocks_moves_each_to_its_own_place() {
    let mut r = with_caps(|c| {
        let at = Format::Bc3RgbaUnorm as usize;
        c.formats.uses[at] = FormatUse::SAMPLE | FormatUse::COPY_OUT;
        c.formats.samples[at] = 1;
    });
    let [from, into] = [8, 12].map(|side| {
        let made = r.create_texture(&TextureDesc {
            width: side,
            height: side,
            usage: TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
            ..texture_desc(Format::Bc3RgbaUnorm, 4)
        });
        made.unwrap()
    });
    let whole = Extent {
        width: 8,
        height: 8,
        depth_or_layers: 1,
    };
    let data: Vec<u8> = (1..=64).collect();
    r.write_texture(&region(&from), whole, &data, 32, 2, WriteMode::Ordered);
    let mut inner = region(&into);
    (inner.origin.x, inner.origin.y) = (4, 4);
    r.copy_texture(&region(&from), &inner, whole);
    assert_eq!(r.violations, Vec::<String>::new());
    let row = |blocks: &[u8]| [&[0; 16], blocks].concat();
    let want = [row(&[0; 32]), row(&data[..32]), row(&data[32..])].concat();
    assert_eq!(texture_bytes(&r, into), Some(want));
}

/// A copy from a buffer into a 2 by 1 block format uses the buffer's bytes by the format's own
/// axes: a region 2 texels wide and 4 high is 4 rows of one 4-byte block, so at 4 bytes a row it
/// reads bytes 0 to 15. Until it is done, a NoOverwrite write over bytes 12 to 15 is refused, and
/// one over bytes 16 to 19 is taken.
#[test]
fn a_copy_into_a_wide_block_format_uses_the_rows_it_reads() {
    let mut r = with_caps(|c| {
        let at = Format::Rgbg8Unorm as usize;
        c.formats.uses[at] = FormatUse::SAMPLE | FormatUse::COPY_OUT;
        // One sample (bit n for 2^n samples).
        c.formats.samples[at] = 1;
    });
    let t = r
        .create_texture(&TextureDesc {
            usage: TextureUsage::SAMPLE | TextureUsage::COPY_DST,
            ..texture_desc(Format::Rgbg8Unorm, 4)
        })
        .unwrap();
    let buf = buffer(&mut r, 20, BufferUsage::COPY_SRC | BufferUsage::COPY_DST);
    let side = CopyBufferTexture {
        buffer: &buf,
        offset: 0,
        row_pitch: 4,
        rows_per_layer: 4,
    };
    let tall = Extent {
        width: 2,
        height: 4,
        depth_or_layers: 1,
    };
    r.copy_buffer_to_texture(&side, &region(&t), tall);
    assert_eq!(r.violations, Vec::<String>::new());
    r.write_buffer(&buf, 16, &[1; 4], WriteMode::NoOverwrite);
    assert_eq!(r.violations, Vec::<String>::new());
    r.write_buffer(&buf, 12, &[1; 4], WriteMode::NoOverwrite);
    assert_eq!(
        r.violations,
        [format!(
            "a NoOverwrite write over bytes of buffer {} an unfinished command or an ordered \
             write touches",
            n(&buf)
        )]
    );
}

/// Every format this back end holds has blocks of one texel (the format table's).
#[test]
fn every_format_held_has_blocks_of_one_texel() {
    let r = full();
    let held: Vec<usize> = (0..FORMAT_COUNT)
        .filter(|&f| !r.caps().formats.uses[f].is_empty())
        .collect();
    assert!(held.contains(&(Format::Rgba8Unorm as usize)));
    for f in held {
        let (width, height, _) = FORMAT_FACTS[f].block;
        assert_eq!((width, height), (1, 1), "format {f}");
    }
}

/// Every depth and stencil format is held, as a depth-stencil attachment (WebGPU's
/// `depth32float-stencil8` included, which the recording back end declares).
#[test]
fn every_depth_and_stencil_format_is_held() {
    let r = full();
    for format in [
        Format::Stencil8,
        Format::Depth16Unorm,
        Format::Depth24Plus,
        Format::Depth24PlusStencil8,
        Format::Depth32Float,
        Format::Depth32FloatStencil8,
    ] {
        assert!(
            r.caps().formats.uses[format as usize].contains(FormatUse::DEPTH_STENCIL),
            "{format:?}"
        );
    }
}

/// Integer colour formats, signed or not, are never filtered, blended or resolved (WebGPU); the
/// recording back end holds `r32sint` and `r32uint` among them.
#[test]
fn integer_formats_are_never_filtered_blended_or_resolved() {
    let r = full();
    let never = FormatUse::FILTER | FormatUse::BLEND | FormatUse::RESOLVE;
    for (f, facts) in FORMAT_FACTS.iter().enumerate() {
        let uses = r.caps().formats.uses[f];
        if matches!(facts.kind, FormatKind::Uint | FormatKind::Sint) {
            assert!(!uses.intersects(never), "format {f}: {uses:?}");
        }
    }
    for format in [Format::R32Sint, Format::R32Uint] {
        assert!(r.caps().formats.uses[format as usize].contains(FormatUse::RENDER));
    }
}

/// The formats a surface presents are WebGPU's two 8-bit canvas formats.
#[test]
fn rgba8_and_bgra8_unorm_present() {
    let r = full();
    let presented: Vec<usize> = (0..FORMAT_COUNT)
        .filter(|&f| r.caps().formats.uses[f].contains(FormatUse::PRESENT))
        .collect();
    assert_eq!(
        presented,
        [Format::Rgba8Unorm as usize, Format::Bgra8Unorm as usize]
    );
}

#[test]
fn a_texture_is_multisampled_exactly_where_the_program_reads_one() {
    for (fragment, binding, samples) in [("loads", 32, 4), ("loads_sample", 33, 1)] {
        let mismatch = format!(
            "a texture at (0, {binding}) multisampled where the program's is not, or the reverse"
        );
        let mut d = Drawing::new();
        let t = if samples > 1 {
            multisampled(&mut d.r, Format::Rgba8Unorm, 2).unwrap()
        } else {
            texture(&mut d.r, Format::Rgba8Unorm, 2, ALL)
        };
        let v = view(&mut d.r, &t, Format::Rgba8Unorm);
        let set =
            d.r.create_binding_set(&[BindingEntry {
                binding,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&v),
            }])
            .unwrap();
        let p = d.program(fragment);
        d.begin();
        d.draw(&p, Some(&set), Topology::TriangleList, false);
        d.refused(&mismatch);
    }
}

#[test]
fn buffers_and_textures_stay_within_the_size_limits() {
    let mut r = with_caps(|c| {
        c.limits.max_buffer_size = 64;
        c.limits.max_texture_2d = 8;
        c.limits.max_texture_cube = 4;
        c.limits.max_texture_3d = 2;
        c.limits.max_texture_layers = 6;
    });
    let buffer = |size| BufferDesc {
        size,
        usage: COPIES,
        intent: MapIntent::Rarely,
    };
    assert!(r.create_buffer(&buffer(64)).is_ok());
    assert_eq!(
        r.create_buffer(&buffer(65)),
        Err(GpuError::Invalid("buffer larger than the limit"))
    );
    let desc = |dimension, width, height, depth_or_layers, cube| TextureDesc {
        dimension,
        format: Format::Rgba8Unorm,
        width,
        height,
        depth_or_layers,
        mip_levels: 1,
        samples: 1,
        usage: ALL,
        cube,
        reinterpret: false,
    };
    use TextureDimension::{D2, D3};
    for fits in [
        desc(D2, 8, 8, 6, false),
        desc(D2, 4, 4, 6, true),
        desc(D3, 2, 2, 2, false),
    ] {
        assert!(r.create_texture(&fits).is_ok(), "{fits:?}");
    }
    for past in [
        desc(D2, 9, 1, 1, false),
        desc(D2, 1, 9, 1, false),
        desc(D2, 1, 1, 7, false),
        desc(D2, 8, 8, 6, true),
        desc(D3, 3, 1, 1, false),
        desc(D3, 1, 1, 3, false),
    ] {
        assert_eq!(
            r.create_texture(&past),
            Err(GpuError::Invalid("a texture past the size limits")),
            "{past:?}"
        );
    }
}

#[test]
fn vertex_layouts_stay_within_the_limits() {
    let mut r = with_caps(|c| {
        c.limits.vertex_streams = 2;
        c.limits.vertex_attributes = 2;
        c.limits.max_vertex_stride = 16;
    });
    let stream = |stride| {
        Some(VertexStream {
            stride,
            step: StepMode::Vertex,
        })
    };
    let attribute = |location, stream| {
        Some(VertexAttribute {
            location,
            stream,
            offset: 0,
            format: VertexFormat::Float32x2,
        })
    };
    let layout = |streams: &[(usize, u32)], attributes: &[(u32, u8)]| {
        let mut desc = VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        };
        for &(at, stride) in streams {
            desc.streams[at] = stream(stride);
        }
        for (slot, &(location, s)) in desc.attributes.iter_mut().zip(attributes) {
            *slot = attribute(location, s);
        }
        desc
    };
    assert!(
        r.create_vertex_layout(&layout(&[(1, 16)], &[(0, 1), (1, 1)]))
            .is_ok()
    );
    let more = Err(GpuError::Invalid(
        "a vertex layout of more streams or attributes than the limits",
    ));
    assert_eq!(r.create_vertex_layout(&layout(&[(2, 8)], &[(0, 2)])), more);
    assert_eq!(
        r.create_vertex_layout(&layout(&[(0, 8)], &[(0, 0), (1, 0), (2, 0)])),
        more
    );
    assert_eq!(
        r.create_vertex_layout(&layout(&[(0, 20)], &[(0, 0)])),
        Err(GpuError::Invalid("a vertex stride past the limit"))
    );
}

#[test]
fn samplers_stay_within_the_anisotropy_limit() {
    let mut r = full();
    let sampler = |anisotropy| SamplerDesc {
        min: Filter::Linear,
        mag: Filter::Linear,
        mip: Filter::Linear,
        address: [AddressMode::Clamp; 3],
        lod_range: [0.0f32.to_bits(), 32.0f32.to_bits()],
        anisotropy,
        compare: None,
        border: BorderColor::TransparentBlack,
    };
    let most = r.caps().limits.max_anisotropy;
    assert!(r.create_sampler(&sampler(most)).is_ok());
    assert_eq!(
        r.create_sampler(&sampler(most + 1)),
        Err(GpuError::Invalid("a sampler's anisotropy past the limit"))
    );
}

#[test]
fn a_programs_vertex_outputs_stay_within_the_inter_stage_limit() {
    let mut d = Drawing::with_caps(|c| c.limits.inter_stage_slots = 1);
    d.program_of("vs_out", "plain");
    let mut d = Drawing::with_caps(|c| c.limits.inter_stage_slots = 0);
    let module = naga::front::wgsl::parse_str(PROGRAM).unwrap();
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::MULTISAMPLED_SHADING,
    )
    .validate(&module)
    .unwrap();
    let v =
        d.r.create_shader(&ShaderModule {
            module,
            info,
            entry_point: "vs_out".into(),
            stage: ShaderStage::Vertex,
            key: *blake3::hash(b"vs_out").as_bytes(),
        })
        .unwrap();
    assert_eq!(
        d.r.create_program(&Program::Render {
            vertex: &v,
            fragment: None,
        }),
        Err(GpuError::Invalid(
            "vertex outputs past the inter-stage limit"
        ))
    );
}

#[test]
fn passes_stay_within_the_colour_target_limits() {
    let mut d = Drawing::with_caps(|c| c.limits.color_targets = 1);
    let other = texture(&mut d.r, Format::Rgba8Unorm, 2, ALL);
    let other = view(&mut d.r, &other, Format::Rgba8Unorm);
    let v = d.target_view;
    d.r.begin_pass(&pass_of([color(&v), color(&other)]));
    d.refused("a colour attachment past the limit");

    // WebGPU's own example of the bytes of a sample ("Calculating color attachment bytes per sample"): 1, from 4 on 4, 8, 16 and 1.
    let example = [
        Format::R8Unorm,
        Format::R32Float,
        Format::Rgba8Unorm,
        Format::Rgba32Float,
        Format::R8Unorm,
    ];
    assert_eq!(Format::color_target_bytes(example), Some(33));
    // Bytes a sample counted as `color_target_bytes` counts them: `rgba8unorm` as 8, and
    // `r32float` from a multiple of 4 after `r8unorm`'s 1.
    for (pair, limit) in [
        ([Format::Rgba8Unorm, Format::Rgba8Unorm], 16),
        ([Format::R8Unorm, Format::R32Float], 8),
    ] {
        assert_eq!(Format::color_target_bytes(pair), Some(limit));
        for (limit, fits) in [(limit - 1, false), (limit, true)] {
            let mut d = Drawing::with_caps(|c| c.limits.color_bytes_per_sample = limit);
            let [a, b] = pair.map(|f| {
                let t = texture(&mut d.r, f, 2, ALL);
                view(&mut d.r, &t, f)
            });
            d.r.begin_pass(&pass_of([color(&a), color(&b)]));
            if fits {
                assert!(d.r.violations.is_empty(), "{:?}", d.r.violations);
            } else {
                d.refused("colour attachments of more bytes a sample than the limit");
            }
        }
    }
}

#[test]
fn a_draws_bindings_stay_within_the_limits_per_stage() {
    let mut d = Drawing::with_caps(|c| c.limits.uniform_buffers_per_stage = 1);
    let b = buffer(&mut d.r, 512, BufferUsage::UNIFORM);
    let mut set = |stages, binding| {
        d.r.create_binding_set(&[BindingEntry {
            binding,
            stages,
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &b,
                offset: 256,
                size: 16,
            }),
        }])
        .unwrap()
    };
    let (vertex, fragment, also) = (
        set(StageSet::VERTEX, 0),
        set(StageSet::FRAGMENT, 0),
        set(StageSet::FRAGMENT, 1),
    );
    let p = d.program("colored");
    d.begin();
    // One for each stage fits.
    let list = Topology::TriangleList;
    let sets = |other| [Some(&fragment), Some(other), None, None];
    d.draw_sets(&p, sets(&vertex), list, false, |_, _| {});
    assert!(d.r.violations.is_empty());
    d.draw_sets(&p, sets(&also), list, false, |_, _| {});
    d.refused("bindings of one stage past a limit per stage");
}

#[test]
fn texture_writes_take_pitches_covering_the_region() {
    let short = "write or copy pitch smaller than the region";
    let mut r = full();
    let t = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    let ds = texture(&mut r, Format::Depth24PlusStencil8, 2, ALL);
    let b = buffer(&mut r, 64, COPIES);
    // A row of two texels is 8 bytes; two rows per layer.
    r.write_texture(&region(&t), extent(2), &[0; 16], 8, 2, WriteMode::Ordered);
    assert!(r.violations.is_empty());
    r.write_texture(&region(&t), extent(2), &[0; 16], 4, 2, WriteMode::Ordered);
    r.write_texture(&region(&t), extent(2), &[0; 16], 8, 1, WriteMode::Ordered);
    let from = |row_pitch| CopyBufferTexture {
        buffer: &b,
        offset: 0,
        row_pitch,
        rows_per_layer: 2,
    };
    r.copy_buffer_to_texture(&from(4), &region(&t), extent(2));
    // The stencil aspect moves one byte a texel: a row of two is 2 bytes.
    let stencil = TextureRegion {
        stencil: true,
        ..region(&ds)
    };
    r.write_texture(&stencil, extent(2), &[0; 4], 1, 2, WriteMode::Ordered);
    r.write_texture(&stencil, extent(2), &[0; 4], 2, 1, WriteMode::Ordered);
    assert_eq!(r.violations, [short; 5]);
    r.violations.clear();
    r.write_texture(&stencil, extent(2), &[0; 4], 2, 2, WriteMode::Ordered);
    assert!(r.violations.is_empty());
    // The data covers the region too: three bytes for two rows of two.
    r.write_texture(&stencil, extent(2), &[0; 3], 2, 2, WriteMode::Ordered);
    assert_eq!(r.violations, ["data shorter than the region"]);
}

#[test]
fn colour_attachments_have_colour_formats() {
    let mut r = full();
    let t = texture(&mut r, Format::Depth32Float, 2, ALL);
    let v = view(&mut r, &t, Format::Depth32Float);
    r.begin_pass(&pass_of([color(&v)]));
    assert_eq!(r.violations, ["a depth format as a colour attachment"]);
}

#[test]
fn textures_are_of_held_formats_and_not_empty() {
    let mut r = with_caps(|c| c.formats.uses[Format::R8Unorm as usize] = FormatUse::empty());
    let desc = TextureDesc {
        dimension: TextureDimension::D2,
        format: Format::Rgba8Unorm,
        width: 2,
        height: 2,
        depth_or_layers: 1,
        mip_levels: 1,
        samples: 1,
        usage: ALL,
        cube: false,
        reinterpret: false,
    };
    assert_eq!(
        r.create_texture(&TextureDesc {
            format: Format::R8Unorm,
            ..desc
        }),
        Err(GpuError::Invalid(
            "texture of a format this back end does not hold"
        ))
    );
    for empty in [
        TextureDesc { width: 0, ..desc },
        TextureDesc { height: 0, ..desc },
        TextureDesc {
            depth_or_layers: 0,
            ..desc
        },
        TextureDesc {
            mip_levels: 0,
            ..desc
        },
    ] {
        assert_eq!(
            r.create_texture(&empty),
            Err(GpuError::Invalid("empty texture")),
            "{empty:?}"
        );
    }
    assert_eq!(
        r.create_texture(&TextureDesc {
            cube: true,
            depth_or_layers: 4,
            ..desc
        }),
        Err(GpuError::Invalid(
            "cube texture that is not 2D and square with whole cubes of layers"
        ))
    );
    assert!(
        r.create_texture(&TextureDesc {
            cube: true,
            depth_or_layers: 12,
            ..desc
        })
        .is_ok()
    );
}

#[test]
fn cube_textures_are_square_and_levels_end_at_the_full_chain() {
    let mut r = full();
    let cube = TextureDesc {
        cube: true,
        depth_or_layers: 6,
        ..texture_desc(Format::Rgba8Unorm, 4)
    };
    assert!(r.create_texture(&cube).is_ok());
    for wrong in [
        TextureDesc { height: 2, ..cube },
        TextureDesc {
            dimension: TextureDimension::D3,
            ..cube
        },
    ] {
        assert_eq!(
            r.create_texture(&wrong),
            Err(GpuError::Invalid(
                "cube texture that is not 2D and square with whole cubes of layers"
            )),
            "{wrong:?}"
        );
    }
    // 4x4 has three levels; a 2x8 2D array four, its layers not counting; a 4x4x16 3D texture five.
    let square = texture_desc(Format::Rgba8Unorm, 4);
    let tall = TextureDesc {
        width: 2,
        height: 8,
        depth_or_layers: 16,
        ..square
    };
    let deep = TextureDesc {
        dimension: TextureDimension::D3,
        depth_or_layers: 16,
        ..square
    };
    for (desc, chain) in [(square, 3), (tall, 4), (deep, 5)] {
        assert!(
            r.create_texture(&TextureDesc {
                mip_levels: chain,
                ..desc
            })
            .is_ok(),
            "{desc:?}"
        );
        for past in [chain + 1, 40] {
            assert_eq!(
                r.create_texture(&TextureDesc {
                    mip_levels: past,
                    ..desc
                }),
                Err(GpuError::Invalid("more levels than the full chain")),
                "{desc:?} {past}"
            );
        }
    }
}

#[test]
fn view_dimensions_fit_their_texture_and_layers() {
    let mut r = full();
    let array = shaped(&mut r, TextureDimension::D2, 4, 12, 1);
    let cube = r
        .create_texture(&TextureDesc {
            cube: true,
            depth_or_layers: 12,
            ..texture_desc(Format::Rgba8Unorm, 4)
        })
        .unwrap();
    let volume = shaped(&mut r, TextureDimension::D3, 4, 4, 1);
    let desc = |dimension, layer_count| TextureViewDesc {
        format: Format::Rgba8Unorm,
        dimension,
        base_mip: 0,
        mip_count: 1,
        base_layer: 0,
        layer_count,
        stencil: false,
    };
    use ViewDimension::*;
    let fitting = [
        (&array, desc(D2, 1)),
        (&array, desc(D2Array, 3)),
        (&cube, desc(D2, 1)),
        (&cube, desc(D2Array, 12)),
        (&cube, desc(Cube, 6)),
        (&cube, desc(CubeArray, 12)),
        (&volume, desc(D3, 1)),
    ];
    for (t, view) in fitting {
        assert!(r.create_view(t, &view).is_ok(), "{view:?}");
    }
    let unfitting = [
        (&array, desc(D2, 3)),
        (&array, desc(Cube, 6)),
        (&array, desc(CubeArray, 12)),
        (&array, desc(D3, 1)),
        (&cube, desc(Cube, 4)),
        (&cube, desc(CubeArray, 8)),
        (&volume, desc(D2, 1)),
        (&volume, desc(D2Array, 1)),
        (&volume, desc(Cube, 1)),
    ];
    for (t, view) in unfitting {
        assert_eq!(
            r.create_view(t, &view),
            Err(GpuError::Invalid(
                "view dimension that does not fit its texture and layers"
            )),
            "{view:?}"
        );
    }
}

#[test]
fn views_cover_at_least_one_level_and_layer_inside_the_texture() {
    let mut r = full();
    let t = shaped(&mut r, TextureDimension::D2, 4, 2, 2);
    let desc = TextureViewDesc {
        format: Format::Rgba8Unorm,
        dimension: ViewDimension::D2Array,
        base_mip: 0,
        mip_count: 2,
        base_layer: 0,
        layer_count: 2,
        stencil: false,
    };
    assert!(r.create_view(&t, &desc).is_ok());
    for outside in [
        TextureViewDesc {
            base_layer: 1,
            ..desc
        },
        TextureViewDesc {
            mip_count: 0,
            ..desc
        },
        TextureViewDesc {
            layer_count: 0,
            ..desc
        },
    ] {
        assert_eq!(
            r.create_view(&t, &outside),
            Err(GpuError::Invalid("view range outside the texture")),
            "{outside:?}"
        );
    }
}

#[test]
fn depth_bounds_and_border_and_mirror_once_samplers_are_absent() {
    let mut r = full();
    assert_eq!(
        r.create_depth_stencil(&DepthStencilDesc {
            depth_compare: None,
            depth_write: false,
            stencil: None,
            stencil_read_mask: [0xff; 2],
            stencil_write_mask: [0xff; 2],
            depth_bounds: Some([0.0f32.to_bits(), 1.0f32.to_bits()]),
        }),
        Err(GpuError::Absent(Features::DEPTH_BOUNDS))
    );
    // Each mode names the feature it needs, and only that one.
    for (address, absent) in [
        (
            [AddressMode::Clamp, AddressMode::Clamp, AddressMode::Border],
            Features::BORDER_COLOR,
        ),
        (
            [
                AddressMode::MirrorOnce,
                AddressMode::Clamp,
                AddressMode::Clamp,
            ],
            Features::MIRROR_ONCE,
        ),
        (
            [
                AddressMode::Border,
                AddressMode::MirrorOnce,
                AddressMode::Clamp,
            ],
            Features::BORDER_COLOR | Features::MIRROR_ONCE,
        ),
    ] {
        assert_eq!(
            r.create_sampler(&SamplerDesc {
                min: Filter::Nearest,
                mag: Filter::Nearest,
                mip: Filter::Nearest,
                address,
                lod_range: [0.0f32.to_bits(), 32.0f32.to_bits()],
                anisotropy: 1,
                compare: None,
                border: BorderColor::TransparentBlack,
            }),
            Err(GpuError::Absent(absent)),
            "{address:?}"
        );
    }
}

#[test]
fn storage_bindings_need_storage_usage() {
    let mut r = full();
    let b = buffer(&mut r, 256, BufferUsage::UNIFORM);
    assert_eq!(
        r.create_binding_set(&[BindingEntry {
            binding: 160,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::StorageBuffer {
                range: BufferRange {
                    buffer: &b,
                    offset: 0,
                    size: 16,
                },
                writable: false,
            },
        }]),
        Err(GpuError::Invalid(
            "a storage binding of a buffer without STORAGE"
        ))
    );
}

#[test]
fn texture_writes_carry_the_whole_region() {
    let mut r = full();
    let t = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    r.write_texture(&region(&t), extent(2), &[0; 15], 8, 2, WriteMode::Ordered);
    assert_eq!(r.violations, ["data shorter than the region"]);
}

#[test]
fn passes_and_queries_end_only_where_they_began() {
    let mut r = full();
    r.end_pass();
    assert_eq!(r.violations, ["end_pass without a pass"]);
    let mut r = full();
    r.end_query();
    assert_eq!(r.violations, ["end_query outside a pass"]);
}

#[test]
fn query_sets_of_absent_kinds_are_refused() {
    let mut r = full();
    assert_eq!(
        r.create_query_set(QueryKind::Occlusion, 1),
        Err(GpuError::Absent(Features::OCCLUSION_COUNT))
    );
    let mut r = with_caps(|c| c.features.remove(Features::TIMESTAMPS));
    assert_eq!(
        r.create_query_set(QueryKind::Timestamp, 1),
        Err(GpuError::Absent(Features::TIMESTAMPS))
    );
}

#[test]
fn queries_are_read_from_inside_their_set_outside_a_pass() {
    let refused = "read_queries of a range outside a live set, or inside a pass";
    let mut d = Drawing::new();
    let set = d.r.create_query_set(QueryKind::OcclusionAny, 2).unwrap();
    assert!(d.r.read_queries(&set, 0, 2).is_ok());
    assert!(d.r.read_queries(&set, 1, 2).is_err());
    assert_eq!(d.r.violations, [refused]);
    let mut d = Drawing::new();
    let set = d.r.create_query_set(QueryKind::OcclusionAny, 2).unwrap();
    d.begin();
    assert!(d.r.read_queries(&set, 0, 1).is_err());
    assert_eq!(d.r.violations, [refused]);
}

#[test]
fn buffer_copies_and_clears_stay_inside_their_buffers() {
    type Copies = fn(&mut Recorder, &Id, &Id, &Id);
    let cases: [(&str, Copies); 6] = [
        ("copy from past the buffer's end", |r, a, b, _| {
            r.copy_buffer(a, 12, b, 0, 8)
        }),
        ("copy to past the buffer's end", |r, a, b, _| {
            r.copy_buffer(a, 0, b, 12, 8)
        }),
        ("copy from past the buffer's end", |r, a, _, t| {
            let from = CopyBufferTexture {
                buffer: a,
                offset: 20,
                row_pitch: 8,
                rows_per_layer: 2,
            };
            r.copy_buffer_to_texture(&from, &region(t), extent(2))
        }),
        ("data shorter than the region", |r, a, _, t| {
            let from = CopyBufferTexture {
                buffer: a,
                offset: 4,
                row_pitch: 8,
                rows_per_layer: 2,
            };
            r.copy_buffer_to_texture(&from, &region(t), extent(2))
        }),
        ("copy to past the buffer's end", |r, a, _, t| {
            let to = CopyBufferTexture {
                buffer: a,
                offset: 4,
                row_pitch: 8,
                rows_per_layer: 2,
            };
            r.copy_texture_to_buffer(&region(t), &to, extent(2))
        }),
        ("clear past the buffer's end", |r, a, _, _| {
            r.clear_buffer(a, 8, 12, &[0])
        }),
    ];
    for (violation, f) in cases {
        let mut r = full();
        let a = buffer(&mut r, 16, COPIES);
        let b = buffer(&mut r, 16, COPIES);
        let t = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
        f(&mut r, &a, &b, &t);
        assert_eq!(r.violations, [violation]);
    }
}

#[test]
fn a_surface_gives_a_texture_once_configured() {
    let mut r = full();
    let s = r.create_surface(1).unwrap();
    assert_eq!(
        r.current_texture(&s),
        Err(GpuError::Invalid(
            "current_texture of an unconfigured surface"
        ))
    );
}

#[test]
fn bindings_hold_the_kind_of_resource_the_program_reads() {
    // Each binding holds a texture (true) or a uniform buffer (false): a buffer where a texture is
    // read, a texture where a buffer is, a texture where a sampler is.
    type Case = (&'static str, &'static [(u32, bool)], &'static str);
    let cases: [Case; 3] = [
        ("loads", &[(32, false)], "no texture at (0, 32)"),
        ("colored", &[(0, true)], "no buffer at group 0 binding 0"),
        (
            "sampled",
            &[(32, true), (16, true)],
            "no sampler at (0, 16)",
        ),
    ];
    for (fragment, bindings, violation) in cases {
        let mut d = Drawing::new();
        let b = buffer(&mut d.r, 256, BufferUsage::UNIFORM);
        let t = texture(&mut d.r, Format::Rgba8Unorm, 2, ALL);
        let v = view(&mut d.r, &t, Format::Rgba8Unorm);
        let entries: Vec<_> = bindings
            .iter()
            .map(|&(binding, texture)| BindingEntry {
                binding,
                stages: StageSet::FRAGMENT,
                resource: if texture {
                    BindingResource::Texture(&v)
                } else {
                    BindingResource::UniformBuffer(BufferRange {
                        buffer: &b,
                        offset: 0,
                        size: 16,
                    })
                },
            })
            .collect();
        let set = d.r.create_binding_set(&entries).unwrap();
        let p = d.program(fragment);
        d.begin();
        d.draw(&p, Some(&set), Topology::TriangleList, false);
        d.refused(violation);
    }
}

#[test]
fn buffer_and_texture_bindings_take_the_program_declarations_kind() {
    fn storage(b: &Id, writable: bool) -> BindingResource<'_, Recorder> {
        BindingResource::StorageBuffer {
            range: BufferRange {
                buffer: b,
                offset: 0,
                size: 32,
            },
            writable,
        }
    }
    fn uniform(b: &Id) -> BindingResource<'_, Recorder> {
        BindingResource::UniformBuffer(BufferRange {
            buffer: b,
            offset: 0,
            size: 32,
        })
    }
    type Make = for<'a> fn(&'a Id, &'a Id, &'a Id, &'a Id) -> BindingResource<'a, Recorder>;
    // The resources: a buffer, an `r32uint` view, a one-layer 2D array view of `rgba8unorm`, and a
    // `rgba8unorm` 2D view.
    let cases: [(&str, u32, Make, &str); 6] = [
        (
            "colored",
            0,
            |b, _, _, _| storage(b, false),
            "a storage buffer at group 0 binding 0, a uniform block in the program",
        ),
        (
            "first_element",
            160,
            |b, _, _, _| uniform(b),
            "a uniform buffer at group 0 binding 160, a storage block in the program",
        ),
        (
            "first_element",
            160,
            |b, _, _, _| storage(b, true),
            "a storage buffer at group 0 binding 160 writable where the program's block is not, or the reverse",
        ),
        (
            "loads",
            32,
            |_, u, _, _| BindingResource::Texture(u),
            "a R32Uint view at (0, 32) where the program reads another sample type",
        ),
        (
            "loads",
            32,
            |_, _, a, _| BindingResource::Texture(a),
            "a view at (0, 32) of another dimension than the program reads",
        ),
        (
            "compared",
            34,
            |_, _, _, c| BindingResource::Texture(c),
            "a Rgba8Unorm view at (0, 34) where the program reads another sample type",
        ),
    ];
    for (fragment, binding, make, violation) in cases {
        let mut d = Drawing::new();
        let b = buffer(&mut d.r, 256, BufferUsage::UNIFORM | BufferUsage::STORAGE);
        let u = texture(&mut d.r, Format::R32Uint, 2, ALL);
        let u = view(&mut d.r, &u, Format::R32Uint);
        let c = texture(&mut d.r, Format::Rgba8Unorm, 2, ALL);
        let a =
            d.r.create_view(
                &c,
                &TextureViewDesc {
                    format: Format::Rgba8Unorm,
                    dimension: ViewDimension::D2Array,
                    base_mip: 0,
                    mip_count: 1,
                    base_layer: 0,
                    layer_count: 1,
                    stencil: false,
                },
            )
            .unwrap();
        let c = view(&mut d.r, &c, Format::Rgba8Unorm);
        let set =
            d.r.create_binding_set(&[BindingEntry {
                binding,
                stages: StageSet::FRAGMENT,
                resource: make(&b, &u, &a, &c),
            }])
            .unwrap();
        let p = d.program(fragment);
        d.begin();
        d.draw(&p, Some(&set), Topology::TriangleList, false);
        d.refused(violation);
    }
}

#[test]
fn draw_ranges_end_within_a_u32() {
    let range = "a draw's range past the largest vertex, index or instance";
    let vertices = |first, first_instance| DrawRange::Vertices {
        first,
        count: 3,
        first_instance,
        instances: 2,
    };
    let indexed = |first, first_instance| DrawRange::Indexed {
        first,
        count: 3,
        base_vertex: 0,
        first_instance,
        instances: 2,
    };
    // One of nothing lies anywhere.
    for (count, instances) in [(0, 1), (3, 0)] {
        let nothing: DrawRange<'_, Recorder> = DrawRange::Vertices {
            first: u32::MAX,
            count,
            first_instance: u32::MAX,
            instances,
        };
        assert!(
            !nothing.overflows(),
            "{count} vertices, {instances} instances"
        );
    }
    let cases = [
        vertices(u32::MAX - 1, 0),
        vertices(0, u32::MAX),
        indexed(u32::MAX - 1, 0),
        indexed(0, u32::MAX),
    ];
    for r in cases {
        let mut d = Drawing::new();
        let p = d.program("plain");
        d.begin();
        d.draw_with(&p, None, Topology::TriangleList, false, |c, spare| {
            if matches!(r, DrawRange::Indexed { .. }) {
                c.index = Some(IndexBinding {
                    buffer: spare,
                    offset: 0,
                    format: IndexFormat::U16,
                });
            }
            c.range = r;
        });
        d.refused(range);
    }
}

#[test]
fn draws_read_vertices_and_indices_inside_their_buffers() {
    // The spare buffer's 8 bytes hold one vertex of two floats: vertex 2 starts past them, vertex 1
    // at their end has none of its bytes.
    let cases: [(&str, u64); 2] = [
        ("a vertex past the buffer's end", 2),
        ("a vertex read past the buffer's end", 0),
    ];
    for (violation, first) in cases {
        let mut d = Drawing::new();
        d.vertices = d.spare;
        let p = d.program("plain");
        d.begin();
        d.draw_with(&p, None, Topology::TriangleList, false, |c, _| {
            c.range = DrawRange::Vertices {
                first: first as u32,
                count: 3,
                first_instance: 0,
                instances: 1,
            }
        });
        d.refused(violation);
    }
    let indexed = |count| DrawRange::Indexed {
        first: 0,
        count,
        base_vertex: 0,
        first_instance: 0,
        instances: 1,
    };
    let mut d = Drawing::new();
    let p = d.program("plain");
    d.begin();
    d.draw_with(&p, None, Topology::TriangleList, false, |c, _| {
        c.range = indexed(3)
    });
    d.refused("an indexed draw without indices");
    // Five 16-bit indices are 10 bytes.
    let mut d = Drawing::new();
    let p = d.program("plain");
    d.begin();
    d.draw_with(&p, None, Topology::TriangleList, false, |c, spare| {
        c.index = Some(IndexBinding {
            buffer: spare,
            offset: 0,
            format: IndexFormat::U16,
        });
        c.range = indexed(6);
    });
    d.refused("an index past the buffer's end");
}

#[test]
fn an_indexed_draw_fetching_past_a_stream_is_dropped_whole() {
    // The 24 bytes of vertices hold vertices 0 to 2; vertex 3 starts at their end.
    for (last, dropped) in [(2u16, 0), (3, 1)] {
        let mut d = Drawing::new();
        let indices: Vec<u8> = [0u16, 1, last, 0]
            .iter()
            .flat_map(|i| i.to_le_bytes())
            .collect();
        d.r.write_buffer(&d.spare, 0, &indices, WriteMode::Ordered);
        let before = texture_bytes(&d.r, d.target);
        let p = d.program("plain");
        d.begin();
        d.draw_with(&p, None, Topology::TriangleList, false, |c, spare| {
            c.index = Some(IndexBinding {
                buffer: spare,
                offset: 0,
                format: IndexFormat::U16,
            });
            c.range = DrawRange::Indexed {
                first: 0,
                count: 3,
                base_vertex: 0,
                first_instance: 0,
                instances: 1,
            };
        });
        d.r.end_pass();
        assert!(d.r.violations.is_empty(), "{:?}", d.r.violations);
        assert_eq!(d.r.dropped_draws, dropped, "index {last}");
        assert_eq!(
            texture_bytes(&d.r, d.target) == before,
            dropped == 1,
            "index {last}"
        );
    }
}

/// A stream no attribute reads is never fetched, so an indexed draw reaching past the end of its
/// buffer is drawn, not dropped: positions from stream 0, and stream 1 bound to 4 bytes with a
/// stride of 64 and no attribute, indices 0 to 2.
#[test]
fn an_indexed_draw_is_not_dropped_for_a_stream_no_attribute_reads() {
    let mut d = Drawing::new();
    let mut desc = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    desc.streams[0] = Some(VertexStream {
        stride: 8,
        step: StepMode::Vertex,
    });
    desc.streams[1] = Some(VertexStream {
        stride: 64,
        step: StepMode::Vertex,
    });
    desc.attributes[0] = Some(VertexAttribute {
        location: 0,
        stream: 0,
        offset: 0,
        format: VertexFormat::Float32x2,
    });
    let layout = d.r.create_vertex_layout(&desc).unwrap();
    let short = buffer(&mut d.r, 4, BufferUsage::VERTEX);
    let indices: Vec<u8> = [0u16, 1, 2, 0]
        .iter()
        .flat_map(|i| i.to_le_bytes())
        .collect();
    d.r.write_buffer(&d.spare, 0, &indices, WriteMode::Ordered);
    let p = d.program("plain");
    d.begin();
    let viewport = [Viewport {
        x: 0f32.to_bits(),
        y: 0f32.to_bits(),
        width: 2f32.to_bits(),
        height: 2f32.to_bits(),
        min_depth: 0f32.to_bits(),
        max_depth: 1f32.to_bits(),
    }];
    let streams = [
        Some(VertexBinding {
            buffer: &d.vertices,
            offset: 0,
        }),
        Some(VertexBinding {
            buffer: &short,
            offset: 0,
        }),
    ];
    d.r.draw(&DrawCall {
        program: &p,
        blend: &d.blend,
        depth_stencil: &d.depth,
        raster: &d.raster,
        vertex_layout: &layout,
        bindings: [None; MAX_BINDING_SETS],
        vertex_buffers: &streams,
        index: Some(IndexBinding {
            buffer: &d.spare,
            offset: 0,
            format: IndexFormat::U16,
        }),
        topology: Topology::TriangleList,
        restart: false,
        viewports: &viewport,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: DrawRange::Indexed {
            first: 0,
            count: 3,
            base_vertex: 0,
            first_instance: 0,
            instances: 1,
        },
    });
    d.r.end_pass();
    assert!(d.r.violations.is_empty(), "{:?}", d.r.violations);
    assert_eq!(d.r.dropped_draws, 0);
    assert_eq!(texture_bytes(&d.r, d.target).unwrap(), [255; 16]);
}

#[test]
fn an_indexed_draw_fetching_past_a_stream_still_reads_no_subresource_it_writes() {
    let mut d = Drawing::new();
    let p = d.program("loads");
    let target_view = d.target_view;
    let set =
        d.r.create_binding_set(&[BindingEntry {
            binding: 32,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&target_view),
        }])
        .unwrap();
    let indices: Vec<u8> = [0u16, 1, 3, 0]
        .iter()
        .flat_map(|i| i.to_le_bytes())
        .collect();
    d.r.write_buffer(&d.spare, 0, &indices, WriteMode::Ordered);
    d.begin();
    d.draw_with(&p, Some(&set), Topology::TriangleList, false, |c, spare| {
        c.index = Some(IndexBinding {
            buffer: spare,
            offset: 0,
            format: IndexFormat::U16,
        });
        c.range = DrawRange::Indexed {
            first: 0,
            count: 3,
            base_vertex: 0,
            first_instance: 0,
            instances: 1,
        };
    });
    assert_eq!(d.r.dropped_draws, 0);
    d.refused("a subresource bound for reading while it is a written attachment");
}

/// A recording back end with its pass begun, the program to draw and the binding set to draw with.
type Prepared = (Drawing, Id, Option<Id>);

/// Begins `d`'s pass with the program of `fragment` and no binding set.
fn begun(mut d: Drawing, fragment: &str) -> Prepared {
    let p = d.program(fragment);
    d.begin();
    (d, p, None)
}

/// As [`begun`], with a set binding at `binding` a texture view or 16 bytes of a read-only storage
/// buffer.
fn begun_with(
    mut d: Drawing,
    fragment: &str,
    binding: u32,
    resource: Id,
    texture: bool,
) -> Prepared {
    let set =
        d.r.create_binding_set(&[BindingEntry {
            binding,
            stages: StageSet::FRAGMENT,
            resource: if texture {
                BindingResource::Texture(&resource)
            } else {
                BindingResource::StorageBuffer {
                    range: BufferRange {
                        buffer: &resource,
                        offset: 0,
                        size: 16,
                    },
                    writable: false,
                }
            },
        }])
        .unwrap();
    let (d, p, _) = begun(d, fragment);
    (d, p, Some(set))
}

#[test]
fn an_indexed_draw_fetching_past_a_stream_still_holds_the_draw_rules() {
    type Case = (&'static str, fn() -> Prepared);
    let cases: Vec<Case> = vec![
        ("a draw writing depth into a read-only attachment", || {
            let (d, p) = begin_read_only(true, true, false);
            (d, p, None)
        }),
        ("a draw writing stencil into a read-only attachment", || {
            let (d, p) = begin_read_only(false, false, true);
            (d, p, None)
        }),
        ("nothing bound at group 0 binding 0", || {
            begun(Drawing::new(), "colored")
        }),
        ("no buffer at group 0 binding 0", || {
            let mut d = Drawing::new();
            let t = texture(&mut d.r, Format::Rgba8Unorm, 2, ALL);
            let v = view(&mut d.r, &t, Format::Rgba8Unorm);
            begun_with(d, "colored", 0, v, true)
        }),
        (
            "a storage buffer at group 0 binding 0, a uniform block in the program",
            || {
                let mut d = Drawing::new();
                let b = buffer(&mut d.r, 256, BufferUsage::STORAGE);
                begun_with(d, "colored", 0, b, false)
            },
        ),
        (
            "a texture at (0, 32) multisampled where the program's is not, or the reverse",
            || {
                let mut d = Drawing::new();
                let t = multisampled(&mut d.r, Format::Rgba8Unorm, 2).unwrap();
                let v = view(&mut d.r, &t, Format::Rgba8Unorm);
                begun_with(d, "loads", 32, v, true)
            },
        ),
        ("a program run per sample without SAMPLE_SHADING", || {
            begun(
                Drawing::with_caps(|c| c.features.remove(Features::SAMPLE_SHADING)),
                "per_sample",
            )
        }),
        (
            "blending into Rgba8Unorm, which this back end does not blend",
            || {
                let mut d = Drawing::with_caps(|c| {
                    c.formats.uses[Format::Rgba8Unorm as usize].remove(FormatUse::BLEND)
                });
                let add = component(BlendFactor::One, BlendFactor::One);
                d.blend = d.r.create_blend(&blend_desc(Some((add, add)))).unwrap();
                begun(d, "plain")
            },
        ),
        ("no attribute at location 0", || {
            let mut d = Drawing::new();
            let mut desc = VertexLayoutDesc {
                streams: [None; MAX_VERTEX_STREAMS],
                attributes: [None; MAX_VERTEX_STREAMS],
            };
            desc.streams[0] = Some(VertexStream {
                stride: 8,
                step: StepMode::Vertex,
            });
            desc.attributes[0] = Some(VertexAttribute {
                location: 1,
                stream: 0,
                offset: 0,
                format: VertexFormat::Float32x2,
            });
            d.layout = d.r.create_vertex_layout(&desc).unwrap();
            begun(d, "plain")
        }),
    ];
    // The 24 bytes of vertices hold vertices 0 to 2: last index 2 fetches inside the stream, 3 past
    // it. Either way the draw is refused, not dropped.
    for &(violation, prepare) in &cases {
        for last in [2u16, 3] {
            let (mut d, p, set) = prepare();
            let indices: Vec<u8> = [0u16, 1, last, 0]
                .iter()
                .flat_map(|i| i.to_le_bytes())
                .collect();
            d.r.write_buffer(&d.spare, 0, &indices, WriteMode::Ordered);
            d.draw_with(
                &p,
                set.as_ref(),
                Topology::TriangleList,
                false,
                |c, spare| {
                    c.index = Some(IndexBinding {
                        buffer: spare,
                        offset: 0,
                        format: IndexFormat::U16,
                    });
                    c.range = DrawRange::Indexed {
                        first: 0,
                        count: 3,
                        base_vertex: 0,
                        first_instance: 0,
                        instances: 1,
                    };
                },
            );
            assert_eq!(d.r.dropped_draws, 0, "{violation}, index {last}");
            d.refused(violation);
        }
    }
}

#[test]
fn a_draw_names_its_viewport_scissor_streams_and_buffers() {
    let mut d = Drawing::new();
    let p = d.program("plain");
    d.begin();
    d.draw_with(&p, None, Topology::TriangleList, false, |c, _| {
        c.viewports = &[]
    });
    d.refused("a draw without a viewport");

    let mut d = Drawing::new();
    d.raster =
        d.r.create_raster(&RasterDesc {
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
            sample_mask: !0,
        })
        .unwrap();
    let p = d.program("plain");
    d.begin();
    d.draw(&p, None, Topology::TriangleList, false);
    d.refused("scissor on without a scissor");

    let mut d = Drawing::new();
    let p = d.program("plain");
    d.begin();
    d.draw_with(&p, None, Topology::TriangleList, false, |c, _| {
        c.vertex_buffers = &[]
    });
    d.refused("an attribute of a stream with no buffer bound");
}

#[test]
fn draws_need_the_topologies_and_indirect_draws_the_back_end_has() {
    for topology in [Topology::TriangleFan, Topology::LineLoop] {
        let mut d = Drawing::new();
        let p = d.program("plain");
        d.begin();
        d.draw(&p, None, topology, false);
        d.refused("fans and loops go through draw_fan_or_loop on a back end without FAN_AND_LOOP");
    }

    let mut d = Drawing::new();
    let p = d.program("plain");
    d.begin();
    d.draw_with(&p, None, Topology::TriangleList, false, |c, spare| {
        c.range = DrawRange::Indirect {
            args: spare,
            offset: 0,
        }
    });
    d.refused("indirect draws, which this back end reports absent");
}

/// Sampling through a cube or a cube-array view is refused by the recording back end, which does
/// not sample cubes yet (`sample_view`): a 2 by 2 cube of six layers, through each view.
#[test]
fn cube_sampling_is_refused_by_the_recording_back_end() {
    const CUBES: &str = "
@vertex fn vs_cube(@location(0) v: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(v, 0.5, 1.0);
}
@group(0) @binding(16) var s: sampler;
@group(0) @binding(36) var c: texture_cube<f32>;
@fragment fn samples_cube() -> @location(0) vec4<f32> {
    return textureSampleLevel(c, s, vec3<f32>(1.0, 0.0, 0.0), 0.0);
}
@group(0) @binding(37) var ca: texture_cube_array<f32>;
@fragment fn samples_cube_array() -> @location(0) vec4<f32> {
    return textureSampleLevel(ca, s, vec3<f32>(1.0, 0.0, 0.0), 0, 0.0);
}
";
    let module = naga::front::wgsl::parse_str(CUBES).unwrap();
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::CUBE_ARRAY_TEXTURES,
    )
    .validate(&module)
    .unwrap();
    for (fragment, dimension, binding) in [
        ("samples_cube", ViewDimension::Cube, 36),
        ("samples_cube_array", ViewDimension::CubeArray, 37),
    ] {
        let mut d = Drawing::new();
        let mut shader = |entry: &str, stage| {
            d.r.create_shader(&ShaderModule {
                module: module.clone(),
                info: info.clone(),
                entry_point: entry.into(),
                stage,
                key: *blake3::hash(entry.as_bytes()).as_bytes(),
            })
            .unwrap()
        };
        let v = shader("vs_cube", ShaderStage::Vertex);
        let f = shader(fragment, ShaderStage::Fragment);
        let p =
            d.r.create_program(&Program::Render {
                vertex: &v,
                fragment: Some(&f),
            })
            .unwrap();
        let t =
            d.r.create_texture(&TextureDesc {
                usage: ALL,
                depth_or_layers: 6,
                cube: true,
                ..texture_desc(Format::Rgba8Unorm, 2)
            })
            .unwrap();
        let view =
            d.r.create_view(
                &t,
                &TextureViewDesc {
                    format: Format::Rgba8Unorm,
                    dimension,
                    base_mip: 0,
                    mip_count: 1,
                    base_layer: 0,
                    layer_count: 6,
                    stencil: false,
                },
            )
            .unwrap();
        let s = sampler_of(&mut d.r, [Filter::Nearest; 3], None);
        let set =
            d.r.create_binding_set(&[
                BindingEntry {
                    binding: 16,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Sampler(&s),
                },
                BindingEntry {
                    binding,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Texture(&view),
                },
            ])
            .unwrap();
        d.begin();
        d.draw(&p, Some(&set), Topology::TriangleList, false);
        d.refused("cube sampling is not done by the recording back end yet");
    }
}

/// A discard in a loop's continuing block discards the fragment: the draw of a program that
/// discards there on the first pass leaves the target as it was.
#[test]
fn a_discard_in_a_continuing_block_discards_the_fragment() {
    let mut d = Drawing::new();
    let before = texture_bytes(&d.r, d.target).unwrap();
    let p = d.program("discards_in_continuing");
    d.begin();
    d.draw(&p, None, Topology::TriangleList, false);
    d.r.end_pass();
    assert!(d.r.violations.is_empty(), "{:?}", d.r.violations);
    assert_eq!(texture_bytes(&d.r, d.target).unwrap(), before);
    assert!(before.iter().all(|&b| b != 255), "the draw would write 255");
}

/// A storage usage is taken only of a format with a storage use: with `r32float` given storage
/// writes, an `r32float` storage texture is made and an `rgba8unorm` one is refused.
#[test]
fn a_storage_texture_needs_a_storage_format() {
    let mut r = with_caps(|c| {
        c.formats.uses[Format::R32Float as usize] |= FormatUse::STORAGE_WRITE;
    });
    let storage = |r: &mut Recorder, format| {
        r.create_texture(&TextureDesc {
            usage: TextureUsage::STORAGE,
            ..texture_desc(format, 2)
        })
    };
    assert!(storage(&mut r, Format::R32Float).is_ok());
    assert_eq!(
        storage(&mut r, Format::Rgba8Unorm),
        Err(GpuError::Invalid(
            "a texture usage its format does not take"
        ))
    );
}

/// A view in another format of a reinterpretable texture takes a colour format of the texture's
/// block size that the back end holds: a `depth32float` texture viewed as `r32float`, and an
/// `rgba8unorm` one viewed through a 4-byte format the back end does not hold, are refused.
#[test]
fn a_view_in_another_format_is_a_held_colour_format_of_the_same_size() {
    let refused = Err(GpuError::Invalid(
        "view format neither the texture's nor one of its size it may take",
    ));
    let view_as = |r: &mut Recorder, texture: Format, view: Format| {
        let t = r
            .create_texture(&TextureDesc {
                reinterpret: true,
                ..texture_desc(texture, 2)
            })
            .unwrap();
        r.create_view(
            &t,
            &TextureViewDesc {
                format: view,
                dimension: ViewDimension::D2,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            },
        )
    };
    let mut r = full();
    assert!(view_as(&mut r, Format::Rgba8Unorm, Format::R32Float).is_ok());
    assert_eq!(
        view_as(&mut r, Format::Depth32Float, Format::R32Float),
        refused
    );
    let unheld = [
        Format::Bgrx8Unorm,
        Format::Rg11b10Float,
        Format::Rgb10a2Unorm,
        Format::Rgb9e5Float,
    ]
    .into_iter()
    .find(|&f| {
        r.caps().formats.uses[f as usize].is_empty()
            && FORMAT_FACTS[f as usize].block == FORMAT_FACTS[Format::Rgba8Unorm as usize].block
    })
    .expect("a 4-byte colour format the recording back end does not hold");
    assert_eq!(view_as(&mut r, Format::Rgba8Unorm, unheld), refused);
}

/// A copy of a multisampled texture is of whole subresources of one sample count: from a
/// single-sampled texture into a multisampled one, or from a multisampled one at another corner
/// than (0, 0), is refused by that rule.
#[test]
fn multisampled_copies_are_whole_and_of_one_sample_count() {
    let rule = "a multisampled copy that is not of whole subresources of one sample count";
    let at = |texture, x| TextureRegion {
        texture,
        mip: 0,
        layer: 0,
        origin: Origin { x, y: 0, z: 0 },
        stencil: false,
    };
    let whole = Extent {
        width: 2,
        height: 2,
        depth_or_layers: 1,
    };
    let mut r = full();
    let single = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
    let many = multisampled(&mut r, Format::Rgba8Unorm, 2).unwrap();
    r.copy_texture(&at(&single, 0), &at(&many, 0), whole);
    assert_eq!(r.violations, [rule]);
    let mut r = full();
    let a = multisampled(&mut r, Format::Rgba8Unorm, 2).unwrap();
    let b = multisampled(&mut r, Format::Rgba8Unorm, 2).unwrap();
    r.copy_texture(&at(&a, 0), &at(&b, 0), whole);
    assert!(r.violations.is_empty(), "{:?}", r.violations);
    r.copy_texture(&at(&a, 1), &at(&b, 0), whole);
    assert_eq!(r.violations, [rule]);
}

/// A copy between depth-stencil textures moves both aspects: naming the stencil aspect of the
/// destination alone is refused, as naming it of the source is.
#[test]
fn a_depth_stencil_copy_names_neither_aspect_alone() {
    let rule = "a copy between textures naming one aspect of depth and stencil";
    for (src_stencil, dst_stencil) in [(true, false), (false, true)] {
        let mut r = full();
        let a = texture(&mut r, Format::Depth24PlusStencil8, 2, ALL);
        let b = texture(&mut r, Format::Depth24PlusStencil8, 2, ALL);
        let at = |texture, stencil| TextureRegion {
            texture,
            mip: 0,
            layer: 0,
            origin: Origin { x: 0, y: 0, z: 0 },
            stencil,
        };
        r.copy_texture(
            &at(&a, src_stencil),
            &at(&b, dst_stencil),
            Extent {
                width: 2,
                height: 2,
                depth_or_layers: 1,
            },
        );
        assert_eq!(r.violations, [rule], "{src_stencil} {dst_stencil}");
    }
}

/// A sampler of the filters given, comparing with `compare` if given.
fn sampler_of(r: &mut Recorder, filters: [Filter; 3], compare: Option<CompareFn>) -> Id {
    r.create_sampler(&SamplerDesc {
        min: filters[0],
        mag: filters[1],
        mip: filters[2],
        address: [AddressMode::Clamp; 3],
        lod_range: [0.0f32.to_bits(), 32.0f32.to_bits()],
        anisotropy: 1,
        compare,
        border: BorderColor::TransparentBlack,
    })
    .unwrap()
}

#[test]
fn samplers_compare_exactly_where_the_program_compares() {
    use Filter::{Linear as L, Nearest as N};
    // A depth32float texture cleared to 0.5, compared with 0.4 through binding 17; binding 32's
    // rgba8unorm texture sampled plainly through binding 16. A comparison filters linearly a format
    // without FILTER (depth here), as WebGPU's comparison samplers do.
    type Case<'a> = (&'a str, [Filter; 3], Option<CompareFn>, Option<&'a str>, u8);
    let cases: [Case; 6] = [
        ("compared", [N; 3], Some(CompareFn::Less), None, 255),
        ("compared", [L; 3], Some(CompareFn::Less), None, 255),
        ("compared", [N; 3], Some(CompareFn::Greater), None, 0),
        (
            "compared",
            [N; 3],
            None,
            Some("a program comparing through a sampler that does not compare"),
            0,
        ),
        ("sampled", [N; 3], None, None, 0),
        (
            "sampled",
            [N; 3],
            Some(CompareFn::Less),
            Some("a comparison sampler where the program samples without comparing"),
            0,
        ),
    ];
    for (fragment, filters, compare, violation, want) in cases {
        let mut d = Drawing::new();
        let depth = texture(
            &mut d.r,
            Format::Depth32Float,
            2,
            TextureUsage::RENDER | TextureUsage::SAMPLE,
        );
        let depth_view = view(&mut d.r, &depth, Format::Depth32Float);
        d.r.begin_pass(&PassDesc {
            depth: Some(DepthAttachment {
                view: &depth_view,
                depth: Some(AspectOps {
                    load: LoadOp::Clear(0.5f32.to_bits()),
                    store: StoreOp::Store,
                    read_only: false,
                }),
                stencil: None,
            }),
            ..pass_of([])
        });
        d.r.end_pass();
        let t = texture(&mut d.r, Format::Rgba8Unorm, 2, TextureUsage::SAMPLE);
        let v = view(&mut d.r, &t, Format::Rgba8Unorm);
        let s = sampler_of(&mut d.r, filters, compare);
        let (texture_at, sampler_at) = if fragment == "compared" {
            (34, 17)
        } else {
            (32, 16)
        };
        let set =
            d.r.create_binding_set(&[
                BindingEntry {
                    binding: texture_at,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Texture(if fragment == "compared" {
                        &depth_view
                    } else {
                        &v
                    }),
                },
                BindingEntry {
                    binding: sampler_at,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Sampler(&s),
                },
            ])
            .unwrap();
        let p = d.program(fragment);
        d.begin();
        d.draw(&p, Some(&set), Topology::TriangleList, false);
        match violation {
            Some(v) => d.refused(v),
            None => {
                assert!(d.r.violations.is_empty(), "{:?}", d.r.violations);
                let got = texture_bytes(&d.r, d.target).unwrap();
                assert!(got.iter().all(|&b| b == want), "{compare:?}: {got:?}");
            }
        }
    }
}

#[test]
fn linear_filters_pair_only_with_textures_the_back_end_filters() {
    use Filter::{Linear as L, Nearest as N};
    // Any linear filter, whichever level the draw samples, against r32float without FILTER.
    for (filters, refused) in [
        ([L, N, N], true),
        ([N, L, N], true),
        ([N, N, L], true),
        ([N, N, N], false),
    ] {
        let mut d = Drawing::with_caps(|c| {
            c.formats.uses[Format::R32Float as usize].remove(FormatUse::FILTER)
        });
        let t = texture(&mut d.r, Format::R32Float, 2, TextureUsage::SAMPLE);
        let v = view(&mut d.r, &t, Format::R32Float);
        let s = sampler_of(&mut d.r, filters, None);
        let set =
            d.r.create_binding_set(&[
                BindingEntry {
                    binding: 32,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Texture(&v),
                },
                BindingEntry {
                    binding: 16,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Sampler(&s),
                },
            ])
            .unwrap();
        let p = d.program("sampled");
        d.begin();
        d.draw(&p, Some(&set), Topology::TriangleList, false);
        if refused {
            d.refused("R32Float filtered, which this back end does not filter");
        } else {
            assert!(d.r.violations.is_empty(), "{:?}", d.r.violations);
        }
    }
}

#[test]
fn buffer_bindings_cover_the_programs_blocks() {
    // A uniform block of 32 bytes read only at its start, and a storage block of a u32 and a
    // runtime-sized array of vec4, 32 bytes with one element.
    let cases: [(&str, u32, bool, u64, Option<&str>); 4] = [
        (
            "first_of_two",
            1,
            false,
            16,
            Some("a buffer binding of 16 bytes for a block of 32"),
        ),
        ("first_of_two", 1, false, 32, None),
        (
            "first_element",
            160,
            true,
            16,
            Some("a buffer binding of 16 bytes for a block of 32"),
        ),
        ("first_element", 160, true, 32, None),
    ];
    for (fragment, binding, storage, size, violation) in cases {
        let mut d = Drawing::new();
        let b = buffer(&mut d.r, 256, BufferUsage::UNIFORM | BufferUsage::STORAGE);
        let range = BufferRange {
            buffer: &b,
            offset: 0,
            size,
        };
        let set =
            d.r.create_binding_set(&[BindingEntry {
                binding,
                stages: StageSet::FRAGMENT,
                resource: if storage {
                    BindingResource::StorageBuffer {
                        range,
                        writable: false,
                    }
                } else {
                    BindingResource::UniformBuffer(range)
                },
            }])
            .unwrap();
        let p = d.program(fragment);
        d.begin();
        d.draw(&p, Some(&set), Topology::TriangleList, false);
        match violation {
            Some(v) => d.refused(v),
            None => assert!(d.r.violations.is_empty(), "{:?}", d.r.violations),
        }
    }
}

#[test]
fn a_draw_has_one_viewport_and_at_most_one_scissor() {
    const fn viewport(x: f32) -> Viewport {
        Viewport {
            x: x.to_bits(),
            y: 0f32.to_bits(),
            width: 1f32.to_bits(),
            height: 1f32.to_bits(),
            min_depth: 0f32.to_bits(),
            max_depth: 1f32.to_bits(),
        }
    }
    const TWO: [Viewport; 2] = [viewport(0.0), viewport(1.0)];
    const SCISSORS: [ScissorRect; 2] = [
        ScissorRect {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        },
        ScissorRect {
            x: 1,
            y: 1,
            width: 1,
            height: 1,
        },
    ];
    let violation =
        "several viewports or scissors in one draw, which fronts split (MultiViewportSplit)";
    let mut d = Drawing::new();
    let p = d.program("plain");
    d.begin();
    d.draw_with(&p, None, Topology::TriangleList, false, |c, _| {
        c.viewports = &TWO
    });
    d.refused(violation);

    let mut d = Drawing::new();
    let p = d.program("plain");
    d.begin();
    d.draw_with(&p, None, Topology::TriangleList, false, |c, _| {
        c.scissors = &SCISSORS
    });
    d.refused(violation);

    // One scissor with the raster block's scissor off is a draw.
    let mut d = Drawing::new();
    let p = d.program("plain");
    d.begin();
    d.draw_with(&p, None, Topology::TriangleList, false, |c, _| {
        c.scissors = &SCISSORS[..1]
    });
    assert!(d.r.violations.is_empty(), "{:?}", d.r.violations);
}

#[test]
fn an_empty_pass_has_a_size_and_a_sample_count_r8unorm_takes() {
    let size = "an empty pass of no size or wider or taller than max_texture_2d";
    let samples = "an empty pass of a sample count r8unorm does not take";
    let most = full().caps().limits.max_texture_2d;
    let cases = [
        (0, 2, 1, Some(size)),
        (2, 0, 1, Some(size)),
        (most + 1, 2, 1, Some(size)),
        (2, most + 1, 1, Some(size)),
        (2, 2, 0, Some(samples)),
        (2, 2, 3, Some(samples)),
        (2, 2, 8, Some(samples)),
        (2, 2, 1, None),
        (2, 2, 4, None),
        (most, most, 1, None),
    ];
    for (width, height, count, violation) in cases {
        let mut r = full();
        r.begin_pass(&PassDesc {
            empty: Some(EmptyPass {
                width,
                height,
                samples: count,
            }),
            ..pass_of([])
        });
        assert_eq!(
            r.violations,
            violation.as_slice(),
            "{width}x{height}, {count} samples"
        );
    }
}

#[test]
fn ranges_ending_past_the_largest_offset_are_refused() {
    // Offsets near 2^64, where offset plus size does not fit: refused as past the buffer, not
    // wrapped. A binding set's refusal is its error; the others are violations.
    type Call = fn(&mut Recorder, &Id, &Id, &Id) -> Option<GpuError>;
    const HUGE: u64 = u64::MAX - 3;
    let cases: [(&str, Call); 8] = [
        ("write past the buffer's end", |r, a, _, _| {
            r.write_buffer(a, HUGE, &[0; 8], WriteMode::Ordered);
            None
        }),
        ("clear past the buffer's end", |r, a, _, _| {
            r.clear_buffer(a, HUGE, 8, &[0]);
            None
        }),
        ("copy from past the buffer's end", |r, a, b, _| {
            r.copy_buffer(a, HUGE, b, 0, 8);
            None
        }),
        ("copy to past the buffer's end", |r, a, b, _| {
            r.copy_buffer(a, 0, b, HUGE, 8);
            None
        }),
        ("read back past the buffer's end", |r, a, _, _| {
            r.read_back(&ReadSource::Buffer {
                buffer: a,
                offset: HUGE,
                size: 8,
            })
            .err()
        }),
        ("copy from past the buffer's end", |r, a, _, t| {
            let from = CopyBufferTexture {
                buffer: a,
                offset: HUGE,
                row_pitch: 8,
                rows_per_layer: 2,
            };
            r.copy_buffer_to_texture(&from, &region(t), extent(2));
            None
        }),
        ("copy to past the buffer's end", |r, a, _, t| {
            let to = CopyBufferTexture {
                buffer: a,
                offset: HUGE,
                row_pitch: 8,
                rows_per_layer: 2,
            };
            r.copy_texture_to_buffer(&region(t), &to, extent(2));
            None
        }),
        ("", |r, a, _, _| {
            r.create_binding_set(&[BindingEntry {
                binding: 0,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::StorageBuffer {
                    range: BufferRange {
                        buffer: a,
                        offset: u64::MAX - 255,
                        size: 512,
                    },
                    writable: false,
                },
            }])
            .err()
        }),
    ];
    for (violation, call) in cases {
        let mut r = full();
        let uses = COPIES | BufferUsage::STORAGE;
        let a = buffer(&mut r, 16, uses);
        let b = buffer(&mut r, 16, uses);
        let t = texture(&mut r, Format::Rgba8Unorm, 2, ALL);
        let error = call(&mut r, &a, &b, &t);
        if violation.is_empty() {
            assert_eq!(
                error,
                Some(GpuError::Invalid("a buffer binding past the buffer's end"))
            );
            assert!(r.violations.is_empty());
        } else {
            assert_eq!(r.violations, [violation]);
        }
    }

    // A draw's index and vertex bindings at such offsets.
    let mut d = Drawing::new();
    let p = d.program("plain");
    d.begin();
    d.draw_with(&p, None, Topology::TriangleList, false, |c, spare| {
        c.index = Some(IndexBinding {
            buffer: spare,
            offset: HUGE,
            format: IndexFormat::U32,
        });
        c.range = DrawRange::Indexed {
            first: 0,
            count: 3,
            base_vertex: 0,
            first_instance: 0,
            instances: 1,
        };
    });
    d.refused("an index past the buffer's end");
    let mut d = Drawing::new();
    let p = d.program("plain");
    d.begin();
    // The call's change outlives this function's borrows, so the stream is leaked.
    let vertices: &'static Id = Box::leak(Box::new(d.vertices));
    let streams: &'static [Option<VertexBinding<'static, Recorder>>] =
        Box::leak(Box::new([Some(VertexBinding {
            buffer: vertices,
            offset: HUGE,
        })]));
    d.draw_with(&p, None, Topology::TriangleList, false, |c, _| {
        c.vertex_buffers = streams
    });
    d.refused("a vertex past the buffer's end");
}

#[test]
fn textures_paired_with_samplers_lie_in_the_sampled_texture_range() {
    // Textures at the edges of 32..160 and outside it, sampled through a sampler (directly or in a
    // function the entry point calls) or only loaded.
    let source = "
@group(0) @binding(16) var s: sampler;
@group(3) @binding(5) var low: texture_2d<f32>;
@group(0) @binding(31) var below: texture_2d<f32>;
@group(0) @binding(32) var first: texture_2d<f32>;
@group(1) @binding(159) var last: texture_2d<f32>;
@group(0) @binding(160) var past: texture_2d<f32>;
fn sample_low() -> vec4<f32> {
    return textureSampleLevel(low, s, vec2<f32>(0.5), 0.0);
}
@fragment fn pairs_5() -> @location(0) vec4<f32> { return sample_low(); }
@fragment fn pairs_31() -> @location(0) vec4<f32> {
    return textureSampleLevel(below, s, vec2<f32>(0.5), 0.0);
}
@fragment fn pairs_32() -> @location(0) vec4<f32> {
    return textureSampleLevel(first, s, vec2<f32>(0.5), 0.0);
}
@fragment fn pairs_159() -> @location(0) vec4<f32> {
    return textureSampleLevel(last, s, vec2<f32>(0.5), 0.0);
}
@fragment fn pairs_160() -> @location(0) vec4<f32> {
    return textureSampleLevel(past, s, vec2<f32>(0.5), 0.0);
}
@fragment fn loads_5() -> @location(0) vec4<f32> {
    return textureLoad(low, vec2<i32>(0, 0), 0) + textureLoad(past, vec2<i32>(0, 0), 0);
}
@vertex fn vs_pairs_5() -> @builtin(position) vec4<f32> {
    return textureSampleLevel(low, s, vec2<f32>(0.5), 0.0);
}
@vertex fn vs_pairs_32() -> @builtin(position) vec4<f32> {
    return textureSampleLevel(first, s, vec2<f32>(0.5), 0.0);
}
";
    let module = naga::front::wgsl::parse_str(source).unwrap();
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap();
    let mut r = full();
    let outside = Err(GpuError::Invalid(
        "a texture paired with a sampler outside the sampled-texture bindings",
    ));
    for (entry, stage, made) in [
        ("pairs_5", ShaderStage::Fragment, false),
        ("pairs_31", ShaderStage::Fragment, false),
        ("pairs_32", ShaderStage::Fragment, true),
        ("pairs_159", ShaderStage::Fragment, true),
        ("pairs_160", ShaderStage::Fragment, false),
        ("loads_5", ShaderStage::Fragment, true),
        ("vs_pairs_5", ShaderStage::Vertex, false),
        ("vs_pairs_32", ShaderStage::Vertex, true),
    ] {
        let got = r
            .create_shader(&ShaderModule {
                module: module.clone(),
                info: info.clone(),
                entry_point: entry.into(),
                stage,
                key: *blake3::hash(entry.as_bytes()).as_bytes(),
            })
            .map(|_| ());
        if made {
            assert_eq!(got, Ok(()), "{entry}");
        } else {
            assert_eq!(got, outside, "{entry}");
        }
    }
}

#[test]
fn binding_entries_name_every_stage_that_reads_them() {
    // A texture and sampler the fragment program samples, and a uniform the vertex program reads,
    // each made for the stages given; naming a stage that does not read is allowed.
    let f = StageSet::FRAGMENT;
    let v = StageSet::VERTEX;
    let both = v | f;
    let fragment_left_out = "a binding the fragment stage reads whose entry leaves that stage out";
    let vertex_left_out = "a binding the vertex stage reads whose entry leaves that stage out";
    type Case<'a> = (&'a str, &'a str, [StageSet; 3], Option<&'a str>);
    let cases: [Case; 7] = [
        ("vs", "sampled", [f, f, f], None),
        ("vs", "sampled", [both, both, both], None),
        ("vs", "sampled", [v, f, f], Some(fragment_left_out)),
        ("vs", "sampled", [f, v, f], Some(fragment_left_out)),
        ("vs_reads", "plain", [f, f, v], None),
        ("vs_reads", "plain", [f, f, both], None),
        ("vs_reads", "plain", [f, f, f], Some(vertex_left_out)),
    ];
    for (vs, fs, [texture_stages, sampler_stages, uniform_stages], violation) in cases {
        let mut d = Drawing::new();
        let t = texture(&mut d.r, Format::Rgba8Unorm, 2, TextureUsage::SAMPLE);
        let tv = view(&mut d.r, &t, Format::Rgba8Unorm);
        let s = sampler_of(&mut d.r, [Filter::Nearest; 3], None);
        let u = buffer(&mut d.r, 16, BufferUsage::UNIFORM);
        let set =
            d.r.create_binding_set(&[
                BindingEntry {
                    binding: 32,
                    stages: texture_stages,
                    resource: BindingResource::Texture(&tv),
                },
                BindingEntry {
                    binding: 16,
                    stages: sampler_stages,
                    resource: BindingResource::Sampler(&s),
                },
                BindingEntry {
                    binding: 0,
                    stages: uniform_stages,
                    resource: BindingResource::UniformBuffer(BufferRange {
                        buffer: &u,
                        offset: 0,
                        size: 16,
                    }),
                },
            ])
            .unwrap();
        let p = d.program_of(vs, fs);
        d.begin();
        d.draw(&p, Some(&set), Topology::TriangleList, false);
        match violation {
            Some(violation) => d.refused(violation),
            None => assert!(d.r.violations.is_empty(), "{vs} {fs}: {:?}", d.r.violations),
        }
    }
}

/// A texture of `width` by `height` for the size rules below.
fn sized(r: &mut Recorder, width: u32, height: u32, samples: u32) -> Id {
    r.create_texture(&TextureDesc {
        dimension: TextureDimension::D2,
        format: Format::Rgba8Unorm,
        width,
        height,
        depth_or_layers: 1,
        mip_levels: 1,
        samples,
        usage: TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
        cube: false,
        reinterpret: false,
    })
    .unwrap()
}

/// A pass's attachments are of one size: a second target as wide but not as high, or as high but not
/// as wide, as the first is refused; one of the same size is taken.
#[test]
fn a_passs_attachments_agree_in_each_dimension() {
    for (width, height, refused) in [(4, 2, false), (3, 2, true), (4, 1, true)] {
        let mut r = full();
        let first = sized(&mut r, 4, 2, 1);
        let second = sized(&mut r, width, height, 1);
        let views = [first, second].map(|t| view(&mut r, &t, Format::Rgba8Unorm));
        let mut pass = PassDesc {
            colors: Default::default(),
            depth: None,
            empty: None,
            occlusion: None,
        };
        for (i, v) in views.iter().enumerate() {
            pass.colors[i] = Some(ColorAttachment {
                view: v,
                depth_slice: 0,
                resolve: None,
                load: LoadOp::Load,
                store: StoreOp::Store,
            });
        }
        r.begin_pass(&pass);
        let want: &[&str] = if refused {
            &["attachments of different sizes"]
        } else {
            &[]
        };
        assert_eq!(r.violations, want, "{width} by {height}");
    }
}

/// A copy between multisampled textures takes whole subresources: an extent other than the textures' in
/// width, height or layers, or a corner off the origin in any dimension on either side, is refused; the
/// whole is taken.
#[test]
fn multisampled_copies_take_the_whole_of_each_dimension() {
    const REFUSED: &str =
        "a multisampled copy that is not of whole subresources of one sample count";
    let whole = Extent {
        width: 4,
        height: 2,
        depth_or_layers: 1,
    };
    let at = |x, y, z| Origin { x, y, z };
    let zero = at(0, 0, 0);
    // (extent, source origin, destination origin, refused): the whole subresource is taken; one short in
    // width or height, two layers of a texture of one, or a corner off the origin in x, y or z on either
    // side is refused.
    let cases = [
        (whole, zero, zero, false),
        (Extent { width: 3, ..whole }, zero, zero, true),
        (Extent { height: 1, ..whole }, zero, zero, true),
        (
            Extent {
                depth_or_layers: 2,
                ..whole
            },
            zero,
            zero,
            true,
        ),
        (whole, at(1, 0, 0), zero, true),
        (whole, at(0, 1, 0), zero, true),
        (whole, at(0, 0, 1), zero, true),
        (whole, zero, at(1, 0, 0), true),
        (whole, zero, at(0, 1, 0), true),
        (whole, zero, at(0, 0, 1), true),
    ];
    for (e, from, to, refused) in cases {
        let mut r = full();
        let (a, b) = (sized(&mut r, 4, 2, 4), sized(&mut r, 4, 2, 4));
        r.copy_texture(
            &TextureRegion {
                origin: from,
                ..region(&a)
            },
            &TextureRegion {
                origin: to,
                ..region(&b)
            },
            e,
        );
        let want: &[&str] = if refused { &[REFUSED] } else { &[] };
        assert_eq!(r.violations, want, "{e:?} from {from:?} to {to:?}");
    }
}

/// Each error the interface gives says when it happens; an absent feature is named as bitflags writes a
/// set of flags (`Features(COMPUTE | VERTEX_STORAGE_READ)`).
#[test]
fn each_error_of_the_interface_says_why() {
    let cases = [
        (
            GpuError::Absent(Features::COMPUTE | Features::VERTEX_STORAGE_READ),
            "the back end lacks the features Features(COMPUTE | VERTEX_STORAGE_READ)",
        ),
        (
            GpuError::OutOfMemory,
            "the GPU or the host ran out of memory for the object",
        ),
        (GpuError::DeviceLost, "the device is lost"),
        (
            GpuError::Invalid("a rule"),
            "the call broke a rule of the graphics interface: a rule",
        ),
    ];
    for (error, text) in cases {
        assert_eq!(error.to_string(), text);
    }
}

/// A cube view takes six layers of a cube-compatible texture, a cube array a multiple of six
/// (WebGPU's view rules): a cube view of twelve layers, or of a texture made without `cube`, is
/// refused.
#[test]
fn a_cube_view_takes_six_layers_of_a_cube_texture() {
    let mut r = full();
    let cube = |r: &mut Recorder, layers: u32, cube: bool| {
        r.create_texture(&TextureDesc {
            depth_or_layers: layers,
            cube,
            ..texture_desc(Format::Rgba8Unorm, 4)
        })
        .unwrap()
    };
    let view_of = |r: &mut Recorder, t: &Id, dimension: ViewDimension, layers: u32| {
        r.create_view(
            t,
            &TextureViewDesc {
                format: Format::Rgba8Unorm,
                dimension,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: layers,
                stencil: false,
            },
        )
        .map(|_| ())
    };
    let refused = Err(GpuError::Invalid(
        "view dimension that does not fit its texture and layers",
    ));
    let twelve = cube(&mut r, 12, true);
    assert_eq!(view_of(&mut r, &twelve, ViewDimension::Cube, 6), Ok(()));
    assert_eq!(view_of(&mut r, &twelve, ViewDimension::Cube, 12), refused);
    assert_eq!(
        view_of(&mut r, &twelve, ViewDimension::CubeArray, 12),
        Ok(())
    );
    assert_eq!(
        view_of(&mut r, &twelve, ViewDimension::CubeArray, 6),
        Ok(())
    );
    let plain = cube(&mut r, 6, false);
    assert_eq!(view_of(&mut r, &plain, ViewDimension::Cube, 6), refused);
}

/// A destroy is recorded with the kind of object it names: each kind of the interface's `Object` as
/// itself.
#[test]
fn each_destroy_is_recorded_with_its_objects_kind() {
    use crate::stream::{Call, Kind};
    let mut r = full();
    let id = buffer(&mut r, 16, COPIES);
    let kinds: [(fn(Id) -> Object<Recorder>, Kind); 14] = [
        (Object::Buffer, Kind::Buffer),
        (Object::Texture, Kind::Texture),
        (Object::TextureView, Kind::TextureView),
        (Object::Sampler, Kind::Sampler),
        (Object::Shader, Kind::Shader),
        (Object::Program, Kind::Program),
        (Object::Blend, Kind::Blend),
        (Object::DepthStencil, Kind::DepthStencil),
        (Object::Raster, Kind::Raster),
        (Object::VertexLayout, Kind::VertexLayout),
        (Object::BindingSet, Kind::BindingSet),
        (Object::QuerySet, Kind::QuerySet),
        (Object::ResourceTable, Kind::ResourceTable),
        (Object::Surface, Kind::Surface),
    ];
    for (object, kind) in kinds {
        r.destroy(object(id));
        assert_eq!(r.calls.last(), Some(&Call::Destroy(kind, id)), "{kind:?}");
    }
}
