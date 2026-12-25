//! The tests every implementation of wcontainers-processor runs, written against its traits alone.

use std::hint;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock, RwLockReadGuard, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use rustix::time::{ClockId, clock_gettime};
use wcontainers_infallible_clone::InfallibleClone;
use wcontainers_infallible_closure::InfallibleClosure;
use wcontainers_logical_core::LogicalCore;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_processor::Processor;

/// How long a core has nothing to do before it is woken: long for a core and short for a test.
const PAUSE_BEFORE_WAKE: Duration = Duration::from_millis(u8::MAX as u64);

/// More processor time than a process uses in that pause while all its cores sleep, and less than one uses that looks for wakes again and again.
const MOST_PROCESSOR_TIME: Duration = Duration::from_micros(u8::MAX as u64);

/// How often a park may return in that pause although nothing woke the core.
///
/// A core that only naps returns more often than this, or sleeps so long after a wake that the many wakes take longer than the longest wait.
const MOST_RETURNS_FOR_NOTHING: u32 = u8::BITS;

/// How often a core is woken while it falls asleep.
const WAKES: u32 = u16::MAX as u32;

/// The longest pause before such a wake, in turns of a loop: longer than a core takes to fall asleep.
const LONGEST_PAUSE_IN_SPINS: u32 = u8::MAX as u32;

/// The pause of the core before it falls asleep, without which it sleeps before any wake can reach it.
const PAUSE_OF_CORE_IN_SPINS: u32 = LONGEST_PAUSE_IN_SPINS.midpoint(u32::MIN);

/// The shortest of the sleeps after which a wake is timed; the others are longer by equal steps, up to twice as long.
///
/// A core that no wake reaches, and that looks for one by itself less and less often, is late after most of them.
const SHORTEST_TIMED_SLEEP: Duration = Duration::from_millis(u64::BITS as u64);

/// How many sleeps of different lengths are timed.
const TIMED_SLEEPS: u32 = u8::BITS;

/// How late a wake may be, which is far more than an idle machine needs to start a thread.
const MOST_LATENESS: Duration = Duration::from_millis((u16::BITS / u8::BITS) as u64);

/// How often each sleep is timed: at most half of the wakes may be late, because another program had the processor.
const WAKES_OF_ONE_LENGTH: usize = u8::BITS as usize;

/// Longer than every wake together takes, so a core that has not answered by then sleeps for ever.
const LONGEST_WAIT: Duration = Duration::from_secs((u8::MAX / u8::BITS as u8) as u64);

/// Written by the checks that measure the processor time of the whole process, and read by the others, which use some.
static PROCESSOR_TIME: RwLock<()> = RwLock::new(());

/// Keeps the checks that measure processor time from running until the guard is dropped.
fn use_processor_time() -> RwLockReadGuard<'static, ()> {
    // A check that failed leaves nothing behind that another one reads.
    PROCESSOR_TIME.read().unwrap_or_else(PoisonError::into_inner)
}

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
    let _others = use_processor_time();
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
    let _others = use_processor_time();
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
    let _others = use_processor_time();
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

/// Runs the work on the core and on a thread of its own, and fails when the work has not ended after the longest wait.
fn run_on_core<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    Core: LogicalCore<Memory, MemoryCapabilities> + Send + 'static,
    Output: Send + 'static,
>(
    mut core: Core,
    work: impl FnOnce(&mut Core) -> Output + Send + 'static,
) -> Output {
    let (sender, receiver) = mpsc::channel();
    // A core that sleeps for ever keeps its thread, so nothing joins the thread.
    thread::spawn(move || {
        let ran = core.run((), Unverified(|(core, ()): (&mut Core, ())| work(core)));
        // The receiver is gone only when the test has failed already.
        let _ = sender.send(ran.ok());
    });
    receiver
        .recv_timeout(LONGEST_WAIT)
        .expect("the core sleeps although its waker was woken")
        .expect("the work could not be run on the core")
}

/// Checks that a wake before the park, with no wake after it, makes the park of each core return.
pub fn keeps_a_wake_before_the_park<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    Cores: Processor<Memory, MemoryCapabilities, Core: 'static>,
>(
    cores: Cores,
) {
    let _others = use_processor_time();
    let Ok(cores) = cores.into_cores() else {
        panic!("the cores could not be handed out");
    };
    for core in cores {
        run_on_core(core, |core| {
            let waker = core.waker().clone();
            thread::spawn(move || waker.wake()).join().unwrap();
            core.park();
        });
    }
}

