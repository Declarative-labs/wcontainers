//! The process's map of its own addresses, which the reservation tests read.

/// The process's map of its own addresses, one line for each mapping.
///
/// <https://man7.org/linux/man-pages/man5/proc_pid_maps.5.html>
pub(crate) const MAPS: &str = "/proc/self/maps";
/// A mapping's permissions in [`MAPS`] when it allows nothing and is private, copied on write.
pub(crate) const PRIVATE_NOTHING: &str = "---p";

/// Returns the start and end of a line of the process's map.
pub(crate) fn addresses(line: &str) -> (u64, u64) {
    let range = line
        .split_whitespace()
        .next()
        .expect("a mapping's addresses");
    let (start, end) = range.split_once('-').expect("a start and an end");
    let parse = |address| u64::from_str_radix(address, 16).expect("a hexadecimal address");
    (parse(start), parse(end))
}

/// Returns the permissions of a line of the process's map.
pub(crate) fn permissions(line: &str) -> Option<&str> {
    line.split_whitespace().nth(1)
}
