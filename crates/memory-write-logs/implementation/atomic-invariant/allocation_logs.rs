// The tokens each party has in hand: a fraction of an allocation's ownership, an attachment, an ended attachment, a memory
// writer, and memory writers that ended. Each is a real `vstd` resource; nothing here is a plain fact.
use vstd::prelude::*;
use vstd::resource::algebra::ResourceAlgebra;
use vstd::resource::map::{GhostMapAuth, GhostPersistentPointsTo, GhostPointsTo};
use vstd::resource::pcm::Resource;
use vstd::resource::relations::*;
use vstd::resource::Loc;
use wcontainers_memory_write_logs::allocation_ownership::*;
use wcontainers_memory_write_logs::memory_allocation::*;
use wcontainers_memory_write_logs::writer_policy::*;
use wcontainers_memory_write_logs::Coherence;

use crate::log_core::*;
use crate::memory_allocation::*;
use crate::shares::*;

verus! {

broadcast use {vstd::set::group_set_lemmas, crate::shares::group_shares};

/// The identity of the write logs of one allocation, from its creation to its free.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) ghost struct AllocationLogsIdentifier {
    /// The allocation's identity, where the one entry that names the other four locations is.
    pub(crate) root: MemoryAllocationLoc,
    /// Where the fractions of the allocation's ownership are.
    pub(crate) ownership: Loc,
    /// Where the allocation's attachments are.
    pub(crate) attachments: Loc,
    /// Where the allocation's logs are.
    pub(crate) logs: Loc,
    /// Where the kept write-log primitive of the allocation is.
    pub(crate) kept: Loc,
}

/// The name of a memory writer among the members of its address space; the tag is the identity of the memory writer's own logs.
#[allow(dead_code, reason = "only proof code names the type, and the plain build has none")]
pub(crate) type WriterName = Name<Loc>;

/// A fraction of the membership of one address space, all of which agree on the turns that a memory writer needs there.
#[allow(dead_code, reason = "only proof code names the type, and the plain build has none")]
pub(crate) type MembershipShares = Shares<Loc, ()>;

/// What every fraction of a membership agrees on: the relevant turns, whatever memory writers are members.
pub(crate) open spec fn membership_agreement(relevant_turns: Set<AccessTurnLoc>) -> Agreed<
    Loc,
    (),
> {
    Agreed { facts: (), turns: relevant_turns, allows_name: |name: WriterName| true }
}

/// What an attachment is: the address space it is in, the coherence of its bytes, and the allocation it attaches.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) ghost struct AttachmentFacts {
    pub(crate) address_space: Loc,
    pub(crate) coherence: Coherence,
    pub(crate) allocation: AllocationLogsIdentifier,
    /// The identifier of the allocation it attaches, as the interface names it.
    pub(crate) identifier: MemoryAllocationIdentifier,
    /// How many attachments of the allocation were made before this one.
    pub(crate) serial: nat,
    /// Where the fractions of the attachment are.
    pub(crate) fractions: Loc,
    /// The attachment's own identity, where the record that names the attachment is.
    pub(crate) identity: Loc,
    /// The turn that the allocation's policy named when the attachment was made.
    pub(crate) turn: Option<AccessTurnLoc>,
}

/// The name of one attachment of an allocation, from the attach to the end of time.
#[allow(dead_code, reason = "only proof code names the type, and the plain build has none")]
pub(crate) type AttachmentName = Name<AttachmentFacts>;

/// The turn that a writer needs a fraction of under the policy, none when the policy lets writers access in parallel.
pub(crate) open spec fn turn_of(policy: WriterPolicy) -> Option<AccessTurnLoc> {
    match policy.access_ordering {
        AccessOrdering::Serial { turn } => Some(turn@),
        AccessOrdering::Parallel => None,
    }
}

/// Where the policy of an allocation was put in place of an earlier one.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) ghost struct PolicyReplacement {
    /// The one address space that had live attachments of the allocation then.
    pub(crate) address_space: Loc,
    /// The attachments that had been destroyed by then.
    pub(crate) destroyed: Set<AttachmentName>,
}

/// What every fraction of an allocation's ownership agrees on.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) ghost struct OwnershipFacts {
    pub(crate) policy: PolicyData,
    /// How the policy came to be in place, none for the policy that the allocation was made with.
    pub(crate) replacement: Option<PolicyReplacement>,
}

impl OwnershipFacts {
    /// An attachment was made under the turn of the policy as it is, or was there when the policy was replaced: destroyed, or in the one address space.
    pub(crate) open spec fn allows_name(self, name: AttachmentName) -> bool {
        ||| name.tag.turn == turn_of(self.policy.policy)
        ||| self.replacement matches Some(replacement) && (name.tag.address_space
            == replacement.address_space || replacement.destroyed.contains(name))
    }

    /// What every fraction of the ownership agrees on when it agrees on these facts, which is of no turn.
    pub(crate) open spec fn agreement(self) -> Agreed<AttachmentFacts, OwnershipFacts> {
        Agreed {
            facts: self,
            turns: Set::empty(),
            allows_name: |name: AttachmentName| self.allows_name(name),
        }
    }
}

/// A fraction of the ownership of one allocation.
#[allow(dead_code, reason = "only proof code names the type, and the plain build has none")]
pub(crate) type OwnershipShares = Shares<AttachmentFacts, OwnershipFacts>;

/// The evidence that a turn, when there is one, is among those needed in an address space, which holds for as long as the address space exists.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct RelevantTurn {
    pub(crate) tracked seen: Option<Resource<MembershipShares>>,
}

impl RelevantTurn {
    /// Whether this is the evidence of the turn in the address space.
    pub(crate) closed spec fn shows(
        &self,
        turn: Option<AccessTurnLoc>,
        address_space: Loc,
    ) -> bool {
        turn matches Some(turn) ==> self.seen matches Some(seen) && seen.loc() == address_space
            && seen.value() == MembershipShares::saw(turn)
    }

    /// Makes the evidence with a reference to a share that agrees on the relevant turns with every other.
    pub(crate) proof fn new(
        tracked share: &Resource<MembershipShares>,
        turn: Option<AccessTurnLoc>,
    ) -> (tracked needed: Self)
        requires
            share.value() is Value,
            share.value()->data is Some,
            turn matches Some(turn) ==> share.value()->data->Some_0.turns.contains(turn),
        ensures
            needed.shows(turn, share.loc()),
    {
        if turn is Some {
            share.validate();
            lemma_seen_turn_keeps_every_other_holder(share.value(), turn->Some_0);
            RelevantTurn {
                seen: Some(share.duplicate_previous(MembershipShares::saw(turn->Some_0))),
            }
        } else {
            RelevantTurn { seen: None }
        }
    }

    /// Returns a copy of the evidence.
    pub(crate) proof fn duplicate(
        tracked &self,
        turn: Option<AccessTurnLoc>,
        address_space: Loc,
    ) -> (tracked copy: Self)
        requires
            self.shows(turn, address_space),
        ensures
            copy.shows(turn, address_space),
    {
        if turn is Some {
            let tracked seen = self.seen.tracked_borrow();
            let evidence = MembershipShares::saw(turn->Some_0);
            assert(evidence.is_sound());
            assert(MembershipShares::op(evidence, evidence)->names =~= evidence->names);
            assert(MembershipShares::op(evidence, evidence)->known =~= evidence->known);
            assert(MembershipShares::op(evidence, evidence)->seen =~= evidence->seen);
            assert(MembershipShares::op(evidence, evidence) == evidence);
            RelevantTurn { seen: Some(seen.duplicate_previous(evidence)) }
        } else {
            RelevantTurn { seen: None }
        }
    }

    /// Shows that the turn is among the relevant turns of every share of the address space's membership.
    pub(crate) proof fn lemma_is_agreed(
        tracked &self,
        tracked share: &Resource<MembershipShares>,
        turn: AccessTurnLoc,
    )
        requires
            self.shows(Some(turn), share.loc()),
            share.value() is Value,
            share.value()->data is Some,
        ensures
            share.value()->data->Some_0.turns.contains(turn),
    {
        let tracked both = share.join_shared(self.seen.tracked_borrow());
        both.validate();
        lemma_seen_turn_is_agreed(share.value(), turn, both.value());
    }
}

/// What a memory writer's last step in an allocation saw, when it made that step with exclusive access.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) ghost struct ExclusiveStep {
    /// The identifiers of the logs that existed when the step was made.
    pub(crate) logs: Set<MemoryWriterIdentifier>,
    /// The names of the attachments that had ended by the step.
    pub(crate) destroyed_attachments_seen: Set<AttachmentName>,
    /// How many logs had begun.
    pub(crate) begun: nat,
}

/// A memory writer's own log in one allocation, as it was at the memory writer's last step there.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) ghost struct OwnLog {
    pub(crate) identifier: MemoryWriterIdentifier,
    pub(crate) events: Seq<WriterEvent>,
    pub(crate) exclusive: Option<ExclusiveStep>,
    /// The attachment the step was made through, when it was made beside others.
    pub(crate) beside: Option<AttachmentName>,
    /// The address space the memory writer belongs to.
    pub(crate) home: Loc,
}

/// A fraction of one allocation's ownership, which says who can still reach the memory and all of which freeing the allocation needs.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct OwnershipShare {
    pub(crate) tracked share: Resource<OwnershipShares>,
    /// The attachments made with this fraction that were destroyed, each with the evidence that it was destroyed.
    pub(crate) tracked ended: Map<AttachmentName, DestroyedAttachment>,
    /// The evidence of the policy's turn in the address space that the policy was replaced in, when it was.
    pub(crate) tracked needed: RelevantTurn,
    /// The attachments that had been destroyed when the policy was replaced, each with the evidence that it was destroyed.
    pub(crate) tracked destroyed_before_policy: Map<AttachmentName, DestroyedAttachment>,
}

impl OwnershipShare {
    /// Where the fractions of this allocation's ownership are.
    pub(crate) closed spec fn id(&self) -> Loc {
        self.share.loc()
    }

    /// How much of the ownership this is; all fractions add to 1.
    pub(crate) closed spec fn fraction(&self) -> real {
        self.share.value()->fraction
    }

    /// The attachments that were made with this fraction, ended ones too.
    pub(crate) closed spec fn attachments(&self) -> Set<AttachmentName> {
        self.share.value()->names
    }

    /// The allocation, its writer policy, the policy's epoch and the values the bytes could have when it began.
    pub(crate) closed spec fn data(&self) -> PolicyData {
        self.share.value()->data->Some_0.facts.policy
    }

    /// How the policy came to be in place of an earlier one, when it did.
    pub(crate) closed spec fn replacement(&self) -> Option<PolicyReplacement> {
        self.share.value()->data->Some_0.facts.replacement
    }

    /// The attachments made with this fraction that were destroyed.
    pub(crate) open spec fn ended(&self) -> Set<AttachmentName> {
        self.ended.dom()
    }

    /// Whether the proof values agree with each other; an implementation keeps this as a type invariant.
    pub(crate) closed spec fn is_kept(&self) -> bool {
        &&& self.share.value() is Value
        &&& self.share.value()->fraction > 0real
        &&& self.share.value()->data matches Some(agreed) && agreed == agreed.facts.agreement()
        &&& forall|name: AttachmentName| #[trigger]
            self.ended.contains_key(name) ==> self.ended.index(name).is_kept() && self.ended.index(
                name,
            ).name() == name
        &&& self.replacement() matches Some(replacement) ==> {
            &&& self.needed.shows(turn_of(self.data().policy), replacement.address_space)
            &&& destroyed_cover(self.destroyed_before_policy, replacement.destroyed)
        }
    }

    /// Shows that a fraction of the ownership is more than nothing.
    pub(crate) proof fn lemma_fraction_is_positive(&self)
        requires
            self.is_kept(),
        ensures
            0real < self.fraction(),
    {
    }

    /// Whether no attachment made with this fraction was through non-coherent bytes.
    pub(crate) open spec fn has_only_coherent_attachments(&self) -> bool {
        forall|attachment: AttachmentName| #[trigger]
            self.attachments().contains(attachment) ==> attachment.tag.coherence is Coherent
    }

    /// Takes a part of this fraction, which is of no attachment.
    pub(crate) proof fn split_to(tracked &mut self, fraction: real) -> (tracked other: Self)
        requires
            old(self).is_kept(),
            0real < fraction < old(self).fraction(),
        ensures
            final(self).is_kept(),
            other.is_kept(),
            final(self).id() == old(self).id(),
            other.id() == old(self).id(),
            final(self).data() == old(self).data(),
            other.data() == old(self).data(),
            final(self).fraction() == old(self).fraction() - fraction,
            other.fraction() == fraction,
            final(self).attachments() == old(self).attachments(),
            other.attachments() == Set::<AttachmentName>::empty(),
            final(self).ended() == old(self).ended(),
            other.ended() == Set::<AttachmentName>::empty(),
    {
        let tracked (needed, destroyed_before_policy) = self.copy_replacement();
        let before = self.share.value();
        let tracked mut held = Resource::create_unit(self.share.loc());
        vstd::modes::tracked_swap(&mut self.share, &mut held);
        let given = Shares::Value {
            fraction: fraction,
            names: Set::empty(),
            known: Set::empty(),
            data: before->data,
            seen: Set::empty(),
            anchor: false,
        };
        let kept = Shares::Value {
            fraction: before->fraction - fraction,
            names: before->names,
            known: before->known,
            data: before->data,
            seen: before->seen,
            anchor: before->anchor,
        };
        held.validate();
        assert(kept.is_sound());
        assert(given.is_sound());
        assert(kept->names.disjoint(given->names));
        assert(kept->names.union(given->names) =~= before->names);
        assert(kept->known.union(given->known) =~= before->known);
        assert(kept->seen.union(given->seen) =~= before->seen);
        assert(before == OwnershipShares::op(kept, given));
        let tracked (kept_share, given_share) = held.split(kept, given);
        self.share = kept_share;
        let tracked other = OwnershipShare {
            share: given_share,
            ended: Map::tracked_empty(),
            needed,
            destroyed_before_policy,
        };
        assert(other.ended() =~= Set::<AttachmentName>::empty());
        other
    }

    /// Returns a copy of the evidence of how the policy came to be in place of an earlier one.
    proof fn copy_replacement(tracked &self) -> (tracked copy: (
        RelevantTurn,
        Map<AttachmentName, DestroyedAttachment>,
    ))
        requires
            self.is_kept(),
        ensures
            self.replacement() matches Some(replacement) ==> {
                &&& copy.0.shows(turn_of(self.data().policy), replacement.address_space)
                &&& destroyed_cover(copy.1, replacement.destroyed)
            },
    {
        if self.replacement() is Some {
            let replacement = self.replacement()->Some_0;
            (
                self.needed.duplicate(turn_of(self.data().policy), replacement.address_space),
                copy_destroyed(&self.destroyed_before_policy, replacement.destroyed),
            )
        } else {
            (RelevantTurn { seen: None }, Map::tracked_empty())
        }
    }

    /// Shows that the evidence of the policy's turn is of the address space that the policy was replaced in.
    pub(crate) proof fn lemma_replacement_needs_turn(&self)
        requires
            self.is_kept(),
        ensures
            self.replacement() matches Some(replacement) ==> self.needed.shows(
                turn_of(self.data().policy),
                replacement.address_space,
            ),
    {
    }

    /// Shows that an attachment still attached was made under the policy's turn, or is in the address space that the policy was replaced in.
    pub(crate) proof fn lemma_allows_attachment(tracked &self, tracked attachment: &Attachment)
        requires
            self.is_kept(),
            attachment.is_kept(),
            attachment.allocation().ownership == self.id(),
        ensures
            attachment.name().tag.turn == turn_of(self.data().policy) || (
            self.replacement() matches Some(replacement) && attachment.address_space()
                == replacement.address_space),
    {
        let name = attachment.name();
        let tracked both = self.share.join_shared(&attachment.evidence);
        both.validate();
        lemma_known_name_is_allowed(self.share.value(), name, both.value());
        if self.replacement() is Some && self.replacement()->Some_0.destroyed.contains(name) {
            let tracked mut ended = self.destroyed_before_policy.tracked_borrow(
                name,
            ).ended.duplicate();
            ended.disjoint(&attachment.live);
            assert(false);
        }
    }

    /// Puts the evidence that an attachment was destroyed into this fraction.
    pub(crate) proof fn add_destroyed(tracked &mut self, tracked ended: DestroyedAttachment)
        requires
            old(self).is_kept(),
            ended.is_kept(),
        ensures
            final(self).is_kept(),
            final(self).id() == old(self).id(),
            final(self).data() == old(self).data(),
            final(self).fraction() == old(self).fraction(),
            final(self).attachments() == old(self).attachments(),
            final(self).ended() == old(self).ended().insert(ended.name()),
    {
        let name = ended.name();
        self.ended.tracked_insert(name, ended);
        assert(self.ended() =~= old(self).ended().insert(name));
    }

    /// Shows that two fractions of one allocation's ownership add to at most all of it.
    pub(crate) proof fn lemma_fractions_are_bounded(tracked &mut self, tracked other: &Self)
        requires
            old(self).is_kept(),
            other.is_kept(),
            old(self).id() == other.id(),
        ensures
            *final(self) == *old(self),
            old(self).fraction() + other.fraction() <= 1real,
    {
        self.share.validate_2(&other.share);
    }

    /// Shows that two fractions of one allocation's ownership agree on its writer policy.
    pub(crate) proof fn lemma_fractions_agree(tracked &mut self, tracked other: &Self)
        requires
            old(self).is_kept(),
            other.is_kept(),
            old(self).id() == other.id(),
        ensures
            *final(self) == *old(self),
            old(self).data() == other.data(),
    {
        self.share.validate_2(&other.share);
    }

    /// Puts another fraction of the same allocation's ownership into this one.
    pub(crate) proof fn combine(tracked &mut self, tracked other: Self)
        requires
            old(self).is_kept(),
            other.is_kept(),
            old(self).id() == other.id(),
        ensures
            final(self).is_kept(),
            final(self).id() == old(self).id(),
            final(self).data() == old(self).data(),
            other.data() == old(self).data(),
            final(self).fraction() == old(self).fraction() + other.fraction(),
            final(self).attachments() == old(self).attachments().union(other.attachments()),
            final(self).ended() == old(self).ended().union(other.ended()),
    {
        let tracked mut held = Resource::create_unit(self.share.loc());
        vstd::modes::tracked_swap(&mut self.share, &mut held);
        let tracked OwnershipShare { share, ended, needed: _, destroyed_before_policy: _ } = other;
        let tracked joined = held.join(share);
        joined.validate();
        self.share = joined;
        self.ended.tracked_union_prefer_right(ended);
        assert(self.ended() =~= old(self).ended().union(other.ended()));
    }
}

/// One attachment of an allocation to an address space from the attach until it is destroyed, which every access through the attachment's bytes has.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct Attachment {
    pub(crate) tracked live: GhostPointsTo<AttachmentName, bool>,
    /// The evidence that the attachment is one of those made with the allocation's ownership.
    pub(crate) tracked evidence: Resource<OwnershipShares>,
}

impl Attachment {
    pub(crate) closed spec fn name(&self) -> AttachmentName {
        self.live.key()
    }

    /// The address space the attachment is in: every memory writer that belongs to it is a writer of the allocation.
    pub(crate) open spec fn address_space(&self) -> Loc {
        self.name().tag.address_space
    }

    /// The coherence of the bytes the attachment gives, which the per-chip code states and no caller chooses.
    pub(crate) open spec fn coherence(&self) -> Coherence {
        self.name().tag.coherence
    }

    /// The write logs of the allocation the attachment attaches.
    pub(crate) open spec fn allocation(&self) -> AllocationLogsIdentifier {
        self.name().tag.allocation
    }

    /// Whether the proof values agree with each other; an implementation keeps this as a type invariant.
    pub(crate) closed spec fn is_kept(&self) -> bool {
        &&& self.live.id() == self.live.key().tag.allocation.attachments
        &&& self.live.value()
        &&& self.evidence.loc() == self.live.key().tag.allocation.ownership
        &&& self.evidence.value() == OwnershipShares::knows(self.live.key())
    }
}

/// An attachment that was destroyed, after each core's invalidate: the evidence that no store through it is still to land.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct DestroyedAttachment {
    pub(crate) tracked ended: GhostPersistentPointsTo<AttachmentName, bool>,
}

impl DestroyedAttachment {
    pub(crate) closed spec fn name(&self) -> AttachmentName {
        self.ended.key()
    }

    /// Whether the proof values agree with each other; an implementation keeps this as a type invariant.
    pub(crate) closed spec fn is_kept(&self) -> bool {
        &&& self.ended.id() == self.ended.key().tag.allocation.attachments
        &&& !self.ended.value()
    }
}

/// Whether there is the evidence that each of the attachments was destroyed.
pub(crate) open spec fn destroyed_cover(
    evidence: Map<AttachmentName, DestroyedAttachment>,
    names: Set<AttachmentName>,
) -> bool {
    forall|name: AttachmentName| #[trigger]
        names.contains(name) ==> evidence.contains_key(name) && evidence.index(name).is_kept()
            && evidence.index(name).name() == name
}

/// Returns a copy of the evidence that each of the attachments was destroyed.
pub(crate) proof fn copy_destroyed(
    tracked evidence: &Map<AttachmentName, DestroyedAttachment>,
    names: Set<AttachmentName>,
) -> (tracked copy: Map<AttachmentName, DestroyedAttachment>)
    requires
        destroyed_cover(*evidence, names),
    ensures
        destroyed_cover(copy, names),
    decreases names.len(),
{
    if names.len() == 0 {
        names.lemma_len0_is_empty();
        Map::tracked_empty()
    } else {
        let name = names.choose();
        let tracked mut copy = copy_destroyed(evidence, names.remove(name));
        let tracked ended = evidence.tracked_borrow(name).ended.duplicate();
        copy.tracked_insert(name, DestroyedAttachment { ended });
        assert forall|other: AttachmentName| #[trigger]
            names.contains(other) implies copy.contains_key(other) && copy.index(other).is_kept()
            && copy.index(other).name() == other by {
            if other != name {
                assert(names.remove(name).contains(other));
            }
        }
        copy
    }
}

/// Whether each ended memory writer's logs come with the evidence that the allocations they are in have them.
pub(crate) closed spec fn evidence_is_of_logs(
    ended: Map<WriterName, GhostMapAuth<AllocationLogsIdentifier, OwnLog>>,
    evidence: Map<
        WriterName,
        Map<AllocationLogsIdentifier, GhostPersistentPointsTo<MemoryWriterIdentifier, Loc>>,
    >,
) -> bool {
    &&& evidence.dom() == ended.dom()
    &&& forall|name: WriterName| #[trigger]
        ended.contains_key(name) ==> {
            &&& ended.index(name).id() == name.tag
            &&& evidence.index(name).dom() == ended.index(name)@.dom()
            &&& forall|allocation: AllocationLogsIdentifier| #[trigger]
                evidence.index(name).contains_key(allocation) ==> {
                    &&& evidence.index(name).index(allocation).id() == allocation.logs
                    &&& evidence.index(name).index(allocation).key() == ended.index(name)@.index(
                        allocation,
                    ).identifier
                    &&& evidence.index(name).index(allocation).value() == ended.index(name).id()
                }
        }
}

/// The one anchor of an address space's membership, which there is once for each address space.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct AddressSpaceAnchor {
    pub(crate) tracked anchor: Resource<MembershipShares>,
}

impl AddressSpaceAnchor {
    /// What the anchor is in the membership: no fraction, the relevant turns, and the one that no other holder has.
    pub(crate) open spec fn anchor_value(relevant_turns: Set<AccessTurnLoc>) -> MembershipShares {
        MembershipShares::Value {
            fraction: 0real,
            names: Set::empty(),
            known: Set::empty(),
            data: Some(membership_agreement(relevant_turns)),
            seen: Set::empty(),
            anchor: true,
        }
    }

    /// The turns that a memory writer of the address space needs.
    pub(crate) closed spec fn relevant_turns(&self) -> Set<AccessTurnLoc> {
        self.anchor.value()->data->Some_0.turns
    }

    /// The address space whose membership the anchor is of.
    pub(crate) closed spec fn address_space(&self) -> Loc {
        self.anchor.loc()
    }

    /// Whether the proof values agree with each other; an implementation keeps this as a type invariant.
    pub(crate) closed spec fn is_kept(&self) -> bool {
        self.anchor.value() == Self::anchor_value(self.relevant_turns())
    }

    /// Makes the evidence that a turn, when there is one, is among the relevant turns.
    pub(crate) proof fn show_relevant_turn(
        tracked &self,
        turn: Option<AccessTurnLoc>,
    ) -> (tracked needed: RelevantTurn)
        requires
            self.is_kept(),
            turn matches Some(turn) ==> self.relevant_turns().contains(turn),
        ensures
            needed.shows(turn, self.address_space()),
    {
        RelevantTurn::new(&self.anchor, turn)
    }

    /// Shows that two anchors are of two address spaces.
    pub(crate) proof fn lemma_anchors_are_two(tracked &mut self, tracked other: &Self)
        requires
            old(self).is_kept(),
            other.is_kept(),
        ensures
            *final(self) == *old(self),
            old(self).address_space() != other.address_space(),
    {
        if self.anchor.loc() == other.anchor.loc() {
            self.anchor.validate_2(&other.anchor);
            assert(false);
        }
    }
}

/// Memory writers of one address space that ended, with their fraction of its membership and their own logs as they left them.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct EndedMemoryWriters {
    pub(crate) tracked piece: Resource<MembershipShares>,
    pub(crate) tracked ended: Map<WriterName, GhostMapAuth<AllocationLogsIdentifier, OwnLog>>,
    /// The entry of each of their logs among the logs present in its allocation, made persistent when the memory writer ended.
    pub(crate) tracked ended_present: Map<
        WriterName,
        Map<AllocationLogsIdentifier, GhostPersistentPointsTo<MemoryWriterIdentifier, Loc>>,
    >,
}

impl EndedMemoryWriters {
    /// The address space these memory writers belonged to.
    pub(crate) closed spec fn address_space(&self) -> Loc {
        self.piece.loc()
    }

    /// The fraction of the address space's membership that these memory writers held.
    pub(crate) closed spec fn fraction(&self) -> real {
        self.piece.value()->fraction
    }

    /// The turns that a memory writer of the address space needs.
    pub(crate) closed spec fn relevant_turns(&self) -> Set<AccessTurnLoc> {
        self.piece.value()->data->Some_0.turns
    }

    /// Whether the fraction is of the ended memory writers and of the given ones beside them.
    pub(crate) closed spec fn is_bundle_with(&self, beside: Set<WriterName>) -> bool {
        &&& self.piece.value() is Value
        &&& self.piece.value()->fraction > 0real
        &&& self.piece.value()->data == Some(membership_agreement(self.relevant_turns()))
        &&& self.piece.value()->names == self.ended.dom().union(beside)
        &&& evidence_is_of_logs(self.ended, self.ended_present)
    }

    /// Whether the proof values agree with each other; an implementation keeps this as a type invariant.
    pub(crate) closed spec fn is_kept(&self) -> bool {
        self.is_bundle_with(Set::empty())
    }

