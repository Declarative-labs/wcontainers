//! The interface's shared helpers (the pass tracker, the occlusion counter and the combination
//! tracker) driving the recording back end through scripted draws.

use crate::recorder::{full, texture_bytes, with_caps};
use crate::{Call, Id, Recorder};
use wcontainers_gpu::{
    caps::*, draw::*, error::*, format::*, occlusion::*, passes::*, resource::*, shader::*,
    slow::*, state::*, *,
};
use wcontainers_shaders::front::cut_scissors;

const PROGRAMS: &str = "
struct Params { color: vec4<f32>, depth: f32 }
@group(0) @binding(0) var<uniform> params: Params;
@group(1) @binding(160) var<storage, read_write> written: array<u32>;
@group(1) @binding(161) var<storage, read> source: array<u32>;
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, params.depth, 1.0);
}
@group(1) @binding(0) var<uniform> second: Params;
@group(2) @binding(0) var<uniform> third: Params;
@group(3) @binding(0) var<uniform> fourth: Params;
@vertex fn from_last(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p.x * fourth.depth, p.y, third.depth, 1.0);
}
@vertex fn from_second(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p, second.depth, 1.0);
}
@vertex fn shifted(@location(0) p: vec2<f32>, @location(1) s: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p + s, params.depth, 1.0);
}
@vertex fn from_fifth(@location(0) p: vec2<f32>, @builtin(instance_index) n: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(select(vec2<f32>(9.0), p, n >= 5u), params.depth, 1.0);
}
@fragment fn color() -> @location(0) vec4<f32> {
    return params.color;
}
@fragment fn transparent() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, 1.0, 1.0, 0.0);
}
struct Two { @location(0) a: vec4<f32>, @location(1) b: vec4<f32> }
@fragment fn two() -> Two {
    return Two(params.color, params.color);
}
@fragment fn write() -> @location(0) vec4<f32> {
    written[0] = 7u;
    return params.color;
}
@fragment fn reads() -> @location(0) vec4<f32> {
    return vec4<f32>(f32(source[0]) / 255.0, 0.0, 0.0, 1.0);
}
@fragment fn counting() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0);
}
@fragment fn per_sample(@builtin(sample_index) i: u32) -> @location(0) vec4<f32> {
    return vec4<f32>(f32(i) / 3.0, 0.0, 0.0, 1.0);
}
struct Varied { @builtin(position) p: vec4<f32>, @location(0) @interpolate(perspective, sample) u: f32 }
@vertex fn varied(@location(0) p: vec2<f32>) -> Varied {
    return Varied(vec4<f32>(p, 0.5, 1.0), (p.x + 1.0) * 0.5);
}
@fragment fn at_sample(@location(0) @interpolate(perspective, sample) u: f32) -> @location(0) vec4<f32> {
    return vec4<f32>(u, 0.0, 0.0, 1.0);
}
";

/// What the tests draw with: one recorder and the blocks they share.
struct Kit {
    r: Recorder,
    quad: Id,
    layout: Id,
    blend: Id,
    raster: Id,
    scissored: Id,
    uniforms: Id,
}

fn shader(r: &mut Recorder, entry: &str, stage: ShaderStage) -> Id {
    let module = naga::front::wgsl::parse_str(PROGRAMS).unwrap();
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::MULTISAMPLED_SHADING,
    )
    .validate(&module)
    .unwrap();
    r.create_shader(&ShaderModule {
        module,
        info,
        entry_point: entry.into(),
        stage,
        key: *blake3::hash(entry.as_bytes()).as_bytes(),
    })
    .unwrap()
}

fn raster_desc(scissor: bool) -> RasterDesc {
    RasterDesc {
        fill: FillMode::Solid,
        cull: CullMode::None,
        front: FrontFace::CounterClockwise,
        depth_bias: 0,
        depth_bias_slope: 0,
        depth_bias_clamp: 0,
        depth_clip: true,
        scissor,
        line_width: 1.0f32.to_bits(),
        provoking: ProvokingVertex::First,
        depth_minus_one: false,
        sample_mask: !0,
    }
}

impl Kit {
    fn new() -> Kit {
        Kit::on(full())
    }

    fn on(mut r: Recorder) -> Kit {
        let quad = r
            .create_buffer(&BufferDesc {
                size: 32,
                usage: BufferUsage::VERTEX | BufferUsage::COPY_DST,
                intent: MapIntent::Rarely,
            })
            .unwrap();
        let corners: Vec<u8> = [-1.0f32, -1.0, -1.0, 1.0, 1.0, -1.0, 1.0, 1.0]
            .iter()
            .flat_map(|f| f.to_le_bytes())
            .collect();
        r.write_buffer(&quad, 0, &corners, WriteMode::Discard);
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
        let raster = r.create_raster(&raster_desc(false)).unwrap();
        let scissored = r.create_raster(&raster_desc(true)).unwrap();
        let uniforms = r
            .create_buffer(&BufferDesc {
                size: 256 * 8,
                usage: BufferUsage::UNIFORM | BufferUsage::COPY_DST,
                intent: MapIntent::Rarely,
            })
            .unwrap();
        Kit {
            r,
            quad,
            layout,
            blend,
            raster,
            scissored,
            uniforms,
        }
    }

    fn program(&mut self, fragment: &str) -> Id {
        let v = shader(&mut self.r, "vs", ShaderStage::Vertex);
        let f = shader(&mut self.r, fragment, ShaderStage::Fragment);
        self.r
            .create_program(&Program::Render {
                vertex: &v,
                fragment: Some(&f),
            })
            .unwrap()
    }

    fn depth(&mut self, compare: Option<CompareFn>, write: bool) -> Id {
        self.r
            .create_depth_stencil(&DepthStencilDesc {
                depth_compare: compare,
                depth_write: write,
                stencil: None,
                stencil_read_mask: [0xff; 2],
                stencil_write_mask: [0xff; 2],
                depth_bounds: None,
            })
            .unwrap()
    }

    /// The parameters of draw `slot`: a colour and a depth, in a binding set of their own.
    fn params(&mut self, slot: u64, color: [f32; 4], depth: f32) -> Id {
        let bytes: Vec<u8> = color
            .iter()
            .chain(&[depth])
            .flat_map(|f| f.to_le_bytes())
            .collect();
        self.r
            .write_buffer(&self.uniforms, slot * 256, &bytes, WriteMode::Ordered);
        self.r
            .create_binding_set(&[BindingEntry {
                binding: 0,
                stages: StageSet::VERTEX | StageSet::FRAGMENT,
                resource: BindingResource::UniformBuffer(BufferRange {
                    buffer: &self.uniforms,
                    offset: slot * 256,
                    size: 32,
                }),
            }])
            .unwrap()
    }

    fn target(&mut self, width: u32, height: u32, format: Format) -> Target<Recorder> {
        self.target_of(width, height, format, 1)
    }

    fn target_of(
        &mut self,
        width: u32,
        height: u32,
        format: Format,
        samples: u32,
    ) -> Target<Recorder> {
        let texture = self
            .r
            .create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format,
                width,
                height,
                depth_or_layers: 1,
                mip_levels: 1,
                samples,
                usage: TextureUsage::RENDER
                    | TextureUsage::COPY_SRC
                    | TextureUsage::COPY_DST
                    | TextureUsage::SAMPLE,
                cube: false,
                reinterpret: false,
            })
            .unwrap();
        let view = self
            .r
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
            .unwrap();
        Target {
            view,
            texture,
            format,
            mip: 0,
            layer: 0,
            depth_slice: 0,
            width,
            height,
            samples,
        }
    }

    /// Draws the full-screen quad at the pass's size, with the scissors the tracker gave.
    #[allow(clippy::too_many_arguments)]
    fn draw(
        &mut self,
        size: (u32, u32),
        area: Option<ScissorRect>,
        program: &Id,
        depth_stencil: &Id,
        sets: [Option<&Id>; MAX_BINDING_SETS],
    ) {
        let mut scissors = Vec::new();
        if let Some(area) = area {
            cut_scissors(&[], area, &mut scissors);
        }
        let viewport = [Viewport {
            x: 0f32.to_bits(),
            y: 0f32.to_bits(),
            width: (size.0 as f32).to_bits(),
            height: (size.1 as f32).to_bits(),
            min_depth: 0f32.to_bits(),
            max_depth: 1f32.to_bits(),
        }];
        let streams = [Some(VertexBinding {
            buffer: &self.quad,
            offset: 0,
        })];
        let call = DrawCall {
            program,
            blend: &self.blend,
            depth_stencil,
            raster: if area.is_some() {
                &self.scissored
            } else {
                &self.raster
            },
            vertex_layout: &self.layout,
            bindings: sets,
            vertex_buffers: &streams,
            index: None,
            topology: Topology::TriangleStrip,
            restart: false,
            viewports: &viewport,
            scissors: &scissors,
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range: DrawRange::Vertices {
                first: 0,
                count: 4,
                first_instance: 0,
                instances: 1,
            },
        };
        self.r.draw(&call);
    }

    fn read(&mut self, t: &Target<Recorder>, texel: usize) -> Vec<u8> {
        let mut out = vec![0; (t.width * t.height) as usize * texel];
        self.r
            .read_back_now(
                &ReadSource::Texture {
                    region: TextureRegion {
                        texture: &t.texture,
                        mip: 0,
                        layer: 0,
                        origin: Origin { x: 0, y: 0, z: 0 },
                        stencil: false,
                    },
                    extent: Extent {
                        width: t.width,
                        height: t.height,
                        depth_or_layers: 1,
                    },
                },
                &mut out,
            )
            .unwrap();
        out
    }

    fn calls(&self, name: &str) -> usize {
        self.r.calls.iter().filter(|c| c.name() == name).count()
    }

    fn healthy(&mut self) {
        assert_eq!(self.r.violations, Vec::<String>::new());
        assert_eq!(self.r.status(), DeviceStatus::Ok);
    }
}

fn colors(t: Target<Recorder>) -> PassTargets<Recorder> {
    let mut colors: [Option<ColorTarget<Recorder>>; MAX_COLOR_TARGETS] = Default::default();
    colors[0] = Some(ColorTarget {
        target: t,
        resolve: None,
    });
    PassTargets {
        colors,
        depth: None,
        empty: None,
    }
}

fn f32s(v: [f32; 4]) -> [u32; 4] {
    v.map(f32::to_bits)
}

/// A tracker's pass is open from the draw or explicit pass that opens it to its close or end, and
/// its generation changes at each target change, depth-stencil clear and explicit pass (four
/// generations, each its own), never at a colour clear.
#[test]
fn a_tracker_tells_its_open_pass_and_each_target_generation() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let t = k.target(2, 2, Format::Rgba8Unorm);
    let mut generations = vec![passes.generation()];
    let mut open = vec![passes.is_open()];
    passes.set_targets(&mut k.r, colors(t.clone())).unwrap();
    generations.push(passes.generation());
    open.push(passes.is_open());
    passes.before_draw(&mut k.r, &[]).unwrap();
    open.push(passes.is_open());
    passes.close(&mut k.r).unwrap();
    open.push(passes.is_open());
    passes.clear_depth_stencil(&mut k.r, None, None).unwrap();
    generations.push(passes.generation());
    passes
        .begin(&mut k.r, colors(t.clone()), PassOps::LOAD_STORE)
        .unwrap();
    generations.push(passes.generation());
    open.push(passes.is_open());
    passes.end(&mut k.r).unwrap();
    open.push(passes.is_open());
    passes
        .clear_color(&mut k.r, 0, f32s([0.0, 0.0, 1.0, 1.0]))
        .unwrap();
    assert_eq!(open, [false, false, true, false, true, false]);
    let distinct: std::collections::BTreeSet<u64> = generations.iter().copied().collect();
    assert_eq!(distinct.len(), 4, "{generations:?}");
    assert_eq!(passes.generation(), generations[3]);
    k.healthy();
}

#[test]
fn an_implicit_fronts_clear_becomes_the_passs_load() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let t = k.target(2, 2, Format::Rgba8Unorm);
    passes.set_targets(&mut k.r, colors(t.clone())).unwrap();
    passes
        .clear_color(&mut k.r, 0, f32s([1.0, 0.0, 0.0, 1.0]))
        .unwrap();
    let p = k.program("color");
    let none = k.depth(None, false);
    let set = k.params(0, [0.0, 1.0, 0.0, 1.0], 0.5);
    let area = passes.before_draw(&mut k.r, &[]).unwrap();
    assert_eq!(area, None);
    k.draw((2, 1), None, &p, &none, [Some(&set), None, None, None]);
    passes.close(&mut k.r).unwrap();
    // One pass: the clear was its load, and the draw covered the top row.
    assert_eq!(k.calls("begin_pass"), 1);
    let got = k.read(&t, 4);
    assert_eq!(
        got,
        [
            [0, 255, 0, 255],
            [0, 255, 0, 255],
            [255, 0, 0, 255],
            [255, 0, 0, 255]
        ]
        .concat()
    );

    // A clear no draw follows still happens, in a pass of its own, before the read.
    passes
        .clear_color(&mut k.r, 0, f32s([0.0, 0.0, 1.0, 1.0]))
        .unwrap();
    passes.close(&mut k.r).unwrap();
    assert_eq!(k.calls("begin_pass"), 2);
    assert_eq!(k.read(&t, 4), [0, 0, 255, 255].repeat(4));
    k.healthy();
}

#[test]
fn a_larger_depth_buffer_is_fitted() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let color = k.target(4, 3, Format::Rgba8Unorm);
    let depth = k.target(8, 6, Format::Depth32Float);
    let mut targets = colors(color.clone());
    targets.depth = Some(depth.clone());
    passes.set_targets(&mut k.r, targets).unwrap();
    passes
        .clear_color(&mut k.r, 0, f32s([0.0, 0.0, 0.0, 1.0]))
        .unwrap();
    passes
        .clear_depth_stencil(&mut k.r, Some(1.0f32.to_bits()), None)
        .unwrap();
    let p = k.program("color");
    let less = k.depth(Some(CompareFn::Less), true);
    let set = k.params(0, [1.0, 1.0, 1.0, 1.0], 0.5);
    let textures = k.calls("create_texture");
    let area = passes.before_draw(&mut k.r, &[]).unwrap();
    assert_eq!(
        area,
        Some(ScissorRect {
            x: 0,
            y: 0,
            width: 4,
            height: 3
        })
    );
    // The colour target went to an 8 by 6 temporary; cleared, so nothing copied in.
    assert_eq!(k.calls("create_texture"), textures + 1);
    assert_eq!(k.calls("copy_texture"), 0);
    k.draw((8, 6), area, &p, &less, [Some(&set), None, None, None]);
    passes.close(&mut k.r).unwrap();
    // Stored, so the common area went back.
    assert_eq!(k.calls("copy_texture"), 1);
    assert_eq!(k.read(&color, 4), [255; 4].repeat(12));
    let d = k.read(&depth, 4);
    for y in 0..6 {
        for x in 0..8 {
            let at = (y * 8 + x) * 4;
            let z = f32::from_le_bytes(d[at..at + 4].try_into().unwrap());
            let want = if x < 4 && y < 3 { 0.5 } else { 1.0 };
            assert_eq!(z, want, "depth at ({x}, {y})");
        }
    }
    assert_eq!(
        k.r.slow_paths().counts[SlowPath::AttachmentsFitted as usize],
        1
    );

    // The next pass loads the colour target: its common area is copied in, and the pooled
    // temporary is used again.
    let nearer = k.params(1, [1.0, 0.0, 0.0, 1.0], 0.25);
    let area = passes.before_draw(&mut k.r, &[]).unwrap();
    assert_eq!(k.calls("copy_texture"), 2);
    assert_eq!(k.calls("create_texture"), textures + 1);
    k.draw((8, 6), area, &p, &less, [Some(&nearer), None, None, None]);
    passes.close(&mut k.r).unwrap();
    assert_eq!(k.calls("copy_texture"), 3);
    assert_eq!(k.read(&color, 4), [255, 0, 0, 255].repeat(12));
    k.healthy();
}

/// Two colour targets, each as wide as the other is high, are drawn in one pass of the first one's size: the draw covers
/// what both have, and the rest of each keeps what it held.
#[test]
fn colour_targets_of_different_sizes_are_fitted() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let small = k.target(2, 3, Format::Rgba8Unorm);
    let large = k.target(3, 2, Format::Rgba8Unorm);
    let before: Vec<u8> = (0..24).collect();
    k.r.write_texture(
        &TextureRegion {
            texture: &large.texture,
            mip: 0,
            layer: 0,
            origin: Origin { x: 0, y: 0, z: 0 },
            stencil: false,
        },
        Extent {
            width: 3,
            height: 2,
            depth_or_layers: 1,
        },
        &before,
        12,
        2,
        WriteMode::Ordered,
    );
    let mut targets = colors(small.clone());
    targets.colors[1] = Some(ColorTarget {
        target: large.clone(),
        resolve: None,
    });
    passes.set_targets(&mut k.r, targets).unwrap();
    let p = k.program("two");
    let none = k.depth(None, false);
    let set = k.params(0, [0.0, 0.0, 1.0, 1.0], 0.5);
    let area = passes.before_draw(&mut k.r, &[]).unwrap();
    // The pass takes colour target 0's size; the wider one is loaded into a temporary.
    assert_eq!(area.map(|a| (a.width, a.height)), Some((2, 2)));
    assert_eq!(k.calls("copy_texture"), 1);
    k.draw((2, 3), area, &p, &none, [Some(&set), None, None, None]);
    passes.close(&mut k.r).unwrap();
    let row = [0, 0, 255, 255].repeat(2);
    assert_eq!(k.read(&small, 4), [row.clone(), row, vec![0; 8]].concat());
    let mut want = before.clone();
    for y in 0..2 {
        for x in 0..2 {
            want[y * 12 + x * 4..][..4].copy_from_slice(&[0, 0, 255, 255]);
        }
    }
    assert_eq!(k.read(&large, 4), want);
    k.healthy();
}

