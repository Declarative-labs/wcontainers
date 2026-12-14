//! The program evaluator's operators, stated by WGSL's rules with Rust's own arithmetic as the
//! reference: comparisons and arithmetic of each scalar type, bitwise operators and shifts, a
//! component-wise `select`, `all` and `any`, `fract` and `inverseSqrt`, a read of the invocation's
//! own earlier write, matrices, arrays and signed texels read from where they are held; `sign`,
//! `step`, `normalize`, `cross` and `smoothstep`.

use crate::Recorder;
use crate::recorder::full;
use wcontainers_gpu::{draw::*, format::*, resource::*, shader::*, *};

const PROGRAM: &str = "
struct Given {
    f: vec4<f32>,
    i: vec4<i32>,
    u: vec4<u32>,
    g: vec4<f32>,
    m2: mat2x2<f32>,
    m3: mat3x3<f32>,
    a: array<f32, 3>,
}
@group(0) @binding(1) var<storage, read> given: Given;
@group(0) @binding(0) var<storage, read_write> out: array<u32>;
@group(0) @binding(33) var signed_texels: texture_2d<i32>;

fn compare_f(at: u32, a: f32, b: f32) {
    out[at] = u32(a == b);
    out[at + 1u] = u32(a != b);
    out[at + 2u] = u32(a < b);
    out[at + 3u] = u32(a <= b);
    out[at + 4u] = u32(a > b);
    out[at + 5u] = u32(a >= b);
}
fn compare_i(at: u32, a: i32, b: i32) {
    out[at] = u32(a == b);
    out[at + 1u] = u32(a != b);
    out[at + 2u] = u32(a < b);
    out[at + 3u] = u32(a <= b);
    out[at + 4u] = u32(a > b);
    out[at + 5u] = u32(a >= b);
}
fn compare_u(at: u32, a: u32, b: u32) {
    out[at] = u32(a == b);
    out[at + 1u] = u32(a != b);
    out[at + 2u] = u32(a < b);
    out[at + 3u] = u32(a <= b);
    out[at + 4u] = u32(a > b);
    out[at + 5u] = u32(a >= b);
}
fn compare_b(at: u32, a: bool, b: bool) {
    out[at] = u32(a == b);
    out[at + 1u] = u32(a != b);
}

@compute @workgroup_size(1, 1, 1) fn operators() {
    let f = given.f;
    let i = given.i;
    let u = given.u;
    let g = given.g;
    compare_f(0u, f.x, f.y);
    compare_f(6u, f.z, f.w);
    compare_f(12u, f.y, f.x);
    compare_i(18u, i.x, i.y);
    compare_i(24u, i.z, i.z);
    compare_i(30u, i.y, i.x);
    compare_u(36u, u.x, u.y);
    compare_u(42u, u.z, u.z);
    compare_u(48u, u.y, u.x);
    compare_b(54u, f.x > f.y, i.x < i.y);
    compare_b(56u, f.x > f.y, i.x > i.y);
    out[58] = bitcast<u32>(f.x % f.y);
    out[59] = bitcast<u32>(-f.x);
    out[60] = bitcast<u32>(i.x * i.y);
    out[61] = bitcast<u32>(i.x & i.z);
    out[62] = bitcast<u32>(i.x | i.z);
    out[63] = bitcast<u32>(i.x ^ i.z);
    out[64] = bitcast<u32>(i.x << u.z);
    out[65] = bitcast<u32>(i.x >> u.w);
    out[66] = u.x - u.y;
    out[67] = u.y - u.x;
    out[68] = u.x | u.y;
    out[69] = u.x ^ u.y;
    let picked = select(vec2<u32>(10u, 20u), vec2<u32>(30u, 40u), vec2<bool>((f.x > f.y), (f.x < f.y)));
    out[70] = picked.x;
    out[71] = picked.y;
    out[72] = u32(all(vec2<bool>((f.x > f.y), (i.x < i.y))));
    out[73] = u32(all(vec2<bool>((f.x > f.y), (i.x > i.y))));
    out[74] = u32(any(vec2<bool>((f.x < f.y), (i.x > i.y))));
    out[75] = u32(any(vec2<bool>((f.x < f.y), (i.x < i.y))));
    out[76] = bitcast<u32>(fract(g.x));
    out[77] = bitcast<u32>(inverseSqrt(g.y));
    out[78] = u.y + 1u;
    out[79] = out[78] + 1u;
    out[80] = bitcast<u32>(given.m2[1].x);
    out[81] = bitcast<u32>(given.m2[1].y);
    let column = given.m2[0];
    out[82] = bitcast<u32>(column.y);
    out[83] = bitcast<u32>(given.m3[1].z);
    let m3 = given.m3;
    out[84] = bitcast<u32>(m3[2].x);
    let m2 = given.m2;
    out[85] = bitcast<u32>(m2[1].y);
    let a = given.a;
    out[86] = bitcast<u32>(a[2]);
    out[87] = bitcast<u32>(textureLoad(signed_texels, vec2<i32>(0, 0), 0).x);
    let three = vec3<f32>(g.x, g.y, g.z);
    out[88] = bitcast<u32>(three.z);
    out[89] = bitcast<u32>(sign(g.w));
    out[90] = bitcast<u32>(sign(f.y));
    out[91] = bitcast<u32>(step(g.z, g.x));
    out[92] = bitcast<u32>(step(g.z, g.z));
    out[93] = bitcast<u32>(step(g.z, g.y));
    let unit = normalize(vec3<f32>(f.z, g.y, g.w));
    out[94] = bitcast<u32>(unit.x);
    out[95] = bitcast<u32>(unit.y);
    out[96] = bitcast<u32>(unit.z);
    let across = cross(given.m3[0], given.m3[1]);
    out[97] = bitcast<u32>(across.x);
    out[98] = bitcast<u32>(across.y);
    out[99] = bitcast<u32>(across.z);
    out[100] = bitcast<u32>(smoothstep(0.0, 1.0, g.z * 0.5));
    out[101] = bitcast<u32>(given.m2[0].y);
    let second = given.m2[1];
    out[102] = bitcast<u32>(second.x);
}
";

