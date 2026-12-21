//! The lowering's tables, against the rules they implement, written out here apart from the code.

use super::*;

/// A shader of `stage` with no instruction but its entry point.
fn entry_only(stage: u64) -> Ir {
    Ir {
        ops: vec![Op {
            code: code::ENTRY_POINT,
            flags: 0,
            ty: Ty::default(),
            refs: vec![1],
            lits: vec![stage],
        }],
        spaces: false,
    }
}

/// Every built-in value dxbc-spirv numbers (`ir/ir.h`, `BuiltIn`: 0 to 38), and two past it.
const BUILT_INS: core::ops::Range<u64> = 0..41;

/// The built-in values Direct3D gives each stage (its system-value semantics), as inputs and as
/// outputs, less what the conversion refuses (`crate::refusal`); a pixel shader's clip and cull
/// distances and any stage's sample count only with the variant that carries them.
fn allowed(stage: SourceStage, input: bool, b: u64, variant: &VariantKey) -> bool {
    use SourceStage::*;
    use builtin::*;
    if input && b == SAMPLE_COUNT {
        return variant.samples != 0;
    }
    let list: &[u64] = match (stage, input) {
        (Vertex, true) => &[VERTEX_ID, INSTANCE_ID],
        (Vertex, false) => &[POSITION, CLIP_DISTANCE, CULL_DISTANCE],
        (Hull, true) => &[
            POSITION,
            PRIMITIVE_ID,
            TESS_CONTROL_POINT_ID,
            TESS_CONTROL_POINT_COUNT_IN,
        ],
        (Hull, false) => &[POSITION, TESS_FACTOR_INNER, TESS_FACTOR_OUTER],
        (Domain, true) => &[
            POSITION,
            PRIMITIVE_ID,
            TESS_COORD,
            TESS_CONTROL_POINT_COUNT_IN,
            TESS_FACTOR_INNER,
            TESS_FACTOR_OUTER,
        ],
        (Domain, false) => &[POSITION, CLIP_DISTANCE, CULL_DISTANCE],
        (Geometry, true) => &[
            POSITION,
            PRIMITIVE_ID,
            GS_INSTANCE_ID,
            GS_VERTEX_COUNT_IN,
            CLIP_DISTANCE,
            CULL_DISTANCE,
        ],
        (Geometry, false) => &[
            POSITION,
            CLIP_DISTANCE,
            CULL_DISTANCE,
            LAYER_INDEX,
            VIEWPORT_INDEX,
            PRIMITIVE_ID,
        ],
        (Pixel, true) => {
            if b == CLIP_DISTANCE {
                return variant.flags.contains(VariantFlags::CLIP_DISTANCE)
                    && variant.linked.clip_distances > 0;
            }
            if b == CULL_DISTANCE {
                return variant.flags.contains(VariantFlags::CULL_DISTANCE_LINKED);
            }
            &[
                POSITION,
                IS_FRONT_FACE,
                PRIMITIVE_ID,
                SAMPLE_ID,
                SAMPLE_MASK,
                LAYER_INDEX,
                VIEWPORT_INDEX,
            ]
        }
        (Pixel, false) => &[DEPTH, SAMPLE_MASK],
        (Compute, true) => &[
            WORKGROUP_ID,
            GLOBAL_THREAD_ID,
            LOCAL_THREAD_ID,
            LOCAL_THREAD_INDEX,
        ],
        (Compute, false) => &[],
    };
    list.contains(&b)
}

/// The refusal a built-in value the stage does not take names (`crate::refusal`).
fn refusal_of(b: u64) -> &'static str {
    use builtin::*;
    match b {
        CLIP_DISTANCE => crate::refusal::CLIP_DISTANCE,
        CULL_DISTANCE => crate::refusal::CULL_DISTANCE,
        PRIMITIVE_ID => crate::refusal::PRIMITIVE_ID,
        LAYER_INDEX => crate::refusal::RENDER_TARGET_ARRAY_INDEX,
        VIEWPORT_INDEX => crate::refusal::VIEWPORT_ARRAY_INDEX,
        SAMPLE_COUNT => crate::refusal::SAMPLE_COUNT,
        SAMPLE_POSITION => crate::refusal::SAMPLE_POSITION,
        STENCIL_REF => crate::refusal::STENCIL_REF,
        IS_FULLY_COVERED => crate::refusal::INNER_COVERAGE,
        _ => crate::refusal::BUILT_IN,
    }
}

#[test]
fn each_stage_takes_exactly_its_built_in_values() {
    let stages = [
        (ir::stage::VERTEX, SourceStage::Vertex),
        (ir::stage::HULL, SourceStage::Hull),
        (ir::stage::DOMAIN, SourceStage::Domain),
        (ir::stage::GEOMETRY, SourceStage::Geometry),
        (ir::stage::PIXEL, SourceStage::Pixel),
        (ir::stage::COMPUTE, SourceStage::Compute),
    ];
    let plain = VariantKey::default();
    let distances = wcontainers_gpu::reflect::LinkedValues {
        clip_distances: 2,
        ..Default::default()
    };
    let linked = VariantKey {
        samples: 4,
        flags: VariantFlags::CLIP_DISTANCE | VariantFlags::CULL_DISTANCE_LINKED,
        linked: distances,
        ..Default::default()
    };
    // The flag without distances, and distances without the flag.
    let flag_only = VariantKey {
        flags: VariantFlags::CLIP_DISTANCE,
        ..Default::default()
    };
    let distances_only = VariantKey {
        linked: distances,
        ..Default::default()
    };
    let mut taken = 0;
    for variant in [&plain, &linked, &flag_only, &distances_only] {
        for (code, stage) in stages {
            let ir = entry_only(code);
            let l = Lowering::new(&ir, variant).expect("an entry point alone");
            assert_eq!(l.stage, stage);
            for input in [true, false] {
                for b in BUILT_INS {
                    let got = l.check_builtin(b, input);
                    if allowed(stage, input, b, variant) {
                        assert_eq!(got, Ok(()), "{stage:?} input {input} built-in {b}");
                        taken += 1;
                    } else {
                        assert_eq!(
                            got,
                            Err(ConvertError::Unsupported(refusal_of(b))),
                            "{stage:?} input {input} built-in {b}"
                        );
                    }
                }
            }
        }
    }
    // Per variant: 2 + 3 + 4 + 3 + 6 + 3 + 6 + 6 + 7 + 2 + 4 = 46, the sample count adding 6 and the
    // pixel distances 2 with the linked variant.
    assert_eq!(taken, 46 * 4 + 6 + 2);
}

/// A float stage value's interpolation for each of the sixteen sets of Direct3D's modifiers
/// (`ir::interp` bits: flat 1, centroid 2, sample 4, no perspective 8), one row each: `nointerpolation`
/// is flat; otherwise `noperspective` makes it linear, and `centroid` or else `sample` moves where it is
/// taken (a value with both, which fxc does not write, is centroid). Any value that is not a float is
/// flat whatever its modifiers.
const FLOAT_INTERPOLATION: [Interpolation; 16] = {
    use Interpolation::*;
    [
        Perspective,
        Flat,
        PerspectiveCentroid,
        Flat,
        PerspectiveSample,
        Flat,
        PerspectiveCentroid,
        Flat,
        Linear,
        Flat,
        LinearCentroid,
        Flat,
        LinearSample,
        Flat,
        LinearCentroid,
        Flat,
    ]
};

