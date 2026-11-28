//! Pointer authentication at EL0 as the executor's guest configures it: SCTLR_EL1's EnIA, EnIB, EnDA and EnDB clear, so
//! that every instruction that adds or checks a code leaves its pointer as it is, as [AddPAC](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/aarch64-functions-pac#:~:text=AddPACIA)
//! and Auth return it when the key is not enabled; the generic key's PACGA, which no enable bit covers, traps to the
//! hypervisor, which makes it undefined; and XPACI, XPACD and XPACLRI strip the code whatever the keys. The branches
//! with authentication branch as BR, BLR and RET do, and LDRAA and LDRAB load as LDR does.

use core::convert::Infallible;

use vstd::prelude::*;

use crate::encoding::RD;
#[cfg(verus_keep_ghost)]
use crate::encoding::{CACHE_TYPE_READ, FixedBits, fixed_bits};
#[cfg(verus_keep_ghost)]
use crate::integer::effect_applied;
use crate::integer::low_ones;
#[cfg(verus_keep_ghost)]
use crate::listing::{
    holds_of_listed_part_0, holds_of_listed_part_1, holds_of_listed_part_2, holds_of_listed_part_3,
    holds_of_listed_part_4, holds_of_listed_part_5, holds_of_listed_part_6, holds_of_listed_part_7,
    lemma_every_instruction,
};
use crate::operand::RegisterThirtyOne;
#[cfg(verus_keep_ghost)]
use crate::pseudocode::ones;
#[cfg(verus_keep_ghost)]
use crate::registers::register_read;
use crate::registers::{read_register, write_register};
use crate::{Exception, Instruction, Processor, VIRTUAL_ADDRESS_BITS};

verus! {

/// The bit that tells an upper-half address from a lower-half one, which a stripped code is made of copies of.
const HALF_BIT: u32 = 55;
/// X30, which XPACLRI strips.
const LINK_REGISTER: u32 = 30;
/// Where the top byte starts, which TBI0 leaves out of a lower-half address.
const TOP_BYTE_SHIFT: u32 = u64::BITS - u8::BITS;

/// What one pointer authentication instruction does with its keys off.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PointerAuthenticationOperation {
    /// Adds or checks a code: with the key off, nothing changes.
    KeyDisabled,
    /// Strips the code from the destination, alike for a data address (XPACD) and an instruction address (XPACI).
    Strip,
    /// PACGA, which the hypervisor traps.
    Undefined,
    /// XPACLRI, which strips the code from X30.
    StripLinkRegister,
}

} // verus!

/// The operation of each modeled pointer authentication instruction, none for every other instruction: written once,
/// for `pointer_authentication_family` to state and `to_pointer_authentication_operation` to run.
macro_rules! pointer_authentication_table {
    ($instruction:expr) => {
        match $instruction {
            Instruction::Pacia
            | Instruction::Pacib
            | Instruction::Pacda
            | Instruction::Pacdb
            | Instruction::Paciza
            | Instruction::Pacizb
            | Instruction::Pacdza
            | Instruction::Pacdzb
            | Instruction::Autia
            | Instruction::Autib
            | Instruction::Autda
            | Instruction::Autdb
            | Instruction::Autiza
            | Instruction::Autizb
            | Instruction::Autdza
            | Instruction::Autdzb
            | Instruction::Pacia1716
            | Instruction::Pacib1716
            | Instruction::Autia1716
            | Instruction::Autib1716
            | Instruction::Paciaz
            | Instruction::Paciasp
            | Instruction::Pacibz
            | Instruction::Pacibsp
            | Instruction::Autiaz
            | Instruction::Autiasp
            | Instruction::Autibz
            | Instruction::Autibsp => Some(PointerAuthenticationOperation::KeyDisabled),
            Instruction::Xpaci | Instruction::Xpacd => Some(PointerAuthenticationOperation::Strip),
            Instruction::Pacga => Some(PointerAuthenticationOperation::Undefined),
            Instruction::Xpaclri => Some(PointerAuthenticationOperation::StripLinkRegister),
            _ => None,
        }
    };
}

