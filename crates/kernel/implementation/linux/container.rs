//! Setting up the container: its root file system, the mounts a default Docker container has, and its
//! first process.

use crate::guest_machine::GuestMachine;
use alloc::boxed::Box;
use alloc::sync::Arc;
use alloc::vec;
use alloc::vec::Vec;
use wcontainers_executor::Executor;

use wcontainers_abi::{NANOSECONDS_PER_SECOND, PAGE_SIZE, Resume};

use crate::counters::reason;
use crate::credentials::{CapabilitySets, Credentials, DOCKER_CAPABILITY_SETS, ROOT_GID, ROOT_UID};
use crate::ends::{EndNumber, Standard};
use crate::file::{FdTable, OpenFile};
use crate::fs::dev::DOCKER_DEVICES;
use crate::fs::mounts::Mount;
use crate::fs::{
    self, Content, Directory, FileSystem, Kind, New, Node, Numbers, Regular, Time, encode_device,
};
use crate::linux::general::*;
use crate::linux::ptrace::sock_filter;
use crate::linux_extra::SIGNALS;
use crate::linux_extra::{ST_NODEV, ST_NOEXEC, ST_NOSUID, ST_RDONLY, ST_RELATIME, sched_attr};
use crate::loader::Image;
use crate::process::{Pid, Process, Thread, Tid, limits_from};
use crate::{Context, Errno, Kernel};

/// The permission bits, owner and time of a file added before the container starts.
#[derive(Clone, Copy, Debug)]
pub struct Attributes {
    /// Permission bits, with set-user, set-group and sticky bits.
    pub mode: u32,
    pub uid: u32,
    pub gid: u32,
    pub mtime_seconds: i64,
}

/// A file added to the root file system before the container starts, as an image's layers hold it.
#[derive(Clone, Copy, Debug)]
pub enum NewFile<'a> {
    Directory,
    Regular(&'a [u8]),
    Symlink(&'a [u8]),
    /// Another name for the file at this path, which must already exist.
    HardLink(&'a [u8]),
    CharacterDevice {
        major: u32,
        minor: u32,
    },
    BlockDevice {
        major: u32,
        minor: u32,
    },
    Fifo,
}

/// How the container's first process starts, as `docker run` gives it, its standard streams the
/// system's endpoints `E`.
#[derive(Clone, Copy, Debug)]
pub struct Start<'a, E> {
    pub path: &'a [u8],
    pub arguments: &'a [&'a [u8]],
    pub environment: &'a [&'a [u8]],
    pub working_directory: &'a [u8],
    pub hostname: &'a [u8],
    /// Supplementary groups of the first process.
    pub groups: &'a [u32],
    /// Where the file backend is mounted: `/` makes it the root file system, any other path a
    /// volume as `docker run -v` mounts one; none for a container without one, whose root is in
    /// memory.
    pub backend: Option<&'a [u8]>,
    /// What descriptors 0 to 2 are.
    pub standard: Standard<E>,
    /// The container's address-space size: one past the highest address its processes may use,
    /// at most [`crate::ARM64_ADDRESS_SPACE_BYTES`], the reference's; a larger one is cut to it,
    /// counted and warned of.
    pub address_space_bytes: u64,
    /// The memory size the guest is told (`/proc/meminfo`, `sysinfo`, tmpfs's limits).
    pub memory_bytes: u64,
    /// The highest address the executor can give a process now, if below the end of its address
    /// space; a request past it fails as out of memory and is announced as
    /// `System::on_process_outgrown`.
    pub ceiling: Option<u64>,
    /// What the container's configuration sets beyond its program.
    pub options: StartOptions<'a>,
}

/// What a container's configuration may set at its start beyond its program; the default is a
/// default Docker container's.
#[derive(Clone, Copy, Debug)]
pub struct StartOptions<'a> {
    /// The first process's user id, real, effective, saved and file system alike (`docker run
    /// --user`).
    pub user: wcontainers_kernel::UserId,
    /// Its group id, likewise.
    pub group: u32,
    /// Its file mode creation mask.
    pub umask: u32,
    /// Its resource limits that are not unlimited: resource, soft limit, hard limit.
    pub limits: &'a [(u32, u64, u64)],
    /// Whether no exec may give it more privileges (`--security-opt no-new-privileges`).
    pub no_new_privileges: bool,
    /// Its `oom_score_adj` (`--oom-score-adj`), also the least it may set without
    /// CAP_SYS_RESOURCE, as a write by the container's root before the program leaves it.
    pub oom_score_adj: i16,
    /// The container's NIS domain name (`--domainname`).
    pub domain_name: &'a [u8],
    /// The first process's capability sets (`--cap-add`, `--cap-drop`).
    pub capabilities: CapabilitySets,
    /// What filters its calls (`--security-opt seccomp`).
    pub seccomp: Seccomp<'a>,
    /// Its scheduling, as `sched_setattr` takes it; none keeps Linux's default.
    pub scheduler: Option<sched_attr>,
    /// Its I/O priority, as `ioprio_set` takes it.
    pub io_priority: u32,
    /// The processors it may run on (`execCPUAffinity`'s final set), as `sched_setaffinity` takes
    /// them: a bit for each processor, lowest first; none for every one.
    pub cpu_affinity: Option<&'a [u8]>,
    /// Its execution domain and flags, as `personality` takes them.
    pub personality: u32,
    /// The container's sysctls (`--sysctl`): each key, dotted, and the value written to its file.
    pub sysctls: &'a [(&'a str, &'a str)],
    /// Which of Docker's default mounts it has.
    pub mounts: &'a [DockerMount],
    /// A time namespace of its own with these offsets (`timeOffsets`); none keeps the machine's.
    pub time_offsets: Option<TimeOffsets>,
}

/// How far a time namespace's monotonic and boot time clocks are from the machine's
/// (`/proc/<pid>/timens_offsets`).
#[derive(Clone, Copy, Debug)]
pub struct TimeOffsets {
    pub monotonic: __kernel_timespec,
    pub boottime: __kernel_timespec,
}

impl TimeOffsets {
    /// The offset, in nanoseconds, of the clock `clock` (none for the others).
    pub(crate) fn of(offsets: Option<Self>, clock: u32) -> i64 {
        let Some(offsets) = offsets else {
            return 0;
        };
        let offset = match clock {
            CLOCK_MONOTONIC | CLOCK_MONOTONIC_RAW | CLOCK_MONOTONIC_COARSE => offsets.monotonic,
            CLOCK_BOOTTIME | CLOCK_BOOTTIME_ALARM => offsets.boottime,
            _ => return 0,
        };
        offset.tv_sec.saturating_mul(NANOSECONDS_PER_SECOND as i64) + offset.tv_nsec
    }

    /// `proc_timens_set_offset`'s checks of each offset against its clock reading `now`:
    /// nanoseconds below a second, and the clock's time with it from 0 to half of `KTIME_MAX`'s
    /// seconds.
    fn check(offset: __kernel_timespec, now: u64) -> Result<(), Errno> {
        let most = i64::MAX / NANOSECONDS_PER_SECOND as i64;
        if !(0..NANOSECONDS_PER_SECOND as i64).contains(&offset.tv_nsec) {
            return Err(Errno::EINVAL);
        }
        if !(-most..=most).contains(&offset.tv_sec) {
            return Err(Errno::ERANGE);
        }
        let seconds = (now / NANOSECONDS_PER_SECOND) as i64 + offset.tv_sec;
        let carried = (now % NANOSECONDS_PER_SECOND) as i64 + offset.tv_nsec;
        let seconds = seconds + carried / NANOSECONDS_PER_SECOND as i64;
        if !(0..=most / 2).contains(&seconds) {
            return Err(Errno::ERANGE);
        }
        Ok(())
    }
}

/// What answers a container's calls before Linux does.
#[derive(Clone, Copy, Debug)]
pub enum Seccomp<'a> {
    /// Docker's default profile.
    DockerProfile,
    /// Nothing (`seccomp=unconfined`).
    Unconfined,
    /// A classic BPF program, installed as the first process's own filter before its program runs.
    Filter(&'a [sock_filter]),
}

impl Default for StartOptions<'_> {
    fn default() -> Self {
        Self {
            user: wcontainers_kernel::UserId(ROOT_UID),
            group: ROOT_GID,
            umask: DOCKER_UMASK,
            limits: &crate::process::DOCKER_LIMITS,
            no_new_privileges: false,
            oom_score_adj: 0,
            domain_name: DOCKER_DOMAIN_NAME,
            capabilities: DOCKER_CAPABILITY_SETS,
            seccomp: Seccomp::DockerProfile,
            scheduler: None,
            io_priority: 0,
            cpu_affinity: None,
            personality: 0,
            sysctls: &[],
            mounts: &DOCKER_MOUNTS,
            time_offsets: None,
        }
    }
}

/// A mount a default Docker container has: where, its source, its file system's type and the
/// options Docker gives, as the mount table shows them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DockerMount {
    pub point: &'static str,
    pub source: &'static str,
    pub kind: &'static str,
    pub options: &'static str,
}

