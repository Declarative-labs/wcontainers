// What each party has in hand, as the interface names it: the write logs of an allocation, which are its one central
// record, a fraction of its ownership, a fraction of one of its attachments, a destroyed attachment, a memory writer and
// a membership no memory writer holds. Each wraps the evidence of `allocation_logs.rs` and says it as plain data.
use vstd::prelude::*;
use vstd::resource::frac_opt::{Empty, Frac};
use vstd::resource::map::{GhostMapAuth, GhostPersistentPointsTo, GhostPointsTo};
use vstd::resource::Loc;
use wcontainers_memory_write_logs::allocation_ownership::*;
use wcontainers_memory_write_logs::memory_allocation::*;
use wcontainers_memory_write_logs::memory_writer::*;
use wcontainers_memory_write_logs::writer_policy::*;
use wcontainers_memory_write_logs::Coherence;

use crate::allocation_logs::*;
use crate::allocation_logs::{
    AllocationLogs, AllocationLogsIdentifier, Attachment, AttachmentFacts, AttachmentName,
    DestroyedAttachment, EndedMemoryWriters, MemoryWriter, OwnershipShare, WriterName,
};
use crate::log_core::*;
use crate::membership::*;
use crate::memory_allocation::KnownLogs;
use crate::shares::Name;

verus! {

broadcast use vstd::set::group_set_lemmas;

/// The one entry at an allocation's identity that names the locations of all its proof values, which every party has a copy of.
#[allow(dead_code, reason = "only proof code names the type, and the plain build has none")]
pub(crate) type Witness = GhostPersistentPointsTo<(), AllocationLogsIdentifier>;

/// Whether the entry is the one of the allocation.
pub(crate) open spec fn is_witness_of(
    witness: Witness,
    allocation: AllocationLogsIdentifier,
) -> bool {
    witness.id() == allocation.root.0 && witness.key() == () && witness.value() == allocation
}

/// Shows that two copies of the entry at one allocation's identity name the same locations.
pub(crate) proof fn lemma_witnesses_agree(tracked first: &Witness, tracked second: &Witness)
    requires
        first.id() == second.id(),
        first.key() == (),
        second.key() == (),
    ensures
        first.value() == second.value(),
{
    let tracked mut copy = first.duplicate();
    copy.intersection_agrees(second);
}

/// A fraction of one turn: a fraction of the one value made for it, whose location is the turn's identity.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct TurnToken {
    pub(crate) tracked value: Frac<AccessTurn>,
}

impl TurnToken {
    /// The turn that this is a fraction of.
    pub(crate) open spec fn turn(self) -> AccessTurnLoc {
        AccessTurnLoc(self.value.id())
    }

    /// How much of the turn this is, where 1 is all of it.
    pub(crate) open spec fn fraction(self) -> real {
        self.value.frac()
    }

    /// Splits off a fraction of the turn.
    pub(crate) proof fn split_to(tracked &mut self, fraction: real) -> (tracked given: Self)
        requires
            0real < fraction < old(self).fraction(),
        ensures
            final(self).turn() == old(self).turn(),
            final(self).fraction() == old(self).fraction() - fraction,
            given.turn() == old(self).turn(),
            given.fraction() == fraction,
    {
        TurnToken { value: self.value.split_to(fraction) }
    }

    /// Adds another fraction of the same turn to this one.
    pub(crate) proof fn combine(tracked &mut self, tracked other: Self)
        requires
            other.turn() == old(self).turn(),
        ensures
            final(self).turn() == old(self).turn(),
            final(self).fraction() == old(self).fraction() + other.fraction(),
    {
        let tracked TurnToken { value } = other;
        self.value.combine(value);
    }

    /// Shows that the fraction is positive and at most all of the turn.
    pub(crate) proof fn lemma_is_bounded(tracked &self)
        ensures
            0real < self.fraction() <= 1real,
    {
        self.value.bounded();
    }

    /// Shows that two fractions of one turn are at most all of it.
    pub(crate) proof fn lemma_is_bounded_with(tracked &mut self, tracked other: &Self)
        requires
            old(self).turn() == other.turn(),
        ensures
            *final(self) == *old(self),
            old(self).fraction() + other.fraction() <= 1real,
    {
        self.value.bounded_with(&other.value);
    }
}

/// The record at an attachment's identity, which names the attachment and of which every holder of its name has a copy.
#[allow(dead_code, reason = "only proof code names the type, and the plain build has none")]
pub(crate) type IdentityRecord = GhostPersistentPointsTo<(), AttachmentName>;

/// Whether the record is the one at the attachment's identity.
pub(crate) open spec fn is_record_of(record: IdentityRecord, name: AttachmentName) -> bool {
    record.id() == name.tag.identity && record.key() == () && record.value() == name
}

/// Whether each record is the one of the attachment it is under, and there is one under each of the names.
pub(crate) open spec fn records_cover(
    records: Map<AttachmentName, IdentityRecord>,
    names: Set<AttachmentName>,
) -> bool {
    &&& forall|name: AttachmentName| #[trigger]
        records.contains_key(name) ==> is_record_of(records.index(name), name)
    &&& forall|name: AttachmentName| #[trigger] names.contains(name) ==> records.contains_key(name)
}

/// Shows that two records at one identity name one attachment.
pub(crate) proof fn lemma_records_agree(
    tracked first: &IdentityRecord,
    tracked second: &IdentityRecord,
)
    requires
        first.id() == second.id(),
        first.key() == (),
        second.key() == (),
    ensures
        first.value() == second.value(),
{
    let tracked mut copy = first.duplicate();
    copy.intersection_agrees(second);
}

/// Shows that no attachment whose record is among the records has the identity of a new map of records, which is still empty.
pub(crate) proof fn lemma_identity_is_new(
    tracked records: &Map<AttachmentName, IdentityRecord>,
    names: Set<AttachmentName>,
    tracked identities: &GhostMapAuth<(), AttachmentName>,
)
    requires
        records_cover(*records, names),
        identities@ == Map::<(), AttachmentName>::empty(),
    ensures
        forall|name: AttachmentName| #[trigger]
            names.contains(name) ==> name.tag.identity != identities.id(),
{
    if exists|name: AttachmentName| names.contains(name) && name.tag.identity == identities.id() {
        let name = choose|name: AttachmentName|
            names.contains(name) && name.tag.identity == identities.id();
        records.tracked_borrow(name).agree(identities);
        assert(false);
    }
}

/// Shows that names that agree on identities still do with one more name whose identity none of them has.
pub(crate) proof fn lemma_identities_agree_with_new(
    names: Set<AttachmentName>,
    name: AttachmentName,
)
    requires
        identities_agree(names, names),
        forall|other: AttachmentName| #[trigger]
            names.contains(other) ==> other.tag.identity != name.tag.identity,
    ensures
        identities_agree(names.insert(name), names.insert(name)),
{
    assert forall|one: AttachmentName, two: AttachmentName| #[trigger]
        names.insert(name).contains(one) && #[trigger] names.insert(name).contains(two)
            && one.tag.identity == two.tag.identity implies one == two by {
        if one != name && two != name {
            assert(names.contains(one) && names.contains(two));
        } else if one != name {
            assert(names.contains(one));
        } else if two != name {
            assert(names.contains(two));
        }
    }
}

/// The identifiers of the attachments with the names.
pub(crate) open spec fn identifiers_of(names: Set<AttachmentName>) -> ISet<AllocationAttachment> {
    ISet::new(
        |identifier: AllocationAttachment|
            exists|name: AttachmentName| #[trigger]
                names.contains(name) && identifier_of(name) == identifier,
    )
}

/// Whether an attachment with a name of the first set and one with a name of the second set that have one identity are one attachment.
pub(crate) open spec fn identities_agree(
    first: Set<AttachmentName>,
    second: Set<AttachmentName>,
) -> bool {
    forall|one: AttachmentName, other: AttachmentName| #[trigger]
        first.contains(one) && #[trigger] second.contains(other) && one.tag.identity
            == other.tag.identity ==> one == other
}

/// Shows that the identifiers of the names are among those of other names exactly when the names are, when the two agree on identities.
pub(crate) proof fn lemma_identifiers_are_among(
    first: Set<AttachmentName>,
    second: Set<AttachmentName>,
)
    requires
        identities_agree(first, second),
    ensures
        identifiers_of(first).subset_of(identifiers_of(second)) == first.subset_of(second),
{
    if identifiers_of(first).subset_of(identifiers_of(second)) {
        assert forall|name: AttachmentName| first.contains(name) implies second.contains(name) by {
            assert(identifiers_of(first).contains(identifier_of(name)));
            let other = choose|other: AttachmentName|
                second.contains(other) && identifier_of(other) == identifier_of(name);
        }
    }
    if first.subset_of(second) {
        assert forall|identifier: AllocationAttachment|
            identifiers_of(first).contains(identifier) implies identifiers_of(second).contains(
            identifier,
        ) by {
            let name = choose|name: AttachmentName|
                first.contains(name) && identifier_of(name) == identifier;
            assert(second.contains(name));
        }
    }
}

/// Shows that the identifiers of two sets of names together are those of each set added.
pub(crate) proof fn lemma_identifiers_of_union(
    first: Set<AttachmentName>,
    second: Set<AttachmentName>,
)
    ensures
        identifiers_of(first.union(second)) == identifiers_of(first).union(identifiers_of(second)),
{
    assert forall|identifier: AllocationAttachment|
        identifiers_of(first.union(second)).contains(identifier) == identifiers_of(first).union(
            identifiers_of(second),
        ).contains(identifier) by {
        if identifiers_of(first.union(second)).contains(identifier) {
            let name = choose|name: AttachmentName|
                first.union(second).contains(name) && identifier_of(name) == identifier;
            if first.contains(name) {
                assert(identifiers_of(first).contains(identifier));
            } else {
                assert(identifiers_of(second).contains(identifier));
            }
        }
        if identifiers_of(first).contains(identifier) {
            let name = choose|name: AttachmentName|
                first.contains(name) && identifier_of(name) == identifier;
            assert(first.union(second).contains(name));
        }
        if identifiers_of(second).contains(identifier) {
            let name = choose|name: AttachmentName|
                second.contains(name) && identifier_of(name) == identifier;
            assert(first.union(second).contains(name));
        }
    }
    assert(identifiers_of(first.union(second)) =~= identifiers_of(first).union(
        identifiers_of(second),
    ));
}

/// Shows that the identifiers of names with one more are those of the names with one more.
pub(crate) proof fn lemma_identifiers_of_insert(names: Set<AttachmentName>, name: AttachmentName)
    ensures
        identifiers_of(names.insert(name)) == identifiers_of(names).insert(identifier_of(name)),
{
    assert forall|identifier: AllocationAttachment|
        identifiers_of(names.insert(name)).contains(identifier) == identifiers_of(names).insert(
            identifier_of(name),
        ).contains(identifier) by {
        if identifiers_of(names.insert(name)).contains(identifier) {
            let other = choose|other: AttachmentName|
                names.insert(name).contains(other) && identifier_of(other) == identifier;
            if other != name {
                assert(identifiers_of(names).contains(identifier));
            }
        }
        if identifiers_of(names).contains(identifier) {
            let other = choose|other: AttachmentName|
                names.contains(other) && identifier_of(other) == identifier;
            assert(names.insert(name).contains(other));
        }
        assert(names.insert(name).contains(name));
    }
    assert(identifiers_of(names.insert(name)) =~= identifiers_of(names).insert(
        identifier_of(name),
    ));
}

/// Shows that no names have no identifiers.
pub(crate) proof fn lemma_identifiers_of_empty()
    ensures
        identifiers_of(Set::<AttachmentName>::empty()) == ISet::<AllocationAttachment>::empty(),
{
    assert(identifiers_of(Set::<AttachmentName>::empty()) =~= ISet::<
        AllocationAttachment,
    >::empty());
}

/// What a fraction of the ownership says, as the interface's plain data.
pub(crate) open spec fn ownership_of(
    share: OwnershipShare,
    allocation: AllocationLogsIdentifier,
) -> AllocationOwnershipFraction {
    AllocationOwnershipFraction {
        allocation: share.data(),
        ownership_fraction: share.fraction(),
        attachments: identifiers_of(share.attachments()),
        destroyed: identifiers_of(share.ended()),
    }
}

/// The write logs of one allocation with the entry at its identity and the record of each attachment made of it.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct HiddenLogs {
    pub(crate) tracked logs: AllocationLogs,
    pub(crate) tracked witness: Witness,
    /// The record of each attachment ever made of the allocation.
    pub(crate) tracked records: Map<AttachmentName, IdentityRecord>,
}

impl HiddenLogs {
    /// Whether these are the write logs of the allocation, with every proof value where the entry at its identity says.
    pub(crate) open spec fn is_of(self, allocation: AllocationLogsIdentifier) -> bool {
        &&& self.logs.is_kept()
        &&& self.logs.id() == allocation
        &&& is_witness_of(self.witness, allocation)
        &&& self.logs.data().identifier.location == allocation.root
        &&& records_cover(self.records, self.logs.attachments_made())
        &&& identities_agree(self.logs.attachments_made(), self.logs.attachments_made())
    }
}

