//! The instructions whose manual documents one behavior for every case, each simulated by its class's skeleton.

use core::convert::Infallible;

use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
use crate::advanced_simd::decoded_advanced_simd;
use crate::advanced_simd::{
    AdvancedSimdOperation, simulate_advanced_simd, to_advanced_simd_operation,
};
#[cfg(verus_keep_ghost)]
use crate::branch::decoded_branch;
use crate::branch::{BranchOperation, to_branch_operation};
#[cfg(verus_keep_ghost)]
use crate::cryptography::decoded_cryptography;
use crate::cryptography::{CryptographyOperation, to_cryptography_operation};
#[cfg(verus_keep_ghost)]
use crate::encoding::{CACHE_TYPE_READ, FixedBits, fixed_bits};
#[cfg(verus_keep_ghost)]
use crate::floating_point::decoded_floating_point;
use crate::floating_point::{
    FloatingPointOperation, simulate_floating_point, to_floating_point_operation,
};
#[cfg(verus_keep_ghost)]
use crate::integer::decoded_integer;
use crate::integer::{ImplicitInputs, IntegerOperation, to_integer_operation};
#[cfg(verus_keep_ghost)]
use crate::listing::{
    holds_of_listed_part_0, holds_of_listed_part_1, holds_of_listed_part_2, holds_of_listed_part_3,
    holds_of_listed_part_4, holds_of_listed_part_5, holds_of_listed_part_6, holds_of_listed_part_7,
    lemma_every_instruction,
};
#[cfg(verus_keep_ghost)]
use crate::load_store::decoded_load_store;
#[cfg(verus_keep_ghost)]
use crate::memory_tagging::decoded_tag_operation;
use crate::memory_tagging::{TagOperation, simulate_tag_operation, to_tag_operation};
#[cfg(verus_keep_ghost)]
use crate::pointer_authentication::decoded_pointer_authentication;
use crate::pointer_authentication::{
    PointerAuthenticationOperation, to_pointer_authentication_operation,
};
#[cfg(verus_keep_ghost)]
use crate::scalable::decoded_scalable;
use crate::scalable::{ScalableOperation, simulate_scalable, to_scalable_operation};
#[cfg(verus_keep_ghost)]
use crate::simd::decoded_vector;
use crate::simd::{VectorOperation, to_vector_operation};
use crate::step::simulate_stated;
#[cfg(verus_keep_ghost)]
use crate::sve_remaining::decoded_remaining;
use crate::sve_remaining::{RemainingOperation, simulate_remaining, to_remaining_operation};
#[cfg(verus_keep_ghost)]
use crate::sve_remaining_floating_point::decoded_remaining_floating_point;
#[cfg(verus_keep_ghost)]
use crate::sve_remaining_integer::decoded_remaining_integer;
use crate::{Exception, Instruction, Processor};

vstd::prelude::verus! {

/// An instruction whose manual leaves no choice, so its documented behavior is its only one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct DocumentedInstruction(Instruction<Infallible>);

impl DocumentedInstruction {
    /// The listed instruction this documented instruction is.
    pub closed spec fn listed(self) -> Instruction<Infallible> {
        self.0
    }

    pub const fn instruction(self) -> (instruction: Instruction<Infallible>)
        ensures
            instruction == self.listed(),
    {
        self.0
    }
}

/// What the skeleton of each class computes for one instruction.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DocumentedOperation {
    Integer(IntegerOperation),
    Branch(BranchOperation),
    FloatingPoint(FloatingPointOperation),
    Vector(VectorOperation),
    PointerAuthentication(PointerAuthenticationOperation),
    AdvancedSimd(AdvancedSimdOperation),
    /// An SVE instruction of `scalable`.
    Scalable(ScalableOperation),
    /// An SVE instruction of `sve_remaining`.
    ScalableRemaining(RemainingOperation),
    Cryptography(CryptographyOperation),
    MemoryTagging(TagOperation),
    /// A hint or barrier, which changes nothing a single instruction's state shows.
    NoOperation,
    /// Undefined at EL0 whatever its operands.
    Undefined,
    /// SVC: raises the supervisor call its immediate names.
    SupervisorCall,
}

} // verus!

