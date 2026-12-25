//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The conformance suite of direct3d-12, run on this implementation.

wcontainers_direct3d_12_conformance::tests!(wcontainers_direct3d_12_recorder::Recorder);

/// Checks that every answer of the recorder's that both glues carry holds known values: no number in it is zero
/// (`holds_a_zero`), an answer of one number is the method's first known value (`not_first_known_values`), and the
/// caller's bytes it wrote are the known bytes of the first number drawn (`not_known_bytes`).
///
/// Every such answer holds known values, never a type's default (recorder.rs `KnownValues`), so that a glue zeroing one
/// is seen, and a method draws them from a new source, so that one that drew another value first is seen; a method the
/// suite compares no answer of is held by `every_answer_not_compared_holds_the_recorders_values`.
#[test]
fn every_answer_holds_known_values() {
    let answers =
        wcontainers_direct3d_12_conformance::answers_of(wcontainers_direct3d_12_recorder::Recorder);
    let zeros: Vec<&String> = answers
        .iter()
        .filter(|line| wcontainers_component_object_model_conformance::holds_a_zero(line))
        .collect();
    let (numbers, other) =
        wcontainers_component_object_model_conformance::not_first_known_values(&answers);
    let (written, other_bytes) =
        wcontainers_component_object_model_conformance::not_known_bytes(&answers);
    println!(
        "ANSWERS OF KNOWN VALUES: {} answers, {} of one number, {} holding a zero, {} of one number not the first known value, {} of written bytes, {} not the known bytes",
        answers.len(),
        numbers,
        zeros.len(),
        other.len(),
        written,
        other_bytes.len()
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
    assert_eq!(
        other_bytes,
        Vec::<String>::new(),
        "the caller's bytes written are not the known bytes of the first number drawn"
    );
}

/// Checks that each limit the suite drives a list to is one its method has, with the answer its type gives a refusal.
#[test]
fn every_limit_is_one_its_method_has() {
    assert_eq!(
        wcontainers_component_object_model_conformance::limits::differences(
            "direct3d_12",
            &wcontainers_direct3d_12_conformance::LIMITS
        ),
        Vec::<String>::new()
    );
}

/// Checks that each call of the suite's drives is compared, passed and logged whole, but for what is named with its reason.
#[test]
fn every_call_is_whole_or_says_why_not() {
    use wcontainers_direct3d_12_recorder::{answer_lists_of, arguments_logged, received_since};
    let lines = wcontainers_direct3d_12_conformance::answers_received_of(
        wcontainers_direct3d_12_recorder::Recorder,
        arguments_logged,
        received_since,
    );
    let limits = wcontainers_direct3d_12_conformance::limits_received_of(
        wcontainers_direct3d_12_recorder::Recorder,
        false,
        arguments_logged,
        received_since,
        answer_lists_of,
    );
    assert_eq!(
        wcontainers_component_object_model_conformance::whole::differences(
            "direct3d_12",
            &lines,
            &limits,
            &wcontainers_direct3d_12_conformance::objects_made_of(
                wcontainers_direct3d_12_recorder::Recorder
            )
        ),
        Vec::<String>::new()
    );
}

/// Checks that the recorder asked to fail, to answer nothing or to end each list in none does so for every method, but for
/// what is named with its reason.
#[test]
fn every_method_answers_otherwise_where_asked_to() {
    use wcontainers_direct3d_12_recorder::{
        answer_failures, answer_last_none, answer_none, arguments_logged, received_since,
    };
    let answers = [answer_failures, answer_none, answer_last_none].map(|set| {
        wcontainers_direct3d_12_conformance::answers_received_while(
            wcontainers_direct3d_12_recorder::Recorder,
            set,
            arguments_logged,
            received_since,
        )
    });
    assert_eq!(
        wcontainers_component_object_model_conformance::otherwise::differences(
            "direct3d_12",
            &answers
        ),
        Vec::<String>::new()
    );
}

/// Checks the recorder's answers to the methods the suite compares no answer of.
///
/// Every answer is the text of the recorder's answer (recorder.rs: E_NOTIMPL, a type's made value, or values drawn in
/// order from a new source); every call of such a method of no result is in the recorder's log; every such method is
/// reached; and each method called only on kinds the suite has no maker of is reached by nothing, so that none is left
/// unheld.
///
/// No comparison through both glues sees these answers, so that the recorder answering another value of any shape, or
/// not taking a call, is seen only here.
#[test]
fn every_answer_not_compared_holds_the_recorders_values() {
    let every = wcontainers_direct3d_12_conformance::every_answer_of(
        wcontainers_direct3d_12_recorder::Recorder,
    );
    let places: &[(&str, &str)] = &[(
        wcontainers_direct3d_12::names::ID3D12_RESOURCE_MAP,
        "Ok(an object)",
    )];
    let report = wcontainers_component_object_model_conformance::held_answers(&every, places);
    println!(
        "ANSWERS NOT COMPARED: {} methods, {} answers held, {} unreached, {} other",
        places.len(),
        report.answered,
        report.unreached.len(),
        report.other.len()
    );
    assert_eq!(
        report.unreached,
        Vec::<String>::new(),
        "a method the suite compares no answer of is reached by nothing"
    );
    assert_eq!(
        report.other,
        Vec::<String>::new(),
        "an answer not compared is not the recorder's answer"
    );
    let logged: &[&'static str] = &[wcontainers_direct3d_12::names::ID3D12_RESOURCE_UNMAP];
    // Each call of a place logged runs while its drive holds the process alone (`alone`), so that no other test's call
    // reaches the log it reads.
    let alone = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    for &place in logged {
        let seen = std::sync::Arc::clone(&alone);
        wcontainers_direct3d_12_recorder::during_next(place, move || {
            seen.fetch_add(
                usize::from(wcontainers_component_object_model_conformance::driving()),
                std::sync::atomic::Ordering::SeqCst,
            );
        });
    }
    // The log is kept for the whole process, so that a later drive is held as the first is: each call of either drive
    // gains its place's log exactly one call, during the call (`placement`).
    for drive in ["first", "second"] {
        let (lines, held, misplaced) =
            wcontainers_direct3d_12_conformance::every_answer_and_call_of(
                wcontainers_direct3d_12_recorder::Recorder,
                wcontainers_direct3d_12_recorder::arguments_logged,
                wcontainers_direct3d_12_recorder::received_since,
                wcontainers_direct3d_12_recorder::calls,
            );
        let not_logged = wcontainers_component_object_model_conformance::not_logged(
            &lines, logged, &held, &misplaced,
        );
        println!(
            "CALLS OF NO RESULT NOT COMPARED, {drive} drive: {} methods, {} not logged",
            logged.len(),
            not_logged.len()
        );
        assert_eq!(
            not_logged,
            Vec::<String>::new(),
            "a call of a method of no result the suite compares no answer of is not its own entry of the recorder's log, exactly once"
        );
    }
    assert_eq!(
        alone.load(std::sync::atomic::Ordering::SeqCst),
        logged.len(),
        "a call of a place logged ran while no drive held the process alone"
    );
    // The check reports every call of a place logged where the log of calls gains no call of it during the call, or two.
    let never: fn(&str) -> Vec<String> = |place| vec![format!("{place}()")];
    let twice: fn(&str) -> Vec<String> = |place| {
        static READS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        vec![format!("{place}()"); READS.fetch_add(2, std::sync::atomic::Ordering::SeqCst)]
    };
    for (gained, calls) in [("none", never), ("two", twice)] {
        let (lines, held, misplaced) =
            wcontainers_direct3d_12_conformance::every_answer_and_call_of(
                wcontainers_direct3d_12_recorder::Recorder,
                wcontainers_direct3d_12_recorder::arguments_logged,
                wcontainers_direct3d_12_recorder::received_since,
                calls,
            );
        let answered: Vec<String> = lines
            .iter()
            .filter(|line| {
                line.contains(" -> ")
                    && logged
                        .iter()
                        .any(|place| line.starts_with(&format!("{place} on ")))
            })
            .cloned()
            .collect();
        assert!(!answered.is_empty(), "no call of a place logged answered");
        assert_eq!(
            wcontainers_component_object_model_conformance::not_logged(
                &lines, logged, &held, &misplaced
            ),
            answered,
            "a log of calls gaining {gained} during each call: the calls the check reports"
        );
    }
    let none_makes: &[&str] = &[
        wcontainers_direct3d_common::names::ID3D_BLOB_GET_BUFFER_POINTER,
        wcontainers_direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_REGISTER_DESTRUCTION_CALLBACK,
    ];
    println!(
        "ANSWERS NOT COMPARED, reached by nothing: {} methods",
        none_makes.len()
    );
    assert_eq!(
        wcontainers_component_object_model_conformance::unreached(&every, none_makes),
        none_makes
            .iter()
            .map(|place| place.to_string())
            .collect::<Vec<String>>(),
        "a method of a kind the suite makes none of is reached"
    );
    let held: Vec<&str> = places
        .iter()
        .map(|(place, _)| *place)
        .chain(logged.iter().copied())
        .chain(none_makes.iter().copied())
        .collect();
    let held: std::collections::BTreeSet<String> = held
        .into_iter()
        .map(wcontainers_component_object_model_conformance::method_key)
        .collect();
    assert_eq!(
        held,
        wcontainers_component_object_model_conformance::whole::not_compared("direct3d_12"),
        "the methods held here are not those no answer is compared of"
    );
}
