//! Checks that the Linux processor lists each online CPU with its identification, runs each work on that CPU alone, and
//! gives the thread its CPUs back.
#![cfg(all(target_os = "linux", target_arch = "aarch64"))]

use std::sync::mpsc;
use std::thread;

use wcontainers_address_space::AddressSpace;
use wcontainers_address_space_software_memory_management_unit::machine::SoftwareAddressSpace;
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
use wcontainers_capability_table::CapabilityTable;
use wcontainers_linux_cpu_affinity::LinuxCpuAffinity;
use wcontainers_linux_cpu_affinity_direct::DirectCpuAffinity;
use wcontainers_logical_core::LogicalCore;
use wcontainers_processor::Processor;
use wcontainers_processor_linux::{LinuxProcessor, RunOnCpuError};

mod views;

use views::LeakedBytes;

/// How many addresses the test's address space covers.
const SPACE_LENGTH: u64 = u16::MAX as u64 + 1;

/// Returns the online CPUs with their identification, as Linux reports them.
fn online() -> Vec<(u64, u64)> {
    DirectCpuAffinity
        .online_cpus()
        .expect("the online CPUs are listed")
}

fn empty_table() -> SoftwareMemoryCapabilityTable<LeakedBytes> {
    SoftwareMemoryCapabilityTable::new().expect("an empty table")
}

/// The online CPUs in Linux's order, in the reverse order, and the last and first alone, so a core's number is not its CPU's.
fn cpu_lists() -> [Vec<(u64, u64)>; 3] {
    let cpus = online();
    let reversed = cpus.iter().rev().copied().collect();
    let ends = vec![cpus[cpus.len() - 1], cpus[0]];
    [cpus, reversed, ends]
}

#[test]
fn lists_each_cpu_given_under_its_place_with_its_identification() {
    for cpus in cpu_lists() {
        let (processor, _) = LinuxProcessor::new(DirectCpuAffinity, &cpus, &empty_table());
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
    let (processor, _) = LinuxProcessor::new(DirectCpuAffinity, cpus, &empty_table());
    let before = DirectCpuAffinity
        .thread_cpus()
        .expect("the thread's CPUs are read");
    let last = cpus.len() as u64 - 1;
    for number in [u64::MIN, last / 2, last] {
        let ran = processor.run_on_core(number, |core| {
            let mut seen = Vec::new();
            for _ in u8::MIN..u8::MAX {
                seen.push(DirectCpuAffinity.current_cpu());
                thread::yield_now();
            }
            (core.core_index(), core.kind(), seen)
        });
        let Ok((index, kind, seen)) = ran else {
            panic!("the work could not run on core {number}");
        };
        let (cpu, identification) = cpus[number as usize];
        assert_eq!((index, kind), (number, identification));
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
    assert!(matches!(
        processor.run_on_core(cpus.len() as u64, |core| core.core_index()),
        Err(RunOnCpuError::NoSuchCore)
    ));
}

#[test]
fn a_core_keeps_what_its_work_joined() {
    let cpus = online();
    let mut table = empty_table();
    let (processor, mut numbers) = LinuxProcessor::new(DirectCpuAffinity, &cpus, &table);
    let mut space =
        SoftwareAddressSpace::new_on(&mut numbers, SPACE_LENGTH).expect("a number is left");
    assert!(table.create(SPACE_LENGTH, space.make_capability()).is_ok());
    let last = cpus.len() as u64 - 1;
    let joined = processor.run_on_core(last, |core| {
        core.set_memory_capabilities(&table, &mut [&mut space])
    });
    assert!(joined.is_ok_and(|missing| missing.is_empty()));
    let later = processor.run_on_core(last, |core| core.set_memory_capabilities(&table, &mut []));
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
fn runs_no_work_when_linux_refuses_to_hold_the_thread_and_drops_the_output_when_the_cpus_do_not_come_back()
 {
    let cpus = online();
    let last = cpus.len() as u64 - 1;
    for refused in [
        Refused::ReadingTheThreadsCpus,
        Refused::MakingTheSetOfOne,
        Refused::HoldingTheThread,
        Refused::GivingTheCpusBack,
    ] {
        let (processor, _) =
            LinuxProcessor::new(RefusingAffinity { refused }, &cpus, &empty_table());
        let before = DirectCpuAffinity
            .thread_cpus()
            .expect("the thread's CPUs are read");
        let mut ran = false;
        let result = processor.run_on_core(last, |_| ran = true);
        let reported = match result {
            Err(RunOnCpuError::ThreadCpusUnread(reason)) => {
                (Refused::ReadingTheThreadsCpus, reason)
            }
            Err(RunOnCpuError::CpuOutOfRange(reason)) => (Refused::MakingTheSetOfOne, reason),
            Err(RunOnCpuError::NotHeld(reason)) => (Refused::HoldingTheThread, reason),
            Err(RunOnCpuError::NotRestored(reason)) => {
                assert!(DirectCpuAffinity.set_thread_cpus(&before).is_ok());
                (Refused::GivingTheCpusBack, reason)
            }
            _ => panic!("a run Linux refused to hold or give back was not refused"),
        };
        assert!(
            reported == (refused, refused),
            "a refusal was reported as another"
        );
        assert_eq!(ran, refused == Refused::GivingTheCpusBack);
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
    let (processor, _) = LinuxProcessor::new(DirectCpuAffinity, &cpus, &empty_table());
    let last = cpus.len() as u64 - 1;
    let nested = processor.run_on_core(last, |_| {
        matches!(
            processor.run_on_core(last, |_| ()),
            Err(RunOnCpuError::Busy)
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
    let (processor, _) = LinuxProcessor::new(DirectCpuAffinity, &cpus, &empty_table());
    let last = cpus.len() as u64 - 1;
    let (held_sender, held) = mpsc::channel();
    let (done_sender, done) = mpsc::channel();
    let shared = &processor;
    thread::scope(|scope| {
        let holder = scope.spawn(move || {
            shared.run_on_core(last, |_| {
                held_sender.send(()).expect("the test waits");
                done.recv().expect("the test ends the first work");
            })
        });
        held.recv().expect("the first work holds the core");
        let before = DirectCpuAffinity
            .thread_cpus()
            .expect("the thread's CPUs are read");
        let mut ran = false;
        let refused = processor.run_on_core(last, |_| ran = true);
        let after = DirectCpuAffinity
            .thread_cpus()
            .expect("the thread's CPUs are read again");
        done_sender.send(()).expect("the first work waits");
        assert!(holder.join().expect("the first work ended").is_ok());
        assert!(before.count() > 1, "the test thread already ran on one CPU");
        assert!(
            matches!(refused, Err(RunOnCpuError::Busy)) && !ran,
            "a work on a lent core was not refused as busy"
        );
        assert!(
            after == before,
            "the refused thread did not get its CPUs back"
        );
    });
}
