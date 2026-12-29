//! For unit tests: what holds for the first two of a thing holds for the third (levels, layers, faces, outputs, targets, entries), and
//! what is kept of the last of it is of that one, not of the first: states, framebuffers and ranges that take turns.

use crate::kept::{
    COVERING, blocks, buffer, colour_pass, count, floats, program, recorded, shader, texel,
    texture, view,
};
use crate::outcomes::{read_now, region_at};
use crate::several::{layout, made, pass, sampler, set, target, triangle, uniform};
use crate::{Buffer, Gl, calls};
use core::array::from_fn;
use wcontainers_gpu::{
    ClearValue, Gpu, MAX_COLOR_TARGETS, Object,
    caps::*,
    draw::*,
    error::{DeviceStatus, GpuError},
    format::*,
    resource::*,
    shader::ShaderStage,
    state::*,
};
use wcontainers_opengl_es::constants as gles;

type Recorded = Gl<calls::Recorded<wcontainers_opengl_es_direct::OpenGlEsContext>>;

const MOVED: TextureUsage = TextureUsage::COPY_SRC
    .union(TextureUsage::COPY_DST)
    .union(TextureUsage::SAMPLE);

/// What a texture of the tests below is: its shape, its layers or slices, and whether it is a cube.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    Array,
    Cube,
    Volume,
}

/// The side of the largest level; there are three.
const SIDE: u32 = 32;
const DEEP: u32 = 6;

fn shaped(b: &mut Recorded, shape: Shape, format: Format) -> crate::Texture {
    b.create_texture(&TextureDesc {
        dimension: match shape {
            Shape::Volume => TextureDimension::D3,
            _ => TextureDimension::D2,
        },
        format,
        width: SIDE,
        height: SIDE,
        depth_or_layers: if shape == Shape::Volume { SIDE } else { DEEP },
        mip_levels: 3,
        samples: 1,
        usage: MOVED,
        cube: shape == Shape::Cube,
        reinterpret: false,
    })
    .expect("create_texture")
}

/// The bytes of block (`x`, `y`) of layer `z`, of `size` bytes: no two alike.
fn block(size: usize, x: u32, y: u32, z: u32) -> Vec<u8> {
    // A float's bits stay under those of an infinity.
    let own = [x as u8, y as u8, z as u8 + 1, 0x40];
    own.into_iter().cycle().take(size).collect()
}

/// Regions of the third level are copied between layers of every shape, from corner to corner, through each route a copy takes: between
/// textures of one format and of two, and from a buffer, by three layers at once, beside which nothing changes.
#[test]
fn three_layers_of_a_third_level_are_copied_at_once() {
    use Format as F;
    let formats = [
        (F::Rgba8Unorm, F::Rgba8Unorm),
        (F::Rgba8Unorm, F::Rgba8Uint),
        (F::R32Float, F::R32Uint),
        (F::Rgba32Float, F::Rgba32Uint),
        (F::Rgba8Snorm, F::Rgba8Snorm),
        (F::Bc1RgbaUnorm, F::Bc1RgbaUnorm),
    ];
    let mip = 2;
    for shape in [Shape::Array, Shape::Cube, Shape::Volume] {
        for (from, to) in formats {
            let mut b = recorded();
            let what = format!("{shape:?} of {from:?} into {to:?}");
            let (side, _, bytes) = FORMAT_FACTS[from as usize].block;
            let texels = if side == 1 { 1 } else { 4 };
            // Blocks a side of the level, and those copied: a corner's from the other corner.
            let blocks_a_side = (SIDE >> mip) / texels;
            let part = (blocks_a_side - 1).max(1);
            let (at, onto) = (blocks_a_side - part, 0);
            let deep = if shape == Shape::Volume {
                SIDE >> mip
            } else {
                DEEP
            };
            let (first, second) = (deep - 3, 0);
            let [src, dst] = [from, to].map(|format| shaped(&mut b, shape, format));
            let whole = Extent {
                width: SIDE >> mip,
                height: SIDE >> mip,
                depth_or_layers: deep,
            };
            let row = blocks_a_side * bytes;
            let cells = |of: &dyn Fn(u32, u32, u32) -> Vec<u8>| -> Vec<u8> {
                let rows = (0..deep).flat_map(|z| (0..blocks_a_side).map(move |y| (y, z)));
                rows.flat_map(|(y, z)| (0..blocks_a_side).flat_map(move |x| of(x, y, z)))
                    .collect()
            };
            let given = cells(&|x, y, z| block(bytes as usize, x, y, z));
            let before = cells(&|_, _, _| vec![0; bytes as usize]);
            let place = |texture, x: u32, y: u32, z: u32| TextureRegion {
                texture,
                mip,
                layer: z,
                origin: Origin {
                    x: x * texels,
                    y: y * texels,
                    z,
                },
                stencil: false,
            };
            for (texture, held) in [(&src, &given), (&dst, &before)] {
                let write = WriteMode::Ordered;
                b.write_texture(
                    &place(texture, 0, 0, 0),
                    whole,
                    held,
                    row,
                    blocks_a_side,
                    write,
                );
            }
            let copied = Extent {
                width: part * texels,
                height: part * texels,
                depth_or_layers: 3,
            };
            b.copy_texture(
                &place(&src, at, at, first),
                &place(&dst, onto, onto, second),
                copied,
            );
            let want = cells(&|x, y, z| match x < part && y < part && z < 3 {
                true => block(bytes as usize, x + at, y + at, z + first),
                false => vec![0; bytes as usize],
            });
            let got = read_now(&mut b, place(&dst, 0, 0, 0), whole, want.len());
            assert!(got == want, "{what}: {got:?}, not {want:?}");
            // The same from a buffer, onto the last layers.
            let bytes_of = buffer(&mut b, &given, BufferUsage::COPY_SRC);
            let from_buffer = CopyBufferTexture {
                buffer: &bytes_of,
                offset: 0,
                row_pitch: row,
                rows_per_layer: blocks_a_side,
            };
            let three = Extent {
                depth_or_layers: 3,
                ..whole
            };
            b.copy_buffer_to_texture(&from_buffer, &place(&dst, 0, 0, deep - 3), three);
            let from = (deep - 3) as usize * (row * blocks_a_side) as usize;
            let got = read_now(
                &mut b,
                place(&dst, 0, 0, deep - 3),
                three,
                want.len() - from,
            );
            let want = &given[..given.len() - from];
            assert!(got == want, "{what}, from a buffer: {got:?}, not {want:?}");
            assert_eq!(b.status(), DeviceStatus::Ok, "{what}");
        }
    }
}

