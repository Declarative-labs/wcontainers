#![no_std]

use core::num::NonZeroU64;
use vstd::prelude::*;
use wcontainers_precise_instruction_set::PreciseInstructionSet;
use wcontainers_processor_architecture::ProcessorArchitecture;
use wcontainers_volatile_bytes::VolatileBytes;

verus! {

/// The thing responsible for translating guest instructions into host code.
pub trait GuestCodeTranslator<
    GuestArchitecture: ProcessorArchitecture,
    HostArchitecture: ProcessorArchitecture,
> {
    spec fn supported_guest_instructions(&self) -> Seq<GuestArchitecture::PreciseInstruction>;

    /// The minimum set of precise instructions that a host must support for this translator to emulate every supported guest instruction.
    spec fn required_host_instructions(&self) -> Seq<HostArchitecture::PreciseInstruction>;

    // VERUS: stepping a standard iterator cannot say `no_unwind`, so the supported instructions are a slice and not an iterator.
    fn list_supported_guest_instructions(&self) -> (supported:
        &[GuestArchitecture::PreciseInstruction])
        ensures
            supported@ == self.supported_guest_instructions(),
        no_unwind
    ;

    // VERUS: stepping a standard iterator cannot say `no_unwind`, so the required instructions are a slice and not an iterator.
    fn list_required_host_instructions(&self) -> (required: &[HostArchitecture::PreciseInstruction])
        ensures
            required@ == self.required_host_instructions(),
        no_unwind
    ;

    /// The most bytes of host code that one guest instruction translates into.
    spec fn longest_instruction_host_code(&self) -> usize;

    fn read_longest_instruction_host_code(&self) -> (longest: usize)
        ensures
            longest == self.longest_instruction_host_code(),
        no_unwind
    ;

    /// Translates whole guest instructions from the starting point on, and returns the bytes written and the next starting point, if code is left.
    fn translate<
        GuestSet: PreciseInstructionSet<GuestArchitecture>,
        HostSet: PreciseInstructionSet<HostArchitecture>,
        GuestCode: VolatileBytes,
    >(
        &self,
        guest_precise_instruction_set: &GuestSet,
        host_precise_instruction_set: &HostSet,
        guest_code: &GuestCode,
        guest_code_address: u64,
        starting_point_address: u64,
        limit: TranslationLimit,
        host_code: &mut [u8],
    ) -> (translated: (usize, Option<u64>))
        requires
            forall|instruction: GuestArchitecture::Instruction|
                self.supported_guest_instructions().contains(
                    #[trigger] guest_precise_instruction_set.pinned_behavior(instruction),
                ),
            forall|index: int|
                0 <= index < self.required_host_instructions().len() ==> exists|
                    instruction: HostArchitecture::Instruction,
                | #[trigger]
                    host_precise_instruction_set.pinned_behavior(instruction)
                        == #[trigger] self.required_host_instructions()[index],
            old(host_code)@.len() >= self.longest_instruction_host_code(),
            guest_code_address <= starting_point_address < guest_code_address
                + guest_code.spec_view_target().length,
        ensures
            final(host_code)@.len() == old(host_code)@.len(),
            translated.0 <= final(host_code)@.len(),
            translated.1 matches Some(next) ==> guest_code_address <= next < guest_code_address
                + guest_code.spec_view_target().length,
        no_unwind
    ;
}

/// The limit on what one call of `translate` translates.
#[derive(Clone, Copy)]
pub enum TranslationLimit {
    /// No limit other than the size of the host code buffer.
    Unlimited,
    /// At most this many guest instructions.
    Instructions(NonZeroU64),
}

} // verus!
