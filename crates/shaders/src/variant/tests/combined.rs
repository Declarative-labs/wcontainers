//! Targets combined with their old values in the program (`TargetInShader::combine`), beside Direct3D's
//! blend, logic operation and write mask (functional specification, 17.6 to 17.10), worked out here.

use super::*;
use wcontainers_gpu::reflect::{TARGET_COPY_BINDING, TargetCombineValue, TargetInShader};
use wcontainers_gpu::state::{BlendFactor as F, BlendOp as O, LogicOp as L};

type Four = [f32; 4];

const FACTORS: [F; 19] = [
    F::Zero,
    F::One,
    F::Src,
    F::OneMinusSrc,
    F::SrcAlpha,
    F::OneMinusSrcAlpha,
    F::Dst,
    F::OneMinusDst,
    F::DstAlpha,
    F::OneMinusDstAlpha,
    F::SrcAlphaSaturated,
    F::Constant,
    F::OneMinusConstant,
    F::ConstantAlpha,
    F::OneMinusConstantAlpha,
    F::Src1,
    F::OneMinusSrc1,
    F::Src1Alpha,
    F::OneMinusSrc1Alpha,
];
const OPERATIONS: [O; 5] = [O::Add, O::Subtract, O::ReverseSubtract, O::Min, O::Max];

/// The program's output at target 0, its second output, the target's old value and the blend constant,
/// every one apart from the others and exact in a few bits, as each product of two is. The source's alpha is more
/// than the old one leaves of one, which a saturated factor takes.
const SOURCE: Four = [0.5, 0.25, 0.875, 0.625];
const SECOND: Four = [0.25, 0.75, 0.125, 0.375];
const OLD: Four = [0.75, 0.125, 0.5, 0.6875];
const CONSTANT: Four = [0.375, 0.0625, 0.9375, 0.8125];

/// Component `at` of what a factor multiplies by.
fn factor(factor: F, at: usize, second: Four) -> f32 {
    let of = |v: Four| v[at];
    match factor {
        F::Zero => 0.0,
        F::One => 1.0,
        F::Src => of(SOURCE),
        F::OneMinusSrc => 1.0 - of(SOURCE),
        F::SrcAlpha => SOURCE[3],
        F::OneMinusSrcAlpha => 1.0 - SOURCE[3],
        F::Dst => of(OLD),
        F::OneMinusDst => 1.0 - of(OLD),
        F::DstAlpha => OLD[3],
        F::OneMinusDstAlpha => 1.0 - OLD[3],
        // The alpha half takes one.
        F::SrcAlphaSaturated if at == 3 => 1.0,
        F::SrcAlphaSaturated => SOURCE[3].min(1.0 - OLD[3]),
        F::Constant => of(CONSTANT),
        F::OneMinusConstant => 1.0 - of(CONSTANT),
        F::ConstantAlpha => CONSTANT[3],
        F::OneMinusConstantAlpha => 1.0 - CONSTANT[3],
        F::Src1 => of(second),
        F::OneMinusSrc1 => 1.0 - of(second),
        F::Src1Alpha => second[3],
        F::OneMinusSrc1Alpha => 1.0 - second[3],
    }
}

/// Component `at` of the blend of [`SOURCE`] into [`OLD`] by a half's source factor, destination factor
/// and operation: a minimum or maximum takes neither factor.
fn blend((src, dst, op): (F, F, O), at: usize, second: Four) -> f32 {
    let [new, old] = [SOURCE[at], OLD[at]];
    let [s, d] = [new * factor(src, at, second), old * factor(dst, at, second)];
    match op {
        O::Add => s + d,
        O::Subtract => s - d,
        O::ReverseSubtract => d - s,
        O::Min => new.min(old),
        O::Max => new.max(old),
    }
}

/// What a draw combines with: each half's source factor, destination factor and operation, the write
/// mask, the logic operation and the constant.
#[derive(Clone, Copy, Debug)]
struct Codes {
    color: (F, F, O),
    alpha: (F, F, O),
    writes: u32,
    logic: L,
    constant: Four,
}

const KEEP_NEW: Codes = Codes {
    color: (F::One, F::Zero, O::Add),
    alpha: (F::One, F::Zero, O::Add),
    writes: 15,
    logic: L::Copy,
    constant: CONSTANT,
};

