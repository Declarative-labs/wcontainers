//! What a hull program declares, taken from the IR: the tessellator's settings, its control points and its patch constant
//! function. What its form computes is `crate::staged`'s to test.

use super::*;
use crate::ir::primitive;
use wcontainers_gpu::reflect::{Interpolation, ScalarKind as Kind};

/// A hull program of the given settings, passing on one float a control point at register 6 and giving the patch one.
fn hull(domain: u64, tessellator: [u64; 3], points: [u64; 2]) -> Program {
    let mode = |code, lits: &[u64]| op("", code, VOID, &["main"], lits);
    let own = |n: u64| array(F32, 1, &[n as u32]);
    let mut p = program(
        ir::stage::HULL,
        &[
            mode(code::SET_TESS_DOMAIN, &[domain]),
            mode(code::SET_TESS_PRIMITIVE, &tessellator),
            mode(code::SET_TESS_CONTROL_POINTS, &points),
            op("in", code::DCL_INPUT, own(points[0]), &["main"], &[6, 2]),
            op(
                "rows",
                code::DCL_INPUT,
                array(I32, 2, &[2, points[0] as u32]),
                &["main"],
                &[8, 1],
            ),
            op(
                "number",
                code::DCL_INPUT_BUILT_IN,
                ty(U32, 1),
                &["main"],
                &[builtin::PRIMITIVE_ID],
            ),
            op("out", code::DCL_OUTPUT, own(points[1]), &["main"], &[3, 1]),
            op(
                "whole",
                code::DCL_OUTPUT,
                ty(U32, 1),
                &["constants"],
                &[5, 2],
            ),
        ],
        &[
            op("constants", code::FUNCTION, VOID, &[], &[]),
            label("a"),
            op("n", code::INPUT_LOAD, ty(U32, 1), &["number", ""], &[]),
            op("", code::OUTPUT_STORE, VOID, &["whole", "", "n"], &[]),
            returns(),
            op("", code::FUNCTION_END, VOID, &[], &[]),
            op("main", code::FUNCTION, VOID, &[], &[]),
            label("b"),
            op("x", code::INPUT_LOAD, ty(F32, 1), &["in", "1"], &[]),
            op("", code::OUTPUT_STORE, VOID, &["out", "0", "x"], &[]),
            returns(),
            op("", code::FUNCTION_END, VOID, &[], &[]),
        ],
    );
    let constants = p.id("constants");
    p.ir.ops[0].refs.push(constants);
    p
}

/// Each setting of the tessellator is the number `stage::tess` gives it, any other is malformed.
#[test]
fn a_hull_programs_settings_are_read() {
    let plain = VariantKey::default();
    let settings = |domain, tessellator| {
        let (_, reflection) = hull(domain, tessellator, [4, 3]).lowered(&plain);
        let StageExtras::Hull {
            domain,
            partitioning,
            output_primitive,
            ..
        } = reflection.extras
        else {
            panic!("a hull program")
        };
        (domain, output_primitive, partitioning)
    };
    use primitive::{LINES, POINTS, QUADS, TRIANGLES};
    // The IR's windings are counter-clockwise, then clockwise; its spacings whole, odd, even.
    for (domain, d) in [(TRIANGLES, 0), (QUADS, 1), (LINES, 2)] {
        for (spacing, s) in [(0, 0), (1, 2), (2, 3)] {
            for (output, winding, o) in [
                (POINTS, 0, 0),
                (POINTS, 1, 0),
                (LINES, 0, 1),
                (LINES, 1, 1),
                (TRIANGLES, 1, 2),
                (TRIANGLES, 0, 3),
            ] {
                assert_eq!(settings(domain, [output, winding, spacing]), (d, o, s));
            }
        }
    }
    let refused = |domain, tessellator| hull(domain, tessellator, [4, 3]).refused(&plain);
    assert_eq!(
        refused(POINTS, [LINES, 0, 0]),
        broken("tessellation domain")
    );
    assert_eq!(refused(QUADS, [QUADS, 0, 0]), broken("tessellator output"));
    let partitioning = broken("tessellator partitioning");
    assert_eq!(refused(QUADS, [LINES, 0, 3]), partitioning);
}

