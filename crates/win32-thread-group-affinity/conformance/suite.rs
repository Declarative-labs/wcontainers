//! The tests every implementation of wcontainers-win32-thread-group-affinity runs, written against its trait alone.

use std::thread;

use wcontainers_win32_thread_group_affinity::Win32ThreadGroupAffinity;

/// Checks that some processor is active, that no processor is listed twice, and that the calling thread runs on a listed one.
pub fn lists_each_active_processor_once<Affinity: Win32ThreadGroupAffinity>(affinity: Affinity) {
    let Ok(active) = affinity.active_processors() else {
        panic!("the active processors could not be listed");
    };
    assert!(!active.is_empty(), "no processor is active");
    for (position, (group, number, _)) in active.iter().enumerate() {
        assert!(
            active[..position]
                .iter()
                .all(|(earlier_group, earlier, _)| (earlier_group, earlier) != (group, number)),
            "processor {number} of group {group} is listed twice"
        );
    }
    let (group, number) = affinity.current_processor();
    assert!(
        active
            .iter()
            .any(|(listed_group, listed, _)| (*listed_group, *listed) == (group, number)),
        "the thread runs on processor {number} of group {group}, which is not listed"
    );
}

/// Checks that a thread held on one processor runs on it and reads that processor back as its affinity, for the first and the last active processor, and that its affinity comes back.
pub fn holds_a_thread_on_one_processor<Affinity: Win32ThreadGroupAffinity>(affinity: Affinity) {
    let Ok(active) = affinity.active_processors() else {
        panic!("the active processors could not be listed");
    };
    let (Some(first), Some(last)) = (active.first(), active.last()) else {
        panic!("no processor is active");
    };
    thread::scope(|scope| {
        scope
            .spawn(|| {
                let Ok(before) = affinity.thread_group_affinity() else {
                    panic!("the thread's affinity could not be read");
                };
                for (group, number, _) in [*first, *last] {
                    let Ok(only) = affinity.group_affinity_of_one(group, number) else {
                        panic!("no affinity holds processor {number} of group {group}");
                    };
                    assert!(
                        affinity.set_thread_group_affinity(&only).is_ok(),
                        "processor {number} of group {group} was refused"
                    );
                    assert!(
                        affinity
                            .thread_group_affinity()
                            .is_ok_and(|held| held == only),
                        "the thread's affinity was not read back as processor {number} of group {group} alone"
                    );
                    for _ in u8::MIN..u8::MAX {
                        assert_eq!(
                            affinity.current_processor(),
                            (group, number),
                            "the thread left processor {number} of group {group}"
                        );
                        thread::yield_now();
                    }
                }
                assert!(
                    affinity.set_thread_group_affinity(&before).is_ok(),
                    "the thread's affinity was refused"
                );
                let Ok(after) = affinity.thread_group_affinity() else {
                    panic!("the thread's affinity could not be read again");
                };
                assert!(after == before, "the thread's affinity did not come back");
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
        fn lists_each_active_processor_once() {
            $crate::lists_each_active_processor_once($value);
        }

        #[test]
        fn holds_a_thread_on_one_processor() {
            $crate::holds_a_thread_on_one_processor($value);
        }
    };
}
