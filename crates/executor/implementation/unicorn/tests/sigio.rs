//! I/O signals for pipes and terminals compared with real ARM64 Linux.

use std::path::Path;

use wcontainers_executor_unicorn::assert_same_output;

#[test]
fn io_signals_match_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "sigio", &[]);
}

/// A pseudo-terminal master given FIOASYNC with no owner named, signalled by a write to its slave.
#[test]
fn terminal_signals_without_an_owner_match_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "ptyasync", &[]);
}

/// What an I/O signal carries and when it comes match the reference.
///
/// None once O_ASYNC is cleared or the owner is 0; SI_SIGIO for a chosen signal with codes of its
/// own; the band of each poll code.
#[test]
fn io_signal_codes_and_bands_match_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "iosignals", &[]);
}

/// Who a file owner's signal reaches matches the reference.
///
/// By the users of who named the owner against the target's, and for a group owner only its
/// members.
#[test]
fn who_an_owners_signal_reaches_matches_reference() {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join("guest");
    assert_same_output(&out, "ownersignals", &[]);
}
