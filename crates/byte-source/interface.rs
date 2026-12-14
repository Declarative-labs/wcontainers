#![no_std]

extern crate alloc;

mod foreign_implementation {
    #[path = "queue/implementation.rs"]
    mod queue;
    #[path = "slice/implementation.rs"]
    mod slice;
}

use thiserror::Error;
use vstd::prelude::*;
use wcontainers_volatile_bytes::VolatileBytesMut;

verus! {

/// A source of bytes.
pub trait ByteSource {
    type Error;

    /// Reads bytes into the start of the buffer, once, and returns the number of bytes read.
    fn read<Bytes: VolatileBytesMut>(&mut self, into: &mut Bytes) -> (read: Result<
        usize,
        Self::Error,
    >)
        ensures
            read matches Ok(count) ==> count <= old(into).spec_view_target().length,
            final(into).spec_view_target() == old(into).spec_view_target(),
            read matches Ok(count) ==> exists|bytes: Seq<u8>|
                bytes.len() == count && final(into).write_log_sequence() == old(
                    into,
                ).write_log_sequence() + #[trigger] wcontainers_volatile_bytes::writes_to(
                    old(into).spec_view_target(),
                    0,
                    bytes,
                ),
            read is Err ==> final(into).write_log_sequence() == old(into).write_log_sequence(),
        no_unwind
    ;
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
