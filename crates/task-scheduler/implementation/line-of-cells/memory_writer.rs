// What a run keeps of the memory writer: its identity, its fractions of turns' ownership, the address spaces it belongs to, and the relevant turns of each.
use vstd::prelude::*;
use wcontainers_kernel_core::Task;
use wcontainers_memory::MemoryWriterOf;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_shard::MemoryShard;
use wcontainers_memory_write_logs::memory_writer::{MemoryWriter as _, MemoryWriterState};
use wcontainers_precise_instruction_set::PreciseInstructionSet;
use wcontainers_processor_architecture::{InstructionBehavior, MemoryDelta, ProcessorArchitecture};
use wcontainers_volatile_bytes::VolatileBytes as _;

verus! {

/// Whether the memory writer kept its identity, its fractions of turns' ownership, the address spaces it belongs to, and the relevant turns of each.
pub(crate) open spec fn keeps_memberships_and_turns(
    after: MemoryWriterState,
    before: MemoryWriterState,
) -> bool {
    &&& after.identity == before.identity
    &&& after.owned_turns == before.owned_turns
    &&& after.memberships.dom() == before.memberships.dom()
    &&& forall|address_space| #[trigger]
        before.belongs_to(address_space) ==> {
            &&& after.membership(address_space).membership_fraction == before.membership(
                address_space,
            ).membership_fraction
            &&& after.membership(address_space).relevant_turns == before.membership(
                address_space,
            ).relevant_turns
        }
}

/// Shows that a memory writer that kept its memberships and turns twice kept them.
proof fn lemma_keeps_is_transitive(
    last: MemoryWriterState,
    middle: MemoryWriterState,
    first: MemoryWriterState,
)
    requires
        keeps_memberships_and_turns(last, middle),
        keeps_memberships_and_turns(middle, first),
    ensures
        keeps_memberships_and_turns(last, first),
{
    assert forall|address_space| #[trigger] first.belongs_to(address_space) implies {
        &&& last.membership(address_space).membership_fraction == first.membership(
            address_space,
        ).membership_fraction
        &&& last.membership(address_space).relevant_turns == first.membership(
            address_space,
        ).relevant_turns
    } by {
        assert(first.memberships.dom().contains(address_space));
        assert(middle.memberships.dom().contains(address_space));
        assert(middle.belongs_to(address_space));
    }
}

/// Shows that a checkpoint keeps the memory writer's memberships and turns.
proof fn lemma_checkpoint_keeps(
    after: MemoryWriterState,
    before: MemoryWriterState,
    attachment: wcontainers_memory_write_logs::allocation_ownership::AllocationAttachmentFraction,
)
    requires
        wcontainers_memory_write_logs::memory_writer::is_after_checkpoint(
            after,
            before,
            attachment,
        ),
    ensures
        keeps_memberships_and_turns(after, before),
{
    assert(after.memberships.dom() =~= before.memberships.dom());
}

/// Shows that an event added to a log keeps the memory writer's memberships and turns.
proof fn lemma_event_keeps(
    before: MemoryWriterState,
    attachment: wcontainers_memory_write_logs::allocation_ownership::AllocationAttachmentFraction,
    event: wcontainers_memory_write_logs::memory_allocation::WriterEvent,
)
    requires
        before.belongs_to(attachment.identifier.address_space),
    ensures
        keeps_memberships_and_turns(
            wcontainers_memory_write_logs::memory_writer::with_event(before, attachment, event),
            before,
        ),
{
    let after = wcontainers_memory_write_logs::memory_writer::with_event(before, attachment, event);
    assert(after.memberships.dom() =~= before.memberships.dom());
}