/// Checks a wake at every step of the park of each core, by pauses of different lengths before each of many wakes.
pub fn keeps_each_wake_while_it_falls_asleep<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    Cores: Processor<Memory, MemoryCapabilities, Core: 'static>,
>(
    cores: Cores,
) {
    let _others = use_processor_time();
    let Ok(cores) = cores.into_cores() else {
        panic!("the cores could not be handed out");
    };
    for core in cores {
        let waker = core.waker().clone();
        let sent = Arc::new(AtomicU32::new(u32::MIN));
        let received = Arc::new(AtomicU32::new(u32::MIN));
        let (sending, receiving) = (sent.clone(), received.clone());
        thread::spawn(move || {
            for wake in 1..=WAKES {
                // A pause of another length each time, so that the wakes come at every step of the park.
                for _ in 0..wake % LONGEST_PAUSE_IN_SPINS {
                    hint::spin_loop();
                }
                sending.store(wake, Ordering::SeqCst);
                waker.wake_by_ref();
                let woken_at = Instant::now();
                while receiving.load(Ordering::SeqCst) < wake {
                    if woken_at.elapsed() > LONGEST_WAIT {
                        // The core sleeps for ever, and the check has failed.
                        return;
                    }
                    hint::spin_loop();
                }
            }
        });
        run_on_core(core, move |core| {
            for wake in 1..=WAKES {
                while sent.load(Ordering::SeqCst) < wake {
                    for _ in 0..PAUSE_OF_CORE_IN_SPINS {
                        hint::spin_loop();
                    }
                    core.park();
                }
                received.store(wake, Ordering::SeqCst);
            }
        });
    }
}

/// One core's use of the processor and its early returns in a pause that a wake ended.
struct Pause {
    /// The processor time of every thread of the process, so that no thread can look for the core's wakes unseen.
    processor_time: Duration,
    /// How often the park returned before the wake.
    returns_for_nothing: u32,
}

/// Has each core park through a pause, with nothing to do until a wake ends it.
fn measure_pauses<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(
    cores: impl Processor<Memory, MemoryCapabilities, Core: 'static>,
) -> impl Iterator<Item = Pause> {
    let Ok(cores) = cores.into_cores() else {
        panic!("the cores could not be handed out");
    };
    cores.into_iter().map(|core| {
        let waker = core.waker().clone();
        let is_woken = Arc::new(AtomicBool::new(false));
        let wakes = is_woken.clone();
        run_on_core(core, move |core| {
            let waking = thread::spawn(move || {
                thread::sleep(PAUSE_BEFORE_WAKE);
                wakes.store(true, Ordering::SeqCst);
                waker.wake();
            });
            let began = processor_time_of_this_process();
            let mut returns_for_nothing = u32::MIN;
            loop {
                core.park();
                if is_woken.load(Ordering::SeqCst) {
                    break;
                }
                returns_for_nothing += 1;
            }
            let ended = processor_time_of_this_process();
            waking.join().unwrap();
            Pause {
                processor_time: ended - began,
                returns_for_nothing,
            }
        })
    })
}

/// Checks that a process whose cores have nothing to do uses no processor, for which this suite needs a process of its own.
pub fn uses_no_processor_time_while_it_sleeps<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    Cores: Processor<Memory, MemoryCapabilities, Core: 'static>,
>(
    cores: Cores,
) {
    let _alone = PROCESSOR_TIME.write().unwrap_or_else(PoisonError::into_inner);
    for Pause { processor_time, .. } in measure_pauses(cores) {
        assert!(
            processor_time <= MOST_PROCESSOR_TIME,
            "the process used {processor_time:?} of its processors in a pause of {PAUSE_BEFORE_WAKE:?}"
        );
    }
}

/// Checks that the park of each core lasts until a wake, but for a few early returns.
pub fn parks_until_it_is_woken<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    Cores: Processor<Memory, MemoryCapabilities, Core: 'static>,
>(
    cores: Cores,
) {
    let _others = use_processor_time();
    for Pause {
        returns_for_nothing,
        ..
    } in measure_pauses(cores)
    {
        assert!(
            returns_for_nothing <= MOST_RETURNS_FOR_NOTHING,
            "the park returned {returns_for_nothing} times in a pause of {PAUSE_BEFORE_WAKE:?} although nothing woke the core"
        );
    }
}