/// Shows that an attachment destroyed into a fraction of the ownership and one the memory writer saw destroyed at an exclusive checkpoint are one.
pub(crate) proof fn lemma_destroyed_identities_agree(
    tracked hidden: &HiddenLogs,
    tracked records: &Map<AttachmentName, IdentityRecord>,
    names: Set<AttachmentName>,
    ended: Set<AttachmentName>,
    tracked writer: &MemoryWriter,
)
    requires
        hidden.is_of(hidden.logs.id()),
        records_cover(*records, names),
        ended.subset_of(names),
        writer.is_kept(),
    ensures
        writer.is_checkpointed_in(hidden.logs.id()) ==> identities_agree(
            ended,
            writer.destroyed_at_exclusive_checkpoint(hidden.logs.id()),
        ),
{
    let allocation = hidden.logs.id();
    if writer.is_checkpointed_in(allocation) {
        hidden.logs.lemma_exclusive_step_saw_attachments_made(writer);
        let seen = writer.destroyed_at_exclusive_checkpoint(allocation);
        if exists|one: AttachmentName, other: AttachmentName|
            ended.contains(one) && seen.contains(other) && one.tag.identity == other.tag.identity
                && one != other {
            let (one, other) = choose|one: AttachmentName, other: AttachmentName|
                ended.contains(one) && seen.contains(other) && one.tag.identity
                    == other.tag.identity && one != other;
            assert(hidden.logs.attachments_made().contains(other));
            assert(names.contains(one));
            lemma_records_agree(records.tracked_borrow(one), hidden.records.tracked_borrow(other));
            assert(false);
        }
    }
}

/// The write logs of one allocation, which are its one central record, as the caller holds them.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct AllocationRecord {
    pub(crate) tracked hidden: HiddenLogs,
    pub(crate) ghost allocation: AllocationLogsIdentifier,
}

impl AllocationRecord {
    /// Whether these are the write logs of the allocation that the record names.
    pub(crate) open spec fn is_kept(self) -> bool {
        self.hidden.is_of(self.allocation)
    }

    /// Every writer's log, open or sealed, as it is right now.
    pub(crate) open spec fn logs(self) -> WriterEventLogs {
        self.hidden.logs.logs()
    }

    /// The identity of the allocation that these are the write logs of.
    pub(crate) open spec fn id(self) -> MemoryAllocationLoc {
        self.allocation.root
    }

    /// Returns a reference to the write-log primitive that these logs are.
    pub(crate) proof fn borrow_memory_write_logs(tracked &self) -> (tracked logs:
        &crate::KeptMemoryWriteLogs)
        ensures
            logs.logs@ == self.logs(),
    {
        &self.hidden.logs.core.primitive
    }
}

/// A fraction of one allocation's ownership, with the entry at the allocation's identity.
// VERUS: the plain build keeps the fields of a proof-only struct but erases the proof code that reads them, so the unread fields are allowed.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct OwnershipToken {
    pub(crate) tracked share: OwnershipShare,
    pub(crate) tracked witness: Witness,
    /// The record of each attachment that was made with this fraction.
    pub(crate) tracked records: Map<AttachmentName, IdentityRecord>,
}

impl OwnershipToken {
    /// The attachments that were made with this fraction, and those that ended into it.
    pub(crate) open spec fn names(self) -> Set<AttachmentName> {
        self.share.attachments().union(self.share.ended())
    }

    /// Whether the fraction and the entry at the allocation's identity are of one allocation.
    pub(crate) open spec fn is_kept(self) -> bool {
        let allocation = self.allocation();
        &&& records_cover(self.records, self.names())
        &&& identities_agree(self.names(), self.names())
        &&& is_witness_of(self.witness, allocation)
        &&& self.share.is_kept()
        &&& self.share.id() == allocation.ownership
        &&& self.share.data().identifier.location == allocation.root
        &&& forall|name: AttachmentName| #[trigger]
            self.share.attachments().contains(name) ==> name.tag.allocation == allocation
        &&& forall|name: AttachmentName| #[trigger]
            self.share.ended().contains(name) ==> name.tag.allocation == allocation
    }

    #[verifier::type_invariant]
    spec fn is_consistent(self) -> bool {
        self.is_kept()
    }

    /// The locations of the allocation's proof values.
    pub(crate) open spec fn allocation(self) -> AllocationLogsIdentifier {
        self.witness.value()
    }

    /// What this fraction of the ownership says.
    pub(crate) open spec fn view(self) -> AllocationOwnershipFraction {
        ownership_of(self.share, self.allocation())
    }

    /// Makes a new allocation with its writer policy, and returns all of its ownership and its write logs.
    pub(crate) proof fn new_allocation(
        allocation: MemoryAllocationIdentifier,
        policy: WriterPolicy,
    ) -> (tracked made: (Self, AllocationRecord))
        ensures
            made.1.is_kept(),
            made.1.id() == made.0@.allocation.identifier.location,
            made.1.logs() == WriterEventLogs::empty(),
            made.0@.ownership_fraction == 1real,
            made.0@.allocation.identifier == (MemoryAllocationIdentifier {
                location: made.0@.allocation.identifier.location,
                ..allocation
            }),
            made.0@.attachments == ISet::<AllocationAttachment>::empty(),
            made.0@.destroyed == ISet::<AllocationAttachment>::empty(),
            made.0@.allocation.policy_epoch == 0,
            made.0@.allocation.policy == policy,
            made.0@.allocation.policy_starting_values == allocation.initial_values(),
    {
        let tracked (mut registry, _) = GhostMapAuth::<(), AllocationLogsIdentifier>::new(
            Map::empty(),
        );
        let root = MemoryAllocationLoc(registry.id());
        let named = MemoryAllocationIdentifier { location: root, ..allocation };
        // TRUSTED: the Memory implementation gives bytes only for an allocation that it made itself.
        let tracked (logs, share) = AllocationLogs::new(root, named, policy);
        let identifier = logs.id();
        let tracked entry = registry.insert((), identifier);
        let tracked witness = entry.persist();
        let tracked hidden = HiddenLogs {
            logs,
            witness: witness.duplicate(),
            records: Map::tracked_empty(),
        };
        let tracked central = AllocationRecord { hidden, allocation: identifier };
        let tracked ownership = OwnershipToken { share, witness, records: Map::tracked_empty() };
        assert(ownership.names() =~= Set::<AttachmentName>::empty());
        lemma_identifiers_of_empty();
        assert(named.initial_values() =~= allocation.initial_values());
        (ownership, central)
    }

    /// Splits off the given fraction of the ownership, which agrees with the rest and is of no attachment.
    pub(crate) proof fn split_to(tracked &mut self, fraction: real) -> (tracked other: Self)
        requires
            0real < fraction < old(self)@.ownership_fraction,
        ensures
            final(self)@.allocation == old(self)@.allocation,
            other@.allocation == old(self)@.allocation,
            final(self)@.ownership_fraction == old(self)@.ownership_fraction - fraction,
            other@.ownership_fraction == fraction,
            final(self)@.attachments == old(self)@.attachments,
            other@.attachments == ISet::<AllocationAttachment>::empty(),
            final(self)@.destroyed == old(self)@.destroyed,
            other@.destroyed == ISet::<AllocationAttachment>::empty(),
            final(self).allocation() == old(self).allocation(),
            other.allocation() == old(self).allocation(),
            final(self).is_kept(),
            other.is_kept(),
    {
        use_type_invariant(&*self);
        let tracked share = self.share.split_to(fraction);
        let tracked other = OwnershipToken {
            share,
            witness: self.witness.duplicate(),
            records: Map::tracked_empty(),
        };
        assert(other.names() =~= Set::<AttachmentName>::empty());
        assert(self.names() =~= old(self).names());
        lemma_identifiers_of_empty();
        other
    }

    /// Shows that another fraction of the same allocation's ownership has its proof values at the same locations.
    proof fn lemma_is_of_same_allocation(tracked &self, tracked other: &Self)
        requires
            other@.allocation.identifier == self@.allocation.identifier,
        ensures
            other.allocation() == self.allocation(),
            self.is_kept(),
            other.is_kept(),
    {
        use_type_invariant(self);
        use_type_invariant(other);
        lemma_witnesses_agree(&self.witness, &other.witness);
    }

    /// Shows that two fractions of ownership that add to more than 1 are of two allocations.
    pub(crate) proof fn lemma_fractions_of_two_allocations(tracked &mut self, tracked other: &Self)
        requires
            old(self)@.ownership_fraction + other@.ownership_fraction > 1real,
        ensures
            *final(self) == *old(self),
            old(self)@.allocation.identifier.location != other@.allocation.identifier.location,
    {
        use_type_invariant(&*self);
        use_type_invariant(other);
        if self@.allocation.identifier.location == other@.allocation.identifier.location {
            lemma_witnesses_agree(&self.witness, &other.witness);
            self.share.lemma_fractions_are_bounded(&other.share);
            assert(false);
        }
    }

    /// Shows that the write logs of the allocation whose location this fraction names are the logs of its allocation.
    pub(crate) proof fn lemma_is_of_record(tracked &self, tracked central: &AllocationRecord)
        requires
            central.is_kept(),
            central.id() == self@.allocation.identifier.location,
        ensures
            central.allocation == self.allocation(),
            central.hidden.is_of(self.allocation()),
            self.is_kept(),
    {
        use_type_invariant(self);
        lemma_witnesses_agree(&central.hidden.witness, &self.witness);
    }

    /// Adds another fraction of the same allocation's ownership to this one, with the attachments made with it.
    pub(crate) proof fn combine(tracked &mut self, tracked other: Self)
        requires
            other@.allocation.identifier == old(self)@.allocation.identifier,
        ensures
            final(self)@.allocation == old(self)@.allocation,
            other@.allocation == old(self)@.allocation,
            final(self)@.ownership_fraction == old(self)@.ownership_fraction
                + other@.ownership_fraction,
            final(self)@.attachments == old(self)@.attachments.union(other@.attachments),
            final(self)@.destroyed == old(self)@.destroyed.union(other@.destroyed),
            final(self).allocation() == old(self).allocation(),
            final(self).is_kept(),
    {
        self.lemma_is_of_same_allocation(&other);
        let names = old(self).names();
        let other_names = other.names();
        // An attachment of each fraction with one identity is one attachment, as their records say.
        if exists|one: AttachmentName, two: AttachmentName|
            names.contains(one) && other_names.contains(two) && one.tag.identity == two.tag.identity
                && one != two {
            let (one, two) = choose|one: AttachmentName, two: AttachmentName|
                names.contains(one) && other_names.contains(two) && one.tag.identity
                    == two.tag.identity && one != two;
            lemma_records_agree(
                self.records.tracked_borrow(one),
                other.records.tracked_borrow(two),
            );
            assert(false);
        }
        let both = names.union(other_names);
        assert(identities_agree(both, both)) by {
            assert forall|one: AttachmentName, two: AttachmentName| #[trigger]
                both.contains(one) && #[trigger] both.contains(two) && one.tag.identity
                    == two.tag.identity implies one == two by {
                if names.contains(one) && names.contains(two) {
                } else if other_names.contains(one) && other_names.contains(two) {
                } else if names.contains(one) {
                    assert(other_names.contains(two));
                } else {
                    assert(names.contains(two) && other_names.contains(one));
                }
            }
        }
        assert(old(self).share.attachments().union(other.share.attachments()).union(
            old(self).share.ended().union(other.share.ended()),
        ) =~= both);
        let tracked OwnershipToken { share, witness, records } = other;
        self.records.tracked_union_prefer_right(records);
        self.share.combine(share);
        lemma_identifiers_of_union(old(self).share.attachments(), other.share.attachments());
        lemma_identifiers_of_union(old(self).share.ended(), other.share.ended());
    }

    /// Shows that two fractions of one allocation's ownership agree on its writer policy.
    pub(crate) proof fn lemma_fractions_agree(tracked &mut self, tracked other: &Self)
        requires
            old(self)@.allocation.identifier == other@.allocation.identifier,
        ensures
            *final(self) == *old(self),
            old(self)@.allocation == other@.allocation,
    {
        self.lemma_is_of_same_allocation(other);
        self.share.lemma_fractions_agree(&other.share);
    }
}

/// What a fraction of an attachment keeps beside its ownership: its fraction of the attachment, its record and the allocation's entry.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct AttachmentHold {
    /// The fraction of the evidence that the allocation is still attached, all of which destroying it takes.
    pub(crate) tracked fraction: Frac<Attachment>,
    pub(crate) tracked record: IdentityRecord,
    pub(crate) tracked witness: Witness,
    /// The evidence that the turn the policy named when the attachment was made is one needed in its address space.
    pub(crate) tracked needed: RelevantTurn,
}

impl AttachmentHold {
    /// Whether the fraction, the record and the entry are of the one attachment, whose name says the allocation's identifier.
    pub(crate) open spec fn is_kept(self) -> bool {
        let live = self.fraction.resource();
        &&& live.is_kept()
        &&& live.name().tag.fractions == self.fraction.id()
        &&& is_record_of(self.record, live.name())
        &&& is_witness_of(self.witness, live.allocation())
        &&& live.name().tag.identifier.location == live.allocation().root
        &&& self.needed.shows(live.name().tag.turn, live.address_space())
    }

    #[verifier::type_invariant]
    spec fn is_consistent(self) -> bool {
        self.is_kept()
    }
}

/// A fraction of one attachment of an allocation to an address space, with the fraction of the allocation's ownership it lends.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct AttachmentToken {
    pub(crate) tracked hold: AttachmentHold,
    pub(crate) tracked ownership: crate::OwnershipFractionToken,
}

impl AttachmentToken {
    /// Whether the attachment is one of the allocation whose ownership it has a fraction of, with its fractions and record where its name says.
    pub(crate) open spec fn is_kept(self) -> bool {
        let live = self.hold.fraction.resource();
        &&& self.hold.is_kept()
        &&& live.allocation() == self.ownership.token.allocation()
        &&& self.ownership.token.is_kept()
    }

    /// What this fraction of the attachment says.
    pub(crate) open spec fn view(self) -> AllocationAttachmentFraction {
        AllocationAttachmentFraction {
            identifier: identifier_of(self.hold.fraction.resource().name()),
            attachment_fraction: self.hold.fraction.frac(),
            ownership: self.ownership.token@,
        }
    }

    /// Shows that the fraction of the ownership inside is of the attachment's allocation when it says the attachment's identifier.
    pub(crate) proof fn lemma_is_kept(tracked &self)
        requires
            self@.owns_its_allocation(),
        ensures
            self.is_kept(),
    {
        use_type_invariant(&self.hold);
        use_type_invariant(&self.ownership.token);
        lemma_witnesses_agree(&self.hold.witness, &self.ownership.token.witness);
    }

