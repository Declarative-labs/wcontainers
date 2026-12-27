//! Stage values laid out as Direct3D lays them out. dxc packs small values into the components of one
//! register and gives arrays and matrices consecutive registers; WGSL takes one value of a scalar or
//! vector type per location. Between stages each register becomes one value: a value alone in it
//! keeps its type, values sharing it become four components; a vertex program's inputs keep their own
//! types and a pixel program's targets take the register's four components (as the target's format may
//! have more than the value, which WebGPU refuses), their arrays split per register.

use alloc::vec::Vec;
use naga::{
    ArraySize, Binding, Expression, FunctionArgument, Handle, Literal, Module, Scalar, ScalarKind,
    ShaderStage, Type, TypeInner, VectorSize,
};

use crate::ConvertError;
use crate::variant::{Output, Wrapped, push, vector};

/// The components of one register.
pub(crate) const COMPONENTS: u32 = VectorSize::Quad as u32;

/// Gives every stage variable of `spirv` the location `register * COMPONENTS + component`, so that
/// naga's reader, which drops SPIR-V's component, keeps each packed value apart and the component known.
pub(crate) fn encode(spirv: &mut rspirv::dr::Module) {
    use super::staged::{DECORATION_LITERAL, DECORATION_TARGET, decorates, id, literal};
    use rspirv::dr::Operand;
    use spirv::Decoration;
    let components: Vec<(u32, u32)> = spirv
        .annotations
        .iter()
        .filter(|i| decorates(i, Decoration::Component))
        .filter_map(|i| Some((id(i, DECORATION_TARGET)?, literal(i, DECORATION_LITERAL)?)))
        .collect();
    for i in spirv.annotations.iter_mut() {
        if !decorates(i, Decoration::Location) {
            continue;
        }
        let target = id(i, DECORATION_TARGET);
        let component = components
            .iter()
            .find(|(t, _)| Some(*t) == target)
            .map_or(0, |c| c.1);
        if let Some(Operand::LiteralBit32(location)) = i.operands.get_mut(DECORATION_LITERAL) {
            *location = *location * COMPONENTS + component;
        }
    }
}

/// The register and first component of an encoded location.
pub(super) fn decode(location: u32) -> (u32, u32) {
    (location / COMPONENTS, location % COMPONENTS)
}

/// One value the program reads or writes at a register, for the reflection: its register, its first
/// component, and its type (a scalar or vector; an array gives one per register).
pub(crate) struct Placed {
    pub(crate) output: bool,
    pub(crate) register: u32,
    pub(crate) component: u32,
    pub(crate) ty: Handle<Type>,
}

/// A value at a location before the rewrite; an output's carries the value it takes (`E`).
struct Value<E = ()> {
    register: u32,
    component: u32,
    /// Its element type and the registers it takes (more than one for an array).
    element: Handle<Type>,
    rows: u32,
    binding: Binding,
    expression: E,
}

fn element_of(module: &Module, ty: Handle<Type>) -> Result<(Handle<Type>, u32), ConvertError> {
    match module.types[ty].inner {
        TypeInner::Array {
            base,
            size: ArraySize::Constant(n),
            ..
        } => Ok((base, n.get())),
        TypeInner::Scalar(_) | TypeInner::Vector { .. } => Ok((ty, 1)),
        _ => Err(ConvertError::Unsupported(crate::refusal::STAGE_VALUE_TYPE)),
    }
}

/// Why a stage value is refused whose components pass its register's last.
const PAST_REGISTER: &str = "a stage value past its register's last component";

/// Refuses a value whose components from `component` pass its register's last.
fn within_register(
    module: &Module,
    element: Handle<Type>,
    component: u32,
) -> Result<(), ConvertError> {
    match component + shape(module, element).1 <= COMPONENTS {
        true => Ok(()),
        false => Err(ConvertError::Malformed(PAST_REGISTER.into())),
    }
}

/// The registers of a stage's signature, Direct3D's for every stage.
const REGISTERS: u32 = crate::stage::tess::LOCATIONS;

/// Why a stage value is refused whose registers pass the signature's last.
const PAST_SIGNATURE: &str = "a stage value past its signature's last register";

/// Refuses a value whose `rows` registers from `register` pass the signature's last.
fn within_signature(register: u32, rows: u32) -> Result<(), ConvertError> {
    match register.checked_add(rows) {
        Some(end) if end <= REGISTERS => Ok(()),
        _ => Err(ConvertError::Malformed(PAST_SIGNATURE.into())),
    }
}

/// A scalar or vector type's scalar and width.
fn shape(module: &Module, ty: Handle<Type>) -> (Scalar, u32) {
    match module.types[ty].inner {
        TypeInner::Vector { size, scalar } => (scalar, size as u32),
        TypeInner::Scalar(scalar) => (scalar, 1),
        _ => unreachable!("element_of gives scalars and vectors"),
    }
}

fn with_location(binding: &Binding, register: u32) -> Binding {
    let mut binding = binding.clone();
    if let Binding::Location { location, .. } = &mut binding {
        *location = register;
    }
    binding
}