#[test]
fn stage_values_take_their_interpolation_kind_and_place() {
    // dxbc-spirv's mode bits (`ir/ir.h`, `InterpolationMode`): flat 1, centroid 2, sample 4,
    // no perspective 8.
    assert_eq!(
        [
            interp::FLAT,
            interp::CENTROID,
            interp::SAMPLE,
            interp::NO_PERSPECTIVE
        ],
        [1, 2, 4, 8]
    );
    for (code, kind) in [
        (scalar::F32, ValueKind::Float),
        (scalar::I32, ValueKind::Sint),
        (scalar::U32, ValueKind::Uint),
    ] {
        for modes in 0..16 {
            let p = Placed {
                location: Some(3),
                component: 1,
                member: Basic {
                    scalar: code,
                    size: 2,
                },
                modes,
                system: None,
                stream: 1,
            };
            let v = stage_value("TEXCOORD".into(), 2, &p, false);
            assert_eq!(
                v.interpolation,
                if kind == ValueKind::Float {
                    FLOAT_INTERPOLATION[modes as usize]
                } else {
                    Interpolation::Flat
                },
                "modes {modes} scalar {code}"
            );
            assert_eq!(v.scalar, kind);
            assert_eq!(
                (v.register, v.location, v.component, v.mask),
                (3, 3, 1, 0b110)
            );
            assert_eq!(
                (v.semantic.as_str(), v.semantic_index, v.stream),
                ("TEXCOORD", 2, 1)
            );
            assert_eq!(v.system, None);
            let target = stage_value("SV_Target".into(), 3, &p, true);
            assert_eq!(target.system, Some(SystemValue::Target(3)));
        }
    }
}

/// A geometry program's input arrays hold one value per vertex of its primitive. dxbc-spirv takes an
/// input array's count from the program's declaration (`dxbc_io_map.cpp`, `declareIoRegisters`), so
/// a damaged program may declare another: an input at a location, and a clip distance input, one
/// vertex past `gs_distances`' triangle, are each refused by name.
#[test]
fn geometry_inputs_counted_past_their_primitive_are_refused() {
    extern crate std;
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/own/gs_distances.dxbc"
    ))
    .expect("gs_distances.dxbc");
    let variant = VariantKey::default();
    let ir = crate::dxbc::to_ir(&bytes).expect("its IR");
    assert!(lower(&ir, &variant).is_ok());
    let located = |op: &Op| op.code == code::DCL_INPUT;
    let clip = |op: &Op| {
        op.code == code::DCL_INPUT_BUILT_IN && op.lits.first() == Some(&builtin::CLIP_DISTANCE)
    };
    for edited in [&located as &dyn Fn(&Op) -> bool, &clip] {
        let mut ir = crate::dxbc::to_ir(&bytes).expect("its IR");
        let op = ir
            .ops
            .iter_mut()
            .find(|op| edited(op) && op.ty.dims.last() == Some(&3))
            .expect("an input of each triangle vertex");
        *op.ty.dims.last_mut().expect("its count") = 4;
        assert_eq!(
            lower(&ir, &variant).err(),
            Some(ConvertError::Unsupported(
                crate::refusal::GEOMETRY_INPUT_SHAPE
            ))
        );
    }
}

/// Each interpolation the variant asks of a vertex output is written with naga's interpolation and
/// sampling of the same name, both parts of a combined one kept; a location not asked takes none.
#[test]
fn each_asked_output_interpolation_is_written_as_asked() {
    use naga::{Interpolation as I, Sampling as S};
    let cases = [
        (
            Interpolation::Perspective,
            (Some(I::Perspective), Some(S::Center)),
        ),
        (Interpolation::Linear, (Some(I::Linear), Some(S::Center))),
        (Interpolation::Flat, (Some(I::Flat), None)),
        (
            Interpolation::PerspectiveCentroid,
            (Some(I::Perspective), Some(S::Centroid)),
        ),
        (
            Interpolation::LinearCentroid,
            (Some(I::Linear), Some(S::Centroid)),
        ),
        (
            Interpolation::PerspectiveSample,
            (Some(I::Perspective), Some(S::Sample)),
        ),
        (
            Interpolation::LinearSample,
            (Some(I::Linear), Some(S::Sample)),
        ),
    ];
    for (asked, want) in cases {
        let modes = output_modes(&[(1, Interpolation::Flat), (3, asked)], 3);
        assert_eq!(naga_interpolation(modes), want, "{asked:?}");
    }
    assert_eq!(output_modes(&[(1, Interpolation::Flat)], 3), 0);
}

/// The IR's scalar types the common form cannot hold are refused by name: every 8- and 16-bit type
/// and every minimum precision one, the 64-bit integers and the 64-bit float; a number that names no
/// type is malformed.
#[test]
fn each_scalar_type_without_a_common_form_is_refused_by_name() {
    let refused = [
        (scalar::I8, crate::refusal::TYPE_16_BIT),
        (scalar::I16, crate::refusal::TYPE_16_BIT),
        (scalar::U8, crate::refusal::TYPE_16_BIT),
        (scalar::U16, crate::refusal::TYPE_16_BIT),
        (scalar::F16, crate::refusal::TYPE_16_BIT),
        (scalar::MIN_I16, crate::refusal::TYPE_16_BIT),
        (scalar::MIN_U16, crate::refusal::TYPE_16_BIT),
        (scalar::MIN_F16, crate::refusal::TYPE_16_BIT),
        (scalar::MIN_F10, crate::refusal::TYPE_16_BIT),
        (scalar::I64, crate::refusal::TYPE_64_BIT_INTEGER),
        (scalar::U64, crate::refusal::TYPE_64_BIT_INTEGER),
        (scalar::F64, crate::refusal::FLOAT_64),
    ];
    for (s, name) in refused {
        assert_eq!(
            Lowering::scalar(s),
            Err(ConvertError::Unsupported(name)),
            "scalar {s}"
        );
    }
    let taken = [
        (scalar::BOOL, Scalar::BOOL),
        (scalar::I32, Scalar::I32),
        (scalar::U32, Scalar::U32),
        (scalar::UNKNOWN, Scalar::U32),
        (scalar::F32, Scalar::F32),
    ];
    for (s, want) in taken {
        assert_eq!(Lowering::scalar(s), Ok(want), "scalar {s}");
    }
    let named: Vec<u8> = refused
        .iter()
        .map(|r| r.0)
        .chain(taken.iter().map(|t| t.0))
        .collect();
    let unnamed = (0..=u8::MAX)
        .find(|s| !named.contains(s))
        .expect("a free number");
    assert!(matches!(
        Lowering::scalar(unnamed),
        Err(ConvertError::Malformed(_))
    ));
}

