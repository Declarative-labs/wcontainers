//! Loom's thread-order models of a logical core that sleeps until a task, an access turn or the end of an address space's change wakes it.
//!
//! The protocol of `waiting.rs`, `awaited_changes.rs`, `poll_runnable`, `enqueue`, `receive_turns` and `run_next` is restated on Loom's atomics, because
//! `vstd`'s atomic hides its `core` atomic from Loom. A core that sleeps for ever is a deadlock, which Loom reports. The `Arc` is the standard
//! library's, because dropping Loom's own one after a deadlock aborts the process.
//!
//! Every access of the crate is `SeqCst`, so all of them have one total order. Loom regards a `SeqCst` load or store as weaker and
//! says that this gives false alarms, so each is restated as a read-modify-write, which always has the latest value.
use std::sync::Arc;

use loom::sync::atomic::{AtomicBool, Ordering::SeqCst};
use loom::sync::{Condvar, Mutex};
use loom::thread;

fn latest(flag: &AtomicBool) -> bool {
    flag.fetch_or(false, SeqCst)
}

/// A logical core that sleeps until it is woken, and keeps a wake that comes before its park.
#[derive(Default)]
struct Core {
    is_woken: Mutex<bool>,
    woken: Condvar,
}

impl Core {
    fn wake(&self) {
        *self.is_woken.lock().unwrap() = true;
        self.woken.notify_one();
    }

