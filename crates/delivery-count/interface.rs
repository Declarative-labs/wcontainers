#![no_std]

use vstd::prelude::*;

verus! {

/// The number of times that each written message is allowed to arrive.
pub trait DeliveryCount {
    spec fn minimum() -> nat;

    spec fn maximum() -> Option<nat>;

    broadcast proof fn lemma_always_true()
        ensures
            #![trigger Self::maximum()]
            Self::maximum() matches Some(maximum) ==> Self::minimum() <= maximum,
    ;
}

#[cfg_attr(verus_keep_ghost, verifier::broadcast_use_by_default_when_this_crate_is_imported)]
pub broadcast group group_delivery_count_default {
    DeliveryCount::lemma_always_true,
}

} // verus!
