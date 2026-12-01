# Kernel status

Plan: docs/phase-1-kernel.md (section 14). Branch `kernel-port`, worktree
wcontainers-worktrees/kernel-port, cut from `origin/instruction-port` at b69a2d39f. The old status
(8,831 lines) stays on origin/agents. Scratch: pyro-parked/wcontainers-scratch/kernel-port.

## KP1, the kernel on the committed interfaces (2026-11-25, first run)

Done:
- The kernel and its suite came back from origin/agents (c86ddeb60's code) as they were, in a commit
  of their own. The port changed nothing in those folders (`git diff main b69a2d39f` on them is
  empty), so no port hunk needed re-applying.
- Fit, in the next commit: each guest space's `PageTable` is held beside its memory by the guest
  machine alone and taken `&mut`; the turn reads the port's `Processor<()>` and `Exception` enum
  (an exception kept whole as a syndrome gives the exit the old syndrome match gave); the unit-test
  executor is a `BehaviorSource` and `Executor` with an absent `PageTable`; the base's abi still
  has `Event::BackendNotice`, which is applied as main's kernel applied it.
- Three private traits went: siginfo.rs `Code` (one number function per code type), ipc.rs
  `Object` (each kind's `Ids` keeps where its objects hold their `Perm`), touch.rs `Memory` (the
  walk takes `CallMemory` itself).

Measured (rented machines, `-j 12` except the x86 library check, which ran at 96):
- `cargo check` and `cargo clippy --no-deps -- -D warnings` of `-p wcontainers-kernel-linux --lib`:
  exit 0 on ARM64 and on x86-64.
- The unit tests, in a copy without the stand-in dev-dependency: 26 passed on ARM64 and x86-64;
  the same 26 pass at c86ddeb60 on ARM64.
- No line of code with `unsafe` (one comment line in the manifest, as at origin/agents).

Linter, repair after the failed check (2026-11-25): 31,840 findings became 31,285 (scratch
kp1-repair/lint/summary.txt). 404 items no other crate can reach went from `pub` to `pub(crate)`
(rustc's `unreachable_pub` suggestions, 538 findings), and 8 constants that restated a binding now
name it (`SIGNALS`, `ROBUST_LIST_LIMIT`, `MAX_LINKS`, the four `SS_*`). The rest cannot be
cleared in KP1. Each group, with its smallest example:

| Findings | Cause | Smallest example |
|---|---|---|
| 20,898 | generated bindings: a rule question | `linux/general.rs:1832 pub const ROBUST_LIST_LIMIT: u32 = 2048;` is pub, has no link, and is also in another binding file |
| 1,083 `public_outside_interface` | the crate's surface, which other tracks' crates use | `implementation.rs:60 pub use cgroup::MOUNT as CGROUP_MOUNT;` |
| 666 | the model's answer is needed, and its key may not go to a rented machine | `conformance/suite.rs:64` `taken_tasks_are_resumed`, name_unanswered |
| 8,619 | rewriting the comments and literals of 74,000 lines | `build.rs:11 "cargo::rerun-if-changed={source}"`, magic_literal |
| 3 | the `System` trait's `Send` bounds | `system.rs:63 wait_until_ready(..): Send` |
| 14 | later milestones: the `Cpu` adapter (KP2), the suite (KS) | `guest_machine.rs:164` implements abi `Cpu` |
| 1 | a rule question: the executor's interface asks its caller to implement `TrapHandler` | `running.rs:31` implements `TrapHandler` |
| 1 | the same fact is in a crate the kernel does not depend on | `running.rs:229 ALIGNMENT_FAULT = 33`, also hardware-virtualization-inside syndrome.rs:7 |

The 666 are grammar_unclear, verb_not_first, name_unanswered, summary_unclear,
summary_unanswered, summary_restates_declaration, type_summary_not_noun_phrase and hook_name.
The 8,619 are magic_literal, number_constant_without_link, the summary shape rules,
comment_too_long and comment_budget_exceeded. Every rewritten summary of a function or type
also needs the model's answer.

## For the owner

1. The kernel's own `System` trait (system.rs:46) can go only when the hooks are the interface's
   `ProcessTracer` and that trait is generic over the kernel, so a hook's process can be suspended
   and kept:

```rust
pub trait ProcessTracer<K: Kernel> {
    type ProcessState: Clone + Send;

    fn intercept_system_call_request<P: ProcessOf<Self::ProcessState, K>>(
        &self,
        process: P,
        thread: TaskId,
        request: SystemCallRequest,
    ) -> ControlFlow<SystemCallResponse, SystemCallRequest> {
        ControlFlow::Continue(request)
    }
    // ... every hook the same, with `K` for `Self::Kernel`
}

pub trait System<K: Kernel>: ProcessTracer<K> + FallbackObserver<K::Fallback> + /* ... */ Sync {}
```

2. The kernel's `System` bounds its waits' futures as `Send` with return type notation
   (system.rs:63, `#![feature(return_type_notation)]` at implementation.rs:13), which the linter
   cannot parse and calls an exclusion. Without it, the interfaces would say `Send` themselves:

```rust
pub trait Readiness<Handle> {
    fn wait_until_ready(
        &self,
        handle: &Handle,
        interest: ReadyFor,
    ) -> impl Future<Output = Result<ReadinessReport, HostError>> + Send;
}

pub trait FuseServer {
    fn send_request(&self, request: &[u8]) -> impl Future<Output = Result<Self::Reply, HostError>> + Send;
    fn receive_notice(
        &self,
        applied: Option<Result<(), Errno>>,
    ) -> impl Future<Output = Result<Self::Notice, HostError>> + Send;
    // ...
}

pub trait DomainNameResolver {
    fn resolve_domain(
        &self,
        question: Question<&Name<[u8]>>,
    ) -> impl Future<Output = Result<Message<Self::AnswerBytes>, HostError>> + Send;
    // ...
}
```

## 2026-11-25, evening: his main `95bceadf0`, and the embedder calls built

- Merge `64013e048` of his main: no conflict in the kernel. Four conflicts outside it (two suite
  manifests, the architecture suite's manifest, the vector sink's file) were taken as the port has
  them, the vector file as his main has it; his `processor-architecture/interface.rs` is restored to
  his main's bytes (the merge had put his `foreign_implementation` module in twice).
- The library does not build on his main yet: `wcontainers-processor-architecture-arm64` (the
  port's) has no `ProcessorStateExpectation`, `meets_expectations` or `Simulator::simulate` (6
  errors, MEASURED). The kernel waits on the port for that; its own code was checked in a copy at
  the pre-merge commit `190b9e1e3`, whose interfaces the library uses unchanged.
- The unit-test executor `Plain` takes the `MemorySnapshot` view.
- `Process::watch_thread_memory` is built (it was `unimplemented!`): each memory's watches keep,
  beside those of every thread, each thread's own; the CPU side holds the own watches of the thread
  readied for its turn last (the runner readies each turn), and the kernel's copies, the touches
  of a call and the faults meet the watches of the thread they are for. A thread's own watches go
  with their pages on `mremap`, end on unmap and with the thread, and a fork's child has none.
- `on_inspection_starting` and `on_inspection_ended` are announced (they were never fired): when
  the kernel settles, the processes another process holds open through `/proc/<pid>/mem` are
  compared with those last told, once such a file has been opened.
- Measured in the copy (ARM64 and x86-64): library clippy `--no-deps -D warnings` exit 0, rustfmt
  clean, unit tests 30 passed (26 before, 4 new on the per-thread watches).
- Every other call of `Kernel` and `Process` was already built; `KernelWithExecutor` is shared
  across threads through one `spin::Mutex` and `atomic_refcell` records, with no `unsafe`.

## 2026-11-25, night: the arm64 crates of today, and KP1 on his main `1b6b5d6dc`

- Merge `6a0f9ca5d` of `origin/arm64-instructions` `d708c4a55` and merge `3502499e8` of his main
  `1b6b5d6dc` (the processor core interface): no conflict. Every `interface.rs` of his main and every
  file beside one is byte-identical to his main (MEASURED, 29 of 29; the branch's 30th,
  crates/kvm/interface.rs, is the native track's outside-API crate, not on his main).
- The kernel's fit to today's arm64 crate: a turn's processor state starts with its exclusive
  monitor open (the registers keep none), and the three new exceptions (`SupervisorCall`,
  `WaitTrapped`, `SystemAccessTrapped`) end a turn as the old crate's syndromes of them did: with
  the panic for an exception no exit names.
- KP1 holds on today's main (MEASURED, ARM64 and x86-64, `-j 12`): `cargo metadata --locked`,
  `cargo check` and `cargo clippy --no-deps -- -D warnings` of `--lib` of both kernel crates, and
  rustfmt, exit 0; 0 `.rs` lines with `unsafe` in crates/kernel. Unit tests in the copy without
  the stand-in: 30 passed on both.
- New suite cases: `thread_watched_memory_is_read_and_written`, `thread_watch_leaves_the_process`
  (both need an executor with `PerThreadWatch`) and `embedder_access_is_not_an_inspection`, in the
  process group as the linter's fixed shape of `tests!` requires. So the stand-in of X3 must
  implement `PerThreadWatch` for the kernel's suite to build.
- The harness (built only with X3): its `Hooks` has the two inspection hooks and the driver passes
  them on; the inspection test checks the order of yields and hooks; embedder.rs's
  `watch_thread_memory` call takes today's unit return.
- Linter, kernel crates: 31,321 findings (31,293 at the level run). New in this run's lines: 3
  `name_unanswered` and 3 `summary_unanswered` in suite.rs, which need the model's key. Logs:
  SCRATCH/kernel-port/merge-arm64/.

### KP2's first step waits on the size of a space

The kernel's executor must still implement the abi's `Cpu`, for one call: the guest machine reads
the executor's `address_space()` to copy a whole space on fork, bound a shared block, and cap the
kernel's ceiling. Neither `Executor` nor `MemorySpace` tells a space's size, and the kernel's own
`Start` is built by other tracks' crates. A way the interface could tell it:

```rust
pub trait MemorySpace: Sized {
    /// Returns the addresses the space holds, from 0.
    fn addresses(&self) -> Range<u64>;
    // ...
}
```

## 2026-11-26: KP1 on his main `e6672b3eb` (named iterators, `MemoryReader`, `Execution`)

- Merge `5146e48b3` of his main: no conflict. Every `interface.rs` of his main and every file beside
  one is byte-identical to his main (MEASURED, 100 files in the 29 interface folders). His main's
  lock has no entry for the two observation-collector crates; the branch's lock adds just those two
  (`cargo metadata --offline`).
- Fit (`67c7225a4`): `Kernel::Runners`, `SuspendedTasks<'_>`, `UnresumedTasks<'_>` and
  `Process::SuspendedTasks` are `vec::IntoIter`s of what was collected before; `read_memory` hands
  the range to the reader as one part; the unit-test executor's `Execution` is `Ready<Processor>`.
  The suite reads through a `MemoryReader` that joins the parts. The turn (running.rs) was already
  one "run until the next trap, then the kernel answers" step: `execute` with a handler that ends
  at the first trap, polled to its end, then the trap answered outside the execution.
- MEASURED, ARM64 and x86-64, `--jobs 12`: `cargo metadata --locked`, rustfmt `--check`, and
  `cargo check` and `cargo clippy --no-deps -- -D warnings` of `--lib` of both kernel crates exit 0;
  0 `.rs` lines with `unsafe` in crates/kernel; unit tests in the copy without the stand-in: 30
  passed on both. Logs: SCRATCH/kernel-port/kp1-main-1125/.
- Linter: the kernel's own crates 31,316 findings (crates/kernel with its interface 31,326; 31,321
  at the last run). New in this run's lines: one `summary_unanswered` (suite.rs, the reader that
  joins the parts), which needs the model's key.

## For the owner (one line each)

3. The kernel calls the legacy abi's `Cpu` on its executor only for `address_space()` (the size of a
   space: copy a whole space on fork, bound a shared block, cap the ceiling), and no interface of
   his gives it: `MemorySpace` would return the addresses the space holds
   (`fn addresses(&self) -> Range<u64>;`).
4. The suite cases with a `PerThreadWatch` bound (`thread_watched_memory_is_read_and_written`,
   `thread_watch_leaves_the_process`) must sit in the one `tests!` macro the linter fixes, so every
   kernel that runs the suite needs an executor with per-thread watches.

## 2026-11-26: KP2, the kernel's own part (`f39e9cec8`, `9e3b1d4a1`)

