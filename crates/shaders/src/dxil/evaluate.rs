//! A pixel program's inputs taken at another place in the pixel (`EvaluateAttributeCentroid`,
//! `EvaluateAttributeAtSample`, `EvaluateAttributeSnapped`), which WGSL lacks. The reader reads
//! GLSL.std.450's `InterpolateAt*` as calls of stand-in functions (`front::spv::INTERPOLATE_AT_*`)
//! taking the input's value loaded through its pointer. As on the DXBC route (`lower/evaluate.rs`), the
//! entry point, where every lane of a quad runs, takes each evaluated input's slopes by derivatives once
//! the inputs are stored (an interpolated value is affine on the screen, over w where
//! perspective-correct), and each stand-in becomes a function moving the value by its slopes to the
//! place asked for. Places are in pixels from the pixel's centre; samples are at Direct3D's standard
//! positions; the centroid is Direct3D's: the centre where every sample is covered, else the first
//! covered sample.

use super::each_block;
use super::registers::decode;
use crate::ConvertError;
use crate::lower::evaluate::{
    CENTROID, PIXEL_CENTRE, PLACE, SAMPLE_POSITIONS, SLOPE_X, SLOPE_Y, W_AT, W_SLOPE,
};
use crate::variant::{FOUR_SAMPLES, SAMPLE_POSITION_STEPS, global_of, push, vector};
use alloc::format;
use alloc::vec::Vec;
use naga::front::spv::{INTERPOLATE_AT_CENTROID, INTERPOLATE_AT_OFFSET, INTERPOLATE_AT_SAMPLE};
use naga::{
    AddressSpace, BinaryOperator, Binding, Block, BuiltIn, DerivativeAxis, DerivativeControl,
    Expression, Function, FunctionArgument, FunctionResult, GlobalVariable, Handle, Interpolation,
    Literal, MathFunction, Module, Sampling, Scalar, ShaderStage, Span, Statement,
    SwizzleComponent, Type, TypeInner, VectorSize,
};
use wcontainers_gpu::reflect::SystemValue;

type Result<T> = core::result::Result<T, ConvertError>;

/// Where an evaluation takes its input.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    Centroid,
    Sample,
    Offset,
}

/// A reader's stand-in: its function, the place it evaluates at, and the value's type.
#[derive(Clone, Copy)]
struct StandIn {
    function: Handle<Function>,
    place: Place,
    ty: Handle<Type>,
}

/// An evaluated input: the reader's private copy, the entry point's argument it is stored from, and
/// the companions the entry point leaves for the evaluations (none where it is flat).
struct Input {
    global: Handle<GlobalVariable>,
    argument: usize,
    companions: Option<Companions>,
}

#[derive(Clone, Copy)]
struct Companions {
    /// The slopes of the value (times w where perspective-correct) along x and y, of its own type.
    x: Handle<GlobalVariable>,
    y: Handle<GlobalVariable>,
    /// w where the value was interpolated (none where it is not perspective-correct), and that place.
    w: Option<Handle<GlobalVariable>>,
    place: Handle<GlobalVariable>,
}

/// What the entry point leaves for every evaluation.
#[derive(Default)]
struct Shared {
    /// w's slopes (the position's w, one over the clip w), along x and y.
    w_slope: Option<Handle<GlobalVariable>>,
    centroid: Option<Handle<GlobalVariable>>,
    samples: Option<Handle<GlobalVariable>>,
}

/// What a malformed program names.
const NOT_LOADED: &str = "a value not loaded";
const NOT_FLOATS: &str = "an interpolated input not of floats";
const NO_PROGRAM: &str = "an entry point calling no program";
const NO_VALUE: &str = "a call without its value";
const NOT_FOUND: &str = "an input not found";
const NO_CENTROID: &str = "a centroid";
const NO_SAMPLES: &str = "a sample's place";
const NO_PLACE: &str = "a call's place";
const POSITION_NOT_STORED: &str = "a centroid position not stored whole into a copy by the reader";

fn malformed(what: &str) -> ConvertError {
    ConvertError::Malformed(format!(
        "{what} an evaluation elsewhere in the pixel cannot take"
    ))
}

/// Replaces every evaluation of an input elsewhere in the pixel in `module`, drawn into targets of
/// `samples` samples. Gives the system values it added to the entry point to compute them, which the
/// program's reflection leaves out.
/// `position` is how dxil-spirv decorated the position input ([`position_sampling`]): one declared at
/// the centroid is moved there, from where the hardware took it.
pub(super) fn inputs(
    module: &mut Module,
    samples: u8,
    position: Option<Sampling>,
) -> Result<Vec<SystemValue>> {
    let mut added = Vec::new();
    let mut shared = Shared::default();
    let fragment = module
        .entry_points
        .first()
        .is_some_and(|e| e.stage == ShaderStage::Fragment);
    // Where the centroid is depends on the targets' sample count.
    if position == Some(Sampling::Centroid) && fragment && samples == 0 {
        return Err(ConvertError::Unsupported(crate::refusal::SAMPLE_COUNT));
    }
    if position == Some(Sampling::Centroid) && fragment && samples > 1 {
        if per_sample(&module.entry_points[0].function) {
            return Err(ConvertError::Unsupported(
                crate::refusal::CENTROID_POSITION_PER_SAMPLE,
            ));
        }
        centroid_position(module, samples, &mut shared, &mut added)?;
    }
    let stand_ins = stand_ins(module);
    if stand_ins.is_empty() {
        return Ok(added);
    }
    if module.entry_points[0].stage != ShaderStage::Fragment {
        return Err(ConvertError::Unsupported(crate::refusal::INTERPOLATE_AT));
    }
    let stored = stored_inputs(&module.entry_points[0].function);
    // Each evaluated input, with the places it is evaluated at and whether it is read otherwise.
    let mut evaluated: Vec<(Handle<GlobalVariable>, usize, bool)> = Vec::new();
    let mut read_plainly = Vec::new();
    for f in functions(module) {
        let mut at_samples = Vec::new();
        for (value, place) in calls(f, &stand_ins) {
            let (_, g) = evaluated_global(f, value)?;
            let &(_, argument) = stored
                .iter()
                .find(|(s, _)| *s == g)
                .ok_or(ConvertError::Unsupported(crate::refusal::INTERPOLATE_AT))?;
            match evaluated.iter_mut().find(|e| e.0 == g) {
                Some(e) => e.2 &= place == Place::Sample,
                None => evaluated.push((g, argument, place == Place::Sample)),
            }
            if place == Place::Sample {
                at_samples.push(value);
            }
        }
        for (h, e) in f.expressions.iter() {
            if let Expression::Load { pointer } = *e
                && !at_samples.contains(&h)
                && let Some(g) = global_of(f, pointer)
            {
                read_plainly.push(g);
            }
        }
    }
    let ep = &mut module.entry_points[0].function;
    if per_sample(ep) {
        for &(g, argument, only_at_samples) in &evaluated {
            if only_at_samples && !read_plainly.contains(&g) {
                interpolate_at_sample(ep, argument);
            }
        }
    }

    let inputs = declare(module, &evaluated, &mut shared)?;
    let mut ep = core::mem::take(&mut module.entry_points[0].function);
    let done = prologue(
        module,
        &mut ep,
        &inputs,
        &stand_ins,
        samples,
        &mut shared,
        &mut added,
    );
    module.entry_points[0].function = ep;
    done?;
    for s in &stand_ins {
        module.functions[s.function] = evaluation(module, s);
    }
    let callers: Vec<_> = module
        .functions
        .iter()
        .map(|(h, _)| h)
        .filter(|h| !stand_ins.iter().any(|s| s.function == *h))
        .collect();
    for h in callers {
        let mut f = core::mem::take(&mut module.functions[h]);
        let done = replace(module, &mut f, &stand_ins, &inputs, &shared);
        module.functions[h] = f;
        done?;
    }
    let mut f = core::mem::take(&mut module.entry_points[0].function);
    let done = replace(module, &mut f, &stand_ins, &inputs, &shared);
    module.entry_points[0].function = f;
    done?;
    Ok(added)
}

fn stand_ins(module: &Module) -> Vec<StandIn> {
    module
        .functions
        .iter()
        .filter_map(|(function, f)| {
            let place = match f.name.as_deref()? {
                INTERPOLATE_AT_CENTROID => Place::Centroid,
                INTERPOLATE_AT_SAMPLE => Place::Sample,
                INTERPOLATE_AT_OFFSET => Place::Offset,
                _ => return None,
            };
            Some(StandIn {
                function,
                place,
                ty: f.result.as_ref()?.ty,
            })
        })
        .collect()
}

/// The functions that may call a stand-in: every other function and the entry point.
fn functions(module: &Module) -> impl Iterator<Item = &Function> {
    module
        .functions
        .iter()
        .filter(|(_, f)| !is_stand_in(f))
        .map(|(_, f)| f)
        .chain(core::iter::once(&module.entry_points[0].function))
}

fn is_stand_in(f: &Function) -> bool {
    matches!(
        f.name.as_deref(),
        Some(INTERPOLATE_AT_CENTROID | INTERPOLATE_AT_SAMPLE | INTERPOLATE_AT_OFFSET)
    )
}