    fn park(&self) {
        let mut is_woken = self.is_woken.lock().unwrap();
        while !*is_woken {
            is_woken = self.woken.wait(is_woken).unwrap();
        }
        *is_woken = false;
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Mistake {
    Nothing,
    DoesNotLookAgainAfterItKeptTheWaker,
    AwaitsTheEndAfterTheTableHasTheWaker,
    KeepsRefusedCoresAfterTheChangeEnded,
    HidesTheTaskFromEveryCore,
    SleepsWhileTheTaskIsOut,
    SaysThatItAwaitsNoTurnsAfterTheFirstLook,
    AwaitsNoTurnsWhenATaskLacksThem,
    ForgetsThatItWasToldOfTurns,
    TellsNoCoreOfTurns,
    CallsBeforeTheTaskIsInTheLine,
    WakesNoCoreForAReturnedTurn,
}

/// The indices of the two logical cores, each of which is also a bit of a set of them.
const FIRST_CORE: usize = 0;
const SECOND_CORE: usize = 1;

/// The task with its one address space: whether the end of a change of it is awaited, and the cores that have to join it.
#[derive(Default)]
struct Task {
    is_awaited: Option<Arc<AtomicBool>>,
    refused_cores: usize,
    needs_the_turn: bool,
}

impl Task {
    fn awaits_change(&self) -> bool {
        self.is_awaited.as_deref().is_some_and(latest)
    }
}

/// The one cell of the line, whose task a logical core can take out for a moment.
enum Cell {
    Empty,
    Waiting(Task),
    Tried,
}

/// The line, with whether another task has the one access turn.
struct Line {
    cell: Cell,
    is_turn_given: bool,
}

/// The result of a look at the line.
#[derive(PartialEq)]
enum Look {
    Task,
    OnlyTurnsLacked,
    Nothing,
}

/// The scheduler's entry for one logical core that waits.
#[derive(Default)]
struct CoreWaker {
    core: Option<Arc<Core>>,
    awaits_turns: bool,
    is_told_of_turns: bool,
    is_called: bool,
}

/// Another task's change of the address space, and the flags that its end clears.
struct Change {
    is_in_progress: bool,
    awaiting: Vec<Arc<AtomicBool>>,
}

/// The scheduler with one task, and the table's address space, whose list of wakers the table's own models check.
struct Scheduler {
    line: Mutex<Line>,
    may_wait: AtomicBool,
    wakers: Mutex<[CoreWaker; 2]>,
    change: Mutex<Change>,
    mistake: Mistake,
}

impl Scheduler {
    fn new(is_in_progress: bool, mistake: Mistake) -> Arc<Self> {
        Arc::new(Scheduler {
            line: Mutex::new(Line {
                cell: Cell::Empty,
                is_turn_given: false,
            }),
            may_wait: AtomicBool::new(false),
            wakers: Mutex::new(Default::default()),
            change: Mutex::new(Change {
                is_in_progress,
                awaiting: Vec::new(),
            }),
            mistake,
        })
    }

    /// Restates `WaitingCores::call`, while the line is locked.
    fn call(&self, refused_cores: usize) -> bool {
        if !latest(&self.may_wait) {
            return false;
        }
        let mut wakers = self.wakers.lock().unwrap();
        let mut is_one_called = false;
        for (core_index, waker) in wakers.iter_mut().enumerate() {
            if waker.core.is_some() && refused_cores & (1 << core_index) == 0 {
                waker.is_called = true;
                is_one_called = true;
            }
        }
        is_one_called
    }

    /// Restates `WaitingCores::tell_of_turns`, while the line is locked.
    fn tell_of_turns(&self, refused_cores: usize) {
        if !latest(&self.may_wait) || self.mistake == Mistake::TellsNoCoreOfTurns {
            return;
        }
        let mut wakers = self.wakers.lock().unwrap();
        for (core_index, waker) in wakers.iter_mut().enumerate() {
            if waker.core.is_some() && refused_cores & (1 << core_index) == 0 {
                waker.awaits_turns = true;
                waker.is_told_of_turns = true;
            }
        }
    }

    /// Restates `WaitingCores::wake`.
    fn wake(&self, is_to_wake: impl Fn(&CoreWaker) -> bool) {
        if !latest(&self.may_wait) {
            return;
        }
        let mut from = FIRST_CORE;
        loop {
            let removed = {
                let mut wakers = self.wakers.lock().unwrap();
                let removed = (from..wakers.len())
                    .filter(|core_index| is_to_wake(&wakers[*core_index]))
                    .collect::<Vec<_>>()
                    .into_iter()
                    .find_map(|core_index| {
                        wakers[core_index].is_called = false;
                        Some((wakers[core_index].core.take()?, core_index + 1))
                    });
                if removed.is_none() && wakers.iter().all(|waker| waker.core.is_none()) {
                    self.may_wait.swap(false, SeqCst);
                }
                removed
            };
            match removed {
                Some((core, after)) => {
                    core.wake();
                    from = after;
                }
                None => return,
            }
        }
    }

    /// Restates `WaitingCores::keep`.
    fn keep(&self, core_index: usize, core: &Arc<Core>) {
        let mut wakers = self.wakers.lock().unwrap();
        wakers[core_index] = CoreWaker {
            core: Some(core.clone()),
            awaits_turns: true,
            is_told_of_turns: false,
            is_called: false,
        };
        self.may_wait.swap(true, SeqCst);
    }

    /// Restates `WaitingCores::await_no_turns`.
    fn await_no_turns(&self, core_index: usize) {
        let waker = &mut self.wakers.lock().unwrap()[core_index];
        waker.awaits_turns =
            waker.is_told_of_turns && self.mistake != Mistake::ForgetsThatItWasToldOfTurns;
    }

    /// Restates the look at the line that a logical core has before it sleeps.
    fn look_for_task(&self, core_index: usize) -> Look {
        let line = self.line.lock().unwrap();
        match &line.cell {
            Cell::Empty => Look::Nothing,
            Cell::Tried if self.mistake == Mistake::SleepsWhileTheTaskIsOut => Look::Nothing,
            Cell::Tried => Look::Task,
            Cell::Waiting(task) => {
                let is_refused = self.mistake == Mistake::HidesTheTaskFromEveryCore
                    || task.refused_cores & (1 << core_index) != 0;
                if is_refused && task.awaits_change() {
                    Look::Nothing
                } else if task.needs_the_turn && line.is_turn_given {
                    Look::OnlyTurnsLacked
                } else {
                    Look::Task
                }
            }
        }
    }

    /// Restates `enqueue`, which keeps the refused cores while the change that they were refused for goes on.
    ///
    /// It calls no core for a task that lacks the turn, and tells each of the turn.
    fn enqueue(&self, mut task: Task) {
        let is_one_called = {
            let mut line = self.line.lock().unwrap();
            let is_awaited = task.awaits_change()
                || self.mistake == Mistake::KeepsRefusedCoresAfterTheChangeEnded;
            if !is_awaited {
                task = Task {
                    needs_the_turn: task.needs_the_turn,
                    ..Task::default()
                };
            }
            let refused_cores = task.refused_cores;
            let lacks_the_turn = task.needs_the_turn && line.is_turn_given;
            line.cell = Cell::Waiting(task);
            if lacks_the_turn {
                self.tell_of_turns(refused_cores);
                false
            } else {
                self.call(refused_cores)
            }
        };
        if is_one_called {
            self.wake(|waker| waker.is_called);
        }
    }

    /// Restates a `run_next` that is given the task and dequeues another one, for which it joins an address space without the lock in between.
    fn run_another_task_after(&self, task: Task) {
        let calls_early = self.mistake == Mistake::CallsBeforeTheTaskIsInTheLine;
        let mut is_one_called = calls_early && self.call(0);
        self.line.lock().unwrap().cell = Cell::Waiting(task);
        if !calls_early {
            let line = self.line.lock().unwrap();
            // Another core may have the task by now, or have it out for a moment.
            let refused_cores = match &line.cell {
                Cell::Waiting(task) => task.refused_cores,
                _ => 0,
            };
            is_one_called = self.call(refused_cores);
        }
        if is_one_called {
            self.wake(|waker| waker.is_called);
        }
    }

    /// Restates a `run_next` that is given a task with the turn and dequeues a task that needs none.
    fn run_another_task_after_one_with_the_turn(&self) {
        self.line.lock().unwrap().is_turn_given = false;
        // Another core may have given the turn to a task by now, whose own return wakes the cores then.
        let may_have_the_turn = !self.line.lock().unwrap().is_turn_given;
        if may_have_the_turn && self.mistake != Mistake::WakesNoCoreForAReturnedTurn {
            self.wake(|waker| waker.awaits_turns);
        }
    }

    /// Restates `receive_turns`, by which another task gives the one turn back.
    fn receive_turns(&self) {
        self.line.lock().unwrap().is_turn_given = false;
        self.wake(|waker| waker.awaits_turns);
    }

    /// Restates `run_next`: the logical core gets the task, unless it still has to join the address space and another task is changing that.
    fn run_next(&self, core_index: usize, mut has_joined: bool) -> Option<Task> {
        loop {
            let mut task = {
                let mut line = self.line.lock().unwrap();
                let is_turn_given = line.is_turn_given;
                match std::mem::replace(&mut line.cell, Cell::Tried) {
                    Cell::Empty => {
                        line.cell = Cell::Empty;
                        return None;
                    }
                    Cell::Waiting(task) if task.needs_the_turn && is_turn_given => {
                        line.cell = Cell::Waiting(task);
                        return None;
                    }
                    // Another core has the task out for a moment.
                    Cell::Tried => {
                        drop(line);
                        thread::yield_now();
                        continue;
                    }
                    Cell::Waiting(task) if has_joined => {
                        line.cell = Cell::Empty;
                        return Some(task);
                    }
                    Cell::Waiting(mut task) if task.awaits_change() => {
                        task.refused_cores |= 1 << core_index;
                        line.cell = Cell::Waiting(task);
                        return None;
                    }
                    Cell::Waiting(task) => task,
                }
            };
            if self.change.lock().unwrap().is_in_progress {
                self.await_end_of_change(&mut task);
            } else {
                has_joined = true;
            }
            self.line.lock().unwrap().cell = Cell::Waiting(task);
        }
    }

    /// Restates how a refused logical core gives the table a waker.
    fn await_end_of_change(&self, task: &mut Task) {
        let begins_late = self.mistake == Mistake::AwaitsTheEndAfterTheTableHasTheWaker;
        let is_awaited = Arc::new(AtomicBool::new(!begins_late));
        // The table's poll: it keeps the waker while the change is in progress.
        let keeps_waker = {
            let mut change = self.change.lock().unwrap();
            if change.is_in_progress {
                change.awaiting.push(is_awaited.clone());
            }
            change.is_in_progress
        };
        if begins_late {
            is_awaited.swap(true, SeqCst);
        }
        *task = Task {
            is_awaited: keeps_waker.then_some(is_awaited),
            refused_cores: 0,
            needs_the_turn: task.needs_the_turn,
        };
    }

    /// Ends the other task's change and wakes what awaits its end.
    fn end_change(&self) {
        let awaiting = {
            let mut change = self.change.lock().unwrap();
            change.is_in_progress = false;
            std::mem::take(&mut change.awaiting)
        };
        for is_awaited in awaiting {
            is_awaited.swap(false, SeqCst);
            self.wake(|_| true);
        }
    }

    /// Checks whether the logical core is to park, and keeps its waker then.
    fn poll_runnable(&self, core_index: usize, core: &Arc<Core>) -> bool {
        let first = self.look_for_task(core_index);
        if first == Look::Task {
            return false;
        }
        self.keep(core_index, core);
        if self.mistake == Mistake::DoesNotLookAgainAfterItKeptTheWaker {
            return true;
        }
        let second = self.look_for_task(core_index);
        let lacks_turns = match self.mistake {
            Mistake::SaysThatItAwaitsNoTurnsAfterTheFirstLook => first == Look::OnlyTurnsLacked,
            Mistake::AwaitsNoTurnsWhenATaskLacksThem => false,
            _ => second == Look::OnlyTurnsLacked,
        };
        if second != Look::Task && !lacks_turns {
            self.await_no_turns(core_index);
        }
        second != Look::Task
    }

    /// Runs the loop of a logical core until a core has run the task.
    fn run_until_task_ran(&self, core_index: usize, has_joined: bool, run: &Run) {
        while !latest(&run.has_run) {
            if self.run_next(core_index, has_joined).is_some() {
                return run.end();
            }
            // A core that was woken looks before it asks.
            while !latest(&run.has_run) && self.poll_runnable(core_index, &run.cores[core_index]) {
                run.cores[core_index].park();
            }
        }
    }
}

/// The flag that the task has run, for which both logical cores wait too.
struct Run {
    has_run: AtomicBool,
    cores: [Arc<Core>; 2],
}

impl Run {
    fn new() -> Arc<Self> {
        Arc::new(Run {
            has_run: AtomicBool::new(false),
            cores: Default::default(),
        })
    }

    fn end(&self) {
        self.has_run.swap(true, SeqCst);
        self.cores.iter().for_each(|core| core.wake());
    }
}

/// Checks every order in which a thread stops another one in the middle of its work at most this often.
fn check(preemptions: Option<usize>, model: impl Fn() + Sync + Send + 'static) {
    let mut builder = loom::model::Builder::new();
    builder.preemption_bound = preemptions;
    builder.check(model);
}

impl Mistake {
    fn a_task_is_scheduled_while_a_core_falls_asleep(self) {
        check(None, move || {
            let scheduler = Scheduler::new(false, self);
            let scheduling = {
                let scheduler = scheduler.clone();
                thread::spawn(move || scheduler.enqueue(Task::default()))
            };
            scheduler.run_until_task_ran(FIRST_CORE, false, &Run::new());
            scheduling.join().unwrap();
        });
    }

    fn a_task_comes_back_while_a_core_falls_asleep(self) {
        check(None, move || {
            let scheduler = Scheduler::new(false, self);
            let giving_back = {
                let scheduler = scheduler.clone();
                thread::spawn(move || scheduler.run_another_task_after(Task::default()))
            };
            scheduler.run_until_task_ran(FIRST_CORE, false, &Run::new());
            giving_back.join().unwrap();
        });
    }

    /// Checks that a core runs a task that lacks the turn, when the turn comes back with another task while the core falls asleep.
    fn a_turn_comes_back_with_a_task_while_a_core_falls_asleep(self) {
        check(None, move || {
            let scheduler = Scheduler::new(false, self);
            scheduler.line.lock().unwrap().is_turn_given = true;
            let giving_back = {
                let scheduler = scheduler.clone();
                thread::spawn(move || {
                    scheduler.enqueue(Task {
                        needs_the_turn: true,
                        ..Task::default()
                    });
                    scheduler.run_another_task_after_one_with_the_turn();
                })
            };
            scheduler.run_until_task_ran(FIRST_CORE, true, &Run::new());
            giving_back.join().unwrap();
        });
    }

    fn a_change_ends_while_the_refused_core_falls_asleep(self) {
        check(None, move || {
            let scheduler = Scheduler::new(true, self);
            scheduler.enqueue(Task::default());
            let changing = {
                let scheduler = scheduler.clone();
                thread::spawn(move || scheduler.end_change())
            };
            scheduler.run_until_task_ran(FIRST_CORE, false, &Run::new());
            changing.join().unwrap();
        });
    }

    /// Checks that a refused core which sleeps runs the task when the other core, which was refused too, runs something else for ever.
    fn a_change_ends_while_another_core_is_refused(self) {
        check(Some(3), move || {
            let (scheduler, run) = (Scheduler::new(true, self), Run::new());
            scheduler.enqueue(Task::default());
            let changing = {
                let scheduler = scheduler.clone();
                thread::spawn(move || scheduler.end_change())
            };
            let refused = {
                let (scheduler, run) = (scheduler.clone(), run.clone());
                thread::spawn(move || {
                    if scheduler.run_next(SECOND_CORE, false).is_some() {
                        run.end();
                    }
                })
            };
            scheduler.run_until_task_ran(FIRST_CORE, false, &run);
            refused.join().unwrap();
            changing.join().unwrap();
        });
    }

    /// Checks that a core which has joined the address space runs the task while the change that refuses the other core never ends.
    fn a_joined_core_runs_the_task_during_the_change(self) {
        check(Some(3), move || {
            let (scheduler, run) = (Scheduler::new(true, self), Run::new());
            scheduler.enqueue(Task::default());
            let joined = {
                let (scheduler, run) = (scheduler.clone(), run.clone());
                thread::spawn(move || scheduler.run_until_task_ran(SECOND_CORE, true, &run))
            };
            scheduler.run_until_task_ran(FIRST_CORE, false, &run);
            joined.join().unwrap();
        });
    }

    /// Checks that a core which has joined the address space runs a task that comes while it falls asleep and another core is refused it.
    fn a_task_is_refused_elsewhere_while_a_joined_core_falls_asleep(self) {
        check(Some(3), move || {
            let (scheduler, run) = (Scheduler::new(true, self), Run::new());
            let scheduling = {
                let scheduler = scheduler.clone();
                thread::spawn(move || scheduler.enqueue(Task::default()))
            };
            let refused = {
                let scheduler = scheduler.clone();
                thread::spawn(move || assert!(scheduler.run_next(FIRST_CORE, false).is_none()))
            };
            scheduler.run_until_task_ran(SECOND_CORE, true, &run);
            scheduling.join().unwrap();
            refused.join().unwrap();
        });
    }

    /// Checks that a core runs a task that is scheduled while another one has its access turn, when that comes back while the core falls asleep.
    fn a_turn_comes_back_while_a_core_falls_asleep(self) {
        check(None, move || {
            let scheduler = Scheduler::new(false, self);
            scheduler.line.lock().unwrap().is_turn_given = true;
            let giving_back = {
                let scheduler = scheduler.clone();
                thread::spawn(move || {
                    scheduler.enqueue(Task {
                        needs_the_turn: true,
                        ..Task::default()
                    });
                    scheduler.receive_turns();
                })
            };
            scheduler.run_until_task_ran(FIRST_CORE, true, &Run::new());
            giving_back.join().unwrap();
        });
    }

    /// Checks that a refused core which also lacks the turn runs the task, whichever of the change and the other task's run ends first.
    fn a_turn_comes_back_while_a_change_ends(self) {
        check(Some(3), move || {
            let (scheduler, run) = (Scheduler::new(true, self), Run::new());
            scheduler.enqueue(Task {
                needs_the_turn: true,
                ..Task::default()
            });
            assert!(scheduler.run_next(FIRST_CORE, false).is_none());
            scheduler.line.lock().unwrap().is_turn_given = true;
            let changing = {
                let scheduler = scheduler.clone();
                thread::spawn(move || scheduler.end_change())
            };
            let giving_back = {
                let scheduler = scheduler.clone();
                thread::spawn(move || scheduler.receive_turns())
            };
            scheduler.run_until_task_ran(FIRST_CORE, false, &run);
            changing.join().unwrap();
            giving_back.join().unwrap();
        });
    }

    /// Checks that a refused core runs a task that another core ran and schedules again while the change ends.
    fn a_change_ends_while_the_task_runs_elsewhere(self) {
        check(Some(3), move || {
            let (scheduler, run) = (Scheduler::new(true, self), Run::new());
            scheduler.enqueue(Task::default());
            assert!(scheduler.run_next(FIRST_CORE, false).is_none());
            let task = scheduler.run_next(SECOND_CORE, true).unwrap();
            let changing = {
                let scheduler = scheduler.clone();
                thread::spawn(move || scheduler.end_change())
            };
            let scheduling = {
                let scheduler = scheduler.clone();
                thread::spawn(move || scheduler.enqueue(task))
            };
            scheduler.run_until_task_ran(FIRST_CORE, false, &run);
            scheduling.join().unwrap();
            changing.join().unwrap();
        });
    }
}

#[test]
fn a_scheduled_task_wakes_a_core_in_every_order() {
    Mistake::Nothing.a_task_is_scheduled_while_a_core_falls_asleep();
}

#[test]
fn a_task_that_comes_back_and_is_not_dequeued_wakes_a_core_in_every_order() {
    Mistake::Nothing.a_task_comes_back_while_a_core_falls_asleep();
}

#[test]
fn a_turn_that_comes_back_with_its_task_wakes_a_core_in_every_order() {
    Mistake::Nothing.a_turn_comes_back_with_a_task_while_a_core_falls_asleep();
}

#[test]
#[should_panic(expected = "deadlock")]
fn must_fail_a_run_that_calls_cores_before_the_task_is_in_the_line() {
    Mistake::CallsBeforeTheTaskIsInTheLine.a_task_comes_back_while_a_core_falls_asleep();
}

#[test]
#[should_panic(expected = "deadlock")]
fn must_fail_a_run_that_wakes_no_core_for_a_turn_that_came_back_with_its_task() {
    Mistake::WakesNoCoreForAReturnedTurn.a_turn_comes_back_with_a_task_while_a_core_falls_asleep();
}

#[test]
fn the_end_of_a_change_wakes_the_refused_core_in_every_order() {
    Mistake::Nothing.a_change_ends_while_the_refused_core_falls_asleep();
}

#[test]
fn the_end_of_a_change_wakes_each_refused_core() {
    Mistake::Nothing.a_change_ends_while_another_core_is_refused();
}

#[test]
fn a_joined_core_runs_a_task_that_another_core_was_refused() {
    Mistake::Nothing.a_joined_core_runs_the_task_during_the_change();
}

#[test]
fn a_joined_core_runs_a_task_that_comes_while_it_falls_asleep() {
    Mistake::Nothing.a_task_is_refused_elsewhere_while_a_joined_core_falls_asleep();
}

#[test]
fn a_core_that_was_refused_runs_the_task_that_comes_back_after_the_change() {
    Mistake::Nothing.a_change_ends_while_the_task_runs_elsewhere();
}

#[test]
fn a_turn_that_comes_back_wakes_a_core_in_every_order() {
    Mistake::Nothing.a_turn_comes_back_while_a_core_falls_asleep();
}

#[test]
fn a_turn_and_a_change_wake_a_core_that_waits_for_both() {
    Mistake::Nothing.a_turn_comes_back_while_a_change_ends();
}

#[test]
#[should_panic(expected = "deadlock")]
fn must_fail_a_core_that_says_what_it_awaits_after_its_first_look() {
    Mistake::SaysThatItAwaitsNoTurnsAfterTheFirstLook.a_turn_comes_back_while_a_core_falls_asleep();
}

#[test]
#[should_panic(expected = "deadlock")]
fn must_fail_a_core_that_awaits_no_turns_when_a_task_lacks_them() {
    Mistake::AwaitsNoTurnsWhenATaskLacksThem.a_turn_comes_back_while_a_core_falls_asleep();
}

#[test]
#[should_panic(expected = "deadlock")]
fn must_fail_a_core_that_forgets_a_task_that_came_after_its_look() {
    Mistake::ForgetsThatItWasToldOfTurns.a_turn_comes_back_while_a_core_falls_asleep();
}

#[test]
#[should_panic(expected = "deadlock")]
fn must_fail_an_enqueue_that_tells_no_core_of_a_lacked_turn() {
    Mistake::TellsNoCoreOfTurns.a_turn_comes_back_while_a_core_falls_asleep();
}

#[test]
#[should_panic(expected = "deadlock")]
fn must_fail_a_poll_that_does_not_look_again() {
    Mistake::DoesNotLookAgainAfterItKeptTheWaker.a_task_is_scheduled_while_a_core_falls_asleep();
}

#[test]
#[should_panic(expected = "deadlock")]
fn must_fail_an_end_awaited_after_its_waker_was_given_away() {
    Mistake::AwaitsTheEndAfterTheTableHasTheWaker
        .a_change_ends_while_the_refused_core_falls_asleep();
}

#[test]
#[should_panic(expected = "deadlock")]
fn must_fail_a_schedule_that_keeps_refused_cores_after_the_change_ended() {
    Mistake::KeepsRefusedCoresAfterTheChangeEnded.a_change_ends_while_the_task_runs_elsewhere();
}

#[test]
#[should_panic(expected = "deadlock")]
fn must_fail_a_task_hidden_from_a_joined_core() {
    Mistake::HidesTheTaskFromEveryCore
        .a_task_is_refused_elsewhere_while_a_joined_core_falls_asleep();
}

#[test]
#[should_panic(expected = "deadlock")]
fn must_fail_a_core_that_sleeps_while_another_one_has_the_task_out() {
    Mistake::SleepsWhileTheTaskIsOut.a_task_is_refused_elsewhere_while_a_joined_core_falls_asleep();
}
