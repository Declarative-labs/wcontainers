// What one more event leaves true of a scheduler's log, for any scheduler that keeps the interface's rules.
use vstd::prelude::*;
use wcontainers_machine_owned::CoreIndex;
use wcontainers_memory_write_logs::memory_allocation::AccessTurnLoc;
use wcontainers_task_scheduler::*;

verus! {

/// Whether the events before each event of the log allow it, and access turns are received only from a task dequeued earlier.
pub(crate) open spec fn is_possible_log<Task, Preempter>(
    log: Seq<SchedulerEvent<SchedulableTask<Task, impl SchedulingParameters, Preempter>>>,
) -> bool {
    &&& forall|position: int|
        0 <= position < log.len() ==> #[trigger] is_possible_event_at(log, position)
    &&& forall|position: int|
        0 <= position < log.len() && (#[trigger] log[position]) is TurnsReceived
            ==> log[position]->TurnsReceived_dequeued_position < position
}

/// Shows that an added event does not change whether the scheduler has a task at a position up to the log's end.
pub(crate) proof fn lemma_push_keeps_task<Task>(
    log: Seq<SchedulerEvent<Task>>,
    event: SchedulerEvent<Task>,
    enqueued_position: int,
    position: int,
)
    requires
        position <= log.len(),
    ensures
        has_task_at(log.push(event), enqueued_position, position) == has_task_at(
            log,
            enqueued_position,
            position,
        ),
{
    let pushed = log.push(event);
    if has_task_at(log, enqueued_position, position) {
        assert forall|earlier: int| 0 <= earlier < position implies !((
        #[trigger] pushed[earlier]) is Dequeued && pushed[earlier]->Dequeued_enqueued_position
            == enqueued_position) by {
            assert(pushed[earlier] == log[earlier]);
        }
    }
    if has_task_at(pushed, enqueued_position, position) {
        assert(pushed[enqueued_position] == log[enqueued_position]);
        assert forall|earlier: int| 0 <= earlier < position implies !((
        #[trigger] log[earlier]) is Dequeued && log[earlier]->Dequeued_enqueued_position
            == enqueued_position) by {
            assert(pushed[earlier] == log[earlier]);
        }
    }
}

/// Shows that an added event does not change whether a dequeued task has its access turns at a position up to the log's end.
pub(crate) proof fn lemma_push_keeps_turns<Task>(
    log: Seq<SchedulerEvent<Task>>,
    event: SchedulerEvent<Task>,
    dequeued_position: int,
    position: int,
)
    requires
        position <= log.len(),
    ensures
        has_turns_at(log.push(event), dequeued_position, position) == has_turns_at(
            log,
            dequeued_position,
            position,
        ),
{
    let pushed = log.push(event);
    let received = SchedulerEvent::<Task>::TurnsReceived {
        dequeued_position: dequeued_position as nat,
    };
    if has_turns_at(log, dequeued_position, position) {
        assert forall|earlier: int| 0 <= earlier < position implies #[trigger] pushed[earlier]
            != received by {
            assert(pushed[earlier] == log[earlier]);
        }
    }
    if has_turns_at(pushed, dequeued_position, position) {
        assert(pushed[dequeued_position] == log[dequeued_position]);
        assert forall|earlier: int| 0 <= earlier < position implies #[trigger] log[earlier]
            != received by {
            assert(pushed[earlier] == log[earlier]);
        }
    }
}

/// Shows that an added event does not change whether an access turn is serial at a position up to the log's end.
pub(crate) proof fn lemma_push_keeps_access_ordering<Task>(
    log: Seq<SchedulerEvent<Task>>,
    event: SchedulerEvent<Task>,
    turn: AccessTurnLoc,
    position: int,
)
    requires
        position <= log.len(),
    ensures
        is_serial_turn_at(log.push(event), turn, position) == is_serial_turn_at(
            log,
            turn,
            position,
        ),
{
    let pushed = log.push(event);
    let serial = SchedulerEvent::<Task>::AccessOrderingSet {
        turn,
        access_ordering: AccessOrdering::Serial,
    };
    let parallel = SchedulerEvent::<Task>::AccessOrderingSet {
        turn,
        access_ordering: AccessOrdering::Parallel,
    };
    assert forall|at: int| 0 <= at < position implies #[trigger] pushed[at] == log[at] by {}
    if is_serial_turn_at(log, turn, position) {
        let set_position = choose|set_position: int|
            {
                &&& 0 <= set_position < position
                &&& #[trigger] log[set_position] == serial
                &&& forall|later: int|
                    set_position < later < position ==> #[trigger] log[later] != parallel
            };
        assert(pushed[set_position] == serial);
        assert forall|later: int| set_position < later < position implies #[trigger] pushed[later]
            != parallel by {
            assert(pushed[later] == log[later]);
        }
    }
    if is_serial_turn_at(pushed, turn, position) {
        let set_position = choose|set_position: int|
            {
                &&& 0 <= set_position < position
                &&& #[trigger] pushed[set_position] == serial
                &&& forall|later: int|
                    set_position < later < position ==> #[trigger] pushed[later] != parallel
            };
        assert(log[set_position] == serial);
        assert forall|later: int| set_position < later < position implies #[trigger] log[later]
            != parallel by {
            assert(pushed[later] == log[later]);
        }
    }
}

/// Shows that one more event changes which access turns are serial only as that event says.
pub(crate) proof fn lemma_access_ordering_after_event<Task>(
    log: Seq<SchedulerEvent<Task>>,
    event: SchedulerEvent<Task>,
    turn: AccessTurnLoc,
)
    ensures
        is_serial_turn_at(log.push(event), turn, log.len() as int + 1) == (
        if event is AccessOrderingSet && event->AccessOrderingSet_turn == turn {
            event->AccessOrderingSet_access_ordering is Serial
        } else {
            is_serial_turn_at(log, turn, log.len() as int)
        }),
{
    let pushed = log.push(event);
    let end = log.len() as int;
    let serial = SchedulerEvent::<Task>::AccessOrderingSet {
        turn,
        access_ordering: AccessOrdering::Serial,
    };
    let parallel = SchedulerEvent::<Task>::AccessOrderingSet {
        turn,
        access_ordering: AccessOrdering::Parallel,
    };
    assert(pushed[end] == event);
    lemma_push_keeps_access_ordering(log, event, turn, end);
    if event == serial {
        assert(pushed[end] == serial);
    }
    if event != serial && event != parallel {
        if is_serial_turn_at(pushed, turn, end) {
            let set_position = choose|set_position: int|
                {
                    &&& 0 <= set_position < end
                    &&& #[trigger] pushed[set_position] == serial
                    &&& forall|later: int|
                        set_position < later < end ==> #[trigger] pushed[later] != parallel
                };
            assert(pushed[set_position] == serial);
            assert forall|later: int|
                set_position < later < end + 1 implies #[trigger] pushed[later] != parallel by {}
        }
        if is_serial_turn_at(pushed, turn, end + 1) {
            let set_position = choose|set_position: int|
                {
                    &&& 0 <= set_position < end + 1
                    &&& #[trigger] pushed[set_position] == serial
                    &&& forall|later: int|
                        set_position < later < end + 1 ==> #[trigger] pushed[later] != parallel
                };
            assert(set_position < end);
            assert(pushed[set_position] == serial);
        }
    }
}

/// Shows that an added event does not change whether a task is runnable at a position up to the log's end.
pub(crate) proof fn lemma_push_keeps_runnable<Task, Parameters: SchedulingParameters, Preempter>(
    log: Seq<SchedulerEvent<SchedulableTask<Task, Parameters, Preempter>>>,
    event: SchedulerEvent<SchedulableTask<Task, Parameters, Preempter>>,
    enqueued_position: int,
    core_index: CoreIndex,
    position: int,
)
    requires
        position <= log.len(),
    ensures
        may_be_dequeued_at(log.push(event), enqueued_position, core_index, position)
            == may_be_dequeued_at(log, enqueued_position, core_index, position),
{
    let pushed = log.push(event);
    lemma_push_keeps_task(log, event, enqueued_position, position);
    if has_task_at(log, enqueued_position, position) {
        assert(pushed[enqueued_position] == log[enqueued_position]);
        assert forall|given: int|
            #![trigger has_turns_at(pushed, given, position)]
            #![trigger has_turns_at(log, given, position)]
            has_turns_at(pushed, given, position) == has_turns_at(log, given, position) && (
            has_turns_at(log, given, position) ==> pushed[given] == log[given]) by {
            lemma_push_keeps_turns(log, event, given, position);
        }
        let task = log[enqueued_position]->Enqueued_task;
        assert forall|given: int| #[trigger] has_turns_at(log, given, position) implies (
        #[trigger] may_have_turns_together(pushed, task, given, position))
            == may_have_turns_together(log, task, given, position) by {
            assert(pushed[given] == log[given]);
            assert forall|turn: AccessTurnLoc|
                is_serial_turn_at(pushed, turn, position) == is_serial_turn_at(
                    log,
                    turn,
                    position,
                ) by {
                lemma_push_keeps_access_ordering(log, event, turn, position);
            }
        }
    }
}

/// Shows that an added event does not change which access turns of a task are serial at a position up to the log's end.
proof fn lemma_push_keeps_serial_turns<Task>(
    log: Seq<SchedulerEvent<Task>>,
    event: SchedulerEvent<Task>,
    turns: Set<AccessTurnLoc>,
    position: int,
)
    requires
        position <= log.len(),
    ensures
        turns.filter(|turn: AccessTurnLoc| is_serial_turn_at(log.push(event), turn, position))
            == turns.filter(|turn: AccessTurnLoc| is_serial_turn_at(log, turn, position)),
{
    broadcast use vstd::set::group_set_lemmas;

    assert forall|turn: AccessTurnLoc|
        is_serial_turn_at(log.push(event), turn, position) == is_serial_turn_at(
            log,
            turn,
            position,
        ) by {
        lemma_push_keeps_access_ordering(log, event, turn, position);
    }
    assert(turns.filter(|turn: AccessTurnLoc| is_serial_turn_at(log.push(event), turn, position))
        =~= turns.filter(|turn: AccessTurnLoc| is_serial_turn_at(log, turn, position)));
}

/// Shows that the events of a possible log stay allowed when an event is added after them.
pub(crate) proof fn lemma_push_keeps_events<Task, Parameters: SchedulingParameters, Preempter>(
    log: Seq<SchedulerEvent<SchedulableTask<Task, Parameters, Preempter>>>,
    event: SchedulerEvent<SchedulableTask<Task, Parameters, Preempter>>,
)
    requires
        is_possible_log(log),
    ensures
        forall|position: int|
            0 <= position < log.len() ==> #[trigger] is_possible_event_at(
                log.push(event),
                position,
            ),
{
    let pushed = log.push(event);
    assert forall|position: int| 0 <= position < log.len() implies #[trigger] is_possible_event_at(
        pushed,
        position,
    ) by {
        assert(is_possible_event_at(log, position));
        assert(pushed[position] == log[position]);
        assert(pushed.take(position) =~= log.take(position));
        if log[position] is Dequeued {
            let enqueued_position = log[position]->Dequeued_enqueued_position as int;
            let core_index = log[position]->Dequeued_core_index;
            lemma_push_keeps_runnable(log, event, enqueued_position, core_index, position);
            assert(pushed[enqueued_position] == log[enqueued_position]);
            let task = log[position]->Dequeued_task;
            lemma_push_keeps_serial_turns(
                log,
                event,
                task.scheduling_parameters.state().relevant_turns,
                position,
            );
        } else if log[position] is NothingDequeued {
            let core_index = log[position]->NothingDequeued_core_index;
            let skipped_tasks = log[position]->NothingDequeued_skipped_tasks;
            assert forall|enqueued_position: int| #[trigger]
                may_be_dequeued_at(
                    pushed,
                    enqueued_position,
                    core_index,
                    position,
                ) implies skipped_tasks.contains(pushed[enqueued_position]->Enqueued_task) by {
                lemma_push_keeps_runnable(log, event, enqueued_position, core_index, position);
                assert(may_be_dequeued_at(log, enqueued_position, core_index, position));
                assert(pushed[enqueued_position] == log[enqueued_position]);
            }
        }
    }
}

/// Shows that each dequeue of a possible log is of a task scheduled before it.
pub(crate) proof fn lemma_events_are_of_earlier_events<Task, Preempter>(
    log: Seq<SchedulerEvent<SchedulableTask<Task, impl SchedulingParameters, Preempter>>>,
)
    requires
        is_possible_log(log),
    ensures
        forall|earlier: int|
            0 <= earlier < log.len() && (#[trigger] log[earlier]) is Dequeued
                ==> log[earlier]->Dequeued_enqueued_position < earlier,
{
    assert forall|earlier: int|
        0 <= earlier < log.len() && (
        #[trigger] log[earlier]) is Dequeued implies log[earlier]->Dequeued_enqueued_position
        < earlier by {
        assert(is_possible_event_at(log, earlier));
    }
}

/// Shows that one more event changes which tasks the scheduler has, and which have access turns, only as that event says.
pub(crate) proof fn lemma_end_of_log_with_event<Task, Parameters: SchedulingParameters, Preempter>(
    log: Seq<SchedulerEvent<SchedulableTask<Task, Parameters, Preempter>>>,
    event: SchedulerEvent<SchedulableTask<Task, Parameters, Preempter>>,
)
    requires
        is_possible_log(log),
    ensures
        forall|enqueued_position: int| #[trigger]
            has_task_at(log.push(event), enqueued_position, log.len() as int + 1) == (
            if enqueued_position == log.len() {
                event is Enqueued
            } else {
                has_task_at(log, enqueued_position, log.len() as int) && !(event is Dequeued
                    && event->Dequeued_enqueued_position == enqueued_position)
            }),
        forall|dequeued_position: int| #[trigger]
            has_turns_at(log.push(event), dequeued_position, log.len() as int + 1) == (
            if dequeued_position == log.len() {
                event is Dequeued
            } else {
                has_turns_at(log, dequeued_position, log.len() as int) && event != (
                SchedulerEvent::<SchedulableTask<Task, Parameters, Preempter>>::TurnsReceived {
                    dequeued_position: dequeued_position as nat,
                })
            }),
{
    let pushed = log.push(event);
    let end = log.len() as int;
    lemma_events_are_of_earlier_events(log);
    assert(pushed[end] == event);
    assert forall|enqueued_position: int| #[trigger]
        has_task_at(pushed, enqueued_position, end + 1) == (if enqueued_position == end {
            event is Enqueued
        } else {
            has_task_at(log, enqueued_position, end) && !(event is Dequeued
                && event->Dequeued_enqueued_position == enqueued_position)
        }) by {
        if enqueued_position == end {
            if event is Enqueued {
                assert forall|earlier: int| 0 <= earlier < end + 1 implies !((
                #[trigger] pushed[earlier]) is Dequeued
                    && pushed[earlier]->Dequeued_enqueued_position == enqueued_position) by {
                    if earlier < end {
                        assert(pushed[earlier] == log[earlier]);
                    }
                }
            }
        } else if 0 <= enqueued_position < end {
            assert(pushed[enqueued_position] == log[enqueued_position]);
            if has_task_at(pushed, enqueued_position, end + 1) {
                assert forall|earlier: int| 0 <= earlier < end implies !((
                #[trigger] log[earlier]) is Dequeued && log[earlier]->Dequeued_enqueued_position
                    == enqueued_position) by {
                    assert(pushed[earlier] == log[earlier]);
                }
                assert(!(pushed[end] is Dequeued && pushed[end]->Dequeued_enqueued_position
                    == enqueued_position));
            }
            if has_task_at(log, enqueued_position, end) && !(event is Dequeued
                && event->Dequeued_enqueued_position == enqueued_position) {
                assert forall|earlier: int| 0 <= earlier < end + 1 implies !((
                #[trigger] pushed[earlier]) is Dequeued
                    && pushed[earlier]->Dequeued_enqueued_position == enqueued_position) by {
                    if earlier < end {
                        assert(pushed[earlier] == log[earlier]);
                    }
                }
            }
        }
    }
    assert forall|dequeued_position: int| #[trigger]
        has_turns_at(pushed, dequeued_position, end + 1) == (if dequeued_position == end {
            event is Dequeued
        } else {
            has_turns_at(log, dequeued_position, end) && event != (SchedulerEvent::<
                SchedulableTask<Task, Parameters, Preempter>,
            >::TurnsReceived { dequeued_position: dequeued_position as nat })
        }) by {
        let received = SchedulerEvent::<
            SchedulableTask<Task, Parameters, Preempter>,
        >::TurnsReceived { dequeued_position: dequeued_position as nat };
        if dequeued_position == end {
            if event is Dequeued {
                assert forall|earlier: int|
                    0 <= earlier < end + 1 implies #[trigger] pushed[earlier] != received by {
                    if earlier < end {
                        assert(pushed[earlier] == log[earlier]);
                        if log[earlier] == received {
                            assert(log[earlier] is TurnsReceived);
                        }
                    }
                }
            }
        } else if 0 <= dequeued_position < end {
            assert(pushed[dequeued_position] == log[dequeued_position]);
            if has_turns_at(pushed, dequeued_position, end + 1) {
                assert forall|earlier: int| 0 <= earlier < end implies #[trigger] log[earlier]
                    != received by {
                    assert(pushed[earlier] == log[earlier]);
                }
                assert(pushed[end] != received);
            }
            if has_turns_at(log, dequeued_position, end) && event != received {
                assert forall|earlier: int|
                    0 <= earlier < end + 1 implies #[trigger] pushed[earlier] != received by {
                    if earlier < end {
                        assert(pushed[earlier] == log[earlier]);
                    }
                }
            }
        }
    }
}

/// Shows that a possible log with one more event that the rules allow at its end is a possible log.
pub(crate) proof fn lemma_log_with_possible_event<
    Task,
    Parameters: SchedulingParameters,
    Preempter,
>(
    log: Seq<SchedulerEvent<SchedulableTask<Task, Parameters, Preempter>>>,
    event: SchedulerEvent<SchedulableTask<Task, Parameters, Preempter>>,
)
    requires
        is_possible_log(log),
        is_possible_event_at(log.push(event), log.len() as int),
        event is TurnsReceived ==> event->TurnsReceived_dequeued_position < log.len(),
    ensures
        is_possible_log(log.push(event)),
{
    lemma_push_keeps_events(log, event);
    let pushed = log.push(event);
    assert forall|position: int|
        0 <= position < pushed.len() && (
        #[trigger] pushed[position]) is TurnsReceived implies pushed[position]->TurnsReceived_dequeued_position
        < position by {
        if position < log.len() {
            assert(pushed[position] == log[position]);
        }
    }
}

/// Shows that the rules allow, at the end of a log, a dequeue of a task that is runnable on the logical core.
pub(crate) proof fn lemma_dequeue_is_possible<Task, Parameters: SchedulingParameters, Preempter>(
    log: Seq<SchedulerEvent<SchedulableTask<Task, Parameters, Preempter>>>,
    enqueued_position: nat,
    task: SchedulableTask<Task, Parameters, Preempter>,
    core_index: CoreIndex,
    serial_turns: Set<AccessTurnLoc>,
)
    requires
        may_be_dequeued_at(log, enqueued_position as int, core_index, log.len() as int),
        log[enqueued_position as int]->Enqueued_task == task,
        forall|turn: AccessTurnLoc| #[trigger]
            serial_turns.contains(turn) == (
            task.scheduling_parameters.state().relevant_turns.contains(turn) && is_serial_turn_at(
                log,
                turn,
                log.len() as int,
            )),
    ensures
        is_possible_event_at(
            log.push(
                SchedulerEvent::Dequeued { enqueued_position, task, core_index, serial_turns },
            ),
            log.len() as int,
        ),
{
    broadcast use vstd::set::group_set_lemmas;

    let event = SchedulerEvent::Dequeued { enqueued_position, task, core_index, serial_turns };
    let pushed = log.push(event);
    let end = log.len() as int;
    assert(pushed[end] == event);
    lemma_push_keeps_runnable(log, event, enqueued_position as int, core_index, end);
    assert(pushed[enqueued_position as int] == log[enqueued_position as int]);
    let turns = task.scheduling_parameters.state().relevant_turns;
    lemma_push_keeps_serial_turns(log, event, turns, end);
    assert(serial_turns =~= turns.filter(|turn: AccessTurnLoc| is_serial_turn_at(log, turn, end)));
}

/// Shows that the rules allow, at the end of a log, that nothing is dequeued for a logical core when each runnable task is skipped.
pub(crate) proof fn lemma_no_dequeue_is_possible<Task, Parameters: SchedulingParameters, Preempter>(
    log: Seq<SchedulerEvent<SchedulableTask<Task, Parameters, Preempter>>>,
    core_index: CoreIndex,
    skipped_tasks: Set<SchedulableTask<Task, Parameters, Preempter>>,
)
    requires
        forall|enqueued_position: int| #[trigger]
            may_be_dequeued_at(log, enqueued_position, core_index, log.len() as int)
                ==> skipped_tasks.contains(log[enqueued_position]->Enqueued_task),
    ensures
        is_possible_event_at(
            log.push(SchedulerEvent::NothingDequeued { core_index, skipped_tasks }),
            log.len() as int,
        ),
{
    let event = SchedulerEvent::NothingDequeued { core_index, skipped_tasks };
    let pushed = log.push(event);
    let end = log.len() as int;
    assert(pushed[end] == event);
    assert forall|enqueued_position: int| #[trigger]
        may_be_dequeued_at(
            pushed,
            enqueued_position,
            core_index,
            end,
        ) implies skipped_tasks.contains(pushed[enqueued_position]->Enqueued_task) by {
        lemma_push_keeps_runnable(log, event, enqueued_position, core_index, end);
        assert(may_be_dequeued_at(log, enqueued_position, core_index, end));
        assert(pushed[enqueued_position] == log[enqueued_position]);
    }
}

} // verus!