/// The reader's private copies of the entry point's located inputs, and the argument each is stored
/// from.
fn stored_inputs(ep: &Function) -> Vec<(Handle<GlobalVariable>, usize)> {
    ep.body
        .iter()
        .filter_map(|s| match *s {
            Statement::Store { pointer, value } => {
                match (&ep.expressions[pointer], &ep.expressions[value]) {
                    (&Expression::GlobalVariable(g), &Expression::FunctionArgument(i))
                        if matches!(
                            ep.arguments.get(i as usize)?.binding,
                            Some(Binding::Location { .. })
                        ) =>
                    {
                        Some((g, i as usize))
                    }
                    _ => None,
                }
            }
            _ => None,
        })
        .collect()
}

/// The value argument and place of every call of a stand-in in `f`.
fn calls(f: &Function, stand_ins: &[StandIn]) -> Vec<(Handle<Expression>, Place)> {
    let mut found = Vec::new();
    let mut stack = alloc::vec![&f.body];
    while let Some(block) = stack.pop() {
        for s in block.iter() {
            match s {
                Statement::Call {
                    function,
                    arguments,
                    ..
                } => {
                    if let (Some(s), Some(&value)) = (
                        stand_ins.iter().find(|s| s.function == *function),
                        arguments.first(),
                    ) {
                        found.push((value, s.place));
                    }
                }
                Statement::Block(b) => stack.push(b),
                Statement::If { accept, reject, .. } => stack.extend([accept, reject]),
                Statement::Loop {
                    body, continuing, ..
                } => stack.extend([body, continuing]),
                Statement::Switch { cases, .. } => stack.extend(cases.iter().map(|c| &c.body)),
                _ => {}
            }
        }
    }
    found
}

/// The pointer an evaluation's value is loaded through, and the input it points into.
fn evaluated_global(
    f: &Function,
    value: Handle<Expression>,
) -> Result<(Handle<Expression>, Handle<GlobalVariable>)> {
    match f.expressions[value] {
        Expression::Load { pointer } => global_of(f, pointer)
            .map(|g| (pointer, g))
            .ok_or(ConvertError::Unsupported(crate::refusal::INTERPOLATE_AT)),
        _ => Err(malformed(NOT_LOADED)),
    }
}

/// Whether the program runs once per sample.
fn per_sample(ep: &Function) -> bool {
    ep.arguments.iter().any(|a| {
        matches!(
            a.binding,
            Some(
                Binding::BuiltIn(BuiltIn::SampleIndex)
                    | Binding::Location {
                        sampling: Some(Sampling::Sample),
                        ..
                    }
            )
        )
    })
}

/// Interpolates the input of argument `argument` at the sample being run, where it is read only through
/// evaluations at samples and shares its register with nothing, so that an evaluation at that sample is
/// the interpolated value itself, as the hardware gives it.
fn interpolate_at_sample(ep: &mut Function, argument: usize) {
    let register = |a: &FunctionArgument| match a.binding {
        Some(Binding::Location { location, .. }) => Some(decode(location).0),
        _ => None,
    };
    let own = register(&ep.arguments[argument]);
    let shared = ep
        .arguments
        .iter()
        .filter(|a| own.is_some() && register(a) == own)
        .count()
        > 1;
    if let Some(Binding::Location {
        interpolation,
        sampling,
        ..
    }) = &mut ep.arguments[argument].binding
        && !shared
        && !matches!(interpolation, Some(Interpolation::Flat))
        && !matches!(sampling, Some(Sampling::Centroid))
    {
        interpolation.get_or_insert(Interpolation::Perspective);
        *sampling = Some(Sampling::Sample);
    }
}

/// How the input of argument `argument` is interpolated: its interpolation (the reader leaves an
/// array's unset: perspective then) and sampling.
fn interpolation(ep: &Function, argument: usize) -> (Interpolation, Option<Sampling>) {
    match ep.arguments[argument].binding {
        Some(Binding::Location {
            interpolation,
            sampling,
            ..
        }) => (
            interpolation.unwrap_or(Interpolation::Perspective),
            sampling,
        ),
        _ => (Interpolation::Perspective, None),
    }
}

fn float(module: &Module, ty: Handle<Type>) -> bool {
    let scalar = match module.types[ty].inner {
        TypeInner::Array { base, .. } => return float(module, base),
        TypeInner::Scalar(s) | TypeInner::Vector { scalar: s, .. } => s,
        _ => return false,
    };
    scalar == Scalar::F32
}

fn private(
    module: &mut Module,
    name: alloc::string::String,
    ty: Handle<Type>,
) -> Handle<GlobalVariable> {
    module.global_variables.append(
        GlobalVariable {
            name: Some(name),
            space: AddressSpace::Private,
            binding: None,
            ty,
            init: None,
            memory_decorations: Default::default(),
        },
        Span::UNDEFINED,
    )
}

fn f32_type(module: &mut Module) -> Handle<Type> {
    module.types.insert(
        Type {
            name: None,
            inner: TypeInner::Scalar(Scalar::F32),
        },
        Span::UNDEFINED,
    )
}

/// Declares the companions of every evaluated input that is interpolated.
fn declare(
    module: &mut Module,
    evaluated: &[(Handle<GlobalVariable>, usize, bool)],
    shared: &mut Shared,
) -> Result<Vec<Input>> {
    let vec2 = vector(module, VectorSize::Bi as u8, Scalar::F32);
    let f32_ty = f32_type(module);
    let mut inputs = Vec::new();
    for (i, &(global, argument, _)) in evaluated.iter().enumerate() {
        let ty = module.global_variables[global].ty;
        let (modes, _) = interpolation(&module.entry_points[0].function, argument);
        let companions = match modes {
            Interpolation::Flat => None,
            _ if !float(module, ty) => {
                return Err(malformed(NOT_FLOATS));
            }
            _ => {
                let perspective = modes == Interpolation::Perspective;
                if perspective && shared.w_slope.is_none() {
                    shared.w_slope = Some(private(module, W_SLOPE.into(), vec2));
                }
                Some(Companions {
                    x: private(module, format!("{SLOPE_X}{i}"), ty),
                    y: private(module, format!("{SLOPE_Y}{i}"), ty),
                    w: perspective.then(|| private(module, format!("{W_AT}{i}"), f32_ty)),
                    place: private(module, format!("{PLACE}{i}"), vec2),
                })
            }
        };
        inputs.push(Input {
            global,
            argument,
            companions,
        });
    }
    Ok(inputs)
}

/// The table of sample positions of the targets' sample count, in pixels from the centre.
fn sample_positions(
    module: &mut Module,
    shared: &mut Shared,
    samples: u8,
) -> Result<Handle<GlobalVariable>> {
    if let Some(g) = shared.samples {
        return Ok(g);
    }
    let positions: &[(f32, f32)] = match samples {
        1 => &[(0.0, 0.0)],
        n if usize::from(n) == FOUR_SAMPLES.len() => &FOUR_SAMPLES,
        _ => return Err(ConvertError::Unsupported(crate::refusal::SAMPLE_COUNT)),
    };
    let vec2 = vector(module, VectorSize::Bi as u8, Scalar::F32);
    let array = module.types.insert(
        Type {
            name: None,
            inner: TypeInner::Array {
                base: vec2,
                size: naga::ArraySize::Constant(
                    core::num::NonZeroU32::new(positions.len() as u32).expect("positions"),
                ),
                stride: core::mem::size_of::<[f32; 2]>() as u32,
            },
        },
        Span::UNDEFINED,
    );
    let mut components = Vec::new();
    for &(x, y) in positions {
        let xy = [x, y]
            .map(|v| {
                module.global_expressions.append(
                    Expression::Literal(Literal::F32(v / SAMPLE_POSITION_STEPS)),
                    Span::UNDEFINED,
                )
            })
            .to_vec();
        components.push(module.global_expressions.append(
            Expression::Compose {
                ty: vec2,
                components: xy,
            },
            Span::UNDEFINED,
        ));
    }
    let init = module.global_expressions.append(
        Expression::Compose {
            ty: array,
            components,
        },
        Span::UNDEFINED,
    );
    let g = module.global_variables.append(
        GlobalVariable {
            name: Some(SAMPLE_POSITIONS.into()),
            space: AddressSpace::Private,
            binding: None,
            ty: array,
            init: Some(init),
            memory_decorations: Default::default(),
        },
        Span::UNDEFINED,
    );
    shared.samples = Some(g);
    Ok(g)
}

/// The entry point's argument for `builtin`, added where the program has none (and then listed in
/// `added`).
fn argument(
    f: &mut Function,
    body: &mut Block,
    builtin: BuiltIn,
    ty: Handle<Type>,
    added: &mut Vec<SystemValue>,
) -> Handle<Expression> {
    let same = |b: &Option<Binding>| match (b, builtin) {
        (Some(Binding::BuiltIn(BuiltIn::Position { .. })), BuiltIn::Position { .. }) => true,
        (Some(Binding::BuiltIn(b)), _) => *b == builtin,
        _ => false,
    };
    let index = match f.arguments.iter().position(|a| same(&a.binding)) {
        Some(i) => i,
        None => {
            f.arguments.push(FunctionArgument {
                name: None,
                ty,
                binding: Some(Binding::BuiltIn(builtin)),
            });
            added.push(match builtin {
                BuiltIn::Position { .. } => SystemValue::Position,
                BuiltIn::SampleMask => SystemValue::Coverage,
                _ => SystemValue::SampleIndex,
            });
            f.arguments.len() - 1
        }
    };
    push(f, body, Expression::FunctionArgument(index as u32))
}