/// A program writing the values of its inputs at locations 0 to 2 to targets 0, 1 and 3, combined at `target`
/// of `format`, its outputs of the WGSL type `ty`.
fn combining(target: u8, format: Format, ty: &str) -> Program {
    program(
        ShaderStage::Fragment,
        &[],
        &format!(
            "struct O {{ @location(0) a: {ty}, @location(1) b: {ty}, @location(3) c: {ty} }}
             @fragment fn main(
                 @location(0) @interpolate(flat) a: {ty},
                 @location(1) @interpolate(flat) b: {ty},
                 @location(2) @interpolate(flat) c: {ty},
             ) -> O {{ return O(a, b, c); }}"
        ),
    )
    .rewritten(&VariantKey {
        samples: 1,
        targets_in_shader: alloc::vec![TargetInShader {
            target,
            format,
            combine: true,
        }],
        ..Default::default()
    })
}

/// The helper block's value of a target combined by `codes`.
fn block_of(codes: Codes) -> Value {
    let half = |(src, dst, op): (F, F, O)| [src as u32, dst as u32, op as u32];
    let value = TargetCombineValue {
        color: half(codes.color),
        alpha: half(codes.alpha),
        writes: codes.writes,
        logic_op: codes.logic as u32,
        constant: codes.constant,
    };
    let words: Vec<u32> = value
        .bytes()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|w| u32::from_le_bytes(*w))
        .collect();
    let rows = words.as_chunks::<4>().0.iter().map(|row| parts(u, row));
    Value::Parts(rows.collect())
}

/// A combined target is blended by its own output's kind, not that of an output declared before it.
#[test]
fn a_target_is_combined_beside_one_of_another_kind() {
    let program = program(
        ShaderStage::Fragment,
        &[],
        "struct O { @location(1) other: vec2<u32>, @location(0) own: vec4<f32> }
         @fragment fn main(@location(0) own: vec4<f32>) -> O { return O(vec2<u32>(5u, 6u), own); }",
    )
    .rewritten(&VariantKey {
        samples: 1,
        targets_in_shader: alloc::vec![TargetInShader {
            target: 0,
            format: Format::Rgba32Float,
            combine: true,
        }],
        ..Default::default()
    });
    let add = (F::One, F::One, O::Add);
    let block = block_of(Codes {
        color: add,
        alpha: add,
        ..KEEP_NEW
    });
    let mut machine = program.machine(|_| block.clone()).textured(|_| vec4(OLD));
    let end = machine.enter(program.arguments(|binding| match binding {
        Binding::Location { .. } => vec4(SOURCE),
        _ => vec4([20.5, 9.5, 0.25, 1.0]),
    }));
    let out = program.outputs(end);
    let want: Four = core::array::from_fn(|at| SOURCE[at] + OLD[at]);
    assert_eq!(located(&out, 0), &vec4(want));
    assert_eq!(located(&out, 1), &parts(u, &[5, 6]));
    // Integers beside floats, fewer than the target's components.
    let program = super::program(
        ShaderStage::Fragment,
        &[],
        "struct O { @location(1) other: vec2<f32>, @location(0) own: vec2<u32> }
         @fragment fn main() -> O { return O(vec2<f32>(0.5, 0.25), vec2<u32>(5u, 6u)); }",
    )
    .rewritten(&VariantKey {
        samples: 1,
        targets_in_shader: alloc::vec![TargetInShader {
            target: 0,
            format: Format::Rg32Uint,
            combine: true,
        }],
        ..Default::default()
    });
    let block = block_of(Codes {
        logic: L::Xor,
        ..KEEP_NEW
    });
    let mut machine = program
        .machine(|_| block.clone())
        .textured(|_| parts(u, &[3, 1, 0, 1]));
    let end = machine.enter(program.arguments(|_| vec4([20.5, 9.5, 0.25, 1.0])));
    let out = program.outputs(end);
    assert_eq!(located(&out, 0), &parts(u, &[5 ^ 3, 6 ^ 1]));
    assert_eq!(located(&out, 1), &parts(f, &[0.5, 0.25]));
    // Signed integers beside unsigned ones, into a target of unsigned ones, which keeps their bits.
    let program = super::program(
        ShaderStage::Fragment,
        &[],
        "struct O { @location(1) other: vec2<u32>, @location(0) own: vec2<i32> }
         @fragment fn main() -> O { return O(vec2<u32>(5u, 6u), vec2<i32>(-5, 6)); }",
    )
    .rewritten(&VariantKey {
        samples: 1,
        targets_in_shader: alloc::vec![TargetInShader {
            target: 0,
            format: Format::Rg32Uint,
            combine: true,
        }],
        ..Default::default()
    });
    let mut machine = program
        .machine(|_| block.clone())
        .textured(|_| parts(u, &[3, 1, 0, 1]));
    let end = machine.enter(program.arguments(|_| vec4([20.5, 9.5, 0.25, 1.0])));
    let out = program.outputs(end);
    let bits = [-5i32 as u32 ^ 3, 6 ^ 1];
    assert_eq!(located(&out, 0), &parts(u, &bits));
    assert_eq!(located(&out, 1), &parts(u, &[5, 6]));
}

