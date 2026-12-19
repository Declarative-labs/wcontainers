//! A DXIL pixel shader reading the layer or viewport its primitive was sent to, which naga's reader
//! lacks as inputs (and WGSL too): each is made a private variable before the reader takes the
//! SPIR-V, and the entry point fills it as the DXBC route reads them: the layer a geometry stage's
//! pass-through passes (`VariantFlags::LAYER_FROM_STAGE`), else the draw's run's layer or viewport
//! from the helper constants.

use super::staged::{self, Ids};
use crate::ConvertError;
use crate::container::Element;
use crate::ir::{Basic, interp, scalar};
use crate::lower::{self, Placed};
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use naga::{
    Binding, Expression, FunctionArgument, Interpolation, Module, Scalar, ScalarKind, Span,
    Statement,
};
use rspirv::dr::{self, Instruction, Operand};
use spirv::{BuiltIn, ExecutionModel, Op, StorageClass};
use wcontainers_gpu::{
    reflect::HelperValue, reflect::Reflection, reflect::SystemValue, reflect::VariantFlags,
    reflect::VariantKey, shader::ShaderStage,
};

/// The prefix of the names given to the private variables.
const VALUE_NAME: &str = "ps_selected";
/// The argument taking the layer a geometry stage's pass-through passes.
const LAYER_ARGUMENT: &str = "named_layer";

/// Why a pixel shader's selection input is malformed.
const NO_POINTER: &str = "a stage variable without its pointer type";

/// A layer or viewport input the SPIR-V had.
pub(crate) struct Selected {
    system: SystemValue,
    helper: HelperValue,
}

fn selection(builtin: u32) -> Option<Selected> {
    Some(match BuiltIn::from_u32(builtin)? {
        BuiltIn::Layer => Selected {
            system: SystemValue::RenderTargetArrayIndex,
            helper: HelperValue::Layer,
        },
        BuiltIn::ViewportIndex => Selected {
            system: SystemValue::ViewportArrayIndex,
            helper: HelperValue::Viewport,
        },
        _ => return None,
    })
}

/// Makes a Fragment entry point's layer and viewport inputs private and named, and returns them in
/// that order.
pub(crate) fn prepare(spirv: &mut dr::Module) -> Result<Vec<Selected>, ConvertError> {
    let Some(entry) = staged::entry(spirv, ExecutionModel::Fragment) else {
        return Ok(Vec::new());
    };
    let inputs: Vec<(u32, Selected)> = entry
        .values
        .iter()
        .filter(|v| v.side == crate::lower::geometry::Side::Input)
        .filter_map(|v| Some((v.id, selection(v.builtin?)?)))
        .collect();
    if inputs.is_empty() {
        return Ok(Vec::new());
    }
    let staged = |id: u32| inputs.iter().any(|i| i.0 == id);
    staged::forget(spirv, &staged);
    for (k, (id, _)) in inputs.iter().enumerate() {
        spirv
            .debug_names
            .push(staged::name(*id, &staged::value_name(VALUE_NAME, k)));
    }
    // Each variable's pointer type, and a private pointer to the same type for it.
    let mut ids = Ids::of(spirv);
    let is_variable =
        |i: &Instruction| i.class.opcode == Op::Variable && i.result_id.is_some_and(staged);
    let types: Vec<u32> = spirv
        .types_global_values
        .iter()
        .filter(|i| is_variable(i))
        .filter_map(|i| i.result_type)
        .collect();
    // Each stage variable's pointer type, with the private pointer type made for it.
    let mut privates: BTreeMap<u32, u32> = BTreeMap::new();
    let mut globals = Vec::with_capacity(spirv.types_global_values.len());
    for mut i in core::mem::take(&mut spirv.types_global_values) {
        if is_variable(&i) {
            i.result_type = Some(
                i.result_type
                    .and_then(|t| privates.get(&t).copied())
                    .ok_or_else(|| ConvertError::Malformed(NO_POINTER.into()))?,
            );
            i.operands[staged::STORAGE_CLASS] = Operand::StorageClass(StorageClass::Private);
            globals.push(i);
            continue;
        }
        let pointer = (i.class.opcode == Op::TypePointer)
            .then_some(i.result_id)
            .flatten()
            .filter(|p| types.contains(p));
        let pointee = staged::id(&i, staged::POINTEE);
        globals.push(i);
        if let (Some(pointer), Some(pointee)) = (pointer, pointee) {
            let private = ids.next();
            let operands = alloc::vec![
                Operand::StorageClass(StorageClass::Private),
                Operand::IdRef(pointee)
            ];
            globals.push(Instruction::new(
                Op::TypePointer,
                None,
                Some(private),
                operands,
            ));
            privates.insert(pointer, private);
        }
    }
    spirv.types_global_values = globals;
    ids.store(spirv);
    Ok(inputs.into_iter().map(|(_, s)| s).collect())
}

