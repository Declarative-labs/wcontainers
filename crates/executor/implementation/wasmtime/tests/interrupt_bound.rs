//! Where a run looks for an interrupt: no path through translated code runs on without a look.
//!
//! The translator's contract ("Where a thread looks at its stop flag") puts a look at every piece's entry, at every jump
//! back, at every return and after every system call, so between two looks a thread runs the
//! instructions of one piece at most, each at most once. With the progress count kept, as this executor keeps it, the
//! interrupter sets the count's limit to zero and a slice sets it to the slice's end, and both are seen at the same
//! looks. So a slice of a few events stops a run at the first look after them, which these tests state exactly; and an
//! interrupt stops a run that only returns to itself.

use std::num::NonZeroU64;
use std::sync::mpsc;
use std::time::Duration;

use wcontainers_abi::{Access, LOWEST_ADDRESS, PAGE_SIZE, Permissions, SystemCallRequest};
use wcontainers_executor::memory_space::{MemorySpace, PageTable};
use wcontainers_executor::{
    Execution, ExecutionInterrupter, ExecutionStop, Executor, InterruptResponse,
    MemoryFaultResponse, SystemCallResponse, TrapHandler,
};
use wcontainers_executor_wasmtime::{WasmtimeExecutor, WasmtimeTranslatorConfig};
use wcontainers_processor_architecture_arm64::{Exception, Processor, ZERO_PROCESSOR};
use wcontainers_translator::{BOUND, LookAhead};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

/// RET (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/RET--Return-from-subroutine->).
const RETURN: u32 = 0xD65F_03C0;
/// ADD X0, X0, #1 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/ADD--immediate---Add-immediate-value->).
const ADD_ONE: u32 = 0x9100_0400;
/// ADD Xd, Xn, #0 with no registers: a register is copied by adding zero to it.
///
/// <https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/ADD--immediate---Add-immediate-value->
const COPY: u32 = 0x9100_0000;
/// Where ADD (immediate) names its first source register.
const SOURCE_SHIFT: u32 = 5;
/// BL with no offset (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/BL--Branch-with-link->).
const BRANCH_WITH_LINK: u32 = 0x9400_0000;
/// B to itself (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/B--Branch->).
const BRANCH_TO_ITSELF: u32 = 0x1400_0000;
/// The bits of BL's offset in instructions.
const BRANCH_OFFSET_MASK: u32 = (1 << 26) - 1;
/// The link register, X30.
const LINK: usize = 30;
/// The register each function of a chain keeps its return address in: X10 for the first.
const FIRST_KEPT: u32 = 10;
/// SUB X0, X0, #1 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/SUB--immediate---Subtract-immediate-value->).
const SUBTRACT_ONE: u32 = 0xD100_0400;
/// CBNZ X0 back one instruction (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/CBNZ--Compare-and-branch-on-nonzero->).
const BRANCH_BACK_UNLESS_ZERO: u32 = 0xB5FF_FFE0;
/// BRK #0 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/BRK--Breakpoint-instruction->).
const BREAKPOINT: u32 = 0xD420_0000;
/// ADD X1, X1, #1, which counts how often the code before a loop runs.
const ADD_ONE_TO_X1: u32 = 0x9100_0421;
/// STP X29, X30, [SP, #-16]! (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/STP--Store-pair-of-registers->).
const PUSH_PAIR: u32 = 0xA9BF_7BFD;
/// LDP X29, X30, [SP], #16 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LDP--Load-pair-of-registers->).
const POP_PAIR: u32 = 0xA8C1_7BFD;
/// CBZ X0 two instructions on (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/CBZ--Compare-and-branch-on-zero->).
const SKIP_ONE_IF_ZERO: u32 = 0xB400_0040;
/// CMP X0, #0 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/CMP--immediate---Compare-immediate--an-alias-of-SUBS--immediate-->).
const COMPARE_WITH_ZERO: u32 = 0xF100_001F;
/// B.HI six instructions on (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/B-cond--Branch-conditionally->).
const SKIP_SIX_IF_HIGHER: u32 = 0x5400_00C8;
/// ADR X1 six instructions on (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/ADR--Form-PC-relative-address->).
const TABLE_ADDRESS_SIX_ON: u32 = 0x1000_00C1;
/// ADR X2 one instruction back (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/ADR--Form-PC-relative-address->).
const BASE_ADDRESS_ONE_BACK: u32 = 0x10FF_FFE2;
/// LDRB W3, [X1, X0] (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LDRB--register---Load-register-byte--register-->).
const LOAD_TABLE_BYTE: u32 = 0x3860_6823;
/// ADD X2, X2, X3, LSL #2 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/ADD--shifted-register---Add-optionally-shifted-register->).
const ADD_CASE_INSTRUCTIONS: u32 = 0x8B03_0842;
/// BR X2 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/BR--Branch-to-register->).
const BRANCH_TO_X2: u32 = 0xD61F_0040;
/// CBNZ X0 to itself (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/CBNZ--Compare-and-branch-on-nonzero->).
const BRANCH_TO_ITSELF_UNLESS_ZERO: u32 = 0xB500_0000;
/// The register a switch's case address is built in.
const CASE_ADDRESS: usize = 2;
/// How deep the recursion goes: far more frames than the engine's stack holds without leaving to the bottom loop.
const RECURSION_DEPTH: u64 = 1 << 16;
/// The bytes of one frame of the recursion: the pair it pushes.
const FRAME_BYTES: u64 = 16;
/// Where the recursion's stack starts below: sixteen pages past the code.
const STACK_BASE: u64 = LOWEST_ADDRESS + 16 * PAGE_SIZE;
/// The events of a slice in the loop test: a small part of its turns.
const SMALL_SLICE: u64 = 1 << 8;
/// The register that counts how often the code before the loop ran.
const BEFORE_LOOP: usize = 1;
/// How many times the count-down loop turns.
const TURNS: u64 = 1 << 20;
/// The register the code counts its additions in.
const COUNTED: usize = 0;
/// The bytes of one instruction.
const INSTRUCTION_BYTES: u64 = size_of::<u32>() as u64;
/// The pages the code is written on.
const CODE_PAGES: u64 = 4;
/// The additions each called function makes: more than every look-ahead's bound of one look but full's.
const ADDITIONS: usize = 200;
/// The calls the caller makes in a row.
const CALLS: usize = 200;
/// How deep a chain of calls goes below the first function: the functions that call, then the one that returns.
const CHAIN_DEPTH: usize = 6;
/// How long after a run starts its interrupter is used.
const INTERRUPT_AFTER: Duration = Duration::from_millis(50);
/// How long an interrupted run may take to stop before the test fails: far longer than any look takes to come.
const STOP_WITHIN: Duration = Duration::from_secs(10);

