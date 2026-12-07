//! What translated code knows of the stack pointer between instructions holds only while it is true: an access
//! through a stack pointer that is not a multiple of 16 faults for alignment, as Linux sets the check for EL0
//! (<https://developer.arm.com/documentation/ddi0601/latest/AArch64-Registers/SCTLR-EL1--System-Control-Register--EL1-#:~:text=SA0%2C%20bit%20%5B4%5D>),
//! a stack pointer set from a register is not known to be aligned, and a frame checked before the stack pointer was
//! set to something else covers no access after it.

use wcontainers_abi::{Access, LOWEST_ADDRESS, PAGE_SIZE, Permissions, SystemCallRequest};
use wcontainers_executor::memory_space::{MemorySpace, PageTable};
use wcontainers_executor::{
    Execution, ExecutionStop, Executor, InterruptResponse, MemoryFaultResponse, SystemCallResponse,
    TrapHandler,
};
use wcontainers_executor_wasmtime::{WasmtimeExecutor, WasmtimeTranslatorConfig};
use wcontainers_processor_architecture_arm64::{Exception, Processor, ZERO_PROCESSOR};
use wcontainers_translator::{BOUND, LookAhead};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

/// SUB SP, SP, #16 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/SUB--immediate---Subtract-immediate-value->).
const STACK_DOWN_16: u32 = 0xD100_43FF;
/// SUB SP, SP, #8.
const STACK_DOWN_8: u32 = 0xD100_23FF;
/// STR X0, [SP] (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/STR--immediate---Store-register--immediate-->).
const STORE_X0_AT_SP: u32 = 0xF900_03E0;
/// STR X1, [SP].
const STORE_X1_AT_SP: u32 = 0xF900_03E1;
/// LDR X1, [X0] (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/LDR--immediate---Load-register--immediate-->).
const LOAD_X1_AT_X0: u32 = 0xF940_0001;
/// MOV SP, X9, which is ADD SP, X9, #0 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/MOV--to-from-SP---Move-register-value-to-or-from-SP--an-alias-of-ADD--immediate-->).
const STACK_FROM_X9: u32 = 0x9100_013F;
/// CBNZ X2 three instructions on (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/CBNZ--Compare-and-branch-on-nonzero->).
const SKIP_THREE_UNLESS_X2_ZERO: u32 = 0xB500_0062;
/// BRK #0 (<https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/BRK--Breakpoint-instruction->).
const BREAKPOINT: u32 = 0xD420_0000;

/// The register MOV SP takes its value from.
const X9: usize = 9;
/// The bytes of one instruction.
const INSTRUCTION_BYTES: u64 = size_of::<u32>() as u64;
/// The pages the code is written on.
const CODE_PAGES: u64 = 1;
/// The stack's pages, past the code, reading and writing allowed.
const STACK_BASE: u64 = LOWEST_ADDRESS + 4 * PAGE_SIZE;
const STACK_PAGES: u64 = 4;
/// The top of the stack: a multiple of 16.
const STACK_TOP: u64 = STACK_BASE + STACK_PAGES * PAGE_SIZE;
/// A page past the stack that allows nothing.
const FORBIDDEN: u64 = STACK_TOP + PAGE_SIZE;
/// What makes a stack pointer that is not a multiple of 16.
const OFF_ALIGNMENT: u64 = 8;

/// The look-aheads the executor translates at.
const LOOK_AHEADS: [LookAhead; 3] = [LookAhead::None, LookAhead::Bounded(BOUND), LookAhead::Full];

/// Keeps the memory fault and terminates there; terminates at a system call; carries on at an interrupt.
#[derive(Default)]
struct KeepFault {
    fault: Option<(u64, Access)>,
}

impl TrapHandler for KeepFault {
    fn handle_system_call(&mut self, _: SystemCallRequest) -> SystemCallResponse {
        SystemCallResponse::Terminate
    }

    fn handle_memory_fault(&mut self, address: u64, access: Access) -> MemoryFaultResponse {
        self.fault = Some((address, access));
        MemoryFaultResponse::Terminate
    }

    fn handle_interrupt(&mut self) -> InterruptResponse {
        InterruptResponse::Continue
    }
}

/// Returns the address of the instruction `index` instructions past the lowest address.
fn at(index: usize) -> u64 {
    LOWEST_ADDRESS + INSTRUCTION_BYTES * index as u64
}

