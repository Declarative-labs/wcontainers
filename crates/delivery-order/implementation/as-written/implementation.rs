#![no_std]

use vstd::prelude::*;
use wcontainers_delivery_order::DeliveryOrder;

verus! {

/// The delivery order where messages arrive as they were written.
pub struct AsWritten;

impl<Entry> DeliveryOrder<Entry> for AsWritten {
    open spec fn must_precede(written: Seq<Entry>, earlier: nat, later: nat) -> bool {
        earlier < later
    }

    proof fn lemma_always_true(written: Seq<Entry>, earlier: nat, later: nat) {
    }
}

} // verus!
