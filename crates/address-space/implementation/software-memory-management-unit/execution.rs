//! A software executor that runs one store instruction on a core, and an interrupt flag that is never raised.
//! A run sets nothing on the core: the kernel sets the task's memory capabilities first, and the run's requires carry them in.
use vstd::prelude::*;
use wcontainers_address_space::*;
use wcontainers_guest_executor::{Execution, Stop};
use wcontainers_interrupter::InterruptFlag;
use wcontainers_logical_core::*;
use wcontainers_memory_capability_table::*;
use wcontainers_memory_shard::Access;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

verus! {

/// An interrupt flag for runs that nothing interrupts.
pub struct NeverInterrupted;

impl InterruptFlag for NeverInterrupted {
    type InterruptReceipt = ();

    open spec fn was_interrupted(&self, interrupt_receipt: ()) -> bool {
        false
    }

    fn read(&self) -> (interrupt_receipt: Option<()>) {
        None
    }
}

/// Two guest stores of one byte at an address; the second hits the copy the first one made.
pub struct TwoStores {
    pub address: u64,
    pub byte: u8,
    pub flag: NeverInterrupted,
}

impl<V: VolatileBytes> Execution<(), (), (), V, NeverInterrupted> for TwoStores {
    open spec fn processor_state(self) -> () {
        ()
    }

    open spec fn interrupt_flag(self) -> NeverInterrupted {
        self.flag
    }

    fn run<
        MemoryCapabilities: MemoryCapabilityTable<V>,
        ProcessorCore: LogicalCore<V, MemoryCapabilities>,
    >(self, core: &mut ProcessorCore, memory_capabilities: &MemoryCapabilities) -> (stopped: Result<
        (Stop<(), ()>, ()),
        (),
    >) {
        match core.borrow_for_write(self.address, 1) {
            Ok(mut bytes) => {
                let _written = bytes.write_array_at::<1>(0, [self.byte]);
            },
            Err(_) => {
                return Ok((Stop::MemoryFault { address: self.address, access: Access::Write }, ()));
            },
        }
        match core.borrow_for_write(self.address, 1) {
            Ok(mut bytes) => {
                let _written = bytes.write_array_at::<1>(0, [self.byte]);
                Ok((Stop::SystemCall, ()))
            },
            Err(_) => Ok((Stop::MemoryFault { address: self.address, access: Access::Write }, ())),
        }
    }
}

} // verus!