/// The look-aheads the executor translates at: each has a bound of its own, and all stop at the same looks.
const LOOK_AHEADS: [LookAhead; 3] = [LookAhead::None, LookAhead::Bounded(BOUND), LookAhead::Full];

/// Counts interrupts and answers terminate to each; any other trap fails the test.
#[derive(Default)]
struct TerminateAtInterrupt {
    interrupts: u64,
}

/// Counts interrupts and answers continue to each; any other trap fails the test.
#[derive(Default)]
struct ContinueAtInterrupt {
    interrupts: u64,
}

impl TrapHandler for ContinueAtInterrupt {
    fn handle_system_call(&mut self, request: SystemCallRequest) -> SystemCallResponse {
        panic!("a system call: {request:?}")
    }

    fn handle_memory_fault(&mut self, address: u64, access: Access) -> MemoryFaultResponse {
        panic!("a memory fault at {address:#x} on {access:?}")
    }

    fn handle_interrupt(&mut self) -> InterruptResponse {
        self.interrupts += 1;
        InterruptResponse::Continue
    }
}

impl TrapHandler for TerminateAtInterrupt {
    fn handle_system_call(&mut self, request: SystemCallRequest) -> SystemCallResponse {
        panic!("a system call: {request:?}")
    }

    fn handle_memory_fault(&mut self, address: u64, access: Access) -> MemoryFaultResponse {
        panic!("a memory fault at {address:#x} on {access:?}")
    }

    fn handle_interrupt(&mut self) -> InterruptResponse {
        self.interrupts += 1;
        InterruptResponse::Terminate
    }
}

