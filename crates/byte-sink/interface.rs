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

/// A sink of bytes.
pub trait ByteSink {
    type Error;

    /// Writes bytes from the start of the buffer, once, and returns the number of bytes written.
    fn write<Bytes: VolatileBytes>(&mut self, bytes: &Bytes) -> (written: Result<
        usize,
        Self::Error,
    >)
        ensures
            written matches Ok(count) ==> count <= bytes.spec_view_target().length,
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
