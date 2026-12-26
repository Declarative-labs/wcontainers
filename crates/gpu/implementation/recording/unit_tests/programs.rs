//! What the recording back end's program evaluator gives, stated by WGSL's rules.
//!
//! Matrix arithmetic, loops left by `break if`, texel loads outside a view, which the recording back end
//! answers with zero in every component, and loads and samples at a view's own level and slice.

use crate::recorder::full;
use crate::{Id, Recorder};
use wcontainers_gpu::{draw::*, format::*, resource::*, shader::*, *};

const PROGRAMS: &str = "
@group(0) @binding(0) var<storage, read_write> out: array<u32>;
@group(0) @binding(1) var<storage, read> inputs: array<f32>;
@group(0) @binding(32) var flat: texture_2d<f32>;
@group(0) @binding(33) var layered: texture_2d_array<f32>;
@group(0) @binding(34) var deep: texture_3d<f32>;
@group(0) @binding(16) var nearest: sampler;
@group(0) @binding(35) var raised: texture_2d<f32>;
@group(0) @binding(36) var slices: texture_3d<f32>;

fn word(v: f32) -> u32 { return u32(v); }

@compute @workgroup_size(1, 1, 1) fn matrices() {
    let m = mat2x2<f32>(vec2<f32>(inputs[0], inputs[1]), vec2<f32>(inputs[2], inputs[3]));
    let n = mat2x2<f32>(vec2<f32>(inputs[4], inputs[5]), vec2<f32>(inputs[6], inputs[7]));
    let v = vec2<f32>(inputs[8], inputs[9]);
    let s = inputs[10];
    let a = m * v;
    let b = v * m;
    let c = m * n;
    let d = m + n;
    let e = n - m;
    let f = s * m;
    let g = m * s;
    let h = v * v;
    out[0] = word(a.x); out[1] = word(a.y);
    out[2] = word(b.x); out[3] = word(b.y);
    out[4] = word(c[0].x); out[5] = word(c[0].y); out[6] = word(c[1].x); out[7] = word(c[1].y);
    out[8] = word(d[0].x); out[9] = word(d[0].y); out[10] = word(d[1].x); out[11] = word(d[1].y);
    out[12] = word(e[0].x); out[13] = word(e[0].y); out[14] = word(e[1].x); out[15] = word(e[1].y);
    out[16] = word(f[0].x); out[17] = word(f[1].y); out[18] = word(g[0].y); out[19] = word(g[1].x);
    out[20] = word(h.x); out[21] = word(h.y);
}

@compute @workgroup_size(1, 1, 1) fn loops() {
    let limit = u32(inputs[0]);
    var i = 0u;
    var bodies = 0u;
    loop {
        bodies = bodies + 1u;
        continuing {
            i = i + 1u;
            break if i >= limit;
        }
    }
    out[0] = bodies;
    out[1] = i;
}

// The first number whose square passes `limit`, returned from inside a loop.
fn first_over(limit: u32) -> u32 {
    var i = 0u;
    loop {
        if i * i > limit {
            return i;
        }
        i = i + 1u;
        continuing {
            break if i >= 100u;
        }
    }
    return 99u;
}

// A function that runs off its end.
fn nothing() {
}

const THREE = 3;

@compute @workgroup_size(1, 1, 1) fn flows() {
    var i = 0u;
    var odd = 0u;
    loop {
        i = i + 1u;
        if i > 6u {
            break;
        }
        if i % 2u == 0u {
            continue;
        }
        odd = odd + 1u;
        continuing {
            break if i >= 10u;
        }
    }
    out[0] = i;
    out[1] = odd;
    out[2] = first_over(u32(inputs[0]));
    nothing();
    var f: f32;
    var s: i32;
    var u: u32;
    var b: bool;
    out[3] = bitcast<u32>(f + 0.5);
    out[4] = bitcast<u32>(s - 1);
    out[5] = u + 7u;
    out[6] = select(1u, 2u, b);
    let k: i32 = THREE;
    out[7] = bitcast<u32>(k - 5);
}

// What each turn of a loop does, in order: its body, then its continuing block, then its end.
@compute @workgroup_size(1, 1, 1) fn turns() {
    var i = 0u;
    var told = 0u;
    loop {
        told = told * 10u + i;
        continuing {
            i = i + 1u;
            break if i >= 4u;
        }
    }
    out[0] = told;
}