verus! {

/// Data-processing (1 source) with sf 1 and S 0 (1:1:0<31:29>, 11010110<28:21>) and opcode2<20:16> = 00001, the pointer
/// authentication instructions of that class.
pub open spec fn is_pointer_authentication_source(fixed: FixedBits) -> bool {
    fixed.holds(31, 21, 0b110_1101_0110) && fixed.holds(20, 16, 0b0_0001)
}

/// The hint 11010101000000110010<31:12> with CRm<11:8>, op2<7:5> and 11111<4:0>.
pub open spec fn is_hint(fixed: FixedBits, crm: nat, op2: nat) -> bool {
    fixed.holds(31, 12, 0b1101_0101_0000_0011_0010) && fixed.holds(11, 8, crm) && fixed.holds(7, 5, op2)
        && fixed.holds(4, 0, 0b1_1111)
}

/// The pointer authentication operation Arm's decode gives every encoding with these fixed bits, from the
/// [A64 encoding index](https://developer.arm.com/documentation/ddi0602/latest/Index-by-Encoding)'s Data-processing (1
/// source), Data-processing (2 source) and hints, with every key off; none for an encoding of no operation this file
/// models.
// VERUS: opaque, so that a proof about the table never unfolds the decode of a symbolic instruction's bits; Verus's
// interpreter evaluates it all the same.
#[verifier::opaque]
pub open spec fn decoded_pointer_authentication(fixed: FixedBits) -> Option<PointerAuthenticationOperation> {
    // The encoding index's op0<28:25>: x101 is Data Processing -- Register, 101x Branches, Exception Generating and
    // System, which holds the hints.
    if !(fixed.holds(27, 25, 0b101) || fixed.holds(28, 26, 0b101)) {
        None
    // PACIA, PACIB, PACDA, PACDB, AUTIA, AUTIB, AUTDA, AUTDB: opcode<15:10> 000xxx.
    } else if is_pointer_authentication_source(fixed) && fixed.holds(15, 13, 0b000) {
        Some(PointerAuthenticationOperation::KeyDisabled)
    // PACIZA to AUTDZB: opcode 001xxx with Rn<9:5> = 11111.
    } else if is_pointer_authentication_source(fixed) && fixed.holds(15, 13, 0b001) && fixed.holds(9, 5, 0b1_1111) {
        Some(PointerAuthenticationOperation::KeyDisabled)
    // XPACI (opcode 010000) and XPACD (010001), with Rn = 11111.
    } else if is_pointer_authentication_source(fixed) && fixed.holds(15, 11, 0b0_1000) && fixed.holds(9, 5, 0b1_1111) {
        Some(PointerAuthenticationOperation::Strip)
    // PACGA: Data-processing (2 source) with sf 1, op 0, S 0 (1:0:0<31:29>, 11010110<28:21>), opcode<15:10> 001100.
    } else if fixed.holds(31, 21, 0b100_1101_0110) && fixed.holds(15, 10, 0b00_1100) {
        Some(PointerAuthenticationOperation::Undefined)
    // PACIA1716, PACIB1716, AUTIA1716, AUTIB1716: CRm 0001, op2 000, 010, 100, 110.
    } else if is_hint(fixed, 0b0001, 0b000) || is_hint(fixed, 0b0001, 0b010) || is_hint(fixed, 0b0001, 0b100)
        || is_hint(fixed, 0b0001, 0b110) {
        Some(PointerAuthenticationOperation::KeyDisabled)
    // PACIAZ, PACIASP, PACIBZ, PACIBSP, AUTIAZ, AUTIASP, AUTIBZ, AUTIBSP: CRm 0011, op2 000 to 111.
    } else if fixed.holds(31, 12, 0b1101_0101_0000_0011_0010) && fixed.holds(11, 8, 0b0011) && fixed.holds(4, 0, 0b1_1111) {
        Some(PointerAuthenticationOperation::KeyDisabled)
    // XPACLRI: CRm 0000, op2 111.
    } else if is_hint(fixed, 0b0000, 0b111) {
        Some(PointerAuthenticationOperation::StripLinkRegister)
    } else {
        None
    }
}

/// The operation the pointer authentication table gives the instruction.
spec fn pointer_authentication_family(instruction: Instruction<Infallible>) -> Option<PointerAuthenticationOperation> {
    pointer_authentication_table!(instruction)
}

/// Whether the pointer authentication table gives the instruction the operation Arm's decode gives its fixed bits.
spec fn is_pointer_authentication_decoded() -> spec_fn(Instruction<Infallible>, FixedBits) -> bool {
    |instruction: Instruction<Infallible>, fixed: FixedBits| pointer_authentication_family(instruction)
        == decoded_pointer_authentication(fixed)
}

/// The pointer authentication table gives every instruction the operation Arm's decode gives its fixed bits: Verus's
/// interpreter evaluates both for every listed variant with its fixed bits.
proof fn lemma_pointer_authentication_table(instruction: Instruction<Infallible>)
    ensures
        pointer_authentication_family(instruction) == decoded_pointer_authentication(fixed_bits(instruction)),
{
    // VERUS: Verus's interpreter gives each evaluation the same time, too little for every listed variant at once, so
    // each of the list's parts is evaluated alone, revealed only there.
    assert(holds_of_listed_part_0(is_pointer_authentication_decoded())) by {
        reveal(holds_of_listed_part_0);
        assert(holds_of_listed_part_0(is_pointer_authentication_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_1(is_pointer_authentication_decoded())) by {
        reveal(holds_of_listed_part_1);
        assert(holds_of_listed_part_1(is_pointer_authentication_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_2(is_pointer_authentication_decoded())) by {
        reveal(holds_of_listed_part_2);
        assert(holds_of_listed_part_2(is_pointer_authentication_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_3(is_pointer_authentication_decoded())) by {
        reveal(holds_of_listed_part_3);
        assert(holds_of_listed_part_3(is_pointer_authentication_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_4(is_pointer_authentication_decoded())) by {
        reveal(holds_of_listed_part_4);
        assert(holds_of_listed_part_4(is_pointer_authentication_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_5(is_pointer_authentication_decoded())) by {
        reveal(holds_of_listed_part_5);
        assert(holds_of_listed_part_5(is_pointer_authentication_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_6(is_pointer_authentication_decoded())) by {
        reveal(holds_of_listed_part_6);
        assert(holds_of_listed_part_6(is_pointer_authentication_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_7(is_pointer_authentication_decoded())) by {
        reveal(holds_of_listed_part_7);
        assert(holds_of_listed_part_7(is_pointer_authentication_decoded())) by (compute_only);
    }
    assert(is_pointer_authentication_decoded()(Instruction::MrsCtrEl0, CACHE_TYPE_READ)) by (compute_only);
    if instruction is LevelSpecific {
        assert(decoded_pointer_authentication(FixedBits { mask: 0, value: 0 }) is None) by (compute_only);
    } else {
        lemma_every_instruction(is_pointer_authentication_decoded(), instruction);
    }
}

/// The operation of each modeled pointer authentication instruction, none for every other instruction.
pub const fn to_pointer_authentication_operation(instruction: Instruction<Infallible>) -> (operation: Option<
    PointerAuthenticationOperation,
>)
    ensures
        operation == decoded_pointer_authentication(fixed_bits(instruction)),
{
    proof {
        lemma_pointer_authentication_table(instruction);
    }
    pointer_authentication_table!(instruction)
}

/// [Strip](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/aarch64-functions-pac#:~:text=Strip)
/// at EL0 with TBI0 on, TBI1 off and 48-bit addresses: `bottom_PAC_bit` is 64 - T0SZ = 48 and `extfield` is
/// `Replicate(A<55>, 64)`, so a lower-half pointer becomes `A<63:56>:extfield<55:48>:A<47:0>`, which keeps its top byte,
/// and an upper-half one `extfield<63:48>:A<47:0>`; TBID0 is off, so instruction and data addresses alike.
pub open spec fn stripped(pointer: u64) -> u64 {
    let address = pointer & (ones(48) as u64);
    if (pointer >> 55u32) & 1 == 1 {
        !(ones(48) as u64) | address
    } else {
        (pointer & !(ones(56) as u64)) | address
    }
}

/// The code stripped from the pointer, as Strip gives it.
pub fn strip(pointer: u64) -> (original: u64)
    ensures
        original == stripped(pointer),
{
    let address = pointer & low_ones(VIRTUAL_ADDRESS_BITS);
    if crate::planted::is(477) && (pointer >> HALF_BIT) & 1 == 0 {
        return pointer;
    }
    if crate::planted::is(478) && (pointer >> HALF_BIT) & 1 != 0 {
        return (pointer & !low_ones(TOP_BYTE_SHIFT)) | low_ones(TOP_BYTE_SHIFT) & !low_ones(VIRTUAL_ADDRESS_BITS)
            | address;
    }
    proof {
        vstd::arithmetic::power2::lemma2_to64();
        vstd::arithmetic::power2::lemma2_to64_rest();
        assert(((pointer >> 55u32) & 1 != 0) == ((pointer >> 55u32) & 1 == 1)) by (bit_vector);
    }
    if (pointer >> HALF_BIT) & 1 != 0 {
        !low_ones(VIRTUAL_ADDRESS_BITS) | address
    } else {
        (pointer & !low_ones(TOP_BYTE_SHIFT)) | address
    }
}

/// The register the operation writes, with its value, or the exception: with every key off a code added or checked
/// changes nothing, as [AddPAC](https://developer.arm.com/documentation/ddi0602/latest/Shared-Pseudocode/aarch64-functions-pac#:~:text=AddPAC)
/// and Auth return the pointer when the key is not enabled; XPACI and XPACD write `X[d] = Strip(X[d], data)`, with d
/// `Rd<4:0>`; XPACLRI writes `X[30] = Strip(X[30], FALSE)`; PACGA traps, UNDEFINED at EL0.
pub open spec fn pointer_authentication_effect<L>(processor: Processor<L>, word: u32, operation: PointerAuthenticationOperation)
    -> Result<Option<(u32, u64, RegisterThirtyOne)>, Exception>
{
    let registers = processor.general_purpose_registers@;
    match operation {
        PointerAuthenticationOperation::KeyDisabled => Ok(None),
        PointerAuthenticationOperation::Undefined => Err(Exception::UndefinedInstruction),
        PointerAuthenticationOperation::Strip => {
            let d = word % 32;
            let value = register_read(registers, processor.stack_pointer, d as nat, RegisterThirtyOne::ZeroRegister);
            Ok(Some((d, stripped(value), RegisterThirtyOne::ZeroRegister)))
        },
        PointerAuthenticationOperation::StripLinkRegister => Ok(
            Some((30, stripped(registers[30]), RegisterThirtyOne::ZeroRegister)),
        ),
    }
}

/// Applies the operation to the processor; changes nothing when it returns an exception.
pub fn simulate_pointer_authentication<LevelSpecific>(
    processor: &mut Processor<LevelSpecific>,
    word: u32,
    operation: PointerAuthenticationOperation,
) -> (outcome: Result<(), Exception>)
    ensures
        match pointer_authentication_effect(*old(processor), word, operation) {
            Err(exception) => outcome == Err::<(), Exception>(exception) && *final(processor) == *old(processor),
            Ok(write) => outcome == Ok::<(), Exception>(()) && effect_applied(*old(processor), *final(processor), write, None),
        },
{
    proof {
        vstd::arithmetic::power2::lemma2_to64();
    }
    let number = match operation {
        PointerAuthenticationOperation::KeyDisabled if crate::planted::is(479) => RD.read(word),
        PointerAuthenticationOperation::KeyDisabled => return Ok(()),
        PointerAuthenticationOperation::Undefined if crate::planted::is(480) => {
            write_register(processor, RD.read(word), 0, RegisterThirtyOne::ZeroRegister);
            return Ok(());
        },
        PointerAuthenticationOperation::Undefined => return Err(Exception::UndefinedInstruction),
        PointerAuthenticationOperation::Strip => RD.read(word),
        PointerAuthenticationOperation::StripLinkRegister if crate::planted::is(713) => return Ok(()),
        PointerAuthenticationOperation::StripLinkRegister => LINK_REGISTER,
    };
    let pointer = read_register(processor, number, RegisterThirtyOne::ZeroRegister);
    write_register(processor, number, strip(pointer), RegisterThirtyOne::ZeroRegister);
    Ok(())
}

} // verus!

/// Whether the instruction reads X30 without naming it: RETAA, RETAB and XPACLRI.
pub const fn reads_link_register(instruction: Instruction<Infallible>) -> bool {
    matches!(
        instruction,
        Instruction::Retaa | Instruction::Retab | Instruction::Xpaclri
    )
}