    /// Shows that this is a positive fraction of the attachment, at most all of it, with a positive fraction of the ownership.
    pub(crate) proof fn lemma_always_true(tracked &self)
        ensures
            0real < self@.attachment_fraction <= 1real,
            0real < self@.ownership.ownership_fraction,
    {
        use_type_invariant(&self.hold);
        self.hold.fraction.bounded();
        use_type_invariant(&self.ownership.token);
        self.ownership.token.share.lemma_fraction_is_positive();
    }

    /// Attaches the allocation to the address space through bytes of the coherence, which makes every memory writer of that address space a writer of it.
    pub(crate) proof fn attach_subsequent(
        tracked central: &mut AllocationRecord,
        tracked ownership: OwnershipToken,
        address_space: AddressSpaceLoc,
        coherence: Coherence,
        tracked needed: RelevantTurn,
    ) -> (tracked attachment: Self)
        requires
            old(central).is_kept(),
            needed.shows(turn_of(ownership@.allocation.policy), address_space.0),
            old(central).id() == ownership@.allocation.identifier.location,
        ensures
            final(central).is_kept(),
            final(central).id() == old(central).id(),
            final(central).logs() == old(central).logs(),
            attachment@.attachment_fraction == 1real,
            attachment@.identifier.allocation == ownership@.allocation.identifier,
            attachment@.identifier.address_space == address_space,
            attachment@.identifier.coherence == coherence,
            !ownership@.attachments.contains(attachment@.identifier),
            attachment@.ownership == (AllocationOwnershipFraction {
                attachments: ownership@.attachments.insert(attachment@.identifier),
                ..ownership@
            }),
            attachment.is_kept(),
    {
        ownership.lemma_is_of_record(&*central);
        let names = ownership.names();
        let tracked OwnershipToken { mut share, witness, mut records } = ownership;
        let tracked empty = Empty::<Attachment>::new();
        let tracked (mut identities, _) = GhostMapAuth::<(), AttachmentName>::new(Map::empty());
        let identity = identities.id();
        lemma_identity_is_new(&records, names, &identities);
        let tracked live;
        let tracked record;
        let made = central.hidden.logs.attachments_made();
        lemma_identity_is_new(&central.hidden.records, made, &identities);
        live =
        central.hidden.logs.attach(&mut share, address_space.0, coherence, empty.id(), identity);
        lemma_identities_agree_with_new(made, live.name());
        record = identities.insert((), live.name()).persist();
        central.hidden.records.tracked_insert(live.name(), record.duplicate());
        let name = live.name();
        records.tracked_insert(name, record.duplicate());
        assert(share.attachments().union(share.ended()) =~= names.insert(name));
        lemma_identities_agree_with_new(names, name);
        let tracked hold = AttachmentHold {
            fraction: empty.put_resource(live),
            record,
            witness: witness.duplicate(),
            needed,
        };
        let tracked token = OwnershipToken { share, witness, records };
        lemma_identifiers_of_insert(ownership.share.attachments(), name);
        if ownership@.attachments.contains(identifier_of(name)) {
            let other = choose|other: AttachmentName|
                ownership.share.attachments().contains(other) && identifier_of(other)
                    == identifier_of(name);
            assert(names.contains(other));
        }
        let tracked attachment = AttachmentToken {
            hold,
            ownership: crate::OwnershipFractionToken { token },
        };
        attachment
    }

    /// Destroys the attachment, which takes all of it, and returns its fraction of the ownership with the attachment among the destroyed ones.
    pub(crate) proof fn destroy_attachment(
        tracked central: &mut AllocationRecord,
        tracked attachment: Self,
    ) -> (tracked destroyed_attachments: OwnershipToken)
        requires
            old(central).is_kept(),
            old(central).id() == attachment@.ownership.allocation.identifier.location,
            attachment@.owns_its_allocation(),
            attachment@.attachment_fraction == 1real,
        ensures
            final(central).is_kept(),
            final(central).id() == old(central).id(),
            final(central).logs() == old(central).logs(),
            destroyed_attachments@ == (AllocationOwnershipFraction {
                destroyed: attachment@.ownership.destroyed.insert(attachment@.identifier),
                ..attachment@.ownership
            }),
    {
        attachment.lemma_is_kept();
        attachment.ownership.token.lemma_is_of_record(&*central);
        let tracked AttachmentToken {
            hold: AttachmentHold { fraction, record, witness: _, needed: _ },
            ownership: crate::OwnershipFractionToken { token: ownership },
        } = attachment;
        // TRUSTED: every fraction of the attachment is in hand only once no core can still store through it.
        let tracked (live, _) = fraction.take_resource();
        use_type_invariant(&ownership);
        let name = live.name();
        let names = ownership.names();
        // An attachment of the fraction with the identity of this one is this one, as their records say.
        if exists|other: AttachmentName|
            names.contains(other) && other.tag.identity == name.tag.identity && other != name {
            let other = choose|other: AttachmentName|
                names.contains(other) && other.tag.identity == name.tag.identity && other != name;
            lemma_records_agree(ownership.records.tracked_borrow(other), &record);
            assert(false);
        }
        let tracked OwnershipToken { mut share, witness, mut records } = ownership;
        let tracked ended = central.hidden.logs.destroy_attachment(live);
        share.add_destroyed(ended);
        records.tracked_insert(name, record);
        let after = names.insert(name);
        assert(share.attachments().union(share.ended()) =~= after);
        assert(identities_agree(after, after)) by {
            assert forall|one: AttachmentName, two: AttachmentName| #[trigger]
                after.contains(one) && #[trigger] after.contains(two) && one.tag.identity
                    == two.tag.identity implies one == two by {
                if one != name && two != name {
                    assert(names.contains(one) && names.contains(two));
                } else if one != name {
                    assert(names.contains(one));
                } else if two != name {
                    assert(names.contains(two));
                }
            }
        }
        let tracked destroyed_attachments = OwnershipToken { share, witness, records };
        lemma_identifiers_of_insert(attachment.ownership.token.share.ended(), name);
        destroyed_attachments
    }

    /// Splits off the given fraction of the attachment with the given fraction of the allocation's ownership.
    pub(crate) proof fn split_to(
        tracked &mut self,
        fraction: real,
        ownership_fraction: real,
    ) -> (tracked other: Self)
        requires
            0real < fraction < old(self)@.attachment_fraction,
            0real < ownership_fraction < old(self)@.ownership.ownership_fraction,
        ensures
            final(self)@ == (AllocationAttachmentFraction {
                attachment_fraction: old(self)@.attachment_fraction - fraction,
                ownership: AllocationOwnershipFraction {
                    ownership_fraction: old(self)@.ownership.ownership_fraction
                        - ownership_fraction,
                    ..old(self)@.ownership
                },
                ..old(self)@
            }),
            other@ == (AllocationAttachmentFraction {
                attachment_fraction: fraction,
                ownership: AllocationOwnershipFraction {
                    ownership_fraction: ownership_fraction,
                    attachments: ISet::<AllocationAttachment>::empty(),
                    destroyed: ISet::<AllocationAttachment>::empty(),
                    ..old(self)@.ownership
                },
                ..old(self)@
            }),
    {
        use_type_invariant(&self.hold);
        let live = self.hold.fraction.resource();
        let tracked needed = self.hold.needed.duplicate(live.name().tag.turn, live.address_space());
        let tracked other_fraction = self.hold.fraction.split_to(fraction);
        let tracked other_ownership = self.ownership.token.split_to(ownership_fraction);
        AttachmentToken {
            hold: AttachmentHold {
                fraction: other_fraction,
                record: self.hold.record.duplicate(),
                witness: self.hold.witness.duplicate(),
                needed,
            },
            ownership: crate::OwnershipFractionToken { token: other_ownership },
        }
    }

    /// Adds another fraction of the same attachment to this one, with its fraction of the allocation's ownership.
    pub(crate) proof fn combine(tracked &mut self, tracked other: Self)
        requires
            other@.identifier == old(self)@.identifier,
            other@.ownership.allocation.identifier == old(self)@.ownership.allocation.identifier,
        ensures
            other@.ownership.allocation == old(self)@.ownership.allocation,
            final(self)@ == (AllocationAttachmentFraction {
                attachment_fraction: old(self)@.attachment_fraction + other@.attachment_fraction,
                ownership: AllocationOwnershipFraction {
                    ownership_fraction: old(self)@.ownership.ownership_fraction
                        + other@.ownership.ownership_fraction,
                    attachments: old(self)@.ownership.attachments.union(
                        other@.ownership.attachments,
                    ),
                    destroyed: old(self)@.ownership.destroyed.union(other@.ownership.destroyed),
                    ..old(self)@.ownership
                },
                ..old(self)@
            }),
    {
        use_type_invariant(&self.hold);
        use_type_invariant(&other.hold);
        lemma_records_agree(&self.hold.record, &other.hold.record);
        let tracked AttachmentToken {
            hold: AttachmentHold { fraction, record: _, witness: _, needed: _ },
            ownership: crate::OwnershipFractionToken { token: ownership },
        } = other;
        self.hold.fraction.combine(fraction);
        self.ownership.token.combine(ownership);
    }

    /// Returns a reference to this fraction's own fraction of the allocation's ownership.
    pub(crate) proof fn borrow_ownership(tracked &self) -> (tracked ownership:
        &crate::OwnershipFractionToken)
        ensures
            ownership.token@ == self@.ownership,
    {
        &self.ownership
    }
}

/// An attachment of an allocation that was destroyed, with the entry at the allocation's identity.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct DestroyedToken {
    pub(crate) tracked ended: DestroyedAttachment,
    pub(crate) tracked witness: Witness,
}

impl DestroyedToken {
    #[verifier::type_invariant]
    spec fn is_consistent(self) -> bool {
        &&& self.ended.is_kept()
        &&& is_witness_of(self.witness, self.ended.name().tag.allocation)
    }

    /// The identifier of the attachment that was destroyed.
    pub(crate) open spec fn view(self) -> AllocationAttachment {
        identifier_of(self.ended.name())
    }
}

/// Whether each entry is the one at the identity it is under.
pub(crate) open spec fn witnesses_are_kept(witnesses: Map<MemoryAllocationLoc, Witness>) -> bool {
    forall|root: MemoryAllocationLoc| #[trigger]
        witnesses.contains_key(root) ==> is_witness_of(
            witnesses.index(root),
            witnesses.index(root).value(),
        ) && witnesses.index(root).id() == root.0
}

/// Whether the entries have the one of the allocation.
pub(crate) open spec fn resolves(
    witnesses: Map<MemoryAllocationLoc, Witness>,
    allocation: AllocationLogsIdentifier,
) -> bool {
    witnesses.contains_key(allocation.root) && witnesses.index(allocation.root).value()
        == allocation
}

/// What known logs say of each allocation by its identity, through the entries at those identities.
pub(crate) open spec fn known_by_identity(
    known: Map<AllocationLogsIdentifier, KnownLogs>,
    witnesses: Map<MemoryAllocationLoc, Witness>,
) -> IMap<MemoryAllocationLoc, WriterEventLogs> {
    IMap::new(
        |root: MemoryAllocationLoc| true,
        |root: MemoryAllocationLoc|
            if witnesses.contains_key(root) {
                known_view(known, witnesses.index(root).value())
            } else {
                WriterEventLogs::empty()
            },
    )
}

/// Returns a copy of the entries at the given identities.
pub(crate) proof fn copy_witnesses(
    tracked witnesses: &Map<MemoryAllocationLoc, Witness>,
    roots: Set<MemoryAllocationLoc>,
) -> (tracked copy: Map<MemoryAllocationLoc, Witness>)
    requires
        roots.subset_of(witnesses.dom()),
    ensures
        copy.dom() == roots,
        forall|root: MemoryAllocationLoc| #[trigger]
            copy.contains_key(root) ==> copy.index(root).id() == witnesses.index(root).id()
                && copy.index(root).value() == witnesses.index(root).value() && copy.index(
                root,
            ).key() == witnesses.index(root).key(),
    decreases roots.len(),
{
    if roots.len() == 0 {
        roots.lemma_len0_is_empty();
        let tracked copy = Map::tracked_empty();
        assert(copy.dom() =~= roots);
        copy
    } else {
        let root = roots.choose();
        let tracked mut copy = copy_witnesses(witnesses, roots.remove(root));
        copy.tracked_insert(root, witnesses.tracked_borrow(root).duplicate());
        assert(copy.dom() =~= roots);
        copy
    }
}

/// Whether each turn is under its own identity.
pub(crate) open spec fn turns_are_kept(turns: Map<AccessTurnLoc, TurnToken>) -> bool {
    forall|turn: AccessTurnLoc| #[trigger]
        turns.contains_key(turn) ==> turns.index(turn).turn() == turn
}

/// What the membership says, as the interface's plain data.
pub(crate) open spec fn membership_of(
    writer: MemoryWriter,
    witnesses: Map<MemoryAllocationLoc, Witness>,
) -> AddressSpaceMembership {
    AddressSpaceMembership {
        logs: Map::new(
            witnesses.dom().filter(
                |root: MemoryAllocationLoc| writer.has_log(witnesses.index(root).value()),
            ),
            |root: MemoryAllocationLoc|
                (
                    writer.log_identifier(witnesses.index(root).value()),
                    writer.log(witnesses.index(root).value()),
                ),
        ),
        membership_fraction: writer.membership_fraction(writer.address_space()),
        known_sealed_logs: IMap::new(
            |root: MemoryAllocationLoc| true,
            |root: MemoryAllocationLoc|
                if witnesses.contains_key(root) {
                    writer.known_sealed_logs(witnesses.index(root).value())
                } else {
                    WriterEventLogs::empty()
                },
        ),
        exclusive_checkpoints: Map::new(
            witnesses.dom().filter(
                |root: MemoryAllocationLoc|
                    writer.is_checkpointed_in(witnesses.index(root).value()),
            ),
            |root: MemoryAllocationLoc|
                identifiers_of(
                    writer.destroyed_at_exclusive_checkpoint(witnesses.index(root).value()),
                ),
        ),
        relevant_turns: writer.relevant_turns(),
        non_exclusive_checkpoints: Map::new(
            witnesses.dom().filter(
                |root: MemoryAllocationLoc|
                    writer.has_log(witnesses.index(root).value()) && writer.beside_attachment(
                        witnesses.index(root).value(),
                    ) is Some,
            ),
            |root: MemoryAllocationLoc|
                identifier_of(writer.beside_attachment(witnesses.index(root).value())->Some_0),
        ),
    }
}