pub const PROC_MOUNT: DockerMount = DockerMount {
    point: "/proc",
    source: "proc",
    kind: "proc",
    options: "",
};
pub const DEV_MOUNT: DockerMount = DockerMount {
    point: "/dev",
    source: "tmpfs",
    kind: "tmpfs",
    options: "size=65536k,mode=755",
};
pub const DEVPTS_MOUNT: DockerMount = DockerMount {
    point: DEVPTS_PATH,
    source: "devpts",
    kind: "devpts",
    options: "gid=5,mode=620,ptmxmode=666",
};
pub const SYS_MOUNT: DockerMount = DockerMount {
    point: "/sys",
    source: "sysfs",
    kind: "sysfs",
    options: "",
};
pub const MQUEUE_MOUNT: DockerMount = DockerMount {
    point: "/dev/mqueue",
    source: "mqueue",
    kind: "mqueue",
    options: "",
};
pub const SHM_MOUNT: DockerMount = DockerMount {
    point: "/dev/shm",
    source: "shm",
    kind: "tmpfs",
    options: "size=65536k",
};

/// The mounts of a default Docker container besides its root and volumes, in Docker's order.
pub const DOCKER_MOUNTS: [DockerMount; 7] = [
    PROC_MOUNT,
    DEV_MOUNT,
    DEVPTS_MOUNT,
    SYS_MOUNT,
    crate::cgroup::MOUNT,
    MQUEUE_MOUNT,
    SHM_MOUNT,
];

/// The paths of Docker's read-only list, and of its masked list, that the container's file
/// systems have; Docker leaves out those a file system lacks.
pub const DOCKER_READ_ONLY_PATHS: [&str; 1] = ["/proc/sys"];
pub const DOCKER_MASKED_PATHS: [&str; 6] = [
    "/proc/interrupts",
    "/proc/kcore",
    "/proc/keys",
    "/proc/scsi",
    "/proc/timer_list",
    "/sys/firmware",
];

/// The index in [`DOCKER_MOUNTS`] (its length for a mount not there) of the first mount of
/// `mounts` this kernel cannot make as asked: one that is not Docker's, `/dev` left out (runc
/// would make the devices in the root file system), or one whose point lies in a mount of
/// Docker's left out (runc would make the point there).
fn unmade_mount(mounts: &[DockerMount]) -> Option<usize> {
    let index_of = |mount: &DockerMount| DOCKER_MOUNTS.iter().position(|docker| docker == mount);
    if mounts.iter().any(|mount| index_of(mount).is_none()) {
        return Some(DOCKER_MOUNTS.len());
    }
    if !mounts.contains(&DEV_MOUNT) {
        return index_of(&DEV_MOUNT);
    }
    mounts
        .iter()
        .find(|mount| {
            DOCKER_MOUNTS.iter().any(|outer| {
                !mounts.contains(outer)
                    && mount.point.strip_prefix(outer.point).is_some_and(|below| {
                        below.as_bytes().first() == Some(&crate::fs::PATH_SEPARATOR)
                    })
            })
        })
        .and_then(index_of)
}

/// The mode of a directory everyone may make files in but remove only their own (`/tmp`'s, and
/// Docker's `/dev/shm` and `/dev/mqueue`).
const STICKY_SHARED_MODE: u32 = 0o1777;

/// The file mode creation mask a default Docker container's first process starts with.
pub const DOCKER_UMASK: u32 = 0o022;

/// The NIS domain name of a container given none, as Linux names an unset one.
pub const DOCKER_DOMAIN_NAME: &[u8] = b"(none)";

/// Where the first process's descriptor 0 opens when it has no input.
pub const NULL_PATH: &str = "/dev/null";

/// Where the container's devpts is mounted.
pub const DEVPTS_PATH: &str = "/dev/pts";

/// The exit statuses `docker run` reports when the first program could not be started
/// (measured): a program not found, one it may not run, and anything else.
pub const EXIT_NOT_FOUND: i32 = 127;
pub const EXIT_NOT_RUNNABLE: i32 = 126;
pub const EXIT_START_FAILED: i32 = 125;

/// The wait status of a container whose first program could not be started, with the exit status
/// `docker run` reports.
fn start_failed(error: Errno) -> i32 {
    let status = match error {
        Errno::ENOENT => EXIT_NOT_FOUND,
        Errno::EACCES => EXIT_NOT_RUNNABLE,
        _ => EXIT_START_FAILED,
    };
    crate::wait::exited(status)
}

/// The container's start while it runs: what the first process starts with, and how far it got.
/// It runs again from where it got each time the backend answers, as a parked call does.
pub(crate) struct Starting {
    pid: Pid,
    path: Vec<u8>,
    arguments: Vec<Vec<u8>>,
    environment: Vec<Vec<u8>>,
    working_directory: Vec<u8>,
    standard: Standard<EndNumber>,
    /// Which of Docker's mounts it has.
    mounts: Vec<DockerMount>,
    /// Whether the mounts are made.
    mounted: bool,
}

/// One file of the root file system as it is now, for comparing what a container left behind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileRecord {
    pub path: Vec<u8>,
    /// Type and permission bits, as `st_mode`.
    pub mode: u32,
    pub uid: u32,
    pub gid: u32,
    /// A regular file's bytes or a symbolic link's target.
    pub contents: Vec<u8>,
    /// For devices, the device number.
    pub rdev: u64,
}

/// The root of the container's file system: an empty in-memory directory.
pub(crate) fn new_root(numbers: &mut Numbers) -> Node {
    let mut fs = numbers.file_system(Kind::Tmpfs, ST_RELATIME);
    // Its limits are tmpfs's defaults for the machine, set when the container starts.
    fs.space = Some(fs::Space::new(0, 0));
    let ino = numbers.ino();
    let root = fs::new_inode(
        fs,
        ino,
        New {
            mode: S_IFDIR | 0o755,
            uid: 0,
            gid: 0,
            rdev: 0,
            now: Time::default(),
            content: Content::Directory(Directory::new()),
            parent: None,
            name: Vec::new(),
        },
    )
    .expect("a new container's file systems have room");
    root.borrow_mut().place.mount_root = true;
    root
}

/// Adds a name for `node` in `directory`, keeping the link counts right.
fn link(directory: &Node, name: &[u8], node: Node) {
    let is_directory = node.borrow().is_directory();
    if is_directory {
        directory.borrow_mut().nlink += 1;
    }
    directory
        .borrow_mut()
        .directory_mut()
        .expect("directory")
        .insert(name, node);
}

/// Makes a new inode in a directory of a tmpfs.
#[allow(
    clippy::too_many_arguments,
    reason = "each is one attribute of the new inode"
)]
pub(crate) fn make(
    numbers: &mut Numbers,
    directory: &Node,
    name: &[u8],
    mode: u32,
    uid: u32,
    gid: u32,
    rdev: u64,
    now: Time,
    content: Content,
) -> Result<Node, Errno> {
    let fs = directory.borrow().fs.clone();
    let ino = numbers.ino();
    let node = fs::new_inode(
        fs,
        ino,
        New {
            mode,
            uid,
            gid,
            rdev,
            now,
            content,
            parent: Some(directory.clone()),
            name: name.to_vec(),
        },
    )?;
    link(directory, name, node.clone());
    Ok(node)
}

/// A new empty in-memory file system, mounted on a directory.
fn mount_tmpfs(
    numbers: &mut Numbers,
    on: &Node,
    mode: u32,
    now: Time,
    kind: Kind,
    flags: u32,
    space: Option<Arc<fs::Space>>,
) -> Node {
    let root = file_system_root(numbers, mode, now, kind, flags, space);
    fs::mount(on, &root);
    root
}

/// A new file system's root directory, not mounted anywhere.
fn file_system_root(
    numbers: &mut Numbers,
    mode: u32,
    now: Time,
    kind: Kind,
    flags: u32,
    space: Option<Arc<fs::Space>>,
) -> Node {
    let mut fs = numbers.file_system(kind, flags);
    fs.space = space;
    let ino = numbers.ino();
    fs::new_inode(
        fs,
        ino,
        New {
            mode: S_IFDIR | mode,
            uid: ROOT_UID,
            gid: ROOT_GID,
            rdev: 0,
            now,
            content: Content::Directory(Directory::new()),
            parent: None,
            name: Vec::new(),
        },
    )
    .expect("a new container's file systems have room")
}

/// The name in `/dev` of a mount Docker makes there.
fn name_in_dev(mount: DockerMount) -> &'static [u8] {
    &mount.point.as_bytes()[DEV_MOUNT.point.len() + 1..]
}

fn fs_of(node: &Node) -> FileSystem {
    node.borrow().fs.clone()
}

/// The file backend's mount at `path`: a FUSE file system that checks permissions itself and lets
/// every user in (`fuse_show_options`).
fn backend_mount(fs: FileSystem, path: &[u8]) -> Mount {
    Mount {
        fs,
        root: "/",
        point: path.to_vec(),
        source: "wcontainers",
        kind: "fuse",
        options: "user_id=0,group_id=0,default_permissions,allow_other",
        read_only_super: false,
    }
}

