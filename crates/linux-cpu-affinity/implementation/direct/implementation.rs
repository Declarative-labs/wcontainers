//! Linux's own CPU affinity calls, made through rustix, and the online CPUs with their identification, read from sysfs.
#![cfg(target_os = "linux")]

use std::fs;
use std::io;
use std::path::PathBuf;

use rustix::io::Errno;
use rustix::thread::{CpuSet, sched_getaffinity, sched_getcpu, sched_setaffinity};
use wcontainers_linux_cpu_affinity::LinuxCpuAffinity;

/// The file that lists the online CPUs, as ranges such as `0-3,5`.
///
/// https://www.kernel.org/doc/Documentation/ABI/testing/sysfs-devices-system-cpu
const ONLINE_CPUS: &str = "/sys/devices/system/cpu/online";

/// Where Linux keeps one CPU's files, before the CPU's number.
const CPU_FOLDER: &str = "/sys/devices/system/cpu/cpu";

/// The file, in a CPU's folder, that holds the Main ID Register an Arm64 CPU reports for itself.
///
/// https://www.kernel.org/doc/Documentation/ABI/testing/sysfs-devices-system-cpu
const MAIN_IDENTIFICATION: &str = "regs/identification/midr_el1";

/// What separates the ranges of a CPU list, and the first and last CPU of a range.
const LIST_SEPARATOR: char = ',';
const RANGE_SEPARATOR: char = '-';

/// What starts a number written in base sixteen.
const HEXADECIMAL_PREFIX: &str = "0x";

/// The base of a number written in hexadecimal.
const HEXADECIMAL: u32 = u8::BITS * 2;

/// The calls of the running Linux kernel.
pub struct DirectCpuAffinity;

/// A reason a call or a read of the kernel's files failed.
#[derive(Debug)]
pub enum CpuAffinityError {
    /// The kernel refused the call with this error number.
    Refused(Errno),
    /// The CPU's number is at or above the largest set Linux takes.
    CpuOutOfRange {
        cpu: u64,
    },
    FileUnreadable {
        path: PathBuf,
        error: io::Error,
    },
    /// A file held text the kernel does not write there.
    FileMalformed {
        path: PathBuf,
        contents: String,
    },
}

/// Reads a file the kernel writes.
fn read(path: PathBuf) -> Result<String, CpuAffinityError> {
    fs::read_to_string(&path).map_err(|error| CpuAffinityError::FileUnreadable { path, error })
}

/// Reads the CPUs a list such as `0-3,5` names.
fn parse_cpu_list(path: PathBuf, contents: &str) -> Result<Vec<u64>, CpuAffinityError> {
    let malformed = || CpuAffinityError::FileMalformed {
        path: path.clone(),
        contents: contents.to_string(),
    };
    let mut cpus = Vec::new();
    for range in contents.trim().split(LIST_SEPARATOR) {
        let (first, last) = range.split_once(RANGE_SEPARATOR).unwrap_or((range, range));
        let first: u64 = first.parse().map_err(|_| malformed())?;
        let last: u64 = last.parse().map_err(|_| malformed())?;
        if last < first {
            return Err(malformed());
        }
        cpus.extend(first..=last);
    }
    Ok(cpus)
}

/// Reads the identification the CPU reports for itself: its Main ID Register on Arm64.
#[cfg(target_arch = "aarch64")]
fn identification(cpu: u64) -> Result<u64, CpuAffinityError> {
    let path = PathBuf::from(format!("{CPU_FOLDER}{cpu}")).join(MAIN_IDENTIFICATION);
    let contents = read(path.clone())?;
    let digits = contents.trim().trim_start_matches(HEXADECIMAL_PREFIX);
    u64::from_str_radix(digits, HEXADECIMAL)
        .map_err(|_| CpuAffinityError::FileMalformed { path, contents })
}

/// Reads the identification the CPU reports for itself; elsewhere than Arm64 every CPU reports none.
#[cfg(not(target_arch = "aarch64"))]
fn identification(_cpu: u64) -> Result<u64, CpuAffinityError> {
    Ok(u64::MIN)
}

/// Makes the set that holds one CPU, when its number lies below the largest set Linux takes.
fn set_of_one(cpu: u64) -> Result<CpuSet, CpuAffinityError> {
    let position = usize::try_from(cpu)
        .ok()
        .filter(|position| *position < CpuSet::MAX_CPU)
        .ok_or(CpuAffinityError::CpuOutOfRange { cpu })?;
    let mut set = CpuSet::new();
    set.set(position);
    Ok(set)
}

impl LinuxCpuAffinity for DirectCpuAffinity {
    type CpuSet = CpuSet;
    type Error = CpuAffinityError;

    fn thread_cpus(&self) -> Result<CpuSet, CpuAffinityError> {
        sched_getaffinity(None).map_err(CpuAffinityError::Refused)
    }

    fn set_thread_cpus(&self, cpus: &CpuSet) -> Result<(), CpuAffinityError> {
        sched_setaffinity(None, cpus).map_err(CpuAffinityError::Refused)
    }

    fn cpu_set_of_one(&self, cpu: u64) -> Result<CpuSet, CpuAffinityError> {
        set_of_one(cpu)
    }

    fn current_cpu(&self) -> u64 {
        sched_getcpu() as u64
    }

    fn online_cpus(&self) -> Result<Vec<(u64, u64)>, CpuAffinityError> {
        let path = PathBuf::from(ONLINE_CPUS);
        let contents = read(path.clone())?;
        parse_cpu_list(path, &contents)?
            .into_iter()
            .map(|cpu| Ok((cpu, identification(cpu)?)))
            .collect()
    }
}