/// The words [`PROGRAM`]'s `operators` writes, for the inputs of the test below.
const WORDS: usize = 103;

/// The six comparisons of `a` with `b` (==, !=, <, <=, >, >=) as WGSL's `u32` of a bool.
fn six<T: PartialOrd>(a: T, b: T) -> [u32; 6] {
    [a == b, a != b, a < b, a <= b, a > b, a >= b].map(u32::from)
}

/// Every word the operators give, computed by Rust for f (5.5, -2, 3, 3), i (-7, 3, 12, 0), u (12,
/// 10, 4, 1), g (-1.25, 4, 0.5, 0), m2 of columns (1, 2) and (3, 4), m3 of columns (5, 6, 7),
/// (8, 9, 10) and (11, 12, 13), a (20, 21, 22) and a signed texel of red -3.
///
/// WGSL's `%` of floats is `x - y * trunc(x / y)`, which Rust's `%` is; integer arithmetic wraps;
/// `>>` of a signed integer keeps its sign; `select(f, t, c)` takes `t` where `c` holds; `fract(x)`
/// is `x - floor(x)`.
#[test]
fn operators_give_what_wgsl_defines() {
    let mut r = full();
    let usage = BufferUsage::STORAGE | BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let make = |r: &mut Recorder, size: u64, usage: BufferUsage| {
        r.create_buffer(&BufferDesc {
            size,
            usage,
            intent: MapIntent::Rarely,
        })
        .unwrap()
    };
    let out = make(&mut r, 4 * WORDS as u64, usage | BufferUsage::READ_BACK);
    let given = make(&mut r, 144, usage);
    let mut bytes: Vec<u8> = Vec::new();
    let floats =
        |bytes: &mut Vec<u8>, v: &[f32]| bytes.extend(v.iter().flat_map(|x| x.to_le_bytes()));
    floats(&mut bytes, &[5.5, -2.0, 3.0, 3.0]);
    bytes.extend([-7i32, 3, 12, 0].iter().flat_map(|x| x.to_le_bytes()));
    bytes.extend([12u32, 10, 4, 1].iter().flat_map(|x| x.to_le_bytes()));
    floats(&mut bytes, &[-1.25, 4.0, 0.5, 0.0]);
    floats(&mut bytes, &[1.0, 2.0, 3.0, 4.0]);
    floats(
        &mut bytes,
        &[
            5.0, 6.0, 7.0, 0.0, 8.0, 9.0, 10.0, 0.0, 11.0, 12.0, 13.0, 0.0,
        ],
    );
    floats(&mut bytes, &[20.0, 21.0, 22.0, 0.0]);
    assert_eq!(bytes.len(), 144);
    r.write_buffer(&given, 0, &bytes, WriteMode::Ordered);
    let texels = r
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Sint,
            width: 1,
            height: 1,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::SAMPLE | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    r.write_texture(
        &TextureRegion {
            texture: &texels,
            mip: 0,
            layer: 0,
            origin: Origin { x: 0, y: 0, z: 0 },
            stencil: false,
        },
        Extent {
            width: 1,
            height: 1,
            depth_or_layers: 1,
        },
        &[253, 0, 0, 255],
        4,
        1,
        WriteMode::Ordered,
    );
    let view = r
        .create_view(
            &texels,
            &TextureViewDesc {
                format: Format::Rgba8Sint,
                dimension: ViewDimension::D2,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            },
        )
        .unwrap();
    let entry = |binding: u32, resource| BindingEntry {
        binding,
        stages: StageSet::COMPUTE,
        resource,
    };
    let storage = |buffer, size, writable| BindingResource::StorageBuffer {
        range: BufferRange {
            buffer,
            offset: 0,
            size,
        },
        writable,
    };
    let set = r
        .create_binding_set(&[
            entry(0, storage(&out, 4 * WORDS as u64, true)),
            entry(1, storage(&given, 144, false)),
            entry(33, BindingResource::Texture(&view)),
        ])
        .unwrap();
    let module = naga::front::wgsl::parse_str(PROGRAM).unwrap();
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap();
    let shader = r
        .create_shader(&ShaderModule {
            module,
            info,
            entry_point: "operators".into(),
            stage: ShaderStage::Compute,
            key: *blake3::hash(b"operators").as_bytes(),
        })
        .unwrap();
    let program = r.create_program(&Program::Compute(&shader)).unwrap();
    r.dispatch(&DispatchCall {
        program: &program,
        bindings: [Some(&set), None, None, None],
        immediates: &[],
        groups: DispatchGroups::Direct([1, 1, 1]),
    })
    .unwrap();
    assert_eq!(r.violations, Vec::<String>::new());
    let mut got = vec![0; 4 * WORDS];
    r.read_back_now(
        &ReadSource::Buffer {
            buffer: &out,
            offset: 0,
            size: 4 * WORDS as u64,
        },
        &mut got,
    )
    .unwrap();
    let got: Vec<u32> = got
        .as_chunks::<4>()
        .0
        .iter()
        .map(|w| u32::from_le_bytes(*w))
        .collect();

    let (f, i, u) = (
        [5.5f32, -2.0, 3.0, 3.0],
        [-7i32, 3, 12, 0],
        [12u32, 10, 4, 1],
    );
    let mut want: Vec<u32> = Vec::new();
    for (a, b) in [(f[0], f[1]), (f[2], f[3]), (f[1], f[0])] {
        want.extend(six(a, b));
    }
    for (a, b) in [(i[0], i[1]), (i[2], i[2]), (i[1], i[0])] {
        want.extend(six(a, b));
    }
    for (a, b) in [(u[0], u[1]), (u[2], u[2]), (u[1], u[0])] {
        want.extend(six(a, b));
    }
    let (fg, il, ig) = (f[0] > f[1], i[0] < i[1], i[0] > i[1]);
    want.extend([fg == il, fg != il, fg == ig, fg != ig].map(u32::from));
    want.extend([
        (f[0] % f[1]).to_bits(),
        (-f[0]).to_bits(),
        i[0].wrapping_mul(i[1]) as u32,
        (i[0] & i[2]) as u32,
        (i[0] | i[2]) as u32,
        (i[0] ^ i[2]) as u32,
        i[0].wrapping_shl(u[2]) as u32,
        i[0].wrapping_shr(u[3]) as u32,
        u[0].wrapping_sub(u[1]),
        u[1].wrapping_sub(u[0]),
        u[0] | u[1],
        u[0] ^ u[1],
    ]);
    // select: component x's condition holds, y's does not.
    want.extend([30, 20]);
    want.extend([u32::from(fg && il), u32::from(fg && ig)]);
    want.extend([u32::from(!fg || ig), u32::from(!fg || il)]);
    want.extend([
        (-1.25f32 - (-1.25f32).floor()).to_bits(),
        (1.0 / 4.0f32.sqrt()).to_bits(),
        u[1] + 1,
        u[1] + 2,
    ]);
    want.extend([3.0f32, 4.0, 2.0, 10.0, 11.0, 4.0, 22.0].map(f32::to_bits));
    want.push(-3i32 as u32);
    want.push(0.5f32.to_bits());
    // sign of 0 and of -2; step(0.5, x) for x -1.25, 0.5 and 4: 0 below the edge, 1 from it on.
    want.extend([0.0f32, -1.0, 0.0, 1.0, 1.0].map(f32::to_bits));
    // normalize((3, 4, 0)); cross((5, 6, 7), (8, 9, 10)); smoothstep(0, 1, 0.25) = t t (3 - 2 t).
    want.extend([3.0f32 / 5.0, 4.0 / 5.0, 0.0].map(f32::to_bits));
    want.extend(
        [
            6.0f32 * 10.0 - 7.0 * 9.0,
            7.0 * 8.0 - 5.0 * 10.0,
            5.0 * 9.0 - 6.0 * 8.0,
        ]
        .map(f32::to_bits),
    );
    want.push((0.25f32 * 0.25 * (3.0 - 2.0 * 0.25)).to_bits());
    // m2's first column's second float, and its second column read whole: 2 and 3.
    want.extend([2.0f32, 3.0].map(f32::to_bits));
    assert_eq!(want.len(), WORDS);
    for (k, (g, w)) in got.iter().zip(&want).enumerate() {
        assert_eq!(g, w, "word {k}");
    }
}

