//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The conformance suite of direct3d-common, run on this implementation.

wcontainers_direct3d_common_conformance::tests!(wcontainers_direct3d_common_recorder::Recorder);

/// Checks that every answer of the recorder's that both glues carry holds known values: no number in it is zero
/// (`holds_a_zero`), and an answer of one number is the method's first known value after the salt of the caller's bytes it
/// writes (`not_first_known_values`).
///
/// Every such answer holds known values, never a type's default (recorder.rs `KnownValues`), so that a glue zeroing one
/// is seen, and a method draws them from a new source, so that one that drew another value first is seen; a method no
/// glue carries answers a made value, never compared.
#[test]
fn every_answer_holds_known_values() {
    let answers = wcontainers_direct3d_common_conformance::answers_of(
        wcontainers_direct3d_common_recorder::Recorder,
    );
    let zeros: Vec<&String> = answers
        .iter()
        .filter(|line| wcontainers_direct3d_common_conformance::holds_a_zero(line))
        .collect();
    let (numbers, other) =
        wcontainers_direct3d_common_conformance::not_first_known_values(&answers);
    println!(
        "ANSWERS OF KNOWN VALUES: {} answers, {} of one number, {} holding a zero, {} of one number not the first known value",
        answers.len(),
        numbers,
        zeros.len(),
        other.len()
    );
    assert!(!answers.is_empty(), "the recorder answered nothing");
    assert_eq!(
        zeros,
        Vec::<&String>::new(),
        "an answer of the recorder's holds a zero"
    );
    assert_eq!(
        other,
        Vec::<String>::new(),
        "an answer of one number is not the first known value"
    );
}
