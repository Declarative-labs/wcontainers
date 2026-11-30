#![no_std]

extern crate alloc;

mod foreign_implementation {
    #[path = "queue/implementation.rs"]
    mod queue;
    #[path = "slice/implementation.rs"]
    mod slice;
}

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
            final(into).spec_view_target().length == old(into).spec_view_target().length,
            read matches Ok(count) ==> count <= old(into).spec_view_target().length,
    ;
}

} // verus!
