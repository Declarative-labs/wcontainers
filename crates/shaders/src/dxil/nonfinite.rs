//! Infinite and NaN constants. naga's reader makes them literals, which WGSL cannot write and Tint
//! refuses to evaluate; each becomes the result of a call, at the start of the function using it,
//! of a function reading the float's bits from a local variable (as the DXBC route reads them).
//! A private table starting at such values (a `static const` array) is stored when the entry point
//! starts.

use super::functions_first;
use crate::ConvertError;
use alloc::vec::Vec;
use naga::{
    AddressSpace, Arena, Constant, Expression, Function, FunctionResult, GlobalVariable, Handle,
    Literal, LocalVariable, Module, Range, Scalar, ScalarKind, Span, Statement, Type, TypeInner,
};

type Result<T> = core::result::Result<T, ConvertError>;

/// Whether global expression `g` is or holds an infinite or NaN float.
fn non_finite(
    exprs: &Arena<Expression>,
    constants: &Arena<Constant>,
    g: Handle<Expression>,
) -> bool {
    match exprs[g] {
        Expression::Literal(Literal::F32(x)) => !x.is_finite(),
        Expression::Literal(Literal::F64(x)) => !x.is_finite(),
        Expression::Constant(c) => non_finite(exprs, constants, constants[c].init),
        Expression::Compose { ref components, .. } => {
            components.iter().any(|&c| non_finite(exprs, constants, c))
        }
        Expression::Splat { value, .. } => non_finite(exprs, constants, value),
        _ => false,
    }
}

