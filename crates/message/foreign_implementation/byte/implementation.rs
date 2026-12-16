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

    proof fn lemma_always_true(&self) {
    }

    proof fn lemma_deserialized_length(bytes: Seq<u8>) {
        lemma_each_byte_counts_once(bytes);
    }
}

proof fn lemma_each_byte_counts_once(bytes: Seq<u8>)
    ensures
        bytes.fold_left(0nat, |sum: nat, message: u8| sum + message.length()) == bytes.len(),
    decreases bytes.len(),
{
    if bytes.len() > 0 {
        lemma_each_byte_counts_once(bytes.drop_last());
    }
}

} // verus!
