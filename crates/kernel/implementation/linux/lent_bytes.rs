//! The kernel reaches guest memory only through the bytes its executor lends: those of the stand-in the
//! kernel's tests run on meet the volatile bytes suite.

use wcontainers_executor::Executor;
use wcontainers_executor::memory_space::MemorySpace;
use wcontainers_executor_unicorn::space::UnicornBytes;
use wcontainers_executor_unicorn::standin::StandIn;

/// The first address lent, past the page at zero.
const START: u64 = 0x1_0000;

/// Returns bytes the stand-in lends over a new memory, all zero and `length` long, which it keeps for the whole test.
fn lent(length: u64) -> UnicornBytes<'static> {
    let stand_in: &'static StandIn = Box::leak(Box::new(StandIn::new()));
    let (memory, table) = stand_in.create_guest_memory().expect("a memory");
    // The table is the one holder of the memory's pages, which the bytes need for the whole test.
    Box::leak(Box::new(table));
    let memory = Box::leak(Box::new(memory));
    memory
        .borrow(START..START + length)
        .expect("the addresses lie inside the space")
}

wcontainers_volatile_bytes_conformance::tests!(lent(u64::from(u16::MAX)));