- The internal `Cpu` adapter is gone: `GuestMachine<C>` no longer implements the abi's `Cpu`; its
  calls are its own methods (verb first: `make_memory`, `duplicate_memory`, `map_shared`, ...), and
  the call context, the call memory, the guest copy and the hooks' process handle carry the
  executor type `C` instead of `&mut dyn Cpu`. The size of a space is read once, in
  `GuestMachine::new`, with the one legacy call `executor.address_space()` (owner line 3), so
  `C: Cpu` stays only where the kernel is made (`start`, `Kernel` and the `Process` impls).
- `Host` is gone: the kernel's `System` asks for the system interface's
  `FallbackObserver<Warning<'static>>`, and each counted fallback is told through
  `on_fallback_used`. An embedder's `Host::warn` becomes `on_fallback_used`.
- The old drive is gone from the kernel's surface: `next` and `exit` are the runner's alone
  (crate-private), on the kernel's own `Next` and `Exit`; `event` is split into the runner's
  `fire_timers` and a public `resize_terminal` (no interface carries a resize from outside); the
  abi's backend notice event went, as the kernel waits for notices itself. `Exit` has no fault
  without registers: no executor of the interface makes one.
- The runner's turn stays one clear step: run until the next trap (`execute`, a handler that
  ends at the first trap, polled to its end), then the kernel answers the trap.
- MEASURED, ARM64 and x86-64, `--jobs 12`: `cargo metadata --locked`, rustfmt `--check`, and
  `cargo check` and `cargo clippy --no-deps -- -D warnings` of `--lib` of both kernel crates exit 0;
  0 `.rs` lines with `unsafe` in crates/kernel; unit tests in the copy without the stand-in: 30
  passed on both. `git grep` of the abi's `Cpu`, `Host`, `Event`, `Next`, `Exit` in crates/kernel:
  only `Cpu`, in executing.rs (the bounds above) and guest_machine.rs (the one call).
