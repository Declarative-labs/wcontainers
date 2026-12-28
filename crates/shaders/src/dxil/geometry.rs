//! DXIL geometry shaders. dxil-spirv writes the Geometry execution model, which naga's reader lacks,
//! so the SPIR-V is made a compute program first: its stage variables private, its emits and cuts
//! calls of empty functions. The geometry pass the DXBC route uses then fills those functions and
//! builds the compute or replay form around the program's own function.

use super::staged::{self, Entry, Ids, Interface, Privatise};
use crate::container::Element;
use crate::ir::{builtin, primitive};
use crate::lower::geometry::{
    CUT, EMIT, Geometry, GeometryPass, GeometryValue, STREAM_PAST_DIRECT3D, Side,
};
use crate::{ConvertError, stage};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use naga::{Module, Statement};
use rspirv::dr::{self, Instruction};
use spirv::{BuiltIn, ExecutionMode, ExecutionModel, Op, StorageClass};
use wcontainers_gpu::{reflect::StageExtras, reflect::StageValue, reflect::VariantKey};

/// The prefix of the names given to the stage values' variables.
const VALUE_NAME: &str = "gs_value";
/// `OpEmitStreamVertex`'s and `OpEndStreamPrimitive`'s stream.
const STREAM_OPERAND: usize = 0;
/// The stream of a distance no stream 0 element holds: a number past every stream's.
const NO_STREAM: u32 = stage::STREAMS as u32;

/// Why a DXIL geometry shader is malformed.
const STREAM_NOT_CONSTANT: &str = "a geometry stream that is no constant";
const NO_PRIMITIVE: &str = "a geometry shader without its primitives";
const LOCATION_BEFORE_STREAM: &str = "an output located before its stream's first row";

/// What a geometry shader declares, read from its SPIR-V before the reader takes it.
pub(crate) struct Declared {
    input: u64,
    output: u64,
    max_vertices: u32,
    instances: u32,
    streams: u32,
    entry: Entry,
}

/// The input primitive an execution mode names, as `ir::primitive` numbers it.
fn input_primitive(mode: ExecutionMode) -> Option<u64> {
    Some(match mode {
        ExecutionMode::InputPoints => primitive::POINTS,
        ExecutionMode::InputLines => primitive::LINES,
        ExecutionMode::InputLinesAdjacency => primitive::LINES_ADJ,
        ExecutionMode::Triangles => primitive::TRIANGLES,
        ExecutionMode::InputTrianglesAdjacency => primitive::TRIANGLES_ADJ,
        _ => return None,
    })
}

fn output_primitive(mode: ExecutionMode) -> Option<u64> {
    Some(match mode {
        ExecutionMode::OutputPoints => primitive::POINTS,
        ExecutionMode::OutputLineStrip => primitive::LINES,
        ExecutionMode::OutputTriangleStrip => primitive::TRIANGLES,
        _ => return None,
    })
}