/// Fills the private variables [`prepare`] made at the start of the entry point, and reflects them
/// as the inputs they were, named by `signature`.
pub(crate) fn finish(
    module: &mut Module,
    selected: &[Selected],
    variant: &VariantKey,
    reflection: &mut Reflection,
    signature: &[Element],
) -> Result<(), ConvertError> {
    let u32_ty = crate::build::scalar(module, Scalar::U32);
    let mut values = Vec::new();
    for (k, s) in selected.iter().enumerate() {
        let var = staged::value_variable(module, VALUE_NAME, k)?;
        let from_stage = s.system == SystemValue::RenderTargetArrayIndex
            && variant.flags.contains(VariantFlags::LAYER_FROM_STAGE);
        let helper = (!from_stage).then(|| {
            crate::variant::helper_once(module, reflection, ShaderStage::Fragment, s.helper, u32_ty)
        });
        let kind = match module.types[module.global_variables[var].ty].inner {
            naga::TypeInner::Scalar(s) => s.kind,
            _ => ScalarKind::Uint,
        };
        values.push((var, helper, kind));
        let place = Placed {
            location: None,
            component: 0,
            member: Basic {
                scalar: scalar::U32,
                size: 1,
            },
            modes: interp::FLAT,
            system: Some(s.system),
            stream: 0,
        };
        reflection
            .inputs
            .push(lower::stage_value(Default::default(), 0, &place, false));
    }
    crate::container::place_system_values(&mut reflection.inputs, signature);
    let ep = module
        .entry_points
        .first_mut()
        .ok_or(ConvertError::Malformed(staged::NO_MAIN.into()))?;
    let f = &mut ep.function;
    let mut body = Vec::new();
    for (var, helper, kind) in values {
        let (value, first) = match helper {
            None => {
                f.arguments.push(FunctionArgument {
                    name: Some(LAYER_ARGUMENT.into()),
                    ty: u32_ty,
                    binding: Some(Binding::Location {
                        location: crate::stage::named_layer_location(variant),
                        interpolation: Some(Interpolation::Flat),
                        sampling: None,
                        blend_src: None,
                        per_primitive: false,
                    }),
                });
                let index = f.arguments.len() as u32 - 1;
                let value = f
                    .expressions
                    .append(Expression::FunctionArgument(index), Span::UNDEFINED);
                (value, f.expressions.len())
            }
            Some((global, member)) => {
                let base = f
                    .expressions
                    .append(Expression::GlobalVariable(global), Span::UNDEFINED);
                let first = f.expressions.len();
                let pointer = f.expressions.append(
                    Expression::AccessIndex {
                        base,
                        index: member,
                    },
                    Span::UNDEFINED,
                );
                let value = f
                    .expressions
                    .append(Expression::Load { pointer }, Span::UNDEFINED);
                (value, first)
            }
        };
        let value = match kind {
            ScalarKind::Uint => value,
            kind => f.expressions.append(
                Expression::As {
                    expr: value,
                    kind,
                    convert: None,
                },
                Span::UNDEFINED,
            ),
        };
        if f.expressions.len() > first {
            body.push(Statement::Emit(f.expressions.range_from(first)));
        }
        let pointer = f
            .expressions
            .append(Expression::GlobalVariable(var), Span::UNDEFINED);
        body.push(Statement::Store { pointer, value });
    }
    f.body.splice(..0, naga::Block::from_vec(body));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fragment program reading the layer as a signed integer and the viewport as an unsigned one
    /// (Vulkan's rule for both built-ins asks only a 32-bit integer scalar): each input becomes a
    /// private variable of its own integer type.
    #[test]
    fn each_selection_input_keeps_its_own_type() -> Result<(), rspirv::dr::Error> {
        use spirv::{
            AddressingModel, Capability, Decoration, ExecutionMode, FunctionControl, MemoryModel,
        };
        let mut b = rspirv::dr::Builder::new();
        b.capability(Capability::Shader);
        b.memory_model(AddressingModel::Logical, MemoryModel::GLSL450);
        let void = b.type_void();
        let function_type = b.type_function(void, []);
        let int = b.type_int(32, 1);
        let uint = b.type_int(32, 0);
        let input = StorageClass::Input;
        let int_pointer = b.type_pointer(None, input, int);
        let uint_pointer = b.type_pointer(None, input, uint);
        let layer = b.variable(int_pointer, None, input, None);
        let viewport = b.variable(uint_pointer, None, input, None);
        for (variable, builtin) in [(layer, BuiltIn::Layer), (viewport, BuiltIn::ViewportIndex)] {
            b.decorate(variable, Decoration::BuiltIn, [Operand::BuiltIn(builtin)]);
            b.decorate(variable, Decoration::Flat, []);
        }
        let main = b.begin_function(void, None, FunctionControl::NONE, function_type)?;
        b.begin_block(None)?;
        b.ret()?;
        b.end_function()?;
        b.entry_point(
            ExecutionModel::Fragment,
            main,
            crate::ENTRY_POINT,
            [layer, viewport],
        );
        b.execution_mode(main, ExecutionMode::OriginUpperLeft, []);
        let mut spirv = b.module();
        let selected = prepare(&mut spirv).expect("prepared");
        let systems: Vec<_> = selected.iter().map(|s| s.system).collect();
        assert_eq!(
            systems,
            [
                SystemValue::RenderTargetArrayIndex,
                SystemValue::ViewportArrayIndex
            ]
        );
        let globals = &spirv.types_global_values;
        let pointee = |variable: u32| {
            let v = globals
                .iter()
                .find(|i| i.result_id == Some(variable))
                .expect("the variable");
            assert_eq!(
                v.operands[staged::STORAGE_CLASS],
                Operand::StorageClass(StorageClass::Private)
            );
            let p = globals
                .iter()
                .find(|i| i.result_id == v.result_type)
                .expect("its pointer type");
            assert_eq!(
                p.operands[staged::STORAGE_CLASS],
                Operand::StorageClass(StorageClass::Private)
            );
            staged::id(p, staged::POINTEE)
        };
        assert_eq!(pointee(layer), Some(int));
        assert_eq!(pointee(viewport), Some(uint));
        Ok(())
    }

    /// A layer variable of a signed integer type takes the helper constants' layer by its bits: the
    /// entry point stores into `ps_selected0` (an `i32`) the load of the helper constants' `layer`,
    /// cast to a signed integer without conversion.
    #[test]
    fn a_signed_layer_variable_takes_the_layer_by_its_bits() {
        use naga::{AddressSpace, GlobalVariable, TypeInner};
        let mut module = Module::default();
        let int = crate::build::scalar(&mut module, Scalar::I32);
        let var = module.global_variables.append(
            GlobalVariable {
                name: Some(staged::value_name(VALUE_NAME, 0)),
                space: AddressSpace::Private,
                binding: None,
                ty: int,
                init: None,
                memory_decorations: Default::default(),
            },
            Span::UNDEFINED,
        );
        module.entry_points.push(naga::EntryPoint {
            name: crate::ENTRY_POINT.into(),
            stage: naga::ShaderStage::Fragment,
            early_depth_test: None,
            workgroup_size: [0; 3],
            workgroup_size_overrides: None,
            function: naga::Function::default(),
            mesh_info: None,
            task_payload: None,
            incoming_ray_payload: None,
        });
        let selected = [Selected {
            system: SystemValue::RenderTargetArrayIndex,
            helper: HelperValue::Layer,
        }];
        let mut reflection = Reflection {
            stage: wcontainers_gpu::reflect::SourceStage::Pixel,
            inputs: Vec::new(),
            outputs: Vec::new(),
            bindings: Vec::new(),
            helpers: Vec::new(),
            helper_size: 0,
            sampled_pairs: Vec::new(),
            extras: wcontainers_gpu::reflect::StageExtras::None,
            slow_paths: Vec::new(),
        };
        let variant = VariantKey::default();
        finish(&mut module, &selected, &variant, &mut reflection, &[]).expect("finished");
        let f = &module.entry_points[0].function;
        let stored: Vec<_> = f
            .body
            .iter()
            .filter_map(|s| match *s {
                Statement::Store { pointer, value } => {
                    Some((f.expressions[pointer].clone(), value))
                }
                _ => None,
            })
            .collect();
        let [(Expression::GlobalVariable(to), value)] = stored[..] else {
            panic!("one store: {stored:?}");
        };
        assert_eq!(to, var);
        let Expression::As {
            expr,
            kind: ScalarKind::Sint,
            convert: None,
        } = f.expressions[value]
        else {
            panic!("a cast by its bits: {:?}", f.expressions[value]);
        };
        let Expression::Load { pointer } = f.expressions[expr] else {
            panic!("a load: {:?}", f.expressions[expr]);
        };
        let Expression::AccessIndex { base, index } = f.expressions[pointer] else {
            panic!("a member: {:?}", f.expressions[pointer]);
        };
        let Expression::GlobalVariable(helpers) = f.expressions[base] else {
            panic!("the helper constants: {:?}", f.expressions[base]);
        };
        let helpers_ty = module.global_variables[helpers].ty;
        let TypeInner::Struct { ref members, .. } = module.types[helpers_ty].inner else {
            panic!("a structure");
        };
        assert_eq!(members[index as usize].name.as_deref(), Some("layer"));
    }
}
