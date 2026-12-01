#![no_std]

pub mod errno;
pub mod signal;
pub mod signal_information;

/// A [process or thread ID](https://man7.org/linux/man-pages/man3/pid_t.3type.html#:~:text=pid_t%20is%20a%20type).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TaskId(pub u32);

/// A Linux [user ID](https://man7.org/linux/man-pages/man3/pid_t.3type.html#:~:text=uid_t%20is%20a%20type).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct UserId(pub u32);
