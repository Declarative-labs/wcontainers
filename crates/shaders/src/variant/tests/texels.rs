//! Typed buffers and storage textures read and written through words (`variant/texel.rs`), beside each
//! format's conversion by Direct3D's rules (functional specification, 3.2.3), worked out here from the
//! format's name.

use super::pulled::{Held, bits_at, bytes, converted};
use super::*;
use crate::variant::texel::{TexelBuffer, TexelPlace};
use naga::{AtomicFunction, ScalarKind};
use wcontainers_gpu::format::Format as F;

/// Every format a typed view takes.
const FORMATS: [F; 48] = [
    F::R8Unorm,
    F::R8Snorm,
    F::R8Uint,
    F::R8Sint,
    F::A8Unorm,
    F::R16Unorm,
    F::R16Snorm,
    F::R16Uint,
    F::R16Sint,
    F::R16Float,
    F::Rg8Unorm,
    F::Rg8Snorm,
    F::Rg8Uint,
    F::Rg8Sint,
    F::R32Uint,
    F::R32Sint,
    F::R32Float,
    F::Rg16Unorm,
    F::Rg16Snorm,
    F::Rg16Uint,
    F::Rg16Sint,
    F::Rg16Float,
    F::Rgba8Unorm,
    F::Rgba8Snorm,
    F::Rgba8Uint,
    F::Rgba8Sint,
    F::Bgra8Unorm,
    F::Bgrx8Unorm,
    F::Rgb10a2Unorm,
    F::Rgb10a2Uint,
    F::Rg11b10Float,
    F::Rg32Uint,
    F::Rg32Sint,
    F::Rg32Float,
    F::Rgba16Unorm,
    F::Rgba16Snorm,
    F::Rgba16Uint,
    F::Rgba16Sint,
    F::Rgba16Float,
    F::Rgb32Uint,
    F::Rgb32Sint,
    F::Rgb32Float,
    F::Rgba32Uint,
    F::Rgba32Sint,
    F::Rgba32Float,
    // Formats twice, so that a view made after another of its kind is its own.
    F::R8Unorm,
    F::R16Uint,
    F::R32Float,
];

/// A format's fields by its name, as its letters and widths follow each other from bit 0 up: what they
/// hold, each one's channel, first bit and width, and the element's size in bytes.
fn stored(format: F) -> (Held, Vec<(usize, usize, usize)>, usize) {
    let name = format!("{format:?}").to_lowercase();
    let kinds = [
        ("unorm", Held::Unorm),
        ("snorm", Held::Snorm),
        ("uint", Held::Uint),
        ("sint", Held::Sint),
        ("float", Held::Float),
    ];
    let (rest, held) = kinds
        .into_iter()
        .find_map(|(end, held)| Some((name.strip_suffix(end)?, held)))
        .expect("a kind");
    let (mut fields, mut at) = (Vec::new(), 0);
    let mut letters: Vec<char> = Vec::new();
    let mut digits = String::new();
    for c in rest.chars().chain([' ']) {
        if c.is_ascii_digit() {
            digits.push(c);
            continue;
        }
        if !digits.is_empty() {
            let width = digits.parse::<usize>().expect("a width");
            for letter in letters.drain(..) {
                if let Some(channel) = "rgba".find(letter) {
                    fields.push((channel, at, width));
                }
                at += width;
            }
            digits.clear();
        }
        letters.push(c);
    }
    (held, fields, at / 8)
}

fn scalar_of(held: Held) -> Scalar {
    match held {
        Held::Uint => Scalar::U32,
        Held::Sint => Scalar::I32,
        _ => Scalar::F32,
    }
}

/// A value of the scalar kind `kind` with the bits `bits`.
fn of_bits(kind: ScalarKind, bits: [u32; 4]) -> Value {
    parts(|b| Value::Scalar(kind, [b; crate::evaluator::LANES]), &bits)
}

const WORDS: &str = "words";

