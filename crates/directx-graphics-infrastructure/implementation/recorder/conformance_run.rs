//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The conformance suite of directx-graphics-infrastructure, run on this implementation.

wcontainers_directx_graphics_infrastructure_conformance::tests!(
    wcontainers_directx_graphics_infrastructure_recorder::Recorder
);

/// Returns whether the answer of a line `answers_of` notes holds a number that is zero.
///
/// The answer is the text after ` -> `; a number is a word of digits, a sign and a point alone.
fn holds_a_zero(line: &str) -> bool {
    let answer = line.split_once(" -> ").map_or("", |(_, answer)| answer);
    answer
        .split(|character: char| {
            !(character.is_ascii_alphanumeric() || character == '.' || character == '-')
        })
        .any(|word| {
            word.contains('0')
                && word
                    .chars()
                    .all(|character| matches!(character, '0' | '.' | '-'))
        })
}

/// Checks that `holds_a_zero` sees a zero in each form an answer writes a number in, and no other number.
#[test]
fn a_zero_is_seen_in_every_form_of_an_answer() {
    assert!(holds_a_zero("Interface::Method -> 0"));
    assert!(holds_a_zero(
        "Interface::Method -> Ok(Desc { width: 0, depth: 1 })"
    ));
    assert!(holds_a_zero("Interface::Method -> [1, 0.0]"));
    assert!(holds_a_zero("Interface::Method -> Kind(-0)"));
    assert!(!holds_a_zero(
        "Interface::Method -> Ok(Desc { width: 10, depth: 1.5, kind: D3D11 })"
    ));
    assert!(!holds_a_zero(
        "Interface::Method on direct3d_11::Device: not called, for want of an object 0"
    ));
}

/// Checks that no number in any answer of the recorder's that both glues carry is zero.
///
/// Every such answer holds known values, never a type's default (recorder.rs `KnownValues`), so that a glue zeroing one
/// is seen; a method no glue carries answers a made value, never compared.
#[test]
fn no_answer_holds_a_zero() {
    let zeros: Vec<String> = wcontainers_directx_graphics_infrastructure_conformance::answers_of(
        wcontainers_directx_graphics_infrastructure_recorder::Recorder,
    )
    .into_iter()
    .filter(|line| holds_a_zero(line))
    .collect();
    assert_eq!(
        zeros,
        Vec::<String>::new(),
        "an answer of the recorder's holds a zero"
    );
}