/// Returns BL from the instruction at `from` to `to`.
fn branch_with_link(from: u64, to: u64) -> u32 {
    let instructions = to.wrapping_sub(from).cast_signed() / INSTRUCTION_BYTES.cast_signed();
    let offset = u32::try_from(instructions & i64::from(BRANCH_OFFSET_MASK)).expect("26 bits");
    BRANCH_WITH_LINK | offset
}

/// Returns ADD Xd, Xn, #0, which copies Xn into Xd.
fn copy(to: u32, from: u32) -> u32 {
    COPY | (from << SOURCE_SHIFT) | to
}

/// Returns the address of the instruction `index` instructions past the lowest address.
fn at(index: usize) -> u64 {
    LOWEST_ADDRESS + INSTRUCTION_BYTES * index as u64
}

/// A space with the code written from the lowest address on pages that allow reading and running it.
fn space_with(
    executor: &mut WasmtimeExecutor,
    code: &[u32],
) -> <WasmtimeExecutor as Executor>::GuestMemory {
    let (memory, mut table) = executor.create_guest_memory().expect("a space");
    let bytes: Vec<u8> = code.iter().flat_map(|word| word.to_le_bytes()).collect();
    let mut view = memory
        .borrow(LOWEST_ADDRESS..LOWEST_ADDRESS + bytes.len() as u64)
        .expect("addresses inside the space");
    assert_eq!(
        view.len(),
        bytes.len() as u64,
        "the bytes borrowed for the code"
    );
    view.write(&bytes);
    table
        .set_permissions(
            LOWEST_ADDRESS..LOWEST_ADDRESS + CODE_PAGES * PAGE_SIZE,
            Permissions::READ | Permissions::EXECUTE,
        )
        .expect("the code's pages");
    memory
}

/// Runs the code from the lowest address with the link register given, as the configuration says, on a thread of its
/// own, uses its interrupter after INTERRUPT_AFTER when `interrupt` says so, and returns the state it stopped in and the
/// interrupts it asked about; fails the test if it has not stopped within STOP_WITHIN.
fn run(
    code: &[u32],
    link: u64,
    config: WasmtimeTranslatorConfig,
    interrupt: bool,
) -> (Processor<()>, u64) {
    let code = code.to_vec();
    let (interrupters, interrupter) = mpsc::channel();
    let (stops, stop) = mpsc::channel();
    // A run that never looks keeps its thread forever; the test fails without waiting on it.
    std::thread::spawn(move || {
        let mut executor = WasmtimeExecutor::new(config);
        let memory = space_with(&mut executor, &code);
        let mut start = Processor {
            program_counter: LOWEST_ADDRESS,
            ..ZERO_PROCESSOR
        };
        start.general_purpose_registers[LINK] = link;
        let mut handler = TerminateAtInterrupt::default();
        let (execution, interrupter) = executor.prepare_execution(start, &memory);
        interrupters.send(interrupter).expect("the test waits");
        let ExecutionStop::Terminated(stopped) = execution.run(&mut handler) else {
            panic!("the executor waited");
        };
        let _ = stops.send((stopped, handler.interrupts));
    });
    let interrupter = interrupter.recv().expect("the run's interrupter");
    if interrupt {
        std::thread::sleep(INTERRUPT_AFTER);
        interrupter.interrupt();
    }
    stop.recv_timeout(STOP_WITHIN).unwrap_or_else(|_| {
        panic!(
            "{:?}: the run did not stop within {STOP_WITHIN:?}",
            config.look_ahead
        )
    })
}

/// Runs the code as [`run`] does at the look-ahead with a slice of `slice` events and no interrupt.
fn run_sliced(code: &[u32], link: u64, look_ahead: LookAhead, slice: u64) -> (Processor<()>, u64) {
    let slice = Some(NonZeroU64::new(slice).expect("a slice"));
    run(
        code,
        link,
        WasmtimeTranslatorConfig { look_ahead, slice },
        false,
    )
}

/// Runs the code as [`run`] does at the look-ahead with no slice, interrupted.
fn run_interrupted(code: &[u32], link: u64, look_ahead: LookAhead) -> (Processor<()>, u64) {
    let slice = None;
    run(
        code,
        link,
        WasmtimeTranslatorConfig { look_ahead, slice },
        true,
    )
}