const EDITED: &str = "
@group(0) @binding(0) var<storage, read_write> out: array<u32>;
@group(0) @binding(1) var<storage, read> given: vec4<f32>;
@group(0) @binding(2) var<storage, read_write> signed_out: array<i32>;
@group(0) @binding(32) var probe_texture: texture_2d<f32>;

fn not_number(x: f32) -> bool {
    return x != x;
}
fn not_numbers(x: vec2<f32>) -> vec2<bool> {
    return x != x;
}
fn endless(x: f32) -> bool {
    return x != x;
}
@compute @workgroup_size(1) fn classes() {
    let g = given;
    out[0] = u32(not_number(g.x));
    out[1] = u32(not_number(g.y));
    out[2] = u32(not_number(g.z));
    out[3] = u32(not_number(g.w));
    out[4] = u32(endless(g.x));
    out[5] = u32(endless(g.y));
    out[6] = u32(endless(g.z));
    out[7] = u32(endless(g.w));
    let two = not_numbers(vec2<f32>(g.x, g.z));
    out[8] = u32(two.x);
    out[9] = u32(two.y);
}
@compute @workgroup_size(1) fn signed_store() {
    signed_out[0] = i32(given.z) * -7i;
    signed_out[1] = -i32(given.z);
}
@compute @workgroup_size(1) fn absolute() {
    out[0] = bitcast<u32>(abs(given.z * -1.5));
    out[1] = bitcast<u32>(abs(i32(given.z) * -2i));
    out[2] = bitcast<u32>(abs(given.z));
}
@compute @workgroup_size(1) fn literal() {
    out[0] = bitcast<u32>(i32(given.z) * -5i);
}
@compute @workgroup_size(1) fn reinterpret() {
    out[0] = bitcast<u32>(bitcast<i32>(given.z));
}
@compute @workgroup_size(1) fn texel() {
    out[0] = bitcast<u32>(textureLoad(probe_texture, vec2<i32>(0, 0), 0).x);
}
@compute @workgroup_size(1) fn unset() {
    var z: i32;
    out[0] = bitcast<u32>(z);
}
@compute @workgroup_size(1) fn numbered(@builtin(global_invocation_id) g: vec3<u32>) {
    out[0] = g.x;
}
";

