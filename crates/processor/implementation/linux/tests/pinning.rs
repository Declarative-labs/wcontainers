//! Checks that the Linux processor hands out a core for each CPU with its identification, runs work on that CPU alone, and gives the
//! CPUs back.
#![cfg(all(target_os = "linux", target_arch = "aarch64"))]

use std::thread;

use wcontainers_address_space::AddressSpace;
use wcontainers_address_space_software_memory_management_unit::counted::Counted;
use wcontainers_address_space_software_memory_management_unit::machine::SoftwareAddressSpace;
use wcontainers_address_space_software_memory_management_unit::memory::SoftwareMemory;
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
use wcontainers_capability_table::CapabilityTable;
use wcontainers_linux_cpu_affinity::LinuxCpuAffinity;
use wcontainers_linux_cpu_affinity_direct::DirectCpuAffinity;
use wcontainers_logical_core::LogicalCore;
use wcontainers_processor::Processor;
use wcontainers_processor_linux::{LinuxLogicalCore, LinuxProcessor, RunOnCpuError};
use wcontainers_volatile_bytes_atomic_byte_blocks::{StaticBytes, StaticCoreMemory};

/// The memory of the tests' machines.
type StaticMemoryOfMachine = SoftwareMemory<View>;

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

/// Makes the processor of a machine with a core for each CPU listed, over fresh blocks of atomic bytes, with the machine's memory.
fn processor_of<Affinity: LinuxCpuAffinity + Send + 'static>(
    affinity: Affinity,
    cpus: &[(u64, u64)],
) -> (LinuxProcessor<View, Affinity>, StaticMemoryOfMachine) {
    let (memory, registry) = SoftwareMemory::new(cpus.len() as u64);
    let hosts = StaticCoreMemory::for_cores(cpus.len() as u64);
    let table = SoftwareMemoryCapabilityTable::new(&memory).expect("an empty table");
    (
        LinuxProcessor::new(affinity, cpus, registry, hosts, &table),
        memory,
    )
}

/// Hands out the cores of a machine with a core for each CPU listed, with the machine's memory.
fn cores_of<Affinity: LinuxCpuAffinity + Send + 'static>(
    affinity: Affinity,
    cpus: &[(u64, u64)],
) -> (Vec<LinuxLogicalCore<View, Affinity>>, StaticMemoryOfMachine) {
    let (processor, memory) = processor_of(affinity, cpus);
    let Ok(cores) = processor.into_cores() else {
        panic!("the cores could not be handed out");
    };
    (cores, memory)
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
fn hands_out_a_core_for_each_cpu_given_under_its_place_with_its_identification() {
    for cpus in cpu_lists() {
        let (cores, _) = cores_of(DirectCpuAffinity, &cpus);
        let handed: Vec<(u64, u64, u64)> = cores
            .iter()
            .map(|core| (core.core_index(), core.kind(), core.cpu()))
            .collect();
        let expected: Vec<(u64, u64, u64)> = (u64::MIN..)
            .zip(cpus.iter())
            .map(|(number, (cpu, identification))| (number, *identification, *cpu))
            .collect();
        assert_eq!(handed, expected);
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
    let (mut cores, _) = cores_of(DirectCpuAffinity, cpus);
    let before = DirectCpuAffinity
        .thread_cpus()
        .expect("the thread's CPUs are read");
    let last = cpus.len() as u64 - 1;
    for number in [u64::MIN, last / 2, last] {
        let ran = cores[number as usize].run((), |core, ()| {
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
    let (mut cores, memory) = cores_of(DirectCpuAffinity, &cpus);
    let mut table = SoftwareMemoryCapabilityTable::new(&memory).expect("an empty table");
    let mut space =
        SoftwareAddressSpace::new_of_length(&memory, SPACE_LENGTH).expect("a number is left");
    assert!(
        table
            .create(SPACE_LENGTH, space.as_capability().clone())
            .is_ok()
    );
    let last = cpus.len() - 1;
    let core = &mut cores[last];
    let joined = core.run(&mut space, |core, space| {
        core.set_memory_capabilities(&table, &mut [space])
    });
    assert!(joined.is_ok_and(|missing| missing.is_none()));
    let later = core.run((), |core, ()| core.set_memory_capabilities(&table, &mut []));
    assert!(
        later.is_ok_and(|missing| missing.is_none()),
        "core {last} forgot what it joined"
    );
    assert!(
        cores[u64::MIN as usize]
            .set_memory_capabilities(&table, &mut [])
            .is_some_and(|missing| missing == space.as_capability()),
        "core 0 lacks the address space core {last} joined"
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
        let (mut cores, _) = cores_of(RefusingAffinity { refused }, &cpus);
        let before = DirectCpuAffinity
            .thread_cpus()
            .expect("the thread's CPUs are read");
        let mut ran = false;
        let result = cores[last as usize].run(last, |_, input| {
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