    /// The log each ended memory writer had in the allocation, by its name.
    pub(crate) closed spec fn log_in(
        &self,
        name: WriterName,
        allocation: AllocationLogsIdentifier,
    ) -> Option<OwnLog> {
        if self.ended.contains_key(name) && self.ended.index(name)@.contains_key(allocation) {
            Some(self.ended.index(name)@.index(allocation))
        } else {
            None
        }
    }

    /// Makes the anchor of a new address space with all of its membership, which no memory writer holds yet.
    pub(crate) proof fn of_new_address_space() -> (tracked made: (AddressSpaceAnchor, Self))
        ensures
            made.0.is_kept(),
            made.1.is_kept(),
            made.1.address_space() == made.0.address_space(),
            made.1.fraction() == 1real,
            made.0.relevant_turns() == Set::<AccessTurnLoc>::empty(),
            made.1.relevant_turns() == Set::<AccessTurnLoc>::empty(),
    {
        let membership = MembershipShares::Value {
            fraction: 1real,
            names: Set::empty(),
            known: Set::empty(),
            data: Some(membership_agreement(Set::empty())),
            seen: Set::empty(),
            anchor: false,
        };
        let anchor = AddressSpaceAnchor::anchor_value(Set::empty());
        let whole = MembershipShares::Value {
            fraction: 1real,
            names: Set::empty(),
            known: Set::empty(),
            data: Some(membership_agreement(Set::empty())),
            seen: Set::empty(),
            anchor: true,
        };
        assert(anchor.is_sound());
        assert(membership.is_sound());
        assert(Set::<WriterName>::empty().union(Set::empty()) =~= Set::<WriterName>::empty());
        assert(Set::<AccessTurnLoc>::empty().union(Set::empty()) =~= Set::<AccessTurnLoc>::empty());
        assert(MembershipShares::op(anchor, membership) == whole);
        let tracked (anchor, piece) = Resource::alloc(whole).split(anchor, membership);
        let tracked made = EndedMemoryWriters {
            piece,
            ended: Map::tracked_empty(),
            ended_present: Map::tracked_empty(),
        };
        assert(made.ended_present.dom() =~= made.ended.dom());
        assert(made.piece.value()->names =~= made.ended.dom().union(Set::<WriterName>::empty()));
        (AddressSpaceAnchor { anchor }, made)
    }

    /// Shows that the fraction of the address space's membership that these memory writers held is positive.
    pub(crate) proof fn lemma_fraction_is_positive(tracked &self)
        requires
            self.is_kept(),
        ensures
            0real < self.fraction(),
    {
    }

    /// Puts other ended memory writers of the same address space with these.
    pub(crate) proof fn absorb(
        tracked &mut self,
        tracked other: EndedMemoryWriters,
        beside: Set<WriterName>,
    )
        requires
            old(self).is_bundle_with(beside),
            other.is_bundle_with(Set::empty()),
            other.piece.loc() == old(self).piece.loc(),
        ensures
            final(self).is_bundle_with(beside),
            final(self).piece.loc() == old(self).piece.loc(),
            final(self).piece.value()->fraction == old(self).piece.value()->fraction
                + other.piece.value()->fraction,
            final(self).piece.value()->data == old(self).piece.value()->data,
            other.piece.value()->data == old(self).piece.value()->data,
            final(self).piece.value()->fraction <= 1real,
            final(self).ended.dom() == old(self).ended.dom().union(other.ended.dom()),
            forall|name: WriterName| #[trigger]
                old(self).ended.contains_key(name) ==> final(self).ended.index(name) == old(
                    self,
                ).ended.index(name),
            forall|name: WriterName| #[trigger]
                other.ended.contains_key(name) ==> final(self).ended.index(name)
                    == other.ended.index(name) && !beside.contains(name),
    {
        let tracked EndedMemoryWriters { piece, ended, ended_present } = other;
        let tracked mut held = Resource::create_unit(self.piece.loc());
        vstd::modes::tracked_swap(&mut self.piece, &mut held);
        let tracked joined = held.join(piece);
        joined.validate();
        self.piece = joined;
        assert(old(self).piece.value()->names.disjoint(other.piece.value()->names));
        assert forall|name: WriterName| #[trigger] other.ended.contains_key(name) implies !old(
            self,
        ).ended.contains_key(name) && !beside.contains(name) by {
            assert(other.piece.value()->names.contains(name));
            if old(self).ended.contains_key(name) || beside.contains(name) {
                assert(old(self).piece.value()->names.contains(name));
            }
        }
        self.ended.tracked_union_prefer_right(ended);
        self.ended_present.tracked_union_prefer_right(ended_present);
        assert(self.ended_present.dom() =~= self.ended.dom());
        assert(self.piece.value()->names =~= self.ended.dom().union(beside));
        assert(self.ended.dom() =~= old(self).ended.dom().union(other.ended.dom()));
    }
}

/// One instance of something that writes sequentially, with its own log in each allocation and what it knows of other writers.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct MemoryWriter {
    pub(crate) ghost number: nat,
    pub(crate) ghost home: Loc,
    pub(crate) tracked own: GhostMapAuth<AllocationLogsIdentifier, OwnLog>,
    pub(crate) tracked present: Map<
        AllocationLogsIdentifier,
        GhostPointsTo<MemoryWriterIdentifier, Loc>,
    >,
    pub(crate) tracked bundles: Map<Loc, EndedMemoryWriters>,
    pub(crate) tracked destroyed_attachments: Map<AttachmentName, DestroyedAttachment>,
    pub(crate) tracked known: Map<AllocationLogsIdentifier, KnownLogs>,
    pub(crate) ghost checkpointed: Set<AllocationLogsIdentifier>,
}

impl MemoryWriter {
    /// The address space the memory writer belongs to, from its start to its end.
    pub(crate) closed spec fn address_space(&self) -> Loc {
        self.home
    }

    pub(crate) closed spec fn name(&self) -> WriterName {
        Name { number: self.number, tag: self.own.id() }
    }

    /// The fraction of an address space's membership that this memory writer holds, with those that ended into it.
    pub(crate) closed spec fn membership_fraction(&self, address_space: Loc) -> real {
        if self.bundles.contains_key(address_space) {
            self.bundles.index(address_space).piece.value()->fraction
        } else {
            0real
        }
    }

    /// The turns that a memory writer of its address space needs.
    pub(crate) closed spec fn relevant_turns(&self) -> Set<AccessTurnLoc> {
        self.bundles.index(self.home).piece.value()->data->Some_0.turns
    }

    /// Whether the memory writer has joined the ended attachment: the acquire after it was destroyed.
    pub(crate) closed spec fn has_joined_destroyed(&self, attachment: AttachmentName) -> bool {
        self.destroyed_attachments.contains_key(attachment)
    }

    /// Whether the memory writer has a log of its own in the allocation.
    pub(crate) closed spec fn has_log(&self, allocation: AllocationLogsIdentifier) -> bool {
        self.own@.contains_key(allocation)
    }

    /// The identifier of the memory writer's own log in the allocation.
    pub(crate) closed spec fn log_identifier(
        &self,
        allocation: AllocationLogsIdentifier,
    ) -> MemoryWriterIdentifier {
        self.own@.index(allocation).identifier
    }

    /// The memory writer's own log in the allocation, as it was at its last step there.
    pub(crate) closed spec fn log(&self, allocation: AllocationLogsIdentifier) -> WriterEventLog {
        WriterEventLog(self.own@.index(allocation).events)
    }

    /// Whether the memory writer's last step in the allocation was made with exclusive access, and no memory writer or attachment ended into it since.
    pub(crate) closed spec fn is_checkpointed_in(
        &self,
        allocation: AllocationLogsIdentifier,
    ) -> bool {
        self.checkpointed.contains(allocation)
    }

    /// The attachment the memory writer's latest step in the allocation was made through, when it was made beside others.
    pub(crate) closed spec fn beside_attachment(
        &self,
        allocation: AllocationLogsIdentifier,
    ) -> Option<AttachmentName> {
        self.own@.index(allocation).beside
    }

    /// The attachments that had been destroyed when the memory writer's latest checkpoint in the allocation had exclusive access.
    pub(crate) open spec fn destroyed_at_exclusive_checkpoint(
        &self,
        allocation: AllocationLogsIdentifier,
    ) -> Set<AttachmentName> {
        self.own@.index(allocation).exclusive->Some_0.destroyed_attachments_seen
    }

    /// The sealed logs of the allocation that the memory writer knows in full.
    pub(crate) closed spec fn known_sealed_logs(
        &self,
        allocation: AllocationLogsIdentifier,
    ) -> WriterEventLogs {
        if self.known.contains_key(allocation) {
            self.known.index(allocation)@
        } else {
            WriterEventLogs::empty()
        }
    }

    /// Shows that every log of the allocation that the memory writer knows is sealed.
    pub(crate) proof fn lemma_knows_only_sealed_logs(
        tracked &self,
        allocation: AllocationLogsIdentifier,
    )
        ensures
            forall|writer: MemoryWriterIdentifier| #[trigger]
                self.known_sealed_logs(allocation).contains_key(writer) ==> self.known_sealed_logs(
                    allocation,
                ).index(writer).is_sealed(),
    {
        if self.known.contains_key(allocation) {
            self.known.tracked_borrow(allocation).lemma_knows_only_sealed_logs();
        }
    }

    /// Whether what a step made with exclusive access saw still covers everything that ended into the memory writer.
    pub(crate) closed spec fn is_checkpointed_with(
        &self,
        allocation: AllocationLogsIdentifier,
    ) -> bool {
        &&& self.own@.contains_key(allocation)
        &&& self.own@.index(allocation).exclusive is Some
        &&& forall|address_space: Loc, name: WriterName|
            #![trigger self.bundles.index(address_space).ended.index(name)]
            self.bundles.contains_key(address_space) && self.bundles.index(
                address_space,
            ).ended.contains_key(name) && self.bundles.index(address_space).ended.index(
                name,
            )@.contains_key(allocation) ==> self.own@.index(
                allocation,
            ).exclusive->Some_0.logs.contains(
                self.bundles.index(address_space).ended.index(name)@.index(allocation).identifier,
            )
        &&& forall|attachment: AttachmentName| #[trigger]
            self.destroyed_attachments.contains_key(attachment) && attachment.tag.allocation
                == allocation ==> self.own@.index(
                allocation,
            ).exclusive->Some_0.destroyed_attachments_seen.contains(attachment)
    }

    /// The memory writers beside the ended ones that a fraction of the address space's membership is of: this one, in its own address space.
    pub(crate) closed spec fn beside(&self, address_space: Loc) -> Set<WriterName> {
        if address_space == self.home {
            Set::empty().insert(self.name())
        } else {
            Set::empty()
        }
    }

    /// Whether the proof values agree with each other; an implementation keeps this as a type invariant.
    pub(crate) closed spec fn is_kept(&self) -> bool {
        &&& self.bundles.contains_key(self.home)
        &&& !self.bundles.index(self.home).ended.contains_key(self.name())
        &&& forall|address_space: Loc| #[trigger]
            self.bundles.contains_key(address_space) ==> self.bundles.index(
                address_space,
            ).piece.loc() == address_space && self.bundles.index(address_space).is_bundle_with(
                self.beside(address_space),
            )
        &&& self.present.dom() == self.own@.dom()
        &&& forall|allocation: AllocationLogsIdentifier| #[trigger]
            self.present.contains_key(allocation) ==> {
                &&& self.present.index(allocation).id() == allocation.logs
                &&& self.present.index(allocation).key() == self.own@.index(allocation).identifier
                &&& self.present.index(allocation).value() == self.own.id()
                &&& self.own@.index(allocation).home == self.home
            }
        &&& forall|attachment: AttachmentName| #[trigger]
            self.destroyed_attachments.contains_key(attachment)
                ==> self.destroyed_attachments.index(attachment).is_kept()
                && self.destroyed_attachments.index(attachment).name() == attachment
        &&& forall|allocation: AllocationLogsIdentifier| #[trigger]
            self.known.contains_key(allocation) ==> self.known.index(allocation).id()
                == allocation.kept
        &&& forall|allocation: AllocationLogsIdentifier| #[trigger]
            self.checkpointed.contains(allocation) ==> self.is_checkpointed_with(allocation)
    }

    /// Begins a memory writer of the ended ones' address space with their fractions and the destroyed attachments they joined, naming no allocation.
    pub(crate) proof fn begin(
        tracked home: EndedMemoryWriters,
        tracked others: Map<Loc, EndedMemoryWriters>,
        tracked destroyed_attachments: Map<AttachmentName, DestroyedAttachment>,
    ) -> (tracked writer: Self)
        requires
            home.is_kept(),
            !others.contains_key(home.address_space()),
            forall|address_space: Loc| #[trigger]
                others.contains_key(address_space) ==> others.index(address_space).is_kept()
                    && others.index(address_space).address_space() == address_space,
            forall|name: AttachmentName| #[trigger]
                destroyed_attachments.contains_key(name) ==> destroyed_attachments.index(
                    name,
                ).is_kept() && destroyed_attachments.index(name).name() == name,
        ensures
            writer.is_kept(),
            writer.address_space() == home.address_space(),
            writer.membership_fraction(home.address_space()) == home.fraction(),
            writer.relevant_turns() == home.relevant_turns(),
            forall|address_space: Loc|
                address_space != home.address_space() ==> #[trigger] writer.membership_fraction(
                    address_space,
                ) == if others.contains_key(address_space) {
                    others.index(address_space).fraction()
                } else {
                    0real
                },
            forall|allocation: AllocationLogsIdentifier| !#[trigger] writer.has_log(allocation),
            forall|attachment: AttachmentName| #[trigger]
                writer.has_joined_destroyed(attachment) == destroyed_attachments.contains_key(
                    attachment,
                ),
            forall|allocation: AllocationLogsIdentifier|
                !#[trigger] writer.is_checkpointed_in(allocation),
            forall|allocation: AllocationLogsIdentifier| #[trigger]
                writer.known_sealed_logs(allocation) == WriterEventLogs::empty(),
    {
        let address_space = home.piece.loc();
        let tracked (own, _) = GhostMapAuth::<AllocationLogsIdentifier, OwnLog>::new(Map::empty());
        let tracked EndedMemoryWriters { piece, ended, ended_present } = home;
        let before = piece.value();
        lemma_one_more_name_keeps_every_other_holder(before, own.id());
        let tracked piece = piece.update_nondeterministic(with_one_more_name(before, own.id()));
        let after = piece.value();
        let number = choose|number: nat|
            {
                &&& !before->names.contains(Name { number, tag: own.id() })
                &&& after == MembershipShares::Value {
                    fraction: before->fraction,
                    names: before->names.insert(Name { number, tag: own.id() }),
                    known: before->known,
                    data: before->data,
                    seen: before->seen,
                    anchor: before->anchor,
                }
            };
        let name = Name { number, tag: own.id() };
        let tracked bundle = EndedMemoryWriters { piece, ended, ended_present };
        let tracked mut bundles = others;
        bundles.tracked_insert(address_space, bundle);
        let tracked writer = MemoryWriter {
            number,
            home: address_space,
            own,
            present: Map::tracked_empty(),
            bundles,
            destroyed_attachments,
            known: Map::tracked_empty(),
            checkpointed: Set::empty(),
        };
        assert(bundle.piece.value()->names =~= bundle.ended.dom().union(
            writer.beside(address_space),
        ));
        assert(writer.present.dom() =~= writer.own@.dom());
        assert forall|other: Loc| #[trigger]
            writer.bundles.contains_key(other) implies writer.bundles.index(other).piece.loc()
            == other && writer.bundles.index(other).is_bundle_with(writer.beside(other)) by {
            if other != address_space {
                assert(others.contains_key(other));
                assert(writer.beside(other) =~= Set::<WriterName>::empty());
            }
        }
        writer
    }

    /// Splits off half of this memory writer's fraction of its address space's membership for one that starts there, naming no allocation.
    pub(crate) proof fn split_membership(tracked &mut self) -> (tracked split_off:
        EndedMemoryWriters)
        requires
            old(self).is_kept(),
        ensures
            final(self).is_kept(),
            split_off.is_kept(),
            split_off.address_space() == old(self).address_space(),
            final(self).address_space() == old(self).address_space(),
            split_off.relevant_turns() == old(self).relevant_turns(),
            final(self).relevant_turns() == old(self).relevant_turns(),
            final(self).membership_fraction(old(self).address_space()) + split_off.fraction()
                == old(self).membership_fraction(old(self).address_space()),
            split_off.fraction() > 0real,
            final(self).membership_fraction(old(self).address_space()) > 0real,
            forall|other: Loc|
                other != old(self).address_space() ==> #[trigger] final(self).membership_fraction(
                    other,
                ) == old(self).membership_fraction(other),
            forall|allocation: AllocationLogsIdentifier|
                #![trigger final(self).has_log(allocation)]
                #![trigger final(self).log(allocation)]
                #![trigger final(self).log_identifier(allocation)]
                #![trigger final(self).is_checkpointed_in(allocation)]
                #![trigger final(self).known_sealed_logs(allocation)]
                final(self).has_log(allocation) == old(self).has_log(allocation) && final(self).log(
                    allocation,
                ) == old(self).log(allocation) && final(self).log_identifier(allocation) == old(
                    self,
                ).log_identifier(allocation) && final(self).is_checkpointed_in(allocation) == old(
                    self,
                ).is_checkpointed_in(allocation) && final(self).known_sealed_logs(allocation)
                    == old(self).known_sealed_logs(allocation),
            final(self).own == old(self).own,
            forall|allocation: AllocationLogsIdentifier| #[trigger]
                final(self).beside_attachment(allocation) == old(self).beside_attachment(
                    allocation,
                ),
            forall|attachment: AttachmentName| #[trigger]
                final(self).has_joined_destroyed(attachment) == old(self).has_joined_destroyed(
                    attachment,
                ),
    {
        let home = self.home;
        let tracked mut bundle = self.bundles.tracked_remove(home);
        let before = bundle.piece.value();
        let tracked mut held = Resource::create_unit(home);
        vstd::modes::tracked_swap(&mut bundle.piece, &mut held);
        let half = before->fraction / 2real;
        let kept = MembershipShares::Value {
            fraction: half,
            names: before->names,
            known: before->known,
            data: before->data,
            seen: before->seen,
            anchor: before->anchor,
        };
        let given = MembershipShares::Value {
            fraction: before->fraction - half,
            names: Set::empty(),
            known: Set::empty(),
            data: before->data,
            seen: Set::empty(),
            anchor: false,
        };
        held.validate();
        assert(kept.is_sound());
        assert(given.is_sound());
        assert(kept->names.disjoint(given->names));
        assert(kept->names.union(given->names) =~= before->names);
        assert(kept->known.union(given->known) =~= before->known);
        assert(kept->seen.union(given->seen) =~= before->seen);
        assert(before == MembershipShares::op(kept, given));
        let tracked (kept_piece, given_piece) = held.split(kept, given);
        bundle.piece = kept_piece;
        self.bundles.tracked_insert(home, bundle);
        let tracked split_off = EndedMemoryWriters {
            piece: given_piece,
            ended: Map::tracked_empty(),
            ended_present: Map::tracked_empty(),
        };
        assert(split_off.ended_present.dom() =~= split_off.ended.dom());
        assert(split_off.piece.value()->names =~= split_off.ended.dom().union(
            Set::<WriterName>::empty(),
        ));
        assert(self.bundles.dom() =~= old(self).bundles.dom());
        assert forall|address_space: Loc| #[trigger]
            self.bundles.contains_key(address_space) implies self.bundles.index(
            address_space,
        ).piece.loc() == address_space && self.bundles.index(address_space).is_bundle_with(
            self.beside(address_space),
        ) by {
            assert(old(self).bundles.contains_key(address_space));
            if address_space != home {
                assert(self.bundles.index(address_space) == old(self).bundles.index(address_space));
            }
        }
        assert forall|allocation: AllocationLogsIdentifier| #[trigger]
            self.checkpointed.contains(allocation) implies self.is_checkpointed_with(
            allocation,
        ) by {
            assert(old(self).is_checkpointed_with(allocation));
            assert forall|address_space: Loc, other: WriterName|
                #![trigger self.bundles.index(address_space).ended.index(other)]
                self.bundles.contains_key(address_space) && self.bundles.index(
                    address_space,
                ).ended.contains_key(other) && self.bundles.index(address_space).ended.index(
                    other,
                )@.contains_key(allocation) implies self.own@.index(
                allocation,
            ).exclusive->Some_0.logs.contains(
                self.bundles.index(address_space).ended.index(other)@.index(allocation).identifier,
            ) by {
                assert(old(self).bundles.contains_key(address_space));
                assert(self.bundles.index(address_space).ended == old(self).bundles.index(
                    address_space,
                ).ended);
                assert(old(self).bundles.index(address_space).ended.index(other)@.contains_key(
                    allocation,
                ));
            }
        }
        split_off
    }

    /// Ends the memory writer's membership and returns the release of a hand-over: the memory writers that ended with it or into it.
    pub(crate) proof fn into_ended(tracked self) -> (tracked ended: (
        EndedMemoryWriters,
        Map<Loc, EndedMemoryWriters>,
        Map<AttachmentName, DestroyedAttachment>,
        Map<AllocationLogsIdentifier, KnownLogs>,
    ))
        requires
            self.is_kept(),
        ensures
            forall|allocation: AllocationLogsIdentifier| #[trigger]
                ended.3.contains_key(allocation) ==> ended.3.index(allocation).id()
                    == allocation.kept,
            forall|allocation: AllocationLogsIdentifier| #[trigger]
                known_view(ended.3, allocation) == self.known_sealed_logs(allocation),
            forall|allocation: AllocationLogsIdentifier| #[trigger]
                self.has_log(allocation) ==> ended.0.log_in(self.name(), allocation) is Some
                    && ended.0.log_in(self.name(), allocation)->Some_0.identifier
                    == self.log_identifier(allocation) && ended.0.log_in(
                    self.name(),
                    allocation,
                )->Some_0.events == self.log(allocation)@,
            forall|name: AttachmentName| #[trigger]
                ended.2.contains_key(name) == self.has_joined_destroyed(name),
            forall|name: AttachmentName| #[trigger]
                ended.2.contains_key(name) ==> ended.2.index(name).is_kept() && ended.2.index(
                    name,
                ).name() == name,
            forall|address_space: Loc|
                address_space != self.address_space() ==> #[trigger] ended.1.contains_key(
                    address_space,
                ) || self.membership_fraction(address_space) == 0real,
            !ended.1.contains_key(self.address_space()),
            ended.0.is_kept(),
            ended.0.address_space() == self.address_space(),
            ended.0.fraction() == self.membership_fraction(self.address_space()),
            ended.0.relevant_turns() == self.relevant_turns(),
            forall|address_space: Loc| #[trigger]
                ended.1.contains_key(address_space) ==> ended.1.index(address_space).is_kept()
                    && ended.1.index(address_space).address_space() == address_space
                    && ended.1.index(address_space).fraction() == self.membership_fraction(
                    address_space,
                ),
            forall|address_space: Loc|
                address_space != self.address_space() && self.membership_fraction(address_space)
                    > 0real ==> #[trigger] ended.1.contains_key(address_space),
    {
        // Its logs stay as they are, and nothing names an allocation.
        let name = self.name();
        let home = self.home;
        let tracked MemoryWriter {
            number,
            home: _,
            own,
            present,
            mut bundles,
            destroyed_attachments,
            known,
            checkpointed,
        } = self;
        let tracked mut bundle = bundles.tracked_remove(home);
        bundle.ended.tracked_insert(name, own);
        // Its entries among the present logs stay as they are for good: no step of its own drops them.
        let tracked present = persist_entries(present);
        bundle.ended_present.tracked_insert(name, present);
        assert(bundle.ended_present.dom() =~= bundle.ended.dom());
        assert(bundle.piece.value()->names =~= bundle.ended.dom().union(Set::empty()));
        assert forall|address_space: Loc| #[trigger]
            bundles.contains_key(address_space) implies bundles.index(address_space).is_kept()
            && bundles.index(address_space).address_space() == address_space && bundles.index(
            address_space,
        ).fraction() == self.membership_fraction(address_space) by {
            assert(self.bundles.contains_key(address_space));
            assert(self.beside(address_space) =~= Set::<WriterName>::empty());
        }
        assert forall|address_space: Loc|
            address_space != home && self.membership_fraction(address_space)
                > 0real implies #[trigger] bundles.contains_key(address_space) by {}
        (bundle, bundles, destroyed_attachments, known)
    }

    /// Joins memory writers that ended, as the acquire of a hand-over, with their fraction of their address space's membership and their logs.
    pub(crate) proof fn join_ended(tracked &mut self, tracked ended: EndedMemoryWriters)
        requires
            old(self).is_kept(),
            ended.is_kept(),
        ensures
            final(self).is_kept(),
            final(self).address_space() == old(self).address_space(),
            final(self).membership_fraction(ended.address_space()) == old(self).membership_fraction(
                ended.address_space(),
            ) + ended.fraction(),
            final(self).membership_fraction(ended.address_space()) <= 1real,
            ended.fraction() > 0real,
            final(self).relevant_turns() == old(self).relevant_turns(),
            ended.address_space() == old(self).address_space() ==> ended.relevant_turns() == old(
                self,
            ).relevant_turns(),
            forall|other: Loc|
                other != ended.address_space() ==> #[trigger] final(self).membership_fraction(other)
                    == old(self).membership_fraction(other),
            forall|allocation: AllocationLogsIdentifier|
                #![trigger final(self).has_log(allocation)]
                #![trigger final(self).log(allocation)]
                #![trigger final(self).log_identifier(allocation)]
                #![trigger final(self).known_sealed_logs(allocation)]
                final(self).has_log(allocation) == old(self).has_log(allocation) && final(self).log(
                    allocation,
                ) == old(self).log(allocation) && final(self).log_identifier(allocation) == old(
                    self,
                ).log_identifier(allocation) && final(self).known_sealed_logs(allocation) == old(
                    self,
                ).known_sealed_logs(allocation),
            forall|allocation: AllocationLogsIdentifier| #[trigger]
                final(self).beside_attachment(allocation) == old(self).beside_attachment(
                    allocation,
                ),
            forall|attachment: AttachmentName| #[trigger]
                final(self).has_joined_destroyed(attachment) == old(self).has_joined_destroyed(
                    attachment,
                ),
            forall|allocation: AllocationLogsIdentifier|
                !#[trigger] final(self).is_checkpointed_in(allocation),
    {
        // It names no allocation.
        let address_space = ended.piece.loc();
        if self.bundles.contains_key(address_space) {
            let tracked mut bundle = self.bundles.tracked_remove(address_space);
            bundle.absorb(ended, self.beside(address_space));
            self.bundles.tracked_insert(address_space, bundle);
            assert(self.bundles.dom() =~= old(self).bundles.dom());
        } else {
            assert(self.beside(address_space) =~= Set::<WriterName>::empty());
            ended.piece.validate();
            self.bundles.tracked_insert(address_space, ended);
        }
        self.checkpointed = Set::empty();
        assert forall|other: Loc| #[trigger]
            self.bundles.contains_key(other) implies self.bundles.index(other).piece.loc() == other
            && self.bundles.index(other).is_bundle_with(self.beside(other)) by {
            if other != address_space {
                assert(old(self).bundles.contains_key(other));
                assert(self.bundles.index(other) == old(self).bundles.index(other));
            }
        }
    }

    /// Shows that this memory writer's own fraction is positive and that its fraction of the other's address space plus the other's is at most 1.
    pub(crate) proof fn lemma_membership_fraction_is_bounded(
        tracked &mut self,
        tracked other: &EndedMemoryWriters,
    )
        requires
            old(self).is_kept(),
            other.is_kept(),
        ensures
            *final(self) == *old(self),
            0real < old(self).membership_fraction(old(self).address_space()),
            0real < other.fraction(),
            old(self).membership_fraction(other.address_space()) + other.fraction() <= 1real,
    {
        let address_space = other.piece.loc();
        if self.bundles.contains_key(address_space) {
            let tracked mut bundle = self.bundles.tracked_remove(address_space);
            bundle.piece.validate_2(&other.piece);
            self.bundles.tracked_insert(address_space, bundle);
            assert(self.bundles =~= old(self).bundles);
        } else {
            other.piece.validate();
        }
    }

    /// Shows that the memory writer and the anchor of its address space agree on the relevant turns.
    pub(crate) proof fn lemma_relevant_turns_agree(
        tracked &self,
        tracked anchor: &AddressSpaceAnchor,
    )
        requires
            self.is_kept(),
            anchor.is_kept(),
            anchor.address_space() == self.address_space(),
        ensures
            self.relevant_turns() == anchor.relevant_turns(),
    {
        let tracked piece = &self.bundles.tracked_borrow(self.home).piece;
        let tracked both = piece.join_shared(&anchor.anchor);
        both.validate();
        lemma_shares_agree(piece.value(), anchor.anchor.value(), both.value());
    }

    /// Shows that the turn is among those that the memory writer knows as needed, by the evidence of it in the memory writer's address space.
    pub(crate) proof fn lemma_turn_is_needed(
        tracked &self,
        tracked needed: &RelevantTurn,
        turn: AccessTurnLoc,
    )
        requires
            self.is_kept(),
            needed.shows(Some(turn), self.address_space()),
        ensures
            self.relevant_turns().contains(turn),
    {
        needed.lemma_is_agreed(&self.bundles.tracked_borrow(self.home).piece, turn);
    }

    /// Adds a turn to those needed in the address space whose whole membership the memory writer has.
    pub(crate) proof fn add_relevant_turn(
        tracked &mut self,
        tracked anchor: &mut AddressSpaceAnchor,
        turn: AccessTurnLoc,
    )
        requires
            old(self).is_kept(),
            old(anchor).is_kept(),
            old(anchor).address_space() == old(self).address_space(),
            old(self).membership_fraction(old(self).address_space()) == 1real,
        ensures
            final(self).is_kept(),
            final(anchor).is_kept(),
            final(anchor).address_space() == old(anchor).address_space(),
            final(anchor).relevant_turns() == old(anchor).relevant_turns().insert(turn),
            final(self).relevant_turns() == old(self).relevant_turns().insert(turn),
            final(self).address_space() == old(self).address_space(),
            keeps_membership_and_logs(*final(self), *old(self)),
    {
        self.lemma_relevant_turns_agree(&*anchor);
        let home = self.home;
        let relevant_turns = self.relevant_turns().insert(turn);
        let tracked mut bundle = self.bundles.tracked_remove(home);
        let before = bundle.piece.value();
        let tracked mut old_piece = Resource::create_unit(home);
        vstd::modes::tracked_swap(&mut bundle.piece, &mut old_piece);
        let tracked mut old_anchor = Resource::create_unit(home);
        vstd::modes::tracked_swap(&mut anchor.anchor, &mut old_anchor);
        let tracked whole = old_piece.join(old_anchor);
        whole.validate();
        assert(whole.value()->names =~= before->names);
        assert(whole.value()->known =~= before->known);
        assert(whole.value()->seen =~= before->seen);
        let piece_after = MembershipShares::Value {
            fraction: 1real,
            names: before->names,
            known: before->known,
            data: Some(membership_agreement(relevant_turns)),
            seen: before->seen,
            anchor: false,
        };
        let anchor_after = AddressSpaceAnchor::anchor_value(relevant_turns);
        let whole_after = MembershipShares::Value {
            fraction: 1real,
            names: before->names,
            known: before->known,
            data: Some(membership_agreement(relevant_turns)),
            seen: before->seen,
            anchor: true,
        };
        assert(before.is_sound());
        lemma_whole_may_change_data(whole.value(), membership_agreement(relevant_turns));
        let tracked whole = whole.update(whole_after);
        assert(piece_after.is_sound());
        assert(anchor_after.is_sound());
        assert(before->names.union(Set::empty()) =~= before->names);
        assert(before->known.union(Set::empty()) =~= before->known);
        assert(before->seen.union(Set::empty()) =~= before->seen);
        assert(MembershipShares::op(piece_after, anchor_after) == whole_after);
        let tracked (piece, new_anchor) = whole.split(piece_after, anchor_after);
        bundle.piece = piece;
        anchor.anchor = new_anchor;
        self.bundles.tracked_insert(home, bundle);
        assert(self.bundles.dom() =~= old(self).bundles.dom());
        assert forall|address_space: Loc| #[trigger]
            self.bundles.contains_key(address_space) implies self.bundles.index(
            address_space,
        ).piece.loc() == address_space && self.bundles.index(address_space).is_bundle_with(
            self.beside(address_space),
        ) by {
            assert(old(self).bundles.contains_key(address_space));
            if address_space != home {
                assert(self.bundles.index(address_space) == old(self).bundles.index(address_space));
            }
        }
        assert forall|allocation: AllocationLogsIdentifier| #[trigger]
            self.checkpointed.contains(allocation) implies self.is_checkpointed_with(
            allocation,
        ) by {
            assert(old(self).is_checkpointed_with(allocation));
            assert forall|address_space: Loc, other: WriterName|
                #![trigger self.bundles.index(address_space).ended.index(other)]
                self.bundles.contains_key(address_space) && self.bundles.index(
                    address_space,
                ).ended.contains_key(other) && self.bundles.index(address_space).ended.index(
                    other,
                )@.contains_key(allocation) implies self.own@.index(
                allocation,
            ).exclusive->Some_0.logs.contains(
                self.bundles.index(address_space).ended.index(other)@.index(allocation).identifier,
            ) by {
                assert(old(self).bundles.contains_key(address_space));
                assert(self.bundles.index(address_space).ended == old(self).bundles.index(
                    address_space,
                ).ended);
                assert(old(self).bundles.index(address_space).ended.index(other)@.contains_key(
                    allocation,
                ));
            }
        }
    }

    /// Returns a copy of the sealed logs the memory writer knows, per allocation.
    pub(crate) proof fn known_copy(tracked &self) -> (tracked copy: Map<
        AllocationLogsIdentifier,
        KnownLogs,
    >)
        requires
            self.is_kept(),
        ensures
            forall|allocation: AllocationLogsIdentifier| #[trigger]
                copy.contains_key(allocation) ==> copy.index(allocation).id() == allocation.kept,
            forall|allocation: AllocationLogsIdentifier| #[trigger]
                known_view(copy, allocation) == self.known_sealed_logs(allocation),
    {
        let tracked copy = copy_known(&self.known, self.known.dom());
        assert forall|allocation: AllocationLogsIdentifier| #[trigger]
            known_view(copy, allocation) == self.known_sealed_logs(allocation) by {}
        copy
    }

    /// Adds the sealed logs of the known logs to those the memory writer knows, per allocation.
    pub(crate) proof fn join_known(
        tracked &mut self,
        tracked known: Map<AllocationLogsIdentifier, KnownLogs>,
    )
        requires
            old(self).is_kept(),
            forall|allocation: AllocationLogsIdentifier| #[trigger]
                known.contains_key(allocation) ==> known.index(allocation).id() == allocation.kept,
        ensures
            final(self).is_kept(),
            final(self).address_space() == old(self).address_space(),
            final(self).name() == old(self).name(),
            final(self).relevant_turns() == old(self).relevant_turns(),
            forall|address_space: Loc| #[trigger]
                final(self).membership_fraction(address_space) == old(self).membership_fraction(
                    address_space,
                ),
            forall|attachment: AttachmentName| #[trigger]
                final(self).has_joined_destroyed(attachment) == old(self).has_joined_destroyed(
                    attachment,
                ),
            forall|allocation: AllocationLogsIdentifier|
                #![trigger final(self).has_log(allocation)]
                #![trigger final(self).log(allocation)]
                #![trigger final(self).log_identifier(allocation)]
                #![trigger final(self).is_checkpointed_in(allocation)]
                #![trigger final(self).destroyed_at_exclusive_checkpoint(allocation)]
                final(self).has_log(allocation) == old(self).has_log(allocation) && final(self).log(
                    allocation,
                ) == old(self).log(allocation) && final(self).log_identifier(allocation) == old(
                    self,
                ).log_identifier(allocation) && final(self).is_checkpointed_in(allocation) == old(
                    self,
                ).is_checkpointed_in(allocation) && final(self).destroyed_at_exclusive_checkpoint(
                    allocation,
                ) == old(self).destroyed_at_exclusive_checkpoint(allocation),
            forall|allocation: AllocationLogsIdentifier| #[trigger]
                final(self).beside_attachment(allocation) == old(self).beside_attachment(
                    allocation,
                ),
            forall|allocation: AllocationLogsIdentifier| #[trigger]
                final(self).known_sealed_logs(allocation) == old(self).known_sealed_logs(
                    allocation,
                ).union_prefer_right(known_view(known, allocation)),
            forall|allocation: AllocationLogsIdentifier| #[trigger]
                final(self).known_sealed_logs(allocation) != WriterEventLogs::empty() ==> old(
                    self,
                ).known_sealed_logs(allocation) != WriterEventLogs::empty() || known_view(
                    known,
                    allocation,
                ) != WriterEventLogs::empty(),
        decreases known.dom().len(),
    {
        if known.dom().len() == 0 {
            known.dom().lemma_len0_is_empty();
            assert forall|allocation: AllocationLogsIdentifier| #[trigger]
                self.known_sealed_logs(allocation) == old(self).known_sealed_logs(
                    allocation,
                ).union_prefer_right(known_view(known, allocation)) by {
                assert(!known.contains_key(allocation));
                assert(self.known_sealed_logs(allocation) =~= self.known_sealed_logs(
                    allocation,
                ).union_prefer_right(WriterEventLogs::empty()));
            }
            assert forall|allocation: AllocationLogsIdentifier| #[trigger]
                self.known_sealed_logs(allocation) != WriterEventLogs::empty() implies old(
                self,
            ).known_sealed_logs(allocation) != WriterEventLogs::empty() || known_view(
                known,
                allocation,
            ) != WriterEventLogs::empty() by {}
        } else {
            let allocation = known.dom().choose();
            assert(known.contains_key(allocation));
            let tracked mut rest = known;
            let tracked one = rest.tracked_remove(allocation);
            if self.known.contains_key(allocation) {
                let tracked mut mine = self.known.tracked_remove(allocation);
                mine.add_sealed_logs(one);
                self.known.tracked_insert(allocation, mine);
            } else {
                self.known.tracked_insert(allocation, one);
                assert(one@ =~= WriterEventLogs::empty().union_prefer_right(one@));
            }
            let ghost middle = *self;
            assert(forall|other: AllocationLogsIdentifier| #[trigger]
                self.checkpointed.contains(other) ==> self.is_checkpointed_with(other)) by {
                assert forall|other: AllocationLogsIdentifier| #[trigger]
                    self.checkpointed.contains(other) implies self.is_checkpointed_with(other) by {
                    assert(old(self).is_checkpointed_with(other));
                }
            }
            assert(self.is_kept());
            assert forall|other: AllocationLogsIdentifier| #[trigger]
                rest.contains_key(other) implies rest.index(other).id() == other.kept by {
                assert(known.contains_key(other));
            }
            self.join_known(rest);
            assert forall|other: AllocationLogsIdentifier| #[trigger]
                self.known_sealed_logs(other) != WriterEventLogs::empty() implies old(
                self,
            ).known_sealed_logs(other) != WriterEventLogs::empty() || known_view(known, other)
                != WriterEventLogs::empty() by {
                if old(self).known_sealed_logs(other) == WriterEventLogs::empty() && known_view(
                    known,
                    other,
                ) == WriterEventLogs::empty() {
                    if other == allocation {
                        assert(one@ == WriterEventLogs::empty());
                        assert(middle.known_sealed_logs(other) =~= WriterEventLogs::empty());
                    } else {
                        assert(known_view(rest, other) == known_view(known, other));
                    }
                }
            }
            assert forall|other: AllocationLogsIdentifier| #[trigger]
                self.known_sealed_logs(other) == old(self).known_sealed_logs(
                    other,
                ).union_prefer_right(known_view(known, other)) by {
                if other == allocation {
                    assert(!rest.contains_key(other));
                    assert(middle.known_sealed_logs(other) =~= middle.known_sealed_logs(
                        other,
                    ).union_prefer_right(WriterEventLogs::empty()));
                } else {
                    assert(known_view(rest, other) == known_view(known, other));
                    assert(middle.known_sealed_logs(other) == old(self).known_sealed_logs(other));
                }
            }
        }
    }

    /// Joins a destroyed attachment, as the acquire of its hand-over after the last core's invalidate, naming no allocation.
    pub(crate) proof fn join_destroyed(tracked &mut self, tracked ended: DestroyedAttachment)
        requires
            old(self).is_kept(),
            ended.is_kept(),
        ensures
            final(self).is_kept(),
            final(self).address_space() == old(self).address_space(),
            final(self).relevant_turns() == old(self).relevant_turns(),
            forall|other: Loc| #[trigger]
                final(self).membership_fraction(other) == old(self).membership_fraction(other),
            forall|allocation: AllocationLogsIdentifier|
                #![trigger final(self).has_log(allocation)]
                #![trigger final(self).log(allocation)]
                #![trigger final(self).log_identifier(allocation)]
                #![trigger final(self).known_sealed_logs(allocation)]
                final(self).has_log(allocation) == old(self).has_log(allocation) && final(self).log(
                    allocation,
                ) == old(self).log(allocation) && final(self).log_identifier(allocation) == old(
                    self,
                ).log_identifier(allocation) && final(self).known_sealed_logs(allocation) == old(
                    self,
                ).known_sealed_logs(allocation),
            forall|allocation: AllocationLogsIdentifier| #[trigger]
                final(self).beside_attachment(allocation) == old(self).beside_attachment(
                    allocation,
                ),
            forall|attachment: AttachmentName| #[trigger]
                final(self).has_joined_destroyed(attachment) == (old(self).has_joined_destroyed(
                    attachment,
                ) || attachment == ended.name()),
            forall|allocation: AllocationLogsIdentifier|
                !#[trigger] final(self).is_checkpointed_in(allocation),
    {
        self.destroyed_attachments.tracked_insert(ended.name(), ended);
        self.checkpointed = Set::empty();
    }
}

