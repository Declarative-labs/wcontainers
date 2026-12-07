//! The tests every implementation of wcontainers-linux-cpu-affinity runs, written against its trait alone.

use std::thread;

use wcontainers_linux_cpu_affinity::LinuxCpuAffinity;

/// Checks that some CPU is online, that no CPU is listed twice, and that the calling thread runs on a listed one.
pub fn lists_each_online_cpu_once<Affinity: LinuxCpuAffinity>(affinity: Affinity) {
    let Ok(online) = affinity.online_cpus() else {
        panic!("the online CPUs could not be listed");
    };
    assert!(!online.is_empty(), "no CPU is online");
    for (position, (cpu, _)) in online.iter().enumerate() {
        assert!(
            online[..position].iter().all(|(earlier, _)| earlier != cpu),
            "CPU {cpu} is listed twice"
        );
    }
    let current = affinity.current_cpu();
    assert!(
        online.iter().any(|(cpu, _)| *cpu == current),
        "the thread runs on CPU {current}, which is not listed"
    );
}

/// Checks that a thread held on one CPU runs on it and reads that CPU back as its own, for the first and the last online CPU, and that its CPUs come back.
pub fn holds_a_thread_on_one_cpu<Affinity: LinuxCpuAffinity>(affinity: Affinity) {
    let Ok(online) = affinity.online_cpus() else {
        panic!("the online CPUs could not be listed");
    };
    let (Some((first, _)), Some((last, _))) = (online.first(), online.last()) else {
        panic!("no CPU is online");
    };
    thread::scope(|scope| {
        scope
            .spawn(|| {
                let Ok(before) = affinity.thread_cpus() else {
                    panic!("the thread's CPUs could not be read");
                };
                for cpu in [*first, *last] {
                    let Ok(only) = affinity.cpu_set_of_one(cpu) else {
                        panic!("no set holds CPU {cpu}");
                    };
                    assert!(
                        affinity.set_thread_cpus(&only).is_ok(),
                        "CPU {cpu} was refused"
                    );
                    assert!(
                        affinity.thread_cpus().is_ok_and(|held| held == only),
                        "the thread's CPUs were not read back as CPU {cpu} alone"
                    );
                    for _ in u8::MIN..u8::MAX {
                        assert_eq!(affinity.current_cpu(), cpu, "the thread left CPU {cpu}");
                        thread::yield_now();
                    }
                }
                assert!(
                    affinity.set_thread_cpus(&before).is_ok(),
                    "the thread's CPUs were refused"
                );
                let Ok(after) = affinity.thread_cpus() else {
                    panic!("the thread's CPUs could not be read again");
                };
                assert!(after == before, "the thread's CPUs did not come back");
            })
            .join()
            .expect("the thread ended");
    });
}

/// Runs each suite function above as its own test on a value made anew for every test.
///
/// List every suite function here, in the order above, and nothing else.
#[macro_export]
macro_rules! tests {
    ($value:expr) => {
        #[test]
        fn lists_each_online_cpu_once() {
            $crate::lists_each_online_cpu_once($value);
        }

        #[test]
        fn holds_a_thread_on_one_cpu() {
            $crate::holds_a_thread_on_one_cpu($value);
        }
    };
}