/// Makes a Geometry entry point's SPIR-V a compute program naga's reader takes, and returns what it
/// declared; `None` for any other execution model. A patch input, which no execution mode names, is
/// the container's `dxil`.
pub(crate) fn prepare(
    spirv: &mut dr::Module,
    dxil: &[u8],
) -> Result<Option<Declared>, ConvertError> {
    let Some(entry) = staged::entry(spirv, ExecutionModel::Geometry) else {
        return Ok(None);
    };
    let patch = crate::container::geometry_input_primitive(dxil)
        .and_then(|p| p.checked_sub(crate::container::FIRST_PATCH_PRIMITIVE))
        .map(|p| primitive::PATCH + 1 + u64::from(p));
    let undeclared = || ConvertError::Malformed(NO_PRIMITIVE.into());
    let mut declared = Declared {
        input: patch
            .or_else(|| entry.mode_of(input_primitive))
            .ok_or_else(undeclared)?,
        output: entry.mode_of(output_primitive).ok_or_else(undeclared)?,
        max_vertices: entry.mode_literal(ExecutionMode::OutputVertices)?,
        instances: entry.mode_literal(ExecutionMode::Invocations)?,
        streams: 1,
        entry,
    };
    let within = |stream: u32| match (stream as usize) < stage::STREAMS {
        true => Ok(stream),
        false => Err(ConvertError::Malformed(STREAM_PAST_DIRECT3D.into())),
    };
    for v in &declared.entry.values {
        if v.side == Side::Output {
            declared.streams = declared.streams.max(within(v.stream)? + 1);
        }
    }
    // Streams emitted into, which the declarations may leave undecorated.
    let stream = |i: &Instruction| {
        staged::id(i, STREAM_OPERAND)
            .and_then(|s| declared.entry.constant(s))
            .ok_or_else(|| ConvertError::Malformed(STREAM_NOT_CONSTANT.into()))
            .and_then(within)
    };
    for i in spirv.all_inst_iter() {
        if matches!(
            i.class.opcode,
            Op::EmitStreamVertex | Op::EndStreamPrimitive
        ) {
            declared.streams = declared.streams.max(stream(i)? + 1);
        }
    }
    let mut ids = Ids::of(spirv);
    let emits: Vec<u32> = (0..declared.streams).map(|_| ids.next()).collect();
    let cut = ids.next();
    let stand_ins: Vec<(u32, String)> = emits
        .iter()
        .enumerate()
        .map(|(s, &e)| (e, emit_name(s)))
        .chain([(cut, CUT.into())])
        .collect();
    let calls = |i: &Instruction| -> Result<Option<u32>, ConvertError> {
        Ok(match i.class.opcode {
            Op::EmitVertex => Some(emits[0]),
            Op::EmitStreamVertex => Some(emits[stream(i)? as usize]),
            Op::EndPrimitive | Op::EndStreamPrimitive => Some(cut),
            _ => None,
        })
    };
    let values: Vec<&Interface> = declared.entry.values.iter().collect();
    staged::privatise(
        spirv,
        ids,
        &Privatise {
            entry: &declared.entry,
            values: &values,
            prefix: VALUE_NAME,
            model: ExecutionModel::GLCompute,
            classes: &[StorageClass::Input, StorageClass::Output],
            stand_ins: &stand_ins,
            calls: &calls,
        },
    )?;
    Ok(Some(declared))
}

fn emit_name(stream: usize) -> String {
    match stream {
        0 => EMIT.into(),
        s => format!("{EMIT}{s}"),
    }
}

/// The location dxil-spirv gives each stream's first register: the rows of every stream before it
/// (`build_geometry_stream_row_offsets`), so that an output's register is its location less its
/// stream's.
fn stream_first_rows(outputs: &[Element]) -> [u32; stage::STREAMS] {
    let mut rows = [0; stage::STREAMS];
    for e in outputs {
        if let (Some(r), Some(end)) = (rows.get_mut(e.stream as usize), e.register.checked_add(1)) {
            *r = (*r).max(end);
        }
    }
    let mut first = [0; stage::STREAMS];
    for s in 1..stage::STREAMS {
        first[s] = first[s - 1] + rows[s - 1];
    }
    first
}

/// The system value name (`D3D_NAME`) of a clip or cull distance built-in as `ir::builtin` numbers
/// it. dxil-spirv declares each stage value of a geometry shader a variable of its own decorated with
/// its stream, but gathers every clip distance, and every cull distance, into one array variable of
/// no stream (`emit_stage_output_variables`: a distance's element is counted before the variable and
/// its stream decoration are made).
fn distance_system(builtin: u64) -> Option<u32> {
    use crate::ir::sysval;
    match builtin {
        builtin::CLIP_DISTANCE => Some(sysval::CLIP_DISTANCE),
        builtin::CULL_DISTANCE => Some(sysval::CULL_DISTANCE),
        _ => None,
    }
}

