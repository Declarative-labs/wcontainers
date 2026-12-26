//! dxbc-spirv's intermediate form, read from its serialised token form (its `ir/ir.md`, "Serialization").
//! The numbers come from dxbc-spirv's own enums (`ir/ir.h`), through build.rs.

use alloc::string::String;
use alloc::vec::Vec;

/// One instruction. Its id is its index in [`Ir::ops`] plus one; id 0 is null.
#[derive(Clone, Debug)]
pub struct Op {
    pub code: u16,
    pub flags: u8,
    pub ty: Ty,
    /// Operands naming other instructions, by id (0 for null).
    pub refs: Vec<u32>,
    /// Literal operands, after the references.
    pub lits: Vec<u64>,
}

/// A return type: arrays of a struct of scalars or vectors. One member is a plain scalar or vector;
/// none is void.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ty {
    /// Element counts, innermost first; a last count of zero is an unbounded array.
    pub dims: Vec<u32>,
    pub members: Vec<Basic>,
}

/// A scalar type and a vector size (1 to 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Basic {
    pub scalar: u8,
    pub size: u8,
}

impl Ty {
    pub fn is_void(&self) -> bool {
        self.members.is_empty()
    }
    /// The single scalar or vector of a type without arrays and with one member.
    pub fn basic(&self) -> Option<Basic> {
        (self.dims.is_empty() && self.members.len() == 1).then(|| self.members[0])
    }
}

/// The places of a resource declaration's literals, in the order dxbc-spirv's `DclSrv` and `DclUav`
/// take them.
pub mod resource_literal {
    pub const KIND: usize = 3;
    pub const UAV_FLAGS: usize = 4;
}

// dxbc-spirv's enums the lowering reads, and the C++ boundary's own (`ResourceClass`), as modules of
// constants written by build.rs from their headers.
include!(concat!(env!("OUT_DIR"), "/ir_codes.rs"));

/// A decoded shader.
#[derive(Debug)]
pub struct Ir {
    pub ops: Vec<Op>,
    /// Shader model 5.1, which only Direct3D 12 runs: resources are numbered by its rule.
    pub spaces: bool,
}

impl Ir {
    /// The instruction with id `id`; a null or out-of-range id is malformed IR.
    pub fn op(&self, id: u32) -> Result<&Op, crate::ConvertError> {
        (id as usize)
            .checked_sub(1)
            .and_then(|i| self.ops.get(i))
            .ok_or_else(|| crate::ConvertError::Malformed(alloc::format!("no instruction {id}")))
    }

    /// Reads the serialised token form, of a program whose resources are numbered by [`Ir::spaces`]' rule or not.
    pub fn decode(data: &[u8], spaces: bool) -> Option<Ir> {
        let mut r = Reader { data, at: 0 };
        let count = r.vle()? as usize;
        let mut ops = Vec::new();
        while r.at < data.len() {
            let id = ops.len() as u64 + 1;
            let token = r.vle()?;
            let operands = r.vle()? as usize;
            let ty = r.ty()?;
            let code = (token & 0x3ff) as u16;
            let flags = (token >> 10) as u8;
            let first_literal = first_literal(code, operands);
            let mut refs = Vec::new();
            for _ in 0..first_literal {
                let delta = r.vle()?;
                refs.push(if delta == 0 {
                    0
                } else {
                    u32::try_from(id.wrapping_sub(delta)).ok()?
                });
            }
            let mut lits = Vec::new();
            for _ in first_literal..operands {
                lits.push(r.vle()?);
            }
            ops.push(Op {
                code,
                flags,
                ty,
                refs,
                lits,
            });
        }
        (ops.len() == count).then_some(Ir { ops, spaces })
    }
}

/// The reference operands before the literals of instructions that take a fixed number of them.
mod references {
    /// A declaration, name, mode, derivative, rounding or pointer: the instruction it is of.
    pub const SUBJECT: usize = 1;
    /// A load: the buffer or pointer, and the address.
    pub const LOAD: usize = 2;
    /// A store: the buffer or pointer, the address and the value.
    pub const STORE: usize = 3;
    /// A gather: the descriptor, sampler, layer, coordinate, offset and depth value.
    pub const GATHER: usize = 6;
}