/// The program's output at its combined target `target`, its inputs `values` in order and the target's old
/// texel `old` at the fragment's pixel; the targets beside it keep the program's values.
fn ran(program: &Program, target: u8, codes: Codes, values: [&Value; 3], old: &Value) -> Value {
    let block = block_of(codes);
    let mut machine = program
        .machine(|value| match value {
            HelperValue::TargetCombine { target: t } if t == target => block.clone(),
            other => panic!("{other:?}"),
        })
        .textured(|_| old.clone());
    let end = machine.enter(program.arguments(|binding| match binding {
        Binding::Location { location, .. } => values[*location as usize].clone(),
        Binding::BuiltIn(BuiltIn::Position { .. }) => vec4([20.5, 9.5, 0.25, 1.0]),
        other => panic!("{other:?}"),
    }));
    let [
        Texture::Load {
            image,
            coordinate,
            layer: None,
            sample: None,
            level: Some(level),
        },
    ] = &machine.textures[..]
    else {
        panic!("{:?}", machine.textures)
    };
    let copy = program.module.global_variables[*image]
        .binding
        .expect("bound");
    assert_eq!(
        (copy.group, copy.binding),
        (HELPER_SET, TARGET_COPY_BINDING + u32::from(target))
    );
    assert_eq!((coordinate, level), (&parts(u, &[20, 9]), &u(0)));
    let out = program.outputs(end);
    for (at, value) in [0u8, 1, 3].into_iter().zip(values) {
        if at != target {
            assert_eq!(located(&out, at.into()), value, "beside target {target}");
        }
    }
    located(&out, target.into()).clone()
}

/// Every pair of blend factors under every operation, the colours by one half and alpha by the other, of a
/// float target; the second source is target 1's output for target 0 and none for another.
#[test]
fn a_float_target_blends_by_every_factor_and_operation() {
    let [source, second, old] = [SOURCE, SECOND, OLD].map(vec4);
    let programs = [0u8, 3].map(|t| (t, combining(t, Format::Rgba32Float, "vec4<f32>")));
    for (target, program) in &programs {
        let seen = if *target == 0 { SECOND } else { [0.0; 4] };
        let unused = vec4([7.0; 4]);
        let inputs = match target {
            0 => [&source, &second, &unused],
            _ => [&unused, &second, &source],
        };
        for (k, src) in FACTORS.into_iter().enumerate() {
            for (n, dst) in FACTORS.into_iter().enumerate() {
                for (m, op) in OPERATIONS.into_iter().enumerate() {
                    // The alpha half's codes differ from the colour half's.
                    let alpha = (
                        FACTORS[(n + 5) % 19],
                        FACTORS[(k + 3) % 19],
                        OPERATIONS[(m + 1) % 5],
                    );
                    let codes = Codes {
                        color: (src, dst, op),
                        alpha,
                        ..KEEP_NEW
                    };
                    let got = ran(program, *target, codes, inputs, &old);
                    let want: Four = core::array::from_fn(|at| match at {
                        3 => blend(alpha, at, seen),
                        _ => blend((src, dst, op), at, seen),
                    });
                    assert_eq!(got, vec4(want), "target {target}: {codes:?}");
                }
            }
        }
    }
}