/// The binding of a register shared by `values`: the first one's interpolation (the reader leaves an
/// array's unset: WGSL's default then), its sampling (the reader leaves a non-perspective one's unset:
/// the centre then, as WGSL's default, which WebGPU matches between stages only when written), flat for
/// integers.
fn register_binding(values: &[&Value<impl Sized>], register: u32, scalar: Scalar) -> Binding {
    let mut binding = with_location(&values[0].binding, register);
    if let Binding::Location {
        interpolation,
        sampling,
        ..
    } = &mut binding
    {
        if scalar.kind != ScalarKind::Float {
            *interpolation = Some(naga::Interpolation::Flat);
            *sampling = None;
        } else if *interpolation.get_or_insert(naga::Interpolation::Perspective)
            != naga::Interpolation::Flat
        {
            sampling.get_or_insert(naga::Sampling::Center);
        }
    }
    binding
}

/// The type of a register's value between stages: a value alone at its first component keeps its
/// own (as the other stage reads it alone too), else four components of [`register_scalar`].
/// Whether the value is kept whole is the third.
fn register_type(
    module: &mut Module,
    values: &[&Value<impl Sized>],
) -> (Handle<Type>, Scalar, bool) {
    if let [v] = values
        && v.component == 0
    {
        return (v.element, shape(module, v.element).0, true);
    }
    let scalar = register_scalar(module, values);
    (vector(module, COMPONENTS as u8, scalar), scalar, false)
}

/// The scalar one register holds: its values' own where they agree, else 32-bit words read as each.
fn register_scalar(module: &Module, values: &[&Value<impl Sized>]) -> Scalar {
    let first = shape(module, values[0].element).0;
    if values.iter().all(|v| shape(module, v.element).0 == first) {
        first
    } else {
        Scalar::U32
    }
}

/// The values of `values` that take `register`, with the row each takes it at.
fn at_register<E>(values: &[Value<E>], register: u32) -> Vec<(&Value<E>, u32)> {
    values
        .iter()
        .filter(|v| (v.register..v.register + v.rows).contains(&register))
        .map(|v| (v, register - v.register))
        .collect()
}

fn registers(values: &[Value<impl Sized>]) -> Vec<u32> {
    let mut all: Vec<u32> = values
        .iter()
        .flat_map(|v| v.register..v.register + v.rows)
        .collect();
    all.sort_unstable();
    all.dedup();
    all
}