/// What the known logs say of the allocation, nothing when they do not name it.
pub(crate) open spec fn known_view(
    known: Map<AllocationLogsIdentifier, KnownLogs>,
    allocation: AllocationLogsIdentifier,
) -> WriterEventLogs {
    if known.contains_key(allocation) {
        known.index(allocation)@
    } else {
        WriterEventLogs::empty()
    }
}

/// Returns a copy of the known logs of the given allocations.
pub(crate) proof fn copy_known(
    tracked known: &Map<AllocationLogsIdentifier, KnownLogs>,
    allocations: Set<AllocationLogsIdentifier>,
) -> (tracked copy: Map<AllocationLogsIdentifier, KnownLogs>)
    requires
        allocations.subset_of(known.dom()),
    ensures
        copy.dom() == allocations,
        forall|allocation: AllocationLogsIdentifier| #[trigger]
            copy.contains_key(allocation) ==> copy.index(allocation).id() == known.index(
                allocation,
            ).id() && copy.index(allocation)@ == known.index(allocation)@,
    decreases allocations.len(),
{
    if allocations.len() == 0 {
        allocations.lemma_len0_is_empty();
        let tracked copy = Map::tracked_empty();
        assert(copy.dom() =~= allocations);
        copy
    } else {
        let allocation = allocations.choose();
        let tracked mut copy = copy_known(known, allocations.remove(allocation));
        copy.tracked_insert(allocation, known.tracked_borrow(allocation).duplicate());
        assert(copy.dom() =~= allocations);
        copy
    }
}

/// Makes each entry persistent.
pub(crate) proof fn persist_entries(
    tracked entries: Map<AllocationLogsIdentifier, GhostPointsTo<MemoryWriterIdentifier, Loc>>,
) -> (tracked persisted: Map<
    AllocationLogsIdentifier,
    GhostPersistentPointsTo<MemoryWriterIdentifier, Loc>,
>)
    ensures
        persisted.dom() == entries.dom(),
        forall|allocation: AllocationLogsIdentifier| #[trigger]
            persisted.contains_key(allocation) ==> persisted.index(allocation).id()
                == entries.index(allocation).id() && persisted.index(allocation).key()
                == entries.index(allocation).key() && persisted.index(allocation).value()
                == entries.index(allocation).value(),
    decreases entries.dom().len(),
{
    if entries.dom().len() == 0 {
        entries.dom().lemma_len0_is_empty();
        let tracked persisted = Map::tracked_empty();
        assert(persisted.dom() =~= entries.dom());
        persisted
    } else {
        let allocation = entries.dom().choose();
        assert(entries.contains_key(allocation));
        let tracked mut rest = entries;
        let tracked entry = rest.tracked_remove(allocation);
        let tracked mut persisted = persist_entries(rest);
        let tracked made = entry.persist();
        persisted.tracked_insert(allocation, made);
        assert(persisted.dom() =~= entries.dom());
        persisted
    }
}

/// Whether this is all of the ownership and each of its attachments ended or is of the address space whose whole membership the memory writer holds.
pub(crate) open spec fn has_exclusive_access_with(
    writer: MemoryWriter,
    ownership: OwnershipShare,
) -> bool {
    // The memberships that ended into the memory writer count in its fraction.
    &&& ownership.fraction() == 1real
    &&& forall|attachment: AttachmentName| #[trigger]
        ownership.attachments().contains(attachment) ==> ownership.ended().contains(attachment)
            || attachment.tag.address_space == writer.address_space() && writer.membership_fraction(
            writer.address_space(),
        ) == 1real
}

/// Whether each attachment that ended into the ownership is one of the allocation.
pub(crate) open spec fn is_ended_in(
    ownership: OwnershipShare,
    allocation: AllocationLogsIdentifier,
) -> bool {
    forall|name: AttachmentName| #[trigger]
        ownership.ended().contains(name) ==> name.tag.allocation == allocation
}

/// Whether the memory writer's last step in the allocation had exclusive access and saw every attachment destroyed into the ownership.
pub(crate) open spec fn is_undisturbed(
    writer: MemoryWriter,
    ownership: OwnershipShare,
    allocation: AllocationLogsIdentifier,
) -> bool {
    &&& writer.is_checkpointed_in(allocation)
    &&& ownership.ended().subset_of(writer.destroyed_at_exclusive_checkpoint(allocation))
}

/// The write logs of one allocation from its creation to its free, with the evidence of who made each log.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct AllocationLogs {
    pub(crate) tracked core: LogCore,
    /// The logs whose memory writer has not found them sealed yet.
    pub(crate) tracked present: GhostMapAuth<MemoryWriterIdentifier, Loc>,
    /// Each such log's entry in its memory writer's own logs.
    pub(crate) tracked own: Map<
        MemoryWriterIdentifier,
        GhostPointsTo<AllocationLogsIdentifier, OwnLog>,
    >,
    /// The evidence that each such log's memory writer is one of the members of its address space.
    pub(crate) tracked writer_evidence: Map<MemoryWriterIdentifier, Resource<MembershipShares>>,
    pub(crate) ghost writer: Map<MemoryWriterIdentifier, WriterName>,
    /// The attachment each log began through.
    pub(crate) ghost begin_attachment: Map<MemoryWriterIdentifier, AttachmentName>,
    /// How many logs had begun when each log began.
    pub(crate) ghost begun_at: Map<MemoryWriterIdentifier, nat>,
    pub(crate) ghost begun: nat,
    /// Every attachment ever made of the allocation, and whether it is still attached.
    pub(crate) tracked attachments: GhostMapAuth<AttachmentName, bool>,
    pub(crate) ghost next_attachment: nat,
    /// The half of the ownership resource that stays with the logs: it knows every attachment ever made, and the policy.
    pub(crate) tracked anchor: Resource<OwnershipShares>,
    /// An attachment through non-coherent bytes, when one was ever made.
    pub(crate) ghost non_coherent: Option<AttachmentName>,
    /// The allocation's identity, which never changes.
    pub(crate) ghost root: MemoryAllocationLoc,
    /// The first attachment ever made of the allocation, when one was made: before it, no log began.
    pub(crate) ghost first_attachment: Option<AttachmentName>,
    /// Every log of the allocation that has ended, each known in full.
    pub(crate) tracked sealed: KnownLogs,
    /// The persistent entry among the present logs of each log whose memory writer ended, which no memory writer that has not ended has.
    pub(crate) tracked ended_logs: Map<
        MemoryWriterIdentifier,
        GhostPersistentPointsTo<MemoryWriterIdentifier, Loc>,
    >,
}

impl AllocationLogs {
    /// The identity of these logs, which every attachment of the allocation names.
    pub(crate) closed spec fn id(&self) -> AllocationLogsIdentifier {
        AllocationLogsIdentifier {
            root: self.root,
            ownership: self.anchor.loc(),
            attachments: self.attachments.id(),
            logs: self.present.id(),
            kept: self.core.primitive.logs.id(),
        }
    }

    /// The allocation, its writer policy, the policy's epoch and the values the bytes could have when it began.
    pub(crate) closed spec fn data(&self) -> PolicyData {
        self.core.data
    }

    /// What every fraction of the ownership agrees on with these logs.
    pub(crate) closed spec fn ownership_facts(&self) -> OwnershipFacts {
        OwnershipFacts { policy: self.core.data, ..self.anchor.value()->data->Some_0.facts }
    }

    /// Every attachment ever made of the allocation, ended ones too.
    pub(crate) closed spec fn attachments_made(&self) -> Set<AttachmentName> {
        self.attachments@.dom()
    }

    /// Whether the attachment is still attached.
    pub(crate) closed spec fn is_attached(&self, attachment: AttachmentName) -> bool {
        self.attachments@.contains_key(attachment) && self.attachments@.index(attachment)
    }

    /// Whether the evidence beside a log is of that log and of its memory writer.
    pub(crate) closed spec fn tokens_hold(&self, log: MemoryWriterIdentifier) -> bool {
        &&& self.own.index(log).key() == self.id()
        &&& self.own.index(log).id() == self.writer.index(log).tag
        &&& self.own.index(log).value().identifier == log
        &&& self.present@.index(log) == self.writer.index(log).tag
        &&& self.writer_evidence.contains_key(log)
        &&& self.writer_evidence.index(log).value() == MembershipShares::knows(
            self.writer.index(log),
        )
        &&& self.writer_evidence.index(log).loc() == self.begin_attachment.index(
            log,
        ).tag.address_space
        &&& self.attachments@.contains_key(self.begin_attachment.index(log))
        &&& self.own.index(log).value().home == self.begin_attachment.index(log).tag.address_space
        &&& self.core.logs().contains_key(log)
        &&& self.begun_at.index(log) < self.begun
        &&& adds_only_checkpoints(self.own.index(log).value().events, self.core.logs().index(log)@)
        &&& !(WriterEventLog(self.own.index(log).value().events)).is_sealed()
    }

    /// Whether a log whose latest step went beside others through an attachment still attached is ended, or open as its memory writer has it.
    pub(crate) closed spec fn beside_holds(&self, log: MemoryWriterIdentifier) -> bool {
        let own = self.own.index(log).value();
        &&& own.exclusive is Some ==> own.beside is None
        &&& own.beside is Some ==> {
            let attachment = own.beside->Some_0;
            &&& self.attachments@.contains_key(attachment)
            &&& attachment.tag.address_space == own.home
            &&& self.attachments@.index(attachment) ==> self.ended_logs.contains_key(log) || {
                &&& self.core.open_logs().contains(log)
                &&& self.core.logs().index(log)@ == own.events
                &&& self.core.exclusive != Some(log)
            }
        }
    }

    /// Whether what a memory writer's last step saw, when made with exclusive access, still says which logs began after it.
    pub(crate) closed spec fn record_holds(&self, log: MemoryWriterIdentifier) -> bool {
        let seen = self.own.index(log).value().exclusive->Some_0;
        self.own.index(log).value().exclusive is Some ==> {
            &&& seen.begun <= self.begun
            &&& forall|other: MemoryWriterIdentifier| #[trigger]
                seen.logs.contains(other) ==> self.core.logs().contains_key(other)
            &&& forall|other: MemoryWriterIdentifier|
                seen.logs.contains(other) && #[trigger] self.own.dom().contains(other)
                    ==> self.begun_at.index(other) < seen.begun
            &&& forall|attachment: AttachmentName| #[trigger]
                seen.destroyed_attachments_seen.contains(attachment)
                    ==> self.attachments@.contains_key(attachment) && !self.attachments@.index(
                    attachment,
                )
            &&& forall|other: MemoryWriterIdentifier| #[trigger]
                self.own.dom().contains(other) && self.begun_at.index(other) >= seen.begun
                    ==> !seen.destroyed_attachments_seen.contains(
                    self.begin_attachment.index(other),
                )
            &&& forall|other: MemoryWriterIdentifier| #[trigger]
                self.core.open_logs().contains(other) && other != log && self.own.dom().contains(
                    other,
                ) ==> self.begun_at.index(other) >= seen.begun
            &&& self.core.logs().index(log)@ != self.own.index(log).value().events ==> exists|
                other: MemoryWriterIdentifier,
            | #[trigger]
                self.core.open_logs().contains(other) && other != log && self.own.dom().contains(
                    other,
                )
            &&& self.core.logs().index(log)@ == self.own.index(log).value().events ==> {
                &&& self.core.exclusive == Some(log)
                &&& !self.core.stale
            }
        }
    }

