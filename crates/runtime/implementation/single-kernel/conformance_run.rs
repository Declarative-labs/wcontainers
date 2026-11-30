//! The runtime suite on the local system, with each executor the runtime is tested on.
//!
//! Whoever runs it gives the image, the number of runners and the idle poll in the environment.

use std::io::Write;
use std::num::NonZeroUsize;
use std::path::PathBuf;
use std::time::Duration;

use wcontainers_executor::Executor;
use wcontainers_executor::memory_space::MemorySpace;
use wcontainers_kernel::{ExecutionConfig, ReplayDeterminism, ThreadOrdering};
use wcontainers_runtime::Runtime as _;
use wcontainers_runtime_conformance::{Parts, Subject};
use wcontainers_runtime_single_kernel::{
    ImageSource, LocalSystem, MakeExecutor, MakeRunnerExecutor, Runtime, RuntimeConfig,
};

/// The variable naming a plain tar of a root file system that holds `sh`, `cat`, `cmp` and `sleep`.
const IMAGE_VARIABLE: &str = "WCONTAINERS_RUNTIME_SUITE_IMAGE";

/// The variable giving how many runners each container has.
const RUNNERS_VARIABLE: &str = "WCONTAINERS_RUNTIME_SUITE_RUNNERS";

/// The variable giving the longest an idle runner waits, in microseconds.
const IDLE_POLL_VARIABLE: &str = "WCONTAINERS_RUNTIME_SUITE_IDLE_POLL_MICROSECONDS";

/// The runtime on the executor `E` and the local system.
type LocalRuntime<E> = Runtime<E, LocalSystem<E>>;

/// Returns the value of the environment variable `name`, which the suite cannot run without.
fn parameter(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("the suite's parameter {name} is set"))
}

/// Returns a system whose standard output goes to `output` and whose standard error is dropped.
fn parts<E>(output: Box<dyn Write + Send>) -> Parts<LocalRuntime<E>>
where
    E: Executor<
            TranslatorConfig: Clone + Send + Sync + 'static,
            GuestMemory: Send + MemorySpace<PageTable: Send>,
        > + Send
        + 'static,
{
    let system = LocalSystem::serving(output, Box::new(std::io::sink()));
    Parts {
        standard_output: system.output_end(),
        standard_error: system.error_end(),
        system,
    }
}

/// A standard output that panics when the container writes to it.
struct PanickingOutput;

