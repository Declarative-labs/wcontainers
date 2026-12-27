//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Tests of the known values: which each draw is, and that no two are the same in every round, as C passes them.

use std::collections::BTreeSet;

use super::*;

/// Returns what `draw` gives of a new source in each round it needs.
fn drawn<T>(mut draw: impl FnMut(&mut KnownValues) -> T) -> Vec<T> {
    let mut rounds = Vec::new();
    in_rounds(|| rounds.push(draw(&mut KnownValues::new())));
    rounds
}

/// Numbers count from 2, whatever their types, and a floating-point one is the number and a half.
#[test]
fn numbers_count_on_from_two() {
    let all = drawn(|values| {
        (
            values.draw::<u32>(),
            values.draw::<u8>(),
            values.draw::<i64>(),
            values.draw_half::<f32>(),
            values.draw_half::<f64>(),
            values.draw::<usize>(),
        )
    });
    assert_eq!(all, [(2, 3, 4, 5.5, 6.5, 7)]);
    assert_eq!(drawn(|values| values.text()), [c"known2".to_owned()]);
}

/// A type of one byte holds 2 to 127: those that come again are told apart by the two rounds, and one draw past the first turn makes the second.
#[test]
fn a_number_of_a_small_type_that_comes_again_differs_in_another_round() {
    let bytes =
        |count: usize| drawn(|values| (0..count).map(|_| values.draw::<u8>()).collect::<Vec<u8>>());
    assert_eq!(bytes(126), [(2..=127).collect::<Vec<u8>>()]);
    let twice = bytes(127);
    assert_eq!((twice.len(), twice[0][126], twice[1][126]), (2, 3, 2));
    let rounds = bytes(2_000);
    let told: BTreeSet<(u8, u8)> = rounds[0]
        .iter()
        .copied()
        .zip(rounds[1].iter().copied())
        .collect();
    assert_eq!((rounds.len(), told.len()), (2, 2_000));
    assert!(rounds.iter().flatten().all(|byte| (2..=127).contains(byte)));
    // Two bytes hold 2 to 32,767, and four or eight more than any call draws.
    let last =
        |values: &mut KnownValues, count: usize| (0..count).map(|_| values.draw::<u16>()).last();
    assert_eq!(drawn(|values| last(values, 32_766)), [Some(32_767)]);
    assert_eq!(drawn(|values| last(values, 32_767)), [Some(3), Some(2)]);
    assert_eq!(
        drawn(|values| (0..70_000).map(|_| values.draw::<i32>()).last()),
        [Some(70_001)]
    );
}

/// A byte holds no 128: a choice that is one, in every round or in the first two, moves no byte on and asks no round more.
#[test]
fn a_value_no_small_type_holds_is_none_of_its_numbers() {
    let last = |count: usize, choices: [i32; 3]| {
        drawn(|values| {
            (0..count).for_each(|_| assert!(values.one_of(&choices, |of| of) >= 0));
            (0..127).map(|_| values.draw::<u8>()).last()
        })
    };
    assert_eq!(last(1, [128, 1, 0]), [Some(3), Some(2)]);
    assert_eq!(last(5, [1, 128, 0]), [Some(3), Some(2)]);
}

#[test]
fn each_boolean_is_both_and_differs_from_every_other() {
    assert_eq!(drawn(|values| values.truth()), [true, false]);
    assert_eq!(
        drawn(|values| [values.truth(), values.truth()]),
        [[true, false], [false, true]]
    );
    assert_eq!(
        drawn(|values| [values.truth(), values.truth(), values.truth()]),
        [
            [true, false, true],
            [false, true, true],
            [false, false, false]
        ]
    );
    for (count, rounds) in [(2, 2), (3, 3), (6, 3), (7, 4), (14, 4), (15, 5)] {
        let told = drawn(|values| (0..count).map(|_| values.truth()).collect::<Vec<bool>>());
        let each: BTreeSet<Vec<bool>> = (0..count)
            .map(|at| told.iter().map(|round| round[at]).collect())
            .collect();
        assert_eq!(
            (told.len(), each.len()),
            (rounds, count),
            "{count} Booleans"
        );
        assert!(
            each.iter()
                .all(|one| one.contains(&true) && one.contains(&false)),
            "{count} Booleans"
        );
    }
    assert_eq!(
        drawn(|values| values.one_of(&[7, 0], |of| of)),
        [0, 7],
        "one of two is both"
    );
}

