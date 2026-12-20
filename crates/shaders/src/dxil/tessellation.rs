//! DXIL hull and domain shaders. dxil-spirv writes the tessellation execution models, which naga's
//! reader lacks, so the SPIR-V is made a compute program (a hull shader) or a vertex program (a domain
//! shader) first, with the stage values the passes of `crate::lower::hull` fill or read made private.
//! Those passes, which the DXBC route uses, then build the hull's compute form around its control
//! point and patch constant functions, and the domain program's inputs.

use super::staged::{self, Entry, Ids, Interface, Privatise};
use crate::ConvertError;
use crate::container::Element;
use crate::ir::builtin;
use crate::lower::geometry::Side;
use crate::lower::hull::{
    self, DOMAIN_ISOLINE, DOMAIN_QUAD, DOMAIN_TRIANGLE, DomainPass, HullPass, OUTPUT_CLOCKWISE,
    OUTPUT_COUNTER_CLOCKWISE, PARTITIONING_FRACTIONAL_EVEN, PARTITIONING_FRACTIONAL_ODD,
    PARTITIONING_INTEGER, Tessellation, TessellationValue,
};
use crate::stage::tess;
use alloc::vec::Vec;
use naga::Module;
use rspirv::dr;
use spirv::{BuiltIn, ExecutionMode, ExecutionModel, Op, StorageClass};
use wcontainers_gpu::{reflect::SourceStage, reflect::StageExtras, reflect::StageValue};

/// The prefix of the names given to the stage values' variables.
const VALUE_NAME: &str = "ts_value";
/// dxil-spirv's names of a hull shader's control point function and patch constant function.
const CONTROL_POINT_FUNCTION: &str = "hull_main";
const PATCH_CONSTANT_FUNCTION: &str = "patch_main";

/// Why a DXIL hull or domain shader is malformed.
const NO_DOMAIN: &str = "a tessellation stage without its domain";
const NO_OUTPUT: &str = "a hull shader without its partitioning or output primitive";
const NO_INPUT_POINTS: &str = "a tessellation stage without its input control point count";

/// `OpTypeArray`'s length, after its element type.
const ARRAY_LENGTH: usize = 1;
/// The pointer an access chain starts from and a load reads.
const READ_POINTER: usize = 0;
/// The pointer a store or copy writes, and the one a copy reads.
const WRITTEN_POINTER: usize = 0;
const COPIED_POINTER: usize = WRITTEN_POINTER + 1;
/// Where an instruction a function runs names a pointer it reads or writes through.
const POINTER_OPERANDS: [(Op, &[usize]); 6] = [
    (Op::AccessChain, &[READ_POINTER]),
    (Op::InBoundsAccessChain, &[READ_POINTER]),
    (Op::PtrAccessChain, &[READ_POINTER]),
    (Op::Load, &[READ_POINTER]),
    (Op::Store, &[WRITTEN_POINTER]),
    (Op::CopyMemory, &[WRITTEN_POINTER, COPIED_POINTER]),
];
/// `OpFunctionCall`'s first argument, after the function.
const CALL_ARGUMENTS: usize = 1;

/// What a hull or domain shader declares, read from its SPIR-V before the reader takes it.
pub(crate) struct Declared {
    stage: SourceStage,
    tessellation: Tessellation,
    entry: Entry,
}

fn domain(entry: &Entry) -> Result<u8, ConvertError> {
    [
        (ExecutionMode::Triangles, DOMAIN_TRIANGLE),
        (ExecutionMode::Quads, DOMAIN_QUAD),
        (ExecutionMode::Isolines, DOMAIN_ISOLINE),
    ]
    .into_iter()
    .find(|(m, _)| entry.has_mode(*m))
    .map(|(_, d)| d)
    .ok_or_else(|| ConvertError::Malformed(NO_DOMAIN.into()))
}

