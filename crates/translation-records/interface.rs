#![no_std]

use vstd::prelude::*;

verus! {

/// The translated code that a caller already has, found by the guest address it is for.
// VERUS: no call of a closure in a function that may not panic, so the lookup is a trait.
pub trait TranslationRecords {
    /// The host address at which the translated code of each guest address starts.
    spec fn records(&self) -> Map<u64, u64>;

    /// Returns the host address at which the translated code of the guest address starts, if it finds one.
    fn find(&self, guest_address: u64) -> (host_address: Option<u64>)
        ensures
            host_address matches Some(found) ==> self.records().contains_key(guest_address)
                && self.records().index(guest_address) == found,
        no_unwind
    ;
}

} // verus!