impl Write for PanickingOutput {
    fn write(&mut self, _bytes: &[u8]) -> std::io::Result<usize> {
        panic!("the failing system's standard output was written to")
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Returns the runtime on the executors the makers give, its containers translating as `translator` says, made as the environment says.
fn subject<E>(
    make_executor: MakeExecutor<E>,
    make_runner_executor: MakeRunnerExecutor<E>,
    translator: E::TranslatorConfig,
) -> Subject<LocalRuntime<E>>
where
    E: Executor<
            TranslatorConfig: Clone + Send + Sync + 'static,
            GuestMemory: Send + MemorySpace<PageTable: Send>,
        > + Send
        + 'static,
{
    let runners: NonZeroUsize = parameter(RUNNERS_VARIABLE)
        .parse()
        .expect("the number of runners is a positive whole number");
    let idle_poll = Duration::from_micros(
        parameter(IDLE_POLL_VARIABLE)
            .parse()
            .expect("the idle poll is a whole number of microseconds"),
    );
    let image = PathBuf::from(parameter(IMAGE_VARIABLE));
    let config = RuntimeConfig {
        make_executor,
        make_runner_executor,
        runners,
        idle_poll,
    };
    Subject {
        runtime: LocalRuntime::new(config),
        runners,
        image: Box::new(move || ImageSource::Tar(image.clone())),
        execution: Box::new(move || ExecutionConfig {
            thread_ordering: ThreadOrdering::Serial,
            replay_determinism: ReplayDeterminism::Exact,
            translator: translator.clone(),
        }),
        state: Box::new(|| ()),
        parts: Box::new(|| parts::<E>(Box::new(std::io::sink()))),
        failing_parts: Box::new(|| parts::<E>(Box::new(PanickingOutput))),
    }
}

/// The suite on the unicorn stand-in.
mod on_the_stand_in {
    use std::sync::Arc;

    use wcontainers_executor_unicorn::standin::StandIn;

    /// Returns the runtime on the stand-in, whose runners' stand-ins share the kernel's engine.
    ///
    /// A stand-in runs only on the memories of its own engine.
    fn subject() -> wcontainers_runtime_conformance::Subject<super::LocalRuntime<StandIn>> {
        super::subject(
            Arc::new(|_: &()| StandIn::new()),
            Arc::new(StandIn::restored),
            (),
        )
    }

    wcontainers_runtime_conformance::tests!(subject());
}

/// The suite on the WebAssembly executor.
mod on_wasmtime {
    use std::sync::Arc;

    use wcontainers_executor_wasmtime::{WasmtimeExecutor, WasmtimeTranslatorConfig};

    /// Returns the runtime on wasmtime, whose runners' executors translate as the kernel's does.
    ///
    /// Every executor of the process shares one engine, so a space one makes runs on any other.
    fn subject() -> wcontainers_runtime_conformance::Subject<super::LocalRuntime<WasmtimeExecutor>>
    {
        let translator = WasmtimeTranslatorConfig::default();
        super::subject(
            Arc::new(|config: &WasmtimeTranslatorConfig| WasmtimeExecutor::new(*config)),
            Arc::new(move |_: &WasmtimeExecutor| WasmtimeExecutor::new(translator)),
            translator,
        )
    }

    wcontainers_runtime_conformance::tests!(subject());
}

/// The container's interrupter alone ends a guest on a stand-in that never ends a slice of its own.
///
/// Each slice is as long as the stand-in can count, so no execution ends by the executor's own clock: a guest that never
/// traps runs until the runtime's stop reaches its execution through the execution's `ExecutionInterrupter`.
mod on_the_stand_in_with_no_slice {
    use std::sync::Arc;
    use std::sync::mpsc::{self, Receiver};
    use std::thread;
    use std::time::{Duration, Instant};

    use wcontainers_executor_unicorn::standin::{StandIn, StandInConfig};
    use wcontainers_kernel::{ProcessEnd, StopReason};
    use wcontainers_runtime::{
        Container as _, ContainerConfig, Image as _, Interrupter as _, Runtime as _,
    };
    use wcontainers_runtime_conformance::Subject;

    use super::LocalRuntime;

    /// The runtime these tests run.
    type NoSliceRuntime = LocalRuntime<StandIn>;

    /// A container of [`NoSliceRuntime`], with its interrupter.
    type NoSliceContainer = <NoSliceRuntime as wcontainers_runtime::Runtime>::Container;
    type NoSliceInterrupter = <NoSliceRuntime as wcontainers_runtime::Runtime>::Interrupter;

    /// A slice no guest ends: the stand-in counts the instructions of a slice in a `u64`.
    const NO_SLICE: StandInConfig = StandInConfig {
        slice_instructions: u64::MAX,
    };

    /// The longest a run may go on once its interrupter is used.
    ///
    /// The stand-in answers an interrupt at the guest's next block of instructions, and each runner then returns once
    /// its kernel's turn ends; this is many times what that takes on a loaded machine, while a run whose interrupt is
    /// lost never ends at all, as no slice ends it.
    const INTERRUPT_BOUND: Duration = Duration::from_secs(10);

    /// How many times the test interrupts a run.
    const ROUNDS: usize = 3;

    /// The exit status of a container that only exits, which no shell gives of its own.
    const EXIT_CODE: u8 = u8::MAX;

    /// The POSIX shell the image holds, and its option that runs a script.
    const SHELL: &str = "sh";
    const SCRIPT_OPTION: &str = "-c";

    /// A script that never traps.
    const ENDLESS_SCRIPT: &str = "while :; do :; done";

    /// Returns the runtime on stand-ins with no slice of their own, with as many runners as the environment says.
    fn subject() -> Subject<NoSliceRuntime> {
        super::subject(
            Arc::new(|_: &()| StandIn::new().configured(NO_SLICE)),
            Arc::new(StandIn::restored),
            (),
        )
    }

    /// Returns a container of `subject` whose first process runs `script` in the image's shell, and its interrupter.
    fn made(
        subject: &Subject<NoSliceRuntime>,
        script: &str,
    ) -> (NoSliceContainer, NoSliceInterrupter) {
        let image = subject
            .runtime
            .open_image((subject.image)())
            .expect("the subject's image opens");
        let mut spec = image
            .to_runtime_spec()
            .expect("the image converts to a runtime configuration");
        let mut process = spec
            .process()
            .clone()
            .expect("the image's configuration has a process");
        process.set_args(Some(
            [SHELL, SCRIPT_OPTION, script].map(String::from).to_vec(),
        ));
        spec.set_process(Some(process));
        let parts = (subject.parts)();
        subject
            .runtime
            .make_container(ContainerConfig {
                spec: &spec,
                image: &image,
                execution: (subject.execution)(),
                state: (subject.state)(),
                standard_input: None,
                standard_output: parts.standard_output,
                standard_error: parts.standard_error,
                system: parts.system,
            })
            .unwrap_or_else(|error| panic!("the container is made: {error:?}"))
    }

    /// Runs `container` on a host thread of its own, which sends back what the run returned and the container.
    fn running(mut container: NoSliceContainer) -> Receiver<(StopReason, NoSliceContainer)> {
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let stopped = container.run();
            let _ = sender.send((stopped, container));
        });
        receiver
    }

    /// Returns how long a container that only exits takes to make and run, after checking that it exits.
    fn time_to_exit(subject: &Subject<NoSliceRuntime>) -> Duration {
        let started = Instant::now();
        let (container, _interrupter) = made(subject, &format!("exit {EXIT_CODE}"));
        let (stopped, _container) = running(container)
            .recv()
            .expect("a container that only exits ends");
        assert_eq!(
            stopped,
            StopReason::Finished(ProcessEnd::Exited { code: EXIT_CODE })
        );
        started.elapsed()
    }

    /// Each interrupt waits as long as a container that only exits took to make and run, so that the run has started.
    #[test]
    fn an_interrupt_ends_a_running_guest_that_never_traps_within_the_bound() {
        let subject = subject();
        let before_interrupting = time_to_exit(&subject);
        let (mut container, interrupter) = made(&subject, ENDLESS_SCRIPT);
        for round in 0..ROUNDS {
            let run = running(container);
            thread::sleep(before_interrupting);
            interrupter.interrupt();
            let (stopped, back) = run.recv_timeout(INTERRUPT_BOUND).unwrap_or_else(|_| {
                panic!("run {round} goes on {INTERRUPT_BOUND:?} after its interrupt")
            });
            assert_eq!(stopped, StopReason::Interrupted);
            container = back;
        }
    }
}