/// Rewrites the entry point's stage values as Direct3D's registers; returns each value as placed.
pub(crate) fn lay_out(module: &mut Module) -> Result<Vec<Placed>, ConvertError> {
    let stage = module.entry_points[0].stage;
    let mut w = Wrapped::new(module)?;
    let mut placed = Vec::new();

    // Inputs.
    let mut inputs = Vec::new();
    for (i, a) in w.f.arguments.clone().iter().enumerate() {
        let Some(binding @ Binding::Location { location, .. }) = &a.binding else {
            continue;
        };
        let (register, component) = decode(*location);
        let (element, rows) = element_of(module, a.ty)?;
        within_register(module, element, component)?;
        within_signature(register, rows)?;
        for row in 0..rows {
            placed.push(Placed {
                output: false,
                register: register + row,
                component,
                ty: element,
            });
        }
        inputs.push((
            i as u32,
            a.ty,
            Value {
                register,
                component,
                element,
                rows,
                binding: binding.clone(),
                expression: (),
            },
        ));
    }
    if stage == ShaderStage::Fragment {
        // One argument per register.
        let values: Vec<Value> = inputs.iter().map(|(_, _, v)| clone(v)).collect();
        let mut read = Vec::new();
        for register in registers(&values) {
            let sharing: Vec<&Value> = at_register(&values, register)
                .into_iter()
                .map(|(v, _)| v)
                .collect();
            let (ty, scalar, whole) = register_type(module, &sharing);
            w.f.arguments.push(FunctionArgument {
                name: None,
                ty,
                binding: Some(register_binding(&sharing, register, scalar)),
            });
            let n = w.f.arguments.len() as u32 - 1;
            let e = push(&mut w.f, &mut w.prologue, Expression::FunctionArgument(n));
            read.push((register, scalar, e, whole));
        }
        for (argument, ty, v) in &inputs {
            let mut rows = Vec::new();
            for row in 0..v.rows {
                let &(_, scalar, e, whole) = read
                    .iter()
                    .find(|r| r.0 == v.register + row)
                    .expect("every register read is an argument");
                rows.push(match whole {
                    true => e,
                    false => components_of(module, &mut w, e, scalar, v),
                });
            }
            let value = if v.rows > 1 {
                push(
                    &mut w.f,
                    &mut w.prologue,
                    Expression::Compose {
                        ty: *ty,
                        components: rows,
                    },
                )
            } else {
                rows[0]
            };
            w.replace(*argument, value);
        }
    } else {
        // Vertex inputs keep their types; an array takes one argument per register.
        for (argument, ty, v) in &inputs {
            if v.component != 0 {
                return Err(ConvertError::Unsupported(
                    crate::refusal::PACKED_VERTEX_INPUT,
                ));
            }
            if v.rows == 1 {
                w.f.arguments[*argument as usize].binding =
                    Some(with_location(&v.binding, v.register));
                continue;
            }
            let mut rows = Vec::new();
            for row in 0..v.rows {
                w.f.arguments.push(FunctionArgument {
                    name: None,
                    ty: v.element,
                    binding: Some(with_location(&v.binding, v.register + row)),
                });
                let n = w.f.arguments.len() as u32 - 1;
                rows.push(push(
                    &mut w.f,
                    &mut w.prologue,
                    Expression::FunctionArgument(n),
                ));
            }
            let value = push(
                &mut w.f,
                &mut w.prologue,
                Expression::Compose {
                    ty: *ty,
                    components: rows,
                },
            );
            w.replace(*argument, value);
        }
    }

    // Outputs.
    let mut kept = Vec::new();
    let mut values = Vec::new();
    for o in core::mem::take(&mut w.outputs) {
        let Binding::Location { location, .. } = o.binding else {
            kept.push(o);
            continue;
        };
        let (register, component) = decode(location);
        let (element, rows) = element_of(module, o.ty)?;
        within_register(module, element, component)?;
        within_signature(register, rows)?;
        for row in 0..rows {
            placed.push(Placed {
                output: true,
                register: register + row,
                component,
                ty: element,
            });
        }
        values.push(Value {
            register,
            component,
            element,
            rows,
            binding: o.binding,
            expression: o.value,
        });
    }
    if stage == ShaderStage::Vertex {
        for register in registers(&values) {
            let sharing = at_register(&values, register);
            let all: Vec<&Value<_>> = sharing.iter().map(|(v, _)| *v).collect();
            let (ty, scalar, whole) = register_type(module, &all);
            if whole {
                let (v, row) = sharing[0];
                let mut value = v.expression;
                if v.rows > 1 {
                    value = index(&mut w, value, row);
                }
                kept.push(Output {
                    name: None,
                    ty,
                    binding: register_binding(&all, register, scalar),
                    value,
                });
                continue;
            }
            let mut components = Vec::new();
            for c in 0..COMPONENTS {
                let covering = sharing.iter().find(|(v, _)| {
                    let width = shape(module, v.element).1;
                    (v.component..v.component + width).contains(&c)
                });
                let value = match covering {
                    Some(&(v, row)) => {
                        let (own, width) = shape(module, v.element);
                        let mut e = v.expression;
                        if v.rows > 1 {
                            e = index(&mut w, e, row);
                        }
                        if width > 1 {
                            e = index(&mut w, e, c - v.component);
                        }
                        bitcast(&mut w, e, own, scalar)
                    }
                    None => {
                        w.f.expressions
                            .append(Expression::Literal(zero(scalar)), naga::Span::UNDEFINED)
                    }
                };
                components.push(value);
            }
            let ty = vector(module, COMPONENTS as u8, scalar);
            let value = push(
                &mut w.f,
                &mut w.body,
                Expression::Compose { ty, components },
            );
            kept.push(Output {
                name: None,
                ty,
                binding: register_binding(&all, register, scalar),
                value,
            });
        }
    } else {
        // Targets take four components of their own scalar, zero past the value's; an array gives one
        // output per register.
        for v in &values {
            if v.component != 0 {
                return Err(ConvertError::Malformed(
                    "a target not at a register's first component".into(),
                ));
            }
            for row in 0..v.rows {
                let whole = v.expression;
                let value = if v.rows > 1 {
                    index(&mut w, whole, row)
                } else {
                    whole
                };
                let (scalar, width) = shape(module, v.element);
                let ty = vector(module, COMPONENTS as u8, scalar);
                let value = if width == COMPONENTS {
                    value
                } else {
                    let components = (0..COMPONENTS)
                        .map(|c| match (c < width, width) {
                            (true, 1) => value,
                            (true, _) => index(&mut w, value, c),
                            (false, _) => w
                                .f
                                .expressions
                                .append(Expression::Literal(zero(scalar)), naga::Span::UNDEFINED),
                        })
                        .collect();
                    push(
                        &mut w.f,
                        &mut w.body,
                        Expression::Compose { ty, components },
                    )
                };
                kept.push(Output {
                    name: None,
                    ty,
                    binding: with_location(&v.binding, v.register + row),
                    value,
                });
            }
        }
    }
    kept.sort_by_key(|o| order(&o.binding));
    w.outputs = kept;
    w.finish(module);
    order_arguments(&mut module.entry_points[0].function);
    Ok(placed)
}

/// Where a value goes among a stage's values: the position, then the registers in order, then the
/// other built-ins. Direct3D numbers a signature's registers in the order its values are declared, so
/// a vertex program's outputs and a pixel program's inputs written in this order link.
fn order(binding: &Binding) -> (u8, u32) {
    match binding {
        Binding::BuiltIn(naga::BuiltIn::Position { .. }) => (0, 0),
        Binding::Location { location, .. } => (1, *location),
        Binding::BuiltIn(_) => (2, 0),
    }
}

/// Puts the entry point's arguments in [`order`].
fn order_arguments(f: &mut naga::Function) {
    let mut sorted: Vec<usize> = (0..f.arguments.len()).collect();
    sorted.sort_by_key(|&i| f.arguments[i].binding.as_ref().map(order));
    let mut place = alloc::vec![0; sorted.len()];
    for (new, &old) in sorted.iter().enumerate() {
        place[old] = new as u32;
    }
    f.arguments = sorted.iter().map(|&i| f.arguments[i].clone()).collect();
    for (_, e) in f.expressions.iter_mut() {
        if let Expression::FunctionArgument(i) = e {
            *i = place[*i as usize];
        }
    }
}

fn clone(v: &Value) -> Value {
    Value {
        binding: v.binding.clone(),
        ..*v
    }
}