// Division by nothing, of each integer type, by a value known only at run time.
@compute @workgroup_size(1, 1, 1) fn divisions() {
    let i = i32(inputs[0]);
    let none = i32(inputs[1]);
    let u = u32(inputs[2]);
    out[0] = bitcast<u32>(i / none);
    out[1] = bitcast<u32>(i % none);
    out[2] = u / u32(none);
    out[3] = u % u32(none);
}

@compute @workgroup_size(1, 1, 1) fn steps() {
    for (var i = 0; i < 4; i = i + 1) {
        out[i] = bitcast<u32>(smoothstep(1.0, 3.0, inputs[i]));
    }
}

@compute @workgroup_size(1, 1, 1) fn maths() {
    out[0] = bitcast<u32>(saturate(inputs[0]));
    out[1] = bitcast<u32>(ceil(inputs[1]));
    out[2] = bitcast<u32>(trunc(inputs[2]));
    out[3] = bitcast<u32>(sqrt(inputs[3]));
    out[4] = bitcast<u32>(sin(inputs[4]));
    out[5] = bitcast<u32>(cos(inputs[4]));
    out[6] = bitcast<u32>(tan(inputs[4]));
    out[7] = bitcast<u32>(exp(inputs[5]));
    out[8] = bitcast<u32>(exp2(inputs[6]));
    out[9] = bitcast<u32>(log(inputs[7]));
    out[10] = bitcast<u32>(log2(inputs[7]));
    out[11] = bitcast<u32>(pow(inputs[8], inputs[9]));
    out[12] = bitcast<u32>(dot(vec2<f32>(inputs[5], inputs[8]), vec2<f32>(inputs[6], inputs[10])));
    out[13] = bitcast<u32>(length(vec2<f32>(inputs[6], inputs[10])));
}

@compute @workgroup_size(1, 1, 1) fn loads() {
    let x = i32(inputs[0]);
    let y = i32(inputs[1]);
    let z = i32(inputs[2]);
    let layer = i32(inputs[3]);
    let level = i32(inputs[4]);
    out[0] = word(textureLoad(flat, vec2<i32>(x, y), level).r * 100.0);
    out[1] = word(textureLoad(layered, vec2<i32>(x, y), layer, level).g * 100.0);
    out[2] = word(textureLoad(deep, vec3<i32>(x, y, z), level).b * 100.0);
}

@compute @workgroup_size(1, 1, 1) fn raised_and_slices() {
    out[0] = word(textureLoad(raised, vec2<i32>(1, 1), 0).r * 255.0 + 0.5);
    out[1] = word(textureLoad(raised, vec2<i32>(3, 3), 0).r * 255.0 + 0.5);
    out[2] = word(textureSampleLevel(slices, nearest, vec3<f32>(0.25, 0.25, 0.75), 0.0).r * 255.0 + 0.5);
    out[3] = word(textureSampleLevel(slices, nearest, vec3<f32>(0.25, 0.25, 0.25), 0.0).r * 255.0 + 0.5);
}
";

fn shader(r: &mut Recorder, entry: &str) -> Id {
    let module = naga::front::wgsl::parse_str(PROGRAMS).unwrap();
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap();
    r.create_shader(&ShaderModule {
        module,
        info,
        entry_point: entry.into(),
        stage: ShaderStage::Compute,
        key: *blake3::hash(entry.as_bytes()).as_bytes(),
    })
    .unwrap()
}

fn buffer(r: &mut Recorder, size: u64) -> Id {
    r.create_buffer(&BufferDesc {
        size,
        usage: BufferUsage::STORAGE
            | BufferUsage::COPY_SRC
            | BufferUsage::COPY_DST
            | BufferUsage::READ_BACK,
        intent: MapIntent::Rarely,
    })
    .unwrap()
}