/// A view of `format` in a module of its own, declared by the program as `declared`, its words atomic as
/// `atomic` says, with each function `made` makes of it.
fn view(
    format: F,
    declared: ScalarKind,
    atomic: Option<Scalar>,
    place: TexelPlace,
    made: impl Fn(&mut TexelBuffer, &mut Module, &mut Reflection),
) -> Program {
    let mut p = program(
        ShaderStage::Compute,
        &[],
        "@compute @workgroup_size(1) fn main() {}",
    );
    let layout = TexelBuffer::layout(format).unwrap_or_else(|e| panic!("{format:?}: {e}"));
    let m = &mut p.module;
    let (ty, space) = match place {
        TexelPlace::Texture => {
            let image = TypeInner::Image {
                dim: naga::ImageDimension::D2,
                arrayed: false,
                class: ImageClass::Sampled {
                    kind: TexelBuffer::view_kind(&layout),
                    multi: false,
                },
            };
            let ty = Type {
                name: None,
                inner: image,
            };
            (m.types.insert(ty, Span::UNDEFINED), AddressSpace::Handle)
        }
        _ => {
            let access = StorageAccess::LOAD | StorageAccess::STORE;
            let space = AddressSpace::Storage { access };
            (TexelBuffer::words(m, atomic), space)
        }
    };
    let binding = Some(naga::ResourceBinding {
        group: 1,
        binding: 165,
    });
    let var = crate::build::global(m, WORDS, space, binding, ty);
    let stage = ShaderStage::Compute;
    let mut buffer = TexelBuffer::declared(var, layout, declared, atomic, place, stage, 1, 165);
    made(&mut buffer, m, &mut p.reflection);
    valid(m);
    p
}

/// The view's place: `offset` bytes into its binding, `count` elements.
fn placed(offset: u32, count: u32) -> impl Fn(HelperValue) -> Value {
    move |value| match value {
        HelperValue::TexelBufferView {
            set: 1,
            binding: 165,
        } => parts(u, &[offset, count]),
        other => panic!("{other:?}"),
    }
}

fn words(bytes: &[u8]) -> Vec<u32> {
    let whole = bytes.as_chunks::<4>().0.iter();
    whole.map(|w| u32::from_le_bytes(*w)).collect()
}

/// Words of the scalar `atomic`, unsigned where there is none.
fn words_held(atomic: Option<Scalar>, words: &[u32]) -> Value {
    let kind = atomic.map_or(ScalarKind::Uint, |s| s.kind);
    parts(|w| Value::Scalar(kind, [w; crate::evaluator::LANES]), words)
}

/// What an element at byte `from` reads, each channel's bits: its fields converted, zero in a colour
/// the format lacks and one in an alpha it lacks; zero in every field with no element there.
fn element(format: F, bytes: &[u8], from: Option<usize>) -> [u32; 4] {
    let (held, fields, _) = stored(format);
    let one = match held {
        Held::Uint | Held::Sint => 1,
        _ => 1.0f32.to_bits(),
    };
    let mut out = [0, 0, 0, one];
    for (channel, at, width) in fields {
        out[channel] = from.map_or(0, |from| {
            converted(held, bits_at(&bytes[from..], at, width), width)
        });
    }
    out
}

