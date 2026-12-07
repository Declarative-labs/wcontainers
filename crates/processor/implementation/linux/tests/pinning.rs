//! Checks that the Linux processor lists each CPU's identification, runs work on that CPU alone, and gives the CPUs back.
#![cfg(all(target_os = "linux", target_arch = "aarch64"))]

use std::sync::mpsc;
use std::thread;

use wcontainers_address_space::AddressSpace;
use wcontainers_address_space_software_memory_management_unit::counted::Counted;
use wcontainers_address_space_software_memory_management_unit::machine::SoftwareAddressSpace;
use wcontainers_address_space_software_memory_management_unit::platform::{
    StaticBytes, StaticMemoryOfMachine,
};
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
use wcontainers_capability_table::CapabilityTable;
use wcontainers_linux_cpu_affinity::LinuxCpuAffinity;
use wcontainers_linux_cpu_affinity_direct::DirectCpuAffinity;
use wcontainers_logical_core::LogicalCore;
use wcontainers_processor::Processor;
use wcontainers_processor_linux::{LinuxProcessor, RunOnCpuError};

/// The views the tests' machines make.
type View = Counted<StaticBytes>;

/// How many addresses the test's address space covers.
const SPACE_LENGTH: u64 = u16::MAX as u64 + 1;

/// Returns the online CPUs with their identification, as Linux reports them.
fn online() -> Vec<(u64, u64)> {
    DirectCpuAffinity
        .online_cpus()
        .expect("the online CPUs are listed")
}

/// Makes the processor of a machine with a core for each CPU listed, over fresh platform memory, with the machine's memory.
fn processor_of<Affinity: LinuxCpuAffinity>(
    affinity: Affinity,
    cpus: &[(u64, u64)],
) -> (LinuxProcessor<View, Affinity>, StaticMemoryOfMachine) {
    let (memory, registry) = StaticMemoryOfMachine::over_static_memory(cpus.len() as u64);
    let table = SoftwareMemoryCapabilityTable::new(&memory).expect("an empty table");
    (
        LinuxProcessor::new(affinity, cpus, registry, &table),
        memory,
    )
}

/// Reads the CPUs the thread may run on from /proc/thread-self/status, a source apart from the affinity calls.
///
/// https://man7.org/linux/man-pages/man5/proc_pid_status.5.html (`Cpus_allowed_list`)
fn cpus_in_thread_status() -> Vec<u64> {
    let status = std::fs::read_to_string("/proc/thread-self/status")
        .expect("the thread's status is readable");
    let list = status
        .lines()
        .find_map(|line| line.strip_prefix("Cpus_allowed_list:"))
        .expect("the status lists the allowed CPUs");
    let mut cpus = Vec::new();
    for range in list.trim().split(',') {
        let mut ends = range
            .split('-')
            .map(|end| end.parse::<u64>().expect("a CPU number"));
        let first = ends.next().expect("a first CPU");
        let last = ends.next().unwrap_or(first);
        cpus.extend(first..=last);
    }
    cpus
}

/// Lists the online CPUs in Linux's order, reversed, and the last and first alone, so a core's number is not its CPU's.
fn cpu_lists() -> [Vec<(u64, u64)>; 3] {
    let cpus = online();
    let reversed = cpus.iter().rev().copied().collect();
    let ends = vec![cpus[cpus.len() - 1], cpus[0]];
    [cpus, reversed, ends]
}

#[test]
fn lists_each_cpu_given_under_its_place_with_its_identification() {
    for cpus in cpu_lists() {
        let (processor, _) = processor_of(DirectCpuAffinity, &cpus);
        let listed = processor.list_cores().expect("the cores are listed");
        let expected: Vec<(u64, u64)> = (u64::MIN..)
            .zip(cpus.iter().map(|(_, identification)| *identification))
            .collect();
        assert_eq!(listed, expected);
    }
}

#[test]
fn runs_each_work_on_the_cpu_given_for_its_core_alone_and_gives_the_cpus_back() {
    for cpus in cpu_lists() {
        runs_each_work_on_its_cpu_alone(&cpus);
    }
}