/// Shows that reads of one memory shard keep the memory writer's memberships and turns.
proof fn lemma_reads_keep(
    after: MemoryWriterState,
    before: MemoryWriterState,
    target: wcontainers_memory_write_logs::MemoryViewTarget,
    offset: u64,
    values: Seq<u8>,
)
    requires
        wcontainers_memory_write_logs::reads_are_logged(after, before, target, offset, values),
    ensures
        keeps_memberships_and_turns(after, before),
    decreases values.len(),
{
    reveal_with_fuel(wcontainers_memory_write_logs::reads_are_logged, 2);
    if values.len() == 0 || target.attachment.identifier.coherence is NonCoherent {
    } else {
        let (middle, checkpointed) = choose|
            middle: MemoryWriterState,
            checkpointed: MemoryWriterState,
        |
            #![trigger wcontainers_memory_write_logs::memory_writer::is_after_checkpoint(checkpointed, middle, target.attachment)]
            wcontainers_memory_write_logs::reads_are_logged(
                middle,
                before,
                target,
                offset,
                values.drop_last(),
            ) && wcontainers_memory_write_logs::memory_writer::is_after_checkpoint(
                checkpointed,
                middle,
                target.attachment,
            ) && wcontainers_memory_write_logs::memory_writer::read_is_logged(
                after,
                checkpointed,
                target.attachment,
                (target.start + offset + values.len() - 1) as nat,
                values.last(),
            );
        lemma_reads_keep(middle, before, target, offset, values.drop_last());
        lemma_checkpoint_keeps(checkpointed, middle, target.attachment);
        lemma_event_keeps(
            checkpointed,
            target.attachment,
            wcontainers_memory_write_logs::memory_allocation::WriterEvent::Read(
                wcontainers_memory_write_logs::memory_writer::write_through(
                    checkpointed,
                    target.attachment,
                    (target.start + offset + values.len() - 1) as nat,
                    values.last(),
                ),
            ),
        );
        lemma_keeps_is_transitive(checkpointed, middle, before);
        if after != checkpointed {
            lemma_keeps_is_transitive(after, checkpointed, before);
        }
    }
}

/// Shows that writes to one memory shard keep the memory writer's memberships and turns.
proof fn lemma_writes_keep(
    after: MemoryWriterState,
    before: MemoryWriterState,
    target: wcontainers_memory_write_logs::MemoryViewTarget,
    offset: u64,
    values: Seq<u8>,
)
    requires
        wcontainers_memory_write_logs::writes_are_logged(after, before, target, offset, values),
    ensures
        keeps_memberships_and_turns(after, before),
    decreases values.len(),
{
    reveal_with_fuel(wcontainers_memory_write_logs::writes_are_logged, 2);
    if values.len() > 0 {
        let (middle, checkpointed) = choose|
            middle: MemoryWriterState,
            checkpointed: MemoryWriterState,
        |
            #![trigger wcontainers_memory_write_logs::memory_writer::is_after_checkpoint(checkpointed, middle, target.attachment)]
            wcontainers_memory_write_logs::writes_are_logged(
                middle,
                before,
                target,
                offset,
                values.drop_last(),
            ) && wcontainers_memory_write_logs::memory_writer::is_after_checkpoint(
                checkpointed,
                middle,
                target.attachment,
            ) && after == wcontainers_memory_write_logs::memory_writer::with_event(
                checkpointed,
                target.attachment,
                wcontainers_memory_write_logs::memory_allocation::WriterEvent::Write(
                    wcontainers_memory_write_logs::writes_to(
                        checkpointed,
                        target,
                        offset,
                        values,
                    ).last(),
                ),
            );
        lemma_writes_keep(middle, before, target, offset, values.drop_last());
        lemma_checkpoint_keeps(checkpointed, middle, target.attachment);
        lemma_event_keeps(
            checkpointed,
            target.attachment,
            wcontainers_memory_write_logs::memory_allocation::WriterEvent::Write(
                wcontainers_memory_write_logs::writes_to(
                    checkpointed,
                    target,
                    offset,
                    values,
                ).last(),
            ),
        );
        lemma_keeps_is_transitive(checkpointed, middle, before);
        lemma_keeps_is_transitive(after, checkpointed, before);
    }
}

/// Shows that states that each keep the memberships and turns of the one before keep those of the first.
proof fn lemma_states_keep(states: Seq<MemoryWriterState>, last: int)
    requires
        0 <= last < states.len(),
        forall|index: int|
            0 <= index < last ==> keeps_memberships_and_turns(
                #[trigger] states[index + 1],
                states[index],
            ),
    ensures
        keeps_memberships_and_turns(states[last], states[0]),
    decreases last,
{
    if last > 0 {
        assert(keeps_memberships_and_turns(states[(last - 1) + 1], states[last - 1]));
        lemma_states_keep(states, last - 1);
        lemma_keeps_is_transitive(states[last], states[last - 1], states[0]);
    }
}