/// Runs `entry` of [`EDITED`], changed by `edit` after it is checked, over `given` (NaN, infinity,
/// 3, negative infinity): the ten words it writes to `out` then the two to `signed_out`, and the
/// violations recorded.
fn run_edited(entry: &str, edit: &dyn Fn(&mut naga::Module)) -> (Vec<u32>, Vec<String>) {
    let mut r = full();
    let make = |r: &mut Recorder, size: u64| {
        r.create_buffer(&BufferDesc {
            size,
            usage: BufferUsage::STORAGE
                | BufferUsage::COPY_SRC
                | BufferUsage::COPY_DST
                | BufferUsage::READ_BACK,
            intent: MapIntent::Rarely,
        })
        .unwrap()
    };
    let out = make(&mut r, 40);
    let given = make(&mut r, 16);
    let signed = make(&mut r, 8);
    let values = [f32::NAN, f32::INFINITY, 3.0, f32::NEG_INFINITY];
    let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
    r.write_buffer(&given, 0, &bytes, WriteMode::Ordered);
    let texture = r
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D2,
            format: Format::Rgba8Unorm,
            width: 1,
            height: 1,
            depth_or_layers: 1,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::SAMPLE | TextureUsage::COPY_DST,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    let view = r
        .create_view(
            &texture,
            &TextureViewDesc {
                format: Format::Rgba8Unorm,
                dimension: ViewDimension::D2,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            },
        )
        .unwrap();
    let storage = |buffer, size, writable| BindingResource::StorageBuffer {
        range: BufferRange {
            buffer,
            offset: 0,
            size,
        },
        writable,
    };
    let entry_of = |binding: u32, resource| BindingEntry {
        binding,
        stages: StageSet::COMPUTE,
        resource,
    };
    let set = r
        .create_binding_set(&[
            entry_of(0, storage(&out, 40, true)),
            entry_of(1, storage(&given, 16, false)),
            entry_of(2, storage(&signed, 8, true)),
            entry_of(32, BindingResource::Texture(&view)),
        ])
        .unwrap();
    let mut module = naga::front::wgsl::parse_str(EDITED).unwrap();
    let info = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap();
    edit(&mut module);
    let shader = r
        .create_shader(&ShaderModule {
            module,
            info,
            entry_point: entry.into(),
            stage: ShaderStage::Compute,
            key: *blake3::hash(entry.as_bytes()).as_bytes(),
        })
        .unwrap();
    let program = r.create_program(&Program::Compute(&shader)).unwrap();
    let _ = r.dispatch(&DispatchCall {
        program: &program,
        bindings: [Some(&set), None, None, None],
        immediates: &[],
        groups: DispatchGroups::Direct([1, 1, 1]),
    });
    let violations = r.violations.clone();
    let mut got = vec![0; 48];
    for (buffer, at, size) in [(&out, 0, 40), (&signed, 40, 8)] {
        r.read_back_now(
            &ReadSource::Buffer {
                buffer,
                offset: 0,
                size,
            },
            &mut got[at..at + size as usize],
        )
        .unwrap();
    }
    let words = got
        .as_chunks::<4>()
        .0
        .iter()
        .map(|w| u32::from_le_bytes(*w))
        .collect();
    (words, violations)
}

