//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The conformance suite of direct3d-12, run on this implementation.

wcontainers_direct3d_12_conformance::tests!(wcontainers_direct3d_12_recorder::Recorder);

/// Checks that every answer of the recorder's that both glues carry holds its known values.
#[test]
fn every_answer_holds_known_values() {
    assert_eq!(
        wcontainers_direct3d_12_conformance::drives::answers_not_known(
            &wcontainers_direct3d_12_conformance::suite(),
            wcontainers_direct3d_12_recorder::Recorder
        ),
        Vec::<String>::new()
    );
}

/// The recorder's logs, which the drives read.
const LOGS: wcontainers_component_object_model_conformance::answers::Logs =
    wcontainers_component_object_model_conformance::answers::Logs {
        logged: wcontainers_direct3d_12_recorder::arguments_logged,
        since: wcontainers_direct3d_12_recorder::received_since,
        calls: wcontainers_direct3d_12_recorder::calls,
        lists: wcontainers_direct3d_12_recorder::answer_lists_of,
    };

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
    assert_eq!(
        wcontainers_direct3d_12_conformance::drives::calls_not_whole(
            &wcontainers_direct3d_12_conformance::suite(),
            || wcontainers_direct3d_12_recorder::Recorder,
            LOGS
        ),
        Vec::<String>::new()
    );
}

/// Checks that the recorder asked to fail, to answer nothing or to end each list in none does so for every method, but for
/// what is named with its reason.
#[test]
fn every_method_answers_otherwise_where_asked_to() {
    use wcontainers_direct3d_12_recorder::{answer_failures, answer_last_none, answer_none};
    assert_eq!(
        wcontainers_direct3d_12_conformance::drives::answers_not_otherwise(
            &wcontainers_direct3d_12_conformance::suite(),
            || wcontainers_direct3d_12_recorder::Recorder,
            LOGS,
            [answer_failures, answer_none, answer_last_none]
        ),
        Vec::<String>::new()
    );
}

/// Checks the recorder's answers to the methods the suite compares no answer of: each is its own text, or its call is logged.
#[test]
fn every_answer_not_compared_holds_the_recorders_values() {
    let held = wcontainers_direct3d_12_conformance::drives::NotCompared {
        answers: &[
        (wcontainers_direct3d_12::names::ID3D12_RESOURCE_MAP, "Ok(an object)"),],
        logged: &[
        wcontainers_direct3d_12::names::ID3D12_RESOURCE_UNMAP,],
        unmade: &[
        wcontainers_direct3d_common::names::ID3D_BLOB_GET_BUFFER_POINTER,
        wcontainers_direct3d_common::names::ID3D_DESTRUCTION_NOTIFIER_REGISTER_DESTRUCTION_CALLBACK,],
    };
    assert_eq!(
        wcontainers_direct3d_12_conformance::drives::answers_not_compared(
            &wcontainers_direct3d_12_conformance::suite(),
            || wcontainers_direct3d_12_recorder::Recorder,
            LOGS,
            held
        ),
        Vec::<String>::new()
    );
}
