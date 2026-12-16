use vstd::prelude::*;
use wcontainers_internet_protocol_datagram::{InternetProtocolDatagram, MalformedDatagramError};
// VERUS: a build without Verus has no spec functions, so no import can name one: the crate is imported whole.
use wcontainers_internet_protocol_datagram::*;

use crate::Message;

verus! {

/// A datagram is a message whose bytes are `datagram_bytes`.
impl Message for InternetProtocolDatagram {
    type MalformedError = MalformedDatagramError;

    open spec fn deserialize(bytes: Seq<u8>) -> Option<Seq<InternetProtocolDatagram>> {
        datagrams_of(bytes)
    }

    open spec fn length(&self) -> nat {
        datagram_bytes(*self).len()
    }
}

} // verus!