/// One RET with the link register at its own address: every turn returns where no caller waits.
#[test]
fn a_return_to_itself_stops_for_an_interrupt() {
    for look_ahead in LOOK_AHEADS {
        let (stopped, interrupts) = run_interrupted(&[RETURN], LOWEST_ADDRESS, look_ahead);
        assert_eq!(
            (stopped.program_counter, stopped.exception, interrupts),
            (LOWEST_ADDRESS, None, 1),
            "{look_ahead:?}: where the interrupted run stopped, and the interrupts asked"
        );
    }
}

/// The RET of a slice of one event is the slice's end: the run stops before it returns again.
#[test]
fn a_return_to_itself_stops_at_the_look_after_its_slice() {
    for look_ahead in LOOK_AHEADS {
        let (stopped, interrupts) = run_sliced(&[RETURN], LOWEST_ADDRESS, look_ahead, 1);
        assert_eq!(
            (stopped.program_counter, interrupts),
            (LOWEST_ADDRESS, 1),
            "{look_ahead:?}: the first look after the one return is at the piece it returned to"
        );
    }
}

/// A caller makes CALLS calls of a function that adds ADDITIONS times and returns; the first call is the slice's one
/// event, so the run stops at the entry of the function it called, before its first addition.
#[test]
fn a_function_called_after_the_slice_runs_none_of_its_instructions() {
    let function = at(CALLS + 1);
    let mut code: Vec<u32> = (0..CALLS)
        .map(|call| branch_with_link(at(call), function))
        .collect();
    code.push(BRANCH_TO_ITSELF);
    code.extend([ADD_ONE; ADDITIONS]);
    code.push(RETURN);
    for look_ahead in LOOK_AHEADS {
        let (stopped, interrupts) = run_sliced(&code, u64::MIN, look_ahead, 1);
        assert_eq!(
            (
                stopped.program_counter,
                stopped.general_purpose_registers[COUNTED],
                stopped.general_purpose_registers[LINK],
                interrupts
            ),
            (function, 0, at(1), 1),
            "{look_ahead:?}: the pc, the additions, the return address and the interrupts"
        );
    }
}

/// A chain of calls CHAIN_DEPTH deep: each function keeps its return address, calls the next, adds ADDITIONS times
/// and returns, and the last only returns. The slice ends at that last return, so the run stops right after the call
/// it returns from, before any caller adds.
#[test]
fn callers_returned_to_after_the_slice_run_none_of_their_instructions() {
    // The first function calls the chain and then branches to itself.
    let mut code = vec![u32::MIN, BRANCH_TO_ITSELF];
    let length = ADDITIONS + 4;
    let start_of = |depth: usize| at(2 + (depth - 1) * length);
    code[0] = branch_with_link(at(0), start_of(1));
    for depth in 1..CHAIN_DEPTH {
        let kept = FIRST_KEPT + depth as u32;
        let call = start_of(depth) + INSTRUCTION_BYTES;
        code.push(copy(kept, LINK as u32));
        code.push(branch_with_link(call, start_of(depth + 1)));
        code.extend([ADD_ONE; ADDITIONS]);
        code.push(copy(LINK as u32, kept));
        code.push(RETURN);
    }
    code.push(RETURN);
    // The events: a call into each function of the chain, then the last one's return.
    let events = CHAIN_DEPTH as u64 + 1;
    let deepest_caller = start_of(CHAIN_DEPTH - 1);
    let after_its_call = deepest_caller + 2 * INSTRUCTION_BYTES;
    for look_ahead in LOOK_AHEADS {
        let (stopped, interrupts) = run_sliced(&code, u64::MIN, look_ahead, events);
        assert_eq!(
            (
                stopped.program_counter,
                stopped.general_purpose_registers[COUNTED],
                interrupts
            ),
            (after_its_call, 0, 1),
            "{look_ahead:?}: the pc, the additions and the interrupts"
        );
    }
}