/// Shows that accesses to bytes keep the memory writer's memberships and turns.
proof fn lemma_accesses_keep<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
>(
    copies: wcontainers_logical_core::TranslationLookasideBuffer<Memory, Tables>,
    memory_capabilities: Tables,
    bytes: Seq<(u64, u8)>,
    access: wcontainers_memory_shard::Access,
    after: MemoryWriterState,
    before: MemoryWriterState,
)
    requires
        wcontainers_guest_executor::accesses_bytes::<Memory, Tables>(
            copies,
            memory_capabilities,
            bytes,
            access,
            after,
            before,
        ),
    ensures
        keeps_memberships_and_turns(after, before),
{
    let states = choose|states: Seq<MemoryWriterState>|
        {
            &&& #[trigger] states.len() == bytes.len() + 1
            &&& states[0] == before
            &&& states.last() == after
            &&& forall|index: int|
                0 <= index < bytes.len() ==> if access is Write {
                    wcontainers_logical_core::copy_wrote_value(
                        copies,
                        memory_capabilities,
                        bytes[index].0,
                        bytes[index].1,
                        #[trigger] states[index + 1],
                        states[index],
                    )
                } else {
                    wcontainers_logical_core::copy_read_value(
                        copies,
                        memory_capabilities,
                        bytes[index].0,
                        bytes[index].1,
                        access,
                        #[trigger] states[index + 1],
                        states[index],
                    )
                }
        };
    assert forall|index: int| 0 <= index < states.len() - 1 implies keeps_memberships_and_turns(
        #[trigger] states[index + 1],
        states[index],
    ) by {
        let address = bytes[index].0;
        let value = bytes[index].1;
        let asked = if access is Write {
            wcontainers_memory_shard::Access::Write
        } else {
            access
        };
        let (start_in_task, start, shard) = choose|
            start_in_task: u64,
            start: u64,
            shard: MemoryShard<Memory::View>,
        | #[trigger]
            wcontainers_logical_core::copy_allows_access(
                copies,
                memory_capabilities,
                start_in_task,
                start,
                shard,
                address,
                1,
                asked,
            ) && if access is Write {
                wcontainers_memory_write_logs::writes_are_logged(
                    states[index + 1],
                    states[index],
                    shard.backing.spec_view_target(),
                    (address - start_in_task - start) as u64,
                    seq![value],
                )
            } else {
                wcontainers_memory_write_logs::reads_are_logged(
                    states[index + 1],
                    states[index],
                    shard.backing.spec_view_target(),
                    (address - start_in_task - start) as u64,
                    seq![value],
                )
            };
        if access is Write {
            lemma_writes_keep(
                states[index + 1],
                states[index],
                shard.backing.spec_view_target(),
                (address - start_in_task - start) as u64,
                seq![value],
            );
        } else {
            lemma_reads_keep(
                states[index + 1],
                states[index],
                shard.backing.spec_view_target(),
                (address - start_in_task - start) as u64,
                seq![value],
            );
        }
    }
    lemma_states_keep(states, states.len() - 1);
}