    /// Whether the proof values agree with each other; the record of the allocation keeps this as its type invariant.
    pub(crate) closed spec fn is_kept(&self) -> bool {
        &&& self.core.is_well_formed()
        &&& self.anchor.value() == (OwnershipShares::Value {
            fraction: 0real,
            names: Set::empty(),
            known: self.attachments@.dom(),
            data: Some(self.ownership_facts().agreement()),
            seen: Set::empty(),
            anchor: true,
        })
        &&& forall|attachment: AttachmentName| #[trigger]
            self.attachments@.contains_key(attachment) ==> attachment.tag.allocation == self.id()
                && attachment.tag.serial < self.next_attachment
        &&& self.present@.dom() == self.own.dom()
        &&& forall|log: MemoryWriterIdentifier| #[trigger]
            self.core.open_logs().contains(log) ==> self.own.dom().contains(log)
                || self.core.participant == Some(log)
        &&& self.core.participant is Some ==> !self.own.dom().contains(
            self.core.participant->Some_0,
        )
        &&& forall|log: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(log) ==> self.tokens_hold(log) && self.record_holds(log)
                && self.beside_holds(log)
        &&& forall|log: MemoryWriterIdentifier| #[trigger]
            self.ended_logs.contains_key(log) ==> self.ended_logs.index(log).id()
                == self.present.id() && self.ended_logs.index(log).key() == log
        &&& match self.non_coherent {
            Some(attachment) => self.attachments@.contains_key(attachment)
                && attachment.tag.coherence is NonCoherent,
            None => has_only_coherent_writes(self.core.logs()),
        }
        &&& self.sealed.id() == self.core.primitive.logs.id()
        &&& forall|log: MemoryWriterIdentifier| #[trigger]
            self.sealed@.contains_key(log) ==> self.sealed@.index(log).is_sealed()
        &&& forall|log: MemoryWriterIdentifier| #[trigger]
            self.core.logs().contains_key(log) && !self.core.open_logs().contains(log)
                ==> self.sealed@.contains_key(log)
        &&& match self.first_attachment {
            Some(attachment) => self.attachments@.contains_key(attachment),
            None => {
                &&& forall|attachment: AttachmentName|
                    !#[trigger] self.attachments@.contains_key(attachment)
                &&& forall|log: MemoryWriterIdentifier|
                    !#[trigger] self.core.logs().contains_key(log)
            },
        }
    }

    /// Creates the allocation with its writer policy, with no log and no attachment, and returns all of its ownership.
    pub(crate) proof fn new(
        root: MemoryAllocationLoc,
        allocation: MemoryAllocationIdentifier,
        policy: WriterPolicy,
    ) -> (tracked made: (Self, OwnershipShare))
        ensures
            made.0.is_kept(),
            made.0.id().root == root,
            made.0.data() == made.1.data(),
            made.0.attachments_made() == Set::<AttachmentName>::empty(),
            made.0.logs() == WriterEventLogs::empty(),
            made.1.is_kept(),
            made.1.id() == made.0.id().ownership,
            made.1.fraction() == 1real,
            made.1.attachments() == Set::<AttachmentName>::empty(),
            made.1.ended() == Set::<AttachmentName>::empty(),
            made.1.data() == (MemoryAllocation {
                identifier: allocation,
                policy_epoch: 0,
                policy,
                policy_starting_values: allocation.initial_values(),
            }),
    {
        let data = MemoryAllocation {
            identifier: allocation,
            policy_epoch: 0,
            policy,
            policy_starting_values: allocation.initial_values(),
        };
        let tracked core = LogCore::new(data);
        let tracked sealed = core.primitive.logs.no_known_logs();
        let tracked (present, _) = GhostMapAuth::<MemoryWriterIdentifier, Loc>::new(Map::empty());
        let tracked (attachments, _) = GhostMapAuth::<AttachmentName, bool>::new(Map::empty());
        let facts = OwnershipFacts { policy: data, replacement: None };
        let kept = OwnershipShares::Value {
            fraction: 0real,
            names: Set::empty(),
            known: Set::empty(),
            data: Some(facts.agreement()),
            seen: Set::empty(),
            anchor: true,
        };
        let given = OwnershipShares::Value {
            fraction: 1real,
            names: Set::empty(),
            known: Set::empty(),
            data: Some(facts.agreement()),
            seen: Set::empty(),
            anchor: false,
        };
        let whole = OwnershipShares::Value {
            fraction: 1real,
            names: Set::empty(),
            known: Set::empty(),
            data: Some(facts.agreement()),
            seen: Set::empty(),
            anchor: true,
        };
        let tracked resource = Resource::alloc(whole);
        assert(kept.is_sound());
        assert(given.is_sound());
        assert(kept->names.disjoint(given->names));
        assert(kept->names.union(given->names) =~= whole->names);
        assert(kept->known.union(given->known) =~= whole->known);
        assert(kept->seen.union(given->seen) =~= whole->seen);
        assert(whole == OwnershipShares::op(kept, given));
        let tracked (anchor, share) = resource.split(kept, given);
        let tracked logs = AllocationLogs {
            core,
            present,
            own: Map::tracked_empty(),
            writer_evidence: Map::tracked_empty(),
            writer: Map::empty(),
            begin_attachment: Map::empty(),
            begun_at: Map::empty(),
            begun: 0,
            attachments,
            next_attachment: 0,
            anchor,
            non_coherent: None,
            root,
            first_attachment: None,
            sealed,
            ended_logs: Map::tracked_empty(),
        };
        assert(logs.attachments@.dom() =~= Set::<AttachmentName>::empty());
        assert(logs.present@.dom() =~= logs.own.dom());
        let tracked made = OwnershipShare {
            share,
            ended: Map::tracked_empty(),
            needed: RelevantTurn { seen: None },
            destroyed_before_policy: Map::tracked_empty(),
        };
        assert(made.ended() =~= Set::<AttachmentName>::empty());
        (logs, made)
    }

    /// Shows that a fraction of the allocation's ownership agrees with the logs on the policy, and is at most all of the ownership.
    pub(crate) proof fn lemma_ownership_agrees(tracked &self, tracked ownership: &OwnershipShare)
        requires
            self.is_kept(),
            ownership.is_kept(),
            ownership.id() == self.id().ownership,
        ensures
            ownership.data() == self.data(),
            ownership.fraction() <= 1real,
            ownership.fraction() == 1real ==> self.attachments_made().subset_of(
                ownership.attachments(),
            ),
    {
        // The anchor and the fraction are both in one valid value, which takes its policy from each and has no names beside a whole fraction.
        let tracked joined = self.anchor.join_shared(&ownership.share);
        joined.validate();
        let anchor = self.anchor.value();
        let share = ownership.share.value();
        let whole = joined.value();
        let beside_anchor = choose|other: OwnershipShares|
            OwnershipShares::op(anchor, other) == whole;
        let beside_share = choose|other: OwnershipShares|
            OwnershipShares::op(share, other) == whole;
        assert(whole is Value);
        assert(whole->data == anchor->data);
        assert(whole->data == share->data);
        if beside_share is Value {
            assert(whole->fraction == share->fraction + beside_share->fraction);
        }
        if ownership.fraction() == 1real {
            assert(whole->fraction == 1real);
            if beside_share is Value {
                assert(beside_share->fraction == 0real);
                assert(whole->names =~= share->names);
            }
            assert forall|attachment: AttachmentName| #[trigger]
                self.attachments@.contains_key(attachment) implies ownership.attachments().contains(
                attachment,
            ) by {
                if beside_anchor is Value {
                    assert(whole->known.contains(attachment));
                }
            }
        }
    }

    /// Attaches the allocation to an address space, after which every memory writer of that address space is a writer of it, with no log changed.
    pub(crate) proof fn attach(
        tracked &mut self,
        tracked ownership: &mut OwnershipShare,
        address_space: Loc,
        coherence: Coherence,
        fractions: Loc,
        identity: Loc,
    ) -> (tracked attachment: Attachment)
        requires
            old(self).is_kept(),
            old(ownership).is_kept(),
            old(ownership).id() == old(self).id().ownership,
        ensures
            final(self).is_kept(),
            final(self).id() == old(self).id(),
            final(self).attachments_made() == old(self).attachments_made().insert(
                attachment.name(),
            ),
            attachment.is_kept(),
            attachment.address_space() == address_space,
            attachment.coherence() == coherence,
            attachment.name().tag.fractions == fractions,
            attachment.name().tag.identity == identity,
            attachment.name().tag.identifier == old(ownership).data().identifier,
            attachment.name().tag.turn == turn_of(old(ownership).data().policy),
            attachment.allocation() == old(self).id(),
            final(ownership).is_kept(),
            final(ownership).id() == old(ownership).id(),
            final(ownership).fraction() == old(ownership).fraction(),
            final(ownership).data() == old(ownership).data(),
            final(ownership).attachments() == old(ownership).attachments().insert(
                attachment.name(),
            ),
            final(ownership).ended == old(ownership).ended,
            !old(ownership).attachments().contains(attachment.name()),
            final(self).data() == old(self).data(),
            final(self).core == old(self).core,
            old(self).first_attachment is None ==> final(self).attachments_made()
                == set![attachment.name()],
    {
        // One memory writer attaches while others may run; the attach counts nothing, so a log that begins through it counts only exclusive runs.
        let allocation = self.id();
        let tag = AttachmentFacts {
            address_space,
            coherence,
            allocation,
            identifier: ownership.data().identifier,
            serial: self.next_attachment,
            fractions,
            identity,
            turn: turn_of(ownership.data().policy),
        };
        // The fraction of the ownership becomes one of one more attachment, under a name nobody has.
        let before = ownership.share.value();
        let tracked mut held = Resource::create_unit(ownership.share.loc());
        vstd::modes::tracked_swap(&mut ownership.share, &mut held);
        lemma_one_more_name_keeps_every_other_holder(before, tag);
        let tracked held = held.update_nondeterministic(with_one_more_name(before, tag));
        let after = held.value();
        let number = choose|number: nat|
            {
                &&& !before->names.contains(Name { number, tag })
                &&& after == OwnershipShares::Value {
                    fraction: before->fraction,
                    names: before->names.insert(Name { number, tag }),
                    known: before->known,
                    data: before->data,
                    seen: before->seen,
                    anchor: before->anchor,
                }
            };
        let name = Name { number, tag };
        held.validate();
        // The logs keep the evidence that the attachment exists, and so does the attachment.
        lemma_evidence_keeps_every_other_holder(after, name);
        let tracked evidence = held.duplicate_previous(OwnershipShares::knows(name));
        let tracked kept_evidence = held.duplicate_previous(OwnershipShares::knows(name));
        ownership.share = held;
        let tracked mut anchor = Resource::create_unit(self.anchor.loc());
        vstd::modes::tracked_swap(&mut self.anchor, &mut anchor);
        let tracked anchor = anchor.join(evidence);
        anchor.validate();
        self.anchor = anchor;
        assert(!self.attachments@.contains_key(name));
        let tracked live = self.attachments.insert(name, true);
        self.next_attachment = self.next_attachment + 1;
        if coherence is NonCoherent {
            self.non_coherent = Some(name);
        }
        if self.first_attachment is None {
            self.first_attachment = Some(name);
        }
        assert(self.anchor.value()->known =~= self.attachments@.dom());
        assert(self.anchor.value()->names =~= Set::<AttachmentName>::empty());
        assert(self.anchor.value()->seen =~= Set::<AccessTurnLoc>::empty());
        assert forall|log: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(log) implies self.tokens_hold(log) && self.record_holds(log)
            && self.beside_holds(log) by {
            assert(old(self).tokens_hold(log) && old(self).record_holds(log) && old(
                self,
            ).beside_holds(log));
            if self.own.index(log).value().beside is Some {
                assert(self.own.index(log).value().beside->Some_0 != name);
            }
        }
        assert(self.id() == old(self).id());
        assert forall|other: AttachmentName| #[trigger]
            self.attachments@.contains_key(other) implies other.tag.allocation == self.id()
            && other.tag.serial < self.next_attachment by {
            if other != name {
                assert(old(self).attachments@.contains_key(other));
            }
        }
        assert(self.anchor.value() == (OwnershipShares::Value {
            fraction: 0real,
            names: Set::empty(),
            known: self.attachments@.dom(),
            data: Some(self.ownership_facts().agreement()),
            seen: Set::empty(),
            anchor: true,
        }));
        Attachment { live, evidence: kept_evidence }
    }

    /// Makes the first attachment of a new allocation by a memory writer of the address space, whose log begins there in the same step and counts no other.
    pub(crate) proof fn attach_first(
        tracked &mut self,
        tracked writer: &mut MemoryWriter,
        tracked ownership: &mut OwnershipShare,
        coherence: Coherence,
        fractions: Loc,
        identity: Loc,
    ) -> (tracked attachment: Attachment)
        requires
            old(self).is_kept(),
            old(writer).is_kept(),
            old(ownership).is_kept(),
            old(ownership).id() == old(self).id().ownership,
            old(ownership).fraction() == 1real,
            old(ownership).attachments() == Set::<AttachmentName>::empty(),
            is_ended_in(*old(ownership), old(self).id()),
        ensures
            final(self).is_kept(),
            final(writer).is_kept(),
            final(self).id() == old(self).id(),
            final(self).attachments_made() == old(self).attachments_made().insert(
                attachment.name(),
            ),
            attachment.is_kept(),
            attachment.address_space() == old(writer).address_space(),
            attachment.coherence() == coherence,
            attachment.name().tag.fractions == fractions,
            attachment.name().tag.identity == identity,
            attachment.name().tag.identifier == old(ownership).data().identifier,
            attachment.name().tag.turn == turn_of(old(ownership).data().policy),
            attachment.allocation() == old(self).id(),
            final(ownership).is_kept(),
            final(ownership).id() == old(ownership).id(),
            final(ownership).fraction() == old(ownership).fraction(),
            final(ownership).data() == old(ownership).data(),
            final(ownership).attachments() == old(ownership).attachments().insert(
                attachment.name(),
            ),
            final(ownership).ended == old(ownership).ended,
            final(self).data() == old(self).data(),
            final(self).has_log_of(*final(writer)),
            keeps_evidence(*final(writer), *old(writer)),
            keeps_other_logs(*final(writer), *old(writer), old(self).id()),
            !old(writer).has_log(old(self).id()),
            !old(self).logs().contains_key(final(writer).log_identifier(old(self).id())),
            has_stepped_to(
                *final(writer),
                *old(writer),
                old(self).id(),
                has_exclusive_access_with(*old(writer), *final(ownership)),
                final(ownership).ended(),
                final(writer).log(old(self).id())@,
            ),
            final(writer).beside_attachment(old(self).id()) == if has_exclusive_access_with(
                *old(writer),
                *final(ownership),
            ) {
                None
            } else {
                Some(attachment.name())
            },
            forall|other: MemoryWriterIdentifier|
                other != final(writer).log_identifier(old(self).id()) ==> #[trigger] count(
                    final(writer).log(old(self).id()).counts(),
                    other,
                ) == 0,
            adds_only_checkpoints_to_logs(old(self).logs(), final(self).logs()),
            adds_counted_checkpoints(
                old(self).logs(),
                final(self).logs(),
                if has_exclusive_access_with(*old(writer), *final(ownership)) {
                    set![final(writer).log_identifier(old(self).id())]
                } else {
                    Set::empty()
                },
                final(writer).log_identifier(old(self).id()),
                final(writer).known_sealed_logs(old(self).id()),
            ),
    {
        let allocation = self.id();
        self.lemma_ownership_agrees(&*ownership);
        if self.first_attachment is Some {
            assert(self.attachments_made().contains(self.first_attachment->Some_0));
            assert(ownership.attachments().contains(self.first_attachment->Some_0));
        }
        if writer.own@.contains_key(allocation) {
            self.lemma_own_log(writer);
        }
        let tracked attachment = self.attach(
            ownership,
            writer.address_space(),
            coherence,
            fractions,
            identity,
        );
        assert(ownership.ended() == old(ownership).ended());
        assert forall|name: AttachmentName| #[trigger]
            ownership.ended().contains(name) implies name.tag.allocation == self.id() by {
            assert(old(ownership).ended().contains(name));
        }
        assert(self.core.logs() =~= WriterEventLogs::empty());
        self.observe_checkpoint(writer, &attachment, &*ownership);
        attachment
    }

    /// Destroys an attachment after each core's invalidate and returns the release of a hand-over, which whoever wants exclusive access joins.
    pub(crate) proof fn destroy_attachment(
        tracked &mut self,
        tracked attachment: Attachment,
    ) -> (tracked ended: DestroyedAttachment)
        requires
            old(self).is_kept(),
            attachment.is_kept(),
            attachment.allocation() == old(self).id(),
        ensures
            final(self).is_kept(),
            final(self).id() == old(self).id(),
            ended.is_kept(),
            ended.name() == attachment.name(),
            final(self).logs() == old(self).logs(),
            final(self).data() == old(self).data(),
            final(self).attachments_made() == old(self).attachments_made(),
    {
        // No write or read through the attachment is accepted from here on.
        let tracked Attachment { mut live, evidence: _ } = attachment;
        live.agree(&self.attachments);
        live.update(&mut self.attachments, false);
        assert(self.attachments@.dom() =~= old(self).attachments@.dom());
        assert forall|log: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(log) implies self.tokens_hold(log) && self.record_holds(log)
            && self.beside_holds(log) by {
            assert(old(self).tokens_hold(log) && old(self).record_holds(log) && old(
                self,
            ).beside_holds(log));
        }
        DestroyedAttachment { ended: live.persist() }
    }
}

/// Shows that events that grow back to themselves in two steps of added checkpoints had nothing added in the first step.
pub(crate) proof fn lemma_unchanged_between(
    events: Seq<WriterEvent>,
    longer: Seq<WriterEvent>,
    longest: Seq<WriterEvent>,
)
    requires
        adds_only_checkpoints(events, longer),
        events.len() <= longer.len() <= longest.len(),
        longest.take(longer.len() as int) == longer,
        longest == events,
    ensures
        longer == events,
{
    assert(longer =~= events);
}

/// Shows that the latest checkpoint of events, when there is one, is an index of a checkpoint among them.
pub(crate) proof fn lemma_last_checkpoint_is_in(events: Seq<WriterEvent>)
    ensures
        last_checkpoint(events) >= 0 ==> last_checkpoint(events) < events.len()
            && events[last_checkpoint(events)] is Checkpoint,
        last_checkpoint(events) >= -1,
    decreases events.len(),
{
    if events.len() > 0 && !(events.last() is Checkpoint) {
        lemma_last_checkpoint_is_in(events.drop_last());
    }
}

/// Whether every log of the earlier logs is in the later ones and no shorter, with only checkpoints and a seal added to each but one.
pub(crate) open spec fn others_add_only_checkpoints(
    before: WriterEventLogs,
    after: WriterEventLogs,
    current: MemoryWriterIdentifier,
) -> bool {
    forall|writer: MemoryWriterIdentifier| #[trigger]
        before.contains_key(writer) ==> after.contains_key(writer) && before.index(writer)@.len()
            <= after.index(writer)@.len() && (writer != current ==> adds_only_checkpoints(
            before.index(writer)@,
            after.index(writer)@,
        ))
}

impl AllocationLogs {
    /// Whether these are the earlier logs after a step that changed only the current log and added only checkpoints and seals to other logs.
    pub(crate) closed spec fn is_step_of(
        &self,
        before: Self,
        current: MemoryWriterIdentifier,
    ) -> bool {
        &&& self.id() == before.id()
        &&& self.attachments@ == before.attachments@
        &&& self.next_attachment == before.next_attachment
        &&& self.begun >= before.begun
        &&& forall|log: MemoryWriterIdentifier| #[trigger]
            before.own.dom().contains(log) && log != current ==> self.own.dom().contains(log)
                && self.own.index(log) == before.own.index(log)
        &&& forall|log: MemoryWriterIdentifier| #[trigger]
            before.own.dom().contains(log) ==> self.writer.index(log) == before.writer.index(log)
                && self.begin_attachment.index(log) == before.begin_attachment.index(log)
                && self.begun_at.index(log) == before.begun_at.index(log)
                && self.writer_evidence.contains_key(log) && self.writer_evidence.index(log)
                == before.writer_evidence.index(log) && self.present@.contains_key(log)
                && self.present@.index(log) == before.present@.index(log)
        &&& forall|log: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(log) ==> log == current || before.own.dom().contains(log)
        &&& others_add_only_checkpoints(before.core.logs(), self.core.logs(), current)
        &&& forall|log: MemoryWriterIdentifier| #[trigger]
            self.core.open_logs().contains(log) ==> log == current
                || before.core.open_logs().contains(log) || self.core.participant == Some(log)
        &&& self.core.open_logs().contains(current)
        &&& self.own.dom().contains(current)
        &&& before.core.participant != Some(current)
        &&& forall|log: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(log) ==> self.core.participant != Some(log)
        &&& before.core.exclusive is Some && before.core.exclusive != Some(current)
            ==> self.core.logs().index(before.core.exclusive->Some_0)@ != before.core.logs().index(
            before.core.exclusive->Some_0,
        )@
        &&& forall|log: MemoryWriterIdentifier| #[trigger]
            before.ended_logs.contains_key(log) ==> self.ended_logs.contains_key(log)
                && self.ended_logs.index(log) == before.ended_logs.index(log)
        &&& self.core.exclusive is None || self.core.exclusive == Some(current)
            || self.core.exclusive == before.core.exclusive
        &&& forall|log: MemoryWriterIdentifier| #[trigger]
            before.own.dom().contains(log) && log != current && before.core.open_logs().contains(
                log,
            ) && before.core.exclusive != Some(log) && before.own.index(log).value().beside is Some
                && before.attachments@.index(before.own.index(log).value().beside->Some_0)
                ==> self.ended_logs.contains_key(log) || self.core.open_logs().contains(log)
                && self.core.logs().index(log) == before.core.logs().index(log)
        &&& before.core.open_logs().contains(current) || {
            &&& !before.core.logs().contains_key(current)
            &&& self.begun_at.index(current) == before.begun
            &&& self.begun > before.begun
            &&& self.attachments@.contains_key(self.begin_attachment.index(current))
            &&& self.attachments@.index(self.begin_attachment.index(current))
        }
    }

