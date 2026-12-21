// The tokens each party has in hand: a fraction of an allocation's ownership, an attachment, an ended attachment, a memory
// writer, and memory writers that ended. Each is a real `vstd` resource; nothing here is a plain fact.
use vstd::prelude::*;
use vstd::resource::algebra::ResourceAlgebra;
use vstd::resource::map::{GhostMapAuth, GhostPointsTo};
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
    pub(crate) root: Loc,
    /// Where the fractions of the allocation's ownership are.
    pub(crate) ownership: Loc,
    /// Where the allocation's attachments are.
    pub(crate) attachments: Loc,
    /// Where the allocation's logs are.
    pub(crate) logs: Loc,
    /// Where the kept write-log primitive of the allocation is.
    pub(crate) kept: Loc,
}

/// The name of a memory writer among the tasks of its address space; the tag is the identity of the memory writer's own logs.
#[allow(dead_code, reason = "only proof code names the type, and the plain build has none")]
pub(crate) type WriterName = Name<Loc>;

/// A fraction of the tasks of one address space.
#[allow(dead_code, reason = "only proof code names the type, and the plain build has none")]
pub(crate) type TaskShares = Shares<Loc, ()>;

/// What an attachment is: the address space it is in, the coherence of its bytes, and the allocation it attaches.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) ghost struct AttachmentFacts {
    pub(crate) address_space: Loc,
    pub(crate) coherence: Coherence,
    pub(crate) allocation: AllocationLogsIdentifier,
    /// How many attachments of the allocation were made before this one.
    pub(crate) serial: nat,
    /// Where the fractions of the attachment are.
    pub(crate) fractions: Loc,
    /// The attachment's own identity, where the record that names the attachment is.
    pub(crate) identity: Loc,
}

/// The name of one attachment of an allocation, from the attach to the end of time.
#[allow(dead_code, reason = "only proof code names the type, and the plain build has none")]
pub(crate) type AttachmentName = Name<AttachmentFacts>;

/// A fraction of the ownership of one allocation.
#[allow(dead_code, reason = "only proof code names the type, and the plain build has none")]
pub(crate) type OwnershipShares = Shares<AttachmentFacts, PolicyData>;

/// What a memory writer's last step in an allocation saw, when it made that step alone.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) ghost struct AloneStep {
    /// The identifiers of the logs that existed when the step was made.
    pub(crate) logs: Set<MemoryWriterIdentifier>,
    /// The names of the attachments that had ended by the step.
    pub(crate) ended_attachments: Set<AttachmentName>,
    /// How many logs had begun.
    pub(crate) begun: nat,
}

/// A memory writer's own log in one allocation, as it was at the memory writer's last step there.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) ghost struct OwnLog {
    pub(crate) identifier: MemoryWriterIdentifier,
    pub(crate) entries: Seq<WriterEvent>,
    pub(crate) alone: Option<AloneStep>,
}

/// A fraction of one allocation's ownership, which says who can still reach the memory and all of which freeing the allocation needs.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct OwnershipShare {
    pub(crate) tracked share: Resource<OwnershipShares>,
    /// The attachments made with this fraction that were detached, each with the evidence of its detach.
    pub(crate) tracked ended: Map<AttachmentName, EndedAttachment>,
}

impl OwnershipShare {
    /// Where the fractions of this allocation's ownership are.
    pub(crate) closed spec fn id(&self) -> Loc {
        self.share.loc()
    }

    /// How much of the ownership this is; all fractions add to 1.
    pub(crate) closed spec fn fraction(&self) -> real {
        self.share.value()->fraction * 2real
    }

    /// The attachments that were made with this fraction, ended ones too.
    pub(crate) closed spec fn attachments(&self) -> Set<AttachmentName> {
        self.share.value()->names
    }

    /// The allocation, its writer policy, the policy's epoch and the values the bytes could have when it began.
    pub(crate) closed spec fn data(&self) -> PolicyData {
        self.share.value()->data->Some_0
    }

    /// The attachments made with this fraction that were detached.
    pub(crate) open spec fn ended(&self) -> Set<AttachmentName> {
        self.ended.dom()
    }

    /// Whether the proof values agree with each other; an implementation keeps this as a type invariant.
    pub(crate) closed spec fn is_kept(&self) -> bool {
        &&& self.share.value() is Value
        &&& self.share.value()->fraction > 0real
        &&& self.share.value()->data is Some
        &&& forall|name: AttachmentName| #[trigger]
            self.ended.contains_key(name) ==> self.ended.index(name).is_kept() && self.ended.index(
                name,
            ).name() == name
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
        let before = self.share.value();
        let tracked mut held = Resource::create_unit(self.share.loc());
        vstd::modes::tracked_swap(&mut self.share, &mut held);
        let given = Shares::Value {
            fraction: fraction / 2real,
            names: Set::empty(),
            known: Set::empty(),
            data: before->data,
        };
        let kept = Shares::Value {
            fraction: before->fraction - fraction / 2real,
            names: before->names,
            known: before->known,
            data: before->data,
        };
        held.validate();
        assert(kept.is_sound());
        assert(given.is_sound());
        assert(kept->names.disjoint(given->names));
        assert(kept->names.union(given->names) =~= before->names);
        assert(kept->known.union(given->known) =~= before->known);
        assert(before == OwnershipShares::op(kept, given));
        let tracked (kept_share, given_share) = held.split(kept, given);
        self.share = kept_share;
        let tracked other = OwnershipShare { share: given_share, ended: Map::tracked_empty() };
        assert(other.ended() =~= Set::<AttachmentName>::empty());
        other
    }

    /// Puts the evidence of an attachment's detach into this fraction.
    pub(crate) proof fn add_ended(tracked &mut self, tracked ended: EndedAttachment)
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
        let tracked OwnershipShare { share, ended } = other;
        let tracked joined = held.join(share);
        joined.validate();
        self.share = joined;
        self.ended.tracked_union_prefer_right(ended);
        assert(self.ended() =~= old(self).ended().union(other.ended()));
    }
}

/// One attachment of an allocation to an address space from the attach to the detach, which every access through the attachment's bytes has.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct Attachment {
    pub(crate) tracked live: GhostPointsTo<AttachmentName, bool>,
}

impl Attachment {
    pub(crate) closed spec fn name(&self) -> AttachmentName {
        self.live.key()
    }

    /// The address space the attachment is in: every task that belongs to it is a writer of the allocation.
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
    }
}

/// An attachment that was detached, after each core's invalidate: the evidence that no store through it is still to land.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct EndedAttachment {
    pub(crate) tracked ended: GhostPointsTo<AttachmentName, bool>,
}

impl EndedAttachment {
    pub(crate) closed spec fn name(&self) -> AttachmentName {
        self.ended.key()
    }

    /// Whether the proof values agree with each other; an implementation keeps this as a type invariant.
    pub(crate) closed spec fn is_kept(&self) -> bool {
        &&& self.ended.id() == self.ended.key().tag.allocation.attachments
        &&& !self.ended.value()
    }
}

/// Whether each ended memory writer's logs come with the evidence that the allocations they are in have them.
pub(crate) closed spec fn evidence_is_of_logs(
    ended: Map<WriterName, GhostMapAuth<AllocationLogsIdentifier, OwnLog>>,
    evidence: Map<
        WriterName,
        Map<AllocationLogsIdentifier, GhostPointsTo<MemoryWriterIdentifier, Loc>>,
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

/// Memory writers of one address space that ended, with their fraction of its tasks and their own logs as they left them.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct EndedMemoryWriters {
    pub(crate) tracked piece: Resource<TaskShares>,
    pub(crate) tracked ended: Map<WriterName, GhostMapAuth<AllocationLogsIdentifier, OwnLog>>,
    pub(crate) tracked ended_present: Map<
        WriterName,
        Map<AllocationLogsIdentifier, GhostPointsTo<MemoryWriterIdentifier, Loc>>,
    >,
}

impl EndedMemoryWriters {
    /// The address space these memory writers belonged to.
    pub(crate) closed spec fn address_space(&self) -> Loc {
        self.piece.loc()
    }

    /// The fraction of the address space's tasks that these memory writers were.
    pub(crate) closed spec fn fraction(&self) -> real {
        self.piece.value()->fraction
    }