- Linter, the kernel's own crates: 31,322 findings (31,316 before): 12 more `name_unanswered` and
  8 more `summary_unanswered` (the renamed methods and new types need the model's key), every other
  rule the same or fewer; the `Cpu` implementation_folder finding is gone. Logs:
  SCRATCH/kernel-port/kp2/.
- Waiting: the harness (driver.rs, replay.rs, streams.rs, ltp.rs and the tests) still drives the
  kernel through `next`, `exit`, `event` and `&mut dyn Cpu`; it moves to `Runner::run` when it can
  build, with the stand-in of the executor track's X3. Other tracks' crates that call the old drive
  or implement `Host` for the kernel: the runtime (single-kernel), seeded-test-policy, and the
  hardware-virtualization executors.

## 2026-11-26: his main `ac696ea19` (`prepare_execution`, `Execution::run`)

- Merge `b60df9441`: no conflict; 100 files in the interface folders byte-identical to his main.
- Fit (`4bea40c2f`): the turn is a loop of "prepare the execution, run it until the next trap,
  which the handler ends it at"; an `ExecutionStop::Waiting` is polled to its end and the execution
  prepared again from the processor state it stopped at (INFERRED from the interface: `run`
  consumes the execution), each new interrupter handed to the kernel's lock. The unit-test
  executor's execution is the uninhabited `Absent`.
- MEASURED, ARM64 and x86-64, `--jobs 12`: metadata `--locked`, rustfmt `--check`, `--lib` check and
  clippy `--no-deps -D warnings` of both kernel crates exit 0; 0 `unsafe` lines; unit tests 30
  passed on both (then one test-only doc comment shortened, rechecked on ARM64). Linter, the
  kernel's own crates: 31,319 (31,322 before this fit). Logs: SCRATCH/kernel-port/exec-1126/.

## 2026-11-26: KS, the harness on the kernel's runner (first guest programs end to end)

- Fast-forward to `origin/executor-restart` 62d137472 (the stand-in on today's interfaces); every
  file of his main's interface folders byte-identical to his main ac696ea19 (MEASURED, 90 files).
- Kernel (`61a003c87`, `49f659c08`): `KernelWithExecutor::with_runners` and `runner`, and
  `KernelRunner::run_on`, need no `Send` executor (the interface's `new` and `run` call them), so a
  stand-in stays on the host thread that made it; `Process::on_executor` names a hook's executor;
  the runner settles before it reports the end; a system call's program counter is taken as the
  executor leaves it (taken after its instruction: the turn added 4 again, MEASURED as hello's
  second write skipped); a start that waits gets its first process's data once it exists.
- Harness (`90b0fec53`, `38f65e53a`): driver.rs runs every container through `run_on` with the
  outside's work between runs; the abi's `Cpu`, `Host`, `Event`, `Next`, `Exit` and the runtime's
  `drive`, `Execution`, `Turn` are gone from driver, streams, replay, hooks and ltp; the four traits
  (`Hooks` stays as the tests' own boxed hooks, `BetweenSteps`, `DigestMemories` use, `StreamHost`)
  are down to `Hooks` and `DigestMemories` (the latter is the stand-in's file); the LTP runner
  starts each test as this program again (`std::process::Command`), no `fork`/`_exit`. Saving (a
  copy made by `fork`) panics with the reason; layer 1's old-drive calls panic with the reason.
- MEASURED (ARM64, job kernel-port/20261126-071122-3199251, 07:11 to 09:32 UTC, load 8 to 35, three
  targets at a time, 4 test threads, 2,400 s per target): kernel unit tests 30 passed; kernel clippy
  `--lib -D warnings` 0; harness tests 257 passed, 92 failed, 8 ignored, 8 targets timed out
  (cpulimit, cputime, deadlines, edges, processes, repeats, threads, turns). Of fails16's 35, 34
  fail; the 35th (proc_task) is in the timed-out threads target. Rerun with the start fix (job
  kernel-port-b): the 22 start failures are gone but the 5 on the known list. New failures left:
  saves 26 (fork), layer 1 1, and 11 others: sharedmap 2, sharedviews 3, privatemap 1 (views of
  one block disagree in the stand-in), rseqabort, aio poll, procstatus fdinfo, embedder
  compute-used (no time passes in a turn: the runner keeps no slice), streams
  input_arrives_while_the_reader_waits (epoll does not hear the input closed). Logs:
  SCRATCH/kernel-port/ks/.
- LTP: the whole job's 30 all crashed (before the start fix). With the fix, a run stopped after 12:
  mprotect01, sendto01, recvfrom01, listen01 pass as the reference; fork01, clone04, vfork01,
  mmap01, munmap01, pipe01, pipe2_01, socket01 hang (TPASS lines, then LTP's own timeout: the
  parent never sees its child end; INFERRED: the shared memory LTP's library keeps its results and
  checkpoints in, as the sharedviews failures show).
- Not building: tests round_trips, runners and the kernel's conformance (the interface's `Kernel`
  asks a `Send` executor; the conformance also `PerThreadWatch`, which the stand-in lacks);
  guest_edges (the old executor surface). Clippy of the harness: one finding in standin.rs
  (`refused_in_a_copy` unused, the executor track's file).

## 2026-11-26, afternoon: the check's repair, the rulings, KS at a pushed tip

### Repair (the check did not hold: the pushed tip built no test)
- Merges, normal, no conflict: `7d7baa5fa` of `origin/runtime-restart` 93637d42e, `5540e025b` of
  `origin/executor-restart` 9aaaf77a3 (its tip; it carries the move of wasmtime behind the
  `runtime` feature, `5bfd6d5ad`, which was the local change). His main `ac696ea19` was already in
  (`git fetch` of his checkout: FETCH_HEAD is an ancestor). The 91 files of his interface folders
  are byte-identical to his main (MEASURED, `git diff --quiet` on each). The two `interface.rs` not
  on his main (crates/kvm, crates/linux-socket-options) are other tracks'.
- Every number below comes from a fresh clone of the pushed tip (`36bf10eed`), run as job
  kernel-port-ks2 (scratch kernel-port/ks2/clone, `ks-whole.sh`, `ltp30.sh`).
- The stand-in now has predicate registers and FFR in its processor: the kernel keeps them per
  thread across interrupts and faults and drops them at a system call, as Linux discards them
  there (`789862313`).

### The check's findings
1. Fixed above.
2. `wcontainers_abi::Cpu` is gone from the harness and from the kernel: the kernel no longer reads a
   space's size from the executor. The start's `ceiling` (its doc already says: the highest address
   the executor can give) bounds the guest machine's spaces; the harness gives the stand-in's end as
   the ceiling. `git grep -n '\bCpu\b'` in crates/kernel and in driver.rs: none (MEASURED).
   FOR THE RUNTIME TRACK: `container.rs:202` passes `ceiling: None`; with this change that means
   the executor holds the whole 48-bit space. Pass the executor's end (4 GiB for wasmtime's
   32-bit memories) as `ceiling: Some(..)`.
3. `Hooks` stays, for the first of his reasons: several implementations exist. 33 test scripts
   implement it (embedder.rs 24, edges.rs 5, taskend.rs 2, away.rs 1, outside.rs 1), and the
   driver holds whichever one a test hands it as `Box<dyn Hooks>`. Its linter finding stays.

### Rulings
(a) SEND. The stand-in of `origin/executor-restart` is `Send` (its engine on a thread of its own).
`with_runners`, `runner` and `run_on` are gone: `Kernel::new` makes the runners and
`Runner::run` runs them. The harness runs each runner with a stand-in made by `restored()` from
the kernel's own, so both are on one engine (`prepare_execution` asserts it). `round_trips`,
`runners` and the kernel's conformance build and run (results below).

(b) TIME SLICE: superseded by the orchestrator's ruling of 2026-11-26 evening (below): no interface
change; the executor bounds its own run by a slice of retired instructions set in its own
configuration and calls `TrapHandler::handle_interrupt`. The question once put here is withdrawn,
and `keep_time` is gone.

(c) SAVING. Built without a copy of the process (`save_and_bring_back`, driver.rs): at each save
moment, between two runs, the kernel's `restore` copies every memory into a new space of its
executor (`create_guest_memory` and `PageTable::copy_from`, so nothing the executor translated is
kept), the runner gets a new stand-in (`restored()`, whose refusals it carries), and the host moves
on to a new seed and clocks. Not the replay in a second process I had named: replaying cannot
rebuild what 28 of the tests carry across a save outside the kernel (the backend server's state,
the outside sockets: backend.rs, outside.rs, the language runtimes), which a copy of the process
kept; and the copy's only extra was the waiting original. MEASURED: the saving and language tests'
outputs match the reference, but their saves are never reached (`saves made: 0`, `ended before its
first save`): the turn a save is drawn at counts runner returns, which only a time slice gives
(the stand-in's own slice, below).

(d) LAYER 1. It tests what layers 2 and 3 do not: random sequences of system calls with random and
edge arguments (proptest), every return value and the arena compared after every call with the
same sequence on Linux, then the play area; layers 2 and 3 run fixed programs. Ported without an
executor of its own: our side now runs the reference's own runner (guest/layer1.c) as the
container's program on the stand-in, the sequence given on its standard input, and parses the
report it writes, exactly as the reference side is run (`8dfdcde9f`). The replay variant compares
the results and uses up the record; it no longer compares guest memory digests (the stand-in's
digests are not wired in since the drive changed). MEASURED (job kernel-port 20261126-152412, 16,
8, 8 and 8 cases): on the backend, on the cached backend and the replay pass;
`sequences_match_reference` fails on a real difference (seed 0, a `setsockopt` after
`finit_module`), and is on fails16's list.

### Waiting on nothing
- Epoll and the closed input (`82ffab441`): the kernel let go of an end while `serve_ends` still
  held its own copy of the end's file, so the release did not see the last reference and woke
  nothing; `poll` passed only because any object's wake wakes a poll. MEASURED: streams 18 of 18
  (was 17), and streams, terminal (but the known `making_pairs`), shell, epoll, fifo, splice,
  pollmask, sigio, taskend, orphans, zombie, hello as before.
- `round_trips` 7 of 7; `guest_edges` 9 of 9 (ported to `prepare_execution`, `PageTable`, the
  arm64 crate's `Exception`); `runners` 3 of 4 (below).

### KS at `36bf10eed` (MEASURED: fresh clone, job kernel-port-ks2/20261126-113931, 11:39 to
14:38 UTC, load 20 to 47, three targets at a time, 4 test threads, 2,400 s per target)
- clippy `--all-targets --no-deps -D warnings` of the kernel and the harness: 0; rustfmt `--check`:
  0; kernel unit tests 30 passed; the kernel's conformance suite on the stand-in 22 passed (it built
  for the first time since the port).
- Harness: 114 targets: 68 pass, 34 fail, 12 reach the bound. Tests: 287 passed, 53 failed, 8
  ignored, plus 10 seen failing inside bounded targets. Logs and the failing list:
  SCRATCH/kernel-port/ks2/ks-suite, ks2/failed.txt.
- fails16's 35: 31 fail; the other 4 fail inside bounded targets (file_capabilities,
  special_files in backend; timers in timers; proc_task in threads). So the known list is met.
- Bounded (no time slice then): backend (`arguments_taken_once`, saves), cpulimit,
  cputime, deadlines, edges, java, node, processes, repeats, threads, timers, turns. The 8 of the
  last run are all still bounded; backend, java, node and timers join them now that saves no longer
  panic at once.
- New failures beyond fails16, each with its cause:
  - waits on the time slice: saving, go, python language and system test modules' "saves made 0",
    outside (2, the restore is never reached), embedder compute-used (no time passes in a turn),
    rseqabort (no preemption inside a section).
  - stand-in (executor track): counterclock 2 (`TrapOrUndefined`, an MRS of the counter is
    refused since the stand-in runs at EL0), sharedmap 2, sharedviews 3, privatemap 1 (views of
    one block disagree), runners `code_the_kernel_writes_over_code_that_ran_is_what_runs_next`
    (exit 1 where 2: code the kernel wrote is not what runs; INFERRED a translation kept), python
    system program and system test modules (SIGSEGV, exit 139; INFERRED the shared views).
  - mine, open: aio `poll_requests_match_reference` ("events 5" where 1), procstatus fdinfo,
    layer 1 replay (fixed since, above).
- LTP, the 30 run to the end (job kernel-port-ks2/20261126-144004, 2,622 s): 6 verdicts match
  (listen01, mprotect01, recvfrom01, rt_sigprocmask01, sendto01, sigaction01), 24 hang (LTP's own
  timeout; every one with a child or LTP's shared result page; the stand-in's shared-page fault is
  the executor track's).
- KS IS NOT REACHED: the bounded targets waited on a time slice; the stand-in's
  failures and the LTP hangs on the executor track.

### Linter (MEASURED, the tip with the two fixes, no key): the kernel's own crates 31,350 (31,319
at the last run): `constant_defined_twice` +11 (merged crates' constants that a generated binding
also defines), and +4 `name_unanswered`, +2 `summary_unanswered`, +7 `summary_not_one_line`, +4
`summary_too_long`, +2 `summary_not_one_sentence`, +1 third person, all in this run's new
comments (the model's key is needed to answer them). Logs: SCRATCH/kernel-port/ks2/lint.

### Next
- (Superseded below.) KS waited on a time slice, and on the executor track
  for the shared views, the counter's MRS at EL0, the code written over and LTP's shared page.
- Mine meanwhile: aio poll, procstatus fdinfo, saving checked once a slice exists.

## 2026-11-26, evening: the orchestrator's two rulings, the time model, KS again

### Rulings applied (no interface change; the question to the owner is withdrawn)
- TIME SLICE. The executor bounds its own run: the stand-in's `StandInConfig::slice_instructions`
  (executor track, `30ca724a8`, default 1,000,000) calls `TrapHandler::handle_interrupt`. The kernel's
  `keep_time`, the per-turn slice it computed (`Next::Run::slice_nanoseconds`) and `cpu_slice` are
  gone (`dc510b1b0`). A run now ends (`Interrupted`) at three points, so the embedder does the
  outside's work between them (`ed29033b5`, `2a7df943c`, `56218d2c1`): the end of an executor slice;
  a tick (1 ms, Linux's `CONFIG_HZ=1000`) passed on the kernel's clock in turns that all end in
  traps, which an executor slice never reaches as it starts again at each execution; and a thread
  giving way (`sched_yield`). MEASURED (below): backendrace, which spins between system calls,
  went from no runner return in 240 s to finished in 18 s.
- GUEST'S COUNTER. A trapped `mrs` of CNTFRQ_EL0, CNTPCT_EL0, CNTVCT_EL0 or their self-synchronized
  forms (`SystemAccessTrapped`, or kept whole as an EC 0x18 syndrome) is a new exit, `CounterRead`:
  the kernel writes the value into the register (none for XZR) and steps past the instruction. The
  count is the kernel's own monotonic clock (host clock plus the restore offset) at 1 GHz, so it
  never goes backwards across a restore and a replay reads it from the record like every other time.
  Any other trapped system access ends as an undefined instruction (SIGILL), where it panicked before.
  The stand-in makes the read trap (executor track, `c4113f822`). The instruction list already lists
  the three counter registers `ReadTrapped` ("CNTKCTL_EL1 gives EL0 no timer",
  processor-architecture/arm64/system_register.rs:163, READ). MEASURED: counterclock 2 of 2 (was
  0 of 2); unit test `trapped_counter_reads_are_answered_and_other_system_accesses_are_undefined`.

### The harness's time and turns
- The repeatable clock moves by the stand-in's instructions at each runner return (the seeded
  `Schedule::turn_nanoseconds`, as before the port) and by 100 ns at each reading, so two readings
  in one run differ, as on Linux (procstatus `fdinfo`'s timer had read exactly what was set).
- A run's turns for its injected moments (saves, signals, notices) count each system call as well
  as each runner return, as when every call was a turn; every moment reached is acted on at the
  next return (`523babf51`). An injected run gives the stand-in a seeded slice of 5 to 50
  instructions per turn of its save gap (`2f7809a1c`).

### Mine, fixed
- aio poll: a fork's child mapped the same shared pages as the parent for a `MADV_DONTFORK` range
  (the aio ring) and cleared them, so the parent's ring read zeros (`events 5` of zeros). The child
  now unmaps the shared views first (`a834b3c38`). MEASURED: aio 3 of 3.
- procstatus fdinfo: the clock above. MEASURED: procstatus 4 of 5, the fifth `limits` on fails16.
- The runtime's `ceiling`: done by the runtime track, `7d6d0e11e`, `ceiling: Some(memory_bytes)`
  where `memory_bytes` is the executor's space end (READ); the kernel bounds its spaces by it
  (container.rs:1012).

### MEASURED in pieces before the full run (ARM64, `-j 12`, 3 or 4 targets at a time)
- Of the 12 bounded targets: cpulimit, cputime, deadlines, edges, processes, repeats, turns pass;
  threads 12 of 13 (proc_task, fails16); timers 4 of 5 (timers_match_reference, fails16); go 1 of 1;
  saving 1 of 1; outside 9 of 9; java 0 of 2 (saves now reached; the result is in the full run);
  node, backend's `arguments_taken_once_match_reference`: still past 1,500 s (open, below).
- Also: embedder 36 of 36 (compute-used fixed), rseqabort 2 of 2, streams 18 of 18, sharedviews
  3 of 3, round_trips 7 of 7, hello, shell.

### KS at `b7406836f` (MEASURED: fresh clone of the pushed tip, job kernel-port-ks3/20261126-213754-1463701, 21:37 to 00:04 UTC, load 8 to 38, three targets at a time, 4 test threads, 2,400 s per target)
- clippy `--all-targets --no-deps -D warnings` of the kernel and the harness 0; rustfmt `--check` 0;
  kernel unit tests 31 passed; the kernel's conformance suite on the stand-in 22 passed.
- Harness: 114 targets: 87 pass, 25 fail, 2 reach the bound (was 68, 34, 12). Tests: 350 passed,
  37 failed, 8 ignored (was 287, 53, 8). Logs: SCRATCH/kernel-port/ks3/ks-suite, ks3/whole.log.
- fails16's 35: all 35 fail, each in a finished target (`proc_task` and `timers` now inside
  finished threads and timers targets; `file_capabilities`, `special_files` in backend's log).
- Failing beyond fails16, each with its cause:
  - python, all three: the guest ends by SIGSEGV (exit 139); language modules after test_bool,
    with 2 saves made. Cause not found yet (open; the system program crashed before this run too).
  - sharedmap `remapped_file_pages_match_reference`: pages a `remap_file_pages` maps at another
    offset of the block read zeros (INFERRED: the stand-in's `map_from` at an offset; the kernel
    calls `PageTable::map_from` with the offset, guest_machine.rs `map_shared`).
- Bounded: backend (`arguments_taken_once_match_reference` past 2,400 s with saves; its program
  alone finishes in 18 s per seed, MEASURED with a probe, so INFERRED a later seed or the reference
  side; open), node (`start_up` bounded, `system_program` failed, no detail before the bound).
- Fixed since the last KS: aio, procstatus fdinfo, counterclock (2), embedder compute-used,
  rseqabort, saving, go, java (2), outside (2), threads saving (2), timers wall clock, runners
  code written over (executor `af5897634`), privatemap and sharedviews (executor), layer1 replay,
  streams input closed; and cpulimit, cputime, deadlines, edges, processes, repeats, turns finish.
- The stand-in's own suite (`--test conformance`, executor track's): `behavior_source::
  next_state_after_an_error_executes_as_on_a_fresh_source` fails; `execution_is_deterministic`,
  `execute_agrees_with_execute_in_place`, `measured_behavior_agrees_with_the_source` did not
  finish in 1,500 s in `--release` (job 20261127-000521). Not measured as holding.
- LTP 30 to the end (2,623 s): 6 verdicts match (listen01, mprotect01, recvfrom01,
  rt_sigprocmask01, sendto01, sigaction01), 24 hang at LTP's own timeout, as at the last KS.
  Logs: ks3/ltp30.log, ks3/ltp30/.
- KS IS NOT REACHED: python (3), sharedmap remapped, backend's arguments_taken_once, node and the
  24 LTP hangs.

### Linter (MEASURED at `dc510b1b0`'s tree plus the fork fix, no key): the kernel's own crates
31,381 (31,350 at the last run): magic_literal +16 (the syndrome's field shifts and the tests'
encodings), name_unanswered +3, the summary shape rules +8, comment rules +2,
constant_defined_twice +1, summary_unanswered +1. Logs: SCRATCH/kernel-port/ks3/lint.

### Next (superseded below)
- python's SIGSEGV, the 24 LTP hangs, backend's arguments_taken_once, node, sharedmap remapped.

## 2026-11-27: KS re-measured from fresh clones; the WebAssembly executor's container; the fixes

His main is still `ac696ea19` (MEASURED: `git fetch` of his checkout, FETCH_HEAD an ancestor of the
branch). All 91 files at the top of his interface folders are byte-identical to his main (MEASURED,
`git diff --quiet` each); the three `interface.rs` not on his main (crates/kvm, linux-socket-options,
wasmtime) are other tracks'.

### Commits of this run
- `c40255f01` merge of `origin/executor-wasmtime` 9802b9416 (normal, no conflict).
- `517923bf4` the stand-in track's `AddressMap::insert` fix, judged right and taken: a mapping
  placed over a file mapping unmaps the old mapping's shared view first, as `unmap` already did
  (memory.rs). Without it `clear_used` zeroed through the view into the file's page cache and the
  new anonymous page stayed a view of the file: ld.so's bss over libc's text tail made one page
  shared by every process (glibc's locks, malloc state).
- `d77525c9d` THE ORCHESTRATOR'S RULING on trapped system registers: a trapped `mrs` of the ID space
  (op0 3, op1 0, CRn 0) is answered as Linux's emulation does (identification.rs: MIDR, MPIDR
  bit 31, REVIDR 0, the ID_AA64* registers of the processor the kernel presents, RAZ for the
  rest of the space it answers); the counter as before; every other trapped access is SIGILL,
  ILL_ILLOPC. Also the WebAssembly executor's line: `to_processor` names the new
  `process_state_controls` field (SSBS, DIT, TCO kept per thread).
- `353987bad` THE HARNESS ON THE WEBASSEMBLY EXECUTOR, done properly: the `runtime` feature makes
  `Back` the `WasmtimeExecutor` (driver.rs); every place only one executor has something is one
  small function pair (`make_back`, `back_alongside`, `carry_refusals`, `last_instructions`,
  `space_end`, the latter capping spaces at 4 GiB); counterclock loses its `runtime` ignore.
  FOR THE RUNTIME TRACK: merge `kernel-port` at `b2594b6d9` (or `353987bad` and later); the
  kernel line and the harness change are both in.
- `b2594b6d9` backend's `arguments_taken_once`: `dup2`/`dup3` over a descriptor of a backend file
  sent its FLUSH unwaited, so a save between send and answer dropped the request
  (`backend_restored`) while the harness's server still owed the answer; every later answer then
  belonged to a lost request and the call that waited never woke (MEASURED with a scratch trace:
  seed 2, 7.6 million turns of the flipping thread, the main thread parked on `FUSE_GETATTR` 5,
  2,000 flushes outstanding). Linux's `do_dup2` calls `filp_close`, which waits for the flush;
  `dup3` now does too (as `close` already did), taking the slot's old file once and waiting on
  later runs only.

### Python's SIGSEGV: gone with the insert fix
MEASURED with a scratch fault trace at `353987bad` (every SIGSEGV/SIGBUS the kernel sends printed
with its address, pc and nearby mappings): `python3 /wc/system.py` with 2 saves and with none
ends with exit 0 in 52 s and 50 s and sends no fault signal. At `b2594b6d9`, one seed
(`SCHEDULE_SEEDS=1`): system program passes (42 s), language test modules pass (378 s), system
test modules reach 2,400 s (open). INFERRED: the SIGSEGV was the shared bss page above.

### KS at `353987bad` (MEASURED: fresh clone of the pushed tip, job kernel-port-ks4/20261127-060346-1299458, 06:03 to 07:44 UTC, load 9 to 170, three targets at a time, 4 test threads, 2,400 s per target)
- clippy `--all-targets -D warnings` 0; rustfmt 0; kernel unit tests 34 passed; kernel
  conformance on the stand-in 22 passed.
- Harness 114 targets: 88 pass, 23 fail, 3 reach the bound (backend, node, python). Tests 351
  passed, 33 failed, 8 ignored. Failing tests: fails16's 35 less the two inside the bounded backend
  target.
- LTP 30: 30 of 30 verdicts match (was 6).

### KS at `b2594b6d9` (MEASURED: fresh clone of the pushed tip from the remote, job kernel-port-ks5/20261127-075806-1033943, 07:58 to 09:27 UTC, load 14 to 53, three targets at a time, 4 test threads, 2,400 s per target)
- clippy `--all-targets --no-deps -D warnings` of the kernel and the harness 0; rustfmt `--check`
  0; kernel unit tests 34 passed; the kernel's conformance suite on the stand-in 22 passed.
- Harness 114 targets: 88 pass, 24 fail, 2 reach the bound (node, python). Tests 369 passed, 36
  failed, 8 ignored. Failing: exactly fails16's 35, each in a finished target (backend now
  finishes, 19 of 21 in 42 s, its 2 failures on the list), plus busybox `files`, a minute that
  turned between the reference's `ls -la` and ours (08:28 against 08:29); it passed 3 of 3 when
  run again at the same tip (MEASURED).
- sharedmap 2 of 2 (`remapped_file_pages` passes now, with the insert fix).
- LTP 30 to the end: 30 of 30 verdicts match the committed reference.
- With the `runtime` feature (the WebAssembly executor at 9802b9416): hello 1 of 1, counterclock
  2 of 2, busybox 3 passed, 1 failed, 1 ignored, the failure `system`, which fails the same way on
  the stand-in and is on fails16 (`/proc/config.gz`, `/proc/sys` values).
- The stand-in's own suite (executor track's): `next_state_after_an_error_executes_as_on_a_fresh_
  source` fails and `execution_is_deterministic` passes 1,500 s, as at the last KS.
- Logs: SCRATCH/kernel-port/ks5/out (whole.log, ks-suite/, ltp30.log, failed.txt), scripts in
  ks5/scripts; ks4/out for the run before.

### Left of KS
- node: `start_up_matches_reference` (one save) does not finish in 600 s even without saves; a
  profile (perf, 150 s) gives 66 percent in unicorn's `phys_page_set_level` and 27 percent in
  `phys_page_compact`, under the stand-in's `Memory::run_turn` and `write_unicorn` (memory.rs,
  executor track's): INFERRED, the stand-in's copy of shared pages into unicorn each turn rebuilds
  unicorn's memory map. For the executor track.
- python system test modules: one seed does not end in 2,400 s (the executor track saw the same at
  5,400 s). Open, mine next.
- KS IS NOT REACHED: node and python bounded.

### Linter (MEASURED at `b2594b6d9`, no key): the kernel's own crates 31,496 (31,381 at the last
run): magic_literal +65 and number_constant_without_link +6 (identification.rs's register fields),
name_unanswered +8, summary_unanswered +1, the summary shape rules +34, grammar_unclear +1.
Logs: SCRATCH/kernel-port/ks5/lint.

## 2026-11-27 (afternoon): python's stall, the four LTP regressions, the presented chip, ptrace

His main is still `ac696ea19` (MEASURED: FETCH_HEAD of his checkout an ancestor of the branch); every
`crates/*/interface.rs` byte-identical to it but the three outside-API crates his main does not
have (kvm, linux-socket-options, wasmtime: other tracks').

### Commits
- `ae1ee6d87` ID_AA64DFR0_EL1 reads 0x6 and ID_AA64MMFR0_EL1 0x0000_0111_FF00_0000, Linux's safe
  values of the fields it hides (MEASURED on the ARM64 machine's Linux 7.0); AT_HWCAP, AT_HWCAP2 and
  /proc/cpuinfo's `Features` are now derived from the same `Arm64Features` the trapped reads answer
  from, as Linux derives them, with HWCAP_CPUID set (Linux sets it on every processor, as it answers
  these reads). The abi's `HWCAP`/`HWCAP2` are no longer used by the kernel. AT_HWCAP is now 0x983
  (was 0x183), cpuinfo says `fp asimd crc32 atomics cpuid`.
- `b2c92eb35` harness test `identity`: guest/identity.c reads every register of the answered space
  (op0 3, op1 0, CRn 0, CRm 0 to 7, every op2) and the two words; the test compares with the
  reference: undefined in the same places; every hidden field equal; every visible field at most the
  reference's (the reference chip has more features); our capability bits a subset of the
  reference's, CPUID in both; MIDR and REVIDR left out (they name the chip). Before `ae1ee6d87` it
  failed on DFR0 and MMFR0 (MEASURED); after, it passes.
- `afe23989f` merge of `origin/executor-restart` db4051178 (the stand-in's shared-page fix 5bc2ee60f).

### Python system test modules: where it stood, and the fix (the stand-in's file)
- MEASURED (scratch probe, each module alone, seed 1, 2 saves, guest output echoed): ten modules end in
  52 to 246 s; `test_mmap.MmapTests.test_find_does_not_access_beyond_buffer` did not end (stopped after
  10 minutes; 7 GB resident). No guest thread waits: one thread runs 2,049 rounds of mmap PROT_NONE
  guard plus mmap PROT_READ up to 6,144 pages, then munmap. perf (30 s on the running process): 62%
  in unicorn's `phys_page_set_level`, from `Memory::remap` -> `restore_own_pages` -> `write_unicorn` ->
  `uc_mem_write`, in two equal halves (25.8% and 24.9%): unicorn opens a region it may not write and
  closes it again for each page written, and each rebuilds its whole memory map.
- MEASURED (scratch patch, not committed: map the region writable, restore its pages, set its
  permissions once): test_mmap alone 253 s, 53 tests, 0 failures; the whole system test modules
  target with one seed passes in 1,920 s (2.72 million turns, 2 saves) at load about 100. The patch
  is in SCRATCH/kernel-port/r32/remap-restore-once.patch. The stand-in track's 5bc2ee60f does the
  same for every write into unicorn (remap's included); it is merged here.
- The suite runs 3 seeds: at that speed python's target needs about 5,800 s, so this KS gave node
  and python a bound of 7,200 s (the others 2,400 s).

### LTP: the set of verdicts against ours-20260930-a9f8631e.tsv
- MEASURED (diff of verdict sets, a9f8631e against the stand-in check's run at aabf8dc2e): lost
  syscalls:clock_gettime04 (fail), mm:mtest05, mm:shm_test01, sched:hackbench01 (900 s); gained
  ltp-aiodio.part2:ADSP037, ADSP038, ADSP073, ADSP074 (timeouts before, pass now). At this branch's
  f02018c89 the four lost reproduce (job kernel-port-ltp4/20261127-123959-1096726).
- Causes, MEASURED by perf of each test on our kernel (150 s each): mtest05 64% in unicorn's
  `phys_page_set_level` from `copy_shared_in` -> `write_unicorn` (the per-turn copy of shared pages
  into read-only regions, the same as node); shm_test01 47% `memcpy` in `copy_shared_out` ->
  `uc_mem_read` (the per-turn copy out); hackbench01 15% in the shared-range tree lookups
  (`find_shown`, `is_touched`). All three are the stand-in's per-turn shared-memory work.
- clock_gettime04: `CLOCK_REALTIME(gettimeofday): Difference between successive readings greater
  than 5 ms (3): 15`, twice, alone too. Both readings come from the host's wall clock
  (time.rs `clock` and `gettimeofday` both call `realtime_nanoseconds`; LTP runs with the wall
  clock), so 15 ms passed between two guest calls. The run took 33.5 s (1.2 s in a9f8631e): 40% of
  its profile is the host kernel (the stand-in's turn handed to its own thread and back:
  `SyncWaker::notify`, futex), 6% unicorn map rebuilds. INFERRED: a turn of the stand-in that rebuilds
  unicorn's map (or a slow wake of its thread) gives the 15 ms gap. Owner of all four: the stand-in
  track (memory.rs, engine thread); nothing in the kernel changed the readings.

### The presented chip: one source (STOPPED, missing piece below)
- READ: no call of the owner's interfaces gives the processor an executor presents. `Executor`,
  `Execution`, `BehaviorSource` and `ProcessorArchitecture` carry no ID register value or feature;
  the ID registers are `ReadTrapped` in the list (system_register.rs), so executing an `mrs` of one
  on the executor only traps. `System::choose_processor_features(process, supported)` takes the
  supported features as input; the kernel has nothing to fill `supported` from but its own
  `identification::PRESENTED`. Probing instructions through `execute_single_instruction_in_place`
  would infer some features from behavior, not read them, and not every field can be told (DGH,
  RPRFM are hints).
- Missing piece, as code, for the owner (crates/behavior-source/interface.rs):
  `fn presented_features(&self) -> <Self::Architecture as ProcessorArchitecture>::Features;` with
  `type Features: Copy;` on `ProcessorArchitecture` (Arm64Features for arm64), so the kernel passes
  the executor's value to `choose_processor_features` and answers reads and AT_HWCAP from what
  comes back.
- Until then `PRESENTED` (fp, asimd, crc32, atomics; no LSE2, FP16, PMULL/AES, SSBS, DIT, MTE, RNG)
  agrees with the WebAssembly executor's presented chip as the list describes it (READ:
  PRESENTED_SYSTEM_REGISTERS on origin/arm64-instructions 233a8e39b), but is not taken from it.

### ptrace (call 117): what KS needs
- READ (reference logs, kernel/ltp/reference-1.tsv.logs): six LTP tests pass on the reference and
  are broken here: ptrace01 (TRACEME, the child stops on a signal, PTRACE_CONT and PTRACE_KILL, with
  and without a handler), ptrace02 (EPERM), ptrace03 (ATTACH to a traced process: EPERM; to one that
  does not exist: ESRCH), ptrace05 (TRACEME, kill(.., sig) for each signal: a stop the tracer's
  wait sees, SIGKILL kills), ptrace06 (PEEK/POKE TEXT, DATA and USER at 8 bad addresses each: EIO),
  ptrace11 (ATTACH to pid 1 as root succeeds; the reference machine's Yama ptrace_scope is 1,
  MEASURED, and pid 1 is an ancestor).
- KS's bar names 30 LTP tests and the checker picks its own; any of the six differs. So KS needs
  either these requests (TRACEME, ATTACH, CONT, KILL, DETACH, PEEK/POKE TEXT/DATA/USER) with the
  signal-delivery stop reported to the tracer's wait4 and Linux's ptrace_may_access and Yama checks,
  or ptrace written into the gap list. No interface change is needed (INFERRED: tracee memory goes
  through the kernel's own page tables).

### KS at `afe23989f` (MEASURED: fresh clone of the pushed tip from the remote, job kernel-port-ks6/20261127-134138-2200267, 13:41 to 16:14 UTC, load 46 to 193, three targets at a time, 4 test threads, 2,400 s per target, node and python 7,200 s)
- ARM64: clippy `--all-targets --no-deps -D warnings` of the kernel and the harness 0; rustfmt
  `--check` 0; kernel unit tests 35 passed; the kernel's conformance suite on the stand-in 22
  passed. x86-64 (job kernel-port-ks6/20261127-163457-3109109, same clone): kernel clippy
  `--all-targets --no-deps -D warnings` 0, unit tests 35 passed.
- Harness: 115 targets (identity new): 91 pass, 24 fail, none reaches its bound. Tests 376 passed,
  35 failed, 8 ignored. The 35 failing are exactly fails16's 35 (diff of names: none more, none
  fewer), each in a finished target, causes as on the ARM64 machine's known list.
- node 2 of 2 (135 s; the stand-in's 5bc2ee60f); python 3 of 3 in 5,623 s (system test modules
  seeds 1 to 3, with 2 saves each); identity 1 of 1.
- With the `runtime` feature (the WebAssembly executor): hello 1 of 1, counterclock 2 of 2, busybox
  3 passed, 1 failed (`system`, on fails16), 1 ignored, as at the last KS.
- The stand-in's own conformance (executor track's) reaches its 1,500 s bound, as before.
- LTP 30 to the end: 30 of 30 verdicts match the committed reference.
- LTP regressed and gained set (LTP_LIMIT 900, 8 jobs): clock_gettime04 pass (6.5 s; back with
  5bc2ee60f), ADSP037, 038, 073, 074 pass; mtest05, shm_test01, hackbench01 still timeout;
  ptrace05 broken (call 117). Profiles at this build (100 s each, MEASURED): mtest05 51% in unicorn's
  `phys_page_set_level` from `Memory::remap` (unicorn's map and unmap at each guest mapping
  change); shm_test01 34% `memcpy` in the per-turn `copy_shared_out`, `copy_shared_in` and
  `SharedPages::read`; hackbench01 18% in the shared-range tree lookups (`find_shown`,
  `is_touched`). For the stand-in track.
- KS's bar holds by this run: clippy on both machines, the unit tests, exactly fails16's 35, 30 of 30
  LTP verdicts. The breaks of the second check are the checker's to re-apply. Logs:
  SCRATCH/kernel-port/r32/ks6/out (whole.log, ks6-out.tgz), r32/perf3.out, r32/perf3b.out,
  r32/pyprobe1, r32/identity1.out.

### Linter (MEASURED on the working tree before `ae1ee6d87`'s summaries were shortened, no key): the kernel's own crates 31,527 (31,496)
New rules of the linter's newer build fire on interface files and other crates (independent_trait,
associated_type_unused, conformance_untested_method, trait_not_implemented +3); on this run's lines:
magic_literal +4, number_constant_without_link +2, name_unanswered +3, summary shape +8,
comment_too_long +1 (the summaries of the new items shortened after this count). Logs: r32/lint.

### Next
- KP2's leftovers: the harness's `Hooks` (37 uses, 5 test files implement it) and `DigestMemories`
  traits; the abi's `Cpu`, `Host`, `Event`, `Next`, `Exit` are gone from both crates (git grep: 0).
- KF as listed. The presented chip's source waits on the owner's call above.

## 2026-11-27, run 33: equality in `identity`, ptrace, the stand-in's tip and the LTP set

Merges: `34b1061c4` (normal) of `origin/executor-restart` c5cec2ab4. His main is still `ac696ea19`
(fetched from his checkout: FETCH_HEAD), already merged; every owner `interface.rs` and data file
is byte-identical to it (the three that differ, kvm, linux-socket-options and wasmtime, are crates
his main does not have).

### (1) `identity` requires equality
- guest/identity.c derives AT_HWCAP and AT_HWCAP2 from the ID-register fields it read itself, by
  Linux's table (docs.kernel.org/arch/arm64/elf_hwcaps.html), and the Features line of
  /proc/cpuinfo from the derived words with Linux's names in Linux's order; it also prints the
  first processor's Features line and whether every processor's is the same.
- tests/identity.rs requires, on each side, given == derived exactly (EVTSTRM, which no register
  gives, is the reference kernel's own and must be 0 here), cpuinfo Features == derived names, all
  processors the same. The reference side checks the derivation against Linux itself.
- MEASURED: passes on both sides (the Graviton's HWCAP 0xeff3ffff and HWCAP2 0x3f3bf and its
  cpuinfo line are exactly what its registers say by the guest's table).
- The check's four surviving plants each break the equality by construction (a bit dropped from or
  added to AT_HWCAP/HWCAP2, or a fixed Features line, no longer equals what the registers say).
- `PRESENTED` stays equal to the list's presented registers; the presented chip from the executor
  still waits on the owner's call (written above, unchanged).

### (2) ptrace (call 117), his ruling: built
- Built (kernel/implementation/linux trace.rs, syscall/ptrace.rs): PTRACE_TRACEME, ATTACH, CONT,
  KILL, DETACH, PEEKTEXT/DATA, POKETEXT/DATA, GETSIGINFO, SETSIGINFO; every other request EIO, as
  Linux's `ptrace_request` answers one it does not know (PEEKUSR/POKEUSR are such on arm64).
- The stop at each signal but SIGKILL a traced thread is about to act on (`ptrace_signal`), even
  one it ignores (`sig_ignored`), before a fatal one ends anything (`complete_signal`); the tracer
  is sent SIGCHLD CLD_TRAPPED unless SA_NOCLDSTOP and its waits woken; wait4 and waitid report the
  stop once (WNOWAIT keeps it) whatever WUNTRACED says, for a child or not, by number, group or any,
  __WNOTHREAD to the tracing thread only; resuming with a signal delivers it (a blocked one is sent
  again, another than the one stopped for comes from the tracer, SI_USER); a tracer that ends lets
  its tracees go on without their signal (MEASURED on the reference); SIGKILL ends a stopped one;
  /proc's State `t (tracing stop)` and TracerPid; a traced process counts as inspected.
- Checks as Linux: TRACEME twice EPERM; ATTACH to its own process, one it may not trace by real
  ids, one traced, a zombie: EPERM; unknown: ESRCH; requests of a non-tracer or on a running tracee
  ESRCH (PTRACE_KILL excepted); a signal past 64: EIO. No Yama: the committed reference passes
  ptrace11 (ATTACH to pid 1, an ancestor), so the reference it was recorded on has none in effect.
- Tests: tests/tracing.rs (guest/tracing.c against the reference, every line equal), embedder
  tests: a traced process is inspected; a stopped tracee taken off the kernel and put back stays
  stopped; ptrace's copies meet the watches of tracer and tracee (lazy memory, against the reference).
- Written gaps (not needed by the six LTP tests): SEIZE, INTERRUPT, LISTEN, SETOPTIONS and the
  events (fork, exec, exit stops), SYSCALL and SINGLESTEP, GETREGSET/SETREGSET, PEEKSIGINFO, the
  SIGTRAP after an exec while traced, CLONE_PTRACE, group-stop reports to a tracer, a traced
  non-child's exit reported to its tracer first, the dumpable check of ptrace_access_vm.

### (3) The stand-in's tip and the LTP set of verdicts
- Full set at `34b1061c4` (job kp-ltpall/20261127-190900-1645462, 19:09 to 21:00 UTC, load 14
  rising to 250, LTP_JOBS 8, LTP_LIMIT 900, 6,535 s): 4,226 compared, 4,167 match, 59 differ.
  Against ours-20260930-a9f8631e.tsv: gained ADSP037, 038, 073, 074 (timeout before, pass now);
  lost mtest05, shm_test01, hackbench01 (900 s timeouts: the stand-in's speed, profiles above) and
  seven timer tests failing "slept for too long" (futex_wait05, nanosleep01, poll02, prctl09,
  pselect01, pselect01_64, select02) at load 150 to 250.
- Targeted set at `8f392b387` (KS's 30, ptrace01 to 11, kill, wait4, waitpid and waitid tests,
  the moved ones; job kp-ltpset/20261128-011740-4192614, load 150 to 220): 87 compared, 81 match,
  6 differ: prctl09 (the committed reference fails it, ours passes), pselect01 and pselect01_64
  (slept too long), mtest05, shm_test01, hackbench01 (timeouts). ptrace01, 02, 03, 05, 06, 11 pass
  as the reference does (were broken or failing); ptrace04, 07 to 10 skipped as the reference.
- Timer tests alone (LTP_JOBS 1) at load 144 to 218: futex_wait05 passes; pselect01,
  pselect01_64, select02, nanosleep01, poll02 fail "slept for too long". The stand-in track
  measured the six pass alone at load 31 to 58 (READ, its status): load, not code (INFERRED).

### KS at `d2a9b01ad` (MEASURED: job kp-whole/20261127-210525-2606423, 21:05 to 00:16 UTC, load 135 rising to 300 and more, three targets at a time, 4 test threads, 2,400 s per target, node and python 7,200 s)
- clippy `--all-targets --no-deps -D warnings` of the kernel and the harness 0; fmt 0; kernel unit
  tests 35 passed; the kernel's conformance suite 22 passed.
- 116 targets (tracing new): 91 pass, 25 fail, none at its bound. Tests 378 passed, 36 failed, 8
  ignored. The failing names are fails16's 35 and `streams::a_shell_on_the_terminal`, whose
  reference container never showed its prompt at that load ("the reference never showed \"# \"");
  alone at `8f392b387` (load 122) it passes.
- node 2 of 2 (300 s), python 3 of 3 (5,565 s), identity, tracing, embedder 38 of 38 (801 s).
- `runtime` feature (WebAssembly executor): hello 1 of 1, counterclock 2 of 2, busybox 3 passed,
  1 failed (`system`, on fails16), 1 ignored.
- At the last tip `dd34b7b3a` (job kp-dev/20261128-042130-680397; x86 job kp-x86 same tip): fmt 0,
  clippy 0 on ARM64 (kernel and harness) and x86-64 (kernel), unit tests 35 on both, kernel
  conformance 22, tracing, identity, the four traced embedder tests pass, ptrace01 to 11: 11 of 11
  verdicts match the committed reference.

### The mutation bar (cargo-mutants 27.1.0 on the ARM64 machine only, never in a lock file)
- What: the new files whole (trace.rs, syscall/ptrace.rs), identification.rs whole (the check's
  survivors), and every changed line of the other hand-written files (in-diff against
  `34b1061c4`). The tests: tracing, the embedder's traced tests, identity, the kernel's units.
  The tool cannot parse system.rs (return-type notation): in the job's copy only, the `System`
  trait is wrapped in a pass-through macro on its own lines (scripts/wrap_system.py). Its baseline
  runs only the mutated package's tests, so it is skipped; the unmutated tree passes these tests.
- Round 1 at `d2a9b01ad`: 204 mutants: 170 caught, 21 missed, 2 timeouts, 11 unviable. Each miss
  was answered: a redundant `signalled.retain` removed; a redundant early ECHILD removed; the touch
  description of ptrace extended to the tracee's memory with an embedder test under lazy memory
  (it was missing: a PEEK of a lazy tracee page read zeros); tests added for ISAR2/ISAR3 fields,
  own-group waitid, an untraced ignored signal kept only while blocked, SIGSTOP to an untraced
  child, SIGTERM to the first process, a signal ignored when sent to a stopped process; two
  folds of disjoint bits made sums (the `|` to `^` mutants were equivalent).
- Round 2 at `8f392b387`: 44 in-diff: 37 caught, 2 missed (answered), 4 unviable, the rest cut off
  by a full disk. Round 3 at `10e700a73`: identification.rs whole 68 of 68 caught; the trace.rs
  and ptrace.rs run cut off by the disk (16 caught, 1 missed, 10 unviable, 6 of them for space).
  Round 4 at `10e700a73` (one copy): 20 mutants, 19 caught, 1 missed.
- Left alive: signal.rs:630 `delete !` in `complete` (`!self.dropped(pid, signal)`), a line this
  run did not change (the diff's context). It is reached only by a first process with several
  threads whose first thread blocks the signal while another does not; no test has that, and what
  Linux does there is to be measured first (its `complete_signal` has no unkillable check).
- No generated code, assembly or product C changed: the plant lists do not apply; the guests
  changed are tests.

### Linter (reviewable-rust da55b9d7 built on the machine, no key): on this run's added lines
- 105 findings at `f334513cc`, 58 at `10e700a73`: summary_unanswered 27 and name_unanswered 16
  (need the model; no key there), public_outside_interface 9 (the `trace` field, as every field of
  `Thread`), number_constant_without_link 4 and constant_defined_twice 2 (fixed in `dd34b7b3a`,
  not recounted).

### Not done this run
- KP2's leftovers. `Hooks`: 34 test implementations (embedder 25, edges 5, taskend 2, away 1,
  outside 1) behind `Box<dyn Hooks>` in driver.rs and busybox.rs; the status above kept it for the
  owner's reason "several implementations exist". A ruling is needed: keep it, or make it a plain
  struct of boxed functions (every test rewritten). `DigestMemories`: its two implementations are
  in standin.rs and buffer.rs, the executor track's files; it goes when that track drops them.
- KF: not started.
- His main moved during this run: 13 commits, ac696ea19 to 838410479 (19:30 to 03:24 UTC). A
  merge (tried, aborted, nothing committed) conflicts in Cargo.lock and in
  crates/volatile-bytes/implementation/{pointer,shared-mapping} (implementation.rs, README.md),
  not the kernel's files; `VolatileBytes` gains the required `read_at` and `write_at`, which every
  implementation must add. The next run starts with that merge.

## 2026-11-28, run 34: the check's ptrace plants, his main `b9cab24fe`, the mutation passes

### Merge
- `da4f3c69c`: normal merge of his main `b9cab24fe` (14 commits past `ac696ea19`). Conflicts in
  Cargo.lock and crates/volatile-bytes/implementation/{pointer,shared-mapping} (implementation.rs,
  README.md), the native track's files: his side taken for all four; Cargo.lock re-resolved by
  cargo on the ARM64 machine (`aedf4d38c`; his lock still listed `vstd` under wcontainers-kernel,
  whose manifest does not name it). Every owner `crates/*/interface.rs` and every file beside it is
  byte-identical to `b9cab24fe` (MEASURED, git diff per file).
- `VolatileBytes` now asks `read_at`/`write_at`: the kernel's `Absent` (executing.rs) has them
  (`96f25beff`); the stand-in's `UnicornBytes` (space.rs, the executor track's file) takes that
  track's own change from `273ff83b9` on executor-wasmtime unchanged (`abf3325d2`), without which
  nothing of the harness builds.
- Not buildable at this tip, not this track's: the `runtime` feature (WebAssembly executor) stops at
  crates/wasmtime/implementation/direct (`DirectBytes` lacks `read_at`/`write_at`; `PointerBytes::part`
  is gone from his pointer crate). executor-wasmtime has the fix (`273ff83b9`); it comes with the
  orchestrator's merge of that branch.

### The check's four surviving ptrace plants, each now caught (MEASURED, plants at `83b92933c`)
- tracer_end_delivers: guest/tracing.c's "a tracer that ends": a traced child stopped for SIGUSR1
  when its tracer ends goes on without it and runs to its end (exit 9, handled 0, as the
  reference); planted, ours exits 7. Our resumed tracee does run on (the check's inference that it
  did not was the guest's: its old tracee slept in pause).
- peek_short_ok and poke_short_ok: a word across a mapping's end: PEEKDATA and POKEDATA answer EIO,
  POKE having written the first half (as `access_process_vm`), equal to the reference.
- fork_inherits_trace: FOUND a bug: a traced process's fork child was traced (make_child kept
  `trace`; only make_thread reset it). Fixed (`98aff4008`); the test makes a thread and a child
  while traced: /proc's TracerPid 0 and their signals reach their handlers, as on Linux.
- resume_signal_nsig_off: CONT with signal 64 and DETACH with 35 deliver them, as the reference.

### The nonblocking list
- signal.rs:630 (`!self.dropped` in `complete`): MEASURED on the reference: SIGTERM sent to the
  first process while its first thread blocks it and a second does not ENDS it (status 143). Our
  kernel spared it: fixed (`fb037c27f`), test processes::a_signal_the_first_process_blocks_... .
- The dead `queued.signal != SIGKILL` in `deliver`: removed (SIGKILL is never dequeued there:
  `complete` drops it and ends the process as it is sent; no fault forces it).
- cpuinfo with one processor: identity::every_processor_shows_the_same_features runs the guest
  on 2 and 5 processors (one block each, all Features lines equal); the check's plant is caught.
- Interface files: equal to his main at this merge (above).
- The load failures: the reference's 8192-byte pipes (all containers run as root on a host whose
  `pipe-user-pages-soft` other jobs exhaust) fail processes_match_reference, fifo, rwmodes, saving
  and the embedder's a_task_taken_in_its_call_... under load; each passes alone (below).

### Tests added this run (each against the reference, or a documented value)
tracing.c: real-time signals on CONT/DETACH, a word across a mapping's end, a traced child's
thread and child, a tracer that ends with its child stopped. processes.rs: firstblocked,
firstunblocked (a SIGTERM the first process blocked is dropped when unblocked; its own fault ends
it), sigwaitwake (a sigwaitinfo for a blocked signal wakes for it, not another), framefails (a
frame that cannot be written resets the shared SIGSEGV action, others kept), cloneedges (clone's
EINVAL combinations, unconfined; each namespace flag alone EPERM; a fork child's own handlers; fork
returning while its child runs; a child-tid address without CLONE_CHILD_CLEARTID; a CLONE_VM
child's alternate stack; a thread's descriptor table; a child's SEM_UNDO), spinstop (one CPU: a
spinning child sent SIGSTOP stops before it runs more), suspendstop (sigsuspend stopped and
continued puts its mask back first). embedder.rs: a vfork with no number fails EAGAIN and its
caller goes on. identity.rs: cpuinfo on several processors.

### Bugs found and fixed by those tests
- A fork child of a traced process was traced (`98aff4008`).
- The first process was spared a signal its first thread blocked (`fb037c27f`).
- clone with a namespace flag and no CAP_SYS_ADMIN made a plain child; Linux answers EPERM
  (`copy_namespaces`): fixed (`46354990d`). Namespaces themselves stay unbuilt (gap): with the power,
  or with CLONE_NEWUSER, a plain child is still made.
- The resume a restartable sequence's abort set was redundant (a turn loads the registers whatever
  it resumes with): removed (`5fccfde32`).

### The mutation bar (cargo-mutants 27.1.0, ARM64 machine only, never in a lock file)
What: trace.rs and syscall/ptrace.rs whole; in signal.rs and syscall/clone.rs the functions this run
changed (Kernel::complete, Kernel::deliver, make_child, make_thread, then rseq_preempted); the
stand-in's read_at/write_at. NOT whole files: signal.rs (713 mutants) and clone.rs (331) would take
days at this machine's load (a whole-file pass is about 1,100 mutants at 2 to 15 minutes each).
Plant lists and runners are in SCRATCH/kernel-port/evidence/r34 (none is in the repository).
- Pass 1 (254 mutants, test set: units, processes, procsignals, threads, tracing): 87+7 caught,
  57 timeouts, 26 unviable on their own, 28 unviable only because the machine's disk filled, 49
  missed. Its stand-in part (6 mutants) all unviable (disk full).
- Passes 3 and 5 (the missed, the disk's, and every catch that rested only on the two tests
  whose reference gives 8192-byte pipes, which pass 5 skips; test set adds away, deadlines,
  edges, embedder, faults, orphans, outside, pidfd, pollmask, rseqabort, round_trips, seccomp,
  signalfd, sigio, sysvsem, taskend, transfer, turns, userlimits, zombie). Results below.
- Pass 4 (the namespace check's lines, 10): 5 caught, 5 timeouts, 0 missed. Pass 6 (the rseq
  change's lines, 5): 3 caught, 1 timeout, 1 unviable, 0 missed.
- Pass 5 at `46354990d` (128 mutants, clone.rs names matched at any line): 102 caught, 3
  timeouts, 7 unviable, 16 missed. Seven of the 16 were make_thread's child-tid clear and set and
  its alternate stack: the clone test now covers them (`bab526dc7`), and pass 7 at `bab526dc7`
  catches all 9 mutants of those three lines.
- Left alive at the tip, 8, each with its reason:
  - signal.rs `complete`, the push of a thread waiting its turn (647:34, 647:63, `&&` to `||`):
    INFERRED equivalent: each only adds pushes of a thread the line's consumer skips (one in a
    call: `call.wait.is_some()`) or of the running thread, whose second pass acts on no signal.
  - signal.rs `deliver` 749:17, 749:20: the restartable sequence's wait on a watch; no test
    preempts an rseq thread whose area lies in watched memory (needs an embedder test).
  - signal.rs `deliver` 823:46 (two): the program counter a core dump shows for an interrupted
    call; only a core file shows it, and core_dumps_match_reference is on the known failing list.
  - clone.rs make_child 280:34 (two, line 281 at the tip; `vfork_parent` for every fork child):
    INFERRED equivalent: it
    only wakes `Channel::Vfork(child)`, on which no fork parent waits (vfork_wait reads it only for
    a parent re-running a CLONE_VFORK call).
- signal.rs 755:46 (pass 5's ninth): the code it mutated is removed (`5fccfde32`).
- Not covered: the rest of signal.rs and clone.rs (above), and the stand-in's read_at/write_at
  (their 6 mutants were unviable on the full disk; the executor track's file).

### KS, measured
- Merge tip `abf3325d2` (job kp34-ks/20261128-121835-1955281, 12:18 to 14:41 UTC, load 65 to
  180): clippy `--all-targets -D warnings` 0, fmt 0, units 35, kernel conformance 22; 116
  targets: 92 pass, 24 fail; tests 380 passed, 35 failed, 8 ignored; the failing names are exactly
  fails16's 35. node, python (6,107 s), identity, embedder 39 of 39, tracing pass. x86-64 (job
  kp34-x86/20261128-121924-3035736): clippy all targets and lib 0, units 35.
- Tip `e6bfbe143` (job kp34-ks/20261128-222912-3596209, 22:29 to 00:30 UTC, load 30 to 200): 116
  targets: 87 pass, 26 fail, 3 at the 2,400 s bound (inet, rootbackend, splice); tests 359 passed,
  34 failed, 8 ignored. Not on fails16: four tests, every one on the reference's 8192-byte pipes
  (embedder a_task_taken_in_its_call_..., fifo named_pipes, rwmodes modes, saving
  saved_and_brought_back). On fails16 but not failing: five, all in the three bounded targets.
- Alone at `46354990d` (job kp34-ks/20261129-003124-4042499, load 38 to 54): processes 15 of 15,
  fifo, rwmodes, saving, embedder 40 of 40, tracing, identity 2 of 2, splice 2 of 2 pass; inet
  fails exactly proc_net, route_questions, socket_edges; rootbackend exactly core_dumps,
  root_files (all on fails16). So the suite fails exactly fails16's 35.
- Final tip `1d0fddcfd` (job kp34-ks/20261129-012932-978671): clippy all targets and lib 0, fmt 0,
  units 35, processes 15 of 15, embedder 40 of 40; at `5fccfde32` (job
  kp34-ks/20261129-011323-753176): conformance 22, rseqabort 2, tracing, identity 2, threads 12
  (proc_task on fails16), signalfd, away 12, procsignals 4, fifo, rwmodes.
- LTP, full set: at `abf3325d2` (15,054 s, load to 400) 4,165 of 4,226 match (8 ipsec tests
  "crash" because the backend's container did not serve while the machine was at load 400); at
  `e33fe760a` (kernel code as at `fb037c27f`; 11,999 s) 4,172 of 4,226 match, 54 differ: 10
  timeouts at 900 s (mtest05, shm_test01, hackbench01, dio30, fsx22, creat05, open04 and others),
  timer tests failing "slept too long" (clock_gettime04, clock_nanosleep02, epoll_pwait03,
  futex_wait05, poll02, prctl09, pselect01, pselect01_64, select02), and the not-built list.
  ptrace01, 02, 03, 05, 06, 11 pass as the reference.
- The `runtime` feature (WebAssembly executor) does not build at these tips (above).

### Plants (SCRATCH/kernel-port/evidence/r34/plants.py and run-plants.sh)
20 plants: the check's four and the run's own. 16 run at `5fccfde32` are caught with their
deciding lines (plants-5fccfde32.log); the three thread plants at `bab526dc7` and its working tree
are caught (plants-threads.log, plants-settid.log); thread_limit_inverted at `aaf0237cc` hangs its
tests to the 2,400 s bound.

### Linter (reviewable-rust da55b9d7, no key) on this run's added lines
6 findings at `5fccfde32`; 4 changed in `1d0fddcfd`, not recounted (three test summaries, the namespace list's
link). Left: two on space.rs:390, the executor track's text taken unchanged.

### Not done this run
- KP2 and KF, by the task's word. `Hooks` and `DigestMemories` as before.
- x86-64 at the later tips: not measured; the x86-64 machine could not be reached from 22:30 UTC on.

### Next
- KP2 and KF wait on the owner's Linux kernel crate (his ruling: no structural investment in
  crates/kernel's generic traits); the runtime feature's containers wait on the orchestrator's
  merge of executor-wasmtime; the 8 survivors above wait on a ruling on equivalent mutants and on
  an rseq-under-watch embedder test and a passing core dump test.

## 2026-11-29, run 38: the check's surviving plants, whole-file mutation, the bugs it found

His main is still `4406c0201` (fetched again at the start and the end): already merged at `5efbe2869`;
every owner file beside an `interface.rs` (90) and the root files are byte-identical to it.

### The check's four survivors, each now caught by a test against the reference
- vfork_child_traced: tracing.c makes a vfork child while traced (TracerPid 0 on the reference).
- ns_cap_ignored, ns_wrong_cap: clonepowers.c runs every namespace flag, alone, with
  CLONE_NEWUSER and with an invalid combination, from a root without CAP_SYS_ADMIN, with it, and
  under Docker's profile (processes::clone_namespace_flags_*).
- ns_newuser_exempt_gone: FOUND a bug: clone with CLONE_NEWUSER made a plain child where the
  reference answers EACCES, with or without the power. Fixed (`39363cd7b`).
- traced_rt_not_stopped (the check's nonblocking one): tracing.c sends a traced child signal 40.

### Bugs and dead code the whole-file mutation found (each with a test against the reference)
- Linux 7.0 checks of a restartable sequence's descriptor only the abort address's signature: a
  version past 0, an end that overflows or lies past the address limit, an abort address inside the
  section were all refused here (SIGSEGV) and are used as given there. Fixed (`ca4c6a62a`).
- rt_sigreturn took a record off a 16 byte boundary; Linux refuses it (`parse_user_sigframe`).
  Fixed (`b9907acb9`); the size checks that check made redundant are gone.
- Decisions that decided nothing, removed: the running-thread test before lining a signalled
  thread up (no thread runs while a signal is sent), send_to_group's answer (no caller read it),
  stopping a process taking its threads out of the signalled line (the line passes over a stopped
  process), send_io_signal's guard (a file has its descriptor exactly while FASYNC is set; owner 0
  names no task), force_fault's BUS_ADRALN guard (the stand-in's only SIGBUS), the second vfork
  test in clone (vfork_wait returns at once for a child that names no parent), wait4's `pid < 0`
  guard (now a range: zero has its own arm).
- vfork_parent is set only for a vfork child, where the parent goes on to wait (`90b754d3f`).
- Found and left for a later run (written here, not fixed): a core dump does not meet the
  embedder's watches on the memory it reads (lazy memory would dump the cleared stand-ins); the
  fix was tried (`a28c4e7c5`) and taken back (`f8b6212ec`), as it brings coredump.rs into the
  mutation bar and its content tests are blocked by the chip gap below. Docker's profile with
  CAP_SYS_ADMIN added lets clone's namespace flags through; ours still refuses them (MEASURED by
  a probe). The stand-in does not fault on a load through a misaligned stack pointer (the
  reference gives SIGBUS, BUS_ADRALN, class 0x26): the executor track's.

### Tests added (guests and the targets that run them)
processes: signalsets, clonepowers (3 runs), nproccaps (2), usercounts (3), filesizesignal,
endedtimer, corepc, frameread, sigreturns, faultsforced, forkmaps, waits, endstore; cloneedges
grew exit signals, thread pointer, child-tid word, parent-tid word, SCHED_RESET_ON_FORK, group
waits and CLONE_PARENT. tracing: vfork child, real-time stop. sigio: iosignals. terminal:
groupsignal. pidfd: mrelease. loaderrors: fatalcore and the unwritten-core count. rootbackend:
rootmaps. embedder: dumpkill (on a backend volume), a preempted sequence, frameread, rseqabort,
sigreturns, pagecross and endstore under lazy memory, rseqwatched.

### The mutation bar (cargo-mutants 27.1.0, ARM64 only, never in a lock file)
Every function of signal.rs and syscall/clone.rs (the two hand-written Rust files of this run;
coredump.rs is back as it was). Passes: phase 1 at `93b462333` (413 of signal.rs, stopped);
pass 2 at `c1aebecab` (930); pass 3 at `c66502830` (749: every function with a survivor or a
change); pass 4 at `28b3f2e31` (pass 3's 47 survivors that are not `|` to `^`, with the backend
target too); pass 4b at `28b3f2e31` (the 29 whole-body replacements of pass 3's functions);
pass 5 at `4be0181ff` (wait4 and restore_frame, changed for the linter after pass 4: 95, 82
caught, 5 unviable, 8 missed, all `|` to `^`). Merged per mutant, at the tip: 970 mutants, 855
caught (timeouts counted caught), 55 unviable, 60 missed. Of the 60:
- 39 replace `|` by `^` between disjoint single bits (signal sets, poll bands, flag masks,
  syndrome fields): the same value by arithmetic.
- 1 is caught since pass 4 by rootmaps (memory_fault's page index; plant
  backend_page_index_wrong).
- 20 left, each judged equivalent or unreachable, for the check to agree or not:
  - die_when_met's guard `self.current != Some(tid)`: making the current thread runnable too only
    lines it up in a process that ends at its next return.
  - frame_touched 1379:17 (`&&` to `||`) and 1387:38: a wider walk meets watches on memory the
    kernel then does not write (an embedder sees an extra watch met; the guest nothing).
  - rseq_touched 1425:47: both forms answer true.
  - embedder_fault (11) and LARGEST_ACCESS: the page-crossing path, for an executor that names a
    crossing access's first byte. The stand-in names the faulting page (MEASURED: of 14 hook
    addresses in pagecross, the 5 second faults are page starts); no other executor builds in
    this branch. The executor interface does not say which byte it names (for the owner).
  - memory_fault 1562, 1586, 1590 (4): the size of the readahead and refresh windows about a
    backend file's fault; every window holds the faulting page.
The per-function table is in SCRATCH/kernel-port/evidence/r38/table-final.txt.

### Plants (SCRATCH/kernel-port/evidence/r38/plants.py, run-plants.sh; none in the repository)
180 plants: every capability check and clone-flag branch of clone.rs and seccomp.rs' clone rule,
and the run's own. The full list at `c66502830` (165): 164 caught, 1 survived
(rusage_utime_with_system), since caught 3 of 3 at `191e8ccf0`; the 15 added later each caught at
the tip they came with.

### KS at `15e222b8f` (job kp38w/20261129-201048-2450015, 20:10 to 21:55 UTC, load 30 to 170)
clippy all targets 0, fmt 0, kernel units 35, kernel conformance 22; 116 targets: 92 pass, 24
fail; tests 419 passed, 35 failed, 8 ignored; the failing names are exactly fails16's 35. node
126 s, python 5,130 s, embedder 48 of 48, tracing, identity 2. The runtime feature (WebAssembly
executor) still does not build here (executor-wasmtime's fix not merged).

### Next
KP2 and KF wait on the owner's Linux kernel crate. The owner question on the fault address. The
three gaps above. x86-64: not measured (the machine could not be reached).

## 2026-11-30, run 39: the check's three plants, the fault byte settled, the bugs the new tests found

His main is still `4406c0201` (fetched again at the start and the end), an ancestor of the branch;
every owner file beside an `interface.rs` (90) and the root files are byte-identical to it.

### The check's three plants, each now caught by a test against the reference (MEASURED)
- q_force_esr_on_sigill: new guest faultrecords reads the fault record (ESR record, class, write
  bit, fault address) of every fault signal's frame: SIGSEGV, SIGBUS, SIGILL, SIGTRAP, SIGSYS and
  a sent SIGUSR1, alone and after an earlier fault of the thread, in a fork child and a new thread
  (processes::every_fault_signals_record_matches_reference). Under the plant: ours "signal 4 code
  1: esr record 1 class 22", theirs "esr record 0 class 0".
- q_rseq_inside_no_wrap: rseqabort runs a section that starts past the call and wraps round the
  address space to it. Under the plant: ours "returned 1 ... after the call", theirs "returned 2
  ... the abort address".
- q_wait4_negative_process: waits runs wait4 for the group of a leader already reaped. Under the
  plant: ours "No child process", theirs "the member, killed by 9".

### Bugs the new tests found, each fixed with its test against the reference (MEASURED)
- A thread's last fault record is Linux's thread state (`thread.fault_code`, `fault_address`): a
  breakpoint's SIGTRAP and a filter's SIGSYS keep it (they go through `arm64_force_sig_fault`
  alone), an undefined instruction's SIGILL clears it (`arm64_notify_die` with no syndrome), and
  every later frame of the thread, a sent signal's too, shows it. Here SIGTRAP and SIGSYS cleared it.
- CLONE_NEWUSER's EACCES came after the RLIMIT_NPROC check (EAGAIN for a user over its limit); the
  reference answers EACCES first. Where the reference's EACCES comes from (MEASURED,
  kpnewuser probe): AppArmor. The host sets kernel.apparmor_restrict_unprivileged_userns to 1 and
  the container runs under the docker-default profile; with `--security-opt apparmor=unconfined`
  (or `--privileged`) the same clone makes a child. user.max_user_namespaces is 1430995.
- Docker's profile is built for the container's powers: with CAP_SYS_ADMIN it lets clone's
  namespace flags and clone3 through and 20 calls more; 11 other powers each let their calls
  through (MEASURED with `--cap-add` for 24 powers and ALL; no power refuses more). Ours refused
  them whatever the powers. The table and its unit tests are in seccomp.rs; clonepowers runs under
  an administrator's profile against the reference.
- A filter's SECCOMP_RET_ERRNO of 512 to 516 (the kernel's restart answers) made the call run
  again for ever; Linux reads those only in `do_signal`, which runs with a signal pending, and
  returns them as they are (filtercodes, MEASURED: "call errno 512"). Here no signal can be
  pending as a filter's answer returns (READ: the filter answers within the call; an embedder's
  `send_signal` waits for the kernel to settle; a signal pending before the call was taken on the
  way back from the last one; only a parked thread is marked suspended in its call), so a filter's
  answer is never a restart answer; the test for a pending signal was unreachable (its mutant
  survived) and is not written (`f2f442a30`).
- filtercodes is new: every classic BPF code a filter may hold, by the value it computes, and the
  programs Linux refuses, against the reference (the whole-file mutation of seccomp.rs found the
  BPF interpreter covered by no comparison). Linux's first code check (`chk_code_allowed`, the
  codes of classic BPF) refuses nothing seccomp's own list does not, with the same EINVAL, so it is
  gone here (`classic_code`: 51 mutants, the 36 that survived each let more codes through it,
  which the second check refuses).
