//! Integer and float widths WebGPU lacks. 16-bit integers (minimum precision, and native 16-bit
//! types) become 32-bit words holding the 16-bit value's bits with zeros above: a result that may
//! carry past 16 bits is masked, and an operand read as signed is sign-extended first, so every
//! value equals the 16-bit one; an instruction not listed here is refused, naming it. 64-bit types
//! are refused by name.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::vec::Vec;
use naga::Module;
use rspirv::binary::Assemble;
use rspirv::dr::{self, Instruction, Operand};
use spirv::{GlslStd450Op as GLOp, Op, StorageClass};

use super::staged::{self, Ids, id, literal};
use crate::ConvertError;

/// The bits of the narrow integers, and the mask keeping them.
const NARROW_BITS: u32 = u16::BITS;
const NARROW_MASK: u32 = u16::MAX as u32;
/// The width of the integers they become.
const WIDE_BITS: u32 = u32::BITS;
/// The width of the types WebGPU has no form for.
const DOUBLE_BITS: u32 = u64::BITS;

/// Results that may carry past 16 bits, masked after.
const CARRY: [Op; 16] = [
    Op::IAdd,
    Op::ISub,
    Op::IMul,
    Op::ShiftLeftLogical,
    Op::Not,
    Op::SNegate,
    Op::SDiv,
    Op::SRem,
    Op::SMod,
    Op::ShiftRightArithmetic,
    Op::BitFieldInsert,
    Op::BitFieldSExtract,
    Op::ConvertFToU,
    Op::ConvertFToS,
    Op::UConvert,
    Op::SConvert,
];
/// Instructions reading every value operand as signed.
const SIGNED: [Op; 9] = [
    Op::SDiv,
    Op::SRem,
    Op::SMod,
    Op::SLessThan,
    Op::SLessThanEqual,
    Op::SGreaterThan,
    Op::SGreaterThanEqual,
    Op::ConvertSToF,
    Op::SConvert,
];
/// Instructions reading only their first value operand as signed (the base; not the shift or the
/// bit range).
const SIGNED_BASE: [Op; 2] = [Op::ShiftRightArithmetic, Op::BitFieldSExtract];
/// Instructions for which bits with zeros above are the value as it is.
const KEEP: [Op; 35] = [
    Op::Load,
    Op::Store,
    Op::CopyObject,
    Op::Phi,
    Op::Select,
    Op::CompositeConstruct,
    Op::CompositeExtract,
    Op::CompositeInsert,
    Op::VectorShuffle,
    Op::VectorExtractDynamic,
    Op::VectorInsertDynamic,
    Op::BitwiseAnd,
    Op::BitwiseOr,
    Op::BitwiseXor,
    Op::IEqual,
    Op::INotEqual,
    Op::ULessThan,
    Op::ULessThanEqual,
    Op::UGreaterThan,
    Op::UGreaterThanEqual,
    Op::UDiv,
    Op::UMod,
    Op::ShiftRightLogical,
    Op::ConvertUToF,
    Op::BitCount,
    Op::BitFieldUExtract,
    Op::Variable,
    Op::AccessChain,
    Op::InBoundsAccessChain,
    Op::FunctionCall,
    Op::ReturnValue,
    Op::Function,
    Op::FunctionParameter,
    Op::FunctionEnd,
    Op::Undef,
];
/// Control flow, which takes a 16-bit selector's bits as they are.
const CONTROL: [Op; 11] = [
    Op::Label,
    Op::Branch,
    Op::BranchConditional,
    Op::Switch,
    Op::SelectionMerge,
    Op::LoopMerge,
    Op::Return,
    Op::Kill,
    Op::Unreachable,
    Op::Line,
    Op::NoLine,
];
/// The name the GLSL.std.450 extended instruction set is imported by.
const GLSL_STD_450: &str = "GLSL.std.450";
/// GLSL.std.450 instructions reading their operands as signed.
const GLSL_SIGNED: [GLOp; 6] = [
    GLOp::SAbs,
    GLOp::SSign,
    GLOp::SMin,
    GLOp::SMax,
    GLOp::SClamp,
    GLOp::FindSMsb,
];
/// GLSL.std.450 instructions whose results may carry past 16 bits (a sign-extended result, or -1).
const GLSL_CARRY: [GLOp; 8] = [
    GLOp::SAbs,
    GLOp::SSign,
    GLOp::SMin,
    GLOp::SMax,
    GLOp::SClamp,
    GLOp::FindILsb,
    GLOp::FindSMsb,
    GLOp::FindUMsb,
];
/// GLSL.std.450 instructions keeping bits with zeros above.
const GLSL_KEEP: [GLOp; 3] = [GLOp::UMin, GLOp::UMax, GLOp::UClamp];

