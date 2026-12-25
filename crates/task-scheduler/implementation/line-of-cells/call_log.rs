// The call log of callers of one scheduler of a line of cells: their fraction of all callers, with the events of their calls.
use vstd::prelude::*;
use vstd::resource::Loc;
use vstd::resource::agree::AgreementRA;
use vstd::resource::algebra::ResourceAlgebra;
use vstd::resource::pcm::{PCM, Resource};
use wcontainers_machine_owned::MachineIdentifier;
use wcontainers_task_scheduler::*;

verus! {

/// What names the proof-only values of one scheduler, which its identity binds together.
pub(crate) ghost struct LogConstant {
    /// The shares of the log that the scheduler and its callers have.
    pub(crate) shares: Loc,
    /// The copy of the log that the line of tasks has.
    pub(crate) line_copy: Loc,
    /// The access turns of the cells of the line.
    pub(crate) credits: Loc,
    /// The access turns that the scheduler made, each under its index.
    pub(crate) made_turns: Loc,
}

/// The token of a scheduler's identity, the same for everyone who has it.
pub(crate) type SchedulerIdentityToken = vstd::resource::algebra::Resource<
    AgreementRA<LogConstant>,
>;

/// Makes one more token of the same identity.
pub(crate) proof fn copy_identity_token(
    tracked identity_token: &SchedulerIdentityToken,
) -> (tracked copy: SchedulerIdentityToken)
    ensures
        copy.loc() == identity_token.loc(),
        copy.value() == identity_token.value(),
{
    identity_token.validate();
    identity_token.duplicate_previous(identity_token.value())
}

/// What the scheduler or some of its callers have of the scheduler's log.
#[allow(dead_code, reason = "only proof code reads the fields, and the plain build has none")]
pub(crate) ghost enum LogShare<Task> {
    Empty,
    Share {
        /// The whole log, which only the scheduler has.
        log: Option<Seq<SchedulerEvent<Task>>>,
        /// The fraction of the scheduler's callers whose share this is.
        fraction: real,
        /// The events of those callers' calls, by their positions in the log.
        events: Map<nat, SchedulerEvent<Task>>,
    },
    Invalid,
}

impl<Task> LogShare<Task> {
    /// Whether the fraction is not negative, and a share of no caller has no event.
    pub(crate) open spec fn is_sound(self) -> bool {
        match self {
            LogShare::Share { log, fraction, events } => {
                &&& fraction >= 0real
                &&& fraction == 0real ==> events.dom() == Set::<nat>::empty()
            },
            _ => false,
        }
    }

    pub(crate) open spec fn is_valid(self) -> bool {
        match self {
            LogShare::Empty => true,
            LogShare::Share { log, fraction, events } => {
                &&& self.is_sound()
                &&& fraction <= 1real
                &&& log matches Some(log) ==> {
                    &&& forall|position: nat| #[trigger]
                        events.contains_key(position) ==> position < log.len() && events.index(
                            position,
                        ) == log[position as int]
                    &&& fraction == 1real ==> forall|position: nat|
                        position < log.len() ==> #[trigger] events.contains_key(position)
                }
            },
            LogShare::Invalid => false,
        }
    }

    /// The share of callers, which has not the whole log.
    pub(crate) open spec fn of_callers(
        fraction: real,
        events: Map<nat, SchedulerEvent<Task>>,
    ) -> Self {
        LogShare::Share { log: None, fraction, events }
    }

    /// The scheduler's own share: the whole log, and no caller's.
    pub(crate) open spec fn of_scheduler(log: Seq<SchedulerEvent<Task>>) -> Self {
        LogShare::Share { log: Some(log), fraction: 0real, events: Map::empty() }
    }
}

/// The share that two have together.
pub(crate) open spec fn combined<Task>(a: LogShare<Task>, b: LogShare<Task>) -> LogShare<Task> {
    match (a, b) {
        (LogShare::Empty, _) => b,
        (_, LogShare::Empty) => a,
        (
            LogShare::Share { log: log_a, fraction: fraction_a, events: events_a },
            LogShare::Share { log: log_b, fraction: fraction_b, events: events_b },
        ) => {
            if a.is_sound() && b.is_sound() && events_a.dom().disjoint(events_b.dom()) && !(
            log_a is Some && log_b is Some) {
                LogShare::Share {
                    log: if log_a is Some {
                        log_a
                    } else {
                        log_b
                    },
                    fraction: fraction_a + fraction_b,
                    events: events_a.union_prefer_right(events_b),
                }
            } else {
                LogShare::Invalid
            }
        },
        _ => LogShare::Invalid,
    }
}

impl<Task> ResourceAlgebra for LogShare<Task> {
    closed spec fn valid(self) -> bool {
        self.is_valid()
    }

    closed spec fn op(a: Self, b: Self) -> Self {
        combined(a, b)
    }

    proof fn associative(a: Self, b: Self, c: Self) {
        broadcast use vstd::set::group_set_lemmas;

        if a is Share && b is Share && c is Share {
            let bc = Self::op(b, c);
            let ab = Self::op(a, b);
            let events_a = a->events;
            let events_b = b->events;
            let events_c = c->events;
            if a.is_sound() && b.is_sound() && c.is_sound() && events_a.dom().disjoint(
                events_b.dom(),
            ) && events_a.dom().disjoint(events_c.dom()) && events_b.dom().disjoint(events_c.dom())
                && !(a->log is Some && b->log is Some) && !(a->log is Some && c->log is Some) && !(
            b->log is Some && c->log is Some) {
                assert(bc->events.dom() =~= events_b.dom().union(events_c.dom()));
                assert(ab->events.dom() =~= events_a.dom().union(events_b.dom()));
                if b->fraction + c->fraction == 0real {
                    assert(bc->events.dom() =~= Set::<nat>::empty());
                }
                if a->fraction + b->fraction == 0real {
                    assert(ab->events.dom() =~= Set::<nat>::empty());
                }
                assert(bc.is_sound());
                assert(ab.is_sound());
                assert(events_a.dom().disjoint(bc->events.dom()));
                assert(ab->events.dom().disjoint(events_c.dom()));
                assert(events_a.union_prefer_right(bc->events) =~= ab->events.union_prefer_right(
                    events_c,
                ));
            } else {
                if bc is Share && a.is_sound() && events_a.dom().disjoint(bc->events.dom()) && !(
                a->log is Some && bc->log is Some) {
                    assert(bc->events.dom() =~= events_b.dom().union(events_c.dom()));
                    assert(events_a.dom().disjoint(events_b.dom()));
                    assert(events_a.dom().disjoint(events_c.dom()));
                    assert(false);
                }
                if ab is Share && c.is_sound() && ab->events.dom().disjoint(events_c.dom()) && !(
                ab->log is Some && c->log is Some) {
                    assert(ab->events.dom() =~= events_a.dom().union(events_b.dom()));
                    assert(events_a.dom().disjoint(events_c.dom()));
                    assert(events_b.dom().disjoint(events_c.dom()));
                    assert(false);
                }
            }
        }
    }

    proof fn commutative(a: Self, b: Self) {
        if a is Share && b is Share {
            assert(a->events.dom().disjoint(b->events.dom()) == b->events.dom().disjoint(
                a->events.dom(),
            ));
            if a->events.dom().disjoint(b->events.dom()) {
                assert(a->events.union_prefer_right(b->events) =~= b->events.union_prefer_right(
                    a->events,
                ));
            }
        }
    }

    proof fn valid_op(a: Self, b: Self) {
        if a is Share && b is Share {
            let both = Self::op(a, b);
            assert forall|position: nat| #[trigger]
                a->events.contains_key(position) implies both->events.contains_key(position)
                && both->events.index(position) == a->events.index(position) by {
                assert(!b->events.dom().contains(position));
            }
            if a->fraction == 1real {
                assert(b->fraction == 0real);
                assert(both->events =~= a->events);
            }
        }
    }
}

impl<Task> PCM for LogShare<Task> {
    closed spec fn unit() -> Self {
        LogShare::Empty
    }

    proof fn op_unit(self) {
    }

    proof fn unit_valid() {
    }
}

/// Shows that callers may add an event at the end of the log when the scheduler's share is there too.
proof fn lemma_added_event_keeps_every_other_share<Task>(
    log: Seq<SchedulerEvent<Task>>,
    fraction: real,
    events: Map<nat, SchedulerEvent<Task>>,
    event: SchedulerEvent<Task>,
)
    requires
        fraction > 0real,
    ensures
        vstd::resource::relations::frame_preserving_update(
            LogShare::Share { log: Some(log), fraction, events },
            LogShare::Share {
                log: Some(log.push(event)),
                fraction,
                events: events.insert(log.len(), event),
            },
        ),
{
    let before = LogShare::Share { log: Some(log), fraction, events };
    let after = LogShare::Share {
        log: Some(log.push(event)),
        fraction,
        events: events.insert(log.len(), event),
    };
    assert forall|other: LogShare<Task>|
        #![trigger LogShare::op(before, other), LogShare::op(after, other)]
        LogShare::op(before, other).valid() implies LogShare::op(after, other).valid() by {
        if other is Share {
            let both = LogShare::op(before, other);
            let both_after = LogShare::op(after, other);
            assert(both->events =~= events.union_prefer_right(other->events));
            assert(!other->events.dom().contains(log.len())) by {
                if other->events.contains_key(log.len()) {
                    assert(both->events.contains_key(log.len()));
                }
            }
            assert(after->events.dom().disjoint(other->events.dom()));
            assert(both_after->events =~= both->events.insert(log.len(), event));
            assert forall|position: nat| #[trigger]
                both_after->events.contains_key(position) implies position < log.len() + 1
                && both_after->events.index(position) == log.push(event)[position as int] by {
                if position != log.len() {
                    assert(both->events.contains_key(position));
                }
            }
            if fraction + other->fraction == 1real {
                assert forall|position: nat|
                    position < log.len() + 1 implies #[trigger] both_after->events.contains_key(
                    position,
                ) by {
                    if position != log.len() {
                        assert(both->events.contains_key(position));
                    }
                }
            }
        } else {
            assert(after.is_valid()) by {
                assert(before.is_valid());
                assert forall|position: nat| #[trigger]
                    after->events.contains_key(position) implies position < log.len() + 1
                    && after->events.index(position) == log.push(event)[position as int] by {
                    if position != log.len() {
                        assert(events.contains_key(position));
                    }
                }
                if fraction == 1real {
                    assert forall|position: nat|
                        position < log.len() + 1 implies #[trigger] after->events.contains_key(
                        position,
                    ) by {
                        if position != log.len() {
                            assert(events.contains_key(position));
                        }
                    }
                }
            }
        }
    }
}