/// Checks that the first, a middle and the last core of a processor made from `cpus` run their work on their CPU alone.
fn runs_each_work_on_its_cpu_alone(cpus: &[(u64, u64)]) {
    let (processor, _) = processor_of(DirectCpuAffinity, cpus);
    let before = DirectCpuAffinity
        .thread_cpus()
        .expect("the thread's CPUs are read");
    let last = cpus.len() as u64 - 1;
    for number in [u64::MIN, last / 2, last] {
        let ran = processor.run_on_core(number, (), |core, ()| {
            let mut seen = Vec::new();
            for _ in u8::MIN..u8::MAX {
                seen.push(DirectCpuAffinity.current_cpu());
                thread::yield_now();
            }
            (
                core.core_index(),
                core.kind(),
                seen,
                cpus_in_thread_status(),
            )
        });
        let Ok((index, kind, seen, allowed)) = ran else {
            panic!("the work could not run on core {number}");
        };
        let (cpu, identification) = cpus[number as usize];
        assert_eq!((index, kind), (number, identification));
        assert_eq!(
            allowed,
            vec![cpu],
            "core {number}'s work could run on other CPUs than CPU {cpu}"
        );
        assert!(
            seen.iter().all(|found| *found == cpu),
            "core {number}'s work left CPU {cpu}: {seen:?}"
        );
        assert!(
            DirectCpuAffinity
                .thread_cpus()
                .expect("the thread's CPUs are read")
                == before,
            "the thread's CPUs did not come back after core {number}'s work"
        );
    }
}

#[test]
fn a_core_keeps_what_its_work_joined() {
    let cpus = online();
    let (processor, memory) = processor_of(DirectCpuAffinity, &cpus);
    let mut table = SoftwareMemoryCapabilityTable::new(&memory).expect("an empty table");
    let mut space =
        SoftwareAddressSpace::new_of_length(&memory, SPACE_LENGTH).expect("a number is left");
    assert!(
        table
            .create(SPACE_LENGTH, space.as_capability().clone())
            .is_ok()
    );
    let last = cpus.len() as u64 - 1;
    let joined = processor.run_on_core(last, &mut space, |core, space| {
        core.set_memory_capabilities(&table, &mut [space])
    });
    assert!(joined.is_ok_and(|missing| missing.is_empty()));
    let later = processor.run_on_core(last, (), |core, ()| {
        core.set_memory_capabilities(&table, &mut [])
    });
    assert!(
        later.is_ok_and(|missing| missing.is_empty()),
        "core {last} forgot what it joined"
    );
}

/// Which call of Linux's a wrong host refuses.
#[derive(Clone, Copy, PartialEq)]
enum Refused {
    ReadingTheThreadsCpus,
    MakingTheSetOfOne,
    HoldingTheThread,
    GivingTheCpusBack,
}

/// Linux's own calls, with one of them refused.
struct RefusingAffinity {
    refused: Refused,
}

/// Linux's own calls, with every give-back of a thread's CPUs refused after the first.
struct RefusingLaterGiveBacks {
    given_back: std::sync::atomic::AtomicU64,
}

impl LinuxCpuAffinity for RefusingLaterGiveBacks {
    type CpuSet = <DirectCpuAffinity as LinuxCpuAffinity>::CpuSet;
    type ThreadCpusError = Refused;
    type SetThreadCpusError = Refused;
    type CpuSetOfOneError = Refused;
    type OnlineCpusError = Refused;

    fn thread_cpus(&self) -> Result<Self::CpuSet, Refused> {
        DirectCpuAffinity
            .thread_cpus()
            .map_err(|_| Refused::ReadingTheThreadsCpus)
    }

    fn set_thread_cpus(&self, cpus: &Self::CpuSet) -> Result<(), Refused> {
        if cpus.count() != 1
            && self
                .given_back
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
                > 0
        {
            return Err(Refused::GivingTheCpusBack);
        }
        DirectCpuAffinity
            .set_thread_cpus(cpus)
            .map_err(|_| Refused::HoldingTheThread)
    }

    fn cpu_set_of_one(&self, cpu: u64) -> Result<Self::CpuSet, Refused> {
        DirectCpuAffinity
            .cpu_set_of_one(cpu)
            .map_err(|_| Refused::MakingTheSetOfOne)
    }

    fn current_cpu(&self) -> u64 {
        DirectCpuAffinity.current_cpu()
    }

    fn online_cpus(&self) -> Result<Vec<(u64, u64)>, Refused> {
        DirectCpuAffinity
            .online_cpus()
            .map_err(|_| Refused::ReadingTheThreadsCpus)
    }
}

impl LinuxCpuAffinity for RefusingAffinity {
    type CpuSet = <DirectCpuAffinity as LinuxCpuAffinity>::CpuSet;
    type ThreadCpusError = Refused;
    type SetThreadCpusError = Refused;
    type CpuSetOfOneError = Refused;
    type OnlineCpusError = Refused;