/// Shows that the instructions of a run keep the memory writer's memberships and turns.
proof fn lemma_steps_keep_the_memory_writer<
    Architecture: ProcessorArchitecture,
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    PreciseSet: PreciseInstructionSet<Architecture>,
>(
    precise_instruction_set: PreciseSet,
    copies: wcontainers_logical_core::TranslationLookasideBuffer<Memory, Tables>,
    memory_capabilities: Tables,
    processors: Seq<Architecture::ProcessorState>,
    instruction_memory: Seq<Seq<MemoryDelta<'static, Architecture>>>,
    data_memory: Seq<Seq<MemoryDelta<'static, Architecture>>>,
    writer_states: Seq<MemoryWriterState>,
) where Architecture::PreciseInstruction: InstructionBehavior<Architecture>
    requires
        processors.len() > 0,
        wcontainers_guest_executor::steps::<Architecture, Memory, Tables>(
            precise_instruction_set,
            copies,
            memory_capabilities,
            processors,
            instruction_memory,
            data_memory,
            writer_states,
        ),
    ensures
        keeps_memberships_and_turns(writer_states.last(), writer_states[0]),
{
    assert forall|index: int|
        0 <= index < writer_states.len() - 1 implies keeps_memberships_and_turns(
        #[trigger] writer_states[index + 1],
        writer_states[index],
    ) by {
        let instructions = instruction_memory[index];
        let before = wcontainers_processor_architecture::RelativeMachineState {
            processor: processors[index],
            memory_mutations: data_memory[index],
        };
        let after = wcontainers_precise_instruction_set::state_after(
            precise_instruction_set,
            before,
            instruction_memory[index],
        );
        let stored = wcontainers_guest_executor::assigned_bytes(
            after.memory_mutations.skip(data_memory[index].len() as int),
        );
        let (fetched, loaded) = choose|fetched: MemoryWriterState, loaded: MemoryWriterState|
            {
                &&& wcontainers_guest_executor::reads(
                    copies,
                    memory_capabilities,
                    #[trigger] instruction_memory[index],
                    wcontainers_memory_shard::Access::Execute,
                    fetched,
                    writer_states[index],
                )
                &&& #[trigger] wcontainers_guest_executor::reads(
                    copies,
                    memory_capabilities,
                    data_memory[index],
                    wcontainers_memory_shard::Access::Read,
                    loaded,
                    fetched,
                )
                &&& wcontainers_guest_executor::accesses_bytes(
                    copies,
                    memory_capabilities,
                    stored,
                    wcontainers_memory_shard::Access::Write,
                    writer_states[index + 1],
                    loaded,
                )
            };
        lemma_accesses_keep::<Memory, Tables>(
            copies,
            memory_capabilities,
            wcontainers_guest_executor::assigned_bytes(instruction_memory[index]),
            wcontainers_memory_shard::Access::Execute,
            fetched,
            writer_states[index],
        );
        lemma_accesses_keep::<Memory, Tables>(
            copies,
            memory_capabilities,
            wcontainers_guest_executor::assigned_bytes(data_memory[index]),
            wcontainers_memory_shard::Access::Read,
            loaded,
            fetched,
        );
        lemma_accesses_keep::<Memory, Tables>(
            copies,
            memory_capabilities,
            stored,
            wcontainers_memory_shard::Access::Write,
            writer_states[index + 1],
            loaded,
        );
        lemma_keeps_is_transitive(loaded, fetched, writer_states[index]);
        lemma_keeps_is_transitive(writer_states[index + 1], loaded, writer_states[index]);
    }
    lemma_states_keep(writer_states, writer_states.len() - 1);
}

/// Shows that a run keeps the memory writer's memberships and turns.
pub(crate) proof fn lemma_run_keeps_memberships_and_turns<
    Architecture: ProcessorArchitecture,
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    Flag: wcontainers_interrupter::InterruptFlag,
    PreciseSet: PreciseInstructionSet<Architecture>,
>(
    after: Task<Tables, Architecture::ProcessorState, MemoryWriterOf<Memory>>,
    before: Task<Tables, Architecture::ProcessorState, MemoryWriterOf<Memory>>,
    copies: wcontainers_logical_core::TranslationLookasideBuffer<Memory, Tables>,
    precise_instruction_set: PreciseSet,
    interrupt_flag: Flag,
    stopped: wcontainers_guest_executor::Stop<Flag::InterruptReceipt>,
) where Architecture::PreciseInstruction: InstructionBehavior<Architecture>
    requires
        wcontainers_kernel_core::is_after_run::<Architecture, Memory, Tables, Flag>(
            after,
            before,
            copies,
            precise_instruction_set,
            interrupt_flag,
            stopped,
        ),
    ensures
        keeps_memberships_and_turns(
            after.memory_writer.writer_state(),
            before.memory_writer.writer_state(),
        ),
{
    let (processors, writer_states, instruction_memory, data_memory) = choose|
        processors: Seq<Architecture::ProcessorState>,
        writer_states: Seq<MemoryWriterState>,
        instruction_memory: Seq<Seq<MemoryDelta<'static, Architecture>>>,
        data_memory: Seq<Seq<MemoryDelta<'static, Architecture>>>,
    |
        {
            &&& #[trigger] wcontainers_guest_executor::steps(
                precise_instruction_set,
                copies,
                before.memory_capabilities,
                processors,
                instruction_memory,
                data_memory,
                writer_states,
            )
            &&& writer_states[0] == before.memory_writer.writer_state()
            &&& writer_states.last() == after.memory_writer.writer_state()
            &&& wcontainers_guest_executor::is_expected_stop::<Architecture, _>(processors, stopped)
        };
    lemma_steps_keep_the_memory_writer::<Architecture, Memory, Tables, PreciseSet>(
        precise_instruction_set,
        copies,
        before.memory_capabilities,
        processors,
        instruction_memory,
        data_memory,
        writer_states,
    );
}

} // verus!
