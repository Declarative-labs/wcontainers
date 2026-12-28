//! What the lowering does with one of a thing it does with each of several: inputs of a register, blocks a value is used in,
//! cases of a switch, places of an array, descriptors of a sample, inputs evaluated.

use super::*;

/// The sum of `values`, named `s`, made by adding them in order.
fn sum(size: u8, values: &[&str]) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    let mut so_far = values[0].to_string();
    for (n, value) in values.iter().enumerate().skip(1) {
        let name = if n + 1 == values.len() {
            "s".into()
        } else {
            format!("s{n}")
        };
        rows.push(op(
            &name,
            code::F_ADD,
            ty(F32, size),
            &[&so_far, value],
            &[],
        ));
        so_far = name;
    }
    rows
}

/// Values of one register are the parts of one argument, though another register's is declared between them; each is read
/// from its own component on.
#[test]
fn values_of_one_register_are_parts_of_one_argument() {
    let at = |name: &str, location: u64, component: u64| {
        let lits = [location, component, 0];
        op(name, code::DCL_INPUT, ty(F32, 1), &["main"], &lits)
    };
    let p = pixel(
        &[
            at("a", 2, 0),
            at("b", 5, 0),
            at("c", 2, 1),
            at("d", 5, 3),
            output("o", ty(F32, 4), 0),
        ],
        &[
            read("w", ty(F32, 1), "a"),
            read("x", ty(F32, 1), "b"),
            read("y", ty(F32, 1), "c"),
            read("z", ty(F32, 1), "d"),
            op(
                "v",
                code::COMPOSITE_CONSTRUCT,
                ty(F32, 4),
                &["w", "x", "y", "z"],
                &[],
            ),
            write("o", "v"),
            returns(),
        ],
    );
    let (m, _) = p.lowered(&VariantKey::default());
    let mut machine = Machine::new(&m);
    let given = arguments(&m, |binding| match binding {
        naga::Binding::Location { location: 2, .. } => floats(&[1.0, 2.0, 3.0, 4.0]),
        naga::Binding::Location { location: 5, .. } => floats(&[5.0, 6.0, 7.0, 8.0]),
        other => panic!("{other:?}"),
    });
    assert_eq!(given.len(), 2);
    machine.enter(given);
    assert_eq!(
        machine.global(&p.variable("o")),
        &floats(&[1.0, 5.0, 2.0, 8.0])
    );
}

/// The outputs' struct ends on a multiple of the largest alignment among its members, however small the last is.
#[test]
fn a_struct_of_outputs_ends_on_its_largest_alignment() {
    let built = |name: &str, size: u8, which: u64| {
        let ty = ty(F32, size);
        op(name, code::DCL_OUTPUT_BUILT_IN, ty, &["main"], &[which])
    };
    // Four floats, then the one distance.
    let p = program(
        ir::stage::VERTEX,
        &[
            built("p", 4, builtin::POSITION),
            built("c", 1, builtin::CLIP_DISTANCE),
        ],
        &[write("p", "1f,2f,3f,4f"), write("c", "0.5f"), returns()],
    );
    let (m, _) = p.lowered(&VariantKey::default());
    let result = m.entry_points[0].function.result.as_ref().expect("outputs");
    let TypeInner::Struct { members, span } = &m.types[result.ty].inner else {
        panic!("no struct of outputs")
    };
    let offsets: Vec<u32> = members.iter().map(|m| m.offset).collect();
    assert_eq!((offsets, *span), (vec![0, 16], 32));
}

/// A value made in one block is there in the next, and one made in a loop after it, whatever is stored since where it was
/// loaded from, and whichever operand of an instruction it is beside one the block made itself.
#[test]
fn a_value_of_the_block_before_is_any_operand() {
    for order in [["x", "y"], ["y", "x"]] {
        let mut code = vec![
            label("start"),
            branch("loop"),
            loops("loop", "done", "loop"),
            load("x", ty(F32, 1), "a", ""),
            store("a", "", "9f"),
            load("again", ty(BOOL, 1), "more", ""),
            either("again", "loop", "done"),
            label("done"),
            load("y", ty(F32, 1), "b", ""),
        ];
        code.extend(sum(1, &order));
        code.extend([store("o", "", "s"), returns()]);
        let mut held = ["a", "b", "o"].map(|n| lds(n, ty(F32, 1))).to_vec();
        held.push(lds("more", ty(BOOL, 1)));
        let p = compute(&held, &code);
        let left = p.leaves(&[("a", f(2.5)), ("b", f(4.0)), ("more", b(false))], "o");
        assert_eq!(left, f(6.5), "after a loop, {order:?}");
        let mut code = vec![
            label("first"),
            load("x", ty(F32, 1), "a", ""),
            branch("second"),
            label("second"),
            load("y", ty(F32, 1), "b", ""),
        ];
        code.extend(sum(1, &order));
        code.extend([store("o", "", "s"), returns()]);
        let p = compute(&["a", "b", "o"].map(|n| lds(n, ty(F32, 1))), &code);
        assert_eq!(p.leaves(&[("a", f(2.5)), ("b", f(4.0))], "o"), f(6.5));
    }
}