/// A 2 by 2 texture of `dimension` with `layers` layers or slices, every texel white, and its view.
fn white(r: &mut Recorder, dimension: TextureDimension, view: ViewDimension, layers: u32) -> Id {
    let texture = r
        .create_texture(&TextureDesc {
            dimension,
            format: Format::Rgba8Unorm,
            width: 2,
            height: 2,
            depth_or_layers: layers,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::SAMPLE | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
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
            height: 2,
            depth_or_layers: layers,
        },
        &[255; 16].repeat(layers as usize),
        8,
        2,
        WriteMode::Ordered,
    );
    r.create_view(
        &texture,
        &TextureViewDesc {
            format: Format::Rgba8Unorm,
            dimension: view,
            base_mip: 0,
            mip_count: 1,
            base_layer: 0,
            layer_count: if view == ViewDimension::D2Array {
                layers
            } else {
                1
            },
            stencil: false,
        },
    )
    .unwrap()
}

/// All of `size` bytes of `buffer` as storage.
fn storage(buffer: &Id, size: u64, writable: bool) -> BindingResource<'_, Recorder> {
    BindingResource::StorageBuffer {
        range: BufferRange {
            buffer,
            offset: 0,
            size,
        },
        writable,
    }
}

/// Runs `entry` once with `inputs`, and gives the first `words` words it wrote.
fn run(entry: &str, inputs: &[f32], words: usize) -> Vec<u32> {
    let mut r = full();
    let out = buffer(&mut r, 128);
    let given = buffer(&mut r, 64);
    let bytes: Vec<u8> = inputs.iter().flat_map(|f| f.to_le_bytes()).collect();
    r.write_buffer(&given, 0, &bytes, WriteMode::Ordered);
    let flat = white(&mut r, TextureDimension::D2, ViewDimension::D2, 1);
    let layered = white(&mut r, TextureDimension::D2, ViewDimension::D2Array, 2);
    let deep = white(&mut r, TextureDimension::D3, ViewDimension::D3, 2);
    let entry_of = |binding: u32, resource| BindingEntry {
        binding,
        stages: StageSet::COMPUTE,
        resource,
    };
    let set = r
        .create_binding_set(&[
            entry_of(0, storage(&out, 128, true)),
            entry_of(1, storage(&given, 64, false)),
            entry_of(32, BindingResource::Texture(&flat)),
            entry_of(33, BindingResource::Texture(&layered)),
            entry_of(34, BindingResource::Texture(&deep)),
        ])
        .unwrap();
    let s = shader(&mut r, entry);
    let program = r.create_program(&Program::Compute(&s)).unwrap();
    r.dispatch(&DispatchCall {
        program: &program,
        bindings: [Some(&set), None, None, None],
        immediates: &[],
        groups: DispatchGroups::Direct([1, 1, 1]),
    })
    .unwrap();
    assert!(r.violations.is_empty(), "{:?}", r.violations);
    let mut got = vec![0; 128];
    r.read_back_now(
        &ReadSource::Buffer {
            buffer: &out,
            offset: 0,
            size: 128,
        },
        &mut got,
    )
    .unwrap();
    got.as_chunks::<4>().0[..words]
        .iter()
        .map(|w| u32::from_le_bytes(*w))
        .collect()
}

/// WGSL's matrices multiply, add and scale by columns.
///
/// WGSL's matrices are of columns: with m of columns (1, 2) and (3, 4), n of (5, 6) and (7, 8), v
/// (1, 10) and s 2, m * v is (31, 42), v * m (21, 43), m * n of columns (23, 34) and (31, 46), m + n
/// of (6, 8) and (10, 12), n - m of (4, 4) and (4, 4), s * m and m * s every element doubled, and
/// v * v (1, 100) componentwise.
#[test]
fn matrices_multiply_add_and_scale_by_columns() {
    let inputs = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 1.0, 10.0, 2.0];
    assert_eq!(
        run("matrices", &inputs, 22),
        [
            31, 42, 21, 43, 23, 34, 31, 46, 6, 8, 10, 12, 4, 4, 4, 4, 2, 8, 4, 6, 1, 100
        ]
    );
}

/// `break if` leaves the loop after the continuing block that finds it true.
///
/// A limit of 3 runs the body 3 times; a limit of 1 runs it once.
#[test]
fn loops_leave_where_break_if_holds() {
    assert_eq!(run("loops", &[3.0], 2), [3, 3]);
    assert_eq!(run("loops", &[1.0], 2), [1, 1]);
}

