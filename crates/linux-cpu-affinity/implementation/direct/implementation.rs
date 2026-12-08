//! Linux's own CPU affinity calls, made through rustix, and the online CPUs with their identification, read from sysfs.
#![cfg(all(target_os = "linux", target_arch = "aarch64"))]

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use rustix::io::Errno;
use rustix::thread::{CpuSet, sched_getaffinity, sched_getcpu, sched_setaffinity};
use wcontainers_linux_cpu_affinity::LinuxCpuAffinity;

/// The folder where Linux keeps the files of the machine's CPUs.
///
/// https://www.kernel.org/doc/Documentation/ABI/testing/sysfs-devices-system-cpu
const SYSTEM_CPU_FOLDER: &str = "/sys/devices/system/cpu";

/// The file, in that folder, that lists the online CPUs as ranges such as `0-3,5`.
const ONLINE_CPUS: &str = "online";

/// What a CPU's own folder is called, before the CPU's number.
const CPU_FOLDER_PREFIX: &str = "cpu";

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

/// The CPU's number is at or above the largest set Linux takes.
#[derive(Debug)]
pub struct CpuOutOfRange {
    pub cpu: u64,
}

/// Why the online CPUs could not be read from the kernel's files.
#[derive(Debug)]
pub enum OnlineCpusError {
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
fn read(path: PathBuf) -> Result<String, OnlineCpusError> {
    fs::read_to_string(&path).map_err(|error| OnlineCpusError::FileUnreadable { path, error })
}

/// Reads the CPUs a list such as `0-3,5` names.
fn parse_cpu_list(path: PathBuf, contents: &str) -> Result<Vec<u64>, OnlineCpusError> {
    let malformed = || OnlineCpusError::FileMalformed {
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

/// Reads the Main ID Register the CPU reports for itself, from the CPU's folder under `folder`.
fn identification(folder: &Path, cpu: u64) -> Result<u64, OnlineCpusError> {
    let path = folder
        .join(format!("{CPU_FOLDER_PREFIX}{cpu}"))
        .join(MAIN_IDENTIFICATION);
    let contents = read(path.clone())?;
    let digits = contents.trim().trim_start_matches(HEXADECIMAL_PREFIX);
    u64::from_str_radix(digits, HEXADECIMAL)
        .map_err(|_| OnlineCpusError::FileMalformed { path, contents })
}

/// Lists each online CPU with its identification, from the files Linux keeps under `folder`.
fn online_cpus_under(folder: &Path) -> Result<Vec<(u64, u64)>, OnlineCpusError> {
    let path = folder.join(ONLINE_CPUS);
    let contents = read(path.clone())?;
    parse_cpu_list(path, &contents)?
        .into_iter()
        .map(|cpu| Ok((cpu, identification(folder, cpu)?)))
        .collect()
}

/// Makes the set that holds one CPU, when its number lies below the largest set Linux takes.
fn set_of_one(cpu: u64) -> Result<CpuSet, CpuOutOfRange> {
    let position = usize::try_from(cpu)
        .ok()
        .filter(|position| *position < CpuSet::MAX_CPU)
        .ok_or(CpuOutOfRange { cpu })?;
    let mut set = CpuSet::new();
    set.set(position);
    Ok(set)
}

impl LinuxCpuAffinity for DirectCpuAffinity {
    type CpuSet = CpuSet;
    type ThreadCpusError = Errno;
    type SetThreadCpusError = Errno;
    type CpuSetOfOneError = CpuOutOfRange;
    type OnlineCpusError = OnlineCpusError;

    fn thread_cpus(&self) -> Result<CpuSet, Errno> {
        sched_getaffinity(None)
    }

    fn set_thread_cpus(&self, cpus: &CpuSet) -> Result<(), Errno> {
        sched_setaffinity(None, cpus)
    }

    fn cpu_set_of_one(&self, cpu: u64) -> Result<CpuSet, CpuOutOfRange> {
        set_of_one(cpu)
    }

    fn current_cpu(&self) -> u64 {
        sched_getcpu() as u64
    }

    fn online_cpus(&self) -> Result<Vec<(u64, u64)>, OnlineCpusError> {
        online_cpus_under(Path::new(SYSTEM_CPU_FOLDER))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fields of /proc/cpuinfo that make up the Main ID Register, with where each sits in it.
    ///
    /// https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/MIDR-EL1--Main-ID-Register
    const MAIN_IDENTIFICATION_FIELDS: [(&str, u32); 4] = [
        ("CPU implementer", 24),
        ("CPU variant", 20),
        ("CPU part", 4),
        ("CPU revision", 0),
    ];

    /// The architecture field of the Main ID Register, which every Armv8 CPU reports as all ones.
    ///
    /// https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/MIDR-EL1--Main-ID-Register
    const ARCHITECTURE: (u64, u32) = (0xf, 16);

    /// Reads the online CPUs' Main ID Registers from the fields /proc/cpuinfo, a source apart from sysfs, reports.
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

    #[test]
    fn reports_the_main_identification_register_procfs_gives_each_cpu() {
        let online = DirectCpuAffinity
            .online_cpus()
            .expect("the online CPUs are listed");
        assert_eq!(online, identifications_from_cpu_information());
    }

    /// A folder of made-up CPU files, removed when the test ends.
    struct MadeUpFolder(PathBuf);

    impl MadeUpFolder {
        fn new(name: &str) -> Self {
            let folder = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&folder);
            fs::create_dir_all(&folder).expect("a folder for the made-up CPU files");
            MadeUpFolder(folder)
        }

        fn write(&self, file: &str, contents: &str) {
            let path = self.0.join(file);
            fs::create_dir_all(path.parent().expect("a folder")).expect("the file's folder");
            fs::write(path, contents).expect("a made-up CPU file");
        }

        fn identification_file(cpu: u64) -> String {
            format!("{CPU_FOLDER_PREFIX}{cpu}/{MAIN_IDENTIFICATION}")
        }
    }

    impl Drop for MadeUpFolder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// Makes up a Main ID Register that tells each CPU apart.
    fn made_up_identification(cpu: u64) -> u64 {
        u64::from(u32::MAX) - cpu
    }

    #[test]
    fn reads_each_online_cpus_own_identification_from_its_own_folder() {
        let folder = MadeUpFolder::new("cpus-told-apart");
        let online = [u64::MIN, 1, 3];
        folder.write(ONLINE_CPUS, "0-1,3\n");
        for cpu in online {
            folder.write(
                &MadeUpFolder::identification_file(cpu),
                &format!("{HEXADECIMAL_PREFIX}{:x}\n", made_up_identification(cpu)),
            );
        }
        let expected: Vec<(u64, u64)> = online
            .iter()
            .map(|cpu| (*cpu, made_up_identification(*cpu)))
            .collect();
        assert_eq!(
            online_cpus_under(&folder.0).expect("the made-up CPUs are listed"),
            expected
        );
    }

    #[test]
    fn refuses_an_online_cpu_whose_identification_is_missing_or_malformed() {
        let folder = MadeUpFolder::new("cpus-missing-identification");
        folder.write(ONLINE_CPUS, "0,2\n");
        folder.write(
            &MadeUpFolder::identification_file(u64::MIN),
            &format!(
                "{HEXADECIMAL_PREFIX}{:x}\n",
                made_up_identification(u64::MIN)
            ),
        );
        let missing = folder.0.join(MadeUpFolder::identification_file(2));
        assert!(matches!(
            online_cpus_under(&folder.0),
            Err(OnlineCpusError::FileUnreadable { path, .. }) if path == missing
        ));
        folder.write(&MadeUpFolder::identification_file(2), "not a number\n");
        assert!(matches!(
            online_cpus_under(&folder.0),
            Err(OnlineCpusError::FileMalformed { path, contents }) if path == missing && contents == "not a number\n"
        ));
        let empty = MadeUpFolder::new("cpus-no-online-list");
        let list = empty.0.join(ONLINE_CPUS);
        assert!(matches!(
            online_cpus_under(&empty.0),
            Err(OnlineCpusError::FileUnreadable { path, .. }) if path == list
        ));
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
                    Err(OnlineCpusError::FileMalformed { path: named, contents })
                        if named == path && contents == malformed
                ),
                "{malformed:?} was read as a CPU list"
            );
        }
    }