/// The root on the backend, shown as Docker shows a container's overlayfs root; the layers' paths
/// are the made-up machine's.
fn overlay_root_mount(fs: FileSystem) -> Mount {
    Mount {
        fs,
        root: "/",
        point: b"/".to_vec(),
        source: "overlay",
        kind: "overlay",
        options: "lowerdir=/var/lib/wcontainers/lower,upperdir=/var/lib/wcontainers/upper,\
                  workdir=/var/lib/wcontainers/work,nouserxattr",
        read_only_super: false,
    }
}

/// `/sys/kernel/mm/ksm` as the reference's kernel has it: same-page merging built but never
/// run (`run` 0, which a container's read-only /sys cannot change), so it merges nothing and
/// every count stays 0. The files, modes and values as measured.
const KSM_FILES: [(&[u8], bool, &str); 23] = [
    (b"advisor_max_cpu", true, "70\n"),
    (b"advisor_max_pages_to_scan", true, "30000\n"),
    (b"advisor_min_pages_to_scan", true, "500\n"),
    (b"advisor_mode", true, "[none] scan-time\n"),
    (b"advisor_target_scan_time", true, "200\n"),
    (b"full_scans", false, "0\n"),
    (b"general_profit", false, "0\n"),
    (b"ksm_zero_pages", false, "0\n"),
    (b"max_page_sharing", true, "256\n"),
    (b"pages_scanned", false, "0\n"),
    (b"pages_shared", false, "0\n"),
    (b"pages_sharing", false, "0\n"),
    (b"pages_skipped", false, "0\n"),
    (b"pages_to_scan", true, "100\n"),
    (b"pages_unshared", false, "0\n"),
    (b"pages_volatile", false, "0\n"),
    (b"run", true, "0\n"),
    (b"sleep_millisecs", true, "20\n"),
    (b"smart_scan", true, "1\n"),
    (b"stable_node_chains", false, "0\n"),
    (b"stable_node_chains_prune_millisecs", true, "2000\n"),
    (b"stable_node_dups", false, "0\n"),
    (b"use_zero_pages", true, "0\n"),
];

/// A file anyone may read and none write, as sysfs's counts are.
const COUNT_MODE: u32 = S_IRUSR | S_IRGRP | S_IROTH;

/// The mode of a sysfs file anyone may read, which its owner may write if it is a setting.
pub(crate) fn sys_mode(setting: bool) -> u32 {
    COUNT_MODE | if setting { S_IWUSR } else { 0 }
}
/// Each hugetlb size's counts and settings, all 0 as none is reserved.
const HUGE_PAGE_COUNTS: [(&[u8], bool); 5] = [
    (b"free_hugepages", false),
    (b"nr_hugepages", true),
    (b"nr_overcommit_hugepages", true),
    (b"resv_hugepages", false),
    (b"surplus_hugepages", false),
];
/// The size a hugetlb size's pages may be split into.
const DEMOTE_SIZE_FILE: &[u8] = b"demote_size";
/// A huge page size's directory is named for its size in KiB, between these.
const SIZE_DIRECTORY_PREFIX: &str = "hugepages-";
const SIZE_DIRECTORY_UNIT: &str = "kB";
const TRANSPARENT_HUGE_PAGE_DIRECTORY: &[u8] = b"transparent_hugepage";
const KHUGEPAGED_DIRECTORY: &[u8] = b"khugepaged";
/// The size of a PMD's huge page, the size transparent huge pages take by default.
const PMD_SIZE_FILE: &[u8] = b"hpage_pmd_size";
/// Each transparent huge page size's counts.
const STATS_DIRECTORY: &[u8] = b"stats";

/// Each transparent huge page size's settings: whether it is of anonymous memory only, and what
/// it reads for a PMD's size (which follows the top setting) and for the smaller ones (off).
const TRANSPARENT_SIZE_FILES: [(&[u8], bool, &str, &str); 2] = [
    (
        b"enabled",
        true,
        "always [inherit] madvise never\n",
        "always inherit madvise [never]\n",
    ),
    (
        b"shmem_enabled",
        false,
        "always [inherit] within_size advise never\n",
        "always inherit within_size advise [never]\n",
    ),
];

/// `/sys/kernel/mm/transparent_hugepage` as the reference's kernel has it, set to what this kernel
/// does: it never makes a transparent huge page, so every size is `never` and every count 0. The
/// files, modes and choices as measured.
const TRANSPARENT_HUGE_PAGE_FILES: [(&[u8], bool, &str); 5] = [
    (
        b"defrag",
        true,
        "always defer defer+madvise [madvise] never\n",
    ),
    (b"enabled", true, "always madvise [never]\n"),
    (
        b"shmem_enabled",
        true,
        "always within_size advise [never] deny force\n",
    ),
    (b"shrink_underused", true, "1\n"),
    (b"use_zero_page", true, "1\n"),
];

/// `/sys/kernel/mm/transparent_hugepage/khugepaged`: its settings as measured, nothing scanned or
/// collapsed.
const KHUGEPAGED_FILES: [(&[u8], bool, &str); 9] = [
    (b"alloc_sleep_millisecs", true, "60000\n"),
    (b"defrag", true, "1\n"),
    (b"full_scans", false, "0\n"),
    (b"max_ptes_none", true, "511\n"),
    (b"max_ptes_shared", true, "256\n"),
    (b"max_ptes_swap", true, "64\n"),
    (b"pages_collapsed", false, "0\n"),
    (b"pages_to_scan", true, "4096\n"),
    (b"scan_sleep_millisecs", true, "10000\n"),
];

/// The sizes of transparent huge pages the reference's kernel offers, in KiB: every power of two
/// from two pages to a PMD's.
const TRANSPARENT_HUGE_PAGE_SIZES: core::ops::RangeInclusive<u32> =
    (2 * wcontainers_abi::PAGE_SIZE / crate::hugetlb::KIB).trailing_zeros()
        ..=crate::hugetlb::DEFAULT_SIZE.trailing_zeros();

/// Each size's counts (`stats`), all 0, and whether each is of anonymous memory only.
const TRANSPARENT_HUGE_PAGE_STATS: [(&[u8], bool); 17] = [
    (b"anon_fault_alloc", true),
    (b"anon_fault_fallback", true),
    (b"anon_fault_fallback_charge", true),
    (b"nr_anon", true),
    (b"nr_anon_partially_mapped", true),
    (b"shmem_alloc", false),
    (b"shmem_fallback", false),
    (b"shmem_fallback_charge", false),
    (b"split", false),
    (b"split_deferred", true),
    (b"split_failed", false),
    (b"swpin", false),
    (b"swpin_fallback", false),
    (b"swpin_fallback_charge", false),
    (b"swpout", false),
    (b"swpout_fallback", false),
    (b"zswpout", false),
];

/// The mode of a sysfs directory.
const SYS_DIRECTORY_MODE: u32 = S_IFDIR | S_IRWXU | S_IRGRP | S_IXGRP | S_IROTH | S_IXOTH;

fn sys_directory(numbers: &mut Numbers, at: &Node, name: &[u8], now: Time) -> Node {
    make(
        numbers,
        at,
        name,
        SYS_DIRECTORY_MODE,
        ROOT_UID,
        ROOT_GID,
        crate::fs::NO_DEVICE,
        now,
        Content::Directory(Directory::new()),
    )
    .expect("a new container's file systems have room")
}

/// `/sys/fs/cgroup`: the container's cgroup ([`crate::cgroup`]), read-only on a writable file
/// system, its root numbered 1 as kernfs numbers roots.
/// sysfs's directories down to the cgroup mount's point, and the cgroup file system mounted
/// there when the container has that mount.
fn make_cgroup(numbers: &mut Numbers, sys: &Node, now: Time, mounted: bool) -> Option<Node> {
    // The directories below `/sys` on the way.
    let mut point = sys.clone();
    for name in crate::cgroup::MOUNT
        .point
        .as_bytes()
        .split(|byte| *byte == crate::fs::PATH_SEPARATOR)
        .skip(2)
    {
        point = sys_directory(numbers, &point, name, now);
    }
    if !mounted {
        return None;
    }
    let root = mount_tmpfs(
        numbers,
        &point,
        SYS_DIRECTORY_MODE & !S_IFMT,
        now,
        Kind::Cgroup2,
        ST_RDONLY | ST_NOSUID | ST_NODEV | ST_NOEXEC | ST_RELATIME,
        None,
    );
    root.borrow_mut().ino = 1;
    for (index, (name, setting, _)) in crate::cgroup::FILES.iter().enumerate() {
        make(
            numbers,
            &root,
            name.as_bytes(),
            S_IFREG | sys_mode(*setting),
            ROOT_UID,
            ROOT_GID,
            crate::fs::NO_DEVICE,
            now,
            Content::Proc(crate::fs::proc::Entry::Cgroup(index)),
        )
        .expect("a new container's file systems have room");
    }
    Some(root)
}