/// Part of three layers is copied beside itself into three layers of which one is among those read, and so are slices of a volume, by
/// copies of unlike sizes one after another: each arrives as it was.
#[test]
fn layers_are_copied_beside_themselves() {
    for shape in [Shape::Array, Shape::Volume] {
        let mut b = recorded();
        let t = shaped(&mut b, shape, Format::Rgba8Unorm);
        let deep = if shape == Shape::Volume { SIDE } else { DEEP };
        let whole = Extent {
            width: SIDE,
            height: SIDE,
            depth_or_layers: deep,
        };
        let texel = |x: u32, y: u32, z: u32| block(4, x, y, z);
        let all =
            (0..deep).flat_map(|z| (0..SIDE).flat_map(move |y| (0..SIDE).map(move |x| (x, y, z))));
        let mut held: Vec<Vec<u8>> = all.map(|(x, y, z)| texel(x, y, z)).collect();
        let at = |x: u32, y: u32, z: u32| ((z * SIDE + y) * SIDE + x) as usize;
        let write = WriteMode::Ordered;
        b.write_texture(
            &place(&t, 0, 0),
            whole,
            &held.concat(),
            4 * SIDE,
            SIDE,
            write,
        );
        // A single texel first, so that a later copy needs more room than the one before it.
        for (from, to, layers, side) in [
            (0u32, 1u32, 1u32, 1u32),
            (0, 2, 3, 5),
            (3, 1, 3, 8),
            (2, 2, 3, 3),
        ] {
            let extent = Extent {
                width: side,
                height: side,
                depth_or_layers: layers,
            };
            b.copy_texture(&place(&t, 0, from), &place(&t, 8, to), extent);
            let before = held.clone();
            for (n, y, x) in
                (0..layers).flat_map(|n| (0..side * side).map(move |k| (n, k / side, k % side)))
            {
                held[at(8 + x, 8 + y, to + n)].clone_from(&before[at(x, y, from + n)]);
            }
            let got = read_now(&mut b, place(&t, 0, 0), whole, 4 * held.len());
            assert!(
                got == held.concat(),
                "{shape:?}: {layers} of {side} from {from} to {to}"
            );
        }
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// The part of `texture` from (`at`, `at`) of layer or slice `z` on.
fn place(texture: &crate::Texture, at: u32, z: u32) -> TextureRegion<'_, Recorded> {
    TextureRegion {
        texture,
        mip: 0,
        layer: z,
        origin: Origin { x: at, y: at, z },
        stencil: false,
    }
}

const PICTURES: &str = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0);
}
@fragment fn red() -> @location(0) vec4<f32> { return vec4<f32>(1.0, 0.0, 0.0, 1.0); }
@fragment fn green() -> @location(0) vec4<f32> { return vec4<f32>(0.0, 1.0, 0.0, 1.0); }
@fragment fn white() -> @location(0) vec4<f32> { return vec4<f32>(1.0); }";