/// One membership of a memory writer: its evidence, and the entry at the identity of each allocation it names.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct MemberState {
    pub(crate) tracked writer: MemoryWriter,
    pub(crate) tracked witnesses: Map<MemoryAllocationLoc, Witness>,
}

impl MemberState {
    /// Whether the memory writer has the entry at the identity of each allocation it has a log in, knows a log of, or joined a destroyed attachment of.
    pub(crate) open spec fn is_kept(self) -> bool {
        &&& self.writer.is_kept()
        &&& witnesses_are_kept(self.witnesses)
        &&& forall|allocation: AllocationLogsIdentifier| #[trigger]
            self.writer.has_log(allocation) ==> resolves(self.witnesses, allocation)
        &&& forall|allocation: AllocationLogsIdentifier| #[trigger]
            self.writer.is_checkpointed_in(allocation) ==> resolves(self.witnesses, allocation)
        &&& forall|allocation: AllocationLogsIdentifier|
            #![trigger self.writer.known_sealed_logs(allocation)]
            self.writer.known_sealed_logs(allocation) == WriterEventLogs::empty() || resolves(
                self.witnesses,
                allocation,
            )
        &&& forall|name: AttachmentName| #[trigger]
            self.writer.has_joined_destroyed(name) ==> resolves(self.witnesses, name.tag.allocation)
    }

    #[verifier::type_invariant]
    spec fn is_consistent(self) -> bool {
        self.is_kept()
    }

    /// What the membership says.
    pub(crate) open spec fn view(self) -> AddressSpaceMembership {
        membership_of(self.writer, self.witnesses)
    }

    /// The identity of the address space that the membership is of.
    pub(crate) open spec fn address_space(self) -> AddressSpaceLoc {
        AddressSpaceLoc(self.writer.address_space())
    }

    /// Begins a membership of the ended one's address space, with its fraction and the destroyed attachments it joined, and no log.
    pub(crate) proof fn begin(tracked ended: EndedState) -> (tracked state: Self)
        ensures
            state.address_space() == ended.address_space(),
            state@ == membership_begun_with(ended.said),
    {
        use_type_invariant(&ended);
        let tracked EndedState {
            home,
            others,
            destroyed_attachments,
            witnesses,
            said,
            ended_name: _,
            known,
        } = ended;
        let tracked mut writer = MemoryWriter::begin(home, others, destroyed_attachments);
        let ghost begun = writer;
        // The new membership knows what the one it began with knew.
        writer.join_known(known);
        assert forall|allocation: AllocationLogsIdentifier| #[trigger]
            writer.known_sealed_logs(allocation) == known_view(known, allocation) by {
            assert(begun.known_sealed_logs(allocation) == WriterEventLogs::empty());
            assert(known_view(known, allocation) =~= WriterEventLogs::empty().union_prefer_right(
                known_view(known, allocation),
            ));
        }
        let tracked state = MemberState { writer, witnesses };
        let expected = membership_begun_with(said);
        assert(state@.logs =~= expected.logs);
        assert(state@.known_sealed_logs =~= expected.known_sealed_logs);
        assert(state@.exclusive_checkpoints =~= expected.exclusive_checkpoints);
        assert(state@.non_exclusive_checkpoints =~= expected.non_exclusive_checkpoints);
        state
    }

    /// Adds a turn to those needed in the address space whose whole membership this is.
    pub(crate) proof fn add_relevant_turn(
        tracked &mut self,
        tracked anchor: &mut AddressSpaceAnchor,
        turn: AccessTurnLoc,
    )
        requires
            old(anchor).is_kept(),
            AddressSpaceLoc(old(anchor).address_space()) == old(self).address_space(),
            old(self)@.membership_fraction == 1real,
        ensures
            final(anchor).is_kept(),
            final(anchor).address_space() == old(anchor).address_space(),
            final(anchor).relevant_turns() == old(anchor).relevant_turns().insert(turn),
            final(self).address_space() == old(self).address_space(),
            final(self)@ == (AddressSpaceMembership {
                relevant_turns: old(self)@.relevant_turns.insert(turn),
                ..old(self)@
            }),
    {
        use_type_invariant(&*self);
        self.writer.add_relevant_turn(anchor, turn);
        assert(self@.logs =~= old(self)@.logs);
        assert(self@.known_sealed_logs =~= old(self)@.known_sealed_logs);
        assert(self@.exclusive_checkpoints =~~= old(self)@.exclusive_checkpoints);
        assert(self@.non_exclusive_checkpoints =~~= old(self)@.non_exclusive_checkpoints);
    }

    /// Shows that the membership and the anchor of its address space agree on the relevant turns.
    pub(crate) proof fn lemma_relevant_turns_agree(
        tracked &self,
        tracked anchor: &AddressSpaceAnchor,
    )
        requires
            anchor.is_kept(),
            AddressSpaceLoc(anchor.address_space()) == self.address_space(),
        ensures
            self@.relevant_turns == anchor.relevant_turns(),
    {
        use_type_invariant(self);
        self.writer.lemma_relevant_turns_agree(anchor);
    }

    /// Splits off a positive part of this membership's fraction of its address space's membership, for a memory writer that starts there.
    pub(crate) proof fn split_membership(tracked &mut self) -> (tracked given: EndedState)
        ensures
            given.address_space() == old(self).address_space(),
            final(self).address_space() == old(self).address_space(),
            final(self)@ == (AddressSpaceMembership {
                membership_fraction: final(self)@.membership_fraction,
                ..old(self)@
            }),
            given.said == (AddressSpaceMembership {
                membership_fraction: given.said.membership_fraction,
                known_sealed_logs: old(self)@.known_sealed_logs,
                relevant_turns: old(self)@.relevant_turns,
                ..no_membership()
            }),
            final(self)@.membership_fraction + given.said.membership_fraction == old(
                self,
            )@.membership_fraction,
            0real < given.said.membership_fraction < old(self)@.membership_fraction,
    {
        use_type_invariant(&*self);
        let tracked home = self.writer.split_membership();
        assert(self@.logs =~= old(self)@.logs);
        assert(self@.known_sealed_logs =~= old(self)@.known_sealed_logs);
        assert(self@.exclusive_checkpoints =~~= old(self)@.exclusive_checkpoints);
        assert(self@.non_exclusive_checkpoints =~~= old(self)@.non_exclusive_checkpoints);
        // What the membership given away says it knows travels with it, with the entries that name the allocations.
        let tracked known = self.writer.known_copy();
        let tracked witnesses = copy_witnesses(&self.witnesses, self.witnesses.dom());
        let said = AddressSpaceMembership {
            membership_fraction: home.fraction(),
            known_sealed_logs: old(self)@.known_sealed_logs,
            relevant_turns: old(self)@.relevant_turns,
            ..no_membership()
        };
        assert(said.known_sealed_logs =~= known_by_identity(known, witnesses));
        assert(witnesses_are_kept(witnesses));
        assert forall|allocation: AllocationLogsIdentifier| #[trigger]
            known.contains_key(allocation) implies known.index(allocation).id() == allocation.kept
            && (known.index(allocation)@ == WriterEventLogs::empty() || resolves(
            witnesses,
            allocation,
        )) by {
            assert(known_view(known, allocation) == self.writer.known_sealed_logs(allocation));
        }
        let tracked given = EndedState {
            home,
            others: Map::tracked_empty(),
            destroyed_attachments: Map::tracked_empty(),
            witnesses,
            said,
            ended_name: None,
            known,
        };
        given
    }

