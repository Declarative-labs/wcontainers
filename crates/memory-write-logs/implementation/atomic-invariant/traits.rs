use vstd::prelude::*;
use vstd::resource::frac_opt::Frac;
use wcontainers_memory_write_logs::allocation_ownership::{
    AddressSpaceLoc, AllocationAttachmentFraction, AllocationOwnershipFraction,
};
use wcontainers_memory_write_logs::memory_allocation::{
    AccessTurn, AccessTurnLoc, ByteValue, MemoryAllocationIdentifier, MemoryAllocationLoc,
    WriterEvent, WriterEventLog, WriterEventLogs,
};
use wcontainers_memory_write_logs::memory_writer::{AddressSpaceMembership, MemoryWriterState};
use wcontainers_memory_write_logs::writer_policy::WriterPolicy;
use wcontainers_memory_write_logs::{Coherence, MemoryViewTarget};

use crate::allocation_tokens::{AttachmentToken, EndedState, OwnershipToken, TurnToken};
use crate::writer_state::WriterState;
use crate::{
    AddressSpaceMembershipToken, AddressSpaceToken, AttachmentFractionToken,
    KeptAddressSpaceAnchor, KeptAllocationRecord, MemoryWriteLogs, MemoryWriter,
    OwnershipFractionToken,
};