/// Programs, blend blocks and stencil references that take turns are each what GL draws by then: one drawn by before the last as well.
#[test]
fn states_that_take_turns_are_each_set_again() {
    let mut b = recorded();
    let (t, tv) = target(&mut b, Format::Rgba8Unorm);
    let format = Format::Depth24PlusStencil8;
    let deep = texture(&mut b, format, 2, 1, 1, TextureUsage::RENDER);
    let dv = view(&mut b, &deep, format, (0, 1));
    let blocks = blocks(&mut b);
    let layout = layout(&mut b, 8, &[]);
    let programs = ["red", "green", "white"].map(|name| made(&mut b, PICTURES, name));
    let colours = [[255, 0, 0, 255], [0, 255, 0, 255], [255u8; 4]];
    let of = |b: &mut Recorded, writes| {
        b.create_blend(&BlendDesc {
            targets: [RenderTargetBlend {
                blend: None,
                writes,
            }; MAX_COLOR_TARGETS],
            same_for_all: true,
            alpha_to_coverage: false,
            logic_op: None,
        })
        .expect("create_blend")
    };
    let blends = [of(&mut b, ColorWrites::all()), of(&mut b, ColorWrites::R)];
    let face = StencilFace {
        compare: CompareFn::Equal,
        fail: StencilOp::Keep,
        depth_fail: StencilOp::Keep,
        pass: StencilOp::Keep,
    };
    let equal = b
        .create_depth_stencil(&DepthStencilDesc {
            depth_compare: None,
            depth_write: false,
            stencil: Some((face, face)),
            stencil_read_mask: [0xff; 2],
            stencil_write_mask: [0xff; 2],
            depth_bounds: None,
        })
        .expect("create_depth_stencil");
    let mut pass = colour_pass(&tv, None);
    // The stencil holds 5.
    pass.depth = Some(DepthAttachment {
        view: &dv,
        depth: Some(AspectOps {
            load: LoadOp::Clear(1.0f32.to_bits()),
            store: StoreOp::Store,
            read_only: false,
        }),
        stencil: Some(AspectOps {
            load: LoadOp::Clear(5),
            store: StoreOp::Store,
            read_only: false,
        }),
    });
    b.begin_pass(&pass);
    b.end_pass();
    if let Some(colour) = &mut pass.colors[0] {
        colour.load = LoadOp::Load;
    }
    if let Some(depth) = &mut pass.depth {
        (depth.depth, depth.stencil) = (
            Some(AspectOps {
                load: LoadOp::Load,
                store: StoreOp::Store,
                read_only: false,
            }),
            Some(AspectOps {
                load: LoadOp::Load,
                store: StoreOp::Store,
                read_only: false,
            }),
        );
    }
    // What the target holds, as each draw leaves it: nothing between two of them sets GL's state.
    let mut held = [0, 0, 0, 255u8];
    let steps = [
        (0, 0, 5),
        (1, 0, 5),
        (0, 0, 5),
        (2, 0, 4),
        (1, 0, 5),
        (2, 1, 5),
        (1, 0, 5),
        (0, 1, 6),
        (0, 0, 5),
        (1, 1, 5),
        (2, 0, 5),
        (0, 1, 4),
        (1, 0, 5),
    ];
    for (n, (program, blend, reference)) in steps.into_iter().enumerate() {
        b.begin_pass(&pass);
        b.draw(&DrawCall {
            blend: &blends[blend],
            depth_stencil: &equal,
            stencil_reference: [reference; 2],
            ..triangle(&programs[program], &blocks, &layout)
        });
        b.end_pass();
        if reference == 5 {
            match blend {
                0 => held = colours[program],
                _ => held[0] = colours[program][0],
            }
        }
        let got = texel(&mut b, &t, 0, false, 4);
        assert_eq!(got, held, "step {n}: {program}, {blend}, {reference}");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// Passes that take turns each draw into their own targets, those that are resolved at their end and those of none.
#[test]
fn passes_that_take_turns_each_draw_into_their_own() {
    let mut b = recorded();
    let format = Format::Rgba8Unorm;
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    let [one, two] = [(); 2].map(|()| {
        let samples = texture(&mut b, format, 2, 1, 4, TextureUsage::RENDER);
        let single = texture(&mut b, format, 2, 1, 1, usage);
        let views = [&samples, &single].map(|t| view(&mut b, t, format, (0, 1)));
        (single, views)
    });
    let blocks = blocks(&mut b);
    let layout = layout(&mut b, 8, &[]);
    let [red, green] = ["red", "green"].map(|name| made(&mut b, PICTURES, name));
    // Each resolved pass keeps its samples; the one after the next draws nothing but resolves them again.
    for (own, program, want) in [
        (&one, Some(&red), [255, 0, 0, 255]),
        (&two, Some(&green), [0, 255, 0, 255]),
        (&one, None, [255, 0, 0, 255]),
        (&two, None, [0, 255, 0, 255]),
        (&one, Some(&green), [0, 255, 0, 255]),
    ] {
        let mut pass = colour_pass(&own.1[0], Some(&own.1[1]));
        if let Some(c) = &mut pass.colors[0] {
            c.load = LoadOp::Load;
            c.store = StoreOp::Store;
        }
        b.begin_pass(&pass);
        if let Some(program) = program {
            b.draw(&triangle(program, &blocks, &layout));
        }
        b.end_pass();
        assert_eq!(texel(&mut b, &own.0, 0, false, 4), want);
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
    // Passes of none are as large as they say: the last texel of the larger is seen, and is no texel of the smaller.
    let seen = b
        .create_query_set(QueryKind::OcclusionAny, 1)
        .expect("create_query_set");
    for (size, want) in [(2u32, 0u64), (4, 1), (2, 0), (4, 1), (2, 0), (4, 1)] {
        b.begin_pass(&PassDesc {
            colors: Default::default(),
            depth: None,
            empty: Some(EmptyPass {
                width: size,
                height: size,
                samples: 1,
            }),
            occlusion: Some(&seen),
        });
        b.begin_query(0);
        let corner = [Viewport {
            x: 3.0f32.to_bits(),
            y: 3.0f32.to_bits(),
            width: 1.0f32.to_bits(),
            height: 1.0f32.to_bits(),
            min_depth: 0,
            max_depth: 1.0f32.to_bits(),
        }];
        b.draw(&DrawCall {
            viewports: &corner,
            ..triangle(&red, &blocks, &layout)
        });
        b.end_query();
        b.end_pass();
        let mut answer = [0; 8];
        let read = b.read_queries(&seen, 0, 1).expect("read_queries");
        b.submit();
        b.wait_read(&read);
        b.finish_read(read, &mut answer);
        let answer = u64::from_le_bytes(answer).min(1);
        assert_eq!(answer, want, "of {size} texels a side");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// A view of a texture's second level is sampled at that level after copies by draws that read its second and its third.
#[test]
fn a_level_is_sampled_after_others_are_copied_from() {
    let mut b = recorded();
    let format = Format::Rgba8Unorm;
    let t = texture(&mut b, format, 8, 3, 1, MOVED);
    let other = texture(
        &mut b,
        Format::R32Uint,
        8,
        3,
        1,
        MOVED | TextureUsage::RENDER,
    );
    for mip in 0..3 {
        let side = 8 >> mip;
        let whole = Extent {
            width: side,
            height: side,
            depth_or_layers: 1,
        };
        let texels = [10 * mip as u8 + 5; 4].repeat((side * side) as usize);
        let write = WriteMode::Ordered;
        b.write_texture(
            &region_at(&t, mip, 0),
            whole,
            &texels,
            4 * side,
            side,
            write,
        );
    }
    let source = "
@group(0) @binding(32) var t: texture_2d<f32>;
@group(0) @binding(16) var s: sampler;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> { return textureSampleLevel(t, s, vec2<f32>(0.5), 0.0); }";
    let program = made(&mut b, source, "fs");
    let (blocks, layout) = (blocks(&mut b), layout(&mut b, 8, &[]));
    let nearest = sampler(&mut b, Filter::Nearest);
    let (out, ov) = target(&mut b, format);
    let one = Extent {
        width: 1,
        height: 1,
        depth_or_layers: 1,
    };
    for level in [1u32, 2, 0, 1] {
        for copied in [1, 2, 1] {
            b.copy_texture(
                &region_at(&t, copied, 0),
                &region_at(&other, copied, 0),
                one,
            );
        }
        let v = view(&mut b, &t, format, (level, 1));
        let entries = [
            (32, BindingResource::Texture(&v)),
            (16, BindingResource::Sampler(&nearest)),
        ];
        let set = set(&mut b, entries).expect("create_binding_set");
        b.begin_pass(&colour_pass(&ov, None));
        b.draw(&DrawCall {
            bindings: [Some(&set), None, None, None],
            ..triangle(&program, &blocks, &layout)
        });
        b.end_pass();
        let got = texel(&mut b, &out, 0, false, 4);
        assert_eq!(got, [10 * level as u8 + 5; 4], "level {level}");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// Ranges of two buffers of vertices, and of one twice, that copies left on the side of their indices are each brought up to date.
#[test]
fn each_range_copied_into_a_twin_is_brought_up_to_date() {
    let mut b = recorded();
    let (t, tv) = target(&mut b, Format::Rgba8Unorm);
    let blocks = blocks(&mut b);
    let layout = layout(&mut b, 8, &[(0, VertexFormat::Float32x2)]);
    let program = made(
        &mut b,
        "
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> { return vec4<f32>(p, 0.5, 1.0); }
@fragment fn fs() -> @location(0) vec4<f32> { return vec4<f32>(1.0); }",
        "fs",
    );
    let from = buffer(
        &mut b,
        &floats(&COVERING),
        BufferUsage::INDEX | BufferUsage::COPY_SRC,
    );
    let usage = BufferUsage::INDEX | BufferUsage::VERTEX;
    // The triangle lies at the first, the third and the second three vertices of six and more.
    let twins: [Buffer; 2] = from_fn(|_| buffer(&mut b, &floats(&[9.0; 24]), usage));
    for (twin, first) in [(0, 6u32), (1, 0), (0, 3), (1, 9), (1, 3)] {
        let at = 8 * u64::from(first);
        b.copy_buffer(&from, 0, &twins[twin], at, 24);
        let bound = [Some(VertexBinding {
            buffer: &twins[twin],
            offset: at,
        })];
        b.begin_pass(&colour_pass(&tv, None));
        b.draw(&DrawCall {
            vertex_buffers: &bound,
            ..triangle(&program, &blocks, &layout)
        });
        b.end_pass();
        let got = texel(&mut b, &t, 0, false, 4);
        assert_eq!(got, [255; 4], "buffer {twin} from vertex {first}");
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// Of three textures the host keeps, each the third level of its own, a pass clears each to its own colour, which it then reads back
/// as; what is written there after is beside what was drawn, and copied on it is still both.
#[test]
fn each_target_of_a_third_level_reads_back_as_drawn_and_written() {
    let mut b = recorded();
    let format = Format::Rgba8Snorm;
    assert!(crate::host::kept(format));
    let usage = MOVED | TextureUsage::RENDER;
    let held: [_; 3] = from_fn(|_| texture(&mut b, format, 8, 3, 1, usage));
    let two = Extent {
        width: 2,
        height: 2,
        depth_or_layers: 1,
    };
    let write = |b: &mut Recorded, t, x: u32, texel: [u8; 4]| {
        let at = TextureRegion {
            origin: Origin { x, y: 0, z: 0 },
            ..region_at(t, 2, 0)
        };
        let column = Extent { width: 1, ..two };
        b.write_texture(&at, column, &texel.repeat(2), 4, 2, WriteMode::Ordered);
    };
    // The least of a signed number, which no draw reads as it was, is there before, or nothing is.
    for least in [true, false] {
        for t in &held {
            for x in 0..2 {
                write(&mut b, t, x, if least { [0x80; 4] } else { [1; 4] });
            }
        }
        let views = held.each_ref().map(|t| view(&mut b, t, format, (2, 1)));
        let mut clear = pass(&views);
        for (n, slot) in (1u8..).zip(clear.colors.iter_mut().flatten()) {
            slot.load = LoadOp::Clear([(f32::from(n) * 20.0 / 127.0).to_bits(); 4]);
        }
        b.begin_pass(&clear);
        b.end_pass();
        for (n, t) in (1u8..).zip(&held) {
            write(&mut b, t, 1, [100 + n; 4]);
            let row = [[20 * n; 4], [100 + n; 4]].concat();
            let copy = texture(&mut b, format, 8, 3, 1, usage);
            b.copy_texture(&region_at(t, 2, 0), &region_at(&copy, 2, 0), two);
            for (what, t) in [("itself", t), ("its copy", &copy)] {
                let got = read_now(&mut b, region_at(t, 2, 0), two, 16);
                assert_eq!(got, row.repeat(2), "texture {n}, {what}, least {least}");
            }
        }
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// Read backs of textures the host keeps give as many bytes as each asks for, and sets of queries hold as many as each is made for.
#[test]
fn each_read_back_and_set_is_of_its_own_size() {
    let mut b = recorded();
    let t = texture(&mut b, Format::Rgba8Snorm, 4, 1, 1, MOVED);
    let bytes: Vec<u8> = (0..64).collect();
    let extent = |side| Extent {
        width: side,
        height: side,
        depth_or_layers: 1,
    };
    b.write_texture(
        &region_at(&t, 0, 0),
        extent(4),
        &bytes,
        16,
        4,
        WriteMode::Ordered,
    );
    for side in [1u32, 4, 2] {
        let rows = (0..side as usize).flat_map(|y| &bytes[16 * y..][..4 * side as usize]);
        let want: Vec<u8> = rows.copied().collect();
        let got = read_now(&mut b, region_at(&t, 0, 0), extent(side), want.len());
        assert_eq!(got, want, "{side} a side");
    }
    let sets = [1u32, 4].map(|count| {
        let made = b.create_query_set(QueryKind::OcclusionAny, count);
        (count, made.expect("create_query_set"))
    });
    for (count, set) in &sets {
        let refused = b.read_queries(set, 0, count + 1).map(|_| ());
        assert!(
            matches!(refused, Err(GpuError::Invalid(_))),
            "{count}: {refused:?}"
        );
        b.begin_pass(&PassDesc {
            colors: Default::default(),
            depth: None,
            empty: Some(EmptyPass {
                width: 1,
                height: 1,
                samples: 1,
            }),
            occlusion: Some(set),
        });
        b.begin_query(count - 1);
        b.end_query();
        b.end_pass();
        assert_eq!(b.status(), DeviceStatus::Ok, "{count}");
    }
}

/// Three rectangles of a stencil alone are cleared, and nothing beside them.
#[test]
fn three_rectangles_of_a_stencil_alone_are_cleared() {
    let mut b = recorded();
    let format = Format::Depth24PlusStencil8;
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let t = texture(&mut b, format, 4, 1, 1, usage);
    let v = view(&mut b, &t, format, (0, 1));
    let pass = PassDesc {
        colors: Default::default(),
        depth: Some(DepthAttachment {
            view: &v,
            depth: Some(AspectOps {
                load: LoadOp::Load,
                store: StoreOp::Store,
                read_only: false,
            }),
            stencil: Some(AspectOps {
                load: LoadOp::Clear(9),
                store: StoreOp::Store,
                read_only: false,
            }),
        }),
        empty: None,
        occlusion: None,
    };
    b.begin_pass(&pass);
    b.end_pass();
    let texel = |x, y| ScissorRect {
        x,
        y,
        width: 1,
        height: 1,
    };
    let value = ClearValue::DepthStencil {
        depth: None,
        stencil: Some(200),
    };
    let rects = [texel(0, 0), texel(2, 1), texel(3, 3)];
    b.clear_rects(&v, format, value, &rects)
        .expect("clear_rects");
    let at = TextureRegion {
        stencil: true,
        ..region_at(&t, 0, 0)
    };
    let whole = Extent {
        width: 4,
        height: 4,
        depth_or_layers: 1,
    };
    let got = read_now(&mut b, at, whole, 16);
    let mut want = [9; 16];
    [0usize, 6, 15].iter().for_each(|&n| want[n] = 200);
    assert_eq!(got, want);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Three outputs captured one after another into one range need room for all three.
#[test]
fn outputs_captured_together_need_room_for_each() {
    let source = "
struct Out { @builtin(position) p: vec4<f32>, @location(0) a: f32, @location(1) b: vec2<f32>, @location(2) c: vec3<f32> }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
    let n = f32(i);
    return Out(vec4<f32>(0.0), n + 1.0, vec2<f32>(n + 11.0), vec3<f32>(n + 21.0));
}";
    let mut b = recorded();
    let vs = shader(&mut b, source, "vs", ShaderStage::Vertex);
    let p = b
        .create_program(&wcontainers_gpu::shader::Program::Render {
            vertex: &vs,
            fragment: None,
        })
        .expect("create_program");
    let (blocks, layout) = (blocks(&mut b), layout(&mut b, 8, &[]));
    let out = buffer(
        &mut b,
        &[0; 72],
        BufferUsage::CAPTURE | BufferUsage::COPY_SRC,
    );
    let whole = |size| {
        [BufferRange {
            buffer: &out,
            offset: 0,
            size,
        }]
    };
    let short = b.capture_vertices(&triangle(&p, &blocks, &layout), &whole(68), false);
    assert!(matches!(short, Err(GpuError::Invalid(_))), "{short:?}");
    b.capture_vertices(&triangle(&p, &blocks, &layout), &whole(72), false)
        .expect("capture_vertices");
    let mut held = [0; 72];
    let source = ReadSource::Buffer {
        buffer: &out,
        offset: 0,
        size: 72,
    };
    b.read_back_now(&source, &mut held).expect("read_back_now");
    let vertex = |n: f32| [n + 1.0, n + 11.0, n + 11.0, n + 21.0, n + 21.0, n + 21.0];
    let want = [0.0, 1.0, 2.0].map(vertex).concat();
    assert_eq!(held.to_vec(), floats(&want));
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Four outputs of unlike sizes are captured apart, each into its own range of a buffer of indices and more, which keeps what a copy
/// left around it: the ranges are as long as their own outputs need, and one that is not is refused, whichever it is.
#[test]
fn four_outputs_captured_apart_each_fill_their_own_range() {
    let source = "
struct Out {
    @builtin(position) p: vec4<f32>,
    @location(0) a: f32, @location(1) b: vec2<f32>, @location(2) c: vec3<f32>, @location(3) d: vec4<f32>,
}
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
    let n = f32(i);
    return Out(vec4<f32>(0.0), n + 1.0, vec2<f32>(n + 11.0), vec3<f32>(n + 21.0), vec4<f32>(n + 31.0));
}";
    let mut b = recorded();
    assert!(b.caps().limits.capture_buffers >= 4);
    let vs = shader(&mut b, source, "vs", ShaderStage::Vertex);
    let p = b
        .create_program(&wcontainers_gpu::shader::Program::Render {
            vertex: &vs,
            fragment: None,
        })
        .expect("create_program");
    let (blocks, layout) = (blocks(&mut b), layout(&mut b, 8, &[]));
    let usage = BufferUsage::CAPTURE | BufferUsage::COPY_SRC | BufferUsage::INDEX;
    let targets: [Buffer; 4] = from_fn(|_| buffer(&mut b, &[0; 80], usage));
    let from = buffer(&mut b, &[7; 80], BufferUsage::INDEX | BufferUsage::COPY_SRC);
    // The first needs twelve bytes, and each after it twelve more.
    let size = |n: usize| 12 * (n as u64 + 1);
    let offset = |n: usize| 4 * n as u64;
    let ranges = |short: Option<usize>| -> [BufferRange<&Buffer>; 4] {
        from_fn(|n| BufferRange {
            buffer: &targets[n],
            offset: offset(n),
            size: size(n) - if short == Some(n) { 4 } else { 0 },
        })
    };
    for short in 0..4 {
        let refused =
            b.capture_vertices(&triangle(&p, &blocks, &layout), &ranges(Some(short)), false);
        assert!(
            matches!(refused, Err(GpuError::Invalid(_))),
            "{short}: {refused:?}"
        );
    }
    for t in &targets {
        b.copy_buffer(&from, 0, t, 0, 80);
    }
    let calls = crate::kept::calls_of(&mut b, |b| {
        b.capture_vertices(&triangle(&p, &blocks, &layout), &ranges(None), false)
            .expect("capture_vertices");
    });
    for (n, t) in targets.iter().enumerate() {
        let unbound = format!(
            "bind_buffer_base({}, {n}, 0)",
            gles::TRANSFORM_FEEDBACK_BUFFER
        );
        assert_eq!(count(&calls, &unbound), 1, "{n}: {calls:?}");
        // As captured, and copied on from the side its indices are read from.
        let copied = buffer(&mut b, &[0; 80], BufferUsage::INDEX | BufferUsage::COPY_SRC);
        b.copy_buffer(t, 0, &copied, 0, 80);
        for (what, buffer) in [("captured", t), ("copied", &copied)] {
            let mut held = [0; 80];
            let source = ReadSource::Buffer {
                buffer,
                offset: 0,
                size: 80,
            };
            b.read_back_now(&source, &mut held).expect("read_back_now");
            let mut want = [7; 80];
            let own = (0..3).flat_map(|i| vec![(i + 1 + 10 * n) as f32; n + 1]);
            let own = floats(&own.collect::<Vec<_>>());
            want[offset(n) as usize..][..own.len()].copy_from_slice(&own);
            assert_eq!(held, want, "output {n}, {what}");
        }
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A strip of 32-bit indices that restarts is captured as its triangles, cut where it restarts.
#[test]
fn a_strip_of_wide_indices_is_captured_cut_where_it_restarts() {
    let source = "
struct Out { @builtin(position) p: vec4<f32>, @location(0) a: f32 }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out { return Out(vec4<f32>(0.0), f32(i)); }";
    let mut b = recorded();
    let vs = shader(&mut b, source, "vs", ShaderStage::Vertex);
    let p = b
        .create_program(&wcontainers_gpu::shader::Program::Render {
            vertex: &vs,
            fragment: None,
        })
        .expect("create_program");
    let (blocks, layout) = (blocks(&mut b), layout(&mut b, 8, &[]));
    let out = buffer(
        &mut b,
        &[0; 36],
        BufferUsage::CAPTURE | BufferUsage::COPY_SRC,
    );
    // The largest index of 16 bits is a vertex among those of 32.
    let words = [3u32, 65535, 5, u32::MAX, 7, 8, 9]
        .map(u32::to_le_bytes)
        .concat();
    let index = buffer(&mut b, &words, BufferUsage::INDEX);
    let given = [BufferRange {
        buffer: &out,
        offset: 0,
        size: 36,
    }];
    let call = DrawCall {
        index: Some(IndexBinding {
            buffer: &index,
            offset: 0,
            format: IndexFormat::U32,
        }),
        topology: Topology::TriangleStrip,
        restart: true,
        range: DrawRange::Indexed {
            first: 0,
            count: 7,
            base_vertex: 0,
            first_instance: 0,
            instances: 1,
        },
        ..triangle(&p, &blocks, &layout)
    };
    b.capture_vertices(&call, &given, false)
        .expect("capture_vertices");
    let mut held = [0; 24];
    let source = ReadSource::Buffer {
        buffer: &out,
        offset: 0,
        size: 24,
    };
    b.read_back_now(&source, &mut held).expect("read_back_now");
    assert_eq!(held.to_vec(), floats(&[3.0, 65535.0, 5.0, 7.0, 8.0, 9.0]));
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A shader or a program made three times is there until the third of its handles is destroyed.
#[test]
fn a_program_made_three_times_draws_until_its_last_handle_goes() {
    let mut b = recorded();
    let (t, tv) = target(&mut b, Format::Rgba8Unorm);
    let (blocks, layout) = (blocks(&mut b), layout(&mut b, 8, &[]));
    let mut shaders: [_; 3] = from_fn(|_| {
        let vertex = shader(&mut b, PICTURES, "vs", ShaderStage::Vertex);
        let fragment = shader(&mut b, PICTURES, "red", ShaderStage::Fragment);
        Some((vertex, fragment))
    });
    let mut programs: [_; 3] = from_fn(|n| {
        let (vertex, fragment) = shaders[n].as_ref().expect("made above");
        Some(program(&mut b, vertex, fragment))
    });
    for left in (0..3).rev() {
        let last = programs[left].as_ref().expect("not destroyed yet");
        b.begin_pass(&colour_pass(&tv, None));
        b.draw(&triangle(last, &blocks, &layout));
        b.end_pass();
        assert_eq!(
            texel(&mut b, &t, 0, false, 4),
            [255, 0, 0, 255],
            "{left} beside it"
        );
        assert_eq!(b.status(), DeviceStatus::Ok, "{left} beside it");
        let calls = crate::kept::calls_of(&mut b, |b| {
            b.destroy(Object::Program(programs[left].take().expect("a program")));
            let (vertex, fragment) = shaders[left].take().expect("shaders");
            b.destroy(Object::Shader(vertex));
            b.destroy(Object::Shader(fragment));
        });
        let gone = usize::from(left == 0);
        assert_eq!(count(&calls, "delete_program("), gone, "{left} beside it");
        assert_eq!(
            count(&calls, "delete_shader("),
            2 * gone,
            "{left} beside it"
        );
    }
}

/// The bits of vectors of each length are counted and found as WGSL says, of words and of signed ones.
#[test]
fn bits_of_vectors_are_counted_and_found() {
    let source = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0);
}
@group(0) @binding(0) var<uniform> n: vec4<u32>;
@fragment fn fs(@builtin(position) p: vec4<f32>) -> @location(0) vec4<u32> {
    let i = bitcast<vec4<i32>>(n);
    if p.x < 1.0 && p.y < 1.0 { return vec4<u32>(firstLeadingBit(n.xy), firstLeadingBit(n.zw)); }
    if p.x < 2.0 && p.y < 1.0 { return vec4<u32>(vec3<u32>(firstTrailingBit(i.xyz)), firstTrailingBit(n.w)); }
    if p.x < 1.0 { return countOneBits(n); }
    return bitcast<vec4<u32>>(firstLeadingBit(i));
}";
    let mut b = recorded();
    let (t, tv) = target(&mut b, Format::Rgba32Uint);
    let words = [0x0040_0100u32, 0x8000_0010, 0, 0xffff_fff0];
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let held = buffer(&mut b, &bytes, BufferUsage::UNIFORM);
    let set = set(&mut b, [(0, uniform(&held))]).expect("create_binding_set");
    let program = made(&mut b, source, "fs");
    let (blocks, layout) = (blocks(&mut b), layout(&mut b, 8, &[]));
    b.begin_pass(&pass(std::slice::from_ref(&tv)));
    b.draw(&DrawCall {
        bindings: [Some(&set), None, None, None],
        ..triangle(&program, &blocks, &layout)
    });
    b.end_pass();
    // WGSL, 17.5: the highest bit set, of a signed number the highest that is not its sign's, and -1 where there is none.
    let highest = |w: u32| w.checked_ilog2().unwrap_or(u32::MAX);
    let lowest = |w: u32| if w == 0 { u32::MAX } else { w.trailing_zeros() };
    let signed = |w: u32| highest(if w >> 31 == 1 { !w } else { w });
    let texels = [
        words.map(highest),
        words.map(lowest),
        words.map(u32::count_ones),
        words.map(signed),
    ];
    let whole = Extent {
        width: 2,
        height: 2,
        depth_or_layers: 1,
    };
    let got = read_now(&mut b, region_at(&t, 0, 0), whole, 64);
    let got: Vec<u32> = got
        .as_chunks::<4>()
        .0
        .iter()
        .map(|w| u32::from_le_bytes(*w))
        .collect();
    assert_eq!(got, texels.concat());
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// The line that tells of the frames shown names every slow path taken, however many there were.
#[test]
fn the_frames_line_names_every_slow_path() {
    use wcontainers_gpu::slow::SlowPath;
    let mut b = recorded();
    let paths = [
        SlowPath::FanConverted,
        SlowPath::PointsAsQuads,
        SlowPath::ReadBackWait,
        SlowPath::IndexWidened,
    ];
    for (times, path) in (1..).zip(paths) {
        let before = b.slow_paths().counts[path as usize];
        (0..times).for_each(|_| b.record_slow_path(path));
        let line = b.frame_report();
        let told = format!(" {path:?}={}", before + times);
        assert!(line.contains(&told), "{told} in {line}");
    }
}

/// What the back end says of texels it cannot read back: drawn into while they held the smallest of their numbers.
const NOT_READ: &str = "drawn into after a write of their smallest value";

/// Of three targets that hold the smallest of their numbers, which no draw reads back as it was, one alone is loaded: it is told of as
/// what cannot be read, and the two cleared are read as they are, whichever that one is.
#[test]
fn a_target_loaded_beside_cleared_ones_still_holds_its_smallest_numbers() {
    for loaded in 0..3 {
        let mut b = recorded();
        let format = Format::Rgba8Snorm;
        let usage = MOVED | TextureUsage::RENDER;
        let held: [_; 3] = from_fn(|_| texture(&mut b, format, 2, 1, 1, usage));
        let whole = Extent {
            width: 2,
            height: 2,
            depth_or_layers: 1,
        };
        for t in &held {
            b.write_texture(
                &region_at(t, 0, 0),
                whole,
                &[0x80; 16],
                8,
                2,
                WriteMode::Ordered,
            );
        }
        let views = held.each_ref().map(|t| view(&mut b, t, format, (0, 1)));
        let mut some = pass(&views);
        for (n, slot) in some.colors.iter_mut().flatten().enumerate() {
            if n != loaded {
                slot.load = LoadOp::Clear([0; 4]);
            }
        }
        b.begin_pass(&some);
        b.end_pass();
        for (_, t) in held.iter().enumerate().filter(|(n, _)| *n != loaded) {
            assert_eq!(read_now(&mut b, region_at(t, 0, 0), whole, 16), [0; 16]);
        }
        assert_eq!(b.status(), DeviceStatus::Ok, "{loaded} loaded");
        let source = ReadSource::Texture {
            region: region_at(&held[loaded], 0, 0),
            extent: whole,
        };
        assert!(b.read_back_now(&source, &mut [0; 16]).is_err());
        assert!(b.last_log().contains(NOT_READ), "{}", b.last_log());
    }
}

/// What is known of each level a texture's host copy holds, whether it was drawn into since and whether it holds the smallest of its
/// numbers, is of that level: whatever was known of another level, or of another texture, before.
#[test]
fn what_is_known_of_a_third_level_is_its_own() {
    let mut b = recorded();
    let format = Format::Rgba8Snorm;
    let usage = MOVED | TextureUsage::RENDER;
    let one = Extent {
        width: 1,
        height: 1,
        depth_or_layers: 1,
    };
    let side = |mip: u32| 8u32 >> mip;
    let whole = |mip| Extent {
        width: side(mip),
        height: side(mip),
        depth_or_layers: 1,
    };
    let fill = |b: &mut Recorded, t, mip: u32, texel: u8| {
        let texels = vec![texel; (4 * side(mip) * side(mip)) as usize];
        let write = WriteMode::Ordered;
        b.write_texture(
            &region_at(t, mip, 0),
            whole(mip),
            &texels,
            4 * side(mip),
            side(mip),
            write,
        );
    };
    // The two halves of the third level, one after the other: neither write is of the whole level.
    let fill_half = |b: &mut Recorded, t: &crate::Texture| {
        for x in 0..2 {
            let at = TextureRegion {
                origin: Origin { x, y: 0, z: 0 },
                ..region_at(t, 2, 0)
            };
            let half = Extent {
                width: 1,
                ..whole(2)
            };
            b.write_texture(&at, half, &[7; 8], 4, 2, WriteMode::Ordered);
        }
    };
    let clear = |b: &mut Recorded, t, mip: u32, value: Option<f32>| {
        let v = view(b, t, format, (mip, 1));
        let mut pass = pass(std::slice::from_ref(&v));
        if let (Some(value), Some(colour)) = (value, &mut pass.colors[0]) {
            colour.load = LoadOp::Clear([(value / 127.0).to_bits(); 4]);
        }
        b.begin_pass(&pass);
        b.end_pass();
    };
    let holds = |b: &mut Recorded, t, mip: u32, want: u8, what: &str| {
        let got = read_now(
            b,
            region_at(t, mip, 0),
            whole(mip),
            (4 * side(mip) * side(mip)) as usize,
        );
        assert!(
            got.iter().all(|v| *v == want),
            "{what}, level {mip}: {got:?}, not {want}"
        );
    };
    // A texture whose third level loses its smallest numbers, and nothing else is known of.
    let first = texture(&mut b, format, 8, 3, 1, usage);
    fill(&mut b, &first, 2, 0x80);
    fill(&mut b, &first, 2, 5);
    holds(&mut b, &first, 2, 5, "written over");
    // Levels drawn into are read as drawn once another is written whole.
    let third = texture(&mut b, format, 8, 3, 1, usage);
    (0..3).for_each(|mip| fill(&mut b, &third, mip, 1));
    (0..3).for_each(|mip| clear(&mut b, &third, mip, Some(20.0)));
    fill(&mut b, &third, 2, 9);
    for (mip, want) in [(1, 20), (0, 20), (2, 9)] {
        holds(&mut b, &third, mip, want, "drawn beside one written");
    }
    // The third level, drawn into, takes the smallest number beside what was drawn, while the first has it already.
    let fourth = texture(&mut b, format, 8, 3, 1, usage);
    fill(&mut b, &fourth, 0, 0x80);
    (1..3).for_each(|mip| fill(&mut b, &fourth, mip, 1));
    clear(&mut b, &fourth, 2, Some(20.0));
    b.write_texture(
        &region_at(&fourth, 2, 0),
        one,
        &[0x80; 4],
        4,
        1,
        WriteMode::Ordered,
    );
    let got = read_now(&mut b, region_at(&fourth, 2, 0), whole(2), 16);
    assert_eq!(got, [[0x80; 4], [20; 4], [20; 4], [20; 4]].concat());
    // Copied where the first level is drawn into and the third has the smallest number, the third's goes as it is.
    let plain = texture(&mut b, Format::Rgba8Unorm, 8, 3, 1, usage);
    let fifth = texture(&mut b, format, 8, 3, 1, usage);
    (0..3).for_each(|mip| fill(&mut b, &fifth, mip, 0x80));
    clear(&mut b, &fifth, 0, Some(20.0));
    b.copy_texture(&region_at(&fifth, 2, 0), &region_at(&plain, 2, 0), whole(2));
    holds(&mut b, &plain, 2, 0x80, "copied");
    assert_eq!(b.status(), DeviceStatus::Ok);
    // One whose third level alone has them, beside a first that has been drawn into: written over, the third is read as it was written,
    // after a pass that draws nothing into it as well.
    let sixth = texture(&mut b, format, 8, 3, 1, usage);
    fill(&mut b, &sixth, 0, 1);
    clear(&mut b, &sixth, 0, Some(20.0));
    fill(&mut b, &sixth, 2, 0x80);
    fill_half(&mut b, &sixth);
    clear(&mut b, &sixth, 2, None);
    holds(&mut b, &sixth, 2, 7, "written over by halves and loaded");
    // One whose every level has them: the third loses its own, and the first keeps its own through a pass that draws nothing.
    let second = texture(&mut b, format, 8, 3, 1, usage);
    (0..3).for_each(|mip| fill(&mut b, &second, mip, 0x80));
    fill(&mut b, &second, 2, 6);
    clear(&mut b, &second, 2, None);
    holds(&mut b, &second, 2, 6, "written over and loaded");
    clear(&mut b, &second, 0, None);
    let source = ReadSource::Texture {
        region: region_at(&second, 0, 0),
        extent: whole(0),
    };
    assert!(b.read_back_now(&source, &mut [0; 256]).is_err());
    assert!(b.last_log().contains(NOT_READ), "{}", b.last_log());
}

/// Levels are made of the one above as far as each call says, whatever the call before it said.
#[test]
fn levels_are_made_as_far_as_each_call_says() {
    let mut b = recorded();
    let format = Format::Rgba8Unorm;
    let usage = MOVED | TextureUsage::RENDER;
    let desc = TextureDesc {
        dimension: TextureDimension::D2,
        format,
        width: 8,
        height: 8,
        depth_or_layers: 1,
        mip_levels: 4,
        samples: 1,
        usage,
        cube: false,
        reinterpret: false,
    };
    let t = b.create_texture(&desc).expect("create_texture");
    let mut held = [0u8; 4];
    for (n, last) in [(1u8, 4u32), (2, 2), (3, 4), (4, 3), (5, 2), (6, 4)] {
        let whole = Extent {
            width: 8,
            height: 8,
            depth_or_layers: 1,
        };
        let texels = [10 * n; 4 * 64];
        b.write_texture(
            &region_at(&t, 0, 0),
            whole,
            &texels,
            32,
            8,
            WriteMode::Ordered,
        );
        b.generate_mips(&t, &desc, format, 1..last, 0..1)
            .expect("generate_mips");
        held[..last as usize].fill(10 * n);
        for mip in 0..4u32 {
            let got = texel(&mut b, &t, mip, false, 4);
            assert_eq!(
                got, [held[mip as usize]; 4],
                "level {mip} of call {n}, to {last}"
            );
        }
        assert_eq!(b.status(), DeviceStatus::Ok);
    }
}

/// A program whose outputs were captured together and apart, seen and unseen, takes each of the four programs made for that with it.
#[test]
fn a_program_takes_each_of_its_captures_with_it() {
    let source = "
struct Out { @builtin(position) p: vec4<f32>, @location(0) a: f32, @location(1) b: f32 }
@vertex fn vs(@builtin(vertex_index) i: u32) -> Out {
    return Out(vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0), f32(i), f32(i) + 10.0);
}
@fragment fn fs(v: Out) -> @location(0) vec4<f32> { return vec4<f32>(1.0); }";
    let mut b = recorded();
    let (_t, tv) = target(&mut b, Format::Rgba8Unorm);
    let (blocks, layout) = (blocks(&mut b), layout(&mut b, 8, &[]));
    let usage = BufferUsage::CAPTURE | BufferUsage::COPY_SRC;
    let into: [Buffer; 2] = from_fn(|_| buffer(&mut b, &[0; 24], usage));
    let vs = shader(&mut b, source, "vs", ShaderStage::Vertex);
    let fs = shader(&mut b, source, "fs", ShaderStage::Fragment);
    let calls = crate::kept::calls_of(&mut b, |b| {
        let p = program(b, &vs, &fs);
        for rasterize in [false, true] {
            for apart in [false, true] {
                let given: [BufferRange<&Buffer>; 2] = from_fn(|n| BufferRange {
                    buffer: &into[n],
                    offset: 0,
                    size: if apart { 12 } else { 24 },
                });
                let given = &given[..if apart { 2 } else { 1 }];
                if rasterize {
                    b.begin_pass(&colour_pass(&tv, None));
                }
                b.capture_vertices(&triangle(&p, &blocks, &layout), given, rasterize)
                    .expect("capture_vertices");
                if rasterize {
                    b.end_pass();
                }
                let mut held = [0; 24];
                let source = ReadSource::Buffer {
                    buffer: &into[0],
                    offset: 0,
                    size: 24,
                };
                b.read_back_now(&source, &mut held).expect("read_back_now");
                let want = match apart {
                    true => floats(&[0.0, 1.0, 2.0]),
                    false => floats(&[0.0, 10.0, 1.0, 11.0, 2.0, 12.0]),
                };
                assert_eq!(held[..want.len()], want, "apart {apart}, seen {rasterize}");
            }
        }
        b.destroy(Object::Program(p));
    });
    assert_eq!(count(&calls, "create_program("), 5);
    assert_eq!(count(&calls, "delete_program("), 5);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Nine textures, three in each of three sets, are each sampled as they were drawn since, through views of another format than theirs.
#[test]
fn each_texture_of_each_set_is_sampled_as_drawn_since() {
    let mut b = recorded();
    let (own, seen) = (Format::Rgba8UnormSrgb, Format::Rgba8Unorm);
    let usage = MOVED | TextureUsage::RENDER;
    let held: [_; 9] = from_fn(|_| texture(&mut b, own, 2, 1, 1, usage));
    let as_seen = held.each_ref().map(|t| view(&mut b, t, seen, (0, 1)));
    let drawn_into = held.each_ref().map(|t| view(&mut b, t, own, (0, 1)));
    let declared: String = (0..9)
        .map(|n| {
            format!(
                "@group({}) @binding({}) var t{n}: texture_2d<f32>;\n",
                n / 3,
                32 + n % 3
            )
        })
        .collect();
    let sum: Vec<String> = (0..9)
        .map(|n| format!("textureLoad(t{n}, vec2<i32>(0), 0).x"))
        .collect();
    let fragment = format!(
        "{PICTURES}\n{declared}@fragment fn all() -> @location(0) vec4<f32> {{ return vec4<f32>({}, 0.0, 0.0, 1.0); }}",
        sum.join(" + ")
    );
    let read = made(&mut b, &fragment, "all");
    let sets: [_; 3] = from_fn(|group| {
        let entries = (0..3usize).map(|n| {
            (
                32 + n as u32,
                BindingResource::Texture(&as_seen[3 * group + n]),
            )
        });
        set(&mut b, entries).expect("create_binding_set")
    });
    let (blocks, layout) = (blocks(&mut b), layout(&mut b, 8, &[]));
    let (out, ov) = target(&mut b, seen);
    let mut linear = [0.0f32; 9];
    for turn in 0..2 {
        for n in 0..9 {
            // Of each another step, held encoded and read as it is held.
            linear[n] = (n + 1 + 9 * turn) as f32 / 1000.0;
            let mut clear = colour_pass(&drawn_into[n], None);
            if let Some(colour) = &mut clear.colors[0] {
                colour.load = LoadOp::Clear([linear[n].to_bits(); 4]);
            }
            b.begin_pass(&clear);
            b.end_pass();
            b.begin_pass(&colour_pass(&ov, None));
            b.draw(&DrawCall {
                bindings: [Some(&sets[0]), Some(&sets[1]), Some(&sets[2]), None],
                ..triangle(&read, &blocks, &layout)
            });
            b.end_pass();
            let encoded = |v: f32| match v {
                v if v <= 0.003_130_8 => (12.92 * v * 255.0).round() as u32,
                v => ((1.055 * v.powf(1.0 / 2.4) - 0.055) * 255.0).round() as u32,
            };
            let want = linear.iter().map(|v| encoded(*v)).sum::<u32>().min(255);
            let got = u32::from(texel(&mut b, &out, 0, false, 4)[0]);
            assert!(
                got.abs_diff(want) < 2,
                "turn {turn}, texture {n}: {got}, not {want}"
            );
        }
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// The third level of a texture, loaded by a pass while it holds the smallest of its numbers, is not copied by a draw, though the first
/// level holds none: it is told of as what cannot be read.
#[test]
fn a_third_level_of_smallest_numbers_drawn_into_is_not_copied() {
    let mut b = recorded();
    let format = Format::Rgba8Snorm;
    let usage = MOVED | TextureUsage::RENDER;
    let t = texture(&mut b, format, 8, 3, 1, usage);
    let two = Extent {
        width: 2,
        height: 2,
        depth_or_layers: 1,
    };
    b.write_texture(
        &region_at(&t, 2, 0),
        two,
        &[0x80; 16],
        8,
        2,
        WriteMode::Ordered,
    );
    let v = view(&mut b, &t, format, (2, 1));
    b.begin_pass(&pass(std::slice::from_ref(&v)));
    b.end_pass();
    let plain = texture(&mut b, Format::Rgba8Unorm, 8, 3, 1, usage);
    b.copy_texture(&region_at(&t, 2, 0), &region_at(&plain, 2, 0), two);
    assert!(b.status() != DeviceStatus::Ok);
    assert!(b.last_log().contains(NOT_READ), "{}", b.last_log());
}