    /// Whether the fraction is of the ended memory writers and of the given ones beside them.
    pub(crate) closed spec fn is_bundle_with(&self, beside: Set<WriterName>) -> bool {
        &&& self.piece.value() is Value
        &&& self.piece.value()->fraction > 0real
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

    /// Makes all the tasks of a new address space, none of which is a memory writer yet.
    pub(crate) proof fn of_new_address_space() -> (tracked tasks: Self)
        ensures
            tasks.is_kept(),
            tasks.fraction() == 1real,
    {
        let value = TaskShares::Value {
            fraction: 1real,
            names: Set::empty(),
            known: Set::empty(),
            data: None,
        };
        let tracked piece = Resource::alloc(value);
        let tracked tasks = EndedMemoryWriters {
            piece,
            ended: Map::tracked_empty(),
            ended_present: Map::tracked_empty(),
        };
        assert(tasks.ended_present.dom() =~= tasks.ended.dom());
        assert(tasks.piece.value()->names =~= tasks.ended.dom().union(Set::<WriterName>::empty()));
        tasks
    }

    /// Shows that the fraction of the address space's tasks that these memory writers were is positive.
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
    pub(crate) tracked detached: Map<AttachmentName, EndedAttachment>,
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

    /// The fraction of the tasks of an address space that this memory writer is, with those that ended into it.
    pub(crate) closed spec fn tasks_fraction(&self, address_space: Loc) -> real {
        if self.bundles.contains_key(address_space) {
            self.bundles.index(address_space).piece.value()->fraction
        } else {
            0real
        }
    }

    /// Whether the memory writer has joined the ended attachment: the acquire after its detach.
    pub(crate) closed spec fn has_joined_detached(&self, attachment: AttachmentName) -> bool {
        self.detached.contains_key(attachment)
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
        WriterEventLog(self.own@.index(allocation).entries)
    }

    /// Whether the memory writer's last step in the allocation was made alone, and no memory writer or attachment ended into it since.
    pub(crate) closed spec fn is_checkpointed_in(
        &self,
        allocation: AllocationLogsIdentifier,
    ) -> bool {
        self.checkpointed.contains(allocation)
    }

    /// The attachments that had ended when the memory writer's last step in the allocation was made alone.
    pub(crate) open spec fn alone_ended(&self, allocation: AllocationLogsIdentifier) -> Set<
        AttachmentName,
    > {
        self.own@.index(allocation).alone->Some_0.ended_attachments
    }

    /// The closed logs of the allocation that the memory writer knows in full.
    pub(crate) closed spec fn known_logs(
        &self,
        allocation: AllocationLogsIdentifier,
    ) -> WriterEventLogs {
        if self.known.contains_key(allocation) {
            self.known.index(allocation)@
        } else {
            WriterEventLogs::empty()
        }
    }

    /// Whether what a step made alone saw still covers everything that ended into the memory writer.
    pub(crate) closed spec fn is_checkpointed_with(
        &self,
        allocation: AllocationLogsIdentifier,
    ) -> bool {
        &&& self.own@.contains_key(allocation)
        &&& self.own@.index(allocation).alone is Some
        &&& (WriterEventLog(self.own@.index(allocation).entries)).fraction() == 1real
        &&& forall|address_space: Loc, name: WriterName|
            #![trigger self.bundles.index(address_space).ended.index(name)]
            self.bundles.contains_key(address_space) && self.bundles.index(
                address_space,
            ).ended.contains_key(name) && self.bundles.index(address_space).ended.index(
                name,
            )@.contains_key(allocation) ==> self.own@.index(allocation).alone->Some_0.logs.contains(
                self.bundles.index(address_space).ended.index(name)@.index(allocation).identifier,
            )
        &&& forall|attachment: AttachmentName| #[trigger]
            self.detached.contains_key(attachment) && attachment.tag.allocation == allocation
                ==> self.own@.index(allocation).alone->Some_0.ended_attachments.contains(attachment)
    }

    /// The memory writers beside the ended ones that a fraction of the address space's tasks is of: this one, in its own address space.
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
            }
        &&& forall|attachment: AttachmentName| #[trigger]
            self.detached.contains_key(attachment) ==> self.detached.index(attachment).is_kept()
                && self.detached.index(attachment).name() == attachment
        &&& forall|allocation: AllocationLogsIdentifier| #[trigger]
            self.known.contains_key(allocation) ==> self.known.index(allocation).id()
                == allocation.kept
        &&& forall|allocation: AllocationLogsIdentifier| #[trigger]
            self.checkpointed.contains(allocation) ==> self.is_checkpointed_with(allocation)
    }

    /// Begins a memory writer of the tasks' address space with their fractions of tasks and the detaches they joined, naming no allocation.
    pub(crate) proof fn begin(
        tracked home: EndedMemoryWriters,
        tracked others: Map<Loc, EndedMemoryWriters>,
        tracked detached: Map<AttachmentName, EndedAttachment>,
    ) -> (tracked writer: Self)
        requires
            home.is_kept(),
            !others.contains_key(home.address_space()),
            forall|address_space: Loc| #[trigger]
                others.contains_key(address_space) ==> others.index(address_space).is_kept()
                    && others.index(address_space).address_space() == address_space,
            forall|name: AttachmentName| #[trigger]
                detached.contains_key(name) ==> detached.index(name).is_kept() && detached.index(
                    name,
                ).name() == name,
        ensures
            writer.is_kept(),
            writer.address_space() == home.address_space(),
            writer.tasks_fraction(home.address_space()) == home.fraction(),
            forall|address_space: Loc|
                address_space != home.address_space() ==> #[trigger] writer.tasks_fraction(
                    address_space,
                ) == if others.contains_key(address_space) {
                    others.index(address_space).fraction()
                } else {
                    0real
                },
            forall|allocation: AllocationLogsIdentifier| !#[trigger] writer.has_log(allocation),
            forall|attachment: AttachmentName| #[trigger]
                writer.has_joined_detached(attachment) == detached.contains_key(attachment),
            forall|allocation: AllocationLogsIdentifier|
                !#[trigger] writer.is_checkpointed_in(allocation),
            forall|allocation: AllocationLogsIdentifier| #[trigger]
                writer.known_logs(allocation) == WriterEventLogs::empty(),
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
                &&& after == TaskShares::Value {
                    fraction: before->fraction,
                    names: before->names.insert(Name { number, tag: own.id() }),
                    known: before->known,
                    data: before->data,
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
            detached,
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

    /// Splits off half of this memory writer's fraction of its address space's tasks for a task that starts there, naming no allocation.
    pub(crate) proof fn split_tasks(tracked &mut self) -> (tracked tasks: EndedMemoryWriters)
        requires
            old(self).is_kept(),
        ensures
            final(self).is_kept(),
            tasks.is_kept(),
            tasks.address_space() == old(self).address_space(),
            final(self).address_space() == old(self).address_space(),
            final(self).tasks_fraction(old(self).address_space()) + tasks.fraction() == old(
                self,
            ).tasks_fraction(old(self).address_space()),
            tasks.fraction() > 0real,
            final(self).tasks_fraction(old(self).address_space()) > 0real,
            forall|other: Loc|
                other != old(self).address_space() ==> #[trigger] final(self).tasks_fraction(other)
                    == old(self).tasks_fraction(other),
            forall|allocation: AllocationLogsIdentifier|
                #![trigger final(self).has_log(allocation)]
                #![trigger final(self).log(allocation)]
                #![trigger final(self).log_identifier(allocation)]
                #![trigger final(self).is_checkpointed_in(allocation)]
                #![trigger final(self).known_logs(allocation)]
                final(self).has_log(allocation) == old(self).has_log(allocation) && final(self).log(
                    allocation,
                ) == old(self).log(allocation) && final(self).log_identifier(allocation) == old(
                    self,
                ).log_identifier(allocation) && final(self).is_checkpointed_in(allocation) == old(
                    self,
                ).is_checkpointed_in(allocation) && final(self).known_logs(allocation) == old(
                    self,
                ).known_logs(allocation),
            final(self).own == old(self).own,
            forall|attachment: AttachmentName| #[trigger]
                final(self).has_joined_detached(attachment) == old(self).has_joined_detached(
                    attachment,
                ),
    {
        let home = self.home;
        let tracked mut bundle = self.bundles.tracked_remove(home);
        let before = bundle.piece.value();
        let tracked mut held = Resource::create_unit(home);
        vstd::modes::tracked_swap(&mut bundle.piece, &mut held);
        let half = before->fraction / 2real;
        let kept = TaskShares::Value {
            fraction: half,
            names: before->names,
            known: before->known,
            data: before->data,
        };
        let given = TaskShares::Value {
            fraction: before->fraction - half,
            names: Set::empty(),
            known: Set::empty(),
            data: before->data,
        };
        held.validate();
        assert(kept.is_sound());
        assert(given.is_sound());
        assert(kept->names.disjoint(given->names));
        assert(kept->names.union(given->names) =~= before->names);
        assert(kept->known.union(given->known) =~= before->known);
        assert(before == TaskShares::op(kept, given));
        let tracked (kept_piece, given_piece) = held.split(kept, given);
        bundle.piece = kept_piece;
        self.bundles.tracked_insert(home, bundle);
        let tracked tasks = EndedMemoryWriters {
            piece: given_piece,
            ended: Map::tracked_empty(),
            ended_present: Map::tracked_empty(),
        };
        assert(tasks.ended_present.dom() =~= tasks.ended.dom());
        assert(tasks.piece.value()->names =~= tasks.ended.dom().union(Set::<WriterName>::empty()));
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
            ).alone->Some_0.logs.contains(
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
        tasks
    }

    /// Ends the memory writer with its task in hand and returns the release of a hand-over: the memory writers that ended with it or into it.
    pub(crate) proof fn into_ended(tracked self) -> (tracked ended: (
        EndedMemoryWriters,
        Map<Loc, EndedMemoryWriters>,
        Map<AttachmentName, EndedAttachment>,
    ))
        requires
            self.is_kept(),
        ensures
            forall|allocation: AllocationLogsIdentifier| #[trigger]
                self.has_log(allocation) ==> ended.0.log_in(self.name(), allocation) is Some
                    && ended.0.log_in(self.name(), allocation)->Some_0.identifier
                    == self.log_identifier(allocation) && ended.0.log_in(
                    self.name(),
                    allocation,
                )->Some_0.entries == self.log(allocation)@,
            forall|name: AttachmentName| #[trigger]
                ended.2.contains_key(name) == self.has_joined_detached(name),
            forall|name: AttachmentName| #[trigger]
                ended.2.contains_key(name) ==> ended.2.index(name).is_kept() && ended.2.index(
                    name,
                ).name() == name,
            forall|address_space: Loc|
                address_space != self.address_space() ==> #[trigger] ended.1.contains_key(
                    address_space,
                ) || self.tasks_fraction(address_space) == 0real,
            !ended.1.contains_key(self.address_space()),
            ended.0.is_kept(),
            ended.0.address_space() == self.address_space(),
            ended.0.fraction() == self.tasks_fraction(self.address_space()),
            forall|address_space: Loc| #[trigger]
                ended.1.contains_key(address_space) ==> ended.1.index(address_space).is_kept()
                    && ended.1.index(address_space).address_space() == address_space
                    && ended.1.index(address_space).fraction() == self.tasks_fraction(
                    address_space,
                ),
            forall|address_space: Loc|
                address_space != self.address_space() && self.tasks_fraction(address_space) > 0real
                    ==> #[trigger] ended.1.contains_key(address_space),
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
            detached,
            known,
            checkpointed,
        } = self;
        let tracked mut bundle = bundles.tracked_remove(home);
        bundle.ended.tracked_insert(name, own);
        bundle.ended_present.tracked_insert(name, present);
        assert(bundle.ended_present.dom() =~= bundle.ended.dom());
        assert(bundle.piece.value()->names =~= bundle.ended.dom().union(Set::empty()));
        assert forall|address_space: Loc| #[trigger]
            bundles.contains_key(address_space) implies bundles.index(address_space).is_kept()
            && bundles.index(address_space).address_space() == address_space && bundles.index(
            address_space,
        ).fraction() == self.tasks_fraction(address_space) by {
            assert(self.bundles.contains_key(address_space));
            assert(self.beside(address_space) =~= Set::<WriterName>::empty());
        }
        assert forall|address_space: Loc|
            address_space != home && self.tasks_fraction(address_space)
                > 0real implies #[trigger] bundles.contains_key(address_space) by {}
        (bundle, bundles, detached)
    }

    /// Joins memory writers that ended, as the acquire of a hand-over, with their fraction of their address space's tasks and their logs.
    pub(crate) proof fn join_ended(tracked &mut self, tracked ended: EndedMemoryWriters)
        requires
            old(self).is_kept(),
            ended.is_kept(),
        ensures
            final(self).is_kept(),
            final(self).address_space() == old(self).address_space(),
            final(self).tasks_fraction(ended.address_space()) == old(self).tasks_fraction(
                ended.address_space(),
            ) + ended.fraction(),
            final(self).tasks_fraction(ended.address_space()) <= 1real,
            ended.fraction() > 0real,
            forall|other: Loc|
                other != ended.address_space() ==> #[trigger] final(self).tasks_fraction(other)
                    == old(self).tasks_fraction(other),
            forall|allocation: AllocationLogsIdentifier|
                #![trigger final(self).has_log(allocation)]
                #![trigger final(self).log(allocation)]
                #![trigger final(self).log_identifier(allocation)]
                #![trigger final(self).known_logs(allocation)]
                final(self).has_log(allocation) == old(self).has_log(allocation) && final(self).log(
                    allocation,
                ) == old(self).log(allocation) && final(self).log_identifier(allocation) == old(
                    self,
                ).log_identifier(allocation) && final(self).known_logs(allocation) == old(
                    self,
                ).known_logs(allocation),
            forall|attachment: AttachmentName| #[trigger]
                final(self).has_joined_detached(attachment) == old(self).has_joined_detached(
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

    /// Shows that this memory writer's own fraction of tasks is positive and that its fraction of the tasks' address space plus theirs is at most 1.
    pub(crate) proof fn lemma_membership_fraction_is_bounded(
        tracked &mut self,
        tracked tasks: &EndedMemoryWriters,
    )
        requires
            old(self).is_kept(),
            tasks.is_kept(),
        ensures
            *final(self) == *old(self),
            0real < old(self).tasks_fraction(old(self).address_space()),
            0real < tasks.fraction(),
            old(self).tasks_fraction(tasks.address_space()) + tasks.fraction() <= 1real,
    {
        let address_space = tasks.piece.loc();
        if self.bundles.contains_key(address_space) {
            let tracked mut bundle = self.bundles.tracked_remove(address_space);
            bundle.piece.validate_2(&tasks.piece);
            self.bundles.tracked_insert(address_space, bundle);
            assert(self.bundles =~= old(self).bundles);
        } else {
            tasks.piece.validate();
        }
    }

    /// Joins the detach of an attachment, as the acquire of its hand-over after the last core's invalidate, naming no allocation.
    pub(crate) proof fn join_detached(tracked &mut self, tracked ended: EndedAttachment)
        requires
            old(self).is_kept(),
            ended.is_kept(),
        ensures
            final(self).is_kept(),
            final(self).address_space() == old(self).address_space(),
            forall|other: Loc| #[trigger]
                final(self).tasks_fraction(other) == old(self).tasks_fraction(other),
            forall|allocation: AllocationLogsIdentifier|
                #![trigger final(self).has_log(allocation)]
                #![trigger final(self).log(allocation)]
                #![trigger final(self).log_identifier(allocation)]
                #![trigger final(self).known_logs(allocation)]
                final(self).has_log(allocation) == old(self).has_log(allocation) && final(self).log(
                    allocation,
                ) == old(self).log(allocation) && final(self).log_identifier(allocation) == old(
                    self,
                ).log_identifier(allocation) && final(self).known_logs(allocation) == old(
                    self,
                ).known_logs(allocation),
            forall|attachment: AttachmentName| #[trigger]
                final(self).has_joined_detached(attachment) == (old(self).has_joined_detached(
                    attachment,
                ) || attachment == ended.name()),
            forall|allocation: AllocationLogsIdentifier|
                !#[trigger] final(self).is_checkpointed_in(allocation),
    {
        self.detached.tracked_insert(ended.name(), ended);
        self.checkpointed = Set::empty();
    }
}