/// WGSL's control flow and zero values: `break` leaves its loop at once, `continue` goes on to the
/// continuing block, `return` inside a loop leaves the function, a function may run off its end, and
/// a variable declared without a value holds its type's zero (0.0, 0, 0u, false); an abstract
/// integer constant is an `i32` where one is asked for.
///
/// The loop counts i to 7 (breaking past 6) and odd bodies 1, 3 and 5; the first number whose square
/// passes 10 is 4; 0.0 + 0.5 is 0.5 (0x3f000000), 0 - 1 is -1, 0u + 7u is 7, a false selector picks
/// the first value, and 3 - 5 is -2.
#[test]
fn control_flow_and_zero_values_are_wgsls() {
    assert_eq!(
        run("flows", &[10.0], 8),
        [7, 3, 4, 0x3f00_0000, u32::MAX, 7, 1, (-2i32) as u32]
    );
}

/// Each turn of a loop runs its body, then its continuing block, and ends where `break if` then holds: the body sees 0, 1, 2
/// and 3.
#[test]
fn a_loops_turn_is_its_body_and_then_its_continuing_block() {
    assert_eq!(run("turns", &[], 1), [123]);
}

/// WGSL divides an integer by zero to itself and leaves no remainder: -7 and 9.
#[test]
fn an_integer_divided_by_zero_is_itself() {
    let words = run("divisions", &[-7.0, 0.0, 9.0], 4);
    assert_eq!(words, [(-7i32) as u32, 0, 9, 0]);
}

/// `smoothstep` is zero below its first edge and one past its second: from 1 to 3, at 0, 2, 3 and 9.
#[test]
fn a_smooth_step_ends_at_its_edges() {
    let words = run("steps", &[0.0, 2.0, 3.0, 9.0], 4);
    assert_eq!(words, [0.0f32, 0.5, 1.0, 1.0].map(f32::to_bits));
}

/// A load outside its view reads zero.
#[test]
fn loads_outside_a_view_read_zero() {
    // x, y, z, layer, level.
    let inside = [1.0, 1.0, 1.0, 1.0, 0.0];
    assert_eq!(run("loads", &inside, 3), [100, 100, 100]);
    let cases: [([f32; 5], [u32; 3]); 9] = [
        ([-1.0, 0.0, 0.0, 0.0, 0.0], [0, 0, 0]),
        ([2.0, 0.0, 0.0, 0.0, 0.0], [0, 0, 0]),
        ([0.0, -1.0, 0.0, 0.0, 0.0], [0, 0, 0]),
        ([0.0, 2.0, 0.0, 0.0, 0.0], [0, 0, 0]),
        ([0.0, 0.0, -1.0, 0.0, 0.0], [100, 100, 0]),
        ([0.0, 0.0, 2.0, 0.0, 0.0], [100, 100, 0]),
        ([0.0, 0.0, 0.0, -1.0, 0.0], [100, 0, 100]),
        ([0.0, 0.0, 0.0, 2.0, 0.0], [100, 0, 100]),
        ([0.0, 0.0, 0.0, 0.0, 1.0], [0, 0, 0]),
    ];
    for (inputs, want) in cases {
        assert_eq!(run("loads", &inputs, 3), want, "{inputs:?}");
    }
    assert_eq!(
        run("loads", &[0.0, 0.0, 0.0, 0.0, -1.0], 3),
        [0, 0, 0],
        "level -1"
    );
}

