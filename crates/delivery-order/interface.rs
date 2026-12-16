#![no_std]

use vstd::prelude::*;

verus! {

/// The order in which the written messages arrive.
pub trait DeliveryOrder<Entry> {
    /// Whether the message at `earlier` must arrive before the message at `later`, both positions in `written`.
    spec fn must_precede(written: Seq<Entry>, earlier: nat, later: nat) -> bool;

    broadcast proof fn lemma_always_true(written: Seq<Entry>, earlier: nat, later: nat)
        ensures
            #[trigger] Self::must_precede(written, earlier, later) ==> earlier < later,
    ;
}

#[cfg_attr(verus_keep_ghost, verifier::broadcast_use_by_default_when_this_crate_is_imported)]
pub broadcast group group_delivery_order_default {
    DeliveryOrder::lemma_always_true,
}

} // verus!