/// Whether this is all of the ownership and each of its attachments ended to it or is into an address space all of whose tasks the memory writer is.
pub(crate) open spec fn is_alone_with(writer: MemoryWriter, ownership: OwnershipShare) -> bool {
    // The tasks that ended into the memory writer count among its tasks.
    &&& ownership.fraction() == 1real
    &&& forall|attachment: AttachmentName| #[trigger]
        ownership.attachments().contains(attachment) ==> ownership.ended().contains(attachment)
            || writer.tasks_fraction(attachment.tag.address_space) == 1real
}

/// Whether each attachment that ended into the ownership is one of the allocation.
pub(crate) open spec fn is_ended_in(
    ownership: OwnershipShare,
    allocation: AllocationLogsIdentifier,
) -> bool {
    forall|name: AttachmentName| #[trigger]
        ownership.ended().contains(name) ==> name.tag.allocation == allocation
}

/// Whether the memory writer's last step in the allocation was made alone, and saw every attachment that ended into the ownership as ended.
pub(crate) open spec fn is_undisturbed(
    writer: MemoryWriter,
    ownership: OwnershipShare,
    allocation: AllocationLogsIdentifier,
) -> bool {
    &&& writer.is_checkpointed_in(allocation)
    &&& ownership.ended().subset_of(writer.alone_ended(allocation))
}

/// The write logs of one allocation from its creation to its free, with the evidence of who made each log, which every core opens for one step.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) tracked struct AllocationLogs {
    pub(crate) tracked core: LogCore,
    /// The logs whose memory writer has not found them closed yet.
    pub(crate) tracked present: GhostMapAuth<MemoryWriterIdentifier, Loc>,
    /// Each such log's entry in its memory writer's own logs.
    pub(crate) tracked own: Map<
        MemoryWriterIdentifier,
        GhostPointsTo<AllocationLogsIdentifier, OwnLog>,
    >,
    /// The evidence that each such log's memory writer is one of the tasks of its address space.
    pub(crate) tracked writer_evidence: Map<MemoryWriterIdentifier, Resource<TaskShares>>,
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
    pub(crate) ghost root: Loc,
    /// The first attachment ever made of the allocation, when one was made: before it, no log began.
    pub(crate) ghost first_attachment: Option<AttachmentName>,
    /// Every log of the allocation that has ended, each known in full.
    pub(crate) tracked closed: KnownLogs,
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

    /// Every attachment ever made of the allocation, ended ones too.
    pub(crate) closed spec fn attachments_made(&self) -> Set<AttachmentName> {
        self.attachments@.dom()
    }

    /// Whether the attachment is still attached.
    pub(crate) closed spec fn is_attached(&self, attachment: AttachmentName) -> bool {
        self.attachments@.contains_key(attachment) && self.attachments@.index(attachment)
    }

    /// How many entries of each log the last step made alone came after: what a log that begins later counts.
    pub(crate) closed spec fn counted_alone(&self) -> WriterEventCounts {
        self.core.whole_counts
    }

    /// Whether the evidence beside a log is of that log and of its memory writer.
    pub(crate) closed spec fn tokens_hold(&self, log: MemoryWriterIdentifier) -> bool {
        &&& self.own.index(log).key() == self.id()
        &&& self.own.index(log).id() == self.writer.index(log).tag
        &&& self.own.index(log).value().identifier == log
        &&& self.present@.index(log) == self.writer.index(log).tag
        &&& self.writer_evidence.contains_key(log)
        &&& self.writer_evidence.index(log).value() == TaskShares::knows(self.writer.index(log))
        &&& self.writer_evidence.index(log).loc() == self.begin_attachment.index(
            log,
        ).tag.address_space
        &&& self.attachments@.contains_key(self.begin_attachment.index(log))
        &&& self.core.logs().contains_key(log)
        &&& self.begun_at.index(log) < self.begun
        &&& adds_only_checkpoints(self.own.index(log).value().entries, self.core.logs().index(log)@)
        &&& !(WriterEventLog(self.own.index(log).value().entries)).is_closed()
    }

    /// Whether what a memory writer's last step saw, when made alone, still says which logs began after it.
    pub(crate) closed spec fn record_holds(&self, log: MemoryWriterIdentifier) -> bool {
        let seen = self.own.index(log).value().alone->Some_0;
        self.own.index(log).value().alone is Some ==> {
            &&& seen.begun <= self.begun
            &&& forall|other: MemoryWriterIdentifier| #[trigger]
                seen.logs.contains(other) ==> self.core.logs().contains_key(other)
            &&& forall|other: MemoryWriterIdentifier|
                seen.logs.contains(other) && #[trigger] self.own.dom().contains(other)
                    ==> self.begun_at.index(other) < seen.begun
            &&& forall|attachment: AttachmentName| #[trigger]
                seen.ended_attachments.contains(attachment) ==> self.attachments@.contains_key(
                    attachment,
                ) && !self.attachments@.index(attachment)
            &&& forall|other: MemoryWriterIdentifier| #[trigger]
                self.own.dom().contains(other) && self.begun_at.index(other) >= seen.begun
                    ==> !seen.ended_attachments.contains(self.begin_attachment.index(other))
            &&& forall|other: MemoryWriterIdentifier| #[trigger]
                self.core.open_logs().contains(other) && other != log ==> self.begun_at.index(other)
                    >= seen.begun
            &&& self.core.logs().index(log)@ != self.own.index(log).value().entries ==> exists|
                other: MemoryWriterIdentifier,
            | #[trigger]
                self.core.open_logs().contains(other) && other != log
        }
    }

    /// Whether the proof values agree with each other; an implementation keeps this as the invariant's predicate.
    pub(crate) closed spec fn is_kept(&self) -> bool {
        &&& self.core.is_well_formed()
        &&& self.anchor.value() == (OwnershipShares::Value {
            fraction: 0.5real,
            names: Set::empty(),
            known: self.attachments@.dom(),
            data: Some(self.core.data),
        })
        &&& forall|attachment: AttachmentName| #[trigger]
            self.attachments@.contains_key(attachment) ==> attachment.tag.allocation == self.id()
                && attachment.tag.serial < self.next_attachment
        &&& self.present@.dom() == self.own.dom()
        &&& forall|log: MemoryWriterIdentifier| #[trigger]
            self.core.open_logs().contains(log) ==> self.own.dom().contains(log)
        &&& forall|log: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(log) ==> self.tokens_hold(log) && self.record_holds(log)
        &&& match self.non_coherent {
            Some(attachment) => self.attachments@.contains_key(attachment)
                && attachment.tag.coherence is NonCoherent,
            None => has_only_coherent_writes(self.core.logs()),
        }
        &&& self.closed.id() == self.core.primitive.logs.id()
        &&& self.closed.has_no_start()
        &&& forall|log: MemoryWriterIdentifier| #[trigger]
            self.closed@.contains_key(log) ==> self.closed@.index(log).is_closed()
        &&& forall|log: MemoryWriterIdentifier| #[trigger]
            self.core.logs().contains_key(log) && !self.core.open_logs().contains(log)
                ==> self.closed@.contains_key(log)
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
        root: Loc,
        allocation: MemoryAllocationIdentifier,
        policy: spec_fn(ByteValue) -> bool,
        access_ordering: AccessOrdering,
    ) -> (tracked made: (Self, OwnershipShare))
        ensures
            made.0.is_kept(),
            made.0.id().root == root,
            made.0.data() == made.1.data(),
            made.0.attachments_made() == Set::<AttachmentName>::empty(),
            made.1.is_kept(),
            made.1.id() == made.0.id().ownership,
            made.1.fraction() == 1real,
            made.1.attachments() == Set::<AttachmentName>::empty(),
            made.1.ended() == Set::<AttachmentName>::empty(),
            made.1.data() == (PolicyData {
                allocation,
                policy_epoch: 0,
                policy: WriterPolicy {
                    allows: policy,
                    access_ordering,
                    policy_starting_values: allocation.initial_values(),
                },
            }),
    {
        let data = PolicyData {
            allocation,
            policy_epoch: 0,
            policy: WriterPolicy {
                allows: policy,
                access_ordering,
                policy_starting_values: allocation.initial_values(),
            },
        };
        let tracked core = LogCore::new(data);
        let tracked closed = core.primitive.logs.no_known_logs();
        let tracked (present, _) = GhostMapAuth::<MemoryWriterIdentifier, Loc>::new(Map::empty());
        let tracked (attachments, _) = GhostMapAuth::<AttachmentName, bool>::new(Map::empty());
        let half = OwnershipShares::Value {
            fraction: 0.5real,
            names: Set::empty(),
            known: Set::empty(),
            data: Some(data),
        };
        let whole = OwnershipShares::Value {
            fraction: 1real,
            names: Set::empty(),
            known: Set::empty(),
            data: Some(data),
        };
        let tracked resource = Resource::alloc(whole);
        assert(half.is_sound());
        assert(half->names.disjoint(half->names));
        assert(half->names.union(half->names) =~= whole->names);
        assert(half->known.union(half->known) =~= whole->known);
        assert(whole == OwnershipShares::op(half, half));
        let tracked (anchor, share) = resource.split(half, half);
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
            closed,
        };
        assert(logs.attachments@.dom() =~= Set::<AttachmentName>::empty());
        assert(logs.present@.dom() =~= logs.own.dom());
        let tracked made = OwnershipShare { share, ended: Map::tracked_empty() };
        assert(made.ended() =~= Set::<AttachmentName>::empty());
        (logs, made)
    }

    /// Shows that a fraction of the allocation's ownership agrees with the logs on the policy, and is at most all of the ownership.
    pub(crate) proof fn lemma_ownership_agrees(
        tracked &mut self,
        tracked ownership: &OwnershipShare,
    )
        requires
            old(self).is_kept(),
            ownership.is_kept(),
            ownership.id() == old(self).id().ownership,
        ensures
            *final(self) == *old(self),
            ownership.data() == final(self).data(),
            ownership.fraction() <= 1real,
            ownership.fraction() == 1real ==> final(self).attachments_made().subset_of(
                ownership.attachments(),
            ),
    {
        self.anchor.validate_2(&ownership.share);
        let joined = OwnershipShares::op(self.anchor.value(), ownership.share.value());
        assert(joined.valid());
        assert(joined->names =~= ownership.share.value()->names);
        if ownership.fraction() == 1real {
            assert(joined->fraction == 1real);
            assert forall|attachment: AttachmentName| #[trigger]
                self.attachments@.contains_key(attachment) implies ownership.attachments().contains(
                attachment,
            ) by {
                assert(joined->known.contains(attachment));
            }
        }
    }

    /// Shows that two fractions of the allocation's ownership add to at most all of it.
    pub(crate) proof fn lemma_fractions_are_bounded(
        tracked &mut self,
        tracked ownership: &mut OwnershipShare,
        tracked other: &OwnershipShare,
    )
        requires
            old(self).is_kept(),
            old(ownership).is_kept(),
            other.is_kept(),
            old(ownership).id() == old(self).id().ownership,
            other.id() == old(self).id().ownership,
        ensures
            final(self).is_kept(),
            final(self).id() == old(self).id(),
            final(self).core == old(self).core,
            final(ownership).is_kept(),
            final(ownership).id() == old(ownership).id(),
            final(ownership).fraction() == old(ownership).fraction(),
            final(ownership).attachments() == old(ownership).attachments(),
            final(ownership).ended == old(ownership).ended,
            final(ownership).data() == old(ownership).data(),
            old(ownership).fraction() + other.fraction() <= 1real,
            final(self).attachments_made() == old(self).attachments_made(),
    {
        let tracked mut anchor = Resource::create_unit(self.anchor.loc());
        vstd::modes::tracked_swap(&mut self.anchor, &mut anchor);
        let tracked mut share = Resource::create_unit(ownership.share.loc());
        vstd::modes::tracked_swap(&mut ownership.share, &mut share);
        let kept = anchor.value();
        let given = share.value();
        let tracked mut whole = anchor.join(share);
        whole.validate();
        whole.validate_2(&other.share);
        let tracked (anchor, share) = whole.split(kept, given);
        self.anchor = anchor;
        ownership.share = share;
        assert forall|log: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(log) implies self.tokens_hold(log) && self.record_holds(
            log,
        ) by {
            assert(old(self).tokens_hold(log) && old(self).record_holds(log));
        }
    }

    /// Attaches the allocation to an address space, after which every task of that address space is a writer of it, with no log changed.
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
            final(self).counted_alone() == old(self).counted_alone(),
            final(self).core == old(self).core,
            old(self).first_attachment is None ==> final(self).attachments_made()
                == set![attachment.name()],
    {
        // One task attaches while others may run; the attach counts nothing, so a log that begins through it comes after the last step made alone.
        let allocation = self.id();
        let tag = AttachmentFacts {
            address_space,
            coherence,
            allocation,
            serial: self.next_attachment,
            fractions,
            identity,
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
                }
            };
        let name = Name { number, tag };
        held.validate();
        // The logs keep the evidence that the attachment exists.
        lemma_evidence_keeps_every_other_holder(after, name);
        let tracked evidence = held.duplicate_previous(OwnershipShares::knows(name));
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
        assert forall|log: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(log) implies self.tokens_hold(log) && self.record_holds(
            log,
        ) by {
            assert(old(self).tokens_hold(log) && old(self).record_holds(log));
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
            fraction: 0.5real,
            names: Set::empty(),
            known: self.attachments@.dom(),
            data: Some(self.core.data),
        }));
        Attachment { live }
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
            has_stepped_to(
                *final(writer),
                *old(writer),
                old(self).id(),
                is_alone_with(*old(writer), *final(ownership)),
                final(ownership).ended(),
                final(writer).log(old(self).id())@,
            ),
            forall|other: MemoryWriterIdentifier|
                other != final(writer).log_identifier(old(self).id()) ==> #[trigger] count(
                    final(writer).log(old(self).id()).counts(),
                    other,
                ) == 0,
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
        self.observe_checkpoint(writer, &attachment, &*ownership);
        let log = writer.own@.index(allocation).identifier;
        let contents = self.core.logs().index(log);
        assert(contents == writer.log(allocation));
        assert forall|other: MemoryWriterIdentifier| other != log implies #[trigger] count(
            contents.counts(),
            other,
        ) == 0 by {
            assert(!self.core.logs().contains_key(other));
            let at = last_checkpoint(contents@);
            if at >= 0 {
                lemma_last_checkpoint_is_in(contents@);
                assert(self.core.logs().contains_key(log) && 0 <= at < contents@.len());
                assert(checkpoint_count(contents@[at], other) == count(contents.counts(), other));
                if checkpoint_count(self.core.logs().index(log)@[at], other) > 0 {
                    assert(self.core.logs().contains_key(other));
                }
            }
        }
        attachment
    }

    /// Detaches an attachment after each core's invalidate and returns the release of a hand-over, which whoever wants to be alone joins.
    pub(crate) proof fn detach(tracked &mut self, tracked attachment: Attachment) -> (tracked ended:
        EndedAttachment)
        requires
            old(self).is_kept(),
            attachment.is_kept(),
            attachment.allocation() == old(self).id(),
        ensures
            final(self).is_kept(),
            final(self).id() == old(self).id(),
            ended.is_kept(),
            ended.name() == attachment.name(),
            final(self).data() == old(self).data(),
            final(self).counted_alone() == old(self).counted_alone(),
            final(self).attachments_made() == old(self).attachments_made(),
    {
        // No write or read through the attachment is accepted from here on.
        let tracked Attachment { mut live } = attachment;
        live.agree(&self.attachments);
        live.update(&mut self.attachments, false);
        assert(self.attachments@.dom() =~= old(self).attachments@.dom());
        assert forall|log: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(log) implies self.tokens_hold(log) && self.record_holds(
            log,
        ) by {
            assert(old(self).tokens_hold(log) && old(self).record_holds(log));
        }
        EndedAttachment { ended: live }
    }
}

