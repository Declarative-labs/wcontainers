#![no_std]

mod foreign_implementation {
    #[path = "byte/implementation.rs"]
    mod byte;
    #[path = "internet-protocol-datagram/implementation.rs"]
    mod internet_protocol_datagram;
}

use vstd::prelude::*;

verus! {

/// A message that a channel carries as bytes.
pub trait Message: Sized {
    type MalformedError;

    /// The messages, in order, that the bytes of one buffer are, if they are whole messages and nothing else.
    spec fn deserialize(bytes: Seq<u8>) -> Option<Seq<Self>>;

    /// The number of bytes that the message serializes to.
    spec fn length(&self) -> nat;
}

} // verus!