/// Values of a switch that go to one block share one case of it, whichever of the blocks it is, the default's too: each block
/// is written once.
#[test]
fn values_that_go_to_one_block_share_its_case() {
    for (default, past) in [("one", 10), ("two", 20)] {
        shared_cases(default, past);
    }
}

/// The above where a value of no case goes to `default`, which leaves `past`.
fn shared_cases(default: &str, past: u32) {
    let p = compute(
        &[lds("i", ty(I32, 1)), lds("o", ty(U32, 1))],
        &[
            selection("start", "done"),
            load("v", ty(I32, 1), "i", ""),
            op(
                "",
                code::SWITCH,
                VOID,
                &[
                    "v", default, "1i", "one", "2i", "two", "3i", "one", "4i", "two", "5i", "one",
                ],
                &[],
            ),
            label("one"),
            store("o", "", "10"),
            branch("done"),
            label("two"),
            store("o", "", "20"),
            branch("done"),
            label("done"),
            returns(),
        ],
    );
    for (v, want) in [(1, 10), (2, 20), (3, 10), (4, 20), (5, 10), (6, past)] {
        assert_eq!(
            p.leaves(&[("i", i(v))], "o"),
            u(want),
            "{v}, else {default}"
        );
    }
    let (m, _) = p.lowered(&VariantKey::default());
    let mut written = 0;
    for (_, f) in m.functions.iter() {
        let mut body = f.body.clone();
        crate::variant::each_block(&mut body, &mut |block| {
            for s in block.iter() {
                if let naga::Statement::Switch { cases, .. } = s {
                    written += cases.iter().filter(|c| !c.body.is_empty()).count();
                }
            }
        });
    }
    let own = &m.entry_points[0].function.body;
    for s in own.iter() {
        if let naga::Statement::Switch { cases, .. } = s {
            written += cases.iter().filter(|c| !c.body.is_empty()).count();
        }
    }
    assert_eq!(written, 2);
}

/// A sampler picked as the program runs is the one picked, beside a texture the program names itself.
#[test]
fn a_sampler_alone_is_picked_as_the_program_runs() {
    let p = compute(
        &[
            sampled(kind::IMAGE_2D)[0].clone(),
            resource("sampler", code::DCL_SAMPLER, VOID, &[0, 2, 3]),
            lds("i", ty(U32, 1)),
            lds("o", ty(F32, 4)),
        ],
        &[
            load("at", ty(U32, 1), "i", ""),
            descriptor("t", "texture"),
            op("s", code::DESCRIPTOR_LOAD, VOID, &["sampler", "at"], &[]),
            op(
                "uv",
                code::COMPOSITE_CONSTRUCT,
                ty(F32, 2),
                &["0.25f", "0.5f"],
                &[],
            ),
            sample("", "0.0f", "", "", "", "", ""),
            store("o", "", "x"),
            returns(),
        ],
    );
    let (m, _) = p.lowered(&VariantKey::default());
    for picked in 0..3 {
        let mut machine = Machine::new(&m).textured(|_| floats(&[1.0, 2.0, 3.0, 4.0]));
        machine.set(&p.variable("i"), u(picked));
        machine.enter(Vec::new());
        assert_eq!(
            machine.global(&p.variable("o")),
            &floats(&[1.0, 2.0, 3.0, 4.0])
        );
        let [Texture::Sample { image, sampler, .. }] = machine.textures[..] else {
            panic!("{:?}", machine.textures)
        };
        let found = (image, sampler);
        let want = (
            bound(&m, SlotKind::Texture, 0),
            bound(&m, SlotKind::Sampler, 2 + picked),
        );
        assert_eq!(found, want, "{picked}");
    }
}

/// A value in an array of arrays of structs is named by each array's place, the outermost first, then its member and its
/// component.
#[test]
fn a_value_in_arrays_of_arrays_is_named_by_every_place() {
    let whole = Ty {
        dims: vec![2, 3],
        members: vec![ty(F32, 1).members[0], ty(F32, 4).members[0]],
    };
    let element = |outer: u32, inner: u32| {
        let k = (100 * outer + 10 * inner) as f32;
        Value::Parts(vec![f(k), floats(&[k + 1.0, k + 2.0, k + 3.0, k + 4.0])])
    };
    let given = Value::Parts(
        (0..3)
            .map(|outer| Value::Parts((0..2).map(|inner| element(outer, inner)).collect()))
            .collect(),
    );
    for (address, want) in [
        ("2,1,1,3", 214.0),
        ("1,0,1,0", 101.0),
        ("2,0,0", 200.0),
        ("0,1,0", 10.0),
    ] {
        let p = compute(
            &[lds("a", whole.clone()), lds("o", ty(F32, 1))],
            &[
                load("x", ty(F32, 1), "a", address),
                store("o", "", "x"),
                returns(),
            ],
        );
        assert_eq!(p.leaves(&[("a", given.clone())], "o"), f(want), "{address}");
    }
}