/// Only the channels the write mask names take the new value; the others keep the old.
#[test]
fn a_write_mask_keeps_the_channels_it_leaves_out() {
    let program = combining(0, Format::Rgba32Float, "vec4<f32>");
    let [source, second, old] = [SOURCE, SECOND, OLD].map(vec4);
    for writes in 0..16u32 {
        let codes = Codes { writes, ..KEEP_NEW };
        let got = ran(&program, 0, codes, [&source, &second, &second], &old);
        let want: Four = core::array::from_fn(|at| match writes >> at & 1 {
            1 => SOURCE[at],
            _ => OLD[at],
        });
        assert_eq!(got, vec4(want), "{writes:#06b}");
    }
}

/// A float target of two components blends the two it has: a program's output of two is widened with zeros and
/// the texture gives the old value's alpha as one.
#[test]
fn an_output_of_two_components_blends_the_two() {
    let program = combining(0, Format::Rg32Float, "vec2<f32>");
    let [source, second] = [SOURCE, SECOND].map(|v| parts(f, &v[..2]));
    let old = vec4([OLD[0], OLD[1], 0.0, 1.0]);
    for (codes, want) in [
        ((F::One, F::One, O::Add), [1.25, 0.375]),
        ((F::One, F::DstAlpha, O::Add), [1.25, 0.375]),
        ((F::SrcAlpha, F::One, O::Add), [0.75, 0.125]),
        ((F::Src1, F::Zero, O::Add), [0.125, 0.1875]),
        ((F::OneMinusSrc1Alpha, F::Zero, O::Add), [0.5, 0.25]),
    ] {
        let codes = Codes {
            color: codes,
            ..KEEP_NEW
        };
        let got = ran(&program, 0, codes, [&source, &second, &second], &old);
        assert_eq!(got, parts(f, &want), "{codes:?}");
    }
}

/// A normalised target's values are blended clamped to its range, sources, constant and result alike, and
/// encoded in its own bits; what the program does not write keeps the old bits.
#[test]
fn a_normalised_target_blends_within_its_range() {
    let one = (F::One, F::Zero, O::Add);
    let add = (F::One, F::One, O::Add);
    let less = (F::Zero, F::Src, O::ReverseSubtract);
    let by_constant = (F::Constant, F::Zero, O::Add);
    let by_second = (F::Src1, F::Zero, O::Add);
    for (format, signed, most) in [
        (Format::Rgba8Unorm, false, [255; 4]),
        (Format::Rgba16Unorm, false, [65535; 4]),
        (Format::Rgb10a2Unorm, false, [1023, 1023, 1023, 3]),
        (Format::Rgba8Snorm, true, [127; 4]),
        (Format::Rgba16Snorm, true, [32767; 4]),
    ] {
        let program = combining(0, format, "vec4<f32>");
        let low = if signed { -1.0f32 } else { 0.0 };
        let within = |v: f32| v.clamp(low, 1.0);
        let source = [2.0f32, 0.75, -3.0, 1.0];
        let second = [-2.0f32, 0.5, 1.0, 4.0];
        let old: [i32; 4] = core::array::from_fn(|k| match k {
            0 => most[0] / 3,
            1 => most[1],
            2 if signed => -most[2] / 5,
            2 => most[2] / 5,
            _ => most[3] / 3,
        });
        let held = |bits: [i32; 4]| match signed {
            true => parts(i, &bits),
            false => parts(|v: i32| u(v.cast_unsigned()), &bits),
        };
        for (codes, constant) in [
            (one, CONSTANT),
            (add, CONSTANT),
            (less, CONSTANT),
            (by_constant, [3.0, -4.0, 0.25, 0.75]),
            (by_second, CONSTANT),
        ] {
            let of = |k: usize| {
                let [new, second, constant] = [source[k], second[k], constant[k]].map(within);
                let before = old[k] as f32 / most[k] as f32;
                let value = match codes {
                    c if c == one => new,
                    c if c == add => new + before,
                    c if c == less => before * new,
                    c if c == by_constant => new * constant,
                    _ => new * second,
                };
                (within(value) * most[k] as f32).round() as i32
            };
            let taken = Codes {
                color: codes,
                alpha: codes,
                constant,
                ..KEEP_NEW
            };
            let inputs = [&vec4(source), &vec4(second), &vec4(second)];
            let got = ran(&program, 0, taken, inputs, &held(old));
            assert_eq!(got, held(core::array::from_fn(of)), "{format:?} {codes:?}");
            let none = Codes { writes: 0, ..taken };
            let got = ran(&program, 0, none, inputs, &held(old));
            assert_eq!(got, held(old), "{format:?} {codes:?}");
        }
    }
}