/// A comparison asks whether level 0 exists exactly when it is `0 < levels` (`ult`), or
/// `levels > 0` or `levels != 0` (`ugt`, `ine`), of a texture's level count and the constant 0:
/// with the operands the other way round, another constant, or another comparison it does not.
#[test]
fn only_a_compare_of_zero_with_the_level_count_asks_for_level_zero() {
    let op = |code, refs: Vec<u32>, lits: Vec<u64>| Op {
        code,
        flags: 0,
        ty: Ty::default(),
        refs,
        lits,
    };
    // Ids 1, 2 and 3: the constant 0, a level count, the constant 1.
    let ir = Ir {
        ops: vec![
            op(code::CONSTANT, vec![], vec![0]),
            op(code::IMAGE_QUERY_MIPS, vec![], vec![]),
            op(code::CONSTANT, vec![], vec![1]),
        ],
        spaces: false,
    };
    let cases = [
        (code::U_LT, [1, 2], true),
        (code::U_GT, [2, 1], true),
        (code::I_NE, [2, 1], true),
        (code::U_LT, [2, 1], false),
        (code::U_GT, [1, 2], false),
        (code::I_NE, [1, 2], false),
        (code::U_LT, [3, 2], false),
        (code::U_GT, [2, 3], false),
        (code::U_LT, [1, 1], false),
        (code::F_EQ, [2, 1], false),
    ];
    for (c, refs, want) in cases {
        let compare = op(c, refs.to_vec(), vec![]);
        assert_eq!(level_zero_check(&ir, &compare), want, "{c} {refs:?}");
    }
}

/// The reflection names each built-in value Direct3D gives a system-value semantic by that
/// semantic: `SV_Position`, `SV_VertexID`, `SV_InstanceID`, `SV_IsFrontFace`, `SV_PrimitiveID`,
/// `SV_SampleIndex`, `SV_Coverage`, `SV_Depth`, `SV_ClipDistance`, `SV_CullDistance`,
/// `SV_RenderTargetArrayIndex` and `SV_ViewportArrayIndex`; every other built-in value has none.
#[test]
fn each_built_in_value_is_reflected_as_its_semantic() {
    use builtin::*;
    let named = [
        (POSITION, SystemValue::Position),
        (VERTEX_ID, SystemValue::VertexId),
        (INSTANCE_ID, SystemValue::InstanceId),
        (IS_FRONT_FACE, SystemValue::FrontFacing),
        (PRIMITIVE_ID, SystemValue::PrimitiveId),
        (SAMPLE_ID, SystemValue::SampleIndex),
        (SAMPLE_MASK, SystemValue::Coverage),
        (DEPTH, SystemValue::Depth),
        (CLIP_DISTANCE, SystemValue::ClipDistance),
        (CULL_DISTANCE, SystemValue::CullDistance),
        (LAYER_INDEX, SystemValue::RenderTargetArrayIndex),
        (VIEWPORT_INDEX, SystemValue::ViewportArrayIndex),
    ];
    for b in BUILT_INS {
        let want = named.iter().find(|(n, _)| *n == b).map(|(_, v)| *v);
        assert_eq!(system_value(b), want, "built-in {b}");
    }
}

/// A vector of one to four words takes 4, 8, 12 and 16 bytes, aligned in WGSL's layout to 4, 8, 16
/// and 16.
#[test]
fn a_vectors_size_and_alignment_follow_wgsls_layout() {
    let got: Vec<(u32, u32)> = (1..=4)
        .map(|size| {
            let b = Basic {
                scalar: scalar::F32,
                size,
            };
            (basic_size(b), basic_align(b))
        })
        .collect();
    assert_eq!(got, [(4, 4), (8, 8), (12, 16), (16, 16)]);
}

/// The zero of each scalar kind is its own zero (false for a boolean); the all-ones value is -1 as
/// a signed integer, true as a boolean and every bit set otherwise; a constant's bits are read as
/// its kind, a boolean true for any bit set.
#[test]
fn each_kinds_zero_ones_and_literal_are_its_own() {
    let kinds = [Scalar::F32, Scalar::I32, Scalar::U32, Scalar::BOOL];
    assert_eq!(
        kinds.map(zero),
        [
            Literal::F32(0.0),
            Literal::I32(0),
            Literal::U32(0),
            Literal::Bool(false)
        ]
    );
    assert_eq!(
        kinds.map(ones),
        [
            Literal::U32(u32::MAX),
            Literal::I32(-1),
            Literal::U32(u32::MAX),
            Literal::Bool(true)
        ]
    );
    let bits = 0xc000_0000u64;
    assert_eq!(
        kinds.map(|s| literal(s, bits)),
        [
            Literal::F32(-2.0),
            Literal::I32(i32::MIN >> 1),
            Literal::U32(0xc000_0000),
            Literal::Bool(true)
        ]
    );
    assert_eq!(literal(Scalar::BOOL, 0), Literal::Bool(false));
}

/// A resource array takes its declared count, or without one the rest of the layout's register
/// range holding its first register, and is refused past the slots its kind binds: 16 samplers are
/// taken and 17 refused, a range of samplers 2 to 18 gives one declared from 2 without a count 16
/// and one from 1 17 (refused), and one without a count outside every range is refused as unbounded.
#[test]
fn a_resource_arrays_length_is_bounded_by_its_kinds_slots() {
    let op = |register: u64, count: u64| Op {
        code: code::DCL_SAMPLER,
        flags: 0,
        ty: Ty::default(),
        refs: vec![],
        lits: vec![0, register, count],
    };
    let plain = VariantKey::default();
    let beyond = Err(ConvertError::Unsupported(
        crate::refusal::BINDINGS_BEYOND_LIMIT,
    ));
    assert_eq!(
        declared_length(&plain, SlotKind::Sampler, &op(0, 16)),
        Ok(16)
    );
    assert_eq!(
        declared_length(&plain, SlotKind::Sampler, &op(0, 17)),
        beyond
    );
    let ranged = VariantKey {
        register_ranges: vec![(SlotKind::Sampler, 0, 1..18)],
        ..Default::default()
    };
    assert_eq!(
        declared_length(&ranged, SlotKind::Sampler, &op(2, 0)),
        Ok(16)
    );
    assert_eq!(
        declared_length(&ranged, SlotKind::Sampler, &op(1, 0)),
        beyond
    );
    assert_eq!(
        declared_length(&plain, SlotKind::Sampler, &op(2, 0)),
        Err(ConvertError::Unsupported(
            crate::refusal::UNBOUNDED_RESOURCE_ARRAY
        ))
    );
}

/// A pixel program's helper constants are bound at the pixel stage's helper binding (12, where a
/// vertex or compute program's are at 0) whatever helper it needs: the view of a typed buffer read
/// through storage words (`ps_texel_read`) and the layout of a storage texture read through a buffer
/// of its texels (`ps_texel_image`), both built on Linux.
#[test]
fn a_pixel_programs_texel_helpers_are_at_its_helper_binding() {
    extern crate std;
    use wcontainers_gpu::{format::Format, reflect::HelperValue, reflect::TexelBufferRoute};
    let typed = VariantKey {
        texel_buffers: TexelBufferRoute::Storage,
        texel_formats: vec![(0, Format::Rgba32Float)],
        ..Default::default()
    };
    let image = VariantKey {
        texels_through_buffer: 0b10,
        storage_formats: vec![(1, Format::Rgba32Float)],
        ..Default::default()
    };
    for (name, key) in [("ps_texel_read", typed), ("ps_texel_image", image)] {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/linux")
            .join(format!("{name}.dxbc"));
        let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let c = crate::convert(crate::Source::Dxbc(&bytes), &key, None)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let texel_helper = c.reflection.helpers.iter().any(|h| {
            matches!(
                h.value,
                HelperValue::TexelBufferView { .. } | HelperValue::TexelLayout { slot: 1 }
            )
        });
        assert!(texel_helper, "{name}: {:?}", c.reflection.helpers);
        let bindings: Vec<u32> = c.modules[0]
            .module
            .global_variables
            .iter()
            .filter_map(|(_, g)| g.binding.as_ref())
            .filter(|b| b.group == wcontainers_gpu::reflect::HELPER_SET)
            .map(|b| b.binding)
            .collect();
        assert_eq!(bindings, [12], "{name}'s helper bindings");
    }
}

