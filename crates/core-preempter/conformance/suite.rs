//! The tests every implementation of wcontainers-core-preempter runs, written against its trait only.
//!
//! No event of the logical core comes while they run.

use std::sync::{Mutex, MutexGuard, PoisonError, mpsc};
use std::time::{Duration, Instant};

use rustix::time::{ClockId, clock_gettime};

use wcontainers_core_preempter::CorePreempter;
use wcontainers_interrupter::InterruptRequestedCallback;

/// The shortest time that is measured; each other one is twice as long as the one before.
const SHORTEST_TIME: Duration = Duration::from_millis((u16::BITS / u8::BITS) as u64);

/// How many short times of different lengths are measured.
const LENGTHS: u32 = u8::BITS / 2;

/// How often each short time is measured: at most half of the interrupts may be late, because another program had the processor.
const MEASUREMENTS_OF_ONE_TIME: usize = u8::BITS as usize;

/// A time that is longer than the time slice of any scheduler, and how often it is measured.
const LONG_TIME: Duration = Duration::from_millis(u8::MAX as u64);

const MEASUREMENTS_OF_LONG_TIME: usize = (u16::BITS / u8::BITS) as usize;

/// More processor time than a source uses while it waits for the long time, and far less than one that looks at the clock all the time.
const MOST_PROCESSOR_TIME: Duration = Duration::from_millis((u8::MAX / u8::BITS as u8) as u64);

/// Locked by the check that runs, because the processor time of the whole process is that of every check.
static ONE_CHECK: Mutex<()> = Mutex::new(());

fn begin_check() -> MutexGuard<'static, ()> {
    ONE_CHECK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Returns the processor time that all threads of the process used so far.
fn processor_time_of_process() -> Duration {
    Duration::try_from(clock_gettime(ClockId::ProcessCPUTime)).unwrap()
}

/// How much later than twice its time an interrupt may be, by which a host that saves power may put it off.
const MOST_LATENESS: Duration = Duration::from_millis((u16::BITS / u8::BITS) as u64);

/// How long the suite waits for an interrupt that must not come: far longer than its time.
const PAUSE: Duration = Duration::from_millis(u8::MAX as u64);

/// Longer than every measured time, so an interrupt that has not come by then never comes.
const LONGEST_WAIT: Duration = Duration::from_secs((u8::MAX / u8::BITS as u8) as u64);

/// The callback of one interrupter, which tells the check when the interrupter was triggered.
struct TriggerReport {
    number: u64,
    triggered: mpsc::Sender<(u64, Instant)>,
}

impl InterruptRequestedCallback for TriggerReport {
    fn call(&self) {
        // The receiver is gone only when the check has failed already.
        let _ = self.triggered.send((self.number, Instant::now()));
    }
}

/// Makes an interrupter that tells the check when it is triggered.
fn make_interrupter<Interrupter: wcontainers_interrupter::Interrupter>(
    number: u64,
    triggered: mpsc::Sender<(u64, Instant)>,
) -> Interrupter {
    let Ok((interrupter, _)) = Interrupter::new(TriggerReport { number, triggered }) else {
        panic!("no memory is left for an interrupter");
    };
    interrupter
}

/// Checks that no interrupt comes much before its time, and that at least half of them come by about twice that time.
pub fn triggers_the_interrupter_after_the_time<Source: CorePreempter<Quantum = u64>>(
    mut source: Source,
) {
    let _one_check = begin_check();
    let (triggered, receiver) = mpsc::channel();
    let short = (0..LENGTHS).map(|step| (SHORTEST_TIME * (1 << step), MEASUREMENTS_OF_ONE_TIME));
    for (time, measurements) in short.chain([(LONG_TIME, MEASUREMENTS_OF_LONG_TIME)]) {
        let late = (0..measurements)
            .filter(|number| {
                let interrupter = make_interrupter(*number as u64, triggered.clone());
                let began = Instant::now();
                source.arm(interrupter, time.as_nanos() as u64);
                let (_, at) = receiver
                    .recv_timeout(LONGEST_WAIT)
                    .expect("the source never triggers the interrupter");
                let took = at.duration_since(began);
                assert!(
                    took >= time - time / u8::BITS,
                    "the interrupt came after {took:?} and not after {time:?}"
                );
                took > time * 2 + MOST_LATENESS
            })
            .count();
        assert!(
            late <= measurements / 2,
            "most interrupts after {time:?} came after more than twice that time and {MOST_LATENESS:?}"
        );
    }
}

/// Checks that the source triggers only the interrupter that it was given last, and that one once.
pub fn triggers_only_the_last_interrupter<Source: CorePreempter<Quantum = u64>>(
    mut source: Source,
) {
    let _one_check = begin_check();
    let (triggered, receiver) = mpsc::channel();
    let last = MEASUREMENTS_OF_ONE_TIME as u64 - 1;
    // Each one replaces the one before, whose time ends earlier.
    for number in 0..=last {
        let interrupter = make_interrupter(number, triggered.clone());
        let time = SHORTEST_TIME * (number as u32 + 1 + u8::BITS);
        source.arm(interrupter, time.as_nanos() as u64);
    }
    let (number, _) = receiver
        .recv_timeout(LONGEST_WAIT)
        .expect("the source never triggers the interrupter");
    assert!(
        number == last,
        "the source triggered an interrupter that was replaced"
    );
    assert!(
        receiver.recv_timeout(PAUSE).is_err(),
        "the source triggered more than the last interrupter"
    );
}

/// Checks that the source uses next to no processor time while it waits, on whichever thread of the process.
pub fn uses_no_processor_time_while_it_waits<Source: CorePreempter<Quantum = u64>>(
    mut source: Source,
) {
    let _one_check = begin_check();
    let (triggered, receiver) = mpsc::channel();
    let before = processor_time_of_process();
    let interrupter = make_interrupter(u64::MIN, triggered);
    source.arm(interrupter, LONG_TIME.as_nanos() as u64);
    receiver
        .recv_timeout(LONGEST_WAIT)
        .expect("the source never triggers the interrupter");
    let used = processor_time_of_process() - before;
    assert!(
        used <= MOST_PROCESSOR_TIME,
        "the process used {used:?} of processor time while the source waited for {LONG_TIME:?}"
    );
}

/// Runs each suite function above as its own test on a value made anew for every test.
///
/// List every suite function here, in the order above, and nothing else.
#[macro_export]
macro_rules! tests {
    ($value:expr) => {
        #[test]
        fn triggers_the_interrupter_after_the_time() {
            $crate::triggers_the_interrupter_after_the_time($value);
        }

        #[test]
        fn triggers_only_the_last_interrupter() {
            $crate::triggers_only_the_last_interrupter($value);
        }

        #[test]
        fn uses_no_processor_time_while_it_waits() {
            $crate::uses_no_processor_time_while_it_waits($value);
        }
    };
}
