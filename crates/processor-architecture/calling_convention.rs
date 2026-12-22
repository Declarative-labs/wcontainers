use vstd::prelude::*;

verus! {

/// A schema that defines a way to pass inputs into a function and to allow that function to return outputs, through registers.
///
/// We define "register" as whatever the fastest unit of storage the processor has access to.
pub trait CallingConvention<ProcessorState> {
    /// Whether the processor is in a state that is ready for a call.
    ///
    /// If this condition holds, the input registers are set, and the call target function is jumped to, nothing in the
    /// processor's own state stops the call from completing correctly.
    /// Calls should not be made if this condition is false.
    spec fn is_ready_for_entry(processor: ProcessorState) -> bool;

    const INPUT_REGISTER_COUNT: usize;

    const OUTPUT_REGISTER_COUNT: usize;

    /// The value in the return location register, which the call jumps back to once it is complete and has filled every output register.
    spec fn return_location_register_value(processor: ProcessorState) -> u64;

    /// The value in the input register of the index, or none if this CallingConvention does not support said index.
    spec fn input_register_value(processor: ProcessorState, index: nat) -> Option<u64>;

    broadcast proof fn lemma_has_count_of_input_registers(processor: ProcessorState, index: nat)
        ensures
            index < Self::INPUT_REGISTER_COUNT ==> #[trigger] Self::input_register_value(
                processor,
                index,
            ) is Some,
            index >= Self::INPUT_REGISTER_COUNT ==> Self::input_register_value(
                processor,
                index,
            ) is None,
    ;

    /// The value in the output register of the index, or none if this CallingConvention does not support said index.
    spec fn output_register_value(processor: ProcessorState, index: nat) -> Option<u64>;

    broadcast proof fn lemma_has_count_of_output_registers(processor: ProcessorState, index: nat)
        ensures
            index < Self::OUTPUT_REGISTER_COUNT ==> #[trigger] Self::output_register_value(
                processor,
                index,
            ) is Some,
            index >= Self::OUTPUT_REGISTER_COUNT ==> Self::output_register_value(
                processor,
                index,
            ) is None,
    ;
}

pub broadcast group group_calling_convention {
    CallingConvention::lemma_has_count_of_input_registers,
    CallingConvention::lemma_has_count_of_output_registers,
}

} // verus!