/// Every format's elements load as Direct3D converts them, at the view's place in its binding, and as
/// zeros past its length; a program declaring another scalar kind than the view's reads their bits.
#[test]
fn every_formats_elements_load_from_their_words() {
    for format in FORMATS {
        let (held, _, size) = stored(format);
        let natural = scalar_of(held).kind;
        // Words atomic operations are done on are of the texels' own kind, signed or not.
        let atomic = [
            (natural, None),
            (ScalarKind::Uint, None),
            (ScalarKind::Float, None),
            (natural, Some(Scalar::U32)),
            (natural, Some(Scalar::I32)),
        ];
        for (declared, atomic) in atomic {
            let program = view(format, declared, atomic, TexelPlace::Words, |b, m, r| {
                // Made once, however many loads there are.
                let made = b.load(m, r);
                assert_eq!(b.load(m, r), made);
            });
            let whole = stored(format).1.iter().all(|&(.., width)| width == 32);
            let (_, load) = program.module.functions.iter().next().expect("the load");
            let cut = load.expressions.iter().any(|(_, e)| {
                matches!(
                    e,
                    Expression::Binary {
                        op: naga::BinaryOperator::And,
                        ..
                    }
                )
            });
            assert_eq!(
                cut, !whole,
                "{format:?}: a field of a whole word is taken as it is"
            );
            for seed in 0..10 {
                let bytes = bytes(seed, 128);
                // Elements of whole words may start at any word.
                let offset = match size {
                    1 | 2 => size * seed as usize,
                    _ => 4 * seed as usize,
                };
                let count = 2 + seed % 3;
                let mut machine = program.machine(placed(offset as u32, count));
                machine.set(WORDS, words_held(atomic, &words(&bytes)));
                for index in 0..count + 2 {
                    let from = offset + index as usize * size;
                    let from = (index < count).then_some(from);
                    let got = machine.run("texels_1_165_load", alloc::vec![u(index)]);
                    let want = of_bits(declared, element(format, &bytes, from));
                    let got = got.expect("a value");
                    assert_eq!(got, want, "{format:?} {index} at {offset} of {bytes:?}");
                }
            }
        }
    }
}

/// The texture route reads element e from texel (e % 2048, e / 2048) of the texture the front copied
/// the buffer into, counting from the buffer's start.
#[test]
fn elements_through_a_texture_are_its_texels() {
    for (format, size) in [(F::Rgba8Unorm, 4), (F::R16Uint, 2), (F::Rgba32Sint, 16)] {
        let held = stored(format).0;
        let kind = scalar_of(held).kind;
        let program = view(format, kind, None, TexelPlace::Texture, |b, m, r| {
            b.load(m, r);
        });
        let texel = of_bits(kind, [3, 4, 5, 6]);
        for (first, index) in [(0, 0), (3, 5), (0, 2047), (2047, 1), (5000, 1200)] {
            let mut machine = program
                .machine(placed(first * size, index + 1))
                .textured(|_| texel.clone());
            let got = machine.run("texels_1_165_load", alloc::vec![u(index)]);
            assert_eq!(got.as_ref(), Some(&texel));
            let at = first + index;
            let [
                Texture::Load {
                    coordinate, level, ..
                },
            ] = &machine.textures[..]
            else {
                panic!("{:?}", machine.textures)
            };
            assert_eq!(coordinate, &parts(u, &[at % 2048, at / 2048]));
            assert_eq!(level, &Some(u(0)));
            let past = machine.run("texels_1_165_load", alloc::vec![u(index + 1)]);
            let missing = element(format, &[], None);
            assert_eq!(past, Some(of_bits(kind, missing)), "{format:?}");
        }
    }
}

/// Values at and beside every edge of the formats' conversions.
fn values() -> Vec<f32> {
    let mut out = alloc::vec![
        0.0,
        1.0,
        0.5,
        1.5,
        2.0,
        1e-8,
        6.0e-8,
        6.2e-5,
        3.0e-5,
        1e-3,
        0.1,
        0.3337,
        65504.0,
        65519.0,
        65536.0,
        65024.0,
        64512.0,
        1e9,
        f32::MAX,
        f32::MIN_POSITIVE,
        f32::INFINITY,
        f32::NAN,
        f32::from_bits(0x7f80_0001),
    ];
    for n in [255.0f32, 127.0, 65535.0, 32767.0, 1023.0, 3.0] {
        for c in [0.25, 0.5, 0.75, 1.0, 1.5, 2.5, 100.5, 126.5, 126.75] {
            out.push(c / n);
        }
    }
    let negative: Vec<f32> = out.iter().map(|v| -v).collect();
    out.extend(negative);
    out
}

