#![no_std]

use core::num::NonZeroU64;
use vstd::prelude::*;
use wcontainers_precise_instruction_set::PreciseInstructionSet;
use wcontainers_processor_architecture::{
    InstructionBehavior, MemoryDelta, ProcessorArchitecture, ProcessorState, RelativeMachineState,
};
use wcontainers_translation_records::TranslationRecords;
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

    /// The host addresses that translated code may write, which are where this translator keeps guest state and its own scratch data.
    spec fn writable_host_memory(&self) -> Set<u64>;

    /// Whether the host machine state holds the guest machine state, as this translator lays guest state out on the host.
    spec fn holds_guest_state(
        &self,
        host: RelativeMachineState<HostArchitecture>,
        guest: RelativeMachineState<GuestArchitecture>,
    ) -> bool;

    /// Establishes that every guest machine state can be held by a host machine state at any program counter.
    proof fn lemma_guest_state_can_be_held(
        &self,
        guest: RelativeMachineState<GuestArchitecture>,
        host_code_address: u64,
    )
        ensures
            exists|host: RelativeMachineState<HostArchitecture>| #[trigger]
                self.holds_guest_state(host, guest) && HostArchitecture::next_instruction_address(
                    host.processor,
                ) == host_code_address,
    ;

    /// Establishes that a host machine state holds at most one guest machine state.
    proof fn lemma_held_guest_state_is_unique(
        &self,
        host: RelativeMachineState<HostArchitecture>,
        first: RelativeMachineState<GuestArchitecture>,
        second: RelativeMachineState<GuestArchitecture>,
    )
        requires
            self.holds_guest_state(host, first),
            self.holds_guest_state(host, second),
        ensures
            first == second,
    ;

    /// Translates whole guest instructions from the starting point on, and returns the bytes written and the next starting point, if code is left.
    fn translate(
        &self,
        guest_precise_instruction_set: &impl PreciseInstructionSet<GuestArchitecture>,
        host_precise_instruction_set: &impl PreciseInstructionSet<HostArchitecture>,
        guest_code: &impl VolatileBytes,
        guest_code_address: u64,
        starting_point_address: u64,
        limit: TranslationLimit,
        host_code: &mut [u8],
        host_code_address: u64,
        translation_records: &impl TranslationRecords,
        exit_handler_address: u64,
    ) -> (translated: (
        usize,
        Option<u64>,
    )) where
    // VERUS: no trait that refers back to itself, so the `InstructionBehavior` bounds are stated here.

        GuestArchitecture::PreciseInstruction: InstructionBehavior<GuestArchitecture>,
        HostArchitecture::PreciseInstruction: InstructionBehavior<HostArchitecture>,

        requires
            forall|instruction: GuestArchitecture::Instruction|
                self.supported_guest_instructions().contains(
                    #[trigger] guest_precise_instruction_set.pinned_behavior(instruction),
                ),
            forall|index: int|
                0 <= index < self.required_host_instructions().len()
                    ==> host_precise_instruction_set.pinned_behavior(
                    (#[trigger] self.required_host_instructions()[index]).instruction(),
                ) == self.required_host_instructions()[index],
            old(host_code)@.len() >= self.longest_instruction_host_code(),
            guest_code_address <= starting_point_address < guest_code_address
                + guest_code.spec_view_target().length,
            is_within_addressable::<GuestArchitecture>(
                guest_code_address,
                guest_code.spec_view_target().length as nat,
            ),
            is_within_addressable::<HostArchitecture>(host_code_address, old(host_code)@.len()),
            ({
                let layout = |
                    host: RelativeMachineState<HostArchitecture>,
                    guest: RelativeMachineState<GuestArchitecture>,
                |
                    self.holds_guest_state(host, guest);
                forall|guest_address: u64| #[trigger]
                    translation_records.records().contains_key(guest_address) ==> exists|
                        guest_bytes: Seq<u8>,
                        host_bytes: Seq<u8>,
                        earlier_limit: TranslationLimit,
                        earlier_records: Map<u64, u64>,
                    |
                        {
                            &&& earlier_records.submap_of(translation_records.records())
                            &&& #[trigger] is_translation(
                                layout,
                                self.writable_host_memory(),
                                *guest_precise_instruction_set,
                                *host_precise_instruction_set,
                                Translation {
                                    guest_address,
                                    guest_bytes,
                                    host_address: translation_records.records().index(
                                        guest_address,
                                    ),
                                    host_bytes,
                                },
                                earlier_limit,
                                earlier_records,
                                exit_handler_address,
                            )
                        }
            }),
        ensures
            final(host_code)@.len() == old(host_code)@.len(),
            translated.0 <= final(host_code)@.len(),
            translated.1 matches Some(next) ==> starting_point_address < next < guest_code_address
                + guest_code.spec_view_target().length,
            exists|guest_bytes: Seq<u8>|
                {
                    &&& #[trigger] wcontainers_volatile_bytes::ever_holds(
                        guest_code.spec_view_target(),
                        (starting_point_address - guest_code_address) as u64,
                        guest_bytes,
                    )
                    &&& guest_bytes.len() == translated_guest_length(
                        guest_code_address,
                        guest_code.spec_view_target().length,
                        starting_point_address,
                        translated.1,
                    )
                    &&& is_translation(
                        |
                            host: RelativeMachineState<HostArchitecture>,
                            guest: RelativeMachineState<GuestArchitecture>,
                        |
                            self.holds_guest_state(host, guest),
                        self.writable_host_memory(),
                        *guest_precise_instruction_set,
                        *host_precise_instruction_set,
                        Translation {
                            guest_address: starting_point_address,
                            guest_bytes,
                            host_address: host_code_address,
                            host_bytes: final(host_code)@.take(translated.0 as int),
                        },
                        limit,
                        translation_records.records(),
                        exit_handler_address,
                    )
                },
        no_unwind
    ;
}