/// Declarations the common form cannot take are refused by name, and a temporary still declared
/// (dxbc-spirv leaves none after its SSA pass) is malformed: a pixel program's input target,
/// either kind of push data (opcodes 36 and 37) and a stream output.
#[test]
fn declarations_without_a_common_form_are_refused() {
    let plain = VariantKey::default();
    let cases = [
        (
            code::DCL_TMP,
            ConvertError::Malformed("temporary left after SSA".into()),
        ),
        (
            code::DCL_INPUT_TARGET,
            ConvertError::Unsupported(crate::refusal::INPUT_TARGET),
        ),
        (36, ConvertError::Unsupported(crate::refusal::PUSH_DATA)),
        (37, ConvertError::Unsupported(crate::refusal::PUSH_DATA)),
        (47, ConvertError::Unsupported(crate::refusal::STREAM_OUTPUT)),
    ];
    for (c, want) in cases {
        let mut ir = entry_only(ir::stage::PIXEL);
        ir.ops.push(Op {
            code: c,
            flags: 0,
            ty: Ty::default(),
            refs: vec![],
            lits: vec![],
        });
        let mut l = Lowering::new(&ir, &plain).expect("an entry point alone");
        let op = ir.ops[1].clone();
        assert_eq!(l.declare_op(2, &op), Err(want), "opcode {c}");
    }
}

/// Under Direct3D 12's numbering a register that two declarations cover counts once: with samplers
/// 0 to 3, sampler 2 again and sampler 5, registers 0, 2, 3 and 5 are slots 0, 2, 3 and 4.
#[test]
fn a_register_two_declarations_cover_takes_one_slot() {
    let sampler = |register: u64, count: u64| Op {
        code: code::DCL_SAMPLER,
        flags: 0,
        ty: Ty::default(),
        refs: vec![],
        lits: vec![0, register, count],
    };
    let mut ir = entry_only(ir::stage::PIXEL);
    ir.spaces = true;
    ir.ops.extend([sampler(0, 4), sampler(2, 1), sampler(5, 1)]);
    let plain = VariantKey::default();
    let l = Lowering::new(&ir, &plain).expect("declarations alone");
    let slots: Vec<_> = [0, 2, 3, 5]
        .into_iter()
        .map(|r| l.slot(SlotKind::Sampler, 0, r))
        .collect();
    assert_eq!(slots, [Ok(0), Ok(2), Ok(3), Ok(4)]);
}

/// The binary32 fields the lowering's bit tests and the variants' float code are built from (IEEE
/// 754: a sign bit, eight exponent bits biased by 127 above 23 fraction bits), and the largest half
/// float with its exponent bias (binary16: 65504, 15).
#[test]
fn float_fields_are_ieee_754s() {
    use crate::build;
    assert_eq!(build::F32_SIGN_MASK, 0x8000_0000);
    assert_eq!(build::F32_EXPONENT_MASK, 0x7f80_0000);
    assert_eq!(build::F32_FRACTION_MASK, 0x007f_ffff);
    assert_eq!(build::F32_FRACTION_BITS, 23);
    assert_eq!(build::F32_EXPONENT_BIAS, 127);
    assert_eq!(build::SMALL_FLOAT_EXPONENT_BIAS, 15);
    assert_eq!(build::HALF_MAX, 65504.0);
}

/// A storage texture's coordinate and layer name at most three places (dxbc-spirv's `ir/ir.md`: the
/// layer is null for an image without layers), so an atomic on a 3D texture read through a buffer of
/// its texels that also names a layer is malformed: `cs_through_volume`'s IR, its atomic given its own
/// value as a layer.
#[test]
fn a_texel_named_by_more_than_three_places_is_malformed() {
    extern crate std;
    use wcontainers_gpu::format::Format;
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/linux/cs_through_volume.dxbc");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let key = VariantKey {
        texels_through_buffer: 1,
        storage_formats: vec![(0, Format::R32Uint)],
        ..Default::default()
    };
    let mut ir = crate::dxbc::to_ir(&bytes).expect("cs_through_volume reads");
    assert!(
        lower(&ir, &key).is_ok(),
        "cs_through_volume as built lowers"
    );
    let atomic = ir
        .ops
        .iter_mut()
        .find(|o| o.code == code::IMAGE_ATOMIC)
        .expect("an image atomic");
    assert_eq!(atomic.refs[1], 0, "a 3D texture's atomic names no layer");
    atomic.refs[1] = atomic.refs[3];
    assert_eq!(
        lower(&ir, &key).map(|_| ()),
        Err(ConvertError::Malformed("storage texture coordinate".into()))
    );
}

/// An address into an array of structures names the array's indices, the member, then at most a
/// component of the member (dxbc-spirv makes every access of a structure one member's), so an
/// address of the array's indices alone, or with a part past the component, is malformed, and one
/// naming a member's component lowers: `cs_struct_vector`'s IR, a load of its group shared
/// structures given each address in turn, the component 0 of its second member.
#[test]
fn a_structure_address_names_its_member_and_at_most_a_component() {
    extern crate std;
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/linux/cs_struct_vector.dxbc");
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let plain = VariantKey::default();
    let ir = crate::dxbc::to_ir(&bytes).expect("cs_struct_vector reads");
    assert!(
        lower(&ir, &plain).is_ok(),
        "cs_struct_vector as built lowers"
    );
    let load = ir
        .ops
        .iter()
        .position(|o| o.code == code::LDS_LOAD && o.ty.basic().is_some_and(|b| b.size == 1))
        .expect("a group shared load of one scalar");
    let ty = &ir.op(ir.ops[load].refs[0]).expect("its declaration").ty;
    let dims = ty.dims.len();
    assert!(ty.members.len() > 1, "a structure: {ty:?}");
    let member = 1;
    let with_address = |parts: Vec<u64>| {
        let mut ir = crate::dxbc::to_ir(&bytes).expect("cs_struct_vector reads");
        ir.ops.push(Op {
            code: code::CONSTANT,
            flags: 0,
            ty: Ty {
                dims: vec![],
                members: vec![Basic {
                    scalar: scalar::U32,
                    size: parts.len() as u8,
                }],
            },
            refs: vec![],
            lits: parts,
        });
        ir.ops[load].refs[1] = ir.ops.len() as u32;
        lower(&ir, &plain).map(|_| ())
    };
    let indices = vec![0; dims];
    let address = |rest: &[u64]| [&indices[..], rest].concat();
    let malformed = Err(ConvertError::Malformed("a struct member's address".into()));
    assert_eq!(with_address(address(&[member, 0])), Ok(()));
    assert_eq!(with_address(address(&[])), malformed);
    assert_eq!(with_address(address(&[member, 0, 0])), malformed);
}

