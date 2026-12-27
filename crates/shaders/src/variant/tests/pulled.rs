//! Vertex inputs fetched in the program, beside each format's own conversion worked out here from its
//! name and Direct3D's rules (functional specification, 3.2.3 and 19.1.3).

use super::*;
use alloc::string::ToString;
use wcontainers_gpu::state::VertexFormat as V;

/// Every vertex format.
const FORMATS: [V; 53] = [
    V::Uint8x1,
    V::Uint8x2,
    V::Uint8x3,
    V::Uint8x4,
    V::Sint8x1,
    V::Sint8x2,
    V::Sint8x3,
    V::Sint8x4,
    V::Unorm8x1,
    V::Unorm8x2,
    V::Unorm8x3,
    V::Unorm8x4,
    V::Snorm8x1,
    V::Snorm8x2,
    V::Snorm8x3,
    V::Snorm8x4,
    V::Uint16x1,
    V::Uint16x2,
    V::Uint16x3,
    V::Uint16x4,
    V::Sint16x1,
    V::Sint16x2,
    V::Sint16x3,
    V::Sint16x4,
    V::Unorm16x1,
    V::Unorm16x2,
    V::Unorm16x3,
    V::Unorm16x4,
    V::Snorm16x1,
    V::Snorm16x2,
    V::Snorm16x3,
    V::Snorm16x4,
    V::Float16x1,
    V::Float16x2,
    V::Float16x3,
    V::Float16x4,
    V::Float32x1,
    V::Float32x2,
    V::Float32x3,
    V::Float32x4,
    V::Uint32x1,
    V::Uint32x2,
    V::Uint32x3,
    V::Uint32x4,
    V::Sint32x1,
    V::Sint32x2,
    V::Sint32x3,
    V::Sint32x4,
    V::Bgra8Unorm,
    V::Bgrx8Unorm,
    V::Unorm10_10_10_2,
    V::Uint10_10_10_2,
    V::Float11_11_10,
];

/// What a format's fields hold, by the start of its name.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Held {
    Uint,
    Sint,
    Unorm,
    Snorm,
    Float,
}

/// A format's fields, by its name: what they hold, where each of red, green, blue and alpha starts in
/// the element and how wide it is, in bits, and the element's size in bytes.
fn fields(format: V) -> (Held, Vec<(usize, usize)>, usize) {
    match format {
        V::Bgra8Unorm => return (Held::Unorm, [16, 8, 0, 24].map(|at| (at, 8)).to_vec(), 4),
        V::Bgrx8Unorm => return (Held::Unorm, [16, 8, 0].map(|at| (at, 8)).to_vec(), 4),
        _ => {}
    }
    let name = format!("{format:?}");
    let digits = name.find(|c: char| c.is_ascii_digit()).expect("a width");
    let held = match &name[..digits] {
        "Uint" => Held::Uint,
        "Sint" => Held::Sint,
        "Unorm" => Held::Unorm,
        "Snorm" => Held::Snorm,
        "Float" => Held::Float,
        other => panic!("{other}"),
    };
    let number = |s: &str| s.parse::<usize>().expect("a number");
    let widths: Vec<usize> = match name[digits..].split_once('x') {
        Some((width, count)) => alloc::vec![number(width); number(count)],
        None => name[digits..].split('_').map(number).collect(),
    };
    let mut at = 0;
    let fields = widths.iter().map(|&width| {
        at += width;
        (at - width, width)
    });
    let fields: Vec<_> = fields.collect();
    (held, fields, at / 8)
}

