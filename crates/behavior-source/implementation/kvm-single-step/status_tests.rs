//! The saved program status the handler gives EL0 and reads back, against SPSR_EL1's bits as Arm documents them: N, Z,
//! C and V at 31 to 28, TCO at 25, DIT at 24, SS at 21, SSBS at 12, A at 8, I at 7, F at 6, and M[3:0] 0 for EL0t.

use wcontainers_processor_architecture_arm64::{ConditionFlags, Nzcv, ZERO_PROCESSOR};

use crate::{to_processor, to_registers};

const NZCV: u64 = 0xF << 28;
const TCO: u64 = 1 << 25;
const DIT: u64 = 1 << 24;
const SS: u64 = 1 << 21;
const SSBS: u64 = 1 << 12;
const A: u64 = 1 << 8;
const I: u64 = 1 << 7;
const F: u64 = 1 << 6;

/// EL0 runs at EL0t with one step pending and SError, IRQ and FIQ masked, with the processor's flags and its PSTATE
/// controls and no other bit, whatever else the controls hold.
#[test]
fn el0_runs_stepping_and_masked_with_its_flags_and_controls_alone() {
    let mut processor = ZERO_PROCESSOR;
    assert_eq!(
        to_registers(&processor).saved_program_status,
        SS | A | I | F
    );
    processor.condition_flags = Nzcv::from(ConditionFlags::all());
    processor.process_state_controls = u64::MAX;
    assert_eq!(
        to_registers(&processor).saved_program_status,
        NZCV | TCO | DIT | SSBS | SS | A | I | F
    );
}

/// What the handler reads back gives the processor the flags and the PSTATE controls of the status, and no other bit.
#[test]
fn the_status_read_back_gives_the_flags_and_controls_alone() {
    let mut registers = to_registers(&ZERO_PROCESSOR);
    registers.saved_program_status = u64::MAX;
    let processor = to_processor(&registers, 0x1000, false);
    assert_eq!(processor.condition_flags, Nzcv::from(ConditionFlags::all()));
    assert_eq!(processor.process_state_controls, TCO | DIT | SSBS);
    registers.saved_program_status = !(NZCV | TCO | DIT | SSBS);
    let processor = to_processor(&registers, 0x1000, false);
    assert_eq!(processor.condition_flags, ZERO_PROCESSOR.condition_flags);
    assert_eq!(processor.process_state_controls, 0);
}
