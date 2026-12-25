//! Views, addresses and stage values of shapes the programs beside this file leave out: each has the place its layout gives
//! it, or is refused by name.

use super::*;

/// A layout's rows of 8 texels, 5 to a layer, of a view of 7 by 4 by 3.
const PITCH: u32 = 8;
const ROWS: u32 = 5;
const VIEW: [u32; 3] = [7, 4, 3];

/// A storage texture in a buffer of its texels has each texel after those of the rows and the layers before it, the layers
/// of a one-dimensional array a whole layer apart as every array's are; outside its view it takes no store and reads as
/// zero.
#[test]
fn a_texel_lies_after_its_rows_and_layers_in_a_buffer() {
    let kinds = [
        (kind::IMAGE_1D, 1, false),
        (kind::IMAGE_1D_ARRAY, 1, true),
        (kind::IMAGE_2D, 2, false),
        (kind::IMAGE_2D_ARRAY, 2, true),
        (kind::IMAGE_3D, 3, false),
    ];
    for (k, axes, arrayed) in kinds {
        // What the view holds along each axis, one where it has none; a place inside it and one past each axis's end.
        let [width, height, depth] = VIEW;
        let layers = if arrayed || axes == 3 { depth } else { 1 };
        let height = if axes == 1 { 1 } else { height };
        for [x, y, z] in [[2, 3, 1], [7, 0, 0], [0, 4, 0], [0, 0, 3], [6, 0, 2]] {
            let y = if axes == 1 { 0 } else { y };
            let z = if layers == 1 { 0 } else { z };
            let coordinate = match axes {
                1 => format!("{x}"),
                2 => format!("{x},{y}"),
                _ => format!("{x},{y},{z}"),
            };
            let layer = if arrayed {
                format!("{z}")
            } else {
                String::new()
            };
            let p = compute(
                &[
                    resource("view", code::DCL_UAV, ty(U32, 1), &[0, 0, 1, k, 0]),
                    lds("o", ty(U32, 4)),
                ],
                &[
                    descriptor("t", "view"),
                    op(
                        "x",
                        code::IMAGE_LOAD,
                        ty(U32, 4),
                        &["t", "0", &layer, &coordinate, "", ""],
                        &[],
                    ),
                    store("o", "", "x"),
                    op(
                        "",
                        code::IMAGE_STORE,
                        VOID,
                        &["t", &layer, &coordinate, "77,78,79,80"],
                        &[],
                    ),
                    returns(),
                ],
            );
            let (m, _) = p.lowered(&VariantKey {
                texels_through_buffer: 1,
                storage_formats: vec![(0, Format::R32Uint)],
                ..Default::default()
            });
            let mut machine = Machine::new(&m);
            let layout = vec![
                parts(u, &[PITCH, ROWS, width, height]),
                parts(u, &[layers, 0, 0, 0]),
            ];
            machine.set(
                crate::build::HELPERS,
                Value::Parts(vec![Value::Parts(layout)]),
            );
            let held: Vec<u32> = (0..PITCH * ROWS * 3).map(|at| 1000 + at).collect();
            let buffer = bound(&m, SlotKind::Storage, 0);
            machine.globals.insert(buffer, parts(u, &held));
            machine.enter(Vec::new());
            let inside = x < width && y < height && z < layers;
            let at = ((z * ROWS + y) * PITCH + x) as usize;
            let mut want = held.clone();
            if inside {
                want[at] = 77;
            }
            let what = format!("kind {k} at {coordinate} of layer {layer}");
            assert_eq!(machine.globals[&buffer].words(), want, "{what}");
            let got = machine.global(&p.variable("o")).words();
            assert_eq!(got[0], if inside { held[at] } else { 0 }, "{what}");
        }
    }
}