/// Direct3D's per-sample clamp is taken through gradients, so only a plain sample of a texture that is
/// not a cube, at an implicit level, in a pixel shader takes it; every other sample given a clamp is
/// refused by name. Each program's IR (each lowers as built) has its one plain sample given a clamp
/// (a constant of the program) and its level taken away, so that one rule alone refuses it: the depth
/// texture of `ps_depth_zero_level` (a pixel shader), the cube of the rig's `textures.ps_cube`, and
/// the sample of `cs_view_sampled` (a compute shader).
#[test]
fn a_clamp_is_taken_only_by_a_plain_sample_in_a_pixel_shader() {
    extern crate std;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let plain = VariantKey::default();
    // `cs_view_sampled` writes its storage texture u0, which needs its format.
    let written = VariantKey {
        storage_formats: vec![(0, wcontainers_gpu::format::Format::Rgba32Uint)],
        ..Default::default()
    };
    for (path, plain) in [
        ("tests/linux/ps_depth_zero_level.dxbc", &plain),
        (
            "../graphics-test/shaders/dxbc/textures.ps_cube.dxbc",
            &plain,
        ),
        ("tests/own/cs_view_sampled.dxbc", &written),
    ] {
        let bytes = std::fs::read(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        let mut ir = crate::dxbc::to_ir(&bytes).unwrap_or_else(|e| panic!("{path}: {e}"));
        assert!(lower(&ir, plain).is_ok(), "{path} as built lowers");
        let constant = ir
            .ops
            .iter()
            .position(|o| o.code == code::CONSTANT)
            .map(|i| i as u32 + 1)
            .unwrap_or_else(|| panic!("{path}: a constant"));
        let mut samples = ir
            .ops
            .iter_mut()
            .filter(|o| o.code == code::IMAGE_SAMPLE && o.refs.get(10) == Some(&0));
        let sample = samples
            .next()
            .unwrap_or_else(|| panic!("{path}: a plain sample"));
        assert!(samples.next().is_none(), "{path}: one plain sample");
        assert_eq!(sample.refs[7], 0, "{path}: no clamp as built");
        sample.refs[5] = 0;
        sample.refs[7] = constant;
        assert_eq!(
            lower(&ir, plain).map(|_| ()),
            Err(ConvertError::Unsupported(crate::refusal::SAMPLE_CLAMP)),
            "{path}"
        );
    }
}

/// The math functions, with their arguments (a splat's as its value), of every function and entry
/// point of a program converted by the DXBC route.
fn math_of_own(dxbc: &[u8]) -> Vec<(MathFunction, Vec<Expression>)> {
    let m = crate::convert(crate::Source::Dxbc(dxbc), &VariantKey::default(), None)
        .unwrap_or_else(|e| panic!("{e}"))
        .modules
        .swap_remove(0)
        .module;
    let functions = m
        .functions
        .iter()
        .map(|(_, f)| f)
        .chain(m.entry_points.iter().map(|ep| &ep.function));
    let mut found = Vec::new();
    for f in functions {
        for (_, e) in f.expressions.iter() {
            if let Expression::Math {
                fun,
                arg,
                arg1,
                arg2,
                ..
            } = *e
            {
                let args = [Some(arg), arg1, arg2]
                    .into_iter()
                    .flatten()
                    .map(|a| match f.expressions[a] {
                        Expression::Splat { value, .. } => f.expressions[value].clone(),
                        ref e => e.clone(),
                    })
                    .collect();
                found.push((fun, args));
            }
        }
    }
    found
}

/// A dot product stays one (dxbc-spirv's `lowerDot` off), so the back end's own dot gives
/// Direct3D's `dp4`: a vertex program multiplying its position by a matrix (`vs_evaluate`) has
/// four.
#[test]
fn dot_products_stay_dot_products() {
    let math = math_of_own(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/own/vs_evaluate.dxbc"
    )));
    let dots = math.iter().filter(|(f, _)| *f == MathFunction::Dot).count();
    assert!(dots >= 4, "{dots}");
}

/// `f32tof16` is lowered here (dxbc-spirv's `lowerF32toF16` off): a finite value is clamped to
/// the half's range (Direct3D rounds toward zero, so only an infinity becomes one), then packed by
/// the back end's own `pack2x16float`, once for each of `ps_half`'s four, with no function of
/// dxbc-spirv's between.
#[test]
fn f32tof16_is_clamped_to_the_halfs_range_then_packed() {
    let math = math_of_own(include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/own/ps_half.dxbc"
    )));
    let packs = math
        .iter()
        .filter(|(f, _)| *f == MathFunction::Pack2x16float)
        .count();
    assert_eq!(packs, 4);
    let half_clamps = math
        .iter()
        .filter(|(f, args)| {
            *f == MathFunction::Clamp
                && args.iter().any(|a| {
                    matches!(*a, Expression::Literal(Literal::F32(v)) if v == crate::build::HALF_MAX)
                })
        })
        .count();
    assert_eq!(half_clamps, 4);
}

/// The position moved to its declared place is stored into the position's own variable, the one
/// the entry point stores the position argument into: in `ps_evaluate` (run per sample) into four
/// samples.
#[test]
fn a_moved_position_is_stored_into_the_positions_own_variable() {
    let m = crate::convert(
        crate::Source::Dxbc(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/own/ps_evaluate.dxbc"
        ))),
        &VariantKey {
            samples: 4,
            ..VariantKey::default()
        },
        None,
    )
    .unwrap_or_else(|e| panic!("{e}"))
    .modules
    .swap_remove(0)
    .module;
    let f = &m.entry_points[0].function;
    let position = Some(naga::Binding::BuiltIn(naga::BuiltIn::Position {
        invariant: false,
    }));
    let is_position = |e: Handle<Expression>| {
        matches!(f.expressions[e], Expression::FunctionArgument(i)
            if f.arguments[i as usize].binding == position)
    };
    // (the stored global, the value)
    let mut stores = Vec::new();
    let mut stack = vec![&f.body];
    while let Some(b) = stack.pop() {
        for s in b.iter() {
            match *s {
                Statement::Store { pointer, value } => {
                    if let Expression::GlobalVariable(g) = f.expressions[pointer] {
                        stores.push((g, value));
                    }
                }
                Statement::Block(ref b) => stack.push(b),
                Statement::If {
                    ref accept,
                    ref reject,
                    ..
                } => stack.extend([accept, reject]),
                _ => {}
            }
        }
    }
    let taken: Vec<_> = stores
        .iter()
        .filter(|&&(_, v)| is_position(v))
        .map(|&(g, _)| g)
        .collect();
    // The move: the position plus its slopes along x, plus along y.
    let moved: Vec<_> = stores
        .iter()
        .filter(|&&(_, v)| match f.expressions[v] {
            Expression::Binary {
                op: BinaryOperator::Add,
                left,
                ..
            } => matches!(f.expressions[left], Expression::Binary {
                op: BinaryOperator::Add, left, .. } if is_position(left)),
            _ => false,
        })
        .map(|&(g, _)| g)
        .collect();
    assert_eq!(moved.len(), 1, "{stores:?}");
    assert!(taken.contains(&moved[0]), "{taken:?} {moved:?} {stores:?}");
}