fn binary(
    f: &mut Function,
    body: &mut Block,
    op: BinaryOperator,
    left: Handle<Expression>,
    right: Handle<Expression>,
) -> Handle<Expression> {
    push(f, body, Expression::Binary { op, left, right })
}

fn math(
    f: &mut Function,
    body: &mut Block,
    fun: MathFunction,
    arg: Handle<Expression>,
    arg1: Option<Handle<Expression>>,
) -> Handle<Expression> {
    push(
        f,
        body,
        Expression::Math {
            fun,
            arg,
            arg1,
            arg2: None,
            arg3: None,
        },
    )
}

fn load_global(
    f: &mut Function,
    body: &mut Block,
    g: Handle<GlobalVariable>,
) -> Handle<Expression> {
    let pointer = push(f, body, Expression::GlobalVariable(g));
    push(f, body, Expression::Load { pointer })
}

fn store(body: &mut Block, pointer: Handle<Expression>, value: Handle<Expression>) {
    body.push(Statement::Store { pointer, value }, Span::UNDEFINED);
}

fn slopes(f: &mut Function, body: &mut Block, v: Handle<Expression>) -> [Handle<Expression>; 2] {
    [DerivativeAxis::X, DerivativeAxis::Y].map(|axis| {
        push(
            f,
            body,
            Expression::Derivative {
                axis,
                ctrl: DerivativeControl::None,
                expr: v,
            },
        )
    })
}

/// Where the position was taken, from the pixel's centre, its w (one over the clip w) and w's
/// slopes along x and y.
#[derive(Clone, Copy)]
struct Taken {
    taken: Handle<Expression>,
    w: Handle<Expression>,
    w_slopes: Handle<Expression>,
}

/// The position's `Taken`, its w's slopes stored into `w_slope`.
fn position_taken(
    ep: &mut Function,
    body: &mut Block,
    w_slope: Handle<GlobalVariable>,
    [vec2, vec4]: [Handle<Type>; 2],
    added: &mut Vec<SystemValue>,
) -> Taken {
    let position = argument(
        ep,
        body,
        BuiltIn::Position { invariant: false },
        vec4,
        added,
    );
    let xy = push(
        ep,
        body,
        Expression::Swizzle {
            size: VectorSize::Bi,
            vector: position,
            pattern: [
                SwizzleComponent::X,
                SwizzleComponent::Y,
                SwizzleComponent::X,
                SwizzleComponent::X,
            ],
        },
    );
    let floor = math(ep, body, MathFunction::Floor, xy, None);
    let half = push(ep, body, Expression::Literal(Literal::F32(PIXEL_CENTRE)));
    let half = push(
        ep,
        body,
        Expression::Splat {
            size: VectorSize::Bi,
            value: half,
        },
    );
    let centre = binary(ep, body, BinaryOperator::Add, floor, half);
    let taken = binary(ep, body, BinaryOperator::Subtract, xy, centre);
    let w = push(
        ep,
        body,
        Expression::AccessIndex {
            base: position,
            index: VectorSize::Quad as u32 - 1,
        },
    );
    let [wx, wy] = slopes(ep, body, w);
    let w_slopes = push(
        ep,
        body,
        Expression::Compose {
            ty: vec2,
            components: alloc::vec![wx, wy],
        },
    );
    let pointer = push(ep, body, Expression::GlobalVariable(w_slope));
    store(body, pointer, w_slopes);
    Taken { taken, w, w_slopes }
}

/// In the entry point `ep`, once the inputs are stored and before the program runs: the slopes and
/// places the evaluations read.
fn prologue(
    module: &mut Module,
    ep: &mut Function,
    inputs: &[Input],
    stand_ins: &[StandIn],
    samples: u8,
    shared: &mut Shared,
    added: &mut Vec<SystemValue>,
) -> Result<()> {
    let vec2 = vector(module, VectorSize::Bi as u8, Scalar::F32);
    let vec4 = vector(module, VectorSize::Quad as u8, Scalar::F32);
    let u32_ty = module.types.insert(
        Type {
            name: None,
            inner: TypeInner::Scalar(Scalar::U32),
        },
        Span::UNDEFINED,
    );
    let mut body = Block::new();
    let zero = push(ep, &mut body, Expression::ZeroValue(vec2));
    if stand_ins.iter().any(|s| s.place == Place::Sample) {
        sample_positions(module, shared, samples)?;
    }
    let taken = shared
        .w_slope
        .map(|g| position_taken(ep, &mut body, g, [vec2, vec4], added));

    if stand_ins.iter().any(|s| s.place == Place::Centroid) {
        let centroid = if samples > 1 {
            let table = sample_positions(module, shared, samples)?;
            direct3d_centroid(ep, &mut body, (table, samples), u32_ty, zero, added)
        } else {
            zero
        };
        let g = private(module, CENTROID.into(), vec2);
        shared.centroid = Some(g);
        let pointer = push(ep, &mut body, Expression::GlobalVariable(g));
        store(&mut body, pointer, centroid);
    }

    for input in inputs {
        let Some(c) = input.companions else {
            continue;
        };
        let place = match interpolation(ep, input.argument).1 {
            Some(Sampling::Sample) => {
                let table = sample_positions(module, shared, samples)?;
                let index = argument(ep, &mut body, BuiltIn::SampleIndex, u32_ty, added);
                sample_position(ep, &mut body, table, index)
            }
            // The hardware's centroid is not Direct3D's rule everywhere, and the slopes between lanes
            // interpolated at different places are not the value's.
            Some(Sampling::Centroid) if samples > 1 => {
                return Err(ConvertError::Unsupported(
                    crate::refusal::EVALUATED_CENTROID_INPUT,
                ));
            }
            _ => zero,
        };
        let pointer = push(ep, &mut body, Expression::GlobalVariable(c.place));
        store(&mut body, pointer, place);
        let w_at = match (c.w, taken) {
            (Some(g), Some(Taken { taken, w, w_slopes })) => {
                let moved = binary(ep, &mut body, BinaryOperator::Subtract, place, taken);
                let along = math(ep, &mut body, MathFunction::Dot, w_slopes, Some(moved));
                let w_at = binary(ep, &mut body, BinaryOperator::Add, w, along);
                let pointer = push(ep, &mut body, Expression::GlobalVariable(g));
                store(&mut body, pointer, w_at);
                Some(w_at)
            }
            _ => None,
        };
        let rows = match module.types[module.global_variables[input.global].ty].inner {
            TypeInner::Array {
                size: naga::ArraySize::Constant(n),
                ..
            } => Some(n.get()),
            _ => None,
        };
        let element =
            |ep: &mut Function, body: &mut Block, g: Handle<GlobalVariable>, row: Option<u32>| {
                let p = push(ep, body, Expression::GlobalVariable(g));
                match row {
                    Some(index) => push(ep, body, Expression::AccessIndex { base: p, index }),
                    None => p,
                }
            };
        let each: Vec<Option<u32>> = match rows {
            Some(n) => (0..n).map(Some).collect(),
            None => alloc::vec![None],
        };
        for row in each {
            let pointer = element(ep, &mut body, input.global, row);
            let mut v = push(ep, &mut body, Expression::Load { pointer });
            if let Some(w_at) = w_at {
                v = binary(ep, &mut body, BinaryOperator::Multiply, v, w_at);
            }
            let [x, y] = slopes(ep, &mut body, v);
            let px = element(ep, &mut body, c.x, row);
            store(&mut body, px, x);
            let py = element(ep, &mut body, c.y, row);
            store(&mut body, py, y);
        }
    }

    let at = ep
        .body
        .iter()
        .position(|s| matches!(s, Statement::Call { .. }))
        .ok_or_else(|| malformed(NO_PROGRAM))?;
    ep.body.splice(at..at, body);
    Ok(())
}

fn sample_position(
    f: &mut Function,
    body: &mut Block,
    table: Handle<GlobalVariable>,
    index: Handle<Expression>,
) -> Handle<Expression> {
    let p = push(f, body, Expression::GlobalVariable(table));
    let p = push(f, body, Expression::Access { base: p, index });
    push(f, body, Expression::Load { pointer: p })
}