/// What a declaration or an instruction asks that a view, a vector or a stage does not have is refused, each by its own name.
#[test]
fn what_a_view_a_vector_or_a_stage_does_not_have_is_refused() {
    let plain = VariantKey::default();
    let through = VariantKey {
        texels_through_buffer: 1,
        storage_formats: vec![(0, Format::R32Uint)],
        ..Default::default()
    };
    let view = |k| resource("view", code::DCL_UAV, ty(U32, 1), &[0, 0, 1, k, 0]);
    // A storage texture of several samples, native or through a buffer.
    let samples = compute(&[view(kind::IMAGE_2DMS)], &[returns()]);
    for key in [&plain, &through] {
        assert_eq!(
            samples.refused(key),
            refusal(crate::refusal::MULTISAMPLED_STORAGE)
        );
    }
    // The counter of each view of an array of them.
    let counted = |count| {
        let lits = [0, 0, count, kind::BUFFER_RAW, 0];
        let views = resource("view", code::DCL_UAV, array(U32, 1, &[0]), &lits);
        let of = &["main", "view"];
        let counter = op("counter", code::DCL_UAV_COUNTER, ty(U32, 1), of, &[]);
        compute(&[views, counter], &[returns()]).refused(&plain)
    };
    assert_eq!(counted(1), None);
    assert_eq!(counted(2), refusal(crate::refusal::RESOURCE_ARRAY));
    // One through a buffer in a geometry program.
    let points = [
        op("", code::SET_GS_INSTANCES, VOID, &["main"], &[1]),
        op(
            "",
            code::SET_GS_INPUT_PRIMITIVE,
            VOID,
            &["main"],
            &[ir::primitive::POINTS],
        ),
        op("", code::SET_GS_OUTPUT_VERTICES, VOID, &["main"], &[1]),
        op(
            "",
            code::SET_GS_OUTPUT_PRIMITIVE,
            VOID,
            &["main"],
            &[ir::primitive::POINTS, 1],
        ),
        view(kind::IMAGE_2D),
    ];
    assert_eq!(
        program(ir::stage::GEOMETRY, &points, &[returns()]).refused(&through),
        refusal(crate::refusal::TEXELS_THROUGH_BUFFER_IN_GEOMETRY)
    );
    // A stream past the first outside a geometry program.
    for (stream, want) in [(0, None), (1, broken(STREAM_OUTSIDE_GEOMETRY))] {
        let located = op(
            "o",
            code::DCL_OUTPUT,
            ty(F32, 1),
            &["main"],
            &[0, 0, stream],
        );
        let built = op(
            "p",
            code::DCL_OUTPUT_BUILT_IN,
            ty(F32, 4),
            &["main"],
            &[builtin::POSITION, stream],
        );
        for row in [located, built] {
            let vertex = program(ir::stage::VERTEX, &[row], &[returns()]);
            assert_eq!(vertex.refused(&plain), want, "{stream}");
        }
    }
    // A sample, and a load through a buffer, with its status.
    let mut declared = sampled(kind::IMAGE_2D).to_vec();
    declared.push(input("v", ty(F32, 2), 0, 0));
    let flagged = |mut p: Program, key: &VariantKey| {
        let x = p.id("x") as usize - 1;
        assert_eq!(p.refused(key), None);
        p.ir.ops[x].flags = ir::flag::SPARSE_FEEDBACK;
        p.refused(key)
    };
    let code = [
        descriptor("t", "texture"),
        descriptor("s", "sampler"),
        read("uv", ty(F32, 2), "v"),
        sample("", "", "", "", "", "", ""),
        returns(),
    ];
    let status = refusal(crate::refusal::SPARSE_FEEDBACK);
    assert_eq!(flagged(pixel(&declared, &code), &plain), status);
    let loading = op(
        "x",
        code::IMAGE_LOAD,
        ty(U32, 4),
        &["t", "0", "", "1,2", "", ""],
        &[],
    );
    let loaded = compute(
        &[view(kind::IMAGE_2D)],
        &[descriptor("t", "view"), loading, returns()],
    );
    assert_eq!(flagged(loaded, &through), status);
    // The level of detail of a cube.
    let lod = |k, at: &str| {
        let queried = op(
            "x",
            code::IMAGE_COMPUTE_LOD,
            ty(F32, 2),
            &["t", "s", at],
            &[],
        );
        let code = [
            descriptor("t", "texture"),
            descriptor("s", "sampler"),
            queried,
            returns(),
        ];
        pixel(&sampled(k), &code).refused(&plain)
    };
    let cube = refusal(crate::refusal::CALCULATE_LEVEL_OF_DETAIL_CUBE);
    assert_eq!(lod(kind::IMAGE_2D, "0.5f,0.5f"), None);
    assert_eq!(lod(kind::IMAGE_CUBE, "0.5f,0.5f,1.0f"), cube);
    assert_eq!(lod(kind::IMAGE_CUBE_ARRAY, "0.5f,0.5f,1.0f"), cube);
    // A component past a vector's last, one known only as the program runs, and an address longer than what it names.
    let extracted = |at: &str| {
        let row = op("x", code::COMPOSITE_EXTRACT, ty(U32, 1), &["v", at], &[]);
        let code = [
            load("n", ty(U32, 1), "i", ""),
            load("v", ty(U32, 3), "w", ""),
            row,
            returns(),
        ];
        compute(&[lds("w", ty(U32, 3)), lds("i", ty(U32, 1))], &code).refused(&plain)
    };
    assert_eq!(extracted("2"), None);
    assert_eq!(
        extracted("3"),
        refusal(crate::refusal::COMPONENT_PAST_VECTOR)
    );
    assert_eq!(extracted("n"), broken("composite index is not a constant"));
    let addressed = |at: &str| {
        let code = [load("x", ty(U32, 1), "w", at), returns()];
        compute(&[lds("w", array(U32, 3, &[4]))], &code).refused(&plain)
    };
    assert_eq!(addressed("1,2"), None);
    assert_eq!(addressed("1,2,0"), broken("address too long"));
}