/// The refusal of an instruction on 16-bit integers that this module does not widen.
fn unlisted(op: Op) -> ConvertError {
    ConvertError::Reader(format!("{op:?} on 16-bit integers"))
}

/// `OpTypeInt`'s and `OpTypeFloat`'s width, `OpTypeVector`'s component type and count, and the
/// element of an array or matrix type.
const WIDTH: usize = 0;
const VECTOR_COMPONENT: usize = 0;
const VECTOR_COUNT: usize = 1;
const ELEMENT: usize = 0;
/// `OpMemberDecorate`'s decoration, after its target and member.
const MEMBER_DECORATION: usize = 2;
/// `OpExtInst`'s set and instruction, then its arguments.
const EXT_SET: usize = 0;
const EXT_INSTRUCTION: usize = 1;
const EXT_ARGUMENTS: usize = 2;

/// The constants a narrow type needs: its mask and its shift by the narrow width.
#[derive(Clone, Copy)]
struct Narrow {
    mask: u32,
    shift: u32,
}

/// The name of the 64-bit type `spirv` declares, if any.
fn double_width(spirv: &dr::Module) -> Option<&'static str> {
    spirv.types_global_values.iter().find_map(|i| {
        match (i.class.opcode, literal(i, WIDTH) == Some(DOUBLE_BITS)) {
            (Op::TypeInt, true) => Some("Int64"),
            (Op::TypeFloat, true) => Some(crate::refusal::FLOAT_64),
            _ => None,
        }
    })
}

/// Reads `spirv` with naga's reader, refusing a module that declares a 64-bit type by that type's
/// name first (WebGPU has neither 64-bit integers nor 64-bit floats).
pub(crate) fn read(
    spirv: &dr::Module,
    options: &naga::front::spv::Options,
) -> Result<Module, ConvertError> {
    if let Some(name) = double_width(spirv) {
        return Err(ConvertError::Unsupported(name));
    }
    naga::front::spv::Frontend::new(spirv.assemble().into_iter(), options)
        .parse()
        .map_err(|e| ConvertError::Reader(format!("{e}")))
}

/// A 32-bit constant of type `ty`.
fn constant(ty: u32, id: u32, value: u32) -> Instruction {
    let value = alloc::vec![Operand::LiteralBit32(value)];
    Instruction::new(Op::Constant, Some(ty), Some(id), value)
}

/// An instruction of type `ty` on the ids `operands`.
fn on_ids(op: Op, ty: u32, id: u32, operands: &[u32]) -> Instruction {
    let operands = operands.iter().map(|&o| Operand::IdRef(o)).collect();
    Instruction::new(op, Some(ty), Some(id), operands)
}

