//! Loom's thread-order models of a group of waiting tasks, past which a logical core that can run none of them looks at once.
//!
//! The protocol of `groups.rs` and its use in `look_for_task`, `find_task` and `dequeue_first_of_group` is restated on Loom's atomics, as in
//! `thread_orders.rs`. Two tasks of one process wait for the end of one change, of which each table tells only its own task, one after the other. A
//! group that lacks an access turn is modeled by itself.
use std::sync::Arc;

use loom::sync::atomic::{AtomicBool, Ordering::SeqCst};
use loom::sync::{Condvar, Mutex};
use loom::thread;

fn latest(flag: &AtomicBool) -> bool {
    flag.fetch_or(false, SeqCst)
}

/// Checks every order in which a thread stops another one in the middle of its work at most three times.
fn check(model: impl Fn() + Sync + Send + 'static) {
    let mut builder = loom::model::Builder::new();
    builder.preemption_bound = Some(3);
    builder.check(model);
}

/// A logical core that sleeps until it is woken, and keeps a wake that comes before its park.
struct Core {
    is_woken: Mutex<bool>,
    woken: Condvar,
}

impl Core {
    fn new() -> Self {
        Core {
            is_woken: Mutex::new(false),
            woken: Condvar::new(),
        }
    }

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
    GoesByTheFirstTaskWhenTheLastOneIsTold,
    CallsNoCoreForTheRest,
    ForgetsToLookAgain,
}

/// The two tasks, in the order in which they were scheduled.
const FIRST: usize = 0;
const LAST: usize = 1;

/// The two waiting tasks, each with the task by whose end of the change its group goes.
struct Line {
    waits: [bool; 2],
    keys: [Option<usize>; 2],
    is_last_behind_first: bool,
}

struct Scheduler {
    line: Mutex<Line>,
    /// Whether each task awaits the end of the change.
    is_awaited: [AtomicBool; 2],
    /// Whether the refused core has a waker here.
    waker: Mutex<bool>,
    core: Core,
    /// Whether the table of each task still tells it of the end.
    tables: Mutex<[bool; 2]>,
    mistake: Mistake,
}

impl Scheduler {
    fn new(mistake: Mistake) -> Arc<Self> {
        Arc::new(Scheduler {
            line: Mutex::new(Line {
                waits: [true; 2],
                keys: [None; 2],
                is_last_behind_first: false,
            }),
            is_awaited: [AtomicBool::new(true), AtomicBool::new(true)],
            waker: Mutex::new(false),
            core: Core::new(),
            tables: Mutex::new([true; 2]),
            mistake,
        })
    }

    /// Restates the hint whether the key of a task's group refuses the core.
    fn has_key_that_refuses_core(&self, line: &Line, task: usize) -> bool {
        line.keys[task].is_some_and(|end| latest(&self.is_awaited[end]))
    }

    /// Restates the hint whether a task refuses the core.
    fn refuses_core(&self, line: &Line, task: usize) -> bool {
        latest(&self.is_awaited[task]) || self.has_key_that_refuses_core(line, task)
    }

    /// Restates the hint whether the group refuses the core.
    fn refuses_core_as_group(&self, line: &Line) -> bool {
        self.has_key_that_refuses_core(line, FIRST) || latest(&self.is_awaited[FIRST])
    }

    /// Restates how the rest of a group becomes a group.
    fn split_rest(line: &mut Line) {
        line.is_last_behind_first = false;
        line.keys[LAST] = line.keys[FIRST].take();
    }

    /// Restates the look at the line before a sleep, for a core that was refused the first task.
    fn look_for_task(&self) -> bool {
        let line = self.line.lock().unwrap();
        if line.waits[FIRST] && !self.refuses_core(&line, FIRST) {
            return true;
        }
        match line.is_last_behind_first {
            true => !self.refuses_core_as_group(&line),
            false => line.waits[LAST] && !self.refuses_core(&line, LAST),
        }
    }