    fn thread_cpus(&self) -> Result<Self::CpuSet, Refused> {
        if self.refused == Refused::ReadingTheThreadsCpus {
            return Err(self.refused);
        }
        DirectCpuAffinity.thread_cpus().map_err(|_| self.refused)
    }

    fn set_thread_cpus(&self, cpus: &Self::CpuSet) -> Result<(), Refused> {
        let holding = cpus.count() == 1;
        let refused = match self.refused {
            Refused::HoldingTheThread => holding,
            Refused::GivingTheCpusBack => !holding,
            _ => false,
        };
        if refused {
            return Err(self.refused);
        }
        DirectCpuAffinity
            .set_thread_cpus(cpus)
            .map_err(|_| self.refused)
    }

    fn cpu_set_of_one(&self, cpu: u64) -> Result<Self::CpuSet, Refused> {
        if self.refused == Refused::MakingTheSetOfOne {
            return Err(self.refused);
        }
        DirectCpuAffinity
            .cpu_set_of_one(cpu)
            .map_err(|_| self.refused)
    }

    fn current_cpu(&self) -> u64 {
        DirectCpuAffinity.current_cpu()
    }

    fn online_cpus(&self) -> Result<Vec<(u64, u64)>, Refused> {
        DirectCpuAffinity.online_cpus().map_err(|_| self.refused)
    }
}

#[test]
fn runs_no_work_when_linux_refuses_to_hold_the_thread_and_returns_the_output_when_the_cpus_do_not_come_back()
 {
    let cpus = online();
    let last = cpus.len() as u64 - 1;
    for refused in [
        Refused::ReadingTheThreadsCpus,
        Refused::MakingTheSetOfOne,
        Refused::HoldingTheThread,
        Refused::GivingTheCpusBack,
    ] {
        let (processor, _) = processor_of(RefusingAffinity { refused }, &cpus);
        let before = DirectCpuAffinity
            .thread_cpus()
            .expect("the thread's CPUs are read");
        let mut ran = false;
        let result = processor.run_on_core(last, last, |_, input| {
            ran = true;
            input
        });
        let reported = match result {
            Err((RunOnCpuError::ThreadCpusUnread(reason), input)) if input == last => {
                Some((Refused::ReadingTheThreadsCpus, reason))
            }
            Err((RunOnCpuError::CpuOutOfRange(reason), input)) if input == last => {
                Some((Refused::MakingTheSetOfOne, reason))
            }
            Err((RunOnCpuError::NotHeld(reason), input)) if input == last => {
                Some((Refused::HoldingTheThread, reason))
            }
            Ok(output) if output == last => {
                let held = DirectCpuAffinity
                    .thread_cpus()
                    .expect("the thread's CPUs are read");
                let only = DirectCpuAffinity
                    .cpu_set_of_one(cpus[last as usize].0)
                    .expect("a set of one CPU is made");
                assert!(
                    held == only,
                    "the thread left its core's CPU when Linux refused to give its CPUs back"
                );
                assert!(DirectCpuAffinity.set_thread_cpus(&before).is_ok());
                None
            }
            _ => panic!("a run Linux refused was answered with another result"),
        };
        match reported {
            Some(reported) => {
                assert!(
                    reported == (refused, refused),
                    "a refusal was reported as another"
                );
                assert!(!ran, "a work ran that Linux did not hold on its CPU");
            }
            None => {
                assert!(refused == Refused::GivingTheCpusBack);
                assert!(ran, "the work's output came back without the work running");
            }
        }
        assert!(
            DirectCpuAffinity
                .thread_cpus()
                .expect("the thread's CPUs are read")
                == before
        );
    }
}

#[test]
fn refuses_a_second_work_on_a_lent_core() {
    let cpus = online();
    let (processor, _) = processor_of(DirectCpuAffinity, &cpus);
    let last = cpus.len() as u64 - 1;
    let nested = processor.run_on_core(last, (), |_, ()| {
        matches!(
            processor.run_on_core(last, last, |_, input| input),
            Err((RunOnCpuError::Busy, input)) if input == last
        )
    });
    assert!(
        nested.is_ok_and(|refused| refused),
        "a second work on a lent core was not refused as busy"
    );
}