- ownersignals is new: who a file owner's SIGIO reaches by the namer's real and effective users
  against the target's real and saved ones (`sigio_perm`), and for a group owner only the group.
- A core dump did not meet the embedder's watches on the memory it reads (lazy memory dumped the
  cleared stand-ins): the fix of `a28c4e7c5` is back, with dumpread (program data nothing touches)
  plain and under lazy memory (MEASURED: with the watch taken back, ours "starts  ends ", theirs
  "starts abcdefgh ends stuvwxyz"). That brings coredump.rs into the mutation bar; its content
  test core_dumps_match_reference stays on fails16, so a new test,
  processes::dumped_cores_match_reference_but_for_the_written_gaps, compares every line of coredump.c
  but three written gaps: the SVE note (0x405), auxv keys 27 to 29 (AT_RSEQ_FEATURE_SIZE,
  AT_RSEQ_ALIGN, AT_HWCAP3) and the psinfo flag bit 0x800000 the reference sets (MEASURED, its
  name not found here).
- The whole-file mutation of coredump.rs then found what no test compared; coredumped.c is new
  (processes::core_dump_fields_match_reference, and embedder::a_core_dump_on_a_backend_volume_
  matches_reference for the stages that wait on the backend). It found two more bugs, fixed:
  every thread's NT_ARM_SYSTEM_CALL is -1 on the reference (`do_signal`'s `forget_syscall` comes
  before the dump), where we gave the call of a thread in one; and a first thread that waits for
  another thread's dump shows PF_POSTCOREDUMP and neither PF_EXITING nor PF_SUPERPRIV (MEASURED
  0x400448 less the 0x800000 bit). Checks the dump makes that cannot fail here are gone: the new
  file's link count, type, owner and writability (made just now with O_EXCL and O_WRONLY by this
  user; files::open gives a new node the caller's fsuid), O_NOFOLLOW and O_LARGEFILE, an empty
  layout (the ELF header is always written), a write of no bytes, and the pending skip in
  `dump_align` (one is pending only once the writer stopped). A third bug: a private mapping of
  /dev/zero was dumped as anonymous memory; Linux keeps the device's file for it (`mmap_zero`), so
  MAPPED_PRIVATE alone writes it (MEASURED: 2 of 2 pages there, 0 here). Fixed.

