//! What is reported of the slow paths a thread took.

/// The host's clocks count nanoseconds: how many make a second.
pub const NANOSECONDS_PER_SECOND: u64 = core::time::Duration::from_secs(1).as_nanos() as u64;

/// One slow path that was taken, reported so that it is never silent.
#[derive(Clone, Copy, Debug)]
pub struct Warning<'a> {
    /// The fixed name of the reason, such as "system call not implemented".
    pub reason: &'a str,
    /// How many times it has happened so far.
    pub count: u64,
    /// The guest address or the number concerned, if there is one.
    pub detail: u64,
}

/// The state of one named counter.
#[derive(Clone, Copy, Debug)]
pub struct CounterReading {
    pub reason: &'static str,
    /// The guest address or the number concerned, as in [`Warning::detail`]; one counter per value.
    pub detail: u64,
    pub count: u64,
    pub nanoseconds: u64,
}
