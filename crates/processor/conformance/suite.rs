//! The tests every implementation of wcontainers-processor runs, written against its traits alone.

use std::sync::Mutex;
use std::thread;

use wcontainers_infallible_closure::InfallibleClosure;
use wcontainers_logical_core::LogicalCore;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_processor::Processor;

/// A closure of this suite, which is not verified.
struct Unverified<Closure>(Closure);

impl<Arguments, Output, Closure: FnOnce(Arguments) -> Output> InfallibleClosure<Arguments>
    for Unverified<Closure>
{
    type Output = Output;

    fn call(self, arguments: Arguments) -> Output {
        self.0(arguments)
    }
}

/// Checks that the machine hands out at least one core and that no two cores have the same number.
pub fn hands_out_each_core_with_its_own_number<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    Cores: Processor<Memory, MemoryCapabilities>,
>(
    cores: Cores,
) {
    let Ok(cores) = cores.into_cores() else {
        panic!("the cores could not be handed out");
    };
    assert!(!cores.is_empty());
    for (position, core) in cores.iter().enumerate() {
        assert!(
            !cores[..position]
                .iter()
                .any(|other| other.core_index() == core.core_index())
        );
    }
}

/// Checks that the work runs on the calling thread and that what it returned is returned.
pub fn runs_the_work_on_the_calling_thread<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    Cores: Processor<Memory, MemoryCapabilities>,
>(
    cores: Cores,
) {
    let Ok(cores) = cores.into_cores() else {
        panic!("the cores could not be handed out");
    };
    for mut core in cores {
        let caller = thread::current().id();
        let Ok(worker) = core.run(
            (),
            Unverified(|_: (&mut Cores::Core, ())| thread::current().id()),
        ) else {
            panic!("the thread could not be held on the core");
        };
        assert!(worker == caller);
    }
}

/// Checks that the work runs once for each core, each run on a thread of its own with that core's kind, and that what each run returned is returned.
pub fn runs_the_work_once_for_each_core<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    Cores: Processor<Memory, MemoryCapabilities>,
>(
    cores: Cores,
) {
    let Ok(cores) = cores.into_cores() else {
        panic!("the cores could not be handed out");
    };
    let count = cores.len();
    let started = Mutex::new(Vec::new());
    let returned: Vec<_> = thread::scope(|scope| {
        let runs: Vec<_> = cores
            .into_iter()
            .map(|mut core| {
                let started = &started;
                scope.spawn(move || {
                    let kind = core.kind();
                    core.run(
                        (),
                        Unverified(|(core, ()): (&mut Cores::Core, ())| {
                            let thread = thread::current().id();
                            started.lock().unwrap().push(thread);
                            (core.kind() == kind, thread)
                        }),
                    )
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
    assert!(returned.len() == count && started.len() == count);
    for (position, (same_kind, thread)) in returned.iter().enumerate() {
        assert!(*same_kind);
        assert!(*thread != thread::current().id());
        assert!(started.contains(thread));
        assert!(
            !returned[..position]
                .iter()
                .any(|(_, other)| other == thread)
        );
    }
}

/// Runs each suite function above as its own test on a value made anew for every test.
///
/// List every suite function here, in the order above, and nothing else.
#[macro_export]
macro_rules! tests {
    ($value:expr) => {
        #[test]
        fn hands_out_each_core_with_its_own_number() {
            $crate::hands_out_each_core_with_its_own_number($value);
        }

        #[test]
        fn runs_the_work_on_the_calling_thread() {
            $crate::runs_the_work_on_the_calling_thread($value);
        }

        #[test]
        fn runs_the_work_once_for_each_core() {
            $crate::runs_the_work_once_for_each_core($value);
        }
    };
}