/// The hull shader's partitioning and output primitive. dxil-spirv writes Direct3D's pow2
/// partitioning as integer partitioning, as dxbc-spirv does for the DXBC route.
fn hull_output(entry: &Entry, domain: u8) -> Result<(u8, u8), ConvertError> {
    let partitioning = [
        (ExecutionMode::SpacingEqual, PARTITIONING_INTEGER),
        (
            ExecutionMode::SpacingFractionalOdd,
            PARTITIONING_FRACTIONAL_ODD,
        ),
        (
            ExecutionMode::SpacingFractionalEven,
            PARTITIONING_FRACTIONAL_EVEN,
        ),
    ]
    .into_iter()
    .find(|(m, _)| entry.has_mode(*m))
    .map(|(_, p)| p);
    let output = if entry.has_mode(ExecutionMode::PointMode) {
        Some(tess::OUTPUT_POINT)
    } else if entry.has_mode(ExecutionMode::VertexOrderCw) {
        Some(OUTPUT_CLOCKWISE)
    } else if entry.has_mode(ExecutionMode::VertexOrderCcw) {
        Some(OUTPUT_COUNTER_CLOCKWISE)
    } else {
        (domain == DOMAIN_ISOLINE).then_some(tess::OUTPUT_LINE)
    };
    partitioning
        .zip(output)
        .ok_or_else(|| ConvertError::Malformed(NO_OUTPUT.into()))
}

/// The values a stage makes private: all of a hull shader's, a domain shader's inputs.
fn staged_values(stage: SourceStage, entry: &Entry) -> Vec<&Interface> {
    entry
        .values
        .iter()
        .filter(|v| stage == SourceStage::Hull || v.side == Side::Input)
        .collect()
}

/// Makes a hull shader's SPIR-V a compute program and a domain shader's a vertex program naga's reader
/// takes, and returns what it declared; `None` for any other execution model. `dxil` is the container.
pub(crate) fn prepare(
    spirv: &mut dr::Module,
    dxil: &[u8],
) -> Result<Option<Declared>, ConvertError> {
    let (stage, entry) = match staged::entry(spirv, ExecutionModel::TessellationControl) {
        Some(e) => (SourceStage::Hull, e),
        None => match staged::entry(spirv, ExecutionModel::TessellationEvaluation) {
            Some(e) => (SourceStage::Domain, e),
            None => return Ok(None),
        },
    };
    let domain = domain(&entry)?;
    let points_in = crate::container::patch_input_points(dxil)
        .ok_or_else(|| ConvertError::Malformed(NO_INPUT_POINTS.into()))?;
    let entry = match stage == SourceStage::Domain && points_in == 0 {
        true => {
            drop_arrays_of_none(spirv, &entry)?;
            staged::entry(spirv, ExecutionModel::TessellationEvaluation)
                .ok_or_else(|| ConvertError::Malformed(staged::NO_MAIN.into()))?
        }
        false => entry,
    };
    let mut tessellation = Tessellation {
        domain,
        points_in,
        ..Tessellation::default()
    };
    let (model, classes) = match stage {
        SourceStage::Hull => {
            (tessellation.partitioning, tessellation.output) = hull_output(&entry, domain)?;
            tessellation.points_out = entry
                .mode_literal(ExecutionMode::OutputVertices)
                .unwrap_or(0);
            (
                ExecutionModel::GLCompute,
                &[StorageClass::Input, StorageClass::Output][..],
            )
        }
        _ => (ExecutionModel::Vertex, &[StorageClass::Input][..]),
    };
    staged::privatise(
        spirv,
        Ids::of(spirv),
        &Privatise {
            entry: &entry,
            values: &staged_values(stage, &entry),
            prefix: VALUE_NAME,
            model,
            classes,
            stand_ins: &[],
            calls: &|_| Ok(None),
        },
    )?;
    Ok(Some(Declared {
        stage,
        tessellation,
        entry,
    }))
}