/// The hints and barriers whose effect a single instruction's state does not show, CLREX, which only opens the exclusive
/// monitor, and the instructions undefined at EL0, none for every other instruction:
/// - Linux leaves SCTLR_EL1.nTWE set, so WFE runs at EL0; it waits for an event or completes at once;
/// - CHKFEAT is a hint: no feature it checks is turned on for the program, so it leaves X16 as it is;
/// - RPRFM is a range prefetch, whose effect a single instruction's state does not show;
/// - [PACM](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/PACM--Pointer-authentication-modifier-)
///   sets PSTATE.PACM only where IsPACMEnabled(), which SCTLR2_EL1.EnPACM0 clear makes false;
/// - SRLS and SLBND of [FEAT_RLCS](https://developer.arm.com/documentation/109697/2026_09/Feature-descriptions/The-Armv9-8-architecture-extension)
///   only scope the ordering of releases.
macro_rules! system_table {
    ($instruction:expr) => {
        match $instruction {
            Instruction::Nop => Some(DocumentedOperation::NoOperation),
            Instruction::Yield => Some(DocumentedOperation::NoOperation),
            Instruction::Sev => Some(DocumentedOperation::NoOperation),
            Instruction::Sevl => Some(DocumentedOperation::NoOperation),
            Instruction::Dgh => Some(DocumentedOperation::NoOperation),
            Instruction::Csdb => Some(DocumentedOperation::NoOperation),
            Instruction::Esb => Some(DocumentedOperation::NoOperation),
            Instruction::Psb => Some(DocumentedOperation::NoOperation),
            Instruction::Tsb => Some(DocumentedOperation::NoOperation),
            Instruction::Gcsb => Some(DocumentedOperation::NoOperation),
            Instruction::Clrbhb => Some(DocumentedOperation::NoOperation),
            Instruction::Stshh => Some(DocumentedOperation::NoOperation),
            Instruction::Shuh => Some(DocumentedOperation::NoOperation),
            Instruction::Stcph => Some(DocumentedOperation::NoOperation),
            Instruction::Bti => Some(DocumentedOperation::NoOperation),
            Instruction::Isb => Some(DocumentedOperation::NoOperation),
            Instruction::Dsb => Some(DocumentedOperation::NoOperation),
            Instruction::Dmb => Some(DocumentedOperation::NoOperation),
            Instruction::Sb => Some(DocumentedOperation::NoOperation),
            Instruction::Clrex => Some(DocumentedOperation::NoOperation),
            Instruction::Wfe => Some(DocumentedOperation::NoOperation),
            Instruction::Chkfeat => Some(DocumentedOperation::NoOperation),
            Instruction::Rprfm => Some(DocumentedOperation::NoOperation),
            Instruction::Pacm => Some(DocumentedOperation::NoOperation),
            Instruction::SrlsHiHints => Some(DocumentedOperation::NoOperation),
            Instruction::SlbndHiHints => Some(DocumentedOperation::NoOperation),
            Instruction::Svc => Some(DocumentedOperation::SupervisorCall),
            Instruction::Udf => Some(DocumentedOperation::Undefined),
            Instruction::Hvc => Some(DocumentedOperation::Undefined),
            Instruction::Smc => Some(DocumentedOperation::Undefined),
            Instruction::Hlt => Some(DocumentedOperation::Undefined),
            Instruction::Dcps1 => Some(DocumentedOperation::Undefined),
            Instruction::Dcps2 => Some(DocumentedOperation::Undefined),
            Instruction::Dcps3 => Some(DocumentedOperation::Undefined),
            Instruction::Eret => Some(DocumentedOperation::Undefined),
            Instruction::Drps => Some(DocumentedOperation::Undefined),
            _ => None,
        }
    };
}

