//! The call into dxbc-spirv (C++, through wcontainers-shader-converters).

use crate::ConvertError;
use crate::converters::{self, DXBC_TO_IR, Failure};
use crate::ir::{Ir, code};

/// DXBC to dxbc-spirv's legalised IR.
pub fn to_ir(dxbc: &[u8]) -> Result<Ir, ConvertError> {
    let [ir, declared] = converters::call(&DXBC_TO_IR, dxbc, converters::NO_SAMPLES).map_err(
        |(Failure::Refused(reason) | Failure::Ended(reason))| ConvertError::Rejected(reason),
    )?;
    let declared = converters::words(&declared);
    let ir = Ir::decode(&ir);
    let mut ir = ir.ok_or_else(|| ConvertError::Malformed("the IR did not decode".into()))?;
    declared_sizes(&mut ir, &declared);
    ir.spaces = crate::container::shader_model(dxbc) >= Some(DIRECT3D_12_NUMBERING);
    Ok(ir)
}

/// The first shader model whose resources Direct3D 12 numbers by register space.
const DIRECT3D_12_NUMBERING: (u32, u32) = (5, 1);

/// The largest constant buffer dxbc-spirv declares for one it cannot size.
const MAX_CONSTANTS: u32 = 4096;

/// dxbc-spirv declares every dynamically indexed constant buffer with 4096 vectors; WebGPU then requires
/// a 64 KiB binding. The bytecode's own declared size, which dxbc-spirv's parser reads as (space,
/// register, size) triples in `declared`, is what a program binds at least, so it is used.
fn declared_sizes(ir: &mut Ir, declared: &[u32]) {
    for op in ir.ops.iter_mut().filter(|op| op.code == code::DCL_CBV) {
        let at = (op.lits.first().copied(), op.lits.get(1).copied());
        let size = declared
            .as_chunks::<{ crate::dxil::TRIPLE }>()
            .0
            .iter()
            .find(|d| (Some(u64::from(d[0])), Some(u64::from(d[1]))) == at);
        if let (Some(&[_, _, size]), [dim]) = (size, &mut op.ty.dims[..])
            && *dim == MAX_CONSTANTS
            && size > 0
        {
            *dim = size.min(MAX_CONSTANTS);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ir::{Basic, Op, Ty};
    use alloc::vec::Vec;

    /// The container `bytes` with the words of its chunk `tag`, after the chunk's header, changed by
    /// `edit`, and its checksum made again.
    fn edited(bytes: &[u8], tag: &[u8; 4], edit: impl Fn(&mut [u32])) -> Vec<u8> {
        let mut bytes = bytes.to_vec();
        let at = bytes.windows(4).position(|w| w == tag).expect("the chunk");
        let word = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().expect("a word"));
        let size = word(at + 4) as usize;
        let mut words: Vec<u32> = (0..size / 4).map(|k| word(at + 8 + 4 * k)).collect();
        edit(&mut words);
        for (k, w) in words.into_iter().enumerate() {
            bytes[at + 8 + 4 * k..][..4].copy_from_slice(&w.to_le_bytes());
        }
        let digest = crate::container::checksum(&bytes);
        bytes[4..4 + digest.len()].copy_from_slice(&digest);
        bytes
    }

    /// Shader model 5.1 names a constant buffer by its range's number and gives its registers apart: the
    /// size of `cs_buffer_array`'s range 0, moved from registers 0 and 1 to 5 and 6, is declared for its
    /// first register, not for its number.
    #[test]
    fn a_ranges_size_is_declared_for_its_first_register() {
        let bytes = include_bytes!("../tests/own/cs_buffer_array.dxbc");
        let moved = edited(bytes, b"SHEX", |code| {
            // `dcl_constantbuffer CB0[0:1][1], dynamicIndexed, space=0`: number, first, last, size, space.
            assert_eq!(code[5..10], [0, 0, 1, 1, 0]);
            code[6] = 5;
            code[7] = 6;
        });
        let [_, declared] = converters::call(&DXBC_TO_IR, &moved, converters::NO_SAMPLES)
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(converters::words(&declared), [0, 5, 1]);
    }

    /// How often the IR of the Linux DXBC program `bytes` holds instruction `c`, and the components those
    /// give together.
    fn counted(bytes: &[u8], c: u16) -> (usize, u32) {
        let ir = to_ir(bytes).unwrap_or_else(|e| panic!("{e}"));
        let found: Vec<&Op> = ir.ops.iter().filter(|op| op.code == c).collect();
        let components = found.iter().flat_map(|op| &op.ty.members);
        (found.len(), components.map(|m| u32::from(m.size)).sum())
    }

    /// dxbc-spirv leaves no read that another makes needless: each buffer of `cs_not_equal`, one read in two
    /// places, has its descriptor loaded once; four words of a raw buffer and the first of them again are
    /// four words read (`cs_overlapping_loads`); and one of four rows chosen by comparing an index with
    /// theirs is read by the index, two rows in place of four (`cs_chosen_rows`).
    #[test]
    fn nothing_is_read_twice() {
        let descriptors = counted(
            include_bytes!("../tests/linux/cs_not_equal.dxbc"),
            code::DESCRIPTOR_LOAD,
        );
        assert_eq!(descriptors.0, 3);
        let words = counted(
            include_bytes!("../tests/linux/cs_overlapping_loads.dxbc"),
            code::BUFFER_LOAD,
        );
        assert_eq!(words.1, 4);
        let rows = counted(
            include_bytes!("../tests/linux/cs_chosen_rows.dxbc"),
            code::BUFFER_LOAD,
        );
        assert_eq!(rows, (2, 8));
    }

    /// A program dxbc-spirv does not convert is refused with the first error it reports, not with a warning
    /// before it or the error it ends with: `ps_textured` with its last instruction made of no words, and
    /// with that instruction, its fourteenth, made an `else` of no `if` after a read of an input its
    /// signature does not list, of which dxbc-spirv only warns.
    #[test]
    fn a_program_is_refused_with_the_first_error_reported() {
        let bytes = include_bytes!("../tests/own/ps_textured.dxbc");
        let refused = |bytes: &[u8]| match to_ir(bytes) {
            Err(ConvertError::Rejected(reason)) => reason,
            other => panic!("{other:?}"),
        };
        let cut = edited(bytes, b"SHEX", |code| {
            assert_eq!(code[66], 0x0100_003e, "ret");
            code[66] = 0x3e;
        });
        assert_eq!(refused(&cut), "Invalid instruction length:0");
        let unlisted = edited(bytes, b"ISGN", |signature| {
            // The second element's register, after a header of two words and an element of six.
            assert_eq!(signature[2 + 6 + 4], 1);
            signature[2 + 6 + 4] = 9;
        });
        assert!(to_ir(&unlisted).is_ok());
        let unopened = edited(&unlisted, b"SHEX", |code| code[66] = 0x0100_0012);
        assert_eq!(refused(&unopened), "Line 14: else");
    }

    /// A constant buffer declared at the largest size takes the size its bytecode declares for its
    /// own space and register: two buffers at one register of two spaces each take their own. A
    /// declared size above the largest is held to the largest, and a declared size of zero (none)
    /// leaves the largest.
    #[test]
    fn each_buffer_takes_the_size_declared_for_its_space_and_register() {
        let buffer = |space: u64| Op {
            code: code::DCL_CBV,
            flags: 0,
            ty: Ty {
                dims: alloc::vec![MAX_CONSTANTS],
                members: alloc::vec![Basic {
                    scalar: crate::ir::scalar::F32,
                    size: 4,
                }],
            },
            refs: alloc::vec![],
            lits: alloc::vec![space, 2],
        };
        let mut ir = Ir {
            ops: alloc::vec![buffer(0), buffer(1), buffer(2), buffer(3)],
            spaces: true,
        };
        declared_sizes(&mut ir, &[0, 2, 16, 1, 2, 64, 2, 2, 5000, 3, 2, 0]);
        let dims: alloc::vec::Vec<_> = ir.ops.iter().map(|op| op.ty.dims.clone()).collect();
        assert_eq!(dims, [[16], [64], [MAX_CONSTANTS], [MAX_CONSTANTS]]);
    }
}