    /// Shows that a step of one log keeps the evidence beside every other log, and what each attachment's attacher came after.
    pub(crate) proof fn lemma_step_keeps_others(
        &self,
        before: Self,
        current: MemoryWriterIdentifier,
    )
        requires
            before.is_kept(),
            self.is_step_of(before, current),
        ensures
            forall|log: MemoryWriterIdentifier| #[trigger]
                self.own.dom().contains(log) && log != current ==> self.tokens_hold(log)
                    && self.record_holds(log) && self.beside_holds(log),
            forall|attachment: AttachmentName| #[trigger]
                self.attachments@.contains_key(attachment) ==> attachment.tag.allocation
                    == self.id() && attachment.tag.serial < self.next_attachment,
    {
        assert forall|log: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(log) && log != current implies self.beside_holds(log) by {
            assert(before.own.dom().contains(log));
            assert(before.beside_holds(log));
        }
        assert forall|attachment: AttachmentName| #[trigger]
            self.attachments@.contains_key(attachment) implies attachment.tag.allocation
            == self.id() && attachment.tag.serial < self.next_attachment by {
            assert(before.attachments@.contains_key(attachment));
        }
        assert forall|log: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(log) && log != current implies self.tokens_hold(log)
            && self.record_holds(log) by {
            assert(before.own.dom().contains(log));
            assert(before.tokens_hold(log) && before.record_holds(log));
            assert(before.core.logs().contains_key(log));
            lemma_adds_only_checkpoints_twice(
                self.own.index(log).value().events,
                before.core.logs().index(log)@,
                self.core.logs().index(log)@,
            );
            if self.own.index(log).value().exclusive is Some {
                let seen = self.own.index(log).value().exclusive->Some_0;
                assert forall|other: MemoryWriterIdentifier| #[trigger]
                    seen.logs.contains(other) implies self.core.logs().contains_key(other) by {
                    assert(before.core.logs().contains_key(other));
                }
                assert forall|other: MemoryWriterIdentifier|
                    seen.logs.contains(other) && #[trigger] self.own.dom().contains(
                        other,
                    ) implies self.begun_at.index(other) < seen.begun by {
                    assert(before.core.logs().contains_key(other));
                    if other == current {
                        assert(before.core.open_logs().contains(current));
                        assert(before.own.dom().contains(current));
                    } else {
                        assert(before.own.dom().contains(other));
                    }
                }
                assert forall|other: MemoryWriterIdentifier| #[trigger]
                    self.own.dom().contains(other) && self.begun_at.index(other)
                        >= seen.begun implies !seen.destroyed_attachments_seen.contains(
                    self.begin_attachment.index(other),
                ) by {
                    if other == current && !before.core.open_logs().contains(current) {
                        if seen.destroyed_attachments_seen.contains(
                            self.begin_attachment.index(other),
                        ) {
                            assert(!before.attachments@.index(self.begin_attachment.index(other)));
                        }
                    } else {
                        if other == current {
                            assert(before.own.dom().contains(current));
                        }
                        assert(before.own.dom().contains(other));
                    }
                }
                assert forall|other: MemoryWriterIdentifier| #[trigger]
                    self.core.open_logs().contains(other) && other != log
                        && self.own.dom().contains(other) implies self.begun_at.index(other)
                    >= seen.begun by {
                    if other == current && !before.core.open_logs().contains(current) {
                    } else if other == current {
                        assert(before.own.dom().contains(other));
                    } else {
                        assert(before.own.dom().contains(other));
                        if !before.core.open_logs().contains(other) {
                            assert(self.core.participant == Some(other));
                        }
                    }
                }
                assert(self.core.open_logs().contains(current) && current != log
                    && self.own.dom().contains(current));
                // A log that is as its memory writer has it was so before, when it was the exclusive log and nothing else was open.
                if self.core.logs().index(log)@ == self.own.index(log).value().events {
                    lemma_unchanged_between(
                        self.own.index(log).value().events,
                        before.core.logs().index(log)@,
                        self.core.logs().index(log)@,
                    );
                    assert(before.core.exclusive == Some(log));
                    assert(before.core.open_logs() == set![log]);
                    assert(false);
                }
            }
        }
    }

    /// Shows that the logs have the memory writer's own log, with the entry the memory writer has of it.
    pub(crate) proof fn lemma_own_log(tracked &self, tracked writer: &MemoryWriter)
        requires
            self.is_kept(),
            writer.is_kept(),
            writer.own@.contains_key(self.id()),
        ensures
            self.own.dom().contains(writer.own@.index(self.id()).identifier),
            self.own.index(writer.own@.index(self.id()).identifier).value() == writer.own@.index(
                self.id(),
            ),
            self.own.index(writer.own@.index(self.id()).identifier).id() == writer.own.id(),
            self.tokens_hold(writer.own@.index(self.id()).identifier),
            self.record_holds(writer.own@.index(self.id()).identifier),
    {
        let allocation = self.id();
        let log = writer.own@.index(allocation).identifier;
        assert(writer.present.contains_key(allocation));
        writer.present.tracked_borrow(allocation).agree(&self.present);
        assert(self.own.dom().contains(log));
        assert(self.tokens_hold(log));
        self.own.tracked_borrow(log).agree(&writer.own);
    }

    /// Shows that every attachment a checkpointed memory writer saw ended in the allocation is one that was made of it.
    pub(crate) proof fn lemma_exclusive_step_saw_attachments_made(
        tracked &self,
        tracked writer: &MemoryWriter,
    )
        requires
            self.is_kept(),
            writer.is_kept(),
            writer.is_checkpointed_in(self.id()),
        ensures
            writer.destroyed_at_exclusive_checkpoint(self.id()).subset_of(self.attachments_made()),
    {
        assert(writer.is_checkpointed_with(self.id()));
        self.lemma_own_log(writer);
    }

    /// The memory writer finds that its log was ended by another, with no step of its own, and lets go of it.
    pub(crate) proof fn drop_sealed_log(tracked &mut self, tracked writer: &mut MemoryWriter)
        requires
            old(self).is_kept(),
            old(writer).is_kept(),
            old(writer).own@.contains_key(old(self).id()),
            !old(self).core.open_logs().contains(old(writer).own@.index(old(self).id()).identifier),
        ensures
            final(self).is_kept(),
            final(writer).is_kept(),
            final(self).id() == old(self).id(),
            final(self).core == old(self).core,
            final(self).attachments == old(self).attachments,
            final(self).anchor == old(self).anchor,
            final(self).non_coherent == old(self).non_coherent,
            final(self).root == old(self).root,
            final(self).first_attachment == old(self).first_attachment,
            final(self).sealed == old(self).sealed,
            final(writer).own@ == old(writer).own@.remove(old(self).id()),
            final(writer).own.id() == old(writer).own.id(),
            final(writer).number == old(writer).number,
            final(writer).home == old(writer).home,
            final(writer).bundles == old(writer).bundles,
            final(writer).destroyed_attachments == old(writer).destroyed_attachments,
            final(writer).known == old(writer).known,
            final(writer).checkpointed == old(writer).checkpointed.remove(old(self).id()),
    {
        let allocation = self.id();
        let log = writer.own@.index(allocation).identifier;
        self.lemma_own_log(writer);
        let tracked own_point = self.own.tracked_remove(log);
        writer.own.delete_points_to(own_point);
        let tracked present = writer.present.tracked_remove(allocation);
        self.present.delete_points_to(present);
        writer.checkpointed = writer.checkpointed.remove(allocation);
        assert(self.present@.dom() =~= self.own.dom());
        assert(writer.present.dom() =~= writer.own@.dom());
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(other) implies self.tokens_hold(other) && self.record_holds(
            other,
        ) && self.beside_holds(other) by {
            assert(old(self).own.dom().contains(other));
            assert(old(self).tokens_hold(other) && old(self).record_holds(other) && old(
                self,
            ).beside_holds(other));
            if self.own.index(other).value().exclusive is Some {
                let seen = self.own.index(other).value().exclusive->Some_0;
                assert forall|more: MemoryWriterIdentifier|
                    seen.logs.contains(more) && #[trigger] self.own.dom().contains(
                        more,
                    ) implies self.begun_at.index(more) < seen.begun by {
                    assert(old(self).own.dom().contains(more));
                }
                assert forall|more: MemoryWriterIdentifier| #[trigger]
                    self.own.dom().contains(more) && self.begun_at.index(more)
                        >= seen.begun implies !seen.destroyed_attachments_seen.contains(
                    self.begin_attachment.index(more),
                ) by {
                    assert(old(self).own.dom().contains(more));
                }
            }
        }
        assert forall|other: AllocationLogsIdentifier| #[trigger]
            writer.checkpointed.contains(other) implies writer.is_checkpointed_with(other) by {
            assert(old(writer).is_checkpointed_with(other));
        }
    }

    /// Begins the memory writer's log in the allocation in the step of its first access through the attachment, with nothing handed to it before.
    pub(crate) proof fn begin_own_log(
        tracked &mut self,
        tracked writer: &mut MemoryWriter,
        tracked attachment: &Attachment,
        exclusive: bool,
    )
        requires
            old(self).is_kept(),
            old(writer).is_kept(),
            attachment.is_kept(),
            attachment.allocation() == old(self).id(),
            old(writer).home == attachment.address_space(),
            !old(writer).own@.contains_key(old(self).id()),
        ensures
            final(self).is_kept(),
            final(writer).is_kept(),
            final(self).id() == old(self).id(),
            final(self).core.data == old(self).core.data,
            final(self).attachments == old(self).attachments,
            final(self).anchor == old(self).anchor,
            final(self).non_coherent == old(self).non_coherent,
            final(self).root == old(self).root,
            final(self).first_attachment == old(self).first_attachment,
            final(self).sealed == old(self).sealed,
            adds_only_checkpoints_to_logs(old(self).core.logs(), final(self).core.logs()),
            adds_no_write(old(self).core.logs(), final(self).core.logs()),
            final(writer).own@.contains_key(old(self).id()),
            final(writer).own@ == old(writer).own@.insert(
                old(self).id(),
                final(writer).own@.index(old(self).id()),
            ),
            !old(self).core.logs().contains_key(
                final(writer).own@.index(old(self).id()).identifier,
            ),
            forall|other: MemoryWriterIdentifier| #[trigger]
                final(self).core.logs().contains_key(other) ==> other == final(writer).own@.index(
                    old(self).id(),
                ).identifier || old(self).core.logs().contains_key(other)
                    || !final(self).own.dom().contains(other),
            final(self).core.open_logs().contains(
                final(writer).own@.index(old(self).id()).identifier,
            ),
            final(self).core.logs().index(final(writer).own@.index(old(self).id()).identifier)@
                == final(writer).own@.index(old(self).id()).events,
            final(writer).own@.index(old(self).id()).events.len() > 0,
            adds_only_checkpoints(Seq::empty(), final(writer).own@.index(old(self).id()).events),
            final(writer).own@.index(old(self).id()).exclusive is None,
            final(writer).own@.index(old(self).id()).beside is None,
            final(writer).own@.index(old(self).id()).home == old(writer).home,
            !exclusive ==> final(self).core.exclusive is None,
            final(self).core.exclusive is None || final(self).core.exclusive == Some(
                final(writer).own@.index(old(self).id()).identifier,
            ),
            !final(self).core.stale,
            old(self).core.logs() == WriterEventLogs::empty() && exclusive
                ==> final(self).core.exclusive == Some(
                final(writer).own@.index(old(self).id()).identifier,
            ),
            old(self).core.logs() == WriterEventLogs::empty() ==> forall|
                other: MemoryWriterIdentifier,
            |
                #![trigger count(WriterEventLog(final(writer).own@.index(old(self).id()).events).counts(), other)]
                other != final(writer).own@.index(old(self).id()).identifier ==> count(
                    WriterEventLog(final(writer).own@.index(old(self).id()).events).counts(),
                    other,
                ) == 0,
            final(writer).own.id() == old(writer).own.id(),
            final(writer).number == old(writer).number,
            final(writer).home == old(writer).home,
            final(writer).bundles == old(writer).bundles,
            final(writer).destroyed_attachments == old(writer).destroyed_attachments,
            final(writer).known == old(writer).known,
            final(writer).checkpointed == old(writer).checkpointed,
            adds_counted_checkpoints(
                old(self).core.logs(),
                final(self).core.logs(),
                if exclusive {
                    set![final(writer).own@.index(old(self).id()).identifier]
                } else {
                    Set::empty()
                },
                final(writer).own@.index(old(self).id()).identifier,
                Map::empty(),
            ),
    {
        // Its first checkpoint counts what the last step made with exclusive access and the attacher came after; a log that had exclusive access gets the checkpoint that ends that time.
        let allocation = self.id();
        let name = attachment.name();
        attachment.live.agree(&self.attachments);
        assert(self.attachments@.contains_key(name));
        let ghost at_first = self.core.logs();
        let log = self.core.begin_own(exclusive);
        let first = OwnLog {
            identifier: log,
            events: self.core.logs().index(log)@,
            exclusive: None,
            beside: None,
            home: writer.home,
        };
        if old(self).core.exclusive is Some {
            let other = old(self).core.exclusive->Some_0;
            assert(old(self).core.open_logs().contains(other));
        }
        let tracked own_point = writer.own.insert(allocation, first);
        self.own.tracked_insert(log, own_point);
        assert(!self.present@.contains_key(log)) by {
            if self.present@.contains_key(log) {
                assert(old(self).own.dom().contains(log));
                assert(old(self).tokens_hold(log));
            }
        }
        let tracked present = self.present.insert(log, writer.own.id());
        writer.present.tracked_insert(allocation, present);
        // The evidence that the log's memory writer is one of the members of the attachment's address space.
        let home = writer.home;
        assert(writer.bundles.contains_key(home));
        let tracked bundle = writer.bundles.tracked_borrow(home);
        bundle.piece.validate();
        assert(bundle.piece.value()->names.contains(writer.name())) by {
            assert(writer.beside(home).contains(writer.name()));
        }
        lemma_evidence_keeps_every_other_holder(bundle.piece.value(), writer.name());
        let tracked evidence = bundle.piece.duplicate_previous(
            MembershipShares::knows(writer.name()),
        );
        self.writer_evidence.tracked_insert(log, evidence);
        self.writer = self.writer.insert(log, writer.name());
        self.begin_attachment = self.begin_attachment.insert(log, name);
        self.begun_at = self.begun_at.insert(log, self.begun);
        self.begun = self.begun + 1;

        assert(self.present@.dom() =~= self.own.dom());
        assert(writer.present.dom() =~= writer.own@.dom());
        assert(first.events.take(first.events.len() as int) =~= first.events);
        assert(first.events.last() is Checkpoint);
        assert(others_add_only_checkpoints(old(self).core.logs(), self.core.logs(), log));
        if self.non_coherent is None {
            assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
                has_event_at(self.core.logs(), other, index) && self.core.logs().index(
                    other,
                )@[index] is Write implies self.core.logs().index(
                other,
            )@[index]->Write_0.attachment.coherence is Coherent by {
                assert(has_event_at(old(self).core.logs(), other, index));
            }
        }
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.core.logs().contains_key(other) && !self.core.open_logs().contains(
                other,
            ) implies self.sealed@.contains_key(other) by {
            assert(old(self).core.logs().contains_key(other));
            assert(!old(self).core.open_logs().contains(other));
        }
        assert(self.core.participant is Some ==> !self.own.dom().contains(
            self.core.participant->Some_0,
        )) by {
            if self.core.participant is Some {
                let participant = self.core.participant->Some_0;
                if old(self).core.participant != Some(participant) {
                    assert(!old(self).core.logs().contains_key(participant));
                    if old(self).own.dom().contains(participant) {
                        assert(old(self).tokens_hold(participant));
                    }
                }
                assert(participant != log);
            }
        }
        assert(self.is_step_of(*old(self), log)) by {
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                old(self).own.dom().contains(other) implies other != log by {
                assert(old(self).tokens_hold(other));
            }
            if old(self).core.exclusive is Some {
                let other = old(self).core.exclusive->Some_0;
                assert(old(self).core.open_logs().contains(other));
                assert(old(self).core.logs().contains_key(other));
                assert(self.core.logs().index(other)@.len() > old(self).core.logs().index(
                    other,
                )@.len());
            }
        }
        self.lemma_step_keeps_others(*old(self), log);
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.core.open_logs().contains(other) implies self.own.dom().contains(other)
            || self.core.participant == Some(other) by {
            if other != log && self.core.participant != Some(other) {
                assert(old(self).core.open_logs().contains(other));
            }
        }
        assert(self.tokens_hold(log));
        assert(self.record_holds(log));
        assert(self.beside_holds(log));
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(other) implies self.tokens_hold(other) && self.record_holds(
            other,
        ) && self.beside_holds(other) by {}
        assert forall|other: AllocationLogsIdentifier| #[trigger]
            writer.checkpointed.contains(other) implies writer.is_checkpointed_with(other) by {
            assert(old(writer).is_checkpointed_with(other));
            assert(other != allocation);
        }
    }
}

impl AllocationLogs {
    /// Shows that nobody added to the log of a memory writer that had exclusive access at its last step and has it now, with nothing ended into it since.
    pub(crate) proof fn lemma_undisturbed(
        tracked &self,
        tracked writer: &MemoryWriter,
        tracked ownership: &OwnershipShare,
    )
        requires
            self.is_kept(),
            writer.is_kept(),
            ownership.is_kept(),
            ownership.id() == self.id().ownership,
            is_undisturbed(*writer, *ownership, self.id()),
            has_exclusive_access_with(*writer, *ownership),
        ensures
            self.core.logs().index(writer.own@.index(self.id()).identifier)@ == writer.own@.index(
                self.id(),
            ).events,
            self.core.open_logs().contains(writer.own@.index(self.id()).identifier),
            self.core.exclusive == Some(writer.own@.index(self.id()).identifier),
            !self.core.stale,
    {
        // Whoever began a log after that step did so through an attachment that had not ended, of an address space whose membership the writer does not hold all of.
        let allocation = self.id();
        let log = writer.own@.index(allocation).identifier;
        assert(writer.is_checkpointed_with(allocation));
        self.lemma_own_log(writer);
        self.lemma_ownership_agrees(ownership);
        let seen = writer.own@.index(allocation).exclusive->Some_0;
        if self.core.logs().index(log)@ != writer.own@.index(allocation).events {
            let other = choose|other: MemoryWriterIdentifier| #[trigger]
                self.core.open_logs().contains(other) && other != log && self.own.dom().contains(
                    other,
                );
            assert(self.own.dom().contains(other));
            assert(self.tokens_hold(other));
            assert(self.begun_at.index(other) >= seen.begun);
            let begin = self.begin_attachment.index(other);
            let address_space = begin.tag.address_space;
            assert(self.attachments@.contains_key(begin));
            assert(self.attachments_made().contains(begin));
            assert(ownership.attachments().contains(begin));
            if ownership.ended().contains(begin) {
                assert(seen.destroyed_attachments_seen.contains(begin));
                assert(false);
            } else {
                assert(writer.membership_fraction(address_space) == 1real);
                assert(writer.bundles.contains_key(address_space));
                let tracked bundle = writer.bundles.tracked_borrow(address_space);
                let tracked evidence = self.writer_evidence.tracked_borrow(other);
                let tracked joined = bundle.piece.join_shared(evidence);
                joined.validate();
                let name = self.writer.index(other);
                lemma_whole_is_of_every_known_name(bundle.piece.value(), name, joined.value());
                assert(bundle.piece.value()->names.contains(name));
                if bundle.ended.contains_key(name) {
                    self.own.tracked_borrow(other).agree(bundle.ended.tracked_borrow(name));
                    assert(bundle.ended.index(name)@.index(allocation).identifier == other);
                    assert(seen.logs.contains(other));
                    assert(false);
                } else {
                    assert(writer.beside(address_space).contains(name));
                    self.own.tracked_borrow(other).agree(&writer.own);
                    assert(false);
                }
            }
        }
        if !self.core.open_logs().contains(log) {
            assert(self.core.logs().index(log).is_sealed());
            assert(false);
        }
    }

    /// Puts the memory writer's current log into its own entry, with what its step saw with exclusive access or the attachment it went through beside others.
    proof fn record_own_log(
        tracked &mut self,
        tracked writer: &mut MemoryWriter,
        exclusive: Option<ExclusiveStep>,
        beside: Option<AttachmentName>,
    )
        requires
            old(writer).own@.contains_key(old(self).id()),
            old(self).own.dom().contains(old(writer).own@.index(old(self).id()).identifier),
            old(self).own.index(old(writer).own@.index(old(self).id()).identifier).id() == old(
                writer,
            ).own.id(),
            old(self).own.index(old(writer).own@.index(old(self).id()).identifier).key() == old(
                self,
            ).id(),
        ensures
            final(self).core == old(self).core,
            final(self).present == old(self).present,
            final(self).writer_evidence == old(self).writer_evidence,
            final(self).writer == old(self).writer,
            final(self).begin_attachment == old(self).begin_attachment,
            final(self).begun_at == old(self).begun_at,
            final(self).begun == old(self).begun,
            final(self).attachments == old(self).attachments,
            final(self).next_attachment == old(self).next_attachment,
            final(self).anchor == old(self).anchor,
            final(self).non_coherent == old(self).non_coherent,
            final(self).root == old(self).root,
            final(self).first_attachment == old(self).first_attachment,
            final(self).sealed == old(self).sealed,
            final(self).own.dom() == old(self).own.dom(),
            forall|other: MemoryWriterIdentifier|
                other != old(writer).own@.index(old(self).id()).identifier
                    ==> #[trigger] final(self).own.index(other) == old(self).own.index(other),
            final(self).own.index(old(writer).own@.index(old(self).id()).identifier).id() == old(
                writer,
            ).own.id(),
            final(self).own.index(old(writer).own@.index(old(self).id()).identifier).key() == old(
                self,
            ).id(),
            final(self).own.index(old(writer).own@.index(old(self).id()).identifier).value()
                == final(writer).own@.index(old(self).id()),
            final(writer).own@ == old(writer).own@.insert(
                old(self).id(),
                OwnLog {
                    identifier: old(writer).own@.index(old(self).id()).identifier,
                    events: old(self).core.logs().index(
                        old(writer).own@.index(old(self).id()).identifier,
                    )@,
                    exclusive,
                    beside,
                    home: old(writer).own@.index(old(self).id()).home,
                },
            ),
            final(writer).own.id() == old(writer).own.id(),
            final(writer).number == old(writer).number,
            final(writer).home == old(writer).home,
            final(writer).present == old(writer).present,
            final(writer).bundles == old(writer).bundles,
            final(writer).destroyed_attachments == old(writer).destroyed_attachments,
            final(writer).known == old(writer).known,
            final(writer).checkpointed == old(writer).checkpointed,
            final(self).ended_logs == old(self).ended_logs,
    {
        let allocation = self.id();
        let log = writer.own@.index(allocation).identifier;
        let value = OwnLog {
            identifier: log,
            events: self.core.logs().index(log)@,
            exclusive,
            beside,
            home: writer.own@.index(allocation).home,
        };
        let tracked mut own_point = self.own.tracked_remove(log);
        own_point.update(&mut writer.own, value);
        self.own.tracked_insert(log, own_point);
        assert(self.own.dom() =~= old(self).own.dom());
        assert(writer.own@ =~= old(writer).own@.insert(allocation, value));
    }

    /// The memory writer's step is made beside other writers through the attachment: when its log was the exclusive log, that time ends here.
    pub(crate) proof fn observe_checkpoint_beside(
        tracked &mut self,
        tracked writer: &mut MemoryWriter,
        tracked attachment: &Attachment,
    )
        requires
            old(self).is_kept(),
            old(writer).is_kept(),
            attachment.is_kept(),
            attachment.allocation() == old(self).id(),
            old(writer).address_space() == attachment.address_space(),
            old(writer).own@.contains_key(old(self).id()),
            old(self).core.open_logs().contains(old(writer).own@.index(old(self).id()).identifier),
        ensures
            final(self).is_kept(),
            final(writer).is_kept(),
            final(self).id() == old(self).id(),
            final(self).core.data == old(self).core.data,
            final(self).attachments == old(self).attachments,
            final(self).anchor == old(self).anchor,
            final(self).non_coherent == old(self).non_coherent,
            final(self).root == old(self).root,
            final(self).first_attachment == old(self).first_attachment,
            final(self).sealed == old(self).sealed,
            adds_only_checkpoints_to_logs(old(self).core.logs(), final(self).core.logs()),
            adds_no_write(old(self).core.logs(), final(self).core.logs()),
            forall|other: MemoryWriterIdentifier| #[trigger]
                final(self).core.logs().contains_key(other) ==> old(self).core.logs().contains_key(
                    other,
                ) || final(self).core.participant == Some(other),
            final(writer).own@ == old(writer).own@.insert(
                old(self).id(),
                OwnLog {
                    identifier: old(writer).own@.index(old(self).id()).identifier,
                    events: final(self).core.logs().index(
                        old(writer).own@.index(old(self).id()).identifier,
                    )@,
                    exclusive: None,
                    beside: Some(attachment.name()),
                    home: old(writer).own@.index(old(self).id()).home,
                },
            ),
            adds_only_checkpoints(
                old(writer).own@.index(old(self).id()).events,
                final(writer).own@.index(old(self).id()).events,
            ),
            final(self).core.open_logs().contains(
                old(writer).own@.index(old(self).id()).identifier,
            ),
            final(self).core.exclusive is None,
            forall|other: MemoryWriterIdentifier| #[trigger]
                count(
                    WriterEventLog(final(writer).own@.index(old(self).id()).events).counts(),
                    other,
                ) == if old(writer).known_sealed_logs(old(self).id()).contains_key(other) {
                    old(writer).known_sealed_logs(old(self).id()).index(other)@.len()
                } else {
                    count(
                        old(self).core.logs().index(
                            old(writer).own@.index(old(self).id()).identifier,
                        ).counts(),
                        other,
                    )
                },
            final(writer).own.id() == old(writer).own.id(),
            final(writer).number == old(writer).number,
            final(writer).home == old(writer).home,
            final(writer).bundles == old(writer).bundles,
            final(writer).destroyed_attachments == old(writer).destroyed_attachments,
            final(writer).known == old(writer).known,
            final(writer).checkpointed == old(writer).checkpointed.remove(old(self).id()),
            adds_counted_checkpoints(
                old(self).core.logs(),
                final(self).core.logs(),
                Set::empty(),
                old(writer).own@.index(old(self).id()).identifier,
                old(writer).known_sealed_logs(old(self).id()),
            ),
    {
        let allocation = self.id();
        let log = writer.own@.index(allocation).identifier;
        self.lemma_own_log(writer);
        let ghost at_first = self.core.logs();
        if self.core.exclusive is Some {
            assert(self.core.exclusive == Some(log)) by {
                assert(self.core.open_logs() == set![self.core.exclusive->Some_0]);
            }
        }
        // Beside others the checkpoint counts what the latest did, and every sealed log the memory writer knows in full.

        let known = writer.known_sealed_logs(allocation);
        if writer.known.contains_key(allocation) {
            self.core.primitive.logs.lemma_known_logs_agree(
                writer.known.tracked_borrow(allocation),
            );
        }
        writer.lemma_knows_only_sealed_logs(allocation);
        attachment.live.agree(&self.attachments);
        assert(writer.present.contains_key(allocation));
        self.core.checkpoint_beside(log, known);
        let ghost middle = *self;
        self.record_own_log(writer, None, Some(attachment.name()));
        writer.checkpointed = writer.checkpointed.remove(allocation);
        let events = self.core.logs().index(log)@;
        assert(old(self).tokens_hold(log));
        lemma_adds_only_checkpoints_twice(
            old(writer).own@.index(allocation).events,
            at_first.index(log)@,
            events,
        );
        assert(events.take(events.len() as int) =~= events);
        assert(self.core.participant is Some ==> !self.own.dom().contains(
            self.core.participant->Some_0,
        )) by {
            if self.core.participant is Some && old(self).core.participant
                != self.core.participant {
                let participant = self.core.participant->Some_0;
                assert(!at_first.contains_key(participant));
                if self.own.dom().contains(participant) {
                    assert(old(self).tokens_hold(participant));
                }
            }
        }
        assert(self.is_step_of(*old(self), log));
        self.lemma_step_keeps_others(*old(self), log);
        assert(self.tokens_hold(log));
        assert(self.record_holds(log));
        assert(self.beside_holds(log));
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(other) implies self.tokens_hold(other) && self.record_holds(
            other,
        ) && self.beside_holds(other) by {}
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.core.open_logs().contains(other) implies self.own.dom().contains(other)
            || self.core.participant == Some(other) by {
            if self.core.participant != Some(other) {
                assert(old(self).core.open_logs().contains(other));
            }
        }
        assert(writer.present.dom() =~= writer.own@.dom());
        assert forall|other: AllocationLogsIdentifier| #[trigger]
            writer.checkpointed.contains(other) implies writer.is_checkpointed_with(other) by {
            assert(old(writer).is_checkpointed_with(other));
        }
    }

    /// Keeps a copy of the persistent entry of the log among the present logs, which only an ended memory writer has.
    proof fn keep_ended_entry(
        tracked &mut self,
        tracked entry: &GhostPersistentPointsTo<MemoryWriterIdentifier, Loc>,
        log: MemoryWriterIdentifier,
    )
        requires
            old(self).is_kept(),
            entry.id() == old(self).present.id(),
            entry.key() == log,
        ensures
            *final(self) == (AllocationLogs { ended_logs: final(self).ended_logs, ..*old(self) }),
            final(self).is_kept(),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(self).ended_logs.contains_key(other) ==> final(self).ended_logs.contains_key(
                    other,
                ) && final(self).ended_logs.index(other) == old(self).ended_logs.index(other),
            final(self).ended_logs.contains_key(log),
    {
        if !self.ended_logs.contains_key(log) {
            self.ended_logs.tracked_insert(log, entry.duplicate());
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                self.own.dom().contains(other) implies self.tokens_hold(other) && self.record_holds(
                other,
            ) && self.beside_holds(other) by {
                assert(old(self).tokens_hold(other) && old(self).record_holds(other) && old(
                    self,
                ).beside_holds(other));
            }
        }
    }

    /// Keeps the persistent entry of a log whose latest step went beside others through an attachment still attached.
    ///
    /// Beside a memory writer with exclusive access, only an ended memory writer has such a log.
    proof fn keep_ended_log(
        tracked &mut self,
        tracked writer: &MemoryWriter,
        tracked ownership: &OwnershipShare,
        log: MemoryWriterIdentifier,
    )
        requires
            old(self).is_kept(),
            writer.is_kept(),
            ownership.is_kept(),
            ownership.id() == old(self).id().ownership,
            has_exclusive_access_with(*writer, *ownership),
            writer.own@.contains_key(old(self).id()),
            old(self).own.dom().contains(log),
            log != writer.own@.index(old(self).id()).identifier,
            old(self).own.index(log).value().beside is Some,
            old(self).attachments@.index(old(self).own.index(log).value().beside->Some_0),
        ensures
            *final(self) == (AllocationLogs { ended_logs: final(self).ended_logs, ..*old(self) }),
            final(self).is_kept(),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(self).ended_logs.contains_key(other) ==> final(self).ended_logs.contains_key(
                    other,
                ) && final(self).ended_logs.index(other) == old(self).ended_logs.index(other),
            final(self).ended_logs.contains_key(log),
    {
        if !self.ended_logs.contains_key(log) {
            let allocation = self.id();
            let own = self.own.index(log).value();
            let attachment = own.beside->Some_0;
            assert(self.tokens_hold(log) && self.beside_holds(log));
            self.lemma_ownership_agrees(ownership);
            assert(self.attachments_made().contains(attachment));
            assert(ownership.attachments().contains(attachment));
            // The attachment is still attached, so it has not ended into the ownership.
            if ownership.ended().contains(attachment) {
                ownership.ended.tracked_borrow(attachment).ended.agree(&self.attachments);
                assert(false);
            }
            let home = writer.address_space();
            assert(attachment.tag.address_space == home);
            assert(writer.membership_fraction(home) == 1real);
            assert(writer.bundles.contains_key(home));
            let tracked bundle = writer.bundles.tracked_borrow(home);
            assert(bundle.is_bundle_with(writer.beside(home)));
            // The log's memory writer is one of the members of the address space whose whole membership this memory writer holds.
            let tracked evidence = self.writer_evidence.tracked_borrow(log);
            let tracked joined = bundle.piece.join_shared(evidence);
            joined.validate();
            let name = self.writer.index(log);
            lemma_whole_is_of_every_known_name(bundle.piece.value(), name, joined.value());
            assert(bundle.piece.value()->names.contains(name));
            if bundle.ended.contains_key(name) {
                self.own.tracked_borrow(log).agree(bundle.ended.tracked_borrow(name));
                assert(bundle.ended.index(name)@.contains_key(allocation));
                assert(bundle.ended.index(name)@.index(allocation) == own);
                assert(bundle.ended_present.index(name).contains_key(allocation));
                self.keep_ended_entry(
                    bundle.ended_present.tracked_borrow(name).tracked_borrow(allocation),
                    log,
                );
            } else {
                // A log of this memory writer would be its own log, which this one is not.
                assert(writer.beside(home).contains(name));
                self.own.tracked_borrow(log).agree(&writer.own);
                assert(false);
            }
        }
    }