/// A SPIR-V built-in as `ir::builtin` numbers it, or the refusal naming it on `side`.
fn builtin_of(b: u32, side: Side) -> Result<u64, ConvertError> {
    let unsupported = |name| Err(ConvertError::Unsupported(name));
    match (BuiltIn::from_u32(b), side) {
        (Some(BuiltIn::Position), _) => Ok(builtin::POSITION),
        (Some(BuiltIn::PrimitiveId), _) => Ok(builtin::PRIMITIVE_ID),
        (Some(BuiltIn::InvocationId), Side::Input) => Ok(builtin::GS_INSTANCE_ID),
        (Some(BuiltIn::Layer), Side::Output) => Ok(builtin::LAYER_INDEX),
        (Some(BuiltIn::ViewportIndex), Side::Output) => Ok(builtin::VIEWPORT_INDEX),
        (Some(BuiltIn::ClipDistance), _) => Ok(builtin::CLIP_DISTANCE),
        (Some(BuiltIn::CullDistance), _) => Ok(builtin::CULL_DISTANCE),
        (_, Side::Input) => unsupported(crate::refusal::GEOMETRY_INPUT),
        (_, Side::Output) => unsupported(crate::refusal::GEOMETRY_OUTPUT),
    }
}

/// Builds the geometry shader's form in `module` as read from the SPIR-V [`prepare`] made: the emit
/// and cut functions filled, the reader's compute entry point replaced. Returns the stage's extras and
/// its input and output values, placed by the container's signatures.
pub(crate) fn finish(
    module: &mut Module,
    declared: &Declared,
    variant: &VariantKey,
    signatures: [&[Element]; 2],
) -> Result<(StageExtras, [Vec<StageValue>; 2]), ConvertError> {
    let main = module
        .entry_points
        .first()
        .and_then(|ep| {
            ep.function.body.iter().find_map(|s| match *s {
                Statement::Call { function, .. } => Some(function),
                _ => None,
            })
        })
        .ok_or(ConvertError::Malformed(staged::NO_MAIN.into()))?;
    module.entry_points.clear();
    let first_rows = stream_first_rows(signatures[1]);
    let mut values = Vec::new();
    for (k, v) in declared.entry.values.iter().enumerate() {
        let var = staged::value_variable(module, VALUE_NAME, k)?;
        let builtin = v.builtin.map(|b| builtin_of(b, v.side)).transpose()?;
        let location = v
            .location
            .map(|encoded| {
                let (register, component) = staged::location(encoded);
                let first = match v.side {
                    Side::Input => 0,
                    // A stream [`prepare`] held within Direct3D's.
                    Side::Output => first_rows[v.stream as usize],
                };
                register
                    .checked_sub(first)
                    .map(|register| (register, component))
                    .ok_or_else(|| ConvertError::Malformed(LOCATION_BEFORE_STREAM.into()))
            })
            .transpose()?;
        let ty = staged::ir_ty(
            module,
            module.global_variables[var].ty,
            crate::refusal::GEOMETRY_INPUT_SHAPE,
        )?;
        // A distance's variable, of no stream, is the drawn stream's (stream 0's) where stream 0's
        // output signature holds that distance, and no stream's otherwise: only the drawn stream's
        // distances are recorded and reflected, so which other stream holds it decides nothing.
        // The rule takes no side: an input distance's stream is read by nothing (the lowering
        // reads an input's distances by their builtin alone, and its reflected stream is its input
        // signature element's). Any other value is its own stream's.
        let stream = match builtin.and_then(distance_system) {
            Some(name)
                if !signatures[1]
                    .iter()
                    .any(|e| e.stream == 0 && e.system == name) =>
            {
                NO_STREAM
            }
            _ => v.stream,
        };
        values.push(GeometryValue {
            var,
            side: v.side,
            location,
            builtin,
            stream,
            ty,
        });
    }
    let mut geometry = Geometry::declared(
        declared.input,
        declared.output,
        declared.max_vertices,
        declared.instances,
        declared.streams,
    )?;
    geometry.emit = (0..geometry.streams() as usize)
        .map(|s| staged::function(module, &emit_name(s)))
        .collect::<Result<_, _>>()?;
    geometry.cut = Some(staged::function(module, CUT)?);
    let mut pass = GeometryPass {
        module,
        variant,
        geometry: &mut geometry,
        values: &values,
        reflected: Vec::new(),
    };
    pass.functions()?;
    let extras = pass.entry_point(main)?;
    let placed = staged::place(pass.reflected, |v| values[v].stream, signatures);
    Ok((extras, placed))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rspirv::dr::Operand;
    use spirv::Decoration;

    /// A stream number past Direct3D's, emitted into or declared, is refused by name before any
    /// stream mask is made of it: dxc's build of `gs_rows_streams` with its emitted stream's constant,
    /// then its outputs' stream decorations, set to the first stream past Direct3D's and to the
    /// mask's width.
    #[test]
    fn a_stream_past_direct3d_is_refused_by_name() {
        let dxil = include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/own/gs_rows_streams.dxil"
        ));
        let (words, _) = super::super::to_spirv(dxil, 0).unwrap();
        let spirv = staged::load(&words).unwrap();
        let emitted: Vec<u32> = spirv
            .all_inst_iter()
            .filter(|i| i.class.opcode == Op::EmitStreamVertex)
            .filter_map(|i| staged::id(i, STREAM_OPERAND))
            .collect();
        let stream = |i: &Instruction| staged::decorates(i, Decoration::Stream);
        assert!(!emitted.is_empty() && spirv.annotations.iter().any(stream));
        for past in [stage::STREAMS as u32, u64::BITS] {
            // The constants of the emitted streams.
            let mut emits = spirv.clone();
            for i in &mut emits.types_global_values {
                if i.class.opcode == Op::Constant
                    && i.result_id.is_some_and(|r| emitted.contains(&r))
                {
                    i.operands[0] = Operand::LiteralBit32(past);
                }
            }
            let mut declares = spirv.clone();
            for i in declares.annotations.iter_mut().filter(|i| stream(i)) {
                i.operands[staged::DECORATION_LITERAL] = Operand::LiteralBit32(past);
            }
            for mut module in [emits, declares] {
                match prepare(&mut module, dxil) {
                    Err(ConvertError::Malformed(why)) => assert_eq!(why, STREAM_PAST_DIRECT3D),
                    other => panic!("{past}: {:?}", other.map(|d| d.map(|d| d.streams))),
                }
            }
        }
    }

    /// The primitives the execution modes name, as dxbc-spirv numbers them (`PrimitiveType` in its
    /// `ir/ir.h`: points 0, lines 1, lines with adjacency 2, triangles 3, triangles with adjacency
    /// 4): an input's five modes and an output's three; every other mode names none on either side.
    #[test]
    fn execution_modes_name_their_primitives() {
        use ExecutionMode as M;
        let inputs = [
            (M::InputPoints, 0),
            (M::InputLines, 1),
            (M::InputLinesAdjacency, 2),
            (M::Triangles, 3),
            (M::InputTrianglesAdjacency, 4),
        ];
        let outputs = [
            (M::OutputPoints, 0),
            (M::OutputLineStrip, 1),
            (M::OutputTriangleStrip, 3),
        ];
        let mut named = 0;
        for m in (0..7000).filter_map(M::from_u32) {
            let want = |table: &[(M, u64)]| table.iter().find(|(x, _)| *x == m).map(|(_, p)| *p);
            assert_eq!(input_primitive(m), want(&inputs), "{m:?} input");
            assert_eq!(output_primitive(m), want(&outputs), "{m:?} output");
            named += usize::from(want(&inputs).is_some()) + usize::from(want(&outputs).is_some());
        }
        assert_eq!(named, 5 + 3);
    }

    /// A geometry shader's streams are those its outputs are declared on and those it emits into,
    /// either alone enough: dxc's build of `gs_rows_streams` declares outputs on streams 0, 1 and 2
    /// and emits into each, and its stream mask is streams 0 to 2 as it is, with every emitted
    /// stream's constant made 0, and with every output's stream decoration made 0; and in either of
    /// these with stream 2 before stream 1. One empty function stands in for each of the three
    /// streams' emits (`gs_emit`, `gs_emit1`, `gs_emit2`) and none for a stream past them.
    #[test]
    fn declared_and_emitted_streams_each_count() {
        let dxil = include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/own/gs_rows_streams.dxil"
        ));
        let (words, _) = super::super::to_spirv(dxil, 0).unwrap();
        let spirv = staged::load(&words).unwrap();
        let emitted: Vec<u32> = spirv
            .all_inst_iter()
            .filter(|i| i.class.opcode == Op::EmitStreamVertex)
            .filter_map(|i| staged::id(i, STREAM_OPERAND))
            .collect();
        let stream = |i: &Instruction| staged::decorates(i, Decoration::Stream);
        type Change = fn(&mut Operand);
        let changed = |emit: Change, declare: Change| {
            let mut module = spirv.clone();
            for i in &mut module.types_global_values {
                let emits = i.result_id.is_some_and(|r| emitted.contains(&r));
                if i.class.opcode == Op::Constant && emits {
                    emit(&mut i.operands[0]);
                }
            }
            for i in module.annotations.iter_mut().filter(|i| stream(i)) {
                declare(&mut i.operands[staged::DECORATION_LITERAL]);
            }
            module
        };
        let same: Change = |_| {};
        let none: Change = |o| *o = Operand::LiteralBit32(0);
        let turned: Change = |o| {
            let stream = o.unwrap_literal_bit32();
            *o = Operand::LiteralBit32([0, 2, 1][stream as usize]);
        };
        let candidates: Vec<String> = (0..2 * u64::BITS as usize).map(emit_name).collect();
        for (what, emit, declare) in [
            ("both", same, same),
            ("declared", none, same),
            ("emitted", same, none),
            ("declared, 2 before 1", none, turned),
            ("emitted, 2 before 1", turned, none),
        ] {
            let mut module = changed(emit, declare);
            let streams = match prepare(&mut module, dxil) {
                Ok(Some(d)) => d.streams,
                Ok(None) => panic!("{what}: no geometry shader"),
                Err(e) => panic!("{what}: {e:?}"),
            };
            assert_eq!(streams, 3, "{what}");
            let stand_ins: Vec<&str> = module
                .debug_names
                .iter()
                .filter_map(|i| match i.operands.get(1) {
                    Some(Operand::LiteralString(n)) if candidates.contains(n) => Some(n.as_str()),
                    _ => None,
                })
                .collect();
            assert_eq!(stand_ins, ["gs_emit", "gs_emit1", "gs_emit2"], "{what}");
        }
    }

    /// Each stream's first register is after those of every stream before it, a stream of no output having none.
    #[test]
    fn a_streams_registers_follow_those_of_the_streams_before() {
        let at = |stream, register| Element {
            semantic: Default::default(),
            index: 0,
            register,
            mask: 1,
            stream,
            system: 0,
            component: 0,
        };
        let outputs = [at(3, 0), at(1, 1), at(1, 0), at(2, 4)];
        assert_eq!(stream_first_rows(&outputs), [0, 0, 2, 7]);
    }

    /// The SPIR-V built-ins a geometry shader takes (`BuiltIn`'s numbers, from the SPIR-V
    /// specification): position, primitive id and the distances on either side, the invocation
    /// as an input only, the layer and viewport as outputs only; any other on either side is
    /// refused by that side.
    #[test]
    fn geometry_built_ins_are_taken_by_side() {
        // Direct3D's `D3D_NAME_CLIP_DISTANCE` and `D3D_NAME_CULL_DISTANCE`; no other built-in is a distance.
        assert_eq!(distance_system(builtin::CLIP_DISTANCE), Some(2));
        assert_eq!(distance_system(builtin::CULL_DISTANCE), Some(3));
        assert_eq!(distance_system(builtin::POSITION), None);
        use spirv::BuiltIn as B;
        let both = [
            (B::Position, builtin::POSITION),
            (B::PrimitiveId, builtin::PRIMITIVE_ID),
            (B::ClipDistance, builtin::CLIP_DISTANCE),
            (B::CullDistance, builtin::CULL_DISTANCE),
        ];
        let input = [(B::InvocationId, builtin::GS_INSTANCE_ID)];
        let output = [
            (B::Layer, builtin::LAYER_INDEX),
            (B::ViewportIndex, builtin::VIEWPORT_INDEX),
        ];
        let mut taken = 0;
        // Every built-in SPIR-V numbers up to the vendor ones, and a few past them.
        for b in (0..64).chain(4400..4500).chain(5000..5400) {
            for side in [Side::Input, Side::Output] {
                let own: &[(B, u64)] = match side {
                    Side::Input => &input,
                    Side::Output => &output,
                };
                let want = both
                    .iter()
                    .chain(own)
                    .find(|(x, _)| *x as u32 == b)
                    .map(|(_, v)| *v);
                let got = builtin_of(b, side);
                match want {
                    Some(v) => {
                        assert_eq!(got, Ok(v), "{b} input {}", side == Side::Input);
                        taken += 1;
                    }
                    None => assert_eq!(
                        got,
                        Err(ConvertError::Unsupported(match side {
                            Side::Input => crate::refusal::GEOMETRY_INPUT,
                            Side::Output => crate::refusal::GEOMETRY_OUTPUT,
                        })),
                        "{b} input {}",
                        side == Side::Input
                    ),
                }
            }
        }
        assert_eq!(taken, 4 * 2 + 1 + 2);
    }

    /// An input of a type no register holds is refused by the stage's own name for it, whichever of the inputs it is.
    #[test]
    fn an_input_no_register_holds_is_refused() {
        let dxil = include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/own/gs_values_tess.dxil"
        ));
        let (words, _) = super::super::to_spirv(dxil, 0).unwrap();
        let mut spirv = staged::load(&words).unwrap();
        let declared = prepare(&mut spirv, dxil)
            .unwrap()
            .expect("a geometry shader");
        let options = naga::front::spv::Options {
            adjust_coordinate_space: false,
            strict_capabilities: false,
            block_ctx_dump_prefix: None,
        };
        let read = super::super::widths::read(&spirv, &options).unwrap();
        let signatures = [
            crate::container::signature(dxil, &crate::container::ISG1),
            crate::container::signature(dxil, &crate::container::OSG1),
        ];
        let made = |wrong: Option<usize>| {
            let mut module = read.clone();
            if let Some(k) = wrong {
                let var = staged::value_variable(&module, VALUE_NAME, k).unwrap();
                let matrix = module.types.insert(
                    naga::Type {
                        name: None,
                        inner: naga::TypeInner::Matrix {
                            columns: naga::VectorSize::Bi,
                            rows: naga::VectorSize::Bi,
                            scalar: naga::Scalar::F32,
                        },
                    },
                    naga::Span::UNDEFINED,
                );
                module.global_variables.get_mut(var).ty = matrix;
            }
            let [inputs, outputs] = &signatures;
            let plain = VariantKey::default();
            finish(&mut module, &declared, &plain, [inputs, outputs]).map(|_| ())
        };
        assert_eq!(made(None), Ok(()));
        let inputs: Vec<usize> = (0..declared.entry.values.len())
            .filter(|&k| declared.entry.values[k].side == Side::Input)
            .collect();
        assert!(inputs.len() > 1);
        for k in inputs {
            let shape = crate::refusal::GEOMETRY_INPUT_SHAPE;
            assert_eq!(made(Some(k)), Err(ConvertError::Unsupported(shape)), "{k}");
        }
    }
}
