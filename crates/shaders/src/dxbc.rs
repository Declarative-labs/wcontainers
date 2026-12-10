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