### The fault address (settled by the orchestrator from his guest executor clause)
A memory fault names a byte the access may not touch. embedder_fault's path for an executor that
names an allowed first byte of a crossing access was unreachable under that statement: REMOVED
(the smaller of the two choices), with LARGEST_ACCESS and the record's `holds_back_write`.

### The other survivors of run 38
- frame_touched 1379:17 and 1387:38: framewatched (embedder::taking_a_signal_meets_the_watches_on_
  what_it_writes_and_no_others) asserts that an ignored SIGURG meets no watch on the set_tid_address
  word and that a handler's frame meets the watches of exactly its pages, not the page above the
  alternate stack's top.
- q_stopped_in_line_acts: stoppedsignals sends SIGUSR2 then SIGUSR1 to a stopped process; Linux
  takes the lower first, so SIGUSR2's handler runs first ("21", 12 of 12 reference runs). Under the
  plant: ours "12".
- `thread.vfork_parent = None` in make_child and make_thread: removed. A copy names the vfork
  parent of the task it copies, which never waits on the copy's channel (a task is never its own
  vfork parent, READ: vfork_wait and release_vfork key on the child).
- The two tests flaky under load, made exact: usercounts runs as a user drawn at random from a
  billion, as pipeusers does (the reference counts a user's pipes across the host, so any other
  run as user 54321 at the same moment changes its answers; INFERRED as the check's one failure:
  three runs at once in my probe gave the same lines); killorder states its "reaped at once 0"
  lines from documented behavior (signal(7): a signal is acted on as its target returns to its own
  code) and compares only how each child ends with the reference, whose one CPU is shared with the
  machine (16 of 16 reference runs gave 0; the check saw a 1 under load).
