#![no_std]

use vstd::prelude::*;
use wcontainers_delivery_order::DeliveryOrder;

verus! {

/// The delivery order where messages arrive in any order.
pub struct AnyOrder;

impl<Entry> DeliveryOrder<Entry> for AnyOrder {
    open spec fn must_precede(written: Seq<Entry>, earlier: nat, later: nat) -> bool {
        false
    }

    proof fn lemma_always_true(written: Seq<Entry>, earlier: nat, later: nat) {
    }
}

} // verus!