    /// Keeps the entry at an allocation's identity, which says nothing new of the memory writer.
    pub(crate) proof fn remember(tracked &mut self, tracked witness: Witness)
        requires
            is_witness_of(witness, witness.value()),
        ensures
            final(self)@ == old(self)@,
            final(self).writer == old(self).writer,
            resolves(final(self).witnesses, witness.value()),
            forall|root: MemoryAllocationLoc|
                root != MemoryAllocationLoc(witness.id()) ==> (
                #[trigger] final(self).witnesses.contains_key(root) == old(
                    self,
                ).witnesses.contains_key(root)) && final(self).witnesses.index(root) == old(
                    self,
                ).witnesses.index(root),
            old(self).witnesses.contains_key(MemoryAllocationLoc(witness.id()))
                ==> final(self).witnesses == old(self).witnesses,
    {
        use_type_invariant(&*self);
        let root = MemoryAllocationLoc(witness.id());
        let allocation = witness.value();
        if self.witnesses.contains_key(root) {
            lemma_witnesses_agree(self.witnesses.tracked_borrow(root), &witness);
        } else {
            self.witnesses.tracked_insert(root, witness);
            assert(self@.logs =~= old(self)@.logs);
            assert(self@.known_sealed_logs =~= old(self)@.known_sealed_logs) by {
                assert(old(self).writer.known_sealed_logs(allocation) == WriterEventLogs::empty());
            }
            assert(self@.exclusive_checkpoints =~~= old(self)@.exclusive_checkpoints);
            assert(self@.non_exclusive_checkpoints =~~= old(self)@.non_exclusive_checkpoints);
        }
    }

    /// Shows that the memory writer has exclusive access as the interface says exactly when its evidence says so.
    pub(crate) proof fn lemma_exclusive_access_as_evidence_says(self, token: OwnershipToken)
        requires
            self.is_kept(),
            token.is_kept(),
            self.witnesses.contains_key(token.allocation().root) ==> self.witnesses.index(
                token.allocation().root,
            ).value() == token.allocation(),
            self.writer.is_checkpointed_in(token.allocation()) ==> identities_agree(
                token.share.ended(),
                self.writer.destroyed_at_exclusive_checkpoint(token.allocation()),
            ),
        ensures
            member_has_exclusive_access(self@, token@, self.address_space())
                == has_exclusive_access_with(self.writer, token.share),
            member_has_exclusive_access_since_checkpoint(self@, token@, self.address_space()) == (
            has_exclusive_access_with(self.writer, token.share) && is_undisturbed(
                self.writer,
                token.share,
                token.allocation(),
            )),
            self@.exclusive_checkpoints.contains_key(token.allocation().root)
                == self.writer.is_checkpointed_in(token.allocation()),
            self.writer.is_checkpointed_in(token.allocation()) ==> (token@.destroyed.subset_of(
                self@.exclusive_checkpoints.index(token.allocation().root),
            ) == token.share.ended().subset_of(
                self.writer.destroyed_at_exclusive_checkpoint(token.allocation()),
            )),
            token@.is_fully_coherent() ==> token.share.has_only_coherent_attachments(),
    {
        let allocation = token.allocation();
        let root = allocation.root;
        let names = token.names();
        if member_has_exclusive_access(self@, token@, self.address_space()) {
            assert forall|name: AttachmentName| #[trigger]
                token.share.attachments().contains(name) implies token.share.ended().contains(name)
                || name.tag.address_space == self.writer.address_space()
                && self.writer.membership_fraction(self.writer.address_space()) == 1real by {
                let identifier = identifier_of(name);
                assert(token@.attachments.contains(identifier));
                if token@.destroyed.contains(identifier) {
                    let other = choose|other: AttachmentName|
                        token.share.ended().contains(other) && identifier_of(other) == identifier;
                    assert(names.contains(other) && names.contains(name));
                }
            }
        }
        if has_exclusive_access_with(self.writer, token.share) {
            assert forall|identifier: AllocationAttachment| #[trigger]
                token@.attachments.contains(identifier) implies token@.destroyed.contains(
                identifier,
            ) || identifier.address_space == self.address_space() && self@.membership_fraction
                == 1real by {
                let name = choose|name: AttachmentName|
                    token.share.attachments().contains(name) && identifier_of(name) == identifier;
                if token.share.ended().contains(name) {
                    assert(identifiers_of(token.share.ended()).contains(identifier));
                }
            }
        }
        if self.writer.is_checkpointed_in(allocation) {
            assert(resolves(self.witnesses, allocation));
            assert(self@.exclusive_checkpoints.contains_key(root));
            assert(self@.exclusive_checkpoints.index(root) == identifiers_of(
                self.writer.destroyed_at_exclusive_checkpoint(allocation),
            ));
            lemma_identifiers_are_among(
                token.share.ended(),
                self.writer.destroyed_at_exclusive_checkpoint(allocation),
            );
        }
        if self@.exclusive_checkpoints.contains_key(root) {
            assert(self.witnesses.contains_key(root));
        }
        if token@.is_fully_coherent() {
            assert forall|name: AttachmentName| #[trigger]
                token.share.attachments().contains(name) implies name.tag.coherence is Coherent by {
                assert(token@.attachments.contains(identifier_of(name)));
            }
        }
    }

    /// Joins a destroyed attachment: the memory writer has it from here on, and is checkpointed nowhere.
    pub(crate) proof fn join_destroyed(tracked &mut self, tracked ended: DestroyedToken)
        ensures
            final(self).address_space() == old(self).address_space(),
            final(self)@ == (AddressSpaceMembership {
                exclusive_checkpoints: Map::<
                    MemoryAllocationLoc,
                    ISet<AllocationAttachment>,
                >::empty(),
                ..old(self)@
            }),
    {
        use_type_invariant(&*self);
        use_type_invariant(&ended);
        let tracked DestroyedToken { ended: attachment, witness } = ended;
        let name = attachment.name();
        let allocation = name.tag.allocation;
        self.remember(witness);
        use_type_invariant(&*self);
        let ghost remembered = *self;
        assert(resolves(self.witnesses, allocation));
        self.writer.join_destroyed(attachment);
        assert(self@.logs =~= remembered@.logs);
        assert(self@.known_sealed_logs =~= remembered@.known_sealed_logs);
        assert(self@.non_exclusive_checkpoints =~= remembered@.non_exclusive_checkpoints);
        assert(self@.exclusive_checkpoints =~= Map::<
            MemoryAllocationLoc,
            ISet<AllocationAttachment>,
        >::empty());
    }

    /// Joins memory writers of one address space that ended: this one gains their fraction when it is of its own, and is checkpointed nowhere.
    proof fn join_bundle(tracked &mut self, tracked bundle: EndedMemoryWriters)
        requires
            bundle.is_kept(),
        ensures
            final(self).address_space() == old(self).address_space(),
            final(self)@ == (AddressSpaceMembership {
                membership_fraction: final(self)@.membership_fraction,
                exclusive_checkpoints: Map::<
                    MemoryAllocationLoc,
                    ISet<AllocationAttachment>,
                >::empty(),
                ..old(self)@
            }),
            final(self)@.membership_fraction == old(self)@.membership_fraction + if AddressSpaceLoc(
                bundle.address_space(),
            ) == old(self).address_space() {
                bundle.fraction()
            } else {
                0real
            },
            AddressSpaceLoc(bundle.address_space()) == old(self).address_space()
                ==> final(self)@.membership_fraction <= 1real && bundle.relevant_turns() == old(
                self,
            )@.relevant_turns,
    {
        use_type_invariant(&*self);
        self.writer.join_ended(bundle);
        assert(self@.logs =~= old(self)@.logs);
        assert(self@.known_sealed_logs =~= old(self)@.known_sealed_logs);
        assert(self@.non_exclusive_checkpoints =~= old(self)@.non_exclusive_checkpoints);
        assert(self@.exclusive_checkpoints =~= Map::<
            MemoryAllocationLoc,
            ISet<AllocationAttachment>,
        >::empty());
    }

    /// Joins the ended memory writers of each of the other address spaces, which leaves the membership's own fraction as it was.
    proof fn join_bundles(tracked &mut self, tracked bundles: Map<Loc, EndedMemoryWriters>)
        requires
            old(self)@.exclusive_checkpoints == Map::<
                MemoryAllocationLoc,
                ISet<AllocationAttachment>,
            >::empty(),
            !bundles.contains_key(old(self).address_space().0),
            forall|address_space: Loc| #[trigger]
                bundles.contains_key(address_space) ==> bundles.index(address_space).is_kept()
                    && bundles.index(address_space).address_space() == address_space,
        ensures
            final(self).address_space() == old(self).address_space(),
            final(self)@ == old(self)@,
        decreases bundles.dom().len(),
    {
        if bundles.dom().len() == 0 {
            bundles.dom().lemma_len0_is_empty();
        } else {
            let address_space = bundles.dom().choose();
            assert(bundles.contains_key(address_space));
            let tracked mut rest = bundles;
            let tracked bundle = rest.tracked_remove(address_space);
            self.join_bundle(bundle);
            assert forall|other: Loc| #[trigger] rest.contains_key(other) implies rest.index(
                other,
            ).is_kept() && rest.index(other).address_space() == other by {
                assert(bundles.contains_key(other));
            }
            self.join_bundles(rest);
        }
    }

    /// Joins each of the ended attachments.
    proof fn join_destroyed_attachments(
        tracked &mut self,
        tracked destroyed_attachments: Map<AttachmentName, DestroyedAttachment>,
        tracked witnesses: &Map<MemoryAllocationLoc, Witness>,
    )
        requires
            old(self)@.exclusive_checkpoints == Map::<
                MemoryAllocationLoc,
                ISet<AllocationAttachment>,
            >::empty(),
            witnesses_are_kept(*witnesses),
            forall|name: AttachmentName| #[trigger]
                destroyed_attachments.contains_key(name) ==> destroyed_attachments.index(
                    name,
                ).is_kept() && destroyed_attachments.index(name).name() == name && resolves(
                    *witnesses,
                    name.tag.allocation,
                ),
        ensures
            final(self).address_space() == old(self).address_space(),
            final(self)@ == old(self)@,
        decreases destroyed_attachments.dom().len(),
    {
        if destroyed_attachments.dom().len() == 0 {
            destroyed_attachments.dom().lemma_len0_is_empty();
        } else {
            let name = destroyed_attachments.dom().choose();
            assert(destroyed_attachments.contains_key(name));
            let tracked mut rest = destroyed_attachments;
            let tracked attachment = rest.tracked_remove(name);
            let allocation = name.tag.allocation;
            assert(resolves(*witnesses, allocation));
            let tracked witness = witnesses.tracked_borrow(allocation.root).duplicate();
            self.join_destroyed(DestroyedToken { ended: attachment, witness });
            let ghost joined = *self;
            assert forall|other: AttachmentName| #[trigger]
                rest.contains_key(other) implies rest.index(other).is_kept() && rest.index(
                other,
            ).name() == other && resolves(*witnesses, other.tag.allocation) by {
                assert(destroyed_attachments.contains_key(other));
            }
            self.join_destroyed_attachments(rest, witnesses);
        }
    }

    /// Shows that the membership's fraction is positive, and at most 1 together with that of a membership of its address space no memory writer holds.
    pub(crate) proof fn lemma_membership_fraction_is_bounded(
        tracked &mut self,
        tracked given: &EndedState,
    )
        requires
            old(self).address_space() == given.address_space(),
        ensures
            *final(self) == *old(self),
            0real < old(self)@.membership_fraction,
            0real < given.said.membership_fraction,
            old(self)@.membership_fraction + given.said.membership_fraction <= 1real,
    {
        use_type_invariant(&*self);
        use_type_invariant(given);
        self.writer.lemma_membership_fraction_is_bounded(&given.home);
    }

    /// Ends the membership: what it returns has its fraction and the destroyed attachments it had joined.
    pub(crate) proof fn into_ended(tracked self) -> (tracked ended: EndedState)
        ensures
            ended.said == self@,
            ended.address_space() == self.address_space(),
    {
        use_type_invariant(&self);
        let said = self@;
        let tracked MemberState { writer, witnesses } = self;
        let name = writer.name();
        let ghost member = writer;
        let tracked (home, others, destroyed_attachments, known) = writer.into_ended();
        // What the membership knew ends with it, for whoever joins it.
        assert(said.known_sealed_logs =~= known_by_identity(known, witnesses));
        assert forall|allocation: AllocationLogsIdentifier| #[trigger]
            known.contains_key(allocation) implies known.index(allocation).id() == allocation.kept
            && (known.index(allocation)@ == WriterEventLogs::empty() || resolves(
            witnesses,
            allocation,
        )) by {
            assert(known_view(known, allocation) == member.known_sealed_logs(allocation));
        }
        let tracked ended = EndedState {
            home,
            others,
            destroyed_attachments,
            witnesses,
            said,
            ended_name: Some(name),
            known,
        };
        assert forall|root: MemoryAllocationLoc| #[trigger]
            said.logs.contains_key(root) implies resolves(witnesses, witnesses.index(root).value())
            && witnesses.contains_key(root) && {
            let had = home.log_in(name, witnesses.index(root).value());
            &&& had is Some
            &&& had->Some_0.identifier == said.logs.index(root).0
            &&& had->Some_0.events == said.logs.index(root).1@
        } by {
            assert(writer.has_log(witnesses.index(root).value()));
        }
        ended
    }

    /// Joins a membership of the same address space that ended: this one gains its fraction, the destroyed attachments it had joined and what it knew sealed.
    pub(crate) proof fn join_ended(tracked &mut self, tracked ended: EndedState)
        requires
            old(self).address_space() == ended.address_space(),
        ensures
            final(self).address_space() == old(self).address_space(),
            final(self)@ == (AddressSpaceMembership {
                membership_fraction: old(self)@.membership_fraction
                    + ended.said.membership_fraction,
                known_sealed_logs: IMap::new(
                    |allocation: MemoryAllocationLoc| true,
                    |allocation: MemoryAllocationLoc|
                        old(self)@.known_sealed_logs.index(allocation).union_prefer_right(
                            ended.said.known_sealed_logs.index(allocation),
                        ),
                ),
                exclusive_checkpoints: Map::<
                    MemoryAllocationLoc,
                    ISet<AllocationAttachment>,
                >::empty(),
                ..old(self)@
            }),
            final(self)@.membership_fraction <= 1real,
            ended.said.relevant_turns == old(self)@.relevant_turns,
    {
        use_type_invariant(&*self);
        use_type_invariant(&ended);
        let tracked EndedState {
            home,
            others,
            destroyed_attachments,
            witnesses,
            said,
            ended_name: _,
            known,
        } = ended;
        self.join_bundle(home);
        self.join_bundles(others);
        self.join_destroyed_attachments(destroyed_attachments, &witnesses);
        // The entries that name the allocations it knew of come along, then what it knew.
        use_type_invariant(&*self);
        let ghost joined = *self;
        let informed = known.dom().filter(
            |allocation: AllocationLogsIdentifier|
                known.index(allocation)@ != WriterEventLogs::empty(),
        );
        self.remember_all(&witnesses, informed);
        let ghost remembered = *self;
        use_type_invariant(&*self);
        assert forall|allocation: AllocationLogsIdentifier| #[trigger]
            known_view(known, allocation) != WriterEventLogs::empty() implies resolves(
            self.witnesses,
            allocation,
        ) by {
            assert(informed.contains(allocation));
        }
        self.writer.join_known(known);
        assert forall|allocation: AllocationLogsIdentifier| #[trigger]
            self.writer.known_sealed_logs(allocation) == WriterEventLogs::empty() || resolves(
                self.witnesses,
                allocation,
            ) by {
            if remembered.writer.known_sealed_logs(allocation) != WriterEventLogs::empty() {
            } else if known_view(known, allocation) != WriterEventLogs::empty() {
                assert(informed.contains(allocation));
            } else {
                assert(self.writer.known_sealed_logs(allocation) =~= WriterEventLogs::empty());
            }
        }
        assert(self@.logs =~= joined@.logs);
        assert(self@.exclusive_checkpoints =~~= joined@.exclusive_checkpoints);
        assert(self@.non_exclusive_checkpoints =~~= joined@.non_exclusive_checkpoints);
        assert forall|root: MemoryAllocationLoc|
            #![trigger self@.known_sealed_logs.index(root)]
            self@.known_sealed_logs.index(root) == joined@.known_sealed_logs.index(
                root,
            ).union_prefer_right(said.known_sealed_logs.index(root)) by {
            if self.witnesses.contains_key(root) {
                let allocation = self.witnesses.index(root).value();
                if known_view(known, allocation) != WriterEventLogs::empty() {
                    assert(informed.contains(allocation));
                    assert(witnesses.contains_key(root));
                    assert(witnesses.index(root).value() == allocation);
                } else if witnesses.contains_key(root) && known_view(
                    known,
                    witnesses.index(root).value(),
                ) != WriterEventLogs::empty() {
                    assert(informed.contains(witnesses.index(root).value()));
                }
                if !joined.witnesses.contains_key(root) {
                    assert(joined.writer.known_sealed_logs(allocation) == WriterEventLogs::empty());
                }
                assert(self@.known_sealed_logs.index(root) =~= joined@.known_sealed_logs.index(
                    root,
                ).union_prefer_right(said.known_sealed_logs.index(root)));
            } else {
                if witnesses.contains_key(root) && known_view(known, witnesses.index(root).value())
                    != WriterEventLogs::empty() {
                    assert(informed.contains(witnesses.index(root).value()));
                }
                assert(self@.known_sealed_logs.index(root) =~= joined@.known_sealed_logs.index(
                    root,
                ).union_prefer_right(said.known_sealed_logs.index(root)));
            }
        }
        assert(self@.known_sealed_logs =~= IMap::new(
            |allocation: MemoryAllocationLoc| true,
            |allocation: MemoryAllocationLoc|
                old(self)@.known_sealed_logs.index(allocation).union_prefer_right(
                    said.known_sealed_logs.index(allocation),
                ),
        ));
    }

    /// Keeps the entries at the identities of the given allocations, which say nothing new of the memory writer.
    proof fn remember_all(
        tracked &mut self,
        tracked witnesses: &Map<MemoryAllocationLoc, Witness>,
        allocations: Set<AllocationLogsIdentifier>,
    )
        requires
            witnesses_are_kept(*witnesses),
            forall|allocation: AllocationLogsIdentifier| #[trigger]
                allocations.contains(allocation) ==> resolves(*witnesses, allocation),
        ensures
            final(self)@ == old(self)@,
            final(self).writer == old(self).writer,
            final(self).address_space() == old(self).address_space(),
            forall|allocation: AllocationLogsIdentifier| #[trigger]
                allocations.contains(allocation) ==> resolves(final(self).witnesses, allocation),
            forall|allocation: AllocationLogsIdentifier| #[trigger]
                resolves(old(self).witnesses, allocation) ==> resolves(
                    final(self).witnesses,
                    allocation,
                ),
            forall|root: MemoryAllocationLoc| #[trigger]
                final(self).witnesses.contains_key(root) ==> final(self).witnesses.index(
                    root,
                ).value().root == root,
        decreases allocations.len(),
    {
        use_type_invariant(&*self);
        if allocations.len() == 0 {
        } else {
            let allocation = allocations.choose();
            assert(allocations.contains(allocation));
            let tracked witness = witnesses.tracked_borrow(allocation.root).duplicate();
            let ghost before = self.witnesses;
            self.remember(witness);
            assert forall|other: AllocationLogsIdentifier| #[trigger]
                resolves(before, other) implies resolves(self.witnesses, other) by {
                if other.root != MemoryAllocationLoc(witness.id()) {
                    assert(self.witnesses.contains_key(other.root));
                }
            }
            self.remember_all(witnesses, allocations.remove(allocation));
        }
        use_type_invariant(&*self);
        assert forall|root: MemoryAllocationLoc| #[trigger]
            self.witnesses.contains_key(root) implies self.witnesses.index(root).value().root
            == root by {
            assert(self.witnesses.index(root).value().root.0 == root.0);
        }
    }

    /// Attaches a new allocation to the membership's address space, where the membership's log begins and counts no other.
    pub(crate) proof fn attach_first(
        tracked &mut self,
        tracked central: &mut AllocationRecord,
        tracked ownership: OwnershipToken,
        coherence: Coherence,
        tracked needed: RelevantTurn,
    ) -> (tracked attachment: AttachmentToken)
        requires
            old(central).is_kept(),
            needed.shows(turn_of(ownership@.allocation.policy), old(self).address_space().0),
            old(central).id() == ownership@.allocation.identifier.location,
            ownership@.is_whole_and_never_attached(),
        ensures
            final(central).is_kept(),
            final(central).id() == old(central).id(),
            member_logs_have_log(final(central).logs(), final(self)@, old(central).id()),
            final(self).address_space() == old(self).address_space(),
            attachment@.attachment_fraction == 1real,
            attachment@.identifier.allocation == ownership@.allocation.identifier,
            attachment@.identifier.address_space == old(self).address_space(),
            attachment@.identifier.coherence == coherence,
            attachment.is_kept(),
            attachment@.ownership == (AllocationOwnershipFraction {
                attachments: ISet::<AllocationAttachment>::empty().insert(attachment@.identifier),
                ..ownership@
            }),
            !old(self)@.logs.contains_key(ownership@.allocation.identifier.location),
            !old(central).logs().contains_key(final(self)@.identifier(old(central).id())),
            adds_only_checkpoints_to_logs(old(central).logs(), final(central).logs()),
            member_is_after_checkpoint(
                final(self)@,
                old(self)@,
                attachment@.ownership,
                attachment@.identifier.address_space,
                attachment@.identifier,
            ),
            forall|other: MemoryWriterIdentifier|
                other != final(self)@.identifier(ownership@.allocation.identifier.location)
                    ==> #[trigger] count(
                    final(self)@.log(ownership@.allocation.identifier.location).counts(),
                    other,
                ) == 0,
            adds_counted_checkpoints(
                old(central).logs(),
                final(central).logs(),
                if member_has_exclusive_access(
                    final(self)@,
                    attachment@.ownership,
                    attachment@.identifier.address_space,
                ) {
                    set![final(self)@.identifier(old(central).id())]
                } else {
                    Set::empty()
                },
                final(self)@.identifier(old(central).id()),
                final(self)@.known_sealed_logs.index(old(central).id()),
            ),
    {
        use_type_invariant(&*self);
        ownership.lemma_is_of_record(&*central);
        let allocation = ownership.allocation();
        let root = allocation.root;
        let given = ownership@;
        let names = ownership.names();
        let tracked OwnershipToken { mut share, witness, mut records } = ownership;
        assert(share.attachments() =~= Set::<AttachmentName>::empty()) by {
            assert forall|name: AttachmentName| !share.attachments().contains(name) by {
                if share.attachments().contains(name) {
                    assert(given.attachments.contains(identifier_of(name)));
                }
            }
        }
        self.remember(witness.duplicate());
        let tracked held = witness.duplicate();
        use_type_invariant(&*self);
        let ghost before = *self;
        let tracked empty = Empty::<Attachment>::new();
        let tracked (mut identities, _) = GhostMapAuth::<(), AttachmentName>::new(Map::empty());
        let identity = identities.id();
        lemma_identity_is_new(&records, names, &identities);
        let tracked live;
        let tracked record;
        lemma_destroyed_identities_agree(
            &central.hidden,
            &records,
            names,
            share.ended(),
            &self.writer,
        );
        let made = central.hidden.logs.attachments_made();
        lemma_identity_is_new(&central.hidden.records, made, &identities);
        live =
        central.hidden.logs.attach_first(
            &mut self.writer,
            &mut share,
            coherence,
            empty.id(),
            identity,
        );
        lemma_identities_agree_with_new(made, live.name());
        record = identities.insert((), live.name()).persist();
        central.hidden.records.tracked_insert(live.name(), record.duplicate());
        lemma_destroyed_identities_agree(
            &central.hidden,
            &records,
            names,
            share.ended(),
            &self.writer,
        );
        let name = live.name();
        records.tracked_insert(name, record.duplicate());
        assert(share.attachments().union(share.ended()) =~= names.insert(name));
        lemma_identities_agree_with_new(names, name);
        let tracked token = OwnershipToken { share, witness, records };
        assert(token.share.attachments() =~= Set::<AttachmentName>::empty().insert(name));
        lemma_identifiers_of_empty();
        lemma_identifiers_of_insert(Set::<AttachmentName>::empty(), name);
        before.lemma_exclusive_access_as_evidence_says(token);
        self.lemma_exclusive_access_as_evidence_says(token);
        let exclusive = has_exclusive_access_with(before.writer, token.share);
        assert(has_exclusive_access_with(self.writer, token.share) == exclusive);
        assert(self@.membership_fraction == before@.membership_fraction);
        assert(self@.logs.remove(root) =~= before@.logs.remove(root));
        assert(self@.known_sealed_logs.remove(root) =~= before@.known_sealed_logs.remove(root));
        assert(self@.exclusive_checkpoints.remove(root) =~~= before@.exclusive_checkpoints.remove(
            root,
        ));
        assert(self@.non_exclusive_checkpoints =~~= if exclusive {
            before@.non_exclusive_checkpoints.remove(root)
        } else {
            before@.non_exclusive_checkpoints.insert(root, identifier_of(name))
        });
        assert(self@.log(root) == self.writer.log(allocation));
        assert(self@.identifier(root) == self.writer.log_identifier(allocation));
        // The membership knows what it knew, and its latest checkpoint counts each sealed log it knows in full.
        assert(self@.known_sealed_logs.index(root) == self.writer.known_sealed_logs(allocation));
        assert(before@.known_sealed_logs.index(root) == before.writer.known_sealed_logs(
            allocation,
        ));
        assert(self@.known_sealed_logs =~= before@.known_sealed_logs) by {
            assert(self@.known_sealed_logs.remove(root) =~= before@.known_sealed_logs.remove(root));
        }
        assert(WriterEventLog(self.writer.log(allocation)@) == self@.log(root));
        let tracked attachment = AttachmentToken {
            hold: AttachmentHold {
                fraction: empty.put_resource(live),
                record,
                witness: held,
                needed,
            },
            ownership: crate::OwnershipFractionToken { token },
        };
        attachment
    }

    /// Observes the checkpoint of the memory writer in the attachment's allocation as its evidence says.
    pub(crate) proof fn observe_checkpoint(
        tracked &mut self,
        tracked central: &mut AllocationRecord,
        tracked attachment: &AttachmentToken,
    )
        requires
            old(central).is_kept(),
            attachment@.owns_its_allocation(),
            old(central).id() == attachment@.ownership.allocation.identifier.location,
            old(self).address_space() == attachment@.identifier.address_space,
        ensures
            final(central).is_kept(),
            final(central).id() == old(central).id(),
            final(self).address_space() == old(self).address_space(),
            member_is_after_checkpoint(
                final(self)@,
                old(self)@,
                attachment@.ownership,
                attachment@.identifier.address_space,
                attachment@.identifier,
            ),
            member_logs_have_log(final(central).logs(), final(self)@, old(central).id()),
            old(central).logs().contains_key(final(self)@.identifier(old(central).id())) ==> old(
                self,
            )@.logs.contains_key(old(central).id()) && old(self)@.identifier(old(central).id())
                == final(self)@.identifier(old(central).id()),
            adds_only_checkpoints_to_logs(old(central).logs(), final(central).logs()),
            logs_extend(
                final(central).logs(),
                final(self)@.known_sealed_logs.index(old(central).id()),
            ),
            adds_counted_checkpoints(
                old(central).logs(),
                final(central).logs(),
                if member_has_exclusive_access(
                    final(self)@,
                    attachment@.ownership,
                    attachment@.identifier.address_space,
                ) {
                    set![final(self)@.identifier(old(central).id())]
                } else {
                    Set::empty()
                },
                final(self)@.identifier(old(central).id()),
                final(self)@.known_sealed_logs.index(old(central).id()),
            ),
    {
        use_type_invariant(&*self);
        attachment.lemma_is_kept();
        let tracked live = attachment.hold.fraction.borrow();
        let tracked token = &attachment.ownership.token;
        let allocation = token.allocation();
        let root = allocation.root;
        lemma_witnesses_agree(&central.hidden.witness, &token.witness);
        self.remember(token.witness.duplicate());
        use_type_invariant(&*self);
        let ghost before = *self;
        lemma_destroyed_identities_agree(
            &central.hidden,
            &token.records,
            token.names(),
            token.share.ended(),
            &self.writer,
        );
        before.lemma_exclusive_access_as_evidence_says(*token);
        central.hidden.logs.observe_checkpoint(&mut self.writer, live, &token.share);
        lemma_destroyed_identities_agree(
            &central.hidden,
            &token.records,
            token.names(),
            token.share.ended(),
            &self.writer,
        );
        self.lemma_exclusive_access_as_evidence_says(*token);
        let exclusive = has_exclusive_access_with(before.writer, token.share);
        assert(has_exclusive_access_with(self.writer, token.share) == exclusive);
        assert(self@.membership_fraction == before@.membership_fraction);
        assert(self@.logs.remove(root) =~= before@.logs.remove(root));
        assert(self@.known_sealed_logs.remove(root) =~= before@.known_sealed_logs.remove(root));
        assert(self@.exclusive_checkpoints.remove(root) =~~= before@.exclusive_checkpoints.remove(
            root,
        ));
        assert(self@.non_exclusive_checkpoints =~~= if exclusive {
            before@.non_exclusive_checkpoints.remove(root)
        } else {
            before@.non_exclusive_checkpoints.insert(root, identifier_of(live.name()))
        });
        assert(self@.log(root) == self.writer.log(allocation));
        assert(self@.identifier(root) == self.writer.log_identifier(allocation));
        // The membership knows what it knew, and its latest checkpoint counts each sealed log it knows in full.
        assert(self@.known_sealed_logs.index(root) == self.writer.known_sealed_logs(allocation));
        assert(before@.known_sealed_logs.index(root) == before.writer.known_sealed_logs(
            allocation,
        ));
        assert(self@.known_sealed_logs =~= before@.known_sealed_logs) by {
            assert(self@.known_sealed_logs.remove(root) =~= before@.known_sealed_logs.remove(root));
        }
        assert(WriterEventLog(self.writer.log(allocation)@) == self@.log(root));
        // A log the logs had before under the memory writer's identifier was its own log then.
        if old(central).logs().contains_key(self@.identifier(root)) {
            assert(before.writer.has_log(allocation));
            assert(before@.logs.contains_key(root));
            assert(before@.identifier(root) == before.writer.log_identifier(allocation));
        }
    }

    /// Seals the log that a membership which ended had in the attachment's allocation, when nobody sealed it before, and knows it in full.
    pub(crate) proof fn observe_seal(
        tracked &mut self,
        tracked central: &mut AllocationRecord,
        tracked attachment: &AttachmentToken,
        tracked ended: &EndedState,
    )
        requires
            old(central).is_kept(),
            attachment@.owns_its_allocation(),
            old(central).id() == attachment@.ownership.allocation.identifier.location,
            old(self).address_space() == attachment@.identifier.address_space,
            member_is_checkpointed(
                old(self)@,
                attachment@.ownership,
                attachment@.identifier.address_space,
            ),
            member_logs_have_log(old(central).logs(), old(self)@, old(central).id()),
            ended.said.logs.contains_key(old(central).id()),
        ensures
            final(central).is_kept(),
            final(central).id() == old(central).id(),
            member_logs_have_log(final(central).logs(), final(self)@, old(central).id()),
            final(self).address_space() == old(self).address_space(),
            member_knows_sealed_log(final(self)@, old(self)@, old(central).id(), ended.said),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(self)@.known_sealed_logs.index(old(central).id()).contains_key(other)
                    ==> final(self)@.known_sealed_logs.index(old(central).id()).index(other) == old(
                    self,
                )@.known_sealed_logs.index(old(central).id()).index(other),
            adds_only_checkpoints_to_logs(old(central).logs(), final(central).logs()),
            adds_no_checkpoint(old(central).logs(), final(central).logs()),
    {
        use_type_invariant(&*self);
        attachment.lemma_is_kept();
        use_type_invariant(ended);
        let tracked live = attachment.hold.fraction.borrow();
        let tracked token = &attachment.ownership.token;
        let allocation = token.allocation();
        let root = allocation.root;
        lemma_witnesses_agree(&central.hidden.witness, &token.witness);
        lemma_witnesses_agree(self.witnesses.tracked_borrow(root), &token.witness);
        assert(ended.witnesses.contains_key(root));
        lemma_witnesses_agree(ended.witnesses.tracked_borrow(root), &token.witness);
        let name = ended.ended_name->Some_0;
        let ghost before = *self;
        assert(before@.log(root) == before.writer.log(allocation));
        assert(before@.identifier(root) == before.writer.log_identifier(allocation));
        central.hidden.logs.learn_ended_log(&mut self.writer, &ended.home, name);
        assert(self@.logs =~= before@.logs);
        assert(self@.log(root) == self.writer.log(allocation));
        assert(self@.identifier(root) == self.writer.log_identifier(allocation));
        assert(self@.membership_fraction == before@.membership_fraction);
        assert(self@.exclusive_checkpoints =~~= before@.exclusive_checkpoints);
        assert(self@.non_exclusive_checkpoints =~~= before@.non_exclusive_checkpoints);
        assert(self@.known_sealed_logs.remove(root) =~= before@.known_sealed_logs.remove(root)) by {
            assert forall|other: MemoryAllocationLoc|
                other != root implies self@.known_sealed_logs.index(other)
                == before@.known_sealed_logs.index(other) by {
                if self.witnesses.contains_key(other) {
                    assert(self.witnesses.index(other).value() != allocation);
                }
            }
        }
        assert(self@.known_sealed_logs.index(root) == self.writer.known_sealed_logs(allocation));
        assert(before@.known_sealed_logs.index(root) == before.writer.known_sealed_logs(
            allocation,
        ));
        // The membership learns the ended membership's log, and no other.
        let log = ended.said.identifier(root);
        let sealed = self@.known_sealed_logs.index(root).index(log);
        assert(ended.home.log_in(name, allocation)->Some_0.identifier == log);
        assert(self@.known_sealed_logs =~= before@.known_sealed_logs.insert(
            root,
            before@.known_sealed_logs.index(root).insert(log, sealed),
        ));
        assert(self@ == (AddressSpaceMembership {
            known_sealed_logs: before@.known_sealed_logs.insert(
                root,
                before@.known_sealed_logs.index(root).insert(log, sealed),
            ),
            ..before@
        }));
    }

    /// Records the given write of the checkpointed memory writer through the attachment's bytes.
    pub(crate) proof fn observe_write(
        tracked &mut self,
        tracked central: &mut AllocationRecord,
        tracked attachment: &AttachmentToken,
        position: nat,
        value: u8,
        memory_writer: MemoryWriterLoc,
    )
        requires
            old(central).is_kept(),
            attachment@.owns_its_allocation(),
            old(central).id() == attachment@.ownership.allocation.identifier.location,
            old(self).address_space() == attachment@.identifier.address_space,
            member_is_checkpointed(
                old(self)@,
                attachment@.ownership,
                attachment@.identifier.address_space,
            ),
            member_logs_have_log(old(central).logs(), old(self)@, old(central).id()),
            (attachment@.ownership.allocation.policy.allows)(
                member_write_through(attachment@, memory_writer, position, value),
            ),
        ensures
            final(central).is_kept(),
            final(central).id() == old(central).id(),
            final(self).address_space() == old(self).address_space(),
            final(self)@ == member_with_event(
                old(self)@,
                old(central).id(),
                WriterEvent::Write(
                    member_write_through(attachment@, memory_writer, position, value),
                ),
            ),
            member_logs_have_log(final(central).logs(), final(self)@, old(central).id()),
            final(central).logs() == old(central).logs().insert(
                final(self)@.identifier(old(central).id()),
                final(self)@.log(old(central).id()),
            ),
    {
        use_type_invariant(&*self);
        attachment.lemma_is_kept();
        let tracked live = attachment.hold.fraction.borrow();
        let tracked token = &attachment.ownership.token;
        let allocation = token.allocation();
        let root = allocation.root;
        let write = member_write_through(attachment@, memory_writer, position, value);
        lemma_witnesses_agree(&central.hidden.witness, &token.witness);
        lemma_witnesses_agree(self.witnesses.tracked_borrow(root), &token.witness);
        lemma_destroyed_identities_agree(
            &central.hidden,
            &token.records,
            token.names(),
            token.share.ended(),
            &self.writer,
        );
        self.lemma_exclusive_access_as_evidence_says(*token);
        assert(self@.log(root) == self.writer.log(allocation));
        assert(self@.identifier(root) == self.writer.log_identifier(allocation));
        assert(self@.known_sealed_logs.index(root) == self.writer.known_sealed_logs(allocation));
        assert(write == crate::allocation_logs::write_through(
            token.share.data(),
            live.name(),
            memory_writer,
            position,
            value,
        ));
        central.hidden.logs.write_after_checkpoint(
            &mut self.writer,
            live,
            &token.share,
            position,
            value,
            memory_writer,
        );
        let expected = member_with_event(old(self)@, root, WriterEvent::Write(write));
        assert(self@.log(root) == self.writer.log(allocation));
        assert(self@.logs =~= expected.logs);
        assert(self@.known_sealed_logs =~= expected.known_sealed_logs);
        assert(self@.exclusive_checkpoints =~~= expected.exclusive_checkpoints);
        assert(self@.non_exclusive_checkpoints =~~= expected.non_exclusive_checkpoints);
        assert(self@.identifier(root) == self.writer.log_identifier(allocation));
        assert(central.logs() =~= old(central).logs().insert(
            self@.identifier(root),
            self@.log(root),
        ));
    }

    /// Adds the checkpointed memory writer's read of the value through coherent bytes to its log, and gives the read's promise.
    pub(crate) proof fn observe_read(
        tracked &mut self,
        tracked central: &mut AllocationRecord,
        tracked attachment: &AttachmentToken,
        position: nat,
        value: u8,
        memory_writer: MemoryWriterLoc,
    )
        requires
            old(central).is_kept(),
            attachment@.owns_its_allocation(),
            old(central).id() == attachment@.ownership.allocation.identifier.location,
            old(self).address_space() == attachment@.identifier.address_space,
            attachment@.identifier.coherence is Coherent,
            member_is_checkpointed(
                old(self)@,
                attachment@.ownership,
                attachment@.identifier.address_space,
            ),
            member_logs_have_log(old(central).logs(), old(self)@, old(central).id()),
            // TRUSTED (the chip): a load made with exclusive access, after no non-coherent write, returns a value possible for the logs as they are.
            member_has_exclusive_access(
                old(self)@,
                attachment@.ownership,
                attachment@.identifier.address_space,
            ) && !has_non_coherent_write(
                old(central).logs(),
                attachment@.ownership.allocation.policy_epoch,
            ) ==> is_possible_value(
                old(central).logs(),
                followed(
                    old(self)@.log(old(central).id()),
                    old(self)@.identifier(old(central).id()),
                ),
                attachment@.ownership.allocation,
                position,
                value,
            ),
            // TRUSTED (the chip): a load made without exclusive access returns a value that some logs keeping the policy allow.
            !member_has_exclusive_access(
                old(self)@,
                attachment@.ownership,
                attachment@.identifier.address_space,
            ) ==> crate::memory_allocation::read_was_possible(
                attachment@.ownership.allocation.policy.allows,
                old(self)@.identifier(old(central).id()),
                old(self)@.log(old(central).id()),
                old(self)@.known_sealed_logs.index(old(central).id()),
                attachment@.ownership.allocation,
                position,
                value,
            ),
        ensures
            final(central).is_kept(),
            final(central).id() == old(central).id(),
            final(self).address_space() == old(self).address_space(),
            member_read_is_logged(
                final(self)@,
                old(self)@,
                attachment@.ownership,
                attachment@.identifier,
                memory_writer,
                position,
                value,
            ),
            final(central).logs() == old(central).logs().insert(
                final(self)@.identifier(old(central).id()),
                final(self)@.log(old(central).id()),
            ),
    {
        use_type_invariant(&*self);
        attachment.lemma_is_kept();
        let tracked live = attachment.hold.fraction.borrow();
        let tracked token = &attachment.ownership.token;
        let allocation = token.allocation();
        let root = allocation.root;
        let ownership = attachment@.ownership;
        let log = old(self)@.log(root);
        let reader = old(self)@.identifier(root);
        let known = old(self)@.known_sealed_logs.index(root);
        lemma_witnesses_agree(&central.hidden.witness, &token.witness);
        lemma_witnesses_agree(self.witnesses.tracked_borrow(root), &token.witness);
        lemma_destroyed_identities_agree(
            &central.hidden,
            &token.records,
            token.names(),
            token.share.ended(),
            &self.writer,
        );
        self.lemma_exclusive_access_as_evidence_says(*token);
        let exclusive = member_has_exclusive_access(
            old(self)@,
            ownership,
            attachment@.identifier.address_space,
        );
        let data = token.share.data();
        assert(log == self.writer.log(allocation));
        assert(ownership.allocation == data);
        let read = member_write_through_read(
            ownership,
            attachment@.identifier,
            memory_writer,
            position,
            value,
        );
        assert(read == crate::allocation_logs::write_through(
            data,
            live.name(),
            memory_writer,
            position,
            value,
        ));
        let at = central.hidden.logs.read_after_checkpoint(
            &mut self.writer,
            live,
            &token.share,
            position,
            value,
            memory_writer,
        );
        let logs = if exclusive {
            at
        } else {
            choose|logs: WriterEventLogs| #[trigger]
                logs_allow_read(
                    logs,
                    ownership.allocation.policy.allows,
                    reader,
                    log,
                    known,
                    ownership.allocation,
                    position,
                    value,
                )
        };
        let expected = if exclusive && has_non_coherent_write(
            logs,
            ownership.allocation.policy_epoch,
        ) {
            old(self)@
        } else {
            member_with_event(old(self)@, root, WriterEvent::Read(read))
        };
        assert(self@.log(root) == self.writer.log(allocation));
        assert(self@.logs =~= expected.logs);
        assert(self@.known_sealed_logs =~= expected.known_sealed_logs);
        assert(self@.exclusive_checkpoints =~~= expected.exclusive_checkpoints);
        assert(self@.non_exclusive_checkpoints =~~= expected.non_exclusive_checkpoints);
        assert(self@ == expected);
        assert(logs_allow_read(
            logs,
            ownership.allocation.policy.allows,
            reader,
            log,
            known,
            ownership.allocation,
            position,
            value,
        ));
        if exclusive {
            assert(member_are_logs_of_exclusive_writer(logs, old(self)@, ownership));
        }
        assert(self@.identifier(root) == self.writer.log_identifier(allocation));
    }

    /// Records that the log of a membership that ended is sealed in the attachment's allocation, after a checkpoint of this membership.
    pub(crate) proof fn checkpoint_and_observe_seal(
        tracked &mut self,
        tracked central: &mut AllocationRecord,
        tracked attachment: &AttachmentToken,
        tracked ended: &EndedState,
    )
        requires
            old(central).is_kept(),
            old(central).id() == attachment@.ownership.allocation.identifier.location,
            attachment@.owns_its_allocation(),
            old(self).address_space() == attachment@.identifier.address_space,
            ended.said.logs.contains_key(attachment@.ownership.allocation.identifier.location),
        ensures
            final(central).is_kept(),
            final(central).id() == old(central).id(),
            member_logs_have_log(final(central).logs(), final(self)@, old(central).id()),
            final(self).address_space() == old(self).address_space(),
            old(central).logs().contains_key(final(self)@.identifier(old(central).id())) ==> old(
                self,
            )@.logs.contains_key(old(central).id()) && old(self)@.identifier(old(central).id())
                == final(self)@.identifier(old(central).id()),
            exists|checkpointed: AddressSpaceMembership| #[trigger]
                member_is_after_checkpoint(
                    checkpointed,
                    old(self)@,
                    attachment@.ownership,
                    attachment@.identifier.address_space,
                    attachment@.identifier,
                ) && member_knows_sealed_log(
                    final(self)@,
                    checkpointed,
                    attachment@.ownership.allocation.identifier.location,
                    ended.said,
                ),
            adds_counted_checkpoints(
                old(central).logs(),
                final(central).logs(),
                if member_has_exclusive_access(
                    final(self)@,
                    attachment@.ownership,
                    attachment@.identifier.address_space,
                ) {
                    set![final(self)@.identifier(old(central).id())]
                } else {
                    Set::empty()
                },
                final(self)@.identifier(old(central).id()),
                final(self)@.known_sealed_logs.index(old(central).id()),
            ),
            adds_only_checkpoints_to_logs(old(central).logs(), final(central).logs()),
    {
        self.observe_checkpoint(central, attachment);
        let checkpointed = self@;
        let ghost checked = central.logs();
        let root = attachment@.ownership.allocation.identifier.location;
        let exempt = if member_has_exclusive_access(
            checkpointed,
            attachment@.ownership,
            attachment@.identifier.address_space,
        ) {
            set![checkpointed.identifier(root)]
        } else {
            Set::empty()
        };
        central.hidden.logs.core.primitive.logs.lemma_is_consistent();
        self.observe_seal(central, attachment, ended);
        // Sealing the ended log adds no checkpoint, and what the membership knew it still knows the same.
        lemma_counted_checkpoints_none(
            checked,
            central.logs(),
            exempt,
            checkpointed.identifier(root),
            checkpointed.known_sealed_logs.index(root),
        );
        lemma_counted_checkpoints_twice(
            old(central).logs(),
            checked,
            central.logs(),
            exempt,
            checkpointed.identifier(root),
            checkpointed.known_sealed_logs.index(root),
        );
        lemma_counted_checkpoints_weaken(
            old(central).logs(),
            central.logs(),
            exempt,
            exempt,
            checkpointed.identifier(root),
            checkpointed.identifier(root),
            checkpointed.known_sealed_logs.index(root),
            self@.known_sealed_logs.index(root),
        );
        lemma_adds_only_checkpoints_to_logs_twice(old(central).logs(), checked, central.logs());
        assert(member_is_after_checkpoint(
            checkpointed,
            old(self)@,
            attachment@.ownership,
            attachment@.identifier.address_space,
            attachment@.identifier,
        ));
    }

    /// Shows that the logs of an allocation the membership has exclusive access to since its checkpoint are its own log and sealed ones.
    pub(crate) proof fn lemma_exclusive_access_knows_the_logs(
        tracked &self,
        tracked central: &AllocationRecord,
        tracked attachment: &AttachmentToken,
    )
        requires
            central.is_kept(),
            central.id() == attachment@.ownership.allocation.identifier.location,
            attachment@.owns_its_allocation(),
            self.address_space() == attachment@.identifier.address_space,
            member_has_exclusive_access_since_checkpoint(
                self@,
                attachment@.ownership,
                attachment@.identifier.address_space,
            ),
        ensures
            member_are_logs_of_exclusive_writer(central.logs(), self@, attachment@.ownership),
    {
        use_type_invariant(self);
        attachment.lemma_is_kept();
        let tracked token = &attachment.ownership.token;
        token.lemma_is_of_record(central);
        let allocation = token.allocation();
        let root = allocation.root;
        lemma_witnesses_agree(self.witnesses.tracked_borrow(root), &token.witness);
        lemma_destroyed_identities_agree(
            &central.hidden,
            &token.records,
            token.names(),
            token.share.ended(),
            &self.writer,
        );
        self.lemma_exclusive_access_as_evidence_says(*token);
        let logs = central.hidden.logs.lemma_exclusive_access_has_every_log(
            &self.writer,
            &token.share,
        );
        assert(logs == central.logs());
        assert(self@.log(root) == self.writer.log(allocation));
    }

    /// Shows that the logs have the membership's log as it has it, when its latest checkpoint there was made beside others through this attachment.
    pub(crate) proof fn lemma_log_kept_without_exclusive_access(
        tracked &self,
        tracked central: &AllocationRecord,
        tracked attachment: &AttachmentToken,
    )
        requires
            central.is_kept(),
            central.id() == attachment@.ownership.allocation.identifier.location,
            attachment@.owns_its_allocation(),
            self.address_space() == attachment@.identifier.address_space,
            self@.non_exclusive_checkpoints.get(
                attachment@.ownership.allocation.identifier.location,
            ) == Some(attachment@.identifier),
        ensures
            member_logs_have_log(central.logs(), self@, central.id()),
    {
        use_type_invariant(self);
        attachment.lemma_is_kept();
        let tracked live = attachment.hold.fraction.borrow();
        let tracked token = &attachment.ownership.token;
        token.lemma_is_of_record(central);
        let allocation = token.allocation();
        let root = allocation.root;
        assert(self@.non_exclusive_checkpoints.contains_key(root));
        assert(self.witnesses.contains_key(root));
        lemma_witnesses_agree(self.witnesses.tracked_borrow(root), &token.witness);
        assert(self.writer.has_log(allocation));
        let name = self.writer.beside_attachment(allocation)->Some_0;
        // The attachment the record names has the identity of this one, so it is this one.
        central.hidden.logs.lemma_beside_attachment_is_made(&self.writer, live);
        assert(identifier_of(name) == identifier_of(live.name()));
        assert(name.tag.identity == live.name().tag.identity);
        assert(name == live.name());
        central.hidden.logs.lemma_log_kept_without_exclusive_access(&self.writer, live);
        assert(self@.log(root) == self.writer.log(allocation));
        assert(self@.identifier(root) == self.writer.log_identifier(allocation));
    }

    /// Replaces the writer policy of the allocation, by a memory writer with exclusive access there with all of the attachment.
    pub(crate) proof fn replace_policy(
        tracked &self,
        tracked central: &mut AllocationRecord,
        tracked attachment: AttachmentToken,
        policy: WriterPolicy,
    ) -> (tracked replaced: AttachmentToken)
        requires
            old(central).is_kept(),
            old(central).id() == attachment@.ownership.allocation.identifier.location,
            attachment@.owns_its_allocation(),
            attachment@.attachment_fraction == 1real,
            self.address_space() == attachment@.identifier.address_space,
            turn_of(policy) matches Some(turn) ==> self@.relevant_turns.contains(turn),
            member_has_exclusive_access_since_checkpoint(
                self@,
                attachment@.ownership,
                attachment@.identifier.address_space,
            ),
            forall|other: AllocationAttachment| #[trigger]
                attachment@.ownership.attachments.contains(other) && other.coherence is NonCoherent
                    ==> attachment@.ownership.destroyed.contains(other),
        ensures
            final(central).is_kept(),
            final(central).id() == old(central).id(),
            final(central).logs() == old(central).logs(),
            member_is_policy_replaced(replaced@, attachment@, self@, policy, old(central).logs()),
    {
        use_type_invariant(self);
        attachment.lemma_is_kept();
        attachment.ownership.token.lemma_is_of_record(&*central);
        let before = attachment@;
        let tracked AttachmentToken {
            hold,
            ownership: crate::OwnershipFractionToken { token: ownership },
        } = attachment;
        use_type_invariant(&ownership);
        let allocation = ownership.allocation();
        let root = allocation.root;
        lemma_witnesses_agree(self.witnesses.tracked_borrow(root), &ownership.witness);
        let ghost given = ownership;
        let names = ownership.names();
        let tracked OwnershipToken { mut share, witness, records } = ownership;
        let old_data = share.data();
        assert forall|name: AttachmentName| #[trigger]
            share.attachments().contains(name)
                && name.tag.coherence is NonCoherent implies share.ended().contains(name) by {
            let identifier = identifier_of(name);
            assert(before.ownership.attachments.contains(identifier));
            let other = choose|other: AttachmentName|
                share.ended().contains(other) && identifier_of(other) == identifier;
            assert(names.contains(other) && names.contains(name));
        }
        lemma_destroyed_identities_agree(
            &central.hidden,
            &records,
            names,
            share.ended(),
            &self.writer,
        );
        self.lemma_exclusive_access_as_evidence_says(given);
        let logs = central.hidden.logs.replace_policy(&self.writer, &mut share, policy);
        assert(logs == old(central).logs());
        let tracked token = OwnershipToken { share, witness, records };
        assert(token.names() =~= names);
        let tracked replaced = AttachmentToken {
            hold,
            ownership: crate::OwnershipFractionToken { token },
        };
        assert(self@.log(root) == self.writer.log(allocation));
        let expected = AllocationAttachmentFraction {
            ownership: AllocationOwnershipFraction {
                allocation: MemoryAllocation {
                    policy_epoch: before.ownership.allocation.policy_epoch + 1,
                    policy,
                    policy_starting_values:
                        wcontainers_memory_write_logs::allocation_ownership::values_after(
                        logs,
                        self@.identifier(root),
                        before.ownership,
                    ),
                    ..before.ownership.allocation
                },
                ..before.ownership
            },
            ..before
        };
        assert(replaced@.ownership.attachments =~= expected.ownership.attachments);
        assert(replaced@.ownership.destroyed =~= expected.ownership.destroyed);
        assert(self@.identifier(root) == self.writer.log_identifier(allocation));
        assert(before.ownership.allocation == old_data);
        assert(replaced@.ownership.allocation.policy_starting_values
            =~~= expected.ownership.allocation.policy_starting_values);
        assert(member_is_policy_replaced(replaced@, before, self@, policy, logs));
        replaced
    }

    /// Shows that the turn that the policy of an attached allocation names is among those that the membership knows as needed.
    pub(crate) proof fn lemma_turn_is_needed(tracked &self, tracked attachment: &AttachmentToken)
        requires
            attachment@.owns_its_allocation(),
            self.address_space() == attachment@.identifier.address_space,
        ensures
            turn_of(attachment@.ownership.allocation.policy) matches Some(turn)
                ==> self@.relevant_turns.contains(turn),
    {
        use_type_invariant(self);
        use_type_invariant(&attachment.hold);
        attachment.lemma_is_kept();
        let tracked live = attachment.hold.fraction.borrow();
        let tracked share = &attachment.ownership.token.share;
        let named = turn_of(share.data().policy);
        if named is Some {
            // The turn was named when the attachment was made, or by a policy put in place in the one address space with live attachments.
            share.lemma_allows_attachment(live);
            if live.name().tag.turn == named {
                self.writer.lemma_turn_is_needed(&attachment.hold.needed, named->Some_0);
            } else {
                share.lemma_replacement_needs_turn();
                self.writer.lemma_turn_is_needed(&share.needed, named->Some_0);
            }
        }
    }

    /// Shows that a memory writer with exclusive access to an allocation and another one with an attachment of it in its address space are never both there.
    pub(crate) proof fn lemma_exclusive_access_excludes_other_writers(
        tracked &mut self,
        tracked central: &AllocationRecord,
        tracked attachment: &AttachmentToken,
        tracked other: &Self,
        tracked other_attachment: &AttachmentToken,
    )
        requires
            central.is_kept(),
            central.id() == attachment@.ownership.allocation.identifier.location,
            attachment@.owns_its_allocation(),
            other_attachment@.owns_its_allocation(),
            old(self).address_space() == attachment@.identifier.address_space,
            member_has_exclusive_access(
                old(self)@,
                attachment@.ownership,
                attachment@.identifier.address_space,
            ),
            other_attachment@.ownership.allocation.identifier.location
                == attachment@.ownership.allocation.identifier.location,
            other.address_space() == other_attachment@.identifier.address_space,
        ensures
            false,
    {
        use_type_invariant(&*self);
        use_type_invariant(other);
        attachment.lemma_is_kept();
        other_attachment.lemma_is_kept();
        let tracked live = attachment.hold.fraction.borrow();
        let tracked token = &attachment.ownership.token;
        let tracked other_live = other_attachment.hold.fraction.borrow();
        let allocation = token.allocation();
        let root = allocation.root;
        lemma_witnesses_agree(&token.witness, &other_attachment.ownership.token.witness);
        if self.witnesses.contains_key(root) {
            lemma_witnesses_agree(self.witnesses.tracked_borrow(root), &token.witness);
        }
        token.lemma_is_of_record(central);
        lemma_destroyed_identities_agree(
            &central.hidden,
            &token.records,
            token.names(),
            token.share.ended(),
            &self.writer,
        );
        self.lemma_exclusive_access_as_evidence_says(*token);
        central.hidden.logs.lemma_exclusive_access_excludes_other_writers(
            &mut self.writer,
            &token.share,
            &other.writer,
            other_live,
        );
    }
}