/// Whether the call log gained exactly this event, at the end of the scheduler's log.
pub(crate) open spec fn is_event_added<Task>(
    after: LineCallLog<Task>,
    before: LineCallLog<Task>,
    event: SchedulerEvent<Task>,
) -> bool {
    let last = after.events().last();
    &&& after.constant() == before.constant()
    &&& after.identity() == before.identity()
    &&& after.ownership_fraction() == before.ownership_fraction()
    &&& after.events() == before.events().push(last)
    &&& last.event == event
    &&& forall|index: int|
        0 <= index < before.events().len() ==> (#[trigger] before.events()[index]).global_position
            < last.global_position
}

/// The call log of callers of one scheduler, which only the scheduler makes and adds events to.
pub(crate) struct LineCallLog<Task> {
    state: Tracked<CallLogState<Task>>,
}

tracked struct CallLogState<Task> {
    tracked identity_token: SchedulerIdentityToken,
    tracked share: Resource<LogShare<Task>>,
    ghost events: Seq<LoggedEvent<Task>>,
}

impl<Task> CallLogState<Task> {
    spec fn is_well_formed(&self) -> bool {
        let share = self.share.value();
        &&& self.identity_token.value()@.shares == self.share.loc()
        &&& share is Share
        &&& share->log is None
        &&& share->fraction > 0real
        &&& are_events_of_share(self.events, share->events)
    }

    /// Adds the event to the scheduler's log as the next call of these callers.
    proof fn add_event(
        tracked &mut self,
        tracked scheduler_share: &mut Resource<LogShare<Task>>,
        log: Seq<SchedulerEvent<Task>>,
        event: SchedulerEvent<Task>,
    )
        requires
            old(self).is_well_formed(),
            old(self).identity_token.value()@.shares == old(scheduler_share).loc(),
            old(scheduler_share).value() == LogShare::of_scheduler(log),
        ensures
            final(self).is_well_formed(),
            final(scheduler_share).loc() == old(scheduler_share).loc(),
            final(scheduler_share).value() == LogShare::of_scheduler(log.push(event)),
            final(self).identity_token == old(self).identity_token,
            final(self).share.value()->fraction == old(self).share.value()->fraction,
            final(self).events == old(self).events.push(
                LoggedEvent { global_position: log.len(), event },
            ),
            forall|index: int|
                0 <= index < old(self).events.len() ==> (#[trigger] old(
                    self,
                ).events[index]).global_position < log.len(),
    {
        broadcast use vstd::set::group_set_lemmas;

        let ghost fraction = self.share.value()->fraction;
        let ghost events = self.share.value()->events;
        let tracked callers = self.share.extract();
        let tracked scheduler = scheduler_share.extract();
        let tracked both = scheduler.join(callers);
        both.validate();
        assert(both.value()->events =~= events) by {
            assert(Map::<nat, SchedulerEvent<Task>>::empty().union_prefer_right(events) =~= events);
        }
        let ghost events_after = events.insert(log.len(), event);
        lemma_added_event_keeps_every_other_share(log, fraction, events, event);
        let tracked both = both.update(
            LogShare::Share { log: Some(log.push(event)), fraction, events: events_after },
        );
        assert(Map::<nat, SchedulerEvent<Task>>::empty().union_prefer_right(events_after)
            =~= events_after);
        assert(events_after.dom().contains(log.len()));
        let tracked (scheduler, callers) = both.split(
            LogShare::of_scheduler(log.push(event)),
            LogShare::of_callers(fraction, events_after),
        );
        *scheduler_share = scheduler;
        self.share = callers;
        let ghost listed = self.events;
        let ghost logged = LoggedEvent { global_position: log.len(), event };
        self.events = listed.push(logged);
        assert(!events.contains_key(log.len()));
        assert(are_events_of_share(self.events, events_after)) by {
            assert forall|index: int|
                0 <= index < self.events.len() implies events_after.contains_key(
                (#[trigger] self.events[index]).global_position,
            ) && events_after.index(self.events[index].global_position)
                == self.events[index].event by {
                if index < listed.len() {
                    assert(events.contains_key(listed[index].global_position));
                }
            }
            assert forall|position: nat| #[trigger]
                events_after.contains_key(position) implies self.events.contains(
                LoggedEvent { global_position: position, event: events_after.index(position) },
            ) by {
                if position == log.len() {
                    assert(self.events[listed.len() as int] == logged);
                } else {
                    assert(events.contains_key(position));
                    let index = choose|index: int|
                        0 <= index < listed.len() && listed[index] == (LoggedEvent {
                            global_position: position,
                            event: events.index(position),
                        });
                    assert(self.events[index] == listed[index]);
                }
            }
        }
        assert forall|index: int| 0 <= index < listed.len() implies (
        #[trigger] listed[index]).global_position < log.len() by {
            assert(events.contains_key(listed[index].global_position));
        }
    }

    /// Splits off an empty call log with half of the callers' fraction.
    proof fn split(tracked &mut self) -> (tracked split: Self)
        requires
            old(self).is_well_formed(),
        ensures
            final(self).is_well_formed(),
            split.is_well_formed(),
            final(self).identity_token == old(self).identity_token,
            split.identity_token.loc() == old(self).identity_token.loc(),
            final(self).share.value()->fraction + split.share.value()->fraction == old(
                self,
            ).share.value()->fraction,
            final(self).events == old(self).events,
            split.events.len() == 0,
    {
        let tracked identity_token = copy_identity_token(&self.identity_token);
        let ghost half = self.share.value()->fraction / 2real;
        let ghost events = self.share.value()->events;
        let tracked share = self.share.extract();
        assert(half > 0real && half + half == share.value()->fraction) by (nonlinear_arith)
            requires
                half == share.value()->fraction / 2real,
                share.value()->fraction > 0real,
        ;
        assert(events.union_prefer_right(Map::empty()) =~= events);
        assert(Map::<nat, SchedulerEvent<Task>>::empty().dom() =~= Set::<nat>::empty());
        let tracked (kept, split) = share.split(
            LogShare::of_callers(half, events),
            LogShare::of_callers(half, Map::empty()),
        );
        self.share = kept;
        CallLogState { identity_token, share: split, events: Seq::empty() }
    }

    /// Adds the events and the fraction of other callers.
    proof fn combine(tracked &mut self, tracked other: Self)
        requires
            old(self).is_well_formed(),
            other.is_well_formed(),
            other.identity_token.loc() == old(self).identity_token.loc(),
        ensures
            final(self).is_well_formed(),
            final(self).identity_token == old(self).identity_token,
            final(self).share.value()->fraction == old(self).share.value()->fraction
                + other.share.value()->fraction,
            final(self).events == old(self).events + other.events,
            forall|own: int, others: int|
                0 <= own < old(self).events.len() && 0 <= others < other.events.len() ==> (
                #[trigger] old(self).events[own]).global_position != (
                #[trigger] other.events[others]).global_position,
    {
        vstd::resource::agree::lemma_agree(&self.identity_token, &other.identity_token);
        let ghost listed = self.events;
        let ghost other_listed = other.events;
        let ghost events = self.share.value()->events;
        let ghost other_events = other.share.value()->events;
        let tracked share = self.share.extract();
        let tracked both = share.join(other.share);
        both.validate();
        assert(events.dom().disjoint(other_events.dom()));
        assert forall|own: int, others: int|
            0 <= own < listed.len() && 0 <= others < other_listed.len() implies (
        #[trigger] listed[own]).global_position != (
        #[trigger] other_listed[others]).global_position by {
            assert(events.contains_key(listed[own].global_position));
            assert(other_events.contains_key(other_listed[others].global_position));
            assert(!other_events.dom().contains(listed[own].global_position));
        }
        let ghost all = both.value()->events;
        self.share = both;
        self.events = listed + other_listed;
        assert forall|index: int| 0 <= index < self.events.len() implies all.contains_key(
            (#[trigger] self.events[index]).global_position,
        ) && all.index(self.events[index].global_position) == self.events[index].event by {
            if index < listed.len() {
                assert(events.contains_key(listed[index].global_position));
                assert(!other_events.dom().contains(listed[index].global_position));
            } else {
                assert(other_events.contains_key(
                    other_listed[index - listed.len()].global_position,
                ));
            }
        }
        assert forall|position: nat| #[trigger]
            all.contains_key(position) implies self.events.contains(
            LoggedEvent { global_position: position, event: all.index(position) },
        ) by {
            let logged = LoggedEvent { global_position: position, event: all.index(position) };
            if other_events.contains_key(position) {
                assert(other_listed.contains(logged));
                let index = choose|index: int|
                    0 <= index < other_listed.len() && other_listed[index] == logged;
                assert(self.events[listed.len() + index] == logged);
            } else {
                assert(events.contains_key(position));
                assert(listed.contains(logged));
                let index = choose|index: int| 0 <= index < listed.len() && listed[index] == logged;
                assert(self.events[index] == logged);
            }
        }
    }
}

/// Whether the events are those of the share, each with its position.
spec fn are_events_of_share<Task>(
    events: Seq<LoggedEvent<Task>>,
    of_share: Map<nat, SchedulerEvent<Task>>,
) -> bool {
    &&& forall|index: int|
        0 <= index < events.len() ==> of_share.contains_key(
            (#[trigger] events[index]).global_position,
        ) && of_share.index(events[index].global_position) == events[index].event
    &&& forall|position: nat| #[trigger]
        of_share.contains_key(position) ==> events.contains(
            LoggedEvent { global_position: position, event: of_share.index(position) },
        )
}

impl<Task> LineCallLog<Task> {
    #[verifier::type_invariant]
    spec fn is_well_formed(&self) -> bool {
        self.state@.is_well_formed()
    }

    /// Identifies the scheduler of the call log.
    pub(crate) closed spec fn identity(&self) -> SchedulerLoc {
        SchedulerLoc(self.state@.identity_token.loc())
    }

    pub(crate) closed spec fn ownership_fraction(&self) -> real {
        self.state@.share.value()->fraction
    }

    pub(crate) closed spec fn events(&self) -> Seq<LoggedEvent<Task>> {
        self.state@.events
    }

    /// What callers know of the scheduler on this machine.
    pub(crate) open spec fn state_on(&self, machine: MachineIdentifier) -> SchedulerState<Task> {
        SchedulerState {
            identity: self.identity(),
            machine,
            ownership_fraction: self.ownership_fraction(),
            events: self.events(),
        }
    }

    /// What the identity of the call log's scheduler binds together.
    pub(crate) closed spec fn constant(&self) -> LogConstant {
        self.state@.identity_token.value()@
    }

    /// Makes the scheduler's own share of a new log, and the call log of every caller.
    pub(crate) proof fn new_shares() -> (tracked made: (
        Resource<LogShare<Task>>,
        Resource<LogShare<Task>>,
    ))
        ensures
            made.0.value() == LogShare::<Task>::of_scheduler(Seq::empty()),
            made.1.value() == LogShare::<Task>::of_callers(1real, Map::empty()),
            made.0.loc() == made.1.loc(),
    {
        let scheduler = LogShare::<Task>::of_scheduler(Seq::empty());
        let callers = LogShare::<Task>::of_callers(1real, Map::empty());
        let whole = LogShare::op(scheduler, callers);
        assert(Map::<nat, SchedulerEvent<Task>>::empty().union_prefer_right(Map::empty())
            =~= Map::empty());
        let tracked whole = Resource::alloc(whole);
        whole.split(scheduler, callers)
    }

    /// Makes the call log of every caller from the scheduler's identity token and the callers' share of its new log.
    #[allow(reviewable::proof_only_argument, reason = "a call log and the tokens it is made of exist only in proofs")]
    pub(crate) fn make_call_log(
        identity_token: Tracked<SchedulerIdentityToken>,
        share: Tracked<Resource<LogShare<Task>>>,
    ) -> (made: Self)
        requires
            share@.value() == LogShare::<Task>::of_callers(1real, Map::empty()),
            identity_token@.value()@.shares == share@.loc(),
        ensures
            made.identity() == SchedulerLoc(identity_token@.loc()),
            made.constant() == identity_token@.value()@,
            made.ownership_fraction() == 1real,
            made.events() == Seq::<LoggedEvent<Task>>::empty(),
        no_unwind
    {
        let tracked state = CallLogState {
            identity_token: identity_token.get(),
            share: share.get(),
            events: Seq::empty(),
        };
        LineCallLog { state: Tracked(state) }
    }

    /// Shows that a call log of the scheduler with this identity token has the same proof-only values.
    pub(crate) proof fn lemma_is_of_scheduler(
        tracked &self,
        tracked identity_token: &SchedulerIdentityToken,
    )
        requires
            self.identity() == SchedulerLoc(identity_token.loc()),
        ensures
            self.constant() == identity_token.value()@,
    {
        vstd::resource::agree::lemma_agree(&self.state.borrow().identity_token, identity_token);
    }

    /// Adds the event to the scheduler's log as the next call of these callers.
    pub(crate) proof fn add_event(
        tracked &mut self,
        tracked scheduler_share: &mut Resource<LogShare<Task>>,
        log: Seq<SchedulerEvent<Task>>,
        event: SchedulerEvent<Task>,
    )
        requires
            old(self).constant().shares == old(scheduler_share).loc(),
            old(scheduler_share).value() == LogShare::of_scheduler(log),
        ensures
            final(scheduler_share).loc() == old(scheduler_share).loc(),
            final(scheduler_share).value() == LogShare::of_scheduler(log.push(event)),
            is_event_added(*final(self), *old(self), event),
            final(self).events() == old(self).events().push(
                LoggedEvent { global_position: log.len(), event },
            ),
    {
        use_type_invariant(&*self);
        let ghost before = *self;
        self.state.borrow_mut().add_event(scheduler_share, log, event);
        assert forall|index: int| 0 <= index < before.events().len() implies (
        #[trigger] before.events()[index]).global_position < log.len() by {
            assert(self.events()[index] == before.events()[index]);
        }
    }

    /// Shows that the log has every event of the call log, and no other event when the call log is that of every caller.
    pub(crate) proof fn lemma_events_are_of_log(
        tracked &self,
        tracked scheduler_share: &Resource<LogShare<Task>>,
        log: Seq<SchedulerEvent<Task>>,
    )
        requires
            self.constant().shares == scheduler_share.loc(),
            scheduler_share.value() == LogShare::of_scheduler(log),
        ensures
            forall|machine: MachineIdentifier|
                are_events_of_log(#[trigger] self.state_on(machine), log),
    {
        use_type_invariant(self);
        let ghost events = self.state@.events;
        let ghost of_share = self.state@.share.value()->events;
        lemma_shares_are_valid_together(&self.state.borrow().share, scheduler_share);
        let both = LogShare::op(self.state@.share.value(), scheduler_share.value());
        assert(both->events =~= of_share) by {
            assert(of_share.union_prefer_right(Map::empty()) =~= of_share);
        }
        assert forall|index: int| 0 <= index < events.len() implies (
        #[trigger] events[index]).global_position < log.len()
            && log[events[index].global_position as int] == events[index].event by {
            assert(of_share.contains_key(events[index].global_position));
        }
        if self.ownership_fraction() == 1real {
            assert forall|position: nat|
                #![trigger log[position as int]]
                position < log.len() implies exists|index: int|
                0 <= index < events.len() && #[trigger] events[index] == (LoggedEvent {
                    global_position: position,
                    event: log[position as int],
                }) by {
                assert(both->events.contains_key(position));
                assert(events.contains(
                    LoggedEvent { global_position: position, event: of_share.index(position) },
                ));
            }
        }
    }
}

/// Shows that callers' share and the scheduler's own share are valid together.
proof fn lemma_shares_are_valid_together<Task>(
    tracked callers: &Resource<LogShare<Task>>,
    tracked scheduler: &Resource<LogShare<Task>>,
)
    requires
        callers.loc() == scheduler.loc(),
        callers.value() is Share,
        callers.value()->log is None,
        scheduler.value() is Share,
        scheduler.value()->log is Some,
        scheduler.value()->fraction == 0real,
        scheduler.value()->events == Map::<nat, SchedulerEvent<Task>>::empty(),
    ensures
        LogShare::op(callers.value(), scheduler.value()).valid(),
{
    let tracked both = callers.join_shared(scheduler);
    both.validate();
    let whole = both.value();
    let rest = choose|rest: LogShare<Task>| LogShare::op(callers.value(), rest) == whole;
    let more = choose|more: LogShare<Task>| LogShare::op(scheduler.value(), more) == whole;
    callers.validate();
    let events = callers.value()->events;
    let log = scheduler.value()->log->0;
    assert(whole->log == Some(log));
    assert forall|position: nat| #[trigger]
        events.contains_key(position) implies whole->events.contains_key(position)
        && whole->events.index(position) == events.index(position) by {
        if rest is Share {
            assert(!rest->events.dom().contains(position));
        }
    }
    if callers.value()->fraction == 1real {
        assert(whole->events =~= events) by {
            if rest is Share {
                assert(rest->fraction == 0real);
                assert(events.union_prefer_right(rest->events) =~= events);
            }
        }
    }
    let together = LogShare::op(callers.value(), scheduler.value());
    assert(together->events =~= events) by {
        assert(events.union_prefer_right(Map::empty()) =~= events);
    }
}

impl<Task> LineCallLog<Task> {
    /// Splits off an empty call log for other callers of the scheduler.
    pub(crate) fn split(&mut self) -> (split: Self)
        ensures
            final(self).constant() == old(self).constant(),
            final(self).identity() == old(self).identity(),
            split.constant() == old(self).constant(),
            split.identity() == old(self).identity(),
            final(self).ownership_fraction() + split.ownership_fraction() == old(
                self,
            ).ownership_fraction(),
            final(self).events() == old(self).events(),
            split.events() == Seq::<LoggedEvent<Task>>::empty(),
        no_unwind
    {
        proof {
            use_type_invariant(&*self);
        }
        let tracked split_state = self.state.borrow_mut().split();
        proof {
            vstd::resource::agree::lemma_agree(
                &self.state.borrow().identity_token,
                &split_state.identity_token,
            );
            assert(split_state.events =~= Seq::empty());
        }
        LineCallLog { state: Tracked(split_state) }
    }

    /// Adds the call log of other callers of the same scheduler.
    pub(crate) fn combine(&mut self, other: Self)
        requires
            other.identity() == old(self).identity(),
        ensures
            final(self).constant() == old(self).constant(),
            final(self).identity() == old(self).identity(),
            final(self).ownership_fraction() == old(self).ownership_fraction()
                + other.ownership_fraction(),
            final(self).events() == old(self).events() + other.events(),
            forall|own: int, others: int|
                0 <= own < old(self).events().len() && 0 <= others < other.events().len() ==> (
                #[trigger] old(self).events()[own]).global_position != (
                #[trigger] other.events()[others]).global_position,
        no_unwind
    {
        proof {
            use_type_invariant(&*self);
            use_type_invariant(&other);
        }
        let tracked other_state = other.state.get();
        proof {
            self.state.borrow_mut().combine(other_state);
        }
    }
}

} // verus!
