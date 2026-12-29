//! For unit tests: what holds for one of a thing holds for each of several (streams, sets and their entries, texture
//! units, uniform blocks, targets, levels, queries, layouts of one program), wherever among the others it is.

use crate::kept::{
    COVERING, blocks, buffer, calls_of, colour_pass, count, floats, program, recorded, shader,
    texel, texture, view,
};
use crate::{
    Blend, Buffer, DepthStencil, Gl, Program, Raster, Texture, TextureView, VertexLayout, calls,
};
use core::array::from_fn;
use std::rc::Rc;
use wcontainers_gpu::{
    FanOrLoop, Gpu, IndexSource, MAX_BINDING_SETS, MAX_COLOR_TARGETS, MAX_VERTEX_STREAMS, Object,
    caps::*,
    draw::*,
    error::{DeviceStatus, GpuError, LossReason},
    format::*,
    resource::*,
    shader::{ShaderStage, StageSet},
    slow::SlowPath,
    state::*,
};
use wcontainers_opengl_es::constants as gles;

type Context = wcontainers_opengl_es_direct::OpenGlEsContext;
type Recorded = Gl<calls::Recorded<Context>>;

/// The size of every target here.
const SIZE: u32 = 2;
const VIEWPORT: [Viewport; 1] = [Viewport {
    x: 0,
    y: 0,
    width: 2.0f32.to_bits(),
    height: 2.0f32.to_bits(),
    min_depth: 0,
    max_depth: 1.0f32.to_bits(),
}];
const TARGET: TextureUsage = TextureUsage::RENDER
    .union(TextureUsage::COPY_SRC)
    .union(TextureUsage::COPY_DST)
    .union(TextureUsage::SAMPLE);
const COVER: &str = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0);
}
@fragment fn red() -> @location(0) vec4<f32> { return vec4<f32>(1.0, 0.0, 0.0, 1.0); }
";

pub(super) type Blocks = (Blend, DepthStencil, Raster);

pub(super) fn target(b: &mut Recorded, format: Format) -> (Texture, TextureView) {
    let t = texture(b, format, SIZE, 1, 1, TARGET);
    let v = view(b, &t, format, (0, 1));
    (t, v)
}

/// The program of `vs` and `fragment` of `source`.
pub(super) fn made(b: &mut Recorded, source: &str, fragment: &str) -> Program {
    let vs = shader(b, source, "vs", ShaderStage::Vertex);
    let fs = shader(b, source, fragment, ShaderStage::Fragment);
    program(b, &vs, &fs)
}

/// A layout of streams `stride` apart, one attribute (location, format) of each.
pub(super) fn layout(
    b: &mut Recorded,
    stride: u32,
    attributes: &[(u32, VertexFormat)],
) -> VertexLayout {
    b.create_vertex_layout(&described(stride, attributes))
        .expect("create_vertex_layout")
}

fn described(stride: u32, attributes: &[(u32, VertexFormat)]) -> VertexLayoutDesc {
    let mut desc = VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    };
    for (stream, &(location, format)) in attributes.iter().enumerate() {
        desc.streams[stream] = Some(VertexStream {
            stride,
            step: StepMode::Vertex,
        });
        desc.attributes[stream] = Some(VertexAttribute {
            location,
            stream: stream as u8,
            offset: 0,
            format,
        });
    }
    desc
}

/// A draw of one triangle by `program`, which reads what the test adds.
pub(super) fn triangle<'a>(
    program: &'a Program,
    blocks: &'a Blocks,
    layout: &'a VertexLayout,
) -> DrawCall<'a, Recorded> {
    DrawCall {
        program,
        blend: &blocks.0,
        depth_stencil: &blocks.1,
        raster: &blocks.2,
        vertex_layout: layout,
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

/// A pass into `views`, each loaded and stored.
pub(super) fn pass(views: &[TextureView]) -> PassDesc<'_, Recorded> {
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    for (slot, view) in pass.colors.iter_mut().zip(views) {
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

pub(super) fn uniform(buffer: &Buffer) -> BindingResource<'_, Recorded> {
    BindingResource::UniformBuffer(BufferRange {
        buffer,
        offset: 0,
        size: 16,
    })
}

pub(super) fn set<'a>(
    b: &mut Recorded,
    entries: impl IntoIterator<Item = (u32, BindingResource<'a, Recorded>)>,
) -> Result<crate::BindingSet, GpuError> {
    let entries: Vec<_> = entries
        .into_iter()
        .map(|(binding, resource)| BindingEntry {
            binding,
            stages: StageSet::VERTEX | StageSet::FRAGMENT,
            resource,
        })
        .collect();
    b.create_binding_set(&entries)
}

fn slow(b: &mut Recorded, path: SlowPath) -> u64 {
    b.slow_paths().counts[path as usize]
}

/// One 2 by 2 region.
const WHOLE: Extent = Extent {
    width: SIZE,
    height: SIZE,
    depth_or_layers: 1,
};

fn region(texture: &Texture, mip: u32) -> TextureRegion<'_, Recorded> {
    TextureRegion {
        texture,
        mip,
        layer: 0,
        origin: Origin::default(),
        stencil: false,
    }
}

