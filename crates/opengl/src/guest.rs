//! Refusals and the guest calls they end: each of Gallium's calls into the driver runs as one guest
//! call, which a refusal or a failure inside it ends alone, never the process.

use std::collections::BTreeSet;
use std::panic::AssertUnwindSafe;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::pipe::{PIPE_GUILTY_CONTEXT_RESET, PIPE_NO_RESET, PIPE_UNKNOWN_CONTEXT_RESET};
use crate::screen::DRIVER_NAME;

/// What a refusal unwinds with to the guest call it ends ([`guest_call`]), its reason already
/// warned of.
struct Refused;

/// What a call unwinds with once the device is lost, which is no fault of its context's.
struct Lost;

/// Refuses what the driver does not take yet: warns with the reason and ends the guest call it is
/// part of ([`guest_call`]), never a call that quietly ignores it.
pub fn refuse(what: impl std::fmt::Display) -> ! {
    eprintln!("{}: refused: {what}", DRIVER_NAME.to_string_lossy());
    std::panic::resume_unwind(Box::new(Refused))
}

/// Refuses a call once the device is lost: the loss belongs to the work that made it, and every later
/// call of any context would fail.
pub fn lost(reason: impl std::fmt::Debug) -> ! {
    DEVICE_LOST.store(true, Ordering::Relaxed);
    eprintln!(
        "{}: refused: the device was lost: {reason:?}",
        DRIVER_NAME.to_string_lossy()
    );
    std::panic::resume_unwind(Box::new(Lost))
}

/// A refusal as an error, for the draw or call that refuses with it ([`refuse`]).
pub fn refused<T>(why: std::fmt::Arguments<'_>) -> Result<T, String> {
    Err(why.to_string())
}

/// The contexts, by key, one of whose calls was refused or failed: each reports itself reset by
/// its own fault until destroyed ([`reset_status`]).
static GUILTY: Mutex<BTreeSet<usize>> = Mutex::new(BTreeSet::new());

/// The back end's device was lost: every context reports a reset from then on.
static DEVICE_LOST: AtomicBool = AtomicBool::new(false);

fn guilty() -> MutexGuard<'static, BTreeSet<usize>> {
    // The set is whole between its own calls, which take no other lock.
    GUILTY.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Runs one of Gallium's calls into the driver: a refusal or a failure inside it ends that call
/// alone, which answers `dropped`. No guest call ends the process. Whether it was the call's own
/// fault that it ended.
fn contained<T>(dropped: T, call: impl FnOnce() -> T) -> (T, bool) {
    match std::panic::catch_unwind(AssertUnwindSafe(call)) {
        Ok(done) => (done, false),
        Err(failure) => {
            let lost = failure.is::<Lost>();
            if !lost && !failure.is::<Refused>() {
                // The panic's own message was printed by the process's hook.
                eprintln!(
                    "{}: refused: a call that failed",
                    DRIVER_NAME.to_string_lossy()
                );
            }
            (dropped, !lost)
        }
    }
}

/// Runs one of the screen's calls, which name no context ([`contained`]).
pub fn screen_call<T>(dropped: T, call: impl FnOnce() -> T) -> T {
    contained(dropped, call).0
}

/// Runs one of the calls of the context keyed `context` ([`contained`]), which reports itself reset
/// by its own fault where the call failed, as a device reset ends the work that caused it.
pub fn guest_call<T>(context: usize, dropped: T, call: impl FnOnce() -> T) -> T {
    let (answer, failed) = contained(dropped, call);
    if failed {
        guilty().insert(context);
    }
    answer
}

/// Gallium's reset status of the context keyed `context`: one of whose calls was refused was reset
/// by its own fault, and every other one by an unknown cause once the device is lost (st/mesa then
/// loses a context made to be told).
pub fn reset_status(context: usize) -> u32 {
    let guilty = guilty().contains(&context);
    reset_of(guilty, DEVICE_LOST.load(Ordering::Relaxed))
}

/// The status of a context, `guilty` or not, of a device `lost` or not.
fn reset_of(guilty: bool, lost: bool) -> u32 {
    match (guilty, lost) {
        (true, _) => PIPE_GUILTY_CONTEXT_RESET,
        (false, true) => PIPE_UNKNOWN_CONTEXT_RESET,
        (false, false) => PIPE_NO_RESET,
    }
}

/// Forgets a destroyed context's reset, so that one made with its key starts afresh.
pub fn forget_reset(context: usize) {
    guilty().remove(&context);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A key no other test uses.
    const CONTEXT: usize = 0x5eed;

    /// A refused or a failed call answers what it drops and its context is at fault until it is forgotten, and goes on; one ended
    /// by the device's loss is no fault of its context's.
    #[test]
    fn a_call_that_ends_early_answers_and_tells_whose_fault_it_was() {
        let innocent = || reset_status(CONTEXT) != PIPE_GUILTY_CONTEXT_RESET;
        assert!(innocent());
        assert!(guest_call(CONTEXT, false, || true));
        assert!(innocent());
        for call in [
            || -> u32 { refuse(format_args!("a test's refusal")) },
            || -> u32 { panic!("a test's failure") },
        ] {
            assert_eq!(guest_call(CONTEXT, 7, call), 7);
            assert_eq!(reset_status(CONTEXT), PIPE_GUILTY_CONTEXT_RESET);
            assert_eq!(guest_call(CONTEXT, 7, || 8), 8);
            forget_reset(CONTEXT);
            assert!(innocent());
        }
        let done = guest_call(CONTEXT, 7, || -> u32 {
            std::panic::resume_unwind(Box::new(Lost))
        });
        assert_eq!(done, 7);
        assert!(innocent());
        let guilty_ones = guilty().len();
        assert_eq!(screen_call(7, || -> u32 { panic!("a test's failure") }), 7);
        assert_eq!(screen_call(7, || 8), 8);
        assert!(guilty().len() <= guilty_ones, "a call of no context's");
    }

    /// A context at fault is told so whether the device is lost or not; any other is told of the loss alone.
    #[test]
    fn a_context_is_told_of_its_own_fault_before_the_devices_loss() {
        let told = [(false, false), (false, true), (true, false), (true, true)];
        assert_eq!(
            told.map(|(guilty, lost)| reset_of(guilty, lost)),
            [
                PIPE_NO_RESET,
                PIPE_UNKNOWN_CONTEXT_RESET,
                PIPE_GUILTY_CONTEXT_RESET,
                PIPE_GUILTY_CONTEXT_RESET
            ]
        );
    }

    #[test]
    fn a_lock_held_by_a_refused_call_is_taken_again() {
        let lock = Mutex::new(Vec::<u32>::new());
        screen_call((), || {
            let mut held = crate::screen::whole(&lock);
            held.push(1);
            refuse(format_args!("a test's refusal while holding a lock"))
        });
        assert!(lock.is_poisoned());
        assert_eq!(*crate::screen::whole(&lock), [1]);
    }
}
