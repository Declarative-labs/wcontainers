use core::convert::Infallible;

use vstd::prelude::*;

use crate::Message;

verus! {

/// A byte is a message, so any bytes are whole messages.
impl Message for u8 {
    type MalformedError = Infallible;

    open spec fn deserialize(bytes: Seq<u8>) -> Option<Seq<u8>> {
        Some(bytes)
    }

    open spec fn length(&self) -> nat {
        1
    }
}

} // verus!
