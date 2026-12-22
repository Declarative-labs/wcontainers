//! A machine's accounting of its allocations behind one proof-only value every core opens for a step, with its proof.
#![no_std]

use vstd::invariant::{AtomicInvariant, InvariantPredicate, OpenInvariantCredit};
use vstd::prelude::*;
use vstd::resource::map::{GhostMapAuth, GhostPointsTo};
use vstd::resource::Loc;
use wcontainers_core_account::{AddressSpaceAccount, AllocationAccountingLoc, CoreAccount};
use wcontainers_machine_owned::CoreIndex;
use wcontainers_memory_write_logs::memory_allocation::MemoryAllocationIdentifier;

verus! {

/// The fraction of each allocation's ownership that an entry holds or that was placed.
// VERUS: the plain build keeps a proof-only type but erases the proof code that reads it, so the unread type is allowed.
#[allow(dead_code, reason = "only proof code reads it, and the plain build has none")]
type AllocationFractions = spec_fn(MemoryAllocationIdentifier) -> real;

/// A function from an entry's number to the fractions of every allocation that the entry holds.
// VERUS: the plain build keeps a proof-only type but erases the proof code that reads it, so the unread type is allowed.
#[allow(dead_code, reason = "only proof code reads it, and the plain build has none")]
type NumberedFractions = spec_fn(nat) -> AllocationFractions;

/// The fraction of the allocation that the first `length` entries hold together.
spec fn fraction_sum(
    entries: NumberedFractions,
    length: nat,
    allocation: MemoryAllocationIdentifier,
) -> real
    decreases length,
{
    if length == 0 {
        0real
    } else {
        entries((length - 1) as nat)(allocation) + fraction_sum(
            entries,
            (length - 1) as nat,
            allocation,
        )
    }
}

/// Whether the address spaces together hold, of each allocation, exactly what the logical cores placed in them: nothing is lost.
spec fn nothing_is_lost(
    placed_by_cores: NumberedFractions,
    cores: nat,
    held_by_address_spaces: NumberedFractions,
    address_spaces: nat,
) -> bool {
    forall|allocation: MemoryAllocationIdentifier| #[trigger]
        fraction_sum(placed_by_cores, cores, allocation) == fraction_sum(
            held_by_address_spaces,
            address_spaces,
            allocation,
        )
}

/// Where the proof-only maps of one accounting are.
// VERUS: the plain build keeps the fields of a proof-only struct but erases the proof code that reads them, so the unread fields are allowed.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
ghost struct EntriesLocations {
    /// The location of the address spaces' entries, which is the accounting's own.
    accounting: AllocationAccountingLoc,
    cores: Loc,
    listed_cores: Loc,
}

/// Every address space's and every logical core's entry of the accounting, as all cores reach them for one step.
// VERUS: the plain build keeps the fields of a proof-only struct but erases the proof code that reads them, so the unread fields are allowed.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
tracked struct Entries {
    /// What each address space holds, under how many address space accounts were made before its own.
    tracked address_spaces: GhostMapAuth<nat, AllocationFractions>,
    /// What each logical core placed, under its index.
    tracked cores: GhostMapAuth<CoreIndex, AllocationFractions>,
    /// The logical cores that have an account, in the order the accounts were made, under the one key there is.
    tracked listed_cores: GhostMapAuth<(), Seq<CoreIndex>>,
    ghost address_space_accounts_made: nat,
}

impl Entries {
    /// The logical cores that have an account, in the order the accounts were made.
    spec fn listed(self) -> Seq<CoreIndex> {
        self.listed_cores@.index(())
    }
}

/// What each address space holds, under how many address space accounts were made before its own.
spec fn held_by_address_space(address_spaces: Map<nat, AllocationFractions>) -> NumberedFractions {
    |number: nat| address_spaces.index(number)
}

/// What each logical core placed, under its position among the logical cores that have an account.
spec fn placed_by_core(
    cores: Map<CoreIndex, AllocationFractions>,
    listed: Seq<CoreIndex>,
) -> NumberedFractions {
    |position: nat| cores.index(listed[position as int])
}

/// The statement that is true of the entries whenever no step is in progress.
struct NothingIsLost;

impl InvariantPredicate<EntriesLocations, Entries> for NothingIsLost {
    closed spec fn inv(locations: EntriesLocations, entries: Entries) -> bool {
        &&& entries.address_spaces.id() == locations.accounting.0
        &&& entries.cores.id() == locations.cores
        &&& entries.listed_cores.id() == locations.listed_cores
        &&& entries.listed_cores@.contains_key(())
        &&& entries.listed().no_duplicates()
        &&& forall|core: CoreIndex| #[trigger]
            entries.cores@.contains_key(core) <==> entries.listed().contains(core)
        &&& forall|number: nat| #[trigger]
            entries.address_spaces@.contains_key(number) <==> number < entries.address_space_accounts_made
        &&& nothing_is_lost(
            placed_by_core(entries.cores@, entries.listed()),
            entries.listed().len(),
            held_by_address_space(entries.address_spaces@),
            entries.address_space_accounts_made,
        )
    }
}

/// The fraction of every allocation that a new entry holds: none.
spec fn no_fractions() -> AllocationFractions {
    |allocation: MemoryAllocationIdentifier| 0real
}

/// Shows that two numberings that agree on the first `length` entries have the same sum over them.
proof fn lemma_sum_of_same_entries(
    entries: NumberedFractions,
    others: NumberedFractions,
    length: nat,
    allocation: MemoryAllocationIdentifier,
)
    requires
        forall|number: nat|
            number < length ==> #[trigger] others(number)(allocation) == entries(number)(allocation),
    ensures
        fraction_sum(others, length, allocation) == fraction_sum(entries, length, allocation),
    decreases length,
{
    if length > 0 {
        lemma_sum_of_same_entries(entries, others, (length - 1) as nat, allocation);
    }
}

/// Shows that a numbering that differs from another in one of the first `length` entries has a sum that differs by that entry.
proof fn lemma_sum_after_update(
    entries: NumberedFractions,
    others: NumberedFractions,
    length: nat,
    changed: nat,
    allocation: MemoryAllocationIdentifier,
)
    requires
        changed < length,
        forall|number: nat|
            number < length && number != changed ==> #[trigger] others(number)(allocation)
                == entries(number)(allocation),
    ensures
        fraction_sum(others, length, allocation) == fraction_sum(entries, length, allocation)
            - entries(changed)(allocation) + others(changed)(allocation),
    decreases length,
{
    let last = (length - 1) as nat;
    if changed == last {
        lemma_sum_of_same_entries(entries, others, last, allocation);
    } else {
        lemma_sum_after_update(entries, others, last, changed, allocation);
    }
}

/// An address space's own entry of the accounting, with the value all entries are kept in.
#[allow(dead_code, reason = "only proof code reads the field, and the plain build has none")]
pub tracked struct AtomicInvariantAddressSpaceAccount {
    tracked entry: OwnAddressSpaceEntry,
}

/// A logical core's own entry of the accounting: what it placed in address spaces.
#[allow(dead_code, reason = "only proof code reads the field, and the plain build has none")]
pub tracked struct AtomicInvariantCoreAccount {
    tracked entry: OwnCoreEntry,
}

/// The entries of the accounting that every core reaches, with the right to list one more logical core.
// VERUS: the plain build keeps a proof-only struct but erases the proof code that makes and reads it, so the unused struct is allowed.
#[allow(dead_code, reason = "only proof code makes and reads it, and the plain build has none")]
tracked struct Accounting {
    tracked entries: &'static AtomicInvariant<EntriesLocations, Entries, NothingIsLost>,
    tracked listed_cores: GhostPointsTo<(), Seq<CoreIndex>>,
}

/// The right to an address space's entry of the accounting, with the entries every core reaches.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
tracked struct OwnAddressSpaceEntry {
    tracked entries: &'static AtomicInvariant<EntriesLocations, Entries, NothingIsLost>,
    tracked own: GhostPointsTo<nat, AllocationFractions>,
    /// The index of the logical core that owns the address space.
    ghost owning_core_index: CoreIndex,
}

/// The right to a logical core's entry of the accounting, with the entries every core reaches.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
tracked struct OwnCoreEntry {
    tracked entries: &'static AtomicInvariant<EntriesLocations, Entries, NothingIsLost>,
    tracked own: GhostPointsTo<CoreIndex, AllocationFractions>,
}

impl Accounting {
    #[verifier::type_invariant]
    spec fn is_consistent(self) -> bool {
        &&& self.entries.namespace()
            == wcontainers_core_account::allocation_accounting_namespace()
        &&& self.listed_cores.id() == self.entries.constant().listed_cores
    }
}

impl OwnAddressSpaceEntry {
    #[verifier::type_invariant]
    spec fn is_consistent(self) -> bool {
        &&& self.entries.namespace()
            == wcontainers_core_account::allocation_accounting_namespace()
        &&& self.own.id() == self.entries.constant().accounting.0
    }
}

impl OwnCoreEntry {
    #[verifier::type_invariant]
    spec fn is_consistent(self) -> bool {
        &&& self.entries.namespace()
            == wcontainers_core_account::allocation_accounting_namespace()
        &&& self.own.id() == self.entries.constant().cores
    }
}

impl Accounting {
    /// The accounting that this is.
    spec fn location(self) -> AllocationAccountingLoc {
        self.entries.constant().accounting
    }

    /// The logical cores that have an account in the accounting.
    spec fn cores_with_accounts(self) -> Set<CoreIndex> {
        self.listed_cores.value().to_set()
    }

    /// Makes the accounting of a machine in which no address space and no logical core has an account yet.
    proof fn new() -> (tracked accounting: Self)
        ensures
            accounting.cores_with_accounts() == Set::<CoreIndex>::empty(),
    {
        let tracked (address_spaces, _) = GhostMapAuth::<nat, AllocationFractions>::new(
            Map::empty(),
        );
        let tracked (cores, _) = GhostMapAuth::<CoreIndex, AllocationFractions>::new(Map::empty());
        let tracked (mut listed_cores, _) = GhostMapAuth::<(), Seq<CoreIndex>>::new(Map::empty());
        let tracked listed_cores_own = listed_cores.insert((), Seq::empty());
        let locations = EntriesLocations {
            accounting: AllocationAccountingLoc(address_spaces.id()),
            cores: cores.id(),
            listed_cores: listed_cores.id(),
        };
        let tracked entries = Entries {
            address_spaces,
            cores,
            listed_cores,
            address_space_accounts_made: 0,
        };
        let tracked entries = vstd::modes::tracked_static_ref(
            AtomicInvariant::new(
                locations,
                entries,
                wcontainers_core_account::allocation_accounting_namespace(),
            ),
        );
        let tracked accounting = Accounting { entries, listed_cores: listed_cores_own };
        assert(accounting.cores_with_accounts() =~= Set::<CoreIndex>::empty()) by {
            Seq::<CoreIndex>::empty().to_set_ensures();
        }
        accounting
    }

    /// Makes the logical core's account.
    proof fn new_core_account(
        tracked &mut self,
        core_index: CoreIndex,
        tracked credit: OpenInvariantCredit,
    ) -> (tracked account: AtomicInvariantCoreAccount)
        requires
            !old(self).cores_with_accounts().contains(core_index),
        ensures
            final(self).location() == old(self).location(),
            final(self).cores_with_accounts() == old(self).cores_with_accounts().insert(core_index),
            wcontainers_core_account::is_new_core_account(
                account,
                old(self).location(),
                core_index,
            ),
        opens_invariants [wcontainers_core_account::allocation_accounting_namespace()]
    {
        use_type_invariant(&*self);
        let tracked central = self.entries;
        let tracked mut made: Option<GhostPointsTo<CoreIndex, AllocationFractions>> = None;
        let listed = self.listed_cores.value();
        let listed_after = listed.push(core_index);
        listed.to_set_ensures();
        listed_after.to_set_ensures();
        assert(listed_after.to_set() =~= listed.to_set().insert(core_index)) by {
            assert forall|core: CoreIndex|
                listed_after.contains(core) <==> listed.contains(core) || core == core_index by {
                if listed.contains(core) {
                    let position = choose|position: int|
                        0 <= position < listed.len() && listed[position] == core;
                    assert(listed_after[position] == core);
                }
                assert(listed_after[listed.len() as int] == core_index);
            }
        }
        vstd::invariant::open_atomic_invariant_in_proof!(credit => central => entries => {
            self.listed_cores.agree(&entries.listed_cores);
            assert(entries.listed() == listed);
            assert(!listed.contains(core_index));
            let before = entries.cores@;
            let tracked own = entries.cores.insert(core_index, no_fractions());
            self.listed_cores.update(&mut entries.listed_cores, listed_after);
            assert(entries.listed() == listed_after);
            assert forall|allocation: MemoryAllocationIdentifier| #[trigger]
                fraction_sum(
                    placed_by_core(entries.cores@, listed_after),
                    listed_after.len(),
                    allocation,
                ) == fraction_sum(placed_by_core(before, listed), listed.len(), allocation) by {
                assert forall|position: nat| position < listed.len() implies #[trigger]
                    placed_by_core(entries.cores@, listed_after)(position)(allocation)
                    == placed_by_core(before, listed)(position)(allocation) by {
                    assert(listed.contains(listed[position as int]));
                    assert(listed_after[position as int] == listed[position as int]);
                }
                assert(placed_by_core(entries.cores@, listed_after)(listed.len())
                    == no_fractions());
                lemma_sum_of_same_entries(
                    placed_by_core(before, listed),
                    placed_by_core(entries.cores@, listed_after),
                    listed.len(),
                    allocation,
                );
            }
            assert forall|core: CoreIndex| #[trigger]
                entries.cores@.contains_key(core) <==> entries.listed().contains(core) by {
                assert(before.contains_key(core) <==> listed.contains(core));
                assert(listed_after.to_set().contains(core) <==> listed_after.contains(core));
            }
            assert forall|first: int, second: int|
                0 <= first < listed_after.len() && 0 <= second < listed_after.len() && first
                    != second implies listed_after[first] != listed_after[second] by {
                if first < listed.len() {
                    assert(listed.contains(listed[first]));
                }
                if second < listed.len() {
                    assert(listed.contains(listed[second]));
                }
            }
            made = Some(own);
        });
        AtomicInvariantCoreAccount {
            entry: OwnCoreEntry { entries: central, own: made.tracked_unwrap() },
        }
    }
}

impl AddressSpaceAccount for AtomicInvariantAddressSpaceAccount {
    closed spec fn accounting(&self) -> AllocationAccountingLoc {
        self.entry.entries.constant().accounting
    }

    closed spec fn owning_core_index(&self) -> CoreIndex {
        self.entry.owning_core_index
    }

    closed spec fn fraction(&self, allocation: MemoryAllocationIdentifier) -> real {
        self.entry.own.value()(allocation)
    }
}

impl CoreAccount for AtomicInvariantCoreAccount {
    type AddressSpaceAccount = AtomicInvariantAddressSpaceAccount;

    closed spec fn accounting(&self) -> AllocationAccountingLoc {
        self.entry.entries.constant().accounting
    }

    closed spec fn core_index(&self) -> CoreIndex {
        self.entry.own.key()
    }

    closed spec fn fraction_placed(&self, allocation: MemoryAllocationIdentifier) -> real {
        self.entry.own.value()(allocation)
    }

    proof fn new_address_space_account(
        tracked &self,
        tracked credit: OpenInvariantCredit,
    ) -> (tracked account: AtomicInvariantAddressSpaceAccount) {
        use_type_invariant(&self.entry);
        let tracked central = self.entry.entries;
        let tracked mut made: Option<GhostPointsTo<nat, AllocationFractions>> = None;
        vstd::invariant::open_atomic_invariant_in_proof!(credit => central => entries => {
            let number = entries.address_space_accounts_made;
            let before = entries.address_spaces@;
            let tracked own = entries.address_spaces.insert(number, no_fractions());
            entries.address_space_accounts_made = number + 1;
            assert forall|allocation: MemoryAllocationIdentifier| #[trigger]
                fraction_sum(
                    placed_by_core(entries.cores@, entries.listed()),
                    entries.listed().len(),
                    allocation,
                ) == fraction_sum(
                    held_by_address_space(entries.address_spaces@),
                    entries.address_space_accounts_made,
                    allocation,
                ) by {
                lemma_sum_of_same_entries(
                    held_by_address_space(before),
                    held_by_address_space(entries.address_spaces@),
                    number,
                    allocation,
                );
                assert(fraction_sum(
                    placed_by_core(entries.cores@, entries.listed()),
                    entries.listed().len(),
                    allocation,
                ) == fraction_sum(held_by_address_space(before), number, allocation));
            }
            made = Some(own);
        });
        AtomicInvariantAddressSpaceAccount {
            entry: OwnAddressSpaceEntry {
                entries: central,
                own: made.tracked_unwrap(),
                owning_core_index: self.entry.own.key(),
            },
        }
    }

    proof fn record_placed_fractions(
        tracked &mut self,
        tracked address_space: &mut AtomicInvariantAddressSpaceAccount,
        tracked credit: OpenInvariantCredit,
        placed: AllocationFractions,
    ) {
        use_type_invariant(&address_space.entry);
        use_type_invariant(&self.entry);
        address_space.entry.owning_core_index = self.entry.own.key();
        let tracked central = self.entry.entries;
        let held_before = address_space.entry.own.value();
        let placed_before = self.entry.own.value();
        let held_after = |allocation: MemoryAllocationIdentifier|
            held_before(allocation) + placed(allocation);
        let placed_after = |allocation: MemoryAllocationIdentifier|
            placed_before(allocation) + placed(allocation);
        vstd::invariant::open_atomic_invariant_in_proof!(credit => central => entries => {
            let address_spaces_before = entries.address_spaces@;
            let cores_before = entries.cores@;
            let listed = entries.listed();
            address_space.entry.own.agree(&entries.address_spaces);
            self.entry.own.agree(&entries.cores);
            let number = address_space.entry.own.key();
            let core = self.entry.own.key();
            assert(address_spaces_before.contains_key(number));
            assert(cores_before.contains_key(core));
            let position = choose|position: int|
                0 <= position < listed.len() && listed[position] == core;
            address_space.entry.own.update(&mut entries.address_spaces, held_after);
            self.entry.own.update(&mut entries.cores, placed_after);
            assert(entries.address_spaces@ =~= address_spaces_before.insert(number, held_after));
            assert(entries.cores@ =~= cores_before.insert(core, placed_after));
            assert forall|allocation: MemoryAllocationIdentifier| #[trigger]
                fraction_sum(placed_by_core(entries.cores@, listed), listed.len(), allocation)
                    == fraction_sum(
                    held_by_address_space(entries.address_spaces@),
                    entries.address_space_accounts_made,
                    allocation,
                ) by {
                lemma_sum_after_update(
                    held_by_address_space(address_spaces_before),
                    held_by_address_space(entries.address_spaces@),
                    entries.address_space_accounts_made,
                    number,
                    allocation,
                );
                lemma_sum_after_update(
                    placed_by_core(cores_before, listed),
                    placed_by_core(entries.cores@, listed),
                    listed.len(),
                    position as nat,
                    allocation,
                );
                assert(fraction_sum(placed_by_core(cores_before, listed), listed.len(), allocation)
                    == fraction_sum(
                    held_by_address_space(address_spaces_before),
                    entries.address_space_accounts_made,
                    allocation,
                ));
            }
        });
    }
}

} // verus!