/// A domain shader's control point inputs of a patch of none: dxil-spirv declares them input arrays of
/// none, which naga's reader refuses. They are dropped (variables, their types, names and decorations)
/// where no function reads them, and refused by name otherwise.
fn drop_arrays_of_none(spirv: &mut dr::Module, entry: &Entry) -> Result<(), ConvertError> {
    let (mut arrays, mut pointers, mut variables) = (Vec::new(), Vec::new(), Vec::new());
    for i in &spirv.types_global_values {
        let Some(result) = i.result_id else {
            continue;
        };
        match i.class.opcode {
            Op::TypeArray
                if staged::id(i, ARRAY_LENGTH).and_then(|n| entry.constant(n)) == Some(0) =>
            {
                arrays.push(result)
            }
            // Of any storage class: naga's reader refuses an array of none wherever it stands.
            Op::TypePointer
                if staged::id(i, staged::POINTEE).is_some_and(|t| arrays.contains(&t)) =>
            {
                pointers.push(result)
            }
            Op::Variable if i.result_type.is_some_and(|t| pointers.contains(&t)) => {
                variables.push(result)
            }
            _ => {}
        }
    }
    if variables.is_empty() {
        return Ok(());
    }
    // Whether an instruction reads or writes through one of the variables.
    let reaches = |i: &dr::Instruction| {
        let op = i.class.opcode;
        let at: Vec<usize> = match op {
            Op::FunctionCall => (CALL_ARGUMENTS..i.operands.len()).collect(),
            _ => POINTER_OPERANDS
                .iter()
                .find(|(o, _)| *o == op)
                .map_or(Vec::new(), |(_, w)| w.to_vec()),
        };
        at.into_iter()
            .any(|w| staged::id(i, w).is_some_and(|p| variables.contains(&p)))
    };
    if spirv
        .functions
        .iter()
        .flat_map(|f| f.all_inst_iter())
        .any(reaches)
    {
        return Err(ConvertError::Unsupported(
            crate::refusal::DOMAIN_WITHOUT_CONTROL_POINTS,
        ));
    }
    let dropped =
        |id: u32| arrays.contains(&id) || pointers.contains(&id) || variables.contains(&id);
    staged::forget(spirv, &dropped);
    spirv
        .types_global_values
        .retain(|i| !i.result_id.is_some_and(dropped));
    Ok(())
}

/// A SPIR-V built-in as `ir::builtin` numbers it, or the refusal naming it.
fn builtin_of(b: u32, side: Side, stage: SourceStage) -> Result<u64, ConvertError> {
    let found = match (BuiltIn::from_u32(b), side) {
        (Some(BuiltIn::Position), Side::Input) => Some(builtin::POSITION),
        (Some(BuiltIn::PrimitiveId), Side::Input) => Some(builtin::PRIMITIVE_ID),
        (Some(BuiltIn::InvocationId), Side::Input) => Some(builtin::TESS_CONTROL_POINT_ID),
        (Some(BuiltIn::PatchVertices), Side::Input) => Some(builtin::TESS_CONTROL_POINT_COUNT_IN),
        (Some(BuiltIn::TessCoord), Side::Input) => Some(builtin::TESS_COORD),
        (Some(BuiltIn::TessLevelOuter), _) => Some(builtin::TESS_FACTOR_OUTER),
        (Some(BuiltIn::TessLevelInner), _) => Some(builtin::TESS_FACTOR_INNER),
        _ => None,
    };
    found.ok_or(ConvertError::Unsupported(match (stage, side) {
        (SourceStage::Hull, Side::Input) => crate::refusal::HULL_INPUT,
        (SourceStage::Hull, Side::Output) => crate::refusal::HULL_OUTPUT,
        _ => crate::refusal::DOMAIN_INPUT,
    }))
}

/// The stage values as the passes take them.
fn values(module: &Module, declared: &Declared) -> Result<Vec<TessellationValue>, ConvertError> {
    let shape = match declared.stage {
        SourceStage::Hull => crate::refusal::HULL_INPUT_SHAPE,
        _ => crate::refusal::DOMAIN_INPUT_SHAPE,
    };
    let mut values = Vec::new();
    for (k, v) in staged_values(declared.stage, &declared.entry)
        .into_iter()
        .enumerate()
    {
        let var = staged::value_variable(module, VALUE_NAME, k)?;
        let builtin = v
            .builtin
            .map(|b| builtin_of(b, v.side, declared.stage))
            .transpose()?;
        let location = v.location.map(staged::location);
        values.push(TessellationValue {
            var,
            side: v.side,
            location,
            builtin,
            per_point: !v.patch,
            ty: staged::ir_ty(module, module.global_variables[var].ty, shape)?,
        });
    }
    Ok(values)
}