/// A membership that no memory writer holds: its fraction, the destroyed attachments it had joined, and what it said when it ended.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct EndedState {
    pub(crate) tracked home: EndedMemoryWriters,
    pub(crate) tracked others: Map<Loc, EndedMemoryWriters>,
    pub(crate) tracked destroyed_attachments: Map<AttachmentName, DestroyedAttachment>,
    pub(crate) tracked witnesses: Map<MemoryAllocationLoc, Witness>,
    pub(crate) ghost said: AddressSpaceMembership,
    /// The name of the memory writer whose membership ended, when one did.
    pub(crate) ghost ended_name: Option<WriterName>,
    /// The sealed logs it knew, per allocation.
    pub(crate) tracked known: Map<AllocationLogsIdentifier, KnownLogs>,
}

impl EndedState {
    /// The identity of the address space whose membership this is.
    pub(crate) open spec fn address_space(self) -> AddressSpaceLoc {
        AddressSpaceLoc(self.home.address_space())
    }

    /// Makes the anchor of a new address space with all of its membership, which no memory writer holds yet.
    pub(crate) proof fn of_new_address_space() -> (tracked made: (AddressSpaceAnchor, Self))
        ensures
            made.0.is_kept(),
            made.1.address_space() == AddressSpaceLoc(made.0.address_space()),
            made.1.said == membership_of_new_address_space(),
            made.0.relevant_turns() == Set::<AccessTurnLoc>::empty(),
    {
        let tracked (anchor, home) = EndedMemoryWriters::of_new_address_space();
        let said = membership_of_new_address_space();
        assert(said.known_sealed_logs =~= known_by_identity(
            Map::<AllocationLogsIdentifier, KnownLogs>::empty(),
            Map::<MemoryAllocationLoc, Witness>::empty(),
        ));
        let tracked made = EndedState {
            home,
            others: Map::tracked_empty(),
            destroyed_attachments: Map::tracked_empty(),
            witnesses: Map::tracked_empty(),
            said,
            ended_name: None,
            known: Map::tracked_empty(),
        };
        (anchor, made)
    }