    /// Restates `find_task` for a core that was refused the first task.
    fn run_next(&self) -> bool {
        let mut line = self.line.lock().unwrap();
        if line.waits[FIRST] {
            if !self.refuses_core(&line, FIRST) {
                line.waits[FIRST] = false;
                if line.is_last_behind_first {
                    Self::split_rest(&mut line);
                }
                return true;
            }
            if line.is_last_behind_first {
                if self.refuses_core_as_group(&line) {
                    return false;
                }
                Self::split_rest(&mut line);
            } else if latest(&self.is_awaited[FIRST]) {
                line.keys[FIRST] = Some(FIRST);
            }
        }
        if !line.waits[LAST] {
            return false;
        }
        if !self.refuses_core(&line, LAST) {
            line.waits[LAST] = false;
            return true;
        }
        let joins = line.waits[FIRST]
            && self.has_key_that_refuses_core(&line, FIRST)
            && latest(&self.is_awaited[LAST]);
        if joins {
            line.is_last_behind_first = true;
            let keeps_key = self.mistake == Mistake::GoesByTheFirstTaskWhenTheLastOneIsTold
                && !latest(&self.is_awaited[LAST]);
            if !keeps_key {
                line.keys[FIRST] = Some(LAST);
            }
        }
        false
    }

    /// Wakes the refused core if it has a waker here.
    fn wake(&self) {
        if std::mem::take(&mut *self.waker.lock().unwrap()) {
            self.core.wake();
        }
    }

    /// Runs the first task on a core that joined the address space, and calls the refused core for the rest of the group.
    fn run_first_elsewhere(&self) {
        let is_called = {
            let mut line = self.line.lock().unwrap();
            line.waits[FIRST] = false;
            let has_rest = line.is_last_behind_first;
            if has_rest {
                Self::split_rest(&mut line);
            }
            has_rest
                && self.mistake != Mistake::CallsNoCoreForTheRest
                && !self.refuses_core(&line, LAST)
        };
        if is_called {
            self.wake();
        }
        self.tables.lock().unwrap()[FIRST] = false;
    }

    /// Restates `ChangeEnd::end_change` for each task whose table is still there, in this order.
    fn end_change(&self, order: [usize; 2]) {
        for task in order {
            if self.tables.lock().unwrap()[task] {
                self.is_awaited[task].swap(false, SeqCst);
                self.wake();
            }
        }
    }

    /// Runs the loop of the refused core until the last task has run.
    fn run_until_last_task_ran(&self) {
        while self.line.lock().unwrap().waits[LAST] {
            if self.run_next() || self.look_for_task() {
                continue;
            }
            *self.waker.lock().unwrap() = true;
            if self.mistake == Mistake::ForgetsToLookAgain || !self.look_for_task() {
                self.core.park();
            }
        }
    }
}

impl Mistake {
    /// Checks that the refused core runs the last task, in whichever order the tables tell of the end, and after another core ran the first task.
    fn a_change_ends_for_one_task_after_the_other(self, runs_first_elsewhere: bool) {
        for order in [[FIRST, LAST], [LAST, FIRST]] {
            check(move || {
                let scheduler = Scheduler::new(self);
                let changing = {
                    let scheduler = scheduler.clone();
                    thread::spawn(move || scheduler.end_change(order))
                };
                let running = runs_first_elsewhere.then(|| {
                    let scheduler = scheduler.clone();
                    thread::spawn(move || scheduler.run_first_elsewhere())
                });
                scheduler.run_until_last_task_ran();
                changing.join().unwrap();
                if let Some(running) = running {
                    running.join().unwrap();
                }
            });
        }
    }
}

/// The result of a look at the line when its one group waits under a given task.
#[derive(Clone, Copy, PartialEq)]
enum Look {
    Task,
    OnlyTurnsLacked,
    Nothing,
}

#[derive(Clone, Copy, PartialEq)]
enum TurnMistake {
    Nothing,
    ForgetsTheTurns,
    LeavesTheGroupUnderTheTask,
}