/// The function `name` of a module.
fn function<'m>(m: &'m mut naga::Module, name: &str) -> &'m mut naga::Function {
    m.functions
        .iter_mut()
        .map(|(_, f)| f)
        .find(|f| f.name.as_deref() == Some(name))
        .unwrap_or_else(|| panic!("{name}"))
}

/// The entry point `name`'s function.
fn entry_function<'m>(m: &'m mut naga::Module, name: &str) -> &'m mut naga::Function {
    &mut m
        .entry_points
        .iter_mut()
        .find(|e| e.name == name)
        .unwrap_or_else(|| panic!("{name}"))
        .function
}

/// SPIR-V's `OpIsNan` and `OpIsInf` (naga's relational `IsNan` and `IsInf`, which WGSL does not
/// spell: `x != x` changed to them here) give each component's IEEE 754 class: NaN alone is not a
/// number, the two infinities alone are infinite.
#[test]
fn is_nan_and_is_inf_give_each_components_class() {
    let classify = |m: &mut naga::Module| {
        for (name, fun) in [
            ("not_number", naga::RelationalFunction::IsNan),
            ("not_numbers", naga::RelationalFunction::IsNan),
            ("endless", naga::RelationalFunction::IsInf),
        ] {
            let f = function(m, name);
            for (_, e) in f.expressions.iter_mut() {
                if let naga::Expression::Binary {
                    op: naga::BinaryOperator::NotEqual,
                    left,
                    ..
                } = *e
                {
                    *e = naga::Expression::Relational {
                        fun,
                        argument: left,
                    };
                }
            }
        }
    };
    let (words, violations) = run_edited("classes", &classify);
    assert_eq!(violations, Vec::<String>::new());
    // NaN, infinity, 3, negative infinity; then (NaN, 3).
    assert_eq!(words[..10], [1, 0, 0, 0, 0, 1, 0, 1, 1, 0]);
}