/// One bit of a logic operation's result, of the source's bit and the old one.
fn logic(op: L, s: bool, d: bool) -> bool {
    match op {
        L::Clear => false,
        L::And => s && d,
        L::AndReverse => s && !d,
        L::Copy => s,
        L::AndInverted => !s && d,
        L::Noop => d,
        L::Xor => s != d,
        L::Or => s || d,
        L::Nor => !(s || d),
        L::Equivalent => s == d,
        L::Invert => !d,
        L::OrReverse => s || !d,
        L::CopyInverted => !s,
        L::OrInverted => !s || d,
        L::Nand => !(s && d),
        L::Set => true,
    }
}

/// Every logic operation is done on each bit of a component's own, whatever the width, signed or not, and what
/// the target reads is the field alone, sign-extended where it is signed; a normalised target's bits are its
/// encoded value's.
#[test]
fn a_logic_operation_is_done_on_every_bit_of_a_field() {
    const OPS: [L; 16] = [
        L::Clear,
        L::And,
        L::AndReverse,
        L::Copy,
        L::AndInverted,
        L::Noop,
        L::Xor,
        L::Or,
        L::Nor,
        L::Equivalent,
        L::Invert,
        L::OrReverse,
        L::CopyInverted,
        L::OrInverted,
        L::Nand,
        L::Set,
    ];
    let done = |op: L, s: u32, d: u32, bits: u32, signed: bool| {
        let field = (0..bits).fold(0u32, |sum, b| {
            sum | u32::from(logic(op, s >> b & 1 != 0, d >> b & 1 != 0)) << b
        });
        match signed && field >> (bits - 1) != 0 {
            true => (u64::from(field) + (1u64 << 32) - (1u64 << bits)) as u32,
            false => field,
        }
    };
    let words = |signed: bool, held: &[u32]| match signed {
        true => parts(|v: u32| i(v.cast_signed()), held),
        false => parts(u, held),
    };
    for (format, bits, signed) in [
        (Format::Rgba8Uint, [8; 4], false),
        (Format::Rgba8Sint, [8; 4], true),
        (Format::Rgba16Uint, [16; 4], false),
        (Format::Rgba16Sint, [16; 4], true),
        (Format::Rgba32Uint, [32; 4], false),
        (Format::Rgba32Sint, [32; 4], true),
        (Format::Rgb10a2Uint, [10, 10, 10, 2], false),
    ] {
        let ty = if signed { "vec4<i32>" } else { "vec4<u32>" };
        let program = combining(0, format, ty);
        let field = |v: u32, bits: u32| done(L::Copy, v, 0, bits, signed);
        let source = [0x0000_00ccu32, 0xffff_ff35, 0x5a5a_c3a1, 0x8000_0002];
        let old = [0x9a5au32, 0x1234_56a6, 0xf0f0_0f7b, 3];
        let old: [u32; 4] = core::array::from_fn(|k| field(old[k], bits[k]));
        for op in OPS {
            let codes = Codes {
                logic: op,
                ..KEEP_NEW
            };
            let given = words(signed, &source);
            let got = ran(&program, 0, codes, [&given; 3], &words(signed, &old));
            let want: [u32; 4] =
                core::array::from_fn(|k| done(op, source[k], old[k], bits[k], signed));
            assert_eq!(got, words(signed, &want), "{format:?} {op:?}");
        }
    }
    // 0.2, 0.4, 0.6 and 0.8 of 255.
    let program = combining(0, Format::Rgba8Unorm, "vec4<f32>");
    let given = vec4([0.2, 0.4, 0.6, 0.8]);
    let old = [0x0fu32, 0x33, 0x55, 0xf0];
    for op in OPS {
        let codes = Codes {
            logic: op,
            ..KEEP_NEW
        };
        let got = ran(&program, 0, codes, [&given; 3], &parts(u, &old));
        let encoded = [51u32, 102, 153, 204];
        let want: [u32; 4] = core::array::from_fn(|k| done(op, encoded[k], old[k], 8, false));
        assert_eq!(got, parts(u, &want), "{op:?}");
    }
}