/// A multisampled colour target larger than the pass, its common area loaded into and stored from a
/// temporary by draws: each sample read and written where the back end reads samples in programs,
/// otherwise (`lacking` a feature that needs) through the resolved value, which makes the samples of a pixel equal. Each
/// sample of the larger target is read afterwards by a program loading it.
fn multisampled_targets_fitted(lacking: Features) {
    let direct = lacking.is_empty();
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let small = k.target_of(2, 4, Format::Rgba8Unorm, 4);
    let large = k.target_of(4, 3, Format::Rgba8Unorm, 4);
    let none = k.depth(None, false);
    let set = k.params(0, [1.0, 1.0, 1.0, 1.0], 0.5);
    // Sample i of every texel of the larger target holds i / 3 in red.
    let per_sample = k.program("per_sample");
    passes.set_targets(&mut k.r, colors(large.clone())).unwrap();
    let area = passes.before_draw(&mut k.r, &[]).unwrap();
    k.draw(
        (4, 3),
        area,
        &per_sample,
        &none,
        [Some(&set), None, None, None],
    );

    k.r.caps.features.remove(lacking);

    // Both as targets of one pass of the smaller one's size; a draw covers the top row.
    let mut targets = colors(small.clone());
    targets.colors[1] = Some(ColorTarget {
        target: large.clone(),
        resolve: None,
    });
    passes.set_targets(&mut k.r, targets).unwrap();
    let two = k.program("two");
    let area = passes.before_draw(&mut k.r, &[]).unwrap();
    assert_eq!(area.map(|a| (a.width, a.height)), Some((2, 3)));
    k.draw((2, 1), area, &two, &none, [Some(&set), None, None, None]);
    passes.close(&mut k.r).unwrap();
    assert_eq!(k.calls("copy_texture"), 0);
    assert_eq!(
        k.r.slow_paths().counts[SlowPath::AttachmentsFitted as usize],
        1
    );
    let resolved = k.r.slow_paths().counts[SlowPath::MultisampleCopyResolved as usize];
    assert_eq!(resolved, if direct { 0 } else { 2 });

    // Every sample of the larger target, as the recording back end holds them: sample i's red in
    // channel i (a back end without MULTISAMPLE_READ cannot load them in a program).
    let held = texture_bytes(&k.r, large.texture).unwrap();
    let got: Vec<u8> = (0..12)
        .flat_map(|t| (0..4).map(move |s| (s, t)))
        .map(|(s, t)| held[s * 48 + t * 4])
        .collect();
    for y in 0..3 {
        for x in 0..4 {
            let at = (y * 4 + x) * 4;
            let texel = &got[at..at + 4];
            if x < 2 && y == 0 {
                assert_eq!(texel, [255; 4], "drawn at ({x}, {y})");
            } else if x < 2 && !direct {
                // Loaded and stored through the resolved value, the same in every sample.
                assert!(
                    texel.iter().all(|&v| v == texel[0]) && (127..=128).contains(&texel[0]),
                    "resolved at ({x}, {y}): {texel:?}"
                );
            } else {
                assert_eq!(texel, [0, 85, 170, 255], "kept at ({x}, {y})");
            }
        }
    }
    k.healthy();
}

#[test]
fn multisampled_targets_of_different_sizes_are_fitted_sample_by_sample() {
    multisampled_targets_fitted(Features::empty());
}

#[test]
fn multisampled_targets_of_different_sizes_are_fitted_through_the_resolved_value() {
    for lacking in [Features::MULTISAMPLE_READ, Features::SAMPLE_SHADING] {
        multisampled_targets_fitted(lacking);
    }
}

/// A program run per sample sees its varyings at that sample's own position.
///
/// On a 1 by 1 target of 4 samples, a varying of the framebuffer's x interpolated at the sample
/// holds each sample's x in WebGPU's standard 4-sample pattern: 0.375, 0.875, 0.125 and 0.625,
/// stored as red 96, 223, 32 and 159.
#[test]
fn a_program_run_per_sample_sees_each_samples_own_position() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let target = k.target_of(1, 1, Format::Rgba8Unorm, 4);
    let v = shader(&mut k.r, "varied", ShaderStage::Vertex);
    let f = shader(&mut k.r, "at_sample", ShaderStage::Fragment);
    let program =
        k.r.create_program(&Program::Render {
            vertex: &v,
            fragment: Some(&f),
        })
        .unwrap();
    let none = k.depth(None, false);
    passes
        .set_targets(&mut k.r, colors(target.clone()))
        .unwrap();
    let area = passes.before_draw(&mut k.r, &[]).unwrap();
    k.draw((1, 1), area, &program, &none, [None; MAX_BINDING_SETS]);
    passes.close(&mut k.r).unwrap();
    k.healthy();
    let held = texture_bytes(&k.r, target.texture).unwrap();
    let reds: Vec<u8> = (0..4).map(|s| held[s * 4]).collect();
    assert_eq!(reds, [96, 223, 32, 159]);
}

/// Integer samples, unsigned and signed, cannot be resolved, so without reading samples in
/// programs the tracker reports the fitting absent.
#[test]
fn integer_multisampled_targets_need_multisample_reads_to_be_fitted() {
    for format in [Format::Rgba8Uint, Format::Rgba8Sint] {
        let mut k = Kit::on(with_caps(|c| c.features.remove(Features::MULTISAMPLE_READ)));
        let mut passes = PassTracker::default();
        let small = k.target_of(2, 2, format, 4);
        let large = k.target_of(3, 3, format, 4);
        let mut targets = colors(small);
        targets.colors[1] = Some(ColorTarget {
            target: large,
            resolve: None,
        });
        passes.set_targets(&mut k.r, targets).unwrap();
        assert_eq!(
            passes.before_draw(&mut k.r, &[]),
            Err(GpuError::Absent(Features::MULTISAMPLE_READ)),
            "{format:?}"
        );
    }
}

/// Where the back end reads samples in programs, integer samples, unsigned and signed, are fitted
/// sample by sample through a program reading them as their own type: the pass takes the smaller
/// target's size and the larger one keeps every sample.
#[test]
fn integer_multisampled_targets_are_fitted_sample_by_sample() {
    for format in [Format::Rgba8Uint, Format::Rgba8Sint] {
        let mut k = Kit::new();
        let mut passes = PassTracker::default();
        let small = k.target_of(2, 2, format, 4);
        let large = k.target_of(3, 3, format, 4);
        let before = texture_bytes(&k.r, large.texture).unwrap().to_vec();
        let mut targets = colors(small);
        targets.colors[1] = Some(ColorTarget {
            target: large.clone(),
            resolve: None,
        });
        passes.set_targets(&mut k.r, targets).unwrap();
        let area = passes.before_draw(&mut k.r, &[]).unwrap();
        assert_eq!(
            area.map(|a| (a.width, a.height)),
            Some((2, 2)),
            "{format:?}"
        );
        passes.close(&mut k.r).unwrap();
        let after = texture_bytes(&k.r, large.texture).unwrap().to_vec();
        assert_eq!(after, before, "{format:?}");
        k.healthy();
    }
}

/// An explicit pass on a colour target and a depth buffer cleared to 1.0 with `depth` ops, whose
/// first draw writes storage and depth 0.25 in the left column and whose second reads the storage
/// with depth Less at 0.5 over everything, writing (7, 0, 0). Gives the tracker's answer to the
/// second draw, the colour target and the kit.
fn split_explicit(
    depth: AspectOps<u32>,
) -> (Result<Option<ScissorRect>, GpuError>, Target<Recorder>, Kit) {
    let mut k = Kit::new();
    let color = k.target(2, 2, Format::Rgba8Unorm);
    let depth_target = k.target(2, 2, Format::Depth32Float);
    let storage =
        k.r.create_buffer(&BufferDesc {
            size: 16,
            usage: BufferUsage::STORAGE | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    let entry = |binding, writable| BindingEntry {
        binding,
        stages: StageSet::FRAGMENT,
        resource: BindingResource::StorageBuffer {
            range: BufferRange {
                buffer: &storage,
                offset: 0,
                size: 16,
            },
            writable,
        },
    };
    let writes = k.r.create_binding_set(&[entry(160, true)]).unwrap();
    let reads = k.r.create_binding_set(&[entry(161, false)]).unwrap();
    let write = k.program("write");
    let read = k.program("reads");
    let less = k.depth(Some(CompareFn::Less), !depth.read_only);
    let near = k.params(0, [0.0, 1.0, 0.0, 1.0], 0.25);
    let far = k.params(1, [0.0, 0.0, 1.0, 1.0], 0.5);
    let mut targets = colors(color.clone());
    targets.depth = Some(depth_target);
    let mut ops = PassOps::LOAD_STORE;
    ops.colors[0] = (LoadOp::Clear(f32s([0.0, 0.0, 0.0, 1.0])), StoreOp::Store);
    ops.depth = depth;
    let mut passes = PassTracker::default();
    passes.begin(&mut k.r, targets, ops).unwrap();
    let area = passes
        .before_draw(
            &mut k.r,
            &[ScopeUse {
                resource: 1,
                storage_write: true,
            }],
        )
        .unwrap();
    assert_eq!(area, None);
    k.draw(
        (2, 2),
        Some(ScissorRect {
            x: 0,
            y: 0,
            width: 1,
            height: 2,
        }),
        &write,
        &less,
        [Some(&near), Some(&writes), None, None],
    );
    let answer = passes.before_draw(
        &mut k.r,
        &[ScopeUse {
            resource: 1,
            storage_write: false,
        }],
    );
    if let Ok(area) = answer {
        assert_eq!(area, None);
        k.draw(
            (2, 2),
            area,
            &read,
            &less,
            [Some(&far), Some(&reads), None, None],
        );
        passes.end(&mut k.r).unwrap();
    }
    (answer, color, k)
}

/// A split explicit pass ends its first part with Store and begins the second with Load and the
/// pass's own store and read-only aspects, so the second draw is tested against the depth the first
/// wrote.
#[test]
fn a_split_explicit_pass_keeps_its_depth_and_ops_between_parts() {
    let (answer, color, mut k) = split_explicit(AspectOps {
        load: LoadOp::Clear(1.0f32.to_bits()),
        store: StoreOp::Store,
        read_only: false,
    });
    assert!(answer.is_ok());
    assert_eq!(
        k.r.slow_paths().counts[SlowPath::UsageScopeSplit as usize],
        1
    );
    let mut want = Vec::new();
    for _y in 0..2 {
        for x in 0..2 {
            want.extend_from_slice(if x == 0 {
                &[0, 255, 0, 255]
            } else {
                &[7, 0, 0, 255]
            });
        }
    }
    assert_eq!(k.read(&color, 4), want);
    k.healthy();

    // Read-only depth stays read-only in the second part.
    let (answer, _, mut k) = split_explicit(AspectOps {
        load: LoadOp::Load,
        store: StoreOp::Store,
        read_only: true,
    });
    assert!(answer.is_ok());
    let passes: Vec<_> =
        k.r.calls
            .iter()
            .filter_map(|c| match c {
                Call::BeginPass(p) => Some(p.clone()),
                _ => None,
            })
            .collect();
    assert_eq!(passes.len(), 2);
    let depth = passes[1].depth.unwrap().1.unwrap();
    assert!(depth.read_only);
    assert_eq!(depth.load, LoadOp::Load);
    assert_eq!(passes[1].colors[0].unwrap().3, LoadOp::Load);
    k.healthy();
}

/// A split of an explicit pass that discards an attachment would lose what its first part drew, so
/// the tracker refuses it.
#[test]
fn a_split_of_a_pass_that_discards_is_refused() {
    let (answer, _, mut k) = split_explicit(AspectOps {
        load: LoadOp::Clear(1.0f32.to_bits()),
        store: StoreOp::Discard,
        read_only: false,
    });
    assert!(matches!(answer, Err(GpuError::Invalid(_))));
    assert_eq!(
        k.r.slow_paths().counts[SlowPath::UsageScopeSplit as usize],
        0
    );
    k.healthy();
}

/// An attachment of `format` that is only rendered to.
fn attachment(
    k: &mut Kit,
    width: u32,
    height: u32,
    format: Format,
    samples: u32,
) -> Target<Recorder> {
    let texture =
        k.r.create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format,
            width,
            height,
            depth_or_layers: 1,
            mip_levels: 1,
            samples,
            usage: TextureUsage::RENDER,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    let view =
        k.r.create_view(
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
        .unwrap();
    Target {
        view,
        texture,
        format,
        mip: 0,
        layer: 0,
        depth_slice: 0,
        width,
        height,
        samples,
    }
}

/// The tracker's answer to a draw reading what the one before wrote as storage, and its splits.
///
/// An explicit pass begun on a 2 by 2 colour target and a depth target of `depth` (if any) with `ops`,
/// where one draw writes storage and the next reads it: the tracker's answer to the second draw, and
/// how many times it split a pass.
fn split_with(depth: Option<Format>, ops: PassOps) -> (Result<Option<ScissorRect>, GpuError>, u64) {
    let mut k = Kit::new();
    let color = k.target(2, 2, Format::Rgba8Unorm);
    let mut targets = colors(color);
    targets.depth = depth.map(|f| attachment(&mut k, 2, 2, f, 1));
    let mut passes = PassTracker::default();
    passes.begin(&mut k.r, targets, ops).unwrap();
    let write = ScopeUse {
        resource: 1,
        storage_write: true,
    };
    passes.before_draw(&mut k.r, &[write]).unwrap();
    let read = ScopeUse {
        resource: 1,
        storage_write: false,
    };
    let answer = passes.before_draw(&mut k.r, &[read]);
    if answer.is_ok() {
        passes.end(&mut k.r).unwrap();
    }
    k.healthy();
    let splits = k.r.slow_paths().counts[SlowPath::UsageScopeSplit as usize];
    (answer, splits)
}

/// A split is refused exactly where the pass discards an attachment it has.
///
/// A colour target's discard counts, a discard named for a colour slot with no target or for an aspect the depth
/// format lacks does not, and a stencil aspect stored is no discard.
#[test]
fn a_split_is_refused_only_where_an_attachment_the_pass_has_is_discarded() {
    let refused = |r: &(Result<Option<ScissorRect>, GpuError>, u64)| {
        matches!(r, (Err(GpuError::Invalid(_)), 0))
    };
    let split = |r: &(Result<Option<ScissorRect>, GpuError>, u64)| matches!(r, (Ok(None), 1));
    let discard = AspectOps {
        load: LoadOp::Load,
        store: StoreOp::Discard,
        read_only: false,
    };
    // The colour target discarded, no depth target.
    let mut ops = PassOps::LOAD_STORE;
    ops.colors[0].1 = StoreOp::Discard;
    assert!(refused(&split_with(None, ops)), "colour target discarded");
    // A discard for colour slot 1, which has no target.
    let mut ops = PassOps::LOAD_STORE;
    ops.colors[1].1 = StoreOp::Discard;
    assert!(split(&split_with(None, ops)), "slot without a target");
    // Depth discarded on a stencil-only target.
    let mut ops = PassOps::LOAD_STORE;
    ops.depth = discard;
    assert!(
        split(&split_with(Some(Format::Stencil8), ops)),
        "no depth aspect"
    );
    // Stencil discarded on a depth-only target.
    let mut ops = PassOps::LOAD_STORE;
    ops.stencil = AspectOps {
        load: LoadOp::Load,
        store: StoreOp::Discard,
        read_only: false,
    };
    assert!(
        split(&split_with(Some(Format::Depth32Float), ops)),
        "no stencil aspect"
    );
    // Both aspects stored, then the stencil discarded, on a target with both.
    let both = Some(Format::Depth24PlusStencil8);
    assert!(split(&split_with(both, PassOps::LOAD_STORE)), "both stored");
    assert!(refused(&split_with(both, ops)), "stencil discarded");
}

/// The second part of a split pass keeps both aspects of its depth target as the first left them: each is loaded there,
/// though the pass itself clears it.
#[test]
fn a_split_pass_clears_neither_aspect_twice() {
    let mut k = Kit::new();
    let mut targets = colors(k.target(2, 2, Format::Rgba8Unorm));
    targets.depth = Some(attachment(&mut k, 2, 2, Format::Depth24PlusStencil8, 1));
    let mut ops = PassOps::LOAD_STORE;
    ops.depth.load = LoadOp::Clear(0.5f32.to_bits());
    ops.stencil.load = LoadOp::Clear(7);
    let mut passes = PassTracker::default();
    passes.begin(&mut k.r, targets, ops).unwrap();
    for storage_write in [false, true] {
        let used = ScopeUse {
            resource: 1,
            storage_write,
        };
        passes.before_draw(&mut k.r, &[used]).unwrap();
    }
    passes.end(&mut k.r).unwrap();
    let loads: Vec<_> =
        k.r.calls
            .iter()
            .filter_map(|call| match call {
                Call::BeginPass(pass) => pass.depth.as_ref(),
                _ => None,
            })
            .map(|(_, depth, stencil)| (depth.unwrap().load, stencil.unwrap().load))
            .collect();
    let cleared = (ops.depth.load, ops.stencil.load);
    assert_eq!(loads, [cleared, (LoadOp::Load, LoadOp::Load)]);
    k.healthy();
}

/// A storage write after a read of the same resource splits the pass.
///
/// A draw writing as storage what an earlier draw of the pass read splits the pass, though nothing
/// in the pass was written as storage before.
#[test]
fn a_storage_write_after_a_read_splits_the_pass() {
    let mut k = Kit::new();
    let color = k.target(2, 2, Format::Rgba8Unorm);
    let mut passes = PassTracker::default();
    passes.set_targets(&mut k.r, colors(color)).unwrap();
    let read = ScopeUse {
        resource: 3,
        storage_write: false,
    };
    let write = ScopeUse {
        resource: 3,
        storage_write: true,
    };
    passes.before_draw(&mut k.r, &[read]).unwrap();
    passes.before_draw(&mut k.r, &[write]).unwrap();
    passes.close(&mut k.r).unwrap();
    assert_eq!(k.calls("begin_pass"), 2);
    assert_eq!(
        k.r.slow_paths().counts[SlowPath::UsageScopeSplit as usize],
        1
    );
    // A different resource written does not split.
    let other = ScopeUse {
        resource: 4,
        storage_write: true,
    };
    passes.before_draw(&mut k.r, &[read]).unwrap();
    passes.before_draw(&mut k.r, &[other]).unwrap();
    passes.close(&mut k.r).unwrap();
    assert_eq!(k.calls("begin_pass"), 3);
    k.healthy();
}

/// A pass is split by the use that meets an earlier one, whatever the order its draws used their resources in: nine read in a
/// jumbled order and nine written, then each used the other way.
#[test]
fn a_pass_remembers_each_resource_used_in_any_order() {
    let uses = |numbers: [u64; 9], storage_write| {
        numbers.map(|resource| ScopeUse {
            resource,
            storage_write,
        })
    };
    let jumbled = [5, 9, 1, 7, 3, 8, 2, 6, 4];
    for first in [false, true] {
        for number in 1..=10 {
            let mut k = Kit::new();
            let color = k.target(2, 2, Format::Rgba8Unorm);
            let mut passes = PassTracker::default();
            passes.set_targets(&mut k.r, colors(color)).unwrap();
            for one in uses(jumbled, first) {
                passes.before_draw(&mut k.r, &[one]).unwrap();
            }
            let again = ScopeUse {
                resource: number,
                storage_write: first,
            };
            passes.before_draw(&mut k.r, &[again]).unwrap();
            assert_eq!(k.calls("begin_pass"), 1, "{number}, written {first}");
            let other = ScopeUse {
                resource: number,
                storage_write: !first,
            };
            passes.before_draw(&mut k.r, &[other]).unwrap();
            passes.close(&mut k.r).unwrap();
            assert_eq!(k.calls("begin_pass"), 2, "{number}, written {first}");
            k.healthy();
        }
    }
}

/// Each aspect's operations of a recorded depth-stencil attachment.
type DepthOps = (Option<AspectOps<u32>>, Option<AspectOps<u8>>);

/// How many passes closing the tracker makes after `clear`, and their depth-stencil operations.
fn passes_for_clears(
    depth: Option<Format>,
    clear: impl FnOnce(&mut PassTracker<Recorder>, &mut Recorder),
) -> (usize, Vec<Option<DepthOps>>) {
    let mut k = Kit::new();
    let color = k.target(2, 2, Format::Rgba8Unorm);
    let mut targets = colors(color);
    targets.depth = depth.map(|f| attachment(&mut k, 2, 2, f, 1));
    let mut passes = PassTracker::default();
    passes.set_targets(&mut k.r, targets).unwrap();
    clear(&mut passes, &mut k.r);
    passes.close(&mut k.r).unwrap();
    k.healthy();
    let depth =
        k.r.calls
            .iter()
            .filter_map(|c| match c {
                Call::BeginPass(p) => Some(p.depth.map(|d| (d.1, d.2))),
                _ => None,
            })
            .collect();
    (k.calls("begin_pass"), depth)
}

/// A clear no draw follows makes a pass only where it clears an attachment the targets have.
///
/// A colour slot with no target, an aspect the depth format lacks, or no clear at all makes none.
#[test]
fn a_pass_is_made_for_clears_only_of_attachments_the_targets_have() {
    let none = |_: &mut PassTracker<Recorder>, _: &mut Recorder| {};
    let color = [0.0f32.to_bits(); 4];
    let slot_one =
        |p: &mut PassTracker<Recorder>, r: &mut Recorder| p.clear_color(r, 1, color).unwrap();
    let depth = |p: &mut PassTracker<Recorder>, r: &mut Recorder| {
        p.clear_depth_stencil(r, Some(1.0f32.to_bits()), None)
            .unwrap()
    };
    let stencil = |p: &mut PassTracker<Recorder>, r: &mut Recorder| {
        p.clear_depth_stencil(r, None, Some(5)).unwrap()
    };
    assert_eq!(
        passes_for_clears(None, slot_one).0,
        0,
        "slot without a target"
    );
    assert_eq!(passes_for_clears(Some(Format::Depth32Float), none).0, 0);
    assert_eq!(
        passes_for_clears(Some(Format::Depth24PlusStencil8), none).0,
        0
    );
    assert_eq!(passes_for_clears(Some(Format::Stencil8), depth).0, 0);
    assert_eq!(passes_for_clears(Some(Format::Depth32Float), stencil).0, 0);
    assert_eq!(passes_for_clears(Some(Format::Depth32Float), depth).0, 1);
    // A stencil clear of a stencil target is made, loading the stencil with 5.
    let (n, depth) = passes_for_clears(Some(Format::Stencil8), stencil);
    assert_eq!(n, 1);
    let loads: Vec<_> = depth
        .iter()
        .map(|d| d.map(|(depth, stencil)| (depth.is_some(), stencil.map(|s| s.load))))
        .collect();
    assert_eq!(loads, [Some((false, Some(LoadOp::Clear(5))))]);
}

/// Temporaries are pooled by size, format and samples.
///
/// Two colour targets fitted in one pass each get their own, and a later pass of another size makes a new one.
#[test]
fn fitted_targets_each_get_a_temporary_of_their_own_size() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let a = k.target(2, 2, Format::Rgba8Unorm);
    let b = k.target(2, 2, Format::Rgba8Unorm);
    let mut targets = colors(a.clone());
    targets.colors[1] = Some(ColorTarget {
        target: b,
        resolve: None,
    });
    targets.depth = Some(attachment(&mut k, 4, 4, Format::Depth32Float, 1));
    passes.set_targets(&mut k.r, targets).unwrap();
    let textures = k.calls("create_texture");
    passes.before_draw(&mut k.r, &[]).unwrap();
    passes.close(&mut k.r).unwrap();
    assert_eq!(k.calls("create_texture"), textures + 2);
    // Again on the same size: both reused.
    passes.before_draw(&mut k.r, &[]).unwrap();
    passes.close(&mut k.r).unwrap();
    assert_eq!(k.calls("create_texture"), textures + 2);
    // A depth target of 8 by 8: one new 8 by 8 temporary.
    let mut targets = colors(a);
    targets.depth = Some(attachment(&mut k, 8, 8, Format::Depth32Float, 1));
    let textures = k.calls("create_texture");
    passes.set_targets(&mut k.r, targets).unwrap();
    passes.before_draw(&mut k.r, &[]).unwrap();
    passes.close(&mut k.r).unwrap();
    assert_eq!(k.calls("create_texture"), textures + 1);
    k.healthy();
}

/// A fitted multisampled colour target is copied into its temporary only where loaded.
///
/// Cleared, no copy pass runs; and a resolve target of the pass's own size is used as it is, with no temporary.
#[test]
fn a_fitted_multisampled_target_is_copied_in_only_where_loaded() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let small = k.target_of(2, 2, Format::Rgba8Unorm, 4);
    let mut targets = colors(small);
    targets.depth = Some(attachment(&mut k, 4, 4, Format::Depth32Float, 4));
    passes.set_targets(&mut k.r, targets.clone()).unwrap();
    passes
        .clear_color(&mut k.r, 0, f32s([0.0, 0.0, 0.0, 1.0]))
        .unwrap();
    passes.before_draw(&mut k.r, &[]).unwrap();
    assert_eq!(k.calls("begin_pass"), 1);
    passes.close(&mut k.r).unwrap();
    // Loaded: the samples are copied in by a pass of their own first.
    passes.set_targets(&mut k.r, targets).unwrap();
    let before = k.calls("begin_pass");
    passes.before_draw(&mut k.r, &[]).unwrap();
    assert_eq!(k.calls("begin_pass"), before + 2);
    passes.close(&mut k.r).unwrap();

    // Colour 0 at the pass's size with a resolve target of that size, colour 1 smaller.
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let large = k.target_of(4, 4, Format::Rgba8Unorm, 4);
    let resolve = k.target(4, 4, Format::Rgba8Unorm);
    let mut targets = colors(large);
    targets.colors[0].as_mut().unwrap().resolve = Some(resolve);
    targets.colors[1] = Some(ColorTarget {
        target: k.target_of(2, 2, Format::Rgba8Unorm, 4),
        resolve: None,
    });
    passes.set_targets(&mut k.r, targets).unwrap();
    passes
        .clear_color(&mut k.r, 1, f32s([0.0, 0.0, 0.0, 1.0]))
        .unwrap();
    let textures = k.calls("create_texture");
    passes.before_draw(&mut k.r, &[]).unwrap();
    assert_eq!(k.calls("create_texture"), textures + 1);
    passes.close(&mut k.r).unwrap();
    k.healthy();
}

/// Each colour target keeps its own load op: two fitted multisampled targets, one cleared and one
/// loaded, take one copy-in pass between them, the loaded one's, in either order; and two targets
/// of the pass's own size, the first cleared to red and the second loaded after a clear to green,
/// hold red and green.
#[test]
fn each_colour_target_keeps_its_own_load_op() {
    for cleared in [0, 1] {
        let mut k = Kit::new();
        let mut passes = PassTracker::default();
        let mut targets = colors(k.target_of(2, 2, Format::Rgba8Unorm, 4));
        targets.colors[1] = Some(ColorTarget {
            target: k.target_of(2, 2, Format::Rgba8Unorm, 4),
            resolve: None,
        });
        targets.depth = Some(attachment(&mut k, 4, 4, Format::Depth32Float, 4));
        passes.set_targets(&mut k.r, targets).unwrap();
        passes
            .clear_color(&mut k.r, cleared, f32s([0.0, 0.0, 0.0, 1.0]))
            .unwrap();
        let before = k.calls("begin_pass");
        passes.before_draw(&mut k.r, &[]).unwrap();
        assert_eq!(
            k.calls("begin_pass"),
            before + 2,
            "target {cleared} cleared"
        );
        passes.close(&mut k.r).unwrap();
        k.healthy();
    }

    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let red = k.target(2, 2, Format::Rgba8Unorm);
    let green = k.target(2, 2, Format::Rgba8Unorm);
    let mut targets = colors(red.clone());
    targets.colors[1] = Some(ColorTarget {
        target: green.clone(),
        resolve: None,
    });
    passes.set_targets(&mut k.r, targets).unwrap();
    passes
        .clear_color(&mut k.r, 1, f32s([0.0, 1.0, 0.0, 1.0]))
        .unwrap();
    passes.before_draw(&mut k.r, &[]).unwrap();
    passes.close(&mut k.r).unwrap();
    passes
        .clear_color(&mut k.r, 0, f32s([1.0, 0.0, 0.0, 1.0]))
        .unwrap();
    passes.before_draw(&mut k.r, &[]).unwrap();
    passes.close(&mut k.r).unwrap();
    assert_eq!(
        texture_bytes(&k.r, red.texture).unwrap(),
        [255, 0, 0, 255].repeat(4)
    );
    assert_eq!(
        texture_bytes(&k.r, green.texture).unwrap(),
        [0, 255, 0, 255].repeat(4)
    );
    k.healthy();
}

/// A resolve target fitted in a colour slot other than 0 holds its own slot's resolved value.
///
/// Slot 0 is a 4 by 4 multisampled target with a 4 by 4 resolve target, cleared to red; slot 1 a
/// 2 by 2 one with a 2 by 2 resolve target, cleared to green, so slot 1's target and resolve
/// target are fitted into temporaries of the pass's size. A resolve target holds the resolved
/// value of its attachment after the pass (WebGPU `resolveTarget`): red in all 16 texels of slot
/// 0's, green in all 4 of slot 1's.
#[test]
fn a_fitted_resolve_in_slot_one_holds_its_own_resolved_clear() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let first = k.target(4, 4, Format::Rgba8Unorm);
    let second = k.target(2, 2, Format::Rgba8Unorm);
    let mut targets = colors(k.target_of(4, 4, Format::Rgba8Unorm, 4));
    targets.colors[0].as_mut().unwrap().resolve = Some(first.clone());
    targets.colors[1] = Some(ColorTarget {
        target: k.target_of(2, 2, Format::Rgba8Unorm, 4),
        resolve: Some(second.clone()),
    });
    passes.set_targets(&mut k.r, targets).unwrap();
    passes
        .clear_color(&mut k.r, 0, f32s([1.0, 0.0, 0.0, 1.0]))
        .unwrap();
    passes
        .clear_color(&mut k.r, 1, f32s([0.0, 1.0, 0.0, 1.0]))
        .unwrap();
    passes.before_draw(&mut k.r, &[]).unwrap();
    passes.close(&mut k.r).unwrap();
    k.healthy();
    assert_eq!(
        texture_bytes(&k.r, first.texture).unwrap(),
        [255, 0, 0, 255].repeat(16)
    );
    assert_eq!(
        texture_bytes(&k.r, second.texture).unwrap(),
        [0, 255, 0, 255].repeat(4)
    );
}