/// Shows that the latest checkpoint of entries, when there is one, is an index of a checkpoint among them.
pub(crate) proof fn lemma_last_checkpoint_is_in(entries: Seq<WriterEvent>)
    ensures
        last_checkpoint(entries) >= 0 ==> last_checkpoint(entries) < entries.len()
            && entries[last_checkpoint(entries)] is Checkpoint,
        last_checkpoint(entries) >= -1,
    decreases entries.len(),
{
    if entries.len() > 0 && !(entries.last() is Checkpoint) {
        lemma_last_checkpoint_is_in(entries.drop_last());
    }
}

/// Whether every log of the earlier logs is in the later ones and no shorter, with only checkpoints and a close added to each but one.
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
    /// Whether these are the earlier logs after a step that changed only the current log and added only checkpoints and closes to other logs.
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
                || before.core.open_logs().contains(log)
        &&& self.core.open_logs().contains(current)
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
                    && self.record_holds(log),
            forall|attachment: AttachmentName| #[trigger]
                self.attachments@.contains_key(attachment) ==> attachment.tag.allocation
                    == self.id() && attachment.tag.serial < self.next_attachment,
    {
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
                self.own.index(log).value().entries,
                before.core.logs().index(log)@,
                self.core.logs().index(log)@,
            );
            if self.own.index(log).value().alone is Some {
                let seen = self.own.index(log).value().alone->Some_0;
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
                        >= seen.begun implies !seen.ended_attachments.contains(
                    self.begin_attachment.index(other),
                ) by {
                    if other == current && !before.core.open_logs().contains(current) {
                        if seen.ended_attachments.contains(self.begin_attachment.index(other)) {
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
                    self.core.open_logs().contains(other) && other
                        != log implies self.begun_at.index(other) >= seen.begun by {
                    if other == current && !before.core.open_logs().contains(current) {
                    } else {
                        assert(before.core.open_logs().contains(other));
                        assert(before.own.dom().contains(other));
                    }
                }
                assert(self.core.open_logs().contains(current) && current != log);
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
    pub(crate) proof fn lemma_alone_saw_attachments_made(
        tracked &self,
        tracked writer: &MemoryWriter,
    )
        requires
            self.is_kept(),
            writer.is_kept(),
            writer.is_checkpointed_in(self.id()),
        ensures
            writer.alone_ended(self.id()).subset_of(self.attachments_made()),
    {
        assert(writer.is_checkpointed_with(self.id()));
        self.lemma_own_log(writer);
    }

    /// The memory writer finds that its log was ended by another, with no step of its own, and lets go of it.
    pub(crate) proof fn drop_closed_log(tracked &mut self, tracked writer: &mut MemoryWriter)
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
            final(self).closed == old(self).closed,
            final(writer).own@ == old(writer).own@.remove(old(self).id()),
            final(writer).own.id() == old(writer).own.id(),
            final(writer).number == old(writer).number,
            final(writer).home == old(writer).home,
            final(writer).bundles == old(writer).bundles,
            final(writer).detached == old(writer).detached,
            final(writer).known == old(writer).known,
            final(writer).checkpointed == old(writer).checkpointed.remove(old(self).id()),
    {
        let allocation = self.id();
        let log = writer.own@.index(allocation).identifier;
        self.lemma_own_log(writer);
        let tracked entry = self.own.tracked_remove(log);
        writer.own.delete_points_to(entry);
        let tracked present = writer.present.tracked_remove(allocation);
        self.present.delete_points_to(present);
        writer.checkpointed = writer.checkpointed.remove(allocation);
        assert(self.present@.dom() =~= self.own.dom());
        assert(writer.present.dom() =~= writer.own@.dom());
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(other) implies self.tokens_hold(other) && self.record_holds(
            other,
        ) by {
            assert(old(self).own.dom().contains(other));
            assert(old(self).tokens_hold(other) && old(self).record_holds(other));
            if self.own.index(other).value().alone is Some {
                let seen = self.own.index(other).value().alone->Some_0;
                assert forall|more: MemoryWriterIdentifier|
                    seen.logs.contains(more) && #[trigger] self.own.dom().contains(
                        more,
                    ) implies self.begun_at.index(more) < seen.begun by {
                    assert(old(self).own.dom().contains(more));
                }
                assert forall|more: MemoryWriterIdentifier| #[trigger]
                    self.own.dom().contains(more) && self.begun_at.index(more)
                        >= seen.begun implies !seen.ended_attachments.contains(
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
            final(self).core.whole_counts == old(self).core.whole_counts,
            final(self).attachments == old(self).attachments,
            final(self).anchor == old(self).anchor,
            final(self).non_coherent == old(self).non_coherent,
            final(self).root == old(self).root,
            final(self).first_attachment == old(self).first_attachment,
            final(self).closed == old(self).closed,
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
                ).identifier || old(self).core.logs().contains_key(other),
            final(self).core.open_logs().contains(
                final(writer).own@.index(old(self).id()).identifier,
            ),
            final(self).core.logs().index(final(writer).own@.index(old(self).id()).identifier)@
                == final(writer).own@.index(old(self).id()).entries,
            final(writer).own@.index(old(self).id()).entries.len() == 1,
            final(writer).own@.index(old(self).id()).entries[0] is Checkpoint,
            final(writer).own@.index(old(self).id()).entries[0] == begin_of_log(
                old(self).core.whole_counts,
                old(self).core.data.policy_epoch,
            ),
            (WriterEventLog(final(writer).own@.index(old(self).id()).entries)).fraction()
                == 0.5real,
            final(writer).own@.index(old(self).id()).alone is None,
            forall|other: MemoryWriterIdentifier| #[trigger]
                final(self).core.open_logs().contains(other) ==> final(self).core.logs().index(
                    other,
                ).fraction() != 1real,
            final(writer).own.id() == old(writer).own.id(),
            final(writer).number == old(writer).number,
            final(writer).home == old(writer).home,
            final(writer).bundles == old(writer).bundles,
            final(writer).detached == old(writer).detached,
            final(writer).known == old(writer).known,
            final(writer).checkpointed == old(writer).checkpointed,
    {
        // Its first checkpoint counts what the last step made alone and the attacher came after; a log that was alone gets the checkpoint that ends that time.
        let allocation = self.id();
        let name = attachment.name();
        attachment.live.agree(&self.attachments);
        assert(self.attachments@.contains_key(name));
        let ghost at_first = self.core.logs();
        if exists|other: MemoryWriterIdentifier|
            self.core.open.dom().contains(other) && self.core.primitive.logs@.index(
                other,
            ).fraction() == 1real {
            let other = choose|other: MemoryWriterIdentifier|
                self.core.open.dom().contains(other) && self.core.primitive.logs@.index(
                    other,
                ).fraction() == 1real;
            self.core.end_alone(other);
        } else {
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                at_first.contains_key(other) implies adds_only_checkpoints(
                at_first.index(other)@,
                at_first.index(other)@,
            ) by {
                assert(at_first.index(other)@.take(at_first.index(other)@.len() as int)
                    =~= at_first.index(other)@);
            }
        }
        let ghost middle = self.core.logs();
        // The first checkpoint counts what the latest step made alone came after, and nothing that an attacher followed.
        let counts = self.core.whole_counts;
        let log = self.core.begin_log(counts);
        lemma_adds_only_checkpoints_to_logs_twice(at_first, middle, self.core.logs());
        let first = OwnLog {
            identifier: log,
            entries: seq![begin_of_log(counts, self.core.data.policy_epoch)],
            alone: None,
        };
        let tracked entry = writer.own.insert(allocation, first);
        self.own.tracked_insert(log, entry);
        assert(!self.present@.contains_key(log)) by {
            if self.present@.contains_key(log) {
                assert(old(self).own.dom().contains(log));
                assert(old(self).tokens_hold(log));
            }
        }
        let tracked present = self.present.insert(log, writer.own.id());
        writer.present.tracked_insert(allocation, present);
        // The evidence that the log's memory writer is one of the tasks of the attachment's address space.
        let home = writer.home;
        assert(writer.bundles.contains_key(home));
        let tracked bundle = writer.bundles.tracked_borrow(home);
        bundle.piece.validate();
        assert(bundle.piece.value()->names.contains(writer.name())) by {
            assert(writer.beside(home).contains(writer.name()));
        }
        lemma_evidence_keeps_every_other_holder(bundle.piece.value(), writer.name());
        let tracked evidence = bundle.piece.duplicate_previous(TaskShares::knows(writer.name()));
        self.writer_evidence.tracked_insert(log, evidence);
        self.writer = self.writer.insert(log, writer.name());
        self.begin_attachment = self.begin_attachment.insert(log, name);
        self.begun_at = self.begun_at.insert(log, self.begun);
        self.begun = self.begun + 1;

        assert(self.present@.dom() =~= self.own.dom());
        assert(writer.present.dom() =~= writer.own@.dom());
        assert(self.core.logs().index(log)@.take(1) =~= first.entries);
        lemma_last_checkpoint(Seq::<WriterEvent>::empty(), first.entries[0]);
        assert(Seq::<WriterEvent>::empty().push(first.entries[0]) =~= first.entries);
        assert(others_add_only_checkpoints(old(self).core.logs(), self.core.logs(), log));
        assert(self.is_step_of(*old(self), log)) by {
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                old(self).own.dom().contains(other) implies other != log by {
                assert(old(self).tokens_hold(other));
            }
        }
        self.lemma_step_keeps_others(*old(self), log);
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.core.open_logs().contains(other) implies self.own.dom().contains(other) by {
            if other != log {
                assert(old(self).core.open_logs().contains(other));
            }
        }
        assert(self.tokens_hold(log));
        assert(self.record_holds(log));
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(other) implies self.tokens_hold(other) && self.record_holds(
            other,
        ) by {}
        assert forall|other: AllocationLogsIdentifier| #[trigger]
            writer.checkpointed.contains(other) implies writer.is_checkpointed_with(other) by {
            assert(old(writer).is_checkpointed_with(other));
            assert(other != allocation);
        }
    }
}

impl AllocationLogs {
    /// Shows that nobody added to the log of a memory writer whose last step was made alone, when it is alone now and nothing ended into it since.
    pub(crate) proof fn lemma_undisturbed(
        tracked &mut self,
        tracked writer: &MemoryWriter,
        tracked ownership: &OwnershipShare,
    )
        requires
            old(self).is_kept(),
            writer.is_kept(),
            ownership.is_kept(),
            ownership.id() == old(self).id().ownership,
            is_undisturbed(*writer, *ownership, old(self).id()),
            is_alone_with(*writer, *ownership),
        ensures
            *final(self) == *old(self),
            final(self).core.logs().index(writer.own@.index(old(self).id()).identifier)@
                == writer.own@.index(old(self).id()).entries,
            final(self).core.open_logs().contains(writer.own@.index(old(self).id()).identifier),
    {
        // Whoever began a log after that step did so through an attachment that had not ended, in an address space whose tasks the writer is not all of.
        let allocation = self.id();
        let log = writer.own@.index(allocation).identifier;
        assert(writer.is_checkpointed_with(allocation));
        self.lemma_own_log(writer);
        self.lemma_ownership_agrees(ownership);
        let seen = writer.own@.index(allocation).alone->Some_0;
        if self.core.logs().index(log)@ != writer.own@.index(allocation).entries {
            let other = choose|other: MemoryWriterIdentifier| #[trigger]
                self.core.open_logs().contains(other) && other != log;
            assert(self.own.dom().contains(other));
            assert(self.tokens_hold(other));
            assert(self.begun_at.index(other) >= seen.begun);
            let begin = self.begin_attachment.index(other);
            let address_space = begin.tag.address_space;
            assert(self.attachments@.contains_key(begin));
            assert(self.attachments_made().contains(begin));
            assert(ownership.attachments().contains(begin));
            if ownership.ended().contains(begin) {
                assert(seen.ended_attachments.contains(begin));
                assert(false);
            } else {
                assert(writer.tasks_fraction(address_space) == 1real);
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
            assert(self.core.logs().index(log).is_closed());
            assert(false);
        }
    }

    /// Puts the memory writer's log as it is now into the memory writer's own entry of it, with what the step saw when made alone.
    proof fn record_own_log(
        tracked &mut self,
        tracked writer: &mut MemoryWriter,
        alone: Option<AloneStep>,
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
            final(self).closed == old(self).closed,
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
                    entries: old(self).core.logs().index(
                        old(writer).own@.index(old(self).id()).identifier,
                    )@,
                    alone,
                },
            ),
            final(writer).own.id() == old(writer).own.id(),
            final(writer).number == old(writer).number,
            final(writer).home == old(writer).home,
            final(writer).present == old(writer).present,
            final(writer).bundles == old(writer).bundles,
            final(writer).detached == old(writer).detached,
            final(writer).known == old(writer).known,
            final(writer).checkpointed == old(writer).checkpointed,
    {
        let allocation = self.id();
        let log = writer.own@.index(allocation).identifier;
        let value = OwnLog { identifier: log, entries: self.core.logs().index(log)@, alone };
        let tracked mut entry = self.own.tracked_remove(log);
        entry.update(&mut writer.own, value);
        self.own.tracked_insert(log, entry);
        assert(self.own.dom() =~= old(self).own.dom());
        assert(writer.own@ =~= old(writer).own@.insert(allocation, value));
    }

    /// The memory writer's step is made beside other writers: its log has less than the whole write access from here on.
    pub(crate) proof fn observe_checkpoint_beside(
        tracked &mut self,
        tracked writer: &mut MemoryWriter,
    )
        requires
            old(self).is_kept(),
            old(writer).is_kept(),
            old(writer).own@.contains_key(old(self).id()),
            old(self).core.open_logs().contains(old(writer).own@.index(old(self).id()).identifier),
        ensures
            final(self).is_kept(),
            final(writer).is_kept(),
            final(self).id() == old(self).id(),
            final(self).core.data == old(self).core.data,
            final(self).core.whole_counts == old(self).core.whole_counts,
            final(self).attachments == old(self).attachments,
            final(self).anchor == old(self).anchor,
            final(self).non_coherent == old(self).non_coherent,
            final(self).root == old(self).root,
            final(self).first_attachment == old(self).first_attachment,
            final(self).closed == old(self).closed,
            adds_only_checkpoints_to_logs(old(self).core.logs(), final(self).core.logs()),
            adds_no_write(old(self).core.logs(), final(self).core.logs()),
            final(self).core.logs().dom() == old(self).core.logs().dom(),
            final(writer).own@ == old(writer).own@.insert(
                old(self).id(),
                OwnLog {
                    identifier: old(writer).own@.index(old(self).id()).identifier,
                    entries: final(self).core.logs().index(
                        old(writer).own@.index(old(self).id()).identifier,
                    )@,
                    alone: None,
                },
            ),
            adds_only_checkpoints(
                old(writer).own@.index(old(self).id()).entries,
                final(writer).own@.index(old(self).id()).entries,
            ),
            final(self).core.open_logs().contains(
                old(writer).own@.index(old(self).id()).identifier,
            ),
            final(self).core.logs().index(
                old(writer).own@.index(old(self).id()).identifier,
            ).fraction() != 1real,
            final(writer).own.id() == old(writer).own.id(),
            final(writer).number == old(writer).number,
            final(writer).home == old(writer).home,
            final(writer).bundles == old(writer).bundles,
            final(writer).detached == old(writer).detached,
            final(writer).known == old(writer).known,
            final(writer).checkpointed == old(writer).checkpointed.remove(old(self).id()),
    {
        let allocation = self.id();
        let log = writer.own@.index(allocation).identifier;
        self.lemma_own_log(writer);
        let ghost at_first = self.core.logs();
        if self.core.logs().index(log).fraction() == 1real {
            self.core.end_alone(log);
        } else {
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                at_first.contains_key(other) implies adds_only_checkpoints(
                at_first.index(other)@,
                at_first.index(other)@,
            ) by {
                assert(at_first.index(other)@.take(at_first.index(other)@.len() as int)
                    =~= at_first.index(other)@);
            }
        }
        let ghost middle = *self;
        self.record_own_log(writer, None);
        writer.checkpointed = writer.checkpointed.remove(allocation);
        let entries = self.core.logs().index(log)@;
        assert(old(self).tokens_hold(log));
        lemma_adds_only_checkpoints_twice(
            old(writer).own@.index(allocation).entries,
            at_first.index(log)@,
            entries,
        );
        assert(entries.take(entries.len() as int) =~= entries);
        assert(self.core.logs().dom() =~= old(self).core.logs().dom()) by {
            assert forall|other: MemoryWriterIdentifier|
                self.core.logs().contains_key(other) implies at_first.contains_key(other) by {
                if self.core.logs().index(log).fraction() != at_first.index(log).fraction() {
                }
            }
        }
        assert(self.is_step_of(*old(self), log));
        self.lemma_step_keeps_others(*old(self), log);
        assert(self.tokens_hold(log));
        assert(self.record_holds(log));
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(other) implies self.tokens_hold(other) && self.record_holds(
            other,
        ) by {}
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.core.open_logs().contains(other) implies self.own.dom().contains(other) by {
            assert(old(self).core.open_logs().contains(other));
        }
        assert(writer.present.dom() =~= writer.own@.dom());
        assert forall|other: AllocationLogsIdentifier| #[trigger]
            writer.checkpointed.contains(other) implies writer.is_checkpointed_with(other) by {
            assert(old(writer).is_checkpointed_with(other));
        }
    }

    /// Observes a checkpoint made alone, which ends every other log and gives the memory writer's own log the whole write access.
    pub(crate) proof fn observe_checkpoint_alone(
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
            is_alone_with(*old(writer), *ownership),
            old(writer).own@.contains_key(old(self).id()),
            old(self).core.open_logs().contains(old(writer).own@.index(old(self).id()).identifier),
        ensures
            final(self).is_kept(),
            final(writer).is_kept(),
            final(self).id() == old(self).id(),
            final(self).core.data == old(self).core.data,
            final(self).core.whole_counts == old(self).core.whole_counts,
            final(self).attachments == old(self).attachments,
            final(self).anchor == old(self).anchor,
            final(self).non_coherent == old(self).non_coherent,
            final(self).root == old(self).root,
            final(self).first_attachment == old(self).first_attachment,
            adds_only_checkpoints_to_logs(old(self).core.logs(), final(self).core.logs()),
            adds_no_write(old(self).core.logs(), final(self).core.logs()),
            final(self).core.logs().dom() == old(self).core.logs().dom(),
            final(writer).own@.contains_key(old(self).id()),
            final(writer).own@ == old(writer).own@.insert(
                old(self).id(),
                final(writer).own@.index(old(self).id()),
            ),
            final(writer).own@.index(old(self).id()).identifier == old(writer).own@.index(
                old(self).id(),
            ).identifier,
            final(writer).own@.index(old(self).id()).entries == final(self).core.logs().index(
                old(writer).own@.index(old(self).id()).identifier,
            )@,
            final(writer).own@.index(old(self).id()).alone is Some,
            adds_only_checkpoints(
                old(writer).own@.index(old(self).id()).entries,
                final(writer).own@.index(old(self).id()).entries,
            ),
            is_undisturbed(*old(writer), *ownership, old(self).id()) ==> final(writer).own@ == old(
                writer,
            ).own@ && final(writer).known == old(writer).known,
            ownership.ended().subset_of(final(writer).alone_ended(old(self).id())),
            final(self).core.open_logs() == set![old(writer).own@.index(old(self).id()).identifier],
            final(self).core.logs().index(
                old(writer).own@.index(old(self).id()).identifier,
            ).fraction() == 1real,
            final(writer).own.id() == old(writer).own.id(),
            final(writer).number == old(writer).number,
            final(writer).home == old(writer).home,
            final(writer).bundles == old(writer).bundles,
            final(writer).detached == old(writer).detached,
            final(writer).checkpointed == old(writer).checkpointed.insert(old(self).id()),
            forall|other: AllocationLogsIdentifier|
                other != old(self).id() ==> #[trigger] final(writer).known_logs(other) == old(
                    writer,
                ).known_logs(other),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(writer).known_logs(old(self).id()).contains_key(other)
                    ==> final(writer).known_logs(old(self).id()).contains_key(other),
    {
        // When its last step was made alone and nothing ended into it since, nothing changes.
        let allocation = self.id();
        let log = writer.own@.index(allocation).identifier;
        let ghost at_first = self.core.logs();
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
            let entries = writer.own@.index(allocation).entries;
            assert(entries.take(entries.len() as int) =~= entries);
            assert(writer.own@ =~= writer.own@.insert(allocation, writer.own@.index(allocation)));
            assert(writer.checkpointed =~= writer.checkpointed.insert(allocation));
            assert(self.core.open_logs() =~= set![log]) by {
                assert forall|other: MemoryWriterIdentifier|
                    self.core.open_logs().contains(other) implies other == log by {
                    if other != log {
                        assert(self.own.dom().contains(other));
                        assert(self.tokens_hold(other));
                        assert(self.core.logs().contains_key(other) && !self.core.logs().index(
                            other,
                        ).is_closed());
                    }
                }
            }
        } else {
            if self.core.logs().index(log).fraction() != 1real {
                let tracked mut known = if writer.known.contains_key(allocation) {
                    writer.known.tracked_remove(allocation)
                } else {
                    self.core.primitive.logs.no_known_logs()
                };
                let ghost known_before = known@;
                self.core.end_other_logs(log, &mut known, &mut self.closed);
                writer.known.tracked_insert(allocation, known);
                let ghost middle = self.core.logs();
                self.core.begin_alone(log);
                lemma_adds_only_checkpoints_to_logs_twice(at_first, middle, self.core.logs());
            } else {
                assert(self.core.open_logs() =~= set![log]) by {
                    assert forall|other: MemoryWriterIdentifier|
                        self.core.open_logs().contains(other) implies other == log by {
                        if other != log {
                            assert(self.own.dom().contains(other));
                            assert(old(self).tokens_hold(other));
                            assert(self.core.logs().contains_key(other) && !self.core.logs().index(
                                other,
                            ).is_closed());
                        }
                    }
                }
            }
            let seen = AloneStep {
                logs: self.core.logs().dom(),
                ended_attachments: self.attachments@.dom().filter(
                    |attachment: AttachmentName| !self.attachments@.index(attachment),
                ),
                begun: self.begun,
            };
            // Every attachment that ended into the ownership in hand ended before this step, so the step saw it.
            if exists|attachment: AttachmentName|
                ownership.ended().contains(attachment) && !seen.ended_attachments.contains(
                    attachment,
                ) {
                let attachment = choose|attachment: AttachmentName|
                    ownership.ended().contains(attachment) && !seen.ended_attachments.contains(
                        attachment,
                    );
                ownership.ended.tracked_borrow(attachment).ended.agree(&self.attachments);
                assert(false);
            }
            self.record_own_log(writer, Some(seen));
            writer.checkpointed = writer.checkpointed.insert(allocation);
            let entries = self.core.logs().index(log)@;
            lemma_adds_only_checkpoints_twice(
                old(writer).own@.index(allocation).entries,
                at_first.index(log)@,
                entries,
            );
            assert(entries.take(entries.len() as int) =~= entries);
            assert(self.core.logs().dom() =~= old(self).core.logs().dom());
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
                        >= seen.begun implies !seen.ended_attachments.contains(
                    self.begin_attachment.index(other),
                ) by {
                    if other != log {
                        assert(self.tokens_hold(other));
                    }
                }
            }
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                self.own.dom().contains(other) implies self.tokens_hold(other) && self.record_holds(
                other,
            ) by {}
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
                writer.detached.contains_key(attachment) && attachment.tag.allocation == allocation
                    && !seen.ended_attachments.contains(attachment) {
                let attachment = choose|attachment: AttachmentName|
                    writer.detached.contains_key(attachment) && attachment.tag.allocation
                        == allocation && !seen.ended_attachments.contains(attachment);
                writer.detached.tracked_borrow(attachment).ended.agree(&self.attachments);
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
        address_space: name.tag.address_space,
        coherence: name.tag.coherence,
        identity: name.tag.identity,
    }
}

/// The write of the value to the position by the memory writer, through the attachment's bytes, under the policy as it is.
pub(crate) open spec fn write_through(
    data: PolicyData,
    attachment: AttachmentName,
    memory_writer: Loc,
    position: nat,
    value: u8,
) -> ByteValue {
    ByteValue {
        allocation: data.allocation,
        policy_epoch: data.policy_epoch,
        position,
        value,
        attachment: identifier_of(attachment),
        memory_writer,
    }
}

/// The read of the value from the byte by the memory writer through the attachment, as a log entry names it.
pub(crate) open spec fn read_of(
    byte: ByteUnderPolicy,
    value: u8,
    attachment: AttachmentName,
    memory_writer: Loc,
) -> ByteValue {
    ByteValue {
        allocation: byte.allocation,
        policy_epoch: byte.policy_epoch,
        position: byte.position,
        value,
        attachment: identifier_of(attachment),
        memory_writer,
    }
}

/// Whether the later memory writer has the tasks, the ended memory writers and the ended attachments of the earlier one.
pub(crate) open spec fn keeps_evidence(after: MemoryWriter, before: MemoryWriter) -> bool {
    &&& after.address_space() == before.address_space()
    &&& forall|address_space: Loc| #[trigger]
        after.tasks_fraction(address_space) == before.tasks_fraction(address_space)
    &&& forall|attachment: AttachmentName| #[trigger]
        after.has_joined_detached(attachment) == before.has_joined_detached(attachment)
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
        #![trigger after.known_logs(other)]
        #![trigger after.alone_ended(other)]
        other != allocation ==> after.has_log(other) == before.has_log(other) && after.log(other)
            == before.log(other) && after.log_identifier(other) == before.log_identifier(other)
            && after.is_checkpointed_in(other) == before.is_checkpointed_in(other)
            && after.known_logs(other) == before.known_logs(other) && after.alone_ended(other)
            == before.alone_ended(other)
}

/// Whether the later memory writer's log in the allocation is the earlier one after one step, with any checkpoints before the step's own entry.
pub(crate) open spec fn has_stepped_to(
    after: MemoryWriter,
    before: MemoryWriter,
    allocation: AllocationLogsIdentifier,
    alone: bool,
    ended: Set<AttachmentName>,
    entries: Seq<WriterEvent>,
) -> bool {
    // The log begins if there was none, and no checkpoint comes when the writer was alone, is alone, and nothing ended into it between.
    let same_log = before.has_log(allocation) && after.log_identifier(allocation)
        == before.log_identifier(allocation);
    &&& after.has_log(allocation)
    &&& after.is_checkpointed_in(allocation) == alone
    &&& alone ==> ended.subset_of(after.alone_ended(allocation))
    &&& (WriterEventLog(entries)).fraction() == 1real <==> alone
    &&& !(WriterEventLog(entries)).is_closed()
    &&& before.is_checkpointed_in(allocation) && alone && ended.subset_of(
        before.alone_ended(allocation),
    ) ==> same_log && entries == before.log(allocation)@ && after.known_logs(allocation)
        == before.known_logs(allocation)
    &&& same_log ==> adds_only_checkpoints(before.log(allocation)@, entries)
    &&& !same_log ==> adds_only_checkpoints(Seq::empty(), entries)
    &&& forall|other: MemoryWriterIdentifier| #[trigger]
        before.known_logs(allocation).contains_key(other) ==> after.known_logs(
            allocation,
        ).contains_key(other)
}

/// Shows that a memory writer whose own entry of its log in one allocation got one more entry is otherwise as it was.
proof fn lemma_recorded_entry(
    after: MemoryWriter,
    before: MemoryWriter,
    allocation: AllocationLogsIdentifier,
    entry: WriterEvent,
)
    requires
        before.own@.contains_key(allocation),
        after.own@ == before.own@.insert(
            allocation,
            OwnLog {
                identifier: before.own@.index(allocation).identifier,
                entries: before.own@.index(allocation).entries.push(entry),
                alone: before.own@.index(allocation).alone,
            },
        ),
        after.home == before.home,
        after.bundles == before.bundles,
        after.detached == before.detached,
        after.known == before.known,
        after.checkpointed == before.checkpointed,
    ensures
        keeps_evidence(after, before),
        keeps_other_logs(after, before, allocation),
        after.has_log(allocation),
        after.log_identifier(allocation) == before.log_identifier(allocation),
        after.log(allocation)@ == before.log(allocation)@.push(entry),
        after.is_checkpointed_in(allocation) == before.is_checkpointed_in(allocation),
        after.known_logs(allocation) == before.known_logs(allocation),
        after.alone_ended(allocation) == before.alone_ended(allocation),
{
    assert forall|other: AllocationLogsIdentifier| other != allocation implies after.has_log(other)
        == before.has_log(other) && after.log(other) == before.log(other) && after.log_identifier(
        other,
    ) == before.log_identifier(other) && after.is_checkpointed_in(other)
        == before.is_checkpointed_in(other) && after.known_logs(other) == before.known_logs(
        other,
    ) by {}
}

impl AllocationLogs {
    /// The first half of an access step: the memory writer's log begins if it has none, and is alone or beside others as the evidence in hand says.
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
            final(self).core.whole_counts == old(self).core.whole_counts,
            final(self).data() == old(self).data(),
            final(self).attachments_made() == old(self).attachments_made(),
            final(self).has_log_of(*final(writer)),
            forall|other: MemoryWriterIdentifier| #[trigger]
                final(self).core.logs().contains_key(other) ==> other == final(writer).own@.index(
                    old(self).id(),
                ).identifier || old(self).core.logs().contains_key(other),
            has_stepped_to(
                *final(writer),
                *old(writer),
                old(self).id(),
                is_alone_with(*old(writer), *ownership),
                ownership.ended(),
                final(writer).log(old(self).id())@,
            ),
            !(old(writer).own@.contains_key(old(self).id()) && final(writer).own@.index(
                old(self).id(),
            ).identifier == old(writer).own@.index(old(self).id()).identifier)
                ==> final(writer).own@.index(old(self).id()).entries[0] == begin_of_log(
                old(self).core.whole_counts,
                old(self).core.data.policy_epoch,
            ),
            adds_no_write(old(self).core.logs(), final(self).core.logs()),
            keeps_evidence(*final(writer), *old(writer)),
            keeps_other_logs(*final(writer), *old(writer), old(self).id()),
            has_stepped_to(
                *final(writer),
                *old(writer),
                old(self).id(),
                is_alone_with(*old(writer), *ownership),
                ownership.ended(),
                final(writer).own@.index(old(self).id()).entries,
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
                == final(writer).own@.index(old(self).id()).entries,
    {
        let allocation = self.id();
        let alone = is_alone_with(*writer, *ownership);
        if alone && is_undisturbed(*writer, *ownership, allocation) {
            self.lemma_undisturbed(writer, ownership);
        }
        if writer.own@.contains_key(allocation) {
            self.lemma_own_log(writer);
            if !self.core.open_logs().contains(writer.own@.index(allocation).identifier) {
                self.drop_closed_log(writer);
            }
        }
        let ghost dropped = *writer;
        let ghost dropped_logs = self.core.logs();
        if !writer.own@.contains_key(allocation) {
            self.begin_own_log(writer, attachment);
        }
        let ghost begun = *writer;
        let ghost begun_logs = self.core.logs();
        assert(is_alone_with(*writer, *ownership) == alone);
        if alone {
            self.observe_checkpoint_alone(writer, ownership);
        } else {
            self.observe_checkpoint_beside(writer);
        }
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.core.logs().contains_key(other) implies other == writer.own@.index(
            allocation,
        ).identifier || old(self).core.logs().contains_key(other) by {
            assert(begun_logs.dom().contains(other));
            assert(begun_logs.contains_key(other));
        }
        self.lemma_own_log(writer);
        let entries = writer.own@.index(allocation).entries;
        let log = writer.own@.index(allocation).identifier;
        assert(self.tokens_hold(log));
        assert(self.core.logs().index(log) == WriterEventLog(entries));
        lemma_last_checkpoint(entries, WriterEvent::Close);
        let same_log = old(writer).own@.contains_key(allocation) && log == old(writer).own@.index(
            allocation,
        ).identifier;
        if dropped.own@.contains_key(allocation) {
            // The memory writer had a log, and it was open: the log is the same one.
            assert(dropped.own@ == old(writer).own@);
            assert(begun.own@ == dropped.own@);
            assert(same_log);
            assert(adds_only_checkpoints(old(writer).own@.index(allocation).entries, entries));
            if old(writer).checkpointed.contains(allocation) && alone
                && ownership.ended().subset_of(old(writer).alone_ended(allocation)) {
                assert(begun.checkpointed.contains(allocation));
                assert(is_undisturbed(begun, *ownership, allocation));
                assert(entries == old(writer).own@.index(allocation).entries);
            }
        } else {
            // The log began in this step: it has only checkpoints, and no log before had its identifier.
            assert(!dropped_logs.contains_key(log));
            if old(writer).own@.contains_key(allocation) {
                assert(old(self).own.dom().contains(old(writer).own@.index(allocation).identifier));
                assert(old(self).tokens_hold(old(writer).own@.index(allocation).identifier));
                assert(dropped_logs == old(self).core.logs());
            }
            assert(!same_log);
            assert(!(old(writer).checkpointed.contains(allocation) && alone
                && ownership.ended().subset_of(old(writer).alone_ended(allocation))));
            let first = begun.own@.index(allocation).entries;
            assert(adds_only_checkpoints(Seq::<WriterEvent>::empty(), first)) by {
                assert(first.take(0) =~= Seq::<WriterEvent>::empty());
            }
            lemma_adds_only_checkpoints_twice(Seq::<WriterEvent>::empty(), first, entries);
            assert(entries[0] == entries.take(first.len() as int)[0]);
        }
        assert(writer.is_checkpointed_in(allocation) == alone);
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            old(writer).known_logs(allocation).contains_key(other) implies writer.known_logs(
            allocation,
        ).contains_key(other) by {
            assert(begun.known_logs(allocation) == old(writer).known_logs(allocation));
        }
        assert(keeps_other_logs(*writer, *old(writer), allocation)) by {
            assert forall|other: AllocationLogsIdentifier|
                other != allocation implies writer.has_log(other) == old(writer).has_log(other)
                && writer.log(other) == old(writer).log(other) && writer.log_identifier(other)
                == old(writer).log_identifier(other) && writer.is_checkpointed_in(other) == old(
                writer,
            ).is_checkpointed_in(other) && writer.known_logs(other) == old(writer).known_logs(
                other,
            ) by {
                assert(begun.own@.contains_key(other) == old(writer).own@.contains_key(other));
                assert(begun.known_logs(other) == old(writer).known_logs(other));
            }
        }
    }

    /// The second half of an access step: the entry that the step added to the memory writer's log is put into the memory writer's own entry of it.
    proof fn record_access(
        tracked &mut self,
        tracked writer: &mut MemoryWriter,
        before: Self,
        entry: WriterEvent,
    )
        requires
            before.is_kept(),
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
            ).own@.index(before.id()).entries,
            before.core.open_logs().contains(old(writer).own@.index(before.id()).identifier),
            entry is Write || entry is Read,
            old(self).core.is_well_formed(),
            old(self).core.logs() == with_event(
                before.core.logs(),
                old(writer).own@.index(before.id()).identifier,
                entry,
            ),
            old(self).core.open_logs() == before.core.open_logs(),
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
            old(self).closed == before.closed,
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
            final(self).closed == old(self).closed,
            final(writer).own@ == old(writer).own@.insert(
                before.id(),
                OwnLog {
                    identifier: old(writer).own@.index(before.id()).identifier,
                    entries: old(writer).own@.index(before.id()).entries.push(entry),
                    alone: old(writer).own@.index(before.id()).alone,
                },
            ),
            final(writer).own.id() == old(writer).own.id(),
            final(writer).number == old(writer).number,
            final(writer).home == old(writer).home,
            final(writer).bundles == old(writer).bundles,
            final(writer).detached == old(writer).detached,
            final(writer).known == old(writer).known,
            final(writer).checkpointed == old(writer).checkpointed,
    {
        let allocation = before.id();
        let log = writer.own@.index(allocation).identifier;
        let alone = writer.own@.index(allocation).alone;
        let entries = writer.own@.index(allocation).entries;
        assert(before.tokens_hold(log) && before.record_holds(log));
        assert(self.id() == before.id());
        self.record_own_log(writer, alone);
        let longer = entries.push(entry);
        assert(self.core.logs().index(log)@ == longer);
        assert(longer.take(longer.len() as int) =~= longer);
        lemma_last_checkpoint(entries, entry);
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
        assert forall|other: MemoryWriterIdentifier| #[trigger]
            self.own.dom().contains(other) implies self.tokens_hold(other) && self.record_holds(
            other,
        ) by {}
        assert(writer.present.dom() =~= writer.own@.dom());
        assert forall|other: AllocationLogsIdentifier| #[trigger]
            writer.checkpointed.contains(other) implies writer.is_checkpointed_with(other) by {
            assert(old(writer).is_checkpointed_with(other));
        }
    }

    /// Every writer's log in the allocation, open or closed, as it is right now.
    pub(crate) open spec fn logs(&self) -> WriterEventLogs {
        self.core.logs()
    }

    /// Whether the logs have the memory writer's own log exactly as the memory writer has it, and it is open.
    pub(crate) open spec fn has_log_of(&self, writer: MemoryWriter) -> bool {
        &&& writer.has_log(self.id())
        &&& self.logs().contains_key(writer.log_identifier(self.id()))
        &&& self.logs().index(writer.log_identifier(self.id())) == writer.log(self.id())
        &&& !writer.log(self.id()).is_closed()
    }

    /// Logs a write through the attachment's bytes by a memory writer that just checkpointed, in one step with the store, and keeps the policy.
    pub(crate) proof fn write_after_checkpoint(
        tracked &mut self,
        tracked writer: &mut MemoryWriter,
        tracked attachment: &Attachment,
        tracked ownership: &OwnershipShare,
        position: nat,
        value: u8,
        memory_writer: Loc,
    )
        requires
            old(self).is_kept(),
            old(writer).is_kept(),
            attachment.is_kept(),
            ownership.is_kept(),
            attachment.allocation() == old(self).id(),
            ownership.id() == old(self).id().ownership,
            old(self).has_log_of(*old(writer)),
            old(writer).is_checkpointed_in(old(self).id()) == is_alone_with(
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
            final(self).logs() == with_event(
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
            final(writer).known_logs(old(self).id()) == old(writer).known_logs(old(self).id()),
            final(writer).alone_ended(old(self).id()) == old(writer).alone_ended(old(self).id()),
    {
        // A write made alone is one that every log that begins later comes after.
        let allocation = self.id();
        let alone = is_alone_with(*writer, *ownership);
        self.lemma_ownership_agrees(ownership);
        let data = self.core.data;
        let write = write_through(data, attachment.name(), memory_writer, position, value);
        self.lemma_own_log(writer);
        let log = writer.own@.index(allocation).identifier;
        let entries = writer.own@.index(allocation).entries;
        assert(self.tokens_hold(log));
        assert(self.core.open_logs().contains(log));
        attachment.live.agree(&self.attachments);
        let ghost before = *self;
        self.core.write(log, write, alone);
        if attachment.coherence() is NonCoherent {
            self.non_coherent = Some(attachment.name());
        } else if self.non_coherent is None {
            lemma_with_entry(before.core.logs(), log, WriterEvent::Write(write), Map::empty(), 0);
        }
        let ghost checkpointed = *writer;
        self.record_access(writer, before, WriterEvent::Write(write));
        lemma_recorded_entry(*writer, checkpointed, allocation, WriterEvent::Write(write));
    }

    /// Logs a read through the attachment's coherent bytes by a memory writer that just checkpointed, in one step with the load, and returns the logs.
    pub(crate) proof fn read_after_checkpoint(
        tracked &mut self,
        tracked writer: &mut MemoryWriter,
        tracked attachment: &Attachment,
        tracked ownership: &OwnershipShare,
        position: nat,
        value: u8,
        memory_writer: Loc,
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
            old(writer).is_checkpointed_in(old(self).id()) == is_alone_with(
                *old(writer),
                *ownership,
            ),
            (old(writer).log(old(self).id()).fraction() == 1real) == is_alone_with(
                *old(writer),
                *ownership,
            ),
            // The chip statement at a load made alone, which the caller of the read step states.
            is_alone_with(*old(writer), *ownership) && !has_non_coherent_write(
                old(self).logs(),
                ownership.data().policy_epoch,
            ) ==> is_possible_value(
                old(self).logs(),
                followed(
                    old(writer).log(old(self).id()),
                    old(writer).log_identifier(old(self).id()),
                ),
                ownership.data().byte(position),
                value,
            ),
            // The promise of a load made beside other writers, which no proof here gives.
            !is_alone_with(*old(writer), *ownership) ==> read_was_possible(
                ownership.data().policy.allows,
                old(writer).log_identifier(old(self).id()),
                old(writer).log(old(self).id()),
                old(writer).known_logs(old(self).id()),
                ownership.data().byte(position),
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
            final(writer).known_logs(old(self).id()) == old(writer).known_logs(old(self).id()),
            final(writer).alone_ended(old(self).id()) == old(writer).alone_ended(old(self).id()),
            ({
                let allocation = old(self).id();
                let log = old(writer).log_identifier(allocation);
                let before = old(writer).log(allocation);
                let alone = is_alone_with(*old(writer), *ownership);
                let byte = ownership.data().byte(position);
                &&& final(writer).log(allocation)@ == before@.push(
                    WriterEvent::Read {
                        byte: read_of(byte, value, attachment.name(), memory_writer),
                        fraction: before.fraction(),
                        after_non_coherent_write: alone && has_non_coherent_write(
                            at,
                            byte.policy_epoch,
                        ),
                    },
                )
                &&& read_was_possible(
                    ownership.data().policy.allows,
                    log,
                    before,
                    old(writer).known_logs(allocation),
                    byte,
                    value,
                )
                &&& alone ==> logs_allow_read(
                    at,
                    ownership.data().policy.allows,
                    log,
                    before,
                    old(writer).known_logs(allocation),
                    byte,
                    value,
                )
                &&& alone && ownership.has_only_coherent_attachments() ==> has_only_coherent_writes(
                    at,
                )
            }),
    {
        // A reader that is alone gets the read's promise for the logs as they are.
        let allocation = self.id();
        let alone = is_alone_with(*writer, *ownership);
        self.lemma_ownership_agrees(ownership);
        let data = self.core.data;
        let byte = data.byte(position);
        self.lemma_own_log(writer);
        let log = writer.own@.index(allocation).identifier;
        let entries = writer.own@.index(allocation).entries;
        let logs = self.core.logs();
        let reader_log = logs.index(log);
        assert(reader_log == WriterEventLog(entries));
        assert(self.tokens_hold(log));
        assert(self.core.open_logs().contains(log));
        // What the reader knows of other logs is in the logs.
        let known = writer.known_logs(allocation);
        if writer.known.contains_key(allocation) {
            self.core.primitive.logs.lemma_known_logs_agree(
                writer.known.tracked_borrow(allocation),
            );
        }
        assert(logs_extend(logs, known));
        assert(reads_are_justified(logs, byte));
        let ghost before = *self;
        let read = read_of(byte, value, attachment.name(), memory_writer);
        let after_non_coherent_write = alone && has_non_coherent_write(logs, byte.policy_epoch);
        if alone {
            assert(logs_allow_read(logs, data.policy.allows, log, reader_log, known, byte, value));
            assert forall|other: nat|
                (#[trigger] fixed_value(
                    WriterEvent::Read { byte: read, fraction: 1real, after_non_coherent_write },
                    data.byte(other),
                )) is Some implies data.byte(other).values.contains(read.value) || is_written(
                logs,
                data.byte(other),
                read.value,
            ) by {
                assert(other == position);
                assert(!after_non_coherent_write);
                if !byte.values.contains(value) {
                    let (from, index) = choose|from: MemoryWriterIdentifier, index: int| #[trigger]
                        fixes_byte(logs, byte, from, index) && fixed_value(
                            logs.index(from)@[index],
                            byte,
                        ) == Some(value);
                    assert(has_event_at(logs, from, index));
                    if logs.index(from)@[index] is Read {
                        assert(fixes_byte(logs, byte, from, index));
                    }
                }
            }
            self.core.read(log, read, after_non_coherent_write);
            if ownership.has_only_coherent_attachments() {
                if self.non_coherent is Some {
                    assert(self.attachments_made().contains(self.non_coherent->Some_0));
                    assert(ownership.attachments().contains(self.non_coherent->Some_0));
                }
            }
        } else {
            self.core.read(log, read, after_non_coherent_write);
        }
        let entry = WriterEvent::Read {
            byte: read,
            fraction: reader_log.fraction(),
            after_non_coherent_write,
        };
        let ghost checkpointed = *writer;
        self.record_access(writer, before, entry);
        lemma_recorded_entry(*writer, checkpointed, allocation, entry);
        assert(self.logs() =~= before.logs().insert(log, writer.log(allocation)));
        logs
    }
}

/// The values each byte can have for a writer alone after every entry: every value after a non-coherent write, else those possible for its log.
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
                            data.byte(position),
                            value,
                        ),
                ),
        )
    }
}

impl AllocationLogs {
    /// Shows that a writer alone since its last step made alone has its log as the logs have it, with the whole write access, and every other log ended.
    pub(crate) proof fn lemma_alone_has_every_log(
        tracked &mut self,
        tracked writer: &MemoryWriter,
        tracked ownership: &OwnershipShare,
    ) -> (at: WriterEventLogs)
        requires
            old(self).is_kept(),
            writer.is_kept(),
            ownership.is_kept(),
            ownership.id() == old(self).id().ownership,
            is_alone_with(*writer, *ownership),
            is_undisturbed(*writer, *ownership, old(self).id()),
        ensures
            *final(self) == *old(self),
            logs_keep_policy(at, ownership.data().policy.allows, ownership.data().policy_epoch),
            writer.has_log(old(self).id()),
            at.contains_key(writer.log_identifier(old(self).id())),
            at.index(writer.log_identifier(old(self).id())) == writer.log(old(self).id()),
            writer.log(old(self).id()).fraction() == 1real,
            !writer.log(old(self).id()).is_closed(),
            forall|other: MemoryWriterIdentifier| #[trigger]
                at.contains_key(other) && other != writer.log_identifier(old(self).id())
                    ==> at.index(other).is_closed(),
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

    /// Replaces the policy with one of a new epoch, by a memory writer alone with all of the ownership and no non-coherent attachment left.
    pub(crate) proof fn replace_policy(
        tracked &mut self,
        tracked writer: &MemoryWriter,
        tracked ownership: &mut OwnershipShare,
        policy: spec_fn(ByteValue) -> bool,
        access_ordering: AccessOrdering,
    ) -> (at: WriterEventLogs)
        requires
            old(self).is_kept(),
            writer.is_kept(),
            old(ownership).is_kept(),
            old(ownership).id() == old(self).id().ownership,
            is_alone_with(*writer, *old(ownership)),
            writer.is_checkpointed_in(old(self).id()),
            old(ownership).ended().subset_of(writer.alone_ended(old(self).id())),
            forall|attachment: AttachmentName| #[trigger]
                old(ownership).attachments().contains(attachment)
                    && attachment.tag.coherence is NonCoherent ==> old(ownership).ended().contains(
                    attachment,
                ),
        ensures
            final(self).is_kept(),
            final(self).id() == old(self).id(),
            final(ownership).is_kept(),
            final(ownership).id() == old(ownership).id(),
            final(ownership).fraction() == old(ownership).fraction(),
            final(ownership).attachments() == old(ownership).attachments(),
            final(ownership).ended == old(ownership).ended,
            final(ownership).data() == (PolicyData {
                allocation: old(ownership).data().allocation,
                policy_epoch: old(ownership).data().policy_epoch + 1,
                policy: WriterPolicy {
                    allows: policy,
                    access_ordering,
                    policy_starting_values: values_after(
                        at,
                        writer.log_identifier(old(self).id()),
                        old(ownership).data(),
                    ),
                },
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
            writer.log(old(self).id()).fraction() == 1real,
            !writer.log(old(self).id()).is_closed(),
            forall|other: MemoryWriterIdentifier| #[trigger]
                at.contains_key(other) && other != writer.log_identifier(old(self).id())
                    ==> at.index(other).is_closed(),
            old(ownership).has_only_coherent_attachments() ==> has_only_coherent_writes(at),
            final(self).attachments_made() == old(self).attachments_made(),
    {
        // A write through non-coherent bytes under the old policy is not forgotten: after it, every byte can have every value.
        let allocation = self.id();
        let log = writer.own@.index(allocation).identifier;
        let at = self.lemma_alone_has_every_log(writer, &*ownership);
        self.lemma_ownership_agrees(&*ownership);
        let before = self.core.data;
        let data = PolicyData {
            allocation: before.allocation,
            policy_epoch: before.policy_epoch + 1,
            policy: WriterPolicy {
                allows: policy,
                access_ordering,
                policy_starting_values: values_after(at, log, before),
            },
        };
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
        lemma_whole_may_change_data(joined, data);
        let changed = OwnershipShares::Value {
            fraction: joined->fraction,
            names: joined->names,
            known: joined->known,
            data: Some(data),
        };
        let tracked whole = whole.update(changed);
        let kept_after = OwnershipShares::Value {
            fraction: 0.5real,
            names: Set::empty(),
            known: kept->known,
            data: Some(data),
        };
        let given_after = OwnershipShares::Value {
            fraction: given->fraction,
            names: given->names,
            known: given->known,
            data: Some(data),
        };
        assert(kept_after.is_sound());
        assert(given_after.is_sound());
        assert(kept_after->names.disjoint(given_after->names));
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
        ) by {
            assert(old(self).tokens_hold(other) && old(self).record_holds(other));
        }
        at
    }

    /// Shows that a memory writer alone in the allocation and another one with an attachment of it in its own address space are never both in hand.
    pub(crate) proof fn lemma_alone_excludes_other_writers(
        tracked &mut self,
        tracked reader: &mut MemoryWriter,
        tracked ownership: &OwnershipShare,
        tracked other: &MemoryWriter,
        tracked attachment: &Attachment,
    )
        requires
            old(self).is_kept(),
            old(reader).is_kept(),
            ownership.is_kept(),
            other.is_kept(),
            attachment.is_kept(),
            ownership.id() == old(self).id().ownership,
            attachment.allocation() == old(self).id(),
            other.address_space() == attachment.address_space(),
            is_alone_with(*old(reader), *ownership),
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
            assert(reader.tasks_fraction(address_space) == 1real);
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

    /// Closes the log that an ended memory writer had in the allocation, by a memory writer that just checkpointed and knows that log from then on.
    pub(crate) proof fn learn_ended_log(
        tracked &mut self,
        tracked writer: &mut MemoryWriter,
        tracked tasks: &EndedMemoryWriters,
        name: WriterName,
    )
        requires
            old(self).is_kept(),
            old(writer).is_kept(),
            tasks.is_kept(),
            tasks.log_in(name, old(self).id()) is Some,
            old(self).has_log_of(*old(writer)),
        ensures
            final(self).is_kept(),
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
                final(writer).alone_ended(other) == old(writer).alone_ended(other),
            forall|other: AllocationLogsIdentifier|
                other != old(self).id() ==> #[trigger] final(writer).known_logs(other) == old(
                    writer,
                ).known_logs(other),
            forall|other: MemoryWriterIdentifier| #[trigger]
                old(writer).known_logs(old(self).id()).contains_key(other)
                    ==> final(writer).known_logs(old(self).id()).contains_key(other),
            ({
                let learned = tasks.log_in(name, old(self).id())->Some_0;
                let known = final(writer).known_logs(old(self).id());
                &&& known.contains_key(learned.identifier)
                &&& known.index(learned.identifier).is_closed()
                &&& adds_only_checkpoints(learned.entries, known.index(learned.identifier)@)
            }),
    {
        // The ended memory writer's own entry of the log is the evidence that its task makes no step in it again.
        let allocation = self.id();
        let tracked ended = tasks.ended.tracked_borrow(name);
        assert(tasks.is_bundle_with(Set::empty()));
        assert(tasks.ended_present.index(name).contains_key(allocation));
        let tracked present = tasks.ended_present.tracked_borrow(name).tracked_borrow(allocation);
        let log = ended@.index(allocation).identifier;
        let own_log = writer.own@.index(allocation).identifier;
        self.lemma_own_log(writer);
        present.agree(&self.present);
        assert(self.own.dom().contains(log));
        assert(self.tokens_hold(log));
        self.own.tracked_borrow(log).agree(ended);
        // The ended memory writer's log is not this memory writer's own.
        let tracked mut mine = writer.present.tracked_remove(allocation);
        mine.disjoint(present);
        writer.present.tracked_insert(allocation, mine);
        assert(writer.present.dom() =~= old(writer).present.dom());
        assert(log != own_log);
        assert(self.core.open_logs().contains(own_log));
        let ghost before = *self;
        if self.core.open_logs().contains(log) {
            let tracked closed = self.core.end_log(log);
            self.closed.add_closed(closed.duplicate());
            assert(self.core.logs().index(log).is_closed());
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
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                self.own.dom().contains(other) implies self.tokens_hold(other) && self.record_holds(
                other,
            ) by {}
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                self.core.open_logs().contains(other) implies self.own.dom().contains(other) by {
                assert(before.core.open_logs().contains(other));
            }
            assert forall|other: MemoryWriterIdentifier| #[trigger]
                self.closed@.contains_key(other) implies self.closed@.index(other).is_closed() by {
                if other != log {
                    assert(before.closed@.contains_key(other));
                }
            }
        }
        assert(self.core.logs().contains_key(log));
        assert(self.closed@.contains_key(log));
        self.core.primitive.logs.lemma_known_logs_agree(&self.closed);
        assert(self.closed@.index(log) == self.core.logs().index(log));
        assert(self.tokens_hold(log));
        let tracked mut known = if writer.known.contains_key(allocation) {
            writer.known.tracked_remove(allocation)
        } else {
            self.core.primitive.logs.no_known_logs()
        };
        known.add_closed_logs(self.closed.duplicate());
        writer.known.tracked_insert(allocation, known);
        assert forall|other: AllocationLogsIdentifier| #[trigger]
            writer.checkpointed.contains(other) implies writer.is_checkpointed_with(other) by {
            assert(old(writer).is_checkpointed_with(other));
        }
    }

    /// Shows that an attachment that is still attached has not ended into any memory writer.
    pub(crate) proof fn lemma_attachment_has_not_ended(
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
            !writer.has_joined_detached(attachment.name()),
    {
        attachment.live.agree(&self.attachments);
        if writer.detached.contains_key(attachment.name()) {
            writer.detached.tracked_borrow(attachment.name()).ended.agree(&self.attachments);
        }
    }
}

} // verus!