/// A piece of guest code and the host code it was translated into, each with the address it sits at.
pub ghost struct Translation {
    pub guest_address: u64,
    pub guest_bytes: Seq<u8>,
    pub host_address: u64,
    pub host_bytes: Seq<u8>,
}

/// Whether a host that holds a guest state and runs the host code leaves it holding the guest state after one or more instructions of the guest code.
// VERUS: no clause of a trait may call a function bounded by that trait, so the translator's layout comes in as a function.
pub open spec fn is_translation<
    GuestArchitecture: ProcessorArchitecture,
    HostArchitecture: ProcessorArchitecture,
>(
    holds_guest_state: spec_fn(
        RelativeMachineState<HostArchitecture>,
        RelativeMachineState<GuestArchitecture>,
    ) -> bool,
    writable_host_memory: Set<u64>,
    guest_precise_instruction_set: impl PreciseInstructionSet<GuestArchitecture>,
    host_precise_instruction_set: impl PreciseInstructionSet<HostArchitecture>,
    translation: Translation,
    limit: TranslationLimit,
    translation_records: Map<u64, u64>,
    exit_handler_address: u64,
) -> bool where
    GuestArchitecture::PreciseInstruction: InstructionBehavior<GuestArchitecture>,
    HostArchitecture::PreciseInstruction: InstructionBehavior<HostArchitecture>,
 {
    &&& is_within_addressable::<GuestArchitecture>(
        translation.guest_address,
        translation.guest_bytes.len(),
    )
    &&& is_within_addressable::<HostArchitecture>(
        translation.host_address,
        translation.host_bytes.len(),
    )
    &&& forall|
        guest: RelativeMachineState<GuestArchitecture>,
        host: RelativeMachineState<HostArchitecture>,
        guest_instruction_memory: Seq<MemoryDelta<'static, GuestArchitecture>>,
        host_instruction_memory: Seq<MemoryDelta<'static, HostArchitecture>>,
    |
        #![trigger
            holds_guest_state(host, guest),
            is_at_code(guest, guest_instruction_memory, translation.guest_address, translation.guest_bytes),
            is_at_code(host, host_instruction_memory, translation.host_address, translation.host_bytes),
        ]
        {
            &&& holds_guest_state(host, guest)
            &&& guest.processor.exception_cause() is None
            &&& is_at_code(
                guest,
                guest_instruction_memory,
                translation.guest_address,
                translation.guest_bytes,
            )
            &&& is_at_code(
                host,
                host_instruction_memory,
                translation.host_address,
                translation.host_bytes,
            )
        } ==> exists|guest_count: nat, host_count: nat|
            {
                let guest_after =
                    #[trigger] wcontainers_precise_instruction_set::state_after_instructions(
                    guest_precise_instruction_set,
                    guest,
                    guest_instruction_memory,
                    guest_count,
                );
                let host_after =
                    #[trigger] wcontainers_precise_instruction_set::state_after_instructions(
                    host_precise_instruction_set,
                    host,
                    host_instruction_memory,
                    host_count,
                );
                &&& guest_count > 0
                &&& host_count > 0
                &&& limit matches TranslationLimit::Instructions(most) ==> guest_count <= most.get()
                &&& raises_no_exception_before(
                    guest_precise_instruction_set,
                    guest,
                    guest_instruction_memory,
                    guest_count,
                )
                &&& raises_no_exception_before(
                    host_precise_instruction_set,
                    host,
                    host_instruction_memory,
                    host_count,
                )
                &&& host_after.processor.exception_cause() is Some
                    ==> guest_after.processor.exception_cause() is Some
                &&& stays_in_code_before(
                    host_precise_instruction_set,
                    host,
                    host_instruction_memory,
                    host_count,
                    translation.host_address,
                    translation.host_bytes.len(),
                )
                &&& holds_guest_state(host_after, guest_after)
                &&& is_exit(
                    HostArchitecture::next_instruction_address(host_after.processor),
                    translation.host_address + translation.host_bytes.len(),
                    GuestArchitecture::next_instruction_address(guest_after.processor),
                    translation.guest_address + translation.guest_bytes.len(),
                    guest_after.processor.exception_cause() is Some,
                    translation_records,
                    exit_handler_address,
                )
                &&& writes_only_within(
                    host.memory_mutations,
                    host_after.memory_mutations,
                    writable_host_memory,
                )
            }
}