/// A resolve target alone of another size than the pass is fitted: a 2 by 3 multisampled target
/// cleared to red, whose resolve target is 3 by 2, so only the resolve target differs from the
/// pass's size. It is resolved through a temporary of the pass's size, of which the common area
/// (2 by 2) is copied back: those 4 texels hold red, the resolved value of the clear (WebGPU
/// `resolveTarget`), its last column what it held, and the fitting is counted once.
#[test]
fn a_resolve_target_alone_of_another_size_holds_the_resolved_clear() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let resolve = k.target(3, 2, Format::Rgba8Unorm);
    let mut targets = colors(k.target_of(2, 3, Format::Rgba8Unorm, 4));
    targets.colors[0].as_mut().unwrap().resolve = Some(resolve.clone());
    passes.set_targets(&mut k.r, targets).unwrap();
    passes
        .clear_color(&mut k.r, 0, f32s([1.0, 0.0, 0.0, 1.0]))
        .unwrap();
    passes.before_draw(&mut k.r, &[]).unwrap();
    passes.close(&mut k.r).unwrap();
    k.healthy();
    assert_eq!(
        texture_bytes(&k.r, resolve.texture).unwrap(),
        [[255, 0, 0, 255].repeat(2), vec![0; 4]].concat().repeat(2)
    );
    assert_eq!(
        k.r.slow_paths().counts[SlowPath::AttachmentsFitted as usize],
        1
    );
}

/// A depth target smaller than the colour target sets the pass's size, and the colour target's
/// copies in and out cover only the common area: a 4 by 4 colour target written blue and a 2 by 2
/// depth target. A draw over the whole pass writes red into the area it returns (2 by 2); the
/// colour target's top-left 2 by 2 texels hold red and the other 12 keep blue.
#[test]
fn a_smaller_depth_target_bounds_the_pass_and_the_colour_copies() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let color = k.target(4, 4, Format::Rgba8Unorm);
    let depth = k.target(2, 2, Format::Depth32Float);
    k.r.write_texture(
        &TextureRegion {
            texture: &color.texture,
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
        &[0, 0, 255, 255].repeat(16),
        16,
        4,
        WriteMode::Ordered,
    );
    let mut targets = colors(color.clone());
    targets.depth = Some(depth);
    passes.set_targets(&mut k.r, targets).unwrap();
    let p = k.program("color");
    let none = k.depth(None, false);
    let set = k.params(0, [1.0, 0.0, 0.0, 1.0], 0.5);
    let area = passes.before_draw(&mut k.r, &[]).unwrap();
    assert_eq!(area.map(|a| (a.width, a.height)), Some((2, 2)));
    k.draw((2, 2), area, &p, &none, [Some(&set), None, None, None]);
    passes.close(&mut k.r).unwrap();
    k.healthy();
    let want: Vec<u8> = (0..16)
        .flat_map(|i| match (i % 4 < 2, i / 4 < 2) {
            (true, true) => [255, 0, 0, 255],
            _ => [0, 0, 255, 255],
        })
        .collect();
    assert_eq!(k.read(&color, 4), want);
}

/// A replaced attachment's temporary takes the front's store op, and one the front discards is not
/// copied back (`PassTracker::begin`'s fitting): slot 0 a 4 by 4 target, slot 1 a 2 by 2 one
/// fitted into a temporary of the pass's size, cleared and stored or discarded. The pass begins
/// with slot 1's store op as the front gave it, and closing copies slot 1 back once when stored
/// and not at all when discarded.
#[test]
fn a_replaced_attachment_takes_the_fronts_store_op_and_is_copied_back_only_when_stored() {
    for (store, copies) in [(StoreOp::Store, 1), (StoreOp::Discard, 0)] {
        let mut k = Kit::new();
        let mut passes = PassTracker::default();
        let mut targets = colors(k.target(4, 4, Format::Rgba8Unorm));
        targets.colors[1] = Some(ColorTarget {
            target: k.target(2, 2, Format::Rgba8Unorm),
            resolve: None,
        });
        let mut ops = PassOps::LOAD_STORE;
        ops.colors[1] = (LoadOp::Clear(f32s([0.0, 1.0, 0.0, 1.0])), store);
        passes.begin(&mut k.r, targets, ops).unwrap();
        let copied = k.calls("copy_texture");
        passes.end(&mut k.r).unwrap();
        k.healthy();
        assert_eq!(k.calls("copy_texture") - copied, copies, "{store:?}");
        let begun =
            k.r.calls
                .iter()
                .rev()
                .find_map(|c| match c {
                    Call::BeginPass(p) => Some(p.colors[1].as_ref().map(|c| c.4)),
                    _ => None,
                })
                .expect("a pass began");
        assert_eq!(begun, Some(store), "slot 1's store op");
    }
}

/// A query past its set's room ends only the interface query that was begun.
///
/// The pass past the room is refused its segment.
#[test]
fn a_query_past_its_sets_room_ends_only_what_was_begun() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let color = k.target(2, 2, Format::Rgba8Unorm);
    passes.set_targets(&mut k.r, colors(color)).unwrap();
    let queries = k.r.create_query_set(QueryKind::OcclusionAny, 1).unwrap();
    passes.set_occlusion(&mut k.r, queries, 1).unwrap();
    passes.begin_query(&mut k.r).unwrap();
    passes.before_draw(&mut k.r, &[]).unwrap();
    passes.close(&mut k.r).unwrap();
    assert!(matches!(
        passes.before_draw(&mut k.r, &[]),
        Err(GpuError::Invalid(_))
    ));
    assert_eq!(passes.end_query(&mut k.r).unwrap(), 0..1);
    assert_eq!(k.calls("begin_query"), 1);
    assert_eq!(k.calls("end_query"), 1);
}

/// A storage buffer written by one draw and read by the next: the tracker splits the pass there,
/// carrying a running query across, and the recording back end accepts it. Drawn in one pass, the
/// recording back end refuses it.
#[test]
fn a_pass_is_split_where_a_draw_reads_what_one_wrote_as_storage() {
    for tracked in [true, false] {
        let mut k = Kit::new();
        let t = k.target(2, 2, Format::Rgba8Unorm);
        let storage =
            k.r.create_buffer(&BufferDesc {
                size: 16,
                usage: BufferUsage::STORAGE | BufferUsage::COPY_DST,
                intent: MapIntent::Rarely,
            })
            .unwrap();
        let entry = |binding, writable| BindingEntry {
            binding,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::StorageBuffer {
                range: BufferRange {
                    buffer: &storage,
                    offset: 0,
                    size: 16,
                },
                writable,
            },
        };
        let writes = k.r.create_binding_set(&[entry(160, true)]).unwrap();
        let reads = k.r.create_binding_set(&[entry(161, false)]).unwrap();
        let write = k.program("write");
        let read = k.program("reads");
        let none = k.depth(None, false);
        let set = k.params(0, [0.0, 1.0, 0.0, 1.0], 0.5);
        let queries = k.r.create_query_set(QueryKind::OcclusionAny, 4).unwrap();
        let mut passes = PassTracker::default();
        if tracked {
            passes.set_targets(&mut k.r, colors(t.clone())).unwrap();
            passes.set_occlusion(&mut k.r, queries, 4).unwrap();
            passes.begin_query(&mut k.r).unwrap();
            let area = passes
                .before_draw(
                    &mut k.r,
                    &[ScopeUse {
                        resource: 1,
                        storage_write: true,
                    }],
                )
                .unwrap();
            k.draw(
                (2, 2),
                area,
                &write,
                &none,
                [Some(&set), Some(&writes), None, None],
            );
            let area = passes
                .before_draw(
                    &mut k.r,
                    &[ScopeUse {
                        resource: 1,
                        storage_write: false,
                    }],
                )
                .unwrap();
            k.draw(
                (2, 2),
                area,
                &read,
                &none,
                [Some(&set), Some(&reads), None, None],
            );
            assert_eq!(passes.end_query(&mut k.r).unwrap(), 0..2);
            passes.close(&mut k.r).unwrap();
            assert_eq!(
                k.r.slow_paths().counts[SlowPath::UsageScopeSplit as usize],
                1
            );
            assert_eq!(k.calls("begin_pass"), 2);
            assert_eq!(k.read(&t, 4), [7, 0, 0, 255].repeat(4));
            k.healthy();
        } else {
            let mut pass = PassDesc {
                colors: Default::default(),
                depth: None,
                empty: None,
                occlusion: None,
            };
            pass.colors[0] = Some(ColorAttachment {
                view: &t.view,
                depth_slice: 0,
                resolve: None,
                load: LoadOp::Load,
                store: StoreOp::Store,
            });
            k.r.begin_pass(&pass);
            k.draw(
                (2, 2),
                None,
                &write,
                &none,
                [Some(&set), Some(&writes), None, None],
            );
            k.draw(
                (2, 2),
                None,
                &read,
                &none,
                [Some(&set), Some(&reads), None, None],
            );
            k.r.end_pass();
            assert_eq!(
                k.r.violations,
                [format!(
                    "a pass uses buffer {} as writable storage and another way",
                    format!("{storage:?}")
                        .trim_start_matches("Id(")
                        .trim_end_matches(')')
                )]
            );
        }
    }
}

