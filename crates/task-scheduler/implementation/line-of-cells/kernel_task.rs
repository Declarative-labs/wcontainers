// What the proofs of the line say of a kernel core task: where it can run, and how joins and access turns change it.
use vstd::prelude::*;
use vstd::resource::frac_opt::Frac;
use wcontainers_address_space::AddressSpaceCapability as _;
use wcontainers_capability_table::CapabilityTable as _;
use wcontainers_infallible_partial_eq::InfalliblePartialEq as _;
use wcontainers_kernel_core::Task;
use wcontainers_machine_owned::{MachineIdentifier, MachineOwned as _};
use wcontainers_memory::MemoryWriterOf;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_write_logs::memory_allocation::{AccessTurn, AccessTurnLoc};
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_task_scheduler::*;

use crate::awaited_changes::PartialAddressSpaces;

verus! {

/// The type of the capabilities that a table has for its address spaces.
pub(crate) type AddressSpaceCapabilityOf<Memory, Tables> =
    wcontainers_logical_core::AddressSpaceCapability<Memory, Tables>;

/// Whether a task runner of the machine can run the task once it has the turns that it needs.
#[verifier::opaque]
pub(crate) open spec fn can_run<Memory: wcontainers_memory::Memory, ProcessorState>(
    task: Task<impl MemoryCapabilityTable<Memory>, ProcessorState, MemoryWriterOf<Memory>>,
    machine: MachineIdentifier,
) -> bool {
    let table = task.memory_capabilities;
    let writer = task.memory_writer.writer_state();
    &&& task.saved_processor_state is Some
    &&& table.machine() == machine
    &&& forall|start: u64| #[trigger]
        table.state().contains_key(start) ==> writer.belongs_to(
            table.state().index(start).identity(),
        )
}

/// Whether the table owns the address space at the start fractionally, which the capability refers to.
#[verifier::opaque]
pub(crate) open spec fn is_fractionally_owned_at<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
>(table: Tables, start: u64, capability: AddressSpaceCapabilityOf<Memory, Tables>) -> bool {
    let own = table.configs().index(start);
    &&& table.state().contains_key(start)
    &&& table.state().index(start) == capability
    &&& own.fraction + table.unowned_fraction(own.identity) < 1real
}

/// The address spaces that the table owns fractionally, each by its start and its capability.
pub(crate) open spec fn partial_address_spaces<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
>(table: Tables) -> PartialAddressSpaces<AddressSpaceCapabilityOf<Memory, Tables>> {
    |start: u64, capability: AddressSpaceCapabilityOf<Memory, Tables>|
        is_fractionally_owned_at::<Memory, Tables>(table, start, capability)
}

/// Checks whether the table has the address space of the capability at the start, for which no proof is needed.
pub(crate) fn has_address_space_at<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
>(table: &Tables, start: u64, capability: &AddressSpaceCapabilityOf<Memory, Tables>) -> bool
    no_unwind
{
    match table.get(&start) {
        Some(own) => own.eq(capability),
        None => false,
    }
}

/// Whether the two are the same task with other fractions of turns' ownership.
#[verifier::opaque]
pub(crate) open spec fn is_same_but_turns<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
>(
    after: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
    before: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
) -> bool {
    &&& after.memory_capabilities == before.memory_capabilities
    &&& after.saved_processor_state == before.saved_processor_state
    &&& without_turns(after.memory_writer.writer_state()) == without_turns(
        before.memory_writer.writer_state(),
    )
}

/// Whether only logical cores that joined address spaces and other fractions of turns' ownership took the task from `before` to `after`.
#[verifier::opaque]
pub(crate) open spec fn is_same_but_joins_and_turns<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
>(
    after: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
    before: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
) -> bool {
    &&& after.memory_capabilities.machine() == before.memory_capabilities.machine()
    &&& is_after_joining_address_spaces::<Memory, _>(
        after.memory_capabilities,
        before.memory_capabilities,
    )
    &&& after.saved_processor_state == before.saved_processor_state
    &&& without_turns(after.memory_writer.writer_state()) == without_turns(
        before.memory_writer.writer_state(),
    )
}

/// Shows that a task can run where another one can that has the same address spaces and memory writer but for its turns.
proof fn lemma_same_writer_can_run<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
>(
    after: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
    before: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
)
    requires
        after.memory_capabilities.state() == before.memory_capabilities.state(),
        after.memory_capabilities.machine() == before.memory_capabilities.machine(),
        after.saved_processor_state == before.saved_processor_state,
        without_turns(after.memory_writer.writer_state()) == without_turns(
            before.memory_writer.writer_state(),
        ),
    ensures
        forall|machine: MachineIdentifier| #[trigger]
            can_run::<Memory, _>(after, machine) == can_run::<Memory, _>(before, machine),
{
    reveal(can_run);
    let writer = after.memory_writer.writer_state();
    let writer_before = before.memory_writer.writer_state();
    assert(without_turns(writer).memberships == without_turns(writer_before).memberships);
    assert forall|address_space| #[trigger]
        writer.belongs_to(address_space) == writer_before.belongs_to(address_space) by {}
}

/// Shows that a task that twice changed only its turns is the same task, which can run where it could.
pub(crate) proof fn lemma_same_but_turns<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
>(
    third: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
    second: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
    first: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
)
    requires
        is_same_but_turns::<Memory, _, _>(third, second),
        is_same_but_turns::<Memory, _, _>(second, first),
    ensures
        is_same_but_turns::<Memory, _, _>(third, first),
        forall|machine: MachineIdentifier| #[trigger]
            can_run::<Memory, _>(third, machine) == can_run::<Memory, _>(second, machine),
{
    reveal(is_same_but_turns);
    lemma_same_writer_can_run::<Memory, _, _>(third, second);
}

/// Shows that a task that twice changed only by joins and its turns did so altogether, and can run where it could.
pub(crate) proof fn lemma_same_but_joins_and_turns<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
>(
    third: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
    second: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
    first: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
)
    requires
        is_same_but_joins_and_turns::<Memory, _, _>(third, second),
        is_same_but_joins_and_turns::<Memory, _, _>(second, first),
    ensures
        is_same_but_joins_and_turns::<Memory, _, _>(third, first),
        forall|machine: MachineIdentifier| #[trigger]
            can_run::<Memory, _>(third, machine) == can_run::<Memory, _>(second, machine),
{
    reveal(is_same_but_joins_and_turns);
    crate::join::lemma_joins_after_joins::<Memory, Tables>(
        third.memory_capabilities,
        second.memory_capabilities,
        first.memory_capabilities,
    );
    lemma_same_writer_can_run::<Memory, _, _>(third, second);
}

/// Shows that a task that changed only its turns changed only by joins and its turns.
pub(crate) proof fn lemma_turns_are_no_joins<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
>(
    after: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
    before: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
)
    requires
        is_same_but_turns::<Memory, _, _>(after, before),
    ensures
        is_same_but_joins_and_turns::<Memory, _, _>(after, before),
{
    reveal(is_same_but_turns);
    reveal(is_same_but_joins_and_turns);
    crate::join::lemma_memory_capabilities_are_after_no_join::<Memory, Tables>(
        before.memory_capabilities,
    );
}

/// Shows that a task is the same as itself.
pub(crate) proof fn lemma_is_same_as_itself<Memory: wcontainers_memory::Memory, ProcessorState>(
    task: Task<impl MemoryCapabilityTable<Memory>, ProcessorState, MemoryWriterOf<Memory>>,
)
    ensures
        is_same_but_turns::<Memory, _, _>(task, task),
{
    reveal(is_same_but_turns);
}

/// Shows that a fractionally owned address space of the task's table is one before and after joins too.
pub(crate) proof fn lemma_partial_after_joins<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
>(
    after: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
    before: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
)
    requires
        is_same_but_joins_and_turns::<Memory, _, _>(after, before),
    ensures
        forall|start: u64, capability: AddressSpaceCapabilityOf<Memory, Tables>| #[trigger]
            is_fractionally_owned_at::<Memory, Tables>(after.memory_capabilities, start, capability)
                == is_fractionally_owned_at::<Memory, Tables>(
                before.memory_capabilities,
                start,
                capability,
            ),
{
    reveal(is_same_but_joins_and_turns);
    reveal(is_fractionally_owned_at);
    let table = after.memory_capabilities;
    let table_before = before.memory_capabilities;
    table_before.lemma_always_true();
    assert forall|start: u64| #[trigger]
        table_before.state().contains_key(start) implies table.configs().index(start).fraction
        + table.unowned_fraction(table.configs().index(start).identity)
        == table_before.configs().index(start).fraction + table_before.unowned_fraction(
        table_before.configs().index(start).identity,
    ) by {
        assert(table_before.configs().dom().contains(start));
        assert(table_before.configs().contains_key(start));
    }
}

/// Shows that each address space that the task owns fractionally is of the machine that can run it.
pub(crate) proof fn lemma_partial_is_of_machine<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
>(task: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>, machine: MachineIdentifier)
    requires
        can_run::<Memory, _>(task, machine),
    ensures
        forall|start: u64, capability: AddressSpaceCapabilityOf<Memory, Tables>| #[trigger]
            is_fractionally_owned_at::<Memory, Tables>(task.memory_capabilities, start, capability)
                ==> capability.machine() == machine,
{
    reveal(can_run);
    reveal(is_fractionally_owned_at);
    task.memory_capabilities.lemma_always_true();
}

/// Adds a fraction of a turn's ownership to what the task's memory writer has of it.
pub(crate) proof fn receive_turn<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
>(
    tracked task: &mut Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
    tracked token: Frac<AccessTurn>,
)
    ensures
        is_same_but_turns::<Memory, _, _>(*final(task), *old(task)),
        final(task).memory_writer.writer_state().owned_turns == old(
            task,
        ).memory_writer.writer_state().owned_turns.insert(
            AccessTurnLoc(token.id()),
            token.frac() + if old(task).memory_writer.writer_state().owned_turns.contains_key(
                AccessTurnLoc(token.id()),
            ) {
                old(task).memory_writer.writer_state().owned_turns.index(AccessTurnLoc(token.id()))
            } else {
                0real
            },
        ),
{
    reveal(is_same_but_turns);
    task.memory_writer.receive_turn(token);
}

/// Has the task's memory writer give away a fraction of a turn's ownership that it has.
pub(crate) proof fn give_turn<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
>(
    tracked task: &mut Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
    turn: AccessTurnLoc,
    fraction: real,
) -> (tracked token: Frac<AccessTurn>)
    requires
        old(task).memory_writer.writer_state().owned_turns.contains_key(turn),
        0real < fraction < old(task).memory_writer.writer_state().owned_turns.index(turn)
            || fraction == old(task).memory_writer.writer_state().owned_turns.index(turn),
    ensures
        AccessTurnLoc(token.id()) == turn,
        token.frac() == fraction,
        is_same_but_turns::<Memory, _, _>(*final(task), *old(task)),
        final(task).memory_writer.writer_state().owned_turns == {
            let owned_before = old(task).memory_writer.writer_state().owned_turns;
            if fraction == owned_before.index(turn) {
                owned_before.remove(turn)
            } else {
                owned_before.insert(turn, owned_before.index(turn) - fraction)
            }
        },
{
    reveal(is_same_but_turns);
    task.memory_writer.give_turn(turn, fraction)
}

/// Shows that a turn is one that the task needs exactly when an address space of the task needs it.
pub(crate) proof fn lemma_relevant_turns_of<Memory: wcontainers_memory::Memory, ProcessorState>(
    kernel_task: Task<impl MemoryCapabilityTable<Memory>, ProcessorState, MemoryWriterOf<Memory>>,
    turn: AccessTurnLoc,
)
    ensures
        relevant_turns_of(kernel_task).contains(turn) == exists|start: u64| #[trigger]
            kernel_task.memory_capabilities.state().contains_key(start)
                && kernel_task.memory_writer.writer_state().membership(
                kernel_task.memory_capabilities.state().index(start).identity(),
            ).relevant_turns.contains(turn),
{
    broadcast use vstd::set::Set::lemma_flatten_contains, vstd::set::Set::lemma_map_contains;

    let address_spaces = kernel_task.memory_capabilities.state();
    let needed_at = |start: u64|
        kernel_task.memory_writer.writer_state().membership(
            address_spaces.index(start).identity(),
        ).relevant_turns;
    let lists = address_spaces.dom().map(needed_at);
    if exists|start: u64| #[trigger]
        address_spaces.contains_key(start) && needed_at(start).contains(turn) {
        let start = choose|start: u64| #[trigger]
            address_spaces.contains_key(start) && needed_at(start).contains(turn);
        assert(address_spaces.dom().contains(start));
        assert(lists.contains(needed_at(start)));
        assert(lists.flatten().contains(turn));
    }
    if lists.flatten().contains(turn) {
        let list = choose|list: Set<AccessTurnLoc>| #[trigger]
            lists.contains(list) && list.contains(turn);
        let start = choose|start: u64|
            address_spaces.dom().contains(start) && list == needed_at(start);
        assert(address_spaces.contains_key(start) && needed_at(start).contains(turn));
    }
}

/// Shows that a task needs the same turns after its memory writer kept the relevant turns of each address space and its table the address spaces.
pub(crate) proof fn lemma_relevant_turns_stay<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
>(
    after: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
    before: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
)
    requires
        after.memory_capabilities.state() == before.memory_capabilities.state(),
        forall|start: u64| #[trigger]
            before.memory_capabilities.state().contains_key(start)
                ==> after.memory_writer.writer_state().membership(
                before.memory_capabilities.state().index(start).identity(),
            ).relevant_turns == before.memory_writer.writer_state().membership(
                before.memory_capabilities.state().index(start).identity(),
            ).relevant_turns,
    ensures
        relevant_turns_of(after) == relevant_turns_of(before),
{
    assert forall|turn: AccessTurnLoc|
        relevant_turns_of(after).contains(turn) == relevant_turns_of(before).contains(turn) by {
        lemma_relevant_turns_of(after, turn);
        lemma_relevant_turns_of(before, turn);
        if relevant_turns_of(after).contains(turn) {
            let start = choose|start: u64| #[trigger]
                after.memory_capabilities.state().contains_key(start)
                    && after.memory_writer.writer_state().membership(
                    after.memory_capabilities.state().index(start).identity(),
                ).relevant_turns.contains(turn);
            assert(before.memory_capabilities.state().contains_key(start));
        }
        if relevant_turns_of(before).contains(turn) {
            let start = choose|start: u64| #[trigger]
                before.memory_capabilities.state().contains_key(start)
                    && before.memory_writer.writer_state().membership(
                    before.memory_capabilities.state().index(start).identity(),
                ).relevant_turns.contains(turn);
            assert(after.memory_capabilities.state().contains_key(start));
        }
    }
    assert(relevant_turns_of(after) =~= relevant_turns_of(before));
}

/// Shows that a memory writer of a task's address spaces with a fraction of every turn's ownership that the task needs may access them.
pub(crate) proof fn lemma_may_access_address_spaces<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
>(kernel_task: Task<Tables, ProcessorState, MemoryWriterOf<Memory>>)
    requires
        forall|start: u64| #[trigger]
            kernel_task.memory_capabilities.state().contains_key(start)
                ==> kernel_task.memory_writer.writer_state().belongs_to(
                kernel_task.memory_capabilities.state().index(start).identity(),
            ),
        relevant_turns_of(kernel_task).subset_of(
            kernel_task.memory_writer.writer_state().owned_turns.dom(),
        ),
    ensures
        wcontainers_logical_core::may_access_memory_capabilities::<Memory>(
            kernel_task.memory_writer.writer_state(),
            kernel_task.memory_capabilities,
        ),
{
    let writer = kernel_task.memory_writer.writer_state();
    assert forall|start: u64| #[trigger]
        kernel_task.memory_capabilities.state().contains_key(
            start,
        ) implies writer.may_access_address_space(
        kernel_task.memory_capabilities.state().index(start).identity(),
    ) by {
        let identity = kernel_task.memory_capabilities.state().index(start).identity();
        assert forall|turn: AccessTurnLoc|
            writer.membership(identity).relevant_turns.contains(
                turn,
            ) implies writer.owned_turns.dom().contains(turn) by {
            lemma_relevant_turns_of(kernel_task, turn);
        }
    }
}

} // verus!