/// The bits of a field's value as the program reads it (a float's, or an integer's).
pub(super) fn converted(held: Held, raw: u32, width: usize) -> u32 {
    let most = |bits: usize| (1u64 << bits) as f32 - 1.0;
    let signed = (raw << (32 - width)).cast_signed() >> (32 - width);
    match held {
        Held::Uint => raw,
        Held::Sint => signed.cast_unsigned(),
        Held::Unorm => (raw as f32 / most(width)).to_bits(),
        Held::Snorm => (signed as f32 / most(width - 1)).max(-1.0).to_bits(),
        Held::Float if width == 32 => raw,
        Held::Float => {
            // Five exponent bits above the mantissa's, and in a half a sign above them.
            let mantissa = if width == 16 { 10 } else { width - 5 };
            let sign = if raw >> (mantissa + 5) & 1 != 0 {
                -1.0f32
            } else {
                1.0
            };
            let (e, m) = (raw >> mantissa & 31, raw & ((1 << mantissa) - 1));
            let fraction = m as f32 / (1u32 << mantissa) as f32;
            match e {
                31 if m != 0 => {
                    // A NaN's payload is kept, from its top.
                    let sign = u32::from(sign < 0.0) << 31;
                    sign | 0x7f80_0000 | m << (23 - mantissa)
                }
                31 => (sign * f32::INFINITY).to_bits(),
                0 => (sign * fraction * 2.0f32.powi(-14)).to_bits(),
                e => (sign * (1.0 + fraction) * 2.0f32.powi(e as i32 - 15)).to_bits(),
            }
        }
    }
}

/// The bits `start..start + width` of `bytes`, low bits first.
pub(super) fn bits_at(bytes: &[u8], start: usize, width: usize) -> u32 {
    (0..width).fold(0, |v, k| {
        let at = start + k;
        v | u32::from(bytes[at / 8] >> (at % 8) & 1) << k
    })
}

/// A vertex program passing on its input at location 2, declared as `declared`, fetched from `format`.
fn fetching(declared: &str, format: V) -> Program {
    program(
        ShaderStage::Vertex,
        &[],
        &format!(
            "struct O {{ @builtin(position) p: vec4<f32>, @location(0) @interpolate(flat) v: {declared} }}
             @vertex fn main(@location(2) a: {declared}) -> O {{
                 return O(vec4<f32>(0.0), a);
             }}"
        ),
    )
    .rewritten(&VariantKey {
        pulled: alloc::vec![(2, format)],
        ..Default::default()
    })
}

/// The words of the value `program` passes on, its stream holding `bytes` and described by `stream`
/// (offset, stride, divisor, bias), for one vertex and instance.
fn fetched(program: &Program, bytes: &[u8], stream: [u32; 4], vertex: u32, instance: u32) -> Value {
    let mut machine = program.machine(|value| match value {
        HelperValue::PulledStream { input: 2 } => parts(u, &stream),
        other => panic!("{other:?}"),
    });
    let words: Vec<u32> = bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|w| u32::from_le_bytes(*w))
        .collect();
    machine.set("pulled_2", parts(u, &words));
    let end = machine.enter(program.arguments(|binding| match binding {
        Binding::BuiltIn(BuiltIn::VertexIndex) => u(vertex),
        Binding::BuiltIn(BuiltIn::InstanceIndex) => u(instance),
        other => panic!("{other:?}"),
    }));
    located(&program.outputs(end), 0).clone()
}

/// Bytes that take every field through its extremes and codes between.
pub(super) fn bytes(seed: u32, count: usize) -> Vec<u8> {
    let mut at = seed;
    (0..count)
        .map(|_| {
            at = at.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            match at >> 28 {
                0 | 1 => 0,
                2 | 3 => 0xff,
                4 => 0x80,
                5 => 0x7f,
                6 => 1,
                _ => (at >> 20) as u8,
            }
        })
        .collect()
}

/// The components of an element whose first byte is `from`, as a program declaring four of the
/// format's own kind reads them: the format's fields converted, zero in a colour the format lacks and
/// one in alpha it lacks; zero in every field where any of the element's bytes is past `bytes`.
fn element(format: V, bytes: &[u8], from: usize) -> [u32; 4] {
    let (held, fields, size) = fields(format);
    let one = match held {
        Held::Uint | Held::Sint => 1,
        _ => 1.0f32.to_bits(),
    };
    let inside = from + size <= bytes.len();
    core::array::from_fn(|c| match fields.get(c) {
        Some(&(at, width)) if inside => converted(held, bits_at(&bytes[from..], at, width), width),
        None if c == 3 => one,
        _ => 0,
    })
}