/// Exact counts by replay: draws that write depth are counted against the depth as it was at the
/// query's begin (the second quad, behind the first, passes nowhere), and draws that do not are
/// counted against the target itself.
#[test]
fn the_occlusion_counter_counts_exactly() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let color = k.target(4, 4, Format::Rgba8Unorm);
    let depth = k.target(4, 4, Format::Depth32Float);
    let mut targets = colors(color.clone());
    targets.depth = Some(depth.clone());
    passes.set_targets(&mut k.r, targets).unwrap();
    passes
        .clear_depth_stencil(&mut k.r, Some(0.6f32.to_bits()), None)
        .unwrap();
    let p = k.program("color");
    let counting = k.program("counting");
    let writes = k.depth(Some(CompareFn::Less), true);
    let tests = k.depth(Some(CompareFn::Less), false);
    let near = k.params(0, [1.0; 4], 0.5);
    let far = k.params(1, [1.0; 4], 0.55);
    let behind = k.params(2, [1.0; 4], 0.75);

    let mut counted = |k: &mut Kit, draws: &[(&Id, &Id)]| {
        counter.begin(&mut k.r, &mut passes).unwrap();
        for &(ds, set) in draws {
            let viewport = [Viewport {
                x: 0f32.to_bits(),
                y: 0f32.to_bits(),
                width: 4f32.to_bits(),
                height: 4f32.to_bits(),
                min_depth: 0f32.to_bits(),
                max_depth: 1f32.to_bits(),
            }];
            let streams = [Some(VertexBinding {
                buffer: &k.quad,
                offset: 0,
            })];
            let call = DrawCall {
                program: &p,
                blend: &k.blend,
                depth_stencil: ds,
                raster: &k.raster,
                vertex_layout: &k.layout,
                bindings: [Some(set), None, None, None],
                vertex_buffers: &streams,
                index: None,
                topology: Topology::TriangleStrip,
                restart: false,
                viewports: &viewport,
                scissors: &[],
                blend_constant: [0; 4],
                stencil_reference: [0; 2],
                immediates: &[],
                range: DrawRange::Vertices {
                    first: 0,
                    count: 4,
                    first_instance: 0,
                    instances: 1,
                },
            };
            let writes_depth = std::ptr::eq(ds, &writes);
            counter
                .draw(
                    &mut k.r,
                    &mut passes,
                    &call,
                    &facts(&counting, writes_depth),
                )
                .unwrap();
            passes.before_draw(&mut k.r, &[]).unwrap();
            k.r.draw(&call);
        }
        counter.end(&mut k.r, &mut passes).unwrap()
    };
    // Depth 0.6 everywhere: the quad at 0.5 passes its 16 samples, the one at 0.75 none.
    assert_eq!(counted(&mut k, &[(&tests, &near), (&tests, &behind)]), 16);
    let copies = k.calls("copy_texture");
    assert_eq!(copies, 0);
    // Writing 0.5 everywhere, then a quad at 0.55 behind it: 16, then 0.
    assert_eq!(counted(&mut k, &[(&writes, &near), (&tests, &far)]), 16);
    assert_eq!(k.calls("copy_texture"), 1);
    // The depth is now 0.5: nothing passes.
    assert_eq!(counted(&mut k, &[(&tests, &far)]), 0);
    assert_eq!(
        k.r.slow_paths().counts[SlowPath::OcclusionCountReplay as usize],
        3
    );
    k.healthy();
}