/// One group that waits under a given task with its access turn, and one logical core that can run the group's first task.
struct TurnScheduler {
    /// Whether the group waits under the given task.
    is_under_task: Mutex<bool>,
    /// Whether the core has a waker here, and whether it is one to wake when a turn comes back.
    waker: Mutex<(bool, bool)>,
    core: Core,
    mistake: TurnMistake,
}

impl TurnScheduler {
    fn look_for_task(&self) -> Look {
        match *self.is_under_task.lock().unwrap() {
            false => Look::Task,
            true if self.mistake == TurnMistake::ForgetsTheTurns => Look::Nothing,
            true => Look::OnlyTurnsLacked,
        }
    }

    /// Moves the group back into the line under the lock, and then wakes the core when it awaits turns.
    fn receive_turns(&self) {
        *self.is_under_task.lock().unwrap() =
            self.mistake == TurnMistake::LeavesTheGroupUnderTheTask;
        let mut waker = self.waker.lock().unwrap();
        if waker.0 && waker.1 {
            waker.0 = false;
            self.core.wake();
        }
    }

    /// Runs the loop of the core until it finds the task runnable, with `poll_runnable` before each sleep.
    fn run(&self) {
        while self.look_for_task() != Look::Task {
            *self.waker.lock().unwrap() = (true, true);
            match self.look_for_task() {
                Look::Task => continue,
                Look::OnlyTurnsLacked => {}
                Look::Nothing => self.waker.lock().unwrap().1 = false,
            }
            self.core.park();
        }
    }
}

impl TurnMistake {
    /// Checks that a core which looks past a group that lacks an access turn runs its first task once the turn is back.
    fn a_turn_of_a_group_comes_back(self) {
        check(move || {
            let scheduler = Arc::new(TurnScheduler {
                is_under_task: Mutex::new(true),
                waker: Mutex::new((false, false)),
                core: Core::new(),
                mistake: self,
            });
            let returning = {
                let scheduler = scheduler.clone();
                thread::spawn(move || scheduler.receive_turns())
            };
            scheduler.run();
            returning.join().unwrap();
        });
    }
}

#[test]
fn a_core_runs_a_task_of_a_group_once_its_turn_is_back() {
    TurnMistake::Nothing.a_turn_of_a_group_comes_back();
}

#[test]
#[should_panic(expected = "deadlock")]
fn must_fail_a_look_past_a_group_that_forgets_the_turns() {
    TurnMistake::ForgetsTheTurns.a_turn_of_a_group_comes_back();
}

#[test]
#[should_panic(expected = "deadlock")]
fn must_fail_a_group_that_stays_under_a_task_without_the_turn() {
    TurnMistake::LeavesTheGroupUnderTheTask.a_turn_of_a_group_comes_back();
}

#[test]
fn a_core_runs_every_task_of_a_group_after_the_change() {
    Mistake::Nothing.a_change_ends_for_one_task_after_the_other(false);
}

#[test]
fn a_core_runs_the_rest_of_a_group_whose_first_task_ended() {
    Mistake::Nothing.a_change_ends_for_one_task_after_the_other(true);
}

#[test]
#[should_panic(expected = "deadlock")]
fn must_fail_a_group_that_goes_by_the_end_of_a_task_that_left() {
    Mistake::GoesByTheFirstTaskWhenTheLastOneIsTold
        .a_change_ends_for_one_task_after_the_other(true);
}

#[test]
#[should_panic(expected = "deadlock")]
fn must_fail_a_dequeue_that_calls_no_core_for_the_rest() {
    Mistake::CallsNoCoreForTheRest.a_change_ends_for_one_task_after_the_other(true);
}

#[test]
#[should_panic(expected = "deadlock")]
fn must_fail_a_core_that_does_not_look_again_at_the_group() {
    Mistake::ForgetsToLookAgain.a_change_ends_for_one_task_after_the_other(false);
}