    /// Keeps the persistent entry of each of the logs whose latest step went beside others through an attachment still attached.
    proof fn keep_ended_logs(
        tracked &mut self,
        tracked writer: &MemoryWriter,
        tracked ownership: &OwnershipShare,
        logs: Set<MemoryWriterIdentifier>,
    )
        requires
            old(self).is_kept(),
            writer.is_kept(),
            ownership.is_kept(),
            ownership.id() == old(self).id().ownership,
            has_exclusive_access_with(*writer, *ownership),
            writer.own@.contains_key(old(self).id()),
            forall|log: MemoryWriterIdentifier| #[trigger]
                logs.contains(log) ==> old(self).own.dom().contains(log) && log
                    != writer.own@.index(old(self).id()).identifier && old(self).own.index(
                    log,
                ).value().beside is Some && old(self).attachments@.index(
                    old(self).own.index(log).value().beside->Some_0,
                ),
        ensures
            *final(self) == (AllocationLogs { ended_logs: final(self).ended_logs, ..*old(self) }),
            final(self).is_kept(),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(self).ended_logs.contains_key(other) ==> final(self).ended_logs.contains_key(
                    other,
                ) && final(self).ended_logs.index(other) == old(self).ended_logs.index(other),
            forall|log: MemoryWriterIdentifier| #[trigger]
                logs.contains(log) ==> final(self).ended_logs.contains_key(log),
        decreases logs.len(),
    {
        if logs.len() == 0 {
            logs.lemma_len0_is_empty();
        } else {
            let log = logs.choose();
            assert(logs.contains(log));
            self.keep_ended_log(writer, ownership, log);
            let ghost middle = *self;
            self.keep_ended_logs(writer, ownership, logs.remove(log));
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                logs.contains(other) implies self.ended_logs.contains_key(other) by {
                if other == log {
                    assert(middle.ended_logs.contains_key(other));
                } else {
                    assert(logs.remove(log).contains(other));
                }
            }
        }
    }

    /// Observes a checkpoint made with exclusive access, which ends every other log and gives the memory writer's own log the whole write access.
    pub(crate) proof fn observe_exclusive_checkpoint(
        tracked &mut self,
        tracked writer: &mut MemoryWriter,
        tracked ownership: &OwnershipShare,
    )
        requires
            old(self).is_kept(),
            old(writer).is_kept(),
            ownership.is_kept(),
            ownership.id() == old(self).id().ownership,
            is_ended_in(*ownership, old(self).id()),
            has_exclusive_access_with(*old(writer), *ownership),
            old(writer).own@.contains_key(old(self).id()),
            old(self).core.open_logs().contains(old(writer).own@.index(old(self).id()).identifier),
        ensures
            final(self).is_kept(),
            final(writer).is_kept(),
            final(self).id() == old(self).id(),
            final(self).core.data == old(self).core.data,
            final(self).attachments == old(self).attachments,
            final(self).anchor == old(self).anchor,
            final(self).non_coherent == old(self).non_coherent,
            final(self).root == old(self).root,
            final(self).first_attachment == old(self).first_attachment,
            adds_only_checkpoints_to_logs(old(self).core.logs(), final(self).core.logs()),
            adds_no_write(old(self).core.logs(), final(self).core.logs()),
            forall|other: MemoryWriterIdentifier| #[trigger]
                final(self).core.logs().contains_key(other) ==> old(self).core.logs().contains_key(
                    other,
                ) || !final(self).own.dom().contains(other),
            old(self).core.exclusive == Some(old(writer).own@.index(old(self).id()).identifier)
                && !old(self).core.stale ==> final(self).core.logs() == old(self).core.logs()
                && final(writer).own@.index(old(self).id()).events == old(self).core.logs().index(
                old(writer).own@.index(old(self).id()).identifier,
            )@,
            final(writer).own@.contains_key(old(self).id()),
            final(writer).own@ == old(writer).own@.insert(
                old(self).id(),
                final(writer).own@.index(old(self).id()),
            ),
            final(writer).own@.index(old(self).id()).identifier == old(writer).own@.index(
                old(self).id(),
            ).identifier,
            final(writer).own@.index(old(self).id()).events == final(self).core.logs().index(
                old(writer).own@.index(old(self).id()).identifier,
            )@,
            final(writer).own@.index(old(self).id()).exclusive is Some,
            final(writer).own@.index(old(self).id()).beside is None,
            final(writer).own@.index(old(self).id()).home == old(writer).own@.index(
                old(self).id(),
            ).home,
            adds_only_checkpoints(
                old(writer).own@.index(old(self).id()).events,
                final(writer).own@.index(old(self).id()).events,
            ),
            is_undisturbed(*old(writer), *ownership, old(self).id()) ==> final(writer).own@ == old(
                writer,
            ).own@ && final(writer).known == old(writer).known,
            ownership.ended().subset_of(
                final(writer).destroyed_at_exclusive_checkpoint(old(self).id()),
            ),
            final(self).core.open_logs() == set![old(writer).own@.index(old(self).id()).identifier],
            final(self).core.exclusive == Some(old(writer).own@.index(old(self).id()).identifier),
            !final(self).core.stale,
            final(writer).own.id() == old(writer).own.id(),
            final(writer).number == old(writer).number,
            final(writer).home == old(writer).home,
            final(writer).bundles == old(writer).bundles,
            final(writer).destroyed_attachments == old(writer).destroyed_attachments,
            final(writer).checkpointed == old(writer).checkpointed.insert(old(self).id()),
            final(writer).known == old(writer).known,
            adds_counted_checkpoints(
                old(self).core.logs(),
                final(self).core.logs(),
                set![old(writer).own@.index(old(self).id()).identifier],
                old(writer).own@.index(old(self).id()).identifier,
                Map::empty(),
            ),
    {
        // When its last step was made with exclusive access and nothing ended into it since, nothing changes.
        let allocation = self.id();
        let log = writer.own@.index(allocation).identifier;
        let ghost at_first = self.core.logs();
        lemma_counted_checkpoints_none(at_first, at_first, set![log], log, Map::empty());
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            at_first.contains_key(other) implies adds_only_checkpoints(
            at_first.index(other)@,
            at_first.index(other)@,
        ) by {
            assert(at_first.index(other)@.take(at_first.index(other)@.len() as int)
                =~= at_first.index(other)@);
        }
        self.lemma_own_log(writer);
        assert(old(self).tokens_hold(log));
        if is_undisturbed(*writer, *ownership, allocation) {
            self.lemma_undisturbed(writer, ownership);
            assert(writer.is_checkpointed_with(allocation));
            assert(self.beside_holds(log));
            let events = writer.own@.index(allocation).events;
            assert(events.take(events.len() as int) =~= events);
            assert(writer.own@ =~= writer.own@.insert(allocation, writer.own@.index(allocation)));
            assert(writer.checkpointed =~= writer.checkpointed.insert(allocation));
            assert(self.core.open_logs() == set![log]);
        } else {
            // Every other log whose memory writer's latest step was beside others, through an attachment still attached, is of a memory writer that ended.
            let ghost affected = self.own.dom().filter(
                |other: MemoryWriterIdentifier|
                    other != log && self.own.index(other).value().beside is Some
                        && self.attachments@.index(self.own.index(other).value().beside->Some_0),
            );
            self.keep_ended_logs(writer, ownership, affected);
            if !(self.core.exclusive == Some(log) && !self.core.stale) {
                // A stale exclusive log loses exclusive access as of its latest checkpoint before every other log is sealed.
                self.core.primitive.logs.lemma_is_consistent();
                let ghost participant = if self.core.exclusive is Some {
                    Some(self.core.primitive.logs.next_writer())
                } else {
                    None
                };
                let first = begin_of_log(
                    first_participant_counts(at_first, self.core.exclusive, self.core.stale),
                    self.core.data.policy_epoch,
                );
                if self.core.exclusive is Some {
                    assert(self.core.open_logs() == set![self.core.exclusive->Some_0]);
                    self.core.begin_participant();
                    assert(self.core.logs() == appended(at_first, participant->Some_0, first)) by {
                        assert(seq![first] =~= Seq::<WriterEvent>::empty().push(first));
                    }
                }
                let ghost begun = self.core.logs();
                self.core.primitive.logs.lemma_is_consistent();
                assert(self.core.participant != Some(log)) by {
                    if self.core.participant == Some(log) {
                        assert(at_first.contains_key(log));
                    }
                }
                // The memory writer learns no sealed log here: knowledge comes only from an ended membership's token.
                let tracked mut unused = self.core.primitive.logs.no_known_logs();
                self.core.seal_other_logs(log, &mut unused, &mut self.sealed);
                let ghost middle = self.core.logs();
                self.core.primitive.logs.lemma_is_consistent();
                let event = after_every_event(middle, self.core.data.policy_epoch);
                self.core.begin_exclusive(log);
                lemma_adds_only_checkpoints_to_logs_twice(begun, middle, self.core.logs());
                lemma_adds_only_checkpoints_to_logs_twice(at_first, begun, self.core.logs());
                assert(self.core.logs() == appended(middle, log, event));
                assert(self.core.open_logs().contains(log));
                lemma_exclusive_checkpoint_counted(
                    at_first,
                    begun,
                    middle,
                    self.core.logs(),
                    log,
                    participant,
                    first,
                    event,
                );
            } else {
                assert(self.core.open_logs() == set![log]);
            }
            let seen = ExclusiveStep {
                logs: self.core.logs().dom(),
                destroyed_attachments_seen: self.attachments@.dom().filter(
                    |attachment: AttachmentName| !self.attachments@.index(attachment),
                ),
                begun: self.begun,
            };
            // Every attachment that ended into the ownership in hand ended before this step, so the step saw it.
            if exists|attachment: AttachmentName|
                ownership.ended().contains(attachment) && !seen.destroyed_attachments_seen.contains(
                    attachment,
                ) {
                let attachment = choose|attachment: AttachmentName|
                    ownership.ended().contains(attachment)
                        && !seen.destroyed_attachments_seen.contains(attachment);
                ownership.ended.tracked_borrow(attachment).ended.agree(&self.attachments);
                assert(false);
            }
            self.record_own_log(writer, Some(seen), None);
            writer.checkpointed = writer.checkpointed.insert(allocation);
            let events = self.core.logs().index(log)@;
            lemma_adds_only_checkpoints_twice(
                old(writer).own@.index(allocation).events,
                at_first.index(log)@,
                events,
            );
            assert(events.take(events.len() as int) =~= events);
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                self.core.logs().contains_key(other) implies old(self).core.logs().contains_key(
                other,
            ) || !self.own.dom().contains(other) by {
                if self.own.dom().contains(other) {
                    assert(old(self).own.dom().contains(other));
                    assert(old(self).tokens_hold(other));
                }
            }
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                old(self).own.dom().contains(other) && other != log && old(
                    self,
                ).core.open_logs().contains(other) && old(self).core.exclusive != Some(other)
                    && old(self).own.index(other).value().beside is Some && old(
                    self,
                ).attachments@.index(
                    old(self).own.index(other).value().beside->Some_0,
                ) implies self.ended_logs.contains_key(other) by {
                assert(affected.contains(other));
            }
            assert(self.is_step_of(*old(self), log));
            self.lemma_step_keeps_others(*old(self), log);
            assert(self.tokens_hold(log));
            assert(self.record_holds(log)) by {
                assert forall|other: MemoryWriterIdentifier|
                    seen.logs.contains(other) && #[trigger] self.own.dom().contains(
                        other,
                    ) implies self.begun_at.index(other) < seen.begun by {
                    if other != log {
                        assert(self.tokens_hold(other));
                    }
                }
                assert forall|other: MemoryWriterIdentifier| #[trigger]
                    self.own.dom().contains(other) && self.begun_at.index(other)
                        >= seen.begun implies !seen.destroyed_attachments_seen.contains(
                    self.begin_attachment.index(other),
                ) by {
                    if other != log {
                        assert(self.tokens_hold(other));
                    }
                }
            }
            assert(self.beside_holds(log));
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                self.own.dom().contains(other) implies self.tokens_hold(other) && self.record_holds(
                other,
            ) && self.beside_holds(other) by {}
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                self.core.open_logs().contains(other) implies self.own.dom().contains(other) by {}
            assert(writer.present.dom() =~= writer.own@.dom());
            // Everything that ended into the memory writer is covered by what this step saw.
            if exists|address_space: Loc, name: WriterName|
                writer.bundles.contains_key(address_space) && writer.bundles.index(
                    address_space,
                ).ended.contains_key(name) && writer.bundles.index(address_space).ended.index(
                    name,
                )@.contains_key(allocation) && !seen.logs.contains(
                    writer.bundles.index(address_space).ended.index(name)@.index(
                        allocation,
                    ).identifier,
                ) {
                let (address_space, name) = choose|address_space: Loc, name: WriterName|
                    writer.bundles.contains_key(address_space) && writer.bundles.index(
                        address_space,
                    ).ended.contains_key(name) && writer.bundles.index(address_space).ended.index(
                        name,
                    )@.contains_key(allocation) && !seen.logs.contains(
                        writer.bundles.index(address_space).ended.index(name)@.index(
                            allocation,
                        ).identifier,
                    );
                let tracked bundle = writer.bundles.tracked_borrow(address_space);
                assert(bundle.is_bundle_with(writer.beside(address_space)));
                assert(bundle.ended_present.index(name).contains_key(allocation));
                bundle.ended_present.tracked_borrow(name).tracked_borrow(allocation).agree(
                    &self.present,
                );
                let ended = bundle.ended.index(name)@.index(allocation).identifier;
                assert(self.own.dom().contains(ended));
                assert(self.tokens_hold(ended));
                assert(false);
            }
            if exists|attachment: AttachmentName|
                writer.destroyed_attachments.contains_key(attachment) && attachment.tag.allocation
                    == allocation && !seen.destroyed_attachments_seen.contains(attachment) {
                let attachment = choose|attachment: AttachmentName|
                    writer.destroyed_attachments.contains_key(attachment)
                        && attachment.tag.allocation == allocation
                        && !seen.destroyed_attachments_seen.contains(attachment);
                writer.destroyed_attachments.tracked_borrow(attachment).ended.agree(
                    &self.attachments,
                );
                assert(false);
            }
            assert(writer.is_checkpointed_with(allocation));
            assert forall|other: AllocationLogsIdentifier| #[trigger]
                writer.checkpointed.contains(other) implies writer.is_checkpointed_with(other) by {
                if other != allocation {
                    assert(old(writer).is_checkpointed_with(other));
                }
            }
        }
    }
}

/// The identifier of the attachment with the name.
pub(crate) open spec fn identifier_of(name: AttachmentName) -> AllocationAttachment {
    AllocationAttachment {
        allocation: name.tag.identifier,
        address_space: AddressSpaceLoc(name.tag.address_space),
        coherence: name.tag.coherence,
        identity: AttachmentLoc(name.tag.identity),
    }
}

/// The write of the value to the position by the memory writer, through the attachment's bytes, under the policy as it is.
pub(crate) open spec fn write_through(
    data: PolicyData,
    attachment: AttachmentName,
    memory_writer: MemoryWriterLoc,
    position: nat,
    value: u8,
) -> ByteValue {
    ByteValue {
        policy_epoch: data.policy_epoch,
        position,
        value,
        attachment: identifier_of(attachment),
        memory_writer,
    }
}

/// Whether the later memory writer has the membership fractions, the ended memory writers and the ended attachments of the earlier one.
pub(crate) open spec fn keeps_evidence(after: MemoryWriter, before: MemoryWriter) -> bool {
    &&& after.address_space() == before.address_space()
    &&& after.relevant_turns() == before.relevant_turns()
    &&& forall|address_space: Loc| #[trigger]
        after.membership_fraction(address_space) == before.membership_fraction(address_space)
    &&& forall|attachment: AttachmentName| #[trigger]
        after.has_joined_destroyed(attachment) == before.has_joined_destroyed(attachment)
}

/// Whether the later memory writer has the membership fractions, the destroyed attachments, the logs and the knowledge of the earlier one.
pub(crate) open spec fn keeps_membership_and_logs(
    after: MemoryWriter,
    before: MemoryWriter,
) -> bool {
    &&& forall|address_space: Loc| #[trigger]
        after.membership_fraction(address_space) == before.membership_fraction(address_space)
    &&& forall|attachment: AttachmentName| #[trigger]
        after.has_joined_destroyed(attachment) == before.has_joined_destroyed(attachment)
    &&& forall|allocation: AllocationLogsIdentifier|
        #![trigger after.has_log(allocation)]
        #![trigger after.log(allocation)]
        #![trigger after.log_identifier(allocation)]
        #![trigger after.is_checkpointed_in(allocation)]
        #![trigger after.known_sealed_logs(allocation)]
        #![trigger after.destroyed_at_exclusive_checkpoint(allocation)]
        #![trigger after.beside_attachment(allocation)]
        after.has_log(allocation) == before.has_log(allocation) && after.log(allocation)
            == before.log(allocation) && after.log_identifier(allocation) == before.log_identifier(
            allocation,
        ) && after.is_checkpointed_in(allocation) == before.is_checkpointed_in(allocation)
            && after.known_sealed_logs(allocation) == before.known_sealed_logs(allocation)
            && after.destroyed_at_exclusive_checkpoint(allocation)
            == before.destroyed_at_exclusive_checkpoint(allocation) && after.beside_attachment(
            allocation,
        ) == before.beside_attachment(allocation)
}

/// Whether the later memory writer has, in every other allocation, the log and the knowledge of the earlier one.
pub(crate) open spec fn keeps_other_logs(
    after: MemoryWriter,
    before: MemoryWriter,
    allocation: AllocationLogsIdentifier,
) -> bool {
    forall|other: AllocationLogsIdentifier|
        #![trigger after.has_log(other)]
        #![trigger after.log(other)]
        #![trigger after.log_identifier(other)]
        #![trigger after.is_checkpointed_in(other)]
        #![trigger after.known_sealed_logs(other)]
        #![trigger after.destroyed_at_exclusive_checkpoint(other)]
        #![trigger after.beside_attachment(other)]
        other != allocation ==> after.has_log(other) == before.has_log(other) && after.log(other)
            == before.log(other) && after.log_identifier(other) == before.log_identifier(other)
            && after.is_checkpointed_in(other) == before.is_checkpointed_in(other)
            && after.known_sealed_logs(other) == before.known_sealed_logs(other)
            && after.destroyed_at_exclusive_checkpoint(other)
            == before.destroyed_at_exclusive_checkpoint(other) && after.beside_attachment(other)
            == before.beside_attachment(other)
}

/// Whether the later memory writer's log in the allocation is the earlier one after one step, with any checkpoints before the step's own event.
pub(crate) open spec fn has_stepped_to(
    after: MemoryWriter,
    before: MemoryWriter,
    allocation: AllocationLogsIdentifier,
    exclusive: bool,
    ended: Set<AttachmentName>,
    events: Seq<WriterEvent>,
) -> bool {
    // The log begins if there was none, and no checkpoint comes when the writer had exclusive access, has it, and nothing ended into it between.
    let same_log = before.has_log(allocation) && after.log_identifier(allocation)
        == before.log_identifier(allocation);
    &&& after.has_log(allocation)
    &&& after.is_checkpointed_in(allocation) == exclusive
    &&& exclusive ==> ended.subset_of(after.destroyed_at_exclusive_checkpoint(allocation))
    &&& !(WriterEventLog(events)).is_sealed()
    &&& before.is_checkpointed_in(allocation) && exclusive && ended.subset_of(
        before.destroyed_at_exclusive_checkpoint(allocation),
    ) ==> same_log && events == before.log(allocation)@
    &&& same_log ==> adds_only_checkpoints(before.log(allocation)@, events)
    &&& !same_log ==> adds_only_checkpoints(Seq::empty(), events)
    &&& after.known_sealed_logs(allocation) == before.known_sealed_logs(allocation)
    &&& forall|other: MemoryWriterIdentifier| #[trigger]
        after.known_sealed_logs(allocation).contains_key(other) ==> count(
            WriterEventLog(events).counts(),
            other,
        ) == after.known_sealed_logs(allocation).index(other)@.len()
}

/// Shows that a memory writer whose own entry of its log in one allocation got one more event is otherwise as it was.
proof fn lemma_recorded_event(
    after: MemoryWriter,
    before: MemoryWriter,
    allocation: AllocationLogsIdentifier,
    event: WriterEvent,
    keep_exclusive: bool,
)
    requires
        before.own@.contains_key(allocation),
        after.own@ == before.own@.insert(
            allocation,
            OwnLog {
                identifier: before.own@.index(allocation).identifier,
                events: before.own@.index(allocation).events.push(event),
                exclusive: if keep_exclusive {
                    before.own@.index(allocation).exclusive
                } else {
                    None
                },
                beside: before.own@.index(allocation).beside,
                home: before.own@.index(allocation).home,
            },
        ),
        after.home == before.home,
        after.bundles == before.bundles,
        after.destroyed_attachments == before.destroyed_attachments,
        after.known == before.known,
        after.checkpointed == before.checkpointed,
    ensures
        keeps_evidence(after, before),
        keeps_other_logs(after, before, allocation),
        after.has_log(allocation),
        after.log_identifier(allocation) == before.log_identifier(allocation),
        after.log(allocation)@ == before.log(allocation)@.push(event),
        after.is_checkpointed_in(allocation) == before.is_checkpointed_in(allocation),
        after.known_sealed_logs(allocation) == before.known_sealed_logs(allocation),
        after.beside_attachment(allocation) == before.beside_attachment(allocation),
        keep_exclusive ==> after.destroyed_at_exclusive_checkpoint(allocation)
            == before.destroyed_at_exclusive_checkpoint(allocation),
{
    assert forall|other: AllocationLogsIdentifier| other != allocation implies after.has_log(other)
        == before.has_log(other) && after.log(other) == before.log(other) && after.log_identifier(
        other,
    ) == before.log_identifier(other) && after.is_checkpointed_in(other)
        == before.is_checkpointed_in(other) && after.known_sealed_logs(other)
        == before.known_sealed_logs(other) && after.beside_attachment(other)
        == before.beside_attachment(other) by {}
}

