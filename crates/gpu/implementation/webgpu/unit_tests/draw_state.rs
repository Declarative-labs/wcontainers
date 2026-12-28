//! A draw's state as the interface states it.
//!
//! A draw's state as the interface states it: what it refuses, the scissor only where the raster
//! block turns it on, the blend constant of each draw, indirect arguments at their offset, and a
//! set read by two programs whose layouts differ.
//!
//! Pictures are stated from additive blending into an `rgba8unorm` target of 4 by 4 texels: each
//! triangle covering it adds 16 to each channel, so a texel holds 16 times the triangles drawn
//! over it.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::writes::device;
use super::{CHANNELS, TARGET_SIDE, draw};

use wcontainers_gpu::{
    Gpu,
    draw::{
        ColorAttachment, DrawCall, DrawRange, IndexBinding, LoadOp, PassDesc, ScissorRect, StoreOp,
        Viewport,
    },
    error::{DeviceStatus, LossReason},
    format::Format,
    resource::{
        BindingEntry, BindingResource, BufferUsage, Extent, Origin, ReadSource, TextureRegion,
        TextureUsage, WriteMode,
    },
    shader::{Program, ShaderStage, StageSet},
    state::{BlendComponent, BlendFactor, BlendOp, IndexFormat, Topology},
};
use wcontainers_gpu_webgpu::WebGpu;

type B = WebGpu;

/// What one triangle adds to each channel, in 255ths.
const ADDS: u8 = 16;

/// A triangle covering the target whatever vertex of it comes first, adding [`ADDS`].
const ADDING_WGSL: &str = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let corner = i % 3u;
    let p = vec2f(f32((corner << 1u) & 2u), f32(corner & 2u));
    return vec4f(p * 4.0 - 1.0, 0.0, 1.0);
}
@fragment fn ps() -> @location(0) vec4f {
    return vec4f(16.0 / 255.0);
}
";

/// Every channel one, for a blend that scales it by the blend constant.
const ONES_WGSL: &str = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 4.0 - 1.0, 0.0, 1.0);
}
@fragment fn ps() -> @location(0) vec4f {
    return vec4f(1.0);
}
";

/// The blocks a draw names and the target it draws into.
struct Rig {
    target: <B as Gpu>::Texture,
    view: <B as Gpu>::TextureView,
    program: <B as Gpu>::Program,
    blend: <B as Gpu>::Blend,
    depth_stencil: <B as Gpu>::DepthStencil,
    raster: <B as Gpu>::Raster,
    layout: <B as Gpu>::VertexLayout,
}

/// A blend adding `src` times the colour to `dst` times the target, colour and alpha alike.
fn blend_of(b: &mut B, src: BlendFactor, dst: BlendFactor) -> <B as Gpu>::Blend {
    let mut desc = draw::opaque();
    let c = BlendComponent {
        src,
        dst,
        op: BlendOp::Add,
    };
    desc.targets[0].blend = Some((c, c));
    b.create_blend(&desc).unwrap()
}

fn rig(b: &mut B, source: &str, scissor: bool) -> Rig {
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let (target, view) =
        draw::texture_2d(b, Format::Rgba8Unorm, TARGET_SIDE, TARGET_SIDE, usage).unwrap();
    let mut raster = draw::solid();
    raster.scissor = scissor;
    Rig {
        target,
        view,
        program: draw::program(b, source).unwrap(),
        blend: blend_of(b, BlendFactor::One, BlendFactor::One),
        depth_stencil: b.create_depth_stencil(&draw::no_depth()).unwrap(),
        raster: b.create_raster(&raster).unwrap(),
        layout: b.create_vertex_layout(&draw::layout(&[], &[])).unwrap(),
    }
}

/// A call of `rig`'s blocks drawing one triangle, with nothing else set.
fn call<'a>(r: &'a Rig) -> DrawCall<'a, B> {
    DrawCall {
        program: &r.program,
        blend: &r.blend,
        depth_stencil: &r.depth_stencil,
        raster: &r.raster,
        vertex_layout: &r.layout,
        bindings: [None; 4],
        vertex_buffers: &[],
        index: None,
        topology: Topology::TriangleList,
        restart: false,
        viewports: &[],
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

fn begin(b: &mut B, r: &Rig) {
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &r.view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear([0; 4]),
        store: StoreOp::Store,
    });
    b.begin_pass(&pass);
}