/// A draw reads each of its streams and each uniform block of each of its sets as a copy left them, though the copy
/// reached only the side GL reads indices from: three streams that add up to a triangle over the target, and nine values.
#[test]
fn a_draw_brings_every_buffer_it_reads_up_to_date() {
    let source = "
@group(0) @binding(0) var<uniform> a: vec4<f32>;
@group(0) @binding(1) var<uniform> b: vec4<f32>;
@group(0) @binding(2) var<uniform> c: vec4<f32>;
@group(1) @binding(0) var<uniform> d: vec4<f32>;
@group(1) @binding(1) var<uniform> e: vec4<f32>;
@group(1) @binding(2) var<uniform> f: vec4<f32>;
@group(2) @binding(0) var<uniform> g: vec4<f32>;
@group(2) @binding(1) var<uniform> h: vec4<f32>;
@group(2) @binding(2) var<uniform> i: vec4<f32>;
@vertex fn vs(@location(0) p: vec2<f32>, @location(1) q: vec2<f32>, @location(2) r: vec2<f32>)
    -> @builtin(position) vec4<f32> {
    return vec4<f32>(p + q + r, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> { return vec4<f32>(a.x + b.x + c.x, d.x + e.x + f.x, g.x + h.x + i.x, 1.0); }";
    let mut b = recorded();
    let (t, tv) = target(&mut b, Format::Rgba8Unorm);
    let mut twin = |usage, stale: &[f32], fresh: &[f32]| {
        let twin = buffer(&mut b, &floats(stale), BufferUsage::INDEX | usage);
        let indices = BufferUsage::INDEX | BufferUsage::COPY_SRC;
        let from = buffer(&mut b, &floats(fresh), indices);
        b.copy_buffer(&from, 0, &twin, 0, 4 * fresh.len() as u64);
        twin
    };
    // Each stream off the target would move the triangle off it.
    let third = COVERING.map(|v| v / 2.0);
    let streams = [third, [0.0; 6], third].map(|v| twin(BufferUsage::VERTEX, &[9.0; 6], &v));
    // Each set's three add up to its channel, which tells any that is missing.
    let values: [_; 9] = from_fn(|n| {
        let steps = [1u8, 2, 4][n % 3] * (n as u8 / 3 + 1);
        let v = f32::from(10 * steps) / 255.0;
        twin(BufferUsage::UNIFORM, &[0.0; 4], &[v; 4])
    });
    let sets = [0, 3, 6].map(|n| {
        let entries = [0, 1, 2].map(|i| (i as u32, uniform(&values[n + i])));
        set(&mut b, entries).expect("create_binding_set")
    });
    let p = made(&mut b, source, "fs");
    let blocks = blocks(&mut b);
    let layout = layout(&mut b, 8, &[0, 1, 2].map(|l| (l, VertexFormat::Float32x2)));
    let bound = streams
        .each_ref()
        .map(|buffer| Some(VertexBinding { buffer, offset: 0 }));
    assert_eq!(b.stale_buffers, 12);
    let before = slow(&mut b, SlowPath::IndexTwinReadBack);
    b.begin_pass(&colour_pass(&tv, None));
    b.draw(&DrawCall {
        bindings: [Some(&sets[0]), Some(&sets[1]), Some(&sets[2]), None],
        vertex_buffers: &bound,
        ..triangle(&p, &blocks, &layout)
    });
    b.end_pass();
    assert_eq!(slow(&mut b, SlowPath::IndexTwinReadBack) - before, 12);
    assert_eq!(b.stale_buffers, 0);
    assert_eq!(texel(&mut b, &t, 0, false, 4), [70, 140, 210, 255]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A program drawn with layouts of three sets of converted attributes has a variant for each, made once however the draws
/// alternate, and each draw reads its own; with the program they go, and so do those of its captures.
#[test]
pub(super) fn each_layouts_variant_is_made_once_and_goes_with_its_program() {
    use VertexFormat::{Bgra8Unorm, Unorm8x4};
    let source = "
struct Out { @builtin(position) p: vec4<f32>, @location(0) @interpolate(flat) a: vec4<f32>, @location(1) @interpolate(flat) b: vec4<f32> }
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) a: vec4<f32>, @location(1) b: vec4<f32>) -> Out {
    return Out(vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0), a, b);
}
@fragment fn fs(v: Out) -> @location(0) vec4<f32> { return vec4<f32>(v.a.x, v.a.y, v.b.z, v.b.w); }";
    let mut b = recorded();
    let (t, tv) = target(&mut b, Format::Rgba8Unorm);
    let blocks = blocks(&mut b);
    let bytes = buffer(&mut b, &[10, 20, 30, 40].repeat(3), BufferUsage::VERTEX);
    let bound = [(); 2].map(|()| {
        Some(VertexBinding {
            buffer: &bytes,
            offset: 0,
        })
    });
    let out = buffer(
        &mut b,
        &[0; 256],
        BufferUsage::CAPTURE | BufferUsage::COPY_SRC,
    );
    // The bytes read as RGBA give red 10 and blue 30, as BGRA red 30 and blue 10.
    let layouts = [
        ([Unorm8x4, Unorm8x4], [10, 20, 30, 40]),
        ([Bgra8Unorm, Unorm8x4], [30, 20, 30, 40]),
        ([Unorm8x4, Bgra8Unorm], [10, 20, 10, 40]),
        ([Bgra8Unorm, Bgra8Unorm], [30, 20, 10, 40]),
    ]
    .map(|(f, want)| (layout(&mut b, 4, &[(0, f[0]), (1, f[1])]), want));
    let vs = shader(&mut b, source, "vs", ShaderStage::Vertex);
    let fs = shader(&mut b, source, "fs", ShaderStage::Fragment);
    let whole = calls_of(&mut b, |b| {
        let p = program(b, &vs, &fs);
        for turn in 0..2 {
            for (layout, want) in &layouts {
                b.begin_pass(&colour_pass(&tv, None));
                b.draw(&DrawCall {
                    vertex_buffers: &bound,
                    ..triangle(&p, &blocks, layout)
                });
                b.end_pass();
                assert_eq!(texel(b, &t, 0, false, 4), want, "turn {turn}");
                for rasterize in [false, true] {
                    let target = [BufferRange {
                        buffer: &out,
                        offset: 0,
                        size: 256,
                    }];
                    if rasterize {
                        b.begin_pass(&colour_pass(&tv, None));
                    }
                    b.capture_vertices(
                        &DrawCall {
                            vertex_buffers: &bound,
                            ..triangle(&p, &blocks, layout)
                        },
                        &target,
                        rasterize,
                    )
                    .expect("capture_vertices");
                    if rasterize {
                        b.end_pass();
                        assert_eq!(texel(b, &t, 0, false, 4), want, "captured and drawn");
                    }
                }
            }
        }
        b.destroy(Object::Program(p));
    });
    // The program and its two captures, each as it is and in three variants.
    assert_eq!(count(&whole, "create_program("), 12);
    assert_eq!(count(&whole, "delete_program("), 12);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Every word of 24-bit depth that the context samples as another's float is told apart, wherever it is among them.
#[test]
fn each_colliding_word_of_depth_is_told_apart() {
    let words = [0x12_3456u32, 0xff_fffe, 0xff_ffff, 0x00_0001];
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    for (collide, mip) in [
        ([0xff_fffe, 0x12_3456, 0x65_4321], 0),
        ([0x12_3456, 0xff_fffe, 0x65_4321], 1),
        ([0x12_3456, 0x65_4321, 0xff_fffe], 2),
    ] {
        let mut b = recorded();
        assert_eq!(b.depth24_colliding, [0xff_fffe]);
        b.depth24_colliding = collide.to_vec();
        let t = texture(&mut b, Format::Depth24Plus, SIZE << mip, mip + 1, 1, TARGET);
        b.write_texture(&region(&t, mip), WHOLE, &bytes, 8, 2, WriteMode::Ordered);
        let mut held = [0; 16];
        let source = ReadSource::Texture {
            region: region(&t, mip),
            extent: WHOLE,
        };
        b.read_back_now(&source, &mut held).expect("read_back_now");
        let held: Vec<u32> = held
            .as_chunks::<4>()
            .0
            .iter()
            .map(|w| u32::from_le_bytes(*w) & 0xff_ffff)
            .collect();
        assert_eq!(held, words, "{collide:x?} in level {mip}");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// Every level drawn into of a texture the host keeps is read back as drawn, and the others as written.
#[test]
fn each_level_drawn_into_reads_back_as_drawn() {
    for drawn in [&[0, 2][..], &[1, 2], &[0, 1], &[0, 1, 2]] {
        let mut b = recorded();
        let f = Format::Rgba8Snorm;
        assert!(crate::host::kept(f));
        let t = texture(&mut b, f, 4, 3, 1, TARGET);
        for mip in 0..3 {
            let side = 4 >> mip;
            let bytes = vec![0x20 + mip as u8; 4 * (side * side) as usize];
            let extent = Extent {
                width: side,
                height: side,
                depth_or_layers: 1,
            };
            b.write_texture(
                &region(&t, mip),
                extent,
                &bytes,
                4 * side,
                side,
                WriteMode::Ordered,
            );
        }
        for &mip in drawn {
            let v = view(&mut b, &t, f, (mip, 1));
            let mut clear = colour_pass(&v, None);
            if let Some(c) = &mut clear.colors[0] {
                c.load = LoadOp::Clear([((mip + 1) as f32 * 20.0 / 127.0).to_bits(); 4]);
            }
            b.begin_pass(&clear);
            b.end_pass();
        }
        for mip in 0..3 {
            let want = match drawn.contains(&mip) {
                true => 20 * (mip as u8 + 1),
                false => 0x20 + mip as u8,
            };
            assert_eq!(
                texel(&mut b, &t, mip, false, 4),
                [want; 4],
                "level {mip} of {drawn:?}"
            );
        }
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// A sampler of the nearest texel, or a linear one.
pub(super) fn sampler(b: &mut Recorded, filter: Filter) -> crate::Sampler {
    b.create_sampler(&SamplerDesc {
        min: filter,
        mag: filter,
        mip: Filter::Nearest,
        address: [AddressMode::Clamp; 3],
        lod_range: [0, 32.0f32.to_bits()],
        anisotropy: 1,
        compare: None,
        border: BorderColor::TransparentBlack,
    })
    .expect("create_sampler")
}

/// Of three textures a program reads, one is only loaded from: an integer one, which GL reads through a sampler of the
/// nearest texel alone. It is read right whichever of the three it is, and so are the two sampled ones.
#[test]
fn a_texture_only_loaded_from_is_read_among_sampled_ones() {
    for at in 0..3 {
        let mut b = recorded();
        let (t, tv) = target(&mut b, Format::Rgba8Unorm);
        let mut declared = String::new();
        let mut read = Vec::new();
        let mut views = Vec::new();
        for n in 0..3 {
            let binding = 32 + n;
            let format = if n == at {
                Format::Rgba8Uint
            } else {
                Format::Rgba8Unorm
            };
            let texel = 51 * (n as u8 + 1);
            let held = texture(&mut b, format, SIZE, 1, 1, TARGET);
            b.write_texture(
                &region(&held, 0),
                WHOLE,
                &[texel; 16],
                8,
                2,
                WriteMode::Ordered,
            );
            views.push(view(&mut b, &held, format, (0, 1)));
            if n == at {
                declared += &format!("@group(0) @binding({binding}) var t{n}: texture_2d<u32>;\n");
                read.push(format!(
                    "f32(textureLoad(t{n}, vec2<i32>(1, 0), 0).x) / 255.0"
                ));
            } else {
                declared += &format!("@group(0) @binding({binding}) var t{n}: texture_2d<f32>;\n");
                read.push(format!(
                    "textureSampleLevel(t{n}, s, vec2<f32>(0.5), 0.0).x"
                ));
            }
        }
        let source = format!(
            "{COVER}@group(0) @binding(16) var s: sampler;
{declared}@fragment fn fs() -> @location(0) vec4<f32> {{ return vec4<f32>({}, 1.0); }}",
            read.join(", ")
        );
        let linear = sampler(&mut b, Filter::Linear);
        let textures = views
            .iter()
            .zip(32..)
            .map(|(v, n)| (n, BindingResource::Texture(v)));
        let entries = textures.chain([(16, BindingResource::Sampler(&linear))]);
        let set = set(&mut b, entries).expect("create_binding_set");
        let p = made(&mut b, &source, "fs");
        let blocks = blocks(&mut b);
        let layout = layout(&mut b, 8, &[]);
        b.begin_pass(&colour_pass(&tv, None));
        b.draw(&DrawCall {
            bindings: [Some(&set), None, None, None],
            ..triangle(&p, &blocks, &layout)
        });
        b.end_pass();
        assert_eq!(texel(&mut b, &t, 0, false, 4), [51, 102, 153, 255], "{at}");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// What each point of uniform blocks holds is known apart: a draw with the blocks of the one before binds none, and one
/// whose set differs in one block binds that one. Both stages read them, which are then one block each.
#[test]
fn a_draw_binds_only_the_uniform_blocks_that_changed() {
    let source = "
@group(0) @binding(0) var<uniform> a: vec4<f32>;
@group(0) @binding(1) var<uniform> b: vec4<f32>;
@group(0) @binding(2) var<uniform> c: vec4<f32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    let one = a.y + b.y + c.y;
    return vec4<f32>(f32(i & 1u) * 4.0 - one, f32(i >> 1u) * 4.0 - one, 0.5, one);
}
@fragment fn fs() -> @location(0) vec4<f32> { return vec4<f32>(a.x, b.x, c.x, 1.0); }";
    let mut b = recorded();
    let (t, tv) = target(&mut b, Format::Rgba8Unorm);
    let mut values = |of: [f32; 3]| {
        of.map(|x| {
            let bytes = floats(&[x, 1.0 / 3.0, 0.0, 0.0]);
            buffer(&mut b, &bytes, BufferUsage::UNIFORM)
        })
    };
    let first = values([0.2, 0.4, 0.6]);
    let second = values([0.8, 1.0, 0.0]);
    let p = made(&mut b, source, "fs");
    let blocks = blocks(&mut b);
    let layout = layout(&mut b, 8, &[]);
    let mut drawn = |changed: [bool; 3]| {
        let entries = [0, 1, 2].map(|n| {
            let from = if changed[n] { &second } else { &first };
            (n as u32, uniform(&from[n]))
        });
        let set = set(&mut b, entries).expect("create_binding_set");
        b.begin_pass(&colour_pass(&tv, None));
        let calls = calls_of(&mut b, |b| {
            b.draw(&DrawCall {
                bindings: [Some(&set), None, None, None],
                ..triangle(&p, &blocks, &layout)
            });
        });
        b.end_pass();
        let bound: Vec<String> = calls
            .iter()
            .filter_map(|c| {
                c.strip_prefix(&format!("bind_buffer_range({}, ", gles::UNIFORM_BUFFER))
            })
            .map(|c| c.split(", ").next().unwrap_or_default().to_string())
            .collect();
        (bound, texel(&mut b, &t, 0, false, 4))
    };
    let is = [51, 102, 153, 255];
    assert_eq!(
        drawn([false; 3]),
        (["0", "1", "2"].map(String::from).to_vec(), is.to_vec())
    );
    assert_eq!(drawn([false; 3]), (vec![], is.to_vec()));
    let other = [204, 255, 0];
    for n in 0..3 {
        let mut want = is;
        want[n] = other[n];
        let changed = from_fn(|i| i == n);
        assert_eq!(drawn(changed), (vec![n.to_string()], want.to_vec()), "{n}");
        assert_eq!(drawn(changed), (vec![], want.to_vec()), "{n} again");
        assert_eq!(
            drawn([false; 3]),
            (vec![n.to_string()], is.to_vec()),
            "{n} back"
        );
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Whichever two of the textures a draw reads are one texture, it is read through one range of its levels, and for one of
/// its aspects.
#[test]
fn any_two_units_read_a_texture_through_one_range_and_aspect() {
    let pairs = (0..4).flat_map(|j| (0..j).map(move |i| (i, j)));
    for (i, j) in pairs {
        for mip in [0, 1] {
            let mut b = recorded();
            let (_t, tv) = target(&mut b, Format::Rgba8Unorm);
            let textures: [Texture; 4] =
                from_fn(|_| texture(&mut b, Format::Rgba8Unorm, SIZE, 2, 1, TARGET));
            let views: [TextureView; 4] = from_fn(|n| match n == j {
                true => view(&mut b, &textures[i], Format::Rgba8Unorm, (mip, 1)),
                false => view(&mut b, &textures[n], Format::Rgba8Unorm, (0, 1)),
            });
            let declared: String = (0..4)
                .map(|n| {
                    format!(
                        "@group(0) @binding({}) var t{n}: texture_2d<f32>;\n",
                        32 + n
                    )
                })
                .collect();
            let reads = [0, 1, 2, 3].map(|n| format!("textureLoad(t{n}, vec2<i32>(0), 0)"));
            let source = format!(
                "{COVER}{declared}@fragment fn fs() -> @location(0) vec4<f32> {{ return {}; }}",
                reads.join(" + ")
            );
            let entries = views
                .iter()
                .zip(32..)
                .map(|(v, n)| (n, BindingResource::Texture(v)));
            let set = set(&mut b, entries).expect("create_binding_set");
            let p = made(&mut b, &source, "fs");
            let blocks = blocks(&mut b);
            let layout = layout(&mut b, 8, &[]);
            b.begin_pass(&colour_pass(&tv, None));
            b.draw(&DrawCall {
                bindings: [Some(&set), None, None, None],
                ..triangle(&p, &blocks, &layout)
            });
            match mip {
                0 => assert_eq!(b.status(), DeviceStatus::Ok, "{i} {j}"),
                _ => {
                    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error), "{i} {j}");
                    let why = "through two mip ranges, which needs the absent TEXTURE_VIEWS";
                    assert!(b.last_log().ends_with(why), "{}", b.last_log());
                }
            }
        }
    }
}

/// The last location a layout may name is read as the others are, its bytes put in order as theirs are.
#[test]
fn an_attribute_at_the_last_location_is_read() {
    let source = "
struct Out { @builtin(position) p: vec4<f32>, @location(0) c: vec4<f32> }
@vertex fn vs(@builtin(vertex_index) i: u32, @location(15) c: vec4<f32>) -> Out {
    return Out(vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0), c);
}
@fragment fn fs(v: Out) -> @location(0) vec4<f32> { return v.c; }";
    for (format, want) in [
        (VertexFormat::Unorm8x4, [10, 20, 30, 40]),
        (VertexFormat::Bgra8Unorm, [30, 20, 10, 40]),
    ] {
        let mut b = recorded();
        let (t, tv) = target(&mut b, Format::Rgba8Unorm);
        let bytes = buffer(&mut b, &[10, 20, 30, 40].repeat(3), BufferUsage::VERTEX);
        let p = made(&mut b, source, "fs");
        let blocks = blocks(&mut b);
        let layout = layout(&mut b, 4, &[(15, format)]);
        let bound = [Some(VertexBinding {
            buffer: &bytes,
            offset: 0,
        })];
        b.begin_pass(&colour_pass(&tv, None));
        b.draw(&DrawCall {
            vertex_buffers: &bound,
            ..triangle(&p, &blocks, &layout)
        });
        b.end_pass();
        assert_eq!(texel(&mut b, &t, 0, false, 4), want, "{format:?}");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// A blend block needs what any of its targets needs: a second source by either half's either factor, and, the constant's
/// colour and alpha being WebGL's one factor, not both in one half.
#[test]
fn a_blend_block_needs_what_any_target_needs() {
    let plain = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::Zero,
        op: BlendOp::Add,
    };
    let block = |at: usize, blend| {
        let mut desc = BlendDesc {
            targets: [RenderTargetBlend {
                blend: Some((plain, plain)),
                writes: ColorWrites::all(),
            }; MAX_COLOR_TARGETS],
            same_for_all: false,
            alpha_to_coverage: false,
            logic_op: None,
        };
        desc.targets[at].blend = Some(blend);
        desc
    };
    let second = BlendFactor::Src1;
    let mut b = recorded();
    b.caps.features |= Features::INDEPENDENT_BLEND;
    b.caps.features -= Features::DUAL_SOURCE_BLEND;
    for at in 0..MAX_COLOR_TARGETS {
        let halves = [
            (
                BlendComponent {
                    src: second,
                    ..plain
                },
                plain,
            ),
            (
                BlendComponent {
                    dst: second,
                    ..plain
                },
                plain,
            ),
            (
                plain,
                BlendComponent {
                    src: second,
                    ..plain
                },
            ),
            (
                plain,
                BlendComponent {
                    dst: second,
                    ..plain
                },
            ),
        ];
        for blend in halves {
            let desc = block(at, blend);
            let absent = Some(GpuError::Absent(Features::DUAL_SOURCE_BLEND));
            assert_eq!(b.create_blend(&desc).err(), absent, "target {at}");
            assert!(
                crate::state::GlBlend::new(&desc).second_source,
                "target {at}"
            );
            // The first target's rule is every one's where the block is the same for all.
            let shared = BlendDesc {
                same_for_all: true,
                ..desc
            };
            assert_eq!(b.create_blend(&shared).is_err(), at == 0, "target {at}");
            let reads = crate::state::GlBlend::new(&shared).second_source;
            assert_eq!(reads, at == 0, "target {at}");
        }
        let mixed = BlendComponent {
            src: BlendFactor::Constant,
            dst: BlendFactor::ConstantAlpha,
            ..plain
        };
        let absent = Some(GpuError::Absent(Features::BLEND_CONSTANT_ALPHA));
        let refused = b.create_blend(&block(at, (mixed, plain))).err();
        assert_eq!(refused, absent, "target {at}");
        assert!(b.create_blend(&block(at, (plain, mixed))).is_ok());
    }
}

/// A raster block is refused by all the features it asks for that the back end lacks.
#[test]
fn a_raster_block_is_refused_by_every_feature_it_lacks() {
    let mut b = recorded();
    b.caps.features -= Features::DEPTH_CLAMP | Features::DEPTH_BIAS_CLAMP;
    let desc = RasterDesc {
        fill: FillMode::Solid,
        cull: CullMode::None,
        front: FrontFace::CounterClockwise,
        depth_bias: 0,
        depth_bias_slope: 0,
        depth_bias_clamp: 1.0f32.to_bits(),
        depth_clip: false,
        scissor: false,
        line_width: 2.0f32.to_bits(),
        provoking: ProvokingVertex::Last,
        depth_minus_one: false,
        sample_mask: 1,
    };
    let lacking = Features::DEPTH_CLAMP
        | Features::DEPTH_BIAS_CLAMP
        | Features::WIDE_LINES
        | Features::SAMPLE_MASK;
    assert_eq!(
        b.create_raster(&desc).err(),
        Some(GpuError::Absent(lacking))
    );
}

/// Each stream of a layout keeps its stride within WebGL's, each attribute lies below the last location, and no two lie at
/// one; and no two entries of a set are at one binding.
#[test]
fn each_stream_attribute_and_entry_keeps_the_rules() {
    let mut b = recorded();
    let kept = [3, 0, 2].map(|l| (l, VertexFormat::Float32x2));
    assert!(b.create_vertex_layout(&described(8, &kept)).is_ok());
    for at in 0..3 {
        let mut desc = described(8, &kept);
        if let Some(s) = &mut desc.streams[at] {
            s.stride = 256;
        }
        let past = GpuError::Invalid("webgl: vertex stride above 255");
        assert_eq!(b.create_vertex_layout(&desc).err(), Some(past), "{at}");
        for (location, why) in [
            (16, "an attribute at a location past the limit"),
            (kept[(at + 1) % 3].0, "two attributes at one location"),
        ] {
            let mut desc = described(8, &kept);
            if let Some(a) = &mut desc.attributes[at] {
                a.location = location;
            }
            let refused = b.create_vertex_layout(&desc).err();
            assert_eq!(refused, Some(GpuError::Invalid(why)), "{at}");
        }
    }
    let values = buffer(&mut b, &[0; 16], BufferUsage::UNIFORM);
    for j in 0..4u32 {
        for i in 0..j {
            let entries = (0..4).map(|n| (if n == j { i } else { n }, uniform(&values)));
            let refused = set(&mut b, entries).err();
            let why = GpuError::Invalid("two entries at one binding");
            assert_eq!(refused, Some(why), "{i} {j}");
        }
    }
}

/// Every attachment of a pass is of one size, resolve targets too, whichever differs; and a pass has one.
#[test]
fn a_pass_is_of_one_size() {
    for at in 0..6 {
        let mut b = recorded();
        let side = |n| if n == at { 4 } else { SIZE };
        let samples: [TextureView; 2] = from_fn(|n| {
            let t = texture(
                &mut b,
                Format::Rgba8Unorm,
                side(n),
                1,
                4,
                TextureUsage::RENDER,
            );
            view(&mut b, &t, Format::Rgba8Unorm, (0, 1))
        });
        let resolves: [TextureView; 2] = from_fn(|n| {
            let t = texture(&mut b, Format::Rgba8Unorm, side(2 + n), 1, 1, TARGET);
            view(&mut b, &t, Format::Rgba8Unorm, (0, 1))
        });
        let format = Format::Depth32Float;
        let depth = texture(&mut b, format, side(4), 1, 4, TextureUsage::RENDER);
        let depth = view(&mut b, &depth, format, (0, 1));
        let mut desc = pass(&samples);
        for (c, resolve) in desc.colors.iter_mut().flatten().zip(&resolves) {
            c.load = LoadOp::Clear([0; 4]);
            c.resolve = Some(resolve);
        }
        desc.depth = Some(DepthAttachment {
            view: &depth,
            depth: Some(AspectOps {
                load: LoadOp::Clear(0),
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: None,
        });
        b.begin_pass(&desc);
        if at == 5 {
            b.end_pass();
            assert_eq!(b.status(), DeviceStatus::Ok);
        } else {
            assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error), "{at}");
            let why = "webgl: invalid: a pass whose attachments differ in size";
            assert_eq!(b.last_log(), why, "{at}");
        }
    }
    for (empty, why) in [
        (
            true,
            "webgl: invalid: a pass with no attachment and no `empty`",
        ),
        (false, "webgl: invalid: end_pass without a pass"),
    ] {
        let mut b = recorded();
        match empty {
            true => b.begin_pass(&pass(&[])),
            false => b.end_pass(),
        }
        assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
        assert_eq!(b.last_log(), why);
    }
}

/// Each target of a pass holds what was drawn into it last, through whichever of its two formats: three textures drawn into
/// as sRGB, then loaded as they are and drawn into again, then read.
#[test]
fn each_target_seen_as_another_format_is_one_texture() {
    let mut b = recorded();
    let textures: [Texture; 3] = from_fn(|_| {
        b.create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: SIZE,
            height: SIZE,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TARGET,
            cube: false,
            reinterpret: true,
        })
        .expect("create_texture")
    });
    let seen = |b: &mut Recorded, format| -> [TextureView; 3] {
        from_fn(|n| view(b, &textures[n], format, (0, 1)))
    };
    let srgb = seen(&mut b, Format::Rgba8UnormSrgb);
    let plain = seen(&mut b, Format::Rgba8Unorm);
    let blocks = blocks(&mut b);
    let layout = layout(&mut b, 8, &[]);
    // Writes blue into the left column of each target.
    let source = "
struct Out { @location(0) a: vec4<f32>, @location(1) b: vec4<f32>, @location(2) c: vec4<f32> }
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) - 1.0, f32(i >> 1u) * 8.0 - 1.0, 0.5, 1.0);
}
@fragment fn fs() -> Out {
    let blue = vec4<f32>(0.0, 0.0, 1.0, 1.0);
    return Out(blue, blue, blue);
}";
    let p = made(&mut b, source, "fs");
    let mut clear = pass(&srgb);
    for (n, c) in clear.colors.iter_mut().flatten().enumerate() {
        let of = |at| if n == at { 1.0f32.to_bits() } else { 0 };
        c.load = LoadOp::Clear([of(0), of(1), of(2), 1.0f32.to_bits()]);
    }
    b.begin_pass(&clear);
    b.end_pass();
    b.begin_pass(&pass(&plain));
    b.draw(&triangle(&p, &blocks, &layout));
    b.end_pass();
    for (n, t) in textures.iter().enumerate() {
        let mut held = [0; 16];
        let source = ReadSource::Texture {
            region: region(t, 0),
            extent: WHOLE,
        };
        b.read_back_now(&source, &mut held).expect("read_back_now");
        let kept: [u8; 4] = from_fn(|c| if c == n || c == 3 { 255 } else { 0 });
        let row = [[0, 0, 255, 255], kept].concat();
        assert_eq!(held[..], row.repeat(2), "target {n}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Without masks of their own for each target, a pass takes no target that lacks a channel the others have, whichever it is.
#[test]
fn any_target_lacking_a_channel_needs_independent_masks() {
    for at in 0..4 {
        let mut b = recorded();
        b.caps.features -= Features::INDEPENDENT_BLEND;
        let views: [TextureView; 3] = from_fn(|n| {
            let format = [Format::Rgba8Unorm, Format::Bgrx8Unorm][usize::from(n == at)];
            target(&mut b, format).1
        });
        let mut desc = pass(&views);
        for c in desc.colors.iter_mut().flatten() {
            c.load = LoadOp::Clear([0; 4]);
        }
        b.begin_pass(&desc);
        let refused = b.status() == DeviceStatus::Lost(LossReason::Error);
        assert_eq!(refused, at < 3, "{at}");
    }
}

/// A pass that clears any of its attachments opens the masks the draw before it closed; one that clears none leaves them.
#[test]
fn a_pass_opens_the_masks_for_each_clear() {
    // Three colour targets, then depth and stencil, each cleared alone; then none.
    for cleared in 0..6 {
        let mut b = recorded();
        let targets: [(Texture, TextureView); 3] = from_fn(|_| target(&mut b, Format::Rgba8Unorm));
        let views = targets.each_ref().map(|t| t.1.clone());
        let (ds, dv) = target(&mut b, Format::Depth24PlusStencil8);
        let (_, depth_alone) = target(&mut b, Format::Depth32Float);
        let one = 1.0f32.to_bits();
        let attached = |n: usize, load_depth, load_stencil| DepthAttachment {
            view: if n == 6 { &depth_alone } else { &dv },
            depth: Some(AspectOps {
                load: load_depth,
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: (n != 6).then_some(AspectOps {
                load: load_stencil,
                store: StoreOp::Store,
                read_only: false,
            }),
        };
        let mut first = pass(&views);
        for c in first.colors.iter_mut().flatten() {
            c.load = LoadOp::Clear([0; 4]);
        }
        first.depth = Some(attached(0, LoadOp::Clear(0), LoadOp::Clear(0)));
        // A draw that writes nothing at all.
        let closed = b
            .create_blend(&BlendDesc {
                targets: [RenderTargetBlend {
                    blend: None,
                    writes: ColorWrites::empty(),
                }; MAX_COLOR_TARGETS],
                same_for_all: true,
                alpha_to_coverage: false,
                logic_op: None,
            })
            .expect("create_blend");
        let keep = StencilFace {
            compare: CompareFn::Always,
            fail: StencilOp::Keep,
            depth_fail: StencilOp::Keep,
            pass: StencilOp::Keep,
        };
        let tests = b
            .create_depth_stencil(&DepthStencilDesc {
                depth_compare: Some(CompareFn::Always),
                depth_write: false,
                stencil: Some((keep, keep)),
                stencil_read_mask: [0xff; 2],
                stencil_write_mask: [0; 2],
                depth_bounds: None,
            })
            .expect("create_depth_stencil");
        let (_, _, raster) = blocks(&mut b);
        let blocks = (closed, tests, raster);
        let layout = layout(&mut b, 8, &[]);
        let p = made(&mut b, COVER, "red");
        b.begin_pass(&first);
        b.draw(&triangle(&p, &blocks, &layout));
        b.end_pass();
        let mut second = pass(&views);
        for (n, c) in second.colors.iter_mut().flatten().enumerate() {
            if n == cleared {
                c.load = LoadOp::Clear([one; 4]);
            }
        }
        second.depth = Some(attached(
            cleared,
            if cleared == 3 {
                LoadOp::Clear(one)
            } else {
                LoadOp::Load
            },
            if cleared == 4 {
                LoadOp::Clear(0xff)
            } else {
                LoadOp::Load
            },
        ));
        let calls = calls_of(&mut b, |b| {
            b.begin_pass(&second);
            b.end_pass();
        });
        let masks = ["color_mask(", "depth_mask(", "stencil_mask("].map(|c| count(&calls, c));
        assert_eq!(masks, [usize::from(cleared < 5); 3], "{cleared}: {calls:?}");
        for (n, (t, _)) in targets.iter().enumerate() {
            let want = [[0; 4], [255; 4]][usize::from(n == cleared)];
            assert_eq!(texel(&mut b, t, 0, false, 4), want, "{n} of {cleared}");
        }
        let stencil = texel(&mut b, &ds, 0, true, 1);
        assert_eq!(stencil, [if cleared == 4 { 0xff } else { 0 }], "{cleared}");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// A pass that loads a depth target without stencil, or one of stencil it keeps, opens no mask.
#[test]
fn a_pass_that_loads_opens_no_mask() {
    for format in [Format::Depth32Float, Format::Depth24PlusStencil8] {
        let mut b = recorded();
        let (_, dv) = target(&mut b, format);
        let stencil = format == Format::Depth24PlusStencil8;
        let mut desc = pass(&[]);
        let attached = |load| DepthAttachment {
            view: &dv,
            depth: Some(AspectOps {
                load,
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: stencil.then_some(AspectOps {
                load: LoadOp::Load,
                store: StoreOp::Store,
                read_only: false,
            }),
        };
        desc.depth = Some(attached(LoadOp::Clear(0)));
        b.begin_pass(&desc);
        let (blend, _, raster) = blocks(&mut b);
        let tests = b
            .create_depth_stencil(&DepthStencilDesc {
                depth_compare: Some(CompareFn::Always),
                depth_write: false,
                stencil: None,
                stencil_read_mask: [0xff; 2],
                stencil_write_mask: [0xff; 2],
                depth_bounds: None,
            })
            .expect("create_depth_stencil");
        let blocks = (blend, tests, raster);
        let layout = layout(&mut b, 8, &[]);
        let vs = shader(&mut b, COVER, "vs", ShaderStage::Vertex);
        let p = b
            .create_program(&wcontainers_gpu::shader::Program::Render {
                vertex: &vs,
                fragment: None,
            })
            .expect("create_program");
        b.draw(&triangle(&p, &blocks, &layout));
        b.end_pass();
        desc.depth = Some(attached(LoadOp::Load));
        let calls = calls_of(&mut b, |b| {
            b.begin_pass(&desc);
            b.end_pass();
        });
        assert_eq!(count(&calls, "depth_mask("), 0, "{format:?}: {calls:?}");
        assert_eq!(count(&calls, "color_mask("), 0, "{format:?}: {calls:?}");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// A pass that writes the one aspect its depth target has makes no copy of it for a draw to read.
#[test]
fn a_pass_that_writes_its_depth_makes_no_copy() {
    let mut b = recorded();
    let (_, tv) = target(&mut b, Format::Rgba8Unorm);
    let (_, dv) = target(&mut b, Format::Depth32Float);
    let source = format!(
        "{COVER}@group(0) @binding(32) var t: texture_depth_2d;
@fragment fn fs() -> @location(0) vec4<f32> {{ return vec4<f32>(textureLoad(t, vec2<i32>(0), 0)); }}"
    );
    let p = made(&mut b, &source, "fs");
    let blocks = blocks(&mut b);
    let layout = layout(&mut b, 8, &[]);
    let set = set(&mut b, [(32, BindingResource::Texture(&dv))]).expect("create_binding_set");
    for (read_only, copies) in [(true, 1), (false, 0)] {
        let before = slow(&mut b, SlowPath::UsageScopeCopied);
        let views = [tv.clone()];
        let mut desc = pass(&views);
        desc.depth = Some(DepthAttachment {
            view: &dv,
            depth: Some(AspectOps {
                load: LoadOp::Load,
                store: StoreOp::Store,
                read_only,
            }),
            stencil: None,
        });
        b.begin_pass(&desc);
        b.draw(&DrawCall {
            bindings: [Some(&set), None, None, None],
            ..triangle(&p, &blocks, &layout)
        });
        b.end_pass();
        let made = slow(&mut b, SlowPath::UsageScopeCopied) - before;
        assert_eq!(made, copies, "read only {read_only}");
    }
}

/// A read back of several queries is ready once the last result to come is there, and each answers for its own query; those
/// whose set went first are deleted with it.
#[test]
fn a_read_back_of_queries_waits_for_each_of_them() {
    let mut b = recorded();
    let (_, tv) = target(&mut b, Format::Rgba8Unorm);
    let p = made(&mut b, COVER, "red");
    let blocks = blocks(&mut b);
    let layout = layout(&mut b, 8, &[]);
    let queries = b
        .create_query_set(QueryKind::OcclusionAny, 3)
        .expect("create_query_set");
    let begun = calls_of(&mut b, |b| {
        let mut desc = colour_pass(&tv, None);
        desc.occlusion = Some(&queries);
        b.begin_pass(&desc);
        for n in 0..3 {
            b.begin_query(n);
            if n != 1 {
                b.draw(&triangle(&p, &blocks, &layout));
            }
            b.end_query();
        }
        b.end_pass();
    });
    let names: Vec<u32> = begun
        .iter()
        .filter_map(|c| c.strip_prefix("begin_query(")?.strip_suffix(')'))
        .map(|c| {
            c.split(", ")
                .last()
                .and_then(|n| n.parse().ok())
                .expect("a name")
        })
        .collect();
    assert_eq!(names.len(), 3, "{begun:?}");
    let back = b.read_queries(&queries, 0, 3).expect("read_queries");
    b.destroy(Object::QuerySet(queries));
    b.submit();
    b.wait_read(&back);
    for &name in &names {
        b.gl.unanswered.set(Some(name));
        assert_eq!(b.read_state(&back), ReadState::Pending, "{name}");
    }
    b.gl.unanswered.set(None);
    assert_eq!(b.read_state(&back), ReadState::Ready);
    // A browser's wait reads the result of each, once.
    let queries: Vec<_> = names.iter().map(|&name| Some(Rc::new(name))).collect();
    let calls = calls_of(&mut b, |b| crate::read_results(b, &queries));
    for name in &names {
        let read = format!("get_query_objectuiv({name}, {})", gles::QUERY_RESULT);
        assert_eq!(count(&calls, &read), 1, "{calls:?}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
    let mut got = [7; 24];
    let calls = calls_of(&mut b, |b| b.finish_read(back, &mut got));
    let passed: Vec<bool> = got
        .as_chunks::<8>()
        .0
        .iter()
        .map(|q| *q != [0; 8])
        .collect();
    assert_eq!(passed, [true, false, true]);
    assert_eq!(count(&calls, "delete_queries("), 3, "{calls:?}");
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A result that is not there once it has been read, first, middle or last of those read, loses the device, which says that
/// the host gives no turn.
#[test]
fn a_result_no_turn_brings_loses_the_device() {
    let mut b = recorded();
    let (_t, tv) = target(&mut b, Format::Rgba8Unorm);
    let set = b
        .create_query_set(QueryKind::OcclusionAny, 3)
        .expect("create_query_set");
    let mut desc = colour_pass(&tv, None);
    desc.occlusion = Some(&set);
    b.begin_pass(&desc);
    for n in 0..3 {
        b.begin_query(n);
        b.end_query();
    }
    b.end_pass();
    let back = b.read_queries(&set, 0, 3).expect("read_queries");
    b.submit();
    b.wait_read(&back);
    let held = crate::held(&b.objects.readbacks, back.0).expect("not finished");
    let queries = held.borrow().queries.clone();
    assert_eq!(queries.iter().flatten().count(), 3);
    for query in queries.iter().flatten() {
        b.gl.unanswered.set(Some(**query));
        crate::read_results(&mut b, &queries);
        assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
        assert_eq!(
            b.last_log(),
            "webgl: a query's result waits for a turn of the browser, which this host does not give"
        );
        b.lost = None;
        b.gl.unanswered.set(None);
        crate::read_results(&mut b, &queries);
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// The indices a front keeps on the host lie at a multiple of their own size in the buffer they are put in, whatever was
/// put there before: 32-bit ones after one of a byte, as WebGL requires of a draw's offset.
#[test]
fn indices_of_each_size_lie_at_a_multiple_of_it() {
    let mut b = recorded();
    let (t, tv) = target(&mut b, Format::Rgba8Unorm);
    let p = made(&mut b, COVER, "red");
    let blocks = blocks(&mut b);
    let layout = layout(&mut b, 8, &[]);
    for (format, size) in [
        (IndexFormat::U8, 1),
        (IndexFormat::U16, 2),
        (IndexFormat::U8, 1),
        (IndexFormat::U32, 4),
    ] {
        let indices: Vec<u8> = [0u32, 1, 2]
            .iter()
            .flat_map(|i| i.to_le_bytes()[..size].to_vec())
            .collect();
        b.begin_pass(&colour_pass(&tv, None));
        let calls = calls_of(&mut b, |b| {
            b.draw_fan_or_loop(
                &triangle(&p, &blocks, &layout),
                FanOrLoop::TriangleFan,
                IndexSource::Guest {
                    indices: &indices,
                    format,
                    base_vertex: 0,
                },
                ProvokingVertex::First,
                0,
                1,
            )
            .expect("draw_fan_or_loop");
        });
        b.end_pass();
        let drawn: Vec<usize> = calls
            .iter()
            .filter(|c| c.starts_with("draw_elements"))
            .map(|c| {
                let given: Vec<&str> = c.trim_end_matches(')').split(", ").collect();
                given[3].parse().expect("an offset")
            })
            .collect();
        assert_eq!(drawn.len(), 1, "{calls:?}");
        assert_eq!(drawn[0] % size, 0, "{format:?} at {}", drawn[0]);
        assert_eq!(
            texel(&mut b, &t, 0, false, 4),
            [255, 0, 0, 255],
            "{format:?}"
        );
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Each target of a capture is one made for it, at a multiple of four and with room for every vertex, whichever it is; each
/// takes its own output, to its last byte, on both sides of a buffer of indices too; and none stays bound.
#[test]
fn each_target_of_a_capture_keeps_the_rules_and_takes_its_output() {
    let source = "
struct Out { @builtin(position) p: vec4<f32>, @location(0) a: vec4<f32>, @location(1) b: vec4<f32> }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
    return Out(vec4<f32>(0.0), vec4<f32>(f32(i) + 1.0), vec4<f32>(f32(i) + 11.0));
}";
    let mut b = recorded();
    let vs = shader(&mut b, source, "vs", ShaderStage::Vertex);
    let p = b
        .create_program(&wcontainers_gpu::shader::Program::Render {
            vertex: &vs,
            fragment: None,
        })
        .expect("create_program");
    let blocks = blocks(&mut b);
    let layout = layout(&mut b, 8, &[]);
    let usage = BufferUsage::CAPTURE | BufferUsage::COPY_SRC | BufferUsage::INDEX;
    let targets: [Buffer; 2] = from_fn(|_| buffer(&mut b, &[0; 64], usage));
    let other = buffer(&mut b, &[0; 64], BufferUsage::VERTEX);
    for at in 0..2 {
        for (buffer, offset, size) in [
            (&other, 0, 48),
            (&targets[at], 2, 48),
            (&targets[at], 0, 44),
            (&targets[at], 32, 48),
        ] {
            let given: [BufferRange<&Buffer>; 2] = from_fn(|n| match n == at {
                true => BufferRange {
                    buffer,
                    offset,
                    size,
                },
                false => BufferRange {
                    buffer: &targets[n],
                    offset: 0,
                    size: 48,
                },
            });
            let refused = b.capture_vertices(&triangle(&p, &blocks, &layout), &given, false);
            assert!(
                matches!(refused, Err(GpuError::Invalid(_))),
                "{at}: {refused:?}"
            );
        }
    }
    let given: [BufferRange<&Buffer>; 2] = from_fn(|n| BufferRange {
        buffer: &targets[n],
        offset: 16,
        size: 48,
    });
    let calls = calls_of(&mut b, |b| {
        b.capture_vertices(&triangle(&p, &blocks, &layout), &given, false)
            .expect("capture_vertices");
    });
    let unbound = |n| {
        format!(
            "bind_buffer_base({}, {n}, 0)",
            gles::TRANSFORM_FEEDBACK_BUFFER
        )
    };
    for (n, target) in targets.iter().enumerate() {
        assert_eq!(count(&calls, &unbound(n)), 1, "{n}: {calls:?}");
        // Up to its last byte the host knows nothing of what the capture wrote.
        for (range, may_hold) in [(16..17, true), (40..41, true), (63..64, true)] {
            let held = target.0;
            let held = b.objects.buffers.get(&held).expect("a buffer").clone();
            let known = held.maxima.borrow().may_hold(IndexFormat::U8, range);
            assert_eq!(known, may_hold, "{n}");
        }
        for turn in ["as captured", "copied from its indices"] {
            let mut held = [0; 64];
            let indices = buffer(&mut b, &[0; 64], BufferUsage::INDEX | BufferUsage::COPY_SRC);
            let from = match turn {
                "as captured" => target,
                _ => {
                    b.copy_buffer(target, 0, &indices, 0, 64);
                    &indices
                }
            };
            let source = ReadSource::Buffer {
                buffer: from,
                offset: 0,
                size: 64,
            };
            b.read_back_now(&source, &mut held).expect("read_back_now");
            let want: Vec<f32> = (0..12).map(|i| (i / 4 + 1 + 10 * n) as f32).collect();
            assert_eq!(held[..16], [0; 16], "{n} {turn}");
            assert_eq!(held[16..], floats(&want), "{n} {turn}");
        }
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Each target of a capture is made whole before it, so what a copy left on one side of it stays.
#[test]
fn each_target_of_a_capture_keeps_the_bytes_around_its_output() {
    let source = "
struct Out { @builtin(position) p: vec4<f32>, @location(0) a: vec4<f32>, @location(1) b: vec4<f32> }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
    return Out(vec4<f32>(0.0), vec4<f32>(1.0), vec4<f32>(2.0));
}";
    let mut b = recorded();
    let vs = shader(&mut b, source, "vs", ShaderStage::Vertex);
    let p = b
        .create_program(&wcontainers_gpu::shader::Program::Render {
            vertex: &vs,
            fragment: None,
        })
        .expect("create_program");
    let blocks = blocks(&mut b);
    let layout = layout(&mut b, 8, &[]);
    let usage = BufferUsage::CAPTURE | BufferUsage::COPY_SRC | BufferUsage::INDEX;
    let targets: [Buffer; 2] = from_fn(|_| buffer(&mut b, &[0; 64], usage));
    let indices = BufferUsage::INDEX | BufferUsage::COPY_SRC;
    let from = buffer(&mut b, &[7; 64], indices);
    for t in &targets {
        b.copy_buffer(&from, 0, t, 0, 64);
    }
    assert_eq!(b.stale_buffers, 2);
    let given: [BufferRange<&Buffer>; 2] = from_fn(|n| BufferRange {
        buffer: &targets[n],
        offset: 0,
        size: 48,
    });
    b.capture_vertices(&triangle(&p, &blocks, &layout), &given, false)
        .expect("capture_vertices");
    for (n, t) in targets.iter().enumerate() {
        let mut held = [0; 64];
        let source = ReadSource::Buffer {
            buffer: t,
            offset: 0,
            size: 64,
        };
        b.read_back_now(&source, &mut held).expect("read_back_now");
        assert_eq!(held[..48], floats(&[n as f32 + 1.0; 12]), "{n}");
        assert_eq!(held[48..], [7; 16], "{n}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Each target of a pass is resolved into its own texture when the pass ends.
#[test]
fn each_target_is_resolved_into_its_own_texture() {
    let mut b = recorded();
    let samples: [TextureView; 3] = from_fn(|_| {
        let t = texture(&mut b, Format::Rgba8Unorm, SIZE, 1, 4, TextureUsage::RENDER);
        view(&mut b, &t, Format::Rgba8Unorm, (0, 1))
    });
    let resolved: [(Texture, TextureView); 3] = from_fn(|_| target(&mut b, Format::Rgba8Unorm));
    let mut desc = pass(&samples);
    for (n, c) in desc.colors.iter_mut().flatten().enumerate() {
        c.load = LoadOp::Clear([((n + 1) as f32 * 0.2).to_bits(); 4]);
        c.resolve = Some(&resolved[n].1);
    }
    b.begin_pass(&desc);
    b.end_pass();
    for (n, (t, _)) in resolved.iter().enumerate() {
        assert_eq!(
            texel(&mut b, t, 0, false, 4),
            [51 * (n as u8 + 1); 4],
            "{n}"
        );
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Texels copied into blocks take as many blocks as there are texels: two by two texels of 16 bytes fill a texture of two by
/// two blocks, eight texels a side, and reach past the end of one of four a side.
#[test]
fn texels_copied_into_blocks_count_blocks() {
    for (side, inside) in [(8, true), (4, false)] {
        let mut b = recorded();
        let from = texture(&mut b, Format::Rgba32Uint, SIZE, 1, 1, TARGET);
        let blocks = TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::SAMPLE;
        let to = texture(&mut b, Format::Bc7RgbaUnorm, side, 1, 1, blocks);
        let bytes: Vec<u8> = (0..64).map(|n| n + 1).collect();
        b.write_texture(&region(&from, 0), WHOLE, &bytes, 32, 2, WriteMode::Ordered);
        b.copy_texture(&region(&from, 0), &region(&to, 0), WHOLE);
        if !inside {
            assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
            continue;
        }
        let mut held = [0; 64];
        let source = ReadSource::Texture {
            region: region(&to, 0),
            extent: Extent {
                width: 8,
                height: 8,
                depth_or_layers: 1,
            },
        };
        b.read_back_now(&source, &mut held).expect("read_back_now");
        assert_eq!(held[..], bytes[..]);
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// Of the bytes a copy of texels writes into a buffer of indices, the host knows none, to the last.
#[test]
fn texels_copied_into_indices_are_unknown_to_the_last_byte() {
    let mut b = recorded();
    let from = texture(&mut b, Format::Rgba8Unorm, SIZE, 1, 1, TARGET);
    b.write_texture(
        &region(&from, 0),
        WHOLE,
        &[0xff; 16],
        8,
        2,
        WriteMode::Ordered,
    );
    let usage = BufferUsage::INDEX | BufferUsage::VERTEX;
    let to = buffer(&mut b, &[0; 272], usage);
    b.copy_texture_to_buffer(
        &region(&from, 0),
        &CopyBufferTexture {
            buffer: &to,
            offset: 4,
            row_pitch: 256,
            rows_per_layer: 2,
        },
        WHOLE,
    );
    let held = b.objects.buffers.get(&to.0).expect("a buffer").clone();
    let known = |at: u64| !held.maxima.borrow().may_hold(IndexFormat::U8, at..at + 1);
    assert_eq!(
        [3, 4, 11, 260, 267, 268].map(known),
        [true, false, false, false, false, true]
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A format the context gives no use is refused, whichever it is, and the others are made.
#[test]
fn each_format_of_no_use_is_refused() {
    let formats = [Format::R8Unorm, Format::Rgba8Unorm, Format::Rgba32Float];
    for lacking in formats {
        let mut b = recorded();
        b.caps.formats.uses[lacking as usize] = FormatUse::empty();
        for format in formats {
            let made = b.create_texture(&TextureDesc {
                dimension: TextureDimension::D2,
                format,
                width: 1,
                height: 1,
                depth_or_layers: 1,
                mip_levels: 1,
                samples: 1,
                usage: TextureUsage::COPY_DST,
                cube: false,
                reinterpret: false,
            });
            let none = GpuError::Invalid("webgl: the format has no capabilities here");
            let want = (format == lacking).then_some(none);
            assert_eq!(made.err(), want, "{format:?} without {lacking:?}");
        }
    }
}

/// A texture's framebuffers go with it, at whichever point it is; the framebuffer drawn into last stays bound where it is
/// another's, however many there are.
#[test]
fn a_texture_takes_its_framebuffers_with_it_at_any_point() {
    for point in 0..3 {
        let mut b = recorded();
        let targets: [(Texture, TextureView); 3] = from_fn(|_| target(&mut b, Format::Rgba8Unorm));
        let views = targets.each_ref().map(|t| t.1.clone());
        b.begin_pass(&pass(&views));
        b.end_pass();
        let gone = calls_of(&mut b, |b| {
            b.destroy(Object::Texture(targets[point].0.clone()))
        });
        assert_eq!(count(&gone, "delete_framebuffers("), 1, "{point}: {gone:?}");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
    for last in 0..4 {
        let mut b = recorded();
        let targets: [(Texture, TextureView); 5] = from_fn(|_| target(&mut b, Format::Rgba8Unorm));
        for (_, v) in &targets {
            b.begin_pass(&colour_pass(v, None));
            b.end_pass();
        }
        let again = |b: &mut Recorded| {
            calls_of(b, |b| {
                b.begin_pass(&colour_pass(&targets[last].1, None));
                b.end_pass();
            })
        };
        again(&mut b);
        // Read from too, so that the framebuffer is bound for reading.
        texel(&mut b, &targets[last].0, 0, false, 4);
        again(&mut b);
        let (draw, read) = (b.applied.draw_framebuffer, b.applied.read_framebuffer);
        assert!(draw.is_some() && read.is_some());
        b.destroy(Object::Texture(targets[4].0.clone()));
        assert_eq!(b.applied.draw_framebuffer, draw, "{last}");
        assert_eq!(b.applied.read_framebuffer, read, "{last}");
        let next = again(&mut b);
        assert_eq!(count(&next, "bind_framebuffer("), 0, "{last}: {next:?}");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// Compressed textures are GL's where it has every one of the four extensions of their formats, not where it lacks any.
#[test]
fn block_compression_needs_each_of_its_extensions() {
    let b = recorded();
    let four = [
        "WEBGL_compressed_texture_s3tc",
        "WEBGL_compressed_texture_s3tc_srgb",
        "EXT_texture_compression_rgtc",
        "EXT_texture_compression_bptc",
    ];
    for without in 0..5 {
        let names = four.iter().enumerate().filter(|(n, _)| *n != without);
        let names = names.map(|(_, name)| *name).collect();
        let caps = crate::caps::caps(&b.gl, 2, &names, "");
        let has = caps.features.contains(Features::BLOCK_COMPRESSION);
        assert_eq!(has, without == 4, "{names:?}");
    }
}

/// A format GL stores no samples for takes one and is resolved into none, and the others take theirs.
#[test]
fn each_format_has_its_own_sample_counts() {
    let b = recorded();
    let formats = [
        (Format::R8Unorm, gles::R8),
        (Format::Rgba8Unorm, gles::RGBA8),
        (Format::Rgba16Float, gles::RGBA16F),
    ];
    for (one, internal) in formats {
        b.gl.one_sample.set(Some(internal));
        let caps = crate::caps::caps(&b.gl, 2, &b.extensions, "");
        for (format, _) in formats {
            let several = caps.formats.takes_samples(format, 4);
            let resolved = caps.formats.uses[format as usize].contains(FormatUse::RESOLVE);
            assert_eq!(
                (several, resolved),
                (format != one, format != one),
                "{format:?} {one:?}"
            );
        }
    }
    // The kinds of numbers a format holds, which its name tells.
    for format in (0..FORMAT_COUNT).map(crate::caps::format_at) {
        let name = format!("{format:?}");
        let blocks = FORMAT_FACTS[format as usize].block.0 > 1;
        let float =
            name.ends_with("Float") && !name.starts_with("Depth") && !name.starts_with("Rg11");
        let float = float && !name.starts_with("Rgb9") && !blocks;
        assert_eq!(crate::format::float_bits(format), float, "{name}");
        // GL ES 3.0 has the 8-bit ones; no 16-bit one is a colour format without its extension.
        let signed = name.ends_with("Snorm") && !blocks;
        assert_eq!(crate::format::signed_normalised(format), signed, "{name}");
    }
}

/// The GL buffers a buffer of the interface has by what it is made for: one for indices, one for everything else, both for
/// both, and GL's none (0) where it has not that one.
#[test]
fn a_buffer_is_named_by_what_it_holds() {
    let mut b = recorded();
    let (index, vertex) = (BufferUsage::INDEX, BufferUsage::VERTEX);
    for (usage, has) in [
        (index, [false, true]),
        (vertex, [true, false]),
        (index | vertex, [true, true]),
    ] {
        let calls = calls_of(&mut b, |b| {
            let made = b
                .create_buffer(&BufferDesc {
                    size: 16,
                    usage,
                    intent: MapIntent::Rarely,
                })
                .expect("create_buffer");
            let held = b.objects.buffers.get(&made.0).expect("a buffer").clone();
            let names = [held.data_name(), held.index_name()];
            assert_eq!(names.map(|n| n != 0), has, "{usage:?}");
            assert!(names[0] != names[1]);
        });
        let made = has.iter().filter(|h| **h).count();
        assert_eq!(count(&calls, "gen_buffers("), made, "{usage:?}: {calls:?}");
    }
}

/// Where GL has no memory for an object a pass needs, the device is lost for that and nothing panics: the framebuffer of a
/// pass of targets, and each of the two objects of a pass without any. Without a vertex array of its own it draws by GL's.
#[test]
fn without_memory_for_an_object_the_device_is_lost_for_it() {
    let empty = |b: &mut Recorded| {
        b.begin_pass(&PassDesc {
            empty: Some(EmptyPass {
                width: 2,
                height: 2,
                samples: 1,
            }),
            ..pass(&[])
        });
    };
    let out = DeviceStatus::Lost(LossReason::OutOfMemory);
    let mut b = recorded();
    let (_t, tv) = target(&mut b, Format::Rgba8Unorm);
    b.gl.none_of.set(Some("framebuffers"));
    b.begin_pass(&colour_pass(&tv, None));
    assert_eq!(b.status(), out);
    assert!(b.framebuffers.is_empty());
    b.end_pass();
    for kind in ["framebuffers", "renderbuffers"] {
        let mut b = recorded();
        b.gl.none_of.set(Some(kind));
        empty(&mut b);
        assert_eq!(b.status(), out, "{kind}");
        assert!(b.empty_passes.is_empty(), "{kind}");
    }
    // A framebuffer GL has but does not draw into.
    let mut b = recorded();
    b.gl.incomplete.set(true);
    empty(&mut b);
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));

    let library = crate::platform::library(None).expect("the system's EGL library");
    let (gl, held) =
        crate::platform::context::<_, Context>(library).expect("an OpenGL ES 3.0 context");
    let gl = calls::Recorded::new(gl);
    gl.none_of.set(Some("vertex_arrays"));
    let mut b = Gl::new(gl, crate::UNUSABLE_UNIFORM_BLOCKS, &[]);
    b.held = Some(held);
    b.gl.redundant.borrow_mut().clear();
    let (t, tv) = target(&mut b, Format::Rgba8Unorm);
    let p = made(&mut b, COVER, "red");
    let blocks = blocks(&mut b);
    let layout = layout(&mut b, 8, &[]);
    b.begin_pass(&colour_pass(&tv, None));
    b.draw(&triangle(&p, &blocks, &layout));
    b.end_pass();
    assert_eq!(texel(&mut b, &t, 0, false, 4), [255, 0, 0, 255]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A colour format is no pass's depth attachment, whatever aspects the pass names.
#[test]
fn a_colour_format_is_no_depth_attachment() {
    for (depth, stencil) in [(false, false), (true, false), (true, true)] {
        let mut b = recorded();
        let (_t, view) = target(&mut b, Format::Rgba8Unorm);
        let mut desc = pass(&[]);
        desc.depth = Some(DepthAttachment {
            view: &view,
            depth: depth.then_some(AspectOps {
                load: LoadOp::Load,
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: stencil.then_some(AspectOps {
                load: LoadOp::Load,
                store: StoreOp::Store,
                read_only: false,
            }),
        });
        b.begin_pass(&desc);
        assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
        let why = "webgl: invalid: a colour format as a pass's depth attachment";
        assert_eq!(b.last_log(), why, "{depth} {stencil}");
    }
}

/// A texture read by its depth on a later unit, then by its stencil on the first, is read by its depth again on the later
/// one, though that unit holds the same view as before and the first another texture.
#[test]
fn a_later_unit_takes_its_views_aspect_back() {
    let mut b = recorded();
    b.extensions.insert("WEBGL_stencil_texturing");
    let format = Format::Depth32FloatStencil8;
    let ds = texture(&mut b, format, SIZE, 1, 1, TARGET);
    let [depth, stencil] = [false, true].map(|stencil| {
        b.create_view(
            &ds,
            &TextureViewDesc {
                format,
                dimension: ViewDimension::D2,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil,
            },
        )
        .expect("create_view")
    });
    let mut clear = pass(&[]);
    clear.depth = Some(DepthAttachment {
        view: &depth,
        depth: Some(AspectOps {
            load: LoadOp::Clear(0.4f32.to_bits()),
            store: StoreOp::Store,
            read_only: false,
        }),
        stencil: Some(AspectOps {
            load: LoadOp::Clear(51),
            store: StoreOp::Store,
            read_only: false,
        }),
    });
    b.begin_pass(&clear);
    b.end_pass();
    let (plain, plain_view) = target(&mut b, Format::Rgba8Unorm);
    b.write_texture(
        &region(&plain, 0),
        WHOLE,
        &[204; 16],
        8,
        2,
        WriteMode::Ordered,
    );
    let source = format!(
        "{COVER}
@group(0) @binding(32) var a: texture_2d<f32>;
@group(0) @binding(33) var d: texture_depth_2d;
@group(0) @binding(34) var s: texture_2d<u32>;
@fragment fn by_depth() -> @location(0) vec4<f32> {{
    let p = vec2<i32>(0);
    return vec4<f32>(textureLoad(a, p, 0).x, textureLoad(d, p, 0), 0.0, 1.0);
}}
@fragment fn by_stencil() -> @location(0) vec4<f32> {{
    return vec4<f32>(0.0, 0.0, f32(textureLoad(s, vec2<i32>(0), 0).x) / 255.0, 1.0);
}}"
    );
    let programs = ["by_depth", "by_stencil"].map(|entry| made(&mut b, &source, entry));
    let entries = [(32, &plain_view), (33, &depth), (34, &stencil)]
        .map(|(n, v)| (n, BindingResource::Texture(v)));
    let set = set(&mut b, entries).expect("create_binding_set");
    let blocks = blocks(&mut b);
    let layout = layout(&mut b, 8, &[]);
    let (t, tv) = target(&mut b, Format::Rgba8Unorm);
    for turn in 0..3 {
        for (p, want) in programs.iter().zip([[204, 102, 0, 255], [0, 0, 51, 255]]) {
            b.begin_pass(&colour_pass(&tv, None));
            b.draw(&DrawCall {
                bindings: [Some(&set), None, None, None],
                ..triangle(p, &blocks, &layout)
            });
            b.end_pass();
            assert_eq!(texel(&mut b, &t, 0, false, 4), want, "turn {turn}");
        }
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A copy keeps every bit of the texels it moves, between two textures of one format and into the format's twin, and
/// `copyTexSubImage`, which may take a float through arithmetic and turns a texel into the other format's value (OpenGL ES
/// 3.0, section 3.8.5), is given only two textures of one format that holds no float and that GL draws into or reads.
#[test]
fn copies_keep_every_bit_and_give_gl_only_what_it_copies() {
    let twins = [
        (Format::Rgba8Unorm, Format::Rgba8Uint),
        (Format::Rgba8Uint, Format::Rgba8Unorm),
        (Format::Rgba8Unorm, Format::Rgba8UnormSrgb),
        (Format::R32Float, Format::R32Uint),
        (Format::R32Uint, Format::R32Float),
    ];
    let alike = (0..FORMAT_COUNT)
        .map(crate::caps::format_at)
        .map(|f| (f, f));
    let (mut given, mut compared) = (0, 0);
    for blits in [true, false] {
        for (from, to) in alike.clone().chain(twins) {
            let mut b = recorded();
            b.float_blits &= blits;
            let all = b.caps().formats.uses;
            let uses = |f: Format| all[f as usize];
            let facts = &FORMAT_FACTS[from as usize];
            let copied = !uses(from).is_empty() && !uses(to).is_empty();
            if !copied || facts.depth_stencil || facts.block.0 > 1 {
                continue;
            }
            let attachable =
                uses(from).contains(FormatUse::RENDER) || uses(from).contains(FormatUse::COPY_OUT);
            let size = facts.block.2 as usize;
            let usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::SAMPLE;
            let [src, dst] = [from, to].map(|f| texture(&mut b, f, SIZE, 1, 1, usage));
            // Bits that are a denormal, a payload or a value in every format of floats.
            let bytes: Vec<u8> = (0..4 * size).map(|n| [1, 0, 0x81, 0x7f][n % 4]).collect();
            let bytes = match crate::host::kept(from) || crate::format::float_bits(from) {
                true => bytes,
                false => bytes.iter().map(|b| b & 0x7f).collect(),
            };
            b.write_texture(
                &region(&src, 0),
                WHOLE,
                &bytes,
                2 * size as u32,
                2,
                WriteMode::Ordered,
            );
            let calls = calls_of(&mut b, |b| {
                b.copy_texture(&region(&src, 0), &region(&dst, 0), WHOLE);
            });
            let made = count(&calls, "copy_tex_sub_image");
            given += made;
            let fits = from == to && attachable && !crate::format::float_bits(from);
            assert!(made == 0 || fits, "{from:?} into {to:?}: {calls:?}");
            if uses(from).contains(FormatUse::COPY_OUT) && uses(to).contains(FormatUse::COPY_OUT) {
                let held = [&src, &dst].map(|t| {
                    let mut held = vec![0; 4 * size];
                    let source = ReadSource::Texture {
                        region: region(t, 0),
                        extent: WHOLE,
                    };
                    b.read_back_now(&source, &mut held).expect("read_back_now");
                    held
                });
                assert_eq!(held[0], held[1], "{from:?} into {to:?}");
                compared += 1;
            }
            assert_eq!(b.status(), DeviceStatus::Ok, "{from:?} into {to:?}");
        }
    }
    assert!(
        given > 0 && compared > 40,
        "{given} given, {compared} compared"
    );
}

/// Each of a viewport's four numbers is a whole one, as the front draws any other in its program.
#[test]
fn each_number_of_a_viewport_is_whole() {
    for at in 0..5 {
        let mut b = recorded();
        assert!(!b.caps().features.contains(Features::FRACTIONAL_VIEWPORT));
        let (_t, tv) = target(&mut b, Format::Rgba8Unorm);
        let p = made(&mut b, COVER, "red");
        let blocks = blocks(&mut b);
        let layout = layout(&mut b, 8, &[]);
        let mut numbers = [0.0f32, 0.0, 1.0, 1.0];
        if let Some(n) = numbers.get_mut(at) {
            *n += 0.5;
        }
        let [x, y, width, height] = numbers.map(f32::to_bits);
        let viewports = [Viewport {
            x,
            y,
            width,
            height,
            ..VIEWPORT[0]
        }];
        b.begin_pass(&colour_pass(&tv, None));
        b.draw(&DrawCall {
            viewports: &viewports,
            ..triangle(&p, &blocks, &layout)
        });
        let refused = b.status() == DeviceStatus::Lost(LossReason::Error);
        assert_eq!(refused, at < 4, "{at}");
        let why = "without FRACTIONAL_VIEWPORT";
        assert_eq!(b.last_log().ends_with(why), at < 4, "{}", b.last_log());
    }
}

/// A pass that loads its colour targets and has no other opens no mask; and with a set its queries go, each once.
#[test]
fn a_pass_of_colours_alone_opens_no_mask_and_a_set_takes_its_queries() {
    let mut b = recorded();
    let (_t, tv) = target(&mut b, Format::Rgba8Unorm);
    let p = made(&mut b, COVER, "red");
    let (_, tests, raster) = blocks(&mut b);
    let closed = b
        .create_blend(&BlendDesc {
            targets: [RenderTargetBlend {
                blend: None,
                writes: ColorWrites::empty(),
            }; MAX_COLOR_TARGETS],
            same_for_all: true,
            alpha_to_coverage: false,
            logic_op: None,
        })
        .expect("create_blend");
    let blocks = (closed, tests, raster);
    let layout = layout(&mut b, 8, &[]);
    let queries = b
        .create_query_set(QueryKind::OcclusionAny, 4)
        .expect("create_query_set");
    let mut first = colour_pass(&tv, None);
    first.occlusion = Some(&queries);
    b.begin_pass(&first);
    for n in 0..3 {
        b.begin_query(n);
        b.draw(&triangle(&p, &blocks, &layout));
        b.end_query();
    }
    b.end_pass();
    let views = [tv.clone()];
    let calls = calls_of(&mut b, |b| {
        b.begin_pass(&pass(&views));
        b.end_pass();
    });
    assert_eq!(count(&calls, "color_mask("), 0, "{calls:?}");
    let gone = calls_of(&mut b, |b| b.destroy(Object::QuerySet(queries)));
    assert_eq!(count(&gone, "delete_queries("), 3, "{gone:?}");
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A program reads each of its locations from a stream a buffer is bound to: a draw that gives it none for one of them, no
/// buffer or no attribute, is refused, whichever of two it is, and one that lacks what the program does not read is not.
#[test]
fn a_draw_without_a_stream_its_program_reads_is_refused() {
    const SUM: &str = "
@vertex fn vs(@location(0) p: vec2<f32>, @location(1) by: vec2<f32>) -> @builtin(position) vec4<f32> {
    return vec4<f32>(p + by, 0.0, 1.0);
}
@fragment fn red() -> @location(0) vec4<f32> { return vec4<f32>(1.0, 0.0, 0.0, 1.0); }
";
    let first = SUM
        .replace("p + by", "p * 2.0")
        .replace(", @location(1) by: vec2<f32>", "");
    let second = SUM
        .replace("p + by", "by * 2.0")
        .replace("@location(0) p: vec2<f32>, ", "");
    let whole = [Some(0), Some(1)];
    // The locations the layout has, the streams bound, and whether the draw is made.
    for (source, locations, bound, made_of) in [
        (SUM, whole, [true, true], true),
        (SUM, whole, [false, true], false),
        (SUM, whole, [true, false], false),
        (SUM, whole, [false, false], false),
        (SUM, [Some(0), None], [true, true], false),
        (SUM, [None, Some(1)], [true, true], false),
        (&first, whole, [true, false], true),
        (&first, whole, [false, true], false),
        (&first, [Some(0), None], [true, false], true),
        (&second, whole, [false, true], true),
        (&second, whole, [true, false], false),
        (&second, [None, Some(1)], [false, true], true),
    ] {
        let mut b = recorded();
        let (t, tv) = target(&mut b, Format::Rgba8Unorm);
        let p = made(&mut b, source, "red");
        let blocks = blocks(&mut b);
        let mut desc = described(
            8,
            &[(0, VertexFormat::Float32x2), (1, VertexFormat::Float32x2)],
        );
        for (n, location) in locations.iter().enumerate() {
            if location.is_none() {
                desc.attributes[n] = None;
            }
        }
        let layout = b.create_vertex_layout(&desc).expect("create_vertex_layout");
        let half = floats(&COVERING.map(|v| v / 2.0));
        let half = buffer(&mut b, &half, BufferUsage::VERTEX);
        let streams = bound.map(|bound| {
            bound.then_some(VertexBinding {
                buffer: &half,
                offset: 0,
            })
        });
        let mut pass = colour_pass(&tv, None);
        if let Some(a) = &mut pass.colors[0] {
            a.load = LoadOp::Clear([0; 4]);
        }
        b.begin_pass(&pass);
        b.draw(&DrawCall {
            vertex_buffers: &streams,
            ..triangle(&p, &blocks, &layout)
        });
        let what = format!("{source}: {locations:?} {bound:?}");
        if made_of {
            b.end_pass();
            assert_eq!(texel(&mut b, &t, 0, false, 4), [255, 0, 0, 255], "{what}");
            assert_eq!(b.status(), DeviceStatus::Ok, "{what}");
        } else {
            let status = b.status();
            assert_eq!(status, DeviceStatus::Lost(LossReason::Error), "{what}");
            let why = "a program reading a location no stream with a buffer gives";
            assert!(b.last_log().contains(why), "{what}: {}", b.last_log());
        }
    }
}

/// A draw whose program reads a set it was not given, or a binding its set does not hold, loses the device by a name that
/// says which, whichever of two sets of two it is.
#[test]
fn a_draw_without_one_of_its_sets_is_refused_by_name() {
    const READS: &str = "
@group(0) @binding(0) var<uniform> a: vec4<f32>;
@group(0) @binding(3) var<uniform> b: vec4<f32>;
@group(2) @binding(1) var<uniform> c: vec4<f32>;
@group(2) @binding(2) var<uniform> d: vec4<f32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> { return a + b + c + d; }
";
    let held: [&[u32]; 2] = [&[0, 3], &[1, 2]];
    // What each of the two sets is given, and the binding not found.
    let cases: [(Option<&[u32]>, Option<&[u32]>, Option<(u32, u32)>); 7] = [
        (Some(held[0]), Some(held[1]), None),
        (None, Some(held[1]), Some((0, 0))),
        (Some(held[0]), None, Some((2, 1))),
        (Some(&[0]), Some(held[1]), Some((0, 3))),
        (Some(&[3]), Some(held[1]), Some((0, 0))),
        (Some(held[0]), Some(&[1]), Some((2, 2))),
        (Some(held[0]), Some(&[2]), Some((2, 1))),
    ];
    for (first, second, missing) in cases {
        let mut b = recorded();
        let (t, tv) = target(&mut b, Format::Rgba8Unorm);
        let p = made(&mut b, READS, "fs");
        let blocks = blocks(&mut b);
        let layout = layout(&mut b, 8, &[]);
        let quarter = buffer(&mut b, &floats(&[0.25; 4]), BufferUsage::UNIFORM);
        let sets = [first, second].map(|given| {
            given.map(|bindings| {
                let entries: Vec<_> = bindings
                    .iter()
                    .map(|&binding| BindingEntry {
                        binding,
                        stages: StageSet::FRAGMENT,
                        resource: BindingResource::UniformBuffer(BufferRange {
                            buffer: &quarter,
                            offset: 0,
                            size: 16,
                        }),
                    })
                    .collect();
                b.create_binding_set(&entries).expect("create_binding_set")
            })
        });
        let mut pass = colour_pass(&tv, None);
        if let Some(a) = &mut pass.colors[0] {
            a.load = LoadOp::Clear([0; 4]);
        }
        b.begin_pass(&pass);
        b.draw(&DrawCall {
            bindings: [sets[0].as_ref(), None, sets[1].as_ref(), None],
            ..triangle(&p, &blocks, &layout)
        });
        let Some((set, binding)) = missing else {
            b.end_pass();
            assert_eq!(texel(&mut b, &t, 0, false, 4), [255; 4]);
            assert_eq!(b.status(), DeviceStatus::Ok);
            continue;
        };
        assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error));
        let named = format!("no fitting resource at set {set} binding {binding},");
        assert!(b.last_log().contains(&named), "{named}: {}", b.last_log());
    }
}

/// A draw has one scissor at the most and one viewport: with more, or with no viewport, the device is lost by the name of what there
/// is too much or too little of, and nothing is drawn.
#[test]
fn a_draw_of_two_scissors_or_viewports_is_refused() {
    let one = ScissorRect {
        x: 0,
        y: 0,
        width: 1,
        height: 1,
    };
    let other = ScissorRect { x: 1, y: 1, ..one };
    let two = [VIEWPORT[0]; 2];
    let cases: [(&[ScissorRect], &[Viewport], Option<&str>); 6] = [
        (&[], &VIEWPORT, None),
        (&[one], &VIEWPORT, None),
        (&[one, other], &VIEWPORT, Some("2 scissors in one draw")),
        (&[one, one, one], &VIEWPORT, Some("3 scissors in one draw")),
        (&[], &two, Some("2 viewports in one draw")),
        (&[], &[], Some("0 viewports in one draw")),
    ];
    for (scissors, viewports, refused) in cases {
        let mut b = recorded();
        let (_t, tv) = target(&mut b, Format::Rgba8Unorm);
        let p = made(&mut b, COVER, "red");
        let blocks = blocks(&mut b);
        let layout = layout(&mut b, 8, &[]);
        b.begin_pass(&colour_pass(&tv, None));
        let calls = calls_of(&mut b, |b| {
            b.draw(&DrawCall {
                scissors,
                viewports,
                ..triangle(&p, &blocks, &layout)
            });
        });
        let drawn = count(&calls, "draw_");
        let status = b.status();
        match refused {
            None => assert_eq!((status, drawn), (DeviceStatus::Ok, 1)),
            Some(why) => {
                assert_eq!(status, DeviceStatus::Lost(LossReason::Error), "{why}");
                assert!(b.last_log().contains(why), "{why}: {}", b.last_log());
                assert_eq!(drawn, 0, "{why}");
            }
        }
    }
}

/// A uniform block is bound where GL binds one, at a place blocks start and up to its buffer's last byte, and refused as it is given
/// everywhere else, whatever is amiss alone.
#[test]
fn a_uniform_block_is_bound_only_where_gl_binds_one() {
    let mut b = recorded();
    let align = u64::from(b.caps().limits.min_uniform_offset_alignment);
    let size = 4 * align;
    let desc = BufferDesc {
        size,
        usage: BufferUsage::UNIFORM | BufferUsage::COPY_DST,
        intent: MapIntent::Rarely,
    };
    let held = b.create_buffer(&desc).unwrap();
    for (what, offset, bytes, bound) in [
        ("the first bytes", 0, 16, true),
        ("a later place", align, 16, true),
        ("up to the end", align, size - align, true),
        ("the whole", 0, size, true),
        ("no bytes", align, 0, false),
        ("a byte past the end", align, size - align + 1, false),
        ("from the end", size, 16, false),
        ("past every number", align, u64::MAX, false),
        ("at no place for one", align / 2, 16, false),
    ] {
        let made = b.create_binding_set(&[BindingEntry {
            binding: 0,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::UniformBuffer(BufferRange {
                buffer: &held,
                offset,
                size: bytes,
            }),
        }]);
        let refused = matches!(made, Err(GpuError::Invalid(_)));
        assert_eq!((made.is_ok(), refused), (bound, !bound), "{what}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}