/// The codes Direct3D stores `bits` (of a value of the format's scalar kind) as in a field of `width`
/// bits: an integer clamped to the field's range; a normalised value clamped to its range, NaN zero,
/// scaled and rounded to the nearest code, halves toward zero; a small float rounded toward zero, never
/// past the largest finite one, but an infinity kept, as is that a value is not a number.
fn encoded(held: Held, bits: u32, width: usize, code: u32) -> core::result::Result<(), String> {
    let v = f32::from_bits(bits);
    let all = (u64::MAX >> (64 - width)) as u32;
    let nearest = |scaled: f32| {
        let whole = scaled.abs().trunc();
        let up = if scaled.abs() - whole > 0.5 { 1.0 } else { 0.0 };
        (whole + up).copysign(scaled)
    };
    let most = |bits: usize| ((1u64 << bits) - 1) as f32;
    let want = match held {
        Held::Uint => bits.min(all),
        Held::Sint => {
            let (low, high) = (-(1i64 << (width - 1)), (1i64 << (width - 1)) - 1);
            let v = i64::from(bits.cast_signed()).clamp(low, high);
            v as u32 & all
        }
        Held::Unorm if v.is_nan() => 0,
        Held::Unorm => nearest(v.clamp(0.0, 1.0) * most(width)) as u32,
        Held::Snorm if v.is_nan() => 0,
        Held::Snorm => (nearest(v.clamp(-1.0, 1.0) * most(width - 1)) as i32).cast_unsigned() & all,
        Held::Float if width == 32 => bits,
        Held::Float => {
            let signed = width == 16;
            let mantissa = width - 5 - usize::from(signed);
            let own = |code: u32| f32::from_bits(converted(held, code, width));
            if v.is_nan() {
                let kept = own(code).is_nan() && (!signed || code >> 15 == bits >> 31);
                return kept.then_some(()).ok_or(format!("{code:#x} is a number"));
            }
            let sign = if signed { (bits >> 31) << 15 } else { 0 };
            let special = 31 << mantissa;
            let magnitude = match v {
                v if !signed && v < 0.0 => 0,
                v if v.is_infinite() => special,
                // Codes of finite values grow with them.
                v => (0..special)
                    .rev()
                    .find(|&c| own(c) <= v.abs())
                    .expect("zero"),
            };
            sign | magnitude
        }
    };
    match want == code {
        true => Ok(()),
        false => Err(format!("{code:#x}, not {want:#x}")),
    }
}

/// Every format's elements store as Direct3D converts the values, in their own bits: the elements
/// beside, and any past the view's length, stay as they are.
#[test]
fn every_formats_elements_store_into_their_words() {
    for format in FORMATS {
        let (held, fields, size) = stored(format);
        let natural = scalar_of(held).kind;
        let narrow = TexelBuffer::narrow(size as u32);
        let words_of = [
            (natural, narrow.then_some(Scalar::U32)),
            (ScalarKind::Uint, narrow.then_some(Scalar::U32)),
            (
                natural,
                Some(if narrow { Scalar::U32 } else { Scalar::I32 }),
            ),
        ];
        for (declared, atomic) in words_of {
            let program = view(format, declared, atomic, TexelPlace::Words, |b, m, r| {
                let made = b.store(m, r);
                assert_eq!(b.store(m, r), made);
            });
            let taken: Vec<u32> = match held {
                Held::Uint | Held::Sint => {
                    let edges = [7u32, 8, 15, 16, 10, 2, 31].into_iter().flat_map(|k| {
                        let one = 1u32 << k;
                        [one, one - 1, one + 1, one.wrapping_neg(), !one, one - 2]
                    });
                    edges.chain([0, 1, u32::MAX, 0x1234_5678]).collect()
                }
                _ => values().into_iter().map(f32::to_bits).collect(),
            };
            for (k, &first) in taken.iter().enumerate() {
                let value: [u32; 4] = core::array::from_fn(|c| taken[(k + 7 * c) % taken.len()]);
                assert_eq!(value[0], first);
                let before = bytes(k as u32, 128);
                let offset = size * (k % 3);
                let count = 3;
                let index = k as u32 % 5;
                let mut machine = program.machine(placed(offset as u32, count));
                machine.set(WORDS, words_held(atomic, &words(&before)));
                let arguments = alloc::vec![u(index), of_bits(declared, value)];
                assert_eq!(machine.run("texels_1_165_store", arguments), None);
                let after: Vec<u8> = machine
                    .global(WORDS)
                    .words()
                    .iter()
                    .flat_map(|w| w.to_le_bytes())
                    .collect();
                let from = offset + index as usize * size;
                let own = from..from + size;
                for (at, (&b, &a)) in before.iter().zip(&after).enumerate() {
                    if index >= count || !own.contains(&at) {
                        assert_eq!(a, b, "{format:?}: byte {at} beside {own:?}");
                    }
                }
                if index >= count {
                    continue;
                }
                for &(channel, at, width) in &fields {
                    let code = bits_at(&after[from..], at, width);
                    encoded(held, value[channel], width, code).unwrap_or_else(|why| {
                        panic!("{format:?}, {:#x} in {channel}: {why}", value[channel])
                    });
                }
            }
        }
    }
}