/// A resource is an array of as many as its kind has slots, and no more.
#[test]
fn a_resource_array_is_as_long_as_its_kinds_slots() {
    let variant = VariantKey::default();
    for kind in [
        SlotKind::Uniform,
        SlotKind::Sampler,
        SlotKind::Texture,
        SlotKind::Storage,
    ] {
        let slots = SLOT_KINDS[kind as usize].slots;
        let length = |count: u32| {
            let declared = Op {
                code: code::DCL_SRV,
                flags: 0,
                ty: VOID,
                refs: Vec::new(),
                lits: vec![0, 0, count.into()],
            };
            declared_length(&variant, kind, &declared)
        };
        assert_eq!(length(slots), Ok(slots), "{kind:?}");
        let past = refusal(crate::refusal::BINDINGS_BEYOND_LIMIT);
        assert_eq!(length(slots + 1).err(), past, "{kind:?}");
    }
}

/// Inputs that share a location are interpolated once, at the centre, though all are evaluated at the samples; one with a
/// location of its own is interpolated at its sample beside them, wherever each is declared.
#[test]
fn inputs_of_one_location_are_not_interpolated_at_the_samples() {
    use naga::{Interpolation as I, Sampling as S};
    let (centre, sample) = (
        (Some(I::Perspective), Some(S::Center)),
        (Some(I::Perspective), Some(S::Sample)),
    );
    for (places, want) in [
        ([(1, 0), (2, 0), (2, 1)], [(1, sample), (2, centre)]),
        ([(1, 0), (1, 1), (2, 0)], [(1, centre), (2, sample)]),
    ] {
        let mut declared: Vec<Row> = ["a", "b", "c"]
            .into_iter()
            .zip(places)
            .map(|(name, (location, component))| {
                let lits = [location, component, 0];
                op(name, code::DCL_INPUT, ty(F32, 1), &["main"], &lits)
            })
            .collect();
        declared.push(built_in("index", ty(U32, 1), builtin::SAMPLE_ID, 0));
        declared.push(output("o", ty(F32, 1), 0));
        let mut code = vec![read("n", ty(U32, 1), "index")];
        for (name, of) in [("x", "a"), ("y", "b"), ("z", "c")] {
            let refs = [of, "", "n"];
            code.push(op(
                name,
                code::INTERPOLATE_AT_SAMPLE,
                ty(F32, 1),
                &refs,
                &[],
            ));
        }
        code.extend(sum(1, &["x", "y", "z"]));
        code.extend([write("o", "s"), returns()]);
        let (m, _) = pixel(&declared, &code).lowered(&VariantKey {
            samples: 4,
            ..Default::default()
        });
        let taken = want.map(|(at, _)| (at, super::super::taken_at(&m, at)));
        assert_eq!(taken, want, "{places:?}");
    }
}

/// Each of several inputs a program run per sample evaluates at its samples is interpolated there, wherever among its
/// declarations it is, and one it reads plainly is not.
#[test]
fn each_input_evaluated_at_the_samples_is_interpolated_there() {
    use naga::{Interpolation as I, Sampling as S};
    let at_sample = |name: &str, of: &str| {
        op(
            name,
            code::INTERPOLATE_AT_SAMPLE,
            ty(F32, 1),
            &[of, "", "n"],
            &[],
        )
    };
    let mut code = vec![
        read("n", ty(U32, 1), "index"),
        read("w", ty(F32, 1), "plain"),
        at_sample("x", "a"),
        at_sample("y", "b"),
        at_sample("z", "c"),
    ];
    code.extend(sum(1, &["w", "x", "y", "z"]));
    code.extend([write("o", "s"), returns()]);
    let p = pixel(
        &[
            input("plain", ty(F32, 1), 1, 0),
            input("a", ty(F32, 1), 2, 0),
            input("b", ty(F32, 1), 3, 0),
            input("c", ty(F32, 1), 4, 0),
            built_in("index", ty(U32, 1), builtin::SAMPLE_ID, 0),
            output("o", ty(F32, 1), 0),
        ],
        &code,
    );
    let (m, _) = p.lowered(&VariantKey {
        samples: 4,
        ..Default::default()
    });
    let taken = [1, 2, 3, 4].map(|at| super::super::taken_at(&m, at));
    let (centre, sample) = (
        (Some(I::Perspective), Some(S::Center)),
        (Some(I::Perspective), Some(S::Sample)),
    );
    assert_eq!(taken, [centre, sample, sample, sample]);
}
