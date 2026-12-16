#![no_std]

use vstd::prelude::*;
use wcontainers_delivery_count::DeliveryCount;

verus! {

/// The delivery count where each message arrives once.
pub struct ExactlyOnce;

impl DeliveryCount for ExactlyOnce {
    open spec fn minimum() -> nat {
        1
    }

    open spec fn maximum() -> Option<nat> {
        Some(1)
    }

    proof fn lemma_always_true() {
    }
}

} // verus!