/// Direct3D's centroid of `samples` samples, from the centre: the centre (`zero`) where every sample is
/// covered, else the first covered one.
fn direct3d_centroid(
    ep: &mut Function,
    body: &mut Block,
    (table, samples): (Handle<GlobalVariable>, u8),
    u32_ty: Handle<Type>,
    zero: Handle<Expression>,
    added: &mut Vec<SystemValue>,
) -> Handle<Expression> {
    let mask = argument(ep, body, BuiltIn::SampleMask, u32_ty, added);
    let all = push(
        ep,
        body,
        Expression::Literal(Literal::U32(u32::MAX >> (u32::BITS - u32::from(samples)))),
    );
    let full = binary(ep, body, BinaryOperator::Equal, mask, all);
    let first = math(ep, body, MathFunction::FirstTrailingBit, mask, None);
    let first = sample_position(ep, body, table, first);
    push(
        ep,
        body,
        Expression::Select {
            condition: full,
            accept: zero,
            reject: first,
        },
    )
}

/// How dxil-spirv decorated the position input of `spirv`: `Centroid` or `Sample` where the program
/// declares it so (naga's reader keeps no sampling for a built-in).
pub(super) fn position_sampling(spirv: &rspirv::dr::Module) -> Option<Sampling> {
    use super::staged::{DECORATION_LITERAL, DECORATION_TARGET, decorates, id};
    use rspirv::dr::Operand;
    use spirv::{BuiltIn as SpvBuiltIn, Decoration};
    let position = spirv.annotations.iter().find_map(|i| {
        let built_in = i.operands.get(DECORATION_LITERAL);
        (decorates(i, Decoration::BuiltIn)
            && built_in == Some(&Operand::BuiltIn(SpvBuiltIn::FragCoord)))
        .then(|| id(i, DECORATION_TARGET))
        .flatten()
    })?;
    spirv.annotations.iter().find_map(|i| {
        let sampling = [
            (Decoration::Centroid, Sampling::Centroid),
            (Decoration::Sample, Sampling::Sample),
        ]
        .into_iter()
        .find(|(d, _)| decorates(i, *d))?
        .1;
        (id(i, DECORATION_TARGET) == Some(position)).then_some(sampling)
    })
}

/// Moves the position of a program declaring it at the centroid there: once the reader has stored
/// the position argument into its copy, the copy becomes the position plus its slopes times the way
/// from where the hardware took it to Direct3D's centroid (the program runs once a pixel).
fn centroid_position(
    module: &mut Module,
    samples: u8,
    shared: &mut Shared,
    added: &mut Vec<SystemValue>,
) -> Result<()> {
    let ep = &module.entry_points[0].function;
    let copy = ep.body.iter().find_map(|s| match *s {
        Statement::Store { pointer, value } => {
            match (&ep.expressions[pointer], &ep.expressions[value]) {
                (&Expression::GlobalVariable(g), &Expression::FunctionArgument(i))
                    if matches!(
                        ep.arguments.get(i as usize)?.binding,
                        Some(Binding::BuiltIn(BuiltIn::Position { .. }))
                    ) =>
                {
                    Some((g, i))
                }
                _ => None,
            }
        }
        _ => None,
    });
    let not_stored = || ConvertError::Malformed(POSITION_NOT_STORED.into());
    let (copy, index) = copy.ok_or_else(not_stored)?;
    if module.types[module.global_variables[copy].ty].inner
        != (TypeInner::Vector {
            size: VectorSize::Quad,
            scalar: Scalar::F32,
        })
    {
        return Err(not_stored());
    }
    let vec2 = vector(module, VectorSize::Bi as u8, Scalar::F32);
    let u32_ty = module.types.insert(
        Type {
            name: None,
            inner: TypeInner::Scalar(Scalar::U32),
        },
        Span::UNDEFINED,
    );
    let table = sample_positions(module, shared, samples)?;
    let mut ep = core::mem::take(&mut module.entry_points[0].function);
    let f = &mut ep;
    let mut body = Block::new();
    let position = push(f, &mut body, Expression::FunctionArgument(index));
    let xy = push(
        f,
        &mut body,
        Expression::Swizzle {
            size: VectorSize::Bi,
            vector: position,
            pattern: [
                SwizzleComponent::X,
                SwizzleComponent::Y,
                SwizzleComponent::X,
                SwizzleComponent::X,
            ],
        },
    );
    let floor = math(f, &mut body, MathFunction::Floor, xy, None);
    let half = push(
        f,
        &mut body,
        Expression::Literal(Literal::F32(PIXEL_CENTRE)),
    );
    let half = push(
        f,
        &mut body,
        Expression::Splat {
            size: VectorSize::Bi,
            value: half,
        },
    );
    let centre = binary(f, &mut body, BinaryOperator::Add, floor, half);
    let taken = binary(f, &mut body, BinaryOperator::Subtract, xy, centre);
    let zero = push(f, &mut body, Expression::ZeroValue(vec2));
    let centroid = direct3d_centroid(f, &mut body, (table, samples), u32_ty, zero, added);
    let moved = binary(f, &mut body, BinaryOperator::Subtract, centroid, taken);
    let [px, py] = slopes(f, &mut body, position);
    let [mx, my] =
        [0, 1].map(|index| push(f, &mut body, Expression::AccessIndex { base: moved, index }));
    let along_x = binary(f, &mut body, BinaryOperator::Multiply, px, mx);
    let along_y = binary(f, &mut body, BinaryOperator::Multiply, py, my);
    let at = binary(f, &mut body, BinaryOperator::Add, position, along_x);
    let at = binary(f, &mut body, BinaryOperator::Add, at, along_y);
    let pointer = push(f, &mut body, Expression::GlobalVariable(copy));
    store(&mut body, pointer, at);
    let first_call = f
        .body
        .iter()
        .position(|s| matches!(s, Statement::Call { .. }));
    let done = match first_call {
        Some(at) => {
            f.body.splice(at..at, body);
            Ok(())
        }
        None => Err(malformed(NO_PROGRAM)),
    };
    module.entry_points[0].function = ep;
    done
}

/// The function a stand-in becomes. Of floats: the value, its slopes along x and y, w where it was
/// interpolated and w's slopes (1 and zero where it is not perspective-correct), that place and the
/// place asked for, giving the value there (the value itself at its own place, unrounded by the w
/// division). Of other values (flat): the value.
fn evaluation(module: &mut Module, s: &StandIn) -> Function {
    let ty = s.ty;
    let name = module.functions[s.function].name.clone();
    let mut f = Function {
        name,
        result: Some(FunctionResult { ty, binding: None }),
        ..Default::default()
    };
    let parameter = |f: &mut Function, ty| {
        f.arguments.push(FunctionArgument {
            name: None,
            ty,
            binding: None,
        });
        f.expressions.append(
            Expression::FunctionArgument(f.arguments.len() as u32 - 1),
            Span::UNDEFINED,
        )
    };
    let v = parameter(&mut f, ty);
    let mut body = Block::new();
    if !float(module, ty) {
        body.push(Statement::Return { value: Some(v) }, Span::UNDEFINED);
        f.body = body;
        return f;
    }
    let vec2 = vector(module, VectorSize::Bi as u8, Scalar::F32);
    let f32_ty = f32_type(module);
    let sx = parameter(&mut f, ty);
    let sy = parameter(&mut f, ty);
    let w = parameter(&mut f, f32_ty);
    let w_slopes = parameter(&mut f, vec2);
    let place = parameter(&mut f, vec2);
    let target = parameter(&mut f, vec2);
    let b = &mut body;
    let d = binary(&mut f, b, BinaryOperator::Subtract, target, place);
    let dx = push(&mut f, b, Expression::AccessIndex { base: d, index: 0 });
    let dy = push(&mut f, b, Expression::AccessIndex { base: d, index: 1 });
    let along_x = binary(&mut f, b, BinaryOperator::Multiply, sx, dx);
    let along_y = binary(&mut f, b, BinaryOperator::Multiply, sy, dy);
    let along = binary(&mut f, b, BinaryOperator::Add, along_x, along_y);
    let w_along = math(&mut f, b, MathFunction::Dot, w_slopes, Some(d));
    let w_there = binary(&mut f, b, BinaryOperator::Add, w, w_along);
    let scaled = binary(&mut f, b, BinaryOperator::Multiply, v, w);
    let there = binary(&mut f, b, BinaryOperator::Add, scaled, along);
    // A vector is divided by a vector.
    let w_there = match module.types[ty].inner {
        TypeInner::Vector { size, .. } => {
            let value = w_there;
            push(&mut f, b, Expression::Splat { size, value })
        }
        _ => w_there,
    };
    let there = binary(&mut f, b, BinaryOperator::Divide, there, w_there);
    let zero = push(&mut f, b, Expression::ZeroValue(vec2));
    let same = binary(&mut f, b, BinaryOperator::Equal, d, zero);
    let same = push(
        &mut f,
        b,
        Expression::Relational {
            fun: naga::RelationalFunction::All,
            argument: same,
        },
    );
    let value = push(
        &mut f,
        b,
        Expression::Select {
            condition: same,
            accept: v,
            reject: there,
        },
    );
    body.push(Statement::Return { value: Some(value) }, Span::UNDEFINED);
    f.body = body;
    f
}