    #[test]
    fn makes_a_set_of_one_cpu_only_below_the_largest_set_linux_takes() {
        let last = CpuSet::MAX_CPU as u64 - 1;
        for cpu in [u64::MIN, 1, last] {
            let Ok(set) = set_of_one(cpu) else {
                panic!("CPU {cpu}, which a set holds, was refused");
            };
            assert_eq!(set.count(), 1);
            assert!(set.is_set(cpu as usize));
        }
        for cpu in [last + 1, u64::MAX] {
            assert!(
                matches!(set_of_one(cpu), Err(CpuOutOfRange { cpu: named }) if named == cpu),
                "CPU {cpu}, which no set holds, was not refused as itself"
            );
        }
    }

    /// Reads the field of /proc/thread-self/stat that names the CPU the thread last ran on, a source apart from sched_getcpu(3).
    ///
    /// https://man7.org/linux/man-pages/man5/proc_pid_stat.5.html (field 39, `processor`)
    fn cpu_in_thread_stat() -> u64 {
        const PROCESSOR_FIELD: usize = 39;
        // The fields after the command's closing parenthesis start at field 3.
        const FIRST_FIELD_AFTER_COMMAND: usize = 3;
        let stat =
            fs::read_to_string("/proc/thread-self/stat").expect("the thread's stat is readable");
        let (_, after_command) = stat.rsplit_once(')').expect("the stat names the command");
        after_command
            .split_whitespace()
            .nth(PROCESSOR_FIELD - FIRST_FIELD_AFTER_COMMAND)
            .expect("the stat has a processor field")
            .parse()
            .expect("the processor field is a number")
    }

