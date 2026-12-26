//! What dxbc-spirv's IR can hold and a common shader cannot is refused by its own name, wherever among others it stands:
//! each program here has one that is taken beside it.

use super::*;
use crate::refusal::*;

/// Two values in one type, which no register holds.
fn pair() -> Ty {
    Ty {
        dims: Vec::new(),
        members: vec![
            Basic {
                scalar: F32,
                size: 1,
            };
            2
        ],
    }
}

/// Direct3D 11 knows one register space: a resource of another is refused, the first or the second declared.
#[test]
fn a_resource_of_another_space_is_refused() {
    let plain = VariantKey::default();
    let texture = |name, space, register| {
        resource(
            name,
            code::DCL_SRV,
            ty(F32, 1),
            &[space, register, 1, kind::IMAGE_2D],
        )
    };
    for (spaces, want) in [
        ([0, 0], None),
        ([0, 2], refusal(REGISTER_SPACE)),
        ([1, 0], refusal(REGISTER_SPACE)),
    ] {
        let two = [texture("a", spaces[0], 0), texture("b", spaces[1], 1)];
        let mut p = compute(&two, &[returns()]);
        assert_eq!(p.refused(&plain), want, "{spaces:?}");
        p.ir.spaces = true;
        assert_eq!(p.refused(&plain), None, "{spaces:?} of Direct3D 12");
    }
}

/// A storage texture whose bound view has a format no storage has is refused, as one read through a buffer is.
#[test]
fn a_storage_texture_of_a_format_no_storage_has_is_refused() {
    let image = |name, register| {
        resource(
            name,
            code::DCL_UAV,
            ty(F32, 4),
            &[0, register, 1, kind::IMAGE_2D, ir::uav::WRITE_ONLY],
        )
    };
    let p = compute(&[image("a", 0), image("b", 1)], &[returns()]);
    for through in [0, 0b11] {
        for (formats, want) in [
            ([Format::Rgba8Unorm, Format::Rgba16Float], None),
            (
                [Format::Rgba8Unorm, Format::Bc1RgbaUnorm],
                refusal(STORAGE_FORMAT_ABSENT),
            ),
            (
                [Format::Bc1RgbaUnorm, Format::Rgba8Unorm],
                refusal(STORAGE_FORMAT_ABSENT),
            ),
        ] {
            let variant = VariantKey {
                storage_formats: (0..).zip(formats).collect(),
                texels_through_buffer: through,
                ..Default::default()
            };
            assert_eq!(p.refused(&variant), want, "{formats:?} through {through}");
        }
    }
}

/// A view's counter is named as HLSL's listings number it, `c` with the view's register.
#[test]
fn a_counter_is_named_by_its_views_register() {
    let mut declared = Vec::new();
    for (view, counter, register) in [("a", "of_a", 2), ("b", "of_b", 5)] {
        let words = array(U32, 1, &[0]);
        let lits = [0, register, 1, kind::BUFFER_RAW, 0];
        declared.push(resource(view, code::DCL_UAV, words, &lits));
        let refs = ["main", view];
        declared.push(op(counter, code::DCL_UAV_COUNTER, ty(U32, 1), &refs, &[]));
    }
    let (m, _) = compute(&declared, &[returns()]).lowered(&VariantKey::default());
    let mut names: Vec<&str> = m
        .global_variables
        .iter()
        .filter_map(|(_, v)| v.name.as_deref())
        .collect();
    names.sort_unstable();
    assert_eq!(names, ["c2", "c5", "u2", "u5"]);
}

/// A pixel program's register holds one value: an array or a pair at one is refused, an input or an output, the first
/// declared there or another beside it.
#[test]
fn a_pixel_programs_register_holds_one_value() {
    let plain = VariantKey::default();
    let made = |declared: &[Row]| pixel(declared, &[returns()]).refused(&plain);
    let beside = |name, ty, component| op(name, code::DCL_OUTPUT, ty, &["main"], &[1, component]);
    let one = || ty(F32, 1);
    assert_eq!(
        made(&[input("a", one(), 0, 0), input("b", one(), 1, 0)]),
        None
    );
    assert_eq!(made(&[beside("a", one(), 0), beside("b", one(), 1)]), None);
    for wrong in [array(F32, 1, &[2]), pair()] {
        let held = input("b", wrong.clone(), 1, 0);
        assert_eq!(
            made(&[input("a", one(), 0, 0), held]),
            refusal(INPUT_ARRAY),
            "{wrong:?}"
        );
        for two in [[one(), wrong.clone()], [wrong.clone(), one()]] {
            let [a, b] = two.clone();
            let refused = made(&[beside("a", a, 0), beside("b", b, 1)]);
            assert_eq!(refused, refusal(OUTPUT_ARRAY), "{two:?}");
        }
    }
}

