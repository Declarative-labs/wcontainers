#![no_std]

use vstd::prelude::*;
use wcontainers_delivery_count::DeliveryCount;

verus! {

/// The delivery count where each message arrives once or never.
pub struct AtMostOnce;

impl DeliveryCount for AtMostOnce {
    open spec fn minimum() -> nat {
        0
    }

    open spec fn maximum() -> Option<nat> {
        Some(1)
    }

    proof fn lemma_always_true() {
    }
}

} // verus!