/// `/sys/kernel/mm`: `hugepages`, a directory per huge page size, none of them ever reserved, as
/// in a default container, where `/proc/sys/vm` cannot be written (write-only `demote` is left
/// out); and `ksm` ([`KSM_FILES`]).
fn make_memory_management(numbers: &mut Numbers, sys: &Node, now: Time) {
    let directory =
        |numbers: &mut Numbers, at: &Node, name: &[u8]| sys_directory(numbers, at, name, now);
    let file = |numbers: &mut Numbers, at: &Node, name: &[u8], mode: u32, text: &str| {
        make(
            numbers,
            at,
            name,
            S_IFREG | mode,
            ROOT_UID,
            ROOT_GID,
            crate::fs::NO_DEVICE,
            now,
            Content::Regular(Regular::with_bytes(text.as_bytes().to_vec())),
        )
        .expect("a new container's file systems have room");
    };
    // Every count here is of nothing.
    let none_counted = alloc::format!("{}\n", u64::MIN);
    let kernel = directory(numbers, sys, b"kernel");
    let mm = directory(numbers, &kernel, b"mm");
    let ksm = directory(numbers, &mm, b"ksm");
    for (name, setting, text) in KSM_FILES {
        file(numbers, &ksm, name, sys_mode(setting), text);
    }
    let huge = directory(numbers, &mm, b"hugepages");
    for (size, demotes_to) in crate::hugetlb::SIZES {
        let at = directory(numbers, &huge, size_directory(size).as_bytes());
        for (name, setting) in HUGE_PAGE_COUNTS {
            file(numbers, &at, name, sys_mode(setting), &none_counted);
        }
        if let Some(to) = demotes_to {
            let text = alloc::format!("{to}{SIZE_DIRECTORY_UNIT}\n");
            file(numbers, &at, DEMOTE_SIZE_FILE, sys_mode(true), &text);
        }
    }
    let transparent = directory(numbers, &mm, TRANSPARENT_HUGE_PAGE_DIRECTORY);
    for (name, setting, text) in TRANSPARENT_HUGE_PAGE_FILES {
        file(numbers, &transparent, name, sys_mode(setting), text);
    }
    let pmd_size = alloc::format!("{}\n", crate::hugetlb::DEFAULT_SIZE * crate::hugetlb::KIB);
    file(
        numbers,
        &transparent,
        PMD_SIZE_FILE,
        sys_mode(false),
        &pmd_size,
    );
    let khugepaged = directory(numbers, &transparent, KHUGEPAGED_DIRECTORY);
    for (name, setting, text) in KHUGEPAGED_FILES {
        file(numbers, &khugepaged, name, sys_mode(setting), text);
    }
    for shift in TRANSPARENT_HUGE_PAGE_SIZES {
        let size = 1u64 << shift;
        let at = directory(numbers, &transparent, size_directory(size).as_bytes());
        // Anonymous memory takes no size below four pages (`THP_ORDERS_ALL_ANON`).
        let anonymous = shift > *TRANSPARENT_HUGE_PAGE_SIZES.start();
        for (name, anonymous_only, pmd, smaller) in TRANSPARENT_SIZE_FILES {
            if anonymous || !anonymous_only {
                let text = if size == crate::hugetlb::DEFAULT_SIZE {
                    pmd
                } else {
                    smaller
                };
                file(numbers, &at, name, sys_mode(true), text);
            }
        }
        let stats = directory(numbers, &at, STATS_DIRECTORY);
        for (name, anonymous_only) in TRANSPARENT_HUGE_PAGE_STATS {
            if anonymous || !anonymous_only {
                file(numbers, &stats, name, sys_mode(false), &none_counted);
            }
        }
    }
}

/// The directory of a huge page size given in KiB, as hugetlb's and transparent huge pages' are
/// named.
fn size_directory(size: u64) -> alloc::string::String {
    let mut name = alloc::string::String::from(SIZE_DIRECTORY_PREFIX);
    name.push_str(&alloc::string::ToString::to_string(&size));
    name.push_str(SIZE_DIRECTORY_UNIT);
    name
}

/// The size Docker gives the tmpfs at `/dev` (runc's `size=65536k`) and at `/dev/shm` (its default
/// `--shm-size` of 64 MiB).
const DOCKER_TMPFS_BYTES: u64 = 64 << 20;

/// The directory at an absolute path in the root file system, made if missing.
fn directory_at(kernel: &mut Kernel, path: &[u8], now: Time) -> Node {
    let mut at = kernel.files.root.clone();
    for part in path
        .split(|byte| *byte == b'/')
        .filter(|part| !part.is_empty())
    {
        let existing = at
            .borrow()
            .directory()
            .and_then(|directory| directory.get(part));
        at = match existing {
            Some(node) => {
                let mounted = node.borrow().place.mounted.clone();
                mounted.unwrap_or(node)
            }
            None => make(
                &mut kernel.files.numbers,
                &at,
                part,
                S_IFDIR | 0o755,
                0,
                0,
                0,
                now,
                Content::Directory(Directory::new()),
            )
            .expect("a new container's file systems have room"),
        };
    }
    at
}

impl Kernel {
    /// Adds a file to the root file system before the container starts, as unpacking an image does.
    /// Directories above it must already exist. Adding a directory that exists sets its attributes.
    pub fn add_file(
        &mut self,
        path: &[u8],
        attributes: Attributes,
        file: NewFile<'_>,
    ) -> Result<(), wcontainers_kernel::errno::Errno> {
        assert!(
            self.init.is_none(),
            "files are added before the container starts"
        );
        let mut parent = self.files.root.clone();
        let parts: Vec<&[u8]> = path
            .split(|byte| *byte == b'/')
            .filter(|part| !part.is_empty() && *part != b".")
            .collect();
        let time = Time {
            seconds: attributes.mtime_seconds,
            nanoseconds: 0,
        };
        let Some((name, above)) = parts.split_last() else {
            let mut root = parent.borrow_mut();
            root.mode = S_IFDIR | (attributes.mode & 0o7777);
            root.uid = attributes.uid;
            root.gid = attributes.gid;
            root.mtime = time;
            root.atime = time;
            root.ctime = time;
            return Ok(());
        };
        for part in above {
            let next = parent
                .borrow()
                .directory()
                .and_then(|directory| directory.get(part))
                .ok_or(Errno::ENOENT)?;
            if !next.borrow().is_directory() {
                return Err(Errno::ENOTDIR.into());
            }
            parent = next;
        }
        let existing = parent.borrow().directory().expect("directory").get(name);
        let permissions = attributes.mode & 0o7777;
        if let Some(existing) = &existing {
            let mut inode = existing.borrow_mut();
            if matches!(file, NewFile::Directory) && inode.is_directory() {
                inode.mode = S_IFDIR | permissions;
                inode.uid = attributes.uid;
                inode.gid = attributes.gid;
                inode.mtime = time;
                inode.atime = time;
                inode.ctime = time;
                return Ok(());
            }
            return Err(Errno::EEXIST.into());
        }
        let (mode, rdev, content) = match file {
            NewFile::Directory => (S_IFDIR, 0, Content::Directory(Directory::new())),
            NewFile::Regular(bytes) => (
                S_IFREG,
                0,
                Content::Regular(Regular::with_bytes(bytes.to_vec())),
            ),
            NewFile::Symlink(target) => (S_IFLNK, 0, Content::Symlink(target.to_vec())),
            NewFile::HardLink(target) => {
                let node = self.with_root_walk(|walk, root| walk.resolve(root, target, false))?;
                if node.borrow().is_directory() {
                    return Err(Errno::EPERM.into());
                }
                node.borrow_mut().nlink += 1;
                link(&parent, name, node);
                return Ok(());
            }
            NewFile::CharacterDevice { major, minor } => {
                (S_IFCHR, encode_device(major, minor), Content::Special)
            }
            NewFile::BlockDevice { major, minor } => {
                (S_IFBLK, encode_device(major, minor), Content::Special)
            }
            NewFile::Fifo => (S_IFIFO, 0, Content::Special),
        };
        let permissions = if mode == S_IFLNK { 0o777 } else { permissions };
        make(
            &mut self.files.numbers,
            &parent,
            name,
            mode | permissions,
            attributes.uid,
            attributes.gid,
            rdev,
            time,
            content,
        )
        .expect("a new container's file systems have room");
        Ok(())
    }

    /// A walk from the root as root, for setting up.
    fn with_root_walk<R>(
        &self,
        f: impl FnOnce(&fs::Walk<'_>, &Node) -> Result<R, Errno>,
    ) -> Result<R, Errno> {
        let credentials = Credentials::container_root(Vec::new());
        let view = fs::proc::View {
            processes: &self.processes,
            threads: &self.threads,
            caller: 0,
            caller_thread: 0,
            fs: self.files.proc_fs.clone(),
            nsfs: self.files.nsfs.clone(),
            boot: self.boot,
            kept: &self.files.proc_kept,
            masked: &self.files.proc_masked,
            counters: &self.counters,
            docker_profile: self.docker_profile,
            time_offsets: self.time_offsets,
        };
        let walk = fs::Walk {
            root: &self.files.root,
            credentials: &credentials,
            proc: &view,
            internal: core::cell::Cell::new(false),
        };
        f(&walk, &self.files.root)
    }

    /// Every file of the root file system, not crossing into other mounts, in path order.
    pub fn root_files<C: Executor + 'static>(&self, cpu: &mut GuestMachine<C>) -> Vec<FileRecord> {
        let mut out = Vec::new();
        collect(cpu, &self.files.root, b"", &mut out);
        out.sort_by(|a, b| a.path.cmp(&b.path));
        out
    }