/// The components of register value `register` (of `scalar`) that `v` takes, as `v`'s element type.
fn components_of(
    module: &Module,
    w: &mut Wrapped,
    register: Handle<Expression>,
    scalar: Scalar,
    v: &Value,
) -> Handle<Expression> {
    let (own, width) = shape(module, v.element);
    let e = if width == 1 {
        push(
            &mut w.f,
            &mut w.prologue,
            Expression::AccessIndex {
                base: register,
                index: v.component,
            },
        )
    } else {
        let mut pattern = [naga::SwizzleComponent::X; COMPONENTS as usize];
        for (k, p) in pattern.iter_mut().enumerate().take(width as usize) {
            *p = naga::SwizzleComponent::XYZW[v.component as usize + k];
        }
        push(
            &mut w.f,
            &mut w.prologue,
            Expression::Swizzle {
                size: [VectorSize::Bi, VectorSize::Tri, VectorSize::Quad]
                    .into_iter()
                    .find(|s| *s as u32 == width)
                    .expect("a vector's width"),
                vector: register,
                pattern,
            },
        )
    };
    if own == scalar {
        return e;
    }
    push(
        &mut w.f,
        &mut w.prologue,
        Expression::As {
            expr: e,
            kind: own.kind,
            convert: None,
        },
    )
}

fn index(w: &mut Wrapped, base: Handle<Expression>, index: u32) -> Handle<Expression> {
    push(
        &mut w.f,
        &mut w.body,
        Expression::AccessIndex { base, index },
    )
}

fn bitcast(w: &mut Wrapped, e: Handle<Expression>, from: Scalar, to: Scalar) -> Handle<Expression> {
    if from == to {
        return e;
    }
    push(
        &mut w.f,
        &mut w.body,
        Expression::As {
            expr: e,
            kind: to.kind,
            convert: None,
        },
    )
}