/// `end_into` writes the count into a buffer of the front's as a u64 in order with the writes
/// around it: an earlier write there is replaced, a later one replaces it, and the words beside it
/// stay. The recorder computes with no workgroup memory, so this is the default (read back).
#[test]
fn the_occlusion_counter_writes_its_count_into_a_buffer_in_order() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let color = k.target(4, 4, Format::Rgba8Unorm);
    passes.set_targets(&mut k.r, colors(color)).unwrap();
    let p = k.program("color");
    let counting = k.program("counting");
    let tests = k.depth(None, false);
    let set = k.params(0, [1.0; 4], 0.5);
    let heap =
        k.r.create_buffer(&BufferDesc {
            size: 24,
            usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    k.r.write_buffer(&heap, 0, &[0xab; 24], WriteMode::Ordered);
    counter.begin(&mut k.r, &mut passes).unwrap();
    let viewport = [Viewport {
        x: 0f32.to_bits(),
        y: 0f32.to_bits(),
        width: 4f32.to_bits(),
        height: 2f32.to_bits(),
        min_depth: 0f32.to_bits(),
        max_depth: 1f32.to_bits(),
    }];
    let streams = [Some(VertexBinding {
        buffer: &k.quad,
        offset: 0,
    })];
    let call = DrawCall {
        program: &p,
        blend: &k.blend,
        depth_stencil: &tests,
        raster: &k.raster,
        vertex_layout: &k.layout,
        bindings: [Some(&set), None, None, None],
        vertex_buffers: &streams,
        index: None,
        topology: Topology::TriangleStrip,
        restart: false,
        viewports: &viewport,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: DrawRange::Vertices {
            first: 0,
            count: 4,
            first_instance: 0,
            instances: 1,
        },
    };
    counter
        .draw(&mut k.r, &mut passes, &call, &facts(&counting, false))
        .unwrap();
    passes.before_draw(&mut k.r, &[]).unwrap();
    k.r.draw(&call);
    counter.end_into(&mut k.r, &mut passes, &heap, 8).unwrap();
    passes.close(&mut k.r).unwrap();
    let read = |k: &mut Kit| {
        let mut bytes = [0u8; 24];
        let src = ReadSource::Buffer {
            buffer: &heap,
            offset: 0,
            size: 24,
        };
        k.r.read_back_now(&src, &mut bytes).unwrap();
        bytes
    };
    let mut expected = [0xab; 24];
    expected[8..16].copy_from_slice(&8u64.to_le_bytes());
    assert_eq!(read(&mut k), expected);
    k.r.write_buffer(&heap, 12, &[1; 4], WriteMode::Ordered);
    expected[12..16].fill(1);
    assert_eq!(read(&mut k), expected);
    k.healthy();
}

/// Given the 8 bytes of workgroup memory its summing program holds, the counter sums on the GPU,
/// and the buffer it makes for that is used only as its usage allows: it is cleared, bound as
/// storage and dispatched over, and the one rule the recording back end then names is its own
/// refusal to run the summing program (it runs no workgroup memory), with no usage broken.
#[test]
fn the_occlusion_counter_sums_on_the_gpu_within_its_buffers_usage() {
    let mut k = Kit::on(with_caps(|c| c.limits.compute_workgroup_storage = 8));
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let color = k.target(4, 2, Format::Rgba8Unorm);
    passes.set_targets(&mut k.r, colors(color)).unwrap();
    let p = k.program("color");
    let counting = k.program("counting");
    let tests = k.depth(None, false);
    let set = k.params(0, [1.0; 4], 0.5);
    let viewport = [Viewport {
        x: 0f32.to_bits(),
        y: 0f32.to_bits(),
        width: 4f32.to_bits(),
        height: 2f32.to_bits(),
        min_depth: 0f32.to_bits(),
        max_depth: 1f32.to_bits(),
    }];
    let streams = [Some(VertexBinding {
        buffer: &k.quad,
        offset: 0,
    })];
    let call = DrawCall {
        program: &p,
        blend: &k.blend,
        depth_stencil: &tests,
        raster: &k.raster,
        vertex_layout: &k.layout,
        bindings: [Some(&set), None, None, None],
        vertex_buffers: &streams,
        index: None,
        topology: Topology::TriangleStrip,
        restart: false,
        viewports: &viewport,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: DrawRange::Vertices {
            first: 0,
            count: 4,
            first_instance: 0,
            instances: 1,
        },
    };
    counter.begin(&mut k.r, &mut passes).unwrap();
    counter
        .draw(&mut k.r, &mut passes, &call, &facts(&counting, false))
        .unwrap();
    passes.before_draw(&mut k.r, &[]).unwrap();
    k.r.draw(&call);
    assert_eq!(
        counter.end(&mut k.r, &mut passes),
        Err(GpuError::Invalid("dispatch refused"))
    );
    assert_eq!((k.calls("clear_buffer"), k.calls("dispatch")), (1, 1));
    // The summing program's workgroup shares its part of the sum.
    assert_eq!(
        k.r.violations,
        ["a program whose workgroup shares memory is not run by the recording back end"]
    );
    // Its sum is copied where the front wants it, and read back, as its usage allows: a sum put in it comes out.
    let sum = counter.sum_buffer.expect("the summing buffer");
    k.r.write_buffer(&sum, 0, &41u64.to_le_bytes(), WriteMode::Ordered);
    let wanted = BufferDesc {
        size: 24,
        usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
        intent: MapIntent::Rarely,
    };
    let wanted = k.r.create_buffer(&wanted).unwrap();
    counter.running = true;
    let written = counter.end_into(&mut k.r, &mut passes, &wanted, 16);
    assert_eq!(written, Ok(()));
    counter.running = true;
    assert_eq!(counter.end(&mut k.r, &mut passes), Ok(41));
    let mut held = [0; 24];
    let source = ReadSource::Buffer {
        buffer: &wanted,
        offset: 0,
        size: 24,
    };
    k.r.read_back_now(&source, &mut held).unwrap();
    assert_eq!(held.as_chunks::<8>().0.last(), Some(&41u64.to_le_bytes()));
    assert_eq!(k.r.violations.len(), 1, "{:?}", k.r.violations);
}

/// Where a pixel of the counting target reaches the counting format's exact bound (2048 in
/// `r16float`, which a back end without blendable `r32float` counts in), the draws are counted again
/// in halves: of the draws, of one draw's instances, or of one list's primitives.
#[test]
fn the_occlusion_counter_counts_past_its_formats_bound_in_halves() {
    let mut k = Kit::on(with_caps(|c| {
        let at = Format::R32Float as usize;
        c.formats.uses[at].remove(FormatUse::BLEND);
    }));
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let color = k.target(2, 2, Format::Rgba8Unorm);
    passes.set_targets(&mut k.r, colors(color)).unwrap();
    let p = k.program("color");
    let counting = k.program("counting");
    let none = k.depth(None, false);
    let set = k.params(0, [1.0; 4], 0.5);
    // 2,500 copies of one triangle over the whole target, as a list.
    let corners: Vec<u8> = [-1.0f32, -1.0, 3.0, -1.0, -1.0, 3.0]
        .repeat(2500)
        .iter()
        .flat_map(|f| f.to_le_bytes())
        .collect();
    let list =
        k.r.create_buffer(&BufferDesc {
            size: corners.len() as u64,
            usage: BufferUsage::VERTEX | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    k.r.write_buffer(&list, 0, &corners, WriteMode::Discard);
    // Indices 0, 1, 2, ... in 32 bits, as many as the list has vertices.
    let numbers: Vec<u8> = (0..7500u32).flat_map(u32::to_le_bytes).collect();
    let indices =
        k.r.create_buffer(&BufferDesc {
            size: numbers.len() as u64,
            usage: BufferUsage::INDEX | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    k.r.write_buffer(&indices, 0, &numbers, WriteMode::Discard);

    // Each draw: (vertex buffer, topology, vertices, instances, indexed).
    let mut counted = |k: &mut Kit, draws: &[(&Id, Topology, u32, u32, bool)]| {
        counter.begin(&mut k.r, &mut passes).unwrap();
        for &(vertices, topology, count, instances, indexed) in draws {
            let viewport = [Viewport {
                x: 0f32.to_bits(),
                y: 0f32.to_bits(),
                width: 2f32.to_bits(),
                height: 2f32.to_bits(),
                min_depth: 0f32.to_bits(),
                max_depth: 1f32.to_bits(),
            }];
            let streams = [Some(VertexBinding {
                buffer: vertices,
                offset: 0,
            })];
            let call = DrawCall {
                program: &p,
                blend: &k.blend,
                depth_stencil: &none,
                raster: &k.raster,
                vertex_layout: &k.layout,
                bindings: [Some(&set), None, None, None],
                vertex_buffers: &streams,
                index: indexed.then_some(IndexBinding {
                    buffer: &indices,
                    offset: 0,
                    format: IndexFormat::U32,
                }),
                topology,
                restart: false,
                viewports: &viewport,
                scissors: &[],
                blend_constant: [0; 4],
                stencil_reference: [0; 2],
                immediates: &[],
                range: if indexed {
                    DrawRange::Indexed {
                        first: 0,
                        count,
                        base_vertex: 0,
                        first_instance: 0,
                        instances,
                    }
                } else {
                    DrawRange::Vertices {
                        first: 0,
                        count,
                        first_instance: 0,
                        instances,
                    }
                },
            };
            counter
                .draw(&mut k.r, &mut passes, &call, &facts(&counting, false))
                .unwrap();
            passes.before_draw(&mut k.r, &[]).unwrap();
            k.r.draw(&call);
        }
        let before = k.calls("draw");
        let n = counter.end(&mut k.r, &mut passes).unwrap();
        (n, k.calls("draw") - before)
    };
    let quad = k.quad;
    let strip = Topology::TriangleStrip;
    // One draw of 3,000 instances: counted whole (full), then as 1,500 and 1,500; the same drawn
    // by indices.
    for indexed in [false, true] {
        let draw = (&quad, strip, 4, 3000, indexed);
        assert_eq!(counted(&mut k, &[draw]), (12_000, 3), "indexed {indexed}");
    }
    // One list of 2,500 triangles: whole, then 1,250 and 1,250; the same drawn by indices.
    for indexed in [false, true] {
        let list_draw = (&list, Topology::TriangleList, 7500, 1, indexed);
        assert_eq!(
            counted(&mut k, &[list_draw]),
            (10_000, 3),
            "indexed {indexed}"
        );
    }
    // A list whose halves differ: 2,100 triangles over the target, then 500 beside it. Whole it
    // reaches the bound; its halves of 1,300 triangles each count their own: 5,200 and 3,200.
    let mut beside: Vec<f32> = [-1.0f32, -1.0, 3.0, -1.0, -1.0, 3.0].repeat(2100);
    beside.extend([2.0f32, 2.0, 3.0, 2.0, 2.0, 3.0].repeat(500));
    let beside: Vec<u8> = beside.iter().flat_map(|f| f.to_le_bytes()).collect();
    let uneven =
        k.r.create_buffer(&BufferDesc {
            size: beside.len() as u64,
            usage: BufferUsage::VERTEX | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    k.r.write_buffer(&uneven, 0, &beside, WriteMode::Discard);
    let uneven_draw = (&uneven, Topology::TriangleList, 7800, 1, false);
    assert_eq!(counted(&mut k, &[uneven_draw]), (8_400, 3));
    // Three draws of 1,000 instances: whole, then the first alone and the other two together.
    let thousand = (&quad, strip, 4, 1000, false);
    assert_eq!(
        counted(&mut k, &[thousand, thousand, thousand]),
        (12_000, 6)
    );
    // Below the bound, counted once.
    assert_eq!(
        counted(&mut k, &[(&quad, strip, 4, 2000, false)]),
        (8_000, 1)
    );
    k.healthy();
}

/// A counted draw is counted with the arguments it was drawn with, its halves too: its first instance, of a program whose
/// instances below 5 draw nothing; and its alpha to coverage, of a program whose alpha is zero.
#[test]
fn the_occlusion_counter_counts_with_each_draws_own_arguments() {
    let mut k = Kit::on(with_caps(|c| {
        c.formats.uses[Format::R32Float as usize].remove(FormatUse::BLEND);
    }));
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let none = k.depth(None, false);
    let set = k.params(0, [1.0; 4], 0.5);
    let usage = BufferUsage::INDEX | BufferUsage::COPY_DST;
    let desc = BufferDesc {
        size: 16,
        usage,
        intent: MapIntent::Rarely,
    };
    let indices = k.r.create_buffer(&desc).unwrap();
    let bytes: Vec<u8> = (0..4u32).flat_map(u32::to_le_bytes).collect();
    k.r.write_buffer(&indices, 0, &bytes, WriteMode::Discard);
    let program = |k: &mut Kit, vertex: &str, fragment: &str| {
        let v = shader(&mut k.r, vertex, ShaderStage::Vertex);
        let f = shader(&mut k.r, fragment, ShaderStage::Fragment);
        let program = Program::Render {
            vertex: &v,
            fragment: Some(&f),
        };
        k.r.create_program(&program).unwrap()
    };
    let numbered = program(&mut k, "from_fifth", "counting");
    let counting = program(&mut k, "vs", "counting");
    let transparent = program(&mut k, "vs", "transparent");
    let vertices = |first_instance, instances| DrawRange::Vertices {
        first: 0,
        count: 4,
        first_instance,
        instances,
    };
    let indexed = |first_instance, instances| DrawRange::Indexed {
        first: 0,
        count: 4,
        base_vertex: 0,
        first_instance,
        instances,
    };
    // The samples of the 2 by 2 target; each draw's counting program, alpha to coverage and range; the count.
    let cases = [
        (1, vec![(&numbered, false, vertices(4, 3))], 2 * 4),
        (1, vec![(&numbered, false, indexed(4, 3))], 2 * 4),
        (1, vec![(&numbered, false, vertices(4, 3001))], 3000 * 4),
        (1, vec![(&numbered, false, indexed(4, 3001))], 3000 * 4),
        (
            4,
            vec![
                (&counting, false, vertices(0, 600)),
                (&transparent, true, vertices(0, 600)),
            ],
            600 * 4 * 4,
        ),
        // Its halves are counted without alpha to coverage too.
        (
            4,
            vec![(&transparent, false, vertices(0, 3000))],
            3000 * 4 * 4,
        ),
    ];
    for (n, (samples, draws, want)) in cases.into_iter().enumerate() {
        let color = k.target_of(2, 2, Format::Rgba8Unorm, samples);
        passes.set_targets(&mut k.r, colors(color)).unwrap();
        counter.begin(&mut k.r, &mut passes).unwrap();
        let viewport = [Viewport {
            x: 0f32.to_bits(),
            y: 0f32.to_bits(),
            width: 2f32.to_bits(),
            height: 2f32.to_bits(),
            min_depth: 0f32.to_bits(),
            max_depth: 1f32.to_bits(),
        }];
        for (program, alpha_to_coverage, range) in draws {
            let takes_indices = matches!(range, DrawRange::Indexed { .. });
            let streams = [Some(VertexBinding {
                buffer: &k.quad,
                offset: 0,
            })];
            let call = DrawCall {
                program,
                blend: &k.blend,
                depth_stencil: &none,
                raster: &k.raster,
                vertex_layout: &k.layout,
                bindings: [Some(&set), None, None, None],
                vertex_buffers: &streams,
                index: takes_indices.then_some(IndexBinding {
                    buffer: &indices,
                    offset: 0,
                    format: IndexFormat::U32,
                }),
                topology: Topology::TriangleStrip,
                restart: false,
                viewports: &viewport,
                scissors: &[],
                blend_constant: [0; 4],
                stencil_reference: [0; 2],
                immediates: &[],
                range,
            };
            let facts = CountedDraw {
                alpha_to_coverage,
                ..facts(program, false)
            };
            counter.draw(&mut k.r, &mut passes, &call, &facts).unwrap();
            passes.before_draw(&mut k.r, &[]).unwrap();
            k.r.draw(&call);
        }
        assert_eq!(counter.end(&mut k.r, &mut passes), Ok(want), "case {n}");
    }
    k.healthy();
}

/// A pixel's count is read whole from a target of 32-bit floats: 66,051 fragments, whose float has four
/// different bytes, none of them zero.
#[test]
fn the_occlusion_counter_reads_every_byte_of_a_pixels_count() {
    const FRAGMENTS: u32 = 0x10203;
    assert_eq!((FRAGMENTS as f32).to_le_bytes(), [0x80, 0x01, 0x81, 0x47]);
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let color = k.target(1, 1, Format::Rgba8Unorm);
    passes.set_targets(&mut k.r, colors(color)).unwrap();
    let p = k.program("counting");
    let none = k.depth(None, false);
    let set = k.params(0, [1.0; 4], 0.5);
    counter.begin(&mut k.r, &mut passes).unwrap();
    let ds = (&none, false);
    let quads = (None, 4, FRAGMENTS);
    counted_draw(
        &mut k,
        &mut passes,
        &mut counter,
        (&p, &p),
        ds,
        &set,
        1.0,
        quads,
    )
    .unwrap();
    let count = counter.end(&mut k.r, &mut passes);
    assert_eq!(count, Ok(u64::from(FRAGMENTS)));
    k.healthy();
}

/// One draw's halves keep what each instance reads. Where the first instance cannot be raised (no
/// `BASE_VERTEX_INSTANCE`, or a per-instance stream stepping other than by one) the draw is split by
/// its primitives, each half drawn for every instance; one primitive's instances past the bound are
/// refused.
#[test]
fn the_occlusion_counter_splits_instances_only_where_each_reads_the_same() {
    for bases in [true, false] {
        let mut k = Kit::on(with_caps(|c| {
            c.formats.uses[Format::R32Float as usize].remove(FormatUse::BLEND);
            if !bases {
                c.features.remove(Features::BASE_VERTEX_INSTANCE);
            }
        }));
        let mut passes = PassTracker::default();
        let mut counter = OcclusionCounter::default();
        let color = k.target(2, 2, Format::Rgba8Unorm);
        passes.set_targets(&mut k.r, colors(color)).unwrap();
        let counting = k.program("counting");
        let none = k.depth(None, false);
        let set = k.params(0, [1.0; 4], 0.5);
        let floats = |v: &[f32]| -> Vec<u8> { v.iter().flat_map(|f| f.to_le_bytes()).collect() };
        let buffer = |k: &mut Kit, bytes: &[u8]| {
            let b =
                k.r.create_buffer(&BufferDesc {
                    size: bytes.len() as u64,
                    usage: BufferUsage::VERTEX | BufferUsage::COPY_DST,
                    intent: MapIntent::Rarely,
                })
                .unwrap();
            k.r.write_buffer(&b, 0, bytes, WriteMode::Discard);
            b
        };
        // 1,000 triangles over the whole target, as a list.
        let list = buffer(
            &mut k,
            &floats(&[-1.0, -1.0, 3.0, -1.0, -1.0, 3.0].repeat(1000)),
        );
        // Per-instance shifts read with a step rate of zero: every instance reads the first, which
        // leaves the triangles in place; the others move them off the target.
        let shifts = buffer(&mut k, &floats(&[0.0, 0.0, 10.0, 10.0, 10.0, 10.0]));
        let mut desc = VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        };
        for (i, step) in [StepMode::Vertex, StepMode::Instance(0)]
            .into_iter()
            .enumerate()
        {
            desc.streams[i] = Some(VertexStream { stride: 8, step });
            desc.attributes[i] = Some(VertexAttribute {
                location: i as u32,
                stream: i as u8,
                offset: 0,
                format: VertexFormat::Float32x2,
            });
        }
        let stepped = k.r.create_vertex_layout(&desc).unwrap();
        let v = shader(&mut k.r, "shifted", ShaderStage::Vertex);
        let f = shader(&mut k.r, "color", ShaderStage::Fragment);
        let shifted =
            k.r.create_program(&Program::Render {
                vertex: &v,
                fragment: Some(&f),
            })
            .unwrap();
        // Its counting variant reads the shifts as it does.
        let f = shader(&mut k.r, "counting", ShaderStage::Fragment);
        let shifted_counting =
            k.r.create_program(&Program::Render {
                vertex: &v,
                fragment: Some(&f),
            })
            .unwrap();
        let p = k.program("color");

        // One draw: (program and its counting variant, layout, its streams, topology, vertices,
        // instances, step by one).
        type Draw<'a> = ([&'a Id; 2], &'a Id, &'a [&'a Id], Topology, u32, u32, bool);
        let mut counted = |k: &mut Kit,
                           (
            [program, counting],
            layout,
            streams,
            topology,
            count,
            instances,
            by_one,
        ): Draw| {
            counter.begin(&mut k.r, &mut passes).unwrap();
            let viewport = [Viewport {
                x: 0f32.to_bits(),
                y: 0f32.to_bits(),
                width: 2f32.to_bits(),
                height: 2f32.to_bits(),
                min_depth: 0f32.to_bits(),
                max_depth: 1f32.to_bits(),
            }];
            let streams: Vec<_> = streams
                .iter()
                .map(|&buffer| Some(VertexBinding { buffer, offset: 0 }))
                .collect();
            let call = DrawCall {
                program,
                blend: &k.blend,
                depth_stencil: &none,
                raster: &k.raster,
                vertex_layout: layout,
                bindings: [Some(&set), None, None, None],
                vertex_buffers: &streams,
                index: None,
                topology,
                restart: false,
                viewports: &viewport,
                scissors: &[],
                blend_constant: [0; 4],
                stencil_reference: [0; 2],
                immediates: &[],
                range: DrawRange::Vertices {
                    first: 0,
                    count,
                    first_instance: 0,
                    instances,
                },
            };
            let facts = CountedDraw {
                instances_step_by_one: by_one,
                ..facts(counting, false)
            };
            counter.draw(&mut k.r, &mut passes, &call, &facts).unwrap();
            passes.before_draw(&mut k.r, &[]).unwrap();
            k.r.draw(&call);
            let before = k.calls("draw");
            let n = counter.end(&mut k.r, &mut passes);
            (n, k.calls("draw") - before)
        };
        let list_streams = [&list, &shifts];
        // 1,000 triangles, 3 instances each, all in place: 3,000 a pixel, counted whole, then by
        // 500 triangles for all three instances twice.
        let stepped_list = (
            [&shifted, &shifted_counting],
            &stepped,
            &list_streams[..],
            Topology::TriangleList,
            3000,
            3,
            false,
        );
        assert_eq!(
            counted(&mut k, stepped_list),
            (Ok(12_000), 3),
            "bases {bases}"
        );
        let (quad, layout) = (k.quad, k.layout);
        let plain_list = (
            [&p, &counting],
            &layout,
            &list_streams[..1],
            Topology::TriangleList,
            3000,
            3,
            true,
        );
        assert_eq!(
            counted(&mut k, plain_list),
            (Ok(12_000), 3),
            "bases {bases}"
        );
        // The quad's two triangles 3,000 times: by instances where the first can be raised; one
        // triangle's 3,000 instances cannot be split otherwise.
        let quads = (
            [&p, &counting],
            &layout,
            &[&quad][..],
            Topology::TriangleStrip,
            4,
            3000,
            true,
        );
        if bases {
            assert_eq!(counted(&mut k, quads), (Ok(12_000), 3));
        } else {
            let (n, _) = counted(&mut k, quads);
            assert_eq!(
                n,
                Err(GpuError::Invalid(
                    "a draw reaching the counting format's bound at a pixel that cannot be split: a fan, a strip with restart, an indirect draw, or one primitive's instances where the first instance cannot be raised"
                ))
            );
        }
        k.healthy();
    }
}

/// What the counter needs of a draw of these tests: its counting program, no alpha to coverage, and
/// whether it writes depth; the layouts here have no per-instance stream.
fn facts(counting: &Id, writes_depth_stencil: bool) -> CountedDraw<'_, Recorder> {
    CountedDraw {
        counting,
        alpha_to_coverage: false,
        writes_depth_stencil,
        instances_step_by_one: true,
    }
}

/// One draw of a counted query: `count` vertices of `vertices` (the quad where None) as a strip,
/// `instances` times, at the target's size, with the counting program `counting` kept first.
#[allow(clippy::too_many_arguments)]
fn counted_draw(
    k: &mut Kit,
    passes: &mut PassTracker<Recorder>,
    counter: &mut OcclusionCounter<Recorder>,
    (p, counting): (&Id, &Id),
    (ds, writes): (&Id, bool),
    set: &Id,
    size: f32,
    (vertices, count, instances): (Option<Id>, u32, u32),
) -> Result<(), GpuError> {
    let vertices = vertices.unwrap_or(k.quad);
    let viewport = [Viewport {
        x: 0f32.to_bits(),
        y: 0f32.to_bits(),
        width: size.to_bits(),
        height: size.to_bits(),
        min_depth: 0f32.to_bits(),
        max_depth: 1f32.to_bits(),
    }];
    let streams = [Some(VertexBinding {
        buffer: &vertices,
        offset: 0,
    })];
    let call = DrawCall {
        program: p,
        blend: &k.blend,
        depth_stencil: ds,
        raster: &k.raster,
        vertex_layout: &k.layout,
        bindings: [Some(set), None, None, None],
        vertex_buffers: &streams,
        index: None,
        topology: Topology::TriangleStrip,
        restart: false,
        viewports: &viewport,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: DrawRange::Vertices {
            first: 0,
            count,
            first_instance: 0,
            instances,
        },
    };
    counter.draw(&mut k.r, passes, &call, &facts(counting, writes))?;
    passes.before_draw(&mut k.r, &[])?;
    k.r.draw(&call);
    Ok(())
}

/// A colour target and a depth target of `size` squared, the depth cleared to `depth`.
fn depth_targets(k: &mut Kit, size: u32, depth: f32) -> PassTargets<Recorder> {
    depth_targets_of(k, size, depth, 1)
}

fn depth_targets_of(k: &mut Kit, size: u32, depth: f32, samples: u32) -> PassTargets<Recorder> {
    let mut targets = colors(k.target_of(size, size, Format::Rgba8Unorm, samples));
    targets.depth = Some(k.target_of(size, size, Format::Depth32Float, samples));
    let mut clear = PassTracker::default();
    clear.set_targets(&mut k.r, targets.clone()).unwrap();
    clear
        .clear_depth_stencil(&mut k.r, Some(depth.to_bits()), None)
        .unwrap();
    clear.close(&mut k.r).unwrap();
    targets
}

/// A counted query's draws see what they saw when drawn: a buffer the front writes between them,
/// and the targets it changes between them, are counted as they were, the front flushing the
/// counter first. A change of targets without a flush is refused.
#[test]
fn the_occlusion_counter_counts_across_writes_and_target_changes() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let p = k.program("color");
    let counting = k.program("counting");
    let programs = (&p, &counting);
    let tests = k.depth(Some(CompareFn::Less), false);
    let a = depth_targets(&mut k, 4, 0.6);
    let b = depth_targets(&mut k, 4, 0.4);
    passes.set_targets(&mut k.r, a.clone()).unwrap();
    // One binding set over one buffer, written between the draws.
    let set = k.params(0, [1.0; 4], 0.5);
    let write = |k: &mut Kit, depth: f32| {
        let bytes: Vec<u8> = [1.0f32, 1.0, 1.0, 1.0, depth]
            .iter()
            .flat_map(|f| f.to_le_bytes())
            .collect();
        k.r.write_buffer(&k.uniforms, 0, &bytes, WriteMode::Ordered);
    };

    // At 0.5 the quad passes its 16 samples against 0.6; rewritten to 0.75, none.
    counter.begin(&mut k.r, &mut passes).unwrap();
    counted_draw(
        &mut k,
        &mut passes,
        &mut counter,
        programs,
        (&tests, false),
        &set,
        4.0,
        (None, 4, 1),
    )
    .unwrap();
    counter.flush(&mut k.r, &mut passes).unwrap();
    write(&mut k, 0.75);
    counted_draw(
        &mut k,
        &mut passes,
        &mut counter,
        programs,
        (&tests, false),
        &set,
        4.0,
        (None, 4, 1),
    )
    .unwrap();
    assert_eq!(counter.end(&mut k.r, &mut passes).unwrap(), 16);

    // At 0.5 against target A (0.6): 16; then against target B (0.4): none.
    write(&mut k, 0.5);
    counter.begin(&mut k.r, &mut passes).unwrap();
    counted_draw(
        &mut k,
        &mut passes,
        &mut counter,
        programs,
        (&tests, false),
        &set,
        4.0,
        (None, 4, 1),
    )
    .unwrap();
    counter.flush(&mut k.r, &mut passes).unwrap();
    passes.set_targets(&mut k.r, b.clone()).unwrap();
    counted_draw(
        &mut k,
        &mut passes,
        &mut counter,
        programs,
        (&tests, false),
        &set,
        4.0,
        (None, 4, 1),
    )
    .unwrap();
    counter.flush(&mut k.r, &mut passes).unwrap();
    passes.set_targets(&mut k.r, a.clone()).unwrap();
    counted_draw(
        &mut k,
        &mut passes,
        &mut counter,
        programs,
        (&tests, false),
        &set,
        4.0,
        (None, 4, 1),
    )
    .unwrap();
    assert_eq!(counter.end(&mut k.r, &mut passes).unwrap(), 32);
    assert_eq!(
        k.r.slow_paths().counts[SlowPath::OcclusionCountReplay as usize],
        5
    );

    // The targets changed without a flush.
    counter.begin(&mut k.r, &mut passes).unwrap();
    counted_draw(
        &mut k,
        &mut passes,
        &mut counter,
        programs,
        (&tests, false),
        &set,
        4.0,
        (None, 4, 1),
    )
    .unwrap();
    passes.set_targets(&mut k.r, b).unwrap();
    let refused = Err(GpuError::Invalid(
        "the targets of a counted query changed without a flush",
    ));
    assert_eq!(
        counted_draw(
            &mut k,
            &mut passes,
            &mut counter,
            programs,
            (&tests, false),
            &set,
            4.0,
            (None, 4, 1)
        ),
        refused
    );
    assert_eq!(counter.end(&mut k.r, &mut passes).map(|_| ()), refused);
    k.healthy();
}

/// Past the counting format's bound with draws that write depth, each half is counted from the
/// depth the whole began with, the second after the first: 3,000 instances of a quad at 0.5 writing
/// depth with `LessEqual` over depth 1.0 (all pass, 12,000), then a quad at 0.3 writing it with
/// `Less` (4). Counted from the depth the whole left, the first would pass nowhere. A strip of
/// 3,000 triangles over the target is split into strips of whole pairs.
#[test]
fn the_occlusion_counter_counts_halves_from_the_depth_they_began_with() {
    let mut k = Kit::on(with_caps(|c| {
        let at = Format::R32Float as usize;
        c.formats.uses[at].remove(FormatUse::BLEND);
    }));
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let p = k.program("color");
    let counting = k.program("counting");
    let programs = (&p, &counting);
    let writes = k.depth(Some(CompareFn::LessEqual), true);
    let nearer = k.depth(Some(CompareFn::Less), true);
    let targets = depth_targets(&mut k, 2, 1.0);
    passes.set_targets(&mut k.r, targets).unwrap();
    let near = k.params(0, [1.0; 4], 0.5);
    let front = k.params(1, [1.0; 4], 0.3);
    counter.begin(&mut k.r, &mut passes).unwrap();
    counted_draw(
        &mut k,
        &mut passes,
        &mut counter,
        programs,
        (&writes, true),
        &near,
        2.0,
        (None, 4, 3000),
    )
    .unwrap();
    counted_draw(
        &mut k,
        &mut passes,
        &mut counter,
        programs,
        (&nearer, true),
        &front,
        2.0,
        (None, 4, 1),
    )
    .unwrap();
    assert_eq!(counter.end(&mut k.r, &mut passes).unwrap(), 12_004);

    // A strip of 3,002 vertices cycling through one triangle's corners over the target: 3,000
    // triangles, each covering every pixel. Counted whole (full), then as two strips of 1,500.
    let corners: Vec<u8> = [-1.0f32, -1.0, 3.0, -1.0, -1.0, 3.0]
        .repeat(1001)
        .iter()
        .flat_map(|f| f.to_le_bytes())
        .collect();
    let strip =
        k.r.create_buffer(&BufferDesc {
            size: corners.len() as u64,
            usage: BufferUsage::VERTEX | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    k.r.write_buffer(&strip, 0, &corners, WriteMode::Discard);
    let none = k.depth(None, false);
    counter.begin(&mut k.r, &mut passes).unwrap();
    counted_draw(
        &mut k,
        &mut passes,
        &mut counter,
        programs,
        (&none, false),
        &near,
        2.0,
        (Some(strip), 3002, 1),
    )
    .unwrap();
    let before = k.calls("draw");
    assert_eq!(counter.end(&mut k.r, &mut passes).unwrap(), 12_000);
    assert_eq!(k.calls("draw") - before, 3);
    k.healthy();
}

/// Two draws that write depth, each short of the counting format's bound and together past it, are counted in halves from the
/// depth they began with, as one draw past it is: 1,500 instances of a triangle over the target at 0.5 and 1,500 at 0.4, each
/// passing.
#[test]
fn the_occlusion_counter_halves_draws_that_pass_its_bound_together() {
    let mut k = Kit::on(with_caps(|c| {
        c.formats.uses[Format::R32Float as usize].remove(FormatUse::BLEND);
    }));
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let p = k.program("color");
    let counting = k.program("counting");
    let writes = k.depth(Some(CompareFn::LessEqual), true);
    let targets = depth_targets(&mut k, 2, 1.0);
    passes.set_targets(&mut k.r, targets).unwrap();
    let sets = [(0, 0.5), (1, 0.4)].map(|(slot, depth)| k.params(slot, [1.0; 4], depth));
    let corners = [-1.0f32, -1.0, 3.0, -1.0, -1.0, 3.0].map(f32::to_le_bytes);
    let covering =
        k.r.create_buffer(&BufferDesc {
            size: 24,
            usage: BufferUsage::VERTEX | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    let mode = WriteMode::Discard;
    k.r.write_buffer(&covering, 0, corners.as_flattened(), mode);
    counter.begin(&mut k.r, &mut passes).unwrap();
    for set in &sets {
        counted_draw(
            &mut k,
            &mut passes,
            &mut counter,
            (&p, &counting),
            (&writes, true),
            set,
            2.0,
            (Some(covering), 3, 1500),
        )
        .unwrap();
    }
    assert_eq!(counter.end(&mut k.r, &mut passes), Ok(3000 * 4));
    k.healthy();
}

/// A counted draw passes the stencil test by its own reference, and so do its halves: over a stencil of 3, a draw asking for 3
/// covers the target with each of its 3,000 instances and one asking for 4 covers nothing.
#[test]
fn the_occlusion_counter_tests_the_stencil_by_each_draws_reference() {
    let mut k = Kit::on(with_caps(|c| {
        c.formats.uses[Format::R32Float as usize].remove(FormatUse::BLEND);
    }));
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let p = k.program("color");
    let counting = k.program("counting");
    let equal = StencilFace {
        compare: CompareFn::Equal,
        fail: StencilOp::Keep,
        depth_fail: StencilOp::Keep,
        pass: StencilOp::Keep,
    };
    let tested =
        k.r.create_depth_stencil(&DepthStencilDesc {
            depth_compare: None,
            depth_write: false,
            stencil: Some((equal, equal)),
            stencil_read_mask: [0xff; 2],
            stencil_write_mask: [0; 2],
            depth_bounds: None,
        })
        .unwrap();
    let set = k.params(0, [1.0; 4], 0.5);
    let mut targets = colors(k.target(2, 2, Format::Rgba8Unorm));
    targets.depth = Some(k.target(2, 2, Format::Depth24PlusStencil8));
    passes.set_targets(&mut k.r, targets).unwrap();
    let far = 1f32.to_bits();
    passes
        .clear_depth_stencil(&mut k.r, Some(far), Some(3))
        .unwrap();
    let viewport = [Viewport {
        x: 0f32.to_bits(),
        y: 0f32.to_bits(),
        width: 2f32.to_bits(),
        height: 2f32.to_bits(),
        min_depth: 0f32.to_bits(),
        max_depth: 1f32.to_bits(),
    }];
    let streams = [Some(VertexBinding {
        buffer: &k.quad,
        offset: 0,
    })];
    counter.begin(&mut k.r, &mut passes).unwrap();
    for reference in [3, 4] {
        let call = DrawCall {
            program: &p,
            blend: &k.blend,
            depth_stencil: &tested,
            raster: &k.raster,
            vertex_layout: &k.layout,
            bindings: [Some(&set), None, None, None],
            vertex_buffers: &streams,
            index: None,
            topology: Topology::TriangleStrip,
            restart: false,
            viewports: &viewport,
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [reference; 2],
            immediates: &[],
            range: DrawRange::Vertices {
                first: 0,
                count: 4,
                first_instance: 0,
                instances: 3000,
            },
        };
        let facts = facts(&counting, false);
        counter.draw(&mut k.r, &mut passes, &call, &facts).unwrap();
        passes.before_draw(&mut k.r, &[]).unwrap();
        k.r.draw(&call);
    }
    assert_eq!(counter.end(&mut k.r, &mut passes), Ok(3000 * 4));
    k.healthy();
}

/// The counter copies each depth target into a copy of the target's own sample count, and keeps
/// the copy for halves in a texture of that count too: with an `r16float` count (bound 2048,
/// `r32float` not blendable), counts on a 2 by 2 depth target of four samples, then of one, then of
/// four again (and the other way round), each of a quad at 0.5 drawn `instances` times writing depth
/// with `LessEqual` over 1.0, so every instance passes at every sample: 600 instances on four
/// samples (9,600) and 1,100 on one (4,400), each at the bound or past it, so each keeps its copy.
#[test]
fn the_occlusion_counter_copies_depth_into_textures_of_each_targets_sample_count() {
    for counts in [[4, 1, 4], [1, 4, 1]] {
        let mut k = Kit::on(with_caps(|c| {
            c.formats.uses[Format::R32Float as usize].remove(FormatUse::BLEND);
        }));
        let mut passes = PassTracker::default();
        let mut counter = OcclusionCounter::default();
        let p = k.program("color");
        let counting = k.program("counting");
        let writes = k.depth(Some(CompareFn::LessEqual), true);
        let near = k.params(0, [1.0; 4], 0.5);
        for samples in counts {
            let instances = if samples == 4 { 600 } else { 1100 };
            let targets = depth_targets_of(&mut k, 2, 1.0, samples);
            passes.set_targets(&mut k.r, targets).unwrap();
            counter.begin(&mut k.r, &mut passes).unwrap();
            counted_draw(
                &mut k,
                &mut passes,
                &mut counter,
                (&p, &counting),
                (&writes, true),
                &near,
                2.0,
                (None, 4, instances),
            )
            .unwrap();
            assert_eq!(
                counter.end(&mut k.r, &mut passes).unwrap(),
                u64::from(instances * 4 * samples),
                "{samples} samples after {counts:?}"
            );
            passes.close(&mut k.r).unwrap();
        }
        k.healthy();
    }
}

/// On four samples a pixel reaches the bound at 512 fragments a sample, so the depth the whole began
/// with is kept from there: 600 instances of a quad at 0.5 writing depth with `LessEqual` over 1.0
/// (all 16 samples pass, 9,600), then a quad at 0.3 writing it with `Less` (16).
#[test]
fn the_occlusion_counter_keeps_the_starting_depth_for_halves_on_four_samples() {
    let mut k = Kit::on(with_caps(|c| {
        let at = Format::R32Float as usize;
        c.formats.uses[at].remove(FormatUse::BLEND);
    }));
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let p = k.program("color");
    let counting = k.program("counting");
    let programs = (&p, &counting);
    let writes = k.depth(Some(CompareFn::LessEqual), true);
    let nearer = k.depth(Some(CompareFn::Less), true);
    let targets = depth_targets_of(&mut k, 2, 1.0, 4);
    passes.set_targets(&mut k.r, targets).unwrap();
    let near = k.params(0, [1.0; 4], 0.5);
    let front = k.params(1, [1.0; 4], 0.3);
    counter.begin(&mut k.r, &mut passes).unwrap();
    for (depth, params, instances) in [(&writes, &near, 600), (&nearer, &front, 1)] {
        counted_draw(
            &mut k,
            &mut passes,
            &mut counter,
            programs,
            (depth, true),
            params,
            2.0,
            (None, 4, instances),
        )
        .unwrap();
    }
    assert_eq!(counter.end(&mut k.r, &mut passes).unwrap(), 9_616);
    k.healthy();
}

/// A counting target pooled for one query serves a later one as that query needs it. On a device
/// that computes (with the summing program's workgroup memory) but does not read multisampled
/// textures, a query on a four-sample 2 by 2 target is read back (16 samples covered), and pools
/// the one-sample target it resolves into. A later query on a one-sample target of that size is
/// summed on the GPU, whose program binds that pooled target as a texture, which WebGPU allows
/// only of a texture made with SAMPLE: so the pooled one-sample target carries SAMPLE.
#[test]
fn a_counting_target_pooled_for_a_multisampled_query_can_be_summed_later() {
    let mut k = Kit::on(with_caps(|c| {
        c.limits.compute_workgroup_storage = 8;
        c.features.remove(Features::MULTISAMPLE_READ);
    }));
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let p = k.program("color");
    let counting = k.program("counting");
    let none = k.depth(None, false);
    let set = k.params(0, [1.0; 4], 0.5);
    let targets = colors(k.target_of(2, 2, Format::Rgba8Unorm, 4));
    passes.set_targets(&mut k.r, targets).unwrap();
    counter.begin(&mut k.r, &mut passes).unwrap();
    counted_draw(
        &mut k,
        &mut passes,
        &mut counter,
        (&p, &counting),
        (&none, false),
        &set,
        2.0,
        (None, 4, 1),
    )
    .unwrap();
    assert_eq!(counter.end(&mut k.r, &mut passes).unwrap(), 16);
    let usages: Vec<(u32, bool)> = counter
        .targets
        .iter()
        .map(|t| {
            let made = crate::recorder::texture_obj(&k.r, t.texture).unwrap();
            (
                made.desc.samples,
                made.desc.usage.contains(TextureUsage::SAMPLE),
            )
        })
        .collect();
    assert!(usages.contains(&(1, true)), "{usages:?}");
    assert!(!usages.contains(&(1, false)), "{usages:?}");
    k.healthy();
}

/// The same for a one-sample target pooled first: with an `r16float` count (bound 2048, `r32float`
/// not blendable), a query of 2048 small triangles, 512 over each pixel of a 2 by 2 target, is not
/// below the bound and is read back (2048); its counting target serves later queries of that size
/// that are summed on the GPU, so it carries SAMPLE.
#[test]
fn a_counting_target_pooled_for_a_read_back_query_can_be_summed_later() {
    let mut k = Kit::on(with_caps(|c| {
        c.limits.compute_workgroup_storage = 8;
        c.formats.uses[Format::R32Float as usize].remove(FormatUse::BLEND);
    }));
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let p = k.program("color");
    let counting = k.program("counting");
    let none = k.depth(None, false);
    let set = k.params(0, [1.0; 4], 0.5);
    let target = colors(k.target(2, 2, Format::Rgba8Unorm));
    passes.set_targets(&mut k.r, target).unwrap();
    let mut corners = Vec::new();
    for (cx, cy) in [(-0.5f32, -0.5f32), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] {
        corners.extend_from_slice(&[cx - 0.4, cy - 0.4, cx + 0.45, cy - 0.4, cx - 0.4, cy + 0.45]);
    }
    let bytes: Vec<u8> = corners
        .repeat(512)
        .iter()
        .flat_map(|f| f.to_le_bytes())
        .collect();
    let list =
        k.r.create_buffer(&BufferDesc {
            size: bytes.len() as u64,
            usage: BufferUsage::VERTEX | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    k.r.write_buffer(&list, 0, &bytes, WriteMode::Discard);
    let viewport = [Viewport {
        x: 0f32.to_bits(),
        y: 0f32.to_bits(),
        width: 2f32.to_bits(),
        height: 2f32.to_bits(),
        min_depth: 0f32.to_bits(),
        max_depth: 1f32.to_bits(),
    }];
    let streams = [Some(VertexBinding {
        buffer: &list,
        offset: 0,
    })];
    let call = DrawCall {
        program: &p,
        blend: &k.blend,
        depth_stencil: &none,
        raster: &k.raster,
        vertex_layout: &k.layout,
        bindings: [Some(&set), None, None, None],
        vertex_buffers: &streams,
        index: None,
        topology: Topology::TriangleList,
        restart: false,
        viewports: &viewport,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: DrawRange::Vertices {
            first: 0,
            count: 6144,
            first_instance: 0,
            instances: 1,
        },
    };
    counter.begin(&mut k.r, &mut passes).unwrap();
    counter
        .draw(&mut k.r, &mut passes, &call, &facts(&counting, false))
        .unwrap();
    passes.before_draw(&mut k.r, &[]).unwrap();
    k.r.draw(&call);
    assert_eq!(counter.end(&mut k.r, &mut passes).unwrap(), 2048);
    let usages: Vec<(u32, bool)> = counter
        .targets
        .iter()
        .map(|t| {
            let made = crate::recorder::texture_obj(&k.r, t.texture).unwrap();
            (
                made.desc.samples,
                made.desc.usage.contains(TextureUsage::SAMPLE),
            )
        })
        .collect();
    assert_eq!(usages, [(1, true)]);
    k.healthy();
}

/// On a four-sample target the counter counts samples: a rectangle whose right edge crosses pixel 1
/// at x = 1.25 covers its sample 2 alone (the standard positions), so two rows hold 4 + 1 samples
/// each.
#[test]
fn the_occlusion_counter_counts_the_samples_of_multisampled_targets() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let color = k.target_of(2, 2, Format::Rgba8Unorm, 4);
    passes.set_targets(&mut k.r, colors(color)).unwrap();
    let p = k.program("color");
    let counting = k.program("counting");
    let none = k.depth(None, false);
    let set = k.params(0, [1.0; 4], 0.5);
    let corners: Vec<u8> = [-1.0f32, -1.0, -1.0, 1.0, 0.25, -1.0, 0.25, 1.0]
        .iter()
        .flat_map(|f| f.to_le_bytes())
        .collect();
    let rect =
        k.r.create_buffer(&BufferDesc {
            size: 32,
            usage: BufferUsage::VERTEX | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    k.r.write_buffer(&rect, 0, &corners, WriteMode::Discard);
    for (vertices, want) in [(rect, 10), (k.quad, 16)] {
        let viewport = [Viewport {
            x: 0f32.to_bits(),
            y: 0f32.to_bits(),
            width: 2f32.to_bits(),
            height: 2f32.to_bits(),
            min_depth: 0f32.to_bits(),
            max_depth: 1f32.to_bits(),
        }];
        let streams = [Some(VertexBinding {
            buffer: &vertices,
            offset: 0,
        })];
        let call = DrawCall {
            program: &p,
            blend: &k.blend,
            depth_stencil: &none,
            raster: &k.raster,
            vertex_layout: &k.layout,
            bindings: [Some(&set), None, None, None],
            vertex_buffers: &streams,
            index: None,
            topology: Topology::TriangleStrip,
            restart: false,
            viewports: &viewport,
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range: DrawRange::Vertices {
                first: 0,
                count: 4,
                first_instance: 0,
                instances: 1,
            },
        };
        counter.begin(&mut k.r, &mut passes).unwrap();
        counter
            .draw(&mut k.r, &mut passes, &call, &facts(&counting, false))
            .unwrap();
        passes.before_draw(&mut k.r, &[]).unwrap();
        k.r.draw(&call);
        assert_eq!(counter.end(&mut k.r, &mut passes).unwrap(), want);
    }
    assert_eq!(k.calls("resolve"), 2);
    k.healthy();
}

/// A query's depth is copied once, at its first draw that writes depth.
///
/// A second such draw is counted against what the first left, not copied again.
#[test]
fn the_occlusion_counter_copies_the_depth_once_a_query() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let p = k.program("color");
    let counting = k.program("counting");
    let writes = k.depth(Some(CompareFn::Less), true);
    let near = k.params(0, [1.0; 4], 0.5);
    let far = k.params(1, [1.0; 4], 0.55);
    let targets = depth_targets(&mut k, 2, 0.6);
    passes.set_targets(&mut k.r, targets).unwrap();
    let copies = k.calls("copy_texture");
    counter.begin(&mut k.r, &mut passes).unwrap();
    for set in [&near, &far] {
        counted_draw(
            &mut k,
            &mut passes,
            &mut counter,
            (&p, &counting),
            (&writes, true),
            set,
            2.0,
            (None, 4, 1),
        )
        .unwrap();
    }
    // 0.5 passes its 4 samples against 0.6; 0.55 none against the 0.5 the first wrote.
    assert_eq!(counter.end(&mut k.r, &mut passes).unwrap(), 4);
    assert_eq!(k.calls("copy_texture"), copies + 1);
    k.healthy();
}

/// A counted draw is counted with the binding set of each of its slots.
///
/// The draw's vertices take their depth from the set in slot 1 (0.5), not the one in slot 0
/// (0.9): against depth 0.6 with `Less`, its 4 samples pass. Another's take their depth from slot 2 (0.5) and their width
/// from slot 3 (1.0), of four sets that differ.
#[test]
fn the_occlusion_counter_counts_a_draw_with_each_slots_own_binding_set() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let program = |k: &mut Kit, vertex, fragment| {
        let v = shader(&mut k.r, vertex, ShaderStage::Vertex);
        let f = shader(&mut k.r, fragment, ShaderStage::Fragment);
        k.r.create_program(&Program::Render {
            vertex: &v,
            fragment: Some(&f),
        })
        .unwrap()
    };
    let tests = k.depth(Some(CompareFn::Less), false);
    let far = k.params(0, [1.0; 4], 0.9);
    let near = k.params(1, [1.0; 4], 0.5);
    let whole = k.params(2, [1.0; 4], 1.0);
    let targets = depth_targets(&mut k, 2, 0.6);
    passes.set_targets(&mut k.r, targets).unwrap();
    let viewport = [Viewport {
        x: 0f32.to_bits(),
        y: 0f32.to_bits(),
        width: 2f32.to_bits(),
        height: 2f32.to_bits(),
        min_depth: 0f32.to_bits(),
        max_depth: 1f32.to_bits(),
    }];
    let sets = [
        ("from_second", [Some(&far), Some(&near), None, None]),
        (
            "from_last",
            [Some(&far), Some(&far), Some(&near), Some(&whole)],
        ),
    ];
    for (vertex, bindings) in sets {
        let p = program(&mut k, vertex, "color");
        let counting = program(&mut k, vertex, "counting");
        let streams = [Some(VertexBinding {
            buffer: &k.quad,
            offset: 0,
        })];
        let call = DrawCall {
            program: &p,
            blend: &k.blend,
            depth_stencil: &tests,
            raster: &k.raster,
            vertex_layout: &k.layout,
            bindings,
            vertex_buffers: &streams,
            index: None,
            topology: Topology::TriangleStrip,
            restart: false,
            viewports: &viewport,
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range: DrawRange::Vertices {
                first: 0,
                count: 4,
                first_instance: 0,
                instances: 1,
            },
        };
        counter.begin(&mut k.r, &mut passes).unwrap();
        counter
            .draw(&mut k.r, &mut passes, &call, &facts(&counting, false))
            .unwrap();
        passes.before_draw(&mut k.r, &[]).unwrap();
        k.r.draw(&call);
        assert_eq!(counter.end(&mut k.r, &mut passes).unwrap(), 4);
    }
    k.healthy();
}

/// A depth target at level 1 and layer 1 of a 4 by 4 texture of 2 levels and 2 layers is copied
/// from that level and layer.
///
/// Only level 1's layer 1 is cleared to 0.6; the rest holds 0.0. A draw at 0.5 writing depth
/// with `Less` passes its 4 samples against 0.6, and none against 0.0.
#[test]
fn the_occlusion_counter_copies_the_depth_from_the_targets_level_and_layer() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let p = k.program("color");
    let counting = k.program("counting");
    let writes = k.depth(Some(CompareFn::Less), true);
    let near = k.params(0, [1.0; 4], 0.5);
    let texture =
        k.r.create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Depth32Float,
            width: 4,
            height: 4,
            depth_or_layers: 2,
            mip_levels: 2,
            samples: 1,
            usage: TextureUsage::RENDER | TextureUsage::COPY_SRC,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    let view =
        k.r.create_view(
            &texture,
            &TextureViewDesc {
                format: Format::Depth32Float,
                dimension: ViewDimension::D2,
                base_mip: 1,
                mip_count: 1,
                base_layer: 1,
                layer_count: 1,
                stencil: false,
            },
        )
        .unwrap();
    let mut targets = colors(k.target(2, 2, Format::Rgba8Unorm));
    targets.depth = Some(Target {
        view,
        texture,
        format: Format::Depth32Float,
        mip: 1,
        layer: 1,
        depth_slice: 0,
        width: 2,
        height: 2,
        samples: 1,
    });
    passes.set_targets(&mut k.r, targets).unwrap();
    passes
        .clear_depth_stencil(&mut k.r, Some(0.6f32.to_bits()), None)
        .unwrap();
    passes.close(&mut k.r).unwrap();
    counter.begin(&mut k.r, &mut passes).unwrap();
    counted_draw(
        &mut k,
        &mut passes,
        &mut counter,
        (&p, &counting),
        (&writes, true),
        &near,
        2.0,
        (None, 4, 1),
    )
    .unwrap();
    assert_eq!(counter.end(&mut k.r, &mut passes).unwrap(), 4);
    k.healthy();
}

/// Past the counting format's bound a query is counted in halves whatever its depth.
///
/// With a depth target its draws do not write, and with a draw said to write depth and no depth target. A
/// multisampled target is counted again with no new texture. A strip with restart cannot be split, and is
/// refused.
#[test]
fn the_occlusion_counter_halves_with_or_without_a_depth_target() {
    let caps = || {
        with_caps(|c| {
            c.formats.uses[Format::R32Float as usize].remove(FormatUse::BLEND);
        })
    };
    for (depth_target, writes) in [(true, false), (false, true)] {
        let mut k = Kit::on(caps());
        let mut passes = PassTracker::default();
        let mut counter = OcclusionCounter::default();
        let p = k.program("color");
        let counting = k.program("counting");
        let none = k.depth(None, false);
        let set = k.params(0, [1.0; 4], 0.5);
        let targets = if depth_target {
            depth_targets(&mut k, 2, 1.0)
        } else {
            colors(k.target(2, 2, Format::Rgba8Unorm))
        };
        passes.set_targets(&mut k.r, targets).unwrap();
        counter.begin(&mut k.r, &mut passes).unwrap();
        counted_draw(
            &mut k,
            &mut passes,
            &mut counter,
            (&p, &counting),
            (&none, writes),
            &set,
            2.0,
            (None, 4, 3000),
        )
        .unwrap();
        // 3,000 instances over 4 pixels.
        let got = counter.end(&mut k.r, &mut passes);
        assert_eq!(
            got,
            Ok(12_000),
            "depth target {depth_target}, writes {writes}"
        );
        k.healthy();
    }

    // Four samples a pixel, counted twice: the second count makes no texture.
    let mut k = Kit::on(caps());
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let p = k.program("color");
    let counting = k.program("counting");
    let none = k.depth(None, false);
    let set = k.params(0, [1.0; 4], 0.5);
    let target = k.target_of(2, 2, Format::Rgba8Unorm, 4);
    passes.set_targets(&mut k.r, colors(target)).unwrap();
    let mut textures = Vec::new();
    for _ in 0..2 {
        let before = k.calls("create_texture");
        counter.begin(&mut k.r, &mut passes).unwrap();
        counted_draw(
            &mut k,
            &mut passes,
            &mut counter,
            (&p, &counting),
            (&none, false),
            &set,
            2.0,
            (None, 4, 1),
        )
        .unwrap();
        assert_eq!(counter.end(&mut k.r, &mut passes), Ok(16));
        textures.push(k.calls("create_texture") - before);
    }
    assert_eq!(textures[1], 0, "textures made by each count: {textures:?}");
    k.healthy();

    // 7,498 triangles over the whole target as one strip with restart.
    let mut k = Kit::on(caps());
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let p = k.program("color");
    let counting = k.program("counting");
    let none = k.depth(None, false);
    let set = k.params(0, [1.0; 4], 0.5);
    let target = k.target(2, 2, Format::Rgba8Unorm);
    passes.set_targets(&mut k.r, colors(target)).unwrap();
    let corners: Vec<u8> = [-1.0f32, -1.0, 3.0, -1.0, -1.0, 3.0]
        .repeat(2500)
        .iter()
        .flat_map(|f| f.to_le_bytes())
        .collect();
    let strip =
        k.r.create_buffer(&BufferDesc {
            size: corners.len() as u64,
            usage: BufferUsage::VERTEX | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    k.r.write_buffer(&strip, 0, &corners, WriteMode::Discard);
    let viewport = [Viewport {
        x: 0f32.to_bits(),
        y: 0f32.to_bits(),
        width: 2f32.to_bits(),
        height: 2f32.to_bits(),
        min_depth: 0f32.to_bits(),
        max_depth: 1f32.to_bits(),
    }];
    let streams = [Some(VertexBinding {
        buffer: &strip,
        offset: 0,
    })];
    let call = DrawCall {
        program: &p,
        blend: &k.blend,
        depth_stencil: &none,
        raster: &k.raster,
        vertex_layout: &k.layout,
        bindings: [Some(&set), None, None, None],
        vertex_buffers: &streams,
        index: None,
        topology: Topology::TriangleStrip,
        restart: true,
        viewports: &viewport,
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: DrawRange::Vertices {
            first: 0,
            count: 7500,
            first_instance: 0,
            instances: 1,
        },
    };
    counter.begin(&mut k.r, &mut passes).unwrap();
    counter
        .draw(&mut k.r, &mut passes, &call, &facts(&counting, false))
        .unwrap();
    passes.before_draw(&mut k.r, &[]).unwrap();
    k.r.draw(&call);
    match counter.end(&mut k.r, &mut passes) {
        Err(GpuError::Invalid(why)) => assert!(why.contains("cannot be split"), "{why}"),
        other => panic!("a strip with restart past the bound: {other:?}"),
    }
}

/// A query counted in a pass without attachments counts on a target of that pass's size and samples: a quad over all of a
/// pass wider than high, of one sample and of four.
#[test]
fn the_occlusion_counter_counts_in_a_pass_without_attachments() {
    let mut k = Kit::new();
    let mut counter = OcclusionCounter::default();
    let p = k.program("color");
    let counting = k.program("counting");
    let untested = k.depth(None, false);
    let set = k.params(0, [1.0; 4], 0.5);
    for samples in [1, 4] {
        let mut passes = PassTracker::default();
        let targets = PassTargets {
            colors: Default::default(),
            depth: None,
            empty: Some(EmptyPass {
                width: 5,
                height: 3,
                samples,
            }),
        };
        passes.set_targets(&mut k.r, targets).unwrap();
        let viewport = [Viewport {
            x: 0f32.to_bits(),
            y: 0f32.to_bits(),
            width: 5f32.to_bits(),
            height: 3f32.to_bits(),
            min_depth: 0f32.to_bits(),
            max_depth: 1f32.to_bits(),
        }];
        let streams = [Some(VertexBinding {
            buffer: &k.quad,
            offset: 0,
        })];
        let call = DrawCall {
            program: &p,
            blend: &k.blend,
            depth_stencil: &untested,
            raster: &k.raster,
            vertex_layout: &k.layout,
            bindings: [Some(&set), None, None, None],
            vertex_buffers: &streams,
            index: None,
            topology: Topology::TriangleStrip,
            restart: false,
            viewports: &viewport,
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range: DrawRange::Vertices {
                first: 0,
                count: 4,
                first_instance: 0,
                instances: 1,
            },
        };
        counter.begin(&mut k.r, &mut passes).unwrap();
        counter
            .draw(&mut k.r, &mut passes, &call, &facts(&counting, false))
            .unwrap();
        passes.before_draw(&mut k.r, &[]).unwrap();
        k.r.draw(&call);
        let count = counter.end(&mut k.r, &mut passes).unwrap();
        assert_eq!(count, 15 * u64::from(samples), "{samples} samples");
        passes.close(&mut k.r).unwrap();
    }
    k.healthy();
}

/// Three targets of 4 by 4, each cleared to a colour of its own by a pass.
fn cleared_targets(
    k: &mut Kit,
    sizes: [u32; 3],
    format: Format,
    samples: u32,
) -> [Target<Recorder>; 3] {
    let mut n = 0;
    sizes.map(|size| {
        n += 1;
        let t = k.target_of(size, size, format, samples);
        let mut passes = PassTracker::default();
        passes.set_targets(&mut k.r, colors(t.clone())).unwrap();
        passes
            .clear_color(&mut k.r, 0, f32s([n as f32 * 0.2, 1.0, 0.0, 1.0]))
            .unwrap();
        passes.close(&mut k.r).unwrap();
        t
    })
}

/// Every byte of one of the targets above is that of its own colour: 51 for each step of 0.2.
fn holds_its_colour(k: &Kit, targets: &[Target<Recorder>; 3], what: &str) {
    for (n, t) in targets.iter().enumerate() {
        let texels = (t.width * t.height * t.samples) as usize;
        let want = [51 * (n as u8 + 1), 255, 0, 255].repeat(texels);
        assert_eq!(
            texture_bytes(&k.r, t.texture).unwrap(),
            want,
            "{what}, target {n}"
        );
    }
}

fn three(targets: &[Target<Recorder>; 3]) -> PassTargets<Recorder> {
    let mut all = colors(targets[0].clone());
    for (slot, target) in all.colors.iter_mut().zip(targets) {
        *slot = Some(ColorTarget {
            target: target.clone(),
            resolve: None,
        });
    }
    all
}

/// A draw that uses several resources splits the pass where any of them meets what a draw before used, whichever use of
/// either draw it is.
#[test]
fn a_pass_is_split_by_any_of_a_draws_uses() {
    for (before, now) in (0..3).flat_map(|b| (0..4).map(move |n| (b, n))) {
        for written in [false, true] {
            let mut k = Kit::new();
            let color = k.target(2, 2, Format::Rgba8Unorm);
            let mut passes = PassTracker::default();
            passes.set_targets(&mut k.r, colors(color)).unwrap();
            let uses = |numbers: [u64; 3], storage_write| {
                numbers.map(|resource| ScopeUse {
                    resource,
                    storage_write,
                })
            };
            let first = [5, 3, 7];
            passes.before_draw(&mut k.r, &uses(first, written)).unwrap();
            let mut second = [4, 9, 1];
            if let Some(number) = second.get_mut(now) {
                *number = first[before];
            }
            passes
                .before_draw(&mut k.r, &uses(second, !written))
                .unwrap();
            passes.close(&mut k.r).unwrap();
            let parts = if now < 3 { 2 } else { 1 };
            assert_eq!(k.calls("begin_pass"), parts, "{before} {now} {written}");
            k.healthy();
        }
    }
}

/// The second part of a split pass loads each of its colour targets, though the pass clears them all; and a pass that
/// discards any of them is not split.
#[test]
fn a_split_pass_keeps_each_of_its_colour_targets() {
    for discarded in 0..4 {
        let mut k = Kit::new();
        let targets = [(); 3].map(|()| k.target(2, 2, Format::Rgba8Unorm));
        let mut ops = PassOps::LOAD_STORE;
        for (n, (load, store)) in ops.colors.iter_mut().enumerate().take(3) {
            *load = LoadOp::Clear(f32s([(n + 1) as f32 * 0.2, 1.0, 0.0, 1.0]));
            if n == discarded {
                *store = StoreOp::Discard;
            }
        }
        let mut passes = PassTracker::default();
        passes.begin(&mut k.r, three(&targets), ops).unwrap();
        let mut splits = Vec::new();
        for storage_write in [false, true] {
            let used = ScopeUse {
                resource: 1,
                storage_write,
            };
            splits.push(passes.before_draw(&mut k.r, &[used]).is_ok());
        }
        passes.end(&mut k.r).unwrap();
        assert_eq!(splits, [true, discarded == 3], "{discarded}");
        k.healthy();
        if discarded == 3 {
            holds_its_colour(&k, &targets, "split");
        }
        let loads: Vec<Vec<_>> =
            k.r.calls
                .iter()
                .filter_map(|c| match c {
                    Call::BeginPass(p) => Some(p.colors.iter().flatten().map(|c| c.3).collect()),
                    _ => None,
                })
                .collect();
        let cleared: Vec<_> = ops.colors[..3].iter().map(|(load, _)| *load).collect();
        assert_eq!(loads[0], cleared, "{discarded}");
        if discarded == 3 {
            assert_eq!(loads[1], [LoadOp::Load; 3]);
        }
    }
}

/// Whichever of a pass's colour targets is smaller than the others, the pass is fitted, and each target loaded into it
/// keeps what it held, of one sample and of four, the smaller ones each by a temporary of its own.
#[test]
fn each_smaller_target_of_a_pass_is_fitted_and_keeps_its_contents() {
    for samples in [1, 4] {
        for sizes in [[2, 4, 4], [4, 2, 4], [4, 4, 2], [2, 4, 2], [2, 2, 2]] {
            let mut k = Kit::new();
            let targets = cleared_targets(&mut k, sizes, Format::Rgba8Unorm, samples);
            holds_its_colour(&k, &targets, "cleared");
            let mut all = three(&targets);
            all.depth = Some(attachment(&mut k, 4, 4, Format::Depth32Float, samples));
            let mut passes = PassTracker::default();
            passes.set_targets(&mut k.r, all).unwrap();
            let area = passes.before_draw(&mut k.r, &[]).unwrap();
            let common = ScissorRect {
                x: 0,
                y: 0,
                width: 2,
                height: 2,
            };
            assert_eq!(area, Some(common), "{sizes:?}");
            passes.close(&mut k.r).unwrap();
            k.healthy();
            let fitted = k.r.slow_paths().counts[SlowPath::AttachmentsFitted as usize];
            assert_eq!(fitted, 1, "{sizes:?}");
            holds_its_colour(&k, &targets, &format!("{sizes:?}, {samples} samples"));
        }
    }
}

/// A full pool gives up the temporary used longest ago for each new one a pass takes, never one the pass itself holds: a
/// pass that takes two new ones of a full pool leaves as many as it found, and each of its targets as it was.
#[test]
fn a_full_pool_gives_up_one_temporary_for_each_new_one() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let alive = |k: &Kit| {
        let destroyed = |c: &&Call| matches!(c, Call::Destroy(crate::stream::Kind::Texture, _));
        k.calls("create_texture") - k.r.calls.iter().filter(destroyed).count()
    };
    let small = cleared_targets(&mut k, [2, 2, 2], Format::Rgba8Unorm, 1);
    let other = k.target(2, 2, Format::Rgba8Unorm);
    let mut depths = Vec::new();
    for n in 0..PassTracker::<Recorder>::MOST_POOLED as u32 + 3 {
        depths.push(attachment(&mut k, 3 + n, 3 + n, Format::Depth32Float, 1));
    }
    let others = alive(&k);
    let most = PassTracker::<Recorder>::MOST_POOLED;
    for (n, depth) in depths.into_iter().enumerate() {
        // The last passes take three temporaries of one new size each.
        let mut targets = if n < most {
            colors(other.clone())
        } else {
            three(&small)
        };
        targets.depth = Some(depth);
        passes.set_targets(&mut k.r, targets).unwrap();
        passes.before_draw(&mut k.r, &[]).unwrap();
        passes.close(&mut k.r).unwrap();
        assert_eq!(alive(&k) - others, most.min(n + 1), "pass {n}");
        holds_its_colour(&k, &small, &format!("pass {n}"));
    }
    k.healthy();
}

/// Targets put back after a front's own passes are drawn into again, the open pass closed first; and where none were set, a
/// draw is refused as before them.
#[test]
fn targets_put_back_are_the_next_passes() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let none = GpuError::Invalid("a draw with no targets set");
    let [own, other] = [(); 2].map(|()| k.target(4, 4, Format::Rgba8Unorm));
    for kept in [None, Some(colors(own.clone()))] {
        let had = kept.is_some();
        passes.put_back(&mut k.r, kept.clone()).unwrap();
        passes.set_targets(&mut k.r, colors(other.clone())).unwrap();
        passes.before_draw(&mut k.r, &[]).unwrap();
        let before = passes.generation();
        passes.put_back(&mut k.r, kept).unwrap();
        assert!(!passes.is_open() && passes.generation() > before);
        let begun = k.calls("begin_pass");
        let drawn = passes.before_draw(&mut k.r, &[]);
        assert_eq!(drawn.map(|_| ()), if had { Ok(()) } else { Err(none) });
        assert_eq!(k.calls("begin_pass"), begun + usize::from(had));
        let targets = passes.targets().and_then(|t| t.colors[0].as_ref());
        let texture = targets.map(|t| t.target.texture);
        assert_eq!(texture, had.then_some(own.texture));
    }
    passes.close(&mut k.r).unwrap();
    k.healthy();
}

/// A tracker released gives back every temporary its passes took, with what they drew copied out of them, and starts afresh; the
/// targets themselves are the front's.
#[test]
fn a_released_tracker_gives_back_its_temporaries() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let alive = |k: &Kit, kind, made| {
        let destroyed = |c: &&Call| matches!(c, Call::Destroy(which, _) if *which == kind);
        k.calls(made) - k.r.calls.iter().filter(destroyed).count()
    };
    use crate::stream::Kind;
    let small = cleared_targets(&mut k, [2, 2, 2], Format::Rgba8Unorm, 1);
    let depth = attachment(&mut k, 5, 5, Format::Depth32Float, 1);
    let before = [
        alive(&k, Kind::Texture, "create_texture"),
        alive(&k, Kind::TextureView, "create_view"),
    ];
    for _ in 0..2 {
        let mut targets = three(&small);
        targets.depth = Some(depth.clone());
        passes.set_targets(&mut k.r, targets).unwrap();
        passes.before_draw(&mut k.r, &[]).unwrap();
        assert_eq!(alive(&k, Kind::Texture, "create_texture"), before[0] + 3);
        assert!(passes.is_open());
        passes.release(&mut k.r).unwrap();
        assert!(!passes.is_open() && passes.targets().is_none());
        let after = [
            alive(&k, Kind::Texture, "create_texture"),
            alive(&k, Kind::TextureView, "create_view"),
        ];
        assert_eq!(after, before);
        holds_its_colour(&k, &small, "released");
    }
    k.healthy();
}

/// Each built-in program is made once, whichever others were made before and after it: the copies of samples of three
/// kinds, twice over.
#[test]
pub(super) fn each_built_in_program_is_made_once_among_several() {
    let mut k = Kit::new();
    let mut made = Vec::new();
    for _ in 0..2 {
        for format in [Format::Rgba8Unorm, Format::Rgba8Uint, Format::Rgba8Sint] {
            let mut targets = colors(k.target_of(2, 2, format, 4));
            targets.depth = Some(attachment(&mut k, 4, 4, Format::Depth32Float, 4));
            let mut passes = PassTracker::default();
            passes.set_targets(&mut k.r, targets).unwrap();
            passes.before_draw(&mut k.r, &[]).unwrap();
            passes.close(&mut k.r).unwrap();
            made.push(k.calls("create_program"));
        }
    }
    let one = made[0];
    assert!(one > 0);
    assert_eq!(made, [one, 2 * one, 3 * one, 3 * one, 3 * one, 3 * one]);
    k.healthy();
}

/// Every draw of `calls`, as it was given.
fn draws(calls: &[Call]) -> Vec<crate::stream::Draw> {
    let of = |c: &Call| match c {
        Call::Draw(d) => Some((**d).clone()),
        _ => None,
    };
    calls.iter().filter_map(of).collect()
}

/// Three draws kept unlike in all they name are each counted as they were given, but by their counting program, with a blend that adds (one
/// taking coverage for the draw that does) and no constant: once where they fit the counting format, and where they fill it again as
/// the first of them and the other two.
#[test]
fn each_kept_draw_is_counted_as_it_was_given() {
    for halved in [false, true] {
        let mut k = Kit::on(with_caps(|c| {
            c.limits.immediate_bytes = 16;
            if halved {
                c.formats.uses[Format::R32Float as usize].remove(FormatUse::BLEND);
            }
        }));
        let mut passes = PassTracker::default();
        let mut counter = OcclusionCounter::default();
        let target = k.target(4, 4, Format::Rgba8Unorm);
        passes.set_targets(&mut k.r, colors(target)).unwrap();
        // Three streams, each of triangles that cover every target, read from another of them on.
        let corners = [-1.0f32, -1.0, 3.0, -1.0, -1.0, 3.0].map(f32::to_le_bytes);
        let covering = corners.as_flattened().repeat(16);
        let made = |k: &mut Kit, bytes: &[u8], usage| {
            let size = bytes.len() as u64;
            let intent = MapIntent::Rarely;
            let usage = usage | BufferUsage::COPY_DST;
            let buffer = k.r.create_buffer(&BufferDesc {
                size,
                usage,
                intent,
            });
            let buffer = buffer.unwrap();
            k.r.write_buffer(&buffer, 0, bytes, WriteMode::Discard);
            buffer
        };
        let streams = [(); 3].map(|()| made(&mut k, &covering, BufferUsage::VERTEX));
        let numbers = [9u16, 9, 0, 1, 2, 0].map(u16::to_le_bytes);
        let indices = made(&mut k, numbers.as_flattened(), BufferUsage::INDEX);
        counter.begin(&mut k.r, &mut passes).unwrap();
        let mut given = Vec::new();
        let mut covered = 0;
        for n in 0..3usize {
            let [program, counting] = ["color", "counting"].map(|name| k.program(name));
            let depth_stencil = k.depth(None, false);
            let raster = k.r.create_raster(&raster_desc(true)).unwrap();
            let mut layout = VertexLayoutDesc {
                streams: [None; MAX_VERTEX_STREAMS],
                attributes: [None; MAX_VERTEX_STREAMS],
            };
            for stream in &mut layout.streams[..3] {
                *stream = Some(VertexStream {
                    stride: 8,
                    step: StepMode::Vertex,
                });
            }
            layout.attributes[0] = Some(VertexAttribute {
                location: 0,
                stream: n as u8,
                offset: 0,
                format: VertexFormat::Float32x2,
            });
            let vertex_layout = k.r.create_vertex_layout(&layout).unwrap();
            let sets = [2 * n, 2 * n + 1].map(|slot| k.params(slot as u64, [1.0; 4], 0.5));
            let offsets = [0, 1, 2].map(|stream| 24 * (n + stream) as u64);
            let bound = [0, 1, 2].map(|stream| {
                Some(VertexBinding {
                    buffer: &streams[stream],
                    offset: offsets[stream],
                })
            });
            let indexed = n == 1;
            let (across, down) = (4 - n as u32, n as u32 + 1);
            let viewport = Viewport {
                x: 0,
                y: 0,
                width: (across as f32).to_bits(),
                height: 4f32.to_bits(),
                min_depth: 0,
                max_depth: 1f32.to_bits(),
            };
            let scissor = ScissorRect {
                x: 0,
                y: 0,
                width: 4,
                height: down,
            };
            let immediates = vec![n as u8 + 1; 4 * (n + 1)];
            let instances = if halved { 900 } else { n as u32 + 1 };
            covered += u64::from(across * down * instances);
            let first = 3 * n as u32;
            let (range, told) = match indexed {
                true => (
                    DrawRange::Indexed {
                        first: 1,
                        count: 3,
                        base_vertex: 3,
                        first_instance: 0,
                        instances,
                    },
                    crate::stream::Range::Indexed(1, 3, 3, 0, instances),
                ),
                false => (
                    DrawRange::Vertices {
                        first,
                        count: 3,
                        first_instance: n as u32,
                        instances,
                    },
                    crate::stream::Range::Vertices(first, 3, n as u32, instances),
                ),
            };
            let topology = [
                Topology::TriangleList,
                Topology::TriangleStrip,
                Topology::TriangleStrip,
            ][n];
            let call = DrawCall {
                program: &program,
                blend: &k.blend,
                depth_stencil: &depth_stencil,
                raster: &raster,
                vertex_layout: &vertex_layout,
                bindings: [Some(&sets[0]), Some(&sets[1]), None, None],
                vertex_buffers: &bound,
                index: indexed.then_some(IndexBinding {
                    buffer: &indices,
                    offset: 2,
                    format: IndexFormat::U16,
                }),
                topology,
                restart: indexed,
                viewports: &[viewport],
                scissors: &[scissor],
                blend_constant: [7; 4],
                stencil_reference: [n as u8 + 1; 2],
                immediates: &immediates,
                range,
            };
            let counted = CountedDraw {
                alpha_to_coverage: n == 2,
                ..facts(&counting, false)
            };
            counter
                .draw(&mut k.r, &mut passes, &call, &counted)
                .unwrap();
            given.push(crate::stream::Draw {
                // The blend is made with the first count.
                blocks: [counting, k.blend, depth_stencil, raster, vertex_layout],
                bindings: [Some(sets[0]), Some(sets[1]), None, None],
                vertex_buffers: (0..3).map(|s| Some((streams[s], offsets[s]))).collect(),
                index: indexed.then_some((indices, 2, IndexFormat::U16)),
                topology,
                restart: indexed,
                viewports: vec![viewport],
                scissors: vec![scissor],
                blend_constant: [0; 4],
                stencil_reference: [n as u8 + 1; 2],
                immediates,
                range: told,
            });
        }
        let from = k.r.calls.len();
        assert_eq!(counter.end(&mut k.r, &mut passes), Ok(covered));
        k.healthy();
        let made = |c: &Call| match c {
            Call::CreateBlend(desc, made) => Some((desc.alpha_to_coverage, made.unwrap())),
            _ => None,
        };
        let blends: Vec<(bool, Id)> = k.r.calls[from..].iter().filter_map(made).collect();
        for (n, draw) in given.iter_mut().enumerate() {
            let own = blends.iter().find(|(coverage, _)| *coverage == (n == 2));
            draw.blocks[1] = own.expect("a blend that adds").1;
        }
        let again: Vec<_> = given.iter().cycle().take(6).cloned().collect();
        let want = if halved { again } else { given };
        assert_eq!(draws(&k.r.calls[from..]), want, "halved {halved}");
    }
}

/// Of two kept draws the later, whose instances may not be told from one another by their first, is halved by its primitives though the
/// earlier would be by its instances.
#[test]
fn each_kept_draw_is_halved_as_its_own_instances_allow() {
    let mut k = Kit::on(with_caps(|c| {
        c.formats.uses[Format::R32Float as usize].remove(FormatUse::BLEND);
    }));
    let mut passes = PassTracker::default();
    let mut counter = OcclusionCounter::default();
    let target = k.target(2, 2, Format::Rgba8Unorm);
    passes.set_targets(&mut k.r, colors(target)).unwrap();
    let [program, counting] = ["color", "counting"].map(|name| k.program(name));
    let none = k.depth(None, false);
    let set = k.params(0, [1.0; 4], 0.5);
    let corners = [-1.0f32, -1.0, 3.0, -1.0, -1.0, 3.0].map(f32::to_le_bytes);
    let size = 2 * corners.as_flattened().len() as u64;
    let list =
        k.r.create_buffer(&BufferDesc {
            size,
            usage: BufferUsage::VERTEX | BufferUsage::COPY_DST,
            intent: MapIntent::Rarely,
        })
        .unwrap();
    let twice = corners.as_flattened().repeat(2);
    k.r.write_buffer(&list, 0, &twice, WriteMode::Discard);
    counter.begin(&mut k.r, &mut passes).unwrap();
    for (count, instances, instances_step_by_one) in [(3, 100, true), (6, 1500, false)] {
        let call = DrawCall {
            program: &program,
            blend: &k.blend,
            depth_stencil: &none,
            raster: &k.raster,
            vertex_layout: &k.layout,
            bindings: [Some(&set), None, None, None],
            vertex_buffers: &[Some(VertexBinding {
                buffer: &list,
                offset: 0,
            })],
            index: None,
            topology: Topology::TriangleList,
            restart: false,
            viewports: &[Viewport {
                x: 0,
                y: 0,
                width: 2f32.to_bits(),
                height: 2f32.to_bits(),
                min_depth: 0,
                max_depth: 1f32.to_bits(),
            }],
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range: DrawRange::Vertices {
                first: 0,
                count,
                first_instance: 0,
                instances,
            },
        };
        let counted = CountedDraw {
            instances_step_by_one,
            ..facts(&counting, false)
        };
        counter
            .draw(&mut k.r, &mut passes, &call, &counted)
            .unwrap();
    }
    let from = k.r.calls.len();
    assert_eq!(counter.end(&mut k.r, &mut passes), Ok(4 * (100 + 2 * 1500)));
    k.healthy();
    let ranges: Vec<_> = draws(&k.r.calls[from..]).iter().map(|d| d.range).collect();
    let of = |first, count, instances| crate::stream::Range::Vertices(first, count, 0, instances);
    let (small, large) = (of(0, 3, 100), of(0, 6, 1500));
    // Both, the first alone, the second alone, and its two triangles one by one.
    let halves = [of(0, 3, 1500), of(3, 3, 1500)];
    assert_eq!(ranges, [small, large, small, large, halves[0], halves[1]]);
}

/// Each of three fitted targets is copied in where it is loaded and out where it is stored, by the operations of its own, whichever each has.
#[test]
fn each_fitted_target_goes_by_its_own_operations() {
    let blue = LoadOp::Clear(f32s([0.0, 0.0, 1.0, 1.0]));
    let kinds = [
        (LoadOp::Load, StoreOp::Store),
        (blue, StoreOp::Store),
        (LoadOp::Load, StoreOp::Discard),
    ];
    for turn in 0..3 {
        let mut k = Kit::new();
        let targets = cleared_targets(&mut k, [2, 2, 2], Format::Rgba8Unorm, 1);
        let mut all = three(&targets);
        all.depth = Some(attachment(&mut k, 4, 4, Format::Depth32Float, 1));
        let own = [0, 1, 2].map(|n| kinds[(n + turn) % 3]);
        let mut ops = PassOps::LOAD_STORE;
        ops.colors[..3].copy_from_slice(&own);
        let from = k.r.calls.len();
        let mut passes = PassTracker::default();
        passes.begin(&mut k.r, all, ops).unwrap();
        passes.end(&mut k.r).unwrap();
        k.healthy();
        let (mut loaded, mut stored) = (Vec::new(), Vec::new());
        for call in &k.r.calls[from..] {
            if let Call::CopyTexture(source, into, _) = call {
                let place = |id: Id| targets.iter().position(|t| t.texture == id);
                loaded.extend(place(source.0));
                stored.extend(place(into.0));
            }
        }
        let of = |wanted: fn(&(LoadOp<[u32; 4]>, StoreOp)) -> bool| -> Vec<usize> {
            (0..3).filter(|&n| wanted(&own[n])).collect()
        };
        assert_eq!(loaded, of(|(load, _)| *load == LoadOp::Load), "turn {turn}");
        let kept = of(|(_, store)| *store == StoreOp::Store);
        assert_eq!(stored, kept, "turn {turn}");
        let begun = k.r.calls[from..].iter().find_map(|c| match c {
            Call::BeginPass(p) => Some(p.colors[..3].iter().flatten().map(|c| (c.3, c.4))),
            _ => None,
        });
        let begun: Vec<_> = begun.expect("a pass").collect();
        assert_eq!(begun, own, "turn {turn}");
        for (n, target) in targets.iter().enumerate() {
            let texel = match own[n].0 {
                LoadOp::Load => [51 * (n as u8 + 1), 255, 0, 255],
                _ => [0, 0, 255, 255],
            };
            let held = texture_bytes(&k.r, target.texture).unwrap();
            assert_eq!(held, texel.repeat(4), "target {n}, turn {turn}");
        }
    }
}

/// The first bytes a texel of target `n` of [`cleared_targets`] holds in `format`, one of the two orders of four bytes.
fn own_colour(n: usize, format: Format) -> [u8; 4] {
    let red = 51 * (n as u8 + 1);
    match format {
        Format::Bgra8Unorm => [0, 255, red, 255],
        _ => [red, 255, 0, 255],
    }
}

/// Each of three targets of four samples is resolved into the target of its own, smaller than the pass or not, over what all cover; then
/// so are others of another size and format through the same tracker.
#[test]
fn each_resolve_of_a_fitted_pass_is_its_own_targets() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    for (side, format, sizes) in [
        (4, Format::Rgba8Unorm, [4, 2, 3]),
        (4, Format::Bgra8Unorm, [3, 4, 2]),
        (8, Format::Bgra8Unorm, [6, 5, 8]),
        (8, Format::Rgba8Unorm, [8, 8, 7]),
    ] {
        let targets = cleared_targets(&mut k, [side; 3], format, 4);
        let resolved = sizes.map(|size| k.target(size, size, format));
        let mut all = three(&targets);
        for (color, into) in all.colors.iter_mut().flatten().zip(&resolved) {
            color.resolve = Some(into.clone());
        }
        all.depth = Some(attachment(&mut k, side, side, Format::Depth32Float, 4));
        passes.set_targets(&mut k.r, all).unwrap();
        let area = passes.before_draw(&mut k.r, &[]).unwrap();
        passes.close(&mut k.r).unwrap();
        k.healthy();
        let common = *sizes.iter().min().expect("a size");
        assert_eq!(area.map(|a| (a.width, a.height)), Some((common, common)));
        for (n, into) in resolved.iter().enumerate() {
            let held = k.read(into, 4);
            for (at, texel) in held.as_chunks::<4>().0.iter().enumerate() {
                let (x, y) = (at as u32 % sizes[n], at as u32 / sizes[n]);
                if x < common && y < common {
                    let place = format!("target {n} of {sizes:?} at ({x}, {y})");
                    assert_eq!(*texel, own_colour(n, format), "{place}");
                }
            }
        }
    }
}

/// Targets of four samples keep what they hold through passes larger than they are, one pass after another of its own size and format, with
/// samples read in programs and without.
#[test]
fn fitted_samples_go_through_temporaries_of_each_passs_size_and_format() {
    for lacking in [Features::empty(), Features::MULTISAMPLE_READ] {
        let mut k = Kit::on(with_caps(|c| c.features.remove(lacking)));
        let mut passes = PassTracker::default();
        for (side, small, format) in [
            (4, 2, Format::Rgba8Unorm),
            (4, 3, Format::Bgra8Unorm),
            (9, 7, Format::Bgra8Unorm),
            (9, 8, Format::Rgba8Unorm),
        ] {
            let targets = cleared_targets(&mut k, [small; 3], format, 4);
            let mut all = three(&targets);
            all.depth = Some(attachment(&mut k, side, side, Format::Depth32Float, 4));
            passes.set_targets(&mut k.r, all).unwrap();
            passes.before_draw(&mut k.r, &[]).unwrap();
            passes.close(&mut k.r).unwrap();
            k.healthy();
            for (n, target) in targets.iter().enumerate() {
                let held = texture_bytes(&k.r, target.texture).unwrap();
                let texels = 4 * (small * small) as usize;
                let want = own_colour(n, format).repeat(texels);
                assert_eq!(held, want, "target {n} of {small} in {side}, {format:?}");
            }
        }
    }
}

/// Two targets of one pass never share a temporary, wherever in the pool of earlier passes those they take are.
#[test]
fn a_temporary_taken_again_is_one_targets_alone() {
    let mut k = Kit::new();
    let mut passes = PassTracker::default();
    let small = cleared_targets(&mut k, [2, 2, 2], Format::Rgba8Unorm, 1);
    let one = k.target(2, 2, Format::Rgba8Unorm);
    for side in [5, 6, 7, 7, 6, 7] {
        let mut targets = if side == 7 {
            three(&small)
        } else {
            colors(one.clone())
        };
        targets.depth = Some(attachment(&mut k, side, side, Format::Depth32Float, 1));
        passes.set_targets(&mut k.r, targets).unwrap();
        passes.before_draw(&mut k.r, &[]).unwrap();
        passes.close(&mut k.r).unwrap();
        holds_its_colour(&k, &small, &format!("a pass of {side}"));
    }
    k.healthy();
}

/// A clear of any one of a pass's targets, with no draw after it, makes a pass that clears that one alone.
#[test]
fn a_clear_of_each_target_makes_its_own_pass() {
    let mut k = Kit::new();
    let mut targets = colors(k.target(2, 2, Format::Rgba8Unorm));
    for slot in &mut targets.colors {
        let target = k.target(2, 2, Format::Rgba8Unorm);
        *slot = Some(ColorTarget {
            target,
            resolve: None,
        });
    }
    let mut passes = PassTracker::default();
    passes.set_targets(&mut k.r, targets).unwrap();
    for n in 0..MAX_COLOR_TARGETS {
        let from = k.r.calls.len();
        let value = [n as u32; 4];
        passes.clear_color(&mut k.r, n, value).unwrap();
        passes.close(&mut k.r).unwrap();
        let loads = |c: &Call| match c {
            Call::BeginPass(p) => Some(p.colors.iter().flatten().map(|c| c.3).collect()),
            _ => None,
        };
        let begun: Vec<Vec<_>> = k.r.calls[from..].iter().filter_map(loads).collect();
        let mut want = vec![LoadOp::Load; MAX_COLOR_TARGETS];
        want[n] = LoadOp::Clear(value);
        assert_eq!(begun, [want], "target {n}");
    }
    k.healthy();
}

/// A stencil cleared again is cleared to the later value, and so is its depth.
#[test]
fn each_clear_of_depth_and_stencil_has_its_own_values() {
    let mut k = Kit::new();
    let mut targets = colors(k.target(2, 2, Format::Rgba8Unorm));
    targets.depth = Some(attachment(&mut k, 2, 2, Format::Depth24PlusStencil8, 1));
    let mut passes = PassTracker::default();
    passes.set_targets(&mut k.r, targets).unwrap();
    for (depth, stencil) in [(0.25f32, 3), (0.75, 5), (0.5, 0)] {
        let from = k.r.calls.len();
        let depth = depth.to_bits();
        passes
            .clear_depth_stencil(&mut k.r, Some(depth), Some(stencil))
            .unwrap();
        passes.close(&mut k.r).unwrap();
        let begun = k.r.calls[from..].iter().find_map(|c| match c {
            Call::BeginPass(p) => p.depth,
            _ => None,
        });
        let (_, of_depth, of_stencil) = begun.expect("a depth attachment");
        let loads = (of_depth.map(|d| d.load), of_stencil.map(|s| s.load));
        let want = (Some(LoadOp::Clear(depth)), Some(LoadOp::Clear(stencil)));
        assert_eq!(loads, want);
    }
    k.healthy();
}

/// The key a shader of a built-in program is made with tells it from every other: two of one key are the same program.
#[test]
fn each_built_in_programs_shader_has_a_key_of_its_own() {
    let mut k = Kit::new();
    for format in [Format::Rgba8Unorm, Format::Rgba8Uint, Format::Rgba8Sint] {
        let mut targets = colors(k.target_of(2, 2, format, 4));
        targets.depth = Some(attachment(&mut k, 4, 4, Format::Depth32Float, 4));
        let mut passes = PassTracker::default();
        passes.set_targets(&mut k.r, targets).unwrap();
        passes.before_draw(&mut k.r, &[]).unwrap();
        passes.close(&mut k.r).unwrap();
    }
    let made = |c: &Call| match c {
        Call::CreateShader(s, _) => Some(s.0.clone()),
        _ => None,
    };
    let shaders: Vec<_> = k.r.calls.iter().filter_map(made).collect();
    // A vertex and a fragment shader of each of three.
    assert_eq!(shaders.len(), 6);
    for a in &shaders {
        for b in &shaders {
            let text = |m: &ShaderModule| format!("{:?} {}", m.module, m.entry_point);
            assert_eq!(a.key == b.key, text(a) == text(b));
        }
    }
    k.healthy();
}
