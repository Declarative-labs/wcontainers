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

    proof fn lemma_always_true(&self) {
    }

    proof fn lemma_deserialized_length(bytes: Seq<u8>) {
        if datagrams_of(bytes) is Some {
            lemma_lengths_add_up(datagrams_of(bytes)->0);
        }
    }
}

proof fn lemma_lengths_add_up(datagrams: Seq<InternetProtocolDatagram>)
    ensures
        datagrams.fold_left(
            0nat,
            |sum: nat, message: InternetProtocolDatagram| sum + message.length(),
        ) == datagrams.fold_left(
            Seq::<u8>::empty(),
            |before: Seq<u8>, datagram: InternetProtocolDatagram| before + datagram_bytes(datagram),
        ).len(),
    decreases datagrams.len(),
{
    if datagrams.len() > 0 {
        lemma_lengths_add_up(datagrams.drop_last());
    }
}

} // verus!
