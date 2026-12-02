//! The behavior source suite's case with a stated reference on this host's chip, which needs ARM64 Linux with KVM.
//!
//! Its other cases compare the source with itself (execute with execute in place, one run with another, and the
//! behavior measured from the source with the source), so they are not run here; the unit tests state each value.

#![cfg(all(target_arch = "aarch64", target_os = "linux"))]

use wcontainers_abi::PAGE_SIZE;
use wcontainers_behavior_source_kvm_single_step::KvmSingleStepMachine;
use wcontainers_distinguishing_state_generator_arm64::CriticalValueCut;
use wcontainers_processor_architecture::{ExecutionState, MemoryDelta, ProcessorArchitecture};
use wcontainers_processor_architecture_arm64::{
    Arm64, DataAccess, ExclusiveMonitor, InstructionFetch, PagePermission, Processor, User,
    ZERO_PROCESSOR,
};

fn chip() -> KvmSingleStepMachine {
    match KvmSingleStepMachine::new() {
        Ok(chip) => chip,
        Err(error) => panic!("this host makes no single step machine: {error:?}"),
    }
}

/// States the chip cannot run: a permission that starts inside a page, more mapped pages than the guest has, and an
/// exclusive monitor that holds an address.
fn to_unexecutable() -> Vec<ExecutionState<'static, Arm64<User>>> {
    let read_write = PagePermission::Mapped {
        data_access: DataAccess::ReadWrite,
        instruction_fetch: InstructionFetch::Forbidden,
    };
    [
        PAGE_SIZE + 1..2 * PAGE_SIZE,
        0..Arm64::<User>::ADDRESSABLE.end,
    ]
    .into_iter()
    .map(|addresses| ExecutionState {
        processor: ZERO_PROCESSOR,
        memory_mutations: vec![MemoryDelta::PermissionAssignment {
            addresses,
            permission: read_write,
        }],
    })
    .chain([ExecutionState {
        processor: Processor {
            exclusive_monitor: ExclusiveMonitor::Exclusive { address: PAGE_SIZE },
            ..ZERO_PROCESSOR
        },
        memory_mutations: Vec::new(),
    }])
    .collect()
}

/// Each state the list names is refused, and the states after it run as on a source that met no error.
#[test]
fn next_state_after_an_error_executes_as_on_a_fresh_source() {
    wcontainers_behavior_source_conformance::next_state_after_an_error_executes_as_on_a_fresh_source(
        chip(),
        chip(),
        CriticalValueCut::default(),
        to_unexecutable(),
    );
}