/// An interrupter belongs to its own run: used once that run has ended, it does not stop the next run on the space.
#[test]
fn an_interrupter_used_after_its_run_ended_stops_no_later_run() {
    let code = [SUBTRACT_ONE, BRANCH_BACK_UNLESS_ZERO, BREAKPOINT];
    let mut executor = WasmtimeExecutor::new(WasmtimeTranslatorConfig {
        look_ahead: LookAhead::Bounded(BOUND),
        slice: None,
    });
    let memory = space_with(&mut executor, &code);
    let mut start = Processor {
        program_counter: LOWEST_ADDRESS,
        ..ZERO_PROCESSOR
    };
    start.general_purpose_registers[COUNTED] = TURNS;
    let mut first = TerminateAtInterrupt::default();
    let (execution, earlier) = executor.prepare_execution(start.clone(), &memory);
    let ExecutionStop::Terminated(_) = execution.run(&mut first) else {
        panic!("the executor waited");
    };
    let mut second = TerminateAtInterrupt::default();
    let (execution, _later) = executor.prepare_execution(start, &memory);
    earlier.interrupt();
    let ExecutionStop::Terminated(stopped) = execution.run(&mut second) else {
        panic!("the executor waited");
    };
    assert_eq!(
        (
            stopped.general_purpose_registers[COUNTED],
            stopped.exception,
            second.interrupts
        ),
        (0, Some(Exception::Breakpoint { comment: 0 }), 0),
        "the later run counts down to its breakpoint uninterrupted"
    );
}

/// A loop that does not start where its piece does, stopped at the end of every slice and carried on each time, goes on
/// at its own jump back: the code before it runs once.
#[test]
fn a_loop_carried_on_after_each_slice_goes_on_where_it_stopped() {
    let code = [
        ADD_ONE_TO_X1,
        SUBTRACT_ONE,
        BRANCH_BACK_UNLESS_ZERO,
        BREAKPOINT,
    ];
    for look_ahead in LOOK_AHEADS {
        let mut executor = WasmtimeExecutor::new(WasmtimeTranslatorConfig {
            look_ahead,
            slice: Some(NonZeroU64::new(SMALL_SLICE).expect("a slice")),
        });
        let memory = space_with(&mut executor, &code);
        let mut start = Processor {
            program_counter: LOWEST_ADDRESS,
            ..ZERO_PROCESSOR
        };
        start.general_purpose_registers[COUNTED] = TURNS;
        let mut handler = ContinueAtInterrupt::default();
        let (execution, _interrupter) = executor.prepare_execution(start, &memory);
        let ExecutionStop::Terminated(stopped) = execution.run(&mut handler) else {
            panic!("the executor waited");
        };
        assert_eq!(
            (
                stopped.general_purpose_registers[COUNTED],
                stopped.general_purpose_registers[BEFORE_LOOP],
                stopped.exception
            ),
            (0, 1, Some(Exception::Breakpoint { comment: 0 })),
            "{look_ahead:?}: the count, the runs of the code before the loop, and the end"
        );
        assert!(
            handler.interrupts >= TURNS / SMALL_SLICE - 1,
            "{look_ahead:?}: {} slices asked about",
            handler.interrupts
        );
    }
}

/// A function that calls itself RECURSION_DEPTH deep returns through every frame and ends where its first caller
/// waits, with the stack pointer back where it started.
#[test]
fn a_recursion_deeper_than_the_engine_stack_returns_through_every_frame() {
    // The first caller, then the function: push the pair, count down, call itself unless the count is zero, pop, return.
    let function = at(2);
    let call_again = at(5);
    let code = [
        branch_with_link(at(0), function),
        BREAKPOINT,
        PUSH_PAIR,
        SUBTRACT_ONE,
        SKIP_ONE_IF_ZERO,
        branch_with_link(call_again, function),
        POP_PAIR,
        RETURN,
    ];
    let mut executor = WasmtimeExecutor::new(WasmtimeTranslatorConfig {
        look_ahead: LookAhead::Bounded(BOUND),
        slice: None,
    });
    let (memory, mut table) = executor.create_guest_memory().expect("a space");
    let bytes: Vec<u8> = code.iter().flat_map(|word| word.to_le_bytes()).collect();
    let mut view = memory
        .borrow(LOWEST_ADDRESS..LOWEST_ADDRESS + bytes.len() as u64)
        .expect("addresses inside the space");
    assert_eq!(
        view.len(),
        bytes.len() as u64,
        "the bytes borrowed for the code"
    );
    view.write(&bytes);
    table
        .set_permissions(
            LOWEST_ADDRESS..LOWEST_ADDRESS + PAGE_SIZE,
            Permissions::READ | Permissions::EXECUTE,
        )
        .expect("the code's page");
    let stack_top = STACK_BASE + RECURSION_DEPTH * FRAME_BYTES + PAGE_SIZE;
    table
        .set_permissions(
            STACK_BASE..stack_top,
            Permissions::READ | Permissions::WRITE,
        )
        .expect("the stack's pages");
    let mut start = Processor {
        program_counter: LOWEST_ADDRESS,
        stack_pointer: stack_top,
        ..ZERO_PROCESSOR
    };
    start.general_purpose_registers[COUNTED] = RECURSION_DEPTH;
    let mut handler = TerminateAtInterrupt::default();
    let (execution, _interrupter) = executor.prepare_execution(start, &memory);
    let ExecutionStop::Terminated(stopped) = execution.run(&mut handler) else {
        panic!("the executor waited");
    };
    assert_eq!(
        (
            stopped.program_counter,
            stopped.stack_pointer,
            stopped.general_purpose_registers[COUNTED],
            stopped.exception
        ),
        (
            at(1),
            stack_top,
            0,
            Some(Exception::Breakpoint { comment: 0 })
        ),
        "the pc, the stack pointer, the count and the end"
    );
}

