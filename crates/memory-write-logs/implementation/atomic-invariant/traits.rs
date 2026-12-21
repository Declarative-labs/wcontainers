use vstd::invariant::OpenInvariantCredit;
use vstd::prelude::*;
use vstd::resource::Loc;
use wcontainers_memory_write_logs::allocation_ownership::{
    AllocationAttachmentFraction, AllocationOwnershipFraction,
};
use wcontainers_memory_write_logs::memory_allocation::{
    AccessOrdering, ByteValue, MemoryAllocationIdentifier, WriterEvent, WriterEventLog,
    WriterEventLogs,
};
use wcontainers_memory_write_logs::memory_writer::{AddressSpaceMembership, MemoryWriterState};
use wcontainers_memory_write_logs::{Coherence, MemoryViewTarget};

use crate::allocation_tokens::{AttachmentToken, EndedState, OwnershipToken};
use crate::writer_state::WriterState;
use crate::{
    AddressSpaceEvidence, AddressSpaceMembershipToken, AllocationAttachmentFractionToken, MemoryWriteLogs,
    MemoryWriter, AllocationOwnershipFractionToken,
};

verus! {

impl wcontainers_memory_write_logs::allocation_ownership::AllocationOwnershipFractionToken for AllocationOwnershipFractionToken {
    closed spec fn ownership(&self) -> AllocationOwnershipFraction {
        self.token@
    }

    proof fn split_to(tracked &mut self, fraction: real) -> (tracked other: Self) {
        AllocationOwnershipFractionToken { token: self.token.split_to(fraction) }
    }

    proof fn combine(tracked &mut self, tracked other: Self) {
        let tracked AllocationOwnershipFractionToken { token } = other;
        self.token.combine(token);
    }

    proof fn lemma_fractions_agree(tracked &mut self, tracked other: &Self) {
        self.token.lemma_fractions_agree(&other.token);
    }

    proof fn lemma_fractions_of_two_allocations(
        tracked &mut self,
        tracked credit: OpenInvariantCredit,
        tracked other: &Self,
    ) {
        self.token.lemma_fractions_of_two_allocations(credit, &other.token);
    }
}

impl wcontainers_memory_write_logs::memory_writer::AddressSpaceMembershipToken for AddressSpaceMembershipToken {
    closed spec fn address_space(&self) -> Loc {
        self.state.address_space()
    }

    closed spec fn membership(&self) -> AddressSpaceMembership {
        self.state.said
    }
}

impl wcontainers_memory_write_logs::allocation_ownership::AddressSpaceEvidence for AddressSpaceEvidence {
    closed spec fn identity(&self) -> Loc {
        self.identity
    }
}

impl wcontainers_memory_write_logs::allocation_ownership::AllocationAttachmentFractionToken for AllocationAttachmentFractionToken {
    type AllocationOwnershipFractionToken = AllocationOwnershipFractionToken;

    closed spec fn attachment(&self) -> AllocationAttachmentFraction {
        self.token@
    }

    proof fn split_to(
        tracked &mut self,
        fraction: real,
        ownership_fraction: real,
    ) -> (tracked other: Self) {
        AllocationAttachmentFractionToken { token: self.token.split_to(fraction, ownership_fraction) }
    }

    proof fn combine(tracked &mut self, tracked other: Self) {
        let tracked AllocationAttachmentFractionToken { token } = other;
        self.token.combine(token);
    }

    proof fn split_ownership_to(tracked &mut self, fraction: real) -> (tracked ownership:
        AllocationOwnershipFractionToken) {
        AllocationOwnershipFractionToken { token: self.token.split_ownership_to(fraction) }
    }

    proof fn combine_ownership(tracked &mut self, tracked ownership: AllocationOwnershipFractionToken) {
        let tracked AllocationOwnershipFractionToken { token } = ownership;
        self.token.combine_ownership(token);
    }

    proof fn borrow_ownership(tracked &self) -> (tracked ownership: &AllocationOwnershipFractionToken) {
        self.token.borrow_ownership()
    }

    proof fn lemma_always_true(tracked &self) {
        let tracked _ = self.token.borrow_ownership();
    }
}

impl wcontainers_memory_write_logs::memory_allocation::MemoryWriteLogs for MemoryWriteLogs {
    closed spec fn logs(&self) -> WriterEventLogs {
        self.opened.logs()
    }

    closed spec fn id(&self) -> Loc {
        self.opened.id()
    }

    proof fn lemma_is_consistent(tracked &self) {
        let tracked primitive = self.opened.borrow_memory_write_logs();
        primitive.logs.lemma_is_consistent();
    }
}

impl wcontainers_memory_write_logs::memory_writer::MemoryWriter for MemoryWriter {
    type AllocationOwnershipFractionToken = AllocationOwnershipFractionToken;

    type AllocationAttachmentFractionToken = AllocationAttachmentFractionToken;

    type AddressSpaceEvidence = AddressSpaceEvidence;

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

    proof fn new_address_space() -> (tracked made: (AddressSpaceEvidence, AddressSpaceMembershipToken)) {
        let tracked state = EndedState::of_new_address_space();
        let tracked evidence = AddressSpaceEvidence { identity: state.address_space() };
        (evidence, AddressSpaceMembershipToken { state })
    }

    proof fn new_allocation(
        allocation: MemoryAllocationIdentifier,
        policy: WriterPolicyDefinition,
        access_ordering: AccessOrdering,
    ) -> (tracked ownership: AllocationOwnershipFractionToken) {
        AllocationOwnershipFractionToken {
            token: OwnershipToken::new_allocation(allocation, policy.allows@, access_ordering),
        }
    }

    proof fn attach(
        tracked credit: OpenInvariantCredit,
        tracked ownership: AllocationOwnershipFractionToken,
        tracked address_space: &AddressSpaceEvidence,
        coherence: Coherence,
    ) -> (tracked attachment: AllocationAttachmentFractionToken) {
        let tracked AllocationOwnershipFractionToken { token } = ownership;
        AllocationAttachmentFractionToken {
            token: AttachmentToken::attach(credit, token, address_space.identity, coherence),
        }
    }

    proof fn detach(
        tracked credit: OpenInvariantCredit,
        tracked attachment: AllocationAttachmentFractionToken,
    ) -> (tracked ownership: AllocationOwnershipFractionToken) {
        let tracked AllocationAttachmentFractionToken { token } = attachment;
        AllocationOwnershipFractionToken { token: AttachmentToken::detach(credit, token) }
    }

    proof fn split_membership_to(tracked &mut self, address_space: Loc) -> (tracked tasks:
        AddressSpaceMembershipToken) {
        AddressSpaceMembershipToken { state: self.state.borrow_mut().split_membership_to(address_space) }
    }

    proof fn end_membership(tracked &mut self, address_space: Loc) -> (tracked tasks:
        AddressSpaceMembershipToken) {
        AddressSpaceMembershipToken { state: self.state.borrow_mut().end_membership(address_space) }
    }

    proof fn combine_membership(tracked &mut self, address_space: Loc, tracked tasks: AddressSpaceMembershipToken) {
        let tracked AddressSpaceMembershipToken { state } = tasks;
        let said = state.said;
        if self.writer_state().belongs_to(address_space) {
            self.state.borrow_mut().combine_membership(address_space, state);
        } else {
            self.state.borrow_mut().begin_membership(state);
            assert(wcontainers_memory_write_logs::memory_writer::no_membership().known
                =~= crate::membership::membership_begun_with(said).known);
        }
    }

    proof fn lemma_membership_fraction_is_bounded(tracked &mut self, tracked tasks: &AddressSpaceMembershipToken) {
        self.state.borrow_mut().lemma_membership_fraction_is_bounded(&tasks.state);
    }

    proof fn attach_new_allocation(
        tracked &mut self,
        tracked credit: OpenInvariantCredit,
        tracked ownership: AllocationOwnershipFractionToken,
        tracked address_space: &AddressSpaceEvidence,
        coherence: Coherence,
    ) -> (tracked attachment: AllocationAttachmentFractionToken) {
        let tracked AllocationOwnershipFractionToken { token } = ownership;
        AllocationAttachmentFractionToken {
            token: self.state.borrow_mut().attach_new_allocation(
                credit,
                token,
                address_space.identity,
                coherence,
            ),
        }
    }

    proof fn observe_close_of_writers_that_left(
        tracked &mut self,
        tracked credit: OpenInvariantCredit,
        tracked attachment: &AllocationAttachmentFractionToken,
        tracked tasks: &AddressSpaceMembershipToken,
    ) {
        self.state.borrow_mut().observe_close_of_writers_that_left(
            credit,
            &attachment.token,
            &tasks.state,
        );
    }

    proof fn observe_checkpoint(
        tracked &mut self,
        tracked logs: &mut MemoryWriteLogs,
        tracked attachment: &AllocationAttachmentFractionToken,
    ) {
        self.state.borrow_mut().observe_checkpoint(&mut logs.opened, &attachment.token);
    }

    proof fn observe_write(
        tracked &mut self,
        tracked logs: &mut MemoryWriteLogs,
        tracked attachment: &AllocationAttachmentFractionToken,
        position: nat,
        value: u8,
    ) {
        self.state.borrow_mut().observe_write(&mut logs.opened, &attachment.token, position, value);
    }

    proof fn observe_read(
        tracked &mut self,
        tracked logs: &mut MemoryWriteLogs,
        tracked attachment: &AllocationAttachmentFractionToken,
        position: nat,
        value: u8,
    ) {
        self.state.borrow_mut().observe_read(&mut logs.opened, &attachment.token, position, value);
    }

    proof fn replace_policy(
        tracked &self,
        tracked credit: OpenInvariantCredit,
        tracked attachment: AllocationAttachmentFractionToken,
        policy: WriterPolicyDefinition,
        access_ordering: AccessOrdering,
    ) -> (tracked replaced: AllocationAttachmentFractionToken) {
        let before = attachment.token@;
        let tracked AllocationAttachmentFractionToken { token } = attachment;
        let tracked token = self.state.borrow().replace_policy(
            credit,
            token,
            policy.allows@,
            access_ordering,
        );
        let logs = choose|logs: WriterEventLogs| #[trigger]
            wcontainers_memory_write_logs::memory_writer::is_policy_replaced(
                token@,
                before,
                self.state@@,
                policy.allows@,
                access_ordering,
                logs,
            );
        let tracked replaced = AllocationAttachmentFractionToken { token };
        assert(wcontainers_memory_write_logs::memory_writer::is_policy_replaced(
            <AllocationAttachmentFractionToken as wcontainers_memory_write_logs::allocation_ownership::AllocationAttachmentFractionToken>::attachment(
            &replaced),
            <AllocationAttachmentFractionToken as wcontainers_memory_write_logs::allocation_ownership::AllocationAttachmentFractionToken>::attachment(
            &attachment),
            <MemoryWriter as wcontainers_memory_write_logs::memory_writer::MemoryWriter>::writer_state(
            self),
            <WriterPolicyDefinition as wcontainers_memory_write_logs::writer_policy::WriterPolicyDefinition>::allows(
            &policy),
            access_ordering,
            logs,
        ));
        replaced
    }

    proof fn find_logs_when_alone(
        tracked &self,
        tracked credit: OpenInvariantCredit,
        tracked attachment: &AllocationAttachmentFractionToken,
    ) -> (logs: WriterEventLogs) {
        self.state.borrow().find_logs_when_alone(credit, &attachment.token)
    }

    proof fn lemma_alone_excludes_other_writers(
        tracked &mut self,
        tracked credit: OpenInvariantCredit,
        tracked attachment: &AllocationAttachmentFractionToken,
        tracked other: &Self,
        tracked other_attachment: &AllocationAttachmentFractionToken,
    ) {
        self.state.borrow_mut().lemma_alone_excludes_other_writers(
            credit,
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

    proof fn lemma_alone_reads_its_last_value(
        &self,
        before: &Self,
        target: MemoryViewTarget,
        offset: u64,
        values: Seq<u8>,
    ) {
        crate::logged_accesses::lemma_alone_reads_its_last_value(
            self.writer_state(),
            before.writer_state(),
            target,
            offset,
            values,
        )
    }
}

} // verus!
