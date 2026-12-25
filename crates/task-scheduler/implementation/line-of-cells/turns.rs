// The fractions of access turns' ownership that the line keeps, and how a task and the line pass them to each other; nothing here is executed.
use vstd::prelude::*;
use vstd::resource::frac_opt::Frac;
use wcontainers_kernel_core::Task;
use wcontainers_memory::MemoryWriterOf;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_memory_write_logs::memory_allocation::{AccessTurn, AccessTurnLoc};
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;

use crate::kernel_task::*;

verus! {

/// Fractions of access turns' ownership that no memory writer has, each under its access turn.
pub(crate) type TurnTokens = Map<AccessTurnLoc, Frac<AccessTurn>>;

/// The fraction of the access turn's ownership, 0 when there is none.
pub(crate) open spec fn fraction_of(
    fractions: Map<AccessTurnLoc, real>,
    turn: AccessTurnLoc,
) -> real {
    if fractions.contains_key(turn) {
        fractions.index(turn)
    } else {
        0real
    }
}

/// The fractions of the tokens, each under its access turn.
pub(crate) open spec fn fractions_of_tokens(tokens: TurnTokens) -> Map<AccessTurnLoc, real> {
    Map::new(tokens.dom(), |turn: AccessTurnLoc| tokens.index(turn).frac())
}

/// Whether each token is of the access turn that it is under, and is a positive fraction of its ownership.
pub(crate) open spec fn are_under_their_turns(tokens: TurnTokens) -> bool {
    forall|turn: AccessTurnLoc| #[trigger]
        tokens.contains_key(turn) ==> AccessTurnLoc(tokens.index(turn).id()) == turn && 0real
            < tokens.index(turn).frac()
}

/// What a dequeue gives the task of the access turn: all that the line keeps of an exclusive one, or half of another one.
pub(crate) open spec fn dequeued_fraction(
    kept_turns: Map<AccessTurnLoc, real>,
    turn: AccessTurnLoc,
    serial_turns: Set<AccessTurnLoc>,
) -> real {
    if serial_turns.contains(turn) {
        kept_turns.index(turn)
    } else {
        kept_turns.index(turn) / 2real
    }
}

/// The fractions that a dequeue gives the task, each under its access turn.
pub(crate) open spec fn dequeued_fractions(
    kept_turns: Map<AccessTurnLoc, real>,
    relevant_turns: Set<AccessTurnLoc>,
    serial_turns: Set<AccessTurnLoc>,
) -> Map<AccessTurnLoc, real> {
    Map::new(
        relevant_turns,
        |turn: AccessTurnLoc| dequeued_fraction(kept_turns, turn, serial_turns),
    )
}

/// What the line keeps after a dequeue of a task that needs these access turns.
pub(crate) open spec fn kept_after_dequeue(
    kept_turns: Map<AccessTurnLoc, real>,
    relevant_turns: Set<AccessTurnLoc>,
    serial_turns: Set<AccessTurnLoc>,
) -> Map<AccessTurnLoc, real> {
    Map::new(
        kept_turns.dom().filter(
            |turn: AccessTurnLoc| !(serial_turns.contains(turn) && relevant_turns.contains(turn)),
        ),
        |turn: AccessTurnLoc|
            if relevant_turns.contains(turn) {
                kept_turns.index(turn) / 2real
            } else {
                kept_turns.index(turn)
            },
    )
}

/// What the line keeps after it received these fractions from a task.
pub(crate) open spec fn kept_after_receive(
    kept_turns: Map<AccessTurnLoc, real>,
    owned_turns: Map<AccessTurnLoc, real>,
) -> Map<AccessTurnLoc, real> {
    Map::new(
        kept_turns.dom().union(owned_turns.dom()),
        |turn: AccessTurnLoc| fraction_of(kept_turns, turn) + fraction_of(owned_turns, turn),
    )
}

/// Gives the task what a dequeue gives it of each access turn that it needs, and keeps the rest.
pub(crate) proof fn give_turns_to_task<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
>(
    tracked kept_turns: &mut TurnTokens,
    tracked kernel_task: &mut Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
    relevant_turns: Set<AccessTurnLoc>,
    serial_turns: Set<AccessTurnLoc>,
)
    requires
        are_under_their_turns(*old(kept_turns)),
        relevant_turns.subset_of(old(kept_turns).dom()),
        old(kernel_task).memory_writer.writer_state().owned_turns.dom().disjoint(relevant_turns),
    ensures
        are_under_their_turns(*final(kept_turns)),
        fractions_of_tokens(*final(kept_turns)) == kept_after_dequeue(
            fractions_of_tokens(*old(kept_turns)),
            relevant_turns,
            serial_turns,
        ),
        is_same_but_turns::<Memory, _, _>(*final(kernel_task), *old(kernel_task)),
        final(kernel_task).memory_writer.writer_state().owned_turns == old(
            kernel_task,
        ).memory_writer.writer_state().owned_turns.union_prefer_right(
            dequeued_fractions(fractions_of_tokens(*old(kept_turns)), relevant_turns, serial_turns),
        ),
    decreases relevant_turns.len(),
{
    broadcast use vstd::set::group_set_lemmas;

    let ghost before = *kept_turns;
    let ghost task_before = *kernel_task;
    let ghost had = task_before.memory_writer.writer_state().owned_turns;
    let ghost kept = fractions_of_tokens(before);
    let ghost dequeued = dequeued_fractions(kept, relevant_turns, serial_turns);
    if relevant_turns.len() == 0 {
        assert(relevant_turns =~= Set::<AccessTurnLoc>::empty());
        lemma_is_same_as_itself::<Memory, _>(task_before);
        assert(kept_after_dequeue(kept, relevant_turns, serial_turns) =~= kept);
        assert(had.union_prefer_right(dequeued) =~= had);
    } else {
        let one = relevant_turns.choose();
        let rest = relevant_turns.remove(one);
        assert(before.dom().contains(one));
        let tracked mut token = kept_turns.tracked_remove(one);
        assert(!had.dom().contains(one));
        if serial_turns.contains(one) {
            receive_turn::<Memory, _, _>(kernel_task, token);
        } else {
            let tracked half = token.split();
            kept_turns.tracked_insert(one, token);
            receive_turn::<Memory, _, _>(kernel_task, half);
        }
        let ghost between = *kept_turns;
        let ghost task_between = *kernel_task;
        let ghost had_between = task_between.memory_writer.writer_state().owned_turns;
        assert(had_between =~= had.insert(one, dequeued_fraction(kept, one, serial_turns)));
        assert(rest.subset_of(between.dom()));
        assert(had_between.dom().disjoint(rest));
        give_turns_to_task::<Memory, _, _>(kept_turns, kernel_task, rest, serial_turns);
        lemma_same_but_turns::<Memory, _, _>(*kernel_task, task_between, task_before);
        let ghost kept_between = fractions_of_tokens(between);
        assert forall|turn: AccessTurnLoc| #[trigger]
            before.contains_key(turn) && turn != one implies between.contains_key(turn)
            && kept_between.index(turn) == kept.index(turn) by {}
        assert(kept_after_dequeue(kept_between, rest, serial_turns) =~= kept_after_dequeue(
            kept,
            relevant_turns,
            serial_turns,
        ));
        let ghost dequeued_rest = dequeued_fractions(kept_between, rest, serial_turns);
        assert(had_between.union_prefer_right(dequeued_rest) =~= had.union_prefer_right(dequeued))
            by {
            assert forall|turn: AccessTurnLoc| #[trigger]
                rest.contains(turn) implies dequeued.index(turn) == dequeued_rest.index(turn) by {
                assert(before.dom().contains(turn));
            }
        }
    }
}

/// Gives the line every fraction that the task has, each joined with what the line keeps of that access turn.
pub(crate) proof fn receive_turns_of_task<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
    ProcessorState,
>(
    tracked kept_turns: &mut TurnTokens,
    tracked kernel_task: &mut Task<Tables, ProcessorState, MemoryWriterOf<Memory>>,
    turns: Set<AccessTurnLoc>,
)
    requires
        are_under_their_turns(*old(kept_turns)),
        old(kernel_task).memory_writer.writer_state().owned_turns.dom() == turns,
    ensures
        are_under_their_turns(*final(kept_turns)),
        fractions_of_tokens(*final(kept_turns)) == kept_after_receive(
            fractions_of_tokens(*old(kept_turns)),
            old(kernel_task).memory_writer.writer_state().owned_turns,
        ),
        is_same_but_turns::<Memory, _, _>(*final(kernel_task), *old(kernel_task)),
        final(kernel_task).memory_writer.writer_state().owned_turns == Map::<
            AccessTurnLoc,
            real,
        >::empty(),
    decreases turns.len(),
{
    broadcast use vstd::set::group_set_lemmas;

    let ghost before = *kept_turns;
    let ghost task_before = *kernel_task;
    let ghost had = task_before.memory_writer.writer_state().owned_turns;
    let ghost kept = fractions_of_tokens(before);
    if turns.len() == 0 {
        assert(turns =~= Set::<AccessTurnLoc>::empty());
        lemma_is_same_as_itself::<Memory, _>(task_before);
        assert(had =~= Map::<AccessTurnLoc, real>::empty());
        assert(kept_after_receive(kept, had) =~= kept);
    } else {
        let one = turns.choose();
        let rest = turns.remove(one);
        assert(had.dom().contains(one));
        assert(had.contains_key(one));
        let tracked mut given = give_turn::<Memory, _, _>(kernel_task, one, had.index(one));
        given.bounded();
        if before.contains_key(one) {
            let tracked token = kept_turns.tracked_remove(one);
            given.combine(token);
        }
        kept_turns.tracked_insert(one, given);
        let ghost between = *kept_turns;
        let ghost task_between = *kernel_task;
        let ghost had_between = task_between.memory_writer.writer_state().owned_turns;
        assert(had_between =~= had.remove(one));
        receive_turns_of_task::<Memory, _, _>(kept_turns, kernel_task, rest);
        lemma_same_but_turns::<Memory, _, _>(*kernel_task, task_between, task_before);
        let ghost kept_between = fractions_of_tokens(between);
        assert(kept_after_receive(kept_between, had_between) =~= kept_after_receive(kept, had)) by {
            assert forall|turn: AccessTurnLoc| turn != one implies kept_between.contains_key(turn)
                == kept.contains_key(turn) && (kept.contains_key(turn) ==> kept_between.index(turn)
                == kept.index(turn)) by {
                assert(between.dom().contains(turn) == before.dom().contains(turn));
            }
        }
    }
}

} // verus!
