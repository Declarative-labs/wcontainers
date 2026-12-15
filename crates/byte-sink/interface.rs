#![no_std]

extern crate alloc;

mod foreign_implementation {
    #[path = "queue/implementation.rs"]
    mod queue;
    #[path = "slice/implementation.rs"]
    mod slice;
    #[path = "vector/implementation.rs"]
    mod vector;
}

use thiserror::Error;
use vstd::prelude::*;
use wcontainers_volatile_bytes::VolatileBytes;

verus! {

pub trait ByteSink {
    #[allow(reviewable::explicit_shared_error, reason = "`write` and `write_volatile` fail for the same reasons; only the buffer differs")]
    type Error;

    /// The bytes that the sink has written, in order.
    spec fn has_written(&self) -> Seq<u8>;

    /// The number of bytes that the sink can write in total, if it has a limit.
    spec fn capacity(&self) -> Option<nat>;

    /// Writes bytes from the start of the buffer, once, and returns the number of bytes written.
    fn write(&mut self, bytes: &[u8]) -> (written: Result<usize, Self::Error>)
        ensures
            written matches Ok(count) ==> final(self).has_written() == old(self).has_written()
                + bytes@.take(count as int),
            written matches Ok(count) ==> count == match old(self).capacity() {
                Some(capacity) => vstd::math::min(
                    capacity - old(self).has_written().len(),
                    bytes@.len() as int,
                ),
                None => bytes@.len() as int,
            },
            written is Err ==> final(self).has_written() == old(self).has_written(),
            final(self).capacity() == old(self).capacity(),
        no_unwind
    ;

    /// Writes bytes from the start of the volatile buffer, once, and returns the number of bytes written.
    fn write_volatile<Bytes: VolatileBytes>(&mut self, bytes: &Bytes) -> (written: Result<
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
                    &&& final(self).has_written() == old(self).has_written() + values
                },
            written matches Ok(count) ==> count == match old(self).capacity() {
                Some(capacity) => vstd::math::min(
                    capacity - old(self).has_written().len(),
                    bytes.spec_view_target().length as int,
                ),
                None => bytes.spec_view_target().length as int,
            },
            written is Err ==> final(self).has_written() == old(self).has_written(),
            final(self).capacity() == old(self).capacity(),
        no_unwind
    ;
}

#[derive(Debug, Error, PartialEq)]
#[verifier::external_derive]
pub enum BoundedSinkError<Error> {
    #[error("the sink takes no more bytes")]
    Closed,
    #[error("the sink can take no bytes now")]
    Full,
    #[error(transparent)]
    Failed(Error),
}

} // verus!
