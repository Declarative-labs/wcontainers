//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Tests of the known values: which each draw is, and that no two of one type are the same in every round.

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

/// Each Boolean is true in one round and false in another, and no two are the same in every round.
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
    assert_eq!(drawn(|values| values.either(["a", "b"])), ["a", "b"]);
}

/// A choice counts on through its values, and where they come again another round tells them apart.
#[test]
fn a_choice_counts_through_its_values() {
    let of_three = |count: usize| {
        drawn(|values| {
            (0..count)
                .map(|_| values.one_of(&['a', 'b', 'c']))
                .collect::<String>()
        })
    };
    assert_eq!(of_three(1), ["a"]);
    assert_eq!(of_three(3), ["abc"]);
    assert_eq!(of_three(4), ["abca", "aaab"]);
    assert_eq!(of_three(9), ["abcabcabc", "aaabbbccc"]);
    assert_eq!(of_three(10).len(), 3);
    // Those of another count of values are counted apart, and numbers and Booleans too.
    assert_eq!(
        drawn(|values| (
            values.one_of(&[1, 2, 3]),
            values.one_of(&[1, 2, 3, 4]),
            values.draw::<u8>(),
            values.one_of(&[1, 2, 3])
        )),
        [(1, 1, 2, 2)]
    );
}

#[test]
fn bytes_hold_a_number_where_they_are_read() {
    assert_eq!(
        drawn(|values| values.laid([true, false, true, true]).bytes),
        [[2, 0, 3, 4]]
    );
}

/// A source of nothing gives zeros, false and empty texts, and is no source of known values.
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

/// Each type's number is read from bytes of its own, the lowest first, at the next place aligned for it.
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