    /// Shows that the fraction of the address space's membership is positive.
    pub(crate) proof fn lemma_fraction_is_positive(tracked &self)
        ensures
            0real < self.said.membership_fraction,
    {
        use_type_invariant(self);
        self.home.lemma_fraction_is_positive();
    }

    #[verifier::type_invariant]
    spec fn is_consistent(self) -> bool {
        &&& self.home.is_kept()
        &&& !self.others.contains_key(self.home.address_space())
        &&& forall|address_space: Loc| #[trigger]
            self.others.contains_key(address_space) ==> self.others.index(address_space).is_kept()
                && self.others.index(address_space).address_space() == address_space
        &&& forall|name: AttachmentName| #[trigger]
            self.destroyed_attachments.contains_key(name) ==> self.destroyed_attachments.index(
                name,
            ).is_kept() && self.destroyed_attachments.index(name).name() == name && resolves(
                self.witnesses,
                name.tag.allocation,
            )
        &&& witnesses_are_kept(self.witnesses)
        &&& self.said.membership_fraction == self.home.fraction()
        &&& self.said.known_sealed_logs == known_by_identity(self.known, self.witnesses)
        &&& self.said.relevant_turns == self.home.relevant_turns()
        &&& forall|allocation: AllocationLogsIdentifier| #[trigger]
            self.known.contains_key(allocation) ==> self.known.index(allocation).id()
                == allocation.kept && (self.known.index(allocation)@ == WriterEventLogs::empty()
                || resolves(self.witnesses, allocation))
        &&& forall|root: MemoryAllocationLoc| #[trigger]
            self.said.logs.contains_key(root) ==> self.ended_name is Some && resolves(
                self.witnesses,
                self.witnesses.index(root).value(),
            ) && self.witnesses.contains_key(root) && {
                let had = self.home.log_in(
                    self.ended_name->Some_0,
                    self.witnesses.index(root).value(),
                );
                &&& had is Some
                &&& had->Some_0.identifier == self.said.logs.index(root).0
                &&& had->Some_0.events == self.said.logs.index(root).1@
            }
    }
}

} // verus!
