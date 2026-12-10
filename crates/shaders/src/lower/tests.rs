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