fn zero(s: Scalar) -> Literal {
    match s.kind {
        ScalarKind::Float => Literal::F32(0.0),
        ScalarKind::Sint => Literal::I32(0),
        _ => Literal::U32(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDTH: u32 = VectorSize::Bi as u32;

    /// A pixel program reading a value of [`WIDTH`] components from `component` of register 0.
    fn reading_from(component: u32) -> Module {
        let text = alloc::format!(
            "@fragment fn {}(@location({component}) v: vec{WIDTH}f) -> @location(0) vec4f \
             {{ return vec4f(v, v); }}",
            crate::ENTRY_POINT
        );
        naga::front::wgsl::parse_str(&text).unwrap()
    }

    /// A value ending at its register's last component is laid out; one passing it is refused, where
    /// its swizzle indexed past the register's components (gap A41, a fuzz case of seed 1).
    #[test]
    fn a_value_past_its_registers_last_component_is_refused() {
        assert!(lay_out(&mut reading_from(COMPONENTS - WIDTH)).is_ok());
        assert_eq!(
            lay_out(&mut reading_from(COMPONENTS - WIDTH + 1)).map(|_| ()),
            Err(ConvertError::Malformed(PAST_REGISTER.into()))
        );
        let writing = |component: u32| {
            laid_out(&alloc::format!(
                "struct Out {{ @builtin(position) p: vec4f, @location({component}) v: vec{WIDTH}f }}
                 @vertex fn ENTRY() -> Out {{ return Out(); }}"
            ))
        };
        assert!(writing(COMPONENTS - WIDTH).is_ok());
        assert_eq!(
            writing(COMPONENTS - WIDTH + 1).map(|_| ()),
            Err(ConvertError::Malformed(PAST_REGISTER.into()))
        );
    }

    /// A program giving a struct with a member bound to nothing is refused by name, where its
    /// wrapper took the binding as given (a fuzz case of seed 662607).
    #[test]
    fn a_result_member_bound_to_nothing_is_refused() {
        let text = alloc::format!(
            "struct Out {{ @location(0) a: vec4f, @location({COMPONENTS}) b: vec4f }} \
             @fragment fn {}() -> Out {{ return Out(vec4f(), vec4f()); }}",
            crate::ENTRY_POINT
        );
        let mut module = naga::front::wgsl::parse_str(&text).unwrap();
        assert_eq!(lay_out(&mut module.clone()).map(|_| ()), Ok(()));
        let result = module.entry_points[0].function.result.as_mut().unwrap();
        let mut unbound = module.types[result.ty].clone();
        if let TypeInner::Struct { members, .. } = &mut unbound.inner {
            members[1].binding = None;
        }
        result.ty = module.types.insert(unbound, naga::Span::UNDEFINED);
        assert_eq!(
            lay_out(&mut module).map(|_| ()),
            Err(ConvertError::Malformed(
                crate::variant::UNBOUND_RESULT.into()
            ))
        );
    }

    /// `lay_out` over the WGSL program `text`, whose entry point is named `ENTRY`.
    fn laid_out(text: &str) -> Result<Module, ConvertError> {
        let mut m = naga::front::wgsl::parse_str(&text.replace("ENTRY", crate::ENTRY_POINT))
            .expect("parses");
        lay_out(&mut m)?;
        Ok(m)
    }

    fn location(binding: Option<&Binding>) -> Option<u32> {
        match binding {
            Some(&Binding::Location { location, .. }) => Some(location),
            _ => None,
        }
    }

    /// The location and type of each argument of the entry point bound to a location.
    fn inputs(m: &Module) -> Vec<(u32, TypeInner)> {
        m.entry_points[0]
            .function
            .arguments
            .iter()
            .filter_map(|a| Some((location(a.binding.as_ref())?, m.types[a.ty].inner.clone())))
            .collect()
    }

    /// The location of the argument `e` reads, if it reads one.
    fn argument_location(m: &Module, e: Handle<Expression>) -> Option<u32> {
        let f = &m.entry_points[0].function;
        match f.expressions[e] {
            Expression::FunctionArgument(i) => location(f.arguments[i as usize].binding.as_ref()),
            _ => None,
        }
    }

    /// The location and value of each output of the entry point bound to a location.
    fn outputs(m: &Module) -> Vec<(u32, Handle<Expression>)> {
        let f = &m.entry_points[0].function;
        let value = f
            .body
            .iter()
            .find_map(|s| match *s {
                naga::Statement::Return { value } => value,
                _ => None,
            })
            .expect("a return");
        let result = f.result.as_ref().expect("a result");
        let (TypeInner::Struct { members, .. }, Expression::Compose { components, .. }) =
            (&m.types[result.ty].inner, &f.expressions[value])
        else {
            panic!("{:?}", f.expressions[value]);
        };
        members
            .iter()
            .zip(components)
            .filter_map(|(member, &c)| Some((location(member.binding.as_ref())?, c)))
            .collect()
    }

    fn vec(size: VectorSize, scalar: Scalar) -> TypeInner {
        TypeInner::Vector { size, scalar }
    }

    /// A pixel program's register shared by a float (component 0) and a pair (components 1 and 2)
    /// is one argument of four floats, the pair read through components y and z and the float
    /// through x; a pair alone at a register's first component keeps its type; a float alone at
    /// component 1 takes four components and is read from y. Four components from component 1 pass
    /// the register and are refused.
    #[test]
    fn a_pixel_programs_registers_are_read_by_component() {
        let m = laid_out(
            "@fragment fn ENTRY(@location(0) a: f32, @location(1) b: vec2f, @location(4) c: vec2f,
                 @location(9) d: f32) -> @location(0) vec4f { return vec4f(a + b.x + b.y + d, c); }",
        )
        .expect("laid out");
        assert_eq!(
            inputs(&m),
            [
                (0, vec(VectorSize::Quad, Scalar::F32)),
                (1, vec(VectorSize::Bi, Scalar::F32)),
                (2, vec(VectorSize::Quad, Scalar::F32))
            ]
        );
        let f = &m.entry_points[0].function;
        let mut components = Vec::new();
        let mut swizzles = Vec::new();
        for (_, e) in f.expressions.iter() {
            match *e {
                Expression::AccessIndex { base, index } => {
                    if let Some(l) = argument_location(&m, base) {
                        components.push((l, index));
                    }
                }
                Expression::Swizzle {
                    size,
                    vector,
                    pattern,
                } => swizzles.push((argument_location(&m, vector), size, pattern[..2].to_vec())),
                _ => {}
            }
        }
        components.sort_unstable();
        assert_eq!(components, [(0, 0), (2, 1)]);
        use naga::SwizzleComponent::{Y, Z};
        assert_eq!(swizzles, [(Some(0), VectorSize::Bi, alloc::vec![Y, Z])]);
        assert_eq!(
            laid_out(
                "@fragment fn ENTRY(@location(1) v: vec4f) -> @location(0) vec4f { return v; }"
            )
            .map(|_| ()),
            Err(ConvertError::Malformed(PAST_REGISTER.into()))
        );
    }

    /// A vertex program's input array of two rows at register 1 takes one argument per register (1
    /// and 2), composed in order; its output register 1, shared by a float (component 0) and a pair
    /// (components 1 and 2), is four floats: the float, the pair's x and y, and zero.
    #[test]
    fn a_vertex_programs_rows_and_shared_register_are_laid_out() {
        let m = laid_out(
            "struct Out { @builtin(position) p: vec4f, @location(4) a: f32, @location(5) b: vec2f }
             @vertex fn ENTRY(@location(4) v: array<vec4f, 2>) -> Out { return Out(v[0], v[1].x, v[1].yz); }",
        )
        .expect("laid out");
        let quad = vec(VectorSize::Quad, Scalar::F32);
        assert_eq!(inputs(&m), [(1, quad.clone()), (2, quad)]);
        let f = &m.entry_points[0].function;
        let rows: Vec<Vec<Option<u32>>> = f
            .expressions
            .iter()
            .filter_map(|(_, e)| match e {
                Expression::Compose { components, .. }
                    if components
                        .iter()
                        .all(|&c| argument_location(&m, c).is_some()) =>
                {
                    Some(
                        components
                            .iter()
                            .map(|&c| argument_location(&m, c))
                            .collect(),
                    )
                }
                _ => None,
            })
            .collect();
        assert_eq!(rows, [[Some(1), Some(2)]]);
        let outputs = outputs(&m);
        let [(1, register)] = outputs[..] else {
            panic!("{outputs:?}");
        };
        let Expression::Compose { ref components, .. } = f.expressions[register] else {
            panic!("{:?}", f.expressions[register]);
        };
        let [_, x, y, w] = components[..] else {
            panic!("{components:?}");
        };
        let (
            Expression::AccessIndex {
                base: pair,
                index: 0,
            },
            Expression::AccessIndex {
                base: pair_too,
                index: 1,
            },
        ) = (&f.expressions[x], &f.expressions[y])
        else {
            panic!("{:?} {:?}", f.expressions[x], f.expressions[y]);
        };
        assert_eq!(pair, pair_too);
        assert_eq!(f.expressions[w], Expression::Literal(Literal::F32(0.0)));
    }

    /// The location and index of each `AccessIndex` of an argument among `components`, in order.
    fn argument_components(m: &Module, components: &[Handle<Expression>]) -> Vec<(u32, u32)> {
        let f = &m.entry_points[0].function;
        components
            .iter()
            .filter_map(|&c| match f.expressions[c] {
                Expression::AccessIndex { base, index } => {
                    Some((argument_location(m, base)?, index))
                }
                _ => None,
            })
            .collect()
    }

    /// A vertex program's output array of two rows at register 1 writes row 0 at register 1 and
    /// row 1 at register 2; a float array at registers 3 and 4, sharing each with a float at
    /// component 1, writes row 0 at register 3's component 0 and row 1 at register 4's.
    #[test]
    fn a_vertex_programs_output_rows_take_their_own_registers() {
        let m = laid_out(
            "struct Out { @builtin(position) p: vec4f, @location(4) t: array<vec4f, 2>,
                 @location(12) a: array<f32, 2>, @location(13) b: f32, @location(17) c: f32 }
             @vertex fn ENTRY() -> Out {
                 return Out(vec4f(), array(vec4f(1.0), vec4f(2.0)), array(5.0, 6.0), 7.0, 8.0);
             }",
        )
        .expect("laid out");
        let f = &m.entry_points[0].function;
        let outputs = outputs(&m);
        let [(1, first), (2, second), (3, third), (4, fourth)] = outputs[..] else {
            panic!("{outputs:?}");
        };
        let row = |e: Handle<Expression>| match f.expressions[e] {
            Expression::AccessIndex { base, index } => Some((base, index)),
            _ => None,
        };
        let (Some((t, 0)), Some((t_too, 1))) = (row(first), row(second)) else {
            panic!("{:?} {:?}", f.expressions[first], f.expressions[second]);
        };
        assert_eq!(t, t_too);
        let component_0 = |e: Handle<Expression>| match f.expressions[e] {
            Expression::Compose { ref components, .. } => row(components[0]),
            _ => None,
        };
        let (Some((a, 0)), Some((a_too, 1))) = (component_0(third), component_0(fourth)) else {
            panic!("{:?} {:?}", f.expressions[third], f.expressions[fourth]);
        };
        assert_eq!(a, a_too);
    }

    /// A pixel program's input array of two rows at register 1 is composed of the arguments at
    /// registers 1 and 2 in order; a float array at registers 3 and 4, sharing each with a float at
    /// component 1, is composed of component 0 of register 3 and of register 4.
    #[test]
    fn a_pixel_programs_input_rows_are_read_from_their_own_registers() {
        let m = laid_out(
            "@fragment fn ENTRY(@location(4) v: array<vec4f, 2>, @location(12) a: array<f32, 2>,
                 @location(13) b: f32, @location(17) c: f32) -> @location(0) vec4f {
                 return v[0] + v[1] + vec4f(a[0] + a[1] + b + c);
             }",
        )
        .expect("laid out");
        let quad = vec(VectorSize::Quad, Scalar::F32);
        assert_eq!(
            inputs(&m),
            [
                (1, quad.clone()),
                (2, quad.clone()),
                (3, quad.clone()),
                (4, quad)
            ]
        );
        let f = &m.entry_points[0].function;
        let mut whole = Vec::new();
        let mut packed = Vec::new();
        for (_, e) in f.expressions.iter() {
            if let Expression::Compose { components, .. } = e {
                let arguments: Vec<Option<u32>> = components
                    .iter()
                    .map(|&c| argument_location(&m, c))
                    .collect();
                if arguments.iter().all(Option::is_some) {
                    whole.push(arguments);
                }
                let read = argument_components(&m, components);
                if read.len() == components.len() {
                    packed.push(read);
                }
            }
        }
        assert_eq!(whole, [[Some(1), Some(2)]]);
        assert_eq!(packed, [[(3, 0), (4, 0)]]);
    }

    /// A pixel program's register shared by a float and a signed integer is four unsigned words
    /// (the scalars differ), flat with no sampling as integers are, though the float asked to be
    /// sampled; each value is its word read back as its own scalar.
    #[test]
    fn a_register_of_mixed_scalars_is_flat_unsigned_words() {
        let m = laid_out(
            "@fragment fn ENTRY(@location(0) @interpolate(perspective, sample) a: f32,
                 @location(1) @interpolate(flat) b: i32) -> @location(0) vec4f {
                 return vec4f(a, f32(b), 0.0, 0.0);
             }",
        )
        .expect("laid out");
        assert_eq!(inputs(&m), [(0, vec(VectorSize::Quad, Scalar::U32))]);
        let f = &m.entry_points[0].function;
        let [ref argument] = f.arguments[..] else {
            panic!("{:?}", f.arguments);
        };
        let Some(Binding::Location {
            interpolation,
            sampling,
            ..
        }) = argument.binding
        else {
            panic!("{:?}", argument.binding);
        };
        assert_eq!(
            (interpolation, sampling),
            (Some(naga::Interpolation::Flat), None)
        );
        let mut read: Vec<(u32, ScalarKind, Option<u8>)> = f
            .expressions
            .iter()
            .filter_map(|(_, e)| match *e {
                Expression::As {
                    expr,
                    kind,
                    convert,
                } => {
                    let [(0, component)] = argument_components(&m, &[expr])[..] else {
                        return None;
                    };
                    Some((component, kind, convert))
                }
                _ => None,
            })
            .collect();
        read.sort_unstable_by_key(|r| r.0);
        assert_eq!(
            read,
            [(0, ScalarKind::Float, None), (1, ScalarKind::Sint, None)]
        );
    }

    /// A pixel program's target array of two rows at register 1 gives targets 1 and 2, each its own
    /// row; a pair of signed integers at register 3 takes four components, the last two a signed
    /// zero.
    #[test]
    fn a_pixel_programs_target_rows_and_signed_padding_are_laid_out() {
        let m = laid_out(
            "struct Out { @location(4) t: array<vec4f, 2>, @location(12) s: vec2i }
             @fragment fn ENTRY() -> Out { return Out(array(vec4f(1.0), vec4f(2.0)), vec2i(3, 4)); }",
        )
        .expect("laid out");
        let f = &m.entry_points[0].function;
        let outputs = outputs(&m);
        let [(1, first), (2, second), (3, signed)] = outputs[..] else {
            panic!("{outputs:?}");
        };
        let (
            Expression::AccessIndex {
                base: rows,
                index: 0,
            },
            Expression::AccessIndex {
                base: rows_too,
                index: 1,
            },
        ) = (&f.expressions[first], &f.expressions[second])
        else {
            panic!("{:?} {:?}", f.expressions[first], f.expressions[second]);
        };
        assert_eq!(rows, rows_too);
        let Expression::Compose { ref components, .. } = f.expressions[signed] else {
            panic!("{:?}", f.expressions[signed]);
        };
        let padding: Vec<&Expression> =
            components[2..].iter().map(|&c| &f.expressions[c]).collect();
        assert_eq!(
            padding,
            [
                &Expression::Literal(Literal::I32(0)),
                &Expression::Literal(Literal::I32(0))
            ]
        );
    }

    /// A target of one component takes four: the value, then zeros of its own scalar.
    #[test]
    fn a_scalar_target_is_its_value_and_zeros() {
        use crate::evaluator::{End, Machine, Value, parts, u};
        let m = laid_out("@fragment fn ENTRY() -> @location(4) u32 { return 7u; }");
        let m = m.expect("laid out");
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&m)
        .expect("valid");
        let End::Returned(Some(returned)) = Machine::new(&m).enter(Vec::new()) else {
            panic!("nothing returned");
        };
        assert_eq!(returned, Value::Parts(alloc::vec![parts(u, &[7, 0, 0, 0])]));
    }

    /// A signature has 32 registers: a value in the last is laid out, one past it, or an array running past it,
    /// is refused.
    #[test]
    fn a_value_past_the_signatures_last_register_is_refused() {
        let reading = |register: u32, ty: &str| {
            laid_out(&alloc::format!(
                "@vertex fn ENTRY(@location({}) v: {ty}) -> @builtin(position) vec4f {{ return vec4f(); }}",
                register * COMPONENTS
            ))
            .map(|_| ())
        };
        let past = Err(ConvertError::Malformed(PAST_SIGNATURE.into()));
        assert_eq!(reading(31, "vec4f"), Ok(()));
        assert_eq!(reading(32, "vec4f"), past);
        let rows = |register: u32| {
            laid_out(&alloc::format!(
                "struct Out {{ @builtin(position) p: vec4f, @location({}) v: vec4f }}
                 @vertex fn ENTRY() -> Out {{ return Out(vec4f(), vec4f()); }}",
                register * COMPONENTS
            ))
            .map(|_| ())
        };
        assert_eq!(rows(31), Ok(()));
        assert_eq!(rows(32), past);
    }

    /// A vertex program's input, which a vertex format fills from its first component on, and a pixel program's target
    /// begin at their register's first component: one at any other is refused by name.
    #[test]
    fn a_vertex_input_or_a_target_inside_its_register_is_refused() {
        for component in 0..COMPONENTS {
            let at = COMPONENTS + component;
            let input = laid_out(&alloc::format!(
                "@vertex fn ENTRY(@location({at}) v: f32) -> @builtin(position) vec4f {{ return vec4f(v); }}"
            ));
            let target = laid_out(&alloc::format!(
                "@fragment fn ENTRY() -> @location({at}) f32 {{ return 1.0; }}"
            ));
            let packed = ConvertError::Unsupported(crate::refusal::PACKED_VERTEX_INPUT);
            let inside = "a target not at a register's first component";
            let inside = ConvertError::Malformed(inside.into());
            let want = (component > 0).then_some((packed, inside));
            assert_eq!(input.err().zip(target.err()), want, "{component}");
        }
    }

    /// A stage's values stand in one order whatever order the program declares them in: the position, the
    /// registers from the first, then the other built-ins; each argument is still read as what it is.
    #[test]
    fn values_stand_position_first_then_by_register() {
        use crate::evaluator::{End, Machine, Value, b, f, parts};
        let place = |binding: &Option<Binding>| match binding {
            Some(Binding::BuiltIn(naga::BuiltIn::Position { .. })) => "position",
            Some(Binding::Location { location: 0, .. }) => "0",
            Some(Binding::Location { location: 1, .. }) => "1",
            Some(Binding::BuiltIn(_)) => "other",
            other => panic!("{other:?}"),
        };
        let m = laid_out(
            "@fragment fn ENTRY(@builtin(front_facing) front: bool, @location(4) b: vec4f,
                                @location(0) a: vec4f, @builtin(position) p: vec4f) -> @location(0) vec4f {
                 return a + 10.0 * b + 100.0 * p + vec4f(select(0.0, 1000.0, front));
             }",
        )
        .expect("laid out");
        let arguments = &m.entry_points[0].function.arguments;
        let order: Vec<_> = arguments.iter().map(|a| place(&a.binding)).collect();
        assert_eq!(order, ["position", "0", "1", "other"]);
        let given = |v: f32| parts(f, &[v; 4]);
        let given: Vec<Value> = alloc::vec![given(3.0), given(1.0), given(2.0), b(true)];
        let End::Returned(Some(got)) = Machine::new(&m).enter(given) else {
            panic!("no value")
        };
        assert_eq!(got.floats()[..4], [1321.0; 4]);
        let m = laid_out(
            "enable clip_distances;
             struct Out { @builtin(clip_distances) d: array<f32, 1>, @location(4) b: vec4f,
                          @location(0) a: vec4f, @builtin(position) p: vec4f }
             @vertex fn ENTRY() -> Out { var o: Out; return o; }",
        )
        .expect("laid out");
        let result = m.entry_points[0].function.result.as_ref().expect("outputs");
        let TypeInner::Struct { members, .. } = &m.types[result.ty].inner else {
            panic!("no struct")
        };
        let order: Vec<_> = members.iter().map(|o| place(&o.binding)).collect();
        assert_eq!(order, ["position", "0", "1", "other"]);
    }

    /// A stage value is a number, a vector, or an array of either, which takes as many registers as it has rows: a
    /// structure or a matrix is refused by name.
    #[test]
    fn a_stage_value_is_a_number_a_vector_or_rows_of_either() {
        let m = naga::front::wgsl::parse_str(
            "struct Two { a: vec4f, b: f32 }
             var<private> number: i32; var<private> vector: vec3f; var<private> rows: array<vec2u, 3>;
             var<private> two: Two; var<private> square: mat2x2f;",
        )
        .expect("parses");
        let of = |name: &str| {
            let mut all = m.global_variables.iter();
            let found = all.find(|(_, g)| g.name.as_deref() == Some(name));
            element_of(&m, found.expect(name).1.ty)
                .map(|(ty, rows)| (m.types[ty].inner.clone(), rows))
        };
        let vector = |size, scalar| TypeInner::Vector { size, scalar };
        assert_eq!(of("number"), Ok((TypeInner::Scalar(naga::Scalar::I32), 1)));
        assert_eq!(
            of("vector"),
            Ok((vector(VectorSize::Tri, naga::Scalar::F32), 1))
        );
        assert_eq!(
            of("rows"),
            Ok((vector(VectorSize::Bi, naga::Scalar::U32), 3))
        );
        let refused = ConvertError::Unsupported(crate::refusal::STAGE_VALUE_TYPE);
        assert_eq!(of("two"), Err(refused.clone()));
        assert_eq!(of("square"), Err(refused));
    }

    /// A register shared by values of which one is of another scalar is unsigned words, whichever of them that is.
    #[test]
    fn a_register_with_any_other_scalar_is_words() {
        for other in 0..3 {
            let inputs_of: Vec<String> = (0..3)
                .map(|n| match n == other {
                    true => alloc::format!("@location({n}) @interpolate(flat) v{n}: u32"),
                    false => alloc::format!("@location({n}) @interpolate(flat) v{n}: f32"),
                })
                .collect();
            let m = laid_out(&alloc::format!(
                "@fragment fn ENTRY({}) -> @location(0) vec4f {{
                     return vec4f(f32(v0), f32(v1), f32(v2), 1.0);
                 }}",
                inputs_of.join(", ")
            ))
            .expect("laid out");
            assert_eq!(
                inputs(&m),
                [(0, vec(VectorSize::Quad, Scalar::U32))],
                "{other}"
            );
        }
    }

    /// A value of two or three of its register's components is read from its own, wherever in the register it starts.
    #[test]
    fn a_part_of_a_register_is_its_own_components() {
        use crate::evaluator::{End, Machine, f, parts};
        for (first, size, other) in [
            (0u32, 3u32, 3u32),
            (1, 3, 0),
            (0, 2, 2),
            (1, 2, 0),
            (2, 2, 0),
            (1, 2, 3),
        ] {
            let m = laid_out(&alloc::format!(
                "@fragment fn ENTRY(@location({first}) a: vec{size}f, @location({other}) b: f32)
                     -> @location(0) vec4f {{
                     return vec4f(a.x, a.y, a[{}], b);
                 }}",
                size - 1
            ))
            .expect("laid out");
            let end = Machine::new(&m).enter(alloc::vec![parts(f, &[10.0, 11.0, 12.0, 13.0])]);
            let held = |component: u32| 10.0 + component as f32;
            let want = [first, first + 1, first + size - 1, other].map(held);
            let End::Returned(Some(got)) = end else {
                panic!("no value")
            };
            assert_eq!(got.floats()[..4], want, "{size} from {first}");
        }
    }
}
