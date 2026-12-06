//! The tests every implementation of wcontainers-processor runs, written against its traits alone.

use std::sync::Mutex;
use std::thread;

use wcontainers_logical_core::LogicalCore;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_processor::Processor;
use wcontainers_volatile_bytes::VolatileBytes;

/// Checks that the machine has at least one core and that listing again gives the same numbers and kinds.
pub fn lists_the_same_cores_again<
    MemoryView: VolatileBytes,
    MemoryCapabilities: MemoryCapabilityTable<MemoryView>,
    Cores: Processor<MemoryView, MemoryCapabilities>,
>(
    cores: Cores,
) {
    let (Ok(first), Ok(second)) = (cores.list_cores(), cores.list_cores()) else {
        panic!("the cores could not be listed");
    };
    assert!(!first.is_empty() && first.len() == second.len());
    for (core, core_again) in first.iter().zip(&second) {
        assert!(core == core_again);
    }
}

/// Checks that the work runs on the calling thread and that what it returned is returned.
pub fn runs_the_work_on_the_calling_thread<
    MemoryView: VolatileBytes,
    MemoryCapabilities: MemoryCapabilityTable<MemoryView>,
    Cores: Processor<MemoryView, MemoryCapabilities>,
>(
    cores: Cores,
) {
    let Ok(listed) = cores.list_cores() else {
        panic!("the cores could not be listed");
    };
    for (number, _) in &listed {
        let caller = thread::current().id();
        let Ok(worker) = cores.run_on_core(*number, |_| thread::current().id()) else {
            panic!("the thread could not be held on the core");
        };
        assert!(worker == caller);
    }
}

/// Checks that the work runs once for each listed core, each run on a thread of its own with that core's kind, and that what each run returned is returned.
pub fn runs_the_work_once_for_each_listed_core<
    MemoryView: VolatileBytes,
    MemoryCapabilities: MemoryCapabilityTable<MemoryView>,
    Cores: Processor<MemoryView, MemoryCapabilities>,
>(
    cores: Cores,
) {
    let Ok(listed) = cores.list_cores() else {
        panic!("the cores could not be listed");
    };
    let started = Mutex::new(Vec::new());
    let returned: Vec<_> = thread::scope(|scope| {
        let runs: Vec<_> = listed
            .iter()
            .map(|(number, _)| {
                scope.spawn(|| {
                    cores.run_on_core(*number, |core| {
                        let thread = thread::current().id();
                        started.lock().unwrap().push(thread);
                        (core.kind(), thread)
                    })
                })
            })
            .collect();
        runs.into_iter()
            .map(|run| {
                let Ok(Ok(returned)) = run.join() else {
                    panic!("the work could not be run on the core");
                };
                returned
            })
            .collect()
    });
    let started = started.into_inner().unwrap();
    assert!(returned.len() == listed.len() && started.len() == listed.len());
    for (position, ((kind, thread), listed_core)) in returned.iter().zip(&listed).enumerate() {
        assert!(*kind == listed_core.1);
        assert!(*thread != thread::current().id());
        assert!(started.contains(thread));
        assert!(
            !returned[..position]
                .iter()
                .any(|(_, other)| other == thread)
        );
    }
}

/// Checks that no number is listed twice and that the work is lent the core with the number it asked for.
pub fn lends_each_listed_core_under_its_number<
    MemoryView: VolatileBytes,
    MemoryCapabilities: MemoryCapabilityTable<MemoryView>,
    Cores: Processor<MemoryView, MemoryCapabilities>,
>(
    cores: Cores,
) {
    let Ok(listed) = cores.list_cores() else {
        panic!("the cores could not be listed");
    };
    for (position, (number, _)) in listed.iter().enumerate() {
        assert!(
            listed[..position]
                .iter()
                .all(|(earlier, _)| earlier != number),
            "{number} is listed twice"
        );
        let Ok(lent) = cores.run_on_core(*number, |core| core.core_index()) else {
            panic!("the work could not be run on core {number}");
        };
        assert_eq!(lent, *number);
    }
}

/// Runs each suite function above as its own test on a value made anew for every test.
///
/// List every suite function here, in the order above, and nothing else.
#[macro_export]
macro_rules! tests {
    ($value:expr) => {
        #[test]
        fn lists_the_same_cores_again() {
            $crate::lists_the_same_cores_again($value);
        }

        #[test]
        fn runs_the_work_on_the_calling_thread() {
            $crate::runs_the_work_on_the_calling_thread($value);
        }

        #[test]
        fn runs_the_work_once_for_each_listed_core() {
            $crate::runs_the_work_once_for_each_listed_core($value);
        }

        #[test]
        fn lends_each_listed_core_under_its_number() {
            $crate::lends_each_listed_core_under_its_number($value);
        }
    };
}