/// A switch of one case whose case is the start of the jump's own block: `cmp x0, #0; b.hi; adr x1, table;
/// adr x2, case; ldrb w3, [x1, x0]; add x2, x2, x3, lsl #2; br x2` with x0 zero and the table's one entry zero, so
/// every turn jumps back through the table to the `adr x2`. The `br` is the slice's one event and its jump back
/// looks, so the run stops with pc at the case; interrupted, it stops too.
#[test]
fn a_switch_that_jumps_back_into_its_own_block_stops_at_its_look() {
    let case = at(2);
    let code = [
        COMPARE_WITH_ZERO,
        SKIP_SIX_IF_HIGHER,
        TABLE_ADDRESS_SIX_ON,
        BASE_ADDRESS_ONE_BACK,
        LOAD_TABLE_BYTE,
        ADD_CASE_INSTRUCTIONS,
        BRANCH_TO_X2,
        BREAKPOINT,
        // The table: one byte, zero, in a word of its own.
        u32::MIN,
    ];
    for look_ahead in LOOK_AHEADS {
        let (stopped, interrupts) = run_sliced(&code, u64::MIN, look_ahead, 1);
        assert_eq!(
            (
                stopped.program_counter,
                stopped.general_purpose_registers[CASE_ADDRESS],
                stopped.exception,
                interrupts
            ),
            (case, case, None, 1),
            "{look_ahead:?}: where the sliced run stopped, the case address, the end and the interrupts asked"
        );
        let (stopped, interrupts) = run_interrupted(&code, u64::MIN, look_ahead);
        assert_eq!(
            (stopped.exception, interrupts),
            (None, 1),
            "{look_ahead:?}: the end of the interrupted run and the interrupts asked"
        );
    }
}

/// A `cbnz x0, .` not taken, which is an event of the progress count taken or not, then three bounds of additions
/// and a breakpoint. With a slice of that one event the run stops at the first look after it: at the next
/// instruction's entry with no look-ahead, at the next stretch's entry with a bounded one (a stretch is BOUND
/// instructions from its start, so after BOUND - 1 additions), and with full look-ahead not before the breakpoint.
#[test]
fn a_bounded_stretch_runs_at_most_its_bound_of_instructions() {
    let bound = BOUND as usize;
    let additions = 3 * bound;
    let mut code = vec![BRANCH_TO_ITSELF_UNLESS_ZERO];
    code.extend(vec![ADD_ONE; additions]);
    code.push(BREAKPOINT);
    for (look_ahead, expected) in [
        (LookAhead::None, (at(1), 0, None, 1)),
        (
            LookAhead::Bounded(BOUND),
            (at(bound), bound as u64 - 1, None, 1),
        ),
        (
            LookAhead::Full,
            (
                at(additions + 1),
                additions as u64,
                Some(Exception::Breakpoint { comment: 0 }),
                0,
            ),
        ),
    ] {
        let (stopped, interrupts) = run_sliced(&code, u64::MIN, look_ahead, 1);
        assert_eq!(
            (
                stopped.program_counter,
                stopped.general_purpose_registers[COUNTED],
                stopped.exception,
                interrupts
            ),
            expected,
            "{look_ahead:?}: the pc, the additions, the end and the interrupts"
        );
    }
}