/// A domain program's input as the describer gives it: (side, register and component, built-in,
/// counts innermost first, member, per control point).
type DomainValue = (
    geometry::Side,
    Option<(u32, u32)>,
    Option<u64>,
    Vec<u32>,
    Basic,
    bool,
);

const DOMAIN_F32X4: Basic = Basic {
    scalar: crate::ir::scalar::F32,
    size: 4,
};

/// A domain program's input function made for `domain` from `values`: the result and the module.
fn domain_inputs(domain: u8, values: Vec<DomainValue>) -> (Result<Handle<Function>>, Module) {
    let mut m = Module::default();
    let ty = crate::build::scalar(&mut m, Scalar::U32);
    let values: Vec<hull::TessellationValue> = values
        .into_iter()
        .map(
            |(side, location, builtin, dims, member, per_point)| hull::TessellationValue {
                var: m.global_variables.append(
                    GlobalVariable {
                        name: None,
                        space: AddressSpace::Private,
                        binding: None,
                        ty,
                        init: None,
                        memory_decorations: Default::default(),
                    },
                    Span::UNDEFINED,
                ),
                side,
                location,
                builtin,
                ty: Ty {
                    dims,
                    members: vec![member],
                },
                per_point,
            },
        )
        .collect();
    let mut pass = hull::DomainPass {
        module: &mut m,
        tessellation: hull::Tessellation {
            domain,
            points_in: 3,
            ..hull::Tessellation::default()
        },
        values: &values,
    };
    let made = pass.inputs().map(|(f, _)| f);
    (made, m)
}

/// The statements of `f`, nested ones too.
fn every_statement(f: &Function) -> Vec<&Statement> {
    let mut found = Vec::new();
    let mut stack = vec![&f.body];
    while let Some(b) = stack.pop() {
        for s in b.iter() {
            found.push(s);
            match *s {
                Statement::Block(ref b) => stack.push(b),
                Statement::If {
                    ref accept,
                    ref reject,
                    ..
                } => stack.extend([accept, reject]),
                Statement::Loop {
                    ref body,
                    ref continuing,
                    ..
                } => stack.extend([body, continuing]),
                _ => {}
            }
        }
    }
    found
}

/// The values stored into global `g`, directly or into an element of it.
fn stored_into(f: &Function, g: Handle<GlobalVariable>) -> Vec<Handle<Expression>> {
    every_statement(f)
        .into_iter()
        .filter_map(|s| match *s {
            Statement::Store { pointer, value } => {
                let base = match f.expressions[pointer] {
                    Expression::AccessIndex { base, .. } => base,
                    _ => pointer,
                };
                (f.expressions[base] == Expression::GlobalVariable(g)).then_some(value)
            }
            _ => None,
        })
        .collect()
}

/// The input control point count a domain program reads is the control point data's count (3
/// here), not the four of a tessellation factor array listed first; without control point data
/// there is none to read.
#[test]
fn a_domain_programs_point_count_is_its_control_point_datas() {
    use geometry::Side::Input;
    let factor = (
        Input,
        None,
        Some(builtin::TESS_FACTOR_OUTER),
        vec![4],
        Basic {
            scalar: crate::ir::scalar::F32,
            size: 1,
        },
        true,
    );
    let data = (Input, Some((0, 0)), None, vec![3], DOMAIN_F32X4, true);
    let count = (
        Input,
        None,
        Some(builtin::TESS_CONTROL_POINT_COUNT_IN),
        Vec::new(),
        Basic {
            scalar: crate::ir::scalar::U32,
            size: 1,
        },
        false,
    );
    let (made, m) = domain_inputs(
        hull::DOMAIN_TRIANGLE,
        vec![factor.clone(), data, count.clone()],
    );
    let f = &m.functions[made.unwrap_or_else(|e| panic!("{e}"))];
    let var = m.global_variables.iter().nth(2).expect("the count").0;
    let values: Vec<_> = stored_into(f, var)
        .into_iter()
        .map(|v| f.expressions[v].clone())
        .collect();
    assert_eq!(values, [Expression::Literal(Literal::U32(3))]);
    let (made, _) = domain_inputs(hull::DOMAIN_TRIANGLE, vec![factor, count]);
    assert_eq!(
        made.err(),
        Some(unsupported(crate::refusal::DOMAIN_POINT_COUNT))
    );
}

/// A domain input at registers takes registers below 32 (the hull program's locations): one at
/// 31 is read, rows from 31 to 32 and the position as a location of its own are not refused for
/// the position and refused otherwise; three rows from 16 fit.
#[test]
fn a_domain_inputs_registers_end_by_thirty_two() {
    use geometry::Side::Input;
    let refused = Some(unsupported(crate::refusal::DOMAIN_INPUT_LOCATION));
    for (name, value, err) in [
        (
            "register 31",
            (Input, Some((31, 0)), None, vec![3], DOMAIN_F32X4, true),
            None,
        ),
        (
            "rows 31 and 32",
            (Input, Some((31, 0)), None, vec![2, 3], DOMAIN_F32X4, true),
            refused.clone(),
        ),
        (
            "rows 16 to 18",
            (Input, Some((16, 0)), None, vec![3, 3], DOMAIN_F32X4, true),
            None,
        ),
        (
            "position",
            (
                Input,
                None,
                Some(builtin::POSITION),
                vec![3],
                DOMAIN_F32X4,
                true,
            ),
            None,
        ),
    ] {
        let (made, _) = domain_inputs(hull::DOMAIN_TRIANGLE, vec![value]);
        assert_eq!(made.err(), err, "{name}");
    }
}

/// Each row of a domain input of rows takes its own slot from the header: rows at registers 2 and
/// 3 read header words `SLOTS` + 2 and + 3.
#[test]
fn each_row_of_a_domain_input_reads_its_own_slot() {
    use geometry::Side::Input;
    let (made, m) = domain_inputs(
        hull::DOMAIN_TRIANGLE,
        vec![(Input, Some((2, 0)), None, vec![2, 3], DOMAIN_F32X4, true)],
    );
    let f = &m.functions[made.unwrap_or_else(|e| panic!("{e}"))];
    let patches = m
        .global_variables
        .iter()
        .find(|(_, g)| {
            g.binding
                .is_some_and(|b| b.binding == wcontainers_gpu::reflect::DOMAIN_PATCHES_BINDING)
        })
        .expect("the records")
        .0;
    let mut read: Vec<u32> = f
        .expressions
        .iter()
        .filter_map(|(_, e)| match *e {
            Expression::Access { base, index }
                if f.expressions[base] == Expression::GlobalVariable(patches) =>
            {
                match f.expressions[index] {
                    Expression::Literal(Literal::U32(w)) => Some(w),
                    _ => None,
                }
            }
            _ => None,
        })
        .filter(|&w| w >= crate::stage::tess::SLOTS)
        .collect();
    read.sort_unstable();
    read.dedup();
    let slots = crate::stage::tess::SLOTS;
    assert_eq!(read, [slots + 2, slots + 3]);
}

