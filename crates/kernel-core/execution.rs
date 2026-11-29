use vstd::prelude::*;
use wcontainers_guest_executor::Stop;

use crate::memory::TaskMemory;

verus! {

/// One run of a task, which borrows the task until it has run.
pub trait Execution<
    'task,
    Task: 'task,
    ProcessorException,
    Error,
    Memory: TaskMemory<Task> + ?Sized,
>: Sized {
    spec fn task(self) -> &'task mut Task;

    /// Runs the task's instructions until it stops, and returns why it stopped.
    fn run(self) -> (stopped: Result<Stop<ProcessorException>, Error>)
        ensures
            Memory::memory_capabilities_of(*final(self.task())) == Memory::memory_capabilities_of(
                *self.task(),
            ),
    ;
}

} // verus!
