//! What each operation of a program gives, by OpenGL's shading language (GLSL 4.50, sections 5 and 8): numbers the compiler does
//! not know go from a block through every operation into another, and are worked out again here.

use super::*;
use values::MesaShaderStage as S;

on_each_device! {
    ;
    each_operation_gives_what_the_language_says
    a_matrix_kept_by_rows_is_read_and_written_by_its_columns
}

/// The words of `buffer`.
pub(super) fn words<B: HostWindows>(gl: &Gl<B>, buffer: &Held<B>) -> Vec<u32> {
    let numbers = super::streamed::numbers(gl, buffer);
    numbers.into_iter().map(f32::to_bits).collect()
}

/// Runs `groups` groups, each of `local` invocations in a row, of `source`, a compute program whose block of storage is `buffer`.
pub(super) fn computed<B: HostWindows>(
    gl: &Gl<B>,
    source: &str,
    buffer: &Held<B>,
    local: u32,
    groups: u32,
) {
    let own = super::contexts::beside(gl);
    own.program(&Sources {
        compute: Some(source),
        ..Sources::default()
    });
    let group = GridInfo {
        variable_shared_mem: 0,
        work_dim: 1,
        block: [local, 1, 1],
        last_block: [0; 3],
        grid: [groups, 1, 1],
        grid_base: [0; 3],
        indirect: None,
        indirect_offset: 0,
        indirect_stride: 0,
        draw_count: 0,
        indirect_draw_count_offset: 0,
        indirect_draw_count: None,
    };
    // The first run, as the tests' compiler numbers the program's blocks, is refused.
    own.context.launch_grid(&group);
    own.context.set.borrow_mut().programs.blocks_after_images(0);
    let range = [ShaderBuffer {
        buffer: Some(buffer),
        buffer_offset: 0,
        buffer_size: buffer.template.width0,
    }];
    let stage = S::MESA_SHADER_COMPUTE;
    own.context
        .set_shader_buffers(stage, 0, 1, Some(&range), 0b1);
    own.context.launch_grid(&group);
    own.context.set_shader_buffers(stage, 0, 1, None, 0);
    own.context.destroy();
}

const A: [f32; 4] = [0.75, -2.5, 3.25, 8.0];
const B: [f32; 4] = [1.5, 2.0, -0.5, 4.0];
const D: [f32; 4] = [0.25, 0.5, 2.0, -1.0];
/// Two that differ in the last alone.
const P: [f32; 4] = [1.0, 2.0, 3.0, 4.0];
const Q: [f32; 4] = [1.0, 2.0, 3.0, 5.0];
/// Numbers beside those they are compared with: none, the same, the same with the other sign, and another.
const E: [f32; 4] = [f32::NAN, 1.0, -0.0, 3.25];
const F: [f32; 4] = [1.0, 1.0, 0.0, 3.0];
const I: [i32; 4] = [-7, 5, 1000, -2_000_000_000];
const J: [i32; 4] = [3, -2, 7, 100];
const U: [u32; 4] = [0xf0f0_1234, 5, 0, 0x8000_0000];
const V: [u32; 4] = [3, 9, 31, 2];
/// How far each is shifted.
const N: [u32; 4] = [1, 4, 31, 0];
/// Pairs of 16-bit floats: 0.75 and -2.5, then 3.25 and 8.
const H: [u32; 4] = [0xc100_3a00, 0x4800_4280, 7, 9];

/// The rows of numbers given.
const GIVEN_ROWS: usize = 13;
/// The names of the numbers in the program, in the order they are given in.
const GIVEN: &str = "
    vec4 a = uintBitsToFloat(given[0]), b = uintBitsToFloat(given[1]), d = uintBitsToFloat(given[2]);
    vec4 p = uintBitsToFloat(given[3]), q = uintBitsToFloat(given[4]);
    vec4 e = uintBitsToFloat(given[5]), f = uintBitsToFloat(given[6]);
    ivec4 i = ivec4(given[7]), j = ivec4(given[8]);
    uvec4 u = given[9], v = given[10], n = given[11], h = given[12];
    ivec4 ip = ivec4(p), iq = ivec4(q);
";

/// Four numbers an expression gives.
enum Gives {
    /// To a part in ten thousand, as a device works a function out.
    Floats([f32; 4]),
    Words([u32; 4]),
}