verus! {

/// What the hint CRm<11:8>:op2<7:5> of 11010101000000110010<31:12> and 11111<4:0> is: NOP (0000:000), YIELD (001), WFE
/// (010), SEV (100), SEVL (101), DGH (110); ESB (0010:000), PSB (001), TSB (010), GCSB (011), CSDB (100), CLRBHB (110);
/// BTI (0100:xx0), PACM (0100:111); CHKFEAT (0101:000); STSHH (0110:00x), SHUH (01x), STCPH (100), SRLS (11x); SLBND
/// (0111:000). XPACLRI (0000:111), WFI (0000:011) and the pointer authentication hints are none.
pub open spec fn hint_is_documented(fixed: FixedBits) -> bool {
    if fixed.holds(11, 8, 0b0000) {
        fixed.holds(7, 5, 0b000) || fixed.holds(7, 5, 0b001) || fixed.holds(7, 5, 0b010) || fixed.holds(7, 5, 0b100)
            || fixed.holds(7, 5, 0b101) || fixed.holds(7, 5, 0b110)
    } else if fixed.holds(11, 8, 0b0010) {
        fixed.holds(7, 5, 0b000) || fixed.holds(7, 5, 0b001) || fixed.holds(7, 5, 0b010) || fixed.holds(7, 5, 0b011)
            || fixed.holds(7, 5, 0b100) || fixed.holds(7, 5, 0b110)
    } else if fixed.holds(11, 8, 0b0100) {
        fixed.holds(5, 5, 0) || fixed.holds(7, 5, 0b111)
    } else if fixed.holds(11, 8, 0b0101) {
        fixed.holds(7, 5, 0b000)
    } else if fixed.holds(11, 8, 0b0110) {
        fixed.holds(7, 6, 0b00) || fixed.holds(7, 6, 0b01) || fixed.holds(7, 5, 0b100) || fixed.holds(7, 6, 0b11)
    } else {
        fixed.holds(11, 5, 0b0111_000)
    }
}

/// What Arm's decode gives every encoding with these fixed bits, from the
/// [A64 encoding index](https://developer.arm.com/documentation/ddi0602/latest/Index-by-Encoding): the hints above;
/// barriers, 11010101000000110011<31:12>, CRm<11:8>, op2<7:5>, 11111<4:0>: CLREX (010), DSB (100), DMB (101), ISB (110),
/// SB (111); RPRFM, PRFM (register) 11111000101<31:21> with option<14> 1, 10<11:10> and Rt<4:3> 11; exception generation,
/// 11010100<31:24>, opc<23:21>, op2 000<4:2>, LL<1:0>: SVC (000, 01) a supervisor call, and HVC (000, 10), SMC (000, 11),
/// HLT (010, 00), DCPS1 to DCPS3 (101, 01 to 11) undefined at EL0; UDF (0000000000000000<31:16>), ERET (0xD69F03E0) and
/// DRPS (0xD6BF03E0) undefined; none for every other encoding.
// VERUS: opaque, so that a proof about the table never unfolds the decode of a symbolic instruction's bits; Verus's
// interpreter evaluates it all the same.
#[verifier::opaque]
pub open spec fn decoded_system(fixed: FixedBits) -> Option<DocumentedOperation> {
    if fixed.holds(31, 12, 0b1101_0101_0000_0011_0010) && fixed.holds(4, 0, 0b11111) && hint_is_documented(fixed) {
        Some(DocumentedOperation::NoOperation)
    } else if fixed.holds(31, 12, 0b1101_0101_0000_0011_0011) && fixed.holds(4, 0, 0b11111) && (fixed.holds(7, 5, 0b010)
        || fixed.holds(7, 5, 0b100) || fixed.holds(7, 5, 0b101) || fixed.holds(7, 5, 0b110) || fixed.holds(7, 5, 0b111)) {
        Some(DocumentedOperation::NoOperation)
    } else if fixed.holds(31, 21, 0b1111_1000_101) && fixed.holds(14, 14, 1) && fixed.holds(11, 10, 0b10) && fixed.holds(
        4,
        3,
        0b11,
    ) {
        Some(DocumentedOperation::NoOperation)
    } else if fixed.holds(31, 24, 0b1101_0100) && fixed.holds(4, 2, 0) {
        if fixed.holds(23, 21, 0b000) && fixed.holds(1, 0, 0b01) {
            Some(DocumentedOperation::SupervisorCall)
        } else if (fixed.holds(23, 21, 0b000) && (fixed.holds(1, 0, 0b10) || fixed.holds(1, 0, 0b11))) || (fixed.holds(
            23,
            21,
            0b010,
        ) && fixed.holds(1, 0, 0b00)) || (fixed.holds(23, 21, 0b101) && !fixed.holds(1, 0, 0b00) && fixed.field(1, 0)
            is Some) {
            Some(DocumentedOperation::Undefined)
        } else {
            None
        }
    } else if fixed.holds(31, 16, 0) || fixed.holds(31, 0, 0xD69F_03E0) || fixed.holds(31, 0, 0xD6BF_03E0) {
        Some(DocumentedOperation::Undefined)
    } else {
        None
    }
}

/// Whether the table gives the instruction the operation Arm's decode gives its fixed bits.
spec fn is_system_decoded() -> spec_fn(Instruction<Infallible>, FixedBits) -> bool {
    |instruction: Instruction<Infallible>, fixed: FixedBits| system_table!(instruction) == decoded_system(fixed)
}

/// The table gives every instruction the operation Arm's decode gives its fixed bits: Verus's interpreter evaluates both
/// for every listed variant with its fixed bits.
proof fn lemma_system_table(instruction: Instruction<Infallible>)
    ensures
        system_table!(instruction) == decoded_system(fixed_bits(instruction)),
{
    // VERUS: Verus's interpreter gives each evaluation the same time, too little for every listed variant at once, so
    // each of the list's parts is evaluated alone, revealed only there.
    assert(holds_of_listed_part_0(is_system_decoded())) by {
        reveal(holds_of_listed_part_0);
        assert(holds_of_listed_part_0(is_system_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_1(is_system_decoded())) by {
        reveal(holds_of_listed_part_1);
        assert(holds_of_listed_part_1(is_system_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_2(is_system_decoded())) by {
        reveal(holds_of_listed_part_2);
        assert(holds_of_listed_part_2(is_system_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_3(is_system_decoded())) by {
        reveal(holds_of_listed_part_3);
        assert(holds_of_listed_part_3(is_system_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_4(is_system_decoded())) by {
        reveal(holds_of_listed_part_4);
        assert(holds_of_listed_part_4(is_system_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_5(is_system_decoded())) by {
        reveal(holds_of_listed_part_5);
        assert(holds_of_listed_part_5(is_system_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_6(is_system_decoded())) by {
        reveal(holds_of_listed_part_6);
        assert(holds_of_listed_part_6(is_system_decoded())) by (compute_only);
    }
    assert(holds_of_listed_part_7(is_system_decoded())) by {
        reveal(holds_of_listed_part_7);
        assert(holds_of_listed_part_7(is_system_decoded())) by (compute_only);
    }
    assert(is_system_decoded()(Instruction::MrsCtrEl0, CACHE_TYPE_READ)) by (compute_only);
    if instruction is LevelSpecific {
        assert(decoded_system(FixedBits { mask: 0, value: 0 }) is None) by (compute_only);
    } else {
        lemma_every_instruction(is_system_decoded(), instruction);
    }
}

/// The hints and barriers whose effect a single instruction's state does not show, CLREX, SVC and the instructions
/// undefined at EL0, none for every other instruction.
const fn to_system_operation(instruction: Instruction<Infallible>) -> (operation: Option<DocumentedOperation>)
    ensures
        operation == decoded_system(fixed_bits(instruction)),
{
    proof {
        lemma_system_table(instruction);
    }
    system_table!(instruction)
}

/// The operation Arm's decode gives these fixed bits, asking the families in the order `to_documented_operation` does.
pub open spec fn decoded_documented(fixed: FixedBits) -> Option<DocumentedOperation> {
    match decoded_integer(fixed) {
        Some(operation) => Some(DocumentedOperation::Integer(operation)),
        None => match decoded_branch(fixed) {
            Some(operation) => Some(DocumentedOperation::Branch(operation)),
            None => match decoded_floating_point(fixed) {
                Some(operation) => Some(DocumentedOperation::FloatingPoint(operation)),
                None => match decoded_vector(fixed) {
                    Some(operation) => Some(DocumentedOperation::Vector(operation)),
                    None => match decoded_pointer_authentication(fixed) {
                        Some(operation) => Some(DocumentedOperation::PointerAuthentication(operation)),
                        None => match decoded_advanced_simd(fixed) {
                            Some(operation) => Some(DocumentedOperation::AdvancedSimd(operation)),
                            None => match decoded_scalable(fixed) {
                                Some(operation) => Some(DocumentedOperation::Scalable(operation)),
                                None => match decoded_remaining(fixed) {
                                    Some(operation) => Some(DocumentedOperation::ScalableRemaining(operation)),
                                    None => match decoded_cryptography(fixed) {
                                        Some(operation) => Some(DocumentedOperation::Cryptography(operation)),
                                        None => match decoded_tag_operation(fixed) {
                                            Some(operation) => Some(DocumentedOperation::MemoryTagging(operation)),
                                            None => decoded_system(fixed),
                                        },
                                    },
                                },
                            },
                        },
                    },
                },
            },
        },
    }
}

/// One where the family's decode gives these fixed bits an operation, else none.
pub open spec fn decides(operation_given: bool) -> nat {
    if operation_given { 1 } else { 0 }
}

/// How many of the eleven families' decodes give these fixed bits an operation.
pub open spec fn deciding_families(fixed: FixedBits) -> nat {
    decides(decoded_integer(fixed) is Some) + decides(decoded_branch(fixed) is Some)
        + decides(decoded_floating_point(fixed) is Some) + decides(decoded_vector(fixed) is Some)
        + decides(decoded_pointer_authentication(fixed) is Some) + decides(decoded_advanced_simd(fixed) is Some)
        + decides(decoded_scalable(fixed) is Some) + decides(decoded_remaining(fixed) is Some)
        + decides(decoded_cryptography(fixed) is Some) + decides(decoded_tag_operation(fixed) is Some)
        + decides(decoded_system(fixed) is Some)
}

/// Whether at most one family's decode gives the fixed bits an operation.
spec fn is_decided_by_at_most_one_family() -> spec_fn(Instruction<Infallible>, FixedBits) -> bool {
    |instruction: Instruction<Infallible>, fixed: FixedBits| deciding_families(fixed) <= 1
}

/// The families are disjoint: at most one family's decode gives an instruction's fixed bits an operation, so the order in
/// which `decoded_documented` asks them decides nothing. Verus's interpreter evaluates every family for every listed
/// variant.
pub proof fn lemma_families_are_disjoint(instruction: Instruction<Infallible>)
    ensures
        deciding_families(fixed_bits(instruction)) <= 1,
{
    // VERUS: each family's decode is opaque, so that no other proof unfolds it; this one evaluates them all.
    reveal(decoded_integer);
    reveal(decoded_branch);
    reveal(decoded_floating_point);
    reveal(decoded_vector);
    reveal(decoded_pointer_authentication);
    reveal(decoded_advanced_simd);
    reveal(decoded_scalable);
    reveal(decoded_remaining_integer);
    reveal(decoded_remaining_floating_point);
    reveal(decoded_cryptography);
    reveal(decoded_tag_operation);
    assert(holds_of_listed_part_0(is_decided_by_at_most_one_family())) by (compute_only);
    assert(holds_of_listed_part_1(is_decided_by_at_most_one_family())) by (compute_only);
    assert(holds_of_listed_part_2(is_decided_by_at_most_one_family())) by (compute_only);
    assert(holds_of_listed_part_3(is_decided_by_at_most_one_family())) by (compute_only);
    assert(holds_of_listed_part_4(is_decided_by_at_most_one_family())) by (compute_only);
    assert(holds_of_listed_part_5(is_decided_by_at_most_one_family())) by (compute_only);
    assert(holds_of_listed_part_6(is_decided_by_at_most_one_family())) by (compute_only);
    assert(holds_of_listed_part_7(is_decided_by_at_most_one_family())) by (compute_only);
    assert(is_decided_by_at_most_one_family()(Instruction::MrsCtrEl0, CACHE_TYPE_READ)) by (compute_only);
    if instruction is LevelSpecific {
        assert(deciding_families(FixedBits { mask: 0, value: 0 }) <= 1) by (compute_only);
    } else {
        lemma_every_instruction(is_decided_by_at_most_one_family(), instruction);
    }
}

/// The operation the families' decodes give these fixed bits, asked in the reverse of `decoded_documented`'s order.
pub open spec fn decoded_documented_in_reverse(fixed: FixedBits) -> Option<DocumentedOperation> {
    match decoded_system(fixed) {
        Some(operation) => Some(operation),
        None => match decoded_tag_operation(fixed) {
            Some(operation) => Some(DocumentedOperation::MemoryTagging(operation)),
            None => match decoded_cryptography(fixed) {
                Some(operation) => Some(DocumentedOperation::Cryptography(operation)),
                None => match decoded_remaining(fixed) {
                    Some(operation) => Some(DocumentedOperation::ScalableRemaining(operation)),
                    None => match decoded_scalable(fixed) {
                        Some(operation) => Some(DocumentedOperation::Scalable(operation)),
                        None => match decoded_advanced_simd(fixed) {
                            Some(operation) => Some(DocumentedOperation::AdvancedSimd(operation)),
                            None => match decoded_pointer_authentication(fixed) {
                                Some(operation) => Some(DocumentedOperation::PointerAuthentication(operation)),
                                None => match decoded_vector(fixed) {
                                    Some(operation) => Some(DocumentedOperation::Vector(operation)),
                                    None => match decoded_floating_point(fixed) {
                                        Some(operation) => Some(DocumentedOperation::FloatingPoint(operation)),
                                        None => match decoded_branch(fixed) {
                                            Some(operation) => Some(DocumentedOperation::Branch(operation)),
                                            None => match decoded_integer(fixed) {
                                                Some(operation) => Some(DocumentedOperation::Integer(operation)),
                                                None => None,
                                            },
                                        },
                                    },
                                },
                            },
                        },
                    },
                },
            },
        },
    }
}

/// The order in which the families are asked decides nothing: asked in reverse, they give every instruction the same
/// operation.
pub proof fn lemma_order_decides_nothing(instruction: Instruction<Infallible>)
    ensures
        decoded_documented(fixed_bits(instruction)) == decoded_documented_in_reverse(fixed_bits(instruction)),
{
    lemma_families_are_disjoint(instruction);
}

/// Whether the fixed bits of a load or store are given no documented operation.
spec fn is_load_store_undocumented() -> spec_fn(Instruction<Infallible>, FixedBits) -> bool {
    |instruction: Instruction<Infallible>, fixed: FixedBits|
        decoded_load_store(fixed) is Some ==> decoded_documented(fixed) is None
}

/// No family of `decoded_documented` gives a load or store's fixed bits an operation: its step is the load and store
/// relation's alone. Verus's interpreter evaluates every family for every listed variant.
pub proof fn lemma_load_store_is_undocumented(instruction: Instruction<Infallible>)
    requires
        decoded_load_store(fixed_bits(instruction)) is Some,
    ensures
        decoded_documented(fixed_bits(instruction)) is None,
{
    // VERUS: each family's decode is opaque, so that no other proof unfolds it; this one evaluates them all.
    reveal(decoded_load_store);
    reveal(decoded_integer);
    reveal(decoded_branch);
    reveal(decoded_floating_point);
    reveal(decoded_vector);
    reveal(decoded_pointer_authentication);
    reveal(decoded_advanced_simd);
    reveal(decoded_scalable);
    reveal(decoded_remaining_integer);
    reveal(decoded_remaining_floating_point);
    reveal(decoded_cryptography);
    reveal(decoded_tag_operation);
    reveal(decoded_system);
    assert(holds_of_listed_part_0(is_load_store_undocumented())) by (compute_only);
    assert(holds_of_listed_part_1(is_load_store_undocumented())) by (compute_only);
    assert(holds_of_listed_part_2(is_load_store_undocumented())) by (compute_only);
    assert(holds_of_listed_part_3(is_load_store_undocumented())) by (compute_only);
    assert(holds_of_listed_part_4(is_load_store_undocumented())) by (compute_only);
    assert(holds_of_listed_part_5(is_load_store_undocumented())) by (compute_only);
    assert(holds_of_listed_part_6(is_load_store_undocumented())) by (compute_only);
    assert(holds_of_listed_part_7(is_load_store_undocumented())) by (compute_only);
    assert(is_load_store_undocumented()(Instruction::MrsCtrEl0, CACHE_TYPE_READ)) by (compute_only);
    if instruction is LevelSpecific {
        assert(decoded_load_store(FixedBits { mask: 0, value: 0 }) is None) by (compute_only);
    } else {
        lemma_every_instruction(is_load_store_undocumented(), instruction);
    }
}

/// The operation of each modeled instruction whose manual leaves no choice, none for every other instruction.
pub const fn to_documented_operation(instruction: Instruction<Infallible>) -> (operation: Option<DocumentedOperation>)
    ensures
        operation == decoded_documented(fixed_bits(instruction)),
{
    match to_integer_operation(instruction) {
        Some(operation) => Some(DocumentedOperation::Integer(operation)),
        None => match to_branch_operation(instruction) {
            Some(operation) => Some(DocumentedOperation::Branch(operation)),
            None => match to_floating_point_operation(instruction) {
                Some(operation) => Some(DocumentedOperation::FloatingPoint(operation)),
                None => match to_vector_operation(instruction) {
                    Some(operation) => Some(DocumentedOperation::Vector(operation)),
                    None => match to_pointer_authentication_operation(instruction) {
                        Some(operation) => Some(DocumentedOperation::PointerAuthentication(operation)),
                        None => match to_advanced_simd_operation(instruction) {
                            Some(operation) => Some(DocumentedOperation::AdvancedSimd(operation)),
                            None => match to_scalable_operation(instruction) {
                                Some(operation) => Some(DocumentedOperation::Scalable(operation)),
                                None => match to_remaining_operation(instruction) {
                                    Some(operation) => Some(DocumentedOperation::ScalableRemaining(operation)),
                                    None => match to_cryptography_operation(instruction) {
                                        Some(operation) => Some(DocumentedOperation::Cryptography(operation)),
                                        None => match to_tag_operation(instruction) {
                                            Some(operation) => Some(DocumentedOperation::MemoryTagging(operation)),
                                            None => to_system_operation(instruction),
                                        },
                                    },
                                },
                            },
                        },
                    },
                },
            },
        },
    }
}

} // verus!

/// What the instruction reads beyond the operands of its syntax; nothing for an instruction that is not documented.
pub const fn to_implicit_inputs(instruction: Instruction<Infallible>) -> ImplicitInputs {
    match to_documented_operation(instruction) {
        Some(DocumentedOperation::Integer(operation)) => operation.to_implicit_inputs(),
        Some(DocumentedOperation::Branch(operation)) => ImplicitInputs {
            condition_flags: operation.reads_condition_flags(),
            destination: false,
            program_counter: operation.links(),
            floating_point_control: false,
        },
        Some(DocumentedOperation::FloatingPoint(operation)) => ImplicitInputs {
            condition_flags: operation.reads_condition_flags(),
            destination: false,
            program_counter: false,
            floating_point_control: operation.reads_control(),
        },
        // XPACI and XPACD strip the register they write.
        Some(DocumentedOperation::PointerAuthentication(operation)) => ImplicitInputs {
            condition_flags: false,
            destination: matches!(operation, PointerAuthenticationOperation::Strip),
            program_counter: false,
            floating_point_control: false,
        },
        Some(DocumentedOperation::AdvancedSimd(operation)) => ImplicitInputs {
            condition_flags: false,
            destination: false,
            program_counter: false,
            floating_point_control: operation.reads_control(),
        },
        Some(
            DocumentedOperation::Vector(_)
            | DocumentedOperation::Scalable(_)
            | DocumentedOperation::ScalableRemaining(_)
            | DocumentedOperation::Cryptography(_)
            | DocumentedOperation::MemoryTagging(_)
            | DocumentedOperation::NoOperation
            | DocumentedOperation::Undefined
            | DocumentedOperation::SupervisorCall,
        )
        | None => ImplicitInputs {
            condition_flags: false,
            destination: false,
            program_counter: false,
            floating_point_control: false,
        },
    }
}

/// Whether the instruction may write NZCV, whatever it reads: a documented instruction by its operation, an SVE
/// instruction of `sve` by its predicate operation; false for every other instruction.
pub fn writes_condition_flags(instruction: Instruction<Infallible>) -> bool {
    use crate::floating_point::FloatingPointOperation as F;
    use crate::integer::FlagSetting::Sets;
    use IntegerOperation as I;
    if let Some(scalable) = crate::sve::to_scalable_instruction(instruction) {
        return matches!(
            scalable.operation,
            crate::sve::ScalableOperation::Predicate(operation) if predicate_writes_condition_flags(operation)
        );
    }
    matches!(
        to_documented_operation(instruction),
        Some(DocumentedOperation::Integer(
            I::Add(Sets)
                | I::Subtract(Sets)
                | I::AddWithCarry(Sets)
                | I::SubtractWithCarry(Sets)
                | I::And(Sets)
                | I::AndNot(Sets)
                | I::ConditionalCompare(_)
                | I::RotateMaskInsertFlags
                | I::SetFlags { .. }
                | I::InvertCarry
                | I::ConvertFlagsToExternalFormat
                | I::ConvertFlagsFromExternalFormat
        )) | Some(DocumentedOperation::FloatingPoint(
            F::Compare { .. } | F::ConditionalCompare { .. } | F::ConvertToJavaScriptInteger
        )) | Some(DocumentedOperation::MemoryTagging(
            TagOperation::SubtractPointer { sets_flags: true }
        ))
    )
}

/// Whether an SVE predicate operation writes NZCV, as its Execute pseudocode assigns PSTATE.[N,Z,C,V] or, for CTERMEQ
/// and CTERMNE, PSTATE.N and PSTATE.V: the forms that set flags, PTEST, PFIRST, PNEXT, the WHILE forms, the compares,
/// MATCH and NMATCH.
const fn predicate_writes_condition_flags(operation: crate::sve::PredicateOperation) -> bool {
    use crate::sve::PredicateOperation as P;
    match operation {
        P::True { sets_flags }
        | P::Logic { sets_flags, .. }
        | P::Break { sets_flags, .. }
        | P::ReadFirstFault { sets_flags, .. } => sets_flags,
        P::Test
        | P::First
        | P::Next
        | P::While(_)
        | P::WhileFree { .. }
        | P::Terminate { .. }
        | P::Compare { .. }
        | P::Match { .. } => true,
        P::False | P::Permute(_) | P::WriteFirstFault | P::SetFirstFault | P::Count => false,
    }
}

impl DocumentedInstruction {
    /// None for an instruction that is not modeled or whose manual leaves a choice.
    pub const fn new(instruction: Instruction<Infallible>) -> Option<Self> {
        match (
            to_documented_operation(instruction),
            instruction.to_record(),
        ) {
            (Some(_), Some(_)) => Some(Self(instruction)),
            _ => None,
        }
    }

    /// Applies the instruction encoded in the word and returns where the next instruction is when it branches;
    /// changes nothing when it returns an exception.
    pub(crate) fn simulate<LevelSpecific>(
        self,
        processor: &mut Processor<LevelSpecific>,
        word: u32,
    ) -> Result<Option<u64>, Exception> {
        if let Some(outcome) = simulate_stated(self.0, processor, word) {
            return outcome;
        }
        let (Some(operation), Some(record)) = (to_documented_operation(self.0), self.0.to_record())
        else {
            unreachable!("`new` makes only listed instructions with an operation");
        };
        match operation {
            DocumentedOperation::FloatingPoint(operation) => {
                simulate_floating_point(processor, word, record.operands, operation).map(|()| None)
            }
            DocumentedOperation::AdvancedSimd(operation) => {
                simulate_advanced_simd(processor, word, operation).map(|()| None)
            }
            DocumentedOperation::Scalable(operation) => {
                simulate_scalable(processor, word, operation).map(|()| None)
            }
            DocumentedOperation::ScalableRemaining(operation) => {
                simulate_remaining(processor, word, operation).map(|()| None)
            }
            DocumentedOperation::MemoryTagging(operation) => {
                simulate_tag_operation(processor, word, operation).map(|()| None)
            }
            DocumentedOperation::Integer(_)
            | DocumentedOperation::Branch(_)
            | DocumentedOperation::PointerAuthentication(_)
            | DocumentedOperation::NoOperation
            | DocumentedOperation::Undefined
            | DocumentedOperation::SupervisorCall
            | DocumentedOperation::Cryptography(_)
            | DocumentedOperation::Vector(_) => {
                unreachable!(
                    "`simulate_stated` simulates every operation whose simulation is proven"
                )
            }
        }
    }
}
