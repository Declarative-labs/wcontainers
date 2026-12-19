#![no_std]

extern crate alloc;

mod foreign_implementation {
    #[path = "slice/implementation.rs"]
    mod slice;
    #[path = "vector/implementation.rs"]
    mod vector;
}

use vstd::prelude::*;
use wcontainers_sink::Sink;
use wcontainers_volatile_bytes::VolatileBytes;

verus! {

#[allow(reviewable::explicit_shared_error::Self::Error, reason = "`receive`, `write` and `write_volatile` fail for the same reasons; only the input differs")]
pub trait ByteSink: Sink<u8> {
    /// Writes bytes from the start of the buffer, once, and returns the number of bytes written.
    fn write(&mut self, bytes: &[u8]) -> (written: Result<usize, Self::Error>)
        ensures
            written matches Ok(count) ==> final(self).received() == old(self).received()
                + bytes@.take(count as int),
            written matches Ok(count) ==> count == match old(self).capacity() {
                Some(capacity) => vstd::math::min(
                    capacity - old(self).received().len(),
                    bytes@.len() as int,
                ),
                None => bytes@.len() as int,
            },
            written is Err ==> final(self).received() == old(self).received(),
            final(self).capacity() == old(self).capacity(),
        no_unwind
    ;

    /// Writes bytes from the start of the volatile buffer, once, and returns the number of bytes written.
    fn write_volatile(&mut self, bytes: &impl VolatileBytes) -> (written: Result<
        usize,
        Self::Error,
    >)
        ensures
            written matches Ok(count) ==> exists|values: Seq<u8>|
                {
                    &&& values.len() == count
                    &&& #[trigger] wcontainers_volatile_bytes::ever_holds(
                        bytes.spec_view_target(),
                        0,
                        values,
                    )
                    &&& final(self).received() == old(self).received() + values
                },
            written matches Ok(count) ==> count == match old(self).capacity() {
                Some(capacity) => vstd::math::min(
                    capacity - old(self).received().len(),
                    bytes.spec_view_target().length as int,
                ),
                None => bytes.spec_view_target().length as int,
            },
            written is Err ==> final(self).received() == old(self).received(),
            final(self).capacity() == old(self).capacity(),
        no_unwind
    ;
}

} // verus!
