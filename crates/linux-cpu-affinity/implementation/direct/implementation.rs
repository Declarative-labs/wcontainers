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

#[cfg(test)]
mod tests {
    use super::*;

    /// The fields of /proc/cpuinfo that make up the Main ID Register, with where each sits in it.
    ///
    /// https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/MIDR-EL1--Main-ID-Register
    #[cfg(target_arch = "aarch64")]
    const MAIN_IDENTIFICATION_FIELDS: [(&str, u32); 4] = [
        ("CPU implementer", 24),
        ("CPU variant", 20),
        ("CPU part", 4),
        ("CPU revision", 0),
    ];

    /// The architecture field of the Main ID Register, which every Armv8 CPU reports as all ones.
    ///
    /// https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/MIDR-EL1--Main-ID-Register
    #[cfg(target_arch = "aarch64")]
    const ARCHITECTURE: (u64, u32) = (0xf, 16);

    /// The online CPUs' Main ID Registers as /proc/cpuinfo, a source apart from sysfs, reports their fields.
    #[cfg(target_arch = "aarch64")]
    fn identifications_from_cpu_information() -> Vec<(u64, u64)> {
        let text = fs::read_to_string("/proc/cpuinfo").expect("/proc/cpuinfo is readable");
        text.split("\n\n")
            .filter(|section| section.starts_with("processor"))
            .map(|section| {
                let field = |name: &str| -> u64 {
                    let line = section
                        .lines()
                        .find(|line| line.starts_with(name))
                        .unwrap_or_else(|| panic!("no {name} in a section"));
                    let value = line.split(':').nth(1).expect("a value").trim();
                    match value.strip_prefix(HEXADECIMAL_PREFIX) {
                        Some(digits) => u64::from_str_radix(digits, HEXADECIMAL).expect("a number"),
                        None => value.parse().expect("a number"),
                    }
                };
                let identification = MAIN_IDENTIFICATION_FIELDS
                    .iter()
                    .fold(ARCHITECTURE.0 << ARCHITECTURE.1, |register, (name, at)| {
                        register | field(name) << at
                    });
                (field("processor"), identification)
            })
            .collect()
    }

    #[cfg(target_arch = "aarch64")]
    #[test]
    fn reports_the_main_identification_register_procfs_gives_each_cpu() {
        let online = DirectCpuAffinity
            .online_cpus()
            .expect("the online CPUs are listed");
        assert_eq!(online, identifications_from_cpu_information());
    }

    #[test]
    fn reads_single_cpus_and_ranges_and_refuses_what_the_kernel_never_writes() {
        let path = PathBuf::from(ONLINE_CPUS);
        assert_eq!(
            parse_cpu_list(path.clone(), "0-3,5\n").ok(),
            Some(vec![0, 1, 2, 3, 5])
        );
        assert_eq!(parse_cpu_list(path.clone(), "7").ok(), Some(vec![7]));
        assert_eq!(parse_cpu_list(path.clone(), "4-4").ok(), Some(vec![4]));
        for malformed in ["3-1", "x", "1-", "-1", "1,,2"] {
            assert!(
                matches!(
                    parse_cpu_list(path.clone(), malformed),
                    Err(CpuAffinityError::FileMalformed { .. })
                ),
                "{malformed:?} was read as a CPU list"
            );
        }
    }

    #[test]
    fn makes_a_set_of_one_cpu_only_below_the_largest_set_linux_takes() {
        let last = CpuSet::MAX_CPU as u64 - 1;
        let Ok(set) = set_of_one(last) else {
            panic!("the last CPU a set holds was refused");
        };
        assert_eq!(set.count(), 1);
        assert!(set.is_set(CpuSet::MAX_CPU - 1));
        assert!(
            matches!(set_of_one(last + 1), Err(CpuAffinityError::CpuOutOfRange { cpu }) if cpu == last + 1)
        );
        assert!(matches!(
            set_of_one(u64::MAX),
            Err(CpuAffinityError::CpuOutOfRange { .. })
        ));
    }
}