#[test]
fn a_choice_counts_through_its_values() {
    let of_three = |count: usize| {
        drawn(|values| {
            (0..count)
                .map(|_| char::from(values.one_of(b"abc", |of| of)))
                .collect::<String>()
        })
    };
    assert_eq!(of_three(1), ["a"]);
    assert_eq!(of_three(3), ["abc"]);
    assert_eq!(of_three(4), ["abca", "aaab"]);
    assert_eq!(of_three(9), ["abcabcabc", "aaabbbccc"]);
    assert_eq!(of_three(10).len(), 3);
    // Told by what it is until it is its first value ever after, by which of two equal ones aside.
    let always = |code: usize| {
        Choice {
            numbers: vec![1, 1, 2],
            code,
        }
        .always()
    };
    assert_eq!(
        [always(0), always(1), always(2), always(3), always(6)],
        [vec![1], vec![1], vec![2, 1], vec![1], vec![1, 2, 1]]
    );
}

#[test]
fn a_choice_differs_from_every_other_draw_in_some_round() {
    // The first of each is 1 in every round but for the second's, whose code is the next.
    assert_eq!(
        drawn(|values| (
            values.one_of(&[1, 2, 3], |of| of),
            values.one_of(&[1, 2, 3, 4], |of| of)
        )),
        [(1, 2)]
    );
    // A number drawn before it: 2 in one round, and 1 in the next.
    assert_eq!(
        drawn(|values| (values.draw::<u8>(), values.one_of(&[3, 1], |of| of))),
        [(2, 1), (2, 3)]
    );
    assert_eq!(
        drawn(|values| (values.draw::<i32>(), values.one_of(&[2, 3, 4], |of| of))),
        [(2, 3)],
        "3 is no number drawn, and 2 in every round is"
    );
    assert_eq!(
        drawn(|values| (
            values.draw::<i32>(),
            values.draw::<i32>(),
            values.one_of(&[2, 3, 4], |of| of)
        )),
        [(2, 3, 3), (2, 3, 2)]
    );
    // And one drawn after it: over 2, which the choice is in every round, and 3 in the rounds that tell it.
    assert_eq!(
        drawn(|values| (values.one_of(&[2, 3, 4], |of| of), values.draw::<i32>())),
        [(2, 3)]
    );
    assert_eq!(
        drawn(|values| (values.one_of(&[7, 2], |of| of), values.draw::<i32>())),
        [(2, 2), (7, 2)]
    );
    // One that is 3 in the first round alone is told from the 3 drawn after it by a second.
    assert_eq!(
        drawn(|values| (
            [(); 2].map(|()| values.one_of(&[9, 3, 4], |of| of)),
            [(); 2].map(|()| values.draw::<i32>())
        )),
        [([9, 3], [2, 3]), ([9, 9], [2, 3])]
    );
    // A Boolean is 1 and 0, and a value of 1 in both rounds is not it.
    assert_eq!(
        drawn(|values| (values.truth(), values.one_of(&[1, 5, 6], |of| of))),
        [(true, 1), (false, 1)]
    );
    assert_eq!(
        drawn(|values| (values.truth(), values.one_of(&[1, 0], |of| of))),
        [(true, 1), (false, 0), (false, 1)]
    );
    // Forty of each at once, each two apart.
    let told = drawn(|values| {
        (0..40_u8)
            .flat_map(|_| {
                [
                    i128::from(values.one_of(&[1, 2, 3, 4, 5], |of| of)),
                    i128::from(values.one_of(&[1, 2, 3, 4, 5, 6, 7, 8], |of| of)),
                    i128::from(values.truth()),
                    i128::from(values.draw::<i32>()),
                ]
            })
            .collect::<Vec<i128>>()
    });
    let each: BTreeSet<Vec<i128>> = (0..160)
        .map(|at| told.iter().map(|round| round[at]).collect())
        .collect();
    assert_eq!((each.len(), told.len()), (160, 6));
    // As many as the longest list at a limit holds.
    let mut values = KnownValues::new();
    (0..1 << 16).for_each(|_| assert!(values.one_of(&[1, 2, 3], |of| of) > 0));
    assert_eq!(values.told.len(), 1 << 16);
    in_rounds(|| {});
}