/// Where an instruction's literal operands start (`Op::getFirstLiteralOperandIndex`).
fn first_literal(code: u16, operands: usize) -> usize {
    use code::*;
    match code {
        CONSTANT
        | BARRIER
        | EMIT_VERTEX
        | EMIT_PRIMITIVE
        | ROV_SCOPED_LOCK_BEGIN
        | ROV_SCOPED_LOCK_END => 0,
        SEMANTIC
        | DEBUG_NAME
        | DEBUG_MEMBER_NAME
        | SET_CS_WORKGROUP_SIZE
        | SET_GS_INSTANCES
        | SET_GS_INPUT_PRIMITIVE
        | SET_GS_OUTPUT_VERTICES
        | SET_GS_OUTPUT_PRIMITIVE
        | SET_TESS_PRIMITIVE
        | SET_TESS_DOMAIN
        | SET_TESS_CONTROL_POINTS
        | SET_FP_MODE
        | DCL_INPUT
        | DCL_INPUT_BUILT_IN
        | DCL_OUTPUT
        | DCL_OUTPUT_BUILT_IN
        | DCL_SPEC_CONSTANT
        | DCL_PUSH_DATA
        | DCL_SAMPLER
        | DCL_CBV
        | DCL_SRV
        | DCL_UAV
        | DCL_XFB
        | DCL_INPUT_TARGET
        | DERIV_X
        | DERIV_Y
        | F_ROUND
        | POINTER
        | SCOPED_SWITCH_CASE => references::SUBJECT.min(operands),
        BUFFER_LOAD | MEMORY_LOAD => references::LOAD.min(operands),
        BUFFER_STORE | MEMORY_STORE => references::STORE.min(operands),
        ENTRY_POINT | LABEL | LDS_ATOMIC | BUFFER_ATOMIC | IMAGE_ATOMIC | COUNTER_ATOMIC
        | MEMORY_ATOMIC => operands.saturating_sub(1),
        IMAGE_GATHER => references::GATHER.min(operands),
        _ => operands,
    }
}

/// Decodes a string packed into literals, eight bytes each, low byte first, ended by a zero byte.
pub fn literal_string(lits: &[u64]) -> String {
    let mut s = String::new();
    'outer: for lit in lits {
        for i in 0..8 {
            let byte = (lit >> (8 * i)) as u8;
            if byte == 0 {
                break 'outer;
            }
            s.push(byte as char);
        }
    }
    s
}

struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    /// A variable-length token: the leading one bits of the first byte count the bytes that follow;
    /// big-endian, sign-extended.
    fn vle(&mut self) -> Option<u64> {
        let header = *self.data.get(self.at)?;
        let len = header.leading_ones() as usize;
        let bytes = self.data.get(self.at + 1..self.at + 1 + len)?;
        self.at += 1 + len;
        // The bits after the count and its zero, the first of them the sign; a count of seven leaves the
        // sign to the next byte, one of eight has no bits to extend.
        let first = match len {
            0..=6 => i64::from((header << (len + 1)) as i8 >> (len + 1)),
            7 => i64::from(bytes[0] as i8 >> 7),
            _ => 0,
        };
        let next = |value: u64, &byte: &u8| (value << u8::BITS) + u64::from(byte);
        Some(bytes.iter().fold(first.cast_unsigned(), next))
    }

    fn ty(&mut self) -> Option<Ty> {
        let header = self.vle()?;
        let dims = (header & 3) as usize;
        let members = (header >> 2) as usize;
        let mut ty = Ty::default();
        for _ in 0..dims {
            ty.dims.push(u32::try_from(self.vle()?).ok()?);
        }
        for _ in 0..members {
            let b = *self.data.get(self.at)?;
            self.at += 1;
            ty.members.push(Basic {
                scalar: b & 0x1f,
                size: (b >> 5) + 1,
            });
        }
        Some(ty)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens_decode_as_dxbc_spirv_encodes_them() {
        let mut r = Reader {
            data: &[0x05, 0x7f, 0x80, 0x80, 0xbf, 0xff, 0xc0, 0x01, 0x00],
            at: 0,
        };
        assert_eq!(r.vle(), Some(5));
        assert_eq!(r.vle(), Some(u64::MAX));
        assert_eq!(r.vle(), Some(0x80));
        assert_eq!(r.vle(), Some(u64::MAX));
        assert_eq!(r.vle(), Some(0x100));
    }

    /// The longest tokens: seven bytes after `0xfe` hold 56 bits, sign-extended from their top bit;
    /// eight after `0xff` hold all 64 (ir/ir.md, "Serialization": the leading ones count the bytes
    /// that follow, big-endian, signed).
    #[test]
    fn the_longest_tokens_hold_56_and_64_bits() {
        let mut r = Reader {
            data: &[
                0xfe, 0x80, 0, 0, 0, 0, 0, 1, 0xfe, 0, 0, 0, 0, 0, 0, 5, 0xff, 0x12, 0x34, 0x56,
                0x78, 0x9a, 0xbc, 0xde, 0xf0,
            ],
            at: 0,
        };
        assert_eq!(r.vle(), Some(0xff80_0000_0000_0001));
        assert_eq!(r.vle(), Some(5));
        assert_eq!(r.vle(), Some(0x1234_5678_9abc_def0));
        assert_eq!(r.vle(), None);
    }

    /// An instruction's opcode token holds the opcode in its low 10 bits and the flags in the 8
    /// above, and a type's member byte the scalar type in its low 5 bits and the vector size less
    /// one in the 2 above (dxbc-spirv's ir/ir.md, "Serialization"): one instruction of opcode 0x3ff
    /// with flags 0x81 (a three-byte token, 0x207ff) returning a 4-vector of scalar type 18.
    #[test]
    fn an_instructions_tokens_give_their_fields_where_dxbc_spirv_puts_them() {
        let ir = Ir::decode(&[0x01, 0xc2, 0x07, 0xff, 0x00, 0x04, 0x72], false)
            .expect("one instruction");
        assert_eq!(ir.ops.len(), 1);
        let op = &ir.ops[0];
        assert_eq!((op.code, op.flags), (0x3ff, 0x81));
        assert_eq!(
            op.ty.members,
            [Basic {
                scalar: 18,
                size: 4
            }]
        );
        assert!(op.ty.dims.is_empty() && op.refs.is_empty() && op.lits.is_empty());
    }

    /// The first token counts the instructions that follow: a form holding one instruction under a
    /// count of zero or two is no form.
    #[test]
    fn the_instruction_count_must_match_the_instructions() {
        let one = [0xc2, 0x07, 0xff, 0x00, 0x04, 0x72];
        for (count, whole) in [(0, false), (1, true), (2, false)] {
            let mut bytes = alloc::vec![count];
            bytes.extend(one);
            assert_eq!(Ir::decode(&bytes, false).is_some(), whole, "{count}");
        }
    }

    /// A count of instructions or of operands far past the bytes given is no form, and nothing is
    /// reserved for it: such a count once reserved memory up front, which aborts the process.
    #[test]
    fn counts_past_the_bytes_given_are_no_form() {
        let huge = [0xff, 0x00, 0x00, 0x10, 0x00, 0x00, 0x00, 0x00, 0x00];
        let one = [0xc2, 0x07, 0xff, 0x00, 0x04, 0x72];
        let mut bytes = huge.to_vec();
        bytes.extend(one);
        assert!(Ir::decode(&bytes, false).is_none());
        let mut bytes = alloc::vec![0x01, 0xc2, 0x07, 0xff];
        bytes.extend(huge);
        bytes.extend([0x00, 0x00]);
        assert!(Ir::decode(&bytes, false).is_none());
    }

    /// A non-negative token in the fewest bytes of the variable-length form.
    fn token(v: u64) -> Vec<u8> {
        match v {
            0..0x40 => alloc::vec![v as u8],
            0x40..0x2000 => alloc::vec![0x80 | (v >> 8) as u8, v as u8],
            _ => alloc::vec![0xc0 | (v >> 16) as u8, (v >> 8) as u8, v as u8],
        }
    }

    /// A load's operands are the buffer or pointer and the address, then its literals; a store's the
    /// buffer or pointer, the address and the value, then its literals (dxbc-spirv's
    /// `Op::getFirstLiteralOperandIndex`): each of the four with null references and the literal 4.
    #[test]
    fn loads_and_stores_take_their_references_before_their_literals() {
        for (op_code, references) in [
            (code::BUFFER_LOAD, 2),
            (code::MEMORY_LOAD, 2),
            (code::BUFFER_STORE, 3),
            (code::MEMORY_STORE, 3),
        ] {
            let mut bytes = token(1);
            bytes.extend(token(u64::from(op_code)));
            bytes.extend(token(references + 1));
            bytes.extend(token(0));
            bytes.extend((0..references).flat_map(|_| token(0)));
            bytes.extend(token(4));
            let ir = Ir::decode(&bytes, false).expect("one instruction");
            let op = &ir.ops[0];
            assert_eq!(op.code, op_code);
            assert_eq!(op.refs, alloc::vec![0; references as usize], "{op_code}");
            assert_eq!(op.lits, [4], "{op_code}");
        }
    }
}