/// Runs the code from the lowest address, with its page readable and runnable and the stack's pages readable and
/// writable, from the state given, and returns where it stopped, its exception and the memory fault it raised.
fn run(
    code: &[u32],
    look_ahead: LookAhead,
    start: Processor<()>,
) -> (u64, Option<Exception>, Option<(u64, Access)>) {
    let mut executor = WasmtimeExecutor::new(WasmtimeTranslatorConfig {
        look_ahead,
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
            LOWEST_ADDRESS..LOWEST_ADDRESS + CODE_PAGES * PAGE_SIZE,
            Permissions::READ | Permissions::EXECUTE,
        )
        .expect("the code's page");
    table
        .set_permissions(
            STACK_BASE..STACK_TOP,
            Permissions::READ | Permissions::WRITE,
        )
        .expect("the stack's pages");
    let mut handler = KeepFault::default();
    let (execution, _interrupter) = executor.prepare_execution(start, &memory);
    let ExecutionStop::Terminated(stopped) = execution.run(&mut handler) else {
        panic!("the executor waited");
    };
    (stopped.program_counter, stopped.exception, handler.fault)
}

/// The state at the lowest address with the stack pointer given.
fn starting(stack_pointer: u64) -> Processor<()> {
    Processor {
        program_counter: LOWEST_ADDRESS,
        stack_pointer,
        ..ZERO_PROCESSOR
    }
}

/// With the stack pointer 8 past a multiple of 16 from the start, a store through it faults for alignment, after
/// a move by 16 or after a load through another register alike.
#[test]
fn an_access_through_a_stack_pointer_off_its_alignment_faults() {
    let misaligned = starting(STACK_TOP - OFF_ALIGNMENT);
    let mut loading = misaligned.clone();
    loading.general_purpose_registers[0] = LOWEST_ADDRESS;
    let cases: [(&str, &[u32], Processor<()>); 2] = [
        (
            "after a move by 16",
            &[STACK_DOWN_16, STORE_X0_AT_SP, BREAKPOINT],
            misaligned,
        ),
        (
            "after a load through another register",
            &[LOAD_X1_AT_X0, STORE_X0_AT_SP, BREAKPOINT],
            loading,
        ),
    ];
    for look_ahead in LOOK_AHEADS {
        for (case, code, start) in &cases {
            assert_eq!(
                run(code, look_ahead, start.clone()),
                (at(1), Some(Exception::StackPointerAlignmentFault), None),
                "{look_ahead:?}, {case}: the pc, the exception and the memory fault"
            );
        }
    }
}

/// A store through an aligned stack pointer shows it aligned; a move by 8 after it leaves it off its alignment,
/// so the next store through it faults.
#[test]
fn a_move_by_8_after_an_aligned_access_leaves_the_stack_pointer_off_its_alignment() {
    let code = [
        STACK_DOWN_16,
        STORE_X0_AT_SP,
        STACK_DOWN_8,
        STORE_X1_AT_SP,
        BREAKPOINT,
    ];
    for look_ahead in LOOK_AHEADS {
        assert_eq!(
            run(&code, look_ahead, starting(STACK_TOP)),
            (at(3), Some(Exception::StackPointerAlignmentFault), None),
            "{look_ahead:?}: the pc, the exception and the memory fault"
        );
    }
}

/// A store through an aligned stack pointer shows it aligned; setting it from X9 to 8 past a multiple of 16 leaves
/// nothing known of it, so the next store through it faults for alignment.
#[test]
fn a_stack_pointer_set_from_a_register_off_its_alignment_faults_at_the_next_access() {
    let code = [
        STACK_DOWN_16,
        STORE_X0_AT_SP,
        STACK_FROM_X9,
        STORE_X1_AT_SP,
        BREAKPOINT,
    ];
    let mut start = starting(STACK_TOP);
    start.general_purpose_registers[X9] = STACK_TOP - PAGE_SIZE - OFF_ALIGNMENT;
    for look_ahead in LOOK_AHEADS {
        assert_eq!(
            run(&code, look_ahead, start.clone()),
            (at(3), Some(Exception::StackPointerAlignmentFault), None),
            "{look_ahead:?}: the pc, the exception and the memory fault"
        );
    }
}

/// A frame is opened and checked, then the stack pointer is set from X9 to a page that allows nothing: the store
/// through it faults at that address.
#[test]
fn a_frame_checked_before_the_stack_pointer_was_set_covers_no_access_after() {
    let code = [
        STACK_DOWN_16,
        STORE_X0_AT_SP,
        STACK_FROM_X9,
        STORE_X1_AT_SP,
        BREAKPOINT,
    ];
    let mut start = starting(STACK_TOP);
    start.general_purpose_registers[X9] = FORBIDDEN;
    for look_ahead in LOOK_AHEADS {
        let (pc, _, fault) = run(&code, look_ahead, start.clone());
        assert_eq!(
            (pc, fault),
            (at(3), Some((FORBIDDEN, Access::Write))),
            "{look_ahead:?}: the pc and the memory fault"
        );
    }
}

/// A store through an aligned stack pointer shows it aligned; on one of two ways to the next store the stack pointer is
/// set from X9 to 8 past a multiple of 16 and moved by 16, so where the ways meet nothing is known of its alignment and
/// that store faults for alignment when the way that set it was taken (X2 is 0).
#[test]
fn ways_that_meet_after_a_stack_pointer_set_off_its_alignment_fault_at_the_next_access() {
    let code = [
        STACK_DOWN_16,
        STORE_X0_AT_SP,
        SKIP_THREE_UNLESS_X2_ZERO,
        STACK_FROM_X9,
        STACK_DOWN_16,
        STORE_X1_AT_SP,
        BREAKPOINT,
    ];
    let mut start = starting(STACK_TOP);
    start.general_purpose_registers[X9] = STACK_TOP - PAGE_SIZE - OFF_ALIGNMENT;
    for look_ahead in LOOK_AHEADS {
        assert_eq!(
            run(&code, look_ahead, start.clone()),
            (at(5), Some(Exception::StackPointerAlignmentFault), None),
            "{look_ahead:?}: the pc, the exception and the memory fault"
        );
    }
}