fn natural(format: V) -> &'static str {
    match fields(format).0 {
        Held::Uint => "vec4<u32>",
        Held::Sint => "vec4<i32>",
        _ => "vec4<f32>",
    }
}

/// An element of every vertex format, at each byte offset its fields allow, is fetched as Direct3D
/// converts it, and reads zero (one in an alpha the format lacks) where it runs past the stream.
#[test]
fn every_vertex_format_is_fetched_as_direct3d_converts_it() {
    for format in FORMATS {
        let program = fetching(natural(format), format);
        assert_eq!(program.functions(), ["shader", "pull_2"]);
        let (_, each, size) = fields(format);
        // A field within a byte lies in one word, a wider one may run into the next.
        let reads: usize = each.iter().map(|&(_, w)| if w > 8 { 2 } else { 1 }).sum();
        let mut functions = program.module.functions.iter().map(|(_, f)| f);
        let pull = functions.find(|f| f.name.as_deref() == Some("pull_2"));
        let expressions = pull.expect("the function").expressions.iter();
        let accesses = expressions.filter(|(_, e)| matches!(e, Expression::Access { .. }));
        assert_eq!(accesses.count(), reads, "{format:?}");
        for seed in 0..12 {
            let bytes = bytes(seed, 40);
            for offset in 0..5 {
                let stride = size as u32 + seed % 3;
                for vertex in 0..5 {
                    let from = offset as usize + (vertex * stride) as usize;
                    let got = fetched(&program, &bytes, [offset, stride, 0, 0], vertex, 9);
                    assert_eq!(
                        got.words(),
                        element(format, &bytes, from),
                        "{format:?} at byte {from} of {bytes:?}"
                    );
                }
            }
        }
        // The last element that fits, and the first that does not, by a byte.
        let bytes = bytes(99, 32);
        for past in 0..2 {
            let from = bytes.len() - size + past;
            let got = fetched(&program, &bytes, [from as u32, 0, 0, 0], 3, 0);
            assert_eq!(
                got.words(),
                element(format, &bytes, from),
                "{format:?} {past}"
            );
        }
    }
}

/// Every code of an 8-bit field and a spread of a 16-bit, 10-bit and 11-bit one convert to the nearest
/// float to their value, a subnormal half or packed float and each kind of special value among them.
#[test]
fn every_kind_of_code_converts_to_its_value() {
    let codes = |width: usize| -> Vec<u32> {
        let all = 1u32 << width;
        let step = if width <= 11 { 1 } else { 61 };
        let edges = (0..width).flat_map(|k| [(1 << k) - 1, 1 << k, (1 << k) + 1, all - (1 << k)]);
        (0..all)
            .step_by(step)
            .chain(edges)
            .filter(|&c| c < all)
            .collect()
    };
    for format in [
        V::Unorm8x1,
        V::Snorm8x1,
        V::Sint8x1,
        V::Uint8x1,
        V::Unorm16x1,
        V::Snorm16x1,
        V::Sint16x1,
        V::Float16x1,
        V::Unorm10_10_10_2,
        V::Float11_11_10,
    ] {
        let program = fetching(natural(format), format);
        let (_, fields, _) = fields(format);
        for (c, &(at, width)) in fields.iter().enumerate() {
            for code in codes(width) {
                let word = (code << at).to_le_bytes();
                let got = fetched(&program, &word, [0; 4], 0, 0).words();
                assert_eq!(
                    got[c],
                    element(format, &word, 0)[c],
                    "{format:?}: {code:#x} in {c}"
                );
            }
        }
    }
}