/// Makes every 16-bit integer of `spirv` a 32-bit one holding the same bits (see the module's text).
/// A 16-bit integer in memory with a layout (a buffer's member), between stages, or under an
/// instruction not listed here is refused by name.
pub(crate) fn widen(spirv: &mut dr::Module) -> Result<(), ConvertError> {
    let narrow_scalar =
        |i: &Instruction| i.class.opcode == Op::TypeInt && literal(i, WIDTH) == Some(NARROW_BITS);
    if !spirv.types_global_values.iter().any(narrow_scalar) {
        return Ok(());
    }
    let mut ids = Ids::of(spirv);

    // The narrow scalar and vector types, the types holding them, and the GLSL.std.450 set.
    let mut narrow: BTreeMap<u32, Narrow> = BTreeMap::new();
    let mut holding: BTreeSet<u32> = BTreeSet::new();
    let glsl = spirv
        .ext_inst_imports
        .iter()
        .find(|i| i.operands.first() == Some(&Operand::LiteralString(GLSL_STD_450.into())))
        .and_then(|i| i.result_id);
    let laid_out = spirv
        .annotations
        .iter()
        .filter_map(|i| match i.class.opcode {
            Op::MemberDecorate
                if i.operands.get(MEMBER_DECORATION)
                    == Some(&Operand::Decoration(spirv::Decoration::Offset)) =>
            {
                id(i, 0)
            }
            _ if staged::decorates(i, spirv::Decoration::ArrayStride) => id(i, 0),
            _ => None,
        });
    let laid_out: Vec<u32> = laid_out.collect();
    for i in &spirv.types_global_values {
        let Some(result) = i.result_id else {
            continue;
        };
        let held = |n: usize| id(i, n).is_some_and(|t| holding.contains(&t));
        match i.class.opcode {
            Op::TypeInt if narrow_scalar(i) => {
                let n = Narrow {
                    mask: ids.next(),
                    shift: ids.next(),
                };
                narrow.insert(result, n);
                holding.insert(result);
            }
            Op::TypeVector if id(i, VECTOR_COMPONENT).is_some_and(|c| narrow.contains_key(&c)) => {
                let n = Narrow {
                    mask: ids.next(),
                    shift: ids.next(),
                };
                narrow.insert(result, n);
                holding.insert(result);
            }
            Op::TypeArray | Op::TypeRuntimeArray | Op::TypeMatrix if held(ELEMENT) => {
                holding.insert(result);
            }
            Op::TypeStruct if (0..i.operands.len()).any(held) => {
                holding.insert(result);
            }
            Op::TypePointer if held(staged::POINTEE) => {
                holding.insert(result);
            }
            Op::Variable
                if i.result_type.is_some_and(|t| holding.contains(&t))
                    && matches!(
                        i.operands.get(staged::STORAGE_CLASS),
                        Some(Operand::StorageClass(
                            StorageClass::Input | StorageClass::Output
                        ))
                    ) =>
            {
                return Err(ConvertError::Unsupported(
                    crate::refusal::INT_16_STAGE_VALUE,
                ));
            }
            _ => {}
        }
    }
    if laid_out.iter().any(|t| holding.contains(t)) {
        return Err(ConvertError::Unsupported(crate::refusal::INT_16_STORAGE));
    }

    // Each value's type.
    let types: BTreeMap<u32, u32> = spirv
        .all_inst_iter()
        .filter_map(|i| Some((i.result_id?, i.result_type?)))
        .collect();
    let is_narrow = |id: u32| types.get(&id).is_some_and(|t| narrow.contains_key(t));

    let mut globals = Vec::with_capacity(spirv.types_global_values.len());
    for mut i in core::mem::take(&mut spirv.types_global_values) {
        let narrowed = |t: Option<u32>| t.and_then(|t| narrow.get(&t).copied().map(|n| (t, n)));
        match i.class.opcode {
            Op::TypeInt if narrow_scalar(&i) => {
                let n = narrowed(i.result_id);
                i.operands[WIDTH] = Operand::LiteralBit32(WIDE_BITS);
                globals.push(i);
                if let Some((id, n)) = n {
                    globals.push(constant(id, n.mask, NARROW_MASK));
                    globals.push(constant(id, n.shift, NARROW_BITS));
                }
            }
            Op::TypeVector => {
                let vector = narrowed(i.result_id);
                let component = narrowed(id(&i, VECTOR_COMPONENT));
                let count = literal(&i, VECTOR_COUNT);
                globals.push(i);
                if let (Some((id, n)), Some((_, c)), Some(count)) = (vector, component, count) {
                    let splat = |of: u32, v: u32| {
                        let operands = alloc::vec![Operand::IdRef(v); count as usize];
                        Instruction::new(Op::ConstantComposite, Some(id), Some(of), operands)
                    };
                    globals.push(splat(n.mask, c.mask));
                    globals.push(splat(n.shift, c.shift));
                }
            }
            Op::Constant | Op::SpecConstant if narrowed(i.result_type).is_some() => {
                if let Some(Operand::LiteralBit32(value)) = i.operands.first_mut() {
                    *value &= NARROW_MASK;
                }
                globals.push(i);
            }
            _ => globals.push(i),
        }
    }
    spirv.types_global_values = globals;

    for block in spirv.functions.iter_mut().flat_map(|f| &mut f.blocks) {
        let mut out = Vec::with_capacity(block.instructions.len());
        for mut i in core::mem::take(&mut block.instructions) {
            let op = i.class.opcode;
            let result = i.result_type.zip(i.result_id);
            let narrow_result = result.is_some_and(|(t, _)| narrow.contains_key(&t));
            let ids_at = |i: &Instruction, at: core::ops::Range<usize>| {
                at.filter_map(|a| id(i, a)).any(is_narrow)
            };
            // The operand positions read as signed, and whether the result is masked.
            let (signed, carry): (Vec<usize>, bool) =
                if op == Op::ExtInst && glsl.is_some() && id(&i, EXT_SET) == glsl {
                    let code = match i.operands.get(EXT_INSTRUCTION) {
                        Some(&Operand::LiteralExtInstInteger(c)) => GLOp::from_u32(c),
                        _ => None,
                    };
                    let Some(code) = code else {
                        return Err(unlisted(op));
                    };
                    let args = EXT_ARGUMENTS..i.operands.len();
                    let touches = narrow_result || ids_at(&i, args.clone());
                    if !touches {
                        (Vec::new(), false)
                    } else if GLSL_SIGNED.contains(&code) {
                        (args.collect(), GLSL_CARRY.contains(&code))
                    } else if GLSL_CARRY.contains(&code) {
                        (Vec::new(), true)
                    } else if GLSL_KEEP.contains(&code) {
                        (Vec::new(), false)
                    } else {
                        return Err(ConvertError::Reader(format!("{code:?} on 16-bit integers")));
                    }
                } else if op == Op::Bitcast {
                    if ids_at(&i, 0..1) != narrow_result {
                        return Err(ConvertError::Unsupported(crate::refusal::INT_16_BITCAST));
                    }
                    (Vec::new(), false)
                } else if SIGNED.contains(&op) {
                    ((0..i.operands.len()).collect(), CARRY.contains(&op))
                } else if SIGNED_BASE.contains(&op) {
                    (alloc::vec![0], true)
                } else if CARRY.contains(&op) {
                    (Vec::new(), true)
                } else if KEEP.contains(&op) || CONTROL.contains(&op) {
                    (Vec::new(), false)
                } else {
                    if narrow_result || ids_at(&i, 0..i.operands.len()) {
                        return Err(unlisted(op));
                    }
                    (Vec::new(), false)
                };
            for at in signed {
                let Some((value, ty)) = id(&i, at).and_then(|v| Some((v, *types.get(&v)?))) else {
                    continue;
                };
                let Some(n) = narrow.get(&ty).copied() else {
                    continue;
                };
                // Sign-extended: shifted up to the top, then arithmetically back down.
                let (up, down) = (ids.next(), ids.next());
                out.push(on_ids(Op::ShiftLeftLogical, ty, up, &[value, n.shift]));
                out.push(on_ids(Op::ShiftRightArithmetic, ty, down, &[up, n.shift]));
                i.operands[at] = Operand::IdRef(down);
            }
            match result {
                Some((ty, id)) if carry && narrow_result => {
                    let unmasked = ids.next();
                    i.result_id = Some(unmasked);
                    out.push(i);
                    out.push(on_ids(
                        Op::BitwiseAnd,
                        ty,
                        id,
                        &[unmasked, narrow[&ty].mask],
                    ));
                }
                _ => out.push(i),
            }
        }
        block.instructions = out;
    }
    ids.store(spirv);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use spirv::{AddressingModel, Capability, Decoration, FunctionControl, MemoryModel};

    /// A module with a 16-bit integer type, built by `body` (given the builder, the 16-bit type and
    /// the imported sets: GLSL.std.450 and another) inside a function.
    fn narrow_module(
        body: impl FnOnce(&mut dr::Builder, u32, u32, u32) -> Result<(), dr::Error>,
    ) -> Result<dr::Module, dr::Error> {
        let mut b = dr::Builder::new();
        b.capability(Capability::Shader);
        b.capability(Capability::Int16);
        b.ext_inst_import("NonSemantic.Before");
        let glsl = b.ext_inst_import(GLSL_STD_450);
        let other = b.ext_inst_import("NonSemantic.Other");
        b.memory_model(AddressingModel::Logical, MemoryModel::GLSL450);
        let void = b.type_void();
        let function_type = b.type_function(void, []);
        let short = b.type_int(16, 0);
        b.begin_function(void, None, FunctionControl::NONE, function_type)?;
        b.begin_block(None)?;
        body(&mut b, short, glsl, other)?;
        b.ret()?;
        b.end_function()?;
        Ok(b.module())
    }

    /// Only a struct laid out in memory (members at offsets) stores its 16-bit members as 16 bits,
    /// which is refused: a private struct whose member carries another decoration widens.
    #[test]
    fn only_structs_laid_out_by_offsets_store_16_bit_members() -> Result<(), dr::Error> {
        for (decoration, refused) in [
            (Decoration::RelaxedPrecision, false),
            (Decoration::Offset, true),
        ] {
            let mut m = narrow_module(|b, short, _, _| {
                // Beside structs of words laid out before it and after it, the 16-bit member among words.
                let word = b.type_int(32, 0);
                let laid_out = |b: &mut dr::Builder, members: usize| {
                    let words = b.type_struct(alloc::vec![word; members]);
                    b.member_decorate(words, 0, Decoration::Offset, [Operand::LiteralBit32(0)]);
                };
                laid_out(b, 1);
                let held = b.type_struct([word, short, word]);
                let operands: Vec<Operand> = match decoration {
                    Decoration::Offset => alloc::vec![Operand::LiteralBit32(0)],
                    _ => Vec::new(),
                };
                b.member_decorate(held, 1, decoration, operands);
                laid_out(b, 2);
                let pointer = b.type_pointer(None, StorageClass::Private, held);
                b.variable(pointer, None, StorageClass::Private, None);
                Ok(())
            })?;
            let widened = widen(&mut m);
            let want = refused.then_some(ConvertError::Unsupported(crate::refusal::INT_16_STORAGE));
            assert_eq!(widened.err(), want, "{decoration:?}");
        }
        Ok(())
    }

    /// GLSL.std.450's unsigned minimum keeps a 16-bit value's bits; an instruction of another set
    /// with the same number on a 16-bit integer is one this module does not widen.
    #[test]
    fn only_glsl_instructions_are_read_by_their_glsl_number() -> Result<(), dr::Error> {
        for (glsl_set, refused) in [(true, false), (false, true)] {
            let mut m = narrow_module(|b, short, glsl, other| {
                let three = b.constant_bit32(short, 3);
                let set = if glsl_set { glsl } else { other };
                let operands = [Operand::IdRef(three), Operand::IdRef(three)];
                b.ext_inst(short, None, set, GLOp::UMin as u32, operands)?;
                Ok(())
            })?;
            let widened = widen(&mut m);
            let want = refused.then(|| ConvertError::Reader("ExtInst on 16-bit integers".into()));
            assert_eq!(widened.err(), want, "GLSL.std.450: {glsl_set}");
        }
        Ok(())
    }

    /// The function's instructions after `widen`.
    fn body(m: &dr::Module) -> Vec<&Instruction> {
        m.functions
            .iter()
            .flat_map(|f| &f.blocks)
            .flat_map(|b| &b.instructions)
            .collect()
    }

    /// The global instruction whose result is `id`.
    fn global(m: &dr::Module, id: u32) -> &Instruction {
        let found = m
            .types_global_values
            .iter()
            .find(|i| i.result_id == Some(id));
        found.expect("a global")
    }

    /// A module declaring a 64-bit integer, or a 64-bit float, is refused by that type's name before
    /// naga's reader reads it; one declaring 8-, 16- and 32-bit integers and 16- and 32-bit floats
    /// declares no 64-bit type.
    #[test]
    fn a_64_bit_type_is_refused_by_its_name() -> Result<(), dr::Error> {
        let options = naga::front::spv::Options::default();
        for (float, want) in [(false, "Int64"), (true, crate::refusal::FLOAT_64)] {
            let m = narrow_module(|b, _, _, _| {
                match float {
                    true => b.type_float(64, None),
                    false => b.type_int(64, 1),
                };
                b.type_float(32, None);
                Ok(())
            })?;
            assert_eq!(double_width(&m), Some(want));
            assert_eq!(
                read(&m, &options).err(),
                Some(ConvertError::Unsupported(want))
            );
        }
        let m = narrow_module(|b, _, _, _| {
            b.type_int(8, 0);
            b.type_int(32, 1);
            b.type_float(16, None);
            b.type_float(32, None);
            Ok(())
        })?;
        assert_eq!(double_width(&m), None);
        Ok(())
    }

    /// An array whose stride is laid out (decorated `ArrayStride`) stores its 16-bit elements as 16
    /// bits, which is refused; one with no stride widens.
    #[test]
    fn an_array_laid_out_by_its_stride_stores_16_bit_elements() -> Result<(), dr::Error> {
        for laid_out in [false, true] {
            let mut m = narrow_module(|b, short, _, _| {
                let uint = b.type_int(32, 0);
                let two = b.constant_bit32(uint, 2);
                let array = b.type_array(short, two);
                if laid_out {
                    b.decorate(array, Decoration::ArrayStride, [Operand::LiteralBit32(4)]);
                }
                let pointer = b.type_pointer(None, StorageClass::Private, array);
                b.variable(pointer, None, StorageClass::Private, None);
                Ok(())
            })?;
            let want =
                laid_out.then_some(ConvertError::Unsupported(crate::refusal::INT_16_STORAGE));
            assert_eq!(widen(&mut m).err(), want, "laid out: {laid_out}");
        }
        Ok(())
    }

    /// A 16-bit integer, or a vector of them, passed between stages (an input or output variable) is
    /// refused by name; a private one widens.
    #[test]
    fn a_16_bit_stage_value_is_refused() -> Result<(), dr::Error> {
        for vector in [false, true] {
            for class in [
                StorageClass::Input,
                StorageClass::Output,
                StorageClass::Private,
            ] {
                let mut m = narrow_module(|b, short, _, _| {
                    let held = match vector {
                        true => b.type_vector(short, 2),
                        false => short,
                    };
                    let pointer = b.type_pointer(None, class, held);
                    // Declared among the globals, as a stage's variables are: outside the block.
                    let block = b.selected_block();
                    b.select_block(None)?;
                    b.variable(pointer, None, class, None);
                    b.select_block(block)?;
                    Ok(())
                })?;
                let want = (class != StorageClass::Private).then_some(ConvertError::Unsupported(
                    crate::refusal::INT_16_STAGE_VALUE,
                ));
                assert_eq!(widen(&mut m).err(), want, "{class:?} vector: {vector}");
            }
        }
        Ok(())
    }

    /// A sum of two 16-bit vectors may carry past 16 bits, so it is masked: the addition gives a fresh
    /// id (one past the module's ids), and the sum's own id is that ANDed with a vector of two 0xFFFF constants of the widened
    /// type.
    #[test]
    fn a_vector_sum_is_masked_by_a_vector_of_masks() -> Result<(), dr::Error> {
        let mut sum = 0;
        let mut pair = 0;
        let mut short_type = 0;
        let mut m = narrow_module(|b, short, _, _| {
            short_type = short;
            pair = b.type_vector(short, 2);
            let three = b.constant_bit32(short, 3);
            let v = b.composite_construct(pair, None, [three, three])?;
            sum = b.i_add(pair, None, v, v)?;
            Ok(())
        })?;
        let bound = m.header.as_ref().map_or(0, |h| h.bound);
        assert_eq!(widen(&mut m), Ok(()));
        let body = body(&m);
        let add = body
            .iter()
            .find(|i| i.class.opcode == Op::IAdd)
            .expect("the addition");
        assert!(
            add.result_id.is_some_and(|r| r >= bound),
            "{add:?} from {bound}"
        );
        let and = body
            .iter()
            .find(|i| i.result_id == Some(sum))
            .expect("the sum");
        assert_eq!(and.class.opcode, Op::BitwiseAnd);
        assert_eq!(and.result_type, Some(pair));
        assert_eq!(id(and, 0), add.result_id);
        let masks = global(&m, id(and, 1).expect("the masks"));
        assert_eq!(
            (masks.class.opcode, masks.result_type),
            (Op::ConstantComposite, Some(pair))
        );
        for k in 0..2 {
            let mask = global(&m, id(masks, k).expect("a mask"));
            assert_eq!(mask.result_type, Some(short_type));
            assert_eq!(mask.operands, [Operand::LiteralBit32(0xFFFF)]);
        }
        assert_eq!(literal(global(&m, short_type), WIDTH), Some(32));
        Ok(())
    }

    /// The value `id` of `m`'s one block is a 16-bit value with its sign carried up: `of` shifted up by 16 and
    /// arithmetically back down, a vector by a vector of 16s.
    fn sign_extended(m: &dr::Module, value: Option<u32>, of: u32) {
        let made = |id: Option<u32>| {
            let mut found = body(m).into_iter().filter(|i| i.result_id == id);
            found.next().expect("a value of the block")
        };
        let down = made(value);
        let up = made(id(down, 0));
        let ops = (down.class.opcode, up.class.opcode);
        assert_eq!(ops, (Op::ShiftRightArithmetic, Op::ShiftLeftLogical));
        assert_eq!(id(up, 0), Some(of));
        for shift in [id(up, 1), id(down, 1)] {
            let shift = global(m, shift.expect("a shift"));
            assert_eq!(shift.result_type, up.result_type);
            let sixteen = [Operand::LiteralBit32(16)];
            match shift.class.opcode {
                Op::ConstantComposite => {
                    for part in &shift.operands {
                        let part = part.id_ref_any().expect("a component");
                        assert_eq!(global(m, part).operands, sixteen);
                    }
                }
                _ => assert_eq!(shift.operands, sixteen),
            }
        }
    }

    /// Every operand a signed instruction reads has its sign carried up first, a vector's components each and each
    /// operand of an instruction of GLSL.std.450; an arithmetic shift reads its base alone so, and gives 16 bits again.
    #[test]
    fn signed_instructions_read_16_bit_values_with_their_sign() -> Result<(), dr::Error> {
        for width in [1, 2] {
            let (mut given, mut made) = ([0; 2], [0; 3]);
            let mut m = narrow_module(|b, short, glsl, _| {
                let boolean = b.type_bool();
                let (value, truth) = match width {
                    1 => (short, boolean),
                    _ => (b.type_vector(short, width), b.type_vector(boolean, width)),
                };
                given = [b.undef(value, None), b.undef(value, None)];
                let [x, y] = given;
                let both = [x, y].map(Operand::IdRef);
                made = [
                    b.s_less_than(truth, None, x, y)?,
                    b.ext_inst(value, None, glsl, GLOp::SMin as u32, both)?,
                    b.shift_right_arithmetic(value, None, x, y)?,
                ];
                Ok(())
            })?;
            assert_eq!(widen(&mut m), Ok(()));
            let of = |id: u32| {
                let mut found = body(&m).into_iter().filter(|i| i.result_id == Some(id));
                found.next().expect("a value").clone()
            };
            // A result that may carry past 16 bits is one under its masks.
            let masked = |made: u32| {
                let and = of(made);
                assert_eq!(and.class.opcode, Op::BitwiseAnd);
                of(id(&and, 0).expect("the unmasked value"))
            };
            let less = of(made[0]);
            let least = masked(made[1]);
            for (k, given) in given.into_iter().enumerate() {
                sign_extended(&m, id(&less, k), given);
                sign_extended(&m, id(&least, EXT_ARGUMENTS + k), given);
            }
            let shifted = masked(made[2]);
            sign_extended(&m, id(&shifted, 0), given[0]);
            assert_eq!(id(&shifted, 1), Some(given[1]));
        }
        Ok(())
    }

    /// The place of a 16-bit value's lowest set bit, all ones where it has none, is kept to 16 bits, and the value is read
    /// as it is.
    #[test]
    fn a_found_bits_place_is_kept_to_16_bits() -> Result<(), dr::Error> {
        let (mut given, mut made) = (0, 0);
        let mut m = narrow_module(|b, short, glsl, _| {
            given = b.undef(short, None);
            let operands = [Operand::IdRef(given)];
            made = b.ext_inst(short, None, glsl, GLOp::FindILsb as u32, operands)?;
            Ok(())
        })?;
        assert_eq!(widen(&mut m), Ok(()));
        let of = |id: Option<u32>| {
            let mut found = body(&m).into_iter().filter(|i| i.result_id == id);
            found.next().expect("a value").clone()
        };
        let and = of(Some(made));
        assert_eq!(and.class.opcode, Op::BitwiseAnd);
        let mask = global(&m, id(&and, 1).expect("a mask"));
        assert_eq!(mask.operands, [Operand::LiteralBit32(0xFFFF)]);
        let found = of(id(&and, 0));
        assert_eq!(found.class.opcode, Op::ExtInst);
        assert_eq!(id(&found, EXT_ARGUMENTS), Some(given));
        Ok(())
    }

    /// Bits seen as 16-bit integers from another type, or the other way, are refused by name; between two 16-bit types
    /// they are the same bits.
    #[test]
    fn a_bit_cast_into_or_out_of_16_bits_is_refused() -> Result<(), dr::Error> {
        let cases: [(bool, bool, bool); 3] = [
            (true, false, true),
            (false, true, true),
            (true, true, false),
        ];
        for (from_short, to_short, refused) in cases {
            let mut m = narrow_module(|b, short, _, _| {
                let word = b.type_int(32, 0);
                let pair = b.type_vector(short, 2);
                let signed = b.type_int(16, 1);
                let signed = b.type_vector(signed, 2);
                let from = b.undef(if from_short { pair } else { word }, None);
                let to = if to_short { signed } else { word };
                b.bitcast(to, None, from)?;
                Ok(())
            })?;
            let want = refused.then_some(ConvertError::Unsupported(crate::refusal::INT_16_BITCAST));
            assert_eq!(widen(&mut m).err(), want, "{from_short} {to_short}");
        }
        Ok(())
    }

    /// Only 16-bit integers widen: 8-, 32- and 64-bit integer types keep their widths. A 16-bit
    /// constant keeps only its 16 bits (a signed -1, written sign-extended, becomes 0xFFFF; 3 stays
    /// 3); a 32-bit constant keeps all of its bits.
    #[test]
    fn only_16_bit_integers_and_their_constants_change() -> Result<(), dr::Error> {
        let (mut types, mut constants) = (Vec::new(), Vec::new());
        let mut m = narrow_module(|b, short, _, _| {
            let signed = b.type_int(16, 1);
            let (byte, word, double) = (b.type_int(8, 0), b.type_int(32, 0), b.type_int(64, 0));
            types = alloc::vec![(signed, 32), (byte, 8), (word, 32), (double, 64)];
            constants = alloc::vec![
                (b.constant_bit32(signed, 0xFFFF_FFFF), 0xFFFF),
                (b.constant_bit32(short, 3), 3),
                (b.constant_bit32(word, 0x1234_5678), 0x1234_5678),
            ];
            Ok(())
        })?;
        assert_eq!(widen(&mut m), Ok(()));
        for (t, width) in types {
            assert_eq!(literal(global(&m, t), WIDTH), Some(width), "type {t}");
        }
        for (c, value) in constants {
            assert_eq!(
                global(&m, c).operands,
                [Operand::LiteralBit32(value)],
                "{c}"
            );
        }
        Ok(())
    }

    /// An instruction this module does not widen (here GLSL.std.450's `Round`, and `OpBitReverse`) is
    /// refused naming it when it touches a 16-bit integer at either end: a 16-bit result of 32-bit
    /// operands, or a 32-bit result of a 16-bit operand.
    #[test]
    fn an_unlisted_instruction_touching_16_bits_at_either_end_is_refused() -> Result<(), dr::Error>
    {
        for glsl_set in [true, false] {
            for narrow_result in [true, false] {
                let mut m = narrow_module(|b, short, glsl, _| {
                    let word = b.type_int(32, 0);
                    let (result, operand) = match narrow_result {
                        true => (short, b.constant_bit32(word, 3)),
                        false => (word, b.constant_bit32(short, 3)),
                    };
                    match glsl_set {
                        true => {
                            let operands = [Operand::IdRef(operand)];
                            b.ext_inst(result, None, glsl, GLOp::Round as u32, operands)?
                        }
                        false => b.bit_reverse(result, None, operand)?,
                    };
                    Ok(())
                })?;
                let name = match glsl_set {
                    true => "Round",
                    false => "BitReverse",
                };
                assert_eq!(
                    widen(&mut m).err(),
                    Some(ConvertError::Reader(format!("{name} on 16-bit integers"))),
                    "narrow result: {narrow_result}"
                );
            }
        }
        Ok(())
    }

    /// Every function's sums are masked, not those of one alone, and an instruction that gives nothing and takes nothing is
    /// left.
    #[test]
    fn every_functions_sums_are_masked() -> Result<(), dr::Error> {
        let mut m = narrow_module(|b, short, _, _| {
            let void = b.type_void();
            let function = b.type_function(void, []);
            let one = b.constant_bit32(short, 1);
            for _ in 0..2 {
                b.i_add(short, None, one, one)?;
                b.nop()?;
                b.ret()?;
                b.end_function()?;
                b.begin_function(void, None, FunctionControl::NONE, function)?;
                b.begin_block(None)?;
            }
            b.i_add(short, None, one, one)?;
            Ok(())
        })?;
        assert_eq!(widen(&mut m), Ok(()));
        assert_eq!(m.functions.len(), 3);
        for f in &m.functions {
            let made: Vec<Op> = f.blocks[0]
                .instructions
                .iter()
                .map(|i| i.class.opcode)
                .filter(|op| *op != Op::Nop)
                .collect();
            assert_eq!(made, [Op::IAdd, Op::BitwiseAnd, Op::Return]);
        }
        Ok(())
    }

    /// An instruction this module does not widen is refused where any one of its operands is a 16-bit integer.
    #[test]
    fn an_unlisted_instruction_is_refused_for_any_operand() -> Result<(), dr::Error> {
        for narrow in [Some(0), Some(1), None] {
            let mut m = narrow_module(|b, short, _, _| {
                let word = b.type_int(32, 0);
                let of = |b: &mut dr::Builder, n| {
                    let ty = if narrow == Some(n) { short } else { word };
                    b.constant_bit32(ty, 3)
                };
                let (left, right) = (of(b, 0), of(b, 1));
                b.u_mul_extended(word, None, left, right)?;
                Ok(())
            })?;
            let refused = ConvertError::Reader("UMulExtended on 16-bit integers".into());
            assert_eq!(widen(&mut m).err(), narrow.map(|_| refused), "{narrow:?}");
        }
        Ok(())
    }
}