/// A signed integer stored into a buffer of `i32` is held as its two's complement bits: 3 times -7,
/// and -3.
#[test]
fn a_signed_store_holds_twos_complement_bits() {
    let (words, violations) = run_edited("signed_store", &|_| {});
    assert_eq!(violations, Vec::<String>::new());
    assert_eq!(words[10..], [(-21i32) as u32, (-3i32) as u32]);
}

/// `abs` gives each value's magnitude: of 3 times -1.5, of 3 times -2, and of 3 itself.
#[test]
fn abs_gives_the_magnitude() {
    let (words, violations) = run_edited("absolute", &|_| {});
    assert_eq!(violations, Vec::<String>::new());
    assert_eq!(words[..3], [4.5f32.to_bits(), 6, 3.0f32.to_bits()]);
}

/// WGSL's abstract integers are `i32` where a type is needed: a literal of one (as a module
/// changed after it was checked may hold) multiplies as `i32` does (3 times -5).
#[test]
fn an_abstract_integer_literal_is_an_i32() {
    let abstract_five = |m: &mut naga::Module| {
        for (_, e) in entry_function(m, "literal").expressions.iter_mut() {
            if let naga::Expression::Literal(naga::Literal::I32(v)) = *e {
                *e = naga::Expression::Literal(naga::Literal::AbstractInt(i64::from(v)));
            }
        }
    };
    let (words, violations) = run_edited("literal", &abstract_five);
    assert_eq!(violations, Vec::<String>::new());
    assert_eq!(words[0], (-15i32) as u32);
}

/// What a checked module never holds is refused by name when it runs, the device lost: a bitcast to
/// `bool`, a texel load from a value that is no texture (its coordinates), the zero value of an
/// abstract integer, a `break` outside any loop, and a compute input this back end does not make.
#[test]
fn what_a_checked_module_never_holds_is_refused_by_name() {
    let to_bool = |m: &mut naga::Module| {
        for (_, e) in entry_function(m, "reinterpret").expressions.iter_mut() {
            if let naga::Expression::As {
                kind: naga::ScalarKind::Sint,
                convert: None,
                expr,
            } = *e
            {
                *e = naga::Expression::As {
                    kind: naga::ScalarKind::Bool,
                    convert: None,
                    expr,
                };
            }
        }
    };
    assert_eq!(run_edited("reinterpret", &to_bool).1, ["bitcast to Bool"]);
    let from_coordinates = |m: &mut naga::Module| {
        for (_, e) in entry_function(m, "texel").expressions.iter_mut() {
            if let naga::Expression::ImageLoad {
                ref mut image,
                coordinate,
                ..
            } = *e
            {
                *image = coordinate;
            }
        }
    };
    assert_eq!(
        run_edited("texel", &from_coordinates).1,
        ["load from Vector { size: Bi, scalar: Scalar { kind: Sint, width: 4 } }"]
    );
    let abstract_zero = |m: &mut naga::Module| {
        let ty = m.types.insert(
            naga::Type {
                name: None,
                inner: naga::TypeInner::Scalar(naga::Scalar::ABSTRACT_INT),
            },
            naga::Span::UNDEFINED,
        );
        let f = entry_function(m, "unset");
        for (_, local) in f.local_variables.iter_mut() {
            local.ty = ty;
            local.init = None;
        }
    };
    assert_eq!(
        run_edited("unset", &abstract_zero).1,
        ["scalar kind AbstractInt"]
    );
    let stray_break = |m: &mut naga::Module| {
        let mut body = naga::Block::new();
        body.push(naga::Statement::Break, naga::Span::UNDEFINED);
        entry_function(m, "literal").body = body;
    };
    assert_eq!(
        run_edited("literal", &stray_break).1,
        ["break outside a loop"]
    );
    let subgroup = |m: &mut naga::Module| {
        entry_function(m, "numbered").arguments[0].binding =
            Some(naga::Binding::BuiltIn(naga::BuiltIn::SubgroupSize));
    };
    assert_eq!(
        run_edited("numbered", &subgroup).1,
        ["compute input BuiltIn(SubgroupSize)"]
    );
}