/// A stream stepped by instances reads element (instance + bias) / divisor, one stepped by vertices
/// the vertex's own (Direct3D's instance data step rate, as `HelperValue::PulledStream` puts it).
#[test]
fn a_stream_steps_by_vertices_or_by_its_divisors_instances() {
    let program = fetching("u32", V::Uint32x1);
    let words: Vec<u8> = (0..32u32).flat_map(|w| (100 + w).to_le_bytes()).collect();
    for (vertex, instance) in [(0, 0), (5, 0), (0, 7), (3, 11), (9, 4)] {
        for (divisor, bias) in [(0, 0), (0, 6), (1, 0), (1, 2), (3, 0), (3, 4), (5, 8)] {
            let at = match divisor {
                0 => vertex,
                _ => (instance + bias) / divisor,
            };
            let got = fetched(&program, &words, [8, 4, divisor, bias], vertex, instance);
            assert_eq!(got, u(102 + at), "{vertex} {instance} {divisor} {bias}");
        }
    }
}

/// A program declaring an input of fewer components, or of another kind than the format's, takes the
/// first ones, by their bits.
#[test]
fn an_input_is_given_as_the_program_declares_it() {
    let bytes = bytes(3, 32);
    for format in [V::Float32x4, V::Unorm8x2, V::Sint16x4, V::Uint8x4] {
        let whole = element(format, &bytes, 4);
        for kind in ["f32", "i32", "u32"] {
            for n in 1..=4 {
                let declared = match n {
                    1 => kind.to_string(),
                    _ => format!("vec{n}<{kind}>"),
                };
                let program = fetching(&declared, format);
                let got = fetched(&program, &bytes, [4, 0, 0, 0], 0, 0);
                assert_eq!(got.words(), whole[..n], "{format:?} as {declared}");
            }
        }
    }
}

/// A pulled input's buffer takes the storage binding past the highest the program uses, up to the last
/// of the kind's; past it the input is refused by name.
#[test]
fn pulled_buffers_take_the_storage_bindings_left() {
    let key = |count: u32| VariantKey {
        pulled: (0..count).map(|k| (k, V::Float32x4)).collect(),
        ..Default::default()
    };
    let beside = |binding: Option<u32>| {
        let (declared, read) = match binding {
            Some(at) => (
                format!("@group(0) @binding({at}) var<storage, read> own: array<vec4<f32>>;"),
                "own[0]",
            ),
            None => (String::new(), "vec4<f32>(0.0)"),
        };
        program(
            ShaderStage::Vertex,
            &[],
            &format!(
                "{declared} @vertex fn main(@location(0) a: vec4<f32>, @location(1) b: vec4<f32>)
                     -> @builtin(position) vec4<f32> {{ return a + b + {read}; }}"
            ),
        )
    };
    let bound = |own: Option<u32>| -> Vec<(u32, Option<AddedBinding>)> {
        let program = beside(own).rewritten(&key(2));
        let bindings = program.reflection.bindings.iter();
        bindings.map(|b| (b.binding, b.added)).collect()
    };
    let added = |at: u32| Some(AddedBinding::PulledStream(at));
    assert_eq!(bound(None), [(160, added(0)), (161, added(1))]);
    // An added binding is no slot of the API's: one buffer of the vertex stage's set, its other numbers zero.
    let program = beside(None).rewritten(&key(1));
    let stream = ReflectedBinding {
        kind: SlotKind::Storage,
        space: 0,
        register: 0,
        count: 1,
        set: 0,
        binding: 160,
        added: added(0),
        stride: 0,
    };
    assert_eq!(program.reflection.bindings, [stream]);
    assert_eq!(
        bound(Some(163)),
        [(163, None), (164, added(0)), (165, added(1))]
    );
    assert_eq!(
        bound(Some(221)),
        [(221, None), (222, added(0)), (223, added(1))]
    );
    let beyond = Some(ConvertError::Unsupported(
        crate::refusal::BINDINGS_BEYOND_LIMIT,
    ));
    assert_eq!(beside(Some(222)).refused(&key(2)), beyond);
    assert_eq!(beside(Some(222)).refused(&key(1)), None);
    assert_eq!(beside(Some(223)).refused(&key(1)), beyond);
}