fn four<T: Copy, R>(a: [T; 4], of: impl Fn(T) -> R) -> [R; 4] {
    a.map(of)
}

fn both<T: Copy, U: Copy, R>(a: [T; 4], b: [U; 4], of: impl Fn(T, U) -> R) -> [R; 4] {
    std::array::from_fn(|k| of(a[k], b[k]))
}

fn signed(a: [i32; 4]) -> [u32; 4] {
    a.map(i32::cast_unsigned)
}

fn truths(a: [bool; 4]) -> [u32; 4] {
    a.map(u32::from)
}

/// `x` as OpenGL's `sign`: nought of nought.
fn sign(x: f32) -> f32 {
    if x == 0.0 { 0.0 } else { x.signum() }
}

/// Half a number and the power of two it is taken times: `frexp`.
fn parted(x: f32) -> (f32, i32) {
    let power = x.abs().log2().floor() as i32 + 1;
    (x / 2.0f32.powi(power), power)
}

/// The place of the highest bit that is not the sign's: `findMSB`.
fn highest(x: i32) -> i32 {
    let bits = if x < 0 { !x } else { x };
    31 - bits.leading_zeros() as i32
}

/// Every expression with four numbers, and what it gives.
fn expressions() -> Vec<(&'static str, Gives)> {
    use Gives::{Floats, Words};
    let (sum, product) = (
        |a: [f32; 4]| a.iter().sum::<f32>(),
        both(A, B, |a, b| a * b),
    );
    let mut all = vec![
        ("a + b", Floats(both(A, B, |a, b| a + b))),
        ("a - b", Floats(both(A, B, |a, b| a - b))),
        ("a * b", Floats(product)),
        ("a / b", Floats(both(A, B, |a, b| a / b))),
        ("1.0 / a", Floats(four(A, |a| 1.0 / a))),
        ("vec4(1.0 / a.y)", Floats([-0.4; 4])),
        ("-a", Floats(four(A, |a| -a))),
        ("abs(a)", Floats(four(A, f32::abs))),
        ("sign(e.wzyy * d.wwwy)", Floats([-1.0, 0.0, -1.0, 1.0])),
        ("sign(a)", Floats(four(A, sign))),
        ("min(a, b)", Floats(both(A, B, f32::min))),
        ("max(a, b)", Floats(both(A, B, f32::max))),
        (
            "clamp(a, d.wwww, d.zzzz)",
            Floats(four(A, |a| a.clamp(-1.0, 2.0))),
        ),
        ("floor(a)", Floats(four(A, f32::floor))),
        ("ceil(a)", Floats(four(A, f32::ceil))),
        ("fract(a)", Floats(four(A, |a| a - a.floor()))),
        ("trunc(a)", Floats(four(A, f32::trunc))),
        ("roundEven(a)", Floats(four(A, f32::round_ties_even))),
        (
            "mod(a, b)",
            Floats(both(A, B, |a, b| a - b * (a / b).floor())),
        ),
        ("sqrt(abs(a))", Floats(four(A, |a| a.abs().sqrt()))),
        (
            "inversesqrt(abs(a))",
            Floats(four(A, |a| a.abs().sqrt().recip())),
        ),
        ("exp2(a)", Floats(four(A, f32::exp2))),
        ("log2(abs(a))", Floats(four(A, |a| a.abs().log2()))),
        ("exp(d)", Floats(four(D, f32::exp))),
        ("log(abs(d))", Floats(four(D, |d| d.abs().ln()))),
        ("pow(abs(a), b)", Floats(both(A, B, |a, b| a.abs().powf(b)))),
        ("sin(a)", Floats(four(A, f32::sin))),
        ("cos(a)", Floats(four(A, f32::cos))),
        (
            "fma(a, b, d)",
            Floats(std::array::from_fn(|k| A[k] * B[k] + D[k])),
        ),
        (
            "mix(a, b, d)",
            Floats(std::array::from_fn(|k| A[k] * (1.0 - D[k]) + B[k] * D[k])),
        ),
        (
            "ldexp(a, ivec4(1, -1, 2, 0))",
            Floats([1.5, -1.25, 13.0, 8.0]),
        ),
        (
            "vec4(dot(a, b), dot(a.xyz, b.xyz), dot(a.xy, b.xy), length(d.xy))",
            Floats([
                sum(product),
                product[0] + product[1] + product[2],
                product[0] + product[1],
                (0.0625f32 + 0.25).sqrt(),
            ]),
        ),
        ("frexp(a, spare)", Floats(four(A, |a| parted(a).0))),
        ("vec4(frexp(a.y, spare.x))", Floats([-0.625; 4])),
        ("vec4(i)", Floats(four(I, |i| i as f32))),
        ("vec4(u)", Floats(four(U, |u| u as f32))),
        ("vec4(lessThan(a, b))", Floats([1.0, 1.0, 0.0, 0.0])),
        ("vec4(unpackHalf2x16(h.x), unpackHalf2x16(h.y))", Floats(A)),
        (
            "unpackUnorm4x8(u.x)",
            Floats([0x34, 0x12, 0xf0, 0xf0].map(|c| c as f32 / 255.0)),
        ),
        (
            "unpackSnorm4x8(u.x)",
            Floats([0x34, 0x12, -16, -16].map(|c| c as f32 / 127.0)),
        ),
        (
            "vec4(unpackUnorm2x16(u.x), unpackUnorm2x16(u.w))",
            Floats([4660.0 / 65535.0, 61680.0 / 65535.0, 0.0, 32768.0 / 65535.0]),
        ),
        // The word past the least is no less than -1.
        (
            "vec4(unpackSnorm2x16(u.x), unpackSnorm2x16(u.w))",
            Floats([4660.0 / 32767.0, -3856.0 / 32767.0, 0.0, -1.0]),
        ),
    ];
    let texel = "vec4(a.x, d.x, d.z, d.w)";
    let exact = [
        (
            "uvec4(packHalf2x16(a.xy), packHalf2x16(a.zw), packUnorm2x16(vec2(a.x, d.x)), packUnorm2x16(d.zw))",
            [H[0], H[1], 49151 | (16384 << 16), 65535],
        ),
        (
            "uvec4(packSnorm2x16(a.xy), packSnorm2x16(vec2(a.x, d.x)), packSnorm2x16(-d.xx), packSnorm2x16(a.wy * 0.0))",
            [24575 | (0x8001 << 16), 24575 | (8192 << 16), 0xe000_e000, 0],
        ),
        ("uvec4(ivec4(a))", signed([0, -2, 3, 8])),
        ("uvec4(abs(a))", [0, 2, 3, 8]),
        ("uvec4(i + j)", signed(both(I, J, i32::wrapping_add))),
        ("uvec4(i - j)", signed(both(I, J, i32::wrapping_sub))),
        ("uvec4(i * j)", signed(both(I, J, i32::wrapping_mul))),
        ("uvec4(i / j)", signed(both(I, J, |i, j| i / j))),
        (
            "uvec4(abs(i) % abs(j))",
            signed(both(I, J, |i, j| i.abs() % j.abs())),
        ),
        ("u / v", both(U, V, |u, v| u / v)),
        ("u % v", both(U, V, |u, v| u % v)),
        ("uvec4(-i)", signed(four(I, |i| -i))),
        ("uvec4(abs(i))", signed(four(I, i32::abs))),
        ("uvec4(sign(i))", signed(four(I, i32::signum))),
        ("uvec4(min(i, j))", signed(both(I, J, i32::min))),
        ("uvec4(max(i, j))", signed(both(I, J, i32::max))),
        ("min(u, v)", both(U, V, u32::min)),
        ("max(u, v)", both(U, V, u32::max)),
        ("uvec4(i << n)", signed(both(I, N, |i, n| i << n))),
        ("uvec4(i >> n)", signed(both(I, N, |i, n| i >> n))),
        ("u >> n", both(U, N, |u, n| u >> n)),
        ("u & v", both(U, V, |u, v| u & v)),
        ("u | v", both(U, V, |u, v| u | v)),
        ("u ^ v", both(U, V, |u, v| u ^ v)),
        ("~u", four(U, |u| !u)),
        ("uvec4(bitCount(u))", four(U, u32::count_ones)),
        (
            "uvec4(findMSB(u))",
            signed(four(U, |u| 31 - u.leading_zeros() as i32)),
        ),
        ("uvec4(findMSB(i))", signed(four(I, highest))),
        ("uvec4(findLSB(u))", [2, 0, u32::MAX, 31]),
        ("bitfieldReverse(u)", four(U, u32::reverse_bits)),
        ("bitfieldExtract(u, 4, 9)", four(U, |u| u >> 4 & 0x1ff)),
        (
            "uvec4(bitfieldExtract(i, 4, 9))",
            signed(four(I, |i| i << 19 >> 23)),
        ),
        (
            "bitfieldInsert(u, v, 3, 7)",
            both(U, V, |u, v| u & !(0x7f << 3) | (v & 0x7f) << 3),
        ),
        ("uvec4(equal(e, f))", truths(both(E, F, |e, f| e == f))),
        ("uvec4(notEqual(e, f))", truths(both(E, F, |e, f| e != f))),
        (
            "uvec4(greaterThanEqual(a, b))",
            truths(both(A, B, |a, b| a >= b)),
        ),
        ("uvec4(equal(i, ivec4(5)))", [0, 1, 0, 0]),
        ("uvec4(notEqual(i, ivec4(5)))", [1, 0, 1, 1]),
        ("uvec4(lessThan(i, j))", truths(both(I, J, |i, j| i < j))),
        (
            "uvec4(greaterThanEqual(i, j))",
            truths(both(I, J, |i, j| i >= j)),
        ),
        ("uvec4(lessThan(u, v))", truths(both(U, V, |u, v| u < v))),
        (
            "uvec4(greaterThanEqual(u, v))",
            truths(both(U, V, |u, v| u >= v)),
        ),
        (
            "uvec4(p.xy == q.xy, p.xyz == q.xyz, p == q, p.yw == q.yw)",
            [1, 1, 0, 0],
        ),
        (
            "uvec4(p.xy != q.xy, p.xyz != q.xyz, p != q, p.zyw != q.zyw)",
            [0, 0, 1, 1],
        ),
        (
            "uvec4(ip.xy == iq.xy, ip.xyz == iq.xyz, ip == iq, ip.yw == iq.yw)",
            [1, 1, 0, 0],
        ),
        (
            "uvec4(ip.xy != iq.xy, ip.xyz != iq.xyz, ip != iq, ip.zyw != iq.zyw)",
            [0, 0, 1, 1],
        ),
        (
            "uvec4(a.x < b.x ^^ a.z < b.z, a.x < b.x ^^ a.y < b.y, a.x < b.x && a.z < b.z, a.x < b.x || a.z < b.z)",
            [1, 0, 0, 1],
        ),
        ("uvec4(not(lessThan(a, b)))", [0, 0, 1, 1]),
        ("mix(u, v, lessThan(a, b))", [V[0], V[1], U[2], U[3]]),
        ("uvec4(powers(a))", signed(four(A, |a| parted(a).1))),
        ("uvec4(power(a.w), power(a.y), 0, 0)", [4, 2, 0, 0]),
        (
            "carried(u, v)",
            truths(both(U, V, |u, v| u.checked_add(v).is_none())),
        ),
        ("borrowed(u, v)", truths(both(U, V, |u, v| u < v))),
        (
            "high(u, u)",
            both(U, U, |u, v| ((u64::from(u) * u64::from(v)) >> 32) as u32),
        ),
        ("low(u, u)", both(U, U, u32::wrapping_mul)),
    ];
    all.extend(exact.map(|(text, words)| (text, Words(words))));
    for (text, want) in [
        ("packUnorm4x8", 191 | 64 << 8 | 255 << 16),
        ("packSnorm4x8", 95 | 32 << 8 | 127 << 16 | 0x81 << 24),
    ] {
        let text = format!("uvec4({text}({texel}))");
        all.push((text.leak(), Words([want; 4])));
    }
    all
}