/// The tessellation coordinate is three f32 components, never an array: (u, v, 1 - u - v) in the
/// triangle domain, (u, v, 0) in the others.
#[test]
fn the_tessellation_coordinate_is_three_floats_with_w_by_the_domain() {
    use geometry::Side::Input;
    let coordinate = |dims: Vec<u32>, scalar, size| {
        (
            Input,
            None,
            Some(builtin::TESS_COORD),
            dims,
            Basic { scalar, size },
            false,
        )
    };
    let f32 = crate::ir::scalar::F32;
    let refused = Some(unsupported(crate::refusal::DOMAIN_INPUT_SHAPE));
    for (name, value) in [
        ("pair", coordinate(Vec::new(), f32, 2)),
        (
            "unsigned",
            coordinate(Vec::new(), crate::ir::scalar::U32, 3),
        ),
        ("array", coordinate(vec![1], f32, 3)),
    ] {
        let (made, _) = domain_inputs(hull::DOMAIN_TRIANGLE, vec![value]);
        assert_eq!(made.err(), refused, "{name}");
    }
    for (domain, triangle) in [(hull::DOMAIN_TRIANGLE, true), (hull::DOMAIN_QUAD, false)] {
        let (made, m) = domain_inputs(domain, vec![coordinate(Vec::new(), f32, 3)]);
        let f = &m.functions[made.unwrap_or_else(|e| panic!("{e}"))];
        let var = m.global_variables.iter().next().expect("the coordinate").0;
        let stored = stored_into(f, var);
        let [value] = stored[..] else {
            panic!("{stored:?}");
        };
        let Expression::Compose { ref components, .. } = f.expressions[value] else {
            panic!("{:?}", f.expressions[value]);
        };
        let w = &f.expressions[components[2]];
        match triangle {
            true => assert!(
                matches!(*w, Expression::Binary { op: BinaryOperator::Subtract, left, .. }
                    if matches!(f.expressions[left], Expression::Binary {
                        op: BinaryOperator::Subtract, left, .. }
                        if f.expressions[left] == Expression::Literal(Literal::F32(1.0)))),
                "{w:?}"
            ),
            false => assert_eq!(*w, Expression::Literal(Literal::F32(0.0))),
        }
    }
}

/// A built-in input other than those a domain program takes is refused by name; the inner
/// tessellation factors are read from the record's words 4 and 5 past the factors' base.
#[test]
fn domain_factors_are_read_from_their_words_and_other_built_ins_refused() {
    use geometry::Side::Input;
    let scalar = Basic {
        scalar: crate::ir::scalar::F32,
        size: 1,
    };
    let (made, _) = domain_inputs(
        hull::DOMAIN_TRIANGLE,
        vec![(
            Input,
            None,
            Some(builtin::VERTEX_ID),
            Vec::new(),
            scalar,
            false,
        )],
    );
    assert_eq!(made.err(), Some(unsupported(crate::refusal::DOMAIN_INPUT)));
    let (made, m) = domain_inputs(
        hull::DOMAIN_QUAD,
        vec![(
            Input,
            None,
            Some(builtin::TESS_FACTOR_INNER),
            vec![2],
            scalar,
            false,
        )],
    );
    let f = &m.functions[made.unwrap_or_else(|e| panic!("{e}"))];
    let var = m.global_variables.iter().next().expect("the factors").0;
    let words: Vec<u32> = stored_into(f, var)
        .into_iter()
        .map(|v| {
            let Expression::As { expr, .. } = f.expressions[v] else {
                panic!("{:?}", f.expressions[v]);
            };
            let Expression::Load { pointer } = f.expressions[expr] else {
                panic!("{:?}", f.expressions[expr]);
            };
            let Expression::Access { index, .. } = f.expressions[pointer] else {
                panic!("{:?}", f.expressions[pointer]);
            };
            let Expression::Binary { right, .. } = f.expressions[index] else {
                panic!("{:?}", f.expressions[index]);
            };
            match f.expressions[right] {
                Expression::Literal(Literal::U32(w)) => w,
                ref other => panic!("{other:?}"),
            }
        })
        .collect();
    assert_eq!(words, [4, 5]);
}

/// `ps_eval_exact`, a program run per sample (it reads its sample index), lowered at `samples`, with
/// the input `EvaluateAttributeAtSample` reads (at the sample being run) declared with the modes
/// `modes`; where `share`, its other input moved beside it into the same location: the lowering's
/// module, and the evaluated input's location.
fn eval_exact(samples: u8, modes: u64, share: bool) -> (Result<Module>, u32) {
    extern crate std;
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/own/ps_eval_exact.dxbc"
    ))
    .expect("ps_eval_exact.dxbc");
    let mut ir = crate::dxbc::to_ir(&bytes).expect("its IR");
    let evaluated = ir
        .ops
        .iter()
        .find(|op| op.code == code::INTERPOLATE_AT_SAMPLE)
        .and_then(|op| op.refs.first().copied())
        .expect("an evaluation at a sample") as usize
        - 1;
    assert_eq!(ir.ops[evaluated].code, code::DCL_INPUT);
    let location = ir.ops[evaluated].lits[0];
    ir.ops[evaluated].lits.resize(3, 0);
    ir.ops[evaluated].lits[2] = modes;
    if share {
        let other = (0..ir.ops.len())
            .find(|&i| i != evaluated && ir.ops[i].code == code::DCL_INPUT)
            .expect("the other input");
        ir.ops[other].lits.resize(3, 0);
        ir.ops[other].lits[0] = location;
        ir.ops[other].lits[1] = 2;
        ir.ops[other].lits[2] = modes;
    }
    let variant = VariantKey {
        samples,
        ..VariantKey::default()
    };
    (lower(&ir, &variant).map(|(m, ..)| m), location as u32)
}

/// The interpolation and sampling of the entry point's argument at `location`.
fn taken_at(m: &Module, location: u32) -> (Option<naga::Interpolation>, Option<naga::Sampling>) {
    m.entry_points[0]
        .function
        .arguments
        .iter()
        .find_map(|a| match a.binding {
            Some(naga::Binding::Location {
                location: l,
                interpolation,
                sampling,
                ..
            }) if l == location => Some((interpolation, sampling)),
            _ => None,
        })
        .expect("an argument at the location")
}

/// An input a program run per sample reads only through evaluations at the sample being run is
/// interpolated at that sample, so that the evaluation is the hardware's value (Direct3D's
/// `EvaluateAttributeAtSample`). A centroid input keeps its centroid: with one sample the centroid
/// is the centre, and with four an evaluated centroid input is refused by name. An input sharing
/// its location with another keeps its own mode, the location being interpolated once for both.
#[test]
fn an_input_evaluated_at_its_own_sample_is_taken_there_only_where_alone_and_moved() {
    use naga::{Interpolation as I, Sampling as S};
    let ok = |r: Result<Module>| r.unwrap_or_else(|e| panic!("{e}"));
    let (m, at) = eval_exact(4, 0, false);
    assert_eq!(
        taken_at(&ok(m), at),
        (Some(I::Perspective), Some(S::Sample))
    );
    let (m, at) = eval_exact(1, interp::CENTROID, false);
    assert_eq!(
        taken_at(&ok(m), at),
        (Some(I::Perspective), Some(S::Centroid))
    );
    let (m, _) = eval_exact(4, interp::CENTROID, false);
    assert_eq!(
        m.err(),
        Some(ConvertError::Unsupported(
            crate::refusal::EVALUATED_CENTROID_INPUT
        ))
    );
    let (m, at) = eval_exact(4, 0, true);
    assert_eq!(
        taken_at(&ok(m), at),
        (Some(I::Perspective), Some(S::Center))
    );
}