/// Each atomic operation on a view of one 32-bit component changes its element's word and gives the one
/// before, by the element's own signedness; an element past the view's length stays and gives zero; a
/// float's exchange moves its bits. The length is the view's.
#[test]
fn atomics_change_their_own_element() {
    use AtomicFunction as A;
    let ops: [(A, fn(i64, i64) -> i64); 8] = [
        (A::Add, |x, y| x + y),
        (A::Subtract, |x, y| x - y),
        (A::And, |x, y| x & y),
        (A::ExclusiveOr, |x, y| x ^ y),
        (A::InclusiveOr, |x, y| x | y),
        (A::Min, i64::min),
        (A::Max, i64::max),
        (A::Exchange { compare: None }, |_, y| y),
    ];
    let functions = |p: &Program| -> Vec<String> {
        let names = p.functions().into_iter().map(String::from);
        names.collect()
    };
    for (format, s) in [(F::R32Uint, Scalar::U32), (F::R32Sint, Scalar::I32)] {
        for (fun, of) in ops {
            let program = view(format, s.kind, Some(s), TexelPlace::Words, |b, m, r| {
                let made = b.atomic(m, r, fun).expect("one 32-bit component");
                // Made once.
                assert_eq!(b.atomic(m, r, fun), Ok(made));
                let made = b.length(m, r);
                assert_eq!(b.length(m, r), made);
            });
            let names = functions(&program);
            let [name, length] = &names[..] else {
                panic!("{names:?}")
            };
            for (x, y) in [
                (5u32, 3u32),
                (u32::MAX, 1),
                (0x8000_0000, 7),
                (12, 0xffff_fff0),
            ] {
                for index in 0..4 {
                    let mut held = [90, 91, 92, 93, 94, 95];
                    held[2 + index as usize] = x;
                    let mut machine = program.machine(placed(8, 3));
                    let one = |v: u32| Value::Scalar(s.kind, [v; crate::evaluator::LANES]);
                    machine.set(WORDS, parts(one, &held));
                    let got = machine.run(name, alloc::vec![u(index), one(y)]);
                    let wide = |v: u32| match s.kind {
                        ScalarKind::Sint => i64::from(v.cast_signed()),
                        _ => i64::from(v),
                    };
                    let inside = index < 3;
                    if inside {
                        held[2 + index as usize] = of(wide(x), wide(y)) as u32;
                    }
                    let old = if inside { x } else { 0 };
                    assert_eq!(got, Some(one(old)), "{fun:?} {x:#x} {y:#x}");
                    assert_eq!(machine.global(WORDS).words(), held, "{fun:?} {x:#x} {y:#x}");
                    assert_eq!(machine.run(length, Vec::new()), Some(u(3)));
                }
            }
        }
    }
    let exchanges = |b: &mut TexelBuffer, m: &mut Module, r: &mut Reflection| {
        // Only whether it compares is read of the operand.
        let mut any = Function::default();
        let e = any
            .expressions
            .append(Expression::FunctionArgument(0), Span::UNDEFINED);
        b.atomic(m, r, A::Exchange { compare: Some(e) })
            .expect("a float");
    };
    let float = ScalarKind::Float;
    let program = view(
        F::R32Float,
        float,
        Some(Scalar::U32),
        TexelPlace::Words,
        exchanges,
    );
    let names = functions(&program);
    for (held, compared, want) in [(1.5f32, 1.5f32, 2.5f32), (1.5, 0.5, 1.5)] {
        let mut machine = program.machine(placed(4, 1));
        machine.set(WORDS, parts(u, &[7, held.to_bits(), 9]));
        let got = machine.run(&names[0], alloc::vec![u(0), f(2.5), f(compared)]);
        assert_eq!(got, Some(f(held)));
        assert_eq!(machine.global(WORDS).words(), [7, want.to_bits(), 9]);
    }
}