verus! {

impl wcontainers_memory_write_logs::allocation_ownership::AllocationOwnershipFractionToken for OwnershipFractionToken {
    closed spec fn ownership(&self) -> AllocationOwnershipFraction {
        self.token@
    }

    proof fn split_to(tracked &mut self, fraction: real) -> (tracked other: Self) {
        OwnershipFractionToken { token: self.token.split_to(fraction) }
    }

    proof fn combine(tracked &mut self, tracked other: Self) {
        let tracked OwnershipFractionToken { token } = other;
        self.token.combine(token);
    }

    proof fn lemma_fractions_agree(tracked &mut self, tracked other: &Self) {
        self.token.lemma_fractions_agree(&other.token);
    }

    proof fn lemma_fractions_of_two_allocations(tracked &mut self, tracked other: &Self) {
        self.token.lemma_fractions_of_two_allocations(&other.token);
    }
}

impl wcontainers_memory_write_logs::memory_writer::AddressSpaceMembershipToken for AddressSpaceMembershipToken {
    closed spec fn address_space(&self) -> AddressSpaceLoc {
        self.state.address_space()
    }

    closed spec fn membership(&self) -> AddressSpaceMembership {
        self.state.said
    }
}

impl wcontainers_memory_write_logs::allocation_ownership::AddressSpaceToken for AddressSpaceToken {
    closed spec fn identity(&self) -> AddressSpaceLoc {
        AddressSpaceLoc(self.kept.anchor.address_space())
    }

    closed spec fn relevant_turns(&self) -> Set<AccessTurnLoc> {
        self.kept.anchor.relevant_turns()
    }

    proof fn lemma_identity_is_unique(tracked &mut self, tracked other: &Self) {
        use_type_invariant(&self.kept);
        use_type_invariant(&other.kept);
        self.kept.anchor.lemma_anchors_are_two(&other.kept.anchor);
    }
}

impl wcontainers_memory_write_logs::allocation_ownership::AllocationAttachmentFractionToken for AttachmentFractionToken {
    type AllocationOwnershipFractionToken = OwnershipFractionToken;

    closed spec fn attachment(&self) -> AllocationAttachmentFraction {
        self.token@
    }

    proof fn split_to(
        tracked &mut self,
        fraction: real,
        ownership_fraction: real,
    ) -> (tracked other: Self) {
        AttachmentFractionToken { token: self.token.split_to(fraction, ownership_fraction) }
    }

    proof fn combine(tracked &mut self, tracked other: Self) {
        let tracked AttachmentFractionToken { token } = other;
        self.token.combine(token);
    }

    proof fn borrow_ownership_mut(tracked &mut self) -> (tracked ownership:
        &mut OwnershipFractionToken) {
        &mut self.token.ownership
    }

    proof fn borrow_ownership(tracked &self) -> (tracked ownership: &OwnershipFractionToken) {
        self.token.borrow_ownership()
    }

    proof fn lemma_always_true(tracked &self) {
        self.token.lemma_always_true();
    }
}

impl wcontainers_memory_write_logs::memory_allocation::MemoryWriteLogs for MemoryWriteLogs {
    closed spec fn logs(&self) -> WriterEventLogs {
        self.central.record.logs()
    }

    closed spec fn allocation_location(&self) -> MemoryAllocationLoc {
        self.central.record.id()
    }

    proof fn lemma_is_consistent(tracked &self) {
        use_type_invariant(&self.central);
        let tracked primitive = self.central.record.borrow_memory_write_logs();
        primitive.logs.lemma_is_consistent();
    }
}

impl wcontainers_memory_write_logs::memory_writer::MemoryWriter for MemoryWriter {
    type AllocationOwnershipFractionToken = OwnershipFractionToken;

    type AllocationAttachmentFractionToken = AttachmentFractionToken;

    type AddressSpaceToken = AddressSpaceToken;

    type MemoryWriteLogs = MemoryWriteLogs;

    type AddressSpaceMembershipToken = AddressSpaceMembershipToken;

    closed spec fn writer_state(&self) -> MemoryWriterState {
        self.state@@
    }

    fn new() -> (memory_writer: Self) {
        MemoryWriter { state: Tracked(WriterState::new()) }
    }

    proof fn lemma_memory_writers_are_two(tracked &mut self, tracked other: &Self) {
        self.state.borrow_mut().lemma_memory_writers_are_two(other.state.borrow());
    }

    proof fn new_address_space() -> (tracked made: (
        AddressSpaceToken,
        AddressSpaceMembershipToken,
    )) {
        let tracked (anchor, state) = EndedState::of_new_address_space();
        let tracked token = AddressSpaceToken { kept: KeptAddressSpaceAnchor { anchor } };
        (token, AddressSpaceMembershipToken { state })
    }

    proof fn new_allocation(
        allocation: MemoryAllocationIdentifier,
        policy: WriterPolicy,
    ) -> (tracked made: (OwnershipFractionToken, MemoryWriteLogs)) {
        let tracked (token, central) = OwnershipToken::new_allocation(allocation, policy);
        (
            OwnershipFractionToken { token },
            MemoryWriteLogs { central: KeptAllocationRecord { record: central } },
        )
    }

    proof fn attach_subsequent(
        tracked logs: &mut MemoryWriteLogs,
        tracked ownership: OwnershipFractionToken,
        tracked address_space: &AddressSpaceToken,
        coherence: Coherence,
    ) -> (tracked attachment: AttachmentFractionToken) {
        use_type_invariant(&logs.central);
        use_type_invariant(&address_space.kept);
        let tracked OwnershipFractionToken { token } = ownership;
        let tracked needed = address_space.kept.anchor.show_relevant_turn(
            crate::allocation_logs::turn_of(token@.allocation.policy),
        );
        AttachmentFractionToken {
            token: AttachmentToken::attach_subsequent(
                &mut logs.central.record,
                token,
                AddressSpaceLoc(address_space.kept.anchor.address_space()),
                coherence,
                needed,
            ),
        }
    }

    proof fn destroy_attachment(
        tracked logs: &mut MemoryWriteLogs,
        tracked attachment: AttachmentFractionToken,
    ) -> (tracked ownership: OwnershipFractionToken) {
        use_type_invariant(&logs.central);
        let tracked AttachmentFractionToken { token } = attachment;
        OwnershipFractionToken {
            token: AttachmentToken::destroy_attachment(&mut logs.central.record, token),
        }
    }

    proof fn split_membership_to(
        tracked &mut self,
        address_space: AddressSpaceLoc,
    ) -> (tracked token: AddressSpaceMembershipToken) {
        AddressSpaceMembershipToken {
            state: self.state.borrow_mut().split_membership_to(address_space),
        }
    }

    proof fn end_membership(tracked &mut self, address_space: AddressSpaceLoc) -> (tracked token:
        AddressSpaceMembershipToken) {
        AddressSpaceMembershipToken { state: self.state.borrow_mut().end_membership(address_space) }
    }

    proof fn combine_membership(
        tracked &mut self,
        address_space: AddressSpaceLoc,
        tracked token: AddressSpaceMembershipToken,
    ) {
        let tracked AddressSpaceMembershipToken { state } = token;
        let said = state.said;
        if self.writer_state().belongs_to(address_space) {
            self.state.borrow_mut().combine_membership(address_space, state);
        } else {
            self.state.borrow_mut().begin_membership(state);
            // A membership that begins knows what the joined one knew, and nothing before.
            let none = wcontainers_memory_write_logs::memory_writer::no_membership();
            assert forall|allocation: MemoryAllocationLoc|
                #![trigger said.known_sealed_logs.index(allocation)]
                none.known_sealed_logs.index(allocation).union_prefer_right(
                    said.known_sealed_logs.index(allocation),
                ) == said.known_sealed_logs.index(allocation) by {
                assert(none.known_sealed_logs.index(allocation) == WriterEventLogs::empty());
                assert(none.known_sealed_logs.index(allocation).union_prefer_right(
                    said.known_sealed_logs.index(allocation),
                ) =~= said.known_sealed_logs.index(allocation));
            }
            assert(crate::membership::membership_begun_with(said).known_sealed_logs =~= IMap::new(
                |allocation: MemoryAllocationLoc| true,
                |allocation: MemoryAllocationLoc|
                    none.known_sealed_logs.index(allocation).union_prefer_right(
                        said.known_sealed_logs.index(allocation),
                    ),
            ));
        }
    }

    proof fn lemma_membership_fraction_is_bounded(
        tracked &mut self,
        tracked token: &AddressSpaceMembershipToken,
    ) {
        self.state.borrow_mut().lemma_membership_fraction_is_bounded(&token.state);
    }

    proof fn add_relevant_turn(
        tracked &mut self,
        tracked address_space: &mut AddressSpaceToken,
        turn: AccessTurnLoc,
    ) {
        use_type_invariant(&address_space.kept);
        self.state.borrow_mut().add_relevant_turn(&mut address_space.kept.anchor, turn);
    }

    proof fn lemma_relevant_turns_agree(tracked &self, tracked address_space: &AddressSpaceToken) {
        use_type_invariant(&address_space.kept);
        self.state.borrow().lemma_relevant_turns_agree(&address_space.kept.anchor);
    }

    proof fn receive_turn(tracked &mut self, tracked turn: Frac<AccessTurn>) {
        self.state.borrow_mut().receive_turn(TurnToken { value: turn });
    }

    proof fn give_turn(tracked &mut self, turn: AccessTurnLoc, fraction: real) -> (tracked given:
        Frac<AccessTurn>) {
        let tracked TurnToken { value } = self.state.borrow_mut().give_turn(turn, fraction);
        value
    }

    proof fn lemma_owned_turns_are_bounded(
        tracked &mut self,
        tracked other: &Self,
        turn: AccessTurnLoc,
    ) {
        self.state.borrow_mut().lemma_owned_turns_are_bounded(other.state.borrow(), turn);
    }

    proof fn lemma_may_access_attachment(
        tracked &self,
        tracked attachment: &AttachmentFractionToken,
    ) {
        self.state.borrow().lemma_may_access_attachment(&attachment.token);
    }

    proof fn attach_first(
        tracked &mut self,
        tracked logs: &mut MemoryWriteLogs,
        tracked ownership: OwnershipFractionToken,
        tracked address_space: &AddressSpaceToken,
        coherence: Coherence,
    ) -> (tracked attachment: AttachmentFractionToken) {
        use_type_invariant(&logs.central);
        use_type_invariant(&address_space.kept);
        let tracked OwnershipFractionToken { token } = ownership;
        let tracked needed = address_space.kept.anchor.show_relevant_turn(
            crate::allocation_logs::turn_of(token@.allocation.policy),
        );
        AttachmentFractionToken {
            token: self.state.borrow_mut().attach_first(
                &mut logs.central.record,
                token,
                AddressSpaceLoc(address_space.kept.anchor.address_space()),
                coherence,
                needed,
            ),
        }
    }

    proof fn observe_seal(
        tracked &mut self,
        tracked logs: &mut MemoryWriteLogs,
        tracked attachment: &AttachmentFractionToken,
        tracked token: &AddressSpaceMembershipToken,
    ) {
        use_type_invariant(&logs.central);
        self.state.borrow_mut().observe_seal(
            &mut logs.central.record,
            &attachment.token,
            &token.state,
        );
    }

    proof fn observe_checkpoint(
        tracked &mut self,
        tracked logs: &mut MemoryWriteLogs,
        tracked attachment: &AttachmentFractionToken,
    ) {
        use_type_invariant(&logs.central);
        self.state.borrow_mut().observe_checkpoint(&mut logs.central.record, &attachment.token);
    }

    proof fn observe_write(
        tracked &mut self,
        tracked logs: &mut MemoryWriteLogs,
        tracked attachment: &AttachmentFractionToken,
        position: nat,
        value: u8,
    ) {
        use_type_invariant(&logs.central);
        self.state.borrow_mut().observe_write(
            &mut logs.central.record,
            &attachment.token,
            position,
            value,
        );
    }

    proof fn observe_read(
        tracked &mut self,
        tracked logs: &mut MemoryWriteLogs,
        tracked attachment: &AttachmentFractionToken,
        position: nat,
        value: u8,
    ) {
        use_type_invariant(&logs.central);
        self.state.borrow_mut().observe_read(
            &mut logs.central.record,
            &attachment.token,
            position,
            value,
        );
    }

    proof fn replace_policy(
        tracked &self,
        tracked logs: &mut MemoryWriteLogs,
        tracked attachment: AttachmentFractionToken,
        policy: WriterPolicy,
    ) -> (tracked replaced: AttachmentFractionToken) {
        use_type_invariant(&logs.central);
        let before = attachment.token@;
        let held = logs.central.record.logs();
        let tracked AttachmentFractionToken { token } = attachment;
        let tracked token = self.state.borrow().replace_policy(
            &mut logs.central.record,
            token,
            policy,
        );
        let tracked replaced = AttachmentFractionToken { token };
        assert(wcontainers_memory_write_logs::memory_writer::is_policy_replaced(
            <AttachmentFractionToken as wcontainers_memory_write_logs::allocation_ownership::AllocationAttachmentFractionToken>::attachment(
            &replaced),
            <AttachmentFractionToken as wcontainers_memory_write_logs::allocation_ownership::AllocationAttachmentFractionToken>::attachment(
            &attachment),
            <MemoryWriter as wcontainers_memory_write_logs::memory_writer::MemoryWriter>::writer_state(
            self),
            policy,
            held,
        ));
        replaced
    }

    proof fn lemma_exclusive_access_knows_the_logs(
        tracked &self,
        tracked logs: &MemoryWriteLogs,
        tracked attachment: &AttachmentFractionToken,
    ) {
        use_type_invariant(&logs.central);
        self.state.borrow().lemma_exclusive_access_knows_the_logs(
            &logs.central.record,
            &attachment.token,
        )
    }

    proof fn lemma_log_kept_without_exclusive_access(
        tracked &self,
        tracked logs: &MemoryWriteLogs,
        tracked attachment: &AttachmentFractionToken,
    ) {
        use_type_invariant(&logs.central);
        self.state.borrow().lemma_log_kept_without_exclusive_access(
            &logs.central.record,
            &attachment.token,
        )
    }

    proof fn lemma_exclusive_access_excludes_other_writers(
        tracked &mut self,
        tracked logs: &MemoryWriteLogs,
        tracked attachment: &AttachmentFractionToken,
        tracked other: &Self,
        tracked other_attachment: &AttachmentFractionToken,
    ) {
        use_type_invariant(&logs.central);
        self.state.borrow_mut().lemma_exclusive_access_excludes_other_writers(
            &logs.central.record,
            &attachment.token,
            other.state.borrow(),
            &other_attachment.token,
        );
    }

    proof fn lemma_may_write_any_after_writes(
        before: MemoryWriterState,
        middle: MemoryWriterState,
        target: MemoryViewTarget,
        offset: u64,
        values: Seq<u8>,
        length: int,
    ) {
        crate::logged_accesses::lemma_may_write_any_after_writes(
            before,
            middle,
            target,
            offset,
            values,
            length,
        )
    }

    proof fn lemma_never_written_read(
        after: MemoryWriterState,
        before: MemoryWriterState,
        target: MemoryViewTarget,
        offset: u64,
        values: Seq<u8>,
        read: Seq<u8>,
    ) {
        crate::logged_accesses::lemma_never_written_read(
            after,
            before,
            target,
            offset,
            values,
            read,
        )
    }

    proof fn lemma_accesses_keep_evidence(
        &self,
        before: &Self,
        target: MemoryViewTarget,
        offset: u64,
        values: Seq<u8>,
    ) {
        crate::logged_accesses::lemma_accesses_keep_evidence(
            self.writer_state(),
            before.writer_state(),
            target,
            offset,
            values,
        )
    }

    proof fn lemma_exclusive_access_reads_its_last_value(
        &self,
        before: &Self,
        target: MemoryViewTarget,
        offset: u64,
        values: Seq<u8>,
    ) {
        crate::logged_accesses::lemma_exclusive_access_reads_its_last_value(
            self.writer_state(),
            before.writer_state(),
            target,
            offset,
            values,
        )
    }
}

} // verus!