/// A moved position of fewer than four components (Direct3D allows a `float2 : SV_Position`) is
/// stored as its own components, so that the module is valid.
#[test]
fn a_moved_position_of_two_components_is_stored_as_two() {
    extern crate std;
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/own/ps_evaluate.dxbc"
    ))
    .expect("ps_evaluate.dxbc");
    let mut ir = crate::dxbc::to_ir(&bytes).expect("its IR");
    let position = ir
        .ops
        .iter_mut()
        .find(|op| {
            op.code == code::DCL_INPUT_BUILT_IN && op.lits.first() == Some(&builtin::POSITION)
        })
        .expect("the position input");
    position.ty.members[0].size = 2;
    let variant = VariantKey {
        samples: 4,
        ..VariantKey::default()
    };
    let (m, ..) = lower(&ir, &variant).unwrap_or_else(|e| panic!("{e}"));
    let checked = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::all(),
    )
    .validate(&m);
    assert!(checked.is_ok(), "{checked:?}");
}

/// A hull program handing on no control points (`hs_tri_none`) has its control point function
/// emptied, as it never runs; that function keeps its name, as every function of the module has one.
#[test]
fn an_emptied_control_point_function_keeps_its_name() {
    let converted = crate::convert(
        crate::Source::Dxbc(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/own/hs_tri_none.dxbc"
        ))),
        &VariantKey::default(),
        None,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let m = &converted.modules[0].module;
    let emptied = m
        .functions
        .iter()
        .filter(|(_, f)| f.body.is_empty() && f.arguments.is_empty())
        .count();
    assert_eq!(emptied, 1);
    for (_, f) in m.functions.iter() {
        assert!(f.name.is_some(), "{f:?}");
    }
}

/// `ps_eval_exact` with its plain read of one component of the input interpolated at the sample
/// (`at_sample`, two floats) edited to ask for `size` components from `component`, or from the
/// whole input where `None`.
fn input_read(component: Option<u64>, size: u8) -> Result<Module> {
    extern crate std;
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/own/ps_eval_exact.dxbc"
    ))
    .expect("ps_eval_exact.dxbc");
    let mut ir = crate::dxbc::to_ir(&bytes).expect("its IR");
    let input = ir
        .ops
        .iter()
        .position(|op| {
            op.code == code::DCL_INPUT && op.lits.get(2).is_some_and(|m| m & interp::SAMPLE != 0)
        })
        .expect("the input taken at the sample") as u32
        + 1;
    let read = (0..ir.ops.len())
        .find(|&i| {
            let op = &ir.ops[i];
            op.code == code::INPUT_LOAD
                && op.refs.first() == Some(&input)
                && op.refs.get(1).is_some_and(|&a| {
                    ir.op(a).is_ok_and(|a| {
                        a.code == code::CONSTANT && a.lits == [component.unwrap_or(0)]
                    })
                })
        })
        .expect("a read of the component");
    ir.ops[read].ty.members[0].size = size;
    if component.is_none() {
        ir.ops[read].refs.truncate(1);
    }
    let variant = VariantKey {
        samples: 4,
        ..VariantKey::default()
    };
    lower(&ir, &variant).map(|(m, ..)| m)
}

/// A read of an input takes the components asked of it: all of it, its first ones, or a run of
/// them from one component, as far as the input reaches; a run past its end is refused by name.
#[test]
fn an_input_read_takes_the_components_asked_within_the_input() {
    let valid = |m: Result<Module>| {
        let m = m.unwrap_or_else(|e| panic!("{e}"));
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&m)
        .map_err(|e| format!("{e:?}"))
        .map(|_| ())
    };
    // The first of two components, read as the one float the program reads there.
    assert_eq!(valid(input_read(None, 1)), Ok(()), "None, 1");
    assert_eq!(valid(input_read(Some(0), 1)), Ok(()), "Some(0), 1");
    assert_eq!(valid(input_read(Some(1), 1)), Ok(()), "Some(1), 1");
    // Both components, from the whole input and from its first: lowered (the program then uses
    // them as one float, which the module's checks refuse, so only the lowering is looked at).
    assert!(input_read(None, 2).is_ok());
    assert!(input_read(Some(0), 2).is_ok());
    // Past the end: two from the second, three from the first.
    for (component, size) in [(1, 2), (0, 3)] {
        assert_eq!(
            input_read(Some(component), size).err(),
            Some(ConvertError::Unsupported(
                crate::refusal::VECTOR_LOAD_ACROSS_ELEMENTS
            )),
            "{size} from {component}"
        );
    }
    assert_eq!(
        input_read(None, 3).err(),
        Some(ConvertError::Unsupported(
            crate::refusal::VECTOR_LOAD_ACROSS_ELEMENTS
        ))
    );
}

/// The IR of the fixture `name`, with `edit` made to the first instruction `pick` takes, lowered at
/// four samples.
fn lowered_with(name: &str, pick: impl Fn(&Op) -> bool, edit: impl Fn(&mut Op)) -> Result<Module> {
    extern crate std;
    let path = format!("{}/tests/own/{name}.dxbc", env!("CARGO_MANIFEST_DIR"));
    let bytes = std::fs::read(&path).expect("the fixture");
    let mut ir = crate::dxbc::to_ir(&bytes).expect("its IR");
    edit(
        ir.ops
            .iter_mut()
            .find(|op| pick(op))
            .expect("the instruction"),
    );
    let variant = VariantKey {
        samples: 4,
        ..VariantKey::default()
    };
    lower(&ir, &variant).map(|(m, ..)| m)
}

/// A declaration without a type is malformed, and memory taken by atomic operations is one 32-bit
/// integer per element: group-shared words of two components (`cs_atomics`' `shared_words`) are
/// refused by name.
#[test]
fn a_declaration_needs_a_type_and_atomic_memory_single_words() {
    let untyped = lowered_with(
        "ps_eval_exact",
        |op| op.code == code::DCL_INPUT,
        |op| op.ty.members.clear(),
    );
    assert_eq!(
        untyped.err(),
        Some(ConvertError::Malformed(
            "a declaration without a type".into()
        ))
    );
    let paired = lowered_with(
        "cs_atomics",
        |op| op.code == code::DCL_LDS,
        |op| op.ty.members[0].size = 2,
    );
    assert_eq!(
        paired.err(),
        Some(ConvertError::Unsupported(crate::refusal::ATOMIC_TYPE))
    );
    assert!(lowered_with("cs_atomics", |op| op.code == code::DCL_LDS, |_| ()).is_ok());
}