- A signal pending for the thread and for its process at once: pendingtwice (the mutant of
  `signal_pending` that takes the two sets' exclusive or, and so makes sigsuspend sleep for ever).

### The mutation bar (cargo-mutants 27.1.0, ARM64 only, never in a lock file; runner in scratch)
Whole files, every function: signal.rs, syscall/clone.rs, seccomp.rs (all at `5d07c99a0`) and
syscall/coredump.rs (at `d140a123f`, then its survivors' functions again at `9165720a8`); the
lines this run changed in memory.rs, implementation.rs, container.rs, syscall/mod.rs,
syscall/seccomp.rs, process.rs and signal.rs's later lines (`--in-diff`); every survivor that is not
an exclusive or of disjoint bits again on the wide set with the backend targets (`257bf20dd`).
Results merged per mutant (MEASURED; SCRATCH/kernel-port/evidence/r39/mutants-out):

| File | Mutants | Caught or timed out | Unviable | Survived |
|---|---|---|---|---|
| signal.rs | 654 | 575 + 15 on retry | 38 | 26 |
| syscall/clone.rs | 330 | 296 | 13 | 21 |
| seccomp.rs | 229 | 158 + 11 on retry | 1 | 22, and 37 gone with `classic_code` |
| syscall/coredump.rs | 217, and 4 on a later line | 194 + 5 on retry + 2 by plant | 6 | 14 |
| in-diff (other files) | 22 | 15 | 6 | 1, then its code removed |

The survivors, each with why it changes nothing (READ, the code at the line):
- Exclusive or for or between disjoint bits (same value): signal.rs 19 (signal sets, poll bands,
  NZCV and PSTATE controls, syndrome fields), clone.rs 21 (flag masks; wait4's own check refuses
  WEXITED and WNOWAIT in its options), seccomp.rs 20 (BPF codes, and `alu`/`jump` whose class,
  operation and source are disjoint fields), coredump.rs 11 (wait status, open flags, flag bits,
  execute bits, a register's halves, segment flags). seccomp.rs 186:31 and 189:29 (`|` to `&`) give the same code.
- signal.rs: die_when_met's guard and rseq_touched 1444:47 (agreed by the last check); the
  readahead and refresh window sizes about a backend file's fault, 5 (agreed by the last check).
- coredump.rs: CHUNK's size (39:23) only splits the same bytes into other writes; `bytes_at`'s
  offset into a page (290:58) is 0, as chunks and the data both start on pages; read_memory's end
  for the backend (329:40, `*`) reads in more of the mapping, which the dump reads next.
- coredump.rs `S_IXUSR | S_IXGRP | S_IXOTH` (`|` to `&`, 2): caught after `9165720a8` by the files
  executable by some only (MEASURED by plant in the job copy: ours 0 pages, theirs 1).

### Plants (SCRATCH/kernel-port/evidence/r39/plants.py and run-plants.sh; none in the repository)
The check's three and q_stopped_in_line_acts, and this run's fixes taken back one at a time: 11,
each caught at `dccab217e` (MEASURED; deciding lines in plants-dccab217e.log), the filter's restart
answer by a hang (status 137 at the 900 s bound).

### Linter (reviewable-rust da55b9d7, no key) on this run's added lines
20 findings at `9ecd3a69c`, 4 at `0585d9992`, 10 at `e5fed4d6a`; each fixed (summaries, named
constants with links, a shorter comment). Not re-linted after `9165720a8` (tests and a guest only).

### His main
`4406c0201` at the start. At the end (~17:30 UTC) it is `23314f382` ("refactored to support the
new kernel core", VolatileBytes split into VolatileBytes and VolatileBytesMut, the system, socket
and random interfaces taking it): a merge is clean in git, but neither the kernel library
(ends.rs:421, guest_machine.rs:161, socket/outside.rs:732,867,877, implementation.rs:137) nor the
harness's dependencies (executor conformance suite.rs, icmp and raw sockets' host implementations,
other tracks') build on it, so the merge is not pushed: it is the next run's first work.

### KS at `dccab217e` (job kp39w/20261130-173534-3315921, 17:35 to 19:24 UTC, load 54 to 120)
clippy all targets 0, clippy library 0, fmt 0, `cargo metadata --locked` 0, kernel units 37,
kernel conformance 22; 116 targets: 92 pass, 24 fail; tests 432 passed, 35 failed, 8 ignored; the
failing names are exactly fails16's 35. node 130 s, python 5,236 s, embedder 51 of 51, tracing,
identity 2. The runtime feature (WebAssembly executor) still does not build here (101).

### What carries over to his Linux kernel crate
Linux behavior, each pinned by a guest compared with the reference: fault records of every fault
signal, the restartable sequence wrap, wait4's group, signal order on a stopped process, a signal
pending twice, Docker's profile by power, CLONE_NEWUSER's order, filter codes and restart answers,
owner signals, and what a core dump holds. The crate's generic traits do not.

### Next
Merge his main `23314f382` and fit the kernel library to VolatileBytesMut and the changed system,
socket and random interfaces; the harness builds again once the executor conformance suite and
the host sockets follow it (other tracks). Then the independent check of this run. KP2 and KF
wait on his Linux kernel crate. x86-64: not measured (no machine).

## 2026-12-01, run 40: his main with the split bytes, the check's three plants, the mutation pass

His main `c92aa9f65` (VolatileBytes split into a reading half and VolatileBytesMut, `read_array_at`
and `write_array_at` required; the system, tcp, udp, icmp, raw and random interfaces take the new
byte types) merged as `c1039e1b0`. Every owner file beside an `interface.rs` (104) and the root
Cargo.toml, reviewable-answers.toml, AGENTS.md and rust-toolchain.toml are byte-identical to it
(MEASURED). Code tip `424233cc8`.

### The fit to the split bytes
- Kernel library (this track): ends.rs, guest_machine.rs, implementation.rs, socket/outside.rs
  take `&mut` bytes; the unit tests' `Absent` implements both halves.
- Harness (this track): driver.rs, tcp.rs and udp.rs receive into `&mut impl VolatileBytesMut`.
- Other tracks' crates the harness builds on, fitted so it builds (mechanical, nothing else):
  the stand-in's space.rs (UnicornBytes implements both halves; its array reads and writes refuse
  any array not wholly inside, which the volatile bytes suite caught: an empty array past the end
  was read), standin.rs's one test import, the executor suite's helpers, the icmp and raw hosts
  (a copy in and out of the bytes in place of the sink and source, whose fall-back branches could
  no longer run), their suites' CellBytes and their waiting tests, the runtime's host calls
  (host_call.rs, same reason) and its receive signatures, the system suite's CellBytes, and the
  seeded policy's signatures and its conformance run.
- New test homes: the stand-in's conformance run holds its lent bytes to the volatile bytes suite
  (`lent_bytes::`, 16 tests); host_call.rs has two unit tests; the policy's run checks its random
  bytes are its services'; driver.rs has two replay unit tests.

### The check's three plants, each caught by a test that states the right value (MEASURED)
- k_filter_flag_kept: new guest filterrestart: getppid answered by a filter's SECCOMP_RET_ERRNO,
  then a read on an empty pipe a signal interrupts once the child sleeps in it, with and without
  SA_RESTART, against the reference and against the lines signal(7) gives. Under the plant: ours
  "read -1 errno 512 byte -", theirs "read 1 errno 0 byte x"; without SA_RESTART ours "errno 512",
  theirs "errno 4".
- k_frame_page_below: framewatched also watches the page below the alternate stack and states the
  pages met for a handler's frame exactly, from the siginfo's page to the stack's top. Under the
  plant: met {225281, 225282, 225283}, expected {225282, 225283}.
- k_frame_ignored_touches: framewatched sends a SIGUSR2 that sigaction set to SIG_IGN with
  SA_ONSTACK while it is blocked and takes it on unblocking; no watch may be met for it. Caught.
- All 14 plants (these three and run 39's eleven) caught at `424233cc8` (the filter's restart
  answer by a hang, status 137 at the 900 s bound). Plant list and runner in
  SCRATCH/kernel-port/evidence/r40, none in the repository.

### Mutation pass (cargo-mutants 27.1.0, ARM64 only, in place, never in a lock file)
On the lines this run changed (`--in-diff` against `c1039e1b0`), and by name the functions whose
signature alone changed:

| Group | Mutants | Caught or timed out | Unviable | Missed |
|---|---|---|---|---|
| kernel library | 12 | 4 | 8 | 0 |
| stand-in's lent bytes | 8 | 8 | 0 | 0 |
| executor suite's helpers | 5 | 4 | 0 | 1 |
| runtime host calls and system suite | 16 | 13 + 1 | 0 | 2 |
| icmp and raw hosts and suites | 18 | 10 | 8 | 0 |
| signatures: harness (replay guards retried) | 11 | 9 | 2 | 0 |
| signatures: runtime and policy | 9 | 3 | 6 | 0 |

Missed, for the check:
- suite.rs write_bytes `+` to `*` (the helper's end): equivalent where it survives (READ): the end
  only sizes the borrow, and a write copies the buffer's length from its start, so a wider borrow
  writes the same bytes; a narrower one fails the helper's own assertion.
- runtime described.rs `read_random_number` with 0 and with 1 (runtime track's code): the one
  token changed is `&` to `&mut`, as the random source now asks; no test in this workspace reaches
  LocalSystem's `ProcessorInputs` (it needs a process of a running container on the runtime's own
  system). Not closed here.
The selections also listed mutants in functions this run did not change (LocalState::
receive_stream, udp.rs receive_packet, driver.rs make_back and four struct-field deletions); they
are outside the bar and listed in the scratch logs.

### Linter (reviewable-rust da55b9d7, no key) on this run's added lines, at `7f62d7bd2`
3 findings, each `implementation_folder`, a kind already on the same type: UnicornBytes and the
icmp suite's CellBytes now implement VolatileBytesMut beside VolatileBytes (the split makes the
second impl), and the policy run's LoopServices implements RandomSource beside Host and
StreamTransport. The summaries and the suite placement it found at `bd54ba14a` are fixed.

### What carries over to his Linux kernel crate
The Linux behavior, each pinned by a guest compared with the reference: run 39's list, and now a
filter's errno leaving a later interrupted call's restart as Linux ends it, and the frames an
ignored signal does not write. The generic traits of crates/kernel do not carry over.

### KS at `424233cc8` (job kp40w/20261201-002926-2759929, 00:29 to 02:10 UTC, load 103 to 138)
clippy all targets 0, clippy library 0, fmt 0, `cargo metadata --locked` 0, kernel units 37,
kernel conformance 22; 116 targets: 92 pass, 24 fail; tests 435 passed (432 and this run's three),
35 failed, 8 ignored; the failing names are exactly fails16's 35. node 127 s, python 5,420 s,
embedder 51 of 51, tracing 1, identity 2. The runtime feature (WebAssembly executor) still does not
build here (101). The icmp and raw host suites, run as root: 58 of 69 and 43 of 54; the 11 and 11
others need tc or nft, which the machine's shell lacks (they fail at the tool's start).

### Next
The independent check of this run. KP2 and KF wait on his Linux kernel crate. The other tracks
whose crates this run fitted (executor, host sockets, runtime) take the fit or their own when they
merge his main. x86-64: not measured (no machine).
