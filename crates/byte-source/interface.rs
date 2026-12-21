#![no_std]

extern crate alloc;

mod foreign_implementation {
    #[path = "chain/implementation.rs"]
    mod chain;
    #[path = "queue/implementation.rs"]
    mod queue;
    #[path = "slice/implementation.rs"]
    mod slice;
}

use thiserror::Error;
use vstd::prelude::*;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_volatile_bytes::VolatileBytesMut;

verus! {

pub trait ByteSource {
    #[allow(reviewable::explicit_shared_error, reason = "`read` and `read_volatile` fail for the same reasons; only the buffer differs")]
    type Error;

    /// The values that each byte the source will produce may have, in order and with no byte after them, if it has an expectation.
    spec fn will_produce(&self) -> Option<Seq<Set<u8>>>;

    /// Whether a read of the source as it is now may fail with the error.
    spec fn is_applicable(&self, error: Self::Error) -> bool;

    /// Reads bytes into the start of the buffer, once, and returns the number of bytes read.
    fn read(&mut self, into: &mut [u8]) -> (read: Result<usize, Self::Error>)
        ensures
            final(into)@.len() == old(into)@.len(),
            read matches Ok(count) ==> {
                &&& count <= old(into)@.len()
                &&& old(self).will_produce() matches Some(expected) ==> {
                    &&& count == vstd::math::min(expected.len() as int, old(into)@.len() as int)
                    &&& forall|index: int|
                        0 <= index < count ==> (#[trigger] expected[index]).contains(
                            final(into)@[index],
                        )
                    &&& final(self).will_produce() == Some(expected.skip(count as int))
                }
                &&& old(self).will_produce() is None ==> final(self).will_produce() is None
                &&& final(into)@.skip(count as int) == old(into)@.skip(count as int)
            },
            old(self).will_produce() matches Some(expected) && expected.len() > 0 ==> read is Ok,
            old(self).will_produce() matches Some(expected) && expected.len() == 0 ==> read is Err,
            read matches Err(error) ==> old(self).is_applicable(error),
            read is Err ==> final(into)@ == old(into)@,
            read is Err ==> final(self).will_produce() == old(self).will_produce(),
        no_unwind
    ;

    /// Reads bytes into the volatile buffer from the offset on, once, and returns the number of bytes read.
    fn read_volatile<Bytes: VolatileBytesMut>(
        &mut self,
        into: &mut Bytes,
        memory_writer: &mut Bytes::MemoryWriter,
        into_offset: u64,
    ) -> (read: Result<u64, Self::Error>)
        requires
            into_offset <= old(into).spec_view_target().length,
            wcontainers_memory_write_logs::may_write_any(
                old(memory_writer).writer_state(),
                old(into).spec_view_target(),
                into_offset,
                old(into).spec_view_target().length - into_offset,
            ),
        ensures
            read matches Ok(count) ==> into_offset + count <= old(into).spec_view_target().length,
            final(into).spec_view_target() == old(into).spec_view_target(),
            read matches Ok(count) ==> exists|bytes: Seq<u8>|
                {
                    &&& bytes.len() == count
                    &&& old(self).will_produce() matches Some(expected) ==> {
                        &&& count == vstd::math::min(
                            expected.len() as int,
                            old(into).spec_view_target().length - into_offset,
                        )
                        &&& forall|index: int|
                            0 <= index < count ==> (#[trigger] expected[index]).contains(
                                bytes[index],
                            )
                        &&& final(self).will_produce() == Some(expected.skip(count as int))
                    }
                    &&& old(self).will_produce() is None ==> final(self).will_produce() is None
                    &&& #[trigger] wcontainers_memory_write_logs::writes_are_logged(
                        final(memory_writer).writer_state(),
                        old(memory_writer).writer_state(),
                        old(into).spec_view_target(),
                        into_offset,
                        bytes,
                    )
                },
            old(self).will_produce() matches Some(expected) && expected.len() > 0 ==> read is Ok,
            old(self).will_produce() matches Some(expected) && expected.len() == 0 ==> read is Err,
            read matches Err(error) ==> old(self).is_applicable(error),
            read is Err ==> final(memory_writer).writer_state() == old(memory_writer).writer_state(),
            read is Err ==> final(self).will_produce() == old(self).will_produce(),
        no_unwind
    ;
}

/// Whether the bytes are all that the source produces, each as expected.
pub open spec fn are_expected(will_produce: Option<Seq<Set<u8>>>, bytes: Seq<u8>) -> bool {
    &&& will_produce matches Some(expected)
    &&& bytes.len() == expected.len()
    &&& forall|index: int|
        0 <= index < bytes.len() ==> (#[trigger] expected[index]).contains(bytes[index])
}

#[derive(Debug, Error, PartialEq)]
#[verifier::external_derive]
pub enum BoundedSourceError<Error> {
    #[error("the source has ended and holds no more bytes")]
    Closed,
    #[error("the source holds no bytes now")]
    Empty,
    #[error(transparent)]
    Failed(Error),
}

} // verus!
