#![no_std]

use vstd::prelude::*;
use wcontainers_delivery_count::DeliveryCount;

verus! {

/// The delivery count where each message arrives any number of times.
pub struct AnyCount;

impl DeliveryCount for AnyCount {
    open spec fn minimum() -> nat {
        0
    }

    open spec fn maximum() -> Option<nat> {
        None
    }

    proof fn lemma_always_true() {
    }
}

} // verus!