    /// Starts the container: makes the mounts a default Docker container has and runs its first
    /// process. With the root on the backend this waits for the backend's answers like any call,
    /// so it may still be going on when this returns; a start that fails ends the container, and
    /// [`Kernel::start_failure`] says why.
    pub fn start<S: crate::System, C: Executor + 'static>(
        &mut self,
        cpu: &mut GuestMachine<C>,
        system: &alloc::sync::Arc<S>,
        start: Start<'_, <S as wcontainers_system::StreamTransport>::Endpoint>,
    ) {
        assert!(self.init.is_none(), "the container has already started");
        let mut cx = Context::new(cpu, system, self.monotonic_offset);
        let wall = cx.host.realtime_nanoseconds();
        self.boot = Time::from_nanoseconds(wall);
        self.boot_monotonic = cx.monotonic();
        self.entry_now = self.boot_monotonic;
        self.wall_offset = wall.wrapping_sub(self.boot_monotonic);
        cx.random(&mut self.boot_id);
        cx.random(&mut self.files.generation_key);
        self.machine.memory_bytes = start.memory_bytes;
        let space = crate::memory::page_down(
            start
                .address_space_bytes
                .min(crate::ARM64_ADDRESS_SPACE_BYTES),
        );
        if space != start.address_space_bytes {
            self.counters.count(
                cx.host,
                crate::counters::reason::ADDRESS_SPACE_NARROWED,
                start.address_space_bytes,
            );
        }
        self.machine.address_space_bytes = space;
        // The ceiling is the highest address the executor can give, so it bounds its spaces.
        self.ceiling = start.ceiling.unwrap_or(space).min(space);
        cx.cpu.bound_spaces(self.ceiling);
        self.machine.lowest_tier_top = crate::memory::first_tier_top(self.ceiling);
        self.hostname = start.hostname.to_vec();
        self.domainname = start.options.domain_name.to_vec();
        self.docker_profile = matches!(start.options.seccomp, Seccomp::DockerProfile);
        self.profile_powers = start.options.capabilities.bounding;
        let standard = self.name_ends::<S>(start.standard);
        if let Some(path) = start.backend {
            self.mount_backend(path);
        }

        let credentials = Credentials::container_root(start.groups.to_vec())
            .with_ids(start.options.user.0, start.options.group)
            .without_new_privileges(start.options.no_new_privileges)
            .with_capabilities(start.options.capabilities);
        let pid = match credentials.as_ref().map_err(|error| *error) {
            Ok(_) => self.allocate_id(&mut cx),
            Err(error) => Err(error),
        };
        let pid = match pid {
            Ok(pid) => pid,
            Err(error) => {
                self.start_failure = Some(error);
                self.finished = Some(start_failed(error));
                self.close_unmade(&mut cx, &standard);
                return;
            }
        };
        let credentials = credentials.expect("checked before the id was taken");
        let root = self.files.root.clone();
        let process = Process {
            pid,
            parent: 0,
            parent_thread: 0,
            group: pid,
            session: pid,
            memory: wcontainers_abi::MemoryId(0),
            map: Arc::new(atomic_refcell::AtomicRefCell::new(
                crate::memory::AddressMap::new(
                    self.machine.address_space_bytes,
                    self.ceiling,
                    self.map_notes.clone(),
                ),
            )),
            threads: vec![pid],
            limits: limits_from(start.options.limits),
            executable: (root.clone(), Vec::new()),
            starting_stack: Default::default(),
            child_subreaper: false,
            thp_disable: 0,
            pending: Default::default(),
            away: Default::default(),
            exit_signal: SIGCHLD,
            ended: None,
            ended_leader: Default::default(),
            nproc_exceeded: false,
            pidfd: None,
            stopped: false,
            report: None,
            continued_unsent: false,
            next_timer: 0,
            ended_time: 0,
            children_time: 0,
            ended_system: 0,
            children_system: 0,
            children_maxrss: 0,
            peak_mapped: 0,
            started: cx.monotonic(),
            vdso: 0,
            embedder: None,
            execed: false,
            self_exec_id: 0,
            // What Docker's first process inherits (measured).
            coredump_filter: 0x23,
            oom_score_adj: start.options.oom_score_adj,
            oom_score_adj_min: start.options.oom_score_adj,
            terminal: None,
            terminal_old_group: None,
            actions: Arc::new(atomic_refcell::AtomicRefCell::new(
                [kernel_sigaction {
                    sa_handler_kernel: crate::linux_extra::SIG_DFL,
                    sa_flags: 0,
                    sa_restorer: 0,
                    sa_mask: kernel_sigset_t { sig: [0] },
                }; SIGNALS as usize],
            )),
        };
        self.processes.insert(pid, process);
        // Its CPU side thread is made once its program is loaded.
        let files = Arc::new(atomic_refcell::AtomicRefCell::new(FdTable::new(pid as u64)));
        let fs = Arc::new(atomic_refcell::AtomicRefCell::new(
            crate::process::FsContext {
                root: root.clone(),
                cwd: root.clone(),
                umask: start.options.umask,
            },
        ));
        let thread = Thread::new(pid, wcontainers_abi::ThreadId(0), files, fs, credentials);
        self.threads.insert(pid, thread);
        if let Err(error) = self.apply_start_options(&mut cx, pid, &start.options) {
            self.processes.remove(&pid);
            self.threads.remove(&pid);
            self.ids_let_go.push(pid);
            self.start_failure = Some(error);
            self.finished = Some(start_failed(error));
            self.close_unmade(&mut cx, &standard);
            return;
        }
        let owned = |strings: &[&[u8]]| strings.iter().map(|string| string.to_vec()).collect();
        self.starting = Some(Box::new(Starting {
            pid,
            path: start.path.to_vec(),
            arguments: owned(start.arguments),
            environment: owned(start.environment),
            working_directory: start.working_directory.to_vec(),
            standard,
            mounts: start.options.mounts.to_vec(),
            mounted: false,
        }));
        self.run_start(&mut cx);
        self.settle(&mut cx);
    }

    /// Gives the first process the values runc sets before its program runs, each as the
    /// process's own call would.
    fn apply_start_options<S: crate::System, C: Executor + 'static>(
        &mut self,
        cx: &mut Context<'_, S, C>,
        pid: Pid,
        options: &StartOptions<'_>,
    ) -> Result<(), Errno> {
        if let Some(index) = unmade_mount(options.mounts) {
            return Err(self.counters.refuse(
                cx.host,
                crate::counters::reason::MOUNT_NOT_BUILT,
                index as u64,
                Errno::EINVAL,
            ));
        }
        for (key, value) in options.sysctls {
            let path = crate::sysctl::path_of(key);
            if let Some(written) = self.ipc.limits.write(&path, value.as_bytes()) {
                written?;
                continue;
            }
            let index = crate::fs::proc::global_index(&path);
            let answer = if index.is_some() {
                Errno::EROFS
            } else {
                Errno::ENOENT
            };
            let detail = index.unwrap_or_else(crate::fs::proc::global_count) as u64;
            return Err(self.counters.refuse(
                cx.host,
                crate::counters::reason::SYSCTL_NOT_BUILT,
                detail,
                answer,
            ));
        }
        if let Some(offsets) = options.time_offsets {
            let now = cx.monotonic();
            TimeOffsets::check(offsets.monotonic, now)?;
            TimeOffsets::check(offsets.boottime, now)?;
            self.time_offsets = Some(offsets);
        }
        if let Some(attributes) = &options.scheduler {
            crate::syscall::set_own_schedule(self, pid, attributes)?;
        }
        crate::syscall::set_io_priority(self, cx, pid, options.io_priority)?;
        if let Some(mask) = options.cpu_affinity {
            crate::syscall::set_own_affinity(self, pid, mask)?;
        }
        crate::syscall::set_personality(self, cx, pid, options.personality)?;
        if let Seccomp::Filter(program) = options.seccomp {
            let filter = crate::seccomp::Filter::new(program.into())?;
            self.thread_mut(pid).filters.push(Arc::new(filter));
        }
        Ok(())
    }

    /// Why the container's start failed, once it has.
    pub fn start_failure(&self) -> Option<wcontainers_kernel::errno::Errno> {
        self.start_failure.map(Errno::to_known)
    }

    /// Whether `tid` is the first process's thread while the container starts.
    pub(crate) fn is_starting(&self, tid: Tid) -> bool {
        self.starting
            .as_ref()
            .is_some_and(|starting| starting.pid == tid)
    }

    /// Runs the container's start, the first time or again once the backend has answered: each
    /// part asks the backend as a call does, and a part done is not done again.
    pub(crate) fn run_start<S: crate::System, C: Executor + 'static>(
        &mut self,
        cx: &mut Context<'_, S, C>,
    ) {
        let Some(mut starting) = self.starting.take() else {
            return;
        };
        let pid = starting.pid;
        loop {
            self.begin_asking(pid);
            let result = if starting.mounted {
                self.start_first(cx, &starting).map(|()| true)
            } else {
                let points = self.directories(pid, b"/dev").and_then(|dev| {
                    let proc = self.directories(pid, b"/proc")?;
                    Ok((dev, proc, self.directories(pid, b"/sys")?))
                });
                points.map(|(dev, proc, sys)| {
                    self.make_mounts(&dev, &proc, &sys, &starting.mounts);
                    starting.mounted = true;
                    false
                })
            };
            self.end_asking(pid, result == Err(Errno::PARKED));
            // The first program did not fit below the ceiling: counted, with no hook, since its
            // process is announced only once its program is loaded.
            if self.map_notes.outgrown.take().is_some() {
                self.counters
                    .count(cx.host, reason::PROCESS_OUTGROWN, u64::from(__NR_execve));
            }
            match result {
                // The mounts are made: the first program's part asks afresh.
                Ok(false) => continue,
                Ok(true) => {}
                Err(Errno::PARKED) => self.starting = Some(starting),
                Err(error) => {
                    self.processes.remove(&pid);
                    self.threads.remove(&pid);
                    self.ids_let_go.push(pid);
                    self.start_failure = Some(error);
                    self.finished = Some(start_failed(error));
                    self.close_unmade(cx, &starting.standard);
                }
            }
            return;
        }
    }

    /// The directory at `path`, with each missing part made as runc makes mount points and the
    /// working directory (`MkdirAll` with mode 0755).
    fn directories(&mut self, pid: Pid, path: &[u8]) -> Result<Node, Errno> {
        let mut at = self.fs(pid).cwd.clone();
        if path.starts_with(b"/") {
            at = self.fs(pid).root.clone();
        }
        for part in path
            .split(|byte| *byte == b'/')
            .filter(|part| !part.is_empty())
        {
            at = match self.with_walk(pid, |walk, _| walk.resolve(&at, part, true)) {
                Err(Errno::ENOENT) if crate::fs::backend::remote(&at).is_some() => {
                    crate::fs::backend::mkdir(&at, part, 0o755, 0)?
                }
                Err(Errno::ENOENT) => make(
                    &mut self.files.numbers,
                    &at,
                    part,
                    S_IFDIR | 0o755,
                    0,
                    0,
                    0,
                    self.boot,
                    Content::Directory(Directory::new()),
                )?,
                found => found?,
            };
        }
        Ok(at)
    }

    /// Starts the first process: its working directory, its program loaded, then its standard
    /// descriptors on the ends named at start, as runc sets them up.
    fn start_first<S: crate::System, C: Executor + 'static>(
        &mut self,
        cx: &mut Context<'_, S, C>,
        starting: &Starting,
    ) -> Result<(), Errno> {
        let pid = starting.pid;
        let cwd = self.directories(pid, &starting.working_directory)?;
        if !cwd.borrow().is_directory() {
            return Err(Errno::ENOTDIR);
        }
        self.fs_mut(pid).cwd = cwd;
        let null = match starting.standard {
            Standard::Pipes { input: None, .. } => Some(self.with_walk(pid, |walk, process| {
                walk.resolve(&process.cwd, NULL_PATH.as_bytes(), true)
            })?),
            _ => None,
        };
        let program = crate::loader::open_program(self, cx.cpu, pid, &starting.path)?;
        // The strings in the order and room of Linux's `do_execveat_common`.
        let stack_limit = self.processes[&pid].limits[RLIMIT_STACK as usize].current;
        let mut room = crate::loader::ArgumentRoom::new(
            stack_limit,
            starting.arguments.len(),
            starting.environment.len(),
        )?;
        room.take(&starting.path)?;
        let environment = starting.environment.clone();
        let mut arguments = starting.arguments.clone();
        for string in environment.iter().chain(&arguments) {
            room.take(string)?;
        }
        room.first_argument(&mut arguments)?;
        let image = match crate::loader::load(
            self,
            cx,
            pid,
            &starting.path,
            program,
            arguments,
            environment,
            room,
        ) {
            Ok(image) => image,
            Err(crate::loader::Failed::Refused(error)) => return Err(error),
            // Past the point of no return the first process dies of SIGSEGV before it runs.
            Err(crate::loader::Failed::Fatal) => {
                self.processes.remove(&pid);
                self.threads.remove(&pid);
                self.ids_let_go.push(pid);
                self.init = Some(pid);
                self.finished = Some(SIGSEGV as i32);
                self.close_unmade(cx, &starting.standard);
                self.counters.flush(cx.host);
                return Ok(());
            }
        };
        // A start that waits for its ends loads its program again, and one that cannot make them
        // ends: either way the memory the program was loaded into goes, with the blocks it shows.
        if let Err(error) = self.standard_descriptors(cx, pid, starting.standard, null) {
            cx.cpu.drop_memory(image.memory);
            return Err(error);
        }
        let thread = match cx.cpu.make_thread(image.memory) {
            Ok(thread) => thread,
            Err(error) => {
                cx.cpu.drop_memory(image.memory);
                return Err(cx.cpu_error(error));
            }
        };
        self.thread_mut(pid).cpu = thread;
        self.install_image(cx, pid, pid, image);
        self.init = Some(pid);
        self.entry_now = cx.monotonic();
        self.make_runnable(pid, Resume::FromRegisters);
        Ok(())
    }

    /// Descriptors 0 to 2 of the first process on the ends named at start: pipes (with `/dev/null`
    /// as 0 when there is no input end) or a terminal's slave, the kernel holding the other sides.
    fn standard_descriptors<S: crate::System, C: Executor + 'static>(
        &mut self,
        cx: &mut Context<'_, S, C>,
        pid: Pid,
        standard: Standard<EndNumber>,
        null: Option<Node>,
    ) -> Result<(), Errno> {
        let limit = u64::MAX;
        let mut descriptors = Vec::new();
        match standard {
            Standard::Pipes {
                input,
                output,
                error,
            } => {
                descriptors.push(match (input, null) {
                    (Some(end), _) => self.end_pipe(cx, end, O_RDONLY),
                    (None, Some(null)) => OpenFile::new(
                        self.next_object(),
                        null,
                        O_RDWR | O_LARGEFILE,
                        NULL_PATH.into(),
                        0,
                    ),
                    (None, None) => {
                        unreachable!("the null device is found for a start with no input")
                    }
                });
                descriptors.push(self.end_pipe(cx, output, O_WRONLY));
                descriptors.push(self.end_pipe(cx, error, O_WRONLY));
            }
            Standard::Terminal { end, columns, rows } => {
                let size = winsize {
                    ws_row: rows,
                    ws_col: columns,
                    ws_xpixel: 0,
                    ws_ypixel: 0,
                };
                let (master, slave) = crate::syscall::tty::start_terminal(self, cx, pid, size)?;
                self.attach_end(cx, end, master);
                descriptors.extend([slave.clone(), slave.clone(), slave]);
            }
        }
        let mut files = self.files_mut(pid);
        for file in descriptors {
            files
                .add(file, false, 0, limit)
                .expect("space for the first descriptors");
        }
        Ok(())
    }

    /// A pipe for one standard descriptor: the side the guest gets (opened with `flags`), the end
    /// holding the other.
    fn end_pipe<S: crate::System, C: Executor + 'static>(
        &mut self,
        cx: &mut Context<'_, S, C>,
        end: EndNumber,
        flags: u32,
    ) -> crate::file::FileRef {
        let now = self.now(cx);
        let ino = self.files.numbers.ino();
        let pipe = fs::new_inode(
            self.files.pipe_fs.clone(),
            ino,
            New {
                mode: crate::syscall::pipe::MODE,
                uid: crate::credentials::ROOT_UID,
                gid: crate::credentials::ROOT_GID,
                rdev: 0,
                now,
                content: Content::Pipe(crate::pipe::Pipe::new()),
                parent: None,
                name: Vec::new(),
            },
        )
        .expect("a new container's file systems have space");
        let other = if flags == O_RDONLY {
            O_WRONLY
        } else {
            O_RDONLY
        };
        let guest = OpenFile::new(self.next_object(), pipe.clone(), flags, Vec::new(), 0);
        let held = OpenFile::new(self.next_object(), pipe.clone(), other, Vec::new(), 0);
        crate::syscall::pipe::attach(&pipe, &guest);
        crate::syscall::pipe::attach(&pipe, &held);
        self.attach_end(cx, end, held);
        guest
    }

    /// Replaces a process's program with a loaded image, as the last part of `execve` does.
    pub(crate) fn install_image<S: crate::System, C: Executor + 'static>(
        &mut self,
        cx: &mut Context<'_, S, C>,
        pid: Pid,
        tid: Tid,
        image: Image,
    ) {
        let thread = self.threads.get_mut(&tid).expect("thread");
        let process = self.processes.get_mut(&pid).expect("process");
        // The container's first program replaces no memory: its process has none yet.
        let first = self.init.is_none();
        let old_memory = core::mem::replace(&mut process.memory, image.memory);
        process.map.borrow().note_sharers_changed();
        process.map = Arc::new(atomic_refcell::AtomicRefCell::new(image.map));
        process.executable = image.executable;
        process.starting_stack = image.starting_stack;
        process.vdso = image.vdso;
        process.execed = true;
        process.self_exec_id += 1;
        // Dumpable unless a file could not be read or the ids differ, before or after (Linux's
        // `begin_new_exec` and `commit_creds`).
        let old = &thread.credentials;
        let new = &image.after.credentials;
        let lose_parent_death_signal = image.after.secure || new.loses_dumpable(old);
        process.map.borrow_mut().dumpable = image.readable
            && old.euid == old.uid
            && old.egid == old.gid
            && !new.loses_dumpable(old);
        if image.after.gained {
            thread.personality &= !crate::linux_extra::PER_CLEAR_ON_SETID;
        }
        // A program in secure mode starts with at most Linux's default stack limit (`_STK_LIM`).
        let stack = &mut process.limits[RLIMIT_STACK as usize];
        if image.after.secure && stack.current > crate::memory::STACK_LIMIT {
            stack.current = crate::memory::STACK_LIMIT;
        }
        thread.credentials = image.after.credentials;
        // New credentials (`commit_creds` in `begin_new_exec`).
        self.last_credentials += 1;
        thread.credentials.serial = self.last_credentials;
        // Handlers shared with another process are copied first (`unshare_sighand`).
        let actions = *process.actions.borrow();
        process.actions = Arc::new(atomic_refcell::AtomicRefCell::new(actions));
        for action in process.actions.borrow_mut().iter_mut() {
            if action.sa_handler_kernel != crate::linux_extra::SIG_IGN {
                action.sa_handler_kernel = crate::linux_extra::SIG_DFL;
            }
            action.sa_flags = 0;
            action.sa_restorer = 0;
            action.sa_mask = kernel_sigset_t { sig: [0] };
        }
        // The program's descriptor table is its own (`unshare_files`), less what closes on exec.
        self.unshare_files(tid);
        self.files_mut(tid).close_on_exec(pid);
        let thread = self.threads.get_mut(&tid).expect("thread");
        thread.set_name(&image.name);
        // The new program has not registered its area. A program in secure mode, or one whose ids
        // change, cannot be signalled by its parent's end.
        thread.rseq = None;
        if lose_parent_death_signal {
            thread.parent_death_signal = 0;
        }
        if !first {
            cx.cpu.drop_thread(thread.cpu);
            thread.cpu = cx
                .cpu
                .make_thread(image.memory)
                .expect("a thread on the new memory");
        }
        thread.clear_child_tid = 0;
        thread.robust_list = (0, 0);
        thread.alternate_stack = (0, 0, 0);
        cx.cpu.set_registers(thread.cpu, &image.registers);
        thread.resume = Resume::FromRegisters;
        // A `vfork` child gives its parent's memory back; any other old memory goes.
        self.release_vfork(tid);
        if !first && !self.memory_in_use_elsewhere(pid, old_memory) {
            cx.cpu.drop_memory(old_memory);
        }
        // A reader of the old program's memory that waits on a watch reads the new one.
        if !first {
            self.wake(crate::process::Channel::Watch(old_memory.0));
        }
        self.files_released(cx);
        crate::shared::release(self, cx);
        self.update_watching();
        let starting = self.starting_task.replace(tid);
        if first {
            self.announce_start(cx, pid, |system, process| {
                system.on_process_starting(process)
            });
        }
        self.announce(cx, pid, |system, process| {
            system.on_program_starting(process)
        });
        self.starting_task = starting;
    }

    /// A tmpfs's count, kept for the machine's memory in use.
    fn new_space(&mut self, max_blocks: u64, max_inodes: u64) -> Arc<fs::Space> {
        let space = fs::Space::new(max_blocks, max_inodes);
        self.files.spaces.push(space.clone());
        space
    }

    /// Mounts the file backend at `path`: as the root file system at `/`, with the root's options
    /// in Docker (`relatime`); elsewhere as Linux mounts a FUSE file system, with no set-user bits,
    /// devices or access times (the reference's mount options).
    fn mount_backend(&mut self, path: &[u8]) {
        use crate::linux_extra::{ST_NOATIME, ST_NODEV, ST_NOSUID};
        let is_root = path.iter().all(|byte| *byte == b'/');
        let flags = if is_root {
            ST_RELATIME
        } else {
            ST_NOSUID | ST_NODEV | ST_NOATIME
        };
        let kind = if is_root { Kind::Overlay } else { Kind::Fuse };
        let fs = self.files.numbers.file_system(kind, flags);
        let client = crate::fs::backend::Client::new(fs);
        let root = client.root();
        if is_root {
            root.borrow_mut().place.mount_root = true;
            self.files.root = root;
        } else {
            let point = directory_at(self, path, self.boot);
            fs::mount(&point, &root);
            self.files.mounts.push(backend_mount(fs_of(&root), path));
        }
        self.files.backend = Some(client);
    }

    /// The mounts of Docker's `made` and the device files `docker run` sets up, on the
    /// directories `/dev`, `/proc` and `/sys`.
    fn make_mounts(
        &mut self,
        dev_point: &Node,
        proc_point: &Node,
        sys_point: &Node,
        made: &[DockerMount],
    ) {
        let has = |mount: DockerMount| made.contains(&mount);
        let now = self.boot;
        // tmpfs's default limits are half the machine's pages, in pages and in inodes
        // (`shmem_default_max_blocks`, `shmem_default_max_inodes`); Docker mounts `/dev` and
        // `/dev/shm` with 64 MiB.
        let half = self.machine.memory_bytes / PAGE_SIZE / 2;
        let docker_size = DOCKER_TMPFS_BYTES / PAGE_SIZE;
        if let Some(space) = &self.files.root.borrow().fs.space {
            space.set_limits(half, half);
        }
        // Mount points are held while mounted, as Linux holds their dentries.
        self.files.mount_points.push(dev_point.clone());
        for (mount, point) in [(PROC_MOUNT, proc_point), (SYS_MOUNT, sys_point)] {
            if has(mount) {
                self.files.mount_points.push(point.clone());
            }
        }
        let dev_space = self.new_space(docker_size, half);
        let dev = mount_tmpfs(
            &mut self.files.numbers,
            dev_point,
            0o755,
            now,
            Kind::Tmpfs,
            ST_NOSUID,
            Some(dev_space),
        );
        // In runc's order, which a listing of `/dev` shows (newest first): the mount points in the
        // order of Docker's mounts, the devices, the `ptmx` link, then the standard links.
        for (mount, mode) in [
            (DEVPTS_MOUNT, 0o755),
            (MQUEUE_MOUNT, STICKY_SHARED_MODE),
            (SHM_MOUNT, STICKY_SHARED_MODE),
        ] {
            if !has(mount) {
                continue;
            }
            make(
                &mut self.files.numbers,
                &dev,
                name_in_dev(mount),
                S_IFDIR | mode,
                0,
                0,
                0,
                now,
                Content::Directory(Directory::new()),
            )
            .expect("a new container's file systems have room");
        }
        let mut null = None;
        for (name, major, minor) in DOCKER_DEVICES {
            let device = make(
                &mut self.files.numbers,
                &dev,
                name,
                S_IFCHR | 0o666,
                0,
                0,
                encode_device(*major, *minor),
                now,
                Content::Special,
            )
            .expect("a new container's file systems have room");
            if *name == b"null" {
                null = Some(device);
            }
        }
        let links: [(&[u8], &[u8]); 6] = [
            (b"ptmx", b"pts/ptmx"),
            (b"fd", b"/proc/self/fd"),
            (b"stdin", b"/proc/self/fd/0"),
            (b"stdout", b"/proc/self/fd/1"),
            (b"stderr", b"/proc/self/fd/2"),
            (b"core", b"/proc/kcore"),
        ];
        for (name, target) in links {
            make(
                &mut self.files.numbers,
                &dev,
                name,
                S_IFLNK | 0o777,
                0,
                0,
                0,
                now,
                Content::Symlink(target.to_vec()),
            )
            .expect("a new container's file systems have room");
        }
        let point_in_dev = |mount: DockerMount| {
            dev.borrow()
                .directory()
                .expect("dev")
                .get(name_in_dev(mount))
                .expect("the dev mount holds the points of Docker's mounts in it")
        };
        let shm = if has(SHM_MOUNT) {
            let shm_space = self.new_space(docker_size, half);
            Some(mount_tmpfs(
                &mut self.files.numbers,
                &point_in_dev(SHM_MOUNT),
                STICKY_SHARED_MODE,
                now,
                Kind::Tmpfs,
                ST_NOSUID | ST_NODEV | ST_NOEXEC | ST_RELATIME,
                Some(shm_space),
            ))
        } else {
            None
        };
        // The namespace's own mount of its queues (`mq_mnt`), whether or not `/dev/mqueue` shows
        // it.
        let mqueue_flags = ST_NOSUID | ST_NODEV | ST_NOEXEC | ST_RELATIME;
        let mqueue = if has(MQUEUE_MOUNT) {
            mount_tmpfs(
                &mut self.files.numbers,
                &point_in_dev(MQUEUE_MOUNT),
                STICKY_SHARED_MODE,
                now,
                Kind::Mqueue,
                mqueue_flags,
                None,
            )
        } else {
            file_system_root(
                &mut self.files.numbers,
                STICKY_SHARED_MODE,
                now,
                Kind::Mqueue,
                mqueue_flags,
                None,
            )
        };
        let mqueue_fs = fs_of(&mqueue);
        self.ipc.mqueue_root = Some(mqueue);
        let pts = if has(DEVPTS_MOUNT) {
            let pts = mount_tmpfs(
                &mut self.files.numbers,
                &point_in_dev(DEVPTS_MOUNT),
                0o755,
                now,
                Kind::Devpts,
                ST_NOSUID | ST_NOEXEC | ST_RELATIME,
                None,
            );
            let ptmx = make(
                &mut self.files.numbers,
                &pts,
                b"ptmx",
                S_IFCHR | 0o666,
                0,
                0,
                encode_device(5, 2),
                now,
                Content::Special,
            )
            .expect("a new container's file systems have room");
            // devpts numbers its root 1 and `ptmx` 2 (`devpts_fill_super`), each on its own device.
            pts.borrow_mut().ino = 1;
            ptmx.borrow_mut().ino = 2;
            Some(pts)
        } else {
            None
        };

        // sysfs, read-only as in a container without CAP_SYS_ADMIN, its root numbered 1.
        let sys = if has(SYS_MOUNT) {
            let sys = mount_tmpfs(
                &mut self.files.numbers,
                sys_point,
                0o555,
                now,
                Kind::Sysfs,
                ST_RDONLY | ST_NOSUID | ST_NODEV | ST_NOEXEC | ST_RELATIME,
                None,
            );
            sys.borrow_mut().ino = 1;
            make_memory_management(&mut self.files.numbers, &sys, now);
            Some(sys)
        } else {
            None
        };
        let cgroup = sys.as_ref().and_then(|sys| {
            make_cgroup(&mut self.files.numbers, sys, now, has(crate::cgroup::MOUNT))
        });

        let view = fs::proc::View {
            processes: &self.processes,
            threads: &self.threads,
            caller: 0,
            caller_thread: 0,
            fs: self.files.proc_fs.clone(),
            nsfs: self.files.nsfs.clone(),
            boot: self.boot,
            kept: &self.files.proc_kept,
            masked: &self.files.proc_masked,
            counters: &self.counters,
            docker_profile: self.docker_profile,
            time_offsets: self.time_offsets,
        };
        let proc_root = fs::proc::root(&view);
        if has(PROC_MOUNT) {
            fs::mount(proc_point, &proc_root);
        }

        // Docker's masks: `/dev/null` bound over the files of `/proc` that tell of the host, and
        // one empty read-only tmpfs over `/proc/scsi` and `/sys/firmware`.
        let null = null.expect("Docker's devices hold /dev/null");
        let mut empty_fs = self
            .files
            .numbers
            .file_system(Kind::Tmpfs, ST_RDONLY | ST_RELATIME);
        // Its one inode is held here once for each place it is mounted.
        let empty_space = self.new_space(1, 2);
        empty_fs.space = Some(empty_space.clone());
        let empty_ino = self.files.numbers.ino();
        let empty_root = |fs: FileSystem| {
            fs::new_inode(
                fs,
                empty_ino,
                New {
                    mode: S_IFDIR | STICKY_SHARED_MODE,
                    uid: 0,
                    gid: 0,
                    rdev: 0,
                    now,
                    content: Content::Directory(Directory::new()),
                    parent: None,
                    name: Vec::new(),
                },
            )
            .expect("an empty tmpfs has room for its root")
        };
        if let Some(sys) = &sys {
            let firmware = make(
                &mut self.files.numbers,
                sys,
                b"firmware",
                S_IFDIR | 0o755,
                0,
                0,
                0,
                now,
                Content::Directory(Directory::new()),
            )
            .expect("a new container's file systems have room");
            let firmware_root = empty_root(empty_fs.clone());
            fs::mount(&firmware, &firmware_root);
        }
        if has(PROC_MOUNT) {
            let scsi = empty_root(empty_fs.clone());
            {
                let mut inode = scsi.borrow_mut();
                inode.place.parent = Some(Arc::downgrade(&proc_root));
                inode.place.name = b"scsi".to_vec();
                inode.place.mount_root = true;
            }
            self.files.proc_masked = alloc::vec![
                (&b"interrupts"[..], null.clone()),
                (b"kcore", null.clone()),
                (b"keys", null.clone()),
                (b"scsi", scsi),
                (b"timer_list", null),
            ];
        }
        // `size=4k,nr_inodes=1`, the root filling it.
        empty_space.set_limits(1, 1);

        // Docker's order: the root, `/proc`, `/dev` and the mounts in it, the volumes (mounted
        // already), then `/proc/sys` again, read-only.
        let mount = |fs: FileSystem, point: &str, source, kind, options| Mount {
            fs,
            root: "/",
            point: point.as_bytes().to_vec(),
            source,
            kind,
            options,
            read_only_super: false,
        };
        let docker = |fs: FileSystem, made: DockerMount| {
            mount(fs, made.point, made.source, made.kind, made.options)
        };
        let root_fs = fs_of(&self.files.root);
        let root = if root_fs.kind == Kind::Overlay {
            overlay_root_mount(root_fs)
        } else {
            mount(root_fs, "/", "tmpfs", "tmpfs", "")
        };
        let volumes = core::mem::take(&mut self.files.mounts);
        let proc_fs = has(PROC_MOUNT).then(|| proc_root.borrow().fs.clone());
        let mqueue_fs = has(MQUEUE_MOUNT).then_some(mqueue_fs);
        let table = [
            (proc_fs, PROC_MOUNT),
            (Some(fs_of(&dev)), DEV_MOUNT),
            (pts.as_ref().map(fs_of), DEVPTS_MOUNT),
            (sys.as_ref().map(fs_of), SYS_MOUNT),
            (cgroup.as_ref().map(fs_of), crate::cgroup::MOUNT),
            (mqueue_fs, MQUEUE_MOUNT),
            (shm.as_ref().map(fs_of), SHM_MOUNT),
        ];
        self.files.mounts = alloc::vec![root];
        for (fs, made) in table {
            if let Some(fs) = fs {
                self.files.mounts.push(Mount {
                    read_only_super: made == SYS_MOUNT,
                    ..docker(fs, made)
                });
            }
        }
        self.files.mounts.extend(volumes);
        // Docker's paths in a file system the container does not mount are left alone, as runc
        // leaves a path that is not there.
        let mounted = |point: &str| made.iter().any(|mount| point.starts_with(mount.point));
        for point in DOCKER_READ_ONLY_PATHS
            .into_iter()
            .filter(|point| mounted(point))
        {
            let below_proc = point
                .strip_prefix(PROC_MOUNT.point)
                .expect("Docker's read-only paths lie in the proc mount");
            let read_only = FileSystem {
                flags: self.files.proc_fs.flags | crate::linux_extra::ST_RDONLY,
                ..self.files.proc_fs.clone()
            };
            self.files.mounts.push(Mount {
                root: below_proc,
                ..docker(
                    read_only,
                    DockerMount {
                        point,
                        ..PROC_MOUNT
                    },
                )
            });
        }
        // A masked directory gets the empty read-only tmpfs, a masked file `/dev/null`.
        let dev_fs = fs_of(&dev);
        let null_below_dev = NULL_PATH
            .strip_prefix(DEV_MOUNT.point)
            .expect("the null device lies in the dev mount");
        for point in DOCKER_MASKED_PATHS
            .into_iter()
            .filter(|point| mounted(point))
        {
            let directory = point.starts_with(SYS_MOUNT.point)
                || self.files.proc_masked.iter().any(|(name, node)| {
                    point.as_bytes().ends_with(name) && node.borrow().is_directory()
                });
            self.files.mounts.push(if directory {
                Mount {
                    read_only_super: true,
                    ..mount(
                        empty_fs.clone(),
                        point,
                        "tmpfs",
                        "tmpfs",
                        "size=4k,nr_inodes=1",
                    )
                }
            } else {
                Mount {
                    root: null_below_dev,
                    ..docker(dev_fs.clone(), DockerMount { point, ..DEV_MOUNT })
                }
            });
        }
    }
}

fn collect<C: Executor + 'static>(
    cpu: &mut GuestMachine<C>,
    directory: &Node,
    path: &[u8],
    out: &mut Vec<FileRecord>,
) {
    let inode = directory.borrow();
    let Some(entries) = inode.directory() else {
        return;
    };
    for (name, node) in entries.iter() {
        let mut child_path = path.to_vec();
        child_path.push(b'/');
        child_path.extend_from_slice(name);
        let child = node.borrow();
        let contents = match &child.content {
            Content::Regular(file) => file.bytes(cpu),
            Content::Symlink(target) => target.clone(),
            _ => Vec::new(),
        };
        out.push(FileRecord {
            path: child_path.clone(),
            mode: child.mode,
            uid: child.uid,
            gid: child.gid,
            contents,
            rdev: child.rdev,
        });
        let is_mount_point = child.place.mounted.is_some();
        let is_directory = child.is_directory();
        drop(child);
        if is_directory && !is_mount_point && !Arc::ptr_eq(node, directory) {
            collect(cpu, node, &child_path, out);
        }
    }
}
