use vstd::prelude::*;

verus! {

/// A schema that defines a way to pass inputs into a function and to allow that function to return outputs, through registers.
pub trait CallingConvention<ProcessorState> {
    const INPUT_REGISTER_COUNT: usize;

    const OUTPUT_REGISTER_COUNT: usize;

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

    /// Establishes that the input registers are independent: for any 64-bit value given for each, a processor state has them all.
    proof fn lemma_input_registers_are_independent(values: Seq<u64>)
        requires
            values.len() == Self::INPUT_REGISTER_COUNT,
        ensures
            exists|processor: ProcessorState|
                #![trigger Self::input_register_value(processor, 0)]
                forall|index: nat|
                    index < values.len() ==> #[trigger] Self::input_register_value(processor, index)
                        == Some(values[index as int]),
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
