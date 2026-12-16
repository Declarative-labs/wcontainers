#![no_std]

use vstd::prelude::*;
use wcontainers_delivery_count::DeliveryCount;

verus! {

/// The delivery count where each message arrives once or more.
pub struct AtLeastOnce;

impl DeliveryCount for AtLeastOnce {
    open spec fn minimum() -> nat {
        1
    }

    open spec fn maximum() -> Option<nat> {
        None
    }

    proof fn lemma_always_true() {
    }
}

} // verus!
