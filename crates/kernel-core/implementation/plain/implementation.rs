#![no_std]

use core::convert::Infallible;
use core::marker::PhantomData;

use vstd::prelude::*;
use wcontainers_kernel_core::{KernelCore, Task};
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_volatile_bytes::VolatileBytes;

verus! {

// VERUS: a type invariant needs the bounds of its datatype, so the struct carries the bounds of its impls.
#[verifier::reject_recursive_types(MemoryCapabilities)]
pub struct PlainKernelCore<
    MemoryView: VolatileBytes,
    MemoryCapabilities: MemoryCapabilityTable<MemoryView>,
    CreateEmptyTable: Fn() -> MemoryCapabilities,
> {
    create_empty_table: CreateEmptyTable,
    type_parameters: PhantomData<(MemoryView, MemoryCapabilities)>,
}

impl<
    MemoryView: VolatileBytes,
    MemoryCapabilities: MemoryCapabilityTable<MemoryView>,
    CreateEmptyTable: Fn() -> MemoryCapabilities,
> PlainKernelCore<MemoryView, MemoryCapabilities, CreateEmptyTable> {
    #[verifier::type_invariant]
    spec fn creates_empty_tables(self) -> bool {
        &&& self.create_empty_table.requires(())
        &&& forall|table: MemoryCapabilities| #[trigger]
            self.create_empty_table.ensures((), table)
                ==> wcontainers_kernel_core::holds_no_memory::<MemoryView, MemoryCapabilities>(
                table,
            )
    }

    pub fn new(create_empty_table: CreateEmptyTable) -> (core: Self)
        requires
            create_empty_table.requires(()),
            forall|table: MemoryCapabilities| #[trigger]
                create_empty_table.ensures((), table)
                    ==> wcontainers_kernel_core::holds_no_memory::<MemoryView, MemoryCapabilities>(
                    table,
                ),
    {
        PlainKernelCore { create_empty_table, type_parameters: PhantomData }
    }
}

impl<
    MemoryView: VolatileBytes + 'static,
    MemoryCapabilities: MemoryCapabilityTable<MemoryView> + 'static,
    CreateEmptyTable: Fn() -> MemoryCapabilities + 'static,
> KernelCore<MemoryView> for PlainKernelCore<MemoryView, MemoryCapabilities, CreateEmptyTable> {
    type MemoryCapabilities = MemoryCapabilities;

    type CreateTaskError = Infallible;

    fn create_task<ProcessorState>(&mut self) -> Result<
        Task<MemoryCapabilities, ProcessorState>,
        Infallible,
    > {
        proof {
            use_type_invariant(&*self);
        }
        let memory_capabilities = (self.create_empty_table)();
        Ok(Task { memory_capabilities, saved_processor_state: None })
    }
}

} // verus!