/// What a function expression holding a non-finite value stands for: a global expression tree and
/// its type.
fn value_of(
    module: &Module,
    f32_ty: Handle<Type>,
    e: &Expression,
) -> Option<(Value, Handle<Type>)> {
    match *e {
        Expression::Literal(Literal::F32(x)) if !x.is_finite() => {
            Some((Value::Bits(x.to_bits()), f32_ty))
        }
        Expression::Constant(c)
            if non_finite(
                &module.global_expressions,
                &module.constants,
                module.constants[c].init,
            ) =>
        {
            Some((
                Value::Global(module.constants[c].init),
                module.constants[c].ty,
            ))
        }
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Value {
    /// A lone f32 literal's bits.
    Bits(u32),
    Global(Handle<Expression>),
}

/// Copies global expression `g` into `f`, each non-finite float read from a local variable of its
/// bits; every expression made at run time is emitted in order.
fn copy(
    module: &Module,
    f: &mut Function,
    u32_ty: Handle<Type>,
    value: Value,
) -> Result<Handle<Expression>> {
    let mut emit = |f: &mut Function, e: Expression| {
        let h = f.expressions.append(e, Span::UNDEFINED);
        f.body.push(
            Statement::Emit(Range::new_from_bounds(h, h)),
            Span::UNDEFINED,
        );
        h
    };
    let g = match value {
        Value::Bits(bits) => return Ok(bits_of(f, u32_ty, bits, &mut emit)),
        Value::Global(g) => g,
    };
    Ok(match module.global_expressions[g] {
        Expression::Literal(Literal::F32(x)) if !x.is_finite() => {
            bits_of(f, u32_ty, x.to_bits(), &mut emit)
        }
        Expression::Literal(Literal::F64(_)) => {
            return Err(ConvertError::Unsupported(
                crate::refusal::NON_FINITE_CONSTANT,
            ));
        }
        ref e @ (Expression::Literal(_) | Expression::ZeroValue(_)) => {
            f.expressions.append(e.clone(), Span::UNDEFINED)
        }
        Expression::Constant(c) => {
            copy(module, f, u32_ty, Value::Global(module.constants[c].init))?
        }
        Expression::Compose { ty, ref components } => {
            let components = components
                .iter()
                .map(|&c| copy(module, f, u32_ty, Value::Global(c)))
                .collect::<Result<Vec<_>>>()?;
            emit(f, Expression::Compose { ty, components })
        }
        Expression::Splat { size, value } => {
            let value = copy(module, f, u32_ty, Value::Global(value))?;
            emit(f, Expression::Splat { size, value })
        }
        _ => {
            return Err(ConvertError::Unsupported(
                crate::refusal::NON_FINITE_CONSTANT,
            ));
        }
    })
}

/// The float of `bits`, loaded from a local variable so that no writer folds it into a literal.
fn bits_of(
    f: &mut Function,
    u32_ty: Handle<Type>,
    bits: u32,
    emit: &mut impl FnMut(&mut Function, Expression) -> Handle<Expression>,
) -> Handle<Expression> {
    let init = f
        .expressions
        .append(Expression::Literal(Literal::U32(bits)), Span::UNDEFINED);
    let var = f.local_variables.append(
        LocalVariable {
            name: None,
            ty: u32_ty,
            init: Some(init),
        },
        Span::UNDEFINED,
    );
    let pointer = f
        .expressions
        .append(Expression::LocalVariable(var), Span::UNDEFINED);
    let load = emit(f, Expression::Load { pointer });
    emit(
        f,
        Expression::As {
            expr: load,
            kind: ScalarKind::Float,
            convert: None,
        },
    )
}

/// Where a non-finite value is used: a function's expression, or the start value of a private
/// global variable, stored at the start of each entry point instead.
#[derive(Clone, Copy)]
enum Use {
    Expression(Handle<Expression>),
    Global(Handle<GlobalVariable>),
}

/// Replaces every non-finite constant the module's functions use by a call (above). A local
/// variable or private global variable starting at such a value is stored after the calls instead.
/// Runs right after reading: it moves the module's functions and compacts it.
pub(super) fn calls(module: &mut Module) -> Result<()> {
    let scalar = |scalar| Type {
        name: None,
        inner: TypeInner::Scalar(scalar),
    };
    let f32_ty = module.types.insert(scalar(Scalar::F32), Span::UNDEFINED);
    let globals: Vec<_> = module
        .global_variables
        .iter()
        .filter_map(|(g, v)| {
            let init = v.init?;
            non_finite(&module.global_expressions, &module.constants, init).then_some((
                Use::Global(g),
                Value::Global(init),
                v.ty,
            ))
        })
        .collect();
    if globals
        .iter()
        .any(|&(u, ..)| matches!(u, Use::Global(g) if module.global_variables[g].space != AddressSpace::Private))
    {
        return Err(ConvertError::Unsupported(crate::refusal::NON_FINITE_CONSTANT));
    }
    // (function index, or entry point index + functions, and its (use, value, type))
    let mut found = Vec::new();
    let n = module.functions.len();
    let functions = module.functions.iter().map(|(_, f)| f);
    let all = functions.chain(module.entry_points.iter().map(|ep| &ep.function));
    for (i, f) in all.enumerate() {
        let mut values: Vec<_> = f
            .expressions
            .iter()
            .filter_map(|(h, e)| {
                value_of(module, f32_ty, e).map(|(v, ty)| (Use::Expression(h), v, ty))
            })
            .collect();
        if i >= n {
            values.extend(globals.iter().copied());
        }
        if !values.is_empty() {
            found.push((i, values));
        }
    }
    if found.is_empty() {
        return Ok(());
    }
    for (g, ..) in &globals {
        if let Use::Global(g) = *g {
            module.global_variables.get_mut(g).init = None;
        }
    }
    let u32_ty = module.types.insert(scalar(Scalar::U32), Span::UNDEFINED);
    let (helpers, moved) = functions_first(module, |module| -> Result<_> {
        let mut helpers: Vec<(Value, Handle<Function>)> = Vec::new();
        for (_, values) in &found {
            for &(_, value, ty) in values {
                if helpers.iter().any(|(v, _)| *v == value) {
                    continue;
                }
                let mut f = Function {
                    result: Some(FunctionResult { ty, binding: None }),
                    ..Default::default()
                };
                let v = copy(module, &mut f, u32_ty, value)?;
                f.body
                    .push(Statement::Return { value: Some(v) }, Span::UNDEFINED);
                helpers.push((value, module.functions.append(f, Span::UNDEFINED)));
            }
        }
        Ok(helpers)
    });
    let helpers = helpers?;
    for (i, values) in found {
        let f = match moved.get(i) {
            Some(&h) => &mut module.functions[h],
            None => &mut module.entry_points[i - n].function,
        };
        let mut start = naga::Block::new();
        let mut made = Vec::new();
        for &(u, value, _) in &values {
            let function = helpers
                .iter()
                .find(|(v, _)| *v == value)
                .expect("made above")
                .1;
            let result = match u {
                Use::Expression(h) => {
                    *f.expressions.get_mut(h) = Expression::CallResult(function);
                    made.push(h);
                    h
                }
                Use::Global(_) => f
                    .expressions
                    .append(Expression::CallResult(function), Span::UNDEFINED),
            };
            start.push(
                Statement::Call {
                    function,
                    arguments: Vec::new(),
                    result: Some(result),
                },
                Span::UNDEFINED,
            );
            if let Use::Global(g) = u {
                let pointer = f
                    .expressions
                    .append(Expression::GlobalVariable(g), Span::UNDEFINED);
                start.push(
                    Statement::Store {
                        pointer,
                        value: result,
                    },
                    Span::UNDEFINED,
                );
            }
        }
        let starting: Vec<_> = f
            .local_variables
            .iter()
            .filter(|(_, v)| v.init.is_some_and(|i| made.contains(&i)))
            .map(|(var, v)| (var, v.init.expect("filtered")))
            .collect();
        for (var, value) in starting {
            f.local_variables.get_mut(var).init = None;
            let pointer = f
                .expressions
                .append(Expression::LocalVariable(var), Span::UNDEFINED);
            start.push(Statement::Store { pointer, value }, Span::UNDEFINED);
        }
        let body = core::mem::take(&mut f.body);
        start.extend_block(body);
        f.body = start;
    }
    // Drops the constants no function reads now.
    naga::compact::compact(module, naga::compact::KeepUnused::No);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use naga::{EntryPoint, ShaderStage, VectorSize};

    fn entry(function: Function) -> EntryPoint {
        EntryPoint {
            name: crate::ENTRY_POINT.into(),
            stage: ShaderStage::Fragment,
            early_depth_test: None,
            workgroup_size: [0; 3],
            workgroup_size_overrides: None,
            function,
            mesh_info: None,
            task_payload: None,
            incoming_ray_payload: None,
        }
    }

    fn ty(module: &mut Module, inner: TypeInner) -> Handle<Type> {
        module
            .types
            .insert(Type { name: None, inner }, Span::UNDEFINED)
    }

    fn vector(size: VectorSize, scalar: Scalar) -> TypeInner {
        TypeInner::Vector { size, scalar }
    }

    /// A module whose entry point starts a local variable at a constant of type `inner`, made in the
    /// global expressions by `init` (given that type).
    fn starting_at(
        inner: TypeInner,
        init: impl FnOnce(&mut Arena<Expression>, Handle<Type>) -> Expression,
    ) -> Module {
        let mut module = Module::default();
        let ty = ty(&mut module, inner);
        let init = init(&mut module.global_expressions, ty);
        let init = module.global_expressions.append(init, Span::UNDEFINED);
        let c = module.constants.append(
            Constant {
                name: None,
                ty,
                init,
            },
            Span::UNDEFINED,
        );
        let mut f = Function::default();
        let value = f
            .expressions
            .append(Expression::Constant(c), Span::UNDEFINED);
        f.local_variables.append(
            LocalVariable {
                name: None,
                ty,
                init: Some(value),
            },
            Span::UNDEFINED,
        );
        module.entry_points.push(entry(f));
        module
    }

    /// The float `e` of `f` gives: a literal, or the bits of a local variable read as a float.
    fn float_of(f: &Function, e: Handle<Expression>) -> Option<f32> {
        match f.expressions[e] {
            Expression::Literal(Literal::F32(x)) => Some(x),
            Expression::As {
                expr,
                kind: ScalarKind::Float,
                convert: None,
            } => {
                let Expression::Load { pointer } = f.expressions[expr] else {
                    return None;
                };
                let Expression::LocalVariable(v) = f.expressions[pointer] else {
                    return None;
                };
                match f.expressions[f.local_variables[v].init?] {
                    Expression::Literal(Literal::U32(bits)) => Some(f32::from_bits(bits)),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// The bits of each float `e` of `f` gives, component by component.
    fn bits_given(f: &Function, e: Handle<Expression>) -> Vec<Option<u32>> {
        match f.expressions[e] {
            Expression::Splat { size, value } => {
                alloc::vec![float_of(f, value).map(f32::to_bits); size as usize]
            }
            Expression::Compose { ref components, .. } => components
                .iter()
                .map(|&c| float_of(f, c).map(f32::to_bits))
                .collect(),
            _ => alloc::vec![float_of(f, e).map(f32::to_bits)],
        }
    }

    /// What each function the module has (the helpers made) returns, as bits.
    fn returned(module: &Module) -> Vec<Vec<Option<u32>>> {
        module
            .functions
            .iter()
            .filter_map(|(_, f)| {
                f.body.iter().find_map(|s| match *s {
                    Statement::Return { value: Some(v) } => Some(bits_given(f, v)),
                    _ => None,
                })
            })
            .collect()
    }

    /// Every float literal of the module that is infinite or NaN.
    fn non_finite_literals(module: &Module) -> usize {
        let functions = module.functions.iter().map(|(_, f)| &f.expressions);
        let arenas = functions
            .chain(module.entry_points.iter().map(|e| &e.function.expressions))
            .chain(core::iter::once(&module.global_expressions));
        arenas
            .flat_map(|a| a.iter())
            .filter(|(_, e)| match **e {
                Expression::Literal(Literal::F32(x)) => !x.is_finite(),
                Expression::Literal(Literal::F64(x)) => !x.is_finite(),
                _ => false,
            })
            .count()
    }

    /// A 64-bit float constant that is infinite is refused by name (no bits of it are read); a
    /// finite one is kept as it is.
    #[test]
    fn an_infinite_double_is_refused_and_a_finite_one_kept() {
        let double = TypeInner::Scalar(Scalar::F64);
        let mut infinite = starting_at(double.clone(), |_, _| {
            Expression::Literal(Literal::F64(f64::INFINITY))
        });
        assert_eq!(
            calls(&mut infinite),
            Err(ConvertError::Unsupported(
                crate::refusal::NON_FINITE_CONSTANT
            ))
        );
        let mut finite = starting_at(double, |_, _| Expression::Literal(Literal::F64(1.5)));
        assert_eq!(calls(&mut finite), Ok(()));
        let f = &finite.entry_points[0].function;
        let (_, local) = f.local_variables.iter().next().expect("the local variable");
        assert!(
            matches!(
                f.expressions[local.init.expect("its start")],
                Expression::Constant(_)
            ),
            "{:?}",
            f.expressions
        );
        assert!(finite.functions.is_empty());
    }

    /// A constant vector splatting an infinity becomes the call of a function giving the splat of the
    /// float read from its bits, and no infinite literal is left in the module.
    #[test]
    fn a_splat_of_an_infinity_is_read_from_its_bits() {
        let mut module = starting_at(vector(VectorSize::Quad, Scalar::F32), |exprs, _| {
            let value = exprs.append(
                Expression::Literal(Literal::F32(f32::INFINITY)),
                Span::UNDEFINED,
            );
            Expression::Splat {
                size: VectorSize::Quad,
                value,
            }
        });
        assert_eq!(calls(&mut module), Ok(()));
        assert_eq!(non_finite_literals(&module), 0);
        let inf = Some(f32::INFINITY.to_bits());
        assert_eq!(returned(&module), [alloc::vec![inf; 4]]);
    }

    /// Only an infinite or NaN float literal of a function becomes a call: a local variable started
    /// at an infinity, one at a NaN and one at 2 keep 2 as a literal and read the other two from
    /// their bits, stored when the function starts.
    #[test]
    fn only_infinite_and_nan_function_literals_become_calls() {
        let mut module = Module::default();
        let float = ty(&mut module, TypeInner::Scalar(Scalar::F32));
        let mut f = Function::default();
        for x in [f32::INFINITY, f32::NAN, 2.0] {
            let value = f
                .expressions
                .append(Expression::Literal(Literal::F32(x)), Span::UNDEFINED);
            f.local_variables.append(
                LocalVariable {
                    name: None,
                    ty: float,
                    init: Some(value),
                },
                Span::UNDEFINED,
            );
        }
        module.entry_points.push(entry(f));
        assert_eq!(calls(&mut module), Ok(()));
        assert_eq!(non_finite_literals(&module), 0);
        let mut got = returned(&module);
        got.sort();
        let mut want = alloc::vec![
            alloc::vec![Some(f32::INFINITY.to_bits())],
            alloc::vec![Some(f32::NAN.to_bits())]
        ];
        want.sort();
        assert_eq!(got, want);
        let f = &module.entry_points[0].function;
        let starts: Vec<_> = f
            .local_variables
            .iter()
            .map(|(_, v)| v.init.map(|i| f.expressions[i].clone()))
            .collect();
        assert_eq!(
            starts,
            [None, None, Some(Expression::Literal(Literal::F32(2.0)))]
        );
        let stored = f
            .body
            .iter()
            .filter(|s| matches!(s, Statement::Store { .. }))
            .count();
        assert_eq!(stored, 2);
    }

    /// A constant at a NaN or at minus infinity is read from its own bits, a NaN's payload kept: the
    /// function made returns exactly the float the constant held.
    #[test]
    fn a_nan_or_negative_infinity_constant_keeps_its_bits() {
        for bits in [0x7fc0_1234, 0xffc0_0001, f32::NEG_INFINITY.to_bits()] {
            let mut module = starting_at(TypeInner::Scalar(Scalar::F32), |_, _| {
                Expression::Literal(Literal::F32(f32::from_bits(bits)))
            });
            assert_eq!(calls(&mut module), Ok(()));
            assert_eq!(non_finite_literals(&module), 0);
            assert_eq!(returned(&module), [alloc::vec![Some(bits)]], "{bits:#x}");
        }
    }

    /// Only a private variable can be stored when the entry point starts: a variable of another space
    /// starting at an infinity is refused by name.
    #[test]
    fn a_shared_variable_starting_at_an_infinity_is_refused() {
        let mut module = Module::default();
        let float = ty(&mut module, TypeInner::Scalar(Scalar::F32));
        let init = module.global_expressions.append(
            Expression::Literal(Literal::F32(f32::INFINITY)),
            Span::UNDEFINED,
        );
        module.global_variables.append(
            GlobalVariable {
                name: Some("shared".into()),
                space: AddressSpace::WorkGroup,
                binding: None,
                ty: float,
                init: Some(init),
                memory_decorations: Default::default(),
            },
            Span::UNDEFINED,
        );
        module.entry_points.push(entry(Function::default()));
        assert_eq!(
            calls(&mut module),
            Err(ConvertError::Unsupported(
                crate::refusal::NON_FINITE_CONSTANT
            ))
        );
    }

    /// A constant vector of a finite float and an infinity keeps the finite float a literal in the
    /// function made for it and reads the infinity from its bits.
    #[test]
    fn a_finite_part_of_a_constant_stays_a_literal() {
        let mut module = starting_at(vector(VectorSize::Bi, Scalar::F32), |exprs, ty| {
            let one = exprs.append(Expression::Literal(Literal::F32(1.0)), Span::UNDEFINED);
            let inf = exprs.append(
                Expression::Literal(Literal::F32(f32::INFINITY)),
                Span::UNDEFINED,
            );
            Expression::Compose {
                ty,
                components: alloc::vec![one, inf],
            }
        });
        assert_eq!(calls(&mut module), Ok(()));
        assert_eq!(non_finite_literals(&module), 0);
        assert_eq!(
            returned(&module),
            [alloc::vec![
                Some(1.0f32.to_bits()),
                Some(f32::INFINITY.to_bits())
            ]]
        );
        let (_, f) = module.functions.iter().next().expect("the function made");
        let first = f.expressions.iter().find_map(|(_, e)| match *e {
            Expression::Compose { ref components, .. } => {
                Some(f.expressions[components[0]].clone())
            }
            _ => None,
        });
        assert_eq!(first, Some(Expression::Literal(Literal::F32(1.0))));
    }

    /// A private variable starting at an infinity is stored when the entry point starts, never when
    /// another function does: with a function the entry point calls, the entry point's body starts
    /// with the call of the function made and a store of its result into the variable, and the
    /// called function stores nothing.
    #[test]
    fn a_private_variable_starting_at_an_infinity_is_stored_by_the_entry_point() {
        let mut module = Module::default();
        let float = ty(&mut module, TypeInner::Scalar(Scalar::F32));
        let init = module.global_expressions.append(
            Expression::Literal(Literal::F32(f32::INFINITY)),
            Span::UNDEFINED,
        );
        module.global_variables.append(
            GlobalVariable {
                name: Some("table".into()),
                space: AddressSpace::Private,
                binding: None,
                ty: float,
                init: Some(init),
                memory_decorations: Default::default(),
            },
            Span::UNDEFINED,
        );
        let called = module
            .functions
            .append(Function::default(), Span::UNDEFINED);
        let mut f = Function::default();
        f.body.push(
            Statement::Call {
                function: called,
                arguments: Vec::new(),
                result: None,
            },
            Span::UNDEFINED,
        );
        module.entry_points.push(entry(f));
        assert_eq!(calls(&mut module), Ok(()));
        assert_eq!(non_finite_literals(&module), 0);
        let stores = |f: &Function| -> Vec<String> {
            f.body
                .iter()
                .filter_map(|s| match *s {
                    Statement::Store { pointer, .. } => match f.expressions[pointer] {
                        Expression::GlobalVariable(g) => module.global_variables[g].name.clone(),
                        _ => None,
                    },
                    _ => None,
                })
                .collect()
        };
        let f = &module.entry_points[0].function;
        assert_eq!(stores(f), ["table"]);
        assert!(matches!(
            f.body.iter().next(),
            Some(Statement::Call {
                result: Some(_),
                ..
            })
        ));
        for (_, f) in module.functions.iter() {
            assert_eq!(stores(f), Vec::<String>::new());
        }
        let (_, table) = module.global_variables.iter().next().expect("the variable");
        assert_eq!(table.init, None);
    }

    /// A constant holding an infinity is made of literals, zeros, other constants, splats and vectors: beside any other
    /// expression, a sum here, it is refused by name, whichever comes first.
    #[test]
    fn an_infinity_beside_a_sum_is_refused() {
        for sum_first in [false, true] {
            let mut module = starting_at(vector(VectorSize::Bi, Scalar::F32), |exprs, ty| {
                let mut put = |e| exprs.append(e, Span::UNDEFINED);
                let one = put(Expression::Literal(Literal::F32(1.0)));
                let infinity = put(Expression::Literal(Literal::F32(f32::INFINITY)));
                let sum = put(Expression::Binary {
                    op: naga::BinaryOperator::Add,
                    left: one,
                    right: one,
                });
                let mut components = alloc::vec![infinity, sum];
                if sum_first {
                    components.reverse();
                }
                Expression::Compose { ty, components }
            });
            assert_eq!(
                calls(&mut module),
                Err(ConvertError::Unsupported(
                    crate::refusal::NON_FINITE_CONSTANT
                )),
                "the sum first {sum_first}"
            );
        }
    }
}