/// `pointer`, a place in `from` reached through accesses, as the same place in `to`.
fn rebased(
    f: &mut Function,
    body: &mut Block,
    pointer: Handle<Expression>,
    to: Handle<GlobalVariable>,
) -> Handle<Expression> {
    match f.expressions[pointer] {
        Expression::Access { base, index } => {
            let base = rebased(f, body, base, to);
            push(f, body, Expression::Access { base, index })
        }
        Expression::AccessIndex { base, index } => {
            let base = rebased(f, body, base, to);
            push(f, body, Expression::AccessIndex { base, index })
        }
        _ => push(f, body, Expression::GlobalVariable(to)),
    }
}

/// Gives each call of a stand-in in `f`, a function taken out of `module`, the arguments its
/// evaluation takes.
fn replace(
    module: &mut Module,
    f: &mut Function,
    stand_ins: &[StandIn],
    inputs: &[Input],
    shared: &Shared,
) -> Result<()> {
    let vec2 = vector(module, VectorSize::Bi as u8, Scalar::F32);
    let mut body = core::mem::take(&mut f.body);
    let mut failed = None;
    each_block(&mut body, &mut |block: &mut Block| {
        for (statement, span) in core::mem::take(block).span_into_iter() {
            let stand_in = match statement {
                Statement::Call { function, .. } if failed.is_none() => {
                    stand_ins.iter().find(|s| s.function == function).copied()
                }
                _ => None,
            };
            let (
                Some(s),
                Statement::Call {
                    function,
                    arguments,
                    result,
                },
            ) = (stand_in, &statement)
            else {
                block.push(statement, span);
                continue;
            };
            let mut made = Block::new();
            match evaluation_arguments(module, f, &mut made, s, arguments, inputs, shared, vec2) {
                Ok(arguments) => {
                    block.append(&mut made);
                    block.push(
                        Statement::Call {
                            function: *function,
                            arguments,
                            result: *result,
                        },
                        span,
                    );
                }
                Err(e) => {
                    failed = Some(e);
                    block.push(statement, span);
                }
            }
        }
    });
    f.body = body;
    failed.map_or(Ok(()), Err)
}