#[test]
fn refuses_a_work_from_another_thread_on_a_lent_core_and_gives_that_thread_its_cpus_back() {
    let cpus = online();
    let (processor, _) = processor_of(DirectCpuAffinity, &cpus);
    let last = cpus.len() as u64 - 1;
    let (held_sender, held) = mpsc::channel();
    let (done_sender, done) = mpsc::channel();
    let shared = &processor;
    thread::scope(|scope| {
        let holder = scope.spawn(move || {
            shared.run_on_core(last, (), |_, ()| {
                held_sender.send(()).expect("the test waits");
                done.recv().expect("the test ends the first work");
            })
        });
        held.recv().expect("the first work holds the core");
        let before = DirectCpuAffinity
            .thread_cpus()
            .expect("the thread's CPUs are read");
        let mut ran = false;
        let refused = processor.run_on_core(last, (), |_, ()| ran = true);
        let after = DirectCpuAffinity
            .thread_cpus()
            .expect("the thread's CPUs are read again");
        done_sender.send(()).expect("the first work waits");
        assert!(holder.join().expect("the first work ended").is_ok());
        assert!(before.count() > 1, "the test thread already ran on one CPU");
        assert!(
            matches!(refused, Err((RunOnCpuError::Busy, ()))) && !ran,
            "a work on a lent core was not refused as busy"
        );
        assert!(
            after == before,
            "the refused thread did not get its CPUs back"
        );
    });
}

#[test]
fn refuses_a_work_from_another_thread_on_a_lent_core_and_says_when_linux_also_refuses_the_cpus_back()
 {
    let cpus = online();
    let (processor, _) = processor_of(
        RefusingAffinity {
            refused: Refused::GivingTheCpusBack,
        },
        &cpus,
    );
    let last = cpus.len() as u64 - 1;
    let (held_sender, held) = mpsc::channel();
    let (done_sender, done) = mpsc::channel();
    let shared = &processor;
    thread::scope(|scope| {
        let holder = scope.spawn(move || {
            shared.run_on_core(last, (), |_, ()| {
                held_sender.send(()).expect("the test waits");
                done.recv().expect("the test ends the first work");
            })
        });
        held.recv().expect("the first work holds the core");
        let before = DirectCpuAffinity
            .thread_cpus()
            .expect("the thread's CPUs are read");
        let mut ran = false;
        let refused = processor.run_on_core(last, last, |_, input| {
            ran = true;
            input
        });
        let after = DirectCpuAffinity
            .thread_cpus()
            .expect("the thread's CPUs are read again");
        let only = DirectCpuAffinity
            .cpu_set_of_one(cpus[last as usize].0)
            .expect("a set of one CPU is made");
        assert!(DirectCpuAffinity.set_thread_cpus(&before).is_ok());
        done_sender.send(()).expect("the first work waits");
        // The first work ran and its thread's CPUs did not come back; that thread ends here.
        assert!(holder.join().expect("the first work ended").is_ok());
        assert!(before.count() > 1, "the test thread already ran on one CPU");
        assert!(
            matches!(
                refused,
                Err((RunOnCpuError::BusyAndNotRestored(Refused::GivingTheCpusBack), input)) if input == last
            ) && !ran,
            "a busy core whose thread's CPUs did not come back was not reported so"
        );
        assert!(
            after == only,
            "the refused thread's CPUs came back though Linux refused them"
        );
    });
}

#[test]
fn reports_a_busy_core_as_busy_when_the_cpus_came_back() {
    let cpus = online();
    let (processor, _) = processor_of(
        RefusingLaterGiveBacks {
            given_back: std::sync::atomic::AtomicU64::new(u64::MIN),
        },
        &cpus,
    );
    let last = cpus.len() as u64 - 1;
    let (held_sender, held) = mpsc::channel();
    let (done_sender, done) = mpsc::channel();
    let shared = &processor;
    thread::scope(|scope| {
        let holder = scope.spawn(move || {
            shared.run_on_core(last, (), |_, ()| {
                held_sender.send(()).expect("the test waits");
                done.recv().expect("the test ends the first work");
            })
        });
        held.recv().expect("the first work holds the core");
        let before = DirectCpuAffinity
            .thread_cpus()
            .expect("the thread's CPUs are read");
        let refused = processor.run_on_core(last, last, |_, input| input);
        let after = DirectCpuAffinity
            .thread_cpus()
            .expect("the thread's CPUs are read again");
        done_sender.send(()).expect("the first work waits");
        let _ = holder.join().expect("the first work ended");
        assert!(
            matches!(refused, Err((RunOnCpuError::Busy, input)) if input == last),
            "a busy core whose thread's CPUs came back was not reported as busy alone"
        );
        assert!(
            after == before,
            "the refused thread did not get its CPUs back"
        );
    });
}