/// The target's texels, RGBA bytes, rows packed.
fn texels(b: &mut B, r: &Rig) -> Vec<[u8; 4]> {
    let source = ReadSource::Texture {
        region: TextureRegion {
            texture: &r.target,
            mip: 0,
            layer: 0,
            origin: Origin::default(),
            stencil: false,
        },
        extent: Extent {
            width: TARGET_SIDE,
            height: TARGET_SIDE,
            depth_or_layers: 1,
        },
    };
    let rb = b.read_back(&source).unwrap();
    b.submit();
    b.wait_read(&rb);
    let mut bytes = vec![0; (TARGET_SIDE * TARGET_SIDE * 4) as usize];
    b.finish_read(rb, &mut bytes);
    bytes.as_chunks::<4>().0.to_vec()
}

/// Draws past their limits fail the device; at the limits they are taken.
///
/// Draws with too many immediates, viewports, scissors or stencil references fail the device; at
/// the limits they are taken.
///
/// Immediates: as many bytes as `immediate_bytes` are taken, 4 more refused. One viewport and one
/// scissor are taken; two viewports with one scissor, or one viewport with two scissors, refused.
/// Stencil references differing between the faces are refused.
#[test]
fn draws_past_their_limits_fail_the_device() {
    let refused = DeviceStatus::Lost(LossReason::Error);
    let whole = Viewport {
        x: 0,
        y: 0,
        width: 4.0f32.to_bits(),
        height: 4.0f32.to_bits(),
        min_depth: 0,
        max_depth: 1.0f32.to_bits(),
    };
    let all = ScissorRect {
        x: 0,
        y: 0,
        width: TARGET_SIDE,
        height: TARGET_SIDE,
    };
    let limit = device().caps().limits.immediate_bytes as usize;
    let at_limit = vec![0u8; limit];
    let past = vec![0u8; limit + 4];
    let cases: [(&str, &[u8], &[Viewport], &[ScissorRect], [u8; 2], bool); 6] = [
        (
            "immediates at the limit",
            &at_limit,
            &[whole],
            &[all],
            [0, 0],
            true,
        ),
        ("immediates past the limit", &past, &[], &[], [0, 0], false),
        ("two viewports", &[], &[whole, whole], &[all], [0, 0], false),
        ("two scissors", &[], &[whole], &[all, all], [0, 0], false),
        ("one reference a face", &[], &[], &[], [1, 1], true),
        ("two references", &[], &[], &[], [1, 2], false),
    ];
    for (what, immediates, viewports, scissors, stencil_reference, taken) in cases {
        let mut b = device();
        let r = rig(&mut b, ADDING_WGSL, true);
        begin(&mut b, &r);
        b.draw(&DrawCall {
            immediates,
            viewports,
            scissors,
            stencil_reference,
            ..call(&r)
        });
        b.end_pass();
        b.submit();
        let want = if taken { DeviceStatus::Ok } else { refused };
        assert_eq!(b.status(), want, "{what}");
    }
}

/// A draw's programs read the immediates it set, whether they declare one word or as many as the device takes: the four
/// channels of texel `i` are the words from `4 i`, zero where there is none.
#[test]
fn a_draw_hands_its_programs_every_immediate_word() {
    for (n, ty, word) in super::immediate_types(&device()) {
        let mut b = device();
        let mut r = rig(&mut b, ADDING_WGSL, false);
        let text = format!(
            "var<immediate> value: {ty};
             @vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {{
                 return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
             }}
             @fragment fn ps(@builtin(position) p: vec4f) -> @location(0) vec4f {{
                 var words: array<u32, {CHANNELS}>;
                 {}
                 let i = 4u * (u32(p.y) * {TARGET_SIDE}u + u32(p.x));
                 return vec4f(vec4u(words[i], words[i + 1u], words[i + 2u], words[i + 3u])) / 255.0;
             }}",
            (0..n)
                .map(|i| format!("words[{i}] = {};", word(i)))
                .collect::<String>()
        );
        let [vertex, fragment] = [
            ("vs", ShaderStage::Vertex, 1),
            ("ps", ShaderStage::Fragment, 2),
        ]
        .map(|(entry, stage, key)| super::with_immediates(&mut b, &text, entry, stage, key));
        r.program = b
            .create_program(&Program::Render {
                vertex: &vertex,
                fragment: Some(&fragment),
            })
            .unwrap();
        let immediates = super::immediates_of(n);
        begin(&mut b, &r);
        b.draw(&DrawCall {
            immediates: &immediates,
            ..call(&r)
        });
        b.end_pass();
        let want: Vec<u8> = (1..=n as u8).chain([0; CHANNELS]).take(CHANNELS).collect();
        assert_eq!(texels(&mut b, &r).concat(), want, "{ty}");
        assert_eq!(b.status(), DeviceStatus::Ok, "{ty}");
    }
}

