//! What the screen and its contexts share beside the back end: the driver's name, its locks, and the
//! slow paths the device took.

use std::sync::{Mutex, MutexGuard, PoisonError};

use wcontainers_gpu::{Gpu, slow::SLOW_PATH_REASONS, slow::SLOW_PATHS};

/// The driver's name, as `GALLIUM_DRIVER` chooses it and OpenGL's renderer string starts.
pub const DRIVER_NAME: &core::ffi::CStr = c"wcontainers";

/// One of the screen's locks. A guest call refused while holding it (`guest::guest_call`) leaves
/// it poisoned; what it guards is whole between the back end's calls, where refusals are made.
pub fn whole<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Warns once of each slow path the first time it is taken, on the process's error output.
pub(crate) fn warn_slow_paths<B: Gpu>(backend: &mut B) {
    for path in backend.take_slow_path_warnings() {
        eprintln!(
            "{}: slow path: {}",
            DRIVER_NAME.to_string_lossy(),
            SLOW_PATH_REASONS[path as usize]
        );
    }
}

/// Every slow path the screen's device took, with how many times, for the end of its life.
pub(crate) fn slow_path_counts<B: Gpu>(backend: &mut B) -> Vec<(&'static str, u64)> {
    let paths = backend.slow_paths();
    SLOW_PATHS
        .iter()
        .map(|&path| {
            (
                SLOW_PATH_REASONS[path as usize],
                paths.counts[path as usize],
            )
        })
        .filter(|&(_, count)| count > 0)
        .collect()
}

#[cfg(test)]
mod tests {
    use wcontainers_gpu::{Gpu, StandaloneGpu, slow::SlowPath};
    use wcontainers_gpu_recording::{Recorder, RecorderConfig};

    use super::*;

    #[test]
    fn each_slow_path_taken_is_warned_once_and_counted_every_time() {
        const FANS: u64 = 2;
        let mut backend =
            <Recorder as StandaloneGpu>::new(RecorderConfig { caps: None }).expect("a recorder");
        assert!(slow_path_counts(&mut backend).is_empty());
        for _ in 0..FANS {
            backend.record_slow_path(SlowPath::FanConverted);
        }
        backend.record_slow_path(SlowPath::PointsAsQuads);
        backend.record_slow_path(SlowPath::ReadBackWait);
        assert_eq!(
            backend.take_slow_path_warnings(),
            [
                SlowPath::FanConverted,
                SlowPath::PointsAsQuads,
                SlowPath::ReadBackWait
            ]
        );
        assert!(backend.take_slow_path_warnings().is_empty());
        assert_eq!(
            slow_path_counts(&mut backend),
            [
                (SLOW_PATH_REASONS[SlowPath::FanConverted as usize], FANS),
                (SLOW_PATH_REASONS[SlowPath::ReadBackWait as usize], 1),
                (SLOW_PATH_REASONS[SlowPath::PointsAsQuads as usize], 1)
            ]
        );
    }
}