impl AllocationLogs {
    /// The first half of an access step for a memory writer whose log, when it has one, is open.
    proof fn observe_checkpoint_open(
        tracked &mut self,
        tracked writer: &mut MemoryWriter,
        tracked attachment: &Attachment,
        tracked ownership: &OwnershipShare,
    )
        requires
            old(self).is_kept(),
            old(writer).is_kept(),
            attachment.is_kept(),
            ownership.is_kept(),
            attachment.allocation() == old(self).id(),
            ownership.id() == old(self).id().ownership,
            is_ended_in(*ownership, old(self).id()),
            old(writer).address_space() == attachment.address_space(),
            old(writer).own@.contains_key(old(self).id()) ==> old(self).core.open_logs().contains(
                old(writer).own@.index(old(self).id()).identifier,
            ),
        ensures
            final(writer).beside_attachment(old(self).id()) == if has_exclusive_access_with(
                *old(writer),
                *ownership,
            ) {
                None
            } else {
                Some(attachment.name())
            },
            !old(writer).own@.contains_key(old(self).id()) ==> !old(self).core.logs().contains_key(
                final(writer).own@.index(old(self).id()).identifier,
            ),
            old(writer).own@.contains_key(old(self).id()) ==> final(writer).own@.index(
                old(self).id(),
            ).identifier == old(writer).own@.index(old(self).id()).identifier,
            old(self).core.logs() == WriterEventLogs::empty() ==> forall|
                other: MemoryWriterIdentifier,
            |
                other != final(writer).log_identifier(old(self).id()) ==> #[trigger] count(
                    final(writer).log(old(self).id()).counts(),
                    other,
                ) == 0,
            final(self).is_kept(),
            final(writer).is_kept(),
            final(self).id() == old(self).id(),
            final(self).core.data == old(self).core.data,
            final(self).attachments == old(self).attachments,
            final(self).anchor == old(self).anchor,
            final(self).non_coherent == old(self).non_coherent,
            final(self).root == old(self).root,
            final(self).first_attachment == old(self).first_attachment,
            final(self).data() == old(self).data(),
            final(self).attachments_made() == old(self).attachments_made(),
            final(self).has_log_of(*final(writer)),
            has_stepped_to(
                *final(writer),
                *old(writer),
                old(self).id(),
                has_exclusive_access_with(*old(writer), *ownership),
                ownership.ended(),
                final(writer).log(old(self).id())@,
            ),
            adds_no_write(old(self).core.logs(), final(self).core.logs()),
            adds_only_checkpoints_to_logs(old(self).core.logs(), final(self).core.logs()),
            keeps_evidence(*final(writer), *old(writer)),
            keeps_other_logs(*final(writer), *old(writer), old(self).id()),
            has_stepped_to(
                *final(writer),
                *old(writer),
                old(self).id(),
                has_exclusive_access_with(*old(writer), *ownership),
                ownership.ended(),
                final(writer).own@.index(old(self).id()).events,
            ),
            final(writer).own@.contains_key(old(self).id()),
            final(self).core.open_logs().contains(
                final(writer).own@.index(old(self).id()).identifier,
            ),
            final(self).own.dom().contains(final(writer).own@.index(old(self).id()).identifier),
            final(self).own.index(final(writer).own@.index(old(self).id()).identifier).value()
                == final(writer).own@.index(old(self).id()),
            final(self).own.index(final(writer).own@.index(old(self).id()).identifier).id()
                == final(writer).own.id(),
            final(self).core.logs().index(final(writer).own@.index(old(self).id()).identifier)@
                == final(writer).own@.index(old(self).id()).events,
            adds_counted_checkpoints(
                old(self).core.logs(),
                final(self).core.logs(),
                if has_exclusive_access_with(*old(writer), *ownership) {
                    set![final(writer).own@.index(old(self).id()).identifier]
                } else {
                    Set::empty()
                },
                final(writer).own@.index(old(self).id()).identifier,
                final(writer).known_sealed_logs(old(self).id()),
            ),
    {
        let allocation = self.id();
        let exclusive = has_exclusive_access_with(*writer, *ownership);
        // What the memory writer knows is in the logs, so it knows nothing of an allocation with no log.
        if writer.known.contains_key(allocation) {
            self.core.primitive.logs.lemma_known_logs_agree(
                writer.known.tracked_borrow(allocation),
            );
        }
        if exclusive && is_undisturbed(*writer, *ownership, allocation) {
            self.lemma_undisturbed(writer, ownership);
        }
        if writer.own@.contains_key(allocation) {
            self.lemma_own_log(writer);
        }
        if !writer.own@.contains_key(allocation) {
            self.begin_own_log(writer, attachment, exclusive);
        }
        let ghost begun = *writer;
        let ghost begun_logs = self.core.logs();
        if old(writer).own@.contains_key(allocation) {
            lemma_adds_nothing(begun_logs);
        }
        assert(has_exclusive_access_with(*writer, *ownership) == exclusive);
        let ghost begun_log = writer.own@.index(allocation).identifier;
        let ghost exempt = if exclusive {
            set![begun_log]
        } else {
            Set::<MemoryWriterIdentifier>::empty()
        };
        if old(writer).own@.contains_key(allocation) {
            lemma_counted_checkpoints_none(begun_logs, begun_logs, exempt, begun_log, Map::empty());
        }
        let known = writer.known_sealed_logs(allocation);
        self.core.primitive.logs.lemma_is_consistent();
        if exclusive {
            self.observe_exclusive_checkpoint(writer, ownership);
        } else {
            self.observe_checkpoint_beside(writer, attachment);
        }
        lemma_counted_checkpoints_after_begin(
            old(self).core.logs(),
            begun_logs,
            self.core.logs(),
            exempt,
            if exclusive {
                exempt
            } else {
                Set::empty()
            },
            begun_log,
            known,
            if exclusive {
                Map::empty()
            } else {
                known
            },
        );
        lemma_adds_only_checkpoints_to_logs_twice(
            old(self).core.logs(),
            begun_logs,
            self.core.logs(),
        );
        self.lemma_own_log(writer);
        let events = writer.own@.index(allocation).events;
        let log = writer.own@.index(allocation).identifier;
        assert(self.tokens_hold(log));
        assert(self.core.logs().index(log) == WriterEventLog(events));
        lemma_last_checkpoint(events, WriterEvent::Seal);
        let same_log = old(writer).own@.contains_key(allocation) && log == old(writer).own@.index(
            allocation,
        ).identifier;
        if old(writer).own@.contains_key(allocation) {
            // The memory writer had a log, and it was open: the log is the same one.
            assert(begun.own@ == old(writer).own@);
            assert(same_log);
            assert(adds_only_checkpoints(old(writer).own@.index(allocation).events, events));
            if old(writer).checkpointed.contains(allocation) && exclusive
                && ownership.ended().subset_of(
                old(writer).destroyed_at_exclusive_checkpoint(allocation),
            ) {
                assert(begun.checkpointed.contains(allocation));
                assert(is_undisturbed(begun, *ownership, allocation));
                assert(events == old(writer).own@.index(allocation).events);
            }
        } else {
            // The log began in this step: it has only checkpoints.
            assert(!same_log);
            let first = begun.own@.index(allocation).events;
            assert(adds_only_checkpoints(Seq::<WriterEvent>::empty(), first)) by {
                assert(first.take(0) =~= Seq::<WriterEvent>::empty());
            }
            lemma_adds_only_checkpoints_twice(Seq::<WriterEvent>::empty(), first, events);
            if old(self).core.logs() == WriterEventLogs::empty() {
                assert(old(writer).known_sealed_logs(allocation) =~= WriterEventLogs::empty());
                if exclusive {
                    assert(events == first);
                }
                assert(begun_logs.index(log)@ == first);
            }
        }
        assert(writer.is_checkpointed_in(allocation) == exclusive);
        // The memory writer's knowledge is as it was, and its latest checkpoint counts each sealed log it knows in full.
        let known = writer.known_sealed_logs(allocation);
        assert(begun.known_sealed_logs(allocation) == old(writer).known_sealed_logs(allocation));
        assert(known == old(writer).known_sealed_logs(allocation));
        if exclusive {
            if writer.known.contains_key(allocation) {
                self.core.primitive.logs.lemma_known_logs_agree(
                    writer.known.tracked_borrow(allocation),
                );
            }
            writer.lemma_knows_only_sealed_logs(allocation);
            assert(!self.core.logs().index(log).is_sealed());
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                known.contains_key(other) implies count(WriterEventLog(events).counts(), other)
                == known.index(other)@.len() by {
                assert(self.core.logs().contains_key(other));
                assert(self.core.logs().index(other) == known.index(other));
                assert(other != log);
            }
        }
        assert(keeps_other_logs(*writer, *old(writer), allocation)) by {
            assert forall|other: AllocationLogsIdentifier|
                other != allocation implies writer.has_log(other) == old(writer).has_log(other)
                && writer.log(other) == old(writer).log(other) && writer.log_identifier(other)
                == old(writer).log_identifier(other) && writer.is_checkpointed_in(other) == old(
                writer,
            ).is_checkpointed_in(other) && writer.known_sealed_logs(other) == old(
                writer,
            ).known_sealed_logs(other) && writer.beside_attachment(other) == old(
                writer,
            ).beside_attachment(other) by {
                assert(begun.own@.contains_key(other) == old(writer).own@.contains_key(other));
                assert(begun.known_sealed_logs(other) == old(writer).known_sealed_logs(other));
            }
        }
        assert(writer.beside_attachment(allocation) == if exclusive {
            None
        } else {
            Some(attachment.name())
        });
    }

    /// The first half of an access step: the memory writer's log begins if it has none, with exclusive access or beside others as its evidence says.
    pub(crate) proof fn observe_checkpoint(
        tracked &mut self,
        tracked writer: &mut MemoryWriter,
        tracked attachment: &Attachment,
        tracked ownership: &OwnershipShare,
    )
        requires
            old(self).is_kept(),
            old(writer).is_kept(),
            attachment.is_kept(),
            ownership.is_kept(),
            attachment.allocation() == old(self).id(),
            ownership.id() == old(self).id().ownership,
            is_ended_in(*ownership, old(self).id()),
            old(writer).address_space() == attachment.address_space(),
        ensures
            final(self).is_kept(),
            final(writer).is_kept(),
            final(self).id() == old(self).id(),
            final(self).core.data == old(self).core.data,
            final(self).attachments == old(self).attachments,
            final(self).anchor == old(self).anchor,
            final(self).non_coherent == old(self).non_coherent,
            final(self).root == old(self).root,
            final(self).first_attachment == old(self).first_attachment,
            final(self).data() == old(self).data(),
            final(self).attachments_made() == old(self).attachments_made(),
            old(self).core.logs() == WriterEventLogs::empty() ==> forall|
                other: MemoryWriterIdentifier,
            |
                other != final(writer).log_identifier(old(self).id()) ==> #[trigger] count(
                    final(writer).log(old(self).id()).counts(),
                    other,
                ) == 0,
            final(self).has_log_of(*final(writer)),
            has_stepped_to(
                *final(writer),
                *old(writer),
                old(self).id(),
                has_exclusive_access_with(*old(writer), *ownership),
                ownership.ended(),
                final(writer).log(old(self).id())@,
            ),
            old(self).core.logs().contains_key(final(writer).log_identifier(old(self).id()))
                ==> old(writer).has_log(old(self).id()) && old(writer).log_identifier(
                old(self).id(),
            ) == final(writer).log_identifier(old(self).id()),
            adds_no_write(old(self).core.logs(), final(self).core.logs()),
            adds_only_checkpoints_to_logs(old(self).core.logs(), final(self).core.logs()),
            adds_counted_checkpoints(
                old(self).core.logs(),
                final(self).core.logs(),
                if has_exclusive_access_with(*old(writer), *ownership) {
                    set![final(writer).log_identifier(old(self).id())]
                } else {
                    Set::empty()
                },
                final(writer).log_identifier(old(self).id()),
                final(writer).known_sealed_logs(old(self).id()),
            ),
            logs_extend(final(self).core.logs(), final(writer).known_sealed_logs(old(self).id())),
            keeps_evidence(*final(writer), *old(writer)),
            keeps_other_logs(*final(writer), *old(writer), old(self).id()),
            has_stepped_to(
                *final(writer),
                *old(writer),
                old(self).id(),
                has_exclusive_access_with(*old(writer), *ownership),
                ownership.ended(),
                final(writer).own@.index(old(self).id()).events,
            ),
            final(writer).own@.contains_key(old(self).id()),
            final(self).core.open_logs().contains(
                final(writer).own@.index(old(self).id()).identifier,
            ),
            final(self).own.dom().contains(final(writer).own@.index(old(self).id()).identifier),
            final(self).own.index(final(writer).own@.index(old(self).id()).identifier).value()
                == final(writer).own@.index(old(self).id()),
            final(self).own.index(final(writer).own@.index(old(self).id()).identifier).id()
                == final(writer).own.id(),
            final(self).core.logs().index(final(writer).own@.index(old(self).id()).identifier)@
                == final(writer).own@.index(old(self).id()).events,
            final(writer).beside_attachment(old(self).id()) == if has_exclusive_access_with(
                *old(writer),
                *ownership,
            ) {
                None
            } else {
                Some(attachment.name())
            },
    {
        let allocation = self.id();
        let exclusive = has_exclusive_access_with(*writer, *ownership);
        if exclusive && is_undisturbed(*writer, *ownership, allocation) {
            self.lemma_undisturbed(writer, ownership);
        }
        if writer.own@.contains_key(allocation) {
            self.lemma_own_log(writer);
            assert(self.core.logs().contains_key(writer.own@.index(allocation).identifier));
            if !self.core.open_logs().contains(writer.own@.index(allocation).identifier) {
                self.drop_sealed_log(writer);
            }
        }
        let ghost dropped = *writer;
        let ghost dropped_logs = self.core.logs();
        assert(dropped_logs == old(self).core.logs());
        self.observe_checkpoint_open(writer, attachment, ownership);
        if writer.known.contains_key(allocation) {
            self.core.primitive.logs.lemma_known_logs_agree(
                writer.known.tracked_borrow(allocation),
            );
        }
        let log = writer.own@.index(allocation).identifier;
        if dropped.own@.contains_key(allocation) {
            assert(dropped == *old(writer));
        } else {
            // The log began in this step, and no log before had its identifier.
            assert(!dropped_logs.contains_key(log));
            if old(writer).own@.contains_key(allocation) {
                assert(old(self).own.dom().contains(old(writer).own@.index(allocation).identifier));
                assert(old(self).tokens_hold(old(writer).own@.index(allocation).identifier));
                assert(!(old(writer).checkpointed.contains(allocation) && exclusive
                    && ownership.ended().subset_of(
                    old(writer).destroyed_at_exclusive_checkpoint(allocation),
                )));
            }
            assert(keeps_evidence(*writer, *old(writer)));
            assert(keeps_other_logs(*writer, *old(writer), allocation)) by {
                assert forall|other: AllocationLogsIdentifier|
                    other != allocation implies writer.has_log(other) == old(writer).has_log(other)
                    && writer.log(other) == old(writer).log(other) && writer.log_identifier(other)
                    == old(writer).log_identifier(other) && writer.is_checkpointed_in(other) == old(
                    writer,
                ).is_checkpointed_in(other) && writer.known_sealed_logs(other) == old(
                    writer,
                ).known_sealed_logs(other) && writer.destroyed_at_exclusive_checkpoint(other)
                    == old(writer).destroyed_at_exclusive_checkpoint(other)
                    && writer.beside_attachment(other) == old(writer).beside_attachment(other) by {
                    assert(dropped.own@.contains_key(other) == old(writer).own@.contains_key(
                        other,
                    ));
                    assert(dropped.known_sealed_logs(other) == old(writer).known_sealed_logs(
                        other,
                    ));
                }
            }
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                old(writer).known_sealed_logs(allocation).contains_key(
                    other,
                ) implies writer.known_sealed_logs(allocation).contains_key(other) by {
                assert(dropped.known_sealed_logs(allocation) == old(writer).known_sealed_logs(
                    allocation,
                ));
            }
        }
    }

    /// The second half of an access step: the event that the step added to the memory writer's log is put into the memory writer's own entry of it.
    proof fn record_access(
        tracked &mut self,
        tracked writer: &mut MemoryWriter,
        before: Self,
        event: WriterEvent,
        keep_exclusive: bool,
    )
        requires
            before.is_kept(),
            !keep_exclusive ==> !old(writer).checkpointed.contains(before.id()),
            keep_exclusive && old(writer).own@.index(before.id()).exclusive is Some ==> old(
                self,
            ).core.exclusive == Some(old(writer).own@.index(before.id()).identifier) && !old(
                self,
            ).core.stale,
            old(writer).is_kept(),
            old(writer).own@.contains_key(before.id()),
            before.own.dom().contains(old(writer).own@.index(before.id()).identifier),
            before.own.index(old(writer).own@.index(before.id()).identifier).value() == old(
                writer,
            ).own@.index(before.id()),
            before.own.index(old(writer).own@.index(before.id()).identifier).id() == old(
                writer,
            ).own.id(),
            before.core.logs().index(old(writer).own@.index(before.id()).identifier)@ == old(
                writer,
            ).own@.index(before.id()).events,
            before.core.open_logs().contains(old(writer).own@.index(before.id()).identifier),
            event is Write || event is Read,
            old(self).core.is_well_formed(),
            old(self).core.logs() == with_logged_event(
                before.core.logs(),
                old(writer).own@.index(before.id()).identifier,
                event,
            ),
            old(self).core.open_logs() == before.core.open_logs(),
            old(self).core.participant == before.core.participant,
            old(self).core.exclusive == before.core.exclusive,
            old(self).core.data == before.core.data,
            old(self).core.primitive.logs.id() == before.core.primitive.logs.id(),
            old(self).present == before.present,
            old(self).own == before.own,
            old(self).writer_evidence == before.writer_evidence,
            old(self).writer == before.writer,
            old(self).begin_attachment == before.begin_attachment,
            old(self).begun_at == before.begun_at,
            old(self).begun == before.begun,
            old(self).attachments == before.attachments,
            old(self).next_attachment == before.next_attachment,
            old(self).anchor == before.anchor,
            old(self).root == before.root,
            old(self).first_attachment == before.first_attachment,
            old(self).sealed == before.sealed,
            old(self).ended_logs == before.ended_logs,
            match old(self).non_coherent {
                Some(attachment) => old(self).attachments@.contains_key(attachment)
                    && attachment.tag.coherence is NonCoherent,
                None => has_only_coherent_writes(old(self).core.logs()),
            },
        ensures
            final(self).is_kept(),
            final(writer).is_kept(),
            final(self).id() == before.id(),
            final(self).core == old(self).core,
            final(self).attachments == old(self).attachments,
            final(self).anchor == old(self).anchor,
            final(self).non_coherent == old(self).non_coherent,
            final(self).root == old(self).root,
            final(self).first_attachment == old(self).first_attachment,
            final(self).sealed == old(self).sealed,
            final(writer).own@ == old(writer).own@.insert(
                before.id(),
                OwnLog {
                    identifier: old(writer).own@.index(before.id()).identifier,
                    events: old(writer).own@.index(before.id()).events.push(event),
                    exclusive: if keep_exclusive {
                        old(writer).own@.index(before.id()).exclusive
                    } else {
                        None
                    },
                    beside: old(writer).own@.index(before.id()).beside,
                    home: old(writer).own@.index(before.id()).home,
                },
            ),
            final(writer).own.id() == old(writer).own.id(),
            final(writer).number == old(writer).number,
            final(writer).home == old(writer).home,
            final(writer).bundles == old(writer).bundles,
            final(writer).destroyed_attachments == old(writer).destroyed_attachments,
            final(writer).known == old(writer).known,
            final(writer).checkpointed == old(writer).checkpointed,
    {
        let allocation = before.id();
        let log = writer.own@.index(allocation).identifier;
        let exclusive = if keep_exclusive {
            writer.own@.index(allocation).exclusive
        } else {
            None
        };
        let events = writer.own@.index(allocation).events;
        assert(before.tokens_hold(log) && before.record_holds(log) && before.beside_holds(log));
        assert(self.id() == before.id());
        self.record_own_log(writer, exclusive, writer.own@.index(allocation).beside);
        let longer = events.push(event);
        assert(self.core.logs().index(log)@ == longer);
        assert(longer.take(longer.len() as int) =~= longer);
        lemma_last_checkpoint(events, event);
        assert(others_add_only_checkpoints(before.core.logs(), self.core.logs(), log)) by {
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                before.core.logs().contains_key(other) implies self.core.logs().contains_key(other)
                && before.core.logs().index(other)@.len() <= self.core.logs().index(other)@.len()
                && (other != log ==> adds_only_checkpoints(
                before.core.logs().index(other)@,
                self.core.logs().index(other)@,
            )) by {
                let same = before.core.logs().index(other)@;
                assert(same.take(same.len() as int) =~= same);
            }
        }
        assert(self.is_step_of(before, log));
        self.lemma_step_keeps_others(before, log);
        assert(self.tokens_hold(log));
        assert(self.record_holds(log));
        assert(self.beside_holds(log));
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(other) implies self.tokens_hold(other) && self.record_holds(
            other,
        ) && self.beside_holds(other) by {}
        assert(writer.present.dom() =~= writer.own@.dom());
        assert forall|other: AllocationLogsIdentifier| #[trigger]
            writer.checkpointed.contains(other) implies writer.is_checkpointed_with(other) by {
            assert(old(writer).is_checkpointed_with(other));
        }
    }

    /// Every writer's log in the allocation, open or sealed, as it is right now.
    pub(crate) open spec fn logs(&self) -> WriterEventLogs {
        self.core.logs()
    }

    /// Whether the logs have the memory writer's own log exactly as the memory writer has it, and it is open.
    pub(crate) open spec fn has_log_of(&self, writer: MemoryWriter) -> bool {
        &&& writer.has_log(self.id())
        &&& self.logs().contains_key(writer.log_identifier(self.id()))
        &&& self.logs().index(writer.log_identifier(self.id())) == writer.log(self.id())
        &&& !writer.log(self.id()).is_sealed()
    }

    /// Logs a write through the attachment's bytes by a memory writer that just checkpointed, in one step with the store, and keeps the policy.
    pub(crate) proof fn write_after_checkpoint(
        tracked &mut self,
        tracked writer: &mut MemoryWriter,
        tracked attachment: &Attachment,
        tracked ownership: &OwnershipShare,
        position: nat,
        value: u8,
        memory_writer: MemoryWriterLoc,
    )
        requires
            old(self).is_kept(),
            old(writer).is_kept(),
            attachment.is_kept(),
            ownership.is_kept(),
            attachment.allocation() == old(self).id(),
            ownership.id() == old(self).id().ownership,
            old(self).has_log_of(*old(writer)),
            old(writer).is_checkpointed_in(old(self).id()) == has_exclusive_access_with(
                *old(writer),
                *ownership,
            ),
            (ownership.data().policy.allows)(
                write_through(ownership.data(), attachment.name(), memory_writer, position, value),
            ),
        ensures
            final(self).is_kept(),
            final(writer).is_kept(),
            final(self).id() == old(self).id(),
            final(self).data() == old(self).data(),
            final(self).attachments_made() == old(self).attachments_made(),
            final(self).logs() == with_logged_event(
                old(self).logs(),
                old(writer).log_identifier(old(self).id()),
                WriterEvent::Write(
                    write_through(
                        ownership.data(),
                        attachment.name(),
                        memory_writer,
                        position,
                        value,
                    ),
                ),
            ),
            keeps_evidence(*final(writer), *old(writer)),
            keeps_other_logs(*final(writer), *old(writer), old(self).id()),
            final(writer).has_log(old(self).id()),
            final(writer).log_identifier(old(self).id()) == old(writer).log_identifier(
                old(self).id(),
            ),
            final(writer).log(old(self).id())@ == old(writer).log(old(self).id())@.push(
                WriterEvent::Write(
                    write_through(
                        ownership.data(),
                        attachment.name(),
                        memory_writer,
                        position,
                        value,
                    ),
                ),
            ),
            final(writer).is_checkpointed_in(old(self).id()) == old(writer).is_checkpointed_in(
                old(self).id(),
            ),
            final(writer).known_sealed_logs(old(self).id()) == old(writer).known_sealed_logs(
                old(self).id(),
            ),
            final(writer).destroyed_at_exclusive_checkpoint(old(self).id()) == old(
                writer,
            ).destroyed_at_exclusive_checkpoint(old(self).id()),
            final(writer).beside_attachment(old(self).id()) == old(writer).beside_attachment(
                old(self).id(),
            ),
    {
        // The write is in the memory writer's log; a log that begins later counts it only through an exclusive run.
        let allocation = self.id();
        self.lemma_ownership_agrees(ownership);
        let data = self.core.data;
        let write = write_through(data, attachment.name(), memory_writer, position, value);
        self.lemma_own_log(writer);
        let log = writer.own@.index(allocation).identifier;
        let events = writer.own@.index(allocation).events;
        assert(self.tokens_hold(log));
        assert(self.core.open_logs().contains(log));
        assert(self.core.participant != Some(log));
        attachment.live.agree(&self.attachments);
        let ghost before = *self;
        self.core.write(log, write);
        if attachment.coherence() is NonCoherent {
            self.non_coherent = Some(attachment.name());
        } else if self.non_coherent is None {
            assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
                has_event_at(self.core.logs(), other, index) && self.core.logs().index(
                    other,
                )@[index] is Write implies self.core.logs().index(
                other,
            )@[index]->Write_0.attachment.coherence is Coherent by {
                if !(other == log && index == events.len()) {
                    assert(has_event_at(before.core.logs(), other, index));
                }
            }
        }
        let ghost checkpointed = *writer;
        self.record_access(writer, before, WriterEvent::Write(write), true);
        lemma_recorded_event(*writer, checkpointed, allocation, WriterEvent::Write(write), true);
    }

    /// Logs a read through coherent bytes by a memory writer that just checkpointed, unless made with exclusive access after a non-coherent write.
    pub(crate) proof fn read_after_checkpoint(
        tracked &mut self,
        tracked writer: &mut MemoryWriter,
        tracked attachment: &Attachment,
        tracked ownership: &OwnershipShare,
        position: nat,
        value: u8,
        memory_writer: MemoryWriterLoc,
    ) -> (at: WriterEventLogs)
        requires
            old(self).is_kept(),
            old(writer).is_kept(),
            attachment.is_kept(),
            ownership.is_kept(),
            attachment.allocation() == old(self).id(),
            ownership.id() == old(self).id().ownership,
            attachment.coherence() is Coherent,
            old(self).has_log_of(*old(writer)),
            old(writer).is_checkpointed_in(old(self).id()) == has_exclusive_access_with(
                *old(writer),
                *ownership,
            ),
            // The chip statement at a load made with exclusive access, which the caller of the read step states.
            has_exclusive_access_with(*old(writer), *ownership) && !has_non_coherent_write(
                old(self).logs(),
                ownership.data().policy_epoch,
            ) ==> is_possible_value(
                old(self).logs(),
                followed(
                    old(writer).log(old(self).id()),
                    old(writer).log_identifier(old(self).id()),
                ),
                ownership.data(),
                position,
                value,
            ),
            // The promise of a load made beside other writers, which no proof here gives.
            !has_exclusive_access_with(*old(writer), *ownership) ==> read_was_possible(
                ownership.data().policy.allows,
                old(writer).log_identifier(old(self).id()),
                old(writer).log(old(self).id()),
                old(writer).known_sealed_logs(old(self).id()),
                ownership.data(),
                position,
                value,
            ),
        ensures
            final(self).is_kept(),
            final(writer).is_kept(),
            final(self).id() == old(self).id(),
            final(self).data() == old(self).data(),
            final(self).attachments_made() == old(self).attachments_made(),
            final(self).logs() == old(self).logs().insert(
                old(writer).log_identifier(old(self).id()),
                final(writer).log(old(self).id()),
            ),
            keeps_evidence(*final(writer), *old(writer)),
            keeps_other_logs(*final(writer), *old(writer), old(self).id()),
            final(writer).has_log(old(self).id()),
            final(writer).log_identifier(old(self).id()) == old(writer).log_identifier(
                old(self).id(),
            ),
            final(writer).is_checkpointed_in(old(self).id()) == old(writer).is_checkpointed_in(
                old(self).id(),
            ),
            final(writer).known_sealed_logs(old(self).id()) == old(writer).known_sealed_logs(
                old(self).id(),
            ),
            old(writer).is_checkpointed_in(old(self).id())
                ==> final(writer).destroyed_at_exclusive_checkpoint(old(self).id()) == old(
                writer,
            ).destroyed_at_exclusive_checkpoint(old(self).id()),
            final(writer).beside_attachment(old(self).id()) == old(writer).beside_attachment(
                old(self).id(),
            ),
            ({
                let allocation = old(self).id();
                let log = old(writer).log_identifier(allocation);
                let before = old(writer).log(allocation);
                let exclusive = has_exclusive_access_with(*old(writer), *ownership);
                let data = ownership.data();
                &&& final(writer).log(allocation)@ == if exclusive && has_non_coherent_write(
                    at,
                    data.policy_epoch,
                ) {
                    before@
                } else {
                    before@.push(
                        WriterEvent::Read(
                            write_through(data, attachment.name(), memory_writer, position, value),
                        ),
                    )
                }
                &&& read_was_possible(
                    data.policy.allows,
                    log,
                    before,
                    old(writer).known_sealed_logs(allocation),
                    data,
                    position,
                    value,
                )
                &&& exclusive ==> logs_allow_read(
                    at,
                    data.policy.allows,
                    log,
                    before,
                    old(writer).known_sealed_logs(allocation),
                    data,
                    position,
                    value,
                )
                &&& exclusive ==> forall|other: MemoryWriterIdentifier| #[trigger]
                    at.contains_key(other) && other != log ==> at.index(other).is_sealed() && count(
                        before.counts(),
                        other,
                    ) == at.index(other)@.len()
                &&& exclusive && ownership.has_only_coherent_attachments()
                    ==> has_only_coherent_writes(at)
            }),
    {
        // A reader with exclusive access gets the read's promise for the logs as they are.
        let allocation = self.id();
        let exclusive = has_exclusive_access_with(*writer, *ownership);
        self.lemma_ownership_agrees(ownership);
        let data = self.core.data;
        self.lemma_own_log(writer);
        let log = writer.own@.index(allocation).identifier;
        let events = writer.own@.index(allocation).events;
        let logs = self.core.logs();
        let reader_log = logs.index(log);
        assert(reader_log == WriterEventLog(events));
        assert(self.tokens_hold(log));
        assert(self.core.open_logs().contains(log));
        assert(self.core.participant != Some(log));
        // What the reader knows of other logs is in the logs.
        let known = writer.known_sealed_logs(allocation);
        if writer.known.contains_key(allocation) {
            self.core.primitive.logs.lemma_known_logs_agree(
                writer.known.tracked_borrow(allocation),
            );
        }
        assert(logs_extend(logs, known));
        let ghost before = *self;
        let read = write_through(data, attachment.name(), memory_writer, position, value);
        let event = WriterEvent::Read(read);
        if exclusive {
            // The memory writer's latest checkpoint is the exclusive log's, which no stale read follows.
            assert(writer.is_checkpointed_with(allocation));
            assert(self.record_holds(log));
            assert(self.core.exclusive == Some(log) && !self.core.stale);
            assert(self.core.exempt() is None);
            assert(reads_are_justified_but_for(logs, data, position, None));
            assert(reads_are_justified(logs, data, position));
            assert(logs_allow_read(
                logs,
                data.policy.allows,
                log,
                reader_log,
                known,
                data,
                position,
                value,
            ));
            if ownership.has_only_coherent_attachments() {
                if self.non_coherent is Some {
                    assert(self.attachments_made().contains(self.non_coherent->Some_0));
                    assert(ownership.attachments().contains(self.non_coherent->Some_0));
                }
            }
            if !has_non_coherent_write(logs, data.policy_epoch) {
                assert forall|other: nat|
                    (#[trigger] accessed_value(
                        event,
                        data,
                        other,
                    )) is Some implies data.policy_starting_values.index(other).contains(read.value)
                    || is_written(logs, data, other, read.value) by {
                    assert(other == position);
                    crate::log_lemmas::lemma_possible_value_is_first_or_written(
                        logs,
                        followed(reader_log, log),
                        data,
                        position,
                        value,
                    );
                }
                self.core.read_exclusive(log, read);
                self.record_access_of_read(writer, before, event, true);
            } else {
                assert(writer.own@ =~= writer.own@.insert(
                    allocation,
                    writer.own@.index(allocation),
                ));
                assert(events.take(events.len() as int) =~= events);
                assert(self.logs() =~= before.logs().insert(log, writer.log(allocation)));
            }
        } else if self.core.exclusive == Some(log) {
            // The memory writer of the exclusive log reads while it has no exclusive access: the read is stale from here on.
            assert(!writer.checkpointed.contains(allocation));
            self.core.read_stale(log, read);
            self.record_access_of_read(writer, before, event, false);
        } else {
            assert(self.core.exclusive is None) by {
                if self.core.exclusive is Some {
                    assert(self.core.open_logs() == set![self.core.exclusive->Some_0]);
                }
            }
            assert(self.core.participant is Some);
            assert(writer.own@.index(allocation).exclusive is None) by {
                if writer.own@.index(allocation).exclusive is Some {
                    assert(self.record_holds(log));
                }
            }
            self.core.read_beside(log, read);
            self.record_access_of_read(writer, before, event, true);
        }
        logs
    }

    /// Records the read that the step added to the memory writer's log, with the evidence that the logs keep only coherent writes when they did.
    proof fn record_access_of_read(
        tracked &mut self,
        tracked writer: &mut MemoryWriter,
        before: Self,
        event: WriterEvent,
        keep_exclusive: bool,
    )
        requires
            before.is_kept(),
            old(writer).is_kept(),
            before.has_log_of(*old(writer)),
            old(writer).own@.contains_key(before.id()),
            before.own.dom().contains(old(writer).own@.index(before.id()).identifier),
            before.own.index(old(writer).own@.index(before.id()).identifier).value() == old(
                writer,
            ).own@.index(before.id()),
            before.own.index(old(writer).own@.index(before.id()).identifier).id() == old(
                writer,
            ).own.id(),
            before.core.open_logs().contains(old(writer).own@.index(before.id()).identifier),
            event is Read,
            !keep_exclusive ==> !old(writer).checkpointed.contains(before.id()),
            keep_exclusive && old(writer).own@.index(before.id()).exclusive is Some ==> old(
                self,
            ).core.exclusive == Some(old(writer).own@.index(before.id()).identifier) && !old(
                self,
            ).core.stale,
            old(self).core.is_well_formed(),
            old(self).core.logs() == with_logged_event(
                before.core.logs(),
                old(writer).own@.index(before.id()).identifier,
                event,
            ),
            adds_no_write(before.core.logs(), old(self).core.logs()),
            old(self).core.open_logs() == before.core.open_logs(),
            old(self).core.participant == before.core.participant,
            old(self).core.exclusive == before.core.exclusive,
            old(self).ended_logs == before.ended_logs,
            old(self).core.data == before.core.data,
            old(self).core.primitive.logs.id() == before.core.primitive.logs.id(),
            old(self).present == before.present,
            old(self).own == before.own,
            old(self).writer_evidence == before.writer_evidence,
            old(self).writer == before.writer,
            old(self).begin_attachment == before.begin_attachment,
            old(self).begun_at == before.begun_at,
            old(self).begun == before.begun,
            old(self).attachments == before.attachments,
            old(self).next_attachment == before.next_attachment,
            old(self).anchor == before.anchor,
            old(self).non_coherent == before.non_coherent,
            old(self).root == before.root,
            old(self).first_attachment == before.first_attachment,
            old(self).sealed == before.sealed,
        ensures
            final(self).is_kept(),
            final(writer).is_kept(),
            final(self).id() == before.id(),
            final(self).core == old(self).core,
            final(self).logs() == before.logs().insert(
                old(writer).log_identifier(before.id()),
                final(writer).log(before.id()),
            ),
            final(self).attachments == before.attachments,
            final(self).anchor == before.anchor,
            final(self).non_coherent == before.non_coherent,
            keeps_evidence(*final(writer), *old(writer)),
            keeps_other_logs(*final(writer), *old(writer), before.id()),
            final(writer).has_log(before.id()),
            final(writer).log_identifier(before.id()) == old(writer).log_identifier(before.id()),
            final(writer).log(before.id())@ == old(writer).log(before.id())@.push(event),
            final(writer).is_checkpointed_in(before.id()) == old(writer).is_checkpointed_in(
                before.id(),
            ),
            final(writer).known_sealed_logs(before.id()) == old(writer).known_sealed_logs(
                before.id(),
            ),
            final(writer).beside_attachment(before.id()) == old(writer).beside_attachment(
                before.id(),
            ),
            keep_exclusive ==> final(writer).destroyed_at_exclusive_checkpoint(before.id()) == old(
                writer,
            ).destroyed_at_exclusive_checkpoint(before.id()),
    {
        let allocation = before.id();
        let log = writer.own@.index(allocation).identifier;
        if self.non_coherent is None {
            assert forall|other: MemoryWriterIdentifier, index: int| #[trigger]
                has_event_at(self.core.logs(), other, index) && self.core.logs().index(
                    other,
                )@[index] is Write implies self.core.logs().index(
                other,
            )@[index]->Write_0.attachment.coherence is Coherent by {
                assert(has_event_at(before.core.logs(), other, index));
            }
        }
        let ghost checkpointed = *writer;
        self.record_access(writer, before, event, keep_exclusive);
        lemma_recorded_event(*writer, checkpointed, allocation, event, keep_exclusive);
        assert(self.logs() =~= before.logs().insert(log, writer.log(allocation)));
    }
}