/// Whether the bytes from the address on lie within the addresses a program can use.
pub open spec fn is_within_addressable<Architecture: ProcessorArchitecture>(
    address: u64,
    length: nat,
) -> bool {
    Architecture::ADDRESSABLE.start <= address && address + length <= Architecture::ADDRESSABLE.end
}

/// Whether the machine state runs the code next, which its instruction memory has at the address.
pub open spec fn is_at_code<Architecture: ProcessorArchitecture>(
    state: RelativeMachineState<Architecture>,
    instruction_memory: Seq<MemoryDelta<'static, Architecture>>,
    address: u64,
    code: Seq<u8>,
) -> bool {
    &&& Architecture::next_instruction_address(state.processor) == address
    &&& wcontainers_processor_architecture::executable_bytes(
        instruction_memory,
        address,
        code.len(),
    ) == code
}

/// Whether no machine state after the first and before the given number of instructions has raised an exception.
pub open spec fn raises_no_exception_before<Architecture: ProcessorArchitecture>(
    precise_instruction_set: impl PreciseInstructionSet<Architecture>,
    state: RelativeMachineState<Architecture>,
    instruction_memory: Seq<MemoryDelta<'static, Architecture>>,
    count: nat,
) -> bool where Architecture::PreciseInstruction: InstructionBehavior<Architecture> {
    forall|earlier: nat|
        0 < earlier < count ==> (
        #[trigger] wcontainers_precise_instruction_set::state_after_instructions(
            precise_instruction_set,
            state,
            instruction_memory,
            earlier,
        )).processor.exception_cause() is None
}

/// Whether the machine state runs an instruction inside the code at the address before each of the given number of instructions.
pub open spec fn stays_in_code_before<Architecture: ProcessorArchitecture>(
    precise_instruction_set: impl PreciseInstructionSet<Architecture>,
    state: RelativeMachineState<Architecture>,
    instruction_memory: Seq<MemoryDelta<'static, Architecture>>,
    count: nat,
    code_address: u64,
    code_length: nat,
) -> bool where Architecture::PreciseInstruction: InstructionBehavior<Architecture> {
    forall|earlier: nat|
        earlier < count ==> code_address <= Architecture::next_instruction_address(
            (#[trigger] wcontainers_precise_instruction_set::state_after_instructions(
                precise_instruction_set,
                state,
                instruction_memory,
                earlier,
            )).processor,
        ) < code_address + code_length
}

/// Whether a run may leave its code this way: off its end, into a listed entry, or to the exit handler.
pub open spec fn is_exit(
    host_address: u64,
    end_host_address: int,
    guest_address: u64,
    next_guest_address: int,
    has_raised_exception: bool,
    translation_records: Map<u64, u64>,
    exit_handler_address: u64,
) -> bool {
    ||| host_address == end_host_address && guest_address == next_guest_address
        && !has_raised_exception
    ||| translation_records.contains_key(guest_address) && translation_records.index(guest_address)
        == host_address && !has_raised_exception
    ||| host_address == exit_handler_address
}

/// Whether the memory changes after are those before followed only by value assignments to addresses of the set, none past the last address.
pub open spec fn writes_only_within<Architecture: ProcessorArchitecture>(
    before: Seq<MemoryDelta<'static, Architecture>>,
    after: Seq<MemoryDelta<'static, Architecture>>,
    addresses: Set<u64>,
) -> bool {
    &&& before.is_prefix_of(after)
    &&& forall|index: int|
        before.len() <= index < after.len() ==> match #[trigger] after[index] {
            MemoryDelta::ValueAssignment { start, bytes } => {
                &&& start + bytes@.len() <= u64::MAX + 1
                &&& forall|address: u64|
                    start <= address < start + bytes@.len() ==> #[trigger] addresses.contains(
                        address,
                    )
            },
            MemoryDelta::PermissionAssignment { .. } => false,
        }
}

/// How many bytes of guest code a call of `translate` translated, which end at the next starting point or at the end of the guest code.
pub open spec fn translated_guest_length(
    guest_code_address: u64,
    guest_code_length: u64,
    starting_point_address: u64,
    next_starting_point_address: Option<u64>,
) -> nat {
    match next_starting_point_address {
        Some(next) => (next - starting_point_address) as nat,
        None => (guest_code_address + guest_code_length - starting_point_address) as nat,
    }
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