    /// Reads the CPUs the thread may run on from /proc/thread-self/status, a source apart from sched_getaffinity(2).
    ///
    /// https://man7.org/linux/man-pages/man5/proc_pid_status.5.html (`Cpus_allowed_list`)
    fn cpus_in_thread_status() -> Vec<u64> {
        let status = fs::read_to_string("/proc/thread-self/status")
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

    /// The CPUs of a set, in order.
    fn cpus_of(set: &CpuSet) -> Vec<u64> {
        (0..CpuSet::MAX_CPU)
            .filter(|cpu| set.is_set(*cpu))
            .map(|cpu| cpu as u64)
            .collect()
    }

    /// Runs the check on a thread of its own, so the test thread's CPUs never change.
    fn on_a_thread_of_its_own(check: impl FnOnce() + Send) {
        std::thread::scope(|scope| scope.spawn(check).join().expect("the check's thread ended"));
    }

    #[test]
    fn reads_the_cpus_the_thread_may_run_on_as_the_kernel_reports_them() {
        on_a_thread_of_its_own(|| {
            let online: Vec<u64> = identifications_from_cpu_information()
                .into_iter()
                .map(|(cpu, _)| cpu)
                .collect();
            let held = DirectCpuAffinity
                .thread_cpus()
                .expect("the thread's CPUs are read");
            assert_eq!(cpus_of(&held), cpus_in_thread_status());
            let (first, last) = (online[0], online[online.len() - 1]);
            let mut both = CpuSet::new();
            both.set(first as usize);
            both.set(last as usize);
            assert!(DirectCpuAffinity.set_thread_cpus(&both).is_ok());
            assert_eq!(cpus_in_thread_status(), cpus_of(&both));
            let read = DirectCpuAffinity
                .thread_cpus()
                .expect("the thread's CPUs are read");
            assert_eq!(cpus_of(&read), cpus_in_thread_status());
            assert!(DirectCpuAffinity.set_thread_cpus(&held).is_ok());
            assert_eq!(cpus_in_thread_status(), cpus_of(&held));
        });
    }

    #[test]
    fn refuses_a_set_that_holds_no_online_cpu_and_keeps_the_threads_cpus() {
        on_a_thread_of_its_own(|| {
            let online: Vec<u64> = identifications_from_cpu_information()
                .into_iter()
                .map(|(cpu, _)| cpu)
                .collect();
            let offline = (0..CpuSet::MAX_CPU as u64)
                .rev()
                .find(|cpu| !online.contains(cpu))
                .expect("some CPU a set can hold is not online");
            let before = cpus_in_thread_status();
            let only = set_of_one(offline).expect("a set holds the CPU");
            // sched_setaffinity(2): EINVAL when the set holds no CPU that is online and permitted to the thread.
            assert_eq!(
                DirectCpuAffinity.set_thread_cpus(&only),
                Err(Errno::INVAL),
                "a set of CPU {offline}, which is not online, was not refused as invalid"
            );
            assert_eq!(cpus_in_thread_status(), before);
            let read = DirectCpuAffinity
                .thread_cpus()
                .expect("the thread's CPUs are read");
            assert_eq!(cpus_of(&read), before);
        });
    }

    #[test]
    fn reads_the_cpu_the_kernel_says_the_thread_runs_on() {
        on_a_thread_of_its_own(|| {
            let online: Vec<u64> = identifications_from_cpu_information()
                .into_iter()
                .map(|(cpu, _)| cpu)
                .collect();
            assert!(online.len() > 2, "the check needs three online CPUs");
            let (lowest, middle, highest) = (
                online[0],
                online[online.len() / 2],
                online[online.len() - 1],
            );
            let starts = [lowest, middle, highest];
            let mut three = CpuSet::new();
            for cpu in starts {
                three.set(cpu as usize);
            }
            let mut agreed_on: Vec<u64> = Vec::new();
            for round in u8::MIN..u8::MAX {
                // Each round moves the thread to one of the three CPUs in turn, then lets it run on all three: the kernel leaves a
                // thread where it runs while that CPU stays allowed, so the CPU read differs from round to round.
                let start = starts[usize::from(round) % starts.len()];
                assert!(
                    DirectCpuAffinity
                        .set_thread_cpus(&set_of_one(start).expect("a set"))
                        .is_ok()
                );
                assert!(DirectCpuAffinity.set_thread_cpus(&three).is_ok());
                let before = cpu_in_thread_stat();
                let current = DirectCpuAffinity.current_cpu();
                let after = cpu_in_thread_stat();
                if before == after {
                    assert_eq!(
                        current, before,
                        "the CPU read is not the one the kernel reports"
                    );
                    if !agreed_on.contains(&current) {
                        agreed_on.push(current);
                    }
                }
            }
            assert!(
                agreed_on.len() >= 2,
                "the CPU read agreed with the kernel's report on fewer than two CPUs: {agreed_on:?}"
            );
        });
    }
}