/// A storage texture's texel (x, y, layer) is at ((layer * rows + y) * pitch + x) of its buffer, and past
/// every index outside the view's width, height or layers; the size is the view's.
#[test]
fn a_storage_textures_texels_lie_as_its_layout_says() {
    let [pitch, rows, width, height, layers] = [8, 6, 5, 3, 2];
    let program = view(
        F::R32Uint,
        ScalarKind::Uint,
        None,
        TexelPlace::Image(5),
        |b, m, r| {
            b.at(m, r);
            let made = b.size(m, r);
            assert_eq!(b.size(m, r), made);
            b.load(m, r);
        },
    );
    let helper = |value| match value {
        HelperValue::TexelLayout { slot: 5 } => Value::Parts(alloc::vec![
            parts(u, &[pitch, rows, width, height]),
            parts(u, &[layers, 77, 77, 77]),
        ]),
        other => panic!("{other:?}"),
    };
    let mut machine = program.machine(helper);
    let texels = pitch * rows * layers;
    let held: Vec<u32> = (0..texels + 9).map(|k| 1000 + k).collect();
    machine.set(WORDS, parts(u, &held));
    for z in 0..4 {
        for y in 0..8 {
            for x in 0..10 {
                let inside = x < width && y < height && z < layers;
                let at = (z * rows + y) * pitch + x;
                let want = if inside { at } else { u32::MAX };
                let place = [x, y, z].map(u).to_vec();
                let got = machine.run("texels_1_165_at", place).expect("an index");
                assert_eq!(got, u(want), "({x}, {y}, {z})");
                let read = machine.run("texels_1_165_load", alloc::vec![got]);
                let value = if inside { 1000 + at } else { 0 };
                assert_eq!(read, Some(parts(u, &[value, 0, 0, 1])));
            }
        }
    }
    for (index, value) in [(texels - 1, 1000 + texels - 1), (texels, 0)] {
        let read = machine.run("texels_1_165_load", alloc::vec![u(index)]);
        assert_eq!(read, Some(parts(u, &[value, 0, 0, 1])));
    }
    let size = machine.run("texels_1_165_size", Vec::new());
    assert_eq!(size, Some(parts(u, &[width, height, layers])));
}

/// Atomic operations take a view of one 32-bit component alone: of several, of a narrower or a wider one
/// they are refused by name.
#[test]
fn atomics_take_one_32_bit_component() {
    let taken = |format: F| {
        let atomic = Some(Scalar::U32);
        let kind = scalar_of(stored(format).0).kind;
        let answer = core::cell::Cell::new(false);
        view(format, kind, atomic, TexelPlace::Words, |b, _, _| {
            answer.set(b.atomic_scalar().is_ok());
        });
        answer.get()
    };
    for format in FORMATS {
        let one = matches!(format, F::R32Uint | F::R32Sint | F::R32Float);
        assert_eq!(taken(format), one, "{format:?}");
    }
}