/// The control points a hull program takes and gives, up to 32 of each and at least one in, its inputs each by register, and
/// its patches' record run whole: what the control points give, then the patch constant function's.
#[test]
fn a_hull_programs_control_points_and_constants_are_its_own() {
    let plain = VariantKey::default();
    let settings = [primitive::LINES, 0, 0];
    let p = hull(primitive::QUADS, settings, [4, 3]);
    let (m, reflection) = p.lowered(&plain);
    let StageExtras::Hull {
        input_control_points,
        output_control_points,
        ..
    } = reflection.extras
    else {
        panic!("a hull program")
    };
    assert_eq!((input_control_points, output_control_points), (4, 3));
    let of = |v: &StageValue| {
        (
            v.system,
            v.location,
            v.component,
            v.mask,
            v.scalar,
            v.interpolation,
        )
    };
    let inputs: Vec<_> = reflection.inputs.iter().map(of).collect();
    assert_eq!(
        inputs,
        [
            (None, 6, 2, 0b0100, Kind::Float, Interpolation::Perspective),
            (None, 8, 1, 0b0110, Kind::Sint, Interpolation::Flat),
            (None, 9, 1, 0b0110, Kind::Sint, Interpolation::Flat),
            (
                Some(SystemValue::PrimitiveId),
                0,
                0,
                0b0001,
                Kind::Uint,
                Interpolation::Flat
            ),
        ]
    );

    // One patch, the second of its draw.
    let mut machine = Machine::new(&m);
    let mut values = [77; crate::stage::word::COUNT_OF as usize];
    values[crate::stage::word::PRIMITIVES as usize] = 2;
    values[crate::stage::word::PATCH_POINTS as usize] = 4;
    machine.set("stage_values", parts(u, &values));
    let records = (0..8 * 4).map(|slot| parts(u, &[0, 1, 2, 3].map(|c| 100 * slot + c)));
    machine.set(
        crate::stage::VERTICES_VARIABLE,
        Value::Parts(records.collect()),
    );
    machine.set("stage_patches", parts(u, &[9; 200]));
    machine.enter(vec![parts(u, &[1, 0, 0])]);
    // Three control points of a slot, one slot of the patch and eight factors; the program writes control point 0 its
    // second input's register 6, the first slot after the position.
    let patch = 3 * 4 + 4 + 8;
    let mut want = vec![9; 200];
    want[72 + patch..72 + patch + 16].fill(0);
    want[72 + patch + 1] = 100 * (5 * 4 + 1) + 2;
    want[72 + patch + 12 + 2] = 1;
    assert_eq!(machine.global("stage_patches").words(), want);

    let refused = |points| hull(primitive::QUADS, settings, points).refused(&plain);
    let counts = broken("a hull shader's control point counts");
    assert_eq!(refused([32, 32]), None);
    for points in [[33, 1], [2, 33]] {
        assert_eq!(refused(points), counts, "{points:?}");
    }
}

/// A control point or a patch constant declared of no type is malformed, going in or coming out, the first of its kind or
/// the second.
#[test]
fn a_hull_programs_values_have_a_type() {
    let settings = [primitive::LINES, 0, 0];
    let refused = broken("a declaration without a type");
    for value in ["in", "rows", "out", "whole"] {
        let mut p = hull(primitive::QUADS, settings, [4, 3]);
        // An operation's number counts from one.
        let at = p.id(value) as usize - 1;
        assert_eq!(p.ir.ops[at].ty.members.len(), 1, "{value}");
        p.ir.ops[at].ty.members.clear();
        assert_eq!(p.refused(&VariantKey::default()), refused, "{value}");
    }
}