/// A texture of `desc` holding `bytes` from its first level on, and its view of `view`.
fn filled(r: &mut Recorder, desc: TextureDesc, bytes: &[u8], view: TextureViewDesc) -> Id {
    let texture = r.create_texture(&desc).unwrap();
    let mut at = 0;
    for mip in 0..desc.mip_levels {
        let n = |v: u32| (v >> mip).max(1);
        let depth = match desc.dimension {
            TextureDimension::D3 => n(desc.depth_or_layers),
            _ => desc.depth_or_layers,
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

/// A view's level 0 is the texture's level the view begins at, and a 3D texture is sampled in
/// the slice its coordinate names.
///
/// `raised` views level 1 (2 by 2) of a 4 by 4 texture whose level 0 is white and whose level 1
/// holds red 10, 20, 30 and 40: a load at (1, 1) reads 40, and one at (3, 3), inside level 0 but
/// outside the view's level, reads zero. `slices` is 2 by 2 by 2, red 50 in slice 0 and 200 in
/// slice 1: a nearest sample at depth 0.75 reads slice 1, at 0.25 slice 0.
#[test]
fn loads_and_samples_read_the_views_own_level_and_slice() {
    let mut r = full();
    let out = buffer(&mut r, 128);
    let desc = |dimension, width, depth_or_layers, mip_levels| TextureDesc {
        dimension,
        format: Format::Rgba8Unorm,
        width,
        height: width,
        depth_or_layers,
        mip_levels,
        samples: 1,
        usage: TextureUsage::SAMPLE | TextureUsage::COPY_DST,
        cube: false,
        reinterpret: false,
    };
    let view = |dimension, base_mip| TextureViewDesc {
        format: Format::Rgba8Unorm,
        dimension,
        base_mip,
        mip_count: 1,
        base_layer: 0,
        layer_count: 1,
        stencil: false,
    };
    let mut levels = [255u8; 64].to_vec();
    levels.extend([10u8, 20, 30, 40].iter().flat_map(|&red| [red, 0, 0, 255]));
    let raised = filled(
        &mut r,
        desc(TextureDimension::D2, 4, 1, 2),
        &levels,
        view(ViewDimension::D2, 1),
    );
    let mut deep = [50u8, 0, 0, 255].repeat(4);
    deep.extend([200u8, 0, 0, 255].repeat(4));
    let slices = filled(
        &mut r,
        desc(TextureDimension::D3, 2, 2, 1),
        &deep,
        view(ViewDimension::D3, 0),
    );
    let nearest = r
        .create_sampler(&SamplerDesc {
            min: Filter::Nearest,
            mag: Filter::Nearest,
            mip: Filter::Nearest,
            address: [AddressMode::Clamp; 3],
            lod_range: [0.0f32.to_bits(), 32.0f32.to_bits()],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        })
        .unwrap();
    let entry_of = |binding: u32, resource| BindingEntry {
        binding,
        stages: StageSet::COMPUTE,
        resource,
    };
    let set = r
        .create_binding_set(&[
            entry_of(0, storage(&out, 128, true)),
            entry_of(16, BindingResource::Sampler(&nearest)),
            entry_of(35, BindingResource::Texture(&raised)),
            entry_of(36, BindingResource::Texture(&slices)),
        ])
        .unwrap();
    let s = shader(&mut r, "raised_and_slices");
    let program = r.create_program(&Program::Compute(&s)).unwrap();
    r.dispatch(&DispatchCall {
        program: &program,
        bindings: [Some(&set), None, None, None],
        immediates: &[],
        groups: DispatchGroups::Direct([1, 1, 1]),
    })
    .unwrap();
    assert!(r.violations.is_empty(), "{:?}", r.violations);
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
    let words: Vec<u32> = got
        .as_chunks::<4>()
        .0
        .iter()
        .map(|w| u32::from_le_bytes(*w))
        .collect();
    assert_eq!(words, [40, 0, 200, 50]);
}

/// WGSL's numeric built-in functions give their definitions' values: saturate(-0.25) 0, ceil(1.25) 2,
/// trunc(-1.75) -1, sqrt(16) 4, sin, cos and tan of 0 are 0, 1 and 0, exp(1) e, exp2(3) 8, log(8)
/// ln 8, log2(8) 3, pow(2, 10) 1024, dot((1, 2), (3, 4)) 11 and length((3, 4)) 5.
#[test]
fn numeric_built_in_functions_give_their_definitions() {
    let inputs = [-0.25, 1.25, -1.75, 16.0, 0.0, 1.0, 3.0, 8.0, 2.0, 10.0, 4.0];
    let want: [f32; 14] = [
        0.0,
        2.0,
        -1.0,
        4.0,
        0.0,
        1.0,
        0.0,
        core::f32::consts::E,
        8.0,
        core::f32::consts::LN_2 * 3.0,
        3.0,
        1024.0,
        11.0,
        5.0,
    ];
    let got = run("maths", &inputs, 14);
    for (i, (w, g)) in want.iter().zip(&got).enumerate() {
        let g = f32::from_bits(*g);
        assert!(
            (w - g).abs() <= 1e-5 * w.abs().max(1.0),
            "word {i}: {w}, the program gave {g}"
        );
    }
}
