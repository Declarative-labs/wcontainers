#![no_std]

use core::num::NonZeroU64;
use core::ops::Range;
use thiserror::Error;
use vstd::prelude::*;
use wcontainers_byte_array_ref::ByteArrayRef;
use wcontainers_infallible_iterator::InfallibleIterator;
use wcontainers_memory_shard::{DataPermission, MemoryPermissions};
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_precise_instruction_set::PreciseInstructionSet;
use wcontainers_precise_instruction_set::distinct_precise_instructions::DistinctPreciseInstructions;
use wcontainers_processor_architecture::{
    InstructionBehavior, MemoryDelta, ProcessorArchitecture, ProcessorState, RelativeMachineState,
};
use wcontainers_sink::Sink;
use wcontainers_slice::Slice;
use wcontainers_volatile_bytes::VolatileBytes;

verus! {

/// The thing responsible for translating guest instructions into host code.
pub trait GuestCodeTranslator<
    GuestArchitecture: ProcessorArchitecture,
    HostArchitecture: ProcessorArchitecture,
> {
    // VERUS: no `impl Trait` in a trait, so the returned iterator is a named type.
    type SupportedGuestInstructions<'translator>: InfallibleIterator<
        Item = GuestArchitecture::PreciseInstruction,
    > where Self: 'translator;

    spec fn supported_guest_instructions(&self) -> Seq<GuestArchitecture::PreciseInstruction>;

    /// The minimum set of precise instructions that a host must support for this translator to emulate every supported guest instruction.
    spec fn required_host_instructions(&self) -> Seq<HostArchitecture::PreciseInstruction>;

    fn list_supported_guest_instructions(&self) -> (supported: Self::SupportedGuestInstructions<'_>)
        ensures
            supported.remaining() == self.supported_guest_instructions(),
        no_unwind
    ;

    fn list_required_host_instructions(&self) -> (required: DistinctPreciseInstructions<
        '_,
        HostArchitecture,
    >) where HostArchitecture::PreciseInstruction: InstructionBehavior<HostArchitecture>
        ensures
            required@ == self.required_host_instructions(),
        no_unwind
    ;

    /// The host addresses that translated code may write, which are where this translator keeps guest state and its own scratch data.
    spec fn writable_host_memory(&self) -> Set<u64>;

    /// How many bytes of scratch memory each run needs, which its caller gives it at the address in input register 2.
    ///
    /// Ephemeral (per execution run) scratch memory is used for discretionary bookkeeping within translator generated host code,
    /// and also in place of a stack for trampoline code to use
    const SCRATCH_MEMORY_SIZE: usize;

    /// Whether the host holds the guest machine state in a run entered from the entry state, as this translator lays guest state out on the host.
    spec fn holds_guest_state(
        &self,
        entry: RelativeMachineState<HostArchitecture>,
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
            exists|
                entry: RelativeMachineState<HostArchitecture>,
                host: RelativeMachineState<HostArchitecture>,
            | #[trigger]
                self.holds_guest_state(entry, host, guest)
                    && HostArchitecture::next_instruction_address(host.processor)
                    == host_code_address,
    ;

    /// Establishes that a host machine state holds at most one guest machine state.
    proof fn lemma_held_guest_state_is_unique(
        &self,
        entry: RelativeMachineState<HostArchitecture>,
        host: RelativeMachineState<HostArchitecture>,
        first: RelativeMachineState<GuestArchitecture>,
        second: RelativeMachineState<GuestArchitecture>,
    )
        requires
            self.holds_guest_state(entry, host, first),
            self.holds_guest_state(entry, host, second),
        ensures
            first == second,
    ;

    // VERUS: no slice constant in a trait, so each translator names the array type of its entry trampoline.
    type EntryTrampoline: ByteArrayRef + 'static;

    /// The entry trampoline, as executable host code.
    const ENTRY_TRAMPOLINE: &'static Self::EntryTrampoline;

    /// Establishes that the host has a run's 3 input registers, and that the entry trampoline, put at any address, enters translated code.
    proof fn lemma_entry_trampoline_enters(
        &self,
        host_precise_instruction_set: impl PreciseInstructionSet<HostArchitecture>,
        host_address: u64,
    ) where HostArchitecture::PreciseInstruction: InstructionBehavior<HostArchitecture>
        requires
            forall|index: int|
                0 <= index < self.required_host_instructions().len()
                    ==> host_precise_instruction_set.pinned_behavior(
                    (#[trigger] self.required_host_instructions()[index]).instruction(),
                ) == self.required_host_instructions()[index],
        ensures
            HostArchitecture::INPUT_REGISTER_COUNT >= 3,
            is_entry_trampoline(
                |
                    entry: RelativeMachineState<HostArchitecture>,
                    host: RelativeMachineState<HostArchitecture>,
                    guest: RelativeMachineState<GuestArchitecture>,
                |
                    self.holds_guest_state(entry, host, guest),
                self.writable_host_memory(),
                Self::SCRATCH_MEMORY_SIZE as nat,
                host_precise_instruction_set,
                host_address,
                Self::ENTRY_TRAMPOLINE@,
            ),
    ;

    // VERUS: no slice constant in a trait, so each translator names the array type of its exit trampoline.
    type ExitTrampoline: ByteArrayRef + 'static;

    /// The exit trampoline, the host code that translated code returns to its caller through, which is the same wherever it is put.
    const EXIT_TRAMPOLINE: &'static Self::ExitTrampoline;

    /// Establishes that the host has a run's registers, and that the exit trampoline, put at any address, leaves translated code.
    proof fn lemma_exit_trampoline_returns(
        &self,
        host_precise_instruction_set: impl PreciseInstructionSet<HostArchitecture>,
        host_address: u64,
    ) where HostArchitecture::PreciseInstruction: InstructionBehavior<HostArchitecture>
        requires
            forall|index: int|
                0 <= index < self.required_host_instructions().len()
                    ==> host_precise_instruction_set.pinned_behavior(
                    (#[trigger] self.required_host_instructions()[index]).instruction(),
                ) == self.required_host_instructions()[index],
        ensures
            HostArchitecture::INPUT_REGISTER_COUNT >= 3,
            HostArchitecture::OUTPUT_REGISTER_COUNT >= 1,
            is_exit_trampoline(
                |
                    entry: RelativeMachineState<HostArchitecture>,
                    host: RelativeMachineState<HostArchitecture>,
                    guest: RelativeMachineState<GuestArchitecture>,
                |
                    self.holds_guest_state(entry, host, guest),
                self.writable_host_memory(),
                Self::SCRATCH_MEMORY_SIZE as nat,
                host_precise_instruction_set,
                host_address,
                Self::EXIT_TRAMPOLINE@,
            ),
    ;

    /// Establishes that a run fits the host: each trampoline, and a guest processor's bytes with the scratch memory, are no longer than its addresses.
    proof fn lemma_run_fits_host(&self, guest_processor: GuestArchitecture::ProcessorState)
        ensures
            Self::ENTRY_TRAMPOLINE@.len() <= HostArchitecture::ADDRESSABLE.end
                - HostArchitecture::ADDRESSABLE.start,
            Self::EXIT_TRAMPOLINE@.len() <= HostArchitecture::ADDRESSABLE.end
                - HostArchitecture::ADDRESSABLE.start,
            guest_processor.to_bytes().len() + Self::SCRATCH_MEMORY_SIZE
                <= HostArchitecture::ADDRESSABLE.end - HostArchitecture::ADDRESSABLE.start,
    ;

    type DirectExit: DirectExit;

    /// Whether the host code is a translation that has exactly the given direct exits, wherever each of them points.
    spec fn is_translation_with_direct_exits(
        &self,
        guest_precise_instruction_set: impl PreciseInstructionSet<GuestArchitecture>,
        host_precise_instruction_set: impl PreciseInstructionSet<HostArchitecture>,
        translation: Translation,
        direct_exits: Seq<Self::DirectExit>,
        limit: TranslationLimit,
        exit_handler_host_address: u64,
    ) -> bool where
        GuestArchitecture::PreciseInstruction: InstructionBehavior<GuestArchitecture>,
        HostArchitecture::PreciseInstruction: InstructionBehavior<HostArchitecture>,
    ;

    /// A translation with direct exits is a translation under any translation records that hold where those exits point.
    proof fn lemma_direct_exits_point_at_records(
        &self,
        guest_precise_instruction_set: impl PreciseInstructionSet<GuestArchitecture>,
        host_precise_instruction_set: impl PreciseInstructionSet<HostArchitecture>,
        translation: Translation,
        direct_exits: Seq<Self::DirectExit>,
        limit: TranslationLimit,
        exit_handler_host_address: u64,
        translation_records: Map<u64, u64>,
    ) where
        GuestArchitecture::PreciseInstruction: InstructionBehavior<GuestArchitecture>,
        HostArchitecture::PreciseInstruction: InstructionBehavior<HostArchitecture>,

        requires
            self.is_translation_with_direct_exits(
                guest_precise_instruction_set,
                host_precise_instruction_set,
                translation,
                direct_exits,
                limit,
                exit_handler_host_address,
            ),
            are_direct_exits_recorded(
                direct_exits,
                translation.host_bytes,
                translation_records,
                exit_handler_host_address,
            ),
        ensures
            is_translation(
                |
                    entry: RelativeMachineState<HostArchitecture>,
                    host: RelativeMachineState<HostArchitecture>,
                    guest: RelativeMachineState<GuestArchitecture>,
                |
                    self.holds_guest_state(entry, host, guest),
                self.writable_host_memory(),
                Self::SCRATCH_MEMORY_SIZE as nat,
                guest_precise_instruction_set,
                host_precise_instruction_set,
                translation,
                limit,
                translation_records,
                exit_handler_host_address,
            ),
    ;

    /// A translation with direct exits stays one when one of those exits is rewritten.
    proof fn lemma_rewrite_keeps_translation(
        &self,
        guest_precise_instruction_set: impl PreciseInstructionSet<GuestArchitecture>,
        host_precise_instruction_set: impl PreciseInstructionSet<HostArchitecture>,
        translation: Translation,
        direct_exits: Seq<Self::DirectExit>,
        limit: TranslationLimit,
        exit_handler_host_address: u64,
        direct_exit: Self::DirectExit,
        rewritten_host_bytes: Seq<u8>,
    ) where
        GuestArchitecture::PreciseInstruction: InstructionBehavior<GuestArchitecture>,
        HostArchitecture::PreciseInstruction: InstructionBehavior<HostArchitecture>,

        requires
            self.is_translation_with_direct_exits(
                guest_precise_instruction_set,
                host_precise_instruction_set,
                translation,
                direct_exits,
                limit,
                exit_handler_host_address,
            ),
            direct_exits.contains(direct_exit),
            is_rewritten(direct_exit, translation.host_bytes, rewritten_host_bytes),
        ensures
            self.is_translation_with_direct_exits(
                guest_precise_instruction_set,
                host_precise_instruction_set,
                Translation { host_bytes: rewritten_host_bytes, ..translation },
                direct_exits,
                limit,
                exit_handler_host_address,
            ),
            forall|index: int|
                0 <= index < direct_exits.len() && direct_exits[index] != direct_exit ==> (
                #[trigger] direct_exits[index]).jump_target(rewritten_host_bytes)
                    == direct_exits[index].jump_target(translation.host_bytes),
    ;

    /// Translates whole guest instructions into the host code region, and returns the new code's range and the next starting guest address.
    ///
    /// The code is written right after the region's range, which grows to include it.
    fn translate<GuestCode: VolatileBytes, DirectExits: Sink<Self::DirectExit>>(
        &self,
        guest_precise_instruction_set: &impl PreciseInstructionSet<GuestArchitecture>,
        host_precise_instruction_set: &impl PreciseInstructionSet<HostArchitecture>,
        guest_code: &GuestCode,
        memory_writer: &mut GuestCode::MemoryWriter,
        guest_code_address: u64,
        starting_guest_address: u64,
        limit: TranslationLimit,
        host_code_region: &mut Slice<&mut [u8]>,
        host_code_address: u64,
        direct_exits: &mut DirectExits,
        exit_handler_host_address: u64,
    ) -> (translated: Result<
        TranslationResult,
        TranslateError<DirectExits::Error>,
    >) where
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
            old(host_code_region).1.start <= old(host_code_region).1.end <= old(
                host_code_region,
            ).0@.len(),
            guest_code_address <= starting_guest_address < guest_code_address
                + guest_code.spec_view_target().length,
            is_within_addressable::<GuestArchitecture>(
                guest_code_address,
                guest_code.spec_view_target().length as nat,
            ),
            is_within_addressable::<HostArchitecture>(
                host_code_address,
                old(host_code_region).0@.len(),
            ),
            wcontainers_memory_write_logs::may_access(
                old(memory_writer).writer_state(),
                guest_code.spec_view_target().attachment,
            ),
        ensures
            final(host_code_region).0@.len() == old(host_code_region).0@.len(),
            final(host_code_region).0@.take(old(host_code_region).1.end as int) == old(
                host_code_region,
            ).0@.take(old(host_code_region).1.end as int),
            final(host_code_region).1.start == old(host_code_region).1.start,
            old(host_code_region).1.end <= final(host_code_region).1.end,
            final(host_code_region).1.end <= final(host_code_region).0@.len(),
            old(direct_exits).received().is_prefix_of(final(direct_exits).received()),
            translated is Err ==> final(host_code_region).1.end == old(host_code_region).1.end,
            translated is Err ==> exists|guest_bytes: Seq<u8>| #[trigger]
                wcontainers_memory_write_logs::reads_are_logged(
                    final(memory_writer).writer_state(),
                    old(memory_writer).writer_state(),
                    guest_code.spec_view_target(),
                    (starting_guest_address - guest_code_address) as u64,
                    guest_bytes,
                ),
            translated matches Ok(output) ==> {
                &&& output.newly_written.start == old(host_code_region).1.end
                &&& output.newly_written.end == final(host_code_region).1.end
                &&& output.newly_written.start < output.newly_written.end
                &&& forall|index: int|
                    old(direct_exits).received().len() <= index
                        < final(direct_exits).received().len() ==> (
                    #[trigger] final(direct_exits).received()[index]).jump_target(
                        final(host_code_region).0@.subrange(
                            output.newly_written.start as int,
                            output.newly_written.end as int,
                        ),
                    ) == Some(exit_handler_host_address)
                &&& forall|index: int|
                    old(direct_exits).received().len() <= index
                        < final(direct_exits).received().len()
                        ==> #[trigger] final(direct_exits).received()[index].can_reach(
                        exit_handler_host_address,
                    )
                &&& forall|index: int, host_address: u64|
                    old(direct_exits).received().len() <= index
                        < final(direct_exits).received().len() && host_code_address <= host_address
                        < host_code_address + final(host_code_region).0@.len()
                        ==> #[trigger] final(direct_exits).received()[index].can_reach(host_address)
                &&& output.next_starting_guest_address matches Some(next_guest_address)
                    ==> starting_guest_address < next_guest_address < guest_code_address
                    + guest_code.spec_view_target().length
                &&& exists|guest_bytes: Seq<u8>|
                    {
                        &&& #[trigger] wcontainers_memory_write_logs::reads_are_logged(
                            final(memory_writer).writer_state(),
                            old(memory_writer).writer_state(),
                            guest_code.spec_view_target(),
                            (starting_guest_address - guest_code_address) as u64,
                            guest_bytes,
                        )
                        &&& guest_bytes.len() == translated_guest_length(
                            guest_code_address,
                            guest_code.spec_view_target().length,
                            starting_guest_address,
                            output.next_starting_guest_address,
                        )
                        &&& self.is_translation_with_direct_exits(
                            *guest_precise_instruction_set,
                            *host_precise_instruction_set,
                            Translation {
                                guest_address: starting_guest_address,
                                guest_bytes,
                                host_address: (host_code_address
                                    + output.newly_written.start) as u64,
                                host_bytes: final(host_code_region).0@.subrange(
                                    output.newly_written.start as int,
                                    output.newly_written.end as int,
                                ),
                            },
                            final(direct_exits).received().skip(
                                old(direct_exits).received().len() as int,
                            ),
                            limit,
                            exit_handler_host_address,
                        )
                    }
            },
        no_unwind
    ;
}

/// A point where translated code jumps to a fixed guest address that is external to the translated code being jumped from.
pub trait DirectExit: Sized {
    /// The guest address that this exit is trying to jump to.
    spec fn guest_address(&self) -> u64;

    fn read_guest_address(&self) -> (guest_address: u64)
        ensures
            guest_address == self.guest_address(),
        no_unwind
    ;

    /// The host address that this direct exit jumps to in the host code, or none if it is not a direct exit of that host code.
    spec fn jump_target(&self, host_code: Seq<u8>) -> Option<u64>;

    /// Whether the jump of this direct exit can be rewritten to go to the given address.
    spec fn can_reach(&self, host_address: u64) -> bool;

    /// The positions in the host code of the bytes that a rewrite of this direct exit may change.
    spec fn jump_bytes(&self) -> Set<int>;

    /// Points this direct exit at the replacement host address, by rewriting its jump in the host code.
    fn rewrite(&self, host_code: &mut [u8], replacement_host_address: u64)
        requires
            self.jump_target(old(host_code)@) is Some,
            self.can_reach(replacement_host_address),
        ensures
            final(host_code)@.len() == old(host_code)@.len(),
            self.jump_target(final(host_code)@) == Some(replacement_host_address),
            forall|index: int|
                0 <= index < old(host_code)@.len() && !self.jump_bytes().contains(index)
                    ==> #[trigger] final(host_code)@[index] == old(host_code)@[index],
        no_unwind
    ;
}

/// Whether each given direct exit points, in the host code, at the exit handler or at the record of its guest address.
pub open spec fn are_direct_exits_recorded(
    direct_exits: Seq<impl DirectExit>,
    host_code: Seq<u8>,
    translation_records: Map<u64, u64>,
    exit_handler_host_address: u64,
) -> bool {
    forall|index: int|
        0 <= index < direct_exits.len() ==> match (#[trigger] direct_exits[index]).jump_target(
            host_code,
        ) {
            Some(host_address) => host_address == exit_handler_host_address || (
            translation_records.contains_key(direct_exits[index].guest_address())
                && translation_records.index(direct_exits[index].guest_address()) == host_address),
            None => false,
        }
}

/// Whether the host code after is the host code before with only the direct exit rewritten.
pub open spec fn is_rewritten(
    direct_exit: impl DirectExit,
    before: Seq<u8>,
    after: Seq<u8>,
) -> bool {
    &&& after.len() == before.len()
    &&& direct_exit.jump_target(before) is Some
    &&& direct_exit.jump_target(after) is Some
    &&& forall|index: int|
        0 <= index < before.len() && !direct_exit.jump_bytes().contains(index)
            ==> #[trigger] after[index] == before[index]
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
        RelativeMachineState<HostArchitecture>,
        RelativeMachineState<GuestArchitecture>,
    ) -> bool,
    writable_host_memory: Set<u64>,
    scratch_memory_size: nat,
    guest_precise_instruction_set: impl PreciseInstructionSet<GuestArchitecture>,
    host_precise_instruction_set: impl PreciseInstructionSet<HostArchitecture>,
    translation: Translation,
    limit: TranslationLimit,
    translation_records: Map<u64, u64>,
    exit_handler_host_address: u64,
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
        entry: RelativeMachineState<HostArchitecture>,
        guest: RelativeMachineState<GuestArchitecture>,
        host: RelativeMachineState<HostArchitecture>,
        guest_instruction_memory: Seq<MemoryDelta<'static, GuestArchitecture>>,
        host_instruction_memory: Seq<MemoryDelta<'static, HostArchitecture>>,
    |
        #![trigger
            holds_guest_state(entry, host, guest),
            is_at_code(guest, guest_instruction_memory, translation.guest_address, translation.guest_bytes),
            is_at_code(host, host_instruction_memory, translation.host_address, translation.host_bytes),
        ]
        {
            &&& holds_guest_state(entry, host, guest)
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
                &&& holds_guest_state(entry, host_after, guest_after)
                &&& is_exit(
                    HostArchitecture::next_instruction_address(host_after.processor),
                    translation.host_address + translation.host_bytes.len(),
                    GuestArchitecture::next_instruction_address(guest_after.processor),
                    translation.guest_address + translation.guest_bytes.len(),
                    guest_after.processor.exception_cause() is Some,
                    translation_records,
                    exit_handler_host_address,
                )
                &&& writes_only_within(
                    host.memory_mutations,
                    host_after.memory_mutations,
                    run_memory::<GuestArchitecture, HostArchitecture>(
                        entry,
                        guest.processor,
                        writable_host_memory,
                        scratch_memory_size,
                    ),
                )
            }
}

/// The host address of the guest processor state's bytes, which a run's caller gives in input register 0.
pub open spec fn guest_processor_state_host_address<HostArchitecture: ProcessorArchitecture>(
    processor: HostArchitecture::ProcessorState,
) -> u64 {
    HostArchitecture::input_register_value(processor, 0)->Some_0
}

/// The host address of the translated code to enter, which a run's caller gives in input register 1.
pub open spec fn translated_code_host_address<HostArchitecture: ProcessorArchitecture>(
    processor: HostArchitecture::ProcessorState,
) -> u64 {
    HostArchitecture::input_register_value(processor, 1)->Some_0
}

/// The host address of the run's scratch memory, which a run's caller gives in input register 2.
pub open spec fn scratch_memory_host_address<HostArchitecture: ProcessorArchitecture>(
    processor: HostArchitecture::ProcessorState,
) -> u64 {
    HostArchitecture::input_register_value(processor, 2)->Some_0
}

/// The host addresses of the guest processor's bytes, from the address its caller gives.
pub open spec fn guest_processor_block<
    GuestArchitecture: ProcessorArchitecture,
    HostArchitecture: ProcessorArchitecture,
>(
    processor: HostArchitecture::ProcessorState,
    guest_processor: GuestArchitecture::ProcessorState,
) -> Set<u64> {
    let start = guest_processor_state_host_address::<HostArchitecture>(processor);
    Set::from_finite_type(
        |address: u64| start <= address < start + guest_processor.to_bytes().len(),
    )
}

/// Whether the memory has the address as data that may be read and written and may not be executed.
pub open spec fn is_read_write_data<Architecture: ProcessorArchitecture>(
    memory: Seq<MemoryDelta<'static, Architecture>>,
    address: u64,
) -> bool {
    wcontainers_processor_architecture::permission_at(memory, address)
        == Architecture::page_permission(
        MemoryPermissions { data: DataPermission::ReadWrite, execute: false },
    )
}

/// Whether the memory has the guest processor's bytes at the address that a run's caller gives.
pub open spec fn points_at_guest_processor<
    GuestArchitecture: ProcessorArchitecture,
    HostArchitecture: ProcessorArchitecture,
>(
    processor: HostArchitecture::ProcessorState,
    memory: Seq<MemoryDelta<'static, HostArchitecture>>,
    guest_processor: GuestArchitecture::ProcessorState,
) -> bool {
    let address = guest_processor_state_host_address::<HostArchitecture>(processor);
    let bytes = guest_processor.to_bytes();
    &&& address + bytes.len() <= u64::MAX + 1
    &&& forall|index: int|
        0 <= index < bytes.len() ==> wcontainers_processor_architecture::byte_at(
            memory,
            (address + index) as u64,
        ) == Some(#[trigger] bytes[index])
}

/// The host addresses of the scratch memory that a run's caller gives it.
pub open spec fn scratch_memory<HostArchitecture: ProcessorArchitecture>(
    processor: HostArchitecture::ProcessorState,
    scratch_memory_size: nat,
) -> Set<u64> {
    let start = scratch_memory_host_address::<HostArchitecture>(processor);
    Set::from_finite_type(|address: u64| start <= address < start + scratch_memory_size)
}

/// The host addresses that one run of translated code may write: the translator's memory, the guest processor's bytes and the run's scratch memory.
pub open spec fn run_memory<
    GuestArchitecture: ProcessorArchitecture,
    HostArchitecture: ProcessorArchitecture,
>(
    entry: RelativeMachineState<HostArchitecture>,
    guest_processor: GuestArchitecture::ProcessorState,
    writable_host_memory: Set<u64>,
    scratch_memory_size: nat,
) -> Set<u64> {
    writable_host_memory.union(
        guest_processor_block::<GuestArchitecture, HostArchitecture>(
            entry.processor,
            guest_processor,
        ),
    ).union(scratch_memory::<HostArchitecture>(entry.processor, scratch_memory_size))
}

/// Whether the host enters with a guest processor and scratch memory at the addresses its input registers give, all usable and not overlapping.
pub open spec fn enters_with_guest_processor<
    GuestArchitecture: ProcessorArchitecture,
    HostArchitecture: ProcessorArchitecture,
>(
    entry: RelativeMachineState<HostArchitecture>,
    guest_processor: GuestArchitecture::ProcessorState,
    writable_host_memory: Set<u64>,
    scratch_memory_size: nat,
) -> bool {
    let block = guest_processor_block::<GuestArchitecture, HostArchitecture>(
        entry.processor,
        guest_processor,
    );
    let scratch = scratch_memory::<HostArchitecture>(entry.processor, scratch_memory_size);
    &&& HostArchitecture::is_ready_for_entry(entry.processor)
    &&& points_at_guest_processor::<GuestArchitecture, HostArchitecture>(
        entry.processor,
        entry.memory_mutations,
        guest_processor,
    )
    &&& is_within_addressable::<HostArchitecture>(
        guest_processor_state_host_address::<HostArchitecture>(entry.processor),
        guest_processor.to_bytes().len(),
    )
    &&& is_within_addressable::<HostArchitecture>(
        scratch_memory_host_address::<HostArchitecture>(entry.processor),
        scratch_memory_size,
    )
    &&& block.disjoint(scratch)
    &&& block.disjoint(writable_host_memory)
    &&& scratch.disjoint(writable_host_memory)
    &&& forall|address: u64|
        #![trigger is_read_write_data::<HostArchitecture>(entry.memory_mutations, address)]
        run_memory::<GuestArchitecture, HostArchitecture>(
            entry,
            guest_processor,
            writable_host_memory,
            scratch_memory_size,
        ).contains(address) ==> is_read_write_data::<HostArchitecture>(
            entry.memory_mutations,
            address,
        )
}

/// Whether the code, when run, does what an entry trampoline must do.
///
/// A host that enters at the code with a guest processor at the address in input register 0 and scratch memory at the
/// address in input register 2 runs it with no exception, writes only the run's memory, and reaches the translated code
/// address in input register 1 with that guest processor held as the translator lays guest state out.
// VERUS: no clause of a trait may call a function bounded by that trait, so the translator's layout comes in as a function.
#[allow(reviewable::comment_too_long, reason = "the comment states the whole behavior of the entry trampoline")]
pub open spec fn is_entry_trampoline<
    GuestArchitecture: ProcessorArchitecture,
    HostArchitecture: ProcessorArchitecture,
>(
    holds_guest_state: spec_fn(
        RelativeMachineState<HostArchitecture>,
        RelativeMachineState<HostArchitecture>,
        RelativeMachineState<GuestArchitecture>,
    ) -> bool,
    writable_host_memory: Set<u64>,
    scratch_memory_size: nat,
    host_precise_instruction_set: impl PreciseInstructionSet<HostArchitecture>,
    host_address: u64,
    host_bytes: Seq<u8>,
) -> bool where HostArchitecture::PreciseInstruction: InstructionBehavior<HostArchitecture> {
    forall|
        entry: RelativeMachineState<HostArchitecture>,
        guest_processor: GuestArchitecture::ProcessorState,
        host_instruction_memory: Seq<MemoryDelta<'static, HostArchitecture>>,
    |
        #![trigger
            enters_with_guest_processor::<GuestArchitecture, HostArchitecture>(entry, guest_processor, writable_host_memory, scratch_memory_size),
            is_at_code(entry, host_instruction_memory, host_address, host_bytes),
        ]
        {
            &&& enters_with_guest_processor::<GuestArchitecture, HostArchitecture>(
                entry,
                guest_processor,
                writable_host_memory,
                scratch_memory_size,
            )
            &&& is_at_code(entry, host_instruction_memory, host_address, host_bytes)
        } ==> exists|host_count: nat, guest_memory: Seq<MemoryDelta<'static, GuestArchitecture>>|
            #![trigger
                holds_guest_state(
                    entry,
                    wcontainers_precise_instruction_set::state_after_instructions(host_precise_instruction_set, entry, host_instruction_memory, host_count),
                    RelativeMachineState { processor: guest_processor, memory_mutations: guest_memory },
                ),
            ]
            {
                let host = wcontainers_precise_instruction_set::state_after_instructions(
                    host_precise_instruction_set,
                    entry,
                    host_instruction_memory,
                    host_count,
                );
                &&& host_count > 0
                &&& raises_no_exception_before(
                    host_precise_instruction_set,
                    entry,
                    host_instruction_memory,
                    host_count,
                )
                &&& host.processor.exception_cause() is None
                &&& stays_in_code_before(
                    host_precise_instruction_set,
                    entry,
                    host_instruction_memory,
                    host_count,
                    host_address,
                    host_bytes.len(),
                )
                &&& HostArchitecture::next_instruction_address(host.processor)
                    == translated_code_host_address::<HostArchitecture>(entry.processor)
                &&& holds_guest_state(
                    entry,
                    host,
                    RelativeMachineState {
                        processor: guest_processor,
                        memory_mutations: guest_memory,
                    },
                )
                &&& writes_only_within(
                    entry.memory_mutations,
                    host.memory_mutations,
                    run_memory::<GuestArchitecture, HostArchitecture>(
                        entry,
                        guest_processor,
                        writable_host_memory,
                        scratch_memory_size,
                    ),
                )
            }
}

/// Whether the code, when run, does what an exit trampoline must do.
///
/// A host that holds a guest state and runs the code raises no exception, writes only the run's memory, and reaches the
/// return location that the run's caller gave in the return location register, with the guest processor's bytes at the address that
/// the caller gave in input register 0 and that same address in output register 0.
// VERUS: no clause of a trait may call a function bounded by that trait, so the translator's layout comes in as a function.
#[allow(reviewable::comment_too_long, reason = "the comment states the whole behavior of the exit trampoline")]
pub open spec fn is_exit_trampoline<
    GuestArchitecture: ProcessorArchitecture,
    HostArchitecture: ProcessorArchitecture,
>(
    holds_guest_state: spec_fn(
        RelativeMachineState<HostArchitecture>,
        RelativeMachineState<HostArchitecture>,
        RelativeMachineState<GuestArchitecture>,
    ) -> bool,
    writable_host_memory: Set<u64>,
    scratch_memory_size: nat,
    host_precise_instruction_set: impl PreciseInstructionSet<HostArchitecture>,
    host_address: u64,
    host_bytes: Seq<u8>,
) -> bool where HostArchitecture::PreciseInstruction: InstructionBehavior<HostArchitecture> {
    forall|
        entry: RelativeMachineState<HostArchitecture>,
        host: RelativeMachineState<HostArchitecture>,
        guest: RelativeMachineState<GuestArchitecture>,
        host_instruction_memory: Seq<MemoryDelta<'static, HostArchitecture>>,
    |
        #![trigger
            holds_guest_state(entry, host, guest),
            is_at_code(host, host_instruction_memory, host_address, host_bytes),
        ]
        {
            &&& holds_guest_state(entry, host, guest)
            &&& is_at_code(host, host_instruction_memory, host_address, host_bytes)
        } ==> exists|host_count: nat|
            {
                let returned =
                    #[trigger] wcontainers_precise_instruction_set::state_after_instructions(
                    host_precise_instruction_set,
                    host,
                    host_instruction_memory,
                    host_count,
                );
                &&& host_count > 0
                &&& raises_no_exception_before(
                    host_precise_instruction_set,
                    host,
                    host_instruction_memory,
                    host_count,
                )
                &&& returned.processor.exception_cause() is None
                &&& HostArchitecture::is_ready_for_entry(returned.processor)
                &&& stays_in_code_before(
                    host_precise_instruction_set,
                    host,
                    host_instruction_memory,
                    host_count,
                    host_address,
                    host_bytes.len(),
                )
                &&& HostArchitecture::next_instruction_address(returned.processor)
                    == HostArchitecture::return_location_register_value(entry.processor)
                &&& HostArchitecture::output_register_value(returned.processor, 0) == Some(
                    guest_processor_state_host_address::<HostArchitecture>(entry.processor),
                )
                &&& points_at_guest_processor::<GuestArchitecture, HostArchitecture>(
                    entry.processor,
                    returned.memory_mutations,
                    guest.processor,
                )
                &&& writes_only_within(
                    host.memory_mutations,
                    returned.memory_mutations,
                    run_memory::<GuestArchitecture, HostArchitecture>(
                        entry,
                        guest.processor,
                        writable_host_memory,
                        scratch_memory_size,
                    ),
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
    exit_handler_host_address: u64,
) -> bool {
    ||| host_address == end_host_address && guest_address == next_guest_address
        && !has_raised_exception
    ||| translation_records.contains_key(guest_address) && translation_records.index(guest_address)
        == host_address && !has_raised_exception
    ||| host_address == exit_handler_host_address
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

/// How many bytes of guest code a call of `translate` translated, which end at the next starting guest address or at the end of the guest code.
pub open spec fn translated_guest_length(
    guest_code_address: u64,
    guest_code_length: u64,
    starting_guest_address: u64,
    next_starting_guest_address: Option<u64>,
) -> nat {
    match next_starting_guest_address {
        Some(next) => (next - starting_guest_address) as nat,
        None => (guest_code_address + guest_code_length - starting_guest_address) as nat,
    }
}

pub struct TranslationResult {
    /// The range of the host code region that the call wrote its code into.
    pub newly_written: Range<u64>,
    /// The guest address to continue from, or none at the end of the guest code.
    pub next_starting_guest_address: Option<u64>,
}

/// An error from `translate`: the host code region is full, or the sink of direct exits failed.
#[derive(Debug, Error, PartialEq)]
#[verifier::external_derive]
pub enum TranslateError<DirectExitsError> {
    #[error("the host code region has no room for the translated code")]
    HostCodeRegionFull,
    #[error(transparent)]
    DirectExits(DirectExitsError),
}

/// The limit on what one call of `translate` translates.
#[derive(Clone, Copy)]
pub enum TranslationLimit {
    /// No limit on the number of guest instructions.
    Unlimited,
    /// At most this many guest instructions.
    Instructions(NonZeroU64),
}

} // verus!