/// A scissor rectangle cuts a draw only where the raster block turns scissoring on.
///
/// A 1 by 2 rectangle at (2, 1): with scissoring on, only texels (2, 1) and (2, 2) are drawn;
/// off, the whole target is.
#[test]
fn the_scissor_cuts_only_where_the_raster_turns_it_on() {
    for on in [true, false] {
        let mut b = device();
        let r = rig(&mut b, ADDING_WGSL, on);
        let rect = ScissorRect {
            x: 2,
            y: 1,
            width: 1,
            height: 2,
        };
        begin(&mut b, &r);
        b.draw(&DrawCall {
            scissors: &[rect],
            ..call(&r)
        });
        b.end_pass();
        let got = texels(&mut b, &r);
        let want: Vec<[u8; 4]> = (0..TARGET_SIDE * TARGET_SIDE)
            .map(|i| {
                let (x, y) = (i % TARGET_SIDE, i / TARGET_SIDE);
                let inside = x == 2 && (1..3).contains(&y);
                [if inside || !on { ADDS } else { 0 }; 4]
            })
            .collect();
        assert_eq!(got, want, "scissoring {on}");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// Each draw blends with its own blend constant.
///
/// The colour one times the constant, over zero: three draws in one pass with the constants
/// (0.25, 0.5, 0.75, 1), the same again, then (1, 0.5, 0, 0.25), each into a target of its own
/// part: the first and second texel rows, then the third and fourth, by scissor.
#[test]
fn each_draw_blends_with_its_own_constant() {
    let mut b = device();
    let mut r = rig(&mut b, ONES_WGSL, true);
    r.blend = blend_of(&mut b, BlendFactor::Constant, BlendFactor::Zero);
    let first = [0.25f32, 0.5, 0.75, 1.0];
    let second = [1.0f32, 0.5, 0.0, 0.25];
    let rows = |y| ScissorRect {
        x: 0,
        y,
        width: TARGET_SIDE,
        height: 1,
    };
    begin(&mut b, &r);
    for (y, constant) in [(0, first), (1, first), (2, second), (3, second)] {
        b.draw(&DrawCall {
            scissors: &[rows(y)],
            blend_constant: constant.map(f32::to_bits),
            ..call(&r)
        });
    }
    b.end_pass();
    let got = texels(&mut b, &r);
    let byte = |c: [f32; 4]| c.map(|v| (v * 255.0).round() as u8);
    let want: Vec<[u8; 4]> = (0..TARGET_SIDE * TARGET_SIDE)
        .map(|i| byte(if i / TARGET_SIDE < 2 { first } else { second }))
        .collect();
    assert_eq!(got, want);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A draw reads indirect arguments at their offset in the buffer.
///
/// Words before the arguments ask for 3 triangles, the arguments for 2 (indirect) or for 1
/// triangle in each of 2 instances (indexed indirect, base vertex 3): the target holds two
/// triangles' sum, never three.
#[test]
fn indirect_arguments_are_read_at_their_offset() {
    let mut b = device();
    let r = rig(&mut b, ADDING_WGSL, true);
    let usage = BufferUsage::INDIRECT;
    // Indirect: 4 words of 9 vertices, then 6 vertices, 1 instance, from 0.
    let words: Vec<u32> = vec![9, 1, 0, 0, 6, 1, 0, 0];
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let args = draw::buffer(&mut b, &bytes, usage).unwrap();
    // Indexed indirect: 4 words of 9 indices, then 3 indices, 2 instances, from 0, base vertex 3.
    let words: Vec<u32> = vec![9, 1, 0, 0, 3, 2, 0, 3, 0];
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let indexed_args = draw::buffer(&mut b, &bytes, usage).unwrap();
    let indices: Vec<u8> = [0u16, 1, 2, 3, 4, 5, 6, 7, 8, 0]
        .iter()
        .flat_map(|i| i.to_le_bytes())
        .collect();
    let index = draw::buffer(&mut b, &indices, BufferUsage::INDEX).unwrap();
    for (what, range, indexed) in [
        (
            "indirect",
            DrawRange::Indirect {
                args: &args,
                offset: 16,
            },
            false,
        ),
        (
            "indexed indirect",
            DrawRange::IndexedIndirect {
                args: &indexed_args,
                offset: 16,
            },
            true,
        ),
    ] {
        begin(&mut b, &r);
        b.draw(&DrawCall {
            range,
            index: indexed.then_some(IndexBinding {
                buffer: &index,
                offset: 0,
                format: IndexFormat::U16,
            }),
            ..call(&r)
        });
        b.end_pass();
        let got = texels(&mut b, &r);
        assert_eq!(
            got,
            vec![[2 * ADDS; 4]; (TARGET_SIDE * TARGET_SIDE) as usize],
            "{what}"
        );
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// One set read by two programs whose layouts of it differ binds a group of each layout.
///
/// The set holds a red texel at binding 32 and a green one at binding 33; the first program reads
/// binding 32 and the second binding 33. Drawn one after the other over the target in one pass,
/// then again, the target holds the last one's green, and the set holds two bind groups.
#[test]
fn one_set_read_by_two_layouts_binds_a_group_of_each() {
    let mut b = device();
    let reading = |binding: u32| {
        format!(
            "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {{
    let p = vec2f(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4f(p * 4.0 - 1.0, 0.0, 1.0);
}}
@group(1) @binding({binding}) var t: texture_2d<f32>;
@fragment fn ps() -> @location(0) vec4f {{
    return textureLoad(t, vec2i(0, 0), 0);
}}
"
        )
    };
    let r = rig(&mut b, &reading(32), true);
    let mut r = Rig {
        blend: b.create_blend(&draw::opaque()).unwrap(),
        ..r
    };
    let second = draw::program(&mut b, &reading(33)).unwrap();
    let texel = |b: &mut B, rgba: [u8; 4]| {
        let usage = TextureUsage::SAMPLE | TextureUsage::COPY_DST;
        let (t, v) = draw::texture_2d(b, Format::Rgba8Unorm, 1, 1, usage).unwrap();
        let region = TextureRegion {
            texture: &t,
            mip: 0,
            layer: 0,
            origin: Origin::default(),
            stencil: false,
        };
        let one = Extent {
            width: 1,
            height: 1,
            depth_or_layers: 1,
        };
        b.write_texture(&region, one, &rgba, 4, 1, WriteMode::Ordered);
        (t, v)
    };
    let (_, red_view) = texel(&mut b, [255, 0, 0, 255]);
    let (_, green_view) = texel(&mut b, [0, 255, 0, 255]);
    let set = b
        .create_binding_set(&[
            BindingEntry {
                binding: 32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&red_view),
            },
            BindingEntry {
                binding: 33,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&green_view),
            },
        ])
        .unwrap();
    let first = std::mem::replace(&mut r.program, second);
    begin(&mut b, &r);
    for _ in 0..2 {
        for program in [&first, &r.program] {
            b.draw(&DrawCall {
                program,
                bindings: [None, Some(&set), None, None],
                ..call(&r)
            });
        }
    }
    b.end_pass();
    let got = texels(&mut b, &r);
    assert_eq!(
        got,
        vec![[0, 255, 0, 255]; (TARGET_SIDE * TARGET_SIDE) as usize]
    );
    assert_eq!(
        b.objects.sets[&set.0].0.group_count(),
        2,
        "a group a layout"
    );
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Draws alike but for their topology are each drawn as theirs, lines among them.
#[test]
fn draws_of_lines_are_none_of_another_topology() {
    let b = device();
    wcontainers_gpu_conformance::draws_alike_but_for_their_topology_are_each_drawn_as_theirs_with_lines(b);
}