/// Measures how late a wake ends a sleep of the core of this length.
fn measure_lateness<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
>(
    core: &impl LogicalCore<Memory, MemoryCapabilities>,
    sleep: Duration,
) -> Duration {
    let waker = core.waker().clone();
    let woken_at = Arc::new(Mutex::new(None::<Instant>));
    let wakes = woken_at.clone();
    let waking = thread::spawn(move || {
        thread::sleep(sleep);
        *wakes.lock().unwrap() = Some(Instant::now());
        waker.wake();
    });
    let lateness = loop {
        core.park();
        if let Some(woken_at) = *woken_at.lock().unwrap() {
            break woken_at.elapsed();
        }
    };
    waking.join().unwrap();
    lateness
}

/// Checks that a wake ends the sleep of each core at once, after sleeps of 64 to 120 milliseconds.
pub fn wakes_up_at_once<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    Cores: Processor<Memory, MemoryCapabilities, Core: 'static>,
>(
    cores: Cores,
) {
    let _others = use_processor_time();
    let Ok(cores) = cores.into_cores() else {
        panic!("the cores could not be handed out");
    };
    for core in cores {
        let late = run_on_core(core, |core| {
            (0..TIMED_SLEEPS)
                .map(|step| SHORTEST_TIMED_SLEEP + SHORTEST_TIMED_SLEEP * step / TIMED_SLEEPS)
                .find(|sleep| {
                    let late = (0..WAKES_OF_ONE_LENGTH)
                        .filter(|_| measure_lateness(core, *sleep) > MOST_LATENESS)
                        .count();
                    late > WAKES_OF_ONE_LENGTH / 2
                })
        });
        assert!(
            late.is_none(),
            "most wakes after a sleep of {late:?} were later than {MOST_LATENESS:?}"
        );
    }
}

/// Checks that a waker reaches its own core while every core sleeps, for which a processor with more than one core is needed.
pub fn wakes_its_own_core<
    Memory: wcontainers_memory::Memory,
    MemoryCapabilities: MemoryCapabilityTable<Memory>,
    Cores: Processor<Memory, MemoryCapabilities, Core: 'static>,
>(
    cores: Cores,
) {
    let _others = use_processor_time();
    let Ok(cores) = cores.into_cores() else {
        panic!("the cores could not be handed out");
    };
    let (sender, receiver) = mpsc::channel();
    let sleeping: Vec<_> = cores
        .into_iter()
        .map(|mut core| {
            let (waker, core_index) = (core.waker().clone(), core.core_index());
            let is_woken = Arc::new(AtomicBool::new(false));
            let (seen, sender) = (is_woken.clone(), sender.clone());
            // A core that sleeps for ever keeps its thread, so nothing joins the thread.
            thread::spawn(move || {
                let _ = core.run(
                    (),
                    Unverified(|(core, ()): (&mut Cores::Core, ())| {
                        while !seen.load(Ordering::SeqCst) {
                            core.park();
                        }
                    }),
                );
                // The receiver is gone only when the check has failed already.
                let _ = sender.send(core_index);
            });
            // The cores fall asleep one after the other.
            thread::sleep(PAUSE_BEFORE_WAKE / u8::BITS);
            (core_index, is_woken, waker)
        })
        .collect();
    // The core that fell asleep last is woken first.
    for (core_index, is_woken, waker) in sleeping.into_iter().rev() {
        is_woken.store(true, Ordering::SeqCst);
        waker.wake();
        let woken = receiver
            .recv_timeout(LONGEST_WAIT)
            .expect("the core sleeps although its waker was woken");
        assert!(woken == core_index);
    }
}

fn processor_time_of_this_process() -> Duration {
    Duration::try_from(clock_gettime(ClockId::ProcessCPUTime))
        .expect("a process's processor time is never negative")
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

        #[test]
        fn keeps_a_wake_before_the_park() {
            $crate::keeps_a_wake_before_the_park($value);
        }

        #[test]
        fn keeps_each_wake_while_it_falls_asleep() {
            $crate::keeps_each_wake_while_it_falls_asleep($value);
        }

        #[test]
        fn uses_no_processor_time_while_it_sleeps() {
            $crate::uses_no_processor_time_while_it_sleeps($value);
        }

        #[test]
        fn parks_until_it_is_woken() {
            $crate::parks_until_it_is_woken($value);
        }

        #[test]
        fn wakes_up_at_once() {
            $crate::wakes_up_at_once($value);
        }

        #[test]
        fn wakes_its_own_core() {
            $crate::wakes_its_own_core($value);
        }
    };
}