#[test]
fn bytes_hold_a_number_where_they_are_read() {
    assert_eq!(
        drawn(|values| values.laid([true, false, true, true]).bytes),
        [[2, 0, 3, 4]]
    );
}

#[test]
fn a_source_of_nothing_gives_nothing() {
    let mut nothing = KnownValues::answering(true);
    assert_eq!(
        (
            nothing.draw::<u64>(),
            nothing.draw_half::<f32>(),
            nothing.draw::<i32>(),
            nothing.truth()
        ),
        (0, 0.0, 0, false)
    );
    assert_eq!(
        (
            nothing.text(),
            nothing.laid([true, true]).bytes,
            nothing.is_known()
        ),
        (CString::default(), [0, 0], false)
    );
    let mut known = KnownValues::answering(false);
    assert_eq!((known.draw::<u64>(), known.is_known()), (2, true));
}

#[test]
fn a_call_is_made_in_the_rounds_its_values_need() {
    let mut calls = Vec::new();
    in_rounds(|| calls.push(round()));
    assert_eq!(calls, [0]);
    in_rounds(|| {
        KnownValues::new().later(Some(round()));
    });
    assert_eq!(round(), 0, "after a call of two rounds");
    assert_eq!(drawn(|values| values.later(Some(round()))), [None, Some(1)]);
    assert_eq!(drawn(|values| values.later(None::<u32>)), [None, None]);
    assert_eq!(
        drawn(|values| values.in_turn(['a', 'b', 'c'])),
        ['a', 'b', 'c']
    );
    assert_eq!(
        drawn(|values| (values.in_turn(['a', 'b']), values.in_turn(['a', 'b', 'c']))),
        [('a', 'a'), ('b', 'b'), ('b', 'c')],
        "the last again past it"
    );
    assert_eq!(
        drawn(|values| values.draw::<u32>()),
        [2],
        "the rounds of the call before are no longer asked"
    );
    assert_eq!(round(), 0);
}

#[test]
fn numbers_are_read_where_c_lays_them() {
    let of = |count: u8| Laid {
        bytes: core::array::from_fn::<u8, 24, _>(|at| {
            if at < usize::from(count) {
                u8::try_from(at + 1).unwrap_or(0)
            } else {
                0
            }
        }),
        next: 0,
    };
    let mut laid = of(8);
    assert_eq!(
        (
            laid.number::<u8>(),
            laid.number::<u16>(),
            laid.number::<u32>()
        ),
        (1, 0x0403, 0x0807_0605)
    );
    assert_eq!(
        (of(2).number::<u64>(), of(2).number::<usize>()),
        (0x0201, 0x0201)
    );
    assert_eq!(
        (
            of(1).number::<i8>(),
            of(2).number::<i16>(),
            of(2).number::<i32>(),
            of(2).number::<i64>(),
            of(2).number::<isize>()
        ),
        (1, 0x0201, 0x0201, 0x0201, 0x0201)
    );
    let mut floats = Laid {
        bytes: [0, 0, 0x80, 0x3f, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x40],
        next: 0,
    };
    assert_eq!((floats.number::<f32>(), floats.number::<f64>()), (1.0, 2.0));
    // Read again from a copy, from where it stood.
    let mut laid = of(8);
    assert_eq!(laid.number::<u16>(), 0x0201);
    assert_eq!(
        (laid.clone().number::<u16>(), laid.number::<u8>()),
        (0x0403, 3)
    );
}