/// Each operation on numbers and on vectors of them gives what the language says of it.
fn each_operation_gives_what_the_language_says<B: HostWindows>(gl: &Gl<B>) {
    let given: Vec<u32> = [A, self::B, D, P, Q, E, F]
        .map(|a| a.map(f32::to_bits))
        .into_iter()
        .chain([I, J].map(signed))
        .chain([U, V, N, H])
        .flatten()
        .collect();
    assert_eq!(given.len(), GIVEN_ROWS * 4);
    let all = expressions();
    let lines: String = all
        .iter()
        .enumerate()
        .map(|(k, (text, gives))| match gives {
            Gives::Floats(_) => format!("    made[{k}] = floatBitsToUint({text});\n"),
            Gives::Words(_) => format!("    made[{k}] = {text};\n"),
        })
        .collect();
    let source = format!(
        "#version 450
layout(local_size_x = 1) in;
layout(std430, binding = 0) buffer Block {{ uvec4 given[{GIVEN_ROWS}]; uvec4 made[{}]; }};
ivec4 powers(vec4 x) {{ ivec4 of; vec4 rest = frexp(x, of); return of; }}
int power(float x) {{ int of; float rest = frexp(x, of); return of; }}
uvec4 carried(uvec4 x, uvec4 y) {{ uvec4 over; uvec4 rest = uaddCarry(x, y, over); return over; }}
uvec4 borrowed(uvec4 x, uvec4 y) {{ uvec4 under; uvec4 rest = usubBorrow(x, y, under); return under; }}
uvec4 high(uvec4 x, uvec4 y) {{ uvec4 over, rest; umulExtended(x, y, over, rest); return over; }}
uvec4 low(uvec4 x, uvec4 y) {{ uvec4 over, rest; umulExtended(x, y, over, rest); return rest; }}
void main() {{
    ivec4 spare;
{GIVEN}{lines}}}",
        all.len()
    );
    let made = vec![0xaaaa_aaaa; all.len() * 4];
    let words_of = [given, made].concat();
    let block = gl.buffer(
        &words_of
            .iter()
            .flat_map(|w| w.to_le_bytes())
            .collect::<Vec<_>>(),
    );
    computed(gl, &source, &block, 1, 1);
    let got = words(gl, &block).split_off(GIVEN_ROWS * 4);
    let mut wrong = Vec::new();
    for ((text, want), got) in all.iter().zip(got.as_chunks::<4>().0) {
        let (right, want) = match want {
            Gives::Words(want) => (got == want, format!("{want:x?}")),
            Gives::Floats(want) => {
                let near = |(got, want): (&u32, &f32)| {
                    (f32::from_bits(*got) - want).abs() <= 1e-4 * want.abs().max(1.0)
                };
                (got.iter().zip(want).all(near), format!("{want:?}"))
            }
        };
        if !right {
            let floats = got.map(f32::from_bits);
            wrong.push(format!("{text}: {got:x?} {floats:?}, not {want}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    gl.ok();
}

/// A matrix a block keeps row by row gives its columns and its products, and takes a whole one, a column and a component into
/// their places in its rows, leaving what lies between.
fn a_matrix_kept_by_rows_is_read_and_written_by_its_columns<B: HostWindows>(gl: &Gl<B>) {
    let source = "#version 450
layout(local_size_x = 1) in;
layout(std430, row_major, binding = 0) buffer Block {
    mat3x2 m; mat3x2 whole; mat3x2 parts;
    vec2 column; vec2 product; vec2 mixed; float one; float other;
};
void main() {
    column = m[1];
    product = m * vec3(1.0, 10.0, 100.0);
    mixed = vec2(m[2].y, m[0].x);
    one = m[2][1];
    other = 7.0;
    whole = m * 2.0;
    parts[1] = vec2(70.0, 80.0);
    parts[2].y = 90.0;
}";
    let floats = |values: &[f32]| {
        values
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<_>>()
    };
    // Two rows of three numbers and one between, for each of the three; then what is worked out.
    let block = gl.buffer(&floats(
        &[
            &[1.0, 2.0, 3.0, -1.0, 4.0, 5.0, 6.0, -2.0][..],
            &[-3.0; 16],
            &[-4.0; 8],
        ]
        .concat(),
    ));
    computed(gl, source, &block, 1, 1);
    let want = [
        [1.0, 2.0, 3.0, -1.0, 4.0, 5.0, 6.0, -2.0],
        [2.0, 4.0, 6.0, -3.0, 8.0, 10.0, 12.0, -3.0],
        [-3.0, 70.0, -3.0, -3.0, -3.0, 80.0, 90.0, -3.0],
        [2.0, 5.0, 321.0, 654.0, 6.0, 1.0, 6.0, 7.0],
    ];
    assert_eq!(super::streamed::numbers(gl, &block), want.concat());
    gl.ok();
}
