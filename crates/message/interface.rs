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

    broadcast proof fn lemma_always_true(&self)
        ensures
            #[trigger] self.length() > 0,
    ;

    // VERUS: a clause of a trait cannot call a function bounded by that trait, so the sum of the lengths is written out.
    broadcast proof fn lemma_deserialized_length(bytes: Seq<u8>)
        ensures
            #![trigger Self::deserialize(bytes)]
            Self::deserialize(bytes) matches Some(messages) ==> messages.fold_left(
                0nat,
                |sum: nat, message: Self| sum + message.length(),
            ) == bytes.len(),
    ;
}

#[cfg_attr(verus_keep_ghost, verifier::broadcast_use_by_default_when_this_crate_is_imported)]
pub broadcast group group_message_default {
    Message::lemma_always_true,
    Message::lemma_deserialized_length,
}

} // verus!