/// The arguments of `s`'s evaluation for a call of it with `arguments`, made in `body`.
#[allow(clippy::too_many_arguments)]
fn evaluation_arguments(
    module: &Module,
    f: &mut Function,
    body: &mut Block,
    s: StandIn,
    arguments: &[Handle<Expression>],
    inputs: &[Input],
    shared: &Shared,
    vec2: Handle<Type>,
) -> Result<Vec<Handle<Expression>>> {
    let &[value, ref place @ ..] = arguments else {
        return Err(malformed(NO_VALUE));
    };
    if !float(module, s.ty) {
        return Ok(alloc::vec![value]);
    }
    let (pointer, g) = evaluated_global(f, value)?;
    let input = inputs
        .iter()
        .find(|i| i.global == g)
        .ok_or_else(|| malformed(NOT_FOUND))?;
    let one = push(f, body, Expression::Literal(Literal::F32(1.0)));
    let zero = push(f, body, Expression::ZeroValue(vec2));
    let Some(c) = input.companions else {
        // Flat: the value itself.
        let none = push(f, body, Expression::ZeroValue(s.ty));
        return Ok(alloc::vec![value, none, none, one, zero, zero, zero]);
    };
    let x = rebased(f, body, pointer, c.x);
    let x = push(f, body, Expression::Load { pointer: x });
    let y = rebased(f, body, pointer, c.y);
    let y = push(f, body, Expression::Load { pointer: y });
    let (w, w_slopes) = match (c.w, shared.w_slope) {
        (Some(w), Some(slopes)) => (load_global(f, body, w), load_global(f, body, slopes)),
        _ => (one, zero),
    };
    let at = load_global(f, body, c.place);
    let target = match (s.place, place) {
        (Place::Centroid, []) => load_global(
            f,
            body,
            shared.centroid.ok_or_else(|| malformed(NO_CENTROID))?,
        ),
        (Place::Sample, &[index]) => {
            let table = shared.samples.ok_or_else(|| malformed(NO_SAMPLES))?;
            sample_position(f, body, table, index)
        }
        (Place::Offset, &[offset]) => offset,
        _ => return Err(malformed(NO_PLACE)),
    };
    Ok(alloc::vec![value, x, y, w, w_slopes, at, target])
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    /// The reader's three stand-ins, over four floats, one a line.
    const STAND_INS: &str = "
        fn interpolate_at_centroid(x: vec4f) -> vec4f { return x; }
        fn interpolate_at_sample(x: vec4f, i: i32) -> vec4f { return x; }
        fn interpolate_at_offset(x: vec4f, o: vec2f) -> vec4f { return x; }";

    /// The stand-ins `body` calls: the reader declares only those.
    fn stand_ins_of(body: &str) -> String {
        STAND_INS
            .lines()
            .filter(|l| {
                [
                    INTERPOLATE_AT_CENTROID,
                    INTERPOLATE_AT_SAMPLE,
                    INTERPOLATE_AT_OFFSET,
                ]
                .iter()
                .any(|name| {
                    l.contains(&format!("fn {name}(")) && body.contains(&format!("{name}("))
                })
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// A pixel program shaped as the reader gives it: the entry point takes `arguments`, runs
    /// `stores` (each input into its private copy: `v`, `u`, `t` or `q`, four floats each) and calls
    /// `shader`, which runs `body` and leaves its result in `r`.
    fn program(arguments: &str, stores: &str, body: &str) -> String {
        let stand_ins = stand_ins_of(body);
        format!(
            "{stand_ins}
             var<private> v: vec4f; var<private> u: vec4f; var<private> t: vec4f;
             var<private> q: vec4f; var<private> r: vec4f;
             fn shader() {{ {body} }}
             @fragment fn main({arguments}) -> @location(0) vec4f {{ {stores} shader(); return r; }}"
        )
    }

    /// `inputs` over the WGSL `text` for targets of `samples` samples.
    fn run(text: &str, samples: u8) -> Result<(Module, Vec<SystemValue>)> {
        let mut m = naga::front::wgsl::parse_str(text).expect("parses");
        let added = inputs(&mut m, samples, None)?;
        Ok((m, added))
    }

    /// How many globals are named `name`.
    fn named(m: &Module, name: &str) -> usize {
        m.global_variables
            .iter()
            .filter(|(_, g)| g.name.as_deref() == Some(name))
            .count()
    }

    fn global(m: &Module, name: &str) -> Handle<GlobalVariable> {
        m.global_variables
            .iter()
            .find(|(_, g)| g.name.as_deref() == Some(name))
            .unwrap_or_else(|| panic!("no {name}"))
            .0
    }

    /// The function `shader`.
    fn shader(m: &Module) -> &Function {
        m.functions
            .iter()
            .find(|(_, f)| f.name.as_deref() == Some("shader"))
            .expect("shader")
            .1
    }

    /// The arguments of the first call of a stand-in in `shader`.
    fn call_arguments(m: &Module) -> Vec<Handle<Expression>> {
        shader(m)
            .body
            .iter()
            .find_map(|s| match s {
                Statement::Call {
                    function,
                    arguments,
                    ..
                } if is_stand_in(&m.functions[*function]) => Some(arguments.clone()),
                _ => None,
            })
            .expect("a call of a stand-in")
    }

    /// The global the expression `e` of `shader` loads, with the constant indices it loads through,
    /// if it loads one.
    fn loaded(m: &Module, e: Handle<Expression>) -> Option<(Handle<GlobalVariable>, Vec<u32>)> {
        let f = shader(m);
        let Expression::Load { mut pointer } = f.expressions[e] else {
            return None;
        };
        let mut indices = Vec::new();
        loop {
            match f.expressions[pointer] {
                Expression::GlobalVariable(g) => {
                    indices.reverse();
                    return Some((g, indices));
                }
                Expression::AccessIndex { base, index } => {
                    indices.push(index);
                    pointer = base;
                }
                _ => return None,
            }
        }
    }

    /// An evaluation at the centroid of a perspective input, in a block, either branch of an if, a
    /// loop's body or continuing, or a switch's case, is found: the program takes the position.
    #[test]
    fn evaluations_anywhere_in_the_body_are_found() {
        for body in [
            "{ r = interpolate_at_centroid(v); }",
            "if v.x > 0.0 { r = interpolate_at_centroid(v); }",
            "if v.x > 0.0 { } else { r = interpolate_at_centroid(v); }",
            "loop { r = interpolate_at_centroid(v); break; }",
            "loop { continuing { r = interpolate_at_centroid(v); break if true; } }",
            "switch 1 { default { r = interpolate_at_centroid(v); } }",
        ] {
            let text = program("@location(0) a: vec4f", "v = a;", body);
            let (_, added) = run(&text, 1).unwrap_or_else(|e| panic!("{body}: {e:?}"));
            assert_eq!(added, [SystemValue::Position], "{body}");
        }
    }

    /// A perspective input evaluated at the centroid of one sample: the program takes the position;
    /// the input has slopes, w where it was taken and its place; w's slopes and the centroid are
    /// declared once and no sample table; the evaluation takes the value, its slopes, that w and
    /// w's slopes, its place and the centroid.
    #[test]
    fn a_perspective_input_at_the_centroid_takes_w_and_its_slopes() {
        let text = program(
            "@location(0) a: vec4f",
            "v = a;",
            "r = interpolate_at_centroid(v);",
        );
        let (m, added) = run(&text, 1).expect("evaluated");
        assert_eq!(added, [SystemValue::Position]);
        for (name, count) in [
            ("slope_x0", 1),
            ("slope_y0", 1),
            ("w_at0", 1),
            ("evaluated_at0", 1),
            (W_SLOPE, 1),
            (CENTROID, 1),
            (SAMPLE_POSITIONS, 0),
        ] {
            assert_eq!(named(&m, name), count, "{name}");
        }
        let arguments = call_arguments(&m);
        let loads: Vec<_> = arguments[1..].iter().map(|&a| loaded(&m, a)).collect();
        let whole = |name| Some((global(&m, name), Vec::new()));
        assert_eq!(
            loads,
            [
                whole("slope_x0"),
                whole("slope_y0"),
                whole("w_at0"),
                whole(W_SLOPE),
                whole("evaluated_at0"),
                whole(CENTROID)
            ]
        );
    }

    /// The sample positions `m` holds, in pixels from the centre.
    fn sample_table(m: &Module) -> Vec<(f32, f32)> {
        let table = &m.global_variables[global(m, SAMPLE_POSITIONS)];
        let word = |e: Handle<Expression>| match m.global_expressions[e] {
            Expression::Literal(Literal::F32(x)) => x,
            ref e => panic!("{e:?}"),
        };
        let Expression::Compose { ref components, .. } =
            m.global_expressions[table.init.expect("an initial value")]
        else {
            panic!("no table");
        };
        components
            .iter()
            .map(|&c| match m.global_expressions[c] {
                Expression::Compose { ref components, .. } => {
                    (word(components[0]), word(components[1]))
                }
                ref e => panic!("{e:?}"),
            })
            .collect()
    }

    /// The one sample of targets of one is at the centre.
    #[test]
    fn one_sample_is_at_the_centre() {
        let arguments = "@location(0) @interpolate(linear) a: vec4f";
        let text = program(arguments, "v = a;", "r = interpolate_at_sample(v, 0);");
        let (m, _) = run(&text, 1).expect("evaluated");
        assert_eq!(sample_table(&m), [(0.0, 0.0)]);
    }

    /// At the centroid of four samples the program also takes the coverage, compares it with all
    /// four samples covered (0b1111), and holds Direct3D's standard positions of four samples in
    /// pixels from the centre: (-2, -6), (6, -2), (-6, 2) and (2, 6) sixteenths.
    #[test]
    fn the_centroid_of_four_samples_uses_the_coverage_and_the_standard_positions() {
        let text = program(
            "@location(0) a: vec4f",
            "v = a;",
            "r = interpolate_at_centroid(v);",
        );
        let (m, added) = run(&text, 4).expect("evaluated");
        assert_eq!(added, [SystemValue::Position, SystemValue::Coverage]);
        let ep = &m.entry_points[0].function;
        let full = ep
            .expressions
            .iter()
            .filter(|(_, e)| matches!(e, Expression::Literal(Literal::U32(0b1111))))
            .count();
        assert_eq!(full, 1);
        assert_eq!(
            sample_table(&m),
            [
                (-0.125, -0.375),
                (0.375, -0.125),
                (-0.375, 0.125),
                (0.125, 0.375)
            ]
        );
    }

    /// A linear input evaluated at an offset (targets of no known sample count) has slopes and a
    /// place but no w, no w's slopes, no centroid and no sample table, and the program takes nothing
    /// more; two perspective inputs share one declaration of w's slopes.
    #[test]
    fn only_perspective_inputs_take_w() {
        let text = program(
            "@location(0) @interpolate(linear) a: vec4f",
            "v = a;",
            "r = interpolate_at_offset(v, vec2f(0.25, 0.0));",
        );
        let (m, added) = run(&text, 0).expect("evaluated");
        assert!(added.is_empty(), "{added:?}");
        for (name, count) in [
            ("slope_x0", 1),
            ("evaluated_at0", 1),
            ("w_at0", 0),
            (W_SLOPE, 0),
            (CENTROID, 0),
            (SAMPLE_POSITIONS, 0),
        ] {
            assert_eq!(named(&m, name), count, "{name}");
        }
        let text = program(
            "@location(0) a: vec4f, @location(4) b: vec4f",
            "v = a; u = b;",
            "r = interpolate_at_offset(v, vec2f()) + interpolate_at_offset(u, vec2f());",
        );
        let (m, _) = run(&text, 0).expect("evaluated");
        for (name, count) in [("w_at0", 1), ("w_at1", 1), (W_SLOPE, 1)] {
            assert_eq!(named(&m, name), count, "{name}");
        }
    }

    /// A flat input of floats evaluated at the centroid has no slopes or place, and its evaluation
    /// takes the value, zero slopes, a w of 1 and zero places.
    #[test]
    fn a_flat_input_is_evaluated_as_itself() {
        let text = program(
            "@location(0) @interpolate(flat) a: vec4f",
            "v = a;",
            "r = interpolate_at_centroid(v);",
        );
        let (m, _) = run(&text, 1).expect("evaluated");
        assert_eq!(named(&m, "slope_x0"), 0);
        assert_eq!(named(&m, "evaluated_at0"), 0);
        let f = shader(&m);
        let arguments: Vec<&Expression> = call_arguments(&m)
            .iter()
            .map(|&a| &f.expressions[a])
            .collect();
        assert_eq!(arguments.len(), 7);
        assert!(matches!(arguments[1], Expression::ZeroValue(_)));
        assert_eq!(arguments[3], &Expression::Literal(Literal::F32(1.0)));
        assert!(matches!(arguments[6], Expression::ZeroValue(_)));
    }

    /// A flat input of integers is evaluated as itself, without a place.
    #[test]
    fn a_flat_input_of_integers_is_evaluated_as_itself() {
        let text = "
            fn interpolate_at_centroid(x: vec4i) -> vec4i { return x; }
            var<private> v: vec4i; var<private> r: vec4i;
            fn shader() { r = interpolate_at_centroid(v); }
            @fragment fn main(@location(0) @interpolate(flat) a: vec4i) -> @location(0) vec4i {
                v = a; shader(); return r; }";
        let (m, added) = run(text, 1).expect("evaluated");
        crate::validate(&m).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(call_arguments(&m).len(), 1);
        assert!(added.is_empty(), "{added:?}");
        use crate::evaluator::{End, Machine, i, parts};
        let v = parts(i, &[5, -6, 7, 8]);
        let end = Machine::new(&m).enter(alloc::vec![v.clone()]);
        assert_eq!(end, End::Returned(Some(v)));
    }

    /// A matrix is not floats an input holds, nor is an array of them; rows of floats are.
    #[test]
    fn only_scalars_and_vectors_of_floats_are_interpolated() {
        let m = naga::front::wgsl::parse_str(
            "var<private> a: mat2x2f; var<private> b: array<mat2x2f, 2>; var<private> c: vec2f;
             var<private> d: array<f32, 2>; var<private> e: vec2i;",
        )
        .expect("parses");
        let floats: Vec<bool> = ["a", "b", "c", "d", "e"]
            .map(|name| float(&m, m.global_variables[global(&m, name)].ty))
            .into();
        assert_eq!(floats, [false, false, true, true, false]);
    }

    /// Only a pixel program's inputs are evaluated at a place.
    #[test]
    fn an_evaluation_outside_a_pixel_program_is_refused() {
        let text = "
            fn interpolate_at_centroid(x: vec4f) -> vec4f { return x; }
            var<private> v: vec4f; var<private> r: vec4f;
            fn shader() { r = interpolate_at_centroid(v); }
            @vertex fn main(@location(0) a: vec4f) -> @builtin(position) vec4f {
                v = a; shader(); return r; }";
        assert_eq!(
            run(text, 1).map(|_| ()),
            Err(ConvertError::Unsupported(crate::refusal::INTERPOLATE_AT))
        );
    }

    /// An input array of two rows evaluated in its row 1 has slopes of the array's type, stored row
    /// by row, and the evaluation reads row 1 of each.
    #[test]
    fn a_row_of_an_input_array_is_evaluated_through_its_rows_slopes() {
        let body = "r = interpolate_at_centroid(rows[1]);";
        let stand_ins = stand_ins_of(body);
        let text = format!(
            "{stand_ins}
             var<private> rows: array<vec4f, 2>; var<private> r: vec4f;
             fn shader() {{ {body} }}
             @fragment fn main(@location(0) a: array<vec4f, 2>) -> @location(0) vec4f {{
                 rows = a; shader(); return r; }}"
        );
        let (m, _) = run(&text, 1).expect("evaluated");
        let x = global(&m, "slope_x0");
        assert!(matches!(
            m.types[m.global_variables[x].ty].inner,
            TypeInner::Array { .. }
        ));
        let ep = &m.entry_points[0].function;
        let stored_rows: Vec<u32> = ep
            .body
            .iter()
            .filter_map(|s| match *s {
                Statement::Store { pointer, .. } => match ep.expressions[pointer] {
                    Expression::AccessIndex { base, index }
                        if ep.expressions[base] == Expression::GlobalVariable(x) =>
                    {
                        Some(index)
                    }
                    _ => None,
                },
                _ => None,
            })
            .collect();
        assert_eq!(stored_rows, [0, 1]);
        let arguments = call_arguments(&m);
        assert_eq!(loaded(&m, arguments[1]), Some((x, alloc::vec![1])));
    }

    /// An input of integers that is not flat cannot be evaluated; nor can a copy of the position, a
    /// built-in rather than a located input.
    #[test]
    fn integers_and_built_ins_are_refused() {
        let text = "
            fn interpolate_at_centroid(x: vec4i) -> vec4i { return x; }
            var<private> v: vec4i; var<private> r: vec4i;
            fn shader() { r = interpolate_at_centroid(v); }
            @fragment fn main(@location(0) a: vec4i) -> @location(0) vec4i {
                v = a; shader(); return r; }";
        assert_eq!(run(text, 1).map(|_| ()), Err(malformed(NOT_FLOATS)));
        let text = program(
            "@builtin(position) p: vec4f",
            "v = p;",
            "r = interpolate_at_centroid(v);",
        );
        assert_eq!(
            run(&text, 1).map(|_| ()),
            Err(ConvertError::Unsupported(crate::refusal::INTERPOLATE_AT))
        );
    }

    /// Of two evaluations that cannot be made, the first met is the error given: an evaluation of
    /// a copy of the position, and one of a value that is no load, in either order.
    #[test]
    fn the_first_evaluation_that_fails_is_the_error() {
        let position = "r = interpolate_at_centroid(v);";
        let sum = "r = interpolate_at_centroid(v + u);";
        let error = |body: &str| {
            let text = program(
                "@builtin(position) p: vec4f, @location(0) a: vec4f",
                "v = p; u = a;",
                body,
            );
            run(&text, 1).map(|_| ())
        };
        let unsupported = Err(ConvertError::Unsupported(crate::refusal::INTERPOLATE_AT));
        let not_loaded = Err(malformed(NOT_LOADED));
        assert_eq!(error(position), unsupported);
        assert_eq!(error(sum), not_loaded);
        assert_eq!(error(&format!("{position} {sum}")), unsupported);
        assert_eq!(error(&format!("{sum} {position}")), not_loaded);
    }

    /// Of two calls of stand-ins that pass the search for evaluations but cannot be evaluated, the
    /// first met is the error given: a call at the centroid with a place, and one at an offset
    /// without its value, in either order.
    #[test]
    fn the_first_call_that_cannot_be_evaluated_is_the_error() {
        let centroid = "r = interpolate_at_centroid(v, 0u);";
        let offset = "r = interpolate_at_offset();";
        let error = |body: &str| {
            let text = format!(
                "fn interpolate_at_centroid(x: vec4f, at: u32) -> vec4f {{ return x; }}
                 fn interpolate_at_offset() -> vec4f {{ return vec4f(); }}
                 var<private> v: vec4f; var<private> r: vec4f;
                 fn shader() {{ {body} }}
                 @fragment fn main(@location(0) a: vec4f) -> @location(0) vec4f {{
                     v = a; shader(); return r; }}"
            );
            run(&text, 1).map(|_| ())
        };
        let (no_place, no_value) = (Err(malformed(NO_PLACE)), Err(malformed(NO_VALUE)));
        assert_eq!(error(centroid), no_place);
        assert_eq!(error(offset), no_value);
        assert_eq!(error(&format!("{centroid} {offset}")), no_place);
        assert_eq!(error(&format!("{offset} {centroid}")), no_value);
    }

    /// A program declaring an invariant position is taken as declaring the position.
    #[test]
    fn an_invariant_position_is_the_position() {
        let text = program(
            "@invariant @builtin(position) p: vec4f, @location(0) a: vec4f",
            "v = a;",
            "r = interpolate_at_centroid(v);",
        );
        let (m, added) = run(&text, 1).expect("evaluated");
        assert!(added.is_empty(), "{added:?}");
        let positions = m.entry_points[0]
            .function
            .arguments
            .iter()
            .filter(|a| matches!(a.binding, Some(Binding::BuiltIn(BuiltIn::Position { .. }))))
            .count();
        assert_eq!(positions, 1);
    }

    /// In a program run once per sample, an input evaluated only at samples, alone in its register
    /// and not read otherwise, is interpolated at the sample being run, and its place is that
    /// sample's position; one also evaluated at the centroid (from one read of it), one sharing its
    /// register, and one also read as it is keep their sampling (the centre) and their place is the centre.
    #[test]
    fn only_inputs_read_alone_at_samples_are_interpolated_per_sample() {
        // `t` is the copy of c, which shares register 2 with d.
        let text = program(
            "@builtin(sample_index) si: u32, @location(0) a: vec4f, @location(4) b: vec4f,
             @location(8) c: vec4f, @location(10) d: vec2f, @location(12) e: vec4f",
            "v = a; u = b; t = c; q = e;",
            "let read = u;
             r = interpolate_at_sample(v, 1) + interpolate_at_sample(read, 1)
                 + interpolate_at_centroid(read) + interpolate_at_sample(t, 1)
                 + interpolate_at_sample(q, 1) + q;",
        );
        let (m, _) = run(&text, 4).expect("evaluated");
        let ep = &m.entry_points[0].function;
        let sampling: Vec<Option<Sampling>> = ep
            .arguments
            .iter()
            .filter_map(|a| match a.binding {
                Some(Binding::Location { sampling, .. }) => Some(sampling),
                _ => None,
            })
            .collect();
        let centre = Some(Sampling::Center);
        assert_eq!(
            sampling,
            [Some(Sampling::Sample), centre, centre, centre, centre]
        );
        let place = |name| {
            let g = global(&m, name);
            ep.body
                .iter()
                .find_map(|s| match *s {
                    Statement::Store { pointer, value }
                        if ep.expressions[pointer] == Expression::GlobalVariable(g) =>
                    {
                        Some(matches!(ep.expressions[value], Expression::Load { .. }))
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("no store to {name}"))
        };
        assert!(place("evaluated_at0"), "a is at its sample's position");
        for name in ["evaluated_at1", "evaluated_at2", "evaluated_at3"] {
            assert!(!place(name), "{name} is at the centre");
        }
    }

    /// An input declared at the centroid cannot be evaluated where the targets have more than one
    /// sample (the slopes between lanes at different places are not the value's); with one it can.
    #[test]
    fn a_centroid_input_is_evaluated_only_with_one_sample() {
        let text = program(
            "@location(0) @interpolate(perspective, centroid) a: vec4f",
            "v = a;",
            "r = interpolate_at_offset(v, vec2f());",
        );
        assert_eq!(
            run(&text, 4).map(|_| ()),
            Err(ConvertError::Unsupported(
                crate::refusal::EVALUATED_CENTROID_INPUT
            ))
        );
        assert!(run(&text, 1).is_ok());
    }

    /// An evaluation gives the input where it names: at sample 1 of four, (6, -2) sixteenths from the centre,
    /// at an offset from the centre, or at the centroid of a pixel wholly covered, its centre. A linear input
    /// is a plane over the screen; a perspective one is such a plane over another, one over w.
    #[test]
    fn an_evaluation_gives_the_input_at_the_place_it_names() {
        use crate::evaluator::{End, Machine, Value, slope, u};
        const PIXEL: [f32; 2] = [10.5, 20.5];
        let over_w = |[x, y]: [f32; 2]| 0.5 + x * 0.0625 + y * 0.03125;
        let plane = |[x, y]: [f32; 2], k: f32| k + x * 0.125 - y * 0.25 * k;
        let lanes = |of: &dyn Fn([f32; 2]) -> f32| {
            let [x, y] = PIXEL;
            slope([[x, y], [x + 1.0, y], [x, y + 1.0]].map(of))
        };
        for (call, [dx, dy]) in [
            ("interpolate_at_sample(v, 1)", [0.375, -0.125]),
            ("interpolate_at_offset(v, vec2f(0.25, -0.5))", [0.25, -0.5]),
            ("interpolate_at_centroid(v)", [0.0, 0.0]),
        ] {
            for (how, perspective) in [("", true), ("@interpolate(linear)", false)] {
                let input = |at: [f32; 2], k: f32| match perspective {
                    true => plane(at, k) / over_w(at),
                    false => plane(at, k),
                };
                let argument = format!("@location(0) {how} a: vec4f");
                let text = program(&argument, "v = a;", &format!("r = {call};"));
                let (m, _) = run(&text, 4).expect("evaluated");
                crate::validate(&m).unwrap_or_else(|e| panic!("{e}"));
                let values = [1.0, 2.0, 3.0, 4.0];
                let arguments = m.entry_points[0].function.arguments.iter().map(|a| {
                    match a.binding.as_ref().expect("a binding") {
                        Binding::Location { .. } => {
                            Value::Parts(values.map(|k| lanes(&|at| input(at, k))).to_vec())
                        }
                        Binding::BuiltIn(BuiltIn::Position { .. }) => Value::Parts(alloc::vec![
                            lanes(&|at| at[0]),
                            lanes(&|at| at[1]),
                            lanes(&|_| 0.0),
                            lanes(&over_w),
                        ]),
                        Binding::BuiltIn(BuiltIn::SampleMask) => u(0b1111),
                        other => panic!("{other:?}"),
                    }
                });
                let arguments = arguments.collect();
                let End::Returned(Some(got)) = Machine::new(&m).enter(arguments) else {
                    panic!("no value")
                };
                let at = [PIXEL[0] + dx, PIXEL[1] + dy];
                for (got, k) in got.floats().into_iter().zip(values) {
                    let want = input(at, k);
                    assert!((got - want).abs() < 1e-4, "{call} {how}: {got}, not {want}");
                }
            }
        }
    }

    /// An evaluation of what is loaded from no input is refused by name: from a variable of the function's own, as the
    /// first or the second of two.
    #[test]
    fn an_evaluation_of_a_variable_of_its_own_is_refused() {
        let made = |body: &str| {
            let text = program("@location(0) a: vec4f", "v = a;", body);
            run(&text, 1).map(|_| ())
        };
        let (own, input) = (
            "var o = v; r = interpolate_at_centroid(o);",
            "r = interpolate_at_centroid(v);",
        );
        let refused = Err(ConvertError::Unsupported(crate::refusal::INTERPOLATE_AT));
        assert_eq!(made(input), Ok(()));
        assert_eq!(made(&format!("{own} {input}")), refused);
        assert_eq!(made(&format!("{input} {own}")), refused);
    }

    /// An evaluation is made ready before the call of the program: an entry point that calls none is malformed, whether an
    /// input or the position is evaluated at the centroid.
    #[test]
    fn an_entry_point_that_calls_no_program_is_malformed() {
        let made = |samples, call: &str| {
            let stand_ins = stand_ins_of("interpolate_at_centroid(v)");
            let text = format!(
                "{stand_ins}
                 var<private> v: vec4f; var<private> r: vec4f;
                 fn shader() {{ r = interpolate_at_centroid(v); }}
                 @fragment fn main(@location(0) a: vec4f) -> @location(0) vec4f {{
                     v = a; {call} return r; }}"
            );
            run(&text, samples).map(|_| ())
        };
        for samples in [1, 4] {
            assert_eq!(made(samples, "shader();"), Ok(()), "{samples}");
            let refused = Err(malformed(NO_PROGRAM));
            assert_eq!(made(samples, ""), refused, "{samples}");
        }
        for (call, want) in [("shader();", Ok(())), ("", Err(malformed(NO_PROGRAM)))] {
            let text = format!(
                "var<private> v: vec4f; var<private> r: vec4f;
                 fn shader() {{ r = v; }}
                 @fragment fn main(@builtin(position) p: vec4f) -> @location(0) vec4f {{
                     v = p; {call} return r; }}"
            );
            let mut m = naga::front::wgsl::parse_str(&text).expect("parses");
            let made = inputs(&mut m, 4, Some(Sampling::Centroid)).map(|_| ());
            assert_eq!(made, want, "the position, {call}");
        }
    }

    /// Each evaluation gives its own input at its own place, in whichever function the program makes it and beside
    /// evaluations of every other kind.
    #[test]
    fn every_functions_evaluations_are_of_their_own_input_and_place() {
        use crate::evaluator::{End, Machine, Value, f as float, slope, u};
        let text = format!(
            "{STAND_INS}
             var<private> v: vec4f; var<private> u: vec4f; var<private> t: vec4f; var<private> r: vec4f;
             fn one() -> f32 {{ return interpolate_at_centroid(v).x; }}
             fn two() -> f32 {{ return interpolate_at_sample(u, 1).y; }}
             fn three() -> f32 {{ return interpolate_at_offset(t, vec2f(0.25, -0.5)).z; }}
             fn shader() {{ r = vec4f(one(), two(), three(), interpolate_at_sample(v, 2).w); }}
             @fragment fn main(
                 @location(0) @interpolate(linear) a: vec4f,
                 @location(1) @interpolate(linear) b: vec4f,
                 @location(2) @interpolate(linear) c: vec4f,
             ) -> @location(0) vec4f {{ v = a; u = b; t = c; shader(); return r; }}"
        );
        let (m, _) = run(&text, 4).expect("evaluated");
        crate::validate(&m).unwrap_or_else(|e| panic!("{e}"));
        // Component k of input n over the screen, from the pixel's centre.
        let plane = |n: u32, k: u32, [x, y]: [f32; 2]| {
            (10 * n + k) as f32 + x * (n + 1) as f32 - y * (k + 1) as f32
        };
        let arguments = m.entry_points[0].function.arguments.iter().map(|a| {
            match a.binding.as_ref().expect("a binding") {
                Binding::Location { location, .. } => Value::Parts(
                    (0..4)
                        .map(|k| {
                            slope(
                                [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]
                                    .map(|at| plane(*location, k, at)),
                            )
                        })
                        .collect(),
                ),
                Binding::BuiltIn(BuiltIn::SampleMask) => u(0b1111),
                Binding::BuiltIn(BuiltIn::Position { .. }) => Value::Parts(alloc::vec![
                    slope([10.5, 11.5, 10.5]),
                    slope([20.5, 20.5, 21.5]),
                    float(0.0),
                    float(1.0),
                ]),
                other => panic!("{other:?}"),
            }
        });
        let arguments = arguments.collect();
        let End::Returned(Some(got)) = Machine::new(&m).enter(arguments) else {
            panic!("no value")
        };
        let want = [
            plane(0, 0, [0.0, 0.0]),
            plane(1, 1, [0.375, -0.125]),
            plane(2, 2, [0.25, -0.5]),
            plane(0, 3, [-0.375, 0.125]),
        ];
        assert_eq!(got.floats(), want);
    }

    /// The samples' places are there for an evaluation at one, whichever kinds of evaluation are declared before and after.
    #[test]
    fn an_evaluation_at_a_sample_has_its_places_beside_any_other() {
        let [sample, offset] = [
            "fn interpolate_at_sample(x: vec4f, i: i32) -> vec4f { return x; }",
            "fn interpolate_at_offset(x: vec4f, o: vec2f) -> vec4f { return x; }",
        ];
        for declared in [[sample, offset], [offset, sample]] {
            let text = format!(
                "{} {}
                 var<private> v: vec4f; var<private> r: vec4f;
                 fn shader() {{
                     r = interpolate_at_sample(v, 1) + interpolate_at_offset(v, vec2f(0.25, 0.0));
                 }}
                 @fragment fn main(@location(0) a: vec4f) -> @location(0) vec4f {{
                     v = a; shader(); return r;
                 }}",
                declared[0], declared[1]
            );
            let (m, _) = run(&text, 4).expect("evaluated");
            assert_eq!(sample_table(&m).len(), 4, "{declared:?}");
        }
    }

    /// Run once a sample, every input evaluated at samples alone is interpolated at the sample, and one evaluated elsewhere
    /// too is not, though another input is evaluated between.
    #[test]
    fn each_input_evaluated_at_samples_alone_is_interpolated_there() {
        let sampling = |body: &str| -> Vec<bool> {
            let text = program(
                "@builtin(sample_index) si: u32, @location(0) a: vec4f, @location(4) b: vec4f",
                "v = a; u = b;",
                body,
            );
            let (m, _) = run(&text, 4).expect("evaluated");
            let arguments = m.entry_points[0].function.arguments.iter();
            arguments
                .filter_map(|a| match a.binding {
                    Some(Binding::Location { sampling, .. }) => {
                        Some(sampling == Some(Sampling::Sample))
                    }
                    _ => None,
                })
                .collect()
        };
        let both = "r = interpolate_at_sample(v, 1) + interpolate_at_sample(u, 1);";
        assert_eq!(sampling(both), [true, true]);
        let between = "let read = v;
                       r = interpolate_at_sample(read, 1) + interpolate_at_sample(u, 1)
                           + interpolate_at_centroid(read);";
        assert_eq!(sampling(between), [false, true]);
    }

    /// The position is taken where it is declared, at the centroid or at each sample, among other declarations.
    #[test]
    fn a_position_is_sampled_as_it_is_declared() {
        use rspirv::dr::Operand;
        use spirv::{BuiltIn as Told, Decoration};
        let declared = |how: Option<Decoration>, other: Decoration| {
            let mut b = rspirv::dr::Builder::new();
            let (position, value) = (b.id(), b.id());
            b.decorate(value, other, []);
            b.decorate(value, Decoration::Location, [Operand::LiteralBit32(0)]);
            b.decorate(
                position,
                Decoration::BuiltIn,
                [Operand::BuiltIn(Told::FragCoord)],
            );
            if let Some(how) = how {
                b.decorate(position, how, []);
            }
            position_sampling(&b.module())
        };
        for other in [Decoration::Centroid, Decoration::Sample, Decoration::Flat] {
            assert_eq!(declared(None, other), None, "{other:?}");
            let centroid = declared(Some(Decoration::Centroid), other);
            assert_eq!(centroid, Some(Sampling::Centroid), "{other:?}");
            let sample = declared(Some(Decoration::Sample), other);
            assert_eq!(sample, Some(Sampling::Sample), "{other:?}");
        }
    }
}