/// Builds the hull or domain shader's form in `module` as read from the SPIR-V [`prepare`] made: a
/// hull shader's compute entry point replacing the reader's, a domain program's inputs filled from its
/// vertex number before its function runs. Returns the stage, its extras and its input values, placed
/// by the container's signatures.
pub(crate) fn finish(
    module: &mut Module,
    declared: &Declared,
    signatures: [&[Element]; 2],
) -> Result<(SourceStage, StageExtras, Vec<StageValue>), ConvertError> {
    let tessellation = declared.tessellation;
    if declared.stage == SourceStage::Hull {
        let values = values(module, declared)?;
        let main = staged::function(module, CONTROL_POINT_FUNCTION)?;
        let constants = staged::function(module, PATCH_CONSTANT_FUNCTION)?;
        module.entry_points.clear();
        let mut pass = HullPass {
            module,
            tessellation,
            values: &values,
            reflected: Vec::new(),
        };
        let extras = pass.entry_point(main, Some(constants))?;
        let [inputs, _] = staged::place(pass.reflected, |_| 0, signatures);
        return Ok((SourceStage::Hull, extras, inputs));
    }
    let values = values(module, declared)?;
    let (function, extras) = DomainPass {
        module,
        tessellation,
        values: &values,
    }
    .inputs()?;
    hull::call_domain_inputs(module, function)?;
    Ok((SourceStage::Domain, extras, Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rspirv::dr::{Builder, Operand};
    use spirv::{AddressingModel, Capability, Decoration, FunctionControl, MemoryModel};

    /// The SPIR-V built-ins a hull or domain shader takes (`BuiltIn`'s numbers, from the SPIR-V
    /// specification): position, primitive id, invocation (the control point), patch vertices and
    /// the tessellation coordinate as inputs only, both factor arrays on either side; any other is
    /// refused by stage and side (a hull's input, a hull's output, a domain's anything).
    #[test]
    fn tessellation_built_ins_are_taken_by_side_and_refused_by_stage() {
        use spirv::BuiltIn as B;
        let input = [
            (B::Position, builtin::POSITION),
            (B::PrimitiveId, builtin::PRIMITIVE_ID),
            (B::InvocationId, builtin::TESS_CONTROL_POINT_ID),
            (B::PatchVertices, builtin::TESS_CONTROL_POINT_COUNT_IN),
            (B::TessCoord, builtin::TESS_COORD),
        ];
        let both = [
            (B::TessLevelOuter, builtin::TESS_FACTOR_OUTER),
            (B::TessLevelInner, builtin::TESS_FACTOR_INNER),
        ];
        let mut taken = 0;
        for stage in [SourceStage::Hull, SourceStage::Domain] {
            for b in (0..64).chain(4400..4500).chain(5000..5400) {
                for side in [Side::Input, Side::Output] {
                    let own: &[(B, u64)] = match side {
                        Side::Input => &input,
                        Side::Output => &[],
                    };
                    let want = both
                        .iter()
                        .chain(own)
                        .find(|(x, _)| *x as u32 == b)
                        .map(|(_, v)| *v);
                    let got = builtin_of(b, side, stage);
                    match want {
                        Some(v) => {
                            assert_eq!(got, Ok(v), "{stage:?} {b} input {}", side == Side::Input);
                            taken += 1;
                        }
                        None => assert_eq!(
                            got,
                            Err(ConvertError::Unsupported(match (stage, side) {
                                (SourceStage::Hull, Side::Input) => crate::refusal::HULL_INPUT,
                                (SourceStage::Hull, Side::Output) => crate::refusal::HULL_OUTPUT,
                                _ => crate::refusal::DOMAIN_INPUT,
                            })),
                            "{stage:?} {b} input {}",
                            side == Side::Input
                        ),
                    }
                }
            }
        }
        assert_eq!(taken, 2 * (5 + 2 * 2));
    }

    /// dxc's domain shaders of a patch of none (`ds_tri_none`) and of one control point (`ds_tri`).
    const NONE: &[u8] = include_bytes!("../../tests/own/ds_tri_none.dxil");
    const ONE: &[u8] = include_bytes!("../../tests/own/ds_tri.dxil");

    /// How the domain program's body uses its input array of none: once through each instruction
    /// that names a pointer it reads or writes through, and as a call's argument.
    #[derive(Clone, Copy, Debug)]
    enum Body {
        Nothing,
        /// Loads one element through an access chain.
        Element,
        /// The same through an in-bounds access chain.
        InBounds,
        /// The same through a pointer access chain.
        PointerChain,
        /// Loads the whole array.
        Load,
        /// Stores a whole array (loaded from a function variable) into it.
        Store,
        /// Copies the whole array into a function variable of its type.
        Copy,
        /// Copies a function variable of its type into it.
        CopyInto,
        /// Passes it to a function taking a pointer to it.
        Call,
    }

    /// Every body that reads or writes the array of none.
    const USES: [Body; 8] = [
        Body::Element,
        Body::InBounds,
        Body::PointerChain,
        Body::Load,
        Body::Store,
        Body::Copy,
        Body::CopyInto,
        Body::Call,
    ];

    /// The ids `domain` gives a test the meaning of: the input array of none (variable, its array type,
    /// its input pointer type, the function pointer type of a copy) and the four-float type it holds.
    struct Made {
        variable: u32,
        array: u32,
        pointer: u32,
        local: u32,
        vec4: u32,
    }

    /// A triangle domain program as dxil-spirv declares one taking a patch of none: an input array of
    /// none at location 0 (named and decorated), used by its body as `body` says.
    fn domain(body: Body) -> Result<(dr::Module, Made), dr::Error> {
        let mut b = Builder::new();
        b.capability(Capability::Tessellation);
        b.memory_model(AddressingModel::Logical, MemoryModel::GLSL450);
        let void = b.type_void();
        let function_type = b.type_function(void, []);
        let float = b.type_float(32, None);
        let vec4 = b.type_vector(float, 4);
        let uint = b.type_int(32, 0);
        let none = b.constant_bit32(uint, 0);
        let zero = b.constant_bit32(uint, 0);
        let array = b.type_array(vec4, none);
        let pointer = b.type_pointer(None, StorageClass::Input, array);
        let element = b.type_pointer(None, StorageClass::Input, vec4);
        let local = b.type_pointer(None, StorageClass::Function, array);
        let variable = b.variable(pointer, None, StorageClass::Input, None);
        b.name(variable, "points");
        b.decorate(variable, Decoration::Location, [Operand::LiteralBit32(0)]);
        // A call's function, taking a pointer to the array and doing nothing with it.
        let callee = match body {
            Body::Call => {
                let taking = b.type_function(void, [pointer]);
                let callee = b.begin_function(void, None, FunctionControl::NONE, taking)?;
                b.function_parameter(pointer)?;
                b.begin_block(None)?;
                b.ret()?;
                b.end_function()?;
                callee
            }
            _ => 0,
        };
        let main = b.begin_function(void, None, FunctionControl::NONE, function_type)?;
        b.begin_block(None)?;
        let copy = match body {
            Body::Store | Body::Copy | Body::CopyInto => {
                b.variable(local, None, StorageClass::Function, None)
            }
            _ => 0,
        };
        match body {
            Body::Nothing => {}
            Body::Element => {
                let at = b.access_chain(element, None, variable, [zero])?;
                b.load(vec4, None, at, None, [])?;
            }
            Body::InBounds => {
                let at = b.in_bounds_access_chain(element, None, variable, [zero])?;
                b.load(vec4, None, at, None, [])?;
            }
            Body::PointerChain => {
                let at = b.ptr_access_chain(element, None, variable, zero, [zero])?;
                b.load(vec4, None, at, None, [])?;
            }
            Body::Load => {
                b.load(array, None, variable, None, [])?;
            }
            Body::Store => {
                let whole = b.load(array, None, copy, None, [])?;
                b.store(variable, whole, None, [])?;
            }
            Body::Copy => {
                b.copy_memory(copy, variable, None, None, [])?;
            }
            Body::CopyInto => {
                b.copy_memory(variable, copy, None, None, [])?;
            }
            Body::Call => {
                b.function_call(void, None, callee, [variable])?;
            }
        }
        b.ret()?;
        b.end_function()?;
        b.entry_point(
            ExecutionModel::TessellationEvaluation,
            main,
            crate::ENTRY_POINT,
            [variable],
        );
        b.execution_mode(main, ExecutionMode::Triangles, []);
        let made = Made {
            variable,
            array,
            pointer,
            local,
            vec4,
        };
        Ok((b.module(), made))
    }

    /// Whether any instruction of `spirv` outside its functions makes or names `id`.
    fn declared(spirv: &dr::Module, id: u32) -> bool {
        let names = spirv.debug_names.iter().chain(&spirv.annotations);
        spirv
            .types_global_values
            .iter()
            .any(|i| i.result_id == Some(id))
            || names
                .into_iter()
                .any(|i| i.operands.first() == Some(&Operand::IdRef(id)))
    }

    /// A domain program of a patch of none that never reads its input array of none converts: the
    /// variable, its array type, every pointer type to that array, its name and its decoration go,
    /// and nothing else declared does. One reading or writing the array in any way (an element
    /// through each kind of access chain, the whole array loaded, stored, copied out or in, or the
    /// array passed to a function) is refused by name.
    /// dxc builds no such program from HLSL (it refuses `OutputPatch<T, 0>`, and records an unread
    /// `OutputPatch<T, 3>` as 3 points), so the program is written as dxil-spirv writes one.
    #[test]
    fn an_unread_patch_of_none_is_dropped_and_a_read_one_refused() -> Result<(), dr::Error> {
        assert_eq!(crate::container::patch_input_points(NONE), Some(0));
        let (mut spirv, made) = domain(Body::Nothing)?;
        let declared_before = spirv.types_global_values.len();
        let entry = staged::entry(&spirv, ExecutionModel::TessellationEvaluation).expect("entry");
        assert_eq!(drop_arrays_of_none(&mut spirv, &entry), Ok(()));
        for (what, id) in [
            ("variable", made.variable),
            ("array", made.array),
            ("pointer", made.pointer),
            ("function pointer", made.local),
        ] {
            assert!(!declared(&spirv, id), "{what}");
        }
        assert!(declared(&spirv, made.vec4));
        assert_eq!(spirv.types_global_values.len(), declared_before - 4);
        for body in USES {
            let (mut spirv, _) = domain(body)?;
            let entry =
                staged::entry(&spirv, ExecutionModel::TessellationEvaluation).expect("entry");
            assert_eq!(
                drop_arrays_of_none(&mut spirv, &entry),
                Err(ConvertError::Unsupported(
                    crate::refusal::DOMAIN_WITHOUT_CONTROL_POINTS
                )),
                "{body:?}"
            );
        }
        Ok(())
    }

    /// Only a domain program whose container records a patch of none has its arrays of none dropped
    /// when it is prepared: under a container of one control point the array stays (for naga's
    /// reader to refuse).
    #[test]
    fn only_a_patch_of_none_is_dropped_when_prepared() -> Result<(), dr::Error> {
        assert_eq!(crate::container::patch_input_points(ONE), Some(1));
        for (container, dropped) in [(NONE, true), (ONE, false)] {
            let (mut spirv, made) = domain(Body::Nothing)?;
            let prepared = prepare(&mut spirv, container).map(|d| d.map(|d| d.stage));
            assert_eq!(prepared, Ok(Some(SourceStage::Domain)), "{dropped}");
            assert_eq!(declared(&spirv, made.array), !dropped);
        }
        Ok(())
    }

    /// A stage value of a shape the passes cannot take (here a matrix) is refused by the name of its
    /// stage's input shape: a hull shader's as a hull input, a domain shader's as a domain input.
    #[test]
    fn a_value_of_another_shape_is_refused_by_its_stages_name() {
        use naga::{Scalar, Span, Type, TypeInner, VectorSize};
        let mut module = Module::default();
        let matrix = module.types.insert(
            Type {
                name: None,
                inner: TypeInner::Matrix {
                    columns: VectorSize::Quad,
                    rows: VectorSize::Quad,
                    scalar: Scalar::F32,
                },
            },
            Span::UNDEFINED,
        );
        module.global_variables.append(
            naga::GlobalVariable {
                name: Some(staged::value_name(VALUE_NAME, 0)),
                space: naga::AddressSpace::Private,
                binding: None,
                ty: matrix,
                init: None,
                memory_decorations: Default::default(),
            },
            Span::UNDEFINED,
        );
        for (stage, shape) in [
            (SourceStage::Hull, crate::refusal::HULL_INPUT_SHAPE),
            (SourceStage::Domain, crate::refusal::DOMAIN_INPUT_SHAPE),
        ] {
            let declared = Declared {
                stage,
                tessellation: Tessellation::default(),
                entry: Entry {
                    main: 0,
                    modes: Vec::new(),
                    values: alloc::vec![Interface {
                        id: 1,
                        side: Side::Input,
                        location: Some(0),
                        builtin: None,
                        stream: 0,
                        patch: false,
                    }],
                    constants: Vec::new(),
                },
            };
            assert_eq!(
                values(&module, &declared).err(),
                Some(ConvertError::Unsupported(shape)),
                "{stage:?}"
            );
        }
    }
}