/// The values each byte can have for a writer with exclusive access after every event: all after a non-coherent write, else those its log allows.
pub(crate) open spec fn values_after(
    logs: WriterEventLogs,
    log: MemoryWriterIdentifier,
    data: PolicyData,
) -> IMap<nat, ISet<u8>> {
    if has_non_coherent_write(logs, data.policy_epoch) {
        IMap::new(|position: nat| true, |position: nat| ISet::<u8>::full())
    } else {
        IMap::new(
            |position: nat| true,
            |position: nat|
                ISet::new(
                    |value: u8|
                        is_possible_value(
                            logs,
                            followed(logs.index(log), log),
                            data,
                            position,
                            value,
                        ),
                ),
        )
    }
}

impl AllocationLogs {
    /// Shows that a writer with exclusive access since its last such step has its log as the logs have it, and every other log ended.
    pub(crate) proof fn lemma_exclusive_access_has_every_log(
        tracked &self,
        tracked writer: &MemoryWriter,
        tracked ownership: &OwnershipShare,
    ) -> (at: WriterEventLogs)
        requires
            self.is_kept(),
            writer.is_kept(),
            ownership.is_kept(),
            ownership.id() == self.id().ownership,
            has_exclusive_access_with(*writer, *ownership),
            is_undisturbed(*writer, *ownership, self.id()),
        ensures
            at == self.logs(),
            logs_keep_policy(at, ownership.data().policy.allows, ownership.data().policy_epoch),
            writer.has_log(self.id()),
            at.contains_key(writer.log_identifier(self.id())),
            at.index(writer.log_identifier(self.id())) == writer.log(self.id()),
            !writer.log(self.id()).is_sealed(),
            forall|other: MemoryWriterIdentifier| #[trigger]
                at.contains_key(other) && other != writer.log_identifier(self.id()) ==> at.index(
                    other,
                ).is_sealed() && count(writer.log(self.id()).counts(), other) == at.index(
                    other,
                )@.len(),
            ownership.has_only_coherent_attachments() ==> has_only_coherent_writes(at),
    {
        let allocation = self.id();
        let log = writer.own@.index(allocation).identifier;
        self.lemma_undisturbed(writer, ownership);
        self.lemma_own_log(writer);
        self.lemma_ownership_agrees(ownership);
        assert(writer.is_checkpointed_with(allocation));
        assert(self.tokens_hold(log));
        let at = self.core.logs();
        assert(at.index(log) == writer.log(allocation));
        if ownership.has_only_coherent_attachments() && self.non_coherent is Some {
            assert(self.attachments_made().contains(self.non_coherent->Some_0));
            assert(ownership.attachments().contains(self.non_coherent->Some_0));
        }
        at
    }

    /// Replaces the policy with one of a new epoch, by a memory writer with exclusive access and all of the ownership and no non-coherent attachment left.
    pub(crate) proof fn replace_policy(
        tracked &mut self,
        tracked writer: &MemoryWriter,
        tracked ownership: &mut OwnershipShare,
        policy: WriterPolicy,
    ) -> (at: WriterEventLogs)
        requires
            old(self).is_kept(),
            writer.is_kept(),
            turn_of(policy) matches Some(turn) ==> writer.relevant_turns().contains(turn),
            old(ownership).is_kept(),
            old(ownership).id() == old(self).id().ownership,
            has_exclusive_access_with(*writer, *old(ownership)),
            writer.is_checkpointed_in(old(self).id()),
            old(ownership).ended().subset_of(
                writer.destroyed_at_exclusive_checkpoint(old(self).id()),
            ),
            forall|attachment: AttachmentName| #[trigger]
                old(ownership).attachments().contains(attachment)
                    && attachment.tag.coherence is NonCoherent ==> old(ownership).ended().contains(
                    attachment,
                ),
        ensures
            at == old(self).logs(),
            final(self).logs() == old(self).logs(),
            final(self).is_kept(),
            final(self).id() == old(self).id(),
            final(ownership).is_kept(),
            final(ownership).id() == old(ownership).id(),
            final(ownership).fraction() == old(ownership).fraction(),
            final(ownership).attachments() == old(ownership).attachments(),
            final(ownership).ended == old(ownership).ended,
            final(ownership).data() == (MemoryAllocation {
                identifier: old(ownership).data().identifier,
                policy_epoch: old(ownership).data().policy_epoch + 1,
                policy,
                policy_starting_values: values_after(
                    at,
                    writer.log_identifier(old(self).id()),
                    old(ownership).data(),
                ),
            }),
            final(self).data() == final(ownership).data(),
            logs_keep_policy(
                at,
                old(ownership).data().policy.allows,
                old(ownership).data().policy_epoch,
            ),
            writer.has_log(old(self).id()),
            at.contains_key(writer.log_identifier(old(self).id())),
            at.index(writer.log_identifier(old(self).id())) == writer.log(old(self).id()),
            !writer.log(old(self).id()).is_sealed(),
            forall|other: MemoryWriterIdentifier| #[trigger]
                at.contains_key(other) && other != writer.log_identifier(old(self).id())
                    ==> at.index(other).is_sealed() && count(
                    writer.log(old(self).id()).counts(),
                    other,
                ) == at.index(other)@.len(),
            old(ownership).has_only_coherent_attachments() ==> has_only_coherent_writes(at),
            final(self).attachments_made() == old(self).attachments_made(),
    {
        // A write through non-coherent bytes under the old policy is not forgotten: after it, every byte can have every value.
        let allocation = self.id();
        let log = writer.own@.index(allocation).identifier;
        let at = self.lemma_exclusive_access_has_every_log(writer, &*ownership);
        self.lemma_ownership_agrees(&*ownership);
        let before = self.core.data;
        let data = MemoryAllocation {
            identifier: before.identifier,
            policy_epoch: before.policy_epoch + 1,
            policy,
            policy_starting_values: values_after(at, log, before),
        };
        let facts = OwnershipFacts {
            policy: data,
            replacement: Some(
                PolicyReplacement {
                    address_space: writer.address_space(),
                    destroyed: ownership.ended(),
                },
            ),
        };
        ownership.needed = RelevantTurn::new(
            &writer.bundles.tracked_borrow(writer.home).piece,
            turn_of(policy),
        );
        ownership.destroyed_before_policy = copy_destroyed(&ownership.ended, ownership.ended());
        // All of the ownership resource is in one hand for this step: the half of the logs and the caller's half.
        let tracked mut anchor = Resource::create_unit(self.anchor.loc());
        vstd::modes::tracked_swap(&mut self.anchor, &mut anchor);
        let tracked mut share = Resource::create_unit(ownership.share.loc());
        vstd::modes::tracked_swap(&mut ownership.share, &mut share);
        let kept = anchor.value();
        let given = share.value();
        let tracked whole = anchor.join(share);
        whole.validate();
        let joined = whole.value();
        assert(joined->names =~= given->names);
        assert(joined->seen =~= given->seen);
        lemma_whole_may_change_data(joined, facts.agreement());
        let changed = OwnershipShares::Value {
            fraction: joined->fraction,
            names: joined->names,
            known: joined->known,
            data: Some(facts.agreement()),
            seen: joined->seen,
            anchor: joined->anchor,
        };
        let tracked whole = whole.update(changed);
        let kept_after = OwnershipShares::Value {
            fraction: 0real,
            names: Set::empty(),
            known: kept->known,
            data: Some(facts.agreement()),
            seen: Set::empty(),
            anchor: true,
        };
        let given_after = OwnershipShares::Value {
            fraction: given->fraction,
            names: given->names,
            known: given->known,
            data: Some(facts.agreement()),
            seen: given->seen,
            anchor: given->anchor,
        };
        assert(kept_after.is_sound());
        assert(given_after.is_sound());
        assert(kept_after->names.disjoint(given_after->names));
        assert(kept_after->seen.union(given_after->seen) =~= changed->seen);
        assert(changed == OwnershipShares::op(kept_after, given_after));
        let tracked (anchor, share) = whole.split(kept_after, given_after);
        self.anchor = anchor;
        ownership.share = share;
        self.core.replace_policy(data);
        assert(self.anchor.loc() == old(self).anchor.loc());
        assert(self.id() == old(self).id());
        assert(self.core.logs() == old(self).core.logs());
        assert(self.core.open_logs() == old(self).core.open_logs());
        assert forall|attachment: AttachmentName| #[trigger]
            self.attachments@.contains_key(attachment) implies attachment.tag.allocation
            == self.id() && attachment.tag.serial < self.next_attachment by {
            assert(old(self).attachments@.contains_key(attachment));
        }
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(other) implies self.tokens_hold(other) && self.record_holds(
            other,
        ) && self.beside_holds(other) by {
            assert(old(self).tokens_hold(other) && old(self).record_holds(other) && old(
                self,
            ).beside_holds(other));
        }
        at
    }

    /// Shows that a memory writer with exclusive access to the allocation and one with an attachment of it in its address space are never both in hand.
    pub(crate) proof fn lemma_exclusive_access_excludes_other_writers(
        tracked &self,
        tracked reader: &mut MemoryWriter,
        tracked ownership: &OwnershipShare,
        tracked other: &MemoryWriter,
        tracked attachment: &Attachment,
    )
        requires
            self.is_kept(),
            old(reader).is_kept(),
            ownership.is_kept(),
            other.is_kept(),
            attachment.is_kept(),
            ownership.id() == self.id().ownership,
            attachment.allocation() == self.id(),
            other.address_space() == attachment.address_space(),
            has_exclusive_access_with(*old(reader), *ownership),
        ensures
            false,
    {
        let name = attachment.name();
        let address_space = name.tag.address_space;
        attachment.live.agree(&self.attachments);
        self.lemma_ownership_agrees(ownership);
        assert(self.attachments_made().contains(name));
        assert(ownership.attachments().contains(name));
        if ownership.ended().contains(name) {
            ownership.ended.tracked_borrow(name).ended.agree(&self.attachments);
        } else {
            assert(reader.membership_fraction(address_space) == 1real);
            assert(reader.bundles.contains_key(address_space));
            let tracked mut bundle = reader.bundles.tracked_remove(address_space);
            assert(other.bundles.contains_key(address_space));
            let tracked piece = &other.bundles.tracked_borrow(address_space).piece;
            assert(other.bundles.index(address_space).is_bundle_with(other.beside(address_space)));
            bundle.piece.validate_2(piece);
            reader.bundles.tracked_insert(address_space, bundle);
        }
    }

    /// Shows that the logs, as they are after any step, are consistent and keep the policy.
    pub(crate) proof fn lemma_logs_keep_policy(tracked &self) -> (at: WriterEventLogs)
        requires
            self.is_kept(),
        ensures
            logs_keep_policy(at, self.data().policy.allows, self.data().policy_epoch),
    {
        self.core.logs()
    }

    /// Seals the log that an ended memory writer had in the allocation, by a memory writer that just checkpointed and knows that log from then on.
    pub(crate) proof fn learn_ended_log(
        tracked &mut self,
        tracked writer: &mut MemoryWriter,
        tracked ended_writers: &EndedMemoryWriters,
        name: WriterName,
    )
        requires
            old(self).is_kept(),
            old(writer).is_kept(),
            ended_writers.is_kept(),
            ended_writers.log_in(name, old(self).id()) is Some,
            old(self).has_log_of(*old(writer)),
        ensures
            final(self).is_kept(),
            final(self).has_log_of(*final(writer)),
            final(writer).is_kept(),
            final(self).id() == old(self).id(),
            final(self).data() == old(self).data(),
            final(self).attachments_made() == old(self).attachments_made(),
            keeps_evidence(*final(writer), *old(writer)),
            forall|other: AllocationLogsIdentifier|
                #![trigger final(writer).has_log(other)]
                #![trigger final(writer).log(other)]
                #![trigger final(writer).log_identifier(other)]
                #![trigger final(writer).is_checkpointed_in(other)]
                final(writer).has_log(other) == old(writer).has_log(other) && final(writer).log(
                    other,
                ) == old(writer).log(other) && final(writer).log_identifier(other) == old(
                    writer,
                ).log_identifier(other) && final(writer).is_checkpointed_in(other) == old(
                    writer,
                ).is_checkpointed_in(other),
            forall|other: AllocationLogsIdentifier| #[trigger]
                final(writer).destroyed_at_exclusive_checkpoint(other) == old(
                    writer,
                ).destroyed_at_exclusive_checkpoint(other),
            forall|other: AllocationLogsIdentifier| #[trigger]
                final(writer).beside_attachment(other) == old(writer).beside_attachment(other),
            forall|other: AllocationLogsIdentifier|
                other != old(self).id() ==> #[trigger] final(writer).known_sealed_logs(other)
                    == old(writer).known_sealed_logs(other),
            ({
                let learned = ended_writers.log_in(name, old(self).id())->Some_0;
                let known = final(writer).known_sealed_logs(old(self).id());
                &&& known == old(writer).known_sealed_logs(old(self).id()).insert(
                    learned.identifier,
                    known.index(learned.identifier),
                )
                &&& old(writer).known_sealed_logs(old(self).id()).contains_key(learned.identifier)
                    ==> known == old(writer).known_sealed_logs(old(self).id())
                &&& known.index(learned.identifier).is_sealed()
                &&& adds_only_checkpoints(learned.events, known.index(learned.identifier)@)
            }),
            adds_only_checkpoints_to_logs(old(self).logs(), final(self).logs()),
            forall|log: MemoryWriterIdentifier, index: int| #[trigger]
                is_checkpoint_at(final(self).logs(), log, index) ==> has_event_at(
                    old(self).logs(),
                    log,
                    index,
                ),
    {
        // The ended memory writer's own entry of the log is the evidence that it makes no step in it again.
        let allocation = self.id();
        let tracked ended = ended_writers.ended.tracked_borrow(name);
        assert(ended_writers.is_bundle_with(Set::empty()));
        assert(ended_writers.ended_present.index(name).contains_key(allocation));
        let tracked present = ended_writers.ended_present.tracked_borrow(name).tracked_borrow(
            allocation,
        );
        let log = ended@.index(allocation).identifier;
        let own_log = writer.own@.index(allocation).identifier;
        self.lemma_own_log(writer);
        present.agree(&self.present);
        assert(self.own.dom().contains(log));
        assert(self.tokens_hold(log));
        self.own.tracked_borrow(log).agree(ended);
        // The ended memory writer's log is not this memory writer's own.
        let tracked mut mine = writer.present.tracked_remove(allocation);
        mine.disjoint_persistent(present);
        writer.present.tracked_insert(allocation, mine);
        assert(writer.present.dom() =~= old(writer).present.dom());
        assert(log != own_log);
        assert(self.core.open_logs().contains(own_log));
        // The ended memory writer's entry among the present logs stays with the logs, as the evidence that it makes no step again.
        self.keep_ended_entry(present, log);
        let ghost before = *self;
        lemma_adds_nothing(before.core.logs());
        if self.core.open_logs().contains(log) {
            assert(self.core.exclusive is None) by {
                if self.core.exclusive is Some {
                    assert(self.core.open_logs() == set![self.core.exclusive->Some_0]);
                }
            }
            assert(self.core.participant != Some(log));
            let tracked sealed = self.core.seal_log(log);
            assert(self.core.participant_is_kept()) by {
                assert(self.core.open_logs().contains(own_log));
                assert(self.core.participant == before.core.participant);
                assert(before.core.participant is Some);
            }
            assert(self.core.logs().index(log).is_sealed());
            self.sealed.add_sealed(sealed.duplicate());
            assert(self.id() == before.id());
            assert(others_add_only_checkpoints(before.core.logs(), self.core.logs(), own_log)) by {
                assert forall|other: MemoryWriterIdentifier| #[trigger]
                    before.core.logs().contains_key(other) implies self.core.logs().contains_key(
                    other,
                ) && before.core.logs().index(other)@.len() <= self.core.logs().index(other)@.len()
                    && (other != own_log ==> adds_only_checkpoints(
                    before.core.logs().index(other)@,
                    self.core.logs().index(other)@,
                )) by {}
            }
            assert(self.is_step_of(before, own_log));
            self.lemma_step_keeps_others(before, own_log);
            assert(self.core.logs().index(own_log) == before.core.logs().index(own_log));
            assert(before.tokens_hold(own_log) && before.record_holds(own_log));
            assert(self.tokens_hold(own_log));
            assert(self.record_holds(own_log));
            assert(before.beside_holds(own_log));
            assert(self.beside_holds(own_log));
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                self.own.dom().contains(other) implies self.tokens_hold(other) && self.record_holds(
                other,
            ) && self.beside_holds(other) by {}
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                self.core.open_logs().contains(other) implies self.own.dom().contains(other)
                || self.core.participant == Some(other) by {
                assert(before.core.open_logs().contains(other));
            }
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                self.sealed@.contains_key(other) implies self.sealed@.index(other).is_sealed() by {
                if other != log {
                    assert(before.sealed@.contains_key(other));
                }
            }
        }
        assert(self.core.logs().contains_key(log));
        assert(self.sealed@.contains_key(log));
        self.core.primitive.logs.lemma_known_logs_agree(&self.sealed);
        assert(self.sealed@.index(log) == self.core.logs().index(log));
        assert(self.tokens_hold(log));
        // The memory writer learns that log only.
        let ghost known_before = writer.known_sealed_logs(allocation);
        let tracked mut known = if writer.known.contains_key(allocation) {
            writer.known.tracked_remove(allocation)
        } else {
            self.core.primitive.logs.no_known_logs()
        };
        assert(known@ == known_before);
        self.core.primitive.logs.lemma_known_logs_agree(&known);
        known.lemma_knows_only_sealed_logs();
        known.add_sealed_logs(self.sealed.only(log));
        assert(known@ =~= known_before.insert(log, self.sealed@.index(log)));
        writer.known.tracked_insert(allocation, known);
        assert(writer.known_sealed_logs(allocation) == known_before.insert(
            log,
            self.sealed@.index(log),
        ));
        if known_before.contains_key(log) {
            assert(known_before.index(log).is_sealed());
            assert(known_before.insert(log, self.sealed@.index(log)) =~= known_before);
        }
        assert(forall|other: MemoryWriterIdentifier, index: int| #[trigger]
            is_checkpoint_at(self.core.logs(), other, index) ==> has_event_at(
                before.core.logs(),
                other,
                index,
            ));
        assert forall|other: AllocationLogsIdentifier| #[trigger]
            writer.checkpointed.contains(other) implies writer.is_checkpointed_with(other) by {
            assert(old(writer).is_checkpointed_with(other));
        }
    }

    /// Shows that the attachment and the one the memory writer's latest step was made through beside others are among those made of the allocation.
    pub(crate) proof fn lemma_beside_attachment_is_made(
        tracked &self,
        tracked writer: &MemoryWriter,
        tracked attachment: &Attachment,
    )
        requires
            self.is_kept(),
            writer.is_kept(),
            attachment.is_kept(),
            attachment.allocation() == self.id(),
            writer.has_log(self.id()),
            writer.beside_attachment(self.id()) is Some,
        ensures
            self.attachments_made().contains(attachment.name()),
            self.attachments_made().contains(writer.beside_attachment(self.id())->Some_0),
    {
        let log = writer.own@.index(self.id()).identifier;
        self.lemma_own_log(writer);
        attachment.live.agree(&self.attachments);
        assert(self.beside_holds(log));
    }

    /// Shows that the logs have the log of a memory writer whose latest step was made beside others through an attachment still attached, as it has it, open.
    pub(crate) proof fn lemma_log_kept_without_exclusive_access(
        tracked &self,
        tracked writer: &MemoryWriter,
        tracked attachment: &Attachment,
    )
        requires
            self.is_kept(),
            writer.is_kept(),
            attachment.is_kept(),
            attachment.allocation() == self.id(),
            writer.has_log(self.id()),
            writer.beside_attachment(self.id()) == Some(attachment.name()),
        ensures
            self.has_log_of(*writer),
    {
        // A memory writer that has not ended has its entry among the present logs, which no ended one's persistent entry shares.
        let allocation = self.id();
        let log = writer.own@.index(allocation).identifier;
        self.lemma_own_log(writer);
        attachment.live.agree(&self.attachments);
        assert(self.beside_holds(log));
        if self.ended_logs.contains_key(log) {
            assert(writer.present.contains_key(allocation));
            let tracked mut entry = self.ended_logs.tracked_borrow(log).duplicate();
            entry.disjoint(writer.present.tracked_borrow(allocation));
            assert(false);
        }
        assert(self.tokens_hold(log));
        assert(self.logs().index(log) == writer.log(allocation));
    }

    /// Shows that an attachment that is still attached has not ended into any memory writer.
    pub(crate) proof fn lemma_attachment_is_not_destroyed(
        tracked &self,
        tracked attachment: &Attachment,
        tracked writer: &MemoryWriter,
    )
        requires
            self.is_kept(),
            attachment.is_kept(),
            writer.is_kept(),
            attachment.allocation() == self.id(),
        ensures
            !writer.has_joined_destroyed(attachment.name()),
    {
        attachment.live.agree(&self.attachments);
        if writer.destroyed_attachments.contains_key(attachment.name()) {
            writer.destroyed_attachments.tracked_borrow(attachment.name()).ended.agree(
                &self.attachments,
            );
        }
    }
}

} // verus!