/// Shared memory of a structure: each member at the next offset it is aligned to, the elements whole structures apart
/// ([`Machine::new`] checks both), and a store into one member changes it alone.
#[test]
fn a_structures_members_are_stored_apart() {
    let basic = |scalar, size| Basic { scalar, size };
    let structures = [
        vec![basic(U32, 1), basic(F32, 1)],
        vec![basic(F32, 3), basic(U32, 1), basic(I32, 2)],
        vec![basic(U32, 1), basic(F32, 4), basic(U32, 1)],
    ];
    for members in structures {
        let of = Ty {
            dims: vec![3],
            members: members.clone(),
        };
        for (at, member) in members.iter().enumerate() {
            let value = match (member.scalar, member.size) {
                (F32, 1) => "1.5f",
                (F32, 3) => "1.5f,2.5f,3.5f",
                (F32, _) => "1.5f,2.5f,3.5f,4.5f",
                (I32, _) => "-7i,8i",
                _ => "9",
            };
            let p = compute(
                &[
                    lds("s", of.clone()),
                    lds("o", ty(member.scalar, member.size)),
                ],
                &[
                    store("s", &format!("1,{at}"), value),
                    load("x", ty(member.scalar, member.size), "s", &format!("1,{at}")),
                    store("o", "", "x"),
                    returns(),
                ],
            );
            let (m, _) = p.lowered(&VariantKey::default());
            let mut machine = Machine::new(&m);
            machine.enter(Vec::new());
            let stored: Vec<u32> = constant(value).1.iter().map(|&w| w as u32).collect();
            let held = machine.global(&p.variable("s"));
            for (element, held) in held.list().iter().enumerate() {
                for (k, part) in held.list().iter().enumerate() {
                    let want = match (element, k) == (1, at) {
                        true => stored.clone(),
                        false => vec![0; members[k].size.into()],
                    };
                    assert_eq!(
                        part.words(),
                        want,
                        "{element} {k} after {at} of {members:?}"
                    );
                }
            }
            assert_eq!(machine.global(&p.variable("o")).words(), stored);
        }
    }
}

/// A division is the quotient rounded once, whatever its refining step adds.
#[test]
fn a_quotient_is_rounded_once() {
    let mut state = 0x1234_5678u32;
    let mut next = || {
        state = state.wrapping_mul(0x0019_660d).wrapping_add(0x3c6e_f35f);
        // Floats of both signs from about 2^-20 to 2^20.
        f32::from_bits((state & 0x807f_ffff) | (107 + (state >> 23) % 40) << 23)
    };
    let mut values: Vec<(f32, f32)> = (0..400).map(|_| (next(), next())).collect();
    values.extend([
        (0.0, 3.0),
        (-0.0, 3.0),
        (3.0, 0.0),
        (1.0, 1.0),
        (f32::MAX, 0.5),
        (f32::INFINITY, 2.0),
    ]);
    let p = compute(
        &[
            lds("a", ty(F32, 1)),
            lds("b", ty(F32, 1)),
            lds("o", ty(F32, 1)),
        ],
        &[
            load("x", ty(F32, 1), "a", ""),
            load("y", ty(F32, 1), "b", ""),
            op("q", code::F_DIV, ty(F32, 1), &["x", "y"], &[]),
            store("o", "", "q"),
            returns(),
        ],
    );
    let (m, _) = p.lowered(&VariantKey::default());
    for (x, y) in values {
        let mut machine = Machine::new(&m);
        machine.set(&p.variable("a"), f(x));
        machine.set(&p.variable("b"), f(y));
        machine.enter(Vec::new());
        let got = machine.global(&p.variable("o")).bits();
        assert_eq!(got, (x / y).to_bits(), "{x} over {y}");
    }
    // A device's quotient a unit off is refined to the rounded one.
    for (x, y) in [(1.0, 3.0), (-10.0, 7.0), (5.0e-3, 11.0), (3.0e38, 1.5)] {
        let mut machine = Machine::new(&m);
        machine.coarse = true;
        machine.set(&p.variable("a"), f(x));
        machine.set(&p.variable("b"), f(y));
        machine.enter(Vec::new());
        let got = machine.global(&p.variable("o")).bits();
        assert_eq!(got, (x / y).to_bits(), "{x} over {y}, a unit off");
    }
}
