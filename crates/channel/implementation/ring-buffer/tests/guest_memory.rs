//! The smallest caller that writes guest memory a logical core lends into the channel: the ring copies the bytes once,
//! straight from the lent view into its storage, with no buffer between.

use std::cell::Cell;
use std::task::Waker;

use wcontainers_channel::Channel;
use wcontainers_channel_ring_buffer::{FullError, RingBufferChannel};
use wcontainers_logical_core::LogicalCore;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_shard::Access;

/// Lends the guest bytes at the address and writes them into the channel, which copies them from guest memory.
///
/// The channel's write buffer is one type, so it names the view of one borrow of the core: the channel lives no longer
/// than that borrow.
#[expect(dead_code, reason = "only the compiler checks it: no logical core implementation exists to call it with")]
fn write_guest_bytes<'core, Memory, Capabilities, Core>(
    core: &'core mut Core,
    address: u64,
    length: u64,
    channel: &mut RingBufferChannel<'_, Core::ReadOnlyBytes<'core>, Cell<Option<Waker>>>,
) -> Option<Result<usize, FullError>>
where
    Memory: wcontainers_memory::Memory,
    Capabilities: MemoryCapabilityTable<Memory>,
    Core: LogicalCore<Memory, Capabilities>,
{
    let bytes = core.borrow_for_read(address, length, Access::Read).ok()?;
    Some(channel.write(std::slice::from_ref(&bytes)))
}
