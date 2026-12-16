//! What the DXIL route reflects of a program's stage values, for programs built on Linux
//! (tests/linux/dxil.hlsl): each value's semantic, register and components as dxc's signature
//! places them, its scalar kind, and its interpolation by Direct3D's rules (integers are never
//! interpolated; `noperspective` is linear; `centroid` and `sample` move where it is read); a built-in
//! the signature does not list, such as the coverage input, takes its own components.

use std::path::Path;
use wcontainers_gpu::reflect::{
    Interpolation, Reflection, ScalarKind, StageValue, SystemValue, VariantKey,
};
use wcontainers_shaders::{Source, convert};

fn reflected(name: &str, key: &VariantKey) -> Reflection {
    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/linux")
            .join(format!("{name}.dxil")),
    )
    .expect(name);
    convert(Source::Dxil(&bytes), key, None)
        .unwrap_or_else(|e| panic!("{name}: {e}"))
        .reflection
}

/// A value of the signature at `register`, components `mask`, at the converted program's
/// `location` (its first component the mask's lowest).
fn value(
    semantic: &str,
    register: u32,
    mask: u8,
    scalar: ScalarKind,
    interpolation: Interpolation,
    system: Option<SystemValue>,
    location: u32,
) -> StageValue {
    StageValue {
        semantic: semantic.into(),
        semantic_index: 0,
        register,
        mask,
        scalar,
        interpolation,
        system,
        location,
        component: 0,
        stream: 0,
    }
}

/// `ps_modes`: the position; the primitive's number and the front face, which dxc packs into one
/// register (components x and y); the coverage, which no signature lists (one component); then one
/// four-component input of each interpolation mode, each in its own register and location, and a
/// signed and an unsigned one, which are flat.
#[test]
fn a_pixel_program_reflects_each_inputs_interpolation_and_kind() {
    use Interpolation::*;
    use ScalarKind::*;
    let r = reflected("ps_modes", &VariantKey::default());
    let user = |semantic, register, scalar, interpolation| {
        value(
            semantic,
            register,
            15,
            scalar,
            interpolation,
            None,
            register,
        )
    };
    let want = vec![
        value(
            "SV_Position",
            0,
            15,
            Float,
            Perspective,
            Some(SystemValue::Position),
            0,
        ),
        value(
            "SV_PrimitiveID",
            10,
            1,
            Uint,
            Flat,
            Some(SystemValue::PrimitiveId),
            0,
        ),
        value(
            "SV_IsFrontFace",
            10,
            2,
            Uint,
            Flat,
            Some(SystemValue::FrontFacing),
            0,
        ),
        value("", 0, 1, Uint, Flat, Some(SystemValue::Coverage), 0),
        user("FLAT", 1, Float, Flat),
        user("LC", 2, Float, LinearCentroid),
        user("LS", 3, Float, LinearSample),
        user("L", 4, Float, Linear),
        user("PC", 5, Float, PerspectiveCentroid),
        user("PS", 6, Float, PerspectiveSample),
        user("P", 7, Float, Perspective),
        user("SI", 8, Sint, Flat),
        user("UI", 9, Uint, Flat),
    ];
    assert_eq!(r.inputs, want);
    let target = value(
        "SV_Target",
        0,
        15,
        Float,
        Perspective,
        Some(SystemValue::Target(0)),
        0,
    );
    assert_eq!(r.outputs, [target]);
}

/// `vs_modes` reads the instance's number (one component) and a position, and writes a position,
/// two floats and an unsigned integer from a struct: with no interpolation asked the floats are
/// perspective and the integer flat; with the pixel stage's modes asked by location (`linear` at
/// 1, `centroid` at 2) the floats take them, and the integer stays flat.
#[test]
fn a_vertex_program_reflects_its_inputs_and_the_outputs_interpolation_asked() {
    use Interpolation::*;
    use ScalarKind::*;
    let plain = reflected("vs_modes", &VariantKey::default());
    let want_inputs = vec![
        value(
            "SV_InstanceID",
            1,
            1,
            Uint,
            Flat,
            Some(SystemValue::InstanceId),
            0,
        ),
        value("POSITION", 0, 15, Float, Perspective, None, 0),
    ];
    assert_eq!(plain.inputs, want_inputs);
    let outputs = |uv, extra| {
        vec![
            value(
                "SV_Position",
                0,
                15,
                Float,
                Perspective,
                Some(SystemValue::Position),
                0,
            ),
            value("TEXCOORD", 1, 3, Float, uv, None, 1),
            value("EXTRA", 2, 1, Float, extra, None, 2),
            value("ID", 3, 1, Uint, Flat, None, 3),
        ]
    };
    assert_eq!(
        plain.outputs,
        outputs(Perspective, Perspective),
        "none asked"
    );
    let asked = VariantKey {
        output_interpolation: vec![(1, Linear), (2, PerspectiveCentroid), (3, Linear)],
        ..Default::default()
    };
    let linked = reflected("vs_modes", &asked);
    assert_eq!(linked.inputs, want_inputs);
    assert_eq!(
        linked.outputs,
        outputs(Linear, PerspectiveCentroid),
        "linear at 1, centroid at 2"
    );
}

/// `ps_float_and_uint` writes a float target and an unsigned one: the float is perspective, the
/// unsigned integer flat, as integers are never interpolated.
#[test]
fn a_pixel_programs_integer_target_is_flat() {
    use Interpolation::*;
    use ScalarKind::*;
    let r = reflected("ps_float_and_uint", &VariantKey::default());
    let want = vec![
        value(
            "SV_Target",
            0,
            15,
            Float,
            Perspective,
            Some(SystemValue::Target(0)),
            0,
        ),
        StageValue {
            semantic_index: 1,
            ..value(
                "SV_Target",
                1,
                15,
                Uint,
                Flat,
                Some(SystemValue::Target(1)),
                1,
            )
        },
    ];
    assert_eq!(r.outputs, want);
}

/// `vs_clip_two` and `vs_cull_two` read the vertex's number and write a position and two clip, or
/// cull, distances, which dxc packs into components x and y of register 1. A distance is a float
/// (Direct3D's rule), so it is perspective like every float; the vertex's number is an unsigned
/// integer, so it is flat.
#[test]
fn a_vertex_program_reflects_its_distances_as_floats() {
    use Interpolation::*;
    use ScalarKind::*;
    let cases = [
        ("vs_clip_two", "SV_ClipDistance", SystemValue::ClipDistance),
        ("vs_cull_two", "SV_CullDistance", SystemValue::CullDistance),
    ];
    for (name, semantic, system) in cases {
        let r = reflected(name, &VariantKey::default());
        let id = value(
            "SV_VertexID",
            0,
            1,
            Uint,
            Flat,
            Some(SystemValue::VertexId),
            0,
        );
        assert_eq!(r.inputs, [id], "{name}'s inputs");
        let position = value(
            "SV_Position",
            0,
            15,
            Float,
            Perspective,
            Some(SystemValue::Position),
            0,
        );
        let distances = value(semantic, 1, 3, Float, Perspective, Some(system), 0);
        assert_eq!(r.outputs, [position, distances], "{name}'s outputs");
    }
}