/// A target of one component is combined, and a normalised one alone is encoded, as one number.
#[test]
fn a_target_of_one_component_is_one_number() {
    let sum = Codes {
        color: (F::One, F::One, O::Add),
        ..KEEP_NEW
    };
    let program = combining(0, Format::R32Float, "f32");
    let old = vec4([0.25, 0.0, 0.0, 1.0]);
    assert_eq!(ran(&program, 0, sum, [&f(0.5); 3], &old), f(0.75));
    let program = combining(0, Format::R16Unorm, "f32");
    let old = parts(u, &[13107, 0, 0, 1]);
    // 0.2 and 0.4 of 65535.
    assert_eq!(ran(&program, 0, sum, [&f(0.4); 3], &old), u(39321));
    for (format, ty, value, want) in [
        (Format::R8Unorm, "f32", "0.2", u(51)),
        (Format::R16Snorm, "f32", "-1.0", i(-32767)),
        (Format::R32Uint, "f32", "1.0", u(1.0f32.to_bits())),
        (
            Format::Rg8Unorm,
            "vec2<f32>",
            "vec2<f32>(0.2, 1.0)",
            parts(u, &[51, 255]),
        ),
    ] {
        let program = program_of(ty, value).rewritten(&VariantKey {
            targets_in_shader: alloc::vec![TargetInShader {
                target: 0,
                format,
                combine: false,
            }],
            ..Default::default()
        });
        let out = program.outputs(program.machine(|v| panic!("{v:?}")).enter(Vec::new()));
        assert_eq!(located(&out, 0), &want, "{format:?}");
    }
}

/// A pixel program writing `value` of the WGSL type `ty` to target 0.
fn program_of(ty: &str, value: &str) -> Program {
    program(
        ShaderStage::Fragment,
        &[],
        &format!("@fragment fn main() -> @location(0) {ty} {{ return {value}; }}"),
    )
}

/// An output combined with a target of another kind than its own is refused by name, as Direct3D blends floats
/// and does logic on integers alone; one written over it keeps its bits.
#[test]
fn an_output_of_another_kind_is_not_combined() {
    let key = |format: Format, combine: bool| VariantKey {
        samples: 1,
        targets_in_shader: alloc::vec![TargetInShader {
            target: 0,
            format,
            combine,
        }],
        ..Default::default()
    };
    let name = Some(ConvertError::Unsupported(crate::refusal::TARGETS_IN_SHADER));
    for (ty, format, same) in [
        ("vec4<f32>", Format::Rgba32Uint, Format::Rgba32Float),
        ("vec4<u32>", Format::Rgba32Float, Format::Rgba32Uint),
        ("vec4<i32>", Format::Rgba16Float, Format::Rgba16Uint),
    ] {
        let of = |key: &VariantKey| program_of(ty, &format!("{ty}()")).refused(key);
        assert_eq!(of(&key(format, true)), name, "{ty} into {format:?}");
        assert_eq!(of(&key(format, false)), None, "{ty} into {format:?}");
        assert_eq!(of(&key(same, true)), None, "{ty} into {same:?}");
    }
}

/// A saturated source alpha is the source's alpha where the old value leaves room for it, and that room where not.
#[test]
fn a_saturated_alpha_is_the_smaller_of_the_two() {
    let program = combining(0, Format::Rgba32Float, "vec4<f32>");
    let codes = Codes {
        color: (F::SrcAlphaSaturated, F::Zero, O::Add),
        ..KEEP_NEW
    };
    for (alpha, taken) in [(0.25, 0.625), (0.6875, 0.3125)] {
        let old = vec4([OLD[0], OLD[1], OLD[2], alpha]);
        let got = ran(
            &program,
            0,
            codes,
            [&vec4(SOURCE), &vec4(SECOND), &vec4(SECOND)],
            &old,
        );
        let [r, g, b, a] = SOURCE;
        assert_eq!(got, vec4([r * taken, g * taken, b * taken, a]), "{alpha}");
    }
}