/// A vertex input of 16-bit floats is not fetched in the program, and is refused by name.
#[test]
fn a_pulled_input_has_components_of_a_word() {
    let refused = program(
        ShaderStage::Vertex,
        &[],
        "enable f16;
         @vertex fn main(@location(0) a: vec4<f16>) -> @builtin(position) vec4<f32> {
             return vec4<f32>(a);
         }",
    )
    .refused(&VariantKey {
        pulled: alloc::vec![(0, V::Float16x4)],
        ..Default::default()
    });
    let name = crate::refusal::PULLED_INPUT_WIDTH;
    assert_eq!(refused, Some(ConvertError::Unsupported(name)));
}

/// Inputs fetched in the program leave the entry point whatever order the variant names them in, and the one between
/// them keeps its own value.
#[test]
fn pulled_inputs_leave_the_entry_point_in_any_order() {
    let wgsl = "@vertex fn main(
            @location(0) a: vec4<f32>,
            @location(1) b: vec4<f32>,
            @location(2) c: vec4<f32>,
            @builtin(vertex_index) v: u32,
        ) -> @builtin(position) vec4<f32> { return vec4<f32>(a.x, b.x, c.x, f32(v)); }";
    for order in [[0, 2], [2, 0]] {
        let program = program(ShaderStage::Vertex, &[], wgsl).rewritten(&VariantKey {
            pulled: order.map(|at| (at, V::Float32x4)).to_vec(),
            ..Default::default()
        });
        let mut machine = program.machine(|value| match value {
            HelperValue::PulledStream { input: 0 | 2 } => parts(u, &[0, 16, 0, 0]),
            other => panic!("{other:?}"),
        });
        // Each stream's elements, by the binding its input was given in turn.
        for (n, at) in order.into_iter().enumerate() {
            let binding = SLOT_KINDS[SlotKind::Storage as usize].first_binding + n as u32;
            let mut globals = program.module.global_variables.iter();
            let stream =
                globals.find(|(_, g)| g.binding.as_ref().is_some_and(|b| b.binding == binding));
            let held = [10.0 + at as f32; 16].map(f32::to_bits);
            machine
                .globals
                .insert(stream.expect("a stream").0, parts(u, &held));
        }
        let end = machine.enter(program.arguments(|binding| match binding {
            Binding::Location { location: 1, .. } => vec4([7.0; 4]),
            Binding::BuiltIn(BuiltIn::VertexIndex) => u(3),
            Binding::BuiltIn(BuiltIn::InstanceIndex) => u(0),
            other => panic!("{other:?}"),
        }));
        let out = program.outputs(end);
        assert_eq!(
            built(&out, POSITION),
            Some(&vec4([10.0, 7.0, 12.0, 3.0])),
            "{order:?}"
        );
    }
}

/// An input inside a struct of them, which no route makes, is refused by name.
#[test]
fn a_pulled_input_in_a_struct_is_refused() {
    let refused = |at: u32| {
        program(
            ShaderStage::Vertex,
            &[],
            "struct I { @location(0) a: vec4<f32>, @location(1) b: vec4<f32> }
             @vertex fn main(i: I) -> @builtin(position) vec4<f32> { return i.a + i.b; }",
        )
        .refused(&VariantKey {
            pulled: alloc::vec![(at, V::Float32x4)],
            ..Default::default()
        })
    };
    let name = Some(ConvertError::Unsupported(
        crate::refusal::PULLED_INPUT_IN_STRUCT,
    ));
    assert_eq!([refused(0), refused(1)], [name.clone(), name]);
}