/// A value the stage gives or takes is one of its kind: two of it are refused, read or written.
#[test]
fn a_system_value_is_no_array() {
    let plain = VariantKey::default();
    let given = |ty| built_in("p", ty, builtin::POSITION, 0);
    let taken = |ty| {
        op(
            "d",
            code::DCL_OUTPUT_BUILT_IN,
            ty,
            &["main"],
            &[builtin::DEPTH],
        )
    };
    let made = |declared: [Row; 2]| pixel(&declared, &[returns()]).refused(&plain);
    let (place, depth) = (ty(F32, 4), ty(F32, 1));
    assert_eq!(made([given(place.clone()), taken(depth.clone())]), None);
    let refused = refusal(BUILT_IN_ARRAY);
    assert_eq!(made([given(array(F32, 4, &[2])), taken(depth)]), refused);
    assert_eq!(made([given(place), taken(array(F32, 1, &[2]))]), refused);
}

/// Of the ways out of a loop's last block and its continue construct, a common shader has going back and leaving at the end:
/// a return is refused, from the one block of a loop and from a construct of its own.
#[test]
fn a_loop_that_returns_from_its_end_is_refused() {
    let plain = VariantKey::default();
    let one = |end: Row| {
        compute(
            &[],
            &[
                label("start"),
                branch("loop"),
                loops("loop", "done", "loop"),
                end,
                label("done"),
                returns(),
            ],
        )
    };
    assert_eq!(one(branch("loop")).refused(&plain), None);
    assert_eq!(one(returns()).refused(&plain), refusal(LOOP_LATCH));
    let apart = |end: Row| {
        compute(
            &[],
            &[
                label("start"),
                branch("loop"),
                loops("loop", "done", "again"),
                branch("again"),
                label("again"),
                end,
                label("done"),
                returns(),
            ],
        )
    };
    assert_eq!(apart(branch("loop")).refused(&plain), None);
    assert_eq!(
        apart(returns()).refused(&plain),
        refusal(CONTINUE_CONSTRUCT)
    );
}

/// A switch names the block after it: one whose block starts no selection is refused.
#[test]
fn a_switch_without_a_block_after_it_is_refused() {
    let switched = |start: Row| {
        compute(
            &[lds("s", ty(U32, 1))],
            &[
                start,
                load("v", ty(U32, 1), "s", ""),
                op("", code::SWITCH, VOID, &["v", "done", "1", "one"], &[]),
                label("one"),
                branch("done"),
                label("done"),
                returns(),
            ],
        )
        .refused(&VariantKey::default())
    };
    assert_eq!(switched(selection("start", "done")), None);
    assert_eq!(switched(label("start")), refusal(SWITCH_WITHOUT_MERGE));
}

/// A product of two words kept whole has no common form, signed or not.
#[test]
fn a_product_of_two_words_is_refused() {
    for c in [code::S_MUL_EXTENDED, code::U_MUL_EXTENDED] {
        let p = compute(&[], &[op("p", c, ty(U32, 2), &["2", "3"], &[]), returns()]);
        let refused = p.refused(&VariantKey::default());
        assert_eq!(refused, refusal(MUL_EXTENDED), "{c}");
    }
}

/// A table of constants holds one kind of value: one of pairs is refused, though each half is a value a register takes.
#[test]
fn a_table_of_pairs_is_refused() {
    let table = |held: Ty, lits: &[u64]| {
        let (table, lits) = (
            Ty {
                dims: vec![2],
                ..held
            },
            lits,
        );
        compute(
            &[
                op("t", code::CONSTANT, table, &[], lits),
                lds("at", ty(U32, 1)),
                lds("o", ty(U32, 1)),
            ],
            &[
                load("k", ty(U32, 1), "at", ""),
                op("x", code::CONSTANT_LOAD, ty(U32, 1), &["t", "k"], &[]),
                store("o", "", "x"),
                returns(),
            ],
        )
        .refused(&VariantKey::default())
    };
    assert_eq!(table(ty(U32, 1), &[1, 2]), None);
    assert_eq!(table(pair(), &[1, 2, 3, 4]), refusal(STRUCT_CONSTANT));
}

/// An array written out is no value an instruction takes, whatever it holds: what has an infinity or a NaN is only read by
/// its index.
#[test]
fn an_array_of_constants_is_not_used_whole() {
    for lits in [[1.0, 2.0], [f32::INFINITY, 2.0], [1.0, f32::NAN]] {
        let lits = lits.map(|v| v.to_bits().into());
        let held = array(F32, 1, &[2]);
        let p = compute(
            &[
                op("t", code::CONSTANT, held.clone(), &[], &lits),
                lds("o", held),
            ],
            &[store("o", "", "t"), returns()],
        );
        let refused = p.refused(&VariantKey::default());
        assert_eq!(refused, broken("value 2 is not a scalar or vector"));
    }
}
